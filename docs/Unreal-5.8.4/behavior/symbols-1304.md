# Записи 1303001–1304000

[По модулям](README.md) · [Предыдущий том](symbols-1303.md) · [Следующий том](symbols-1305.md)

<a id="sym-1303001"></a>

## APlayerController::SetViewTarget

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2154 · prototype

```
void APlayerController::SetViewTarget(class AActor * NewViewTarget,FViewTargetTransitionParams TransitionParams=FViewTargetTransitionParams ())
```

[Разбор связанной реализации](symbols-1347.md#sym-1346376)

Комментарий исходника

```
Set the view target
@param A - new actor to set as view target
@param TransitionParams - parameters to use for controlling the transition
```

<a id="sym-1303002"></a>

## APlayerController::AutoManageActiveCameraTarget

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2160 · prototype

```
void APlayerController::AutoManageActiveCameraTarget(AActor * SuggestedTarget)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346377)

Комментарий исходника

```
If bAutoManageActiveCameraTarget is true, then automatically manage the active camera target.
If there a CameraActor placed in the level with an auto-activate player assigned to it, that will be preferred, otherwise SuggestedTarget will be used.
```

<a id="sym-1303003"></a>

## APlayerController::OnServerStartedVisualLogger

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2166 · prototype

```
void APlayerController::OnServerStartedVisualLogger(bool bIsLogging)
```

Явное объявление · строки 2166–2166

```
2166 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется OnServerStartedVisualLogger_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346724)

<a id="sym-1303004"></a>

## APlayerController::SetShowMouseCursor

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2168 · prototype

```
void APlayerController::SetShowMouseCursor(bool bShow)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346499)

<a id="sym-1303005"></a>

## APlayerController::ShouldShowMouseCursor

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2171 · prototype

```
bool APlayerController::ShouldShowMouseCursor() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346498)

Комментарий исходника

```
Returns true if the mouse cursor should be shown
```

<a id="sym-1303006"></a>

## APlayerController::GetMouseCursor

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2174 · prototype

```
EMouseCursor::Type APlayerController::GetMouseCursor() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346500)

Комментарий исходника

```
Returns the current mouse cursor, or None
```

<a id="sym-1303007"></a>

## APlayerController::GetSpectatorPawn

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2180 · function

```
ASpectatorPawn * APlayerController::GetSpectatorPawn() const
```

AST · строки 2180–2180

```
2180 Возвращает SpectatorPawn
```

<a id="sym-1303008"></a>

## APlayerController::GetPawnOrSpectator

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2183 · prototype

```
APawn * APlayerController::GetPawnOrSpectator() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346668)

Комментарий исходника

```
Returns the first of GetPawn() or GetSpectatorPawn() that is not nullptr, or nullptr otherwise.
```

<a id="sym-1303009"></a>

## APlayerController::ReceivedSpectatorClass

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2186 · prototype

```
void APlayerController::ReceivedSpectatorClass(TSubclassOf<ASpectatorPawn> SpectatorClass)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346639)

Комментарий исходника

```
Called to notify the controller that the spectator class has been received.
```

<a id="sym-1303010"></a>

## APlayerController::GetFocalLocation

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2195 · prototype

```
FVector APlayerController::GetFocalLocation() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346390)

Комментарий исходника

```
Returns the location the PlayerController is focused on.
 If there is a possessed Pawn, returns the Pawn's location.
 If there is a spectator Pawn, returns that Pawn's location.
 Otherwise, returns the PlayerController's spawn location (usually the last known Pawn location after it has died).
```

<a id="sym-1303011"></a>

## APlayerController::BeginSpectatingState

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2199 · prototype

```
void APlayerController::BeginSpectatingState()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346664)

Комментарий исходника

```
Event when spectating begins.
```

<a id="sym-1303012"></a>

## APlayerController::EndSpectatingState

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2202 · prototype

```
void APlayerController::EndSpectatingState()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346672)

Комментарий исходника

```
Event when no longer spectating.
```

<a id="sym-1303013"></a>

## APlayerController::SetSpectatorPawn

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2205 · prototype

```
void APlayerController::SetSpectatorPawn(ASpectatorPawn * NewSpectatorPawn)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346665)

Комментарий исходника

```
Set the spectator pawn. Will also call AttachToPawn() using the new spectator.
```

<a id="sym-1303014"></a>

## APlayerController::SpawnSpectatorPawn

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2208 · prototype

```
ASpectatorPawn * APlayerController::SpawnSpectatorPawn()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346666)

Комментарий исходника

```
Spawn a SpectatorPawn to use as a spectator and initialize it. By default it is spawned at the PC's current location and rotation.
```

<a id="sym-1303015"></a>

## APlayerController::DestroySpectatorPawn

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2211 · prototype

```
void APlayerController::DestroySpectatorPawn()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346667)

Комментарий исходника

```
Destroys the SpectatorPawn and sets it to nullptr.
```

<a id="sym-1303016"></a>

## APlayerController::ShouldKeepCurrentPawnUponSpectating

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2214 · function

```
bool APlayerController::ShouldKeepCurrentPawnUponSpectating() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2214–2214

```
2214 Возвращает false
```

<a id="sym-1303017"></a>

## APlayerController::SetSpawnLocation

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2234 · prototype

```
void APlayerController::SetSpawnLocation(const FVector & NewLocation)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346447)

Комментарий исходника

```
Set the SpawnLocation for use when changing states or when there is no pawn or spectator.
```

<a id="sym-1303018"></a>

## APlayerController::GetSpawnLocation

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2244 · function

```
FVector APlayerController::GetSpawnLocation() const
```

AST · строки 2244–2244

```
2244 Возвращает SpawnLocation
```

<a id="sym-1303019"></a>

## APlayerController::ReceivedPlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2247 · prototype

```
void APlayerController::ReceivedPlayer()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346389)

Комментарий исходника

```
Called after this PlayerController's viewport/net connection is associated with this player controller.
```

<a id="sym-1303020"></a>

## APlayerController::InitInputSystem

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2253 · prototype

```
void APlayerController::InitInputSystem()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346383)

Комментарий исходника

```
Spawn the appropriate class of PlayerInput.
Only called for playercontrollers that belong to local players.
```

<a id="sym-1303021"></a>

## APlayerController::IsFrozen

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2256 · prototype

```
bool APlayerController::IsFrozen()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346414)

Комментарий исходника

```
Returns true if input should be frozen (whether UnFreeze timer is active)
```

<a id="sym-1303022"></a>

## APlayerController::PreClientTravel

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2262 · prototype

```
void APlayerController::PreClientTravel(const FString & PendingURL,ETravelType TravelType,bool bIsSeamlessTravel)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346436)

Комментарий исходника

```
Called when the local player is about to travel to a new map or IP address.  Provides subclass with an opportunity
to perform cleanup or other tasks prior to the travel.
```

<a id="sym-1303023"></a>

## APlayerController::SetCameraMode

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2265 · prototype

```
void APlayerController::SetCameraMode(FName NewCamMode)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346441)

Комментарий исходника

```
Set new camera mode
```

<a id="sym-1303024"></a>

## APlayerController::ResetCameraMode

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2268 · prototype

```
void APlayerController::ResetCameraMode()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346442)

Комментарий исходника

```
Reset Camera Mode to default.
```

<a id="sym-1303025"></a>

## APlayerController::SendClientAdjustment

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2274 · prototype

```
void APlayerController::SendClientAdjustment()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346444)

Комментарий исходника

```
Called on server at end of tick, to let client Pawns handle updates from the server.
Done this way to avoid ever sending more than one ClientAdjustment per server tick.
```

<a id="sym-1303026"></a>

## APlayerController::SetAsLocalPlayerController

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2279 · function

```
void APlayerController::SetAsLocalPlayerController()
```

Выполняет присваивание bIsLocalPlayerController из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2279–2279

```
2279 Записывает в bIsLocalPlayerController значение true
```

<a id="sym-1303027"></a>

## APlayerController::ShouldParticipateInSeamlessTravel

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2285 · function

```
bool APlayerController::ShouldParticipateInSeamlessTravel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2285–2285

```
2285 Возвращает true
```

<a id="sym-1303028"></a>

## APlayerController::GetCurrentInputModeDebugString

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2289 · prototype

```
const FString & APlayerController::GetCurrentInputModeDebugString() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346719)

Комментарий исходника

```
Keep track of the current input mode debug string here. Set in APlayerController::SetInputMode
```

<a id="sym-1303029"></a>

## APlayerController::UpdateServerAsyncPhysicsTickOffset

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2327 · prototype

```
void APlayerController::UpdateServerAsyncPhysicsTickOffset()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346734)

Комментарий исходника

```
Update the tick offset in between the local client and the server
```

<a id="sym-1303030"></a>

## APlayerController::ServerSendLatestAsyncPhysicsTimestamp

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2331 · prototype

```
void APlayerController::ServerSendLatestAsyncPhysicsTimestamp(FAsyncPhysicsTimestamp Timestamp)
```

Явное объявление · строки 2331–2331

```
2331 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerSendLatestAsyncPhysicsTimestamp_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346735)

<a id="sym-1303031"></a>

## APlayerController::ClientSetupNetworkPhysicsTimestamp

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2335 · prototype

```
void APlayerController::ClientSetupNetworkPhysicsTimestamp(FAsyncPhysicsTimestamp Timestamp)
```

Явное объявление · строки 2335–2335

```
2335 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientSetupNetworkPhysicsTimestamp_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346736)

<a id="sym-1303032"></a>

## APlayerController::ClientAckTimeDilation

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2339 · prototype

```
void APlayerController::ClientAckTimeDilation(float TimeDilation,int32 ServerStep)
```

Явное объявление · строки 2339–2339

```
2339 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientAckTimeDilation_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346737)

<a id="sym-1303033"></a>

## APlayerController::ExecuteAsyncPhysicsCommand

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2345 · prototype

```
void APlayerController::ExecuteAsyncPhysicsCommand(const FAsyncPhysicsTimestamp & AsyncPhysicsTimestamp,UObject * OwningObject,const TFunction<void ()> & Command,const bool bEnableResim=true)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346729)

Комментарий исходника

```
Enqueues a command to run at the time specified by AsyncPhysicsTimestamp. Note that if the time specified was missed the command is triggered as soon as possible as part of the async tick.
These commands are all run on the game thread. If you want to run on the physics thread see FPhysicsSolverBase::RegisterSimOneShotCallback
If OwningObject is not null this command will only fire as long as the object is still alive. This allows a lambda to still use the owning object's data for read/write (assuming data is designed for async physics tick)
```

<a id="sym-1303034"></a>

## APlayerController::GetPhysicsTimestamp

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2350 · prototype

```
FAsyncPhysicsTimestamp APlayerController::GetPhysicsTimestamp()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346730)

Комментарий исходника

```
Generates a timestamp for the upcoming physics step. Useful for synchronizing client and server events on a specific physics step 
On the server LocalFrame and ServerFrame are the same, on the client LocalFrame is the upcoming physics frame and ServerFrame is the server-side frame that the LocalFrame corresponds to.
```

<a id="sym-1303035"></a>

## APlayerController::GetPhysicsTimestamp

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2353 · function

```
FAsyncPhysicsTimestamp APlayerController::GetPhysicsTimestamp(float DeltaSeconds)
```

Возвращает результат GetPhysicsTimestamp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2353–2353

```
2353 Возвращает GetPhysicsTimestamp()
```

<a id="sym-1303036"></a>

## APlayerController::GetNetworkPhysicsTickOffset

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2356 · function

```
int32 APlayerController::GetNetworkPhysicsTickOffset() const
```

AST · строки 2356–2356

```
2356 Возвращает NetworkPhysicsTickOffset
```

<a id="sym-1303037"></a>

## APlayerController::GetNetworkPhysicsTickOffsetAssigned

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2359 · function

```
bool APlayerController::GetNetworkPhysicsTickOffsetAssigned() const
```

AST · строки 2359–2359

```
2359 Возвращает bNetworkPhysicsTickOffsetAssigned
```

<a id="sym-1303038"></a>

## APlayerController::GetTickOffsetBufferTime

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2362 · function

```
float APlayerController::GetTickOffsetBufferTime() const
```

AST · строки 2362–2362

```
2362 Возвращает TickOffsetBufferTime
```

<a id="sym-1303039"></a>

## APlayerController::SetTickOffsetBufferTime

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2365 · prototype

```
void APlayerController::SetTickOffsetBufferTime(float NewBufferTime)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346733)

Комментарий исходника

```
Set a new buffer time to add to the physics tick-offset
```

<a id="sym-1303040"></a>

## APlayerController::GetClientHandshakeId

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2368 · prototype

```
uint32 APlayerController::GetClientHandshakeId() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346731)

Комментарий исходника

```
Return the handshake cookie of the connection this player controller is associated.
```

<a id="sym-1303041"></a>

## APlayerController::SetClientHandshakeId

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2371 · prototype

```
void APlayerController::SetClientHandshakeId(uint32 InClientHandshakeId)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346732)

Комментарий исходника

```
Associate this player controller with a connection using it's handshake cookie.
```

<a id="sym-1303042"></a>

## APlayerController::SetLocalPlayerConnectionIdentifier

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2374 · prototype

```
void APlayerController::SetLocalPlayerConnectionIdentifier(int32 Identifier)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346738)

Комментарий исходника

```
Set the connection identifier of the local user on the client that will be using this player controller.
```

<a id="sym-1303043"></a>

## APlayerController::GetLocalPlayerConnectionIdentifier

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2377 · prototype

```
int32 APlayerController::GetLocalPlayerConnectionIdentifier() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346739)

Комментарий исходника

```
Get the connection identifier of the local user on the client that will be using this player controller.
```

<a id="sym-1303044"></a>

## ANoPawnPlayerController::ANoPawnPlayerController

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2401 · prototype

```
ANoPawnPlayerController::ANoPawnPlayerController(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346740)

<a id="sym-1303045"></a>

## ANoPawnPlayerController::PostInitializeComponents

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2403 · prototype

```
void ANoPawnPlayerController::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346741)

<a id="sym-1303046"></a>

## ANoPawnPlayerController::GetViewTarget

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2404 · prototype

```
class:AActor * ANoPawnPlayerController::GetViewTarget() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346742)

<a id="sym-1303047"></a>

## ANoPawnPlayerController::GetNetConnection

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2405 · prototype

```
class:UNetConnection * ANoPawnPlayerController::GetNetConnection() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346743)

<a id="sym-1303048"></a>

## ANoPawnPlayerController::GetPreferredRemoteServer

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2407 · prototype

```
FRemoteServerId ANoPawnPlayerController::GetPreferredRemoteServer() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346746)

<a id="sym-1303049"></a>

## ANoPawnPlayerController::ServerSetViewTargetPosition

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2412 · prototype

```
void ANoPawnPlayerController::ServerSetViewTargetPosition(FVector ViewTargetPos)
```

Явное объявление · строки 2412–2412

```
2412 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerSetViewTargetPosition_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346744)

<a id="sym-1303050"></a>

## ANoPawnPlayerController::ServerEnableReplicationToConnection

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2416 · prototype

```
void ANoPawnPlayerController::ServerEnableReplicationToConnection(bool bEnable)
```

Явное объявление · строки 2416–2416

```
2416 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerEnableReplicationToConnection_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346745)

<a id="sym-1303051"></a>

## ANoPawnPlayerController::IsEnableReplicationToConnection

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2418 · function

```
bool ANoPawnPlayerController::IsEnableReplicationToConnection() const
```

AST · строки 2418–2418

```
2418 Возвращает bEnableReplicationToConnection
```

<a id="sym-1303052"></a>

## FKeyBind::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 37 · prototype

```
FKeyBind::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1303053"></a>

## FKeyBind::FKeyBind

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 82 · function

```
FKeyBind::FKeyBind()
```

AST · строки 82–93

```
83 Инициализирует — : Control(false) , Shift(false) , Alt(false) , Cmd(false) , bIgnoreCtrl(false) , bIgnoreShift(false) , bIgnoreAlt(false) , bIgnoreCmd(false) , bDisabled(false)
92 Пустое тело функции.
```

<a id="sym-1303054"></a>

## FInputAxisProperties::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 100 · prototype

```
FInputAxisProperties::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1303055"></a>

## FInputAxisProperties::FInputAxisProperties

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 118 · function

```
FInputAxisProperties::FInputAxisProperties()
```

AST · строки 118–123

```
119 Инициализирует — : DeadZone(0.2f) , Sensitivity(1.f) , Exponent(1.f) , bInvert(false)
123 Пустое тело функции.
```

<a id="sym-1303056"></a>

## FInputAxisConfigEntry::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 131 · prototype

```
FInputAxisConfigEntry::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1303057"></a>

## FInputActionKeyMapping::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 150 · prototype

```
FInputActionKeyMapping::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1303058"></a>

## FInputActionKeyMapping::operator ==

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 176 · function

```
bool FInputActionKeyMapping::operator ==(const FInputActionKeyMapping & Other) const
```

AST · строки 176–184

```
178 Возвращает ( ActionName == Other.ActionName && Key == Other.Key && bShift == Other.bShift && bCtrl == Other.bCtrl && bAlt == Other.bAlt && bCmd == Other.bCmd)
```

<a id="sym-1303059"></a>

## FInputActionKeyMapping::operator <

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 186 · function

```
bool FInputActionKeyMapping::operator <(const FInputActionKeyMapping & Other) const
```

AST · строки 186–198

```
188 Объявляет — bool bResult = false;
189 Если (ActionName.LexicalLess(Other.ActionName))
191   Записывает в bResult значение true
193 Иначе
193   Если (ActionName == Other.ActionName)
195     Записывает в bResult значение (Key < Other.Key)
197 Возвращает bResult
```

<a id="sym-1303060"></a>

## FInputActionKeyMapping::FInputActionKeyMapping

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 200 · function

```
FInputActionKeyMapping::FInputActionKeyMapping(const FName InActionName=NAME_None,const FKey InKey=EKeys::Invalid,const bool bInShift=false,const bool bInCtrl=false,const bool bInAlt=false,const bool bInCmd=false)
```

AST · строки 200–207

```
201 Инициализирует — : ActionName(InActionName) , bShift(bInShift) , bCtrl(bInCtrl) , bAlt(bInAlt) , bCmd(bInCmd) , Key(InKey)
207 Пустое тело функции.
```

<a id="sym-1303061"></a>

## FInputAxisKeyMapping::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 218 · prototype

```
FInputAxisKeyMapping::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1303062"></a>

## FInputAxisKeyMapping::operator ==

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 232 · function

```
bool FInputAxisKeyMapping::operator ==(const FInputAxisKeyMapping & Other) const
```

AST · строки 232–237

```
234 Возвращает ( AxisName == Other.AxisName && Key == Other.Key && Scale == Other.Scale)
```

<a id="sym-1303063"></a>

## FInputAxisKeyMapping::operator <

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 239 · function

```
bool FInputAxisKeyMapping::operator <(const FInputAxisKeyMapping & Other) const
```

AST · строки 239–259

```
241 Объявляет — bool bResult = false;
242 Если (AxisName.LexicalLess(Other.AxisName))
244   Записывает в bResult значение true
246 Иначе
246   Если (AxisName == Other.AxisName)
248     Если (Key < Other.Key)
250       Записывает в bResult значение true
252     Иначе
252       Если (Key == Other.Key)
254         Записывает в bResult значение (Scale < Other.Scale)
258 Возвращает bResult
```

<a id="sym-1303064"></a>

## FInputAxisKeyMapping::FInputAxisKeyMapping

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 261 · function

```
FInputAxisKeyMapping::FInputAxisKeyMapping(const FName InAxisName=NAME_None,const FKey InKey=EKeys::Invalid,const float InScale=1.f)
```

AST · строки 261–265

```
262 Инициализирует — : AxisName(InAxisName) , Scale(InScale) , Key(InKey)
265 Пустое тело функции.
```

<a id="sym-1303065"></a>

## FInputActionSpeechMapping::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 277 · function

```
FInputActionSpeechMapping::GENERATED_USTRUCT_BODY()
```

Возвращает результат FName с аргументами "Speech". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 277–282

```
281 Возвращает FName("Speech")
```

<a id="sym-1303066"></a>

## FInputActionSpeechMapping::GetActionName

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 283 · function

```
FName FInputActionSpeechMapping::GetActionName() const
```

AST · строки 283–286

```
285 Возвращает ActionName
```

<a id="sym-1303067"></a>

## FInputActionSpeechMapping::GetSpeechKeyword

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 287 · function

```
FName FInputActionSpeechMapping::GetSpeechKeyword() const
```

AST · строки 287–290

```
289 Возвращает SpeechKeyword
```

<a id="sym-1303068"></a>

## FInputActionSpeechMapping::GetKeyName

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 291 · function

```
FName FInputActionSpeechMapping::GetKeyName() const
```

AST · строки 291–294

```
293 Возвращает FName(*FString::Printf(TEXT("%s_%s"), *GetKeyCategory().ToString(), *SpeechKeyword.ToString()))
```

<a id="sym-1303069"></a>

## FInputActionSpeechMapping::operator ==

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 306 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool FInputActionSpeechMapping::operator ==(const FInputActionSpeechMapping & Other) const
```

AST · строки 306–310

```
308 Возвращает ( ActionName == Other.ActionName && SpeechKeyword == Other.SpeechKeyword)
```

<a id="sym-1303070"></a>

## FInputActionSpeechMapping::operator <

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 312 · function

```
bool FInputActionSpeechMapping::operator <(const FInputActionSpeechMapping & Other) const
```

AST · строки 312–324

```
314 Объявляет — bool bResult = false;
315 Если (ActionName.LexicalLess(Other.ActionName))
317   Записывает в bResult значение true
319 Иначе
319   Если (ActionName == Other.ActionName)
321     Записывает в bResult значение (SpeechKeyword.LexicalLess(Other.SpeechKeyword))
323 Возвращает bResult
```

<a id="sym-1303071"></a>

## FInputActionSpeechMapping::FInputActionSpeechMapping

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 326 · function

```
FInputActionSpeechMapping::FInputActionSpeechMapping(const FName InActionName=NAME_None,const FName InSpeechKeyword=NAME_None)
```

AST · строки 326–329

```
327 Инициализирует — : ActionName(InActionName) , SpeechKeyword(InSpeechKeyword)
329 Пустое тело функции.
```

<a id="sym-1303072"></a>

## FInputActionSpeechMapping::~FInputActionSpeechMapping

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 331 · prototype

```
FInputActionSpeechMapping::~FInputActionSpeechMapping()
```

Явное объявление · строки 331–331

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1303073"></a>

## FInputActionSpeechMapping::FInputActionSpeechMapping

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 332 · prototype

```
FInputActionSpeechMapping::FInputActionSpeechMapping(const FInputActionSpeechMapping &)
```

Явное объявление · строки 332–332

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1303074"></a>

## FInputActionSpeechMapping::FInputActionSpeechMapping

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 333 · prototype

```
FInputActionSpeechMapping::FInputActionSpeechMapping(FInputActionSpeechMapping &&)
```

Явное объявление · строки 333–333

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1303075"></a>

## FInputActionSpeechMapping::operator =

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 334 · prototype

```
FInputActionSpeechMapping & FInputActionSpeechMapping::operator =(const FInputActionSpeechMapping &)
```

Явное объявление · строки 334–334

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1303076"></a>

## FInputActionSpeechMapping::operator =

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 335 · prototype

```
FInputActionSpeechMapping & FInputActionSpeechMapping::operator =(FInputActionSpeechMapping &&)
```

Явное объявление · строки 335–335

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1303077"></a>

## FInputKeyParams::FInputKeyParams

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 343 · prototype

```
FInputKeyParams::FInputKeyParams()
```

Явное объявление · строки 343–343

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1303078"></a>

## FInputKeyParams::FInputKeyParams

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 345 · function

```
FInputKeyParams::FInputKeyParams(FKey InKey,enum EInputEvent InEvent,FVector InDelta,bool bGamepadOverride=false,FInputDeviceId InInputDevice=INPUTDEVICEID_NONE)
```

AST · строки 345–351

```
346 Инициализирует — : Key(InKey) , InputDevice(InInputDevice) , Event(InEvent) , Delta(InDelta) , bIsGamepadOverride(bGamepadOverride)
351 Пустое тело функции.
```

<a id="sym-1303079"></a>

## FInputKeyParams::FInputKeyParams

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 353 · function

```
FInputKeyParams::FInputKeyParams(FKey InKey,enum EInputEvent InEvent,double InDelta,bool bGamepadOverride=false,FInputDeviceId InInputDevice=INPUTDEVICEID_NONE)
```

AST · строки 353–359

```
354 Инициализирует — : Key(InKey) , InputDevice(InInputDevice) , Event(InEvent) , Delta(FVector(InDelta, 0.0, 0.0)) , bIsGamepadOverride(bGamepadOverride)
359 Пустое тело функции.
```

<a id="sym-1303080"></a>

## FInputKeyParams::FInputKeyParams

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 361 · function

```
FInputKeyParams::FInputKeyParams(FKey InKey,double InDelta,float InDeltaTime,int32 InNumSamples,bool bGamepadOverride=false,FInputDeviceId InInputDevice=INPUTDEVICEID_NONE)
```

AST · строки 361–368

```
362 Инициализирует — : Key(InKey) , InputDevice(InInputDevice) , NumSamples(InNumSamples) , DeltaTime(InDeltaTime) , Delta(FVector(InDelta, 0.0, 0.0)) , bIsGamepadOverride(bGamepadOverride)
368 Пустое тело функции.
```

<a id="sym-1303081"></a>

## FInputKeyParams::FInputKeyParams

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 370 · function

```
FInputKeyParams::FInputKeyParams(FKey InKey,FVector InDelta,float InDeltaTime,int32 InNumSamples,bool bGamepadOverride=false,FInputDeviceId InInputDevice=INPUTDEVICEID_NONE)
```

AST · строки 370–377

```
371 Инициализирует — : Key(InKey) , InputDevice(InInputDevice) , NumSamples(InNumSamples) , DeltaTime(InDeltaTime) , Delta(InDelta) , bIsGamepadOverride(bGamepadOverride)
377 Пустое тело функции.
```

<a id="sym-1303082"></a>

## FInputKeyParams::IsGamepad

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 401 · function

```
bool FInputKeyParams::IsGamepad() const
```

AST · строки 401–401

```
401 Возвращает Key.IsGamepadKey() || bIsGamepadOverride
```

<a id="sym-1303083"></a>

## FInputKeyParams::Get1DAxisDelta

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 404 · function

```
double FInputKeyParams::Get1DAxisDelta() const
```

AST · строки 404–404

```
404 Возвращает Delta.X
```

<a id="sym-1303084"></a>

## FInputKeyParams::Get2DAxisDelta

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 407 · function

```
FVector2D FInputKeyParams::Get2DAxisDelta() const
```

AST · строки 407–407

```
407 Возвращает FVector2D((float)Delta.X, (float)Delta.Y)
```

<a id="sym-1303085"></a>

## FInputKeyParams::Get3DAxisDelta

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 410 · function

```
FVector FInputKeyParams::Get3DAxisDelta() const
```

AST · строки 410–410

```
410 Возвращает Delta
```

<a id="sym-1303086"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 413 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPlayerInput,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1303087"></a>

## UPlayerInput::UPlayerInput

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 438 · prototype

```
UPlayerInput::UPlayerInput()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359660)

<a id="sym-1303088"></a>

## UPlayerInput::GetTouchStates

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 446 · function

```
TArrayView<const UE::FTouchState> UPlayerInput::GetTouchStates() const
```

AST · строки 446–449

```
448 Возвращает TouchStates
```

<a id="sym-1303089"></a>

## UPlayerInput::GetAxisProperties

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 483 · prototype

```
bool UPlayerInput::GetAxisProperties(const FKey AxisKey,FInputAxisProperties & AxisProperties)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359675)

Комментарий исходника

```
Gets the axis properties for a given AxisKey.  Returns if true if AxisKey was found in the AxisConfig array.
```

<a id="sym-1303090"></a>

## UPlayerInput::SetAxisProperties

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 486 · prototype

```
void UPlayerInput::SetAxisProperties(const FKey AxisKey,const FInputAxisProperties & AxisProperties)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359676)

Комментарий исходника

```
Gets the axis properties for a given AxisKey.  Returns if true if AxisKey was found in the AxisConfig array.
```

<a id="sym-1303091"></a>

## UPlayerInput::SetMouseSensitivity

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 489 · prototype

```
void UPlayerInput::SetMouseSensitivity(const float SensitivityX,const float SensitivityY)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359679)

Комментарий исходника

```
Exec function to change the mouse sensitivity
```

<a id="sym-1303092"></a>

## UPlayerInput::SetMouseSensitivity

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 493 · function

```
void UPlayerInput::SetMouseSensitivity(const float Sensitivity)
```

Передаёт управление SetMouseSensitivity с аргументами Sensitivity, Sensitivity. Сам вызов записан как отдельная инструкция.

AST · строки 493–493

```
493 Вызывает SetMouseSensitivity(Sensitivity, Sensitivity)
```

<a id="sym-1303093"></a>

## UPlayerInput::SetBind

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 502 · prototype

```
void UPlayerInput::SetBind(FName BindName,const FString & Command)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359747)

Комментарий исходника

```
Exec function to add a debug exec command.
Use + to addmodifiers; do not include any spaces between modifiers, so that it is not conflated with the command to be bound.
example usage: 
SetBind k serverexec slomo 0.1
SetBind shift+k serverexec slomo 1
```

<a id="sym-1303094"></a>

## UPlayerInput::GetMouseSensitivityX

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 505 · prototype

```
float UPlayerInput::GetMouseSensitivityX()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359677)

Комментарий исходника

```
Returns the mouse sensitivity along the X-axis, or the Y-axis, or 1.0 if none are known.
```

<a id="sym-1303095"></a>

## UPlayerInput::GetMouseSensitivityY

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 508 · prototype

```
float UPlayerInput::GetMouseSensitivityY()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359678)

Комментарий исходника

```
Returns the mouse sensitivity along the Y-axis, or 1.0 if none are known.
```

<a id="sym-1303096"></a>

## UPlayerInput::GetInvertAxisKey

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 511 · prototype

```
bool UPlayerInput::GetInvertAxisKey(const FKey AxisKey)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359682)

Комментарий исходника

```
Returns whether an Axis Key is inverted
```

<a id="sym-1303097"></a>

## UPlayerInput::GetInvertAxis

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 514 · prototype

```
bool UPlayerInput::GetInvertAxis(const FName AxisName)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359680)

Комментарий исходника

```
Returns whether an Axis Mapping is inverted
```

<a id="sym-1303098"></a>

## UPlayerInput::InvertAxisKey

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 518 · prototype

```
void UPlayerInput::InvertAxisKey(const FKey AxisKey)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359683)

Комментарий исходника

```
Exec function to invert an axis key
```

<a id="sym-1303099"></a>

## UPlayerInput::InvertAxis

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 522 · prototype

```
void UPlayerInput::InvertAxis(const FName AxisName)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359681)

Комментарий исходника

```
Exec function to invert an axis mapping
```

<a id="sym-1303100"></a>

## UPlayerInput::ClearSmoothing

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 526 · prototype

```
void UPlayerInput::ClearSmoothing()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359714)

Комментарий исходника

```
Exec function to reset mouse smoothing values
```

<a id="sym-1303101"></a>

## UPlayerInput::AddActionMapping

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 529 · prototype

```
void UPlayerInput::AddActionMapping(const FInputActionKeyMapping & KeyMapping)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359686)

Комментарий исходника

```
Add a player specific action mapping.
```

<a id="sym-1303102"></a>

## UPlayerInput::RemoveActionMapping

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 532 · prototype

```
void UPlayerInput::RemoveActionMapping(const FInputActionKeyMapping & KeyMapping)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359687)

Комментарий исходника

```
Remove a player specific action mapping.
```

<a id="sym-1303103"></a>

## UPlayerInput::AddAxisMapping

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 535 · prototype

```
void UPlayerInput::AddAxisMapping(const FInputAxisKeyMapping & KeyMapping)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359688)

Комментарий исходника

```
Add a player specific axis mapping.
```

<a id="sym-1303104"></a>

## UPlayerInput::RemoveAxisMapping

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 538 · prototype

```
void UPlayerInput::RemoveAxisMapping(const FInputAxisKeyMapping & KeyMapping)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359689)

Комментарий исходника

```
Remove a player specific axis mapping.
```

<a id="sym-1303105"></a>

## UPlayerInput::AddEngineDefinedActionMapping

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 541 · prototype

```
void UPlayerInput::AddEngineDefinedActionMapping(const FInputActionKeyMapping & ActionMapping)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359690)

Комментарий исходника

```
Add an engine defined action mapping that cannot be remapped.
```

<a id="sym-1303106"></a>

## UPlayerInput::AddEngineDefinedAxisMapping

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 544 · prototype

```
void UPlayerInput::AddEngineDefinedAxisMapping(const FInputAxisKeyMapping & AxisMapping)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359691)

Комментарий исходника

```
Add an engine defined axis mapping that cannot be remapped.
```

<a id="sym-1303107"></a>

## UPlayerInput::ForceRebuildingKeyMaps

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 547 · prototype

```
void UPlayerInput::ForceRebuildingKeyMaps(const bool bRestoreDefaults=false)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359692)

Комментарий исходника

```
Clear the current cached key maps and rebuild from the source arrays.
```

<a id="sym-1303108"></a>

## UPlayerInput::GetOuterAPlayerController

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 551 · prototype

```
APlayerController * UPlayerInput::GetOuterAPlayerController() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359693)

Комментарий исходника

```
Return's this object casted to a player controller. This can be null if there is no player controller.
```

<a id="sym-1303109"></a>

## UPlayerInput::GetOwningLocalPlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 557 · prototype

```
ULocalPlayer * UPlayerInput::GetOwningLocalPlayer() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359694)

Комментарий исходника

```
Returns the owning local player of this Input Object. This will only be valid if there is a 
current outer player controller.
```

<a id="sym-1303110"></a>

## UPlayerInput::FAxisKeyDetails::FAxisKeyDetails

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 580 · function

```
UPlayerInput::FAxisKeyDetails::FAxisKeyDetails()
```

AST · строки 580–583

```
581 Инициализирует — : bInverted(false)
582 Пустое тело функции.
```

<a id="sym-1303111"></a>

## UPlayerInput::PostInitProperties

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 605 · prototype

```
void UPlayerInput::PostInitProperties()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359661)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1303112"></a>

## UPlayerInput::GetWorld

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 606 · prototype

```
UWorld * UPlayerInput::GetWorld() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359748)

<a id="sym-1303113"></a>

## UPlayerInput::FlushPressedKeys

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 610 · prototype

```
void UPlayerInput::FlushPressedKeys()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359662)

Комментарий исходника

```
Flushes the current key state.
```

<a id="sym-1303114"></a>

## UPlayerInput::FlushPressedActionBindingKeys

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 613 · prototype

```
void UPlayerInput::FlushPressedActionBindingKeys(FName ActionName)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359663)

Комментарий исходника

```
Flushes the current key state of the keys associated with the action name passed in
```

<a id="sym-1303115"></a>

## UPlayerInput::InputKey

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 618 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UPlayerInput::InputKey(const FInputKeyParams & Params)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359664)

<a id="sym-1303116"></a>

## UPlayerInput::InputKey

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 622 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UPlayerInput::InputKey(const FInputKeyEventArgs & Params)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359665)

Комментарий исходника

```
Handles a key input event.  Returns true if there is an action that handles the specified key.
```

<a id="sym-1303117"></a>

## UPlayerInput::InputTouch

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 626 · prototype

```
bool UPlayerInput::InputTouch(const FInputDeviceId DeviceId,const uint32 Handle,const ETouchType::Type Type,const FVector2D & TouchLocation,const float Force,const uint32 TouchpadIndex,const uint64 Timestamp)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359667)

Комментарий исходника

```
Handles a touch input event.  Returns true.
```

<a id="sym-1303118"></a>

## UPlayerInput::InputTouch

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 636 · prototype

```
bool UPlayerInput::InputTouch(const FTouchId TouchId,const ETouchType::Type Type,const FVector2D & TouchLocation,const float Force,const uint64 Timestamp)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359668)

Комментарий исходника

```
Handles a touch input event.  Returns true.
```

<a id="sym-1303119"></a>

## UPlayerInput::InputMotion

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 645 · prototype

```
bool UPlayerInput::InputMotion(const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359669)

Комментарий исходника

```
Handles a motion input event.  Returns true.
```

<a id="sym-1303120"></a>

## UPlayerInput::InputMotion

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 648 · prototype

```
bool UPlayerInput::InputMotion(const FInputDeviceId DeviceId,const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration,const uint64 Timestamp)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359670)

Комментарий исходника

```
Handles a motion input event.  Returns true.
```

<a id="sym-1303121"></a>

## UPlayerInput::InputGesture

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 658 · prototype

```
bool UPlayerInput::InputGesture(const FKey Gesture,const EInputEvent Event,const float Value)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359671)

Комментарий исходника

```
Handles a gesture input event.  Returns true.
```

<a id="sym-1303122"></a>

## UPlayerInput::InputGesture

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 661 · prototype

```
bool UPlayerInput::InputGesture(const FInputDeviceId DeviceId,const FKey Gesture,const EInputEvent Event,const float Value,const uint64 Timestamp)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359672)

Комментарий исходника

```
Handles a gesture input event.  Returns true.
```

<a id="sym-1303123"></a>

## UPlayerInput::InputGesture

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 669 · prototype

```
bool UPlayerInput::InputGesture(const FInputKeyEventArgs & Params)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359673)

Комментарий исходника

```
Handles a gesture input event with 2D value (e.g. pan delta). Returns true.
```

<a id="sym-1303124"></a>

## UPlayerInput::UpdatePinchStartDistance

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 672 · prototype

```
void UPlayerInput::UpdatePinchStartDistance()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359674)

Комментарий исходника

```
Manually update the GestureRecognizer AnchorDistance using the current locations of the touches
```

<a id="sym-1303125"></a>

## UPlayerInput::Tick

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 675 · prototype

```
void UPlayerInput::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359731)

Комментарий исходника

```
Per frame tick function. Primarily for gesture recognition
```

<a id="sym-1303126"></a>

## UPlayerInput::ProcessInputStack

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 678 · prototype

```
void UPlayerInput::ProcessInputStack(const TArray<UInputComponent * > & InputComponentStack,const float DeltaTime,const bool bGamePaused)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359703)

Комментарий исходника

```
Process the frame's input events given the current input component stack.
```

<a id="sym-1303127"></a>

## UPlayerInput::EvaluateKeyMapState

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 686 · prototype

```
void UPlayerInput::EvaluateKeyMapState(const float DeltaTime,const bool bGamePaused,OUT TArray<TPair<FKey,FKeyState * >> & KeysWithEvents)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359704)

Комментарий исходника

```
Evaluates the current state of the KeyStateMap this tick.
Should only be called from UPlayerInput::ProcessInputStack
```

<a id="sym-1303128"></a>

## UPlayerInput::EvaluateInputDelegates

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 692 · prototype

```
void UPlayerInput::EvaluateInputDelegates(const TArray<UInputComponent * > & InputComponentStack,const float DeltaTime,const bool bGamePaused,const TArray<TPair<FKey,FKeyState * >> & KeysWithEvents)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359709)

Комментарий исходника

```
Evaluates the state of any bound input delegates on the given Input Component Stack.
This should only be called from UPlayerInput::ProcessInputStack
```

<a id="sym-1303129"></a>

## UPlayerInput::PrepareInputDelegatesForEvaluation

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 698 · function

```
void UPlayerInput::PrepareInputDelegatesForEvaluation(const TArray<UInputComponent * > & InputComponentStack,const float DeltaTime,const bool bGamePaused,const TArray<TPair<FKey,FKeyState * >> & KeysWithEvents)
```

AST · строки 698–698

```
698 Пустое тело функции.
```

<a id="sym-1303130"></a>

## UPlayerInput::EvaluateInputComponentDelegates

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 705 · prototype

```
bool UPlayerInput::EvaluateInputComponentDelegates(UInputComponent * const IC,const TArray<TPair<FKey,FKeyState * >> & KeysWithEvents,const float DeltaTime,const bool bGamePaused)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359710)

Комментарий исходника

```
Evaluates a single input component on the component stack and executes its bound delegates.

@return True if this input component should BLOCK the rest of the input stack, preventing further components from evaluating their delegates.
```

<a id="sym-1303131"></a>

## UPlayerInput::EvaluateBlockedInputComponent

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 712 · prototype

```
void UPlayerInput::EvaluateBlockedInputComponent(UInputComponent * InputComponent)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359711)

Комментарий исходника

```
Called on any input component which was not evaluated due to the input being blocked by another component earlier in the stack.
These input components will not have had the EvaluateInputComponentDelegates flow executed, because they are blocked.
This is a good spot to reset any delegate values if desired to reflect that they didn't execute for next frame.
```

<a id="sym-1303132"></a>

## UPlayerInput::DiscardPlayerInput

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 717 · prototype

```
void UPlayerInput::DiscardPlayerInput()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359712)

Комментарий исходника

```
Rather than processing input, consume it and discard without doing anything useful with it.  Like calling ProcessInputStack() and ignoring all results.
```

<a id="sym-1303133"></a>

## UPlayerInput::SmoothMouse

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 728 · prototype

```
float UPlayerInput::SmoothMouse(float aMouse,uint8 & SampleCount,int32 Index)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359715)

Комментарий исходника

```
Smooth mouse movement, because mouse sampling doesn't match up with tick time.
@note: if we got sample event for zero mouse samples (so we
didn't have to guess whether a 0 was caused by no sample occuring during the tick (at high frame rates) or because the mouse actually stopped)
@param: aMouse is the mouse axis movement received from DirectInput
@param: SampleCount is the number of mouse samples received from DirectInput
@param: Index is 0 for X axis, 1 for Y axis
@return the smoothed mouse axis movement
```

<a id="sym-1303134"></a>

## UPlayerInput::DisplayDebug

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 738 · prototype

```
void UPlayerInput::DisplayDebug(class UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359716)

Комментарий исходника

```
Draw important PlayerInput variables on canvas.  HUD will call DisplayDebug() on the current ViewTarget when the ShowDebug exec is used

@param Canvas - Canvas to draw on
@param DebugDisplay - Contains information about what debug data to display
@param YL - Height of the current font
@param YPos - Y position on Canvas. YPos += YL, gives position to draw text for next debug line.
```

<a id="sym-1303135"></a>

## UPlayerInput::GetKeyState

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 741 · function

```
FKeyState * UPlayerInput::GetKeyState(FKey InKey)
```

Возвращает результат KeyStateMap.Find с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 741–741

```
741 Возвращает KeyStateMap.Find(InKey)
```

<a id="sym-1303136"></a>

## UPlayerInput::GetKeyState

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 742 · function

```
const FKeyState * UPlayerInput::GetKeyState(FKey InKey) const
```

Возвращает результат KeyStateMap.Find с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 742–742

```
742 Возвращает KeyStateMap.Find(InKey)
```

<a id="sym-1303137"></a>

## UPlayerInput::IsPressed

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 745 · prototype

```
bool UPlayerInput::IsPressed(FKey InKey) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359726)

Комментарий исходника

```
@return true if InKey is currently held
```

<a id="sym-1303138"></a>

## UPlayerInput::WasJustPressed

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 748 · prototype

```
bool UPlayerInput::WasJustPressed(FKey InKey) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359718)

Комментарий исходника

```
@return true if InKey went from up to down since player input was last processed.
```

<a id="sym-1303139"></a>

## UPlayerInput::WasJustReleased

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 751 · prototype

```
bool UPlayerInput::WasJustReleased(FKey InKey) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359719)

Комментарий исходника

```
return true if InKey went from down to up since player input was last processed.
```

<a id="sym-1303140"></a>

## UPlayerInput::GetTimeDown

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 754 · prototype

```
float UPlayerInput::GetTimeDown(FKey InKey) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359720)

Комментарий исходника

```
@return how long the key has been held down, or 0.f if not down.
```

<a id="sym-1303141"></a>

## UPlayerInput::GetKeyValue

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 757 · prototype

```
float UPlayerInput::GetKeyValue(FKey InKey) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359722)

Комментарий исходника

```
@return current state of the InKey
```

<a id="sym-1303142"></a>

## UPlayerInput::GetRawKeyValue

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 760 · prototype

```
float UPlayerInput::GetRawKeyValue(FKey InKey) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359723)

Комментарий исходника

```
@return current state of the InKey
```

<a id="sym-1303143"></a>

## UPlayerInput::GetProcessedVectorKeyValue

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 763 · prototype

```
FVector UPlayerInput::GetProcessedVectorKeyValue(FKey InKey) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359724)

Комментарий исходника

```
@return processed value of the InKey
```

<a id="sym-1303144"></a>

## UPlayerInput::GetRawVectorKeyValue

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 766 · prototype

```
FVector UPlayerInput::GetRawVectorKeyValue(FKey InKey) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359725)

Комментарий исходника

```
@return raw value of the InKey
```

<a id="sym-1303145"></a>

## UPlayerInput::IsAltPressed

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 769 · prototype

```
bool UPlayerInput::IsAltPressed() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359734)

Комментарий исходника

```
@return true if alt key is pressed
```

<a id="sym-1303146"></a>

## UPlayerInput::IsCtrlPressed

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 772 · prototype

```
bool UPlayerInput::IsCtrlPressed() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359735)

Комментарий исходника

```
@return true if ctrl key is pressed
```

<a id="sym-1303147"></a>

## UPlayerInput::IsShiftPressed

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 775 · prototype

```
bool UPlayerInput::IsShiftPressed() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359736)

Комментарий исходника

```
@return true if shift key is pressed
```

<a id="sym-1303148"></a>

## UPlayerInput::IsCmdPressed

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 778 · prototype

```
bool UPlayerInput::IsCmdPressed() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359737)

Комментарий исходника

```
@return true if cmd key is pressed
```

<a id="sym-1303149"></a>

## UPlayerInput::GetKeyMapBuildIndex

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 780 · function

```
uint32 UPlayerInput::GetKeyMapBuildIndex() const
```

AST · строки 780–780

```
780 Возвращает KeyMapBuildIndex
```

<a id="sym-1303150"></a>

## UPlayerInput::Exec

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 786 · prototype

```
bool UPlayerInput::Exec(UWorld * UInWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359744)

Комментарий исходника

```
Exec handler
```

<a id="sym-1303151"></a>

## UPlayerInput::GetBind

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 789 · prototype

```
FString UPlayerInput::GetBind(FKey Key)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359745)

Комментарий исходника

```
Returns the command for a given key in the legacy binding system
```

<a id="sym-1303152"></a>

## UPlayerInput::GetExecBind

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 792 · prototype

```
FKeyBind UPlayerInput::GetExecBind(FString const & ExecCommand)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359746)

Комментарий исходника

```
Get the legacy Exec key binding for the given command.
```

<a id="sym-1303153"></a>

## UPlayerInput::ExecInputCommands

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 795 · prototype

```
bool UPlayerInput::ExecInputCommands(UWorld * InWorld,const TCHAR * Cmd,class FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359743)

Комментарий исходника

```
Execute input commands within the legacy key binding system.
```

<a id="sym-1303154"></a>

## UPlayerInput::GetKeysForAction

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 799 · prototype

```
const TArray<FInputActionKeyMapping> & UPlayerInput::GetKeysForAction(const FName ActionName) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359741)

Комментарий исходника

```
Returns the list of keys mapped to the specified Action Name
```

<a id="sym-1303155"></a>

## UPlayerInput::GetKeysForAxis

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 802 · prototype

```
const TArray<FInputAxisKeyMapping> & UPlayerInput::GetKeysForAxis(const FName AxisName) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359742)

Комментарий исходника

```
Returns the list of keys mapped to the specified Axis Name
```

<a id="sym-1303156"></a>

## UPlayerInput::GetEngineDefinedActionMappings

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 804 · function

```
const TArray<FInputActionKeyMapping> & UPlayerInput::GetEngineDefinedActionMappings()
```

Границы Ctags · строки 804–804

```
804 Возвращает EngineDefinedActionMappings
```

<a id="sym-1303157"></a>

## UPlayerInput::GetEngineDefinedAxisMappings

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 805 · function

```
const TArray<FInputAxisKeyMapping> & UPlayerInput::GetEngineDefinedAxisMappings()
```

Границы Ctags · строки 805–805

```
805 Возвращает EngineDefinedAxisMappings
```

<a id="sym-1303158"></a>

## UPlayerInput::GetKeyStateMap

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 808 · function

```
TMap<FKey,FKeyState> & UPlayerInput::GetKeyStateMap()
```

Границы Ctags · строки 808–809

```
809 Возвращает KeyStateMap
```

<a id="sym-1303159"></a>

## UPlayerInput::MassageVectorAxisInput

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 815 · prototype

```
FVector UPlayerInput::MassageVectorAxisInput(FKey Key,FVector RawValue)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359727)

Комментарий исходника

```
Given raw keystate value of a vector axis, returns the "massaged" value. Override for any custom behavior,
such as input changes dependent on a particular game state.
```

<a id="sym-1303160"></a>

## UPlayerInput::MassageAxisInput

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 821 · prototype

```
float UPlayerInput::MassageAxisInput(FKey Key,float RawValue)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359730)

Комментарий исходника

```
Given raw keystate value, returns the "massaged" value. Override for any custom behavior,
such as input changes dependent on a particular game state.
```

<a id="sym-1303161"></a>

## UPlayerInput::ProcessNonAxesKeys

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 826 · prototype

```
void UPlayerInput::ProcessNonAxesKeys(FKey Inkey,FKeyState * KeyState)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359702)

Комментарий исходника

```
Process non-axes keystates
```

<a id="sym-1303162"></a>

## UPlayerInput::FinishProcessingPlayerInput

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 829 · prototype

```
void UPlayerInput::FinishProcessingPlayerInput()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359713)

Комментарий исходника

```
finished processing input for this frame, clean up for next update
```

<a id="sym-1303163"></a>

## UPlayerInput::KeyEventOccurred

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 836 · prototype

```
bool UPlayerInput::KeyEventOccurred(FKey Key,EInputEvent Event,TArray<uint32> & EventIndices,const FKeyState * KeyState=nullptr) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359733)

Комментарий исходника

```
key event processing
@param Key - name of key causing event
@param Event - types of event, includes IE_Pressed
@return true if just pressed
```

<a id="sym-1303164"></a>

## UPlayerInput::GetChordsForAction

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 844 · prototype

```
void UPlayerInput::GetChordsForAction(const FInputActionBinding & ActionBinding,const bool bGamePaused,TArray<struct FDelegateDispatchDetails> & FoundChords,TArray<FKey> & KeysToConsume)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359699)

Комментарий исходника

```
Collects the chords and the delegates they invoke for an action binding
@param ActionBinding - the action to determine whether it occurred
@param bGamePaused - whether the game is currently paused
@param FoundChords - the list of chord/delegate pairs to add to
@param KeysToConsume - array to collect the keys associated with this binding that should be consumed
```

<a id="sym-1303165"></a>

## UPlayerInput::GetChordsForKeyMapping

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 853 · prototype

```
void UPlayerInput::GetChordsForKeyMapping(const FInputActionKeyMapping & KeyMapping,const FInputActionBinding & ActionBinding,const bool bGamePaused,TArray<FDelegateDispatchDetails> & FoundChords,TArray<FKey> & KeysToConsume,const FKeyState * KeyState=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359698)

Комментарий исходника

```
Helper function for GetChordsForAction to examine each keymapping that belongs to the ActionBinding
@param KeyMapping - the key mapping to determine whether it occured
@param ActionBinding - the action to determine whether it occurred
@param bGamePaused - whether the game is currently paused
@param FoundChords - the list of chord/delegate pairs to add to
@param KeysToConsume - array to collect the keys associated with this binding that should be consumed
```

<a id="sym-1303166"></a>

## UPlayerInput::GetChordForKey

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 861 · prototype

```
void UPlayerInput::GetChordForKey(const FInputKeyBinding & KeyBinding,const bool bGamePaused,TArray<struct FDelegateDispatchDetails> & FoundChords,TArray<FKey> & KeysToConsume,const FKeyState * KeyState=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359700)

Комментарий исходника

```
Collects the chords and the delegates they invoke for a key binding
@param KeyBinding - the key to determine whether it occurred
@param bGamePaused - whether the game is currently paused
@param FoundChords - the list of chord/delegate pairs to add to
@param KeysToConsume - array to collect the keys associated with this binding that should be consumed
```

<a id="sym-1303167"></a>

## UPlayerInput::DetermineAxisValue

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 870 · prototype

```
float UPlayerInput::DetermineAxisValue(const FInputAxisBinding & AxisBinding,const bool bGamePaused,TArray<FKey> & KeysToConsume,OUT bool & bHadAnyNonConsumedKeys) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359701)

Комментарий исходника

```
Returns the summed values of all the components of this axis this frame
@param AxisBinding - the action to determine if it ocurred
@param KeysToConsume - array to collect the keys associated with this binding that should be consumed
@param bHadAnyNonConsumedKeys - If false, then all keys related to the axis binding have been consumed and there were none that could be used to determine the value

@return The value of the axis based on the all the key mappings to it added together
```

<a id="sym-1303168"></a>

## UPlayerInput::ConditionalBuildKeyMappings

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 873 · function

```
void UPlayerInput::ConditionalBuildKeyMappings() const
```

AST · строки 873–879

```
875 Если (!bKeyMapsBuilt)
877   Вызывает ConditionalBuildKeyMappings_Internal()
```

<a id="sym-1303169"></a>

## UPlayerInput::ConditionalBuildKeyMappings_Internal

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 881 · prototype

```
void UPlayerInput::ConditionalBuildKeyMappings_Internal() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359695)

<a id="sym-1303170"></a>

## UPlayerInput::ConsumeKey

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 884 · prototype

```
void UPlayerInput::ConsumeKey(FKey Key)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359732)

Комментарий исходника

```
Set the Key consumed for the frame so that subsequent input components will not be notified they were pressed
```

<a id="sym-1303171"></a>

## UPlayerInput::IsKeyConsumed

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 887 · prototype

```
bool UPlayerInput::IsKeyConsumed(FKey Key,const FKeyState * KeyState=nullptr) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359721)

Комментарий исходника

```
@return true if InKey is being consumed
```

<a id="sym-1303172"></a>

## UPlayerInput::ConditionalInitAxisProperties

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 892 · prototype

```
void UPlayerInput::ConditionalInitAxisProperties()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359738)

Комментарий исходника

```
Initialized axis properties (i.e deadzone values) if needed
```

<a id="sym-1303173"></a>

## UPlayerInput::IsKeyHandledByAction

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 895 · prototype

```
bool UPlayerInput::IsKeyHandledByAction(FKey Key) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359739)

Комментарий исходника

```
@return True if a key is handled by an action binding
```

<a id="sym-1303174"></a>

## UPlayerInput::GetActionsBoundToKey

Source/Runtime/Engine/Classes/GameFramework/PlayerInput.h, строка 898 · prototype

```
void UPlayerInput::GetActionsBoundToKey(UInputComponent * InputComponent,FKey Key,TArray<TSharedPtr<FInputActionBinding>> & Actions)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359740)

Комментарий исходника

```
Retrieves the actions bound to the given input component which are triggered by a given key.
```

<a id="sym-1303175"></a>

## UE::Input::FPlayerInputDebugging::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/GameFramework/PlayerInputDebugging.h, строка 81 · prototype

```
UE::Input::FPlayerInputDebugging::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPlayerInputDelegateExecuted,const UPlayerInput *,const FPlayerInputDebuggingArgs &)
```

Явное объявление · строки 81–81

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPlayerInputDelegateExecuted,const UPlayerInput *,const FPlayerInputDebuggingArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1303176"></a>

## UE::Input::FPlayerInputDebugging::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/GameFramework/PlayerInputDebugging.h, строка 85 · prototype

```
UE::Input::FPlayerInputDebugging::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPlayerInputFlushed,const UPlayerInput *)
```

Явное объявление · строки 85–85

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPlayerInputFlushed,const UPlayerInput *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1303177"></a>

## UE::Input::FPlayerInputDebugging::BroadcastPlayerInputDelegateExecuted

Source/Runtime/Engine/Classes/GameFramework/PlayerInputDebugging.h, строка 88 · prototype

```
UE_API void UE::Input::FPlayerInputDebugging::BroadcastPlayerInputDelegateExecuted(const UPlayerInput * PlayerInput,const FPlayerInputDebuggingArgs & EventData)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359749)

<a id="sym-1303178"></a>

## UE::Input::FPlayerInputDebugging::BroadcastPlayerInputFlushed

Source/Runtime/Engine/Classes/GameFramework/PlayerInputDebugging.h, строка 89 · prototype

```
UE_API void UE::Input::FPlayerInputDebugging::BroadcastPlayerInputFlushed(const UPlayerInput * PlayerInput)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359750)

<a id="sym-1303179"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/GameFramework/PlayerMuteList.h, строка 21 · prototype

```
ENUM_CLASS_FLAGS(EVoiceBlockReasons)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1303180"></a>

## ENUM_RANGE_BY_VALUES

Source/Runtime/Engine/Classes/GameFramework/PlayerMuteList.h, строка 22 · prototype

```
ENUM_RANGE_BY_VALUES(EVoiceBlockReasons,EVoiceBlockReasons::Muted,EVoiceBlockReasons::Gameplay,EVoiceBlockReasons::Blocked,EVoiceBlockReasons::BlockedBy)
```

[Одноимённые определения макроса](macros.md#macro-513)

<a id="sym-1303181"></a>

## FPlayerMuteList::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/GameFramework/PlayerMuteList.h, строка 31 · function

```
FPlayerMuteList::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 31–39

```
38 Пустое тело функции.
```

<a id="sym-1303182"></a>

## FPlayerMuteList::AddVoiceBlockReason

Source/Runtime/Engine/Classes/GameFramework/PlayerMuteList.h, строка 60 · prototype

```
bool FPlayerMuteList::AddVoiceBlockReason(const FUniqueNetIdPtr & PlayerId,EVoiceBlockReasons VoiceBlockReason)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346748)

Комментарий исходника

```
Add a filter reason for an id to this player's mutelist

@param OwningPC player id to add a filter reason
@param VoiceBlockReason reason to add

@return true if it's the first reason to block voice from user
```

<a id="sym-1303183"></a>

## FPlayerMuteList::RemoveVoiceBlockReason

Source/Runtime/Engine/Classes/GameFramework/PlayerMuteList.h, строка 70 · prototype

```
bool FPlayerMuteList::RemoveVoiceBlockReason(const FUniqueNetIdPtr & PlayerId,EVoiceBlockReasons VoiceBlockReason)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346749)

Комментарий исходника

```
Remove a filter reason for an id from this player's mutelist

@param UniqueIdToRemove player id to remove a filter reason
@param VoiceBlockReason reason to remove

@return true if it's the last reason blocking voice from user
```

<a id="sym-1303184"></a>

## FPlayerMuteList::ServerMutePlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerMuteList.h, строка 78 · prototype

```
void FPlayerMuteList::ServerMutePlayer(class APlayerController * OwningPC,const FUniqueNetIdRepl & MuteId)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346750)

Комментарий исходника

```
Tell the server to mute a given player

@param OwningPC player controller that would like to mute another player
@param MuteId player id that should be muted
```

<a id="sym-1303185"></a>

## FPlayerMuteList::ServerUnmutePlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerMuteList.h, строка 86 · prototype

```
void FPlayerMuteList::ServerUnmutePlayer(class APlayerController * OwningPC,const FUniqueNetIdRepl & UnmuteId)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346751)

Комментарий исходника

```
Tell the server to unmute a given player

@param OwningPC player controller that would like to unmute another player
@param UnmuteId player id that should be unmuted
```

<a id="sym-1303186"></a>

## FPlayerMuteList::GameplayMutePlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerMuteList.h, строка 94 · prototype

```
void FPlayerMuteList::GameplayMutePlayer(class APlayerController * OwningPC,const FUniqueNetIdRepl & MuteId)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346752)

Комментарий исходника

```
Server muting based on gameplay rules

@param OwningPC player controller that would like to mute another player
@param MuteId player id that should be muted
```

<a id="sym-1303187"></a>

## FPlayerMuteList::GameplayUnmutePlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerMuteList.h, строка 102 · prototype

```
void FPlayerMuteList::GameplayUnmutePlayer(class APlayerController * OwningPC,const FUniqueNetIdRepl & UnmuteId)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346753)

Комментарий исходника

```
Server unmuting based on gameplay rules

@param OwningPC player controller that would like to unmute another player
@param UnmuteId player id that should be unmuted
```

<a id="sym-1303188"></a>

## FPlayerMuteList::GameplayUnmuteAllPlayers

Source/Runtime/Engine/Classes/GameFramework/PlayerMuteList.h, строка 109 · prototype

```
void FPlayerMuteList::GameplayUnmuteAllPlayers(class APlayerController * OwningPC)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346754)

Комментарий исходника

```
Server unmuting all players muted based on gameplay rules

@param OwningPC player controller that would like to unmute all players
```

<a id="sym-1303189"></a>

## FPlayerMuteList::ServerBlockPlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerMuteList.h, строка 117 · prototype

```
void FPlayerMuteList::ServerBlockPlayer(class APlayerController * OwningPC,const FUniqueNetIdRepl & BlockId)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346755)

Комментарий исходника

```
Tell the server to block a given player

@param OwningPC player controller that would like to block another player
@param BlockerId player id that should be blocked
```

<a id="sym-1303190"></a>

## FPlayerMuteList::ServerUnblockPlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerMuteList.h, строка 124 · prototype

```
void FPlayerMuteList::ServerUnblockPlayer(class APlayerController * OwningPC,const FUniqueNetIdRepl & UnblockId)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346756)

Комментарий исходника

```
Tell the server to unblock a given player
@param UnblockedPC player controller that would like to unblock another player
@param BlockerId player id that should be unblocked
```

<a id="sym-1303191"></a>

## FPlayerMuteList::IsPlayerMuted

Source/Runtime/Engine/Classes/GameFramework/PlayerMuteList.h, строка 133 · prototype

```
bool FPlayerMuteList::IsPlayerMuted(const class FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346757)

Комментарий исходника

```
Is a given player currently muted

@param PlayerId player to query mute state

@return true if the playerid is muted, false otherwise
```

<a id="sym-1303192"></a>

## DumpMutelistState

Source/Runtime/Engine/Classes/GameFramework/PlayerMuteList.h, строка 137 · prototype

```
FString DumpMutelistState(UWorld * World)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346758)

Комментарий исходника

```
Dump out information about all player controller mute state
```

<a id="sym-1303193"></a>

## APlayerStart::APlayerStart

Source/Runtime/Engine/Classes/GameFramework/PlayerStart.h, строка 22 · prototype

```
APlayerStart::APlayerStart(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346759)

<a id="sym-1303194"></a>

## APlayerStart::GetArrowComponent

Source/Runtime/Engine/Classes/GameFramework/PlayerStart.h, строка 40 · prototype

```
class:UArrowComponent * APlayerStart::GetArrowComponent() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346761)

Комментарий исходника

```
Returns ArrowComponent subobject *
```

<a id="sym-1303195"></a>

## PingAvgData::PingAvgData

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 27 · function

```
PingAvgData::PingAvgData()
```

AST · строки 27–31

```
28 Инициализирует — : PingSum(0) , PingCount(0)
30 Пустое тело функции.
```

<a id="sym-1303196"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 34 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FOnPlayerStatePawnSet,APlayerState *,Player,APawn *,NewPawn,APawn *,OldPawn)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPlayerStatePawnSet,APlayerState *,Player,APawn *,NewPawn,APawn *,OldPawn). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-1303197"></a>

## APlayerState::SetPawnPrivate

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 145 · prototype

```
void APlayerState::SetPawnPrivate(APawn * InPawn)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346812)

<a id="sym-1303198"></a>

## APlayerState::OnPawnPrivateDestroyed

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 148 · prototype

```
void APlayerState::OnPawnPrivateDestroyed(AActor * InActor)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346813)

<a id="sym-1303199"></a>

## APlayerState::OnRep_Score

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 170 · prototype

```
void APlayerState::OnRep_Score()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346776)

Комментарий исходника

```
Replication Notification Callbacks
```

<a id="sym-1303200"></a>

## APlayerState::OnRep_PlayerName

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 173 · prototype

```
void APlayerState::OnRep_PlayerName()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346783)

<a id="sym-1303201"></a>

## APlayerState::OnRep_bIsInactive

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 176 · prototype

```
void APlayerState::OnRep_bIsInactive()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346777)

<a id="sym-1303202"></a>

## APlayerState::OnRep_PlayerId

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 179 · prototype

```
void APlayerState::OnRep_PlayerId()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346791)

<a id="sym-1303203"></a>

## APlayerState::OnRep_UniqueId

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 182 · prototype

```
void APlayerState::OnRep_UniqueId()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346792)

<a id="sym-1303204"></a>

## APlayerState::PostInitializeComponents

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 185 · prototype

```
void APlayerState::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346772)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1303205"></a>

## APlayerState::Destroyed

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 186 · prototype

```
void APlayerState::Destroyed()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346779)

<a id="sym-1303206"></a>

## APlayerState::Reset

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 187 · prototype

```
void APlayerState::Reset()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346780)

<a id="sym-1303207"></a>

## APlayerState::GetHumanReadableName

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 188 · prototype

```
FString APlayerState::GetHumanReadableName() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346782)

<a id="sym-1303208"></a>

## APlayerState::GetPreferredRemoteServer

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 190 · prototype

```
FRemoteServerId APlayerState::GetPreferredRemoteServer() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346781)

<a id="sym-1303209"></a>

## APlayerState::GetPawn

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 196 · function

```
APawn * APlayerState::GetPawn() const
```

AST · строки 196–196

```
196 Возвращает PawnPrivate
```

<a id="sym-1303210"></a>

## APlayerState::GetPawn

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 200 · function

```
T * APlayerState::GetPawn() const
```

AST · строки 200–200

```
200 Возвращает Cast<T>(PawnPrivate)
```

<a id="sym-1303211"></a>

## APlayerState::GetOwningController

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 203 · prototype

```
class:AController * APlayerState::GetOwningController() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346773)

Комментарий исходника

```
Returns the AI or player controller that created this player state, or null for remote clients
```

<a id="sym-1303212"></a>

## APlayerState::GetPlayerController

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 207 · prototype

```
class:APlayerController * APlayerState::GetPlayerController() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346774)

Комментарий исходника

```
Return the player controller that created this player state, or null for remote clients
```

<a id="sym-1303213"></a>

## APlayerState::ClientInitialize

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 210 · prototype

```
void APlayerState::ClientInitialize(class AController * C)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346775)

Комментарий исходника

```
Called by Controller when its PlayerState is initially replicated.
```

<a id="sym-1303214"></a>

## APlayerState::UpdatePing

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 216 · prototype

```
void APlayerState::UpdatePing(float InPing)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346764)

Комментарий исходника

```
Receives ping updates for the client (both clientside and serverside), from the net driver
NOTE: This updates much more frequently clientside, thus the clientside ping will often be different to what the server displays
```

<a id="sym-1303215"></a>

## APlayerState::RecalculateAvgPing

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 219 · prototype

```
void APlayerState::RecalculateAvgPing()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346765)

Комментарий исходника

```
Recalculates the replicated Ping value once per second (both clientside and serverside), based upon collected ping data
```

<a id="sym-1303216"></a>

## APlayerState::ShouldBroadCastWelcomeMessage

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 225 · prototype

```
bool APlayerState::ShouldBroadCastWelcomeMessage(bool bExiting=false)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346778)

Комментарий исходника

```
Returns true if should broadcast player welcome/left messages.
Current conditions: must be a human player a network game
```

<a id="sym-1303217"></a>

## APlayerState::SetPlayerName

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 228 · prototype

```
void APlayerState::SetPlayerName(const FString & S)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346785)

Комментарий исходника

```
set the player name to S
```

<a id="sym-1303218"></a>

## APlayerState::SetPlayerNameInternal

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 231 · prototype

```
void APlayerState::SetPlayerNameInternal(const FString & S)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346784)

Комментарий исходника

```
set the player name to S locally, does not trigger net updates
```

<a id="sym-1303219"></a>

## APlayerState::GetPlayerName

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 235 · prototype

```
FString APlayerState::GetPlayerName() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346786)

Комментарий исходника

```
returns current player name
```

<a id="sym-1303220"></a>

## APlayerState::GetPlayerNameCustom

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 238 · prototype

```
FString APlayerState::GetPlayerNameCustom() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346787)

Комментарий исходника

```
custom access to player name, called only when bUseCustomPlayerNames is set
```

<a id="sym-1303221"></a>

## APlayerState::GetOldPlayerName

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 241 · prototype

```
FString APlayerState::GetOldPlayerName() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346788)

Комментарий исходника

```
returns previous player name
```

<a id="sym-1303222"></a>

## APlayerState::SetOldPlayerName

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 244 · prototype

```
void APlayerState::SetOldPlayerName(const FString & S)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346789)

Комментарий исходника

```
set the player name to S
```

<a id="sym-1303223"></a>

## APlayerState::RegisterPlayerWithSession

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 250 · prototype

```
void APlayerState::RegisterPlayerWithSession(bool bWasFromInvite)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346793)

Комментарий исходника

```
Register a player with the online subsystem
@param bWasFromInvite was this player invited directly
```

<a id="sym-1303224"></a>

## APlayerState::UnregisterPlayerWithSession

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 253 · prototype

```
void APlayerState::UnregisterPlayerWithSession()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346794)

Комментарий исходника

```
Unregister a player with the online subsystem
```

<a id="sym-1303225"></a>

## APlayerState::Duplicate

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 256 · prototype

```
class:APlayerState * APlayerState::Duplicate()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346795)

Комментарий исходника

```
Create duplicate PlayerState (for saving Inactive PlayerState)
```

<a id="sym-1303226"></a>

## APlayerState::OnDeactivated

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 259 · prototype

```
void APlayerState::OnDeactivated()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346770)

Комментарий исходника

```
Called on the server when the owning player has disconnected, by default this method destroys this player state
```

<a id="sym-1303227"></a>

## APlayerState::OnReactivated

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 262 · prototype

```
void APlayerState::OnReactivated()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346771)

Комментарий исходника

```
Called on the server when the owning player has reconnected and this player state is added to the active players array
```

<a id="sym-1303228"></a>

## APlayerState::SeamlessTravelTo

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 265 · prototype

```
void APlayerState::SeamlessTravelTo(class APlayerState * NewPlayerState)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346796)

Комментарий исходника

```
called by seamless travel when initializing a player on the other side - copy properties to the new PlayerState that should persist
```

<a id="sym-1303229"></a>

## APlayerState::GetLifetimeReplicatedProps

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 267 · prototype

```
void APlayerState::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346797)

<a id="sym-1303230"></a>

## APlayerState::DispatchOverrideWith

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 270 · prototype

```
void APlayerState::DispatchOverrideWith(APlayerState * PlayerState)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346766)

Комментарий исходника

```
calls OverrideWith and triggers OnOverrideWith for BP extension
```

<a id="sym-1303231"></a>

## APlayerState::DispatchCopyProperties

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 272 · prototype

```
void APlayerState::DispatchCopyProperties(APlayerState * PlayerState)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346767)

<a id="sym-1303232"></a>

## APlayerState::OverrideWith

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 276 · prototype

```
void APlayerState::OverrideWith(APlayerState * PlayerState)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346768)

<a id="sym-1303233"></a>

## APlayerState::CopyProperties

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 279 · prototype

```
void APlayerState::CopyProperties(APlayerState * PlayerState)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346769)

Комментарий исходника

```
Copy properties which need to be saved in inactive PlayerState
```

<a id="sym-1303234"></a>

## APlayerState::ReceiveOverrideWith

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 287 · prototype

```
void APlayerState::ReceiveOverrideWith(APlayerState * OldPlayerState)
```

Явное объявление · строки 287–287

```
287 Объявляет событие APlayerState::ReceiveOverrideWith для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1303235"></a>

## APlayerState::ReceiveCopyProperties

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 295 · prototype

```
void APlayerState::ReceiveCopyProperties(APlayerState * NewPlayerState)
```

Явное объявление · строки 295–295

```
295 Объявляет событие APlayerState::ReceiveCopyProperties для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1303236"></a>

## APlayerState::SetShouldUpdateReplicatedPing

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 298 · function

```
void APlayerState::SetShouldUpdateReplicatedPing(bool bInShouldUpdateReplicatedPing)
```

Выполняет присваивание bShouldUpdateReplicatedPing из bInShouldUpdateReplicatedPing. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 298–298

```
298 Записывает в bShouldUpdateReplicatedPing значение bInShouldUpdateReplicatedPing
```

<a id="sym-1303237"></a>

## APlayerState::HandleWelcomeMessage

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 301 · prototype

```
void APlayerState::HandleWelcomeMessage()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346790)

Комментарий исходника

```
called after receiving player name
```

<a id="sym-1303238"></a>

## APlayerState::HIDE_ACTOR_TRANSFORM_FUNCTIONS

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 305 · prototype

```
APlayerState::HIDE_ACTOR_TRANSFORM_FUNCTIONS()
```

[Одноимённые определения макроса](macros.md#macro-622)

Комментарий исходника

```
Hidden functions that don't make sense to use on this class.
```

<a id="sym-1303239"></a>

## APlayerState::GetScore

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 312 · function

```
float APlayerState::GetScore() const
```

AST · строки 312–315

```
314 Возвращает Score
```

<a id="sym-1303240"></a>

## APlayerState::SetScore

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 318 · prototype

```
void APlayerState::SetScore(const float NewScore)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346798)

Комментарий исходника

```
Sets the value of Score without causing other side effects to this instance.
```

<a id="sym-1303241"></a>

## APlayerState::GetPlayerId

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 322 · function

```
int32 APlayerState::GetPlayerId() const
```

AST · строки 322–325

```
324 Возвращает PlayerId
```

<a id="sym-1303242"></a>

## APlayerState::SetPlayerId

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 328 · prototype

```
void APlayerState::SetPlayerId(const int32 NewId)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346799)

Комментарий исходника

```
Sets the value of PlayerId without causing other side effects to this instance.
```

<a id="sym-1303243"></a>

## APlayerState::GetCompressedPing

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 332 · function

```
uint8 APlayerState::GetCompressedPing() const
```

AST · строки 332–335

```
334 Возвращает CompressedPing
```

<a id="sym-1303244"></a>

## APlayerState::SetCompressedPing

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 338 · prototype

```
void APlayerState::SetCompressedPing(const uint8 NewPing)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346800)

Комментарий исходника

```
Sets the value of CompressedPing without causing other side effects to this instance.
```

<a id="sym-1303245"></a>

## APlayerState::GetPingInMilliseconds

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 351 · prototype

```
float APlayerState::GetPingInMilliseconds() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346801)

Комментарий исходника

```
Returns the ping (in milliseconds)

Returns ExactPing if available (local players or when running on the server), and
the replicated CompressedPing (converted back to milliseconds) otherwise.

Note that replication of CompressedPing is controlled by bShouldUpdateReplicatedPing,
and if disabled then this will return 0 or a stale value on clients for player states
that aren't related to local players
```

<a id="sym-1303246"></a>

## APlayerState::IsSpectator

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 355 · function

```
bool APlayerState::IsSpectator() const
```

AST · строки 355–358

```
357 Возвращает bIsSpectator
```

<a id="sym-1303247"></a>

## APlayerState::SetIsSpectator

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 361 · prototype

```
void APlayerState::SetIsSpectator(const bool bNewSpectator)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346802)

Комментарий исходника

```
Sets the value of bIsSpectator without causing other side effects to this instance.
```

<a id="sym-1303248"></a>

## APlayerState::IsOnlyASpectator

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 365 · function

```
bool APlayerState::IsOnlyASpectator() const
```

AST · строки 365–368

```
367 Возвращает bOnlySpectator
```

<a id="sym-1303249"></a>

## APlayerState::SetIsOnlyASpectator

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 371 · prototype

```
void APlayerState::SetIsOnlyASpectator(const bool bNewSpectator)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346803)

Комментарий исходника

```
Sets the value of bOnlySpectator without causing other side effects to this instance.
```

<a id="sym-1303250"></a>

## APlayerState::IsABot

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 375 · function

```
bool APlayerState::IsABot() const
```

AST · строки 375–378

```
377 Возвращает bIsABot
```

<a id="sym-1303251"></a>

## APlayerState::SetIsABot

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 381 · prototype

```
void APlayerState::SetIsABot(const bool bNewIsABot)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346804)

Комментарий исходника

```
Sets the value of bIsABot without causing other side effects to this instance.
```

<a id="sym-1303252"></a>

## APlayerState::IsInactive

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 384 · function

```
bool APlayerState::IsInactive() const
```

AST · строки 384–387

```
386 Возвращает bIsInactive
```

<a id="sym-1303253"></a>

## APlayerState::SetIsInactive

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 390 · prototype

```
void APlayerState::SetIsInactive(const bool bNewInactive)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346805)

Комментарий исходника

```
Sets the value of bIsInactive without causing other side effects to this instance.
```

<a id="sym-1303254"></a>

## APlayerState::IsFromPreviousLevel

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 393 · function

```
bool APlayerState::IsFromPreviousLevel() const
```

AST · строки 393–396

```
395 Возвращает bFromPreviousLevel
```

<a id="sym-1303255"></a>

## APlayerState::SetIsFromPreviousLevel

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 399 · prototype

```
void APlayerState::SetIsFromPreviousLevel(const bool bNewFromPreviousLevel)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346806)

Комментарий исходника

```
Sets the value of bFromPreviousLevel without causing other side effects to this instance.
```

<a id="sym-1303256"></a>

## APlayerState::GetStartTime

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 402 · function

```
int32 APlayerState::GetStartTime() const
```

AST · строки 402–405

```
404 Возвращает StartTime
```

<a id="sym-1303257"></a>

## APlayerState::SetStartTime

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 408 · prototype

```
void APlayerState::SetStartTime(const int32 NewStartTime)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346807)

Комментарий исходника

```
Sets the value of StartTime without causing other side effects to this instance.
```

<a id="sym-1303258"></a>

## APlayerState::GetUniqueId

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 411 · function

```
const FUniqueNetIdRepl & APlayerState::GetUniqueId() const
```

Границы Ctags · строки 411–414

```
413 Возвращает UniqueId
```

<a id="sym-1303259"></a>

## APlayerState::BP_GetUniqueId

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 418 · prototype

```
FUniqueNetIdRepl APlayerState::BP_GetUniqueId() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346808)

Комментарий исходника

```
Gets the online unique id for a player. If a player is logged in this will be consistent across all clients and servers.
```

<a id="sym-1303260"></a>

## APlayerState::SetUniqueId

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 424 · prototype

```
void APlayerState::SetUniqueId(const FUniqueNetIdRepl & NewUniqueId)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346809)

Комментарий исходника

```
Associate an online unique id with this player
@param InUniqueId the unique id associated with this player
```

<a id="sym-1303261"></a>

## APlayerState::SetUniqueId

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 430 · prototype

```
void APlayerState::SetUniqueId(FUniqueNetIdRepl && NewUniqueId)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346810)

Комментарий исходника

```
Associate an online unique id with this player
@param InUniqueId the unique id associated with this player
```

<a id="sym-1303262"></a>

## APlayerState::OnSetUniqueId

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 433 · prototype

```
void APlayerState::OnSetUniqueId()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346811)

Комментарий исходника

```
Called on both the client and server when unique ID has been modified
```

<a id="sym-1303263"></a>

## FSetPlayerStatePawn::FSetPlayerStatePawn

Source/Runtime/Engine/Classes/GameFramework/PlayerState.h, строка 444 · function

```
FSetPlayerStatePawn::FSetPlayerStatePawn(APlayerState * PlayerState,APawn * Pawn)
```

AST · строки 444–449

```
446 Объявляет — APawn* OldPawn = PlayerState->PawnPrivate;
447 Вызывает PlayerState->SetPawnPrivate(Pawn)
448 Вызывает PlayerState->OnPawnSet.Broadcast(PlayerState, PlayerState->PawnPrivate, OldPawn)
```

<a id="sym-1303264"></a>

## UPrimitiveComponentUtilities::AddVisibilityOwner

Source/Runtime/Engine/Classes/GameFramework/PrimitiveComponentUtilities.h, строка 19 · prototype

```
UE_API void UPrimitiveComponentUtilities::AddVisibilityOwner(UPrimitiveComponent * Component,AActor * Owner)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327592)

Комментарий исходника

```
Adds an additional "owner" for visibility purposes, like OwnerNoSee or OnlyOwnerSee.
```

<a id="sym-1303265"></a>

## UPrimitiveComponentUtilities::AddVisibilityOwnerActor

Source/Runtime/Engine/Classes/GameFramework/PrimitiveComponentUtilities.h, строка 23 · prototype

```
UE_API void UPrimitiveComponentUtilities::AddVisibilityOwnerActor(AActor * Actor,AActor * Owner,bool bRecursivelyIncludeAttachedActors)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327593)

Комментарий исходника

```
Adds an additional "owner" for visibility purposes, like OwnerNoSee or OnlyOwnerSee.
```

<a id="sym-1303266"></a>

## UPrimitiveComponentUtilities::RemoveVisibilityOwner

Source/Runtime/Engine/Classes/GameFramework/PrimitiveComponentUtilities.h, строка 27 · prototype

```
UE_API void UPrimitiveComponentUtilities::RemoveVisibilityOwner(UPrimitiveComponent * Component,const AActor * Owner)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327595)

Комментарий исходника

```
Removes an actor previously added by AddVisibilityOwner.
```

<a id="sym-1303267"></a>

## UPrimitiveComponentUtilities::RemoveVisibilityOwnerActor

Source/Runtime/Engine/Classes/GameFramework/PrimitiveComponentUtilities.h, строка 31 · prototype

```
UE_API void UPrimitiveComponentUtilities::RemoveVisibilityOwnerActor(AActor * Actor,AActor * Owner,bool bRecursivelyIncludeAttachedActors)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327596)

Комментарий исходника

```
Removes an actor previously added by AddVisibilityOwner.
```

<a id="sym-1303268"></a>

## UPrimitiveComponentUtilities::ClearVisibilityOwners

Source/Runtime/Engine/Classes/GameFramework/PrimitiveComponentUtilities.h, строка 34 · prototype

```
UE_API void UPrimitiveComponentUtilities::ClearVisibilityOwners(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327598)

<a id="sym-1303269"></a>

## UPrimitiveComponentUtilities::SetOnlyVisibleToOwner

Source/Runtime/Engine/Classes/GameFramework/PrimitiveComponentUtilities.h, строка 38 · prototype

```
UE_API void UPrimitiveComponentUtilities::SetOnlyVisibleToOwner(AActor * Actor,bool bNewOnlyOwnerSee,bool bRecursivelyIncludeAttachedActors)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327600)

Комментарий исходника

```
Changes the value of bOnlyOwnerSee on each primitive component on the actor.
```

<a id="sym-1303270"></a>

## UPrimitiveComponentUtilities::GetVisibilityOwners

Source/Runtime/Engine/Classes/GameFramework/PrimitiveComponentUtilities.h, строка 40 · prototype

```
UE_API TArray<const AActor * > UPrimitiveComponentUtilities::GetVisibilityOwners(const UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327599)

<a id="sym-1303271"></a>

## UPrimitiveComponentUtilities::ForEachVisibilityOwner

Source/Runtime/Engine/Classes/GameFramework/PrimitiveComponentUtilities.h, строка 42 · prototype

```
UE_API void UPrimitiveComponentUtilities::ForEachVisibilityOwner(const UPrimitiveComponent * Component,TFunctionRef<void (TObjectPtr<const AActor>)> Func)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327602)

<a id="sym-1303272"></a>

## UPrimitiveComponentUtilities::ForEachActorPrimitiveComponent

Source/Runtime/Engine/Classes/GameFramework/PrimitiveComponentUtilities.h, строка 44 · prototype

```
UE_API void UPrimitiveComponentUtilities::ForEachActorPrimitiveComponent(AActor * Actor,TFunctionRef<void (TObjectPtr<UPrimitiveComponent>)> Func,bool bRecursivelyIncludeAttachedActors)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327603)

<a id="sym-1303273"></a>

## UProjectileMovementComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 27 · prototype

```
UProjectileMovementComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnProjectileBounceDelegate,const FHitResult &,ImpactResult,const FVector &,ImpactVelocity)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnProjectileBounceDelegate,const FHitResult &,ImpactResult,const FVector &,ImpactVelocity). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1303274"></a>

## UProjectileMovementComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 28 · prototype

```
UProjectileMovementComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnProjectileStopDelegate,const FHitResult &,ImpactResult)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnProjectileStopDelegate,const FHitResult &,ImpactResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1303275"></a>

## UProjectileMovementComponent::IsVelocityUnderSimulationThreshold

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 204 · function

```
bool UProjectileMovementComponent::IsVelocityUnderSimulationThreshold() const
```

AST · строки 204–204

```
204 Возвращает Velocity.SizeSquared() < FMath::Square(BounceVelocityStopSimulatingThreshold)
```

<a id="sym-1303276"></a>

## UProjectileMovementComponent::SetVelocityInLocalSpace

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 227 · prototype

```
void UProjectileMovementComponent::SetVelocityInLocalSpace(FVector NewVelocity)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321847)

Комментарий исходника

```
Sets the velocity to the new value, rotated into Actor space.
```

<a id="sym-1303277"></a>

## UProjectileMovementComponent::TickComponent

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 230 · prototype

```
void UProjectileMovementComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321844)

Комментарий исходника

```
Begin UActorComponent Interface
```

<a id="sym-1303278"></a>

## UProjectileMovementComponent::PostLoad

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 231 · prototype

```
void UProjectileMovementComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321841)

<a id="sym-1303279"></a>

## UProjectileMovementComponent::GetMaxSpeed

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 235 · function

```
float UProjectileMovementComponent::GetMaxSpeed() const
```

AST · строки 235–235

```
235 Возвращает MaxSpeed
```

<a id="sym-1303280"></a>

## UProjectileMovementComponent::InitializeComponent

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 236 · prototype

```
void UProjectileMovementComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321842)

<a id="sym-1303281"></a>

## UProjectileMovementComponent::UpdateTickRegistration

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 237 · prototype

```
void UProjectileMovementComponent::UpdateTickRegistration()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321843)

<a id="sym-1303282"></a>

## UProjectileMovementComponent::CheckStillInWorld

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 244 · prototype

```
bool UProjectileMovementComponent::CheckStillInWorld()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321860)

Комментарий исходника

```
This will check to see if the projectile is still in the world.  It will check things like
the KillZ, outside world bounds, etc. and handle the situation.
```

<a id="sym-1303283"></a>

## UProjectileMovementComponent::GetBuoyancy

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 247 · function

```
float UProjectileMovementComponent::GetBuoyancy() const
```

AST · строки 247–247

```
247 Возвращает Buoyancy
```

<a id="sym-1303284"></a>

## UProjectileMovementComponent::ShouldApplyGravity

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 249 · function

```
bool UProjectileMovementComponent::ShouldApplyGravity() const
```

AST · строки 249–249

```
249 Возвращает ProjectileGravityScale != 0.f
```

<a id="sym-1303285"></a>

## UProjectileMovementComponent::ComputeVelocity

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 259 · prototype

```
FVector UProjectileMovementComponent::ComputeVelocity(FVector InitialVelocity,float DeltaTime) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321848)

Комментарий исходника

```
Given an initial velocity and a time step, compute a new velocity.
Default implementation applies the result of ComputeAcceleration() to velocity.

@param  InitialVelocity Initial velocity.
@param  DeltaTime Time step of the update.
@return Velocity after DeltaTime time step.
```

<a id="sym-1303286"></a>

## UProjectileMovementComponent::StopSimulating

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 263 · prototype

```
void UProjectileMovementComponent::StopSimulating(const FHitResult & HitResult)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321856)

Комментарий исходника

```
Clears the reference to UpdatedComponent, fires stop event (OnProjectileStop), and stops ticking (if bAutoUpdateTickRegistration is true).
```

<a id="sym-1303287"></a>

## UProjectileMovementComponent::HasStoppedSimulation

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 265 · function

```
bool UProjectileMovementComponent::HasStoppedSimulation()
```

AST · строки 265–265

```
265 Возвращает (UpdatedComponent == nullptr) || (IsActive() == false)
```

<a id="sym-1303288"></a>

## UProjectileMovementComponent::GetSimulationTimeStep

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 277 · prototype

```
float UProjectileMovementComponent::GetSimulationTimeStep(float RemainingTime,int32 Iterations) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321862)

Комментарий исходника

```
Compute remaining time step given remaining time and current iterations.
The last iteration (limited by MaxSimulationIterations) always returns the remaining time, which may violate MaxSimulationTimeStep.

@param RemainingTime		Remaining time in the tick.
@param Iterations		Current iteration of the tick (starting at 1).
@return The remaining time step to use for the next sub-step of iteration.
@see MaxSimulationTimeStep, MaxSimulationIterations
@see ShouldUseSubStepping()
```

<a id="sym-1303289"></a>

## UProjectileMovementComponent::ShouldUseSubStepping

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 285 · prototype

```
bool UProjectileMovementComponent::ShouldUseSubStepping() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321861)

Комментарий исходника

```
Determine whether or not to use substepping in the projectile motion update.
If true, GetSimulationTimeStep() will be used to time-slice the update. If false, all remaining time will be used during the tick.
@return Whether or not to use substepping in the projectile motion update.
@see GetSimulationTimeStep()
```

<a id="sym-1303290"></a>

## UProjectileMovementComponent::SetInterpolatedComponent

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 320 · prototype

```
void UProjectileMovementComponent::SetInterpolatedComponent(USceneComponent * Component)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321863)

Комментарий исходника

```
Assigns the component that will be used for network interpolation/smoothing. It is expected that this is a component attached somewhere below the UpdatedComponent.
When network updates use MoveInterpolationTarget() to move the UpdatedComponent, the interpolated component's relative offset will be maintained and smoothed over
the course of future component ticks. The current relative location and rotation of the component is saved as the target offset for future interpolation.
@see MoveInterpolationTarget(), bInterpMovement, bInterpRotation
```

<a id="sym-1303291"></a>

## UProjectileMovementComponent::GetInterpolatedComponent

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 325 · prototype

```
USceneComponent * UProjectileMovementComponent::GetInterpolatedComponent() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321864)

Комментарий исходника

```
Returns the component used for network interpolation.
```

<a id="sym-1303292"></a>

## UProjectileMovementComponent::MoveInterpolationTarget

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 332 · prototype

```
void UProjectileMovementComponent::MoveInterpolationTarget(const FVector & NewLocation,const FRotator & NewRotation)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321865)

Комментарий исходника

```
Moves the UpdatedComponent, which is also the interpolation target for the interpolated component. If there is not interpolated component, this simply moves UpdatedComponent.
Use this typically from PostNetReceiveLocationAndRotation() or similar from an Actor.
```

<a id="sym-1303293"></a>

## UProjectileMovementComponent::ResetInterpolation

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 338 · prototype

```
void UProjectileMovementComponent::ResetInterpolation()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321866)

Комментарий исходника

```
Resets interpolation so that interpolated component snaps back to the initial location/rotation without any additional offsets.
```

<a id="sym-1303294"></a>

## UProjectileMovementComponent::IsInterpolationComplete

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 397 · function

```
bool UProjectileMovementComponent::IsInterpolationComplete() const
```

AST · строки 397–397

```
397 Возвращает bInterpolationComplete || !bInterpMovement
```

<a id="sym-1303295"></a>

## UProjectileMovementComponent::UpdateThrottleInterpolation

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 405 · prototype

```
bool UProjectileMovementComponent::UpdateThrottleInterpolation(float DeltaTime,USceneComponent * InterpComponent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321868)

Комментарий исходника

```
Update interpolation throttling for this frame. Uses ComputeThrottleInterpolationMaxFrames() to determine the number of frames to allow to be skipped.
@return true if throttled this frame, false if there should be an update.
```

<a id="sym-1303296"></a>

## UProjectileMovementComponent::ComputeThrottleInterpolationMaxFrames

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 412 · prototype

```
int32 UProjectileMovementComponent::ComputeThrottleInterpolationMaxFrames(float DeltaTime,USceneComponent * InterpComponent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321869)

Комментарий исходника

```
Determine the number of frames to allow to skip when interpolating. Returning 0 means not to allow throttling.
Default implementation chooses between ThrottleInterpolationThresholdNotRenderedShortTime and ThrottleInterpolationThresholdNotRenderedLongTime based on WasRecentlyRendered(),
extend or override this for custom behavior.
```

<a id="sym-1303297"></a>

## UProjectileMovementComponent::ResetThrottleInterpolation

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 417 · prototype

```
void UProjectileMovementComponent::ResetThrottleInterpolation(float DeltaTime)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321870)

Комментарий исходника

```
Custom hook to reset throttle interpolation tracking when it was throttling previously.
```

<a id="sym-1303298"></a>

## UProjectileMovementComponent::HandleBlockingHit

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 441 · prototype

```
EHandleBlockingHitResult UProjectileMovementComponent::HandleBlockingHit(const FHitResult & Hit,float TimeTick,const FVector & MoveDelta,float & SubTickTimeRemaining)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321857)

Комментарий исходника

```
Handle blocking hit during simulation update. Checks that simulation remains valid after collision.
If simulating then calls HandleImpact(), and returns EHandleHitWallResult::Deflect by default to enable multi-bounce and sliding support through HandleDeflection().
If no longer simulating then returns EHandleHitWallResult::Abort, which aborts attempts at further simulation.

@param  Hit						Blocking hit that occurred.
@param  TimeTick					Time delta of last move that resulted in the blocking hit.
@param  MoveDelta				Movement delta for the current sub-step.
@param  SubTickTimeRemaining		How much time to continue simulating in the current sub-step, which may change as a result of this function.
								Initial default value is: TimeTick * (1.f - Hit.Time)
@return Result indicating how simulation should proceed.
@see EHandleHitWallResult, HandleImpact()
```

<a id="sym-1303299"></a>

## UProjectileMovementComponent::HandleImpact

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 448 · prototype

```
void UProjectileMovementComponent::HandleImpact(const FHitResult & Hit,float TimeSlice=0.f,const FVector & MoveDelta=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321859)

Комментарий исходника

```
Applies bounce logic if enabled to affect velocity upon impact (using ComputeBounceResult()),
or stops the projectile if bounces are not enabled or velocity is below BounceVelocityStopSimulatingThreshold.
Triggers applicable events (OnProjectileBounce).
```

<a id="sym-1303300"></a>

## UProjectileMovementComponent::HandleDeflection

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 461 · prototype

```
bool UProjectileMovementComponent::HandleDeflection(FHitResult & Hit,const FVector & OldVelocity,const uint32 NumBounces,float & SubTickTimeRemaining)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321845)

Комментарий исходника

```
Handle a blocking hit after HandleBlockingHit() returns a result indicating that deflection occured.
Default implementation increments NumBounces, checks conditions that could indicate a slide, and calls HandleSliding() if necessary.

@param  Hit					Blocking hit that occurred. May be changed to indicate the last hit result of further movement.
@param  OldVelocity			Velocity at the start of the simulation update sub-step. Current Velocity may differ (as a result of a bounce).
@param  NumBounces			Number of bounces that have occurred thus far in the tick.
@param  SubTickTimeRemaining	Time remaining in the simulation sub-step. May be changed to indicate change to remaining time.
@return True if simulation of the projectile should continue, false otherwise.
@see HandleSliding()
```

<a id="sym-1303301"></a>

## UProjectileMovementComponent::HandleSliding

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 471 · prototype

```
bool UProjectileMovementComponent::HandleSliding(FHitResult & Hit,float & SubTickTimeRemaining)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321846)

Комментарий исходника

```
Handle case where projectile is sliding along a surface.
Velocity will be parallel to the impact surface upon entry to this method.

@param  InitialHit				Hit result of impact causing slide. May be modified by this function to reflect any subsequent movement.
@param  SubTickTimeRemaining		Time remaining in the tick. This function may update this time with any reduction to the simulation time requested.
@return True if simulation of the projectile should continue, false otherwise.
```

<a id="sym-1303302"></a>

## UProjectileMovementComponent::ComputeBounceResult

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 474 · prototype

```
FVector UProjectileMovementComponent::ComputeBounceResult(const FHitResult & Hit,float TimeSlice,const FVector & MoveDelta)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321858)

Комментарий исходника

```
Computes result of a bounce and returns the new velocity.
```

<a id="sym-1303303"></a>

## UProjectileMovementComponent::LimitVelocity

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 480 · prototype

```
FVector UProjectileMovementComponent::LimitVelocity(FVector NewVelocity) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321849)

Комментарий исходника

```
Don't allow velocity magnitude to exceed MaxSpeed, if MaxSpeed is non-zero.
```

<a id="sym-1303304"></a>

## UProjectileMovementComponent::ComputeMoveDelta

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 483 · prototype

```
FVector UProjectileMovementComponent::ComputeMoveDelta(const FVector & InVelocity,float DeltaTime) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321850)

Комментарий исходника

```
Compute the distance we should move in the given time, at a given a velocity.
```

<a id="sym-1303305"></a>

## UProjectileMovementComponent::ComputeAcceleration

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 486 · prototype

```
FVector UProjectileMovementComponent::ComputeAcceleration(const FVector & InVelocity,float DeltaTime) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321851)

Комментарий исходника

```
Compute the acceleration that will be applied
```

<a id="sym-1303306"></a>

## UProjectileMovementComponent::ComputeHomingAcceleration

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 489 · prototype

```
FVector UProjectileMovementComponent::ComputeHomingAcceleration(const FVector & InVelocity,float DeltaTime) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321852)

Комментарий исходника

```
Allow the projectile to track towards its homing target.
```

<a id="sym-1303307"></a>

## UProjectileMovementComponent::AddForce

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 492 · prototype

```
void UProjectileMovementComponent::AddForce(FVector Force)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321853)

Комментарий исходника

```
Adds a force which is accumulated until next tick, used by ComputeAcceleration() to affect Velocity.
```

<a id="sym-1303308"></a>

## UProjectileMovementComponent::GetPendingForce

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 495 · function

```
FVector UProjectileMovementComponent::GetPendingForce() const
```

AST · строки 495–495

```
495 Возвращает PendingForce
```

<a id="sym-1303309"></a>

## UProjectileMovementComponent::ClearPendingForce

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 498 · prototype

```
void UProjectileMovementComponent::ClearPendingForce(bool bClearImmediateForce=false)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321854)

Комментарий исходника

```
Clears any pending forces from AddForce(). If bClearImmediateForce is true, clears any force being processed during this update as well.
```

<a id="sym-1303310"></a>

## UProjectileMovementComponent::TickInterpolation

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 506 · prototype

```
void UProjectileMovementComponent::TickInterpolation(float DeltaTime)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321867)

<a id="sym-1303311"></a>

## UProjectileMovementComponent::GetGravityZ

Source/Runtime/Engine/Classes/GameFramework/ProjectileMovementComponent.h, строка 521 · prototype

```
float UProjectileMovementComponent::GetGravityZ() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321855)

Комментарий исходника

```
Compute gravity effect given current physics volume, projectile gravity scale, etc.
```

<a id="sym-1303312"></a>

## RootMotionSourceDebug::PrintOnScreen

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 24 · prototype

```
void RootMotionSourceDebug::PrintOnScreen(const ACharacter & InCharacter,const FString & InString)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327604)

<a id="sym-1303313"></a>

## RootMotionSourceDebug::PrintOnScreenServerMsg

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 25 · prototype

```
void RootMotionSourceDebug::PrintOnScreenServerMsg(const FString & InString)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327605)

<a id="sym-1303314"></a>

## FRootMotionServerToLocalIDMapping::FRootMotionServerToLocalIDMapping

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 84 · prototype

```
FRootMotionServerToLocalIDMapping::FRootMotionServerToLocalIDMapping()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327608)

<a id="sym-1303315"></a>

## FRootMotionServerToLocalIDMapping::IsStillValid

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 91 · prototype

```
bool FRootMotionServerToLocalIDMapping::IsStillValid(float CurrentTimeStamp)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327609)

Комментарий исходника

```
Given CurrentTimeStamp, returns whether this mapping is still valid (has expired yet)
```

<a id="sym-1303316"></a>

## FRootMotionSourceStatus::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 101 · prototype

```
FRootMotionSourceStatus::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1303317"></a>

## FRootMotionSourceStatus::FRootMotionSourceStatus

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 106 · prototype

```
FRootMotionSourceStatus::FRootMotionSourceStatus()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327610)

<a id="sym-1303318"></a>

## FRootMotionSourceStatus::Clear

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 108 · prototype

```
void FRootMotionSourceStatus::Clear()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327611)

<a id="sym-1303319"></a>

## FRootMotionSourceStatus::SetFlag

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 110 · prototype

```
void FRootMotionSourceStatus::SetFlag(ERootMotionSourceStatusFlags Flag)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327612)

<a id="sym-1303320"></a>

## FRootMotionSourceStatus::UnSetFlag

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 111 · prototype

```
void FRootMotionSourceStatus::UnSetFlag(ERootMotionSourceStatusFlags Flag)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327613)

<a id="sym-1303321"></a>

## FRootMotionSourceStatus::HasFlag

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 112 · prototype

```
bool FRootMotionSourceStatus::HasFlag(ERootMotionSourceStatusFlags Flag) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327614)

<a id="sym-1303322"></a>

## FRootMotionSourceSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 122 · prototype

```
FRootMotionSourceSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1303323"></a>

## FRootMotionSourceSettings::FRootMotionSourceSettings

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 127 · prototype

```
FRootMotionSourceSettings::FRootMotionSourceSettings()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327615)

<a id="sym-1303324"></a>

## FRootMotionSourceSettings::Clear

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 129 · prototype

```
void FRootMotionSourceSettings::Clear()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327616)

<a id="sym-1303325"></a>

## FRootMotionSourceSettings::SetFlag

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 131 · prototype

```
void FRootMotionSourceSettings::SetFlag(ERootMotionSourceSettingsFlags Flag)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327617)

<a id="sym-1303326"></a>

## FRootMotionSourceSettings::UnSetFlag

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 132 · prototype

```
void FRootMotionSourceSettings::UnSetFlag(ERootMotionSourceSettingsFlags Flag)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327618)

<a id="sym-1303327"></a>

## FRootMotionSourceSettings::HasFlag

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 133 · prototype

```
bool FRootMotionSourceSettings::HasFlag(ERootMotionSourceSettingsFlags Flag) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327619)

<a id="sym-1303328"></a>

## FRootMotionSourceSettings::operator +=

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 136 · prototype

```
FRootMotionSourceSettings & FRootMotionSourceSettings::operator +=(const FRootMotionSourceSettings & Other)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327620)

Комментарий исходника

```
Accumulate settings with one another
```

<a id="sym-1303329"></a>

## FRootMotionFinishVelocitySettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 156 · prototype

```
FRootMotionFinishVelocitySettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1303330"></a>

## FRootMotionFinishVelocitySettings::FRootMotionFinishVelocitySettings

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 170 · function

```
FRootMotionFinishVelocitySettings::FRootMotionFinishVelocitySettings()
```

AST · строки 170–174

```
171 Инициализирует — : Mode(ERootMotionFinishVelocityMode::MaintainLastRootMotionVelocity) , ClampVelocity(0.f) , SetVelocity(FVector::ZeroVector)
174 Пустое тело функции.
```

<a id="sym-1303331"></a>

## FRootMotionSourceFixLayout::~FRootMotionSourceFixLayout

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 180 · prototype

```
FRootMotionSourceFixLayout::~FRootMotionSourceFixLayout()
```

Явное объявление · строки 180–180

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1303332"></a>

## FRootMotionSource::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 228 · prototype

```
FRootMotionSource::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1303333"></a>

## FRootMotionSource::FRootMotionSource

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 306 · prototype

```
FRootMotionSource::FRootMotionSource()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327621)

<a id="sym-1303334"></a>

## FRootMotionSource::~FRootMotionSource

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 308 · prototype

```
FRootMotionSource::~FRootMotionSource()
```

Явное объявление · строки 308–308

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1303335"></a>

## FRootMotionSource::GetTime

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 311 · prototype

```
float FRootMotionSource::GetTime() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327622)

Комментарий исходника

```
@return the CurrentTime - amount of time elapsed so far for this source
```

<a id="sym-1303336"></a>

## FRootMotionSource::GetStartTime

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 314 · prototype

```
float FRootMotionSource::GetStartTime() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327623)

Комментарий исходника

```
@return the StartTime - time this source should start (in character movement client time)
```

<a id="sym-1303337"></a>

## FRootMotionSource::IsStartTimeValid

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 317 · prototype

```
bool FRootMotionSource::IsStartTimeValid() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327624)

Комментарий исходника

```
@return whether the start time has been set
```

<a id="sym-1303338"></a>

## FRootMotionSource::GetDuration

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 320 · prototype

```
float FRootMotionSource::GetDuration() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327625)

Комментарий исходника

```
@return the Duration - the length of this root motion - < 0 for infinite (to be removed manually)
```

<a id="sym-1303339"></a>

## FRootMotionSource::IsTimeOutEnabled

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 323 · prototype

```
bool FRootMotionSource::IsTimeOutEnabled() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327626)

Комментарий исходника

```
@return whether this source will be removed when CurrentTime reaches Duration
```

<a id="sym-1303340"></a>

## FRootMotionSource::Clone

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 326 · prototype

```
FRootMotionSource * FRootMotionSource::Clone() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327627)

Комментарий исходника

```
@return newly allocated copy of this FRootMotionSource. Must be overridden by child classes.
```

<a id="sym-1303341"></a>

## FRootMotionSource::Matches

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 350 · prototype

```
bool FRootMotionSource::Matches(const FRootMotionSource * Other) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327629)

Комментарий исходника

```
@return Whether this is the same RootMotionSource as Other. 
 This is used for networking when clients receive RootMotionSource data from the server and need
 to decide which local RootMotionSource to compare and apply the corrections to.
 This is required due to RootMotionSources in general being added independently on server and
 clients, not needing to know about each other by default.
 
 For well-networked RootMotionSources, any given FRootMotionSource child class could implement
 their own unique ID and simply use that in the Matches check. This "heuristic-style" default
 was chosen to simplify addition of new RootMotionSources, and assumes that in a networked setting
 a given RootMotionSource won't be applied many times in a given frame by the same instigator
 to the same target with the exact same parameters.

 Guaranteed uniqueness would also require a strict application order ("RootMotionSources can only
 be added on Authority") or a prediction-based setup ("Apply on Autonomous and Simulated predictively,
 then apply on Authority and confirm, and if Authority doesn't confirm remove them"). We avoid
 that synchronization complexity for now.

 See UCharacterMovementComponent::ConvertRootMotionServerIDsToLocalIDs

 Should be overridden by child classes, as default implementation only contains basic equivalency checks
```

<a id="sym-1303342"></a>

## FRootMotionSource::MatchesAndHasSameState

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 353 · prototype

```
bool FRootMotionSource::MatchesAndHasSameState(const FRootMotionSource * Other) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327630)

Комментарий исходника

```
Checks that it Matches() and has the same state (time, track position, etc.)
```

<a id="sym-1303343"></a>

## FRootMotionSource::UpdateStateFrom

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 364 · prototype

```
bool FRootMotionSource::UpdateStateFrom(const FRootMotionSource * SourceToTakeStateFrom,bool bMarkForSimulatedCatchup=false)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327631)

Комментарий исходника

```
Mainly for server correction purposes - update this Source's state from
 another's, usually the authoritative state from the server's version of the Source
 @param bMarkForSimulatedCatchup sets the source for needing to "catch up" to current state next Prepare
 @return Whether the update was sucessful or not. Note that failure to update
         denotes a complete failure, and the Source will then be marked for removal.
         We need to remove since we don't have a way of reverting partial updates
         depending on where the update failed.
```

<a id="sym-1303344"></a>

## FRootMotionSource::IsActive

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 367 · prototype

```
bool FRootMotionSource::IsActive() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327628)

Комментарий исходника

```
True when this RootMotionSource should be affecting root motion
```

<a id="sym-1303345"></a>

## FRootMotionSource::SetTime

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 370 · prototype

```
void FRootMotionSource::SetTime(float NewTime)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327632)

Комментарий исходника

```
Set the CurrentTime of this source. Use this setter so that sources based on duration can get correctly marked for end
```

<a id="sym-1303346"></a>

## FRootMotionSource::CheckTimeOut

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 373 · prototype

```
void FRootMotionSource::CheckTimeOut()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327633)

Комментарий исходника

```
Checks if this source has timed out and marks for removal if necessary
```

<a id="sym-1303347"></a>

## FRootMotionSource::PrepareRootMotion

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 391 · prototype

```
void FRootMotionSource::PrepareRootMotion(float SimulationTime,float MovementTickTime,const ACharacter & Character,const UCharacterMovementComponent & MoveComponent)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327634)

Комментарий исходника

```
Generates the RootMotion for this Source, can be used for both "live" generation
or for playback (client prediction correction, simulated proxies, etc.)

Examples:
	- Animation RootMotionSources use Time as track time into AnimMontage and
	  extract the root motion from AnimMontage chunk of time (Position,Position+DeltaTime)
	- ConstantForce source uses Time as the time into the application
	  so if its duration ends halfway through the frame it knows how much root
	  motion it should have applied
	- Spline/curve-based sources use Time for knowing where on spline/curve to extract
	  from
@param SimulationTime How far forward in time to simulate root motion
@param MovementTickTime How much time the movement is going to take that this is being prepared for
```

<a id="sym-1303348"></a>

## FRootMotionSource::NetSerialize

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 398 · prototype

```
bool FRootMotionSource::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327635)

<a id="sym-1303349"></a>

## FRootMotionSource::GetScriptStruct

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 400 · prototype

```
UScriptStruct * FRootMotionSource::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327636)

<a id="sym-1303350"></a>

## FRootMotionSource::ToSimpleString

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 402 · prototype

```
FString FRootMotionSource::ToSimpleString() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327637)

<a id="sym-1303351"></a>

## FRootMotionSource::AddReferencedObjects

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 404 · function

```
void FRootMotionSource::AddReferencedObjects(class FReferenceCollector & Collector)
```

AST · строки 404–404

```
404 Пустое тело функции.
```

<a id="sym-1303352"></a>

## FRootMotionSource_ConstantForce::FRootMotionSource_ConstantForce

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 423 · prototype

```
GENERATED_USTRUCT_BODY () FRootMotionSource_ConstantForce::FRootMotionSource_ConstantForce()
```

Реализация для этой записи пока не установлена.

<a id="sym-1303353"></a>

## FRootMotionSource_ConstantForce::~FRootMotionSource_ConstantForce

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 425 · prototype

```
FRootMotionSource_ConstantForce::~FRootMotionSource_ConstantForce()
```

Явное объявление · строки 425–425

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1303354"></a>

## FRootMotionSource_ConstantForce::Clone

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 433 · prototype

```
FRootMotionSource * FRootMotionSource_ConstantForce::Clone() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327639)

<a id="sym-1303355"></a>

## FRootMotionSource_ConstantForce::Matches

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 435 · prototype

```
bool FRootMotionSource_ConstantForce::Matches(const FRootMotionSource * Other) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327640)

<a id="sym-1303356"></a>

## FRootMotionSource_ConstantForce::MatchesAndHasSameState

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 437 · prototype

```
bool FRootMotionSource_ConstantForce::MatchesAndHasSameState(const FRootMotionSource * Other) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327641)

<a id="sym-1303357"></a>

## FRootMotionSource_ConstantForce::UpdateStateFrom

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 439 · prototype

```
bool FRootMotionSource_ConstantForce::UpdateStateFrom(const FRootMotionSource * SourceToTakeStateFrom,bool bMarkForSimulatedCatchup=false)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327642)

<a id="sym-1303358"></a>

## FRootMotionSource_ConstantForce::PrepareRootMotion

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 441 · prototype

```
void FRootMotionSource_ConstantForce::PrepareRootMotion(float SimulationTime,float MovementTickTime,const ACharacter & Character,const UCharacterMovementComponent & MoveComponent)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327643)

<a id="sym-1303359"></a>

## FRootMotionSource_ConstantForce::NetSerialize

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 448 · prototype

```
bool FRootMotionSource_ConstantForce::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327644)

<a id="sym-1303360"></a>

## FRootMotionSource_ConstantForce::GetScriptStruct

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 450 · prototype

```
UScriptStruct * FRootMotionSource_ConstantForce::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327645)

<a id="sym-1303361"></a>

## FRootMotionSource_ConstantForce::ToSimpleString

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 452 · prototype

```
FString FRootMotionSource_ConstantForce::ToSimpleString() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327646)

<a id="sym-1303362"></a>

## FRootMotionSource_ConstantForce::AddReferencedObjects

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 454 · prototype

```
void FRootMotionSource_ConstantForce::AddReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327647)

<a id="sym-1303363"></a>

## FRootMotionSource_RadialForce::FRootMotionSource_RadialForce

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 474 · prototype

```
GENERATED_USTRUCT_BODY () FRootMotionSource_RadialForce::FRootMotionSource_RadialForce()
```

Реализация для этой записи пока не установлена.

<a id="sym-1303364"></a>

## FRootMotionSource_RadialForce::~FRootMotionSource_RadialForce

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 476 · prototype

```
FRootMotionSource_RadialForce::~FRootMotionSource_RadialForce()
```

Явное объявление · строки 476–476

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1303365"></a>

## FRootMotionSource_RadialForce::Clone

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 508 · prototype

```
FRootMotionSource * FRootMotionSource_RadialForce::Clone() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327649)

<a id="sym-1303366"></a>

## FRootMotionSource_RadialForce::Matches

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 510 · prototype

```
bool FRootMotionSource_RadialForce::Matches(const FRootMotionSource * Other) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327650)

<a id="sym-1303367"></a>

## FRootMotionSource_RadialForce::MatchesAndHasSameState

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 512 · prototype

```
bool FRootMotionSource_RadialForce::MatchesAndHasSameState(const FRootMotionSource * Other) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327651)

<a id="sym-1303368"></a>

## FRootMotionSource_RadialForce::UpdateStateFrom

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 514 · prototype

```
bool FRootMotionSource_RadialForce::UpdateStateFrom(const FRootMotionSource * SourceToTakeStateFrom,bool bMarkForSimulatedCatchup=false)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327652)

<a id="sym-1303369"></a>

## FRootMotionSource_RadialForce::PrepareRootMotion

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 516 · prototype

```
void FRootMotionSource_RadialForce::PrepareRootMotion(float SimulationTime,float MovementTickTime,const ACharacter & Character,const UCharacterMovementComponent & MoveComponent)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327653)

<a id="sym-1303370"></a>

## FRootMotionSource_RadialForce::NetSerialize

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 523 · prototype

```
bool FRootMotionSource_RadialForce::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327654)

<a id="sym-1303371"></a>

## FRootMotionSource_RadialForce::GetScriptStruct

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 525 · prototype

```
UScriptStruct * FRootMotionSource_RadialForce::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327655)

<a id="sym-1303372"></a>

## FRootMotionSource_RadialForce::ToSimpleString

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 527 · prototype

```
FString FRootMotionSource_RadialForce::ToSimpleString() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327656)

<a id="sym-1303373"></a>

## FRootMotionSource_RadialForce::AddReferencedObjects

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 529 · prototype

```
void FRootMotionSource_RadialForce::AddReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327657)

<a id="sym-1303374"></a>

## FRootMotionSource_MoveToForce::FRootMotionSource_MoveToForce

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 549 · prototype

```
GENERATED_USTRUCT_BODY () FRootMotionSource_MoveToForce::FRootMotionSource_MoveToForce()
```

Реализация для этой записи пока не установлена.

<a id="sym-1303375"></a>

## FRootMotionSource_MoveToForce::~FRootMotionSource_MoveToForce

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 551 · prototype

```
FRootMotionSource_MoveToForce::~FRootMotionSource_MoveToForce()
```

Явное объявление · строки 551–551

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1303376"></a>

## FRootMotionSource_MoveToForce::GetPathOffsetInWorldSpace

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 565 · prototype

```
FVector FRootMotionSource_MoveToForce::GetPathOffsetInWorldSpace(const float MoveFraction) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327664)

<a id="sym-1303377"></a>

## FRootMotionSource_MoveToForce::Clone

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 567 · prototype

```
FRootMotionSource * FRootMotionSource_MoveToForce::Clone() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327659)

<a id="sym-1303378"></a>

## FRootMotionSource_MoveToForce::Matches

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 569 · prototype

```
bool FRootMotionSource_MoveToForce::Matches(const FRootMotionSource * Other) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327660)

<a id="sym-1303379"></a>

## FRootMotionSource_MoveToForce::MatchesAndHasSameState

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 571 · prototype

```
bool FRootMotionSource_MoveToForce::MatchesAndHasSameState(const FRootMotionSource * Other) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327661)

<a id="sym-1303380"></a>

## FRootMotionSource_MoveToForce::UpdateStateFrom

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 573 · prototype

```
bool FRootMotionSource_MoveToForce::UpdateStateFrom(const FRootMotionSource * SourceToTakeStateFrom,bool bMarkForSimulatedCatchup=false)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327662)

<a id="sym-1303381"></a>

## FRootMotionSource_MoveToForce::SetTime

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 575 · prototype

```
void FRootMotionSource_MoveToForce::SetTime(float NewTime)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327663)

<a id="sym-1303382"></a>

## FRootMotionSource_MoveToForce::PrepareRootMotion

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 577 · prototype

```
void FRootMotionSource_MoveToForce::PrepareRootMotion(float SimulationTime,float MovementTickTime,const ACharacter & Character,const UCharacterMovementComponent & MoveComponent)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327665)

<a id="sym-1303383"></a>

## FRootMotionSource_MoveToForce::NetSerialize

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 584 · prototype

```
bool FRootMotionSource_MoveToForce::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327666)

<a id="sym-1303384"></a>

## FRootMotionSource_MoveToForce::GetScriptStruct

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 586 · prototype

```
UScriptStruct * FRootMotionSource_MoveToForce::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327667)

<a id="sym-1303385"></a>

## FRootMotionSource_MoveToForce::ToSimpleString

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 588 · prototype

```
FString FRootMotionSource_MoveToForce::ToSimpleString() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327668)

<a id="sym-1303386"></a>

## FRootMotionSource_MoveToForce::AddReferencedObjects

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 590 · prototype

```
void FRootMotionSource_MoveToForce::AddReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327669)

<a id="sym-1303387"></a>

## FRootMotionSource_MoveToDynamicForce::FRootMotionSource_MoveToDynamicForce

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 613 · prototype

```
GENERATED_USTRUCT_BODY () FRootMotionSource_MoveToDynamicForce::FRootMotionSource_MoveToDynamicForce()
```

Реализация для этой записи пока не установлена.

<a id="sym-1303388"></a>

## FRootMotionSource_MoveToDynamicForce::~FRootMotionSource_MoveToDynamicForce

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 615 · prototype

```
FRootMotionSource_MoveToDynamicForce::~FRootMotionSource_MoveToDynamicForce()
```

Явное объявление · строки 615–615

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1303389"></a>

## FRootMotionSource_MoveToDynamicForce::SetTargetLocation

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 636 · prototype

```
void FRootMotionSource_MoveToDynamicForce::SetTargetLocation(FVector NewTargetLocation)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327671)

<a id="sym-1303390"></a>

## FRootMotionSource_MoveToDynamicForce::GetPathOffsetInWorldSpace

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 638 · prototype

```
FVector FRootMotionSource_MoveToDynamicForce::GetPathOffsetInWorldSpace(const float MoveFraction) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327677)

<a id="sym-1303391"></a>

## FRootMotionSource_MoveToDynamicForce::Clone

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 640 · prototype

```
FRootMotionSource * FRootMotionSource_MoveToDynamicForce::Clone() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327672)

<a id="sym-1303392"></a>

## FRootMotionSource_MoveToDynamicForce::Matches

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 642 · prototype

```
bool FRootMotionSource_MoveToDynamicForce::Matches(const FRootMotionSource * Other) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327673)

<a id="sym-1303393"></a>

## FRootMotionSource_MoveToDynamicForce::MatchesAndHasSameState

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 644 · prototype

```
bool FRootMotionSource_MoveToDynamicForce::MatchesAndHasSameState(const FRootMotionSource * Other) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327674)

<a id="sym-1303394"></a>

## FRootMotionSource_MoveToDynamicForce::UpdateStateFrom

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 646 · prototype

```
bool FRootMotionSource_MoveToDynamicForce::UpdateStateFrom(const FRootMotionSource * SourceToTakeStateFrom,bool bMarkForSimulatedCatchup=false)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327675)

<a id="sym-1303395"></a>

## FRootMotionSource_MoveToDynamicForce::SetTime

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 648 · prototype

```
void FRootMotionSource_MoveToDynamicForce::SetTime(float NewTime)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327676)

<a id="sym-1303396"></a>

## FRootMotionSource_MoveToDynamicForce::PrepareRootMotion

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 650 · prototype

```
void FRootMotionSource_MoveToDynamicForce::PrepareRootMotion(float SimulationTime,float MovementTickTime,const ACharacter & Character,const UCharacterMovementComponent & MoveComponent)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327678)

<a id="sym-1303397"></a>

## FRootMotionSource_MoveToDynamicForce::NetSerialize

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 657 · prototype

```
bool FRootMotionSource_MoveToDynamicForce::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327679)

<a id="sym-1303398"></a>

## FRootMotionSource_MoveToDynamicForce::GetScriptStruct

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 659 · prototype

```
UScriptStruct * FRootMotionSource_MoveToDynamicForce::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327680)

<a id="sym-1303399"></a>

## FRootMotionSource_MoveToDynamicForce::ToSimpleString

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 661 · prototype

```
FString FRootMotionSource_MoveToDynamicForce::ToSimpleString() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327681)

<a id="sym-1303400"></a>

## FRootMotionSource_MoveToDynamicForce::AddReferencedObjects

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 663 · prototype

```
void FRootMotionSource_MoveToDynamicForce::AddReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327682)

<a id="sym-1303401"></a>

## FRootMotionSource_JumpForce::FRootMotionSource_JumpForce

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 683 · prototype

```
GENERATED_USTRUCT_BODY () FRootMotionSource_JumpForce::FRootMotionSource_JumpForce()
```

Реализация для этой записи пока не установлена.

<a id="sym-1303402"></a>

## FRootMotionSource_JumpForce::~FRootMotionSource_JumpForce

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 685 · prototype

```
FRootMotionSource_JumpForce::~FRootMotionSource_JumpForce()
```

Явное объявление · строки 685–685

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1303403"></a>

## FRootMotionSource_JumpForce::GetPathOffset

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 707 · prototype

```
FVector FRootMotionSource_JumpForce::GetPathOffset(float MoveFraction) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327689)

<a id="sym-1303404"></a>

## FRootMotionSource_JumpForce::GetRelativeLocation

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 709 · prototype

```
FVector FRootMotionSource_JumpForce::GetRelativeLocation(float MoveFraction) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327690)

<a id="sym-1303405"></a>

## FRootMotionSource_JumpForce::IsTimeOutEnabled

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 711 · prototype

```
bool FRootMotionSource_JumpForce::IsTimeOutEnabled() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327684)

<a id="sym-1303406"></a>

## FRootMotionSource_JumpForce::Clone

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 713 · prototype

```
FRootMotionSource * FRootMotionSource_JumpForce::Clone() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327685)

<a id="sym-1303407"></a>

## FRootMotionSource_JumpForce::Matches

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 715 · prototype

```
bool FRootMotionSource_JumpForce::Matches(const FRootMotionSource * Other) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327686)

<a id="sym-1303408"></a>

## FRootMotionSource_JumpForce::MatchesAndHasSameState

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 717 · prototype

```
bool FRootMotionSource_JumpForce::MatchesAndHasSameState(const FRootMotionSource * Other) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327687)

<a id="sym-1303409"></a>

## FRootMotionSource_JumpForce::UpdateStateFrom

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 719 · prototype

```
bool FRootMotionSource_JumpForce::UpdateStateFrom(const FRootMotionSource * SourceToTakeStateFrom,bool bMarkForSimulatedCatchup=false)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327688)

<a id="sym-1303410"></a>

## FRootMotionSource_JumpForce::PrepareRootMotion

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 721 · prototype

```
void FRootMotionSource_JumpForce::PrepareRootMotion(float SimulationTime,float MovementTickTime,const ACharacter & Character,const UCharacterMovementComponent & MoveComponent)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327691)

<a id="sym-1303411"></a>

## FRootMotionSource_JumpForce::NetSerialize

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 728 · prototype

```
bool FRootMotionSource_JumpForce::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327692)

<a id="sym-1303412"></a>

## FRootMotionSource_JumpForce::GetScriptStruct

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 730 · prototype

```
UScriptStruct * FRootMotionSource_JumpForce::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327693)

<a id="sym-1303413"></a>

## FRootMotionSource_JumpForce::ToSimpleString

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 732 · prototype

```
FString FRootMotionSource_JumpForce::ToSimpleString() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327694)

<a id="sym-1303414"></a>

## FRootMotionSource_JumpForce::AddReferencedObjects

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 734 · prototype

```
void FRootMotionSource_JumpForce::AddReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327695)

<a id="sym-1303415"></a>

## FRootMotionSourceGroup::FRootMotionSourceGroup

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 756 · prototype

```
GENERATED_USTRUCT_BODY () FRootMotionSourceGroup::FRootMotionSourceGroup()
```

Реализация для этой записи пока не установлена.

<a id="sym-1303416"></a>

## FRootMotionSourceGroup::~FRootMotionSourceGroup

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 758 · prototype

```
FRootMotionSourceGroup::~FRootMotionSourceGroup()
```

Явное объявление · строки 758–758

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1303417"></a>

## FRootMotionSourceGroup::CleanUpInvalidRootMotion

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 801 · prototype

```
void FRootMotionSourceGroup::CleanUpInvalidRootMotion(float DeltaTime,const ACharacter & Character,UCharacterMovementComponent & MoveComponent)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327703)

<a id="sym-1303418"></a>

## FRootMotionSourceGroup::PrepareRootMotion

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 809 · prototype

```
void FRootMotionSourceGroup::PrepareRootMotion(float DeltaTime,const ACharacter & Character,const UCharacterMovementComponent & InMoveComponent,bool bForcePrepareAll=false)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327706)

Комментарий исходника

```
Generates root motion by accumulating transforms through current root motion sources. 
 @param bForcePrepareAll - Used during "live" PerformMovements() to ensure all sources get prepared
                           Needed due to SavedMove playback/server correction only applying corrections to
                           Sources that need updating, so in that case we only Prepare those that need it.
```

<a id="sym-1303419"></a>

## FRootMotionSourceGroup::AccumulateOverrideRootMotionVelocity

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 812 · prototype

```
void FRootMotionSourceGroup::AccumulateOverrideRootMotionVelocity(float DeltaTime,const ACharacter & Character,const UCharacterMovementComponent & MoveComponent,FVector & InOutVelocity) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327708)

Комментарий исходника

```
Helper function for accumulating override velocity into InOutVelocity
```

<a id="sym-1303420"></a>

## FRootMotionSourceGroup::AccumulateAdditiveRootMotionVelocity

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 815 · prototype

```
void FRootMotionSourceGroup::AccumulateAdditiveRootMotionVelocity(float DeltaTime,const ACharacter & Character,const UCharacterMovementComponent & MoveComponent,FVector & InOutVelocity) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327709)

Комментарий исходника

```
Helper function for accumulating additive velocity into InOutVelocity
```

<a id="sym-1303421"></a>

## FRootMotionSourceGroup::GetOverrideRootMotionRotation

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 818 · prototype

```
bool FRootMotionSourceGroup::GetOverrideRootMotionRotation(float DeltaTime,const ACharacter & Character,const UCharacterMovementComponent & MoveComponent,FQuat & OutRotation) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327712)

Комментарий исходника

```
Get rotation output of current override root motion source, returns true if OutRotation was filled
```

<a id="sym-1303422"></a>

## FRootMotionSourceGroup::NeedsSimulatedSmoothing

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 821 · prototype

```
bool FRootMotionSourceGroup::NeedsSimulatedSmoothing() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327713)

Комментарий исходника

```
Gets whether any active root motion source has been marked to need NetworkSmoothing as a SimulatedProxy
```

<a id="sym-1303423"></a>

## FRootMotionSourceGroup::SetPendingRootMotionSourceMinStartTimes

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 824 · prototype

```
void FRootMotionSourceGroup::SetPendingRootMotionSourceMinStartTimes(float NewStartTime)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327714)

Комментарий исходника

```
Sets the StartTime of all pending root motion sources to be at least this time, can be used on servers to match client-side start times
```

<a id="sym-1303424"></a>

## FRootMotionSourceGroup::ApplyTimeStampReset

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 827 · prototype

```
void FRootMotionSourceGroup::ApplyTimeStampReset(float DeltaTime)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327715)

Комментарий исходника

```
Applies a reset to the start time for each root motion when the time stamp is reset
```

<a id="sym-1303425"></a>

## FRootMotionSourceGroup::HasOverrideVelocity

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 830 · prototype

```
bool FRootMotionSourceGroup::HasOverrideVelocity() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327698)

Комментарий исходника

```
@return true if Velocity will be overridden by root motion sources, meaning we can skip all normal movement-based velocity calculations
```

<a id="sym-1303426"></a>

## FRootMotionSourceGroup::HasOverrideVelocityWithIgnoreZAccumulate

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 833 · prototype

```
bool FRootMotionSourceGroup::HasOverrideVelocityWithIgnoreZAccumulate() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327699)

Комментарий исходника

```
@return true if Velocity will be overridden by root motion sources that do not affect Z velocity (matching animation root motion behavior)
```

<a id="sym-1303427"></a>

## FRootMotionSourceGroup::HasAdditiveVelocity

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 836 · prototype

```
bool FRootMotionSourceGroup::HasAdditiveVelocity() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327700)

Комментарий исходника

```
@return true if any axis of velocity has additive velocity applied by root motion sources
```

<a id="sym-1303428"></a>

## FRootMotionSourceGroup::HasVelocity

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 839 · prototype

```
bool FRootMotionSourceGroup::HasVelocity() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327701)

Комментарий исходника

```
@return true if any axis of velocity is modified by root motion sources
```

<a id="sym-1303429"></a>

## FRootMotionSourceGroup::HasActiveRootMotionSources

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 842 · prototype

```
bool FRootMotionSourceGroup::HasActiveRootMotionSources() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327697)

Комментарий исходника

```
@return true if we have Root Motion from any source to use in PerformMovement() physics.
```

<a id="sym-1303430"></a>

## FRootMotionSourceGroup::HasRootMotionToApply

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 846 · prototype

```
bool FRootMotionSourceGroup::HasRootMotionToApply() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327702)

Комментарий исходника

```
@return true if we have Root Motion accumulated from sources to use in PerformMovement() physics. 
Not valid outside of the scope of that function. Since RootMotion is extracted and used in it.
```

<a id="sym-1303431"></a>

## FRootMotionSourceGroup::ApplyRootMotionSource

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 850 · prototype

```
uint16 FRootMotionSourceGroup::ApplyRootMotionSource(TSharedPtr<FRootMotionSource> SourcePtr)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327716)

Комментарий исходника

```
Apply a RootMotionSource to this Group 
 @return LocalID for this RMS
```

<a id="sym-1303432"></a>

## FRootMotionSourceGroup::GetRootMotionSource

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 853 · prototype

```
TSharedPtr<FRootMotionSource> FRootMotionSourceGroup::GetRootMotionSource(FName InstanceName)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327717)

Комментарий исходника

```
Get a RootMotionSource from this Group by name
```

<a id="sym-1303433"></a>

## FRootMotionSourceGroup::GetRootMotionSourceByID

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 856 · prototype

```
TSharedPtr<FRootMotionSource> FRootMotionSourceGroup::GetRootMotionSourceByID(uint16 RootMotionSourceID)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327718)

Комментарий исходника

```
Get a RootMotionSource from this Group by ID
```

<a id="sym-1303434"></a>

## FRootMotionSourceGroup::RemoveRootMotionSource

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 859 · prototype

```
void FRootMotionSourceGroup::RemoveRootMotionSource(FName InstanceName)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327719)

Комментарий исходника

```
Remove a RootMotionSource from this Group by name
```

<a id="sym-1303435"></a>

## FRootMotionSourceGroup::RemoveRootMotionSourceByID

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 862 · prototype

```
void FRootMotionSourceGroup::RemoveRootMotionSourceByID(uint16 RootMotionSourceID)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327720)

Комментарий исходника

```
Remove a RootMotionSource from this Group by ID
```

<a id="sym-1303436"></a>

## FRootMotionSourceGroup::UpdateStateFrom

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 871 · prototype

```
void FRootMotionSourceGroup::UpdateStateFrom(const FRootMotionSourceGroup & GroupToTakeStateFrom,bool bMarkForSimulatedCatchup=false)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327721)

Комментарий исходника

```
Update contained Sources to state in matching sources from other group.
 Used for correcting root motion state when receiving authoritative state from server.
 @param GroupToTakeStateFrom the Authoritative Group to take state from
 @param bMarkForSimulatedCatchup marks Sources as needing to return to their current Time on next Prepare
 @return whether it successfully updated state
```

<a id="sym-1303437"></a>

## FRootMotionSourceGroup::NetSerialize

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 874 · prototype

```
bool FRootMotionSourceGroup::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess,uint8 MaxNumRootMotionSourcesToSerialize=MAX_uint8)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327725)

Комментарий исходника

```
Serialize the root motion sources and their states for this group
```

<a id="sym-1303438"></a>

## FRootMotionSourceGroup::Clear

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 877 · prototype

```
void FRootMotionSourceGroup::Clear()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327728)

Комментарий исходника

```
Clear the contents to return it to "empty"
```

<a id="sym-1303439"></a>

## FRootMotionSourceGroup::CullInvalidSources

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 880 · prototype

```
void FRootMotionSourceGroup::CullInvalidSources()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327726)

Комментарий исходника

```
Removes any Sources without a valid ID
```

<a id="sym-1303440"></a>

## FRootMotionSourceGroup::operator =

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 883 · prototype

```
FRootMotionSourceGroup & FRootMotionSourceGroup::operator =(const FRootMotionSourceGroup & Other)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327729)

Комментарий исходника

```
Copy operator - deep copy so it can be used for archiving/saving off moves
```

<a id="sym-1303441"></a>

## FRootMotionSourceGroup::operator ==

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 886 · prototype

```
bool FRootMotionSourceGroup::operator ==(const FRootMotionSourceGroup & Other) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327730)

Комментарий исходника

```
Comparison operator - needs matching Sources along with identical states in those sources
```

<a id="sym-1303442"></a>

## FRootMotionSourceGroup::operator !=

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 889 · prototype

```
bool FRootMotionSourceGroup::operator !=(const FRootMotionSourceGroup & Other) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327731)

Комментарий исходника

```
Comparison operator
```

<a id="sym-1303443"></a>

## FRootMotionSourceGroup::AddStructReferencedObjects

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 892 · prototype

```
void FRootMotionSourceGroup::AddStructReferencedObjects(FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327732)

Комментарий исходника

```
Exposes references to GC system
```

<a id="sym-1303444"></a>

## FRootMotionSourceGroup::AccumulateRootMotionVelocity

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 897 · prototype

```
void FRootMotionSourceGroup::AccumulateRootMotionVelocity(ERootMotionAccumulateMode RootMotionType,float DeltaTime,const ACharacter & Character,const UCharacterMovementComponent & MoveComponent,FVector & InOutVelocity) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327710)

Комментарий исходника

```
Accumulates contributions for velocity into InOutVelocity for a given type of root motion from this group
```

<a id="sym-1303445"></a>

## FRootMotionSourceGroup::AccumulateRootMotionVelocityFromSource

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 900 · prototype

```
void FRootMotionSourceGroup::AccumulateRootMotionVelocityFromSource(const FRootMotionSource & RootMotionSource,float DeltaTime,const ACharacter & Character,const UCharacterMovementComponent & MoveComponent,FVector & InOutVelocity) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327711)

Комментарий исходника

```
Accumulates contributions for velocity into InOutVelocity for a given type of root motion from this group
```

<a id="sym-1303446"></a>

## FRootMotionSourceGroup::NetSerializeRMSArray

Source/Runtime/Engine/Classes/GameFramework/RootMotionSource.h, строка 903 · prototype

```
void FRootMotionSourceGroup::NetSerializeRMSArray(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess,TArray<TSharedPtr<FRootMotionSource>> & RootMotionSourceArray,uint8 MaxNumRootMotionSourcesToSerialize=MAX_uint8)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327724)

Комментарий исходника

```
Helper function for serializing array of root motion sources
```

<a id="sym-1303447"></a>

## URotatingMovementComponent::TickComponent

Source/Runtime/Engine/Classes/GameFramework/RotatingMovementComponent.h, строка 39 · prototype

```
void URotatingMovementComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321966)

Комментарий исходника

```
Applies rotation to UpdatedComponent.
```

<a id="sym-1303448"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 37 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FOnLocalPlayerSaveGameLoaded,class ULocalPlayerSaveGame *,SaveGame)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLocalPlayerSaveGameLoaded,class ULocalPlayerSaveGame *,SaveGame). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1303449"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 38 · prototype

```
DECLARE_DELEGATE_OneParam(FOnLocalPlayerSaveGameLoadedNative,class ULocalPlayerSaveGame *)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLocalPlayerSaveGameLoadedNative,class ULocalPlayerSaveGame *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1303450"></a>

## ULocalPlayerSaveGame::LoadOrCreateSaveGameForLocalPlayer

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 57 · prototype

```
ULocalPlayerSaveGame * ULocalPlayerSaveGame::LoadOrCreateSaveGameForLocalPlayer(TSubclassOf<ULocalPlayerSaveGame> SaveGameClass,APlayerController * LocalPlayerController,const FString & SlotName)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327777)

Комментарий исходника

```
Synchronously loads a save game object in the specified slot for the local player, stalling the main thread until it completes.
This will return null for invalid parameters, but will create a new instance if the parameters are valid but loading fails.
```

<a id="sym-1303451"></a>

## ULocalPlayerSaveGame::LoadOrCreateSaveGameForLocalPlayer

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 63 · prototype

```
ULocalPlayerSaveGame * ULocalPlayerSaveGame::LoadOrCreateSaveGameForLocalPlayer(TSubclassOf<ULocalPlayerSaveGame> SaveGameClass,const ULocalPlayer * LocalPlayer,const FString & SlotName)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327778)

Комментарий исходника

```
Native version of above function, this takes a ULocalPlayer because you can have a local player before a player controller.
This will return null for invalid parameters, but will create a new instance if the parameters are valid but loading fails.
```

<a id="sym-1303452"></a>

## ULocalPlayerSaveGame::AsyncLoadOrCreateSaveGameForLocalPlayer

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 70 · prototype

```
bool ULocalPlayerSaveGame::AsyncLoadOrCreateSaveGameForLocalPlayer(TSubclassOf<ULocalPlayerSaveGame> SaveGameClass,APlayerController * LocalPlayerController,const FString & SlotName,FOnLocalPlayerSaveGameLoaded Delegate)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327779)

Комментарий исходника

```
Asynchronously loads a save game object in the specified slot for the local player, if this returns true the delegate will get called later.
False means the load was never scheduled, otherwise it will create and initialize a new instance before calling the delegate if loading failed.
```

<a id="sym-1303453"></a>

## ULocalPlayerSaveGame::AsyncLoadOrCreateSaveGameForLocalPlayer

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 76 · prototype

```
bool ULocalPlayerSaveGame::AsyncLoadOrCreateSaveGameForLocalPlayer(TSubclassOf<ULocalPlayerSaveGame> SaveGameClass,const ULocalPlayer * LocalPlayer,const FString & SlotName,FOnLocalPlayerSaveGameLoadedNative Delegate)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327781)

Комментарий исходника

```
Native version of above function, this takes a ULocalPlayer and calls a native delegate.
False means the load was never scheduled, otherwise it will create and initialize a new instance before calling the delegate if loading failed.
```

<a id="sym-1303454"></a>

## ULocalPlayerSaveGame::CreateNewSaveGameForLocalPlayer

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 81 · prototype

```
ULocalPlayerSaveGame * ULocalPlayerSaveGame::CreateNewSaveGameForLocalPlayer(TSubclassOf<ULocalPlayerSaveGame> SaveGameClass,const ULocalPlayer * LocalPlayer,const FString & SlotName)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327784)

Комментарий исходника

```
Create a brand new save game, possibly ready for saving but without trying to load from disk. This will always succeed.
```

<a id="sym-1303455"></a>

## ULocalPlayerSaveGame::SaveGameToSlotForLocalPlayer

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 88 · prototype

```
bool ULocalPlayerSaveGame::SaveGameToSlotForLocalPlayer()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327785)

Комментарий исходника

```
Synchronously save using the slot and user index, stalling the main thread until it completes. 
This will return true if the save was requested, and errors should be handled by the HandlePostSave function that will be called immediately.
```

<a id="sym-1303456"></a>

## ULocalPlayerSaveGame::AsyncSaveGameToSlotForLocalPlayer

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 95 · prototype

```
bool ULocalPlayerSaveGame::AsyncSaveGameToSlotForLocalPlayer()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327786)

Комментарий исходника

```
Asynchronously save to the slot and user index.
This will return true if the save was requested, and errors should be handled by the HandlePostSave function after the save succeeds or fails
```

<a id="sym-1303457"></a>

## ULocalPlayerSaveGame::GetLocalPlayerController

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 100 · prototype

```
APlayerController * ULocalPlayerSaveGame::GetLocalPlayerController() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327788)

Комментарий исходника

```
Returns the local player controller this is associated with, this will be valid if it is ready to save
```

<a id="sym-1303458"></a>

## ULocalPlayerSaveGame::GetLocalPlayer

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 103 · prototype

```
const ULocalPlayer * ULocalPlayerSaveGame::GetLocalPlayer() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327789)

Комментарий исходника

```
Returns the local player this is associated with, this will be valid if it is ready to save
```

<a id="sym-1303459"></a>

## ULocalPlayerSaveGame::SetLocalPlayer

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 106 · prototype

```
void ULocalPlayerSaveGame::SetLocalPlayer(const ULocalPlayer * LocalPlayer)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327790)

Комментарий исходника

```
Associates this save game with a local player, this is called automatically during load/create
```

<a id="sym-1303460"></a>

## ULocalPlayerSaveGame::GetPlatformUserId

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 110 · prototype

```
FPlatformUserId ULocalPlayerSaveGame::GetPlatformUserId() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327791)

Комментарий исходника

```
Returns the platform user to save to, based on Local Player by default
```

<a id="sym-1303461"></a>

## ULocalPlayerSaveGame::GetPlatformUserIndex

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 114 · prototype

```
int32 ULocalPlayerSaveGame::GetPlatformUserIndex() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327792)

Комментарий исходника

```
Returns the user index to save to, based on Local Player by default
```

<a id="sym-1303462"></a>

## ULocalPlayerSaveGame::GetSaveSlotName

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 118 · prototype

```
FString ULocalPlayerSaveGame::GetSaveSlotName() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327793)

Комментарий исходника

```
Returns the save slot name to use
```

<a id="sym-1303463"></a>

## ULocalPlayerSaveGame::SetSaveSlotName

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 121 · prototype

```
void ULocalPlayerSaveGame::SetSaveSlotName(const FString & SlotName)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327794)

Комментарий исходника

```
Sets the save slot name for any future saves
```

<a id="sym-1303464"></a>

## ULocalPlayerSaveGame::GetSavedDataVersion

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 125 · prototype

```
int32 ULocalPlayerSaveGame::GetSavedDataVersion() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327795)

Комментарий исходника

```
Returns the game-specific version number this was last saved/loaded as
```

<a id="sym-1303465"></a>

## ULocalPlayerSaveGame::GetInvalidDataVersion

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 129 · prototype

```
int32 ULocalPlayerSaveGame::GetInvalidDataVersion() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327796)

Комментарий исходника

```
Returns the invalid save data version, which means it has never been saved/loaded
```

<a id="sym-1303466"></a>

## ULocalPlayerSaveGame::GetLatestDataVersion

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 133 · prototype

```
int32 ULocalPlayerSaveGame::GetLatestDataVersion() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327797)

Комментарий исходника

```
Returns the latest save data version, this is used when the new data is saved
```

<a id="sym-1303467"></a>

## ULocalPlayerSaveGame::WasLoaded

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 137 · prototype

```
bool ULocalPlayerSaveGame::WasLoaded() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327798)

Комментарий исходника

```
Returns true if this was loaded from an existing save
```

<a id="sym-1303468"></a>

## ULocalPlayerSaveGame::IsSaveInProgress

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 141 · prototype

```
bool ULocalPlayerSaveGame::IsSaveInProgress() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327799)

Комментарий исходника

```
Returns true if a save is in progress
```

<a id="sym-1303469"></a>

## ULocalPlayerSaveGame::WasLastSaveSuccessful

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 145 · prototype

```
bool ULocalPlayerSaveGame::WasLastSaveSuccessful() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327800)

Комментарий исходника

```
Returns true if it has been saved at least once and the last save was successful
```

<a id="sym-1303470"></a>

## ULocalPlayerSaveGame::WasSaveRequested

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 149 · prototype

```
bool ULocalPlayerSaveGame::WasSaveRequested() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327801)

Комментарий исходника

```
Returns true if a save was ever requested, may still be in progress
```

<a id="sym-1303471"></a>

## ULocalPlayerSaveGame::InitializeSaveGame

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 153 · prototype

```
void ULocalPlayerSaveGame::InitializeSaveGame(const ULocalPlayer * LocalPlayer,FString InSlotName,bool bWasLoaded)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327802)

Комментарий исходника

```
Initializes this save after either loading or initial creation, automatically called by load/create functions above
```

<a id="sym-1303472"></a>

## ULocalPlayerSaveGame::ResetToDefault

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 157 · prototype

```
void ULocalPlayerSaveGame::ResetToDefault()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327803)

Комментарий исходника

```
Resets all saved data to default values, called when the load fails or manually
```

<a id="sym-1303473"></a>

## ULocalPlayerSaveGame::OnResetToDefault

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 161 · prototype

```
void ULocalPlayerSaveGame::OnResetToDefault()
```

Явное объявление · строки 161–161

```
161 Объявляет событие ULocalPlayerSaveGame::OnResetToDefault для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1303474"></a>

## ULocalPlayerSaveGame::HandlePostLoad

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 164 · prototype

```
void ULocalPlayerSaveGame::HandlePostLoad()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327804)

Комментарий исходника

```
Called after loading, this is not called for newly created saves
```

<a id="sym-1303475"></a>

## ULocalPlayerSaveGame::OnPostLoad

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 168 · prototype

```
void ULocalPlayerSaveGame::OnPostLoad()
```

Явное объявление · строки 168–168

```
168 Объявляет событие ULocalPlayerSaveGame::OnPostLoad для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1303476"></a>

## ULocalPlayerSaveGame::HandlePreSave

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 171 · prototype

```
void ULocalPlayerSaveGame::HandlePreSave()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327805)

Комментарий исходника

```
Called before saving, do any game-specific fixup here
```

<a id="sym-1303477"></a>

## ULocalPlayerSaveGame::OnPreSave

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 175 · prototype

```
void ULocalPlayerSaveGame::OnPreSave()
```

Явное объявление · строки 175–175

```
175 Объявляет событие ULocalPlayerSaveGame::OnPreSave для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1303478"></a>

## ULocalPlayerSaveGame::HandlePostSave

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 178 · prototype

```
void ULocalPlayerSaveGame::HandlePostSave(bool bSuccess)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327806)

Комментарий исходника

```
Called after saving finishes with success/failure result
```

<a id="sym-1303479"></a>

## ULocalPlayerSaveGame::OnPostSave

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 182 · prototype

```
void ULocalPlayerSaveGame::OnPostSave(bool bSuccess)
```

Явное объявление · строки 182–182

```
182 Объявляет событие ULocalPlayerSaveGame::OnPostSave для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1303480"></a>

## ULocalPlayerSaveGame::ProcessSaveComplete

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 186 · prototype

```
void ULocalPlayerSaveGame::ProcessSaveComplete(const FString & SlotName,const int32 UserIndex,bool bSuccess,int32 SaveRequest)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327787)

Комментарий исходника

```
Internal callback that will call HandlePostSave
```

<a id="sym-1303481"></a>

## ULocalPlayerSaveGame::ProcessLoadedSave

Source/Runtime/Engine/Classes/GameFramework/SaveGame.h, строка 189 · prototype

```
ULocalPlayerSaveGame * ULocalPlayerSaveGame::ProcessLoadedSave(USaveGame * BaseSave,const FString & SlotName,const int32 UserIndex,TSubclassOf<ULocalPlayerSaveGame> SaveGameClass,const ULocalPlayer * LocalPlayer)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327783)

Комментарий исходника

```
Internal helper function used by both the sync and async save
```

<a id="sym-1303482"></a>

## FSimpleReticle::FSimpleReticle

Source/Runtime/Engine/Classes/GameFramework/SimpleReticle.h, строка 15 · function

```
FSimpleReticle::FSimpleReticle()
```

Передаёт управление SetupReticle с аргументами  8.0f, 20.0f . Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает SetupReticle( 8.0f, 20.0f )
```

<a id="sym-1303483"></a>

## FSimpleReticle::SetupReticle

Source/Runtime/Engine/Classes/GameFramework/SimpleReticle.h, строка 20 · function

```
void FSimpleReticle::SetupReticle(const float Length,const float InnerSize)
```

AST · строки 20–26

```
22 Вызывает HorizontalOffsetMin.Set( InnerSize, 0.0f )
23 Вызывает HorizontalOffsetMax.Set( InnerSize + Length, 0.0f )
24 Вызывает VerticalOffsetMin.Set( 0.0f, InnerSize)
25 Вызывает VerticalOffsetMax.Set( 0.0f, InnerSize + Length )
```

<a id="sym-1303484"></a>

## FSimpleReticle::Draw

Source/Runtime/Engine/Classes/GameFramework/SimpleReticle.h, строка 27 · prototype

```
void FSimpleReticle::Draw(class UCanvas * InCanvas,FLinearColor InColor)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327807)

<a id="sym-1303485"></a>

## ASpectatorPawn::PossessedBy

Source/Runtime/Engine/Classes/GameFramework/SpectatorPawn.h, строка 22 · prototype

```
void ASpectatorPawn::PossessedBy(class AController * NewController)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353619)

Комментарий исходника

```
Overridden to avoid changing network role. If subclasses want networked behavior, call the Pawn::PossessedBy() instead.
```

<a id="sym-1303486"></a>

## ASpectatorPawn::TurnAtRate

Source/Runtime/Engine/Classes/GameFramework/SpectatorPawn.h, строка 23 · prototype

```
void ASpectatorPawn::TurnAtRate(float Rate)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353620)

<a id="sym-1303487"></a>

## ASpectatorPawn::LookUpAtRate

Source/Runtime/Engine/Classes/GameFramework/SpectatorPawn.h, строка 24 · prototype

```
void ASpectatorPawn::LookUpAtRate(float Rate)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353621)

<a id="sym-1303488"></a>

## USpectatorPawnMovement::TickComponent

Source/Runtime/Engine/Classes/GameFramework/SpectatorPawnMovement.h, строка 23 · prototype

```
void USpectatorPawnMovement::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353623)

<a id="sym-1303489"></a>

## USpringArmComponent::GetTargetRotation

Source/Runtime/Engine/Classes/GameFramework/SpringArmComponent.h, строка 124 · prototype

```
FRotator USpringArmComponent::GetTargetRotation() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327830)

Комментарий исходника

```
Get the target rotation we inherit, used as the base target for the boom rotation.
This is derived from attachment to our parent and considering the UsePawnControlRotation and absolute rotation flags.
```

<a id="sym-1303490"></a>

## USpringArmComponent::GetUnfixedCameraPosition

Source/Runtime/Engine/Classes/GameFramework/SpringArmComponent.h, строка 128 · prototype

```
FVector USpringArmComponent::GetUnfixedCameraPosition() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327840)

Комментарий исходника

```
Get the position where the camera should be without applying the Collision Test displacement
```

<a id="sym-1303491"></a>

## USpringArmComponent::IsCollisionFixApplied

Source/Runtime/Engine/Classes/GameFramework/SpringArmComponent.h, строка 132 · prototype

```
bool USpringArmComponent::IsCollisionFixApplied() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327841)

Комментарий исходника

```
Is the Collision Test displacement being applied?
```

<a id="sym-1303492"></a>

## USpringArmComponent::OnRegister

Source/Runtime/Engine/Classes/GameFramework/SpringArmComponent.h, строка 145 · prototype

```
void USpringArmComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327834)

Комментарий исходника

```
UActorComponent interface
```

<a id="sym-1303493"></a>

## USpringArmComponent::TickComponent

Source/Runtime/Engine/Classes/GameFramework/SpringArmComponent.h, строка 146 · prototype

```
void USpringArmComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327836)

<a id="sym-1303494"></a>

## USpringArmComponent::PostLoad

Source/Runtime/Engine/Classes/GameFramework/SpringArmComponent.h, строка 147 · prototype

```
void USpringArmComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327835)

<a id="sym-1303495"></a>

## USpringArmComponent::ApplyWorldOffset

Source/Runtime/Engine/Classes/GameFramework/SpringArmComponent.h, строка 148 · prototype

```
void USpringArmComponent::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327833)

<a id="sym-1303496"></a>

## USpringArmComponent::HasAnySockets

Source/Runtime/Engine/Classes/GameFramework/SpringArmComponent.h, строка 152 · prototype

```
bool USpringArmComponent::HasAnySockets() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327838)

Комментарий исходника

```
USceneComponent interface
```

<a id="sym-1303497"></a>

## USpringArmComponent::GetSocketTransform

Source/Runtime/Engine/Classes/GameFramework/SpringArmComponent.h, строка 153 · prototype

```
FTransform USpringArmComponent::GetSocketTransform(FName InSocketName,ERelativeTransformSpace TransformSpace=RTS_World) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327837)

<a id="sym-1303498"></a>

## USpringArmComponent::QuerySupportedSockets

Source/Runtime/Engine/Classes/GameFramework/SpringArmComponent.h, строка 154 · prototype

```
void USpringArmComponent::QuerySupportedSockets(TArray<FComponentSocketDescription> & OutSockets) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327839)

<a id="sym-1303499"></a>

## USpringArmComponent::GetDesiredRotation

Source/Runtime/Engine/Classes/GameFramework/SpringArmComponent.h, строка 161 · prototype

```
FRotator USpringArmComponent::GetDesiredRotation() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327829)

Комментарий исходника

```
Returns the desired rotation for the spring arm, before the rotation constraints such as bInheritPitch etc are enforced.
```

<a id="sym-1303500"></a>

## USpringArmComponent::UpdateDesiredArmLocation

Source/Runtime/Engine/Classes/GameFramework/SpringArmComponent.h, строка 171 · prototype

```
void USpringArmComponent::UpdateDesiredArmLocation(bool bDoTrace,bool bDoLocationLag,bool bDoRotationLag,float DeltaTime)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327831)

Комментарий исходника

```
Updates the desired arm location, calling BlendLocations to do the actual blending if a trace is done
```

<a id="sym-1303501"></a>

## USpringArmComponent::BlendLocations

Source/Runtime/Engine/Classes/GameFramework/SpringArmComponent.h, строка 177 · prototype

```
FVector USpringArmComponent::BlendLocations(const FVector & DesiredArmLocation,const FVector & TraceHitLocation,bool bHitSomething,float DeltaTime)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327832)

Комментарий исходника

```
This function allows subclasses to blend the trace hit location with the desired arm location;
by default it returns bHitSomething ? TraceHitLocation : DesiredArmLocation
```

<a id="sym-1303502"></a>

## FTouchInputControl::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/GameFramework/TouchInterface.h, строка 17 · prototype

```
FTouchInputControl::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1303503"></a>

## FTouchInputControl::FTouchInputControl

Source/Runtime/Engine/Classes/GameFramework/TouchInterface.h, строка 41 · function

```
FTouchInputControl::FTouchInputControl()
```

AST · строки 41–51

```
42 Инициализирует — : bTreatAsButton(false) , Image1(nullptr) , Image2(nullptr) , Center(ForceInitToZero) , VisualSize(ForceInitToZero) , ThumbSize(ForceInitToZero) , InteractionSize(ForceInitToZero) , InputScale(1.f, 1.f)
50 Пустое тело функции.
```

<a id="sym-1303504"></a>

## UTouchInterface::Activate

Source/Runtime/Engine/Classes/GameFramework/TouchInterface.h, строка 88 · prototype

```
void UTouchInterface::Activate(TSharedPtr<SVirtualJoystick> VirtualJoystick)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327847)

Комментарий исходника

```
Make this the active set of touch controls
```

<a id="sym-1303505"></a>

## FAnnotationSparseActorList::IsDefault

Source/Runtime/Engine/Classes/GameFramework/UObjectAnnotationSparseActorList.h, строка 14 · function

```
bool FAnnotationSparseActorList::IsDefault() const
```

Возвращает результат OwnerList.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает OwnerList.IsEmpty()
```

<a id="sym-1303506"></a>

## FUObjectAnnotationSparseActorList::AddOwner

Source/Runtime/Engine/Classes/GameFramework/UObjectAnnotationSparseActorList.h, строка 29 · prototype

```
void FUObjectAnnotationSparseActorList::AddOwner(const UObject * Object,const AActor * Owner)
```

[Разбор связанной реализации](symbols-1304.md#sym-1303509)

<a id="sym-1303507"></a>

## FUObjectAnnotationSparseActorList::RemoveOwner

Source/Runtime/Engine/Classes/GameFramework/UObjectAnnotationSparseActorList.h, строка 30 · prototype

```
void FUObjectAnnotationSparseActorList::RemoveOwner(const UObject * Object,const AActor * Owner)
```

[Разбор связанной реализации](symbols-1304.md#sym-1303510)

<a id="sym-1303508"></a>

## FUObjectAnnotationSparseActorList::NotifyUObjectDeleted

Source/Runtime/Engine/Classes/GameFramework/UObjectAnnotationSparseActorList.h, строка 33 · prototype

```
void FUObjectAnnotationSparseActorList::NotifyUObjectDeleted(const UObjectBase * Object,int32 Index)
```

[Разбор связанной реализации](symbols-1304.md#sym-1303511)

<a id="sym-1303509"></a>

## FUObjectAnnotationSparseActorList::AddOwner

Source/Runtime/Engine/Classes/GameFramework/UObjectAnnotationSparseActorList.h, строка 40 · function

```
void FUObjectAnnotationSparseActorList::AddOwner(const UObject * Object,const AActor * Owner)
```

AST · строки 40–58

```
42 Если (!Object || !Owner)
44   Завершает вызов без значения
47 Объявляет — UE::TRWScopeLock AnnotationMapLock(this->AnnotationMapCritical, SLT_Write);
49 Если (this->AnnotationMap.IsEmpty() && ReverseAnnotationMap.IsEmpty() && !this->bRegistered)
51   Вызывает GUObjectArray.AddUObjectDeleteListener(this)
52   Записывает в this->bRegistered значение true
55 Объявляет — FAnnotationSparseActorList<InAllocatorType>& Entry = this->AnnotationMap.FindOrAdd(Object);
56 Вызывает Entry.OwnerList.AddUnique(Owner)
57 Вызывает ReverseAnnotationMap.FindOrAdd(Owner).AddUnique(Object)
```

<a id="sym-1303510"></a>

## FUObjectAnnotationSparseActorList::RemoveOwner

Source/Runtime/Engine/Classes/GameFramework/UObjectAnnotationSparseActorList.h, строка 61 · function

```
void FUObjectAnnotationSparseActorList::RemoveOwner(const UObject * Object,const AActor * Owner)
```

AST · строки 61–94

```
63 Если (!Object || !Owner)
65   Завершает вызов без значения
68 Объявляет — UE::TRWScopeLock AnnotationMapLock(this->AnnotationMapCritical, SLT_Write);
69 Если (FAnnotationSparseActorList<InAllocatorType>* Entry = this->AnnotationMap.Find(Object))
71   Вызывает Entry->OwnerList.Remove(Owner)
74   Если (Entry->IsDefault())
76     Вызывает this->AnnotationMap.Remove(Object)
80 Если (TArray<const UObject*>* Objects = ReverseAnnotationMap.Find(Owner))
82   Вызывает Objects->Remove(Object)
83   Если (Objects->IsEmpty())
85     Вызывает ReverseAnnotationMap.Remove(Owner)
89 Если (this->AnnotationMap.IsEmpty() && ReverseAnnotationMap.IsEmpty() && this->bRegistered)
91   Вызывает GUObjectArray.RemoveUObjectDeleteListener(this)
92   Записывает в this->bRegistered значение false
```

<a id="sym-1303511"></a>

## FUObjectAnnotationSparseActorList::NotifyUObjectDeleted

Source/Runtime/Engine/Classes/GameFramework/UObjectAnnotationSparseActorList.h, строка 97 · function

```
void FUObjectAnnotationSparseActorList::NotifyUObjectDeleted(const UObjectBase * Object,int32 Index)
```

AST · строки 97–156

```
101 Объявляет — UE::TRWScopeLock AnnotationMapLock(this->AnnotationMapCritical, SLT_Write);
104 Если (const AActor* Owner = Cast<const AActor>(Object))
106   Если (TArray<const UObject*>* Objects = ReverseAnnotationMap.Find(Owner))
108     Перебор — for (const UObject* TempObject : *Objects)
110       Если (FAnnotationSparseActorList<InAllocatorType>* Entry = this->AnnotationMap.Find(TempObject))
112         Вызывает Entry->OwnerList.Remove(Owner)
113         Если (Entry->IsDefault())
115           Вызывает this->AnnotationMap.Remove(TempObject)
119     Вызывает ReverseAnnotationMap.Remove(Owner)
123 Иначе
125   Объявляет — const UObject* TempObject = Cast<const UObject>(Object);
126   Если (FAnnotationSparseActorList<InAllocatorType>* Owners = this->AnnotationMap.Find(TempObject))
128     Перебор — for (TWeakObjectPtr<const AActor> ObjectOwner : Owners->OwnerList)
130       Если (ObjectOwner.IsValid())
132         Если (TArray<const UObject*>* Objects = ReverseAnnotationMap.Find(ObjectOwner.Get()))
134           Вызывает Objects->Remove(TempObject)
135           Если (Objects->IsEmpty())
137             Вызывает ReverseAnnotationMap.Remove(ObjectOwner.Get())
142     Вызывает this->AnnotationMap.Remove(TempObject)
146 Если (this->AnnotationMap.IsEmpty() && ReverseAnnotationMap.IsEmpty() && this->bRegistered)
148   Вызывает GUObjectArray.RemoveUObjectDeleteListener(this)
149   Записывает в this->bRegistered значение false
155 Вызывает Base::NotifyUObjectDeleted(Object, Index)
```

<a id="sym-1303512"></a>

## FNetLevelVisibilityTransactionId::FNetLevelVisibilityTransactionId

Source/Runtime/Engine/Classes/GameFramework/UpdateLevelVisibilityLevelInfo.h, строка 21 · prototype

```
FNetLevelVisibilityTransactionId::FNetLevelVisibilityTransactionId()
```

[Разбор связанной реализации](symbols-1304.md#sym-1303525)

<a id="sym-1303513"></a>

## FNetLevelVisibilityTransactionId::IsClientTransaction

Source/Runtime/Engine/Classes/GameFramework/UpdateLevelVisibilityLevelInfo.h, строка 23 · function

```
bool FNetLevelVisibilityTransactionId::IsClientTransaction() const
```

AST · строки 23–23

```
23 Возвращает Data & IsClientTransactionMask
```

<a id="sym-1303514"></a>

## FNetLevelVisibilityTransactionId::IsValid

Source/Runtime/Engine/Classes/GameFramework/UpdateLevelVisibilityLevelInfo.h, строка 24 · function

```
bool FNetLevelVisibilityTransactionId::IsValid() const
```

Результат определяет оператор != для левого операнда Data и правого операнда InvalidTransactionId.

AST · строки 24–24

```
24 Возвращает Data != InvalidTransactionId
```

<a id="sym-1303515"></a>

## FNetLevelVisibilityTransactionId::SetIsClientInstigator

Source/Runtime/Engine/Classes/GameFramework/UpdateLevelVisibilityLevelInfo.h, строка 25 · function

```
void FNetLevelVisibilityTransactionId::SetIsClientInstigator(bool bValue)
```

AST · строки 25–25

```
25 Записывает в Data значение (Data & ~IsClientTransactionMask) | (bValue ? IsClientTransactionMask : 0U)
```

<a id="sym-1303516"></a>

## FNetLevelVisibilityTransactionId::GetTransactionIndex

Source/Runtime/Engine/Classes/GameFramework/UpdateLevelVisibilityLevelInfo.h, строка 26 · function

```
uint32 FNetLevelVisibilityTransactionId::GetTransactionIndex() const
```

AST · строки 26–26

```
26 Возвращает Data & ValueMask
```

<a id="sym-1303517"></a>

## FNetLevelVisibilityTransactionId::SetTransactionIndex

Source/Runtime/Engine/Classes/GameFramework/UpdateLevelVisibilityLevelInfo.h, строка 27 · function

```
void FNetLevelVisibilityTransactionId::SetTransactionIndex(uint32 TransactionIndex)
```

AST · строки 27–27

```
27 Записывает в Data значение (Data & IsClientTransactionMask) | (TransactionIndex & ValueMask)
```

<a id="sym-1303518"></a>

## FNetLevelVisibilityTransactionId::IncrementTransactionIndex

Source/Runtime/Engine/Classes/GameFramework/UpdateLevelVisibilityLevelInfo.h, строка 29 · prototype

```
uint32 FNetLevelVisibilityTransactionId::IncrementTransactionIndex()
```

[Разбор связанной реализации](symbols-1304.md#sym-1303527)

<a id="sym-1303519"></a>

## FNetLevelVisibilityTransactionId::operator ==

Source/Runtime/Engine/Classes/GameFramework/UpdateLevelVisibilityLevelInfo.h, строка 30 · function

```
bool FNetLevelVisibilityTransactionId::operator ==(const FNetLevelVisibilityTransactionId & Other) const
```

Результат определяет оператор == для левого операнда Data и правого операнда Other.Data.

AST · строки 30–30

```
30 Возвращает Data == Other.Data
```

<a id="sym-1303520"></a>

## FNetLevelVisibilityTransactionId::NetSerialize

Source/Runtime/Engine/Classes/GameFramework/UpdateLevelVisibilityLevelInfo.h, строка 31 · prototype

```
bool FNetLevelVisibilityTransactionId::NetSerialize(FArchive & Ar,UPackageMap * PackageMap,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327882)

<a id="sym-1303521"></a>

## FNetLevelVisibilityTransactionId::FNetLevelVisibilityTransactionId

Source/Runtime/Engine/Classes/GameFramework/UpdateLevelVisibilityLevelInfo.h, строка 34 · prototype

```
FNetLevelVisibilityTransactionId::FNetLevelVisibilityTransactionId(uint32 LevelVisibilityTransactionIndex,bool bIsClientInstigator)
```

[Разбор связанной реализации](symbols-1304.md#sym-1303526)

<a id="sym-1303522"></a>

## FUpdateLevelVisibilityLevelInfo::FUpdateLevelVisibilityLevelInfo

Source/Runtime/Engine/Classes/GameFramework/UpdateLevelVisibilityLevelInfo.h, строка 55 · function

```
FUpdateLevelVisibilityLevelInfo::FUpdateLevelVisibilityLevelInfo()
```

AST · строки 55–63

```
56 Инициализирует — : PackageName(NAME_None) , CookPackageName(NAME_None) , FileName(NAME_None) , bIsVisible(false) , bTryMakeVisible(false) , bSkipCloseOnError(false)
62 Пустое тело функции.
```

<a id="sym-1303523"></a>

## FUpdateLevelVisibilityLevelInfo::FUpdateLevelVisibilityLevelInfo

Source/Runtime/Engine/Classes/GameFramework/UpdateLevelVisibilityLevelInfo.h, строка 70 · prototype

```
FUpdateLevelVisibilityLevelInfo::FUpdateLevelVisibilityLevelInfo(const class ULevel * const Level,const bool bInIsVisible,const bool bInTryMakeVisible=false)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327880)

Комментарий исходника

```
@param Level				Level to pull PackageName and FileName from.
@param bInIsVisible		Default value for bIsVisible.
@param bInTryMakeVisible	Whether the level is trying to be made visible or not.
```

<a id="sym-1303524"></a>

## FUpdateLevelVisibilityLevelInfo::NetSerialize

Source/Runtime/Engine/Classes/GameFramework/UpdateLevelVisibilityLevelInfo.h, строка 102 · prototype

```
bool FUpdateLevelVisibilityLevelInfo::NetSerialize(FArchive & Ar,UPackageMap * PackageMap,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327881)

<a id="sym-1303525"></a>

## FNetLevelVisibilityTransactionId::FNetLevelVisibilityTransactionId

Source/Runtime/Engine/Classes/GameFramework/UpdateLevelVisibilityLevelInfo.h, строка 114 · function

```
FNetLevelVisibilityTransactionId::FNetLevelVisibilityTransactionId()
```

AST · строки 114–117

```
115 Инициализирует — : Data(InvalidTransactionId)
116 Пустое тело функции.
```

<a id="sym-1303526"></a>

## FNetLevelVisibilityTransactionId::FNetLevelVisibilityTransactionId

Source/Runtime/Engine/Classes/GameFramework/UpdateLevelVisibilityLevelInfo.h, строка 119 · function

```
FNetLevelVisibilityTransactionId::FNetLevelVisibilityTransactionId(uint32 LevelVisibilityTransactionIndex,bool bIsClientInstigator)
```

AST · строки 119–122

```
120 Инициализирует — : Data((bIsClientInstigator ? IsClientTransactionMask : 0U) | (LevelVisibilityTransactionIndex & ValueMask))
121 Пустое тело функции.
```

<a id="sym-1303527"></a>

## FNetLevelVisibilityTransactionId::IncrementTransactionIndex

Source/Runtime/Engine/Classes/GameFramework/UpdateLevelVisibilityLevelInfo.h, строка 124 · function

```
uint32 FNetLevelVisibilityTransactionId::IncrementTransactionIndex()
```

AST · строки 124–134

```
126 Объявляет — uint32 NewIndex = (GetTransactionIndex() + 1U) & ValueMask;
128 Если (NewIndex == InvalidTransactionIndex)
130   Операция — ++NewIndex
132 Вызывает SetTransactionIndex(NewIndex)
133 Возвращает NewIndex
```

<a id="sym-1303528"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/GameFramework/Volume.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVolume,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1303529"></a>

## AVolume::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/GameFramework/Volume.h, строка 23 · function

```
AVolume::DECLARE_MULTICAST_DELEGATE_OneParam(FOnVolumeShapeChanged,AVolume &)
```

Границы Ctags · строки 23–29

```
28 Возвращает OnVolumeShapeChanged
```

<a id="sym-1303530"></a>

## AVolume::CheckForErrors

Source/Runtime/Engine/Classes/GameFramework/Volume.h, строка 39 · prototype

```
void AVolume::CheckForErrors()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326876)

Комментарий исходника

```
Function that gets called from within Map_Check to allow this actor to check itself
for any potential errors and register them with map check dialog.
```

<a id="sym-1303531"></a>

## AVolume::ShouldCheckCollisionComponentForErrors

Source/Runtime/Engine/Classes/GameFramework/Volume.h, строка 40 · function

```
bool AVolume::ShouldCheckCollisionComponentForErrors() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-1303532"></a>

## AVolume::IsLevelBoundsRelevant

Source/Runtime/Engine/Classes/GameFramework/Volume.h, строка 43 · prototype

```
bool AVolume::IsLevelBoundsRelevant() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360642)

<a id="sym-1303533"></a>

## AVolume::IsStaticBrush

Source/Runtime/Engine/Classes/GameFramework/Volume.h, строка 47 · prototype

```
bool AVolume::IsStaticBrush() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360643)

Комментарий исходника

```
~ Begin Brush Interface
```

<a id="sym-1303534"></a>

## AVolume::IsVolumeBrush

Source/Runtime/Engine/Classes/GameFramework/Volume.h, строка 48 · prototype

```
bool AVolume::IsVolumeBrush() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360644)

<a id="sym-1303535"></a>

## AVolume::EncompassesPoint

Source/Runtime/Engine/Classes/GameFramework/Volume.h, строка 52 · prototype

```
bool AVolume::EncompassesPoint(FVector Point,float SphereRadius=0.f,float * OutDistanceToPoint=0) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360641)

Комментарий исходника

```
@returns true if a sphere/point (with optional radius CheckRadius) overlaps this volume
```

<a id="sym-1303536"></a>

## AVolume::GetBounds

Source/Runtime/Engine/Classes/GameFramework/Volume.h, строка 55 · prototype

```
FBoxSphereBounds AVolume::GetBounds() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360640)

Комментарий исходника

```
@returns the coarse bounds of this volume
```

<a id="sym-1303537"></a>

## AVolume::PostEditImport

Source/Runtime/Engine/Classes/GameFramework/Volume.h, строка 59 · prototype

```
void AVolume::PostEditImport()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360637)

<a id="sym-1303538"></a>

## AVolume::PostEditChangeProperty

Source/Runtime/Engine/Classes/GameFramework/Volume.h, строка 60 · prototype

```
void AVolume::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360638)

<a id="sym-1303539"></a>

## AVolume::GetCustomIconName

Source/Runtime/Engine/Classes/GameFramework/Volume.h, строка 61 · prototype

```
FName AVolume::GetCustomIconName() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360639)

<a id="sym-1303540"></a>

## FLightmassWorldInfoSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 57 · prototype

```
FLightmassWorldInfoSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1303541"></a>

## FLightmassWorldInfoSettings::FLightmassWorldInfoSettings

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 210 · function

```
FLightmassWorldInfoSettings::FLightmassWorldInfoSettings()
```

AST · строки 210–238

```
211 Инициализирует — : StaticLightingLevelScale(1) , NumIndirectLightingBounces(3) , NumSkyLightingBounces(1) , IndirectLightingQuality(1) , IndirectLightingSmoothness(1) , EnvironmentColor(ForceInit) , EnvironmentIntensity(1.0f) , EmissiveBoost(1.0f) , DiffuseBoost(1.0f) , VolumeLightingMethod(VLM_VolumetricLightmap) , bUseAmbientOcclusion(false) , bGenerateAmbientOcclusionMaterialMask(false) , bVisualizeMaterialDiffuse(false) , bVisualizeAmbientOcclusion(false) , bCompressLightmaps(true) , VolumetricLightmapDetailCellSize(200) , VolumetricLightmapMaximumBrickMemoryMb(30) , VolumetricLightmapLoadingCellSize(3200) , VolumetricLightmapSphericalHarmonicSmoothing(.02f) , VolumeLightSamplePlacementScale(1) , DirectIlluminationOcclusionFraction(0.5f) , IndirectIlluminationOcclusionFraction(1.0f) , OcclusionExponent(1.0f) , FullyOccludedSamplesFraction(1.0f) , MaxOcclusionDistance(200.0f) , bWorldPartition(false)
237 Пустое тело функции.
```

<a id="sym-1303542"></a>

## FNetViewer::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 245 · prototype

```
FNetViewer::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1303543"></a>

## FNetViewer::FNetViewer

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 266 · function

```
FNetViewer::FNetViewer()
```

AST · строки 266–273

```
267 Инициализирует — : Connection(nullptr) , InViewer(nullptr) , ViewTarget(nullptr) , ViewLocation(ForceInit) , ViewDir(ForceInit)
272 Пустое тело функции.
```

<a id="sym-1303544"></a>

## FNetViewer::FNetViewer

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 275 · prototype

```
FNetViewer::FNetViewer(UNetConnection * InConnection,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340384)

<a id="sym-1303545"></a>

## FNetViewer::FNetViewer

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 278 · prototype

```
FNetViewer::FNetViewer(AController * InController)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340385)

Комментарий исходника

```
For use by replication graph, connection likely null
```

<a id="sym-1303546"></a>

## FNaniteSettings::FNaniteSettings

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 286 · function

```
FNaniteSettings::FNaniteSettings()
```

AST · строки 286–289

```
287 Инициализирует — : bAllowMaskedMaterials(true)
288 Пустое тело функции.
```

<a id="sym-1303547"></a>

## FBroadphaseSettings::FBroadphaseSettings

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 301 · function

```
FBroadphaseSettings::FBroadphaseSettings()
```

AST · строки 301–310

```
302 Инициализирует — : bUseMBPOnClient(false) , bUseMBPOnServer(false) , bUseMBPOuterBounds(false) , MBPBounds(EForceInit::ForceInitToZero) , MBPOuterBounds(EForceInit::ForceInitToZero) , MBPNumSubdivs(2)
308 Пустое тело функции.
```

<a id="sym-1303548"></a>

## AWorldSettings::GetLifetimeReplicatedProps

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 367 · prototype

```
void AWorldSettings::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364215)

<a id="sym-1303549"></a>

## AWorldSettings::GetDynamicLoadingRangeScalingEnable

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 370 · prototype

```
bool AWorldSettings::GetDynamicLoadingRangeScalingEnable() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364216)

<a id="sym-1303550"></a>

## AWorldSettings::OnRep_WorldGravityZ

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 610 · prototype

```
void AWorldSettings::OnRep_WorldGravityZ()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364206)

<a id="sym-1303551"></a>

## AWorldSettings::GetPhysicsCollisionHandlerClass

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 622 · function

```
TSubclassOf<class UPhysicsCollisionHandler> AWorldSettings::GetPhysicsCollisionHandlerClass()
```

AST · строки 622–622

```
622 Возвращает PhysicsCollisionHandlerClass
```

<a id="sym-1303552"></a>

## AWorldSettings::OnRep_NaniteSettings

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 686 · prototype

```
void AWorldSettings::OnRep_NaniteSettings()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364207)

<a id="sym-1303553"></a>

## AWorldSettings::SetAllowMaskedMaterials

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 688 · prototype

```
void AWorldSettings::SetAllowMaskedMaterials(bool bState)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364208)

<a id="sym-1303554"></a>

## AWorldSettings::PostLoad

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 811 · prototype

```
void AWorldSettings::PostLoad()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364232)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1303555"></a>

## AWorldSettings::DeclareConstructClasses

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 813 · prototype

```
void AWorldSettings::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364233)

<a id="sym-1303556"></a>

## AWorldSettings::CanEditChange

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 817 · prototype

```
bool AWorldSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364240)

<a id="sym-1303557"></a>

## AWorldSettings::PostEditChangeProperty

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 818 · prototype

```
void AWorldSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364241)

<a id="sym-1303558"></a>

## AWorldSettings::PostTransacted

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 819 · prototype

```
void AWorldSettings::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364242)

<a id="sym-1303559"></a>

## AWorldSettings::CheckForErrors

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 826 · prototype

```
void AWorldSettings::CheckForErrors()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364237)

<a id="sym-1303560"></a>

## AWorldSettings::IsSelectable

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 827 · function

```
bool AWorldSettings::IsSelectable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 827–827

```
827 Возвращает false
```

<a id="sym-1303561"></a>

## AWorldSettings::SupportsExternalPackaging

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 828 · function

```
bool AWorldSettings::SupportsExternalPackaging() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 828–828

```
828 Возвращает false
```

<a id="sym-1303562"></a>

## AWorldSettings::CanDeleteSelectedActor

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 829 · prototype

```
bool AWorldSettings::CanDeleteSelectedActor(FText & OutReason) const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364238)

<a id="sym-1303563"></a>

## AWorldSettings::CanReplaceSelectedActor

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 830 · prototype

```
bool AWorldSettings::CanReplaceSelectedActor(FText & OutReason) const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364239)

<a id="sym-1303564"></a>

## AWorldSettings::PostInitProperties

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 832 · prototype

```
void AWorldSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364198)

<a id="sym-1303565"></a>

## AWorldSettings::PreInitializeComponents

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 833 · prototype

```
void AWorldSettings::PreInitializeComponents()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364199)

<a id="sym-1303566"></a>

## AWorldSettings::PostRegisterAllComponents

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 834 · prototype

```
void AWorldSettings::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364200)

<a id="sym-1303567"></a>

## AWorldSettings::GetWorldPartition

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 837 · prototype

```
UWorldPartition * AWorldSettings::GetWorldPartition() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364201)

<a id="sym-1303568"></a>

## AWorldSettings::IsPartitionedWorld

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 838 · function

```
bool AWorldSettings::IsPartitionedWorld() const
```

AST · строки 838–838

```
838 Возвращает GetWorldPartition() != nullptr
```

<a id="sym-1303569"></a>

## AWorldSettings::SetWorldPartition

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 839 · prototype

```
void AWorldSettings::SetWorldPartition(UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364202)

<a id="sym-1303570"></a>

## AWorldSettings::ApplyWorldPartitionForcedSettings

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 840 · prototype

```
void AWorldSettings::ApplyWorldPartitionForcedSettings()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364203)

<a id="sym-1303571"></a>

## AWorldSettings::SupportsWorldPartitionStreaming

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 842 · function

```
bool AWorldSettings::SupportsWorldPartitionStreaming() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 842–842

```
842 Возвращает true
```

<a id="sym-1303572"></a>

## AWorldSettings::SupportsWorldPartitionStreamingChanged

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 845 · prototype

```
void AWorldSettings::SupportsWorldPartitionStreamingChanged()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364205)

<a id="sym-1303573"></a>

## AWorldSettings::GetGravityZ

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 854 · prototype

```
float AWorldSettings::GetGravityZ() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364204)

Комментарий исходника

```
Returns the Z component of the current world gravity and initializes it to the default
gravity if called for the first time.

@return Z component of current world gravity.
```

<a id="sym-1303574"></a>

## AWorldSettings::GetEffectiveTimeDilation

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 860 · function

```
float AWorldSettings::GetEffectiveTimeDilation() const
```

AST · строки 860–868

```
862 Если (bAllowTimeDilation)
864   Возвращает TimeDilation * CinematicTimeDilation * DemoPlayTimeDilation
867 Возвращает 1.0f
```

<a id="sym-1303575"></a>

## AWorldSettings::FixupDeltaSeconds

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 873 · prototype

```
float AWorldSettings::FixupDeltaSeconds(float DeltaSeconds,float RealDeltaSeconds)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364209)

Комментарий исходника

```
Returns the delta time to be used by the tick. Can be overridden if game specific logic is needed.
```

<a id="sym-1303576"></a>

## AWorldSettings::SetTimeDilation

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 876 · prototype

```
float AWorldSettings::SetTimeDilation(float NewTimeDilation)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364210)

Комментарий исходника

```
Sets the global time dilation value (subject to clamping). Returns the final value that was set (which may be clamped) even if bAllowTimeDilation is set to false.
```

<a id="sym-1303577"></a>

## AWorldSettings::SetAllowTimeDilation

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 879 · prototype

```
void AWorldSettings::SetAllowTimeDilation(bool NewAllowTimeDilation)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364212)

Комментарий исходника

```
Sets whether or not Time Dilation is allowed. When true, GetEffectiveTimeDilation() will return the time dilation as determined by the various dilation factors, when false it will return 1.0f.
```

<a id="sym-1303578"></a>

## AWorldSettings::SetCinematicTimeDilation

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 882 · prototype

```
float AWorldSettings::SetCinematicTimeDilation(float NewCinematicTimeDilation)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364211)

Комментарий исходника

```
Sets the cinematic time dilation value (subject to clamping). Returns the final value that was set (which may be clamped) even if bAllowTimeDilation is set to false.
```

<a id="sym-1303579"></a>

## AWorldSettings::GetNavigationSystemConfig

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 886 · function

```
UNavigationSystemConfig * const AWorldSettings::GetNavigationSystemConfig() const
```

Выбирает возвращаемое выражение по условию NavigationSystemConfigOverride. При истинном условии вычисляется NavigationSystemConfigOverride, при ложном — NavigationSystemConfig.

AST · строки 886–886

```
886 Возвращает NavigationSystemConfigOverride ? NavigationSystemConfigOverride : NavigationSystemConfig
```

<a id="sym-1303580"></a>

## AWorldSettings::SetNavigationSystemConfigOverride

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 892 · prototype

```
void AWorldSettings::SetNavigationSystemConfigOverride(UNavigationSystemConfig * NewConfig)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364235)

Комментарий исходника

```
Sets a configuration override for NavigationSystem's creation. 
If set, GetNavigationSystemConfig will return this configuration instead NavigationSystemConfig.
```

<a id="sym-1303581"></a>

## AWorldSettings::GetNavigationSystemConfigOverride

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 895 · function

```
const UNavigationSystemConfig * AWorldSettings::GetNavigationSystemConfigOverride() const
```

AST · строки 895–895

```
895 Возвращает NavigationSystemConfigOverride
```

<a id="sym-1303582"></a>

## AWorldSettings::IsNavigationSystemEnabled

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 898 · prototype

```
bool AWorldSettings::IsNavigationSystemEnabled() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364234)

Комментарий исходника

```
@return whether given world is configured to host any NavigationSystem
```

<a id="sym-1303583"></a>

## AWorldSettings::IsAISystemEnabled

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 901 · function

```
bool AWorldSettings::IsAISystemEnabled() const
```

AST · строки 901–901

```
901 Возвращает bEnableAISystem
```

<a id="sym-1303584"></a>

## AWorldSettings::AreWorldBoundsChecksEnabled

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 904 · prototype

```
bool AWorldSettings::AreWorldBoundsChecksEnabled() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364236)

Комментарий исходника

```
@return whether given world is restricting actors to +-HALF_WORLD_MAX bounds, destroying actors that move below KillZ
```

<a id="sym-1303585"></a>

## AWorldSettings::NotifyBeginPlay

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 909 · prototype

```
void AWorldSettings::NotifyBeginPlay()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364213)

Комментарий исходника

```
Called from GameStateBase, calls BeginPlay on all actors
```

<a id="sym-1303586"></a>

## AWorldSettings::NotifyMatchStarted

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 914 · prototype

```
void AWorldSettings::NotifyMatchStarted()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364214)

Комментарий исходника

```
Called from GameStateBase, used to notify native classes of match startup (such as level scripting)
```

<a id="sym-1303587"></a>

## AWorldSettings::AddAssetUserData

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 917 · prototype

```
void AWorldSettings::AddAssetUserData(UAssetUserData * InUserData)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364218)

Комментарий исходника

```
~ Begin IInterface_AssetUserData Interface
```

<a id="sym-1303588"></a>

## AWorldSettings::RemoveUserDataOfClass

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 918 · prototype

```
void AWorldSettings::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364231)

<a id="sym-1303589"></a>

## AWorldSettings::GetAssetUserDataOfClass

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 919 · prototype

```
UAssetUserData * AWorldSettings::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364219)

<a id="sym-1303590"></a>

## AWorldSettings::GetAssetUserDataArray

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 920 · prototype

```
const TArray<UAssetUserData * > * AWorldSettings::GetAssetUserDataArray() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364220)

<a id="sym-1303591"></a>

## AWorldSettings::GetHierarchicalLODSetup

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 924 · prototype

```
const TArray<FHierarchicalSimplification> & AWorldSettings::GetHierarchicalLODSetup() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364221)

<a id="sym-1303592"></a>

## AWorldSettings::GetHierarchicalLODSetup

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 925 · prototype

```
TArray<FHierarchicalSimplification> & AWorldSettings::GetHierarchicalLODSetup()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364222)

<a id="sym-1303593"></a>

## AWorldSettings::GetNumHierarchicalLODLevels

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 926 · prototype

```
int32 AWorldSettings::GetNumHierarchicalLODLevels() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364223)

<a id="sym-1303594"></a>

## AWorldSettings::GetHierarchicalLODBaseMaterial

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 927 · prototype

```
UMaterialInterface * AWorldSettings::GetHierarchicalLODBaseMaterial() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364224)

<a id="sym-1303595"></a>

## AWorldSettings::ResetHierarchicalLODSetup

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 928 · prototype

```
void AWorldSettings::ResetHierarchicalLODSetup()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364225)

<a id="sym-1303596"></a>

## AWorldSettings::SaveDefaultWorldPartitionSettings

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 930 · prototype

```
void AWorldSettings::SaveDefaultWorldPartitionSettings()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364226)

<a id="sym-1303597"></a>

## AWorldSettings::ResetDefaultWorldPartitionSettings

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 931 · prototype

```
void AWorldSettings::ResetDefaultWorldPartitionSettings()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364229)

<a id="sym-1303598"></a>

## AWorldSettings::GetDefaultWorldPartitionSettings

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 932 · prototype

```
const FWorldPartitionPerWorldSettings * AWorldSettings::GetDefaultWorldPartitionSettings() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364230)

<a id="sym-1303599"></a>

## AWorldSettings::GetPauserPlayerState

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 935 · function

```
class:APlayerState * AWorldSettings::GetPauserPlayerState() const
```

AST · строки 935–935

```
935 Возвращает PauserPlayerState
```

<a id="sym-1303600"></a>

## AWorldSettings::SetPauserPlayerState

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 936 · function

```
void AWorldSettings::SetPauserPlayerState(class APlayerState * PlayerState)
```

Выполняет присваивание PauserPlayerState из PlayerState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 936–936

```
936 Записывает в PauserPlayerState значение PlayerState
```

<a id="sym-1303601"></a>

## AWorldSettings::RewindForReplay

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 938 · prototype

```
void AWorldSettings::RewindForReplay()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364258)

<a id="sym-1303602"></a>

## AWorldSettings::HIDE_ACTOR_TRANSFORM_FUNCTIONS

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 943 · prototype

```
AWorldSettings::HIDE_ACTOR_TRANSFORM_FUNCTIONS()
```

[Одноимённые определения макроса](macros.md#macro-622)

Комментарий исходника

```
Hidden functions that don't make sense to use on this class.
```

<a id="sym-1303603"></a>

## AWorldSettings::Serialize

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 945 · prototype

```
void AWorldSettings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364217)

<a id="sym-1303604"></a>

## AWorldSettings::InternalPostPropertyChanged

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 948 · prototype

```
void AWorldSettings::InternalPostPropertyChanged(FName PropertyName)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364243)

<a id="sym-1303605"></a>

## AWorldSettings::AdjustNumberOfBookmarks

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 950 · prototype

```
void AWorldSettings::AdjustNumberOfBookmarks()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364253)

<a id="sym-1303606"></a>

## AWorldSettings::UpdateNumberOfBookmarks

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 951 · prototype

```
void AWorldSettings::UpdateNumberOfBookmarks()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364254)

<a id="sym-1303607"></a>

## AWorldSettings::SanitizeBookmarkClasses

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 953 · prototype

```
void AWorldSettings::SanitizeBookmarkClasses()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364255)

<a id="sym-1303608"></a>

## AWorldSettings::UpdateBookmarkClass

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 954 · prototype

```
void AWorldSettings::UpdateBookmarkClass()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364256)

<a id="sym-1303609"></a>

## AWorldSettings::GetAISystemClassName

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 985 · prototype

```
FSoftClassPath AWorldSettings::GetAISystemClassName() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364257)

<a id="sym-1303610"></a>

## AWorldSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 993 · prototype

```
AWorldSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FOnBookmarkClassChanged,AWorldSettings *)
```

Явное объявление · строки 993–993

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBookmarkClassChanged,AWorldSettings *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1303611"></a>

## AWorldSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 996 · prototype

```
AWorldSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FOnNumberOfBookmarksChanged,AWorldSettings *)
```

Явное объявление · строки 996–996

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNumberOfBookmarksChanged,AWorldSettings *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1303612"></a>

## AWorldSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 999 · prototype

```
AWorldSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FOnDefaultBookmarkChanged,AWorldSettings *)
```

Явное объявление · строки 999–999

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDefaultBookmarkChanged,AWorldSettings *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1303613"></a>

## AWorldSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 1003 · prototype

```
AWorldSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FOnNaniteSettingsChanged,AWorldSettings *)
```

Явное объявление · строки 1003–1003

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNaniteSettingsChanged,AWorldSettings *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1303614"></a>

## AWorldSettings::GetMaxNumberOfBookmarks

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 1006 · function

```
const int32 AWorldSettings::GetMaxNumberOfBookmarks() const
```

AST · строки 1006–1009

```
1008 Возвращает MaxNumberOfBookmarks
```

<a id="sym-1303615"></a>

## AWorldSettings::GetDefaultBookmarkClass

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 1011 · function

```
TSubclassOf<class UBookmarkBase> AWorldSettings::GetDefaultBookmarkClass() const
```

AST · строки 1011–1014

```
1013 Возвращает DefaultBookmarkClass
```

<a id="sym-1303616"></a>

## AWorldSettings::GetBookmarks

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 1020 · function

```
const TArray<class UBookmarkBase * > & AWorldSettings::GetBookmarks() const
```

Границы Ctags · строки 1020–1023

```
1022 Возвращает BookmarkArray
```

<a id="sym-1303617"></a>

## AWorldSettings::CompactBookmarks

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 1031 · prototype

```
void AWorldSettings::CompactBookmarks()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364245)

Комментарий исходника

```
Attempts to move bookmarks such that all bookmarks are adjacent in memory.

Note, this will not rearrange any valid Bookmarks inside the mapped range, but
may move bookmarks outside that range to fill up mapped bookmarks.
```

<a id="sym-1303618"></a>

## AWorldSettings::GetOrAddBookmark

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 1043 · prototype

```
class:UBookmarkBase * AWorldSettings::GetOrAddBookmark(const uint32 BookmarkIndex,const bool bRecreateOnClassMismatch)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364247)

Комментарий исходника

```
Gets the bookmark at the specified index, creating it if a bookmark doesn't exist.

This will fail if the specified index is greater than MaxNumberOfBookmarks.

For "plain" access that doesn't cause reallocation, use GetBookmarks

@param bRecreateOnClassMismatch	Whether or not we should recreate an existing bookmark if it's class
								doesn't match the default bookmark class.
```

<a id="sym-1303619"></a>

## AWorldSettings::AddBookmark

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 1058 · prototype

```
class:UBookmarkBase * AWorldSettings::AddBookmark(const TSubclassOf<UBookmarkBase> BookmarkClass,const bool bExpandIfNecessary)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364248)

Комментарий исходника

```
Creates and adds a new bookmark of a different class.

When the bookmark's class is not of the same class as the default bookmark class, the bookmark
will be removed on the next update.
This will fail if we've overrun MaxNumberOfBookmarks.

@param	BookmarkClass	Class of the new bookmark.
@param	bExpandIfNecessary	Will increase MaxNumberOfBookmarks if there's not enough add another.

@return	The bookmark that was created.
		Will be nullptr on failure.
```

<a id="sym-1303620"></a>

## AWorldSettings::ClearBookmark

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 1063 · prototype

```
void AWorldSettings::ClearBookmark(const uint32 BookmarkIndex)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364249)

Комментарий исходника

```
Clears the reference to the bookmark from the specified index.
```

<a id="sym-1303621"></a>

## AWorldSettings::ClearAllBookmarks

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 1068 · prototype

```
void AWorldSettings::ClearAllBookmarks()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364250)

Комментарий исходника

```
Clears all references to current bookmarks.
```

<a id="sym-1303622"></a>

## AWorldSettings::GetDefaultBookmark

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 1074 · prototype

```
class:UBookmarkBase * AWorldSettings::GetDefaultBookmark() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364251)

Комментарий исходника

```
Get the bookmark that will be applied when the map is opened in the editor.
```

<a id="sym-1303623"></a>

## AWorldSettings::SetDefaultBookmark

Source/Runtime/Engine/Classes/GameFramework/WorldSettings.h, строка 1079 · prototype

```
void AWorldSettings::SetDefaultBookmark(class UBookmarkBase * InDefaultBookmark)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364252)

Комментарий исходника

```
Set the bookmark that will be applied when the map is opened in the editor.
```

<a id="sym-1303624"></a>

## UHapticFeedbackEffect_Base::Initialize

Source/Runtime/Engine/Classes/Haptics/HapticFeedbackEffect_Base.h, строка 18 · function

```
void UHapticFeedbackEffect_Base::Initialize(FHapticFeedbackBuffer & HapticBuffer)
```

Границы Ctags · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1303625"></a>

## UHapticFeedbackEffect_Base::GetValues

Source/Runtime/Engine/Classes/Haptics/HapticFeedbackEffect_Base.h, строка 20 · prototype

```
void UHapticFeedbackEffect_Base::GetValues(const float EvalTime,FHapticFeedbackValues & Values)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327477)

<a id="sym-1303626"></a>

## UHapticFeedbackEffect_Base::GetDuration

Source/Runtime/Engine/Classes/Haptics/HapticFeedbackEffect_Base.h, строка 22 · prototype

```
float UHapticFeedbackEffect_Base::GetDuration() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327478)

<a id="sym-1303627"></a>

## FActiveHapticFeedbackEffect::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Haptics/HapticFeedbackEffect_Base.h, строка 29 · prototype

```
FActiveHapticFeedbackEffect::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1303628"></a>

## FActiveHapticFeedbackEffect::FActiveHapticFeedbackEffect

Source/Runtime/Engine/Classes/Haptics/HapticFeedbackEffect_Base.h, строка 34 · function

```
FActiveHapticFeedbackEffect::FActiveHapticFeedbackEffect()
```

AST · строки 34–39

```
35 Инициализирует — : HapticEffect(nullptr) , PlayTime(0.f) , Scale(1.f)
38 Пустое тело функции.
```

<a id="sym-1303629"></a>

## FActiveHapticFeedbackEffect::FActiveHapticFeedbackEffect

Source/Runtime/Engine/Classes/Haptics/HapticFeedbackEffect_Base.h, строка 41 · function

```
FActiveHapticFeedbackEffect::FActiveHapticFeedbackEffect(UHapticFeedbackEffect_Base * InEffect,float InScale,bool bInLoop)
```

AST · строки 41–48

```
42 Инициализирует — : HapticEffect(InEffect) , bLoop(bInLoop) , PlayTime(0.f)
46 Записывает в Scale значение FMath::Clamp(InScale, 0.f, 10.f)
47 Вызывает HapticEffect->Initialize(HapticBuffer)
```

<a id="sym-1303630"></a>

## FActiveHapticFeedbackEffect::Restart

Source/Runtime/Engine/Classes/Haptics/HapticFeedbackEffect_Base.h, строка 50 · function

```
void FActiveHapticFeedbackEffect::Restart()
```

AST · строки 50–54

```
52 Записывает в PlayTime значение 0.f
53 Вызывает HapticEffect->Initialize(HapticBuffer)
```

<a id="sym-1303631"></a>

## FActiveHapticFeedbackEffect::Update

Source/Runtime/Engine/Classes/Haptics/HapticFeedbackEffect_Base.h, строка 56 · prototype

```
bool FActiveHapticFeedbackEffect::Update(const float DeltaTime,struct FHapticFeedbackValues & Values)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327475)

<a id="sym-1303632"></a>

## UHapticFeedbackEffect_Buffer::~UHapticFeedbackEffect_Buffer

Source/Runtime/Engine/Classes/Haptics/HapticFeedbackEffect_Buffer.h, строка 22 · prototype

```
UHapticFeedbackEffect_Buffer::~UHapticFeedbackEffect_Buffer()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327483)

<a id="sym-1303633"></a>

## UHapticFeedbackEffect_Buffer::GetValues

Source/Runtime/Engine/Classes/Haptics/HapticFeedbackEffect_Buffer.h, строка 24 · prototype

```
void UHapticFeedbackEffect_Buffer::GetValues(const float EvalTime,FHapticFeedbackValues & Values)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327485)

<a id="sym-1303634"></a>

## UHapticFeedbackEffect_Buffer::GetDuration

Source/Runtime/Engine/Classes/Haptics/HapticFeedbackEffect_Buffer.h, строка 26 · prototype

```
float UHapticFeedbackEffect_Buffer::GetDuration() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327486)

<a id="sym-1303635"></a>

## UHapticFeedbackEffect_Buffer::Initialize

Source/Runtime/Engine/Classes/Haptics/HapticFeedbackEffect_Buffer.h, строка 28 · prototype

```
void UHapticFeedbackEffect_Buffer::Initialize(FHapticFeedbackBuffer & HapticBuffer)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327484)

<a id="sym-1303636"></a>

## FHapticFeedbackDetails_Curve::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Haptics/HapticFeedbackEffect_Curve.h, строка 16 · prototype

```
FHapticFeedbackDetails_Curve::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1303637"></a>

## FHapticFeedbackDetails_Curve::FHapticFeedbackDetails_Curve

Source/Runtime/Engine/Classes/Haptics/HapticFeedbackEffect_Curve.h, строка 26 · function

```
FHapticFeedbackDetails_Curve::FHapticFeedbackDetails_Curve()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-1303638"></a>

## UHapticFeedbackEffect_Curve::GetValues

Source/Runtime/Engine/Classes/Haptics/HapticFeedbackEffect_Curve.h, строка 39 · prototype

```
void UHapticFeedbackEffect_Curve::GetValues(const float EvalTime,FHapticFeedbackValues & Values)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327480)

<a id="sym-1303639"></a>

## UHapticFeedbackEffect_Curve::GetDuration

Source/Runtime/Engine/Classes/Haptics/HapticFeedbackEffect_Curve.h, строка 41 · prototype

```
float UHapticFeedbackEffect_Curve::GetDuration() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327481)

<a id="sym-1303640"></a>

## UHapticFeedbackEffect_SoundWave::~UHapticFeedbackEffect_SoundWave

Source/Runtime/Engine/Classes/Haptics/HapticFeedbackEffect_SoundWave.h, строка 25 · prototype

```
UHapticFeedbackEffect_SoundWave::~UHapticFeedbackEffect_SoundWave()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327488)

<a id="sym-1303641"></a>

## UHapticFeedbackEffect_SoundWave::Initialize

Source/Runtime/Engine/Classes/Haptics/HapticFeedbackEffect_SoundWave.h, строка 27 · prototype

```
void UHapticFeedbackEffect_SoundWave::Initialize(FHapticFeedbackBuffer & HapticBuffer)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327489)

<a id="sym-1303642"></a>

## UHapticFeedbackEffect_SoundWave::GetValues

Source/Runtime/Engine/Classes/Haptics/HapticFeedbackEffect_SoundWave.h, строка 29 · prototype

```
void UHapticFeedbackEffect_SoundWave::GetValues(const float EvalTime,FHapticFeedbackValues & Values)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327490)

<a id="sym-1303643"></a>

## UHapticFeedbackEffect_SoundWave::GetDuration

Source/Runtime/Engine/Classes/Haptics/HapticFeedbackEffect_SoundWave.h, строка 31 · prototype

```
float UHapticFeedbackEffect_SoundWave::GetDuration() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327491)

<a id="sym-1303644"></a>

## UHapticFeedbackEffect_SoundWave::PrepareSoundWaveBuffer

Source/Runtime/Engine/Classes/Haptics/HapticFeedbackEffect_SoundWave.h, строка 34 · prototype

```
void UHapticFeedbackEffect_SoundWave::PrepareSoundWaveBuffer()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327492)

<a id="sym-1303645"></a>

## UHapticFeedbackEffect_SoundWave::PrepareSoundWaveMonoBuffer

Source/Runtime/Engine/Classes/Haptics/HapticFeedbackEffect_SoundWave.h, строка 35 · prototype

```
void UHapticFeedbackEffect_SoundWave::PrepareSoundWaveMonoBuffer(uint8 * PCMData,int32 RawPCMDataSize)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327493)

<a id="sym-1303646"></a>

## UHapticFeedbackEffect_SoundWave::PrepareSoundWaveStereoBuffer

Source/Runtime/Engine/Classes/Haptics/HapticFeedbackEffect_SoundWave.h, строка 36 · prototype

```
void UHapticFeedbackEffect_SoundWave::PrepareSoundWaveStereoBuffer(uint8 * PCMData,int32 RawPCMDataSize)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327494)

<a id="sym-1303647"></a>

## IPhysicsComponent::GetPhysicsObjectById

Source/Runtime/Engine/Classes/Interfaces/IPhysicsComponent.h, строка 25 · prototype

```
Chaos::FPhysicsObject * IPhysicsComponent::GetPhysicsObjectById(Chaos::FPhysicsObjectId Id) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1303648"></a>

## IPhysicsComponent::GetPhysicsObjectByName

Source/Runtime/Engine/Classes/Interfaces/IPhysicsComponent.h, строка 26 · prototype

```
Chaos::FPhysicsObject * IPhysicsComponent::GetPhysicsObjectByName(const FName & Name) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1303649"></a>

## IPhysicsComponent::GetAllPhysicsObjects

Source/Runtime/Engine/Classes/Interfaces/IPhysicsComponent.h, строка 27 · prototype

```
TArray<Chaos::FPhysicsObject * > IPhysicsComponent::GetAllPhysicsObjects() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1303650"></a>

## IPhysicsComponent::GetIdFromGTParticle

Source/Runtime/Engine/Classes/Interfaces/IPhysicsComponent.h, строка 29 · prototype

```
Chaos::FPhysicsObjectId IPhysicsComponent::GetIdFromGTParticle(Chaos::FGeometryParticle * Particle) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1303651"></a>

## IPhysicsComponent::MigratePhysicsState

Source/Runtime/Engine/Classes/Interfaces/IPhysicsComponent.h, строка 34 · prototype

```
void IPhysicsComponent::MigratePhysicsState(FArchive & Ar)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1303652"></a>

## IPhysicsComponent::ApplyMigratedPhysicsState

Source/Runtime/Engine/Classes/Interfaces/IPhysicsComponent.h, строка 35 · prototype

```
void IPhysicsComponent::ApplyMigratedPhysicsState(Chaos::FSerializedDataBufferPtr MigratedStateData=nullptr)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1303653"></a>

## GetAllPhysicsObjectsById

Source/Runtime/Engine/Classes/Interfaces/IPhysicsComponent.h, строка 42 · function

```
TArray<Chaos::FPhysicsObjectHandle> GetAllPhysicsObjectsById(IPhysicsComponent * Component,const TArray<TId> & AllIds)
```

AST · строки 42–69

```
44 Объявляет — constexpr bool bIsId = std::is_same_v<TId, Chaos::FPhysicsObjectId>;
45 Объявляет — constexpr bool bIsName = std::is_same_v<TId, FName>;
47 Операция — static_assert(bIsId || bIsName, "Invalid ID type passed to GetAllPhysicsObjectsById");
48 Если (!Component)
50   Возвращает {}
53 Объявляет — TArray<Chaos::FPhysicsObjectHandle> Objects;
54 Вызывает Objects.Reserve(AllIds.Num())
56 Перебор — for (const TId& Id : AllIds)
58   Если (bIsId)
60     Вызывает Objects.Add(Component->GetPhysicsObjectById(Id))
62   Иначе
62     Если (bIsName)
64       Вызывает Objects.Add(Component->GetPhysicsObjectByName(Id))
68 Возвращает Objects
```

<a id="sym-1303654"></a>

## IInterface_ActorSubobject::GENERATED_IINTERFACE_BODY

Source/Runtime/Engine/Classes/Interfaces/Interface_ActorSubobject.h, строка 23 · function

```
IInterface_ActorSubobject::GENERATED_IINTERFACE_BODY()
```

Границы Ctags · строки 23–25

```
25 Пустое тело функции.
```

<a id="sym-1303655"></a>

## IInterface_ActorSubobject::OnDestroyedFromReplication

Source/Runtime/Engine/Classes/Interfaces/Interface_ActorSubobject.h, строка 26 · function

```
void IInterface_ActorSubobject::OnDestroyedFromReplication()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1303656"></a>

## IInterface_AssetUserData::GENERATED_IINTERFACE_BODY

Source/Runtime/Engine/Classes/Interfaces/Interface_AssetUserData.h, строка 24 · prototype

```
IInterface_AssetUserData::GENERATED_IINTERFACE_BODY()
```

[Одноимённые определения макроса](macros.md#macro-575)

<a id="sym-1303657"></a>

## IInterface_AssetUserData::GetAssetUserDataOfClass

Source/Runtime/Engine/Classes/Interfaces/Interface_AssetUserData.h, строка 36 · prototype

```
UAssetUserData * IInterface_AssetUserData::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329942)

Комментарий исходника

```
Returns an instance of the provided AssetUserData class if it's contained in the target asset.

@param	InUserDataClass		UAssetUserData sub class to get

@return	The instance of the UAssetUserData class contained, or null if it doesn't exist
```

<a id="sym-1303658"></a>

## IInterface_AssetUserData::HasAssetUserDataOfClass

Source/Runtime/Engine/Classes/Interfaces/Interface_AssetUserData.h, строка 46 · prototype

```
bool IInterface_AssetUserData::HasAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329943)

Комментарий исходника

```
Checks whether or not an instance of the provided AssetUserData class is contained.

@param	InUserDataClass		UAssetUserData sub class to check for

@return	Whether or not an instance of InUserDataClass was found
```

<a id="sym-1303659"></a>

## IInterface_AssetUserData::AddAssetUserDataOfClass

Source/Runtime/Engine/Classes/Interfaces/Interface_AssetUserData.h, строка 56 · prototype

```
bool IInterface_AssetUserData::AddAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329944)

Комментарий исходника

```
Creates and adds an instance of the provided AssetUserData class to the target asset.

@param	InUserDataClass		UAssetUserData sub class to create

@return	Whether or not an instance of InUserDataClass was succesfully added
```

<a id="sym-1303660"></a>

## IInterface_AssetUserData::GetAssetUserDataArray

Source/Runtime/Engine/Classes/Interfaces/Interface_AssetUserData.h, строка 58 · prototype

```
const TArray<UAssetUserData * > * IInterface_AssetUserData::GetAssetUserDataArray() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329945)

<a id="sym-1303661"></a>

## IInterface_AssetUserData::GetAssetUserData

Source/Runtime/Engine/Classes/Interfaces/Interface_AssetUserData.h, строка 61 · function

```
T * IInterface_AssetUserData::GetAssetUserData()
```

AST · строки 61–64

```
63 Возвращает Cast<T>( GetAssetUserDataOfClass(T::StaticClass()) )
```

<a id="sym-1303662"></a>

## IInterface_AssetUserData::GetAssetUserDataChecked

Source/Runtime/Engine/Classes/Interfaces/Interface_AssetUserData.h, строка 67 · function

```
T * IInterface_AssetUserData::GetAssetUserDataChecked()
```

AST · строки 67–70

```
69 Возвращает CastChecked<T>(GetAssetUserDataOfClass(T::StaticClass()))
```

<a id="sym-1303663"></a>

## IInterface_AssetUserData::HasAssetUserData

Source/Runtime/Engine/Classes/Interfaces/Interface_AssetUserData.h, строка 73 · function

```
bool IInterface_AssetUserData::HasAssetUserData()
```

AST · строки 73–76

```
75 Возвращает HasAssetUserDataOfClass(T::StaticClass())
```

<a id="sym-1303664"></a>

## IInterface_AssetUserData::RemoveUserDataOfClass

Source/Runtime/Engine/Classes/Interfaces/Interface_AssetUserData.h, строка 78 · prototype

```
void IInterface_AssetUserData::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329946)

<a id="sym-1303665"></a>

## IInterface_AsyncCompilation::GENERATED_IINTERFACE_BODY

Source/Runtime/Engine/Classes/Interfaces/Interface_AsyncCompilation.h, строка 22 · prototype

```
IInterface_AsyncCompilation::GENERATED_IINTERFACE_BODY()
```

[Одноимённые определения макроса](macros.md#macro-575)

<a id="sym-1303666"></a>

## IBoneReferenceSkeletonProvider::GetSkeleton

Source/Runtime/Engine/Classes/Interfaces/Interface_BoneReferenceSkeletonProvider.h, строка 25 · function

```
class:USkeleton * IBoneReferenceSkeletonProvider::GetSkeleton(bool & bInvalidSkeletonIsError)
```

Возвращает результат GetSkeleton с аргументами bInvalidSkeletonIsError, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает GetSkeleton(bInvalidSkeletonIsError, nullptr)
```

<a id="sym-1303667"></a>

## IBoneReferenceSkeletonProvider::GetSkeleton

Source/Runtime/Engine/Classes/Interfaces/Interface_BoneReferenceSkeletonProvider.h, строка 35 · prototype

```
class:USkeleton * IBoneReferenceSkeletonProvider::GetSkeleton(bool & bInvalidSkeletonIsError,const class IPropertyHandle * PropertyHandle)
```

Явное объявление · строки 35–35

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1303668"></a>

## IInterface_CollisionDataProvider::GENERATED_IINTERFACE_BODY

Source/Runtime/Engine/Classes/Interfaces/Interface_CollisionDataProvider.h, строка 24 · function

```
IInterface_CollisionDataProvider::GENERATED_IINTERFACE_BODY()
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 24–32

```
32 Возвращает false
```

<a id="sym-1303669"></a>

## IInterface_CollisionDataProvider::GetTriMeshSizeEstimates

Source/Runtime/Engine/Classes/Interfaces/Interface_CollisionDataProvider.h, строка 39 · function

```
bool IInterface_CollisionDataProvider::GetTriMeshSizeEstimates(struct FTriMeshCollisionDataEstimates & OutTriMeshEstimates,bool bInUseAllTriData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-1303670"></a>

## IInterface_CollisionDataProvider::ContainsPhysicsTriMeshData

Source/Runtime/Engine/Classes/Interfaces/Interface_CollisionDataProvider.h, строка 45 · function

```
bool IInterface_CollisionDataProvider::ContainsPhysicsTriMeshData(bool InUseAllTriData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-1303671"></a>

## IInterface_CollisionDataProvider::PollAsyncPhysicsTriMeshData

Source/Runtime/Engine/Classes/Interfaces/Interface_CollisionDataProvider.h, строка 52 · function

```
bool IInterface_CollisionDataProvider::PollAsyncPhysicsTriMeshData(bool InUseAllTriData) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-1303672"></a>

## IInterface_CollisionDataProvider::WantsNegXTriMesh

Source/Runtime/Engine/Classes/Interfaces/Interface_CollisionDataProvider.h, строка 55 · function

```
bool IInterface_CollisionDataProvider::WantsNegXTriMesh()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–55

```
55 Возвращает false
```

<a id="sym-1303673"></a>

## IInterface_CollisionDataProvider::GetMeshId

Source/Runtime/Engine/Classes/Interfaces/Interface_CollisionDataProvider.h, строка 58 · function

```
void IInterface_CollisionDataProvider::GetMeshId(FString & OutMeshId)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1303674"></a>

## IInterface_PostProcessVolume::GENERATED_IINTERFACE_BODY

Source/Runtime/Engine/Classes/Interfaces/Interface_PostProcessVolume.h, строка 40 · prototype

```
IInterface_PostProcessVolume::GENERATED_IINTERFACE_BODY()
```

[Одноимённые определения макроса](macros.md#macro-575)

<a id="sym-1303675"></a>

## IInterface_PostProcessVolume::GetProperties

Source/Runtime/Engine/Classes/Interfaces/Interface_PostProcessVolume.h, строка 46 · prototype

```
FPostProcessVolumeProperties IInterface_PostProcessVolume::GetProperties() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1303676"></a>

## IInterface_PostProcessVolume::GetDebugName

Source/Runtime/Engine/Classes/Interfaces/Interface_PostProcessVolume.h, строка 48 · prototype

```
FString IInterface_PostProcessVolume::GetDebugName() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1303677"></a>

## IInterface_PreviewMeshProvider::SetPreviewMesh

Source/Runtime/Engine/Classes/Interfaces/Interface_PreviewMeshProvider.h, строка 28 · prototype

```
void IInterface_PreviewMeshProvider::SetPreviewMesh(USkeletalMesh * PreviewMesh,bool bMarkAsDirty=true)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1303678"></a>

## IInterface_PreviewMeshProvider::GetPreviewMesh

Source/Runtime/Engine/Classes/Interfaces/Interface_PreviewMeshProvider.h, строка 31 · prototype

```
USkeletalMesh * IInterface_PreviewMeshProvider::GetPreviewMesh() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1303679"></a>

## IInterface_PreviewMeshProvider::GetPreviewMesh

Source/Runtime/Engine/Classes/Interfaces/Interface_PreviewMeshProvider.h, строка 37 · function

```
USkeletalMesh * IInterface_PreviewMeshProvider::GetPreviewMesh(bool bFindIfNotSet=false)
```

AST · строки 37–37

```
37 Возвращает static_cast<const IInterface_PreviewMeshProvider*>(this)->GetPreviewMesh()
```

<a id="sym-1303680"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCharacterMovementBase,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1303681"></a>

## FMovementBaseInterfaceData::FMovementBaseInterfaceData

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.cpp, строка 10 · function

```
FMovementBaseInterfaceData::FMovementBaseInterfaceData()
```

AST · строки 10–14

```
11 Инициализирует — : PhysicsObjectOwner(nullptr) , BodyInstanceOwner(nullptr)
13 Пустое тело функции.
```

<a id="sym-1303682"></a>

## FMovementBaseInterfaceData::FMovementBaseInterfaceData

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.cpp, строка 16 · function

```
FMovementBaseInterfaceData::FMovementBaseInterfaceData(const FMovementBaseInterfaceData * OtherMovementBaseData)
```

AST · строки 16–28

```
18 Если (OtherMovementBaseData)
20   Записывает в BodyInstanceOwner значение OtherMovementBaseData->BodyInstanceOwner
21   Записывает в PhysicsObjectOwner значение OtherMovementBaseData->PhysicsObjectOwner
23 Иначе
25   Записывает в BodyInstanceOwner значение nullptr
26   Записывает в PhysicsObjectOwner значение nullptr
```

<a id="sym-1303683"></a>

## FMovementBaseInterfaceData::FMovementBaseInterfaceData

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.cpp, строка 30 · function

```
FMovementBaseInterfaceData::FMovementBaseInterfaceData(TObjectPtr<UObject> PhysicsObjectOwner)
```

Передаёт управление Set с аргументами PhysicsObjectOwner. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает Set(PhysicsObjectOwner)
```

<a id="sym-1303684"></a>

## FMovementBaseInterfaceData::FMovementBaseInterfaceData

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.cpp, строка 35 · function

```
FMovementBaseInterfaceData::FMovementBaseInterfaceData(TObjectPtr<UObject> PhysicsObjectOwner,IPhysicsBodyInstanceOwner * PhysicsBodyInstanceOwner)
```

AST · строки 35–39

```
36 Инициализирует — : PhysicsObjectOwner(PhysicsObjectOwner) , BodyInstanceOwner(PhysicsBodyInstanceOwner)
38 Пустое тело функции.
```

<a id="sym-1303685"></a>

## FMovementBaseInterfaceData::operator ==

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.cpp, строка 41 · function

```
bool FMovementBaseInterfaceData::operator ==(const FMovementBaseInterfaceData & Other) const
```

AST · строки 41–44

```
43 Возвращает PhysicsObjectOwner == Other.PhysicsObjectOwner && BodyInstanceOwner == Other.BodyInstanceOwner
```

<a id="sym-1303686"></a>

## FMovementBaseInterfaceData::operator !=

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.cpp, строка 46 · function

```
bool FMovementBaseInterfaceData::operator !=(const FMovementBaseInterfaceData & Other) const
```

AST · строки 46–49

```
48 Возвращает !(FMovementBaseInterfaceData::operator==(Other))
```

<a id="sym-1303687"></a>

## FMovementBaseInterfaceData::IsValid

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.cpp, строка 51 · function

```
bool FMovementBaseInterfaceData::IsValid() const
```

AST · строки 51–54

```
53 Возвращает PhysicsObjectOwner.IsValid() && BodyInstanceOwner != nullptr
```

<a id="sym-1303688"></a>

## FMovementBaseInterfaceData::Clear

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.cpp, строка 56 · function

```
void FMovementBaseInterfaceData::Clear()
```

AST · строки 56–60

```
58 Записывает в PhysicsObjectOwner значение nullptr
59 Записывает в BodyInstanceOwner значение nullptr
```

<a id="sym-1303689"></a>

## FMovementBaseInterfaceData::Set

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.cpp, строка 62 · function

```
void FMovementBaseInterfaceData::Set(TObjectPtr<UObject> NewPhysicsObjectOwner,const IPhysicsBodyInstanceOwner * NewPhysicsBodyInstanceOwner)
```

AST · строки 62–66

```
64 Записывает в PhysicsObjectOwner значение NewPhysicsObjectOwner
65 Записывает в BodyInstanceOwner значение NewPhysicsBodyInstanceOwner
```

<a id="sym-1303690"></a>

## FMovementBaseInterfaceData::Set

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.cpp, строка 68 · function

```
void FMovementBaseInterfaceData::Set(TObjectPtr<UObject> NewPhysicsObjectOwner)
```

AST · строки 68–93

```
70 Объявляет — IPhysicsBodyInstanceOwner* NewBodyInstanceOwner = nullptr;
72 Если (NewPhysicsObjectOwner)
75   Если (IPhysicsBodyInstanceOwnerResolver* PhysicsObjectOwnerResolver = Cast<IPhysicsBodyInstanceOwnerResolver>(NewPhysicsObjectOwner))
77     Объявляет — Chaos::FConstPhysicsObjectHandle PhysicsObject = nullptr;
78     Если (const IPhysicsComponent* PhysicsComponent = Cast<IPhysicsComponent>(NewPhysicsObjectOwner))
80       Записывает в PhysicsObject значение PhysicsComponent->GetPhysicsObjectById(0)
83     Записывает в NewBodyInstanceOwner значение PhysicsObjectOwnerResolver->ResolvePhysicsBodyInstanceOwner(PhysicsObject)
85   Иначе
87     Вызывает UE_LOGF(LogCharacterMovementBase, Warning, "%ls: UObject passed into FMovementBaseInterfaceData::Set is expected to implement IPhysicsBodyInstanceOwnerResolver. If the Object passed in implements IPhysicsBodyInstanceOwner directly consider using FMovementBaseInterfaceData::Set(TObjectPtr<UObject> NewPhysicsObjectOwner, const IPhysicsBodyInstanceOwner* NewPhysicsBodyInstanceOwner) instead.", *GetNameSafe(NewPhysicsObjectOwner))
91 Записывает в PhysicsObjectOwner значение NewPhysicsObjectOwner
92 Записывает в BodyInstanceOwner значение NewBodyInstanceOwner
```

<a id="sym-1303691"></a>

## FMovementBaseInterfaceData::GetBodyInstanceOwner

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.cpp, строка 95 · function

```
const IPhysicsBodyInstanceOwner * FMovementBaseInterfaceData::GetBodyInstanceOwner() const
```

AST · строки 95–98

```
97 Возвращает PhysicsObjectOwner.IsValid() ? BodyInstanceOwner : nullptr
```

<a id="sym-1303692"></a>

## FMovementBaseInterfaceData::GetMovementBaseObject

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.cpp, строка 100 · function

```
UObject * FMovementBaseInterfaceData::GetMovementBaseObject() const
```

AST · строки 100–103

```
102 Возвращает IsValid() ? BodyInstanceOwner->GetSourceObject() : nullptr
```

<a id="sym-1303693"></a>

## FMovementBaseInterfaceData::GetMovementBaseObjectOwner

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.cpp, строка 105 · function

```
UObject * FMovementBaseInterfaceData::GetMovementBaseObjectOwner() const
```

AST · строки 105–108

```
107 Возвращает IsValid() ? BodyInstanceOwner->GetSourceObjectOwner() : nullptr
```

<a id="sym-1303694"></a>

## FMovementBaseInterfaceData::FMovementBaseInterfaceData

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.h, строка 25 · prototype

```
UE_API FMovementBaseInterfaceData::FMovementBaseInterfaceData()
```

[Разбор связанной реализации](symbols-1304.md#sym-1303681)

<a id="sym-1303695"></a>

## FMovementBaseInterfaceData::FMovementBaseInterfaceData

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.h, строка 26 · prototype

```
UE_API FMovementBaseInterfaceData::FMovementBaseInterfaceData(const FMovementBaseInterfaceData * OtherMovementBaseData)
```

[Разбор связанной реализации](symbols-1304.md#sym-1303682)

<a id="sym-1303696"></a>

## FMovementBaseInterfaceData::FMovementBaseInterfaceData

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.h, строка 27 · prototype

```
UE_API FMovementBaseInterfaceData::FMovementBaseInterfaceData(TObjectPtr<UObject> PhysicsObjectOwner)
```

[Разбор связанной реализации](symbols-1304.md#sym-1303683)

<a id="sym-1303697"></a>

## FMovementBaseInterfaceData::FMovementBaseInterfaceData

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.h, строка 28 · prototype

```
UE_API FMovementBaseInterfaceData::FMovementBaseInterfaceData(TObjectPtr<UObject> PhysicsObjectOwner,IPhysicsBodyInstanceOwner * PhysicsBodyInstanceOwner)
```

[Разбор связанной реализации](symbols-1304.md#sym-1303684)

<a id="sym-1303698"></a>

## FMovementBaseInterfaceData::operator ==

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.h, строка 30 · prototype

```
UE_API bool FMovementBaseInterfaceData::operator ==(const FMovementBaseInterfaceData & Other) const
```

[Разбор связанной реализации](symbols-1304.md#sym-1303685)

<a id="sym-1303699"></a>

## FMovementBaseInterfaceData::operator !=

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.h, строка 31 · prototype

```
UE_API bool FMovementBaseInterfaceData::operator !=(const FMovementBaseInterfaceData & Other) const
```

[Разбор связанной реализации](symbols-1304.md#sym-1303686)

<a id="sym-1303700"></a>

## FMovementBaseInterfaceData::operator bool

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.h, строка 32 · function

```
FMovementBaseInterfaceData::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 32–32

```
32 Возвращает IsValid()
```

<a id="sym-1303701"></a>

## FMovementBaseInterfaceData::operator ->

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.h, строка 35 · function

```
const IPhysicsBodyInstanceOwner * FMovementBaseInterfaceData::operator ->() const
```

AST · строки 35–40

```
37 Объявляет — const IPhysicsBodyInstanceOwner* Resolved = GetBodyInstanceOwner();
38 Вызывает check(Resolved)
39 Возвращает Resolved
```

<a id="sym-1303702"></a>

## FMovementBaseInterfaceData::IsValid

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.h, строка 43 · prototype

```
UE_API bool FMovementBaseInterfaceData::IsValid() const
```

[Разбор связанной реализации](symbols-1304.md#sym-1303687)

Комментарий исходника

```
Returns true if this struct has all relevant movement base data set
```

<a id="sym-1303703"></a>

## FMovementBaseInterfaceData::Clear

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.h, строка 46 · prototype

```
UE_API void FMovementBaseInterfaceData::Clear()
```

[Разбор связанной реализации](symbols-1304.md#sym-1303688)

Комментарий исходника

```
Clears relevant movement base data
```

<a id="sym-1303704"></a>

## FMovementBaseInterfaceData::Set

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.h, строка 49 · prototype

```
UE_API void FMovementBaseInterfaceData::Set(TObjectPtr<UObject> NewPhysicsObjectOwner,const IPhysicsBodyInstanceOwner * NewPhysicsBodyInstanceOwner)
```

[Разбор связанной реализации](symbols-1304.md#sym-1303689)

Комментарий исходника

```
Sets relevant movement base data
```

<a id="sym-1303705"></a>

## FMovementBaseInterfaceData::Set

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.h, строка 55 · prototype

```
UE_API void FMovementBaseInterfaceData::Set(TObjectPtr<UObject> NewPhysicsObjectOwner)
```

[Разбор связанной реализации](symbols-1304.md#sym-1303690)

Комментарий исходника

```
Sets relevant movement base data. 
Uses IPhysicsBodyInstanceOwnerResolver and IPhysicsComponent to find and set IPhysicsBodyInstanceOwner
```

<a id="sym-1303706"></a>

## FMovementBaseInterfaceData::GetBodyInstanceOwner

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.h, строка 61 · prototype

```
UE_API const IPhysicsBodyInstanceOwner * FMovementBaseInterfaceData::GetBodyInstanceOwner() const
```

[Разбор связанной реализации](symbols-1304.md#sym-1303691)

Комментарий исходника

```
Returns IPhysicsBodyInstanceOwner that implements movement base functionality
Note: The IPhysicsBodyInstanceOwner returned is only valid if the PhysicsObjectOwner is as well so the IPhysicsBodyInstanceOwner returned shouldn't be cached
```

<a id="sym-1303707"></a>

## FMovementBaseInterfaceData::GetMovementBaseObject

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.h, строка 66 · prototype

```
UE_API UObject * FMovementBaseInterfaceData::GetMovementBaseObject() const
```

[Разбор связанной реализации](symbols-1304.md#sym-1303692)

Комментарий исходника

```
Helper function that returns UObject that owns movement base functionality
```

<a id="sym-1303708"></a>

## FMovementBaseInterfaceData::GetMovementBaseObjectOwner

Source/Runtime/Engine/Classes/Interfaces/MovementBaseInterface.h, строка 71 · prototype

```
UE_API UObject * FMovementBaseInterfaceData::GetMovementBaseObjectOwner() const
```

[Разбор связанной реализации](symbols-1304.md#sym-1303693)

Комментарий исходника

```
Helper function that returns the owner of the UObject that owns movement base functionality
```

<a id="sym-1303709"></a>

## INetworkPredictionInterface::GENERATED_IINTERFACE_BODY

Source/Runtime/Engine/Classes/Interfaces/NetworkPredictionInterface.h, строка 23 · prototype

```
INetworkPredictionInterface::GENERATED_IINTERFACE_BODY()
```

[Одноимённые определения макроса](macros.md#macro-575)

<a id="sym-1303710"></a>

## INetworkPredictionInterface::ForcePositionUpdate

Source/Runtime/Engine/Classes/Interfaces/NetworkPredictionInterface.h, строка 33 · prototype

```
bool INetworkPredictionInterface::ForcePositionUpdate(float DeltaTime)
```

Явное объявление · строки 33–33

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1303711"></a>

## INetworkPredictionInterface::SmoothCorrection

Source/Runtime/Engine/Classes/Interfaces/NetworkPredictionInterface.h, строка 40 · prototype

```
void INetworkPredictionInterface::SmoothCorrection(const FVector & OldLocation,const FQuat & OldRotation,const FVector & NewLocation,const FQuat & NewRotation)
```

Явное объявление · строки 40–40

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1303712"></a>

## INetworkPredictionInterface::GetPredictionData_Client

Source/Runtime/Engine/Classes/Interfaces/NetworkPredictionInterface.h, строка 47 · prototype

```
class:FNetworkPredictionData_Client * INetworkPredictionInterface::GetPredictionData_Client() const
```

Явное объявление · строки 47–47

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1303713"></a>

## INetworkPredictionInterface::GetPredictionData_Server

Source/Runtime/Engine/Classes/Interfaces/NetworkPredictionInterface.h, строка 50 · prototype

```
class:FNetworkPredictionData_Server * INetworkPredictionInterface::GetPredictionData_Server() const
```

Явное объявление · строки 50–50

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1303714"></a>

## INetworkPredictionInterface::HasPredictionData_Client

Source/Runtime/Engine/Classes/Interfaces/NetworkPredictionInterface.h, строка 53 · prototype

```
bool INetworkPredictionInterface::HasPredictionData_Client() const
```

Явное объявление · строки 53–53

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1303715"></a>

## INetworkPredictionInterface::HasPredictionData_Server

Source/Runtime/Engine/Classes/Interfaces/NetworkPredictionInterface.h, строка 56 · prototype

```
bool INetworkPredictionInterface::HasPredictionData_Server() const
```

Явное объявление · строки 56–56

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1303716"></a>

## INetworkPredictionInterface::ResetPredictionData_Client

Source/Runtime/Engine/Classes/Interfaces/NetworkPredictionInterface.h, строка 59 · prototype

```
void INetworkPredictionInterface::ResetPredictionData_Client()
```

Явное объявление · строки 59–59

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1303717"></a>

## INetworkPredictionInterface::ResetPredictionData_Server

Source/Runtime/Engine/Classes/Interfaces/NetworkPredictionInterface.h, строка 62 · prototype

```
void INetworkPredictionInterface::ResetPredictionData_Server()
```

Явное объявление · строки 62–62

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1303718"></a>

## FNetworkPredictionData_Client::FNetworkPredictionData_Client

Source/Runtime/Engine/Classes/Interfaces/NetworkPredictionInterface.h, строка 71 · function

```
FNetworkPredictionData_Client::FNetworkPredictionData_Client()
```

AST · строки 71–73

```
72 Пустое тело функции.
```

<a id="sym-1303719"></a>

## FNetworkPredictionData_Client::~FNetworkPredictionData_Client

Source/Runtime/Engine/Classes/Interfaces/NetworkPredictionInterface.h, строка 75 · prototype

```
FNetworkPredictionData_Client::~FNetworkPredictionData_Client()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1303720"></a>

## FNetworkPredictionData_Client::AddStructReferencedObjects

Source/Runtime/Engine/Classes/Interfaces/NetworkPredictionInterface.h, строка 78 · function

```
void FNetworkPredictionData_Client::AddStructReferencedObjects(FReferenceCollector & Collector) const
```

Границы Ctags · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1303721"></a>

## FNetworkPredictionData_Server::FNetworkPredictionData_Server

Source/Runtime/Engine/Classes/Interfaces/NetworkPredictionInterface.h, строка 87 · function

```
FNetworkPredictionData_Server::FNetworkPredictionData_Server()
```

AST · строки 87–95

```
88 Инициализирует — : ServerTimeStamp(0.f) , ServerTimeBeginningForcedUpdates(0.f) , ServerTimeLastForcedUpdate(0.f) , bTriggeringForcedUpdates(false) , bForcedUpdateDurationExceeded(false) , bLastRequestNeedsForcedUpdates(false)
94 Пустое тело функции.
```

<a id="sym-1303722"></a>

## FNetworkPredictionData_Server::~FNetworkPredictionData_Server

Source/Runtime/Engine/Classes/Interfaces/NetworkPredictionInterface.h, строка 97 · prototype

```
FNetworkPredictionData_Server::~FNetworkPredictionData_Server()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1303723"></a>

## FNetworkPredictionData_Server::ResetForcedUpdateState

Source/Runtime/Engine/Classes/Interfaces/NetworkPredictionInterface.h, строка 99 · function

```
void FNetworkPredictionData_Server::ResetForcedUpdateState()
```

AST · строки 99–105

```
101 Записывает в ServerTimeBeginningForcedUpdates значение 0.0f
102 Записывает в ServerTimeLastForcedUpdate значение 0.0f
103 Записывает в bTriggeringForcedUpdates значение false
104 Записывает в bForcedUpdateDurationExceeded значение false
```

<a id="sym-1303724"></a>

## FNetworkPredictionData_Server::AddStructReferencedObjects

Source/Runtime/Engine/Classes/Interfaces/NetworkPredictionInterface.h, строка 108 · function

```
void FNetworkPredictionData_Server::AddStructReferencedObjects(FReferenceCollector & Collector) const
```

Границы Ctags · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-1303725"></a>

## FNetworkPredictionData_Server::Serialize

Source/Runtime/Engine/Classes/Interfaces/NetworkPredictionInterface.h, строка 131 · function

```
void FNetworkPredictionData_Server::Serialize(FArchive & Archive)
```

AST · строки 131–151

```
133 Если (Archive.IsMigratingRemoteObjects())
135   Операция — Archive << ServerTimeStamp
136   Операция — Archive << ServerTimeBeginningForcedUpdates
137   Операция — Archive << ServerTimeLastForcedUpdate
139   Объявляет — bool bTempTriggeringForcedUpdates = bTriggeringForcedUpdates;
140   Операция — Archive << bTempTriggeringForcedUpdates
141   Записывает в bTriggeringForcedUpdates значение bTempTriggeringForcedUpdates
143   Объявляет — bool bTempForcedUpdateDurationExceeded = bForcedUpdateDurationExceeded;
144   Операция — Archive << bTempForcedUpdateDurationExceeded
145   Записывает в bForcedUpdateDurationExceeded значение bTempForcedUpdateDurationExceeded
147   Объявляет — bool bTempLastRequestNeedsForcedUpdates = bLastRequestNeedsForcedUpdates;
148   Операция — Archive << bTempLastRequestNeedsForcedUpdates
149   Записывает в bLastRequestNeedsForcedUpdates значение bTempLastRequestNeedsForcedUpdates
```

<a id="sym-1303726"></a>

## IReplicatedObjectInterface::GENERATED_IINTERFACE_BODY

Source/Runtime/Engine/Classes/Interfaces/ReplicatedObjectInterface.h, строка 21 · function

```
IReplicatedObjectInterface::GENERATED_IINTERFACE_BODY()
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 21–23

```
23 Возвращает false
```

<a id="sym-1303727"></a>

## IReplicatedObjectInterface::OnLostRelevancy

Source/Runtime/Engine/Classes/Interfaces/ReplicatedObjectInterface.h, строка 24 · function

```
void IReplicatedObjectInterface::OnLostRelevancy()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1303728"></a>

## IReplicatedObjectInterface::IsStaticReplicator

Source/Runtime/Engine/Classes/Interfaces/ReplicatedObjectInterface.h, строка 25 · function

```
bool IReplicatedObjectInterface::IsStaticReplicator()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-1303729"></a>

## UBlueprintAsyncActionBase::UBlueprintAsyncActionBase

Source/Runtime/Engine/Classes/Kismet/BlueprintAsyncActionBase.h, строка 24 · prototype

```
UBlueprintAsyncActionBase::UBlueprintAsyncActionBase(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1331.md#sym-1330009)

Комментарий исходника

```
Default UObject constructor
```

<a id="sym-1303730"></a>

## UBlueprintAsyncActionBase::BeginDestroy

Source/Runtime/Engine/Classes/Kismet/BlueprintAsyncActionBase.h, строка 27 · prototype

```
void UBlueprintAsyncActionBase::BeginDestroy()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330010)

Комментарий исходника

```
Called when the object is destroyed
```

<a id="sym-1303731"></a>

## UBlueprintAsyncActionBase::Activate

Source/Runtime/Engine/Classes/Kismet/BlueprintAsyncActionBase.h, строка 31 · prototype

```
void UBlueprintAsyncActionBase::Activate()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330011)

Комментарий исходника

```
Called to trigger the action once the delegates have been bound
```

<a id="sym-1303732"></a>

## UBlueprintAsyncActionBase::RegisterWithGameInstance

Source/Runtime/Engine/Classes/Kismet/BlueprintAsyncActionBase.h, строка 37 · prototype

```
void UBlueprintAsyncActionBase::RegisterWithGameInstance(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330012)

Комментарий исходника

```
Call to globally register this object with a game instance, it will not be destroyed until SetReadyToDestroy is called
This allows having an action stay alive until SetReadyToDestroy is manually called, allowing it to be used inside loops or if the calling BP goes away
```

<a id="sym-1303733"></a>

## UBlueprintAsyncActionBase::SetReadyToDestroy

Source/Runtime/Engine/Classes/Kismet/BlueprintAsyncActionBase.h, строка 40 · prototype

```
void UBlueprintAsyncActionBase::SetReadyToDestroy()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330014)

Комментарий исходника

```
Call when the action is completely done, this makes the action free to delete, and will unregister it with the game instance
```

<a id="sym-1303734"></a>

## UBlueprintAsyncActionBase::RegisterWithGameInstance

Source/Runtime/Engine/Classes/Kismet/BlueprintAsyncActionBase.h, строка 43 · prototype

```
void UBlueprintAsyncActionBase::RegisterWithGameInstance(UGameInstance * GameInstance)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330013)

<a id="sym-1303735"></a>

## UBlueprintFunctionLibrary::GetFunctionCallspace

Source/Runtime/Engine/Classes/Kismet/BlueprintFunctionLibrary.h, строка 20 · prototype

```
int32 UBlueprintFunctionLibrary::GetFunctionCallspace(UFunction * Function,FFrame * Stack)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318284)

Комментарий исходника

```
UObject interface
```

<a id="sym-1303736"></a>

## UBlueprintInstancedStructLibrary::MakeInstancedStruct

Source/Runtime/Engine/Classes/Kismet/BlueprintInstancedStructLibrary.h, строка 29 · prototype

```
FInstancedStruct UBlueprintInstancedStructLibrary::MakeInstancedStruct(const int32 & Value)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318427)

Комментарий исходника

```
Create a new InstancedStruct from the given source value.
```

<a id="sym-1303737"></a>

## UBlueprintInstancedStructLibrary::SetInstancedStructValue

Source/Runtime/Engine/Classes/Kismet/BlueprintInstancedStructLibrary.h, строка 35 · prototype

```
void UBlueprintInstancedStructLibrary::SetInstancedStructValue(FInstancedStruct & InstancedStruct,const int32 & Value)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318428)

Комментарий исходника

```
Sets the value of InstancedStruct from the given source value.
```

<a id="sym-1303738"></a>

## UBlueprintInstancedStructLibrary::GetInstancedStructValue

Source/Runtime/Engine/Classes/Kismet/BlueprintInstancedStructLibrary.h, строка 41 · prototype

```
void UBlueprintInstancedStructLibrary::GetInstancedStructValue(EStructUtilsResult & ExecResult,const FInstancedStruct & InstancedStruct,int32 & Value)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318429)

Комментарий исходника

```
Retrieves data from an InstancedStruct if it matches the output type.
```

<a id="sym-1303739"></a>

## UBlueprintInstancedStructLibrary::Reset

Source/Runtime/Engine/Classes/Kismet/BlueprintInstancedStructLibrary.h, строка 47 · function

```
void UBlueprintInstancedStructLibrary::Reset(FInstancedStruct & InstancedStruct,const UScriptStruct * StructType=nullptr)
```

Передаёт управление InstancedStruct.InitializeAs с аргументами StructType, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает InstancedStruct.InitializeAs(StructType, nullptr)
```

<a id="sym-1303740"></a>

## UBlueprintInstancedStructLibrary::IsInstancedStructValid

Source/Runtime/Engine/Classes/Kismet/BlueprintInstancedStructLibrary.h, строка 56 · function

```
EStructUtilsResult UBlueprintInstancedStructLibrary::IsInstancedStructValid(const FInstancedStruct & InstancedStruct)
```

AST · строки 56–59

```
58 Возвращает InstancedStruct.IsValid() ? EStructUtilsResult::Valid : EStructUtilsResult::NotValid
```

<a id="sym-1303741"></a>

## UBlueprintInstancedStructLibrary::EqualEqual_InstancedStruct

Source/Runtime/Engine/Classes/Kismet/BlueprintInstancedStructLibrary.h, строка 65 · function

```
bool UBlueprintInstancedStructLibrary::EqualEqual_InstancedStruct(const FInstancedStruct & A,const FInstancedStruct & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 65–65

```
65 Возвращает A == B
```

<a id="sym-1303742"></a>

## UBlueprintInstancedStructLibrary::NotEqual_InstancedStruct

Source/Runtime/Engine/Classes/Kismet/BlueprintInstancedStructLibrary.h, строка 71 · function

```
bool UBlueprintInstancedStructLibrary::NotEqual_InstancedStruct(const FInstancedStruct & A,const FInstancedStruct & B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 71–71

```
71 Возвращает A != B
```

<a id="sym-1303743"></a>

## UBlueprintInstancedStructLibrary::IsValid_InstancedStruct

Source/Runtime/Engine/Classes/Kismet/BlueprintInstancedStructLibrary.h, строка 77 · function

```
bool UBlueprintInstancedStructLibrary::IsValid_InstancedStruct(const FInstancedStruct & InstancedStruct)
```

Возвращает результат InstancedStruct.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает InstancedStruct.IsValid()
```

<a id="sym-1303744"></a>

## UBlueprintInstancedStructLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintInstancedStructLibrary.h, строка 80 · prototype

```
UBlueprintInstancedStructLibrary::DECLARE_FUNCTION(execMakeInstancedStruct)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1303745"></a>

## UBlueprintInstancedStructLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintInstancedStructLibrary.h, строка 81 · prototype

```
UBlueprintInstancedStructLibrary::DECLARE_FUNCTION(execSetInstancedStructValue)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1303746"></a>

## UBlueprintInstancedStructLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintInstancedStructLibrary.h, строка 82 · prototype

```
UBlueprintInstancedStructLibrary::DECLARE_FUNCTION(execGetInstancedStructValue)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1303747"></a>

## UBlueprintMapLibrary::Map_Add

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 28 · prototype

```
void UBlueprintMapLibrary::Map_Add(const TMap<int32,int32> & TargetMap,const int32 & Key,const int32 & Value)
```

Комментарий исходника

```
Adds a key and value to the map. If something already uses the provided key it will be overwritten with the new value.
After calling Key is guaranteed to be associated with Value until a subsequent mutation of the Map.

@param	TargetMap		The map to add the key and value to
@param	Key				The key that will be used to look the value up
@param	Value			The value to be retrieved later
```

<a id="sym-1303748"></a>

## UBlueprintMapLibrary::Map_Remove

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 38 · prototype

```
bool UBlueprintMapLibrary::Map_Remove(const TMap<int32,int32> & TargetMap,const int32 & Key)
```

Комментарий исходника

```
Removes a key and its associated value from the map.

@param	TargetMap		The map to remove the key and its associated value from
@param	Key				The key that will be used to look the value up
@return	True if an item was removed (False indicates nothing in the map uses the provided key)
```

<a id="sym-1303749"></a>

## UBlueprintMapLibrary::Map_Find

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 49 · prototype

```
bool UBlueprintMapLibrary::Map_Find(const TMap<int32,int32> & TargetMap,const int32 & Key,int32 & Value)
```

Комментарий исходника

```
Finds the value associated with the provided Key

@param	TargetMap		The map to perform the lookup on
@param	Key				The key that will be used to look the value up
@param	Value			The value associated with the key, default constructed if key was not found
@return	True if an item was found (False indicates nothing in the map uses the provided key)
```

<a id="sym-1303750"></a>

## UBlueprintMapLibrary::Map_Contains

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 59 · prototype

```
bool UBlueprintMapLibrary::Map_Contains(const TMap<int32,int32> & TargetMap,const int32 & Key)
```

Комментарий исходника

```
Checks whether key is in a provided Map

@param	TargetMap		The map to perform the lookup on
@param	Key				The key that will be used to lookup
@return	True if an item was found (False indicates nothing in the map uses the provided key)
```

<a id="sym-1303751"></a>

## UBlueprintMapLibrary::Map_Keys

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 68 · prototype

```
void UBlueprintMapLibrary::Map_Keys(const TMap<int32,int32> & TargetMap,TArray<int32> & Keys)
```

Комментарий исходника

```
Outputs an array of all keys present in the map

@param	TargetMap		The map to get the list of keys from
@param	Keys			All keys present in the map
```

<a id="sym-1303752"></a>

## UBlueprintMapLibrary::Map_Values

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 77 · prototype

```
void UBlueprintMapLibrary::Map_Values(const TMap<int32,int32> & TargetMap,TArray<int32> & Values)
```

Комментарий исходника

```
Outputs an array of all values present in the map

@param	TargetMap		The map to get the list of values from
@param	Values			All values present in the map
```

<a id="sym-1303753"></a>

## UBlueprintMapLibrary::Map_Length

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 86 · prototype

```
int32 UBlueprintMapLibrary::Map_Length(const TMap<int32,int32> & TargetMap)
```

Комментарий исходника

```
Determines the number of entries in a provided Map

@param	TargetMap		The map in question
@return	The number of entries in the map
```

<a id="sym-1303754"></a>

## UBlueprintMapLibrary::Map_IsEmpty

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 95 · prototype

```
bool UBlueprintMapLibrary::Map_IsEmpty(const TMap<int32,int32> & TargetMap)
```

Комментарий исходника

```
Check if the map does not have any entires

@param	TargetMap		The map to check
@return	A boolean indicating if the map has any entires
```

<a id="sym-1303755"></a>

## UBlueprintMapLibrary::Map_IsNotEmpty

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 104 · prototype

```
bool UBlueprintMapLibrary::Map_IsNotEmpty(const TMap<int32,int32> & TargetMap)
```

Комментарий исходника

```
Check if the map has any entries

@param	TargetMap		The map to check
@return	A boolean indicating if the map has any entires
```

<a id="sym-1303756"></a>

## UBlueprintMapLibrary::Map_Clear

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 112 · prototype

```
void UBlueprintMapLibrary::Map_Clear(const TMap<int32,int32> & TargetMap)
```

Комментарий исходника

```
Clears a map of all entries, resetting it to empty

@param	TargetMap		The map to clear
```

<a id="sym-1303757"></a>

## UBlueprintMapLibrary::SetMapPropertyByName

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 118 · prototype

```
void UBlueprintMapLibrary::SetMapPropertyByName(UObject * Object,FName PropertyName,const TMap<int32,int32> & Value)
```

Комментарий исходника

```
Not exposed to users. Supports setting a map property on an object by name.
```

<a id="sym-1303758"></a>

## UBlueprintMapLibrary::Map_GetKeyValueByIndex

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 131 · prototype

```
void UBlueprintMapLibrary::Map_GetKeyValueByIndex(const TMap<int32,int32> & TargetMap,int32 Index,int32 & Key,int32 & Value)
```

Комментарий исходника

```
Given a map and an index, returns a copy of the key and value found at that index.
Index may differ from the order in which they were added. This function is implemented
for the purpose of iterating maps by index.

@param	TargetMap	The map to get a key & value from
@param	Index		The index in the map to get the key & value
@param	Key			A copy of the key stored in the map at the index
@param	Value		A copy of the value stored in the map at the index
```

<a id="sym-1303759"></a>

## UBlueprintMapLibrary::Map_GetLastIndex

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 140 · prototype

```
int32 UBlueprintMapLibrary::Map_GetLastIndex(const TMap<int32,int32> & TargetMap)
```

Комментарий исходника

```
Determines the last valid index for a map

@param	TargetMap		The map in question
@return	The number of entries in the map
```

<a id="sym-1303760"></a>

## UBlueprintMapLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 142 · function

```
UBlueprintMapLibrary::DECLARE_FUNCTION(execMap_Add)
```

AST · строки 142–181

```
144 Записывает в Stack.MostRecentProperty значение nullptr
145 Вызывает Stack.StepCompiledIn<FMapProperty>(NULL)
146 Объявляет — void* MapAddr = Stack.MostRecentPropertyAddress;
147 Объявляет — FMapProperty* MapProperty = CastField<FMapProperty>(Stack.MostRecentProperty);
148 Если (!MapProperty)
150   Записывает в Stack.bArrayContextFailed значение true
151   Завершает вызов без значения
155 Объявляет — const FProperty* CurrKeyProp = MapProperty->KeyProp;
156 Объявляет — const int32 KeyPropertySize = CurrKeyProp->GetElementSize() * CurrKeyProp->ArrayDim;
157 Объявляет — void* KeyStorageSpace = FMemory_Alloca(KeyPropertySize);
158 Вызывает CurrKeyProp->InitializeValue(KeyStorageSpace)
160 Записывает в Stack.MostRecentPropertyAddress значение nullptr
161 Записывает в Stack.MostRecentPropertyContainer значение nullptr
162 Вызывает Stack.StepCompiledIn<FProperty>(KeyStorageSpace)
164 Объявляет — const FProperty* CurrValueProp = MapProperty->ValueProp;
165 Объявляет — const int32 ValuePropertySize = CurrValueProp->GetElementSize() * CurrValueProp->ArrayDim;
166 Объявляет — void* ValueStorageSpace = FMemory_Alloca(ValuePropertySize);
167 Вызывает CurrValueProp->InitializeValue(ValueStorageSpace)
169 Записывает в Stack.MostRecentPropertyAddress значение nullptr
170 Записывает в Stack.MostRecentPropertyContainer значение nullptr
171 Вызывает Stack.StepCompiledIn<FProperty>(ValueStorageSpace)
173 Операция — P_FINISH
175 Операция — P_NATIVE_BEGIN
176 Вызывает GenericMap_Add(MapAddr, MapProperty, KeyStorageSpace, ValueStorageSpace)
177 Операция — P_NATIVE_END
179 Вызывает CurrValueProp->DestroyValue(ValueStorageSpace)
180 Вызывает CurrKeyProp->DestroyValue(KeyStorageSpace)
```

<a id="sym-1303761"></a>

## UBlueprintMapLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 183 · function

```
UBlueprintMapLibrary::DECLARE_FUNCTION(execMap_Remove)
```

AST · строки 183–211

```
185 Записывает в Stack.MostRecentProperty значение nullptr
186 Вызывает Stack.StepCompiledIn<FMapProperty>(NULL)
187 Объявляет — void* MapAddr = Stack.MostRecentPropertyAddress;
188 Объявляет — FMapProperty* MapProperty = CastField<FMapProperty>(Stack.MostRecentProperty);
189 Если (!MapProperty)
191   Записывает в Stack.bArrayContextFailed значение true
192   Завершает вызов без значения
196 Объявляет — const FProperty* CurrKeyProp = MapProperty->KeyProp;
197 Объявляет — const int32 KeyPropertySize = CurrKeyProp->GetElementSize() * CurrKeyProp->ArrayDim;
198 Объявляет — void* KeyStorageSpace = FMemory_Alloca(KeyPropertySize);
199 Вызывает CurrKeyProp->InitializeValue(KeyStorageSpace)
201 Записывает в Stack.MostRecentPropertyAddress значение nullptr
202 Записывает в Stack.MostRecentPropertyContainer значение nullptr
203 Вызывает Stack.StepCompiledIn<FProperty>(KeyStorageSpace)
205 Операция — P_FINISH
206 Операция — P_NATIVE_BEGIN
207 Записывает в *(bool*)RESULT_PARAM значение GenericMap_Remove(MapAddr, MapProperty, KeyStorageSpace)
208 Операция — P_NATIVE_END
210 Вызывает CurrKeyProp->DestroyValue(KeyStorageSpace)
```

<a id="sym-1303762"></a>

## UBlueprintMapLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 213 · function

```
UBlueprintMapLibrary::DECLARE_FUNCTION(execMap_Find)
```

AST · строки 213–264

```
215 Записывает в Stack.MostRecentProperty значение nullptr
216 Вызывает Stack.StepCompiledIn<FMapProperty>(NULL)
217 Объявляет — void* MapAddr = Stack.MostRecentPropertyAddress;
218 Объявляет — FMapProperty* MapProperty = CastField<FMapProperty>(Stack.MostRecentProperty);
219 Если (!MapProperty)
221   Записывает в Stack.bArrayContextFailed значение true
222   Завершает вызов без значения
226 Объявляет — const FProperty* CurrKeyProp = MapProperty->KeyProp;
227 Объявляет — const int32 KeyPropertySize = CurrKeyProp->GetElementSize() * CurrKeyProp->ArrayDim;
228 Объявляет — void* KeyStorageSpace = FMemory_Alloca(KeyPropertySize);
229 Вызывает CurrKeyProp->InitializeValue(KeyStorageSpace)
231 Записывает в Stack.MostRecentPropertyAddress значение nullptr
232 Записывает в Stack.MostRecentPropertyContainer значение nullptr
233 Вызывает Stack.StepCompiledIn<FProperty>(KeyStorageSpace)
235 Объявляет — const FProperty* CurrValueProp = MapProperty->ValueProp;
236 Объявляет — const int32 ValuePropertySize = CurrValueProp->GetElementSize() * CurrValueProp->ArrayDim;
237 Объявляет — void* ValueStorageSpace = FMemory_Alloca(ValuePropertySize);
238 Вызывает CurrValueProp->InitializeValue(ValueStorageSpace)
240 Записывает в Stack.MostRecentPropertyAddress значение nullptr
241 Записывает в Stack.MostRecentPropertyContainer значение nullptr
242 Вызывает Stack.StepCompiledIn<FProperty>(ValueStorageSpace)
243 Объявляет — const FFieldClass* CurrValuePropClass = CurrValueProp->GetClass();
244 Объявляет — const FFieldClass* MostRecentPropClass = Stack.MostRecentProperty->GetClass();
245 Объявляет — void* ItemPtr;
247 Если (Stack.MostRecentPropertyAddress != NULL && (ValuePropertySize == Stack.MostRecentProperty->GetElementSize()*Stack.MostRecentProperty->ArrayDim) && (MostRecentPropClass->IsChildOf(CurrValuePropClass) || CurrValuePropClass->IsChildOf(MostRecentPropClass)))
250   Записывает в ItemPtr значение Stack.MostRecentPropertyAddress
252 Иначе
254   Записывает в ItemPtr значение ValueStorageSpace
257 Операция — P_FINISH
258 Операция — P_NATIVE_BEGIN
259 Записывает в *(bool*)RESULT_PARAM значение GenericMap_Find(MapAddr, MapProperty, KeyStorageSpace, ItemPtr)
260 Операция — P_NATIVE_END
262 Вызывает CurrValueProp->DestroyValue(ValueStorageSpace)
263 Вызывает CurrKeyProp->DestroyValue(KeyStorageSpace)
```

<a id="sym-1303763"></a>

## UBlueprintMapLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 266 · function

```
UBlueprintMapLibrary::DECLARE_FUNCTION(execMap_Keys)
```

AST с фрагментами · строки 266–293

```
268 Записывает в Stack.MostRecentProperty значение nullptr
269 Вызывает Stack.StepCompiledIn<FMapProperty>(NULL)
270 Объявляет — void* MapAddr = Stack.MostRecentPropertyAddress;
271 Объявляет — FMapProperty* MapProperty = CastField<FMapProperty>(Stack.MostRecentProperty);
272 Если (!MapProperty)
274   Записывает в Stack.bArrayContextFailed значение true
275   Завершает вызов без значения
278 Записывает в Stack.MostRecentProperty значение nullptr
279 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
280 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
281 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
282 Если (!ArrayProperty)
284   Записывает в Stack.bArrayContextFailed значение true
285   Завершает вызов без значения
288 Операция — P_FINISH
289 Операция — P_NATIVE_BEGIN
290 Вызывает GenericMap_Keys(MapAddr, MapProperty, ArrayAddr, ArrayProperty)
291 Операция — P_NATIVE_END
```

<a id="sym-1303764"></a>

## UBlueprintMapLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 295 · function

```
UBlueprintMapLibrary::DECLARE_FUNCTION(execMap_Values)
```

AST с фрагментами · строки 295–321

```
297 Записывает в Stack.MostRecentProperty значение nullptr
298 Вызывает Stack.StepCompiledIn<FMapProperty>(NULL)
299 Объявляет — void* MapAddr = Stack.MostRecentPropertyAddress;
300 Объявляет — FMapProperty* MapProperty = CastField<FMapProperty>(Stack.MostRecentProperty);
301 Если (!MapProperty)
303   Записывает в Stack.bArrayContextFailed значение true
304   Завершает вызов без значения
307 Записывает в Stack.MostRecentProperty значение nullptr
308 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
309 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
310 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
311 Если (!ArrayProperty)
313   Записывает в Stack.bArrayContextFailed значение true
314   Завершает вызов без значения
317 Операция — P_FINISH
318 Операция — P_NATIVE_BEGIN
319 Вызывает GenericMap_Values(MapAddr, MapProperty, ArrayAddr, ArrayProperty)
320 Операция — P_NATIVE_END
```

<a id="sym-1303765"></a>

## UBlueprintMapLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 323 · function

```
UBlueprintMapLibrary::DECLARE_FUNCTION(execMap_Contains)
```

AST · строки 323–351

```
325 Записывает в Stack.MostRecentProperty значение nullptr
326 Вызывает Stack.StepCompiledIn<FMapProperty>(NULL)
327 Объявляет — void* MapAddr = Stack.MostRecentPropertyAddress;
328 Объявляет — FMapProperty* MapProperty = CastField<FMapProperty>(Stack.MostRecentProperty);
329 Если (!MapProperty)
331   Записывает в Stack.bArrayContextFailed значение true
332   Завершает вызов без значения
336 Объявляет — const FProperty* CurrKeyProp = MapProperty->KeyProp;
337 Объявляет — const int32 KeyPropertySize = CurrKeyProp->GetElementSize() * CurrKeyProp->ArrayDim;
338 Объявляет — void* KeyStorageSpace = FMemory_Alloca(KeyPropertySize);
339 Вызывает CurrKeyProp->InitializeValue(KeyStorageSpace)
341 Записывает в Stack.MostRecentPropertyAddress значение nullptr
342 Записывает в Stack.MostRecentPropertyContainer значение nullptr
343 Вызывает Stack.StepCompiledIn<FProperty>(KeyStorageSpace)
345 Операция — P_FINISH
346 Операция — P_NATIVE_BEGIN
347 Записывает в *(bool*)RESULT_PARAM значение GenericMap_Find(MapAddr, MapProperty, KeyStorageSpace, nullptr)
348 Операция — P_NATIVE_END
350 Вызывает CurrKeyProp->DestroyValue(KeyStorageSpace)
```

<a id="sym-1303766"></a>

## UBlueprintMapLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 353 · function

```
UBlueprintMapLibrary::DECLARE_FUNCTION(execMap_Length)
```

AST с фрагментами · строки 353–369

```
355 Записывает в Stack.MostRecentProperty значение nullptr
356 Вызывает Stack.StepCompiledIn<FMapProperty>(NULL)
357 Объявляет — void* MapAddr = Stack.MostRecentPropertyAddress;
358 Объявляет — FMapProperty* MapProperty = CastField<FMapProperty>(Stack.MostRecentProperty);
359 Если (!MapProperty)
361   Записывает в Stack.bArrayContextFailed значение true
362   Завершает вызов без значения
365 Операция — P_FINISH
366 Операция — P_NATIVE_BEGIN
367 Записывает в *(int32*)RESULT_PARAM значение GenericMap_Length(MapAddr, MapProperty)
368 Операция — P_NATIVE_END
```

<a id="sym-1303767"></a>

## UBlueprintMapLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 371 · function

```
UBlueprintMapLibrary::DECLARE_FUNCTION(execMap_IsEmpty)
```

AST с фрагментами · строки 371–387

```
373 Записывает в Stack.MostRecentProperty значение nullptr
374 Вызывает Stack.StepCompiledIn<FMapProperty>(nullptr)
375 Объявляет — void* MapAddr = Stack.MostRecentPropertyAddress;
376 Объявляет — FMapProperty* MapProperty = CastField<FMapProperty>(Stack.MostRecentProperty);
377 Если (!MapProperty)
379   Записывает в Stack.bArrayContextFailed значение true
380   Завершает вызов без значения
383 Операция — P_FINISH
384 Операция — P_NATIVE_BEGIN
385 Записывает в *(bool*)RESULT_PARAM значение GenericMap_IsEmpty(MapAddr, MapProperty)
386 Операция — P_NATIVE_END
```

<a id="sym-1303768"></a>

## UBlueprintMapLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 389 · function

```
UBlueprintMapLibrary::DECLARE_FUNCTION(execMap_IsNotEmpty)
```

AST с фрагментами · строки 389–405

```
391 Записывает в Stack.MostRecentProperty значение nullptr
392 Вызывает Stack.StepCompiledIn<FMapProperty>(nullptr)
393 Объявляет — void* MapAddr = Stack.MostRecentPropertyAddress;
394 Объявляет — FMapProperty* MapProperty = CastField<FMapProperty>(Stack.MostRecentProperty);
395 Если (!MapProperty)
397   Записывает в Stack.bArrayContextFailed значение true
398   Завершает вызов без значения
401 Операция — P_FINISH
402 Операция — P_NATIVE_BEGIN
403 Записывает в *(bool*)RESULT_PARAM значение GenericMap_IsNotEmpty(MapAddr, MapProperty)
404 Операция — P_NATIVE_END
```

<a id="sym-1303769"></a>

## UBlueprintMapLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 407 · function

```
UBlueprintMapLibrary::DECLARE_FUNCTION(execMap_Clear)
```

AST с фрагментами · строки 407–423

```
409 Записывает в Stack.MostRecentProperty значение nullptr
410 Вызывает Stack.StepCompiledIn<FMapProperty>(NULL)
411 Объявляет — void* MapAddr = Stack.MostRecentPropertyAddress;
412 Объявляет — FMapProperty* MapProperty = CastField<FMapProperty>(Stack.MostRecentProperty);
413 Если (!MapProperty)
415   Записывает в Stack.bArrayContextFailed значение true
416   Завершает вызов без значения
419 Операция — P_FINISH
420 Операция — P_NATIVE_BEGIN
421 Вызывает GenericMap_Clear(MapAddr, MapProperty)
422 Операция — P_NATIVE_END
```

<a id="sym-1303770"></a>

## UBlueprintMapLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 425 · function

```
UBlueprintMapLibrary::DECLARE_FUNCTION(execSetMapPropertyByName)
```

AST · строки 425–438

```
427 Вызывает P_GET_OBJECT(UObject, OwnerObject)
428 Вызывает P_GET_PROPERTY(FNameProperty, MapPropertyName)
430 Вызывает Stack.StepCompiledIn<FMapProperty>(nullptr)
431 Объявляет — void* SrcMapAddr = Stack.MostRecentPropertyAddress;
433 Операция — P_FINISH
435 Операция — P_NATIVE_BEGIN
436 Вызывает GenericMap_SetMapPropertyByName(OwnerObject, MapPropertyName, SrcMapAddr)
437 Операция — P_NATIVE_END
```

<a id="sym-1303771"></a>

## UBlueprintMapLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 440 · function

```
UBlueprintMapLibrary::DECLARE_FUNCTION(execMap_GetKeyValueByIndex)
```

AST · строки 440–500

```
442 Записывает в Stack.MostRecentProperty значение nullptr
443 Вызывает Stack.StepCompiledIn<FMapProperty>(nullptr)
444 Объявляет — void* MapAddr = Stack.MostRecentPropertyAddress;
445 Объявляет — FMapProperty* MapProperty = CastField<FMapProperty>(Stack.MostRecentProperty);
446 Если (!MapProperty)
448   Записывает в Stack.bArrayContextFailed значение true
449   Завершает вызов без значения
451 Вызывает P_GET_PROPERTY(FIntProperty, Index)
454 Объявляет — const FProperty* CurrKeyProp = MapProperty->KeyProp;
455 Объявляет — const int32 KeyPropertySize = CurrKeyProp->GetElementSize() * CurrKeyProp->ArrayDim;
456 Объявляет — void* KeyStorageSpace = FMemory_Alloca(KeyPropertySize);
457 Вызывает CurrKeyProp->InitializeValue(KeyStorageSpace)
459 Записывает в Stack.MostRecentPropertyAddress значение nullptr
460 Записывает в Stack.MostRecentPropertyContainer значение nullptr
461 Вызывает Stack.StepCompiledIn<FProperty>(KeyStorageSpace)
462 Объявляет — const FFieldClass* CurrKeyPropClass = CurrKeyProp->GetClass();
463 Объявляет — const FFieldClass* MostRecentPropClass = Stack.MostRecentProperty->GetClass();
466 Объявляет — void* KeyPtr = KeyStorageSpace;
467 Если (Stack.MostRecentPropertyAddress != nullptr && (KeyPropertySize == Stack.MostRecentProperty->GetElementSize() * Stack.MostRecentProperty->ArrayDim) && (MostRecentPropClass->IsChildOf(CurrKeyPropClass) || CurrKeyPropClass->IsChildOf(MostRecentPropClass)))
470   Записывает в KeyPtr значение Stack.MostRecentPropertyAddress
474 Объявляет — const FProperty* CurrValueProp = MapProperty->ValueProp;
475 Объявляет — const int32 ValuePropertySize = CurrValueProp->GetElementSize() * CurrValueProp->ArrayDim;
476 Объявляет — void* ValueStorageSpace = FMemory_Alloca(ValuePropertySize);
477 Вызывает CurrValueProp->InitializeValue(ValueStorageSpace)
479 Записывает в Stack.MostRecentPropertyAddress значение nullptr
480 Записывает в Stack.MostRecentPropertyContainer значение nullptr
481 Вызывает Stack.StepCompiledIn<FProperty>(ValueStorageSpace)
482 Объявляет — const FFieldClass* CurrValuePropClass = CurrValueProp->GetClass();
483 Записывает в MostRecentPropClass значение Stack.MostRecentProperty->GetClass()
486 Объявляет — void* ItemPtr = ValueStorageSpace;
487 Если (Stack.MostRecentPropertyAddress != nullptr && (ValuePropertySize == Stack.MostRecentProperty->GetElementSize() * Stack.MostRecentProperty->ArrayDim) && (MostRecentPropClass->IsChildOf(CurrValuePropClass) || CurrValuePropClass->IsChildOf(MostRecentPropClass)))
490   Записывает в ItemPtr значение Stack.MostRecentPropertyAddress
493 Операция — P_FINISH
494 Операция — P_NATIVE_BEGIN
495 Вызывает GenericMap_GetKeyValueByIndex(MapAddr, MapProperty, Index, KeyPtr, ItemPtr)
496 Операция — P_NATIVE_END
498 Вызывает CurrValueProp->DestroyValue(ValueStorageSpace)
499 Вызывает CurrKeyProp->DestroyValue(KeyStorageSpace)
```

<a id="sym-1303772"></a>

## UBlueprintMapLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 502 · function

```
UBlueprintMapLibrary::DECLARE_FUNCTION(execMap_GetLastIndex)
```

AST с фрагментами · строки 502–518

```
504 Записывает в Stack.MostRecentProperty значение nullptr
505 Вызывает Stack.StepCompiledIn<FMapProperty>(nullptr)
506 Объявляет — void *MapAddr = Stack.MostRecentPropertyAddress;
507 Объявляет — FMapProperty* MapProperty = CastField<FMapProperty>(Stack.MostRecentProperty);
508 Если (!MapProperty)
510   Записывает в Stack.bArrayContextFailed значение true
511   Завершает вызов без значения
514 Операция — P_FINISH
515 Операция — P_NATIVE_BEGIN
516 Записывает в *(int32*)RESULT_PARAM значение GenericMap_GetLastIndex(MapAddr, MapProperty)
517 Операция — P_NATIVE_END
```

<a id="sym-1303773"></a>

## UBlueprintMapLibrary::GenericMap_Add

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 520 · prototype

```
void UBlueprintMapLibrary::GenericMap_Add(const void * TargetMap,const FMapProperty * MapProperty,const void * KeyPtr,const void * ValuePtr)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318433)

<a id="sym-1303774"></a>

## UBlueprintMapLibrary::GenericMap_Remove

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 521 · prototype

```
bool UBlueprintMapLibrary::GenericMap_Remove(const void * TargetMap,const FMapProperty * MapProperty,const void * KeyPtr)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318434)

<a id="sym-1303775"></a>

## UBlueprintMapLibrary::GenericMap_Find

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 522 · prototype

```
bool UBlueprintMapLibrary::GenericMap_Find(const void * TargetMap,const FMapProperty * MapProperty,const void * KeyPtr,void * ValuePtr)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318435)

<a id="sym-1303776"></a>

## UBlueprintMapLibrary::GenericMap_Keys

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 523 · prototype

```
void UBlueprintMapLibrary::GenericMap_Keys(const void * MapAddr,const FMapProperty * MapProperty,const void * ArrayAddr,const FArrayProperty * ArrayProperty)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318436)

<a id="sym-1303777"></a>

## UBlueprintMapLibrary::GenericMap_Values

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 524 · prototype

```
void UBlueprintMapLibrary::GenericMap_Values(const void * MapAddr,const FMapProperty * MapProperty,const void * ArrayAddr,const FArrayProperty * ArrayProperty)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318437)

<a id="sym-1303778"></a>

## UBlueprintMapLibrary::GenericMap_Length

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 525 · prototype

```
int32 UBlueprintMapLibrary::GenericMap_Length(const void * TargetMap,const FMapProperty * MapProperty)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318438)

<a id="sym-1303779"></a>

## UBlueprintMapLibrary::GenericMap_IsEmpty

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 526 · prototype

```
bool UBlueprintMapLibrary::GenericMap_IsEmpty(const void * TargetMap,const FMapProperty * MapProperty)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318439)

<a id="sym-1303780"></a>

## UBlueprintMapLibrary::GenericMap_IsNotEmpty

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 527 · prototype

```
bool UBlueprintMapLibrary::GenericMap_IsNotEmpty(const void * TargetMap,const FMapProperty * MapProperty)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318440)

<a id="sym-1303781"></a>

## UBlueprintMapLibrary::GenericMap_Clear

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 528 · prototype

```
void UBlueprintMapLibrary::GenericMap_Clear(const void * TargetMap,const FMapProperty * MapProperty)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318441)

<a id="sym-1303782"></a>

## UBlueprintMapLibrary::GenericMap_SetMapPropertyByName

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 529 · prototype

```
void UBlueprintMapLibrary::GenericMap_SetMapPropertyByName(UObject * OwnerObject,FName MapPropertyName,const void * SrcMapAddr)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318442)

<a id="sym-1303783"></a>

## UBlueprintMapLibrary::GenericMap_GetKeyValueByIndex

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 530 · prototype

```
void UBlueprintMapLibrary::GenericMap_GetKeyValueByIndex(const void * TargetMap,const FMapProperty * MapProperty,int32 Index,void * KeyPtr,void * ValuePtr)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318443)

<a id="sym-1303784"></a>

## UBlueprintMapLibrary::GenericMap_GetLastIndex

Source/Runtime/Engine/Classes/Kismet/BlueprintMapLibrary.h, строка 531 · prototype

```
int32 UBlueprintMapLibrary::GenericMap_GetLastIndex(const void * TargetMap,const FMapProperty * MapProperty)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318444)

<a id="sym-1303785"></a>

## UBlueprintPathsLibrary::ShouldSaveToUserDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 25 · prototype

```
bool UBlueprintPathsLibrary::ShouldSaveToUserDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330016)

Комментарий исходника

```
Should the "saved" directory structures be rooted in the user dir or relative to the "engine/game"
```

<a id="sym-1303786"></a>

## UBlueprintPathsLibrary::LaunchDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 31 · prototype

```
FString UBlueprintPathsLibrary::LaunchDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330017)

Комментарий исходника

```
Returns the directory the application was launched from (useful for commandline utilities)
```

<a id="sym-1303787"></a>

## UBlueprintPathsLibrary::EngineDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 41 · prototype

```
FString UBlueprintPathsLibrary::EngineDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330018)

Комментарий исходника

```
Returns the base directory of the "core" engine that can be shared across
several games or across games & mods. Shaders and base localization files
e.g. reside in the engine directory.

@return engine directory
```

<a id="sym-1303788"></a>

## UBlueprintPathsLibrary::EngineUserDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 49 · prototype

```
FString UBlueprintPathsLibrary::EngineUserDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330019)

Комментарий исходника

```
Returns the root directory for user-specific engine files. Always writable.

@return root user directory
```

<a id="sym-1303789"></a>

## UBlueprintPathsLibrary::EngineVersionAgnosticUserDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 57 · prototype

```
FString UBlueprintPathsLibrary::EngineVersionAgnosticUserDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330020)

Комментарий исходника

```
Returns the root directory for user-specific engine files which can be shared between versions. Always writable.

@return root user directory
```

<a id="sym-1303790"></a>

## UBlueprintPathsLibrary::EngineContentDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 66 · prototype

```
FString UBlueprintPathsLibrary::EngineContentDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330021)

Комментарий исходника

```
Returns the content directory of the "core" engine that can be shared across
several games or across games & mods.

@return engine content directory
```

<a id="sym-1303791"></a>

## UBlueprintPathsLibrary::EngineConfigDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 74 · prototype

```
FString UBlueprintPathsLibrary::EngineConfigDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330022)

Комментарий исходника

```
Returns the directory the root configuration files are located.

@return root config directory
```

<a id="sym-1303792"></a>

## UBlueprintPathsLibrary::EngineIntermediateDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 82 · prototype

```
FString UBlueprintPathsLibrary::EngineIntermediateDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330023)

Комментарий исходника

```
Returns the intermediate directory of the engine

@return content directory
```

<a id="sym-1303793"></a>

## UBlueprintPathsLibrary::EngineSavedDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 90 · prototype

```
FString UBlueprintPathsLibrary::EngineSavedDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330024)

Комментарий исходника

```
Returns the saved directory of the engine

@return Saved directory.
```

<a id="sym-1303794"></a>

## UBlueprintPathsLibrary::EnginePluginsDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 98 · prototype

```
FString UBlueprintPathsLibrary::EnginePluginsDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330025)

Комментарий исходника

```
Returns the plugins directory of the engine

@return Plugins directory.
```

<a id="sym-1303795"></a>

## UBlueprintPathsLibrary::EnterpriseDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 106 · prototype

```
FString UBlueprintPathsLibrary::EnterpriseDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330026)

Комментарий исходника

```
Returns the base directory enterprise directory.

@return enterprise directory
```

<a id="sym-1303796"></a>

## UBlueprintPathsLibrary::EnterprisePluginsDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 114 · prototype

```
FString UBlueprintPathsLibrary::EnterprisePluginsDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330027)

Комментарий исходника

```
Returns the enterprise plugins directory

@return Plugins directory.
```

<a id="sym-1303797"></a>

## UBlueprintPathsLibrary::EnterpriseFeaturePackDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 122 · prototype

```
FString UBlueprintPathsLibrary::EnterpriseFeaturePackDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330028)

Комментарий исходника

```
Returns the enterprise FeaturePack directory

@return FeaturePack directory.
```

<a id="sym-1303798"></a>

## UBlueprintPathsLibrary::RootDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 130 · prototype

```
FString UBlueprintPathsLibrary::RootDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330029)

Комментарий исходника

```
Returns the root directory of the engine directory tree

@return Root directory.
```

<a id="sym-1303799"></a>

## UBlueprintPathsLibrary::ProjectDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 141 · prototype

```
FString UBlueprintPathsLibrary::ProjectDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330030)

Комментарий исходника

```
Returns the base directory of the current project by looking at FApp::GetProjectName().
This is usually a subdirectory of the installation
root directory and can be overridden on the command line to allow self
contained mod support.

@return base directory
```

<a id="sym-1303800"></a>

## UBlueprintPathsLibrary::ProjectUserDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 149 · prototype

```
FString UBlueprintPathsLibrary::ProjectUserDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330031)

Комментарий исходника

```
Returns the root directory for user-specific game files.

@return game user directory
```

<a id="sym-1303801"></a>

## UBlueprintPathsLibrary::ProjectContentDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 157 · prototype

```
FString UBlueprintPathsLibrary::ProjectContentDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330032)

Комментарий исходника

```
Returns the content directory of the current game by looking at FApp::GetProjectName().

@return content directory
```

<a id="sym-1303802"></a>

## UBlueprintPathsLibrary::ProjectConfigDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 165 · prototype

```
FString UBlueprintPathsLibrary::ProjectConfigDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330033)

Комментарий исходника

```
Returns the directory the root configuration files are located.

@return root config directory
```

<a id="sym-1303803"></a>

## UBlueprintPathsLibrary::ProjectSavedDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 173 · prototype

```
FString UBlueprintPathsLibrary::ProjectSavedDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330034)

Комментарий исходника

```
Returns the saved directory of the current game by looking at FApp::GetProjectName().

@return saved directory
```

<a id="sym-1303804"></a>

## UBlueprintPathsLibrary::ProjectIntermediateDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 181 · prototype

```
FString UBlueprintPathsLibrary::ProjectIntermediateDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330035)

Комментарий исходника

```
Returns the intermediate directory of the current game by looking at FApp::GetProjectName().

@return intermediate directory
```

<a id="sym-1303805"></a>

## UBlueprintPathsLibrary::ShaderWorkingDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 189 · prototype

```
FString UBlueprintPathsLibrary::ShaderWorkingDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330036)

Комментарий исходника

```
Returns the Shader Working Directory

@return shader working directory
```

<a id="sym-1303806"></a>

## UBlueprintPathsLibrary::ProjectPluginsDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 197 · prototype

```
FString UBlueprintPathsLibrary::ProjectPluginsDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330037)

Комментарий исходника

```
Returns the plugins directory of the current game by looking at FApp::GetProjectName().

@return plugins directory
```

<a id="sym-1303807"></a>

## UBlueprintPathsLibrary::ProjectModsDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 205 · prototype

```
FString UBlueprintPathsLibrary::ProjectModsDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330038)

Комментарий исходника

```
Returns the mods directory of the current project by looking at FApp::GetProjectName().

@return mods directory
```

<a id="sym-1303808"></a>

## UBlueprintPathsLibrary::HasProjectPersistentDownloadDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 211 · prototype

```
bool UBlueprintPathsLibrary::HasProjectPersistentDownloadDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330039)

Комментарий исходника

```
Returns true if a writable directory for downloaded data that persists across play sessions is available
```

<a id="sym-1303809"></a>

## UBlueprintPathsLibrary::ProjectPersistentDownloadDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 217 · prototype

```
FString UBlueprintPathsLibrary::ProjectPersistentDownloadDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330040)

Комментарий исходника

```
Returns the writable directory for downloaded data that persists across play sessions.
```

<a id="sym-1303810"></a>

## UBlueprintPathsLibrary::SourceConfigDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 226 · prototype

```
FString UBlueprintPathsLibrary::SourceConfigDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330041)

Комментарий исходника

```
Returns the directory the engine uses to look for the source leaf ini files. This
can't be an .ini variable for obvious reasons.

@return source config directory
```

<a id="sym-1303811"></a>

## UBlueprintPathsLibrary::GeneratedConfigDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 234 · prototype

```
FString UBlueprintPathsLibrary::GeneratedConfigDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330042)

Комментарий исходника

```
Returns the directory the engine saves generated config files.

@return config directory
```

<a id="sym-1303812"></a>

## UBlueprintPathsLibrary::SandboxesDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 242 · prototype

```
FString UBlueprintPathsLibrary::SandboxesDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330043)

Комментарий исходника

```
Returns the directory the engine stores sandbox output

@return sandbox directory
```

<a id="sym-1303813"></a>

## UBlueprintPathsLibrary::ProfilingDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 250 · prototype

```
FString UBlueprintPathsLibrary::ProfilingDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330044)

Комментарий исходника

```
Returns the directory the engine uses to output profiling files.

@return log directory
```

<a id="sym-1303814"></a>

## UBlueprintPathsLibrary::ScreenShotDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 258 · prototype

```
FString UBlueprintPathsLibrary::ScreenShotDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330045)

Комментарий исходника

```
Returns the directory the engine uses to output screenshot files.

@return screenshot directory
```

<a id="sym-1303815"></a>

## UBlueprintPathsLibrary::BugItDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 266 · prototype

```
FString UBlueprintPathsLibrary::BugItDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330046)

Комментарий исходника

```
Returns the directory the engine uses to output BugIt files.

@return screenshot directory
```

<a id="sym-1303816"></a>

## UBlueprintPathsLibrary::VideoCaptureDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 274 · prototype

```
FString UBlueprintPathsLibrary::VideoCaptureDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330047)

Комментарий исходника

```
Returns the directory the engine uses to output user requested video capture files.

@return Video capture directory
```

<a id="sym-1303817"></a>

## UBlueprintPathsLibrary::ProjectLogDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 284 · prototype

```
FString UBlueprintPathsLibrary::ProjectLogDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330048)

Комментарий исходника

```
Returns the directory the engine uses to output logs. This currently can't
be an .ini setting as the game starts logging before it can read from .ini
files.

@return log directory
```

<a id="sym-1303818"></a>

## UBlueprintPathsLibrary::AutomationDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 288 · prototype

```
FString UBlueprintPathsLibrary::AutomationDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330049)

Комментарий исходника

```
Returns the directory for automation save files
```

<a id="sym-1303819"></a>

## UBlueprintPathsLibrary::AutomationTransientDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 292 · prototype

```
FString UBlueprintPathsLibrary::AutomationTransientDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330050)

Комментарий исходника

```
Returns the directory for automation save files that are meant to be deleted every run
```

<a id="sym-1303820"></a>

## UBlueprintPathsLibrary::AutomationLogDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 296 · prototype

```
FString UBlueprintPathsLibrary::AutomationLogDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330051)

Комментарий исходника

```
Returns the directory for automation log files
```

<a id="sym-1303821"></a>

## UBlueprintPathsLibrary::CloudDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 300 · prototype

```
FString UBlueprintPathsLibrary::CloudDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330052)

Комментарий исходника

```
Returns the directory for local files used in cloud emulation or support
```

<a id="sym-1303822"></a>

## UBlueprintPathsLibrary::GameDevelopersDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 304 · prototype

```
FString UBlueprintPathsLibrary::GameDevelopersDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330053)

Комментарий исходника

```
Returns the directory that contains subfolders for developer-specific content
```

<a id="sym-1303823"></a>

## UBlueprintPathsLibrary::GameUserDeveloperDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 308 · prototype

```
FString UBlueprintPathsLibrary::GameUserDeveloperDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330054)

Комментарий исходника

```
Returns the directory that contains developer-specific content for the current user
```

<a id="sym-1303824"></a>

## UBlueprintPathsLibrary::DiffDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 312 · prototype

```
FString UBlueprintPathsLibrary::DiffDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330055)

Комментарий исходника

```
Returns the directory for temp files used for diffing
```

<a id="sym-1303825"></a>

## UBlueprintPathsLibrary::GetEngineLocalizationPaths

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 318 · prototype

```
const TArray<FString> & UBlueprintPathsLibrary::GetEngineLocalizationPaths()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330056)

Комментарий исходника

```
Returns a list of engine-specific localization paths
```

<a id="sym-1303826"></a>

## UBlueprintPathsLibrary::GetEditorLocalizationPaths

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 324 · prototype

```
const TArray<FString> & UBlueprintPathsLibrary::GetEditorLocalizationPaths()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330057)

Комментарий исходника

```
Returns a list of editor-specific localization paths
```

<a id="sym-1303827"></a>

## UBlueprintPathsLibrary::GetPropertyNameLocalizationPaths

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 330 · prototype

```
const TArray<FString> & UBlueprintPathsLibrary::GetPropertyNameLocalizationPaths()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330058)

Комментарий исходника

```
Returns a list of property name localization paths
```

<a id="sym-1303828"></a>

## UBlueprintPathsLibrary::GetToolTipLocalizationPaths

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 336 · prototype

```
const TArray<FString> & UBlueprintPathsLibrary::GetToolTipLocalizationPaths()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330059)

Комментарий исходника

```
Returns a list of tool tip localization paths
```

<a id="sym-1303829"></a>

## UBlueprintPathsLibrary::GetGameLocalizationPaths

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 342 · prototype

```
const TArray<FString> & UBlueprintPathsLibrary::GetGameLocalizationPaths()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330060)

Комментарий исходника

```
Returns a list of game-specific localization paths
```

<a id="sym-1303830"></a>

## UBlueprintPathsLibrary::GetRestrictedFolderNames

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 348 · prototype

```
const TArray<FString> & UBlueprintPathsLibrary::GetRestrictedFolderNames()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330061)

Комментарий исходника

```
Returns a list of restricted/internal folder names (without any slashes) which may be tested against full paths to determine if a path is restricted or not.
```

<a id="sym-1303831"></a>

## UBlueprintPathsLibrary::IsRestrictedPath

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 354 · prototype

```
bool UBlueprintPathsLibrary::IsRestrictedPath(const FString & InPath)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330062)

Комментарий исходника

```
Determines if supplied path uses a restricted/internal subdirectory.	Note that slashes are normalized and character case is ignored for the comparison.
```

<a id="sym-1303832"></a>

## UBlueprintPathsLibrary::GameAgnosticSavedDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 363 · prototype

```
FString UBlueprintPathsLibrary::GameAgnosticSavedDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330063)

Комментарий исходника

```
Returns the saved directory that is not game specific. This is usually the same as
EngineSavedDir().

@return saved directory
```

<a id="sym-1303833"></a>

## UBlueprintPathsLibrary::EngineSourceDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 367 · prototype

```
FString UBlueprintPathsLibrary::EngineSourceDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330064)

Комментарий исходника

```
Returns the directory where engine source code files are kept
```

<a id="sym-1303834"></a>

## UBlueprintPathsLibrary::GameSourceDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 371 · prototype

```
FString UBlueprintPathsLibrary::GameSourceDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330065)

Комментарий исходника

```
Returns the directory where game source code files are kept
```

<a id="sym-1303835"></a>

## UBlueprintPathsLibrary::FeaturePackDir

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 375 · prototype

```
FString UBlueprintPathsLibrary::FeaturePackDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330066)

Комментарий исходника

```
Returns the directory where feature packs are kept
```

<a id="sym-1303836"></a>

## UBlueprintPathsLibrary::IsProjectFilePathSet

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 383 · prototype

```
bool UBlueprintPathsLibrary::IsProjectFilePathSet()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330067)

Комментарий исходника

```
Checks whether the path to the project file, if any, is set.

@return true if the path is set, false otherwise.
```

<a id="sym-1303837"></a>

## UBlueprintPathsLibrary::GetProjectFilePath

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 391 · prototype

```
FString UBlueprintPathsLibrary::GetProjectFilePath()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330068)

Комментарий исходника

```
Gets the path to the project file.

@return Project file path.
```

<a id="sym-1303838"></a>

## UBlueprintPathsLibrary::SetProjectFilePath

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 399 · prototype

```
void UBlueprintPathsLibrary::SetProjectFilePath(const FString & NewGameProjectFilePath)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330069)

Комментарий исходника

```
Sets the path to the project file.

@param NewGameProjectFilePath - The project file path to set.
```

<a id="sym-1303839"></a>

## UBlueprintPathsLibrary::GetExtension

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 409 · prototype

```
FString UBlueprintPathsLibrary::GetExtension(const FString & InPath,bool bIncludeDot=false)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330070)

Комментарий исходника

```
Gets the extension for this filename.

@param	bIncludeDot		if true, includes the leading dot in the result

@return	the extension of this filename, or an empty string if the filename doesn't have an extension.
```

<a id="sym-1303840"></a>

## UBlueprintPathsLibrary::GetCleanFilename

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 413 · prototype

```
FString UBlueprintPathsLibrary::GetCleanFilename(const FString & InPath)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330071)

Комментарий исходника

```
Returns the filename (with extension), minus any path information.
```

<a id="sym-1303841"></a>

## UBlueprintPathsLibrary::GetBaseFilename

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 417 · prototype

```
FString UBlueprintPathsLibrary::GetBaseFilename(const FString & InPath,bool bRemovePath=true)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330072)

Комментарий исходника

```
Returns the same thing as GetCleanFilename, but without the extension
```

<a id="sym-1303842"></a>

## UBlueprintPathsLibrary::GetPath

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 421 · prototype

```
FString UBlueprintPathsLibrary::GetPath(const FString & InPath)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330073)

Комментарий исходника

```
Returns the path in front of the filename
```

<a id="sym-1303843"></a>

## UBlueprintPathsLibrary::ChangeExtension

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 425 · prototype

```
FString UBlueprintPathsLibrary::ChangeExtension(const FString & InPath,const FString & InNewExtension)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330074)

Комментарий исходника

```
Changes the extension of the given filename (does nothing if the file has no extension)
```

<a id="sym-1303844"></a>

## UBlueprintPathsLibrary::SetExtension

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 429 · prototype

```
FString UBlueprintPathsLibrary::SetExtension(const FString & InPath,const FString & InNewExtension)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330075)

Комментарий исходника

```
Sets the extension of the given filename (like ChangeExtension, but also applies the extension if the file doesn't have one)
```

<a id="sym-1303845"></a>

## UBlueprintPathsLibrary::FileExists

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 433 · prototype

```
bool UBlueprintPathsLibrary::FileExists(const FString & InPath)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330076)

Комментарий исходника

```
Returns true if this file was found, false otherwise
```

<a id="sym-1303846"></a>

## UBlueprintPathsLibrary::DirectoryExists

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 437 · prototype

```
bool UBlueprintPathsLibrary::DirectoryExists(const FString & InPath)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330077)

Комментарий исходника

```
Returns true if this directory was found, false otherwise
```

<a id="sym-1303847"></a>

## UBlueprintPathsLibrary::IsDrive

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 441 · prototype

```
bool UBlueprintPathsLibrary::IsDrive(const FString & InPath)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330078)

Комментарий исходника

```
Returns true if this path represents a root drive or volume
```

<a id="sym-1303848"></a>

## UBlueprintPathsLibrary::IsRelative

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 445 · prototype

```
bool UBlueprintPathsLibrary::IsRelative(const FString & InPath)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330079)

Комментарий исходника

```
Returns true if this path is relative to another path
```

<a id="sym-1303849"></a>

## UBlueprintPathsLibrary::NormalizeFilename

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 449 · prototype

```
void UBlueprintPathsLibrary::NormalizeFilename(const FString & InPath,FString & OutPath)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330080)

Комментарий исходника

```
Convert all / and \ to TEXT("/")
```

<a id="sym-1303850"></a>

## UBlueprintPathsLibrary::IsSamePath

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 460 · prototype

```
bool UBlueprintPathsLibrary::IsSamePath(const FString & PathA,const FString & PathB)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330081)

Комментарий исходника

```
Checks if two paths are the same.

@param PathA First path to check.
@param PathB Second path to check.

@returns True if both paths are the same. False otherwise.
```

<a id="sym-1303851"></a>

## UBlueprintPathsLibrary::NormalizeDirectoryName

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 464 · prototype

```
void UBlueprintPathsLibrary::NormalizeDirectoryName(const FString & InPath,FString & OutPath)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330082)

Комментарий исходника

```
Normalize all / and \ to TEXT("/") and remove any trailing TEXT("/") if the character before that is not a TEXT("/") or a colon
```

<a id="sym-1303852"></a>

## UBlueprintPathsLibrary::CollapseRelativeDirectories

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 475 · prototype

```
bool UBlueprintPathsLibrary::CollapseRelativeDirectories(const FString & InPath,FString & OutPath)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330083)

Комментарий исходника

```
Takes a fully pathed string and eliminates relative pathing (eg: annihilates ".." with the adjacent directory).
Assumes all slashes have been converted to TEXT('/').
For example, takes the string:
BaseDirectory/SomeDirectory/../SomeOtherDirectory/Filename.ext
and converts it to:
BaseDirectory/SomeOtherDirectory/Filename.ext
```

<a id="sym-1303853"></a>

## UBlueprintPathsLibrary::RemoveDuplicateSlashes

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 486 · prototype

```
void UBlueprintPathsLibrary::RemoveDuplicateSlashes(const FString & InPath,FString & OutPath)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330084)

Комментарий исходника

```
Removes duplicate slashes in paths.
Assumes all slashes have been converted to TEXT('/').
For example, takes the string:
BaseDirectory/SomeDirectory//SomeOtherDirectory////Filename.ext
and converts it to:
BaseDirectory/SomeDirectory/SomeOtherDirectory/Filename.ext
```

<a id="sym-1303854"></a>

## UBlueprintPathsLibrary::MakeStandardFilename

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 496 · prototype

```
void UBlueprintPathsLibrary::MakeStandardFilename(const FString & InPath,FString & OutPath)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330085)

Комментарий исходника

```
Make fully standard "Unreal" pathname:
   - Normalizes path separators [NormalizeFilename]
   - Removes extraneous separators  [NormalizeDirectoryName, as well removing adjacent separators]
   - Collapses internal ..'s
   - Makes relative to Engine\Binaries\<Platform> (will ALWAYS start with ..\..\..)
```

<a id="sym-1303855"></a>

## UBlueprintPathsLibrary::MakePlatformFilename

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 500 · prototype

```
void UBlueprintPathsLibrary::MakePlatformFilename(const FString & InPath,FString & OutPath)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330086)

Комментарий исходника

```
Takes an "Unreal" pathname and converts it to a platform filename.
```

<a id="sym-1303856"></a>

## UBlueprintPathsLibrary::MakePathRelativeTo

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 512 · prototype

```
bool UBlueprintPathsLibrary::MakePathRelativeTo(const FString & InPath,const FString & InRelativeTo,FString & OutPath)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330087)

Комментарий исходника

```
Assuming both paths (or filenames) are relative to the same base dir, converts InPath to be relative to InRelativeTo

@param InPath Path to change to be relative to InRelativeTo
@param InRelativeTo Path to use as the new relative base
@param InPath New path relative to InRelativeTo
@returns true if OutPath was changed to be relative
```

<a id="sym-1303857"></a>

## UBlueprintPathsLibrary::ConvertRelativePathToFull

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 519 · prototype

```
FString UBlueprintPathsLibrary::ConvertRelativePathToFull(const FString & InPath,const FString & InBasePath=TEXT (""))
```

[Разбор связанной реализации](symbols-1331.md#sym-1330088)

Комментарий исходника

```
Converts a relative path name to a fully qualified name relative to the specified BasePath.
BasePath will be the process BaseDir() if not BasePath is given
```

<a id="sym-1303858"></a>

## UBlueprintPathsLibrary::ConvertToSandboxPath

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 527 · prototype

```
FString UBlueprintPathsLibrary::ConvertToSandboxPath(const FString & InPath,const FString & InSandboxName)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330089)

Комментарий исходника

```
Converts a normal path to a sandbox path (in Saved/Sandboxes).

@param InSandboxName The name of the sandbox.
```

<a id="sym-1303859"></a>

## UBlueprintPathsLibrary::ConvertFromSandboxPath

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 535 · prototype

```
FString UBlueprintPathsLibrary::ConvertFromSandboxPath(const FString & InPath,const FString & InSandboxName)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330090)

Комментарий исходника

```
Converts a sandbox (in Saved/Sandboxes) path to a normal path.

@param InSandboxName The name of the sandbox.
```

<a id="sym-1303860"></a>

## UBlueprintPathsLibrary::CreateTempFilename

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 545 · prototype

```
FString UBlueprintPathsLibrary::CreateTempFilename(const FString & Path,const FString & Prefix=TEXT (""),const FString & Extension=TEXT (".tmp"))
```

[Разбор связанной реализации](symbols-1331.md#sym-1330091)

Комментарий исходника

```
Creates a temporary filename with the specified prefix.

@param Path The file pathname.
@param Prefix The file prefix.
@param Extension File extension ('.' required).
```

<a id="sym-1303861"></a>

## UBlueprintPathsLibrary::GetInvalidFileSystemChars

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 549 · prototype

```
FString UBlueprintPathsLibrary::GetInvalidFileSystemChars()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330092)

Комментарий исходника

```
Returns a string containing all invalid characters as dictated by the operating system
```

<a id="sym-1303862"></a>

## UBlueprintPathsLibrary::MakeValidFileName

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 561 · prototype

```
FString UBlueprintPathsLibrary::MakeValidFileName(const FString & InString,const FString & InReplacementChar=TEXT (""))
```

[Разбор связанной реализации](symbols-1331.md#sym-1330093)

Комментарий исходника

```
Returns a string that is safe to use as a filename because all items in
GetInvalidFileSystemChars() are removed

Optionally specify the character to replace invalid characters with

@param  InString
@param  InReplacementChar
```

<a id="sym-1303863"></a>

## UBlueprintPathsLibrary::ValidatePath

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 572 · prototype

```
void UBlueprintPathsLibrary::ValidatePath(const FString & InPath,bool & bDidSucceed,FText & OutReason)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330094)

Комментарий исходника

```
Validates that the parts that make up the path contain no invalid characters as dictated by the operating system
Note that this is a different set of restrictions to those imposed by FPackageName

@param InPath - path to validate
@param OutReason - If validation fails, this is filled with the failure reason
@param bDidSucceed - Whether the path could be validated
```

<a id="sym-1303864"></a>

## UBlueprintPathsLibrary::Split

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 582 · prototype

```
void UBlueprintPathsLibrary::Split(const FString & InPath,FString & PathPart,FString & FilenamePart,FString & ExtensionPart)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330095)

Комментарий исходника

```
Parses a fully qualified or relative filename into its components (filename, path, extension).

@param	Path		[out] receives the value of the path portion of the input string
@param	Filename	[out] receives the value of the filename portion of the input string
@param	Extension	[out] receives the value of the extension portion of the input string
```

<a id="sym-1303865"></a>

## UBlueprintPathsLibrary::GetRelativePathToRoot

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 586 · prototype

```
const FString & UBlueprintPathsLibrary::GetRelativePathToRoot()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330096)

Комментарий исходника

```
Gets the relative path to get from BaseDir to RootDirectory
```

<a id="sym-1303866"></a>

## UBlueprintPathsLibrary::Combine

Source/Runtime/Engine/Classes/Kismet/BlueprintPathsLibrary.h, строка 590 · prototype

```
FString UBlueprintPathsLibrary::Combine(const TArray<FString> & InPaths)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330097)

Комментарий исходника

```
Combine two or more Paths into one single Path
```

<a id="sym-1303867"></a>

## UPlatformGameInstance::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 83 · prototype

```
UPlatformGameInstance::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FPlatformDelegate)
```

Явное объявление · строки 83–83

```
Объявляет многоадресный делегат. Аргументы объявления — (FPlatformDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1303868"></a>

## UPlatformGameInstance::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 84 · prototype

```
UPlatformGameInstance::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FPlatformStartupArgumentsDelegate,const TArray<FString> &,StartupArguments)
```

Явное объявление · строки 84–84

```
Объявляет многоадресный делегат. Аргументы объявления — (FPlatformStartupArgumentsDelegate,const TArray<FString> &,StartupArguments). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1303869"></a>

## UPlatformGameInstance::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 85 · prototype

```
UPlatformGameInstance::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FPlatformRegisteredForRemoteNotificationsDelegate,const TArray<uint8> &,inArray)
```

Явное объявление · строки 85–85

```
Объявляет многоадресный делегат. Аргументы объявления — (FPlatformRegisteredForRemoteNotificationsDelegate,const TArray<uint8> &,inArray). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1303870"></a>

## UPlatformGameInstance::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 86 · prototype

```
UPlatformGameInstance::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FPlatformRegisteredForUserNotificationsDelegate,int32,inInt)
```

Явное объявление · строки 86–86

```
Объявляет многоадресный делегат. Аргументы объявления — (FPlatformRegisteredForUserNotificationsDelegate,int32,inInt). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1303871"></a>

## UPlatformGameInstance::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 87 · prototype

```
UPlatformGameInstance::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FPlatformFailedToRegisterForRemoteNotificationsDelegate,FString,inString)
```

Явное объявление · строки 87–87

```
Объявляет многоадресный делегат. Аргументы объявления — (FPlatformFailedToRegisterForRemoteNotificationsDelegate,FString,inString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1303872"></a>

## UPlatformGameInstance::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 88 · prototype

```
UPlatformGameInstance::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FPlatformReceivedRemoteNotificationDelegate,FString,inString,EApplicationState::Type,inAppState)
```

Явное объявление · строки 88–88

```
Объявляет многоадресный делегат. Аргументы объявления — (FPlatformReceivedRemoteNotificationDelegate,FString,inString,EApplicationState::Type,inAppState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1303873"></a>

## UPlatformGameInstance::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 89 · prototype

```
UPlatformGameInstance::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FPlatformReceivedLocalNotificationDelegate,FString,inString,int32,inInt,EApplicationState::Type,inAppState)
```

Явное объявление · строки 89–89

```
Объявляет многоадресный делегат. Аргументы объявления — (FPlatformReceivedLocalNotificationDelegate,FString,inString,int32,inInt,EApplicationState::Type,inAppState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-1303874"></a>

## UPlatformGameInstance::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 90 · prototype

```
UPlatformGameInstance::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FPlatformScreenOrientationChangedDelegate,EScreenOrientation::Type,inScreenOrientation)
```

Явное объявление · строки 90–90

```
Объявляет многоадресный делегат. Аргументы объявления — (FPlatformScreenOrientationChangedDelegate,EScreenOrientation::Type,inScreenOrientation). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1303875"></a>

## UPlatformGameInstance::PostInitProperties

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 152 · prototype

```
void UPlatformGameInstance::PostInitProperties()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330098)

<a id="sym-1303876"></a>

## UPlatformGameInstance::BeginDestroy

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 153 · prototype

```
void UPlatformGameInstance::BeginDestroy()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330099)

<a id="sym-1303877"></a>

## UPlatformGameInstance::ApplicationWillDeactivateDelegate_Handler

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 157 · function

```
void UPlatformGameInstance::ApplicationWillDeactivateDelegate_Handler()
```

Передаёт управление ApplicationWillDeactivateDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 157–157

```
157 Вызывает ApplicationWillDeactivateDelegate.Broadcast()
```

<a id="sym-1303878"></a>

## UPlatformGameInstance::ApplicationHasReactivatedDelegate_Handler

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 158 · function

```
void UPlatformGameInstance::ApplicationHasReactivatedDelegate_Handler()
```

Передаёт управление ApplicationHasReactivatedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 158–158

```
158 Вызывает ApplicationHasReactivatedDelegate.Broadcast()
```

<a id="sym-1303879"></a>

## UPlatformGameInstance::ApplicationWillEnterBackgroundDelegate_Handler

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 159 · function

```
void UPlatformGameInstance::ApplicationWillEnterBackgroundDelegate_Handler()
```

AST · строки 159–163

```
161 Вызывает SCOPED_ENTER_BACKGROUND_EVENT(STAT_UPlatformGameInstance_ApplicationWillEnterBackground)
162 Вызывает ApplicationWillEnterBackgroundDelegate.Broadcast()
```

<a id="sym-1303880"></a>

## UPlatformGameInstance::ApplicationHasEnteredForegroundDelegate_Handler

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 164 · function

```
void UPlatformGameInstance::ApplicationHasEnteredForegroundDelegate_Handler()
```

Передаёт управление ApplicationHasEnteredForegroundDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 164–164

```
164 Вызывает ApplicationHasEnteredForegroundDelegate.Broadcast()
```

<a id="sym-1303881"></a>

## UPlatformGameInstance::ApplicationWillTerminateDelegate_Handler

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 165 · function

```
void UPlatformGameInstance::ApplicationWillTerminateDelegate_Handler()
```

Передаёт управление ApplicationWillTerminateDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 165–165

```
165 Вызывает ApplicationWillTerminateDelegate.Broadcast()
```

<a id="sym-1303882"></a>

## UPlatformGameInstance::ApplicationShouldUnloadResourcesDelegate_Handler

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 166 · function

```
void UPlatformGameInstance::ApplicationShouldUnloadResourcesDelegate_Handler()
```

Передаёт управление ApplicationShouldUnloadResourcesDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 166–166

```
166 Вызывает ApplicationShouldUnloadResourcesDelegate.Broadcast()
```

<a id="sym-1303883"></a>

## UPlatformGameInstance::ApplicationReceivedStartupArgumentsDelegate_Handler

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 167 · function

```
void UPlatformGameInstance::ApplicationReceivedStartupArgumentsDelegate_Handler(const TArray<FString> & StartupArguments)
```

Передаёт управление ApplicationReceivedStartupArgumentsDelegate.Broadcast с аргументами StartupArguments. Сам вызов записан как отдельная инструкция.

AST · строки 167–167

```
167 Вызывает ApplicationReceivedStartupArgumentsDelegate.Broadcast(StartupArguments)
```

<a id="sym-1303884"></a>

## UPlatformGameInstance::ApplicationRegisteredForRemoteNotificationsDelegate_Handler

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 168 · function

```
void UPlatformGameInstance::ApplicationRegisteredForRemoteNotificationsDelegate_Handler(TArray<uint8> inArray)
```

Передаёт управление ApplicationRegisteredForRemoteNotificationsDelegate.Broadcast с аргументами inArray. Сам вызов записан как отдельная инструкция.

AST · строки 168–168

```
168 Вызывает ApplicationRegisteredForRemoteNotificationsDelegate.Broadcast(inArray)
```

<a id="sym-1303885"></a>

## UPlatformGameInstance::ApplicationRegisteredForUserNotificationsDelegate_Handler

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 169 · function

```
void UPlatformGameInstance::ApplicationRegisteredForUserNotificationsDelegate_Handler(int32 inInt)
```

Передаёт управление ApplicationRegisteredForUserNotificationsDelegate.Broadcast с аргументами inInt. Сам вызов записан как отдельная инструкция.

AST · строки 169–169

```
169 Вызывает ApplicationRegisteredForUserNotificationsDelegate.Broadcast(inInt)
```

<a id="sym-1303886"></a>

## UPlatformGameInstance::ApplicationFailedToRegisterForRemoteNotificationsDelegate_Handler

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 170 · function

```
void UPlatformGameInstance::ApplicationFailedToRegisterForRemoteNotificationsDelegate_Handler(FString inFString)
```

Передаёт управление ApplicationFailedToRegisterForRemoteNotificationsDelegate.Broadcast с аргументами inFString. Сам вызов записан как отдельная инструкция.

AST · строки 170–170

```
170 Вызывает ApplicationFailedToRegisterForRemoteNotificationsDelegate.Broadcast(inFString)
```

<a id="sym-1303887"></a>

## UPlatformGameInstance::ApplicationReceivedRemoteNotificationDelegate_Handler

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 171 · prototype

```
void UPlatformGameInstance::ApplicationReceivedRemoteNotificationDelegate_Handler(FString inFString,int32 inAppState)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330101)

<a id="sym-1303888"></a>

## UPlatformGameInstance::ApplicationReceivedLocalNotificationDelegate_Handler

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 172 · prototype

```
void UPlatformGameInstance::ApplicationReceivedLocalNotificationDelegate_Handler(FString inFString,int32 inInt,int32 inAppState)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330102)

<a id="sym-1303889"></a>

## UPlatformGameInstance::ApplicationReceivedScreenOrientationChangedNotificationDelegate_Handler

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 173 · prototype

```
void UPlatformGameInstance::ApplicationReceivedScreenOrientationChangedNotificationDelegate_Handler(int32 inScreenOrientation)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330100)

<a id="sym-1303890"></a>

## UBlueprintPlatformLibrary::ClearAllLocalNotifications

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 188 · prototype

```
void UBlueprintPlatformLibrary::ClearAllLocalNotifications()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330104)

Комментарий исходника

```
Clear all pending local notifications. Typically this will be done before scheduling new notifications when going into the background
```

<a id="sym-1303891"></a>

## UBlueprintPlatformLibrary::ScheduleLocalNotificationAtTime

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 199 · prototype

```
int32 UBlueprintPlatformLibrary::ScheduleLocalNotificationAtTime(const FDateTime & FireDateTime,bool LocalTime,const FText & Title,const FText & Body,const FText & Action,const FString & ActivationEvent)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330105)

Комментарий исходника

```
Schedule a local notification at a specific time, inLocalTime specifies the current local time or if UTC time should be used 
@param FireDateTime The time at which to fire the local notification
@param LocalTime If true the provided time is in the local timezone, if false it is in UTC
@param Title The title of the notification
@param Body The more detailed description of the notification
@param Action The text to be displayed on the slider controller
@param ActivationEvent A string that is passed in the delegate callback when the app is brought into the foreground from the user activating the notification
```

<a id="sym-1303892"></a>

## UBlueprintPlatformLibrary::ScheduleLocalNotificationFromNow

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 210 · prototype

```
int32 UBlueprintPlatformLibrary::ScheduleLocalNotificationFromNow(int32 inSecondsFromNow,const FText & Title,const FText & Body,const FText & Action,const FString & ActivationEvent)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330106)

Комментарий исходника

```
Schedule a local notification to fire inSecondsFromNow from now 
@param inSecondsFromNow The seconds until the notification should fire
@param LocalTime If true the provided time is in the local timezone, if false it is in UTC
@param Title The title of the notification
@param Body The more detailed description of the notification
@param Action The text to be displayed on the slider controller
@param ActivationEvent A string that is passed in the delegate callback when the app is brought into the foreground from the user activating the notification
```

<a id="sym-1303893"></a>

## UBlueprintPlatformLibrary::ScheduleLocalNotificationBadgeAtTime

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 218 · prototype

```
int32 UBlueprintPlatformLibrary::ScheduleLocalNotificationBadgeAtTime(const FDateTime & FireDateTime,bool LocalTime,const FString & ActivationEvent)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330107)

Комментарий исходника

```
Schedule a local notification badge at a specific time, inLocalTime specifies the current local time or if UTC time should be used
@param FireDateTime The time at which to fire the local notification
@param LocalTime If true the provided time is in the local timezone, if false it is in UTC
@param ActivationEvent A string that is passed in the delegate callback when the app is brought into the foreground from the user activating the notification
```

<a id="sym-1303894"></a>

## UBlueprintPlatformLibrary::ScheduleLocalNotificationBadgeFromNow

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 225 · prototype

```
void UBlueprintPlatformLibrary::ScheduleLocalNotificationBadgeFromNow(int32 inSecondsFromNow,const FString & ActivationEvent)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330108)

Комментарий исходника

```
Schedule a local notification badge to fire inSecondsFromNow from now
@param inSecondsFromNow The seconds until the notification should fire
@param ActivationEvent A string that is passed in the delegate callback when the app is brought into the foreground from the user activating the notification
```

<a id="sym-1303895"></a>

## UBlueprintPlatformLibrary::CancelLocalNotification

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 231 · prototype

```
void UBlueprintPlatformLibrary::CancelLocalNotification(const FString & ActivationEvent)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330109)

Комментарий исходника

```
Cancel a local notification given the ActivationEvent
@param ActivationEvent The string passed into the Schedule call for the notification to be cancelled
```

<a id="sym-1303896"></a>

## UBlueprintPlatformLibrary::CancelLocalNotificationById

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 237 · prototype

```
void UBlueprintPlatformLibrary::CancelLocalNotificationById(int32 NotificationId)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330110)

Комментарий исходника

```
Cancel a local notification given the ActivationEvent
@param NotificationId The Id returned from one of the ScheduleLocalNotification* functions
```

<a id="sym-1303897"></a>

## UBlueprintPlatformLibrary::GetLaunchNotification

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 245 · prototype

```
void UBlueprintPlatformLibrary::GetLaunchNotification(bool & NotificationLaunchedApp,FString & ActivationEvent,int32 & FireDate)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330111)

Комментарий исходника

```
Get the local notification that was used to launch the app
@param NotificationLaunchedApp Return true if a notification was used to launch the app
@param ActivationEvent Returns the name of the ActivationEvent if a notification was used to launch the app
@param FireDate Returns the time the notification was activated
```

<a id="sym-1303898"></a>

## UBlueprintPlatformLibrary::GetDeviceOrientation

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 253 · prototype

```
EScreenOrientation::Type UBlueprintPlatformLibrary::GetDeviceOrientation()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330112)

Комментарий исходника

```
Returns the current orientation of the device: will be either Portrait, LandscapeLeft, PortraitUpsideDown or LandscapeRight.

@return An EDeviceScreenOrientation value.
```

<a id="sym-1303899"></a>

## UBlueprintPlatformLibrary::GetAllowedDeviceOrientation

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 264 · prototype

```
EScreenOrientation::Type UBlueprintPlatformLibrary::GetAllowedDeviceOrientation()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330113)

Комментарий исходника

```
Returns the allowed orientation of the device. This is NOT the same as GetDeviceOrientation, which only returns Portrait, LandscapeLeft,
PortraitUpsideDown or LandscapeRight. The allowed orientation limits what orientation your device can have. So if you set the allowed orientation
to LandscapeLeft, GetDeviceOrientation will only ever return LandscapeLeft. But if you set the allowed orientation to LandscapeSensor, you are actually
restricting the allowed orientations to LandscapeLeft OR LandscapeRight (depending on the sensor), so GetDeviceOrientation might return LandscapeLeft OR LandscapeRight.

@return An EDeviceScreenOrientation value.
```

<a id="sym-1303900"></a>

## UBlueprintPlatformLibrary::SetAllowedDeviceOrientation

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 270 · prototype

```
void UBlueprintPlatformLibrary::SetAllowedDeviceOrientation(EScreenOrientation::Type NewAllowedDeviceOrientation)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330114)

Комментарий исходника

```
Set the allowed orientation of the device.
```

<a id="sym-1303901"></a>

## UBlueprintPlatformLibrary::ConvertToScreenOrientation

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 274 · prototype

```
EScreenOrientation::Type UBlueprintPlatformLibrary::ConvertToScreenOrientation(EDeviceScreenOrientation DeviceScreenOrientation)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330115)

<a id="sym-1303902"></a>

## UBlueprintPlatformLibrary::ConvertToDeviceScreenOrientation

Source/Runtime/Engine/Classes/Kismet/BlueprintPlatformLibrary.h, строка 276 · prototype

```
EDeviceScreenOrientation UBlueprintPlatformLibrary::ConvertToDeviceScreenOrientation(EScreenOrientation::Type ScreenOrientation)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330116)

<a id="sym-1303903"></a>

## UBlueprintSetLibrary::Set_Add

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 26 · prototype

```
void UBlueprintSetLibrary::Set_Add(const TSet<int32> & TargetSet,const int32 & NewItem)
```

Комментарий исходника

```
Adds item to set

@param	TargetSet		The set to add item to
@param	NewItem			The item to add to the set
```

<a id="sym-1303904"></a>

## UBlueprintSetLibrary::Set_AddItems

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 35 · prototype

```
void UBlueprintSetLibrary::Set_AddItems(const TSet<int32> & TargetSet,const TArray<int32> & NewItems)
```

Комментарий исходника

```
Adds all elements from an Array to a Set

@param	TargetSet		The set to search for the item
@param	NewItems		The items to add to the set
```

<a id="sym-1303905"></a>

## UBlueprintSetLibrary::Set_Remove

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 46 · prototype

```
bool UBlueprintSetLibrary::Set_Remove(const TSet<int32> & TargetSet,const int32 & Item)
```

Комментарий исходника

```
Remove item from set. Output value indicates if something was actually removed. False
indicates no equivalent item was found.

@param	TargetSet		The set to remove from
@param	Item			The item to remove from the set
@return	True if an item was removed (False indicates no equivalent item was present)
```

<a id="sym-1303906"></a>

## UBlueprintSetLibrary::Set_IsEmpty

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 55 · prototype

```
bool UBlueprintSetLibrary::Set_IsEmpty(const TSet<int32> & TargetSet)
```

Комментарий исходника

```
Check if the set is empty

@param	TargetSet		The set to check
@return	A boolean indicating if the array is empty
```

<a id="sym-1303907"></a>

## UBlueprintSetLibrary::Set_IsNotEmpty

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 64 · prototype

```
bool UBlueprintSetLibrary::Set_IsNotEmpty(const TSet<int32> & TargetSet)
```

Комментарий исходника

```
Check if the set has any elements

@param	TargetSet		The set to check
@return	A boolean indicating if the array has any elements
```

<a id="sym-1303908"></a>

## UBlueprintSetLibrary::Set_RemoveItems

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 73 · prototype

```
void UBlueprintSetLibrary::Set_RemoveItems(const TSet<int32> & TargetSet,const TArray<int32> & Items)
```

Комментарий исходника

```
Removes all elements in an Array from a set.

@param	TargetSet		The set to remove from
@param	Items			The items to remove from the set
```

<a id="sym-1303909"></a>

## UBlueprintSetLibrary::Set_ToArray

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 82 · prototype

```
void UBlueprintSetLibrary::Set_ToArray(const TSet<int32> & A,TArray<int32> & Result)
```

Комментарий исходника

```
Outputs an Array containing copies of the entries of a Set.

@param		A		Set
@param		Result	Array
```

<a id="sym-1303910"></a>

## UBlueprintSetLibrary::Set_Clear

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 90 · prototype

```
void UBlueprintSetLibrary::Set_Clear(const TSet<int32> & TargetSet)
```

Комментарий исходника

```
Clear a set, removes all content.

@param	TargetSet		The set to clear
```

<a id="sym-1303911"></a>

## UBlueprintSetLibrary::Set_Length

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 99 · prototype

```
int32 UBlueprintSetLibrary::Set_Length(const TSet<int32> & TargetSet)
```

Комментарий исходника

```
Get the number of items in a set.

@param	TargetSet		The set to get the length of
@return	The length of the set
```

<a id="sym-1303912"></a>

## UBlueprintSetLibrary::Set_Contains

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 109 · prototype

```
bool UBlueprintSetLibrary::Set_Contains(const TSet<int32> & TargetSet,const int32 & ItemToFind)
```

Комментарий исходника

```
Returns true if the set contains the given item.

@param	TargetSet		The set to search for the item
@param	ItemToFind		The item to look for
@return	True if the item was found within the set
```

<a id="sym-1303913"></a>

## UBlueprintSetLibrary::Set_Intersection

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 121 · prototype

```
void UBlueprintSetLibrary::Set_Intersection(const TSet<int32> & A,const TSet<int32> & B,TSet<int32> & Result)
```

Комментарий исходника

```
Assigns Result to the intersection of Set A and Set B. That is, Result will contain
all elements that are in both Set A and Set B. To intersect with the empty set use
Clear.

@param		A		One set to intersect
@param		B		Another set to intersect
@param		Result	Set to store results in
```

<a id="sym-1303914"></a>

## UBlueprintSetLibrary::Set_Union

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 133 · prototype

```
void UBlueprintSetLibrary::Set_Union(const TSet<int32> & A,const TSet<int32> & B,TSet<int32> & Result)
```

Комментарий исходника

```
Assigns Result to the union of two sets, A and B. That is, Result will contain
all elements that are in Set A and in addition all elements in Set B. Note that 
a Set is a collection of unique elements, so duplicates will be eliminated.

@param		A		One set to union
@param		B		Another set to union
@param		Result	Set to store results in
```

<a id="sym-1303915"></a>

## UBlueprintSetLibrary::Set_Difference

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 146 · prototype

```
void UBlueprintSetLibrary::Set_Difference(const TSet<int32> & A,const TSet<int32> & B,TSet<int32> & Result)
```

Комментарий исходника

```
Assigns Result to the relative difference of two sets, A and B. That is, Result will 
contain  all elements that are in Set A but are not found in Set B. Note that the 
difference between two sets  is not commutative. The Set whose elements you wish to 
preserve should be the first (top) parameter. Also called the relative complement.

@param		A		Starting set
@param		B		Set of elements to remove from set A
@param		Result	Set containing all elements in A that are not found in B
```

<a id="sym-1303916"></a>

## UBlueprintSetLibrary::SetSetPropertyByName

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 152 · prototype

```
void UBlueprintSetLibrary::SetSetPropertyByName(UObject * Object,FName PropertyName,const TSet<int32> & Value)
```

Комментарий исходника

```
Not exposed to users. Supports setting a set property on an object by name.
```

<a id="sym-1303917"></a>

## UBlueprintSetLibrary::Set_GetItemByIndex

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 164 · prototype

```
void UBlueprintSetLibrary::Set_GetItemByIndex(const TSet<int32> & TargetSet,int32 Index,int32 & Item)
```

Комментарий исходника

```
Given a set and an index, returns a copy of the item found at that index.
Index may differ from the order in which they were added. This function is implemented
for the purpose of iterating sets by index.

@param	TargetSet		The set to get an item from
@param	Index			The index in the set to get an item from
@return	A copy of the item stored at the index
```

<a id="sym-1303918"></a>

## UBlueprintSetLibrary::Set_GetLastIndex

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 173 · prototype

```
int32 UBlueprintSetLibrary::Set_GetLastIndex(const TSet<int32> & TargetSet)
```

Комментарий исходника

```
Retrieves the last valid index for a set

@param	TargetSet		The set in question
@return	The number of entries in the set
```

<a id="sym-1303919"></a>

## UBlueprintSetLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 175 · function

```
UBlueprintSetLibrary::DECLARE_FUNCTION(execSet_Add)
```

AST · строки 175–205

```
177 Записывает в Stack.MostRecentProperty значение nullptr
178 Вызывает Stack.StepCompiledIn<FSetProperty>(NULL)
179 Объявляет — void* SetAddr = Stack.MostRecentPropertyAddress;
180 Объявляет — FSetProperty* SetProperty = CastField<FSetProperty>(Stack.MostRecentProperty);
181 Если (!SetProperty)
183   Записывает в Stack.bArrayContextFailed значение true
184   Завершает вызов без значения
188 Объявляет — const FProperty* ElementProp = SetProperty->ElementProp;
189 Объявляет — const int32 PropertySize = ElementProp->GetElementSize() * ElementProp->ArrayDim;
190 Объявляет — void* StorageSpace = FMemory_Alloca(PropertySize);
191 Вызывает ElementProp->InitializeValue(StorageSpace)
193 Записывает в Stack.MostRecentPropertyAddress значение nullptr
194 Записывает в Stack.MostRecentPropertyContainer значение nullptr
195 Вызывает Stack.StepCompiledIn<FProperty>(StorageSpace)
196 Объявляет — void* ItemPtr = StorageSpace;
198 Операция — P_FINISH
200 Операция — P_NATIVE_BEGIN
201 Вызывает GenericSet_Add(SetAddr, SetProperty, ItemPtr)
202 Операция — P_NATIVE_END
204 Вызывает ElementProp->DestroyValue(StorageSpace)
```

<a id="sym-1303920"></a>

## UBlueprintSetLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 207 · function

```
UBlueprintSetLibrary::DECLARE_FUNCTION(execSet_AddItems)
```

AST · строки 207–234

```
209 Записывает в Stack.MostRecentProperty значение nullptr
210 Вызывает Stack.StepCompiledIn<FSetProperty>(NULL)
211 Объявляет — void* SetAddr = Stack.MostRecentPropertyAddress;
212 Объявляет — FSetProperty* SetProperty = CastField<FSetProperty>(Stack.MostRecentProperty);
213 Если (!SetProperty)
215   Записывает в Stack.bArrayContextFailed значение true
216   Завершает вызов без значения
219 Записывает в Stack.MostRecentProperty значение nullptr
220 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
221 Объявляет — void* TargetArrayAddr = Stack.MostRecentPropertyAddress;
222 Объявляет — FArrayProperty* TargetArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
223 Если (!TargetArrayProperty)
225   Записывает в Stack.bArrayContextFailed значение true
226   Завершает вызов без значения
229 Операция — P_FINISH
231 Операция — P_NATIVE_BEGIN
232 Вызывает GenericSet_AddItems(SetAddr, SetProperty, TargetArrayAddr, TargetArrayProperty)
233 Операция — P_NATIVE_END
```

<a id="sym-1303921"></a>

## UBlueprintSetLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 236 · function

```
UBlueprintSetLibrary::DECLARE_FUNCTION(execSet_Remove)
```

AST · строки 236–265

```
238 Записывает в Stack.MostRecentProperty значение nullptr
239 Вызывает Stack.StepCompiledIn<FSetProperty>(NULL)
240 Объявляет — void* SetAddr = Stack.MostRecentPropertyAddress;
241 Объявляет — FSetProperty* SetProperty = CastField<FSetProperty>(Stack.MostRecentProperty);
242 Если (!SetProperty)
244   Записывает в Stack.bArrayContextFailed значение true
245   Завершает вызов без значения
249 Объявляет — const FProperty* ElementProp = SetProperty->ElementProp;
250 Объявляет — const int32 PropertySize = ElementProp->GetElementSize() * ElementProp->ArrayDim;
251 Объявляет — void* StorageSpace = FMemory_Alloca(PropertySize);
252 Вызывает ElementProp->InitializeValue(StorageSpace)
254 Записывает в Stack.MostRecentPropertyAddress значение NULL
255 Вызывает Stack.StepCompiledIn<FProperty>(StorageSpace)
256 Объявляет — void* ItemPtr = StorageSpace;
258 Операция — P_FINISH
260 Операция — P_NATIVE_BEGIN
261 Записывает в *(bool*)RESULT_PARAM значение GenericSet_Remove(SetAddr, SetProperty, ItemPtr)
262 Операция — P_NATIVE_END
264 Вызывает ElementProp->DestroyValue(StorageSpace)
```

<a id="sym-1303922"></a>

## UBlueprintSetLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 267 · function

```
UBlueprintSetLibrary::DECLARE_FUNCTION(execSet_RemoveItems)
```

AST · строки 267–294

```
269 Записывает в Stack.MostRecentProperty значение nullptr
270 Вызывает Stack.StepCompiledIn<FSetProperty>(NULL)
271 Объявляет — void* SetAddr = Stack.MostRecentPropertyAddress;
272 Объявляет — FSetProperty* SetProperty = CastField<FSetProperty>(Stack.MostRecentProperty);
273 Если (!SetProperty)
275   Записывает в Stack.bArrayContextFailed значение true
276   Завершает вызов без значения
279 Записывает в Stack.MostRecentProperty значение nullptr
280 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
281 Объявляет — void* TargetArrayAddr = Stack.MostRecentPropertyAddress;
282 Объявляет — FArrayProperty* TargetArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
283 Если (!TargetArrayProperty)
285   Записывает в Stack.bArrayContextFailed значение true
286   Завершает вызов без значения
289 Операция — P_FINISH
291 Операция — P_NATIVE_BEGIN
292 Вызывает GenericSet_RemoveItems(SetAddr, SetProperty, TargetArrayAddr, TargetArrayProperty)
293 Операция — P_NATIVE_END
```

<a id="sym-1303923"></a>

## UBlueprintSetLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 296 · function

```
UBlueprintSetLibrary::DECLARE_FUNCTION(execSet_ToArray)
```

AST · строки 296–323

```
298 Записывает в Stack.MostRecentProperty значение nullptr
299 Вызывает Stack.StepCompiledIn<FSetProperty>(NULL)
300 Объявляет — void* SetAddr = Stack.MostRecentPropertyAddress;
301 Объявляет — FSetProperty* SetProperty = CastField<FSetProperty>(Stack.MostRecentProperty);
302 Если (!SetProperty)
304   Записывает в Stack.bArrayContextFailed значение true
305   Завершает вызов без значения
308 Записывает в Stack.MostRecentProperty значение nullptr
309 Вызывает Stack.StepCompiledIn<FArrayProperty>(NULL)
310 Объявляет — void* TargetArrayAddr = Stack.MostRecentPropertyAddress;
311 Объявляет — FArrayProperty* TargetArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
312 Если (!TargetArrayProperty)
314   Записывает в Stack.bArrayContextFailed значение true
315   Завершает вызов без значения
318 Операция — P_FINISH
320 Операция — P_NATIVE_BEGIN
321 Вызывает GenericSet_ToArray(SetAddr, SetProperty, TargetArrayAddr, TargetArrayProperty)
322 Операция — P_NATIVE_END
```

<a id="sym-1303924"></a>

## UBlueprintSetLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 325 · function

```
UBlueprintSetLibrary::DECLARE_FUNCTION(execSet_Clear)
```

AST · строки 325–344

```
327 Записывает в Stack.MostRecentProperty значение nullptr
328 Вызывает Stack.StepCompiledIn<FSetProperty>(NULL)
329 Объявляет — void* SetAddr = Stack.MostRecentPropertyAddress;
330 Объявляет — FSetProperty* SetProperty = CastField<FSetProperty>(Stack.MostRecentProperty);
331 Если (!SetProperty)
333   Записывает в Stack.bArrayContextFailed значение true
334   Завершает вызов без значения
337 Операция — P_FINISH
340 Операция — P_NATIVE_BEGIN
341 Вызывает GenericSet_Clear(SetAddr, SetProperty)
342 Операция — P_NATIVE_END
```

<a id="sym-1303925"></a>

## UBlueprintSetLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 346 · function

```
UBlueprintSetLibrary::DECLARE_FUNCTION(execSet_Length)
```

AST · строки 346–364

```
348 Записывает в Stack.MostRecentProperty значение nullptr
349 Вызывает Stack.StepCompiledIn<FSetProperty>(NULL)
350 Объявляет — void* SetAddr = Stack.MostRecentPropertyAddress;
351 Объявляет — FSetProperty* SetProperty = CastField<FSetProperty>(Stack.MostRecentProperty);
352 Если (!SetProperty)
354   Записывает в Stack.bArrayContextFailed значение true
355   Завершает вызов без значения
358 Операция — P_FINISH
361 Операция — P_NATIVE_BEGIN
362 Записывает в *(int32*)RESULT_PARAM значение GenericSet_Length(SetAddr, SetProperty)
363 Операция — P_NATIVE_END
```

<a id="sym-1303926"></a>

## UBlueprintSetLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 366 · function

```
UBlueprintSetLibrary::DECLARE_FUNCTION(execSet_Contains)
```

AST · строки 366–397

```
368 Записывает в Stack.MostRecentProperty значение nullptr
369 Вызывает Stack.StepCompiledIn<FSetProperty>(NULL)
370 Объявляет — void* SetAddr = Stack.MostRecentPropertyAddress;
371 Объявляет — FSetProperty* SetProperty = CastField<FSetProperty>(Stack.MostRecentProperty);
372 Если (!SetProperty)
375   Записывает в Stack.bArrayContextFailed значение true
376   Завершает вызов без значения
380 Объявляет — const FProperty* ElementProp = SetProperty->ElementProp;
381 Объявляет — const int32 PropertySize = ElementProp->GetElementSize() * ElementProp->ArrayDim;
382 Объявляет — void* StorageSpace = FMemory_Alloca(PropertySize);
383 Вызывает ElementProp->InitializeValue(StorageSpace)
385 Записывает в Stack.MostRecentPropertyAddress значение nullptr
386 Записывает в Stack.MostRecentPropertyContainer значение nullptr
387 Вызывает Stack.StepCompiledIn<FProperty>(StorageSpace)
388 Объявляет — void* ItemToFindPtr = StorageSpace;
390 Операция — P_FINISH
392 Операция — P_NATIVE_BEGIN
393 Записывает в *(bool*)RESULT_PARAM значение GenericSet_Contains(SetAddr, SetProperty, ItemToFindPtr)
394 Операция — P_NATIVE_END
396 Вызывает ElementProp->DestroyValue(StorageSpace)
```

<a id="sym-1303927"></a>

## UBlueprintSetLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 399 · function

```
UBlueprintSetLibrary::DECLARE_FUNCTION(execSet_IsEmpty)
```

AST · строки 399–416

```
401 Записывает в Stack.MostRecentProperty значение nullptr
402 Вызывает Stack.StepCompiledIn<FSetProperty>(nullptr)
403 Объявляет — void* SetAddr = Stack.MostRecentPropertyAddress;
404 Объявляет — FSetProperty* SetProperty = CastField<FSetProperty>(Stack.MostRecentProperty);
405 Если (!SetProperty)
407   Записывает в Stack.bArrayContextFailed значение true
408   Завершает вызов без значения
411 Операция — P_FINISH
413 Операция — P_NATIVE_BEGIN
414 Записывает в *(bool*)RESULT_PARAM значение GenericSet_IsEmpty(SetAddr, SetProperty)
415 Операция — P_NATIVE_END
```

<a id="sym-1303928"></a>

## UBlueprintSetLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 418 · function

```
UBlueprintSetLibrary::DECLARE_FUNCTION(execSet_IsNotEmpty)
```

AST · строки 418–435

```
420 Записывает в Stack.MostRecentProperty значение nullptr
421 Вызывает Stack.StepCompiledIn<FSetProperty>(nullptr)
422 Объявляет — void* SetAddr = Stack.MostRecentPropertyAddress;
423 Объявляет — FSetProperty* SetProperty = CastField<FSetProperty>(Stack.MostRecentProperty);
424 Если (!SetProperty)
426   Записывает в Stack.bArrayContextFailed значение true
427   Завершает вызов без значения
430 Операция — P_FINISH
432 Операция — P_NATIVE_BEGIN
433 Записывает в *(bool*)RESULT_PARAM значение GenericSet_IsNotEmpty(SetAddr, SetProperty)
434 Операция — P_NATIVE_END
```

<a id="sym-1303929"></a>

## UBlueprintSetLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 437 · function

```
UBlueprintSetLibrary::DECLARE_FUNCTION(execSet_Intersection)
```

AST · строки 437–474

```
439 Записывает в Stack.MostRecentProperty значение nullptr
440 Вызывает Stack.StepCompiledIn<FSetProperty>(NULL)
441 Объявляет — void* SetAddrA = Stack.MostRecentPropertyAddress;
442 Объявляет — FSetProperty* SetPropertyA = CastField<FSetProperty>(Stack.MostRecentProperty);
443 Если (!SetPropertyA)
445   Записывает в Stack.bArrayContextFailed значение true
446   Завершает вызов без значения
449 Записывает в Stack.MostRecentProperty значение nullptr
450 Вызывает Stack.StepCompiledIn<FSetProperty>(NULL)
451 Объявляет — void* SetAddrB = Stack.MostRecentPropertyAddress;
452 Объявляет — FSetProperty* SetPropertyB = CastField<FSetProperty>(Stack.MostRecentProperty);
453 Если (!SetPropertyB)
455   Записывает в Stack.bArrayContextFailed значение true
456   Завершает вызов без значения
459 Записывает в Stack.MostRecentProperty значение nullptr
460 Вызывает Stack.StepCompiledIn<FSetProperty>(NULL)
461 Объявляет — void* SetAddrResult = Stack.MostRecentPropertyAddress;
462 Объявляет — FSetProperty* SetPropertyResult = CastField<FSetProperty>(Stack.MostRecentProperty);
463 Если (!SetPropertyResult)
465   Записывает в Stack.bArrayContextFailed значение true
466   Завершает вызов без значения
469 Операция — P_FINISH
471 Операция — P_NATIVE_BEGIN
472 Вызывает GenericSet_Intersect(SetAddrA, SetPropertyA, SetAddrB, SetPropertyB, SetAddrResult, SetPropertyResult)
473 Операция — P_NATIVE_END
```

<a id="sym-1303930"></a>

## UBlueprintSetLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 476 · function

```
UBlueprintSetLibrary::DECLARE_FUNCTION(execSet_Union)
```

AST · строки 476–513

```
478 Записывает в Stack.MostRecentProperty значение nullptr
479 Вызывает Stack.StepCompiledIn<FSetProperty>(NULL)
480 Объявляет — void* SetAddrA = Stack.MostRecentPropertyAddress;
481 Объявляет — FSetProperty* SetPropertyA = CastField<FSetProperty>(Stack.MostRecentProperty);
482 Если (!SetPropertyA)
484   Записывает в Stack.bArrayContextFailed значение true
485   Завершает вызов без значения
488 Записывает в Stack.MostRecentProperty значение nullptr
489 Вызывает Stack.StepCompiledIn<FSetProperty>(NULL)
490 Объявляет — void* SetAddrB = Stack.MostRecentPropertyAddress;
491 Объявляет — FSetProperty* SetPropertyB = CastField<FSetProperty>(Stack.MostRecentProperty);
492 Если (!SetPropertyB)
494   Записывает в Stack.bArrayContextFailed значение true
495   Завершает вызов без значения
498 Записывает в Stack.MostRecentProperty значение nullptr
499 Вызывает Stack.StepCompiledIn<FSetProperty>(NULL)
500 Объявляет — void* SetAddrResult = Stack.MostRecentPropertyAddress;
501 Объявляет — FSetProperty* SetPropertyResult = CastField<FSetProperty>(Stack.MostRecentProperty);
502 Если (!SetPropertyResult)
504   Записывает в Stack.bArrayContextFailed значение true
505   Завершает вызов без значения
508 Операция — P_FINISH
510 Операция — P_NATIVE_BEGIN
511 Вызывает GenericSet_Union(SetAddrA, SetPropertyA, SetAddrB, SetPropertyB, SetAddrResult, SetPropertyResult)
512 Операция — P_NATIVE_END
```

<a id="sym-1303931"></a>

## UBlueprintSetLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 515 · function

```
UBlueprintSetLibrary::DECLARE_FUNCTION(execSet_Difference)
```

AST · строки 515–552

```
517 Записывает в Stack.MostRecentProperty значение nullptr
518 Вызывает Stack.StepCompiledIn<FSetProperty>(NULL)
519 Объявляет — void* SetAddrA = Stack.MostRecentPropertyAddress;
520 Объявляет — FSetProperty* SetPropertyA = CastField<FSetProperty>(Stack.MostRecentProperty);
521 Если (!SetPropertyA)
523   Записывает в Stack.bArrayContextFailed значение true
524   Завершает вызов без значения
527 Записывает в Stack.MostRecentProperty значение nullptr
528 Вызывает Stack.StepCompiledIn<FSetProperty>(NULL)
529 Объявляет — void* SetAddrB = Stack.MostRecentPropertyAddress;
530 Объявляет — FSetProperty* SetPropertyB = CastField<FSetProperty>(Stack.MostRecentProperty);
531 Если (!SetPropertyB)
533   Записывает в Stack.bArrayContextFailed значение true
534   Завершает вызов без значения
537 Записывает в Stack.MostRecentProperty значение nullptr
538 Вызывает Stack.StepCompiledIn<FSetProperty>(NULL)
539 Объявляет — void* SetAddrResult = Stack.MostRecentPropertyAddress;
540 Объявляет — FSetProperty* SetPropertyResult = CastField<FSetProperty>(Stack.MostRecentProperty);
541 Если (!SetPropertyResult)
543   Записывает в Stack.bArrayContextFailed значение true
544   Завершает вызов без значения
547 Операция — P_FINISH
549 Операция — P_NATIVE_BEGIN
550 Вызывает GenericSet_Difference(SetAddrA, SetPropertyA, SetAddrB, SetPropertyB, SetAddrResult, SetPropertyResult)
551 Операция — P_NATIVE_END
```

<a id="sym-1303932"></a>

## UBlueprintSetLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 554 · function

```
UBlueprintSetLibrary::DECLARE_FUNCTION(execSetSetPropertyByName)
```

AST · строки 554–567

```
556 Вызывает P_GET_OBJECT(UObject, OwnerObject)
557 Вызывает P_GET_PROPERTY(FNameProperty, SetPropertyName)
559 Вызывает Stack.StepCompiledIn<FSetProperty>(nullptr)
560 Объявляет — void* SrcSetAddr = Stack.MostRecentPropertyAddress;
562 Операция — P_FINISH
564 Операция — P_NATIVE_BEGIN
565 Вызывает GenericSet_SetSetPropertyByName(OwnerObject, SetPropertyName, SrcSetAddr)
566 Операция — P_NATIVE_END
```

<a id="sym-1303933"></a>

## UBlueprintSetLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 569 · function

```
UBlueprintSetLibrary::DECLARE_FUNCTION(execSet_GetItemByIndex)
```

AST · строки 569–611

```
571 Записывает в Stack.MostRecentProperty значение nullptr
572 Вызывает Stack.StepCompiledIn<FSetProperty>(nullptr)
573 Объявляет — void* SetAddr = Stack.MostRecentPropertyAddress;
574 Объявляет — FSetProperty* SetProperty = CastField<FSetProperty>(Stack.MostRecentProperty);
575 Если (!SetProperty)
577   Записывает в Stack.bArrayContextFailed значение true
578   Завершает вызов без значения
580 Вызывает P_GET_PROPERTY(FIntProperty, Index)
583 Объявляет — const FProperty* ElementProp = SetProperty->ElementProp;
584 Объявляет — const int32 PropertySize = ElementProp->GetElementSize() * ElementProp->ArrayDim;
585 Объявляет — void* StorageSpace = FMemory_Alloca(PropertySize);
586 Вызывает ElementProp->InitializeValue(StorageSpace)
588 Записывает в Stack.MostRecentPropertyAddress значение nullptr
589 Записывает в Stack.MostRecentPropertyContainer значение nullptr
590 Вызывает Stack.StepCompiledIn<FProperty>(StorageSpace)
591 Объявляет — const FFieldClass* ElementPropClass = ElementProp->GetClass();
592 Объявляет — const FFieldClass* MostRecentPropClass = Stack.MostRecentProperty->GetClass();
593 Объявляет — void* ItemPtr;
596 Если (Stack.MostRecentPropertyAddress != nullptr && (PropertySize == Stack.MostRecentProperty->GetElementSize() * Stack.MostRecentProperty->ArrayDim) && (MostRecentPropClass->IsChildOf(ElementPropClass) || ElementPropClass->IsChildOf(MostRecentPropClass)))
599   Записывает в ItemPtr значение Stack.MostRecentPropertyAddress
601 Иначе
603   Записывает в ItemPtr значение StorageSpace
606 Операция — P_FINISH
607 Операция — P_NATIVE_BEGIN
608 Вызывает GenericSet_GetItemByIndex(SetAddr, SetProperty, Index, ItemPtr)
609 Операция — P_NATIVE_END
610 Вызывает ElementProp->DestroyValue(StorageSpace)
```

<a id="sym-1303934"></a>

## UBlueprintSetLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 613 · function

```
UBlueprintSetLibrary::DECLARE_FUNCTION(execSet_GetLastIndex)
```

AST с фрагментами · строки 613–629

```
615 Записывает в Stack.MostRecentProperty значение nullptr
616 Вызывает Stack.StepCompiledIn<FSetProperty>(nullptr)
617 Объявляет — void* SetAddr = Stack.MostRecentPropertyAddress;
618 Объявляет — FSetProperty* SetProperty = CastField<FSetProperty>(Stack.MostRecentProperty);
619 Если (!SetProperty)
621   Записывает в Stack.bArrayContextFailed значение true
622   Завершает вызов без значения
625 Операция — P_FINISH
626 Операция — P_NATIVE_BEGIN
627 Записывает в *(int32*)RESULT_PARAM значение GenericSet_GetLastIndex(SetAddr, SetProperty)
628 Операция — P_NATIVE_END
```

<a id="sym-1303935"></a>

## UBlueprintSetLibrary::GenericSet_Add

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 631 · prototype

```
void UBlueprintSetLibrary::GenericSet_Add(const void * TargetSet,const FSetProperty * SetProperty,const void * ItemPtr)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318445)

<a id="sym-1303936"></a>

## UBlueprintSetLibrary::GenericSet_AddItems

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 632 · prototype

```
void UBlueprintSetLibrary::GenericSet_AddItems(const void * TargetSet,const FSetProperty * SetProperty,const void * TargetArray,const FArrayProperty * ArrayProperty)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318446)

<a id="sym-1303937"></a>

## UBlueprintSetLibrary::GenericSet_Remove

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 633 · prototype

```
bool UBlueprintSetLibrary::GenericSet_Remove(const void * TargetSet,const FSetProperty * SetProperty,const void * ItemPtr)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318447)

<a id="sym-1303938"></a>

## UBlueprintSetLibrary::GenericSet_RemoveItems

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 634 · prototype

```
void UBlueprintSetLibrary::GenericSet_RemoveItems(const void * TargetSet,const FSetProperty * SetProperty,const void * TargetArray,const FArrayProperty * ArrayProperty)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318448)

<a id="sym-1303939"></a>

## UBlueprintSetLibrary::GenericSet_ToArray

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 635 · prototype

```
void UBlueprintSetLibrary::GenericSet_ToArray(const void * TargetSet,const FSetProperty * SetProperty,void * TargetArray,const FArrayProperty * ArrayProperty)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318449)

<a id="sym-1303940"></a>

## UBlueprintSetLibrary::GenericSet_Clear

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 636 · prototype

```
void UBlueprintSetLibrary::GenericSet_Clear(const void * TargetSet,const FSetProperty * SetProperty)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318450)

<a id="sym-1303941"></a>

## UBlueprintSetLibrary::GenericSet_Length

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 637 · prototype

```
int32 UBlueprintSetLibrary::GenericSet_Length(const void * TargetSet,const FSetProperty * SetProperty)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318451)

<a id="sym-1303942"></a>

## UBlueprintSetLibrary::GenericSet_Contains

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 638 · prototype

```
bool UBlueprintSetLibrary::GenericSet_Contains(const void * TargetSet,const FSetProperty * SetProperty,const void * ItemToFind)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318452)

<a id="sym-1303943"></a>

## UBlueprintSetLibrary::GenericSet_IsEmpty

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 639 · prototype

```
bool UBlueprintSetLibrary::GenericSet_IsEmpty(const void * TargetSet,const FSetProperty * SetProperty)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318453)

<a id="sym-1303944"></a>

## UBlueprintSetLibrary::GenericSet_IsNotEmpty

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 640 · prototype

```
bool UBlueprintSetLibrary::GenericSet_IsNotEmpty(const void * TargetSet,const FSetProperty * SetProperty)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318454)

<a id="sym-1303945"></a>

## UBlueprintSetLibrary::GenericSet_Intersect

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 641 · prototype

```
void UBlueprintSetLibrary::GenericSet_Intersect(const void * SetA,const FSetProperty * SetPropertyA,const void * SetB,const FSetProperty * SetPropertyB,const void * SetResult,const FSetProperty * SetPropertyResult)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318455)

<a id="sym-1303946"></a>

## UBlueprintSetLibrary::GenericSet_Union

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 642 · prototype

```
void UBlueprintSetLibrary::GenericSet_Union(const void * SetA,const FSetProperty * SetPropertyA,const void * SetB,const FSetProperty * SetPropertyB,const void * SetResult,const FSetProperty * SetPropertyResult)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318456)

<a id="sym-1303947"></a>

## UBlueprintSetLibrary::GenericSet_Difference

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 643 · prototype

```
void UBlueprintSetLibrary::GenericSet_Difference(const void * SetA,const FSetProperty * SetPropertyA,const void * SetB,const FSetProperty * SetPropertyB,const void * SetResult,const FSetProperty * SetPropertyResult)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318457)

<a id="sym-1303948"></a>

## UBlueprintSetLibrary::GenericSet_SetSetPropertyByName

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 644 · prototype

```
void UBlueprintSetLibrary::GenericSet_SetSetPropertyByName(UObject * OwnerObject,FName SetPropertyName,const void * SrcSetAddr)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318458)

<a id="sym-1303949"></a>

## UBlueprintSetLibrary::GenericSet_GetItemByIndex

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 645 · prototype

```
void UBlueprintSetLibrary::GenericSet_GetItemByIndex(void * TargetSet,const FSetProperty * SetProperty,int32 Index,void * Item)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318459)

<a id="sym-1303950"></a>

## UBlueprintSetLibrary::GenericSet_GetLastIndex

Source/Runtime/Engine/Classes/Kismet/BlueprintSetLibrary.h, строка 646 · prototype

```
int32 UBlueprintSetLibrary::GenericSet_GetLastIndex(const void * TargetSet,const FSetProperty * SetProperty)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318460)

<a id="sym-1303951"></a>

## UBlueprintSpringMathLibrary::CriticalSpringDampFloat

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 45 · prototype

```
void UBlueprintSpringMathLibrary::CriticalSpringDampFloat(float & InOutX,float & InOutV,const float & TargetX,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318464)

Комментарий исходника

```
Interpolates the value InOutX towards TargetX with the motion of a critically damped spring. The velocity of X is stored in InOutV.

@param InOutX The value to be damped
@param InOutV The speed of the value to be damped
@param TargetX The goal to damp towards
@param SmoothingTime The smoothing time to use for the spring. Longer times lead to more damped behaviour. A time of 0 will snap InOutX to TargetX
@param DeltaTime Timestep in seconds
```

<a id="sym-1303952"></a>

## UBlueprintSpringMathLibrary::CriticalSpringDampAngle

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 56 · prototype

```
void UBlueprintSpringMathLibrary::CriticalSpringDampAngle(float & InOutAngle,float & InOutAngularVelocity,const float & TargetAngle,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318465)

Комментарий исходника

```
Interpolates the angle InOutAngle towards TargetAngle with the motion of a critically damped spring. The velocity of InOutAngle is stored in InOutAngularVelocity in deg/s.

@param InOutAngle The value to be damped in degrees
@param InOutAngularVelocity The speed of the value to be damped in deg/s
@param TargetAngle The goal to damp towards in degrees
@param SmoothingTime The smoothing time to use for the spring. Longer times lead to more damped behaviour. A time of 0 will snap InOutAngle to TargetAngle
@param DeltaTime Timestep in seconds
```

<a id="sym-1303953"></a>

## UBlueprintSpringMathLibrary::CriticalSpringDampVector

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 67 · prototype

```
void UBlueprintSpringMathLibrary::CriticalSpringDampVector(FVector & InOutX,FVector & InOutV,const FVector & TargetX,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318462)

Комментарий исходника

```
Interpolates the value InOutX towards TargetX with the motion of a critically damped spring. The velocity of X is stored in InOutV.

@param InOutX The value to be damped
@param InOutV The speed of the value to be damped
@param TargetX The goal to damp towards
@param SmoothingTime The smoothing time to use for the spring. Longer times lead to more damped behaviour. A time of 0 will snap InOutX to TargetX
@param DeltaTime Timestep in seconds
```

<a id="sym-1303954"></a>

## UBlueprintSpringMathLibrary::CriticalSpringDampVector2D

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 78 · prototype

```
void UBlueprintSpringMathLibrary::CriticalSpringDampVector2D(FVector2D & InOutX,FVector2D & InOutV,const FVector2D & TargetX,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318463)

Комментарий исходника

```
Interpolates the value InOutX towards TargetX with the motion of a critically damped spring. The velocity of X is stored in InOutV.

@param InOutX The value to be damped
@param InOutV The speed of the value to be damped
@param TargetX The goal to damp towards
@param SmoothingTime The smoothing time to use for the spring. Longer times lead to more damped behaviour. A time of 0 will snap InOutX to TargetX
@param DeltaTime Timestep in seconds
```

<a id="sym-1303955"></a>

## UBlueprintSpringMathLibrary::CriticalSpringDampQuat

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 89 · prototype

```
void UBlueprintSpringMathLibrary::CriticalSpringDampQuat(FQuat & InOutRotation,FVector & InOutAngularVelocity,const FQuat & TargetRotation,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318466)

Комментарий исходника

```
Interpolates the value InOutRotation towards TargetRotation with the motion of a critically damped spring. The velocity of InOutRotation is stored in InOutAngularVelocity in deg/s.

@param InOutRotation The value to be damped
@param InOutAngularVelocity The speed of the value to be damped in deg/s
@param TargetRotation The goal to damp towards
@param SmoothingTime The smoothing time to use for the spring. Longer times lead to more damped behaviour. A time of 0 will snap InOutRotation to TargetRotation
@param DeltaTime Timestep in seconds
```

<a id="sym-1303956"></a>

## UBlueprintSpringMathLibrary::CriticalSpringDampRotator

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 100 · prototype

```
void UBlueprintSpringMathLibrary::CriticalSpringDampRotator(FRotator & InOutRotation,FVector & InOutAngularVelocity,const FRotator & TargetRotation,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318467)

Комментарий исходника

```
Interpolates the value InOutRotation towards TargetRotation with the motion of a critically damped spring. The velocity of InOutRotation is stored in InOutAngularVelocity in deg/s.

@param InOutRotation The value to be damped
@param InOutAngularVelocity The speed of the value to be damped in deg/s
@param TargetRotation The goal to damp towards
@param SmoothingTime The smoothing time to use for the spring. Longer times lead to more damped behaviour. A time of 0 will snap InOutRotation to TargetRotation
@param DeltaTime Timestep in seconds
```

<a id="sym-1303957"></a>

## UBlueprintSpringMathLibrary::CriticalSpringDampScale

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 111 · prototype

```
void UBlueprintSpringMathLibrary::CriticalSpringDampScale(FVector & InOutScale,FVector & InOutScalarVelocity,const FVector & TargetScale,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318468)

Комментарий исходника

```
Interpolates the value InOutScale towards TargetScale with the motion of a critically damped spring.

@param InOutScale The value to be damped
@param InOutScalarVelocity The speed of the value to be damped
@param TargetScale The goal to damp towards
@param SmoothingTime The smoothing time to use for the spring. Longer times lead to more damped behaviour. A time of 0 will snap InOutScale to TargetScale
@param DeltaTime Timestep in seconds
```

<a id="sym-1303958"></a>

## UBlueprintSpringMathLibrary::CriticalSpringDampTransform

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 122 · prototype

```
void UBlueprintSpringMathLibrary::CriticalSpringDampTransform(FTransform & InOutTransform,FSpringTransformVelocity & InOutVelocity,const FTransform & TargetTransform,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318469)

Комментарий исходника

```
Interpolates the value InOutTransform towards TargetTransform with the motion of a critically damped spring.

@param InOutTransform The value to be damped
@param InOutVelocity The speed of the value to be damped
@param TargetTransform The goal to damp towards
@param SmoothingTime The smoothing time to use for the spring. Longer times lead to more damped behaviour. A time of 0 will snap InOutTransform to TargetTransform
@param DeltaTime Timestep in seconds
```

<a id="sym-1303959"></a>

## UBlueprintSpringMathLibrary::CriticalDoubleSpringDampFloat

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 138 · prototype

```
void UBlueprintSpringMathLibrary::CriticalDoubleSpringDampFloat(float & InOutX,float & InOutV,float & InOutXi,float & InOutVi,const float & TargetX,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318472)

Комментарий исходника

```
Interpolates the value InOutX towards TargetX using a critically damped spring via an intermediate state - producing a more S-shaped curve. The velocity of X is stored in InOutV.

@param InOutX The value to be damped
@param InOutV The speed of the value to be damped
@param InOutXi The intermediate state of the double spring
@param InOutVi The intermediate velocity of the double spring
@param TargetX The goal to damp towards
@param SmoothingTime The smoothing time to use for the spring. Longer times lead to more damped behaviour. A time of 0 will snap InOutX to TargetX
@param DeltaTime Timestep in seconds
```

<a id="sym-1303960"></a>

## UBlueprintSpringMathLibrary::CriticalDoubleSpringDampAngle

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 151 · prototype

```
void UBlueprintSpringMathLibrary::CriticalDoubleSpringDampAngle(float & InOutAngle,float & InOutAngularVelocity,float & InOutIntermediateAngle,float & InOutIntermediateAngularVelocity,const float & TargetAngle,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318473)

Комментарий исходника

```
Interpolates the angle InOutAngle towards TargetAngle using a critically damped spring via an intermediate state - producing a more S-shaped curve. The velocity of InOutAngle is stored in InOutAngularVelocity in deg/s.

@param InOutAngle The value to be damped in degrees
@param InOutAngularVelocity The speed of the value to be damped in deg/s
@param InOutIntermediateAngle The intermediate state of the double spring
@param InOutIntermediateAngularVelocity The intermediate velocity of the double spring
@param TargetAngle The goal to damp towards in degrees
@param SmoothingTime The smoothing time to use for the spring. Longer times lead to more damped behaviour. A time of 0 will snap InOutAngle to TargetAngle
@param DeltaTime Timestep in seconds
```

<a id="sym-1303961"></a>

## UBlueprintSpringMathLibrary::CriticalDoubleSpringDampVector

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 164 · prototype

```
void UBlueprintSpringMathLibrary::CriticalDoubleSpringDampVector(FVector & InOutX,FVector & InOutV,FVector & InOutXi,FVector & InOutVi,const FVector & TargetX,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318470)

Комментарий исходника

```
Interpolates the value InOutX towards TargetX using a critically damped spring via an intermediate state - producing a more S-shaped curve. The velocity of X is stored in InOutV.

@param InOutX The value to be damped
@param InOutV The speed of the value to be damped
@param InOutXi The intermediate state of the double spring
@param InOutVi The intermediate velocity of the double spring
@param TargetX The goal to damp towards
@param SmoothingTime The smoothing time to use for the spring. Longer times lead to more damped behaviour. A time of 0 will snap InOutX to TargetX
@param DeltaTime Timestep in seconds
```

<a id="sym-1303962"></a>

## UBlueprintSpringMathLibrary::CriticalDoubleSpringDampVector2D

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 177 · prototype

```
void UBlueprintSpringMathLibrary::CriticalDoubleSpringDampVector2D(FVector2D & InOutX,FVector2D & InOutV,FVector2D & InOutXi,FVector2D & InOutVi,const FVector2D & TargetX,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318471)

Комментарий исходника

```
Interpolates the value InOutX towards TargetX using a critically damped spring via an intermediate state - producing a more S-shaped curve. The velocity of X is stored in InOutV.

@param InOutX The value to be damped
@param InOutV The speed of the value to be damped
@param InOutXi The intermediate state of the double spring
@param InOutVi The intermediate velocity of the double spring
@param TargetX The goal to damp towards
@param SmoothingTime The smoothing time to use for the spring. Longer times lead to more damped behaviour. A time of 0 will snap InOutX to TargetX
@param DeltaTime Timestep in seconds
```

<a id="sym-1303963"></a>

## UBlueprintSpringMathLibrary::CriticalDoubleSpringDampQuat

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 190 · prototype

```
void UBlueprintSpringMathLibrary::CriticalDoubleSpringDampQuat(FQuat & InOutRotation,FVector & InOutAngularVelocity,FQuat & InOutIntermediateRotation,FVector & InOutIntermediateAngularVelocity,const FQuat & TargetRotation,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318474)

Комментарий исходника

```
Interpolates the value InOutRotation towards TargetRotation using a critically damped spring via an intermediate state - producing a more S-shaped curve. The velocity of InOutRotation is stored in InOutAngularVelocity in deg/s.

@param InOutRotation The value to be damped
@param InOutAngularVelocity The speed of the value to be damped in deg/s
@param InOutIntermediateRotation The intermediate state of the double spring
@param InOutIntermediateAngularVelocity The intermediate velocity of the double spring
@param TargetRotation The goal to damp towards
@param SmoothingTime The smoothing time to use for the spring. Longer times lead to more damped behaviour. A time of 0 will snap InOutRotation to TargetRotation
@param DeltaTime Timestep in seconds
```

<a id="sym-1303964"></a>

## UBlueprintSpringMathLibrary::CriticalDoubleSpringDampRotator

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 203 · prototype

```
void UBlueprintSpringMathLibrary::CriticalDoubleSpringDampRotator(FRotator & InOutRotation,FVector & InOutAngularVelocity,FRotator & InOutIntermediateRotation,FVector & InOutIntermediateAngularVelocity,const FRotator & TargetRotation,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318475)

Комментарий исходника

```
Interpolates the value InOutRotation towards TargetRotation using a critically damped spring via an intermediate value - producing a more S-shaped curve. The velocity of InOutRotation is stored in InOutAngularVelocity in deg/s.

@param InOutRotation The value to be damped
@param InOutAngularVelocity The speed of the value to be damped in deg/s
@param InOutIntermediateRotation The intermediate state of the double spring
@param InOutIntermediateAngularVelocity The intermediate velocity of the double spring
@param TargetRotation The goal to damp towards
@param SmoothingTime The smoothing time to use for the spring. Longer times lead to more damped behaviour. A time of 0 will snap InOutRotation to TargetRotation
@param DeltaTime Timestep in seconds
```

<a id="sym-1303965"></a>

## UBlueprintSpringMathLibrary::CriticalDoubleSpringDampScale

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 216 · prototype

```
void UBlueprintSpringMathLibrary::CriticalDoubleSpringDampScale(FVector & InOutScale,FVector & InOutScalarVelocity,FVector & InOutIntermediateScale,FVector & InOutIntermediateScalarVelocity,const FVector & TargetScale,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318476)

Комментарий исходника

```
Interpolates the value InOutScale towards TargetScale using a critically damped spring via an intermediate state - producing a more S-shaped curve.

@param InOutScale The value to be damped
@param InOutScalarVelocity The speed of the value to be damped
@param InOutIntermediateScale The intermediate state of the double spring
@param InOutIntermediateScalarVelocity The intermediate velocity of the double spring
@param TargetScale The goal to damp towards
@param SmoothingTime The smoothing time to use for the spring. Longer times lead to more damped behaviour. A time of 0 will snap InOutScale to TargetScale
@param DeltaTime Timestep in seconds
```

<a id="sym-1303966"></a>

## UBlueprintSpringMathLibrary::CriticalDoubleSpringDampTransform

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 229 · prototype

```
void UBlueprintSpringMathLibrary::CriticalDoubleSpringDampTransform(FTransform & InOutTransform,FSpringTransformVelocity & InOutVelocity,FTransform & InOutIntermediateTransform,FSpringTransformVelocity & InOutIntermediateTransformVelocity,const FTransform & TargetTransform,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318477)

Комментарий исходника

```
Interpolates the value InOutTransform towards TargetTransform using a critically damped spring via an intermediate state - producing a more S-shaped curve.

@param InOutTransform The value to be damped
@param InOutVelocity The speed of the value to be damped
@param InOutIntermediateTransform The intermediate state of the double spring
@param InOutIntermediateVelocity The intermediate velocity of the double spring
@param TargetTransform The goal to damp towards
@param SmoothingTime The smoothing time to use for the spring. Longer times lead to more damped behaviour. A time of 0 will snap InOutTransform to TargetTransform
@param DeltaTime Timestep in seconds
```

<a id="sym-1303967"></a>

## UBlueprintSpringMathLibrary::VelocitySpringDampFloat

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 246 · prototype

```
void UBlueprintSpringMathLibrary::VelocitySpringDampFloat(float & InOutX,float & InOutV,float & InOutVi,float TargetX,float MaxSpeed,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318478)

Комментарий исходника

```
A velocity spring will damp towards a target that follows a fixed linear target velocity, allowing control of the interpolation speed
while still giving a smoothed behavior. A SmoothingTime of 0 will give a linear interpolation between X and TargetX

@param InOutX The value to be damped
@param InOutV The velocity of the value to be damped
@param InOutVi The intermediate target velocity of the value to be damped
@param TargetX The target value of X to damp towards
@param MaxSpeed The desired speed to achieve while damping towards X
@param SmoothingTime The smoothing time to use while damping towards X. Higher values will give more smoothed behaviour. A value of 0 will give a linear interpolation of X to Target
@param DeltaTime The timestep in seconds
```

<a id="sym-1303968"></a>

## UBlueprintSpringMathLibrary::VelocitySpringDampVector

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 260 · prototype

```
void UBlueprintSpringMathLibrary::VelocitySpringDampVector(FVector & InOutX,FVector & InOutV,FVector & InOutVi,const FVector & TargetX,float MaxSpeed,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318479)

Комментарий исходника

```
A velocity spring will damp towards a target that follows a fixed linear target velocity, allowing control of the interpolation speed
while still giving a smoothed behavior. A SmoothingTime of 0 will give a linear interpolation between X and TargetX

@param InOutX The value to be damped
@param InOutV The velocity of the value to be damped
@param InOutVi The intermediate target velocity of the value to be damped
@param TargetX The target value of X to damp towards
@param MaxSpeed The desired speed to achieve while damping towards X
@param SmoothingTime The smoothing time to use while damping towards X. Higher values will give more smoothed behaviour. A value of 0 will give a linear interpolation of X to Target
@param DeltaTime The timestep in seconds
```

<a id="sym-1303969"></a>

## UBlueprintSpringMathLibrary::VelocitySpringDampVector2D

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 274 · prototype

```
void UBlueprintSpringMathLibrary::VelocitySpringDampVector2D(FVector2D & InOutX,FVector2D & InOutV,FVector2D & InOutVi,const FVector2D & TargetX,float MaxSpeed,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318480)

Комментарий исходника

```
A velocity spring will damp towards a target that follows a fixed linear target velocity, allowing control of the interpolation speed
while still giving a smoothed behavior. A SmoothingTime of 0 will give a linear interpolation between X and TargetX

@param InOutX The value to be damped
@param InOutV The velocity of the value to be damped
@param InOutVi The intermediate target velocity of the value to be damped
@param TargetX The target value of X to damp towards
@param MaxSpeed The desired speed to achieve while damping towards X
@param SmoothingTime The smoothing time to use while damping towards X. Higher values will give more smoothed behaviour. A value of 0 will give a linear interpolation of X to Target
@param DeltaTime The timestep in seconds
```

<a id="sym-1303970"></a>

## UBlueprintSpringMathLibrary::DampFloat

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 289 · prototype

```
float UBlueprintSpringMathLibrary::DampFloat(float Value,float Target,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318481)

Комментарий исходника

```
Smooths a value using exponential damping towards a target.


@param  Value The value to be smoothed
@param  Target The target to smooth towards
@param  DeltaTime Time interval
@param  SmoothingTime Timescale over which to smooth. Larger values result in more smoothed behaviour. Can be zero.
```

<a id="sym-1303971"></a>

## UBlueprintSpringMathLibrary::DampAngle

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 301 · prototype

```
float UBlueprintSpringMathLibrary::DampAngle(float Angle,float TargetAngle,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318482)

Комментарий исходника

```
Smooths an angle in degrees using exponential damping towards a target.


@param  Angle The angle to be smoothed in degrees
@param  TargetAngle The target to smooth towards in degrees
@param  DeltaTime Time interval
@param  SmoothingTime Timescale over which to smooth. Larger values result in more smoothed behaviour. Can be zero.
```

<a id="sym-1303972"></a>

## UBlueprintSpringMathLibrary::DampVector

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 313 · prototype

```
FVector UBlueprintSpringMathLibrary::DampVector(const FVector & Value,const FVector & Target,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318483)

Комментарий исходника

```
Smooths a value using exponential damping towards a target.


@param  Value The value to be smoothed
@param  Target The target to smooth towards
@param  DeltaTime Time interval
@param  SmoothingTime Timescale over which to smooth. Larger values result in more smoothed behaviour. Can be zero.
```

<a id="sym-1303973"></a>

## UBlueprintSpringMathLibrary::DampVector2D

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 325 · prototype

```
FVector2D UBlueprintSpringMathLibrary::DampVector2D(const FVector2D & Value,const FVector2D & Target,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318484)

Комментарий исходника

```
Smooths a value using exponential damping towards a target.


@param  Value The value to be smoothed
@param  Target The target to smooth towards
@param  DeltaTime Time interval
@param  SmoothingTime Timescale over which to smooth. Larger values result in more smoothed behaviour. Can be zero.
```

<a id="sym-1303974"></a>

## UBlueprintSpringMathLibrary::DampQuat

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 337 · prototype

```
FQuat UBlueprintSpringMathLibrary::DampQuat(const FQuat & Rotation,const FQuat & TargetRotation,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318485)

Комментарий исходника

```
Smooths a rotation using exponential damping towards a target.


@param  Rotation The rotation to be smoothed
@param  TargetRotation The target to smooth towards
@param  DeltaTime Time interval
@param  SmoothingTime Timescale over which to smooth. Larger values result in more smoothed behaviour. Can be zero.
```

<a id="sym-1303975"></a>

## UBlueprintSpringMathLibrary::DampRotator

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 349 · prototype

```
FRotator UBlueprintSpringMathLibrary::DampRotator(const FRotator & Rotation,const FRotator & TargetRotation,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318486)

Комментарий исходника

```
Smooths a value using exponential damping towards a target.


@param  Rotation The rotation to be smoothed
@param  TargetRotation The target to smooth towards
@param  DeltaTime Time interval
@param  SmoothingTime Timescale over which to smooth. Larger values result in more smoothed behaviour. Can be zero.
```

<a id="sym-1303976"></a>

## UBlueprintSpringMathLibrary::DampScale

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 361 · prototype

```
FVector UBlueprintSpringMathLibrary::DampScale(const FVector & Scale,const FVector & TargetScale,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318487)

Комментарий исходника

```
Smooths a scale using exponential damping towards a target.


@param  Scale The scale to be smoothed
@param  TargetScale The target to smooth towards
@param  DeltaTime Time interval
@param  SmoothingTime Timescale over which to smooth. Larger values result in more smoothed behaviour. Can be zero.
```

<a id="sym-1303977"></a>

## UBlueprintSpringMathLibrary::DampTransform

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 373 · prototype

```
FTransform UBlueprintSpringMathLibrary::DampTransform(const FTransform & Transform,const FTransform & TargetTransform,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318488)

Комментарий исходника

```
Smooths a transform using exponential damping towards a target.


@param  Transform The transform to be smoothed
@param  TargetTransform The target to smooth towards
@param  DeltaTime Time interval
@param  SmoothingTime Timescale over which to smooth. Larger values result in more smoothed behaviour. Can be zero.
```

<a id="sym-1303978"></a>

## UBlueprintSpringMathLibrary::SpringCharacterUpdate

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 388 · prototype

```
void UBlueprintSpringMathLibrary::SpringCharacterUpdate(FVector & InOutPosition,FVector & InOutVelocity,FVector & InOutAcceleration,const FVector & TargetVelocity,float DeltaTime,float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318489)

Комментарий исходника

```
Update the position of a character given a target velocity using a simple damped spring

@param InOutPosition The position of the character
@param InOutVelocity The velocity of the character. Needs to be stored and persisted by the caller. Usually initialized to zero and not modified by the caller.
@param InOutAcceleration The acceleration of the character. Needs to be stored and persisted by the caller. Usually initialized to zero and not modified by the caller.
@param TargetVelocity The target velocity of the character.
@param DeltaTime The delta time to tick the character
@param SmoothingTime The time over which to smooth velocity. It takes roughly the smoothing time in order for the character to reach the target velocity.
```

<a id="sym-1303979"></a>

## UBlueprintSpringMathLibrary::SpringCharacterStoppingDistance

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 398 · prototype

```
float UBlueprintSpringMathLibrary::SpringCharacterStoppingDistance(const float InitialVelocity,const float InitialAcceleration,const float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318490)

Комментарий исходника

```
Estimates an approximate stopping distance from a smoothing time for a character using a simple damped spring

@param InitialVelocity The velocity of the character at the start of the stop
@param InitialAcceleration The acceleration of the character at the start of the stop
@param SmoothingTime The time over which to smooth velocity. It takes roughly the smoothing time in order for the character to reach the target velocity.
@return An estimation of the total distance traveled during the stop
```

<a id="sym-1303980"></a>

## UBlueprintSpringMathLibrary::SpringCharacterStoppingTime

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 408 · prototype

```
float UBlueprintSpringMathLibrary::SpringCharacterStoppingTime(const float InitialVelocity,const float SmoothingTime=0.2f,const float VelocityThreshold=1.0f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318491)

Комментарий исходника

```
Estimates an approximate stopping time (how long until the velocity goes below the VelocityThreshold) from a smoothing time for a character using a simple damped spring. Assumes the initial acceleration is zero.

@param InitialVelocity The velocity of the character at the start of the stop
@param SmoothingTime The time over which to smooth velocity. It takes roughly the smoothing time in order for the character to reach the target velocity.
@param VelocityThreshold The velocity threshold at which the character is considered to be stopped in cm/s
@return An estimation of the time taken to come to a stop
```

<a id="sym-1303981"></a>

## UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromStoppingDistance

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 417 · prototype

```
float UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromStoppingDistance(const float InitialVelocity,const float StoppingDistance=100.0f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318492)

Комментарий исходника

```
Estimates an approximate smoothing time from a stopping distance for a character using by a simple damped spring. Assumes the initial acceleration is zero.

@param InitialVelocity The velocity of the character at the start of the stop
@param StoppingDistance The total distance traveled during the stop
@return An estimation of the SmoothingTime of the spring
```

<a id="sym-1303982"></a>

## UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromStoppingTime

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 427 · prototype

```
float UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromStoppingTime(const float InitialVelocity,const float StoppingTime=1.0f,const float VelocityThreshold=10.0f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318493)

Комментарий исходника

```
Estimates an approximate smoothing time from a stopping time for a character using by a simple damped spring. Assumes the initial acceleration is zero.

@param InitialVelocity The velocity of the character at the start of the stop
@param StoppingTime The time taken to come to a stop
@param VelocityThreshold The velocity threshold at which the character is considered to be stopped in cm/s
@return An estimation of the SmoothingTime of the spring
```

<a id="sym-1303983"></a>

## UBlueprintSpringMathLibrary::SpringCharacterStartingDistance

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 437 · prototype

```
float UBlueprintSpringMathLibrary::SpringCharacterStartingDistance(const float TargetVelocity,const float SmoothingTime=0.2f,const float VelocityThreshold=10.0f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318494)

Комментарий исходника

```
Estimates an approximate starting distance (distance traveled until the velocity is within the VelocityThreshold of the target) from a smoothing time for a character using a simple damped spring

@param TargetVelocity The target velocity of the character
@param SmoothingTime The time over which to smooth velocity. It takes roughly the smoothing time in order for the character to reach the target velocity.
@param VelocityThreshold The velocity threshold from the target at which the character is considered to have started in cm/s
@return An estimation of the total distance traveled during the start
```

<a id="sym-1303984"></a>

## UBlueprintSpringMathLibrary::SpringCharacterStartingTime

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 447 · prototype

```
float UBlueprintSpringMathLibrary::SpringCharacterStartingTime(const float TargetVelocity,const float SmoothingTime=0.2f,const float VelocityThreshold=10.0f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318495)

Комментарий исходника

```
Estimates an approximate starting time (time until the velocity is within the VelocityThreshold of the target) from a smoothing time for a character using a simple damped spring.

@param TargetVelocity The target velocity of the character
@param SmoothingTime The time over which to smooth velocity. It takes roughly the smoothing time in order for the character to reach the target velocity.
@param VelocityThreshold The velocity threshold from the target at which the character is considered to have started in cm/s
@return An estimation of the time taken to come to a start
```

<a id="sym-1303985"></a>

## UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromStartingDistance

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 457 · prototype

```
float UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromStartingDistance(const float TargetVelocity,const float StartingDistance=100.0f,const float VelocityThreshold=10.0f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318496)

Комментарий исходника

```
Estimates an approximate smoothing time from a starting distance for a character using by a simple damped spring.

@param TargetVelocity The target velocity of the character
@param StartingDistance The total distance traveled during the start
@param VelocityThreshold The velocity threshold from the target at which the character is considered to have started in cm/s
@return An estimation of the SmoothingTime of the spring
```

<a id="sym-1303986"></a>

## UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromStartingTime

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 467 · prototype

```
float UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromStartingTime(const float TargetVelocity,const float StartingTime=1.0f,const float VelocityThreshold=10.0f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318497)

Комментарий исходника

```
Estimates an approximate smoothing time from a starting time for a character using by a simple damped spring.

@param TargetVelocity The target velocity of the character
@param StartingTime The time taken to come to a start
@param VelocityThreshold The velocity threshold from the target at which the character is considered to have started in cm/s
@return An estimation of the SmoothingTime of the spring
```

<a id="sym-1303987"></a>

## UBlueprintSpringMathLibrary::SpringCharacterTurningTime

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 477 · prototype

```
float UBlueprintSpringMathLibrary::SpringCharacterTurningTime(const float TargetAngle,const float SmoothingTime=0.2f,const float AngleThreshold=5.0f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318498)

Комментарий исходника

```
Estimates an approximate turning time (time until the angle is within the AngleThreshold of the target) from a smoothing time for a character using a simple damped spring. Assumes the initial angular velocity is zero.

@param TargetAngle The target angle of the character in degrees
@param SmoothingTime The time over which to smooth turning. It takes roughly the smoothing time in order for the character to reach the target angle.
@param AngleThreshold The angle threshold from the target at which the character is considered to have turned in degrees
@return An estimation of the time taken to turn
```

<a id="sym-1303988"></a>

## UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromTurningTime

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 487 · prototype

```
float UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromTurningTime(const float TargetAngle,const float TurningTime=1.0f,const float AngleThreshold=5.0f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318499)

Комментарий исходника

```
Estimates an approximate smoothing time from a turning time for a character using by a simple damped spring.

@param TargetAngle The target angle of the character in degrees
@param TurningTime The time taken to come to turn
@param AngleThreshold The angle threshold from the target at which the character is considered to have turned in degrees
@return An estimation of the SmoothingTime of the spring
```

<a id="sym-1303989"></a>

## UBlueprintSpringMathLibrary::SpringCharacterMaximumAcceleration

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 498 · prototype

```
float UBlueprintSpringMathLibrary::SpringCharacterMaximumAcceleration(const float InitialVelocity,const float InitialAcceleration,const float TargetVelocity,const float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318500)

Комментарий исходника

```
Estimates an approximate maximum acceleration from a smoothing time for a character using a simple damped spring.

@param InitialVelocity The initial velocity of the character
@param InitialAcceleration The initial acceleration of the character
@param TargetVelocity The target velocity of the character
@param SmoothingTime The time over which to smooth velocity. It takes roughly the smoothing time in order for the character to reach the target velocity.
@return An estimation of the maximum acceleration
```

<a id="sym-1303990"></a>

## UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromMaximumAcceleration

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 508 · prototype

```
float UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromMaximumAcceleration(const float InitialVelocity,const float TargetVelocity,const float MaximumAcceleration)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318501)

Комментарий исходника

```
Estimates an approximate smoothing time from a maximum acceleration for a character using by a simple damped spring.

@param InitialVelocity The initial velocity of the character
@param TargetVelocity The target velocity of the character
@param MaximumAcceleration The maximum acceleration of the character
@return An estimation of the SmoothingTime of the spring
```

<a id="sym-1303991"></a>

## UBlueprintSpringMathLibrary::SpringCharacterMaximumAngularVelocity

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 519 · prototype

```
float UBlueprintSpringMathLibrary::SpringCharacterMaximumAngularVelocity(const float InitialAngle,const float InitialAngularVelocity,const float TargetAngle,const float SmoothingTime=0.2f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318502)

Комментарий исходника

```
Estimates an approximate maximum angular velocity from a smoothing time for a character using a simple damped spring.

@param InitialAngle The initial angle of the character in degrees
@param InitialAngularVelocity The initial angular velocity of the character in deg/s
@param TargetAngle The target angle of the character
@param SmoothingTime The time over which to smooth angle. It takes roughly the smoothing time in order for the character to reach the target angle.
@return An estimation of the maximum angular velocity
```

<a id="sym-1303992"></a>

## UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromMaximumAngularVelocity

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 529 · prototype

```
float UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromMaximumAngularVelocity(const float InitialAngle,const float TargetAngle,const float MaximumAngularVelocity)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318503)

Комментарий исходника

```
Estimates an approximate smoothing time from a maximum angular velocity for a character using by a simple damped spring.

@param InitialAngle The initial angle of the character in degrees
@param TargetAngle The target angle of the character
@param MaximumAngularVelocity The maximum angular velocity of the character
@return An estimation of the SmoothingTime of the spring
```

<a id="sym-1303993"></a>

## UBlueprintSpringMathLibrary::VelocitySpringCharacterUpdate

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 545 · prototype

```
void UBlueprintSpringMathLibrary::VelocitySpringCharacterUpdate(FVector & InOutPosition,FVector & InOutVelocity,FVector & InOutVelocityIntermediate,FVector & InOutAcceleration,const FVector & TargetVelocity,float DeltaTime,float SmoothingTime=0.2f,float MaxAcceleration=1.0f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318504)

Комментарий исходника

```
Update a position representing a character given a target velocity using a velocity spring.
A velocity spring tracks an intermediate velocity which moves at a maximum acceleration linearly towards a target.
This means unlike the "SpringCharacterUpdate", it will take longer to reach a target velocity that is further away from the current velocity.

@param InOutPosition The position of the character
@param InOutVelocity The velocity of the character. Needs to be stored and persisted by the caller. Usually initialized to zero and not modified by the caller.
@param InOutVelocityIntermediate The intermediate velocity of the character. Needs to be stored and persisted by the caller. Usually initialized to zero and not modified by the caller.
@param InOutAcceleration The acceleration of the character. Needs to be stored and persisted by the caller. Usually initialized to zero and not modified by the caller.
@param TargetVelocity The target velocity of the character.
@param DeltaTime The delta time to tick the character
@param SmoothingTime The time over which to smooth velocity. It takes roughly the smoothing time in order for the character to reach the target velocity.
@param MaxAcceleration Puts a limit on the maximum acceleration that the intermediate velocity can do each frame. If MaxAccel is very large, the behaviour will be the same as SpringCharacterUpdate
```

<a id="sym-1303994"></a>

## UBlueprintSpringMathLibrary::ConvertSmoothingTimeToStrength

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 557 · prototype

```
float UBlueprintSpringMathLibrary::ConvertSmoothingTimeToStrength(float SmoothingTime)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318505)

Комментарий исходника

```
Convert from smoothing time to spring strength.

@param SmoothingTime The smoothing time of the spring in seconds. It is the time by which the output lags the input when critically damped, when the input is changing at a constant rate.
@return The spring strength. This corresponds to the undamped frequency of the spring in hz.
```

<a id="sym-1303995"></a>

## UBlueprintSpringMathLibrary::ConvertStrengthToSmoothingTime

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 565 · prototype

```
float UBlueprintSpringMathLibrary::ConvertStrengthToSmoothingTime(float Strength)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318506)

Комментарий исходника

```
Convert from spring strength to smoothing time.

@param Strength The spring strength. This corresponds to the undamped frequency of the spring in hz.
@return The smoothing time of the spring in seconds. It is the time by which the output lags the input when critically damped, when the input is changing at a constant rate.
```

<a id="sym-1303996"></a>

## UBlueprintSpringMathLibrary::ConvertHalfLifeToSmoothingTime

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 573 · prototype

```
float UBlueprintSpringMathLibrary::ConvertHalfLifeToSmoothingTime(float HalfLife)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318507)

Комментарий исходника

```
Convert a halflife to a smoothing time

@param HalfLife The half life of the spring. How long it takes the value to get halfway towards the target.
@return The smoothing time of the spring in seconds. It is the time by which the output lags the input when critically damped, when the input is changing at a constant rate.
```

<a id="sym-1303997"></a>

## UBlueprintSpringMathLibrary::ConvertSmoothingTimeToHalfLife

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 581 · prototype

```
float UBlueprintSpringMathLibrary::ConvertSmoothingTimeToHalfLife(float SmoothingTime)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318508)

Комментарий исходника

```
Convert a smoothing time to a half life

@param SmoothingTime The smoothing time of the spring in seconds. It is the time by which the output lags the input when critically damped, when the input is changing at a constant rate. 
@return The half life of the spring. How long it takes the value to get halfway towards the target.
```

<a id="sym-1303998"></a>

## UBlueprintSpringMathLibrary::TrackVelocityFloat

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 588 · prototype

```
void UBlueprintSpringMathLibrary::TrackVelocityFloat(float & InOutValue,float & InOutVelocity,float InValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318509)

Комментарий исходника

```
Update the value and velocity using the finite difference
```

<a id="sym-1303999"></a>

## UBlueprintSpringMathLibrary::TrackVelocityVector

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 592 · prototype

```
void UBlueprintSpringMathLibrary::TrackVelocityVector(FVector & InOutValue,FVector & InOutVelocity,FVector InValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318510)

Комментарий исходника

```
Update the value and velocity using the finite difference
```

<a id="sym-1304000"></a>

## UBlueprintSpringMathLibrary::TrackVelocityVector2D

Source/Runtime/Engine/Classes/Kismet/BlueprintSpringMathLibrary.h, строка 596 · prototype

```
void UBlueprintSpringMathLibrary::TrackVelocityVector2D(FVector2D & InOutValue,FVector2D & InOutVelocity,FVector2D InValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318511)

Комментарий исходника

```
Update the value and velocity using the finite difference
```


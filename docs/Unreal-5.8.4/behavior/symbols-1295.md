# Записи 1294001–1295000

[По модулям](README.md) · [Предыдущий том](symbols-1294.md) · [Следующий том](symbols-1296.md)

<a id="sym-1294001"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 141 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnLocalPlayerEvent,ULocalPlayer *)
```

Явное объявление · строки 141–141

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLocalPlayerEvent,ULocalPlayer *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1294002"></a>

## UGameInstance::HandleOpenCommand

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 160 · prototype

```
bool UGameInstance::HandleOpenCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327908)

<a id="sym-1294003"></a>

## UGameInstance::HandleDisconnectCommand

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 161 · prototype

```
bool UGameInstance::HandleDisconnectCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327909)

<a id="sym-1294004"></a>

## UGameInstance::HandleReconnectCommand

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 162 · prototype

```
bool UGameInstance::HandleReconnectCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327910)

<a id="sym-1294005"></a>

## UGameInstance::HandleTravelCommand

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 163 · prototype

```
bool UGameInstance::HandleTravelCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327911)

<a id="sym-1294006"></a>

## UGameInstance::OnPlayTogetherEventReceived

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 166 · prototype

```
void UGameInstance::OnPlayTogetherEventReceived(int32 UserIndex,const TArray<const FUniqueNetId &> & UserList)
```

Комментарий исходника

```
Delegate for handling PS4 play together system events
```

<a id="sym-1294007"></a>

## UGameInstance::OnConsoleInput

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 169 · prototype

```
void UGameInstance::OnConsoleInput(const FString & Command)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327890)

Комментарий исходника

```
Delegate for handling external console commands
```

<a id="sym-1294008"></a>

## UGameInstance::Exec

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 206 · prototype

```
bool UGameInstance::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Out=* GLog)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327912)

<a id="sym-1294009"></a>

## UGameInstance::GetWorld

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 211 · prototype

```
class:UWorld * UGameInstance::GetWorld() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327887)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1294010"></a>

## UGameInstance::FinishDestroy

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 212 · prototype

```
void UGameInstance::FinishDestroy()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327885)

<a id="sym-1294011"></a>

## UGameInstance::AddReferencedObjects

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 213 · prototype

```
void UGameInstance::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327886)

<a id="sym-1294012"></a>

## UGameInstance::Init

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 217 · prototype

```
void UGameInstance::Init()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327889)

Комментарий исходника

```
virtual function to allow custom GameInstances an opportunity to set up what it needs
```

<a id="sym-1294013"></a>

## UGameInstance::ReceiveInit

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 221 · prototype

```
void UGameInstance::ReceiveInit()
```

Явное объявление · строки 221–221

```
221 Объявляет событие UGameInstance::ReceiveInit для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1294014"></a>

## UGameInstance::Shutdown

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 224 · prototype

```
void UGameInstance::Shutdown()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327891)

Комментарий исходника

```
virtual function to allow custom GameInstances an opportunity to do cleanup when shutting down
```

<a id="sym-1294015"></a>

## UGameInstance::ReceiveShutdown

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 228 · prototype

```
void UGameInstance::ReceiveShutdown()
```

Явное объявление · строки 228–228

```
228 Объявляет событие UGameInstance::ReceiveShutdown для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1294016"></a>

## UGameInstance::HandleInputDeviceConnectionChange

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 238 · prototype

```
void UGameInstance::HandleInputDeviceConnectionChange(EInputDeviceConnectionState NewConnectionState,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327892)

Комментарий исходника

```
Callback for handling an Input Device's connection state change.

@param NewConnectionState	The new connection state of this device
@param FPlatformUserId		The User ID whose input device has changed
@param FInputDeviceId		The Input Device ID that has changed connection
@see IPlatformInputDeviceMapper
```

<a id="sym-1294017"></a>

## UGameInstance::HandleInputDevicePairingChange

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 254 · prototype

```
void UGameInstance::HandleInputDevicePairingChange(FInputDeviceId InputDeviceId,FPlatformUserId NewUserPlatformId,FPlatformUserId OldUserPlatformId)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327893)

Комментарий исходника

```
Callback for handling an Input Device pairing change.

@param FInputDeviceId	Input device ID
@param FPlatformUserId	The NewUserPlatformId
@param FPlatformUserId	The OldUserPlatformId
@see IPlatformInputDeviceMapper
```

<a id="sym-1294018"></a>

## UGameInstance::HandleNetworkError

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 264 · prototype

```
void UGameInstance::HandleNetworkError(ENetworkFailure::Type FailureType,bool bIsServer)
```

Явное объявление · строки 264–264

```
264 Объявляет событие UGameInstance::HandleNetworkError для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1294019"></a>

## UGameInstance::HandleTravelError

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 268 · prototype

```
void UGameInstance::HandleTravelError(ETravelFailure::Type FailureType)
```

Явное объявление · строки 268–268

```
268 Объявляет событие UGameInstance::HandleTravelError для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1294020"></a>

## UGameInstance::InitializeStandalone

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 271 · prototype

```
void UGameInstance::InitializeStandalone(const FName InWorldName=NAME_None,UPackage * InWorldPackage=nullptr)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327894)

Комментарий исходника

```
Called to initialize the game instance for standalone instances of the game
```

<a id="sym-1294021"></a>

## UGameInstance::InitializeForMinimalNetRPC

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 274 · prototype

```
void UGameInstance::InitializeForMinimalNetRPC(const FName InPackageName)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327895)

Комментарий исходника

```
Called to initialize the game instance with a minimal world suitable for basic network RPC
```

<a id="sym-1294022"></a>

## UGameInstance::CreateMinimalNetRPCWorld

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 277 · prototype

```
void UGameInstance::CreateMinimalNetRPCWorld(const FName InPackageName,UPackage * & OutWorldPackage,UWorld * & OutWorld)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327896)

Комментарий исходника

```
Static util function used by InitializeForMinimalNetRPC and LoadMap to create the minimal world suitable for basic network RPC
```

<a id="sym-1294023"></a>

## UGameInstance::InitializeForPlayInEditor

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 281 · prototype

```
FGameInstancePIEResult UGameInstance::InitializeForPlayInEditor(int32 PIEInstanceIndex,const FGameInstancePIEParameters & Params)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327898)

Комментарий исходника

```
Called to initialize the game instance for PIE instances of the game
```

<a id="sym-1294024"></a>

## UGameInstance::StartPlayInEditorGameInstance

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 284 · prototype

```
FGameInstancePIEResult UGameInstance::StartPlayInEditorGameInstance(ULocalPlayer * LocalPlayer,const FGameInstancePIEParameters & Params)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327900)

Комментарий исходника

```
Called to actually start the game when doing Play/Simulate In Editor
```

<a id="sym-1294025"></a>

## UGameInstance::PostCreateGameModeForPIE

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 287 · prototype

```
FGameInstancePIEResult UGameInstance::PostCreateGameModeForPIE(const FGameInstancePIEParameters & Params,AGameModeBase * GameMode)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327901)

Комментарий исходника

```
Called as soon as the game mode is spawned, to allow additional PIE setting validation prior to creating the local players / etc... (called on pure clients too, in which case the game mode is nullptr)
```

<a id="sym-1294026"></a>

## UGameInstance::ReportPIEStartupTime

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 289 · prototype

```
void UGameInstance::ReportPIEStartupTime()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327899)

<a id="sym-1294027"></a>

## UGameInstance::GetEngine

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 292 · prototype

```
class:UEngine * UGameInstance::GetEngine() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327888)

<a id="sym-1294028"></a>

## UGameInstance::GetWorldContext

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 294 · function

```
struct:FWorldContext * UGameInstance::GetWorldContext() const
```

AST · строки 294–294

```
294 Возвращает WorldContext
```

<a id="sym-1294029"></a>

## UGameInstance::GetGameViewportClient

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 295 · prototype

```
class:UGameViewportClient * UGameInstance::GetGameViewportClient() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327902)

<a id="sym-1294030"></a>

## UGameInstance::OnWorldChanged

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 298 · prototype

```
void UGameInstance::OnWorldChanged(UWorld * OldWorld,UWorld * NewWorld)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327903)

Комментарий исходника

```
Callback from the world context when the world changes, this ensure the world context is set properly
```

<a id="sym-1294031"></a>

## UGameInstance::StartGameInstance

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 301 · prototype

```
void UGameInstance::StartGameInstance()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327904)

Комментарий исходника

```
Starts the GameInstance state machine running
```

<a id="sym-1294032"></a>

## UGameInstance::JoinSession

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 302 · function

```
bool UGameInstance::JoinSession(ULocalPlayer * LocalPlayer,int32 SessionIndexInSearchResults)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 302–302

```
302 Возвращает false
```

<a id="sym-1294033"></a>

## UGameInstance::JoinSession

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 303 · function

```
bool UGameInstance::JoinSession(ULocalPlayer * LocalPlayer,const FOnlineSessionSearchResult & SearchResult)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 303–303

```
303 Возвращает false
```

<a id="sym-1294034"></a>

## UGameInstance::LoadComplete

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 305 · function

```
void UGameInstance::LoadComplete(const float LoadTime,const FString & MapName)
```

AST · строки 305–305

```
305 Пустое тело функции.
```

<a id="sym-1294035"></a>

## UGameInstance::DebugCreatePlayer

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 317 · prototype

```
void UGameInstance::DebugCreatePlayer(int32 ControllerId)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327918)

Комментарий исходника

```
Debug console command to create a player.
@param ControllerId - The controller ID the player should accept input from.
```

<a id="sym-1294036"></a>

## UGameInstance::DebugRemovePlayer

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 324 · prototype

```
void UGameInstance::DebugRemovePlayer(int32 ControllerId)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327919)

Комментарий исходника

```
Debug console command to remove the player with a given controller ID.
@param ControllerId - The controller ID to search for.
```

<a id="sym-1294037"></a>

## UGameInstance::CreateInitialPlayer

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 326 · prototype

```
ULocalPlayer * UGameInstance::CreateInitialPlayer(FString & OutError)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327913)

<a id="sym-1294038"></a>

## UGameInstance::CreateLocalPlayer

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 335 · prototype

```
ULocalPlayer * UGameInstance::CreateLocalPlayer(int32 ControllerId,FString & OutError,bool bSpawnPlayerController)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327914)

Комментарий исходника

```
Adds a new player.
@param ControllerId - The controller ID the player should accept input from.
@param OutError - If no player is returned, OutError will contain a string describing the reason.
@param bSpawnPlayerController - True if a player controller should be spawned immediately for the new player.
@return The player which was created.
```

<a id="sym-1294039"></a>

## UGameInstance::CreateLocalPlayer

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 344 · prototype

```
ULocalPlayer * UGameInstance::CreateLocalPlayer(FPlatformUserId UserId,FString & OutError,bool bSpawnPlayerController)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327915)

Комментарий исходника

```
Adds a new player.
@param UserId - The platform user id the player should accept input from
@param OutError - If no player is returned, OutError will contain a string describing the reason.
@param bSpawnPlayerController - True if a player controller should be spawned immediately for the new player.
@return The player which was created.
```

<a id="sym-1294040"></a>

## UGameInstance::AddLocalPlayer

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 352 · prototype

```
int32 UGameInstance::AddLocalPlayer(ULocalPlayer * NewPlayer,FPlatformUserId UserId)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327916)

Комментарий исходника

```
Adds a LocalPlayer to the local and global list of Players.

@param	NewPlayer	The player to add
@param	UserId		Id of the platform user associated with the player
```

<a id="sym-1294041"></a>

## UGameInstance::RemoveLocalPlayer

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 359 · prototype

```
bool UGameInstance::RemoveLocalPlayer(ULocalPlayer * ExistingPlayer)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327917)

Комментарий исходника

```
Removes a player.
@param Player - The player to remove.
@return whether the player was successfully removed. Removal is not allowed while connected to a server.
```

<a id="sym-1294042"></a>

## UGameInstance::GetNumLocalPlayers

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 362 · prototype

```
int32 UGameInstance::GetNumLocalPlayers() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327920)

Комментарий исходника

```
Returns number of fully registered local players
```

<a id="sym-1294043"></a>

## UGameInstance::GetLocalPlayerByIndex

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 365 · prototype

```
ULocalPlayer * UGameInstance::GetLocalPlayerByIndex(const int32 Index) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327921)

Комментарий исходника

```
Returns the local player at a certain index, or null if not found
```

<a id="sym-1294044"></a>

## UGameInstance::GetFirstGamePlayer

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 368 · prototype

```
ULocalPlayer * UGameInstance::GetFirstGamePlayer() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327931)

Комментарий исходника

```
Returns the first local player, will not be null during normal gameplay
```

<a id="sym-1294045"></a>

## UGameInstance::GetFirstLocalPlayerController

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 371 · prototype

```
APlayerController * UGameInstance::GetFirstLocalPlayerController(const UWorld * World=nullptr) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327922)

Комментарий исходника

```
Returns the player controller assigned to the first local player. If World is specified it will search within that specific world
```

<a id="sym-1294046"></a>

## UGameInstance::FindLocalPlayerFromControllerId

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 374 · prototype

```
ULocalPlayer * UGameInstance::FindLocalPlayerFromControllerId(const int32 ControllerId) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327925)

Комментарий исходника

```
Returns the local player assigned to a physical Controller Id, or null if not found
```

<a id="sym-1294047"></a>

## UGameInstance::FindLocalPlayerFromPlatformUserId

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 377 · prototype

```
ULocalPlayer * UGameInstance::FindLocalPlayerFromPlatformUserId(const FPlatformUserId UserId) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327926)

Комментарий исходника

```
Returns the local player assigned to this platform user id, or null if not found
```

<a id="sym-1294048"></a>

## UGameInstance::FindLocalPlayerFromDeviceId

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 380 · prototype

```
ULocalPlayer * UGameInstance::FindLocalPlayerFromDeviceId(const FInputDeviceId DeviceID) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327927)

Комментарий исходника

```
Returns the local player who the given input device is assigned to. Null if not found
```

<a id="sym-1294049"></a>

## UGameInstance::FindLocalPlayerFromUniqueNetId

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 383 · prototype

```
ULocalPlayer * UGameInstance::FindLocalPlayerFromUniqueNetId(FUniqueNetIdPtr UniqueNetId) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327929)

Комментарий исходника

```
Returns the local player that has been assigned the specific unique net id
```

<a id="sym-1294050"></a>

## UGameInstance::FindLocalPlayerFromUniqueNetId

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 384 · prototype

```
ULocalPlayer * UGameInstance::FindLocalPlayerFromUniqueNetId(const FUniqueNetId & UniqueNetId) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327928)

<a id="sym-1294051"></a>

## UGameInstance::FindLocalPlayerFromUniqueNetId

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 385 · prototype

```
ULocalPlayer * UGameInstance::FindLocalPlayerFromUniqueNetId(const FUniqueNetIdRepl & UniqueNetId) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327930)

<a id="sym-1294052"></a>

## UGameInstance::GetLocalPlayerIterator

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 388 · prototype

```
TArray<ULocalPlayer * >::TConstIterator UGameInstance::GetLocalPlayerIterator() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327933)

Комментарий исходника

```
Returns const iterator for searching list of local players
```

<a id="sym-1294053"></a>

## UGameInstance::GetLocalPlayers

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 391 · prototype

```
const TArray<ULocalPlayer * > & UGameInstance::GetLocalPlayers() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327934)

Комментарий исходника

```
Returns reference to entire local player list
```

<a id="sym-1294054"></a>

## UGameInstance::GetPrimaryPlayerController

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 399 · prototype

```
APlayerController * UGameInstance::GetPrimaryPlayerController(bool bRequiresValidUniqueId=true) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327923)

Комментарий исходника

```
Get the primary player controller on this machine (others are splitscreen children)
(must have valid player state)
@param bRequiresValidUniqueId - Whether the controller must also have a valid unique id (default true in order to maintain historical behaviour)
@return the primary controller on this machine
```

<a id="sym-1294055"></a>

## UGameInstance::GetPrimaryPlayerUniqueIdRepl

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 406 · prototype

```
FUniqueNetIdRepl UGameInstance::GetPrimaryPlayerUniqueIdRepl() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327924)

Комментарий исходника

```
Get the unique id for the primary player on this machine (others are splitscreen children)

@return the unique id of the primary player on this machine
```

<a id="sym-1294056"></a>

## UGameInstance::CleanupGameViewport

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 408 · prototype

```
void UGameInstance::CleanupGameViewport()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327932)

<a id="sym-1294057"></a>

## UGameInstance::HandleDemoPlaybackFailure

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 413 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UGameInstance::HandleDemoPlaybackFailure(EDemoPlayFailure::Type FailureType,const FString & ErrorString=TEXT (""))
```

AST · строки 413–413

```
413 Пустое тело функции.
```

<a id="sym-1294058"></a>

## UGameInstance::HandleDemoPlaybackFailure

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 416 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UGameInstance::HandleDemoPlaybackFailure(const UE::Net::TNetResult<EReplayResult> & Result)
```

AST · строки 416–416

```
416 Пустое тело функции.
```

<a id="sym-1294059"></a>

## UGameInstance::HandleDemoRecordFailure

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 419 · function

```
void UGameInstance::HandleDemoRecordFailure(const UE::Net::TNetResult<EReplayResult> & Result)
```

AST · строки 419–419

```
419 Пустое тело функции.
```

<a id="sym-1294060"></a>

## UGameInstance::OnSeamlessTravelDuringReplay

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 422 · function

```
void UGameInstance::OnSeamlessTravelDuringReplay()
```

AST · строки 422–422

```
422 Пустое тело функции.
```

<a id="sym-1294061"></a>

## UGameInstance::GetTimerManager

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 424 · function

```
FTimerManager & UGameInstance::GetTimerManager() const
```

Границы Ctags · строки 424–424

```
424 Возвращает *TimerManager
```

<a id="sym-1294062"></a>

## UGameInstance::GetLatentActionManager

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 426 · function

```
FLatentActionManager & UGameInstance::GetLatentActionManager() const
```

Границы Ctags · строки 426–426

```
426 Возвращает *LatentActionManager
```

<a id="sym-1294063"></a>

## UGameInstance::GetSubsystemBase

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 431 · function

```
UGameInstanceSubsystem * UGameInstance::GetSubsystemBase(TSubclassOf<UGameInstanceSubsystem> SubsystemClass) const
```

AST · строки 431–434

```
433 Возвращает SubsystemCollection.GetSubsystem<UGameInstanceSubsystem>(SubsystemClass)
```

<a id="sym-1294064"></a>

## UGameInstance::GetSubsystem

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 440 · function

```
TSubsystemClass * UGameInstance::GetSubsystem() const
```

AST · строки 440–443

```
442 Возвращает SubsystemCollection.GetSubsystem<TSubsystemClass>(TSubsystemClass::StaticClass())
```

<a id="sym-1294065"></a>

## UGameInstance::GetSubsystem

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 450 · function

```
TSubsystemClass * UGameInstance::GetSubsystem(const UGameInstance * GameInstance)
```

AST · строки 450–457

```
452 Если (GameInstance)
454   Возвращает GameInstance->GetSubsystem<TSubsystemClass>()
456 Возвращает nullptr
```

<a id="sym-1294066"></a>

## UGameInstance::GetSubsystemArrayCopy

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 463 · function

```
TArray<TSubsystemClass * > UGameInstance::GetSubsystemArrayCopy() const
```

AST · строки 463–466

```
465 Возвращает SubsystemCollection.GetSubsystemArrayCopy<TSubsystemClass>(TSubsystemClass::StaticClass())
```

<a id="sym-1294067"></a>

## UGameInstance::ForEachSubsystem

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 472 · function

```
void UGameInstance::ForEachSubsystem(TFunctionRef<void (TSubsystemClass *)> Operation) const
```

AST · строки 472–478

```
474 Операция — static_assert(TIsDerivedFrom<TSubsystemClass, UGameInstanceSubsystem>::IsDerived, "TSubsystemClass must be derived from UGameInstanceSubsystem");
475 Возвращает SubsystemCollection.ForEachSubsystem([Operation=MoveTemp(Operation)](UGameInstanceSubsystem* Subsystem){ Operation(CastChecked<TSubsystemClass>(Subsystem)); }, TSubsystemClass::StaticClass())
```

<a id="sym-1294068"></a>

## UGameInstance::ForEachSubsystem::__anon68a780240102

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 475 · function

```
UGameInstance::ForEachSubsystem::__anon68a780240102(UGameInstanceSubsystem* Subsystem)
```

Лямбда AST · строки 475–477

```
475 Захват лямбды — [Operation=MoveTemp(Operation)]
476 Вызывает Operation(CastChecked<TSubsystemClass>(Subsystem))
```

<a id="sym-1294069"></a>

## UGameInstance::StartRecordingReplay

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 488 · prototype

```
void UGameInstance::StartRecordingReplay(const FString & InName,const FString & FriendlyName,const TArray<FString> & AdditionalOptions=TArray<FString> (),TSharedPtr<IAnalyticsProvider> AnalyticsProvider=nullptr)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327935)

Комментарий исходника

```
Start recording a replay with the given custom name and friendly name.

@param InName If not empty, the unique name to use as an identifier for the replay. If empty, a name will be automatically generated by the replay streamer implementation.
@param FriendlyName An optional (may be empty) descriptive name for the replay. Does not have to be unique.
@param AdditionalOptions Additional URL options to append to the URL that will be processed by the replay net driver. Will usually remain empty.
@param AnalyticsProvider Optional pointer to an analytics provider which will also be passed to the replay streamer if set
```

<a id="sym-1294070"></a>

## UGameInstance::StopRecordingReplay

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 491 · prototype

```
void UGameInstance::StopRecordingReplay()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327936)

Комментарий исходника

```
Stop recording a replay if one is currently in progress
```

<a id="sym-1294071"></a>

## UGameInstance::PlayReplay

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 502 · prototype

```
bool UGameInstance::PlayReplay(const FString & InName,UWorld * WorldOverride=nullptr,const TArray<FString> & AdditionalOptions=TArray<FString> ())
```

[Разбор связанной реализации](symbols-1328.md#sym-1327937)

Комментарий исходника

```
Start playing back a previously recorded replay.

@param InName				Name of the replay file.
@param WorldOverride			World in which the replay will be played. Passing null will cause the current world to be used.
@param AdditionalOptions		Additional options that can be read by derived game instances, or the Demo Net Driver.

@return True if the replay began successfully.
```

<a id="sym-1294072"></a>

## UGameInstance::IsReplayDeferred

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 510 · prototype

```
bool UGameInstance::IsReplayDeferred(const FString & ReplayName) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327938)

Комментарий исходника

```
If given replay playback was deferred and has not started playback yet, this will return true.

@param ReplayName Name of the replay file.
@return True if replay playback was deferred
```

<a id="sym-1294073"></a>

## UGameInstance::PlayReplayPlaylist

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 522 · prototype

```
bool UGameInstance::PlayReplayPlaylist(const struct FReplayPlaylistParams & PlaylistParams)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327940)

Комментарий исходника

```
Start playing back a playlist of previously recorded replays.

Using "ExitAfterReplay" on the command line will cause the system to exit *after* the last
replay has been played.

Using the "Demo.Loop" CVar will cause the entire replay playlist to loop.

@return True if the first replay began successfully.
```

<a id="sym-1294074"></a>

## UGameInstance::AddUserToReplay

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 529 · prototype

```
void UGameInstance::AddUserToReplay(const FString & UserString)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327941)

Комментарий исходника

```
Adds a join-in-progress user to the set of users associated with the currently recording replay (if any)

@param UserString a string that uniquely identifies the user, usually their FUniqueNetId
```

<a id="sym-1294075"></a>

## UGameInstance::EnableListenServer

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 539 · prototype

```
bool UGameInstance::EnableListenServer(bool bEnable,int32 PortOverride=0)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327943)

Комментарий исходника

```
Turns on/off listen server capability for a game instance
By default this will set up the persistent URL state so it persists across server travels and spawn the appropriate network listener

@param bEnable turn on or off the listen server
@param PortOverride will use this specific port, or if 0 will use the URL default port
@return true if desired settings were applied, games can override to deny changes in certain states
```

<a id="sym-1294076"></a>

## UGameInstance::HandleGameNetControlMessage

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 545 · function

```
void UGameInstance::HandleGameNetControlMessage(class UNetConnection * Connection,uint8 MessageByte,const FString & MessageStr)
```

AST · строки 545–546

```
546 Пустое тело функции.
```

<a id="sym-1294077"></a>

## UGameInstance::ReceivedNetworkEncryptionToken

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 549 · prototype

```
void UGameInstance::ReceivedNetworkEncryptionToken(const FString & EncryptionToken,const FOnEncryptionKeyResponse & Delegate)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327944)

Комментарий исходника

```
Handle setting up encryption keys. Games that override this MUST call the delegate when their own (possibly async) processing is complete.
```

<a id="sym-1294078"></a>

## UGameInstance::ReceivedNetworkEncryptionAck

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 552 · prototype

```
void UGameInstance::ReceivedNetworkEncryptionAck(const FOnEncryptionKeyResponse & Delegate)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327945)

Комментарий исходника

```
Called when a client receives the EncryptionAck control message from the server, will generally enable encryption.
```

<a id="sym-1294079"></a>

## UGameInstance::ReceivedNetworkEncryptionFailure

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 555 · prototype

```
EEncryptionFailureAction UGameInstance::ReceivedNetworkEncryptionFailure(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327946)

Комментарий исходника

```
Called when a connecting client fails to setup encryption
```

<a id="sym-1294080"></a>

## UGameInstance::PreloadContentForURL

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 558 · prototype

```
void UGameInstance::PreloadContentForURL(FURL InURL)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327954)

Комментарий исходника

```
Call to preload any content before loading a map URL, used during seamless travel as well as map loading
```

<a id="sym-1294081"></a>

## UGameInstance::CreateGameModeForURL

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 561 · prototype

```
class:AGameModeBase * UGameInstance::CreateGameModeForURL(FURL InURL,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327955)

Комментарий исходника

```
Call to create the game mode for a given map URL
```

<a id="sym-1294082"></a>

## UGameInstance::SetPersistentTravelURL

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 564 · prototype

```
void UGameInstance::SetPersistentTravelURL(FURL InURL)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327942)

Комментарий исходника

```
Call to modify the saved url that will be used as a base for future map travels
```

<a id="sym-1294083"></a>

## UGameInstance::OverrideGameModeClass

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 567 · prototype

```
TSubclassOf<AGameModeBase> UGameInstance::OverrideGameModeClass(TSubclassOf<AGameModeBase> GameModeClass,const FString & MapName,const FString & Options,const FString & Portal) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327956)

Комментарий исходника

```
Return the game mode subclass to use for a given map, options, and portal. By default return passed in one
```

<a id="sym-1294084"></a>

## UGameInstance::ModifyClientTravelLevelURL

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 573 · function

```
void UGameInstance::ModifyClientTravelLevelURL(FString & LevelName)
```

AST · строки 573–575

```
574 Пустое тело функции.
```

<a id="sym-1294085"></a>

## UGameInstance::DelayPendingNetGameTravel

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 580 · function

```
bool UGameInstance::DelayPendingNetGameTravel()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 580–583

```
582 Возвращает false
```

<a id="sym-1294086"></a>

## UGameInstance::DelayCompletionOfPendingNetGameTravel

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 588 · function

```
bool UGameInstance::DelayCompletionOfPendingNetGameTravel()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 588–591

```
590 Возвращает false
```

<a id="sym-1294087"></a>

## UGameInstance::GetOnlineSession

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 597 · function

```
class:UOnlineSession * UGameInstance::GetOnlineSession() const
```

AST · строки 597–597

```
597 Возвращает OnlineSession
```

<a id="sym-1294088"></a>

## UGameInstance::GetOnlineSessionClass

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 600 · prototype

```
TSubclassOf<UOnlineSession> UGameInstance::GetOnlineSessionClass()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327947)

Комментарий исходника

```
@return OnlineSession class to use for this game instance
```

<a id="sym-1294089"></a>

## UGameInstance::IsDedicatedServerInstance

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 603 · prototype

```
bool UGameInstance::IsDedicatedServerInstance() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327948)

Комментарий исходника

```
Returns true if this instance is for a dedicated server world
```

<a id="sym-1294090"></a>

## UGameInstance::GetOnlinePlatformName

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 613 · prototype

```
FName UGameInstance::GetOnlinePlatformName() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327949)

Комментарий исходника

```
Retrieves the name of the online subsystem for the platform used by this instance.
This will be used as the value of the PlayerOnlinePlatformName parameter in
the NMT_Login message when this client connects to a server.
Normally this will be the same as the DefaultPlatformService config value,
but games may override it if they need non-default behavior (for example,
if they are using multiple online subsystems at the same time).
```

<a id="sym-1294091"></a>

## UGameInstance::ClientTravelToSession

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 624 · prototype

```
bool UGameInstance::ClientTravelToSession(int32 ControllerId,FName InSessionName)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327950)

Комментарий исходника

```
Helper function for traveling to a session that has already been joined via the online platform
Grabs the URL from the session info and travels

@param ControllerId controller initiating the request
@param InSessionName name of session to travel to

@return true if able or attempting to travel, false otherwise
```

<a id="sym-1294092"></a>

## UGameInstance::NotifyPreClientTravel

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 627 · prototype

```
void UGameInstance::NotifyPreClientTravel(const FString & PendingURL,ETravelType TravelType,bool bIsSeamlessTravel)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327951)

Комментарий исходника

```
Broadcast a notification that travel is occurring
```

<a id="sym-1294093"></a>

## UGameInstance::OnNotifyPreClientTravel

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 629 · function

```
FOnPreClientTravel & UGameInstance::OnNotifyPreClientTravel()
```

Границы Ctags · строки 629–629

```
629 Возвращает NotifyPreClientTravelDelegates
```

<a id="sym-1294094"></a>

## UGameInstance::GetOnPawnControllerChanged

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 632 · function

```
FOnPawnControllerChanged & UGameInstance::GetOnPawnControllerChanged()
```

Границы Ctags · строки 632–632

```
632 Возвращает OnPawnControllerChangedDelegates
```

<a id="sym-1294095"></a>

## UGameInstance::ReturnToMainMenu

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 637 · prototype

```
void UGameInstance::ReturnToMainMenu()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327953)

Комментарий исходника

```
Calls HandleDisconnect on either the OnlineSession if it exists or the engine, to cause a travel back to the default map. The instance must have a world.
```

<a id="sym-1294096"></a>

## UGameInstance::RegisterReferencedObject

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 640 · prototype

```
void UGameInstance::RegisterReferencedObject(UObject * ObjectToReference)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327957)

Комментарий исходника

```
Registers an object to keep alive as long as this game instance is alive
```

<a id="sym-1294097"></a>

## UGameInstance::UnregisterReferencedObject

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 643 · prototype

```
void UGameInstance::UnregisterReferencedObject(UObject * ObjectToReference)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327958)

Комментарий исходника

```
Remove a referenced object, this will allow it to GC out
```

<a id="sym-1294098"></a>

## UGameInstance::GetDesiredReplicationSystem

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 646 · prototype

```
EReplicationSystem UGameInstance::GetDesiredReplicationSystem(FName InNetDriverDefinition) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327952)

Комментарий исходника

```
Allows a GameInstance to override the default configured replication system for it's specific conditions. Return Default to use the configured replication system.
```

<a id="sym-1294099"></a>

## UGameInstance::OverrideIrisReplicationSystemConfig

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 649 · function

```
void UGameInstance::OverrideIrisReplicationSystemConfig(FNetDriverReplicationSystemConfig & OutConfig,bool bIsServer) const
```

AST · строки 649–649

```
649 Пустое тело функции.
```

<a id="sym-1294100"></a>

## UGameInstance::BroadcastOnStart

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 653 · prototype

```
void UGameInstance::BroadcastOnStart()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327905)

Комментарий исходника

```
Non-virtual dispatch for OnStart, also calls the associated global OnStartGameInstance.
```

<a id="sym-1294101"></a>

## UGameInstance::OnStart

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 656 · prototype

```
void UGameInstance::OnStart()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327906)

Комментарий исходника

```
Called when the game instance is started either normally or through PIE.
```

<a id="sym-1294102"></a>

## UGameInstance::GetMapOverrideName

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 659 · prototype

```
bool UGameInstance::GetMapOverrideName(const TCHAR * CmdLine,FString & OverrideMapName)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327907)

Комментарий исходника

```
Find a map override argument on the command-line string (the first argument without a leading '-' or -map=..., whichever comes first).
```

<a id="sym-1294103"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 45 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FCustomNavigationHandler,const uint32,TSharedPtr<SWidget>)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCustomNavigationHandler,const uint32,TSharedPtr<SWidget>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1294104"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 48 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOverrideInputKeyHandler,FInputKeyEventArgs &)
```

Явное объявление · строки 48–48

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOverrideInputKeyHandler,FInputKeyEventArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1294105"></a>

## DECLARE_DELEGATE_RetVal_FourParams

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 51 · prototype

```
DECLARE_DELEGATE_RetVal_FourParams(bool,FOverrideInputAxisHandler,FInputKeyEventArgs &,float &,float &,int32 &)
```

Явное объявление · строки 51–51

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOverrideInputAxisHandler,FInputKeyEventArgs &,float &,float &,int32 &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:81  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1294106"></a>

## DECLARE_MULTICAST_DELEGATE_SevenParams

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 53 · prototype

```
DECLARE_MULTICAST_DELEGATE_SevenParams(FOnInputAxisSignature,FViewport *,int32,FKey,float,float,int32,bool)
```

Явное объявление · строки 53–53

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInputAxisSignature,FViewport *,int32,FKey,float,float,int32,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:103  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type, Param7Type))
```

<a id="sym-1294107"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 54 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnInputKeySignature,const FInputKeyEventArgs &)
```

Явное объявление · строки 54–54

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInputKeySignature,const FInputKeyEventArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1294108"></a>

## UGameViewportClient::UGameViewportClient

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 77 · prototype

```
UGameViewportClient::UGameViewportClient(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328287)

Комментарий исходника

```
DO NOT USE. This constructor is for internal usage only for hot-reload purposes.
```

<a id="sym-1294109"></a>

## UGameViewportClient::~UGameViewportClient

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 79 · prototype

```
UGameViewportClient::~UGameViewportClient()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328288)

<a id="sym-1294110"></a>

## UGameViewportClient::SSSwapControllers

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 133 · prototype

```
void UGameViewportClient::SSSwapControllers()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328365)

Комментарий исходника

```
Rotates controller ids among gameplayers, useful for testing splitscreen with only one controller.
```

<a id="sym-1294111"></a>

## UGameViewportClient::ShowTitleSafeArea

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 139 · prototype

```
void UGameViewportClient::ShowTitleSafeArea()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328366)

Комментарий исходника

```
Exec for toggling the display of the title safe area
@deprecated Use the cvar "r.DebugSafeZone.Mode=1".
```

<a id="sym-1294112"></a>

## UGameViewportClient::SetConsoleTarget

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 143 · prototype

```
void UGameViewportClient::SetConsoleTarget(int32 PlayerIndex)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328367)

Комментарий исходника

```
Sets the player which console commands will be executed in the context of.
```

<a id="sym-1294113"></a>

## UGameViewportClient::AddCursorWidget

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 147 · prototype

```
void UGameViewportClient::AddCursorWidget(EMouseCursor::Type Cursor,class UUserWidget * CursorWidget)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328332)

Комментарий исходника

```
Add a Widget to use for specified cursor type
```

<a id="sym-1294114"></a>

## UGameViewportClient::GetWorld

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 150 · prototype

```
UWorld * UGameViewportClient::GetWorld() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328302)

Комментарий исходника

```
Returns a relative world context for this viewport.
```

<a id="sym-1294115"></a>

## UGameViewportClient::CreateViewport

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 153 · prototype

```
TSharedRef<FSceneViewport> UGameViewportClient::CreateViewport(TSharedPtr<SViewport> InViewportWidget)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328292)

Комментарий исходника

```
Create the game viewport
```

<a id="sym-1294116"></a>

## UGameViewportClient::CreateGameViewport

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 155 · prototype

```
FSceneViewport * UGameViewportClient::CreateGameViewport(TSharedPtr<SViewport> InViewportWidget)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328293)

<a id="sym-1294117"></a>

## UGameViewportClient::GetGameViewport

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 158 · prototype

```
FSceneViewport * UGameViewportClient::GetGameViewport()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328294)

Комментарий исходника

```
Returns the game viewport
```

<a id="sym-1294118"></a>

## UGameViewportClient::GetGameViewport

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 159 · prototype

```
const FSceneViewport * UGameViewportClient::GetGameViewport() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328295)

<a id="sym-1294119"></a>

## UGameViewportClient::GetGameViewportWidget

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 162 · prototype

```
TSharedPtr<SViewport> UGameViewportClient::GetGameViewportWidget() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328296)

Комментарий исходника

```
Returns the widget for this viewport
```

<a id="sym-1294120"></a>

## UGameViewportClient::GetGameInstance

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 165 · prototype

```
UGameInstance * UGameViewportClient::GetGameInstance() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328303)

Комментарий исходника

```
Returns the relevant game instance for this viewport
```

<a id="sym-1294121"></a>

## UGameViewportClient::Init

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 167 · prototype

```
void UGameViewportClient::Init(struct FWorldContext & WorldContext,UGameInstance * OwningGameInstance,bool bCreateNewAudioDevice=true)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328300)

<a id="sym-1294122"></a>

## UGameViewportClient::PostInitProperties

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 171 · prototype

```
void UGameViewportClient::PostInitProperties()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328289)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1294123"></a>

## UGameViewportClient::BeginDestroy

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 172 · prototype

```
void UGameViewportClient::BeginDestroy()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328290)

<a id="sym-1294124"></a>

## UGameViewportClient::RedrawRequested

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 176 · function

```
void UGameViewportClient::RedrawRequested(FViewport * InViewport)
```

AST · строки 176–176

```
176 Пустое тело функции.
```

<a id="sym-1294125"></a>

## UGameViewportClient::InputKey

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 177 · prototype

```
bool UGameViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328306)

<a id="sym-1294126"></a>

## UGameViewportClient::InputAxis

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 178 · prototype

```
bool UGameViewportClient::InputAxis(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328309)

<a id="sym-1294127"></a>

## UGameViewportClient::InputChar

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 179 · prototype

```
bool UGameViewportClient::InputChar(FViewport * Viewport,int32 ControllerId,TCHAR Character)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328312)

<a id="sym-1294128"></a>

## UGameViewportClient::InputTouch

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 180 · prototype

```
bool UGameViewportClient::InputTouch(FViewport * const InViewport,const FTouchId TouchId,const ETouchType::Type Type,const FVector2D & TouchLocation,const float Force,const uint64 Timestamp)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328313)

<a id="sym-1294129"></a>

## UGameViewportClient::InputMotion

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 181 · prototype

```
bool UGameViewportClient::InputMotion(FViewport * Viewport,const FInputDeviceId DeviceId,const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration,const uint64 Timestamp)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328314)

<a id="sym-1294130"></a>

## UGameViewportClient::InputGesture

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 182 · prototype

```
bool UGameViewportClient::InputGesture(FViewport * Viewport,const FInputDeviceId DeviceId,EGestureEvent GestureType,EGesturePhase GesturePhase,const FVector2D & GestureDelta,bool bIsDirectionInvertedFromDevice,const uint64 Timestamp)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328315)

<a id="sym-1294131"></a>

## UGameViewportClient::GetCursor

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 183 · prototype

```
EMouseCursor::Type UGameViewportClient::GetCursor(FViewport * Viewport,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328323)

<a id="sym-1294132"></a>

## UGameViewportClient::MapCursor

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 184 · prototype

```
TOptional<TSharedRef<SWidget>> UGameViewportClient::MapCursor(FViewport * Viewport,const FCursorReply & CursorReply)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328333)

<a id="sym-1294133"></a>

## UGameViewportClient::Precache

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 185 · prototype

```
void UGameViewportClient::Precache()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328352)

<a id="sym-1294134"></a>

## UGameViewportClient::Draw

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 186 · prototype

```
void UGameViewportClient::Draw(FViewport * Viewport,FCanvas * SceneCanvas)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328346)

<a id="sym-1294135"></a>

## UGameViewportClient::ProcessScreenShots

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 187 · prototype

```
bool UGameViewportClient::ProcessScreenShots(FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328351)

<a id="sym-1294136"></a>

## UGameViewportClient::QueryShowFocus

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 188 · prototype

```
TOptional<bool> UGameViewportClient::QueryShowFocus(const EFocusCause InFocusCause) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328353)

<a id="sym-1294137"></a>

## UGameViewportClient::LostFocus

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 189 · prototype

```
void UGameViewportClient::LostFocus(FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328354)

<a id="sym-1294138"></a>

## UGameViewportClient::ReceivedFocus

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 190 · prototype

```
void UGameViewportClient::ReceivedFocus(FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328355)

<a id="sym-1294139"></a>

## UGameViewportClient::Activated

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 191 · prototype

```
void UGameViewportClient::Activated(FViewport * InViewport,const FWindowActivateEvent & InActivateEvent)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328356)

<a id="sym-1294140"></a>

## UGameViewportClient::Deactivated

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 192 · prototype

```
void UGameViewportClient::Deactivated(FViewport * InViewport,const FWindowActivateEvent & InActivateEvent)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328357)

<a id="sym-1294141"></a>

## UGameViewportClient::IsInPermanentCapture

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 193 · prototype

```
bool UGameViewportClient::IsInPermanentCapture()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328358)

<a id="sym-1294142"></a>

## UGameViewportClient::WindowCloseRequested

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 194 · prototype

```
bool UGameViewportClient::WindowCloseRequested()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328359)

<a id="sym-1294143"></a>

## UGameViewportClient::CloseRequested

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 195 · prototype

```
void UGameViewportClient::CloseRequested(FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328360)

<a id="sym-1294144"></a>

## UGameViewportClient::IsOrtho

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 196 · prototype

```
bool UGameViewportClient::IsOrtho() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328361)

<a id="sym-1294145"></a>

## UGameViewportClient::MouseEnter

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 197 · prototype

```
void UGameViewportClient::MouseEnter(FViewport * Viewport,int32 x,int32 y)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328318)

<a id="sym-1294146"></a>

## UGameViewportClient::MouseLeave

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 198 · prototype

```
void UGameViewportClient::MouseLeave(FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328319)

<a id="sym-1294147"></a>

## UGameViewportClient::SetIsSimulateInEditorViewport

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 199 · prototype

```
void UGameViewportClient::SetIsSimulateInEditorViewport(bool bInIsSimulateInEditorViewport)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328316)

<a id="sym-1294148"></a>

## UGameViewportClient::FinalizeViews

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 204 · function

```
void UGameViewportClient::FinalizeViews(class FSceneViewFamily * ViewFamily,const TMap<ULocalPlayer *,FSceneView * > & PlayerViewMap)
```

AST · строки 204–205

```
205 Пустое тело функции.
```

<a id="sym-1294149"></a>

## UGameViewportClient::Exec

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 209 · prototype

```
bool UGameViewportClient::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328400)

<a id="sym-1294150"></a>

## UGameViewportClient::Exec_Runtime

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 212 · prototype

```
bool UGameViewportClient::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328401)

<a id="sym-1294151"></a>

## UGameViewportClient::TryToggleFullscreenOnInputKey

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 219 · prototype

```
bool UGameViewportClient::TryToggleFullscreenOnInputKey(FKey Key,EInputEvent EventType)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328304)

Комментарий исходника

```
Gives the game's custom viewport client a way to handle F11 or Alt+Enter before processing the input
```

<a id="sym-1294152"></a>

## UGameViewportClient::RemapControllerInput

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 222 · prototype

```
void UGameViewportClient::RemapControllerInput(FInputKeyEventArgs & InOutKeyEvent)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328305)

Комментарий исходника

```
Function that handles remapping controller information for cases like PIE
```

<a id="sym-1294153"></a>

## UGameViewportClient::HandleForceFullscreenCommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 227 · prototype

```
bool UGameViewportClient::HandleForceFullscreenCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328402)

Комментарий исходника

```
Exec command handlers
```

<a id="sym-1294154"></a>

## UGameViewportClient::HandleShowCommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 228 · prototype

```
bool UGameViewportClient::HandleShowCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328403)

<a id="sym-1294155"></a>

## UGameViewportClient::HandleShowLayerCommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 229 · prototype

```
bool UGameViewportClient::HandleShowLayerCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328412)

<a id="sym-1294156"></a>

## UGameViewportClient::HandleViewModeCommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 230 · prototype

```
bool UGameViewportClient::HandleViewModeCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328413)

<a id="sym-1294157"></a>

## UGameViewportClient::HandleNextViewModeCommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 231 · prototype

```
bool UGameViewportClient::HandleNextViewModeCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328414)

<a id="sym-1294158"></a>

## UGameViewportClient::HandlePrevViewModeCommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 232 · prototype

```
bool UGameViewportClient::HandlePrevViewModeCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328415)

<a id="sym-1294159"></a>

## UGameViewportClient::HandlePreCacheCommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 233 · prototype

```
bool UGameViewportClient::HandlePreCacheCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328416)

<a id="sym-1294160"></a>

## UGameViewportClient::HandleToggleFullscreenCommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 234 · prototype

```
bool UGameViewportClient::HandleToggleFullscreenCommand()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328418)

<a id="sym-1294161"></a>

## UGameViewportClient::HandleSetResCommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 235 · prototype

```
bool UGameViewportClient::HandleSetResCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328419)

<a id="sym-1294162"></a>

## UGameViewportClient::HandleHighresScreenshotCommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 236 · prototype

```
bool UGameViewportClient::HandleHighresScreenshotCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328420)

<a id="sym-1294163"></a>

## UGameViewportClient::HandleHighresScreenshotUICommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 237 · prototype

```
bool UGameViewportClient::HandleHighresScreenshotUICommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328421)

<a id="sym-1294164"></a>

## UGameViewportClient::HandleScreenshotCommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 238 · prototype

```
bool UGameViewportClient::HandleScreenshotCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328422)

<a id="sym-1294165"></a>

## UGameViewportClient::HandleBugScreenshotwithHUDInfoCommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 239 · prototype

```
bool UGameViewportClient::HandleBugScreenshotwithHUDInfoCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328423)

<a id="sym-1294166"></a>

## UGameViewportClient::HandleBugScreenshotCommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 240 · prototype

```
bool UGameViewportClient::HandleBugScreenshotCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328424)

<a id="sym-1294167"></a>

## UGameViewportClient::HandleKillParticlesCommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 241 · prototype

```
bool UGameViewportClient::HandleKillParticlesCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328425)

<a id="sym-1294168"></a>

## UGameViewportClient::HandleForceSkelLODCommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 242 · prototype

```
bool UGameViewportClient::HandleForceSkelLODCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328426)

<a id="sym-1294169"></a>

## UGameViewportClient::HandleDisplayCommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 243 · prototype

```
bool UGameViewportClient::HandleDisplayCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328427)

<a id="sym-1294170"></a>

## UGameViewportClient::HandleDisplayAllCommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 244 · prototype

```
bool UGameViewportClient::HandleDisplayAllCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328428)

<a id="sym-1294171"></a>

## UGameViewportClient::HandleDisplayAllLocationCommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 245 · prototype

```
bool UGameViewportClient::HandleDisplayAllLocationCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328429)

<a id="sym-1294172"></a>

## UGameViewportClient::HandleDisplayAllRotationCommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 246 · prototype

```
bool UGameViewportClient::HandleDisplayAllRotationCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328430)

<a id="sym-1294173"></a>

## UGameViewportClient::HandleDisplayClearCommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 247 · prototype

```
bool UGameViewportClient::HandleDisplayClearCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328431)

<a id="sym-1294174"></a>

## UGameViewportClient::HandleGetAllLocationCommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 248 · prototype

```
bool UGameViewportClient::HandleGetAllLocationCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328432)

<a id="sym-1294175"></a>

## UGameViewportClient::HandleGetAllRotationCommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 249 · prototype

```
bool UGameViewportClient::HandleGetAllRotationCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328433)

<a id="sym-1294176"></a>

## UGameViewportClient::HandleTextureDefragCommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 250 · prototype

```
bool UGameViewportClient::HandleTextureDefragCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328434)

<a id="sym-1294177"></a>

## UGameViewportClient::AddViewportWidgetContent

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 258 · prototype

```
void UGameViewportClient::AddViewportWidgetContent(TSharedRef<class SWidget> ViewportContent,const int32 ZOrder=0)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328386)

Комментарий исходника

```
Adds a widget to the Slate viewport's overlay (i.e for in game UI or tools) at the specified Z-order

@param  ViewportContent	The widget to add.  Must be valid.
@param  ZOrder  The Z-order index for this widget.  Larger values will cause the widget to appear on top of widgets with lower values.
```

<a id="sym-1294178"></a>

## UGameViewportClient::RemoveViewportWidgetContent

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 265 · prototype

```
void UGameViewportClient::RemoveViewportWidgetContent(TSharedRef<class SWidget> ViewportContent)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328387)

Комментарий исходника

```
Removes a previously-added widget from the Slate viewport

@param	ViewportContent  The widget to remove.  Must be valid.
```

<a id="sym-1294179"></a>

## UGameViewportClient::AddViewportWidgetForPlayer

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 275 · prototype

```
void UGameViewportClient::AddViewportWidgetForPlayer(ULocalPlayer * Player,TSharedRef<SWidget> ViewportContent,const int32 ZOrder)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328388)

Комментарий исходника

```
Adds a widget to the Slate viewport's overlay (i.e for in game UI or tools) at the specified Z-order.
associates it with a specific player and keeps it in their sub-rect.

@param  Player The player to add the widget to.
@param  ViewportContent	The widget to add.  Must be valid.
@param  ZOrder  The Z-order index for this widget.  Larger values will cause the widget to appear on top of widgets with lower values.
```

<a id="sym-1294180"></a>

## UGameViewportClient::RemoveViewportWidgetForPlayer

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 283 · prototype

```
void UGameViewportClient::RemoveViewportWidgetForPlayer(ULocalPlayer * Player,TSharedRef<SWidget> ViewportContent)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328389)

Комментарий исходника

```
Removes a previously-added widget from the Slate viewport, in the player's section.

@param	Player The player to remove the widget's viewport from. Null will remove the widget regardless of which player it was added for.
@param	ViewportContent  The widget to remove.  Must be valid.
```

<a id="sym-1294181"></a>

## UGameViewportClient::RemoveAllViewportWidgets

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 288 · prototype

```
void UGameViewportClient::RemoveAllViewportWidgets()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328390)

Комментарий исходника

```
This function removes all widgets from the viewport overlay
```

<a id="sym-1294182"></a>

## UGameViewportClient::AddGameLayerWidget

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 296 · prototype

```
void UGameViewportClient::AddGameLayerWidget(TSharedRef<SWidget> ViewportContent,const int32 ZOrder)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328391)

Комментарий исходника

```
Adds a widget to the Slate viewport's game overlay (i.e for top-level debug tools) at the specified Z-order.

@param  ViewportContent	The widget to add.  Must be valid.
@param  ZOrder  The Z-order index for this widget.  Larger values will cause the widget to appear on top of widgets with lower values.
```

<a id="sym-1294183"></a>

## UGameViewportClient::RemoveGameLayerWidget

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 303 · prototype

```
void UGameViewportClient::RemoveGameLayerWidget(TSharedRef<SWidget> ViewportContent)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328392)

Комментарий исходника

```
Removes a previously-added widget from the Slate viewport's game overlay.

@param	ViewportContent  The widget to remove.  Must be valid.
```

<a id="sym-1294184"></a>

## UGameViewportClient::RebuildCursors

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 308 · prototype

```
void UGameViewportClient::RebuildCursors()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328301)

Комментарий исходника

```
Recreates cursor widgets from UISettings class.
```

<a id="sym-1294185"></a>

## UGameViewportClient::DetachViewportClient

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 314 · prototype

```
void UGameViewportClient::DetachViewportClient()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328291)

Комментарий исходника

```
Cleans up all rooted or referenced objects created or managed by the GameViewportClient.  This method is called
when this GameViewportClient has been disassociated with the game engine (i.e. is no longer the engine's GameViewport).
```

<a id="sym-1294186"></a>

## UGameViewportClient::Tick

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 320 · prototype

```
void UGameViewportClient::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328297)

Комментарий исходника

```
Called every frame to allow the game viewport to update time based state.
@param	DeltaTime	The time since the last call to Tick.
```

<a id="sym-1294187"></a>

## UGameViewportClient::RequiresUncapturedAxisInput

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 326 · prototype

```
bool UGameViewportClient::RequiresUncapturedAxisInput() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328322)

Комментарий исходника

```
Determines whether this viewport client should receive calls to InputAxis() if the game's window is not currently capturing the mouse.
Used by the UI system to easily receive calls to InputAxis while the viewport's mouse capture is disabled.
```

<a id="sym-1294188"></a>

## UGameViewportClient::SetViewportFrame

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 333 · function

```
void UGameViewportClient::SetViewportFrame(FSceneViewport * InViewportFrame)
```

AST с фрагментами · строки 333–338

```
335 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SetViewport(InViewportFrame);
337 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1294189"></a>

## UGameViewportClient::SetViewport

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 345 · prototype

```
void UGameViewportClient::SetViewport(FSceneViewport * InViewportFrame)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328334)

Комментарий исходника

```
Set this GameViewportClient's viewport to the viewport specified
@param	InViewportFrame	The viewport to set
```

<a id="sym-1294190"></a>

## UGameViewportClient::SetViewportOverlayWidget

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 348 · prototype

```
void UGameViewportClient::SetViewportOverlayWidget(TSharedPtr<SWindow> InWindow,TSharedRef<SOverlay> InViewportOverlayWidget)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328338)

<a id="sym-1294191"></a>

## UGameViewportClient::SetGameLayerManager

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 351 · prototype

```
void UGameViewportClient::SetGameLayerManager(TSharedPtr<IGameLayerManager> LayerManager)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328339)

<a id="sym-1294192"></a>

## UGameViewportClient::GetGameLayerManager

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 356 · function

```
TSharedPtr<IGameLayerManager> UGameViewportClient::GetGameLayerManager() const
```

AST · строки 356–359

```
358 Возвращает GameLayerManager
```

<a id="sym-1294193"></a>

## UGameViewportClient::GetWindow

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 362 · prototype

```
TSharedPtr<SWindow> UGameViewportClient::GetWindow() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328337)

Комментарий исходника

```
Returns access to this viewport's Slate window
```

<a id="sym-1294194"></a>

## UGameViewportClient::ConsoleCommand

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 369 · prototype

```
FString UGameViewportClient::ConsoleCommand(const FString & Command)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328298)

Комментарий исходника

```
Process Console Command

@param	Command		command to process
```

<a id="sym-1294195"></a>

## UGameViewportClient::GetViewportSize

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 376 · prototype

```
void UGameViewportClient::GetViewportSize(FVector2D & ViewportSize) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328340)

Комментарий исходника

```
Retrieve the size of the main viewport.

@param	out_ViewportSize	[out] will be filled in with the size of the main viewport
```

<a id="sym-1294196"></a>

## UGameViewportClient::IsFullScreenViewport

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 379 · prototype

```
bool UGameViewportClient::IsFullScreenViewport() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328341)

Комментарий исходника

```
@return Whether or not the main viewport is fullscreen or windowed.
```

<a id="sym-1294197"></a>

## UGameViewportClient::IsExclusiveFullscreenViewport

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 382 · prototype

```
bool UGameViewportClient::IsExclusiveFullscreenViewport() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328342)

Комментарий исходника

```
@return If we're specifically in fullscreen mode, not windowed fullscreen.
```

<a id="sym-1294198"></a>

## UGameViewportClient::GetMousePosition

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 385 · prototype

```
bool UGameViewportClient::GetMousePosition(FVector2D & MousePosition) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328321)

Комментарий исходника

```
@return mouse position in game viewport coordinates (does not account for splitscreen)
```

<a id="sym-1294199"></a>

## UGameViewportClient::ShouldForceFullscreenViewport

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 392 · prototype

```
bool UGameViewportClient::ShouldForceFullscreenViewport() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328343)

Комментарий исходника

```
Determine whether a fullscreen viewport should be used in cases where there are multiple players.

@return	true to use a fullscreen viewport; false to allow each player to have their own area of the viewport.
```

<a id="sym-1294200"></a>

## UGameViewportClient::SetupInitialLocalPlayer

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 399 · prototype

```
ULocalPlayer * UGameViewportClient::SetupInitialLocalPlayer(FString & OutError)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328368)

Комментарий исходника

```
Initialize the game viewport.
@param OutError - If an error occurs, returns the error description.
@return False if an error occurred, true if the viewport was initialized successfully.
```

<a id="sym-1294201"></a>

## UGameViewportClient::GetCurrentSplitscreenConfiguration

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 402 · function

```
ESplitScreenType::Type UGameViewportClient::GetCurrentSplitscreenConfiguration() const
```

AST · строки 402–405

```
404 Возвращает ActiveSplitscreenType
```

<a id="sym-1294202"></a>

## UGameViewportClient::UpdateActiveSplitscreenType

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 411 · prototype

```
void UGameViewportClient::UpdateActiveSplitscreenType()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328369)

Комментарий исходника

```
Sets the value of ActiveSplitscreenConfiguration based on the desired split-screen layout type, current number of players, and any other
factors that might affect the way the screen should be laid out.
```

<a id="sym-1294203"></a>

## UGameViewportClient::LayoutPlayers

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 414 · prototype

```
void UGameViewportClient::LayoutPlayers()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328370)

Комментарий исходника

```
Called before rendering to allow the game viewport to allocate subregions to players.
```

<a id="sym-1294204"></a>

## UGameViewportClient::SetForceDisableSplitscreen

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 417 · prototype

```
void UGameViewportClient::SetForceDisableSplitscreen(const bool bDisabled)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328371)

Комментарий исходника

```
Allows game code to disable splitscreen (useful when in menus)
```

<a id="sym-1294205"></a>

## UGameViewportClient::IsSplitscreenForceDisabled

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 420 · function

```
bool UGameViewportClient::IsSplitscreenForceDisabled() const
```

AST · строки 420–423

```
422 Возвращает bDisableSplitScreenOverride
```

<a id="sym-1294206"></a>

## UGameViewportClient::GetSubtitleRegion

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 429 · prototype

```
void UGameViewportClient::GetSubtitleRegion(FVector2D & MinPos,FVector2D & MaxPos)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328372)

Комментарий исходника

```
called before rending subtitles to allow the game viewport to determine the size of the subtitle area
@param Min top left bounds of subtitle region (0 to 1)
@param Max bottom right bounds of subtitle region (0 to 1)
```

<a id="sym-1294207"></a>

## UGameViewportClient::ConvertLocalPlayerToGamePlayerIndex

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 436 · prototype

```
int32 UGameViewportClient::ConvertLocalPlayerToGamePlayerIndex(ULocalPlayer * LPlayer)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328373)

Комментарий исходника

```
Convert a LocalPlayer to it's index in the GamePlayer array
@param LPlayer Player to get the index of
@returns -1 if the index could not be found.
```

<a id="sym-1294208"></a>

## UGameViewportClient::HasTopSafeZone

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 439 · prototype

```
bool UGameViewportClient::HasTopSafeZone(int32 LocalPlayerIndex)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328374)

Комментарий исходника

```
Whether the player at LocalPlayerIndex's viewport has a "top of viewport" safezone or not.
```

<a id="sym-1294209"></a>

## UGameViewportClient::HasBottomSafeZone

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 442 · prototype

```
bool UGameViewportClient::HasBottomSafeZone(int32 LocalPlayerIndex)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328375)

Комментарий исходника

```
Whether the player at LocalPlayerIndex's viewport has a "bottom of viewport" safezone or not.
```

<a id="sym-1294210"></a>

## UGameViewportClient::HasLeftSafeZone

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 445 · prototype

```
bool UGameViewportClient::HasLeftSafeZone(int32 LocalPlayerIndex)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328376)

Комментарий исходника

```
Whether the player at LocalPlayerIndex's viewport has a "left of viewport" safezone or not.
```

<a id="sym-1294211"></a>

## UGameViewportClient::HasRightSafeZone

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 448 · prototype

```
bool UGameViewportClient::HasRightSafeZone(int32 LocalPlayerIndex)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328377)

Комментарий исходника

```
Whether the player at LocalPlayerIndex's viewport has a "right of viewport" safezone or not.
```

<a id="sym-1294212"></a>

## UGameViewportClient::GetPixelSizeOfScreen

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 454 · prototype

```
void UGameViewportClient::GetPixelSizeOfScreen(float & Width,float & Height,UCanvas * Canvas,int32 LocalPlayerIndex)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328378)

Комментарий исходника

```
Get the total pixel size of the screen.
This is different from the pixel size of the viewport since we could be in splitscreen
```

<a id="sym-1294213"></a>

## UGameViewportClient::CalculateSafeZoneValues

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 457 · prototype

```
void UGameViewportClient::CalculateSafeZoneValues(FMargin & SafeZone,UCanvas * Canvas,int32 LocalPlayerIndex,bool bUseMaxPercent)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328379)

Комментарий исходника

```
Calculate the amount of safezone needed for a single side for both vertical and horizontal dimensions
```

<a id="sym-1294214"></a>

## UGameViewportClient::CalculateDeadZoneForAllSides

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 463 · prototype

```
bool UGameViewportClient::CalculateDeadZoneForAllSides(ULocalPlayer * LPlayer,UCanvas * Canvas,float & fTopSafeZone,float & fBottomSafeZone,float & fLeftSafeZone,float & fRightSafeZone,bool bUseMaxPercent=false)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328380)

Комментарий исходника

```
pixel size of the deadzone for all sides (right/left/top/bottom) based on which local player it is
@return true if the safe zone exists
```

<a id="sym-1294215"></a>

## UGameViewportClient::DrawTitleSafeArea

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 470 · prototype

```
void UGameViewportClient::DrawTitleSafeArea(UCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328381)

Комментарий исходника

```
Draws the safe area using the current r.DebugSafeZone.Mode=1 when there is not a valid PlayerController HUD.

@param Canvas	Canvas on which to draw
```

<a id="sym-1294216"></a>

## UGameViewportClient::PostRender

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 478 · prototype

```
void UGameViewportClient::PostRender(UCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328362)

Комментарий исходника

```
Called after rendering the player views and HUDs to render menus, the console, etc.
This is the last rendering call in the render loop

@param Canvas	The canvas to use for rendering.
```

<a id="sym-1294217"></a>

## UGameViewportClient::DrawTransition

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 485 · prototype

```
void UGameViewportClient::DrawTransition(UCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328382)

Комментарий исходника

```
Displays the transition screen.

@param Canvas	The canvas to use for rendering.
```

<a id="sym-1294218"></a>

## UGameViewportClient::DrawTransitionMessage

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 493 · prototype

```
void UGameViewportClient::DrawTransitionMessage(UCanvas * Canvas,const FString & Message)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328383)

Комментарий исходника

```
Print a centered transition message with a drop shadow. 

@param Canvas	The canvas to use for rendering.
@param Message	Transition message
```

<a id="sym-1294219"></a>

## UGameViewportClient::NotifyPlayerAdded

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 501 · prototype

```
void UGameViewportClient::NotifyPlayerAdded(int32 PlayerIndex,class ULocalPlayer * AddedPlayer)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328384)

Комментарий исходника

```
Notifies all interactions that a new player has been added to the list of active players.

@param	PlayerIndex		the index [into the GamePlayers array] where the player was inserted
@param	AddedPlayer		the player that was added
```

<a id="sym-1294220"></a>

## UGameViewportClient::NotifyPlayerRemoved

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 509 · prototype

```
void UGameViewportClient::NotifyPlayerRemoved(int32 PlayerIndex,class ULocalPlayer * RemovedPlayer)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328385)

Комментарий исходника

```
Notifies all interactions that a new player has been added to the list of active players.

@param	PlayerIndex		the index [into the GamePlayers array] where the player was located
@param	RemovedPlayer	the player that was removed
```

<a id="sym-1294221"></a>

## UGameViewportClient::PeekTravelFailureMessages

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 518 · prototype

```
void UGameViewportClient::PeekTravelFailureMessages(UWorld * InWorld,enum ETravelFailure::Type FailureType,const FString & ErrorString)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328363)

Комментарий исходника

```
Notification of server travel error messages, generally network connection related (package verification, client server handshaking, etc) 
generally not expected to handle the failure here, but provide notification to the user

@param	FailureType	the type of error
@param	ErrorString	additional string detailing the error
```

<a id="sym-1294222"></a>

## UGameViewportClient::PeekNetworkFailureMessages

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 529 · prototype

```
void UGameViewportClient::PeekNetworkFailureMessages(UWorld * InWorld,UNetDriver * NetDriver,enum ENetworkFailure::Type FailureType,const FString & ErrorString)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328364)

Комментарий исходника

```
Notification of network error messages
generally not expected to handle the failure here, but provide notification to the user

@param	World associated with failure
@param	NetDriver associated with failure
@param	FailureType	the type of error
@param	ErrorString	additional string detailing the error
```

<a id="sym-1294223"></a>

## UGameViewportClient::VerifyPathRenderingComponents

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 532 · prototype

```
void UGameViewportClient::VerifyPathRenderingComponents()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328393)

Комментарий исходника

```
Make sure all navigation objects have appropriate path rendering components set.  Called when EngineShowFlags.Navigation is set.
```

<a id="sym-1294224"></a>

## UGameViewportClient::OnScreenshotCaptured

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 535 · function

```
FOnScreenshotCaptured & UGameViewportClient::OnScreenshotCaptured()
```

Границы Ctags · строки 535–538

```
537 Возвращает ScreenshotCapturedDelegate
```

<a id="sym-1294225"></a>

## UGameViewportClient::OnHDRScreenshotCaptured

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 541 · function

```
FOnHDRScreenshotCaptured & UGameViewportClient::OnHDRScreenshotCaptured()
```

Границы Ctags · строки 541–544

```
543 Возвращает HDRScreenshotCapturedDelegate
```

<a id="sym-1294226"></a>

## UGameViewportClient::OnViewportRendered

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 547 · function

```
FOnViewportRendered & UGameViewportClient::OnViewportRendered()
```

Границы Ctags · строки 547–550

```
549 Возвращает ViewportRenderedDelegate
```

<a id="sym-1294227"></a>

## UGameViewportClient::OnCloseRequested

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 553 · function

```
FOnCloseRequested & UGameViewportClient::OnCloseRequested()
```

Границы Ctags · строки 553–556

```
555 Возвращает CloseRequestedDelegate
```

<a id="sym-1294228"></a>

## UGameViewportClient::OnWindowCloseRequested

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 559 · function

```
FOnWindowCloseRequested & UGameViewportClient::OnWindowCloseRequested()
```

Границы Ctags · строки 559–562

```
561 Возвращает WindowCloseRequestedDelegate
```

<a id="sym-1294229"></a>

## UGameViewportClient::OnViewportCreated

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 565 · function

```
FSimpleMulticastDelegate & UGameViewportClient::OnViewportCreated()
```

Границы Ctags · строки 565–568

```
567 Возвращает CreatedDelegate
```

<a id="sym-1294230"></a>

## UGameViewportClient::OnPlayerAdded

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 571 · function

```
FOnGameViewportClientPlayerAction & UGameViewportClient::OnPlayerAdded()
```

Границы Ctags · строки 571–574

```
573 Возвращает PlayerAddedDelegate
```

<a id="sym-1294231"></a>

## UGameViewportClient::OnPlayerRemoved

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 577 · function

```
FOnGameViewportClientPlayerAction & UGameViewportClient::OnPlayerRemoved()
```

Границы Ctags · строки 577–580

```
579 Возвращает PlayerRemovedDelegate
```

<a id="sym-1294232"></a>

## UGameViewportClient::OnBeginDraw

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 583 · function

```
FSimpleMulticastDelegate & UGameViewportClient::OnBeginDraw()
```

Границы Ctags · строки 583–586

```
585 Возвращает BeginDrawDelegate
```

<a id="sym-1294233"></a>

## UGameViewportClient::OnDrawn

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 589 · function

```
FSimpleMulticastDelegate & UGameViewportClient::OnDrawn()
```

Границы Ctags · строки 589–592

```
591 Возвращает DrawnDelegate
```

<a id="sym-1294234"></a>

## UGameViewportClient::OnEndDraw

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 595 · function

```
FSimpleMulticastDelegate & UGameViewportClient::OnEndDraw()
```

Границы Ctags · строки 595–598

```
597 Возвращает EndDrawDelegate
```

<a id="sym-1294235"></a>

## UGameViewportClient::OnTick

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 601 · function

```
FOnGameViewportTick & UGameViewportClient::OnTick()
```

Границы Ctags · строки 601–604

```
603 Возвращает TickDelegate
```

<a id="sym-1294236"></a>

## UGameViewportClient::OnNavigationOverride

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 607 · function

```
FCustomNavigationHandler & UGameViewportClient::OnNavigationOverride()
```

Границы Ctags · строки 607–610

```
609 Возвращает CustomNavigationEvent
```

<a id="sym-1294237"></a>

## UGameViewportClient::OnOverrideInputKey

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 613 · function

```
FOverrideInputKeyHandler & UGameViewportClient::OnOverrideInputKey()
```

Границы Ctags · строки 613–616

```
615 Возвращает OnOverrideInputKeyEvent
```

<a id="sym-1294238"></a>

## UGameViewportClient::OnOverrideInputAxis

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 619 · function

```
FOverrideInputAxisHandler & UGameViewportClient::OnOverrideInputAxis()
```

Границы Ctags · строки 619–622

```
621 Возвращает OnOverrideInputAxisEvent
```

<a id="sym-1294239"></a>

## UGameViewportClient::OnInputKey

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 625 · function

```
FOnInputKeySignature & UGameViewportClient::OnInputKey()
```

Границы Ctags · строки 625–628

```
627 Возвращает OnInputKeyEvent
```

<a id="sym-1294240"></a>

## UGameViewportClient::OnInputAxis

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 631 · function

```
FOnInputAxisSignature & UGameViewportClient::OnInputAxis()
```

Границы Ctags · строки 631–634

```
633 Возвращает OnInputAxisEvent
```

<a id="sym-1294241"></a>

## UGameViewportClient::GetEngineShowFlags

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 637 · function

```
FEngineShowFlags * UGameViewportClient::GetEngineShowFlags()
```

Применяет унарный оператор & к EngineShowFlags и возвращает результат.

AST · строки 637–640

```
639 Возвращает &EngineShowFlags
```

<a id="sym-1294242"></a>

## UGameViewportClient::SetViewMode

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 643 · prototype

```
void UGameViewportClient::SetViewMode(EViewModeIndex ViewMode,FOutputDevice * Output=nullptr)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328442)

Комментарий исходника

```
Sets the view mode
```

<a id="sym-1294243"></a>

## UGameViewportClient::SetHardwareCursor

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 645 · prototype

```
bool UGameViewportClient::SetHardwareCursor(EMouseCursor::Type CursorShape,FName GameContentPath,FVector2D HotSpot)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328443)

<a id="sym-1294244"></a>

## UGameViewportClient::IsSimulateInEditorViewport

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 650 · prototype

```
bool UGameViewportClient::IsSimulateInEditorViewport() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328444)

Комментарий исходника

```
@return @true if this viewport is currently being used for simulate in editors
```

<a id="sym-1294245"></a>

## UGameViewportClient::GetUseMouseForTouch

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 652 · prototype

```
bool UGameViewportClient::GetUseMouseForTouch() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328445)

<a id="sym-1294246"></a>

## UGameViewportClient::SetCurrentBufferVisualizationMode

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 654 · function

```
void UGameViewportClient::SetCurrentBufferVisualizationMode(FName NewBufferVisualizationMode)
```

Выполняет присваивание CurrentBufferVisualizationMode из NewBufferVisualizationMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 654–654

```
654 Записывает в CurrentBufferVisualizationMode значение NewBufferVisualizationMode
```

<a id="sym-1294247"></a>

## UGameViewportClient::GetCurrentBufferVisualizationMode

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 655 · function

```
FName UGameViewportClient::GetCurrentBufferVisualizationMode() const
```

AST · строки 655–655

```
655 Возвращает CurrentBufferVisualizationMode
```

<a id="sym-1294248"></a>

## UGameViewportClient::SetCurrentNaniteVisualizationMode

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 657 · function

```
void UGameViewportClient::SetCurrentNaniteVisualizationMode(FName NewNaniteVisualizationMode)
```

Выполняет присваивание CurrentNaniteVisualizationMode из NewNaniteVisualizationMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 657–657

```
657 Записывает в CurrentNaniteVisualizationMode значение NewNaniteVisualizationMode
```

<a id="sym-1294249"></a>

## UGameViewportClient::GetCurrentNaniteVisualizationMode

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 658 · function

```
FName UGameViewportClient::GetCurrentNaniteVisualizationMode() const
```

AST · строки 658–658

```
658 Возвращает CurrentNaniteVisualizationMode
```

<a id="sym-1294250"></a>

## UGameViewportClient::SetCurrentLumenVisualizationMode

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 660 · function

```
void UGameViewportClient::SetCurrentLumenVisualizationMode(FName NewLumenVisualizationMode)
```

Выполняет присваивание CurrentLumenVisualizationMode из NewLumenVisualizationMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 660–660

```
660 Записывает в CurrentLumenVisualizationMode значение NewLumenVisualizationMode
```

<a id="sym-1294251"></a>

## UGameViewportClient::GetCurrentLumenVisualizationMode

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 661 · function

```
FName UGameViewportClient::GetCurrentLumenVisualizationMode() const
```

AST · строки 661–661

```
661 Возвращает CurrentLumenVisualizationMode
```

<a id="sym-1294252"></a>

## UGameViewportClient::SetCurrentMegaLightsVisualizationMode

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 663 · function

```
void UGameViewportClient::SetCurrentMegaLightsVisualizationMode(FName NewMegaLightsVisualizationMode)
```

Выполняет присваивание CurrentMegaLightsVisualizationMode из NewMegaLightsVisualizationMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 663–663

```
663 Записывает в CurrentMegaLightsVisualizationMode значение NewMegaLightsVisualizationMode
```

<a id="sym-1294253"></a>

## UGameViewportClient::GetCurrentMegaLightsVisualizationMode

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 664 · function

```
FName UGameViewportClient::GetCurrentMegaLightsVisualizationMode() const
```

AST · строки 664–664

```
664 Возвращает CurrentMegaLightsVisualizationMode
```

<a id="sym-1294254"></a>

## UGameViewportClient::SetCurrentSubstrateVisualizationMode

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 666 · function

```
void UGameViewportClient::SetCurrentSubstrateVisualizationMode(FName NewSubstrateVisualizationMode)
```

Выполняет присваивание CurrentSubstrateVisualizationMode из NewSubstrateVisualizationMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 666–666

```
666 Записывает в CurrentSubstrateVisualizationMode значение NewSubstrateVisualizationMode
```

<a id="sym-1294255"></a>

## UGameViewportClient::GetCurrentSubstrateVisualizationMode

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 667 · function

```
FName UGameViewportClient::GetCurrentSubstrateVisualizationMode() const
```

AST · строки 667–667

```
667 Возвращает CurrentSubstrateVisualizationMode
```

<a id="sym-1294256"></a>

## UGameViewportClient::SetCurrentGroomVisualizationMode

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 669 · function

```
void UGameViewportClient::SetCurrentGroomVisualizationMode(FName NewGroomVisualizationMode)
```

Выполняет присваивание CurrentGroomVisualizationMode из NewGroomVisualizationMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 669–669

```
669 Записывает в CurrentGroomVisualizationMode значение NewGroomVisualizationMode
```

<a id="sym-1294257"></a>

## UGameViewportClient::GetCurrentGroomVisualizationMode

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 670 · function

```
FName UGameViewportClient::GetCurrentGroomVisualizationMode() const
```

AST · строки 670–670

```
670 Возвращает CurrentGroomVisualizationMode
```

<a id="sym-1294258"></a>

## UGameViewportClient::SetCurrentVirtualShadowMapVisualizationMode

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 672 · function

```
void UGameViewportClient::SetCurrentVirtualShadowMapVisualizationMode(FName NewVirtualShadowMapVisualizationMode)
```

Выполняет присваивание CurrentVirtualShadowMapVisualizationMode из NewVirtualShadowMapVisualizationMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 672–672

```
672 Записывает в CurrentVirtualShadowMapVisualizationMode значение NewVirtualShadowMapVisualizationMode
```

<a id="sym-1294259"></a>

## UGameViewportClient::GetCurrentVirtualShadowMapVisualizationMode

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 673 · function

```
FName UGameViewportClient::GetCurrentVirtualShadowMapVisualizationMode() const
```

AST · строки 673–673

```
673 Возвращает CurrentVirtualShadowMapVisualizationMode
```

<a id="sym-1294260"></a>

## UGameViewportClient::AddAssociation

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 675 · prototype

```
void UGameViewportClient::AddAssociation(FViewport & InViewport)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328335)

<a id="sym-1294261"></a>

## UGameViewportClient::RemoveAssociation

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 677 · prototype

```
void UGameViewportClient::RemoveAssociation(FViewport & InViewport)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328336)

<a id="sym-1294262"></a>

## UGameViewportClient::HasAudioFocus

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 680 · function

```
bool UGameViewportClient::HasAudioFocus() const
```

AST · строки 680–680

```
680 Возвращает bHasAudioFocus
```

<a id="sym-1294263"></a>

## UGameViewportClient::UpdateCsvCameraStats

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 683 · prototype

```
void UGameViewportClient::UpdateCsvCameraStats(const TMap<ULocalPlayer *,FSceneView * > & PlayerViewMap)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328284)

Комментарий исходника

```
Updates CSVProfiler camera stats
```

<a id="sym-1294264"></a>

## UGameViewportClient::UpdateViewportClientWindowDPIScale

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 687 · prototype

```
float UGameViewportClient::UpdateViewportClientWindowDPIScale() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328317)

Комментарий исходника

```
FCommonViewportClient interface
```

<a id="sym-1294265"></a>

## UGameViewportClient::SetSuppressTransitionMessage

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 708 · function

```
void UGameViewportClient::SetSuppressTransitionMessage(bool bSuppress)
```

Выполняет присваивание bSuppressTransitionMessage из bSuppress. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 708–711

```
710 Записывает в bSuppressTransitionMessage значение bSuppress
```

<a id="sym-1294266"></a>

## UGameViewportClient::GetStatUnitData

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 716 · function

```
FStatUnitData * UGameViewportClient::GetStatUnitData() const
```

AST · строки 716–719

```
718 Возвращает StatUnitData
```

<a id="sym-1294267"></a>

## UGameViewportClient::GetStatThermalsData

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 724 · function

```
FStatThermalsData * UGameViewportClient::GetStatThermalsData() const
```

AST · строки 724–727

```
726 Возвращает StatThermalsData
```

<a id="sym-1294268"></a>

## UGameViewportClient::GetStatHitchesData

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 732 · function

```
FStatHitchesData * UGameViewportClient::GetStatHitchesData() const
```

AST · строки 732–735

```
734 Возвращает StatHitchesData
```

<a id="sym-1294269"></a>

## UGameViewportClient::GetEnabledStats

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 740 · function

```
const TArray<FString> * UGameViewportClient::GetEnabledStats() const
```

Применяет унарный оператор & к EnabledStats и возвращает результат.

AST · строки 740–743

```
742 Возвращает &EnabledStats
```

<a id="sym-1294270"></a>

## UGameViewportClient::SetEnabledStats

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 750 · prototype

```
void UGameViewportClient::SetEnabledStats(const TArray<FString> & InEnabledStats)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328299)

Комментарий исходника

```
Sets all the stats that should be enabled for the viewport

@param InEnabledStats	Stats to enable
```

<a id="sym-1294271"></a>

## UGameViewportClient::IsStatEnabled

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 757 · function

```
bool UGameViewportClient::IsStatEnabled(const FString & InName) const
```

Возвращает результат EnabledStats.Contains с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 757–760

```
759 Возвращает EnabledStats.Contains(InName)
```

<a id="sym-1294272"></a>

## UGameViewportClient::SetIgnoreInput

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 765 · function

```
void UGameViewportClient::SetIgnoreInput(bool Ignore)
```

Выполняет присваивание bIgnoreInput из Ignore. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 765–768

```
767 Записывает в bIgnoreInput значение Ignore
```

<a id="sym-1294273"></a>

## UGameViewportClient::IgnoreInput

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 773 · function

```
bool UGameViewportClient::IgnoreInput()
```

AST · строки 773–776

```
775 Возвращает bIgnoreInput
```

<a id="sym-1294274"></a>

## UGameViewportClient::SetMouseCaptureMode

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 781 · prototype

```
void UGameViewportClient::SetMouseCaptureMode(EMouseCaptureMode Mode)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328394)

Комментарий исходника

```
Set the mouse capture behavior for the viewport.
```

<a id="sym-1294275"></a>

## UGameViewportClient::GetMouseCaptureMode

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 786 · prototype

```
EMouseCaptureMode UGameViewportClient::GetMouseCaptureMode() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328395)

Комментарий исходника

```
Gets the mouse capture behavior when the viewport is clicked
```

<a id="sym-1294276"></a>

## UGameViewportClient::CaptureMouseOnLaunch

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 794 · prototype

```
bool UGameViewportClient::CaptureMouseOnLaunch()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328396)

Комментарий исходника

```
Gets whether or not the viewport captures the Mouse on launch of the application
Technically this controls capture on the first window activate, so in situations 
where the application is launched but isn't activated the effect is delayed until
activation.
```

<a id="sym-1294277"></a>

## UGameViewportClient::LockDuringCapture

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 799 · function

```
bool UGameViewportClient::LockDuringCapture()
```

Результат определяет оператор != для левого операнда MouseLockMode и правого операнда EMouseLockMode::DoNotLock.

AST · строки 799–802

```
801 Возвращает MouseLockMode != EMouseLockMode::DoNotLock
```

<a id="sym-1294278"></a>

## UGameViewportClient::ShouldAlwaysLockMouse

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 807 · function

```
bool UGameViewportClient::ShouldAlwaysLockMouse()
```

AST · строки 807–811

```
809 Возвращает MouseLockMode == EMouseLockMode::LockAlways || (MouseLockMode == EMouseLockMode::LockInFullscreen && IsExclusiveFullscreenViewport())
```

<a id="sym-1294279"></a>

## UGameViewportClient::SetMouseLockMode

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 816 · prototype

```
void UGameViewportClient::SetMouseLockMode(EMouseLockMode InMouseLockMode)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328397)

Комментарий исходника

```
Sets the current mouse cursor lock mode when the viewport is clicked
```

<a id="sym-1294280"></a>

## UGameViewportClient::GetMouseLockMode

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 821 · prototype

```
EMouseLockMode UGameViewportClient::GetMouseLockMode() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328398)

Комментарий исходника

```
Returns the current mouse cursor lock mode when the viewport is clicked.
```

<a id="sym-1294281"></a>

## UGameViewportClient::SetHideCursorDuringCapture

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 826 · prototype

```
void UGameViewportClient::SetHideCursorDuringCapture(bool InHideCursorDuringCapture)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328399)

Комментарий исходника

```
Sets whether or not the cursor is hidden when the viewport captures the mouse
```

<a id="sym-1294282"></a>

## UGameViewportClient::HideCursorDuringCapture

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 831 · function

```
bool UGameViewportClient::HideCursorDuringCapture() const
```

AST · строки 831–834

```
833 Возвращает bHideCursorDuringCapture
```

<a id="sym-1294283"></a>

## UGameViewportClient::OnQueryPopupMethod

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 839 · prototype

```
FPopupMethodReply UGameViewportClient::OnQueryPopupMethod() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328408)

Комментарий исходника

```
Should we make new windows for popups or create an overlay in the current window.
```

<a id="sym-1294284"></a>

## UGameViewportClient::HandleNavigation

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 844 · prototype

```
bool UGameViewportClient::HandleNavigation(const uint32 InUserIndex,TSharedPtr<SWidget> InDestination)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328409)

Комментарий исходника

```
Optionally do custom handling of a navigation.
```

<a id="sym-1294285"></a>

## UGameViewportClient::SetUseSoftwareCursorWidgets

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 850 · function

```
void UGameViewportClient::SetUseSoftwareCursorWidgets(bool bInUseSoftwareCursorWidgets)
```

Выполняет присваивание bUseSoftwareCursorWidgets из bInUseSoftwareCursorWidgets. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 850–853

```
852 Записывает в bUseSoftwareCursorWidgets значение bInUseSoftwareCursorWidgets
```

<a id="sym-1294286"></a>

## UGameViewportClient::GetIsUsingSoftwareCursorWidgets

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 858 · function

```
bool UGameViewportClient::GetIsUsingSoftwareCursorWidgets()
```

AST · строки 858–858

```
858 Возвращает bUseSoftwareCursorWidgets
```

<a id="sym-1294287"></a>

## UGameViewportClient::OnGameViewportInputKey

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 862 · function

```
FOnGameViewportInputKey & UGameViewportClient::OnGameViewportInputKey()
```

Границы Ctags · строки 862–865

```
864 Возвращает GameViewportInputKeyDelegate
```

<a id="sym-1294288"></a>

## UGameViewportClient::OnWindowDisplayChanged

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 869 · function

```
FOnWindowDisplayChanged & UGameViewportClient::OnWindowDisplayChanged()
```

Границы Ctags · строки 869–872

```
871 Возвращает WindowDisplayChangedDelegate
```

<a id="sym-1294289"></a>

## UGameViewportClient::OnToggleFullscreen

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 875 · function

```
FOnToggleFullscreen & UGameViewportClient::OnToggleFullscreen()
```

Границы Ctags · строки 875–878

```
877 Возвращает ToggleFullscreenDelegate
```

<a id="sym-1294290"></a>

## UGameViewportClient::SetDisplayConfiguration

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 885 · prototype

```
bool UGameViewportClient::SetDisplayConfiguration(const FIntPoint * Dimensions,EWindowMode::Type WindowMode)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328417)

Комментарий исходника

```
Applies requested changes to display configuration 
@param Dimensions Pointer to new dimensions of the display. nullptr for no change.
@param WindowMode What window mode do we want to st the display to.
```

<a id="sym-1294291"></a>

## UGameViewportClient::SetVirtualCursorWidget

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 888 · prototype

```
void UGameViewportClient::SetVirtualCursorWidget(EMouseCursor::Type Cursor,class UUserWidget * Widget)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328324)

<a id="sym-1294292"></a>

## UGameViewportClient::AddSoftwareCursorFromSlateWidget

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 892 · prototype

```
void UGameViewportClient::AddSoftwareCursorFromSlateWidget(EMouseCursor::Type InCursorType,TSharedPtr<SWidget> CursorWidgetPtr)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328325)

Комментарий исходника

```
Add a Widget to use for specified cursor type
```

<a id="sym-1294293"></a>

## UGameViewportClient::AddSoftwareCursor

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 895 · prototype

```
void UGameViewportClient::AddSoftwareCursor(EMouseCursor::Type Cursor,const FSoftClassPath & CursorClass)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328326)

<a id="sym-1294294"></a>

## UGameViewportClient::SetSoftwareCursorWidget

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 898 · prototype

```
void UGameViewportClient::SetSoftwareCursorWidget(EMouseCursor::Type InCursorType,class UUserWidget * Widget)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328329)

Комментарий исходника

```
Add a Widget to use for specified cursor type
```

<a id="sym-1294295"></a>

## UGameViewportClient::SetSoftwareCursorWidget

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 901 · prototype

```
void UGameViewportClient::SetSoftwareCursorWidget(EMouseCursor::Type InCursorType,TSharedPtr<SWidget> CursorWidgetPtr)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328328)

Комментарий исходника

```
Add a Widget to use for specified cursor type
```

<a id="sym-1294296"></a>

## UGameViewportClient::GetSoftwareCursorWidget

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 904 · prototype

```
TSharedPtr<SWidget> UGameViewportClient::GetSoftwareCursorWidget(EMouseCursor::Type Cursor) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328330)

Комментарий исходника

```
Get the slate widget of the current software cursor
```

<a id="sym-1294297"></a>

## UGameViewportClient::HasSoftwareCursor

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 907 · prototype

```
bool UGameViewportClient::HasSoftwareCursor(EMouseCursor::Type Cursor) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328331)

Комментарий исходника

```
Does the viewport client have a software cursor set up for the given enum?
```

<a id="sym-1294298"></a>

## UGameViewportClient::EnableCsvPlayerStats

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 909 · prototype

```
void UGameViewportClient::EnableCsvPlayerStats(int32 LocalPlayerCount)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328283)

<a id="sym-1294299"></a>

## UGameViewportClient::GetViewStatusForScreenPercentage

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 911 · prototype

```
EViewStatusForScreenPercentage UGameViewportClient::GetViewStatusForScreenPercentage() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328345)

<a id="sym-1294300"></a>

## UGameViewportClient::ResetHardwareCursorStates

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 915 · prototype

```
void UGameViewportClient::ResetHardwareCursorStates()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328320)

Комментарий исходника

```
Resets the platform type shape to nullptr, to restore it to the OS default.
```

<a id="sym-1294301"></a>

## UGameViewportClient::SetSoftwareCursorFromClassPath

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 918 · prototype

```
void UGameViewportClient::SetSoftwareCursorFromClassPath(EMouseCursor::Type Cursor,const FSoftClassPath & CursorClass)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328327)

Комментарий исходника

```
Set the Software Cursor from the class path. This should stay private to make sure error reporting on loading is done by the caller.
```

<a id="sym-1294302"></a>

## UGameViewportClient::SetStatEnabled

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 923 · function

```
int32 UGameViewportClient::SetStatEnabled(const TCHAR * InName,const bool bEnable,const bool bAll=false)
```

AST · строки 923–942

```
925 Если (bEnable)
927   Вызывает check(!bAll)
928   Вызывает EnabledStats.AddUnique(InName)
930 Иначе
932   Если (bAll)
934     Вызывает EnabledStats.Empty()
936   Иначе
938     Вызывает EnabledStats.Remove(InName)
941 Возвращает EnabledStats.Num()
```

<a id="sym-1294303"></a>

## UGameViewportClient::ToggleShowVolumes

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 945 · prototype

```
void UGameViewportClient::ToggleShowVolumes()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328410)

Комментарий исходника

```
Process the 'show volumes' console command
```

<a id="sym-1294304"></a>

## UGameViewportClient::ToggleShowCollision

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 948 · prototype

```
void UGameViewportClient::ToggleShowCollision()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328411)

Комментарий исходника

```
Process the 'show collision' console command
```

<a id="sym-1294305"></a>

## UGameViewportClient::HandleViewportStatCheckEnabled

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 951 · prototype

```
void UGameViewportClient::HandleViewportStatCheckEnabled(const TCHAR * InName,bool & bOutCurrentEnabled,bool & bOutOthersEnabled)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328436)

Комментарий исходника

```
Delegate handler to see if a stat is enabled on this viewport
```

<a id="sym-1294306"></a>

## UGameViewportClient::HandleViewportStatEnabled

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 954 · prototype

```
void UGameViewportClient::HandleViewportStatEnabled(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328437)

Комментарий исходника

```
Delegate handler for when stats are enabled in a viewport
```

<a id="sym-1294307"></a>

## UGameViewportClient::HandleViewportStatDisabled

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 957 · prototype

```
void UGameViewportClient::HandleViewportStatDisabled(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328438)

Комментарий исходника

```
Delegate handler for when stats are disabled in a viewport
```

<a id="sym-1294308"></a>

## UGameViewportClient::HandleViewportStatDisableAll

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 960 · prototype

```
void UGameViewportClient::HandleViewportStatDisableAll(const bool bInAnyViewport)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328439)

Комментарий исходника

```
Delegate handler for when all stats are disabled in a viewport
```

<a id="sym-1294309"></a>

## UGameViewportClient::HandleRegularWindowMovedOrResized

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 963 · prototype

```
void UGameViewportClient::HandleRegularWindowMovedOrResized(TSharedRef<SWindow> InWindow)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328440)

Комментарий исходника

```
Delegate handler for when a window is moved or resized
```

<a id="sym-1294310"></a>

## UGameViewportClient::HandleWindowDPIScaleChanged

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 966 · prototype

```
void UGameViewportClient::HandleWindowDPIScaleChanged(TSharedRef<SWindow> InWindow)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328441)

Комментарий исходника

```
Delegate handler for when a window DPI changes and we might need to adjust the scenes resolution
```

<a id="sym-1294311"></a>

## UGameViewportClient::FPngFileData::FPngFileData

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 974 · function

```
UGameViewportClient::FPngFileData::FPngFileData()
```

AST · строки 974–977

```
975 Инициализирует — : ScaleFactor(1.0)
976 Пустое тело функции.
```

<a id="sym-1294312"></a>

## UGameViewportClient::LoadCursorFromPngs

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 981 · prototype

```
void * UGameViewportClient::LoadCursorFromPngs(ICursor & PlatformCursor,const FString & InPathToCursorWithoutExtension,FVector2D InHotSpot)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328446)

Комментарий исходника

```
Tries to create a hardware cursor from supplied PNGs images
```

<a id="sym-1294313"></a>

## UGameViewportClient::LoadAvailableCursorPngs

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 984 · prototype

```
bool UGameViewportClient::LoadAvailableCursorPngs(TArray<TSharedPtr<FPngFileData>> & Results,const FString & InPathToCursorWithoutExtension)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328448)

Комментарий исходника

```
Finds available PNG cursor images
```

<a id="sym-1294314"></a>

## UGameViewportClient::AddDebugDisplayProperty

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 995 · prototype

```
void UGameViewportClient::AddDebugDisplayProperty(class UObject * Obj,TSubclassOf<class UObject> WithinClass,const FName & PropertyName,bool bSpecialProperty=false)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328447)

Комментарий исходника

```
Adds a DebugDisplayProperty to the DebugProperties array if it does not already exist. 
@see FDebugDisplayProperty for more info on debug properties

@param Obj				Object that the debug property is on
@param WithinClass		further limit the display to objects that have an Outer of WithinClass
@param PropertyName		name of the property to display
@param bSpecialProperty	whether PropertyName is a "special" value not directly mapping to a real property (e.g. state name)
```

<a id="sym-1294315"></a>

## UGameViewportClient::RequestBugScreenShot

Source/Runtime/Engine/Classes/Engine/GameViewportClient.h, строка 1051 · prototype

```
bool UGameViewportClient::RequestBugScreenShot(const TCHAR * Cmd,bool bDisplayHUDInfo)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328435)

Комментарий исходника

```
Function that handles bug screen-shot requests w/ or w/o extra HUD info (project-specific)
```

<a id="sym-1294316"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Engine/GameViewportDelegates.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnScreenshotCaptured,int32,int32,const TArray<FColor> &)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnScreenshotCaptured,int32,int32,const TArray<FColor> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1294317"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Engine/GameViewportDelegates.h, строка 30 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnHDRScreenshotCaptured,int32,int32,const TArray<FLinearColor> &)
```

Явное объявление · строки 30–30

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHDRScreenshotCaptured,int32,int32,const TArray<FLinearColor> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1294318"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/GameViewportDelegates.h, строка 38 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnViewportRendered,FViewport *)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnViewportRendered,FViewport *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1294319"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/Engine/Classes/Engine/GameViewportDelegates.h, строка 52 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FOnWindowCloseRequested)
```

Явное объявление · строки 52–52

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnWindowCloseRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1294320"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/GameViewportDelegates.h, строка 60 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnCloseRequested,FViewport *)
```

Явное объявление · строки 60–60

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCloseRequested,FViewport *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1294321"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/GameViewportDelegates.h, строка 68 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnGameViewportClientPlayerAction,int32)
```

Явное объявление · строки 68–68

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGameViewportClientPlayerAction,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1294322"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/GameViewportDelegates.h, строка 76 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnGameViewportTick,float)
```

Явное объявление · строки 76–76

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGameViewportTick,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1294323"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/Engine/Classes/Engine/GameViewportDelegates.h, строка 78 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(bool,FOnGameViewportInputKey,FKey,FModifierKeysState,EInputEvent)
```

Явное объявление · строки 78–78

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnGameViewportInputKey,FKey,FModifierKeysState,EInputEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1294324"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Engine/GameViewportDelegates.h, строка 85 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnWindowDisplayChanged)
```

Явное объявление · строки 85–85

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWindowDisplayChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1294325"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/GameViewportDelegates.h, строка 92 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnToggleFullscreen,bool)
```

Явное объявление · строки 92–92

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnToggleFullscreen,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1294326"></a>

## FGeneratedBlueprintDelegateBinding::FGeneratedBlueprintDelegateBinding

Source/Runtime/Engine/Classes/Engine/GeneratedBlueprintDelegateBinding.h, строка 31 · function

```
FGeneratedBlueprintDelegateBinding::FGeneratedBlueprintDelegateBinding()
```

AST · строки 31–34

```
32 Инициализирует — : DelegatePropertyName(NAME_None) , FunctionNameToBind(NAME_None)
34 Пустое тело функции.
```

<a id="sym-1294327"></a>

## UGeneratedBlueprintBinding::BindDynamicDelegates

Source/Runtime/Engine/Classes/Engine/GeneratedBlueprintDelegateBinding.h, строка 53 · prototype

```
void UGeneratedBlueprintBinding::BindDynamicDelegates(UObject * InInstance) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328636)

Комментарий исходника

```
~ Begin DynamicBlueprintBinding Interface
```

<a id="sym-1294328"></a>

## UGeneratedBlueprintBinding::UnbindDynamicDelegates

Source/Runtime/Engine/Classes/Engine/GeneratedBlueprintDelegateBinding.h, строка 54 · prototype

```
void UGeneratedBlueprintBinding::UnbindDynamicDelegates(UObject * InInstance) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328637)

<a id="sym-1294329"></a>

## UGeneratedBlueprintBinding::UnbindDynamicDelegatesForProperty

Source/Runtime/Engine/Classes/Engine/GeneratedBlueprintDelegateBinding.h, строка 55 · prototype

```
void UGeneratedBlueprintBinding::UnbindDynamicDelegatesForProperty(UObject * InInstance,const FObjectProperty * InObjectProperty) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328638)

<a id="sym-1294330"></a>

## UHLODProxy::SetMap

Source/Runtime/Engine/Classes/Engine/HLODProxy.h, строка 26 · prototype

```
void UHLODProxy::SetMap(const UWorld * InMap)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328780)

Комментарий исходника

```
Setup the map - only called at initial construction
```

<a id="sym-1294331"></a>

## UHLODProxy::GetMap

Source/Runtime/Engine/Classes/Engine/HLODProxy.h, строка 29 · prototype

```
TSoftObjectPtr<UWorld> UHLODProxy::GetMap() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328781)

Комментарий исходника

```
Get the owner map for this HLOD proxy
```

<a id="sym-1294332"></a>

## UHLODProxy::AddLODActor

Source/Runtime/Engine/Classes/Engine/HLODProxy.h, строка 32 · prototype

```
UHLODProxyDesc * UHLODProxy::AddLODActor(ALODActor * InLODActor)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328782)

Комментарий исходника

```
Register an HLODProxyDesc, building it from an existing LODActor
```

<a id="sym-1294333"></a>

## UHLODProxy::AddMesh

Source/Runtime/Engine/Classes/Engine/HLODProxy.h, строка 35 · prototype

```
void UHLODProxy::AddMesh(ALODActor * InLODActor,UStaticMesh * InStaticMesh,const FName & InKey)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328783)

Комментарий исходника

```
Adds a static mesh and the key used to generate it
```

<a id="sym-1294334"></a>

## UHLODProxy::Clean

Source/Runtime/Engine/Classes/Engine/HLODProxy.h, строка 38 · prototype

```
void UHLODProxy::Clean()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328784)

Комментарий исходника

```
Clean out invalid proxy mesh entries
```

<a id="sym-1294335"></a>

## UHLODProxy::SpawnLODActors

Source/Runtime/Engine/Classes/Engine/HLODProxy.h, строка 41 · prototype

```
void UHLODProxy::SpawnLODActors(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328804)

Комментарий исходника

```
Spawn LODActors from the HLODProxyDescs found in this proxy.
```

<a id="sym-1294336"></a>

## UHLODProxy::UpdateHLODDescs

Source/Runtime/Engine/Classes/Engine/HLODProxy.h, строка 44 · prototype

```
void UHLODProxy::UpdateHLODDescs(const ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328790)

Комментарий исходника

```
Update the HLODDesc stored in this proxy using existing LODActors from the level
```

<a id="sym-1294337"></a>

## UHLODProxy::FindFirstActor

Source/Runtime/Engine/Classes/Engine/HLODProxy.h, строка 47 · prototype

```
const AActor * UHLODProxy::FindFirstActor(const ALODActor * LODActor)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328791)

Комментарий исходника

```
Helper for recursive traversing LODActors to retrieve a semi deterministic first AActor for resulting asset naming
```

<a id="sym-1294338"></a>

## UHLODProxy::ExtractComponents

Source/Runtime/Engine/Classes/Engine/HLODProxy.h, строка 50 · prototype

```
void UHLODProxy::ExtractComponents(const ALODActor * LODActor,TArray<UPrimitiveComponent * > & InOutComponents)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328794)

Комментарий исходника

```
Extract components that we would use for LOD generation. Used to generate keys for LOD actors.
```

<a id="sym-1294339"></a>

## UHLODProxy::GenerateKeyForActor

Source/Runtime/Engine/Classes/Engine/HLODProxy.h, строка 53 · prototype

```
FName UHLODProxy::GenerateKeyForActor(const ALODActor * LODActor,bool bMustUndoLevelTransform=true)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328803)

Комментарий исходника

```
Build a unique key for the LOD actor, used to determine if the actor needs rebuilding
```

<a id="sym-1294340"></a>

## UHLODProxy::GetCRC

Source/Runtime/Engine/Classes/Engine/HLODProxy.h, строка 55 · prototype

```
uint32 UHLODProxy::GetCRC(const FTransform & InTransform,uint32 InCRC=0)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328801)

<a id="sym-1294341"></a>

## UHLODProxy::GetCRC

Source/Runtime/Engine/Classes/Engine/HLODProxy.h, строка 56 · prototype

```
uint32 UHLODProxy::GetCRC(UMaterialInterface * InMaterialInterface,uint32 InCRC=0)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328796)

<a id="sym-1294342"></a>

## UHLODProxy::GetCRC

Source/Runtime/Engine/Classes/Engine/HLODProxy.h, строка 57 · prototype

```
uint32 UHLODProxy::GetCRC(UTexture * InTexture,uint32 InCRC=0)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328797)

<a id="sym-1294343"></a>

## UHLODProxy::GetCRC

Source/Runtime/Engine/Classes/Engine/HLODProxy.h, строка 58 · prototype

```
uint32 UHLODProxy::GetCRC(UStaticMesh * InStaticMesh,uint32 InCRC=0,bool bInConsiderPhysicData=false)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328798)

<a id="sym-1294344"></a>

## UHLODProxy::GetCRC

Source/Runtime/Engine/Classes/Engine/HLODProxy.h, строка 59 · prototype

```
uint32 UHLODProxy::GetCRC(UStaticMeshComponent * InComponent,uint32 InCRC=0,const FTransform & TransformComponents=FTransform::Identity)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328802)

<a id="sym-1294345"></a>

## UHLODProxy::PostLoad

Source/Runtime/Engine/Classes/Engine/HLODProxy.h, строка 61 · prototype

```
void UHLODProxy::PostLoad()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328805)

<a id="sym-1294346"></a>

## UHLODProxy::PreSave

Source/Runtime/Engine/Classes/Engine/HLODProxy.h, строка 62 · prototype

```
void UHLODProxy::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328789)

<a id="sym-1294347"></a>

## UHLODProxy::IsEmpty

Source/Runtime/Engine/Classes/Engine/HLODProxy.h, строка 65 · prototype

```
bool UHLODProxy::IsEmpty() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328786)

Комментарий исходника

```
Returns true if proxy doesn't contain any mesh entry.
```

<a id="sym-1294348"></a>

## UHLODProxy::DeletePackage

Source/Runtime/Engine/Classes/Engine/HLODProxy.h, строка 68 · prototype

```
void UHLODProxy::DeletePackage()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328787)

Комментарий исходника

```
Destroy all assets & delete this HLOD proxy package.
```

<a id="sym-1294349"></a>

## UHLODProxy::SetHLODBakingTransform

Source/Runtime/Engine/Classes/Engine/HLODProxy.h, строка 71 · prototype

```
bool UHLODProxy::SetHLODBakingTransform(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328809)

Комментарий исходника

```
Specify the transform to apply to the source meshes when building HLODs.
```

<a id="sym-1294350"></a>

## UHLODProxy::ExtractStaticMeshComponentsFromLODActor

Source/Runtime/Engine/Classes/Engine/HLODProxy.h, строка 80 · prototype

```
void UHLODProxy::ExtractStaticMeshComponentsFromLODActor(const ALODActor * LODActor,TArray<UStaticMeshComponent * > & InOutComponents)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328793)

Комментарий исходника

```
Recursively retrieves StaticMeshComponents from a LODActor and its child LODActors

@param Actor - LODActor instance
@param InOutComponents - Will hold the StaticMeshComponents
```

<a id="sym-1294351"></a>

## UHLODProxy::ContainsDataForActor

Source/Runtime/Engine/Classes/Engine/HLODProxy.h, строка 84 · prototype

```
bool UHLODProxy::ContainsDataForActor(const ALODActor * InLODActor) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328810)

Комментарий исходника

```
Check if we contain data for the specified actor
```

<a id="sym-1294352"></a>

## UHLODProxy::RemoveAssets

Source/Runtime/Engine/Classes/Engine/HLODProxy.h, строка 90 · prototype

```
void UHLODProxy::RemoveAssets(const FHLODProxyMesh & ProxyMesh)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328807)

Комментарий исходника

```
Remove all assets associated with the given proxy mesh
```

<a id="sym-1294353"></a>

## UHLODProxy::DestroyObject

Source/Runtime/Engine/Classes/Engine/HLODProxy.h, строка 93 · prototype

```
void UHLODProxy::DestroyObject(UObject * Obj)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328806)

Комментарий исходника

```
Clear object flags to ensure it can be properly GC'd and removed from its package.
```

<a id="sym-1294354"></a>

## FHitResult::FHitResult

Source/Runtime/Engine/Classes/Engine/HitResult.h, строка 148 · function

```
FHitResult::FHitResult()
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает Init()
```

<a id="sym-1294355"></a>

## FHitResult::FHitResult

Source/Runtime/Engine/Classes/Engine/HitResult.h, строка 153 · function

```
FHitResult::FHitResult(float InTime)
```

AST · строки 153–157

```
155 Вызывает Init()
156 Записывает в Time значение InTime
```

<a id="sym-1294356"></a>

## FHitResult::FHitResult

Source/Runtime/Engine/Classes/Engine/HitResult.h, строка 159 · function

```
FHitResult::FHitResult(EForceInit InInit)
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает Init()
```

<a id="sym-1294357"></a>

## FHitResult::FHitResult

Source/Runtime/Engine/Classes/Engine/HitResult.h, строка 164 · function

```
FHitResult::FHitResult(ENoInit NoInit)
```

AST · строки 164–166

```
165 Пустое тело функции.
```

<a id="sym-1294358"></a>

## FHitResult::FHitResult

Source/Runtime/Engine/Classes/Engine/HitResult.h, строка 168 · function

```
FHitResult::FHitResult(FVector Start,FVector End)
```

Передаёт управление Init с аргументами Start, End. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает Init(Start, End)
```

<a id="sym-1294359"></a>

## FHitResult::Init

Source/Runtime/Engine/Classes/Engine/HitResult.h, строка 174 · function

```
void FHitResult::Init()
```

AST · строки 174–180

```
176 Вызывает FMemory::Memzero(this, sizeof(FHitResult))
177 Записывает в HitObjectHandle значение FActorInstanceHandle()
178 Записывает в Time значение 1.f
179 Записывает в MyItem значение INDEX_NONE
```

<a id="sym-1294360"></a>

## FHitResult::Init

Source/Runtime/Engine/Classes/Engine/HitResult.h, строка 183 · function

```
void FHitResult::Init(FVector Start,FVector End)
```

AST · строки 183–191

```
185 Вызывает FMemory::Memzero(this, sizeof(FHitResult))
186 Записывает в HitObjectHandle значение FActorInstanceHandle()
187 Записывает в Time значение 1.f
188 Записывает в TraceStart значение Start
189 Записывает в TraceEnd значение End
190 Записывает в MyItem значение INDEX_NONE
```

<a id="sym-1294361"></a>

## FHitResult::FHitResult

Source/Runtime/Engine/Classes/Engine/HitResult.h, строка 194 · prototype

```
FHitResult::FHitResult(AActor * InActor,UPrimitiveComponent * InComponent,FVector const & HitLoc,FVector const & HitNorm)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326609)

Комментарий исходника

```
Ctor for easily creating "fake" hits from limited data.
```

<a id="sym-1294362"></a>

## FHitResult::Reset

Source/Runtime/Engine/Classes/Engine/HitResult.h, строка 197 · function

```
void FHitResult::Reset(float InTime=1.f,bool bPreserveTraceData=true)
```

AST · строки 197–208

```
199 Объявляет — const FVector SavedTraceStart = TraceStart;
200 Объявляет — const FVector SavedTraceEnd = TraceEnd;
201 Вызывает Init()
202 Записывает в Time значение InTime
203 Если (bPreserveTraceData)
205   Записывает в TraceStart значение SavedTraceStart
206   Записывает в TraceEnd значение SavedTraceEnd
```

<a id="sym-1294363"></a>

## FHitResult::GetActor

Source/Runtime/Engine/Classes/Engine/HitResult.h, строка 211 · function

```
AActor * FHitResult::GetActor() const
```

Возвращает результат HitObjectHandle.FetchActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает HitObjectHandle.FetchActor()
```

<a id="sym-1294364"></a>

## FHitResult::GetHitObjectHandle

Source/Runtime/Engine/Classes/Engine/HitResult.h, строка 216 · function

```
FActorInstanceHandle FHitResult::GetHitObjectHandle() const
```

AST · строки 216–219

```
218 Возвращает HitObjectHandle
```

<a id="sym-1294365"></a>

## FHitResult::HasValidHitObjectHandle

Source/Runtime/Engine/Classes/Engine/HitResult.h, строка 221 · function

```
bool FHitResult::HasValidHitObjectHandle() const
```

Возвращает результат HitObjectHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает HitObjectHandle.IsValid()
```

<a id="sym-1294366"></a>

## FHitResult::GetComponent

Source/Runtime/Engine/Classes/Engine/HitResult.h, строка 227 · function

```
UPrimitiveComponent * FHitResult::GetComponent() const
```

Возвращает результат Component.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает Component.Get()
```

<a id="sym-1294367"></a>

## FHitResult::NetSerialize

Source/Runtime/Engine/Classes/Engine/HitResult.h, строка 233 · prototype

```
bool FHitResult::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326610)

Комментарий исходника

```
Optimized serialize function
```

<a id="sym-1294368"></a>

## FHitResult::IsValidBlockingHit

Source/Runtime/Engine/Classes/Engine/HitResult.h, строка 236 · function

```
bool FHitResult::IsValidBlockingHit() const
```

AST · строки 236–239

```
238 Возвращает bBlockingHit && !bStartPenetrating
```

<a id="sym-1294369"></a>

## FHitResult::GetFirstBlockingHit

Source/Runtime/Engine/Classes/Engine/HitResult.h, строка 242 · function

```
FHitResult * FHitResult::GetFirstBlockingHit(TArray<FHitResult> & InHits)
```

AST · строки 242–252

```
244 Цикл — for(int32 HitIdx=0; HitIdx<InHits.Num(); HitIdx++)
246   Если (InHits[HitIdx].bBlockingHit)
248     Возвращает &InHits[HitIdx]
251 Возвращает nullptr
```

<a id="sym-1294370"></a>

## FHitResult::GetNumBlockingHits

Source/Runtime/Engine/Classes/Engine/HitResult.h, строка 255 · function

```
int32 FHitResult::GetNumBlockingHits(const TArray<FHitResult> & InHits)
```

AST · строки 255–266

```
257 Объявляет — int32 NumBlocks = 0;
258 Цикл — for(int32 HitIdx=0; HitIdx<InHits.Num(); HitIdx++)
260   Если (InHits[HitIdx].bBlockingHit)
262     Операция — NumBlocks++
265 Возвращает NumBlocks
```

<a id="sym-1294371"></a>

## FHitResult::GetNumOverlapHits

Source/Runtime/Engine/Classes/Engine/HitResult.h, строка 269 · function

```
int32 FHitResult::GetNumOverlapHits(const TArray<FHitResult> & InHits)
```

AST · строки 269–272

```
271 Возвращает (InHits.Num() - GetNumBlockingHits(InHits))
```

<a id="sym-1294372"></a>

## FHitResult::GetReversedHit

Source/Runtime/Engine/Classes/Engine/HitResult.h, строка 278 · function

```
FHitResult FHitResult::GetReversedHit(const FHitResult & Hit)
```

AST · строки 278–292

```
280 Объявляет — FHitResult Result(Hit);
281 Записывает в Result.Normal значение -Result.Normal
282 Записывает в Result.ImpactNormal значение -Result.ImpactNormal
284 Объявляет — int32 TempItem = Result.Item;
285 Записывает в Result.Item значение Result.MyItem
286 Записывает в Result.MyItem значение TempItem
288 Объявляет — FName TempBoneName = Result.BoneName;
289 Записывает в Result.BoneName значение Result.MyBoneName
290 Записывает в Result.MyBoneName значение TempBoneName
291 Возвращает Result
```

<a id="sym-1294373"></a>

## FHitResult::ToString

Source/Runtime/Engine/Classes/Engine/HitResult.h, строка 294 · prototype

```
FString FHitResult::ToString() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326611)

<a id="sym-1294374"></a>

## IImportantToggleSettingInterface::GENERATED_IINTERFACE_BODY

Source/Runtime/Engine/Classes/Engine/ImportantToggleSettingInterface.h, строка 26 · function

```
IImportantToggleSettingInterface::GENERATED_IINTERFACE_BODY()
```

Границы Ctags · строки 26–28

```
28 Записывает в OutCategory значение NAME_None
28 Записывает в OutProperty значение NAME_None
```

<a id="sym-1294375"></a>

## IImportantToggleSettingInterface::GetFalseStateLabel

Source/Runtime/Engine/Classes/Engine/ImportantToggleSettingInterface.h, строка 30 · function

```
FText IImportantToggleSettingInterface::GetFalseStateLabel() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает FText::GetEmpty()
```

<a id="sym-1294376"></a>

## IImportantToggleSettingInterface::GetFalseStateTooltip

Source/Runtime/Engine/Classes/Engine/ImportantToggleSettingInterface.h, строка 31 · function

```
FText IImportantToggleSettingInterface::GetFalseStateTooltip() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает FText::GetEmpty()
```

<a id="sym-1294377"></a>

## IImportantToggleSettingInterface::GetFalseStateDescription

Source/Runtime/Engine/Classes/Engine/ImportantToggleSettingInterface.h, строка 32 · function

```
FText IImportantToggleSettingInterface::GetFalseStateDescription() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает FText::GetEmpty()
```

<a id="sym-1294378"></a>

## IImportantToggleSettingInterface::GetTrueStateLabel

Source/Runtime/Engine/Classes/Engine/ImportantToggleSettingInterface.h, строка 33 · function

```
FText IImportantToggleSettingInterface::GetTrueStateLabel() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает FText::GetEmpty()
```

<a id="sym-1294379"></a>

## IImportantToggleSettingInterface::GetTrueStateTooltip

Source/Runtime/Engine/Classes/Engine/ImportantToggleSettingInterface.h, строка 34 · function

```
FText IImportantToggleSettingInterface::GetTrueStateTooltip() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает FText::GetEmpty()
```

<a id="sym-1294380"></a>

## IImportantToggleSettingInterface::GetTrueStateDescription

Source/Runtime/Engine/Classes/Engine/ImportantToggleSettingInterface.h, строка 35 · function

```
FText IImportantToggleSettingInterface::GetTrueStateDescription() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает FText::GetEmpty()
```

<a id="sym-1294381"></a>

## IImportantToggleSettingInterface::GetAdditionalInfoUrl

Source/Runtime/Engine/Classes/Engine/ImportantToggleSettingInterface.h, строка 36 · function

```
FString IImportantToggleSettingInterface::GetAdditionalInfoUrl() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает FString()
```

<a id="sym-1294382"></a>

## IImportantToggleSettingInterface::GetAdditionalInfoUrlLabel

Source/Runtime/Engine/Classes/Engine/ImportantToggleSettingInterface.h, строка 37 · function

```
FText IImportantToggleSettingInterface::GetAdditionalInfoUrlLabel() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает FText::GetEmpty()
```

<a id="sym-1294383"></a>

## DECLARE_DYNAMIC_DELEGATE

Source/Runtime/Engine/Classes/Engine/InGameAdManager.h, строка 29 · prototype

```
DECLARE_DYNAMIC_DELEGATE(FOnUserClickedBanner)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUserClickedBanner). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:35  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void())
```

<a id="sym-1294384"></a>

## DECLARE_DYNAMIC_DELEGATE

Source/Runtime/Engine/Classes/Engine/InGameAdManager.h, строка 35 · prototype

```
DECLARE_DYNAMIC_DELEGATE(FOnUserClosedAdvertisement)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUserClosedAdvertisement). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:35  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void())
```

<a id="sym-1294385"></a>

## UInGameAdManager::OnUserClickedBanner

Source/Runtime/Engine/Classes/Engine/InGameAdManager.h, строка 60 · prototype

```
void UInGameAdManager::OnUserClickedBanner()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329191)

Комментарий исходника

```
Called by platform when the user clicks on the ad banner. Will pause the game before
calling the delegates
```

<a id="sym-1294386"></a>

## UInGameAdManager::OnUserClosedAd

Source/Runtime/Engine/Classes/Engine/InGameAdManager.h, строка 66 · prototype

```
void UInGameAdManager::OnUserClosedAd()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329192)

Комментарий исходника

```
Called by platform when an opened ad is closed. Will unpause the game before
calling the delegates
```

<a id="sym-1294387"></a>

## UInGameAdManager::Init

Source/Runtime/Engine/Classes/Engine/InGameAdManager.h, строка 69 · prototype

```
void UInGameAdManager::Init()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329187)

Комментарий исходника

```
Perform any needed initialization
```

<a id="sym-1294388"></a>

## UInGameAdManager::ShowBanner

Source/Runtime/Engine/Classes/Engine/InGameAdManager.h, строка 77 · prototype

```
void UInGameAdManager::ShowBanner(bool bShowBottomOfScreen)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329188)

Комментарий исходника

```
Allows the platform to put up an advertisement on top of the viewport. Note that 
this will not resize the viewport, simply cover up a portion of it.

@param bShowOnBottomOfScreen If true, advertisement will be shown on the bottom, otherwise, the top
```

<a id="sym-1294389"></a>

## UInGameAdManager::HideBanner

Source/Runtime/Engine/Classes/Engine/InGameAdManager.h, строка 83 · prototype

```
void UInGameAdManager::HideBanner()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329189)

Комментарий исходника

```
Hides the advertisement banner shown with ShowInGameAdvertisementBanner. If the ad is currently open
(ie, the user is interacting with the ad), the ad will be forcibly closed (see ForceCloseInGameAdvertisement)
```

<a id="sym-1294390"></a>

## UInGameAdManager::ForceCloseAd

Source/Runtime/Engine/Classes/Engine/InGameAdManager.h, строка 89 · prototype

```
void UInGameAdManager::ForceCloseAd()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329190)

Комментарий исходника

```
If the game absolutely must close an opened (clicked on) advertisement, call this function.
This may lead to loss of revenue, so don't do it unnecessarily.
```

<a id="sym-1294391"></a>

## UInGameAdManager::SetPauseWhileAdOpen

Source/Runtime/Engine/Classes/Engine/InGameAdManager.h, строка 94 · prototype

```
void UInGameAdManager::SetPauseWhileAdOpen(bool bShouldPause)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329193)

Комментарий исходника

```
Sets the value of bShouldPauseWhileAdOpen
```

<a id="sym-1294392"></a>

## UInGameAdManager::AddClickedBannerDelegate

Source/Runtime/Engine/Classes/Engine/InGameAdManager.h, строка 101 · prototype

```
void UInGameAdManager::AddClickedBannerDelegate(FOnUserClickedBanner InDelegate)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329194)

Комментарий исходника

```
Adds a delegate to the list of listeners

@param InDelegate the delegate to use for notifications
```

<a id="sym-1294393"></a>

## UInGameAdManager::ClearClickedBannerDelegate

Source/Runtime/Engine/Classes/Engine/InGameAdManager.h, строка 108 · prototype

```
void UInGameAdManager::ClearClickedBannerDelegate(FOnUserClickedBanner InDelegate)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329195)

Комментарий исходника

```
Removes a delegate from the list of listeners

@param InDelegate the delegate to use for notifications
```

<a id="sym-1294394"></a>

## UInGameAdManager::AddClosedAdDelegate

Source/Runtime/Engine/Classes/Engine/InGameAdManager.h, строка 115 · prototype

```
void UInGameAdManager::AddClosedAdDelegate(FOnUserClosedAdvertisement InDelegate)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329196)

Комментарий исходника

```
Adds a delegate to the list of listeners

@param InDelegate the delegate to use for notifications
```

<a id="sym-1294395"></a>

## UInGameAdManager::ClearClosedAdDelegate

Source/Runtime/Engine/Classes/Engine/InGameAdManager.h, строка 122 · prototype

```
void UInGameAdManager::ClearClosedAdDelegate(FOnUserClosedAdvertisement InDelegate)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329197)

Комментарий исходника

```
Removes a delegate from the list of listeners

@param InDelegate the delegate to use for notifications
```

<a id="sym-1294396"></a>

## FComponentKey::FComponentKey

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 23 · function

```
GENERATED_USTRUCT_BODY () FComponentKey::FComponentKey()
```

AST · строки 23–25

```
24 Инициализирует — : OwnerClass(nullptr)
25 Пустое тело функции.
```

<a id="sym-1294397"></a>

## FComponentKey::FComponentKey

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 27 · prototype

```
FComponentKey::FComponentKey(const USCS_Node * SCSNode)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329234)

<a id="sym-1294398"></a>

## FComponentKey::FComponentKey

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 29 · prototype

```
FComponentKey::FComponentKey(UBlueprint * Blueprint,const FUCSComponentId & UCSComponentID)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329235)

<a id="sym-1294399"></a>

## FComponentKey::Match

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 32 · prototype

```
bool FComponentKey::Match(const FComponentKey & OtherKey) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329236)

<a id="sym-1294400"></a>

## FComponentKey::IsSCSKey

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 34 · function

```
bool FComponentKey::IsSCSKey() const
```

AST · строки 34–37

```
36 Возвращает (SCSVariableName != NAME_None) && AssociatedGuid.IsValid()
```

<a id="sym-1294401"></a>

## FComponentKey::IsUCSKey

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 39 · function

```
bool FComponentKey::IsUCSKey() const
```

AST · строки 39–42

```
41 Возвращает AssociatedGuid.IsValid() && (SCSVariableName == NAME_None)
```

<a id="sym-1294402"></a>

## FComponentKey::IsValid

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 44 · function

```
bool FComponentKey::IsValid() const
```

AST · строки 44–47

```
46 Возвращает OwnerClass && AssociatedGuid.IsValid() && (!IsSCSKey() || (SCSVariableName != NAME_None))
```

<a id="sym-1294403"></a>

## FComponentKey::FindSCSNode

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 49 · prototype

```
USCS_Node * FComponentKey::FindSCSNode() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329237)

<a id="sym-1294404"></a>

## FComponentKey::GetOriginalTemplate

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 50 · prototype

```
UActorComponent * FComponentKey::GetOriginalTemplate(const FName & TemplateName=NAME_None) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329238)

<a id="sym-1294405"></a>

## FComponentKey::RefreshVariableName

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 51 · prototype

```
bool FComponentKey::RefreshVariableName()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329239)

<a id="sym-1294406"></a>

## FComponentKey::GetComponentOwner

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 53 · function

```
UClass * FComponentKey::GetComponentOwner() const
```

AST · строки 53–53

```
53 Возвращает OwnerClass
```

<a id="sym-1294407"></a>

## FComponentKey::GetSCSVariableName

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 54 · function

```
FName FComponentKey::GetSCSVariableName() const
```

AST · строки 54–54

```
54 Возвращает SCSVariableName
```

<a id="sym-1294408"></a>

## FComponentKey::GetAssociatedGuid

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 55 · function

```
FGuid FComponentKey::GetAssociatedGuid() const
```

AST · строки 55–55

```
55 Возвращает AssociatedGuid
```

<a id="sym-1294409"></a>

## FComponentOverrideRecord::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 71 · prototype

```
FComponentOverrideRecord::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1294410"></a>

## FComponentOverrideRecord::FComponentOverrideRecord

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 85 · function

```
FComponentOverrideRecord::FComponentOverrideRecord()
```

AST · строки 85–88

```
86 Инициализирует — : ComponentClass(nullptr) , ComponentTemplate(nullptr)
88 Пустое тело функции.
```

<a id="sym-1294411"></a>

## UInheritableComponentHandler::IsRecordValid

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 103 · prototype

```
bool UInheritableComponentHandler::IsRecordValid(const FComponentOverrideRecord & Record) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329221)

<a id="sym-1294412"></a>

## UInheritableComponentHandler::IsRecordNecessary

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 104 · prototype

```
bool UInheritableComponentHandler::IsRecordNecessary(const FComponentOverrideRecord & Record) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329223)

<a id="sym-1294413"></a>

## UInheritableComponentHandler::CreateOverridenComponentTemplate

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 108 · prototype

```
UActorComponent * UInheritableComponentHandler::CreateOverridenComponentTemplate(const FComponentKey & Key)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329216)

<a id="sym-1294414"></a>

## UInheritableComponentHandler::RemoveOverridenComponentTemplate

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 109 · prototype

```
void UInheritableComponentHandler::RemoveOverridenComponentTemplate(const FComponentKey & Key)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329217)

<a id="sym-1294415"></a>

## UInheritableComponentHandler::UpdateOwnerClass

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 110 · prototype

```
void UInheritableComponentHandler::UpdateOwnerClass(UBlueprintGeneratedClass * OwnerClass)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329218)

<a id="sym-1294416"></a>

## UInheritableComponentHandler::ValidateTemplates

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 111 · prototype

```
void UInheritableComponentHandler::ValidateTemplates()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329219)

<a id="sym-1294417"></a>

## UInheritableComponentHandler::IsValid

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 112 · prototype

```
bool UInheritableComponentHandler::IsValid() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329220)

<a id="sym-1294418"></a>

## UInheritableComponentHandler::FindBestArchetype

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 113 · prototype

```
UActorComponent * UInheritableComponentHandler::FindBestArchetype(const FComponentKey & Key,const FName & TemplateName=NAME_None) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329224)

<a id="sym-1294419"></a>

## UInheritableComponentHandler::IsEmpty

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 115 · function

```
bool UInheritableComponentHandler::IsEmpty() const
```

AST · строки 115–118

```
117 Возвращает 0 == Records.Num()
```

<a id="sym-1294420"></a>

## UInheritableComponentHandler::RefreshTemplateName

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 120 · prototype

```
bool UInheritableComponentHandler::RefreshTemplateName(const FComponentKey & OldKey)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329225)

<a id="sym-1294421"></a>

## UInheritableComponentHandler::FindKey

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 122 · prototype

```
FComponentKey UInheritableComponentHandler::FindKey(UActorComponent * ComponentTemplate) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329226)

<a id="sym-1294422"></a>

## UInheritableComponentHandler::Serialize

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 128 · prototype

```
void UInheritableComponentHandler::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329213)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1294423"></a>

## UInheritableComponentHandler::IsDataValid

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 130 · prototype

```
EDataValidationResult UInheritableComponentHandler::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329215)

<a id="sym-1294424"></a>

## UInheritableComponentHandler::PreloadAllTemplates

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 134 · prototype

```
void UInheritableComponentHandler::PreloadAllTemplates()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329227)

<a id="sym-1294425"></a>

## UInheritableComponentHandler::PreloadAll

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 135 · prototype

```
void UInheritableComponentHandler::PreloadAll()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329228)

<a id="sym-1294426"></a>

## UInheritableComponentHandler::FindKey

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 137 · prototype

```
FComponentKey UInheritableComponentHandler::FindKey(const FName VariableName) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329229)

<a id="sym-1294427"></a>

## UInheritableComponentHandler::GetOverridenComponentTemplate

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 139 · prototype

```
UActorComponent * UInheritableComponentHandler::GetOverridenComponentTemplate(const FComponentKey & Key) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329230)

<a id="sym-1294428"></a>

## UInheritableComponentHandler::GetOverridenComponentTemplateData

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 140 · prototype

```
const FBlueprintCookedComponentInstancingData * UInheritableComponentHandler::GetOverridenComponentTemplateData(const FComponentKey & Key) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329231)

<a id="sym-1294429"></a>

## UInheritableComponentHandler::CreateRecordIterator

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 142 · function

```
TArray<FComponentOverrideRecord>::TIterator UInheritableComponentHandler::CreateRecordIterator()
```

Возвращает результат Records.CreateIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает Records.CreateIterator()
```

<a id="sym-1294430"></a>

## UInheritableComponentHandler::GetAllTemplates

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 147 · function

```
void UInheritableComponentHandler::GetAllTemplates(TArray<UActorComponent * > & OutArray,bool bIncludeTransientTemplates=false) const
```

AST · строки 147–159

```
149 Вызывает OutArray.Reserve(OutArray.Num() + Records.Num() + (bIncludeTransientTemplates ? UnnecessaryComponents.Num() : 0))
150 Перебор — for (const FComponentOverrideRecord& Record : Records)
152   Вызывает OutArray.Add(Record.ComponentTemplate)
155 Если (bIncludeTransientTemplates)
157   Вызывает OutArray.Append(UnnecessaryComponents)
```

<a id="sym-1294431"></a>

## UInheritableComponentHandler::FindRecord

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 162 · prototype

```
const FComponentOverrideRecord * UInheritableComponentHandler::FindRecord(const FComponentKey & Key) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329232)

<a id="sym-1294432"></a>

## UInheritableComponentHandler::FixComponentTemplateName

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 165 · prototype

```
void UInheritableComponentHandler::FixComponentTemplateName(UActorComponent * ComponentTemplate,FName NewName)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329233)

Комментарий исходника

```
Helper method used to assist with fixing up component template names at load time.
```

<a id="sym-1294433"></a>

## UInheritableComponentHandler::FixComponentTemplateNames

Source/Runtime/Engine/Classes/Engine/InheritableComponentHandler.h, строка 167 · prototype

```
void UInheritableComponentHandler::FixComponentTemplateNames()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329214)

<a id="sym-1294434"></a>

## FBlueprintInputActionDelegateBinding::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/InputActionDelegateBinding.h, строка 16 · prototype

```
FBlueprintInputActionDelegateBinding::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1294435"></a>

## FBlueprintInputActionDelegateBinding::FBlueprintInputActionDelegateBinding

Source/Runtime/Engine/Classes/Engine/InputActionDelegateBinding.h, строка 27 · function

```
FBlueprintInputActionDelegateBinding::FBlueprintInputActionDelegateBinding()
```

AST · строки 27–33

```
28 Инициализирует — : FBlueprintInputDelegateBinding() , InputActionName(NAME_None) , InputKeyEvent(IE_Pressed) , FunctionNameToBind(NAME_None)
32 Пустое тело функции.
```

<a id="sym-1294436"></a>

## UInputActionDelegateBinding::BindToInputComponent

Source/Runtime/Engine/Classes/Engine/InputActionDelegateBinding.h, строка 45 · prototype

```
void UInputActionDelegateBinding::BindToInputComponent(UInputComponent * InputComponent,UObject * ObjectToBindTo) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329241)

Комментарий исходника

```
~ Begin UInputDelegateBinding Interface
```

<a id="sym-1294437"></a>

## FBlueprintInputAxisDelegateBinding::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/InputAxisDelegateBinding.h, строка 15 · prototype

```
FBlueprintInputAxisDelegateBinding::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1294438"></a>

## FBlueprintInputAxisDelegateBinding::FBlueprintInputAxisDelegateBinding

Source/Runtime/Engine/Classes/Engine/InputAxisDelegateBinding.h, строка 23 · function

```
FBlueprintInputAxisDelegateBinding::FBlueprintInputAxisDelegateBinding()
```

AST · строки 23–28

```
24 Инициализирует — : FBlueprintInputDelegateBinding() , InputAxisName(NAME_None) , FunctionNameToBind(NAME_None)
27 Пустое тело функции.
```

<a id="sym-1294439"></a>

## UInputAxisDelegateBinding::BindToInputComponent

Source/Runtime/Engine/Classes/Engine/InputAxisDelegateBinding.h, строка 40 · prototype

```
void UInputAxisDelegateBinding::BindToInputComponent(UInputComponent * InputComponent,UObject * ObjectToBindTo) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329244)

Комментарий исходника

```
~ Begin UInputDelegateBinding Interface
```

<a id="sym-1294440"></a>

## FBlueprintInputAxisKeyDelegateBinding::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/InputAxisKeyDelegateBinding.h, строка 16 · prototype

```
FBlueprintInputAxisKeyDelegateBinding::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1294441"></a>

## FBlueprintInputAxisKeyDelegateBinding::FBlueprintInputAxisKeyDelegateBinding

Source/Runtime/Engine/Classes/Engine/InputAxisKeyDelegateBinding.h, строка 24 · function

```
FBlueprintInputAxisKeyDelegateBinding::FBlueprintInputAxisKeyDelegateBinding()
```

AST · строки 24–28

```
25 Инициализирует — : FBlueprintInputDelegateBinding() , FunctionNameToBind(NAME_None)
27 Пустое тело функции.
```

<a id="sym-1294442"></a>

## UInputAxisKeyDelegateBinding::BindToInputComponent

Source/Runtime/Engine/Classes/Engine/InputAxisKeyDelegateBinding.h, строка 40 · prototype

```
void UInputAxisKeyDelegateBinding::BindToInputComponent(UInputComponent * InputComponent,UObject * ObjectToBindTo) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329246)

Комментарий исходника

```
~ Begin UInputDelegateBinding Interface
```

<a id="sym-1294443"></a>

## FBlueprintInputDelegateBinding::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/InputDelegateBinding.h, строка 15 · prototype

```
FBlueprintInputDelegateBinding::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1294444"></a>

## FBlueprintInputDelegateBinding::FBlueprintInputDelegateBinding

Source/Runtime/Engine/Classes/Engine/InputDelegateBinding.h, строка 26 · function

```
FBlueprintInputDelegateBinding::FBlueprintInputDelegateBinding()
```

AST · строки 26–31

```
27 Инициализирует — : bConsumeInput(true) , bExecuteWhenPaused(false) , bOverrideParentBinding(true)
30 Пустое тело функции.
```

<a id="sym-1294445"></a>

## UInputDelegateBinding::BindToInputComponent

Source/Runtime/Engine/Classes/Engine/InputDelegateBinding.h, строка 45 · function

```
void UInputDelegateBinding::BindToInputComponent(UInputComponent * InputComponent,UObject * ObjectToBindTo) const
```

Границы Ctags · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1294446"></a>

## UInputDelegateBinding::SupportsInputDelegate

Source/Runtime/Engine/Classes/Engine/InputDelegateBinding.h, строка 49 · prototype

```
bool UInputDelegateBinding::SupportsInputDelegate(const UClass * InClass)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329248)

Комментарий исходника

```
Returns true if the given class supports input binding delegates (i.e. it is a BP generated class)
```

<a id="sym-1294447"></a>

## UInputDelegateBinding::BindInputDelegates

Source/Runtime/Engine/Classes/Engine/InputDelegateBinding.h, строка 58 · prototype

```
void UInputDelegateBinding::BindInputDelegates(const UClass * InClass,UInputComponent * InputComponent,UObject * ObjectToBindTo=nullptr)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329249)

Комментарий исходника

```
Calls BindToInputComponent for each dynamic binding object on the given Class if it supports input delegates.

@param InClass				The class that will should be used to determine if Input Delegates are supported
@param InputComponent		The InputComponent to Bind a delegate to
@param ObjectToBindTo		The UObject that the binding should use. If this is null, the Owner of the input componet will be used.
```

<a id="sym-1294448"></a>

## UInputDelegateBinding::BindInputDelegatesWithSubojects

Source/Runtime/Engine/Classes/Engine/InputDelegateBinding.h, строка 64 · prototype

```
void UInputDelegateBinding::BindInputDelegatesWithSubojects(AActor * InActor,UInputComponent * InputComponent)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329250)

Комментарий исходника

```
Will bind input delegates for the given Actor and traverse it's subobjects attempting to bind
each of them
```

<a id="sym-1294449"></a>

## FBlueprintInputKeyDelegateBinding::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/InputKeyDelegateBinding.h, строка 17 · prototype

```
FBlueprintInputKeyDelegateBinding::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1294450"></a>

## FBlueprintInputKeyDelegateBinding::FBlueprintInputKeyDelegateBinding

Source/Runtime/Engine/Classes/Engine/InputKeyDelegateBinding.h, строка 28 · function

```
FBlueprintInputKeyDelegateBinding::FBlueprintInputKeyDelegateBinding()
```

AST · строки 28–33

```
29 Инициализирует — : FBlueprintInputDelegateBinding() , InputKeyEvent(IE_Pressed) , FunctionNameToBind(NAME_None)
32 Пустое тело функции.
```

<a id="sym-1294451"></a>

## UInputKeyDelegateBinding::BindToInputComponent

Source/Runtime/Engine/Classes/Engine/InputKeyDelegateBinding.h, строка 45 · prototype

```
void UInputKeyDelegateBinding::BindToInputComponent(UInputComponent * InputComponent,UObject * ObjectToBindTo) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329276)

Комментарий исходника

```
~ Begin UInputDelegateBinding Interface
```

<a id="sym-1294452"></a>

## FBlueprintInputTouchDelegateBinding::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/InputTouchDelegateBinding.h, строка 16 · prototype

```
FBlueprintInputTouchDelegateBinding::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1294453"></a>

## FBlueprintInputTouchDelegateBinding::FBlueprintInputTouchDelegateBinding

Source/Runtime/Engine/Classes/Engine/InputTouchDelegateBinding.h, строка 24 · function

```
FBlueprintInputTouchDelegateBinding::FBlueprintInputTouchDelegateBinding()
```

AST · строки 24–29

```
25 Инициализирует — : FBlueprintInputDelegateBinding() , InputKeyEvent(IE_Pressed) , FunctionNameToBind(NAME_None)
28 Пустое тело функции.
```

<a id="sym-1294454"></a>

## UInputTouchDelegateBinding::BindToInputComponent

Source/Runtime/Engine/Classes/Engine/InputTouchDelegateBinding.h, строка 42 · prototype

```
void UInputTouchDelegateBinding::BindToInputComponent(UInputComponent * InputComponent,UObject * ObjectToBindTo) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329281)

Комментарий исходника

```
~ Begin UInputDelegateBinding Interface
```

<a id="sym-1294455"></a>

## UInputVectorAxisDelegateBinding::BindToInputComponent

Source/Runtime/Engine/Classes/Engine/InputVectorAxisDelegateBinding.h, строка 18 · prototype

```
void UInputVectorAxisDelegateBinding::BindToInputComponent(UInputComponent * InputComponent,UObject * ObjectToBindTo) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329283)

Комментарий исходника

```
~ Begin UInputDelegateBinding Interface
```

<a id="sym-1294456"></a>

## FStaticMeshInstanceBuffer::FStaticMeshInstanceBuffer

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 71 · prototype

```
FStaticMeshInstanceBuffer::FStaticMeshInstanceBuffer(ERHIFeatureLevel::Type InFeatureLevel,bool InRequireCPUAccess)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329550)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1294457"></a>

## FStaticMeshInstanceBuffer::~FStaticMeshInstanceBuffer

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 74 · prototype

```
FStaticMeshInstanceBuffer::~FStaticMeshInstanceBuffer()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329551)

Комментарий исходника

```
Destructor.
```

<a id="sym-1294458"></a>

## FStaticMeshInstanceBuffer::InitFromPreallocatedData

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 80 · prototype

```
void FStaticMeshInstanceBuffer::InitFromPreallocatedData(FStaticMeshInstanceData & Other)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329553)

Комментарий исходника

```
Initializes the buffer with the component's data.
@param Other - instance data, this call assumes the memory, so this will be empty after the call
```

<a id="sym-1294459"></a>

## FStaticMeshInstanceBuffer::operator =

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 85 · prototype

```
void FStaticMeshInstanceBuffer::operator =(const FStaticMeshInstanceBuffer & Other)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329554)

Комментарий исходника

```
Specialized assignment operator, only used when importing LOD's.
```

<a id="sym-1294460"></a>

## FStaticMeshInstanceBuffer::GetNumInstances

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 88 · function

```
uint32 FStaticMeshInstanceBuffer::GetNumInstances() const
```

Возвращает результат InstanceData->GetNumInstances без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает InstanceData->GetNumInstances()
```

<a id="sym-1294461"></a>

## FStaticMeshInstanceBuffer::GetInstanceTransform

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 93 · function

```
void FStaticMeshInstanceBuffer::GetInstanceTransform(int32 InstanceIndex,FRenderTransform & Transform) const
```

Передаёт управление InstanceData->GetInstanceTransform с аргументами InstanceIndex, Transform. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает InstanceData->GetInstanceTransform(InstanceIndex, Transform)
```

<a id="sym-1294462"></a>

## FStaticMeshInstanceBuffer::GetInstanceRandomID

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 98 · function

```
void FStaticMeshInstanceBuffer::GetInstanceRandomID(int32 InstanceIndex,float & RandomInstanceID) const
```

Передаёт управление InstanceData->GetInstanceRandomID с аргументами InstanceIndex, RandomInstanceID. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает InstanceData->GetInstanceRandomID(InstanceIndex, RandomInstanceID)
```

<a id="sym-1294463"></a>

## FStaticMeshInstanceBuffer::GetInstanceEditorData

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 104 · function

```
void FStaticMeshInstanceBuffer::GetInstanceEditorData(int32 InstanceIndex,FColor & HitProxyColorOut,bool & bSelectedOut) const
```

Передаёт управление InstanceData->GetInstanceEditorData с аргументами InstanceIndex, HitProxyColorOut, bSelectedOut. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает InstanceData->GetInstanceEditorData(InstanceIndex, HitProxyColorOut, bSelectedOut)
```

<a id="sym-1294464"></a>

## FStaticMeshInstanceBuffer::GetInstanceLightMapData

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 111 · function

```
void FStaticMeshInstanceBuffer::GetInstanceLightMapData(int32 InstanceIndex,FVector4f & InstanceLightmapAndShadowMapUVBias) const
```

Передаёт управление InstanceData->GetInstanceLightMapData с аргументами InstanceIndex, InstanceLightmapAndShadowMapUVBias. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает InstanceData->GetInstanceLightMapData(InstanceIndex, InstanceLightmapAndShadowMapUVBias)
```

<a id="sym-1294465"></a>

## FStaticMeshInstanceBuffer::GetInstanceCustomDataValues

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 116 · function

```
void FStaticMeshInstanceBuffer::GetInstanceCustomDataValues(int32 InstanceIndex,TArray<float> & InstanceCustomData) const
```

Передаёт управление InstanceData->GetInstanceCustomDataValues с аргументами InstanceIndex, InstanceCustomData. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает InstanceData->GetInstanceCustomDataValues(InstanceIndex, InstanceCustomData)
```

<a id="sym-1294466"></a>

## FStaticMeshInstanceBuffer::GetInstanceData

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 121 · function

```
FStaticMeshInstanceData * FStaticMeshInstanceBuffer::GetInstanceData() const
```

Возвращает результат InstanceData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает InstanceData.Get()
```

<a id="sym-1294467"></a>

## FStaticMeshInstanceBuffer::InitRHI

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 127 · prototype

```
void FStaticMeshInstanceBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329555)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1294468"></a>

## FStaticMeshInstanceBuffer::ReleaseRHI

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 128 · prototype

```
void FStaticMeshInstanceBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329556)

<a id="sym-1294469"></a>

## FStaticMeshInstanceBuffer::InitResource

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 129 · prototype

```
void FStaticMeshInstanceBuffer::InitResource(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329557)

<a id="sym-1294470"></a>

## FStaticMeshInstanceBuffer::ReleaseResource

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 130 · prototype

```
void FStaticMeshInstanceBuffer::ReleaseResource()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329558)

<a id="sym-1294471"></a>

## FStaticMeshInstanceBuffer::GetFriendlyName

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 131 · function

```
FString FStaticMeshInstanceBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "Static-mesh instances". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает TEXT("Static-mesh instances")
```

<a id="sym-1294472"></a>

## FStaticMeshInstanceBuffer::GetResourceSize

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 132 · prototype

```
SIZE_T FStaticMeshInstanceBuffer::GetResourceSize() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329559)

<a id="sym-1294473"></a>

## FStaticMeshInstanceBuffer::BindInstanceVertexBuffer

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 134 · prototype

```
void FStaticMeshInstanceBuffer::BindInstanceVertexBuffer(const class FVertexFactory * VertexFactory,struct FInstancedStaticMeshDataType & InstancedStaticMeshData) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329561)

<a id="sym-1294474"></a>

## FStaticMeshInstanceBuffer::FlushGPUUpload

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 140 · prototype

```
void FStaticMeshInstanceBuffer::FlushGPUUpload(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329562)

Комментарий исходника

```
Call to flush any pending GPU data copies, if bFlushToGPUPending is false it does nothing. Should be called by the Proxy on the render thread
for example in CreateRenderThreadResources().
```

<a id="sym-1294475"></a>

## FStaticMeshInstanceBuffer::GetInstanceOriginBuffer

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 149 · function

```
FBufferRHIRef FStaticMeshInstanceBuffer::GetInstanceOriginBuffer()
```

AST · строки 149–153

```
151 Вызывает check(!bFlushToGPUPending)
152 Возвращает InstanceOriginBuffer.VertexBufferRHI
```

<a id="sym-1294476"></a>

## FStaticMeshInstanceBuffer::GetInstanceTransformBuffer

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 155 · function

```
FBufferRHIRef FStaticMeshInstanceBuffer::GetInstanceTransformBuffer()
```

AST · строки 155–159

```
157 Вызывает check(!bFlushToGPUPending)
158 Возвращает InstanceTransformBuffer.VertexBufferRHI
```

<a id="sym-1294477"></a>

## FStaticMeshInstanceBuffer::GetInstanceLightmapBuffer

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 161 · function

```
FBufferRHIRef FStaticMeshInstanceBuffer::GetInstanceLightmapBuffer()
```

AST · строки 161–165

```
163 Вызывает check(!bFlushToGPUPending)
164 Возвращает InstanceLightmapBuffer.VertexBufferRHI
```

<a id="sym-1294478"></a>

## FStaticMeshInstanceBuffer::SetFlushToGPUPending

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 170 · function

```
void FStaticMeshInstanceBuffer::SetFlushToGPUPending()
```

Выполняет присваивание bFlushToGPUPending из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–173

```
172 Записывает в bFlushToGPUPending значение true
```

<a id="sym-1294479"></a>

## FStaticMeshInstanceBuffer::FInstanceOriginBuffer::GetFriendlyName

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 184 · function

```
FString FStaticMeshInstanceBuffer::FInstanceOriginBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FInstanceOriginBuffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–184

```
184 Возвращает TEXT("FInstanceOriginBuffer")
```

<a id="sym-1294480"></a>

## FStaticMeshInstanceBuffer::FInstanceTransformBuffer::GetFriendlyName

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 190 · function

```
FString FStaticMeshInstanceBuffer::FInstanceTransformBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FInstanceTransformBuffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает TEXT("FInstanceTransformBuffer")
```

<a id="sym-1294481"></a>

## FStaticMeshInstanceBuffer::FInstanceLightmapBuffer::GetFriendlyName

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 196 · function

```
FString FStaticMeshInstanceBuffer::FInstanceLightmapBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FInstanceLightmapBuffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает TEXT("FInstanceLightmapBuffer")
```

<a id="sym-1294482"></a>

## FStaticMeshInstanceBuffer::FInstanceCustomDataBuffer::GetFriendlyName

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 202 · function

```
FString FStaticMeshInstanceBuffer::FInstanceCustomDataBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FInstanceCustomDataBuffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–202

```
202 Возвращает TEXT("FInstanceCustomDataBuffer")
```

<a id="sym-1294483"></a>

## FStaticMeshInstanceBuffer::CleanUp

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 207 · prototype

```
void FStaticMeshInstanceBuffer::CleanUp()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329552)

Комментарий исходника

```
Delete existing resources
```

<a id="sym-1294484"></a>

## FStaticMeshInstanceBuffer::CreateVertexBuffer

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 209 · prototype

```
void FStaticMeshInstanceBuffer::CreateVertexBuffer(FRHICommandListBase & RHICmdList,FResourceArrayInterface * InResourceArray,EBufferUsageFlags InUsage,uint32 InStride,uint8 InFormat,FBufferRHIRef & OutVertexBufferRHI,FShaderResourceViewRHIRef & OutInstanceSRV)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329560)

<a id="sym-1294485"></a>

## FInstancedStaticMeshVertexFactory::FInstancedStaticMeshVertexFactory

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 259 · function

```
FInstancedStaticMeshVertexFactory::FInstancedStaticMeshVertexFactory(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 259–262

```
260 Инициализирует — : FLocalVertexFactory(InFeatureLevel, "FInstancedStaticMeshVertexFactory")
261 Пустое тело функции.
```

<a id="sym-1294486"></a>

## FInstancedStaticMeshVertexFactory::ShouldCompilePermutation

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 267 · prototype

```
bool FInstancedStaticMeshVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329564)

Комментарий исходника

```
Should we cache the material's shadertype on this platform with this vertex factory?
```

<a id="sym-1294487"></a>

## FInstancedStaticMeshVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 273 · prototype

```
void FInstancedStaticMeshVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329565)

Комментарий исходника

```
Modify compile environment to enable instancing
@param OutEnvironment - shader compile environment to modify
```

<a id="sym-1294488"></a>

## FInstancedStaticMeshVertexFactory::GetPSOPrecacheVertexFetchElements

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 278 · prototype

```
void FInstancedStaticMeshVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329566)

Комментарий исходника

```
Get vertex elements used when during PSO precaching materials using this vertex factory type
```

<a id="sym-1294489"></a>

## FInstancedStaticMeshVertexFactory::GetVertexElements

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 279 · prototype

```
void FInstancedStaticMeshVertexFactory::GetVertexElements(ERHIFeatureLevel::Type FeatureLevel,EVertexInputStreamType InputStreamType,bool bSupportsManualVertexFetch,FDataType & Data,FInstancedStaticMeshDataType & InstanceData,FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329570)

<a id="sym-1294490"></a>

## FInstancedStaticMeshVertexFactory::InitInstancedStaticMeshVertexFactoryComponents

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 281 · prototype

```
void FInstancedStaticMeshVertexFactory::InitInstancedStaticMeshVertexFactoryComponents(const FStaticMeshVertexBuffers & VertexBuffers,const FColorVertexBuffer * ColorVertexBuffer,const FStaticMeshInstanceBuffer * InstanceBuffer,const FInstancedStaticMeshVertexFactory * VertexFactory,int32 LightMapCoordinateIndex,bool bRHISupportsManualVertexFetch,FInstancedStaticMeshVertexFactory::FDataType & OutData,FInstancedStaticMeshDataType & OutInstanceData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329578)

<a id="sym-1294491"></a>

## FInstancedStaticMeshVertexFactory::SetData

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 294 · function

```
void FInstancedStaticMeshVertexFactory::SetData(FRHICommandListBase & RHICmdList,const FDataType & InData,const FInstancedStaticMeshDataType * InInstanceData)
```

AST · строки 294–302

```
296 Записывает в Data значение InData
297 Если (InInstanceData)
299   Записывает в InstanceData значение *InInstanceData
301 Вызывает UpdateRHI(RHICmdList)
```

<a id="sym-1294492"></a>

## FInstancedStaticMeshVertexFactory::Copy

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 308 · prototype

```
void FInstancedStaticMeshVertexFactory::Copy(const FInstancedStaticMeshVertexFactory & Other)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329567)

Комментарий исходника

```
Copy the data from another vertex factory
@param Other - factory to copy from
```

<a id="sym-1294493"></a>

## FInstancedStaticMeshVertexFactory::InitRHI

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 311 · prototype

```
void FInstancedStaticMeshVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329569)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1294494"></a>

## FInstancedStaticMeshVertexFactory::NumBitsForVisibilityMask

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 314 · function

```
uint32 FInstancedStaticMeshVertexFactory::NumBitsForVisibilityMask()
```

AST · строки 314–317

```
316 Возвращает 8 * sizeof(uint64)
```

<a id="sym-1294495"></a>

## FInstancedStaticMeshVertexFactory::GetInstanceOriginSRV

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 319 · function

```
FRHIShaderResourceView * FInstancedStaticMeshVertexFactory::GetInstanceOriginSRV() const
```

AST · строки 319–322

```
321 Возвращает InstanceData.InstanceOriginSRV
```

<a id="sym-1294496"></a>

## FInstancedStaticMeshVertexFactory::GetInstanceTransformSRV

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 324 · function

```
FRHIShaderResourceView * FInstancedStaticMeshVertexFactory::GetInstanceTransformSRV() const
```

AST · строки 324–327

```
326 Возвращает InstanceData.InstanceTransformSRV
```

<a id="sym-1294497"></a>

## FInstancedStaticMeshVertexFactory::GetInstanceLightmapSRV

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 329 · function

```
FRHIShaderResourceView * FInstancedStaticMeshVertexFactory::GetInstanceLightmapSRV() const
```

AST · строки 329–332

```
331 Возвращает InstanceData.InstanceLightmapSRV
```

<a id="sym-1294498"></a>

## FInstancedStaticMeshVertexFactory::GetInstanceCustomDataSRV

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 334 · function

```
FRHIShaderResourceView * FInstancedStaticMeshVertexFactory::GetInstanceCustomDataSRV() const
```

AST · строки 334–337

```
336 Возвращает InstanceData.InstanceCustomDataSRV
```

<a id="sym-1294499"></a>

## FInstancedStaticMeshVertexFactory::GetUniformBuffer

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 339 · function

```
FRHIUniformBuffer * FInstancedStaticMeshVertexFactory::GetUniformBuffer() const
```

Возвращает результат UniformBuffer.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–342

```
341 Возвращает UniformBuffer.GetReference()
```

<a id="sym-1294500"></a>

## FInstancedStaticMeshVertexFactory::GetVertexElements

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 344 · prototype

```
void FInstancedStaticMeshVertexFactory::GetVertexElements(ERHIFeatureLevel::Type FeatureLevel,EVertexInputStreamType InputStreamType,bool bSupportsManualVertexFetch,FDataType & Data,FInstancedStaticMeshDataType & InstanceData,FVertexDeclarationElementList & Elements,FVertexStreamList & Streams)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329571)

<a id="sym-1294501"></a>

## FInstancedStaticMeshVertexFactoryShaderParameters::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 354 · prototype

```
FInstancedStaticMeshVertexFactoryShaderParameters::DECLARE_TYPE_LAYOUT(FInstancedStaticMeshVertexFactoryShaderParameters,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1294502"></a>

## FInstancedStaticMeshVertexFactoryShaderParameters::Bind

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 356 · function

```
void FInstancedStaticMeshVertexFactoryShaderParameters::Bind(const FShaderParameterMap & ParameterMap)
```

AST · строки 356–365

```
358 Вызывает FLocalVertexFactoryShaderParametersBase::Bind(ParameterMap)
360 Вызывает InstancingOffsetParameter.Bind(ParameterMap, TEXT("InstancingOffset"))
361 Вызывает VertexFetch_InstanceOriginBufferParameter.Bind(ParameterMap, TEXT("VertexFetch_InstanceOriginBuffer"))
362 Вызывает VertexFetch_InstanceTransformBufferParameter.Bind(ParameterMap, TEXT("VertexFetch_InstanceTransformBuffer"))
363 Вызывает VertexFetch_InstanceLightmapBufferParameter.Bind(ParameterMap, TEXT("VertexFetch_InstanceLightmapBuffer"))
364 Вызывает InstanceOffset.Bind(ParameterMap, TEXT("InstanceOffset"))
```

<a id="sym-1294503"></a>

## FInstancedStaticMeshVertexFactoryShaderParameters::GetElementShaderBindings

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 367 · prototype

```
void FInstancedStaticMeshVertexFactoryShaderParameters::GetElementShaderBindings(const class FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329794)

<a id="sym-1294504"></a>

## FInstancedStaticMeshVertexFactoryShaderParameters::LAYOUT_FIELD

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 380 · prototype

```
FInstancedStaticMeshVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,InstancingOffsetParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1294505"></a>

## FInstancedStaticMeshRenderData::FInstancedStaticMeshRenderData

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 398 · prototype

```
FInstancedStaticMeshRenderData::FInstancedStaticMeshRenderData(const FInstancedStaticMeshSceneProxyDesc * InDesc,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329576)

<a id="sym-1294506"></a>

## FInstancedStaticMeshRenderData::ReleaseResources

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 400 · prototype

```
void FInstancedStaticMeshRenderData::ReleaseResources(FSceneInterface * Scene,const UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329577)

<a id="sym-1294507"></a>

## FInstancedStaticMeshRenderData::BindBuffersToVertexFactories

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 421 · prototype

```
void FInstancedStaticMeshRenderData::BindBuffersToVertexFactories(FRHICommandListBase & RHICmdList,FStaticMeshInstanceBuffer * InstanceBuffer)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329579)

<a id="sym-1294508"></a>

## FInstancedStaticMeshRenderData::InitVertexFactories

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 424 · prototype

```
void FInstancedStaticMeshRenderData::InitVertexFactories()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329580)

<a id="sym-1294509"></a>

## FInstancedStaticMeshRenderData::RegisterSpeedTreeWind

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 425 · prototype

```
void FInstancedStaticMeshRenderData::RegisterSpeedTreeWind(const FInstancedStaticMeshSceneProxyDesc * InProxyDesc)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329581)

<a id="sym-1294510"></a>

## FInstancedStaticMeshSceneProxy::GetTypeHash

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 438 · prototype

```
SIZE_T FInstancedStaticMeshSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329582)

<a id="sym-1294511"></a>

## FInstancedStaticMeshSceneProxy::FInstancedStaticMeshSceneProxy

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 441 · prototype

```
FInstancedStaticMeshSceneProxy::FInstancedStaticMeshSceneProxy(UInstancedStaticMeshComponent * InComponent,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329594)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1294512"></a>

## FInstancedStaticMeshSceneProxy::FInstancedStaticMeshSceneProxy

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 442 · prototype

```
FInstancedStaticMeshSceneProxy::FInstancedStaticMeshSceneProxy(const FInstancedStaticMeshSceneProxyDesc & InDesc,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329595)

<a id="sym-1294513"></a>

## FInstancedStaticMeshSceneProxy::~FInstancedStaticMeshSceneProxy

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 444 · prototype

```
FInstancedStaticMeshSceneProxy::~FInstancedStaticMeshSceneProxy()
```

Явное объявление · строки 444–444

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1294514"></a>

## FInstancedStaticMeshSceneProxy::CreateRenderThreadResources

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 447 · prototype

```
void FInstancedStaticMeshSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329599)

Комментарий исходника

```
FPrimitiveSceneProxy interface.
```

<a id="sym-1294515"></a>

## FInstancedStaticMeshSceneProxy::DestroyRenderThreadResources

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 449 · prototype

```
void FInstancedStaticMeshSceneProxy::DestroyRenderThreadResources()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329600)

<a id="sym-1294516"></a>

## FInstancedStaticMeshSceneProxy::UpdateInstances_RenderThread

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 451 · prototype

```
void FInstancedStaticMeshSceneProxy::UpdateInstances_RenderThread(FRHICommandListBase & RHICmdList,const FBoxSphereBounds & InBounds,const FBoxSphereBounds & InLocalBounds)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329601)

<a id="sym-1294517"></a>

## FInstancedStaticMeshSceneProxy::GetViewRelevance

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 453 · function

```
FPrimitiveViewRelevance FInstancedStaticMeshSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 453–469

```
455 Объявляет — FPrimitiveViewRelevance Result;
456 Если (View->Family->EngineShowFlags.InstancedStaticMeshes)
458   Записывает в Result значение FStaticMeshSceneProxy::GetViewRelevance(View)
459   Ветка препроцессора — #if WITH_EDITOR
461     Если ( bHasSelectedInstances )
463       Записывает в Result.bDynamicRelevance значение true
464       Записывает в Result.bStaticRelevance значение false
468 Возвращает Result
```

<a id="sym-1294518"></a>

## FInstancedStaticMeshSceneProxy::SetEvaluateWorldPositionOffsetInRayTracing

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 474 · prototype

```
void FInstancedStaticMeshSceneProxy::SetEvaluateWorldPositionOffsetInRayTracing(FRHICommandListBase & RHICmdList,bool bEvaluate)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329617)

<a id="sym-1294519"></a>

## FInstancedStaticMeshSceneProxy::GetDynamicRayTracingInstances

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 477 · prototype

```
void FInstancedStaticMeshSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329619)

<a id="sym-1294520"></a>

## FInstancedStaticMeshSceneProxy::GetLightRelevance

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 480 · prototype

```
void FInstancedStaticMeshSceneProxy::GetLightRelevance(const FLightSceneProxy * LightSceneProxy,bool & bDynamic,bool & bRelevant,bool & bLightMapped,bool & bShadowMapped) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329604)

<a id="sym-1294521"></a>

## FInstancedStaticMeshSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 481 · prototype

```
void FInstancedStaticMeshSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329583)

<a id="sym-1294522"></a>

## FInstancedStaticMeshSceneProxy::GetNumMeshBatches

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 483 · function

```
int32 FInstancedStaticMeshSceneProxy::GetNumMeshBatches() const
```

AST · строки 483–486

```
485 Возвращает 1
```

<a id="sym-1294523"></a>

## FInstancedStaticMeshSceneProxy::GetShadowMeshElement

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 489 · prototype

```
bool FInstancedStaticMeshSceneProxy::GetShadowMeshElement(int32 LODIndex,int32 BatchIndex,uint8 InDepthPriorityGroup,FMeshBatch & OutMeshBatch,bool bDitheredLODTransition) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329605)

Комментарий исходника

```
Sets up a shadow FMeshBatch for a specific LOD.
```

<a id="sym-1294524"></a>

## FInstancedStaticMeshSceneProxy::GetMeshElement

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 492 · prototype

```
bool FInstancedStaticMeshSceneProxy::GetMeshElement(int32 LODIndex,int32 BatchIndex,int32 ElementIndex,uint8 InDepthPriorityGroup,bool bUseSelectionOutline,bool bAllowPreCulledIndices,FMeshBatch & OutMeshBatch) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329606)

Комментарий исходника

```
Sets up a FMeshBatch for a specific LOD and element.
```

<a id="sym-1294525"></a>

## FInstancedStaticMeshSceneProxy::GetWireframeMeshElement

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 495 · prototype

```
bool FInstancedStaticMeshSceneProxy::GetWireframeMeshElement(int32 LODIndex,int32 BatchIndex,const FMaterialRenderProxy * WireframeRenderProxy,uint8 InDepthPriorityGroup,bool bAllowPreCulledIndices,FMeshBatch & OutMeshBatch) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329607)

Комментарий исходника

```
Sets up a wireframe FMeshBatch for a specific LOD.
```

<a id="sym-1294526"></a>

## FInstancedStaticMeshSceneProxy::GetRayTracingMeshElement

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 498 · prototype

```
bool FInstancedStaticMeshSceneProxy::GetRayTracingMeshElement(int32 LODIndex,int32 BatchIndex,int32 SectionIndex,uint8 InDepthPriorityGroup,FMeshBatch & OutMeshBatch) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329608)

Комментарий исходника

```
Sets up a ray tracing FMeshBatch for a specific LOD.
```

<a id="sym-1294527"></a>

## FInstancedStaticMeshSceneProxy::GetDistanceFieldAtlasData

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 500 · prototype

```
void FInstancedStaticMeshSceneProxy::GetDistanceFieldAtlasData(const FDistanceFieldVolumeData * & OutDistanceFieldData,float & SelfShadowBias) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329609)

<a id="sym-1294528"></a>

## FInstancedStaticMeshSceneProxy::CreateHitProxies

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 508 · prototype

```
HHitProxy * FInstancedStaticMeshSceneProxy::CreateHitProxies(IPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329611)

Комментарий исходника

```
Creates the hit proxies are used when DrawDynamicElements is called.
Called in the game thread.
@param OutHitProxies - Hit proxies which are created should be added to this array.
@return The hit proxy to use by default for elements drawn by DrawDynamicElements.
```

<a id="sym-1294529"></a>

## FInstancedStaticMeshSceneProxy::CreateHitProxies

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 509 · prototype

```
HHitProxy * FInstancedStaticMeshSceneProxy::CreateHitProxies(UPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329610)

<a id="sym-1294530"></a>

## FInstancedStaticMeshSceneProxy::GetInstanceDrawDistanceMinMax

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 511 · prototype

```
bool FInstancedStaticMeshSceneProxy::GetInstanceDrawDistanceMinMax(FVector2f & OutDistanceMinMax) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329612)

<a id="sym-1294531"></a>

## FInstancedStaticMeshSceneProxy::GetInstancingFadeOutParams

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 512 · prototype

```
bool FInstancedStaticMeshSceneProxy::GetInstancingFadeOutParams(FVector2f & OutInstancingFadeOutParams) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329613)

<a id="sym-1294532"></a>

## FInstancedStaticMeshSceneProxy::GetLodScreenSizeScale

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 514 · prototype

```
float FInstancedStaticMeshSceneProxy::GetLodScreenSizeScale() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329614)

<a id="sym-1294533"></a>

## FInstancedStaticMeshSceneProxy::GetGpuLodInstanceRadius

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 515 · prototype

```
float FInstancedStaticMeshSceneProxy::GetGpuLodInstanceRadius() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329615)

<a id="sym-1294534"></a>

## FInstancedStaticMeshSceneProxy::GetInstanceDataUpdateTaskInfo

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 516 · prototype

```
FInstanceDataUpdateTaskInfo * FInstancedStaticMeshSceneProxy::GetInstanceDataUpdateTaskInfo() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329616)

<a id="sym-1294535"></a>

## FInstancedStaticMeshSceneProxy::IsDetailMesh

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 518 · function

```
bool FInstancedStaticMeshSceneProxy::IsDetailMesh() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 518–518

```
518 Возвращает true
```

<a id="sym-1294536"></a>

## FInstancedStaticMeshSceneProxy::SetInstanceCullDistance_RenderThread

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 520 · prototype

```
void FInstancedStaticMeshSceneProxy::SetInstanceCullDistance_RenderThread(float StartCullDistance,float EndCullDistance)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329624)

<a id="sym-1294537"></a>

## FInstancedStaticMeshSceneProxy::GetPreSkinnedLocalBounds

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 522 · prototype

```
void FInstancedStaticMeshSceneProxy::GetPreSkinnedLocalBounds(FBoxSphereBounds & OutBounds) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329625)

<a id="sym-1294538"></a>

## FInstancedStaticMeshSceneProxy::GetInstanceDitherParameters

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 525 · prototype

```
FLocalVertexFactoryInstanceDitherParameters FInstancedStaticMeshSceneProxy::GetInstanceDitherParameters(const FSceneView * View,uint32 InstancedLODRange,uint32 InstancedLODIndex) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329589)

<a id="sym-1294539"></a>

## FInstancedStaticMeshSceneProxy::CalcInstancingFadeOutParams

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 526 · prototype

```
FVector2f FInstancedStaticMeshSceneProxy::CalcInstancingFadeOutParams() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329590)

<a id="sym-1294540"></a>

## FInstancedStaticMeshSceneProxy::CreateLooseUniformBuffer

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 527 · prototype

```
FInstancedStaticMeshVFLooseUniformShaderParametersRef FInstancedStaticMeshSceneProxy::CreateLooseUniformBuffer(const FSceneView * View,uint32 InstancedLODRange,uint32 InstancedLODIndex,EUniformBufferUsage UniformBufferUsage) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329591)

<a id="sym-1294541"></a>

## FInstancedStaticMeshSceneProxy::GetNumRenderDataVertexFactories

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 536 · prototype

```
int32 FInstancedStaticMeshSceneProxy::GetNumRenderDataVertexFactories() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329618)

Комментарий исходника

```
Helper function to get the number of VFs in the render data
```

<a id="sym-1294542"></a>

## FInstancedStaticMeshSceneProxy::GetRayTracingWPOConfig

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 552 · prototype

```
void FInstancedStaticMeshSceneProxy::GetRayTracingWPOConfig(bool & bOutHasRayTracingRepresentation,bool & bOutDynamicRayTracingGeometry) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329623)

<a id="sym-1294543"></a>

## FInstancedStaticMeshSceneProxy::SetupRayTracingDynamicInstances

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 554 · prototype

```
void FInstancedStaticMeshSceneProxy::SetupRayTracingDynamicInstances(FRHICommandListBase & RHICmdList,int32 NumDynamicInstances,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329621)

<a id="sym-1294544"></a>

## FInstancedStaticMeshSceneProxy::ReleaseRayTracingDynamicInstances

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 555 · prototype

```
void FInstancedStaticMeshSceneProxy::ReleaseRayTracingDynamicInstances()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329622)

<a id="sym-1294545"></a>

## FInstancedStaticMeshSceneProxy::SetupInstancedMeshBatch

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 569 · prototype

```
void FInstancedStaticMeshSceneProxy::SetupInstancedMeshBatch(int32 LODIndex,int32 BatchIndex,FMeshBatch & OutMeshBatch) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329602)

Комментарий исходника

```
Common path for the Get*MeshElement functions
```

<a id="sym-1294546"></a>

## FInstancedStaticMeshSceneProxy::SetupRayTracingInstancedMeshBatch

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 570 · prototype

```
void FInstancedStaticMeshSceneProxy::SetupRayTracingInstancedMeshBatch(int32 LODIndex,int32 BatchIndex,FMeshBatch & OutMeshBatch) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329603)

<a id="sym-1294547"></a>

## FInstancedStaticMeshSceneProxy::SetupProxy

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 576 · prototype

```
void FInstancedStaticMeshSceneProxy::SetupProxy(const FInstancedStaticMeshSceneProxyDesc & InProxyDesc)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329596)

<a id="sym-1294548"></a>

## FInstancedStaticMeshSceneProxy::CanSetupInstancedMeshBatch

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 577 · prototype

```
bool FInstancedStaticMeshSceneProxy::CanSetupInstancedMeshBatch(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329597)

<a id="sym-1294549"></a>

## FInstancedStaticMeshSceneProxy::CanSetupRayTracingInstancedMeshBatch

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 578 · prototype

```
bool FInstancedStaticMeshSceneProxy::CanSetupRayTracingInstancedMeshBatch(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329598)

<a id="sym-1294550"></a>

## FStaticLightingMesh_InstancedStaticMesh::FStaticLightingMesh_InstancedStaticMesh

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 603 · function

```
FStaticLightingMesh_InstancedStaticMesh::FStaticLightingMesh_InstancedStaticMesh(const UInstancedStaticMeshComponent * InPrimitive,int32 LODIndex,int32 InstanceIndex,const TArray<ULightComponent * > & InRelevantLights)
```

AST · строки 603–608

```
604 Инициализирует — : FStaticMeshStaticLightingMesh(InPrimitive, LODIndex, InRelevantLights)
607 Вызывает SetLocalToWorld(InPrimitive->PerInstanceSMData[InstanceIndex].Transform * InPrimitive->GetComponentTransform().ToMatrixWithScale())
```

<a id="sym-1294551"></a>

## FStaticLightingMesh_InstancedStaticMesh::FStaticLightingMesh_InstancedStaticMesh

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 610 · function

```
FStaticLightingMesh_InstancedStaticMesh::FStaticLightingMesh_InstancedStaticMesh()
```

AST · строки 610–610

```
610 Пустое тело функции.
```

<a id="sym-1294552"></a>

## FStaticLightingMesh_InstancedStaticMesh::IsInstancedMesh

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 612 · function

```
bool FStaticLightingMesh_InstancedStaticMesh::IsInstancedMesh() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 612–612

```
612 Возвращает true
```

<a id="sym-1294553"></a>

## FStaticLightingTextureMapping_InstancedStaticMesh::FStaticLightingTextureMapping_InstancedStaticMesh

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 625 · function

```
FStaticLightingTextureMapping_InstancedStaticMesh::FStaticLightingTextureMapping_InstancedStaticMesh(UInstancedStaticMeshComponent * InPrimitive,int32 LODIndex,int32 InInstanceIndex,FStaticLightingMesh * InMesh,int32 InSizeX,int32 InSizeY,int32 InTextureCoordinateIndex,bool bPerformFullQualityRebuild)
```

AST · строки 625–632

```
626 Инициализирует — : FStaticMeshStaticLightingTextureMapping(InPrimitive, LODIndex, InMesh, InSizeX, InSizeY, InTextureCoordinateIndex, bPerformFullQualityRebuild) , InstanceIndex(InInstanceIndex) , QuantizedData(nullptr) , ShadowMapData() , bComplete(false)
631 Пустое тело функции.
```

<a id="sym-1294554"></a>

## FStaticLightingTextureMapping_InstancedStaticMesh::FStaticLightingTextureMapping_InstancedStaticMesh

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 634 · function

```
FStaticLightingTextureMapping_InstancedStaticMesh::FStaticLightingTextureMapping_InstancedStaticMesh(const FArchive & Ar)
```

AST · строки 634–642

```
635 Инициализирует — : FStaticMeshStaticLightingTextureMapping(Ar) , InstanceIndex(-1) , QuantizedData(nullptr) , ShadowMapData() , bComplete(false)
640 Пустое тело функции.
```

<a id="sym-1294555"></a>

## FStaticLightingTextureMapping_InstancedStaticMesh::Apply

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 645 · function

```
void FStaticLightingTextureMapping_InstancedStaticMesh::Apply(FQuantizedLightmapData * InQuantizedData,const TMap<ULightComponent *,FShadowMapData2D * > & InShadowMapData,const FStaticLightingBuildContext * LightingContext)
```

AST · строки 645–665

```
647 Вызывает check(bComplete == false)
649 Объявляет — UInstancedStaticMeshComponent* InstancedComponent = Cast<UInstancedStaticMeshComponent>(Primitive.Get());
651 Если (InstancedComponent)
654   Записывает в QuantizedData значение TUniquePtr<FQuantizedLightmapData>(InQuantizedData)
655   Вызывает ShadowMapData.Empty(InShadowMapData.Num())
656   Перебор — for (auto& ShadowDataPair : InShadowMapData)
658     Вызывает ShadowMapData.Add(ShadowDataPair.Key, TUniquePtr<FShadowMapData2D>(ShadowDataPair.Value))
661   Вызывает InstancedComponent->ApplyLightMapping(this, LightingContext)
664 Записывает в bComplete значение true
```

<a id="sym-1294556"></a>

## FStaticLightingTextureMapping_InstancedStaticMesh::DebugThisMapping

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 667 · function

```
bool FStaticLightingTextureMapping_InstancedStaticMesh::DebugThisMapping() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 667–670

```
669 Возвращает false
```

<a id="sym-1294557"></a>

## FStaticLightingTextureMapping_InstancedStaticMesh::GetDescription

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 672 · function

```
FString FStaticLightingTextureMapping_InstancedStaticMesh::GetDescription() const
```

Возвращает результат FString с аргументами "InstancedSMLightingMapping". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 672–675

```
674 Возвращает FString("InstancedSMLightingMapping")
```

<a id="sym-1294558"></a>

## FStaticLightingTextureMapping_InstancedStaticMesh::Serialize

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 677 · prototype

```
void FStaticLightingTextureMapping_InstancedStaticMesh::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329670)

<a id="sym-1294559"></a>

## FComponentInstanceSharingData::FComponentInstanceSharingData

Source/Runtime/Engine/Classes/Engine/InstancedStaticMesh.h, строка 712 · function

```
FComponentInstanceSharingData::FComponentInstanceSharingData()
```

AST · строки 712–717

```
713 Инициализирует — : Component( NULL ), LightMapTexture( NULL ), ShadowMapTexture( NULL )
716 Пустое тело функции.
```

<a id="sym-1294560"></a>

## FCurveEdEntry::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/InterpCurveEdSetup.h, строка 16 · prototype

```
FCurveEdEntry::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1294561"></a>

## FCurveEdEntry::FCurveEdEntry

Source/Runtime/Engine/Classes/Engine/InterpCurveEdSetup.h, строка 46 · function

```
FCurveEdEntry::FCurveEdEntry()
```

AST · строки 46–56

```
47 Инициализирует — : CurveObject(NULL) , CurveColor(ForceInit) , bHideCurve(0) , bColorCurve(0) , bFloatingPointColorCurve(0) , bClamp(0) , ClampLow(0) , ClampHigh(0)
55 Пустое тело функции.
```

<a id="sym-1294562"></a>

## FCurveEdTab::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/InterpCurveEdSetup.h, строка 63 · prototype

```
FCurveEdTab::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1294563"></a>

## FCurveEdTab::FCurveEdTab

Source/Runtime/Engine/Classes/Engine/InterpCurveEdSetup.h, строка 85 · function

```
FCurveEdTab::FCurveEdTab()
```

AST · строки 85–91

```
86 Инициализирует — : ViewStartInput(0) , ViewEndInput(0) , ViewStartOutput(0) , ViewEndOutput(0)
90 Пустое тело функции.
```

<a id="sym-1294564"></a>

## FCurveEdTab::FCurveEdTab

Source/Runtime/Engine/Classes/Engine/InterpCurveEdSetup.h, строка 93 · function

```
FCurveEdTab::FCurveEdTab(FString InTabName,float InViewStartInput,float InViewEndInput,float InViewStartOutput,float InViewEndOutput)
```

AST · строки 93–100

```
94 Инициализирует — : TabName(InTabName) , ViewStartInput(InViewStartInput) , ViewEndInput(InViewEndInput) , ViewStartOutput(InViewStartOutput) , ViewEndOutput(InViewEndOutput)
99 Пустое тело функции.
```

<a id="sym-1294565"></a>

## UInterpCurveEdSetup::PostLoad

Source/Runtime/Engine/Classes/Engine/InterpCurveEdSetup.h, строка 116 · prototype

```
void UInterpCurveEdSetup::PostLoad()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329990)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1294566"></a>

## UInterpCurveEdSetup::GetCurveEdInterfacePointer

Source/Runtime/Engine/Classes/Engine/InterpCurveEdSetup.h, строка 120 · prototype

```
FCurveEdInterface * UInterpCurveEdSetup::GetCurveEdInterfacePointer(const FCurveEdEntry & Entry)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329992)

Комментарий исходника

```
~ Begin InterpCurveEdSetup Interface
```

<a id="sym-1294567"></a>

## UInterpCurveEdSetup::AddCurveToCurrentTab

Source/Runtime/Engine/Classes/Engine/InterpCurveEdSetup.h, строка 129 · prototype

```
bool UInterpCurveEdSetup::AddCurveToCurrentTab(UObject * InCurve,const FString & CurveName,const FColor & CurveColor,FCurveEdEntry ** OutCurveEntry=NULL,bool bInColorCurve=false,bool bInFloatingPointColor=false,bool bInClamp=false,float InClampLow=0.f,float InClampHigh=0.f)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329993)

Комментарий исходника

```
Add a new curve property to the current tab.

@param	OutCurveEntry	The curves which are for this graph node

@return	true, if new curves were added to the graph, otherwise they were already present
```

<a id="sym-1294568"></a>

## UInterpCurveEdSetup::RemoveCurve

Source/Runtime/Engine/Classes/Engine/InterpCurveEdSetup.h, строка 134 · prototype

```
void UInterpCurveEdSetup::RemoveCurve(UObject * InCurve)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329994)

Комментарий исходника

```
Remove a particuclar curve from all tabs.
```

<a id="sym-1294569"></a>

## UInterpCurveEdSetup::ReplaceCurve

Source/Runtime/Engine/Classes/Engine/InterpCurveEdSetup.h, строка 137 · prototype

```
void UInterpCurveEdSetup::ReplaceCurve(UObject * RemoveCurve,UObject * AddCurve)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329995)

Комментарий исходника

```
Replace a particuclar curve
```

<a id="sym-1294570"></a>

## UInterpCurveEdSetup::CreateNewTab

Source/Runtime/Engine/Classes/Engine/InterpCurveEdSetup.h, строка 140 · prototype

```
void UInterpCurveEdSetup::CreateNewTab(const FString & InTabName)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329996)

Комментарий исходника

```
Create a new tab in the CurveEdSetup.
```

<a id="sym-1294571"></a>

## UInterpCurveEdSetup::RemoveTab

Source/Runtime/Engine/Classes/Engine/InterpCurveEdSetup.h, строка 143 · prototype

```
void UInterpCurveEdSetup::RemoveTab(const FString & InTabName)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329997)

Комментарий исходника

```
Remove the tab of the given name from the CurveEdSetup.
```

<a id="sym-1294572"></a>

## UInterpCurveEdSetup::ShowingCurve

Source/Runtime/Engine/Classes/Engine/InterpCurveEdSetup.h, строка 146 · prototype

```
bool UInterpCurveEdSetup::ShowingCurve(UObject * InCurve)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329998)

Комментарий исходника

```
Look through CurveEdSetup and see if any properties of selected object is being shown.
```

<a id="sym-1294573"></a>

## UInterpCurveEdSetup::ChangeCurveColor

Source/Runtime/Engine/Classes/Engine/InterpCurveEdSetup.h, строка 149 · prototype

```
void UInterpCurveEdSetup::ChangeCurveColor(UObject * InCurve,const FColor & CurveColor)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329999)

Комментарий исходника

```
Change the color of the given curve
```

<a id="sym-1294574"></a>

## UInterpCurveEdSetup::ChangeCurveName

Source/Runtime/Engine/Classes/Engine/InterpCurveEdSetup.h, строка 152 · prototype

```
void UInterpCurveEdSetup::ChangeCurveName(UObject * InCurve,const FString & NewCurveName)
```

[Разбор связанной реализации](symbols-1330.md#sym-1330000)

Комментарий исходника

```
Change the displayed name for a curve in the curve editor.
```

<a id="sym-1294575"></a>

## UInterpCurveEdSetup::ResetTabs

Source/Runtime/Engine/Classes/Engine/InterpCurveEdSetup.h, строка 155 · prototype

```
void UInterpCurveEdSetup::ResetTabs()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330001)

Комментарий исходника

```
Remove all tabs and re-add the 'default' one
```

<a id="sym-1294576"></a>

## FHLODInstancingKey::FHLODInstancingKey

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 34 · function

```
FHLODInstancingKey::FHLODInstancingKey()
```

AST · строки 34–37

```
35 Инициализирует — : StaticMesh() , Material()
37 Пустое тело функции.
```

<a id="sym-1294577"></a>

## FHLODInstancingKey::FHLODInstancingKey

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 39 · function

```
FHLODInstancingKey::FHLODInstancingKey(const UStaticMesh * InStaticMesh,const UMaterialInterface * InMaterial)
```

AST · строки 39–42

```
40 Инициализирует — : StaticMesh(InStaticMesh) , Material(InMaterial)
42 Пустое тело функции.
```

<a id="sym-1294578"></a>

## FHLODInstancingKey::operator ==

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 44 · function

```
bool FHLODInstancingKey::operator ==(const FHLODInstancingKey & Other) const
```

AST · строки 44–47

```
46 Возвращает StaticMesh == Other.StaticMesh && Material == Other.Material
```

<a id="sym-1294579"></a>

## FHLODInstancingKey::IsValid

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 49 · function

```
bool FHLODInstancingKey::IsValid() const
```

AST · строки 49–52

```
51 Возвращает StaticMesh != nullptr && Material != nullptr
```

<a id="sym-1294580"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 54 · function

```
uint32 GetTypeHash(const FHLODInstancingKey & Key)
```

AST · строки 54–57

```
56 Возвращает HashCombine(GetTypeHash(Key.StaticMesh), GetTypeHash(Key.Material))
```

<a id="sym-1294581"></a>

## ALODActor::CheckForErrors

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 110 · prototype

```
void ALODActor::CheckForErrors()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331043)

<a id="sym-1294582"></a>

## ALODActor::EditorApplyTranslation

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 111 · prototype

```
void ALODActor::EditorApplyTranslation(const FVector & DeltaTranslation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331044)

<a id="sym-1294583"></a>

## ALODActor::EditorApplyRotation

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 112 · prototype

```
void ALODActor::EditorApplyRotation(const FRotator & DeltaRotation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331045)

<a id="sym-1294584"></a>

## ALODActor::EditorApplyScale

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 113 · prototype

```
void ALODActor::EditorApplyScale(const FVector & DeltaScale,const FVector * PivotLocation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331046)

<a id="sym-1294585"></a>

## ALODActor::EditorApplyMirror

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 114 · prototype

```
void ALODActor::EditorApplyMirror(const FVector & MirrorScale,const FVector & PivotLocation)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331047)

<a id="sym-1294586"></a>

## ALODActor::GetComponentsBoundingBox

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 116 · prototype

```
FBox ALODActor::GetComponentsBoundingBox(bool bNonColliding=false,bool bIncludeFromChildActors=false) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331081)

<a id="sym-1294587"></a>

## ALODActor::PostRegisterAllComponents

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 117 · prototype

```
void ALODActor::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331029)

<a id="sym-1294588"></a>

## ALODActor::Tick

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 118 · prototype

```
void ALODActor::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331024)

<a id="sym-1294589"></a>

## ALODActor::IsLevelBoundsRelevant

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 119 · function

```
bool ALODActor::IsLevelBoundsRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 119–119

```
119 Возвращает false
```

<a id="sym-1294590"></a>

## ALODActor::PauseDitherTransition

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 123 · prototype

```
void ALODActor::PauseDitherTransition()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331026)

Комментарий исходника

```
Forces the mesh into view by setting the MinDrawDistance to zero (this pops the mesh into view, no fading)
```

<a id="sym-1294591"></a>

## ALODActor::StartDitherTransition

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 125 · prototype

```
void ALODActor::StartDitherTransition()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331027)

Комментарий исходника

```
Makes the actor tickable and according to r.HLOD.DitherPauseTime sets the MinDrawDistance back to non-zero
```

<a id="sym-1294592"></a>

## ALODActor::SetStaticMesh

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 128 · prototype

```
void ALODActor::SetStaticMesh(UStaticMesh * InStaticMesh)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331062)

Комментарий исходника

```
Sets StaticMesh and IsPreviewActor to true if InStaticMesh equals nullptr
```

<a id="sym-1294593"></a>

## ALODActor::AddInstances

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 131 · prototype

```
void ALODActor::AddInstances(const UStaticMesh * InStaticMesh,const UMaterialInterface * InMaterial,const TArray<FTransform> & InTransforms)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331066)

Комментарий исходника

```
Add instances to this LODActor.
```

<a id="sym-1294594"></a>

## ALODActor::AddInstances

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 132 · prototype

```
void ALODActor::AddInstances(const UStaticMesh * InStaticMesh,const UMaterialInterface * InMaterial,const TArray<FTransform> & InTransforms,const TArray<FCustomPrimitiveData> & InCustomPrimitiveData)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331065)

<a id="sym-1294595"></a>

## ALODActor::ClearInstances

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 135 · prototype

```
void ALODActor::ClearInstances()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331063)

Комментарий исходника

```
Clear all instances stored in this LODActor.
```

<a id="sym-1294596"></a>

## ALODActor::SetDrawDistance

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 138 · prototype

```
void ALODActor::SetDrawDistance(float InDistance)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331035)

Комментарий исходника

```
Sets the LOD draw distance and updates the Static Mesh Component's min drawing distance
```

<a id="sym-1294597"></a>

## ALODActor::GetDrawDistance

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 141 · function

```
float ALODActor::GetDrawDistance() const
```

AST · строки 141–141

```
141 Возвращает LODDrawDistance
```

<a id="sym-1294598"></a>

## ALODActor::GetLODDrawDistance

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 142 · function

```
float ALODActor::GetLODDrawDistance() const
```

AST · строки 142–142

```
142 Возвращает LODDrawDistance
```

<a id="sym-1294599"></a>

## ALODActor::GetLODDrawDistanceWithOverride

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 143 · prototype

```
float ALODActor::GetLODDrawDistanceWithOverride() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331022)

<a id="sym-1294600"></a>

## ALODActor::SetLODParent

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 151 · prototype

```
void ALODActor::SetLODParent(UPrimitiveComponent * InLODParent,float InParentDrawDistance,bool bInApplyToImposters)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331025)

Комментарий исходника

```
Set LOD Parent component for all of our components, normally associated with an ALODActor. 
@param InLODParent			This component used to compute visibility when hierarchical LOD is enabled. 
@param InParentDrawDistance	Updates the MinDrawDistances of the LODParent
@param bInApplyToImposters	Whether this should be applied to imposters instanced static meshes components.
```

<a id="sym-1294601"></a>

## ALODActor::SetLODActorTag

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 159 · function

```
void ALODActor::SetLODActorTag(const FString & InLODActorTag)
```

Выполняет присваивание LODActorTag из InLODActorTag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–159

```
159 Записывает в LODActorTag значение InLODActorTag
```

<a id="sym-1294602"></a>

## ALODActor::GetLODActorTag

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 166 · function

```
const FString & ALODActor::GetLODActorTag() const
```

Границы Ctags · строки 166–166

```
166 Возвращает LODActorTag
```

<a id="sym-1294603"></a>

## ALODActor::GetKey

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 170 · function

```
const FName & ALODActor::GetKey() const
```

Границы Ctags · строки 170–170

```
170 Возвращает Key
```

<a id="sym-1294604"></a>

## ALODActor::IsBuilt

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 177 · prototype

```
const bool ALODActor::IsBuilt(bool bInForce=false) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331036)

Комментарий исходника

```
Check to see if this mesh is built 
@param	bInForce	Whether to force the recalculation of this actor's build flag. If this is false then the cached flag is used an only recalculated every so often.
```

<a id="sym-1294605"></a>

## ALODActor::HasValidLODChildren

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 181 · prototype

```
const bool ALODActor::HasValidLODChildren() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331038)

Комментарий исходника

```
Returns whether or not this LODActor has valid SubActors and whether or not their contained Primitive Components are linked (LODParentPrimitive) to StaticMeshComponent
```

<a id="sym-1294606"></a>

## ALODActor::ForceUnbuilt

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 185 · prototype

```
void ALODActor::ForceUnbuilt()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331039)

Комментарий исходника

```
Force this actor to appear unbuilt (zeros-out key)
```

<a id="sym-1294607"></a>

## ALODActor::AddSubActor

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 191 · prototype

```
void ALODActor::AddSubActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331048)

Комментарий исходника

```
Adds InActor to the SubActors array and set its LODParent to this
@param InActor - Actor to add
```

<a id="sym-1294608"></a>

## ALODActor::AddSubActors

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 197 · prototype

```
void ALODActor::AddSubActors(const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331049)

Комментарий исходника

```
Append the provided actors to the SubActors array and properly setup their LODParent
@param InActors - Array of actors to add
```

<a id="sym-1294609"></a>

## ALODActor::RemoveSubActor

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 203 · prototype

```
const bool ALODActor::RemoveSubActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331050)

Комментарий исходника

```
Removes InActor from the SubActors array and sets its LODParent to nullptr
@param InActor - Actor to remove
```

<a id="sym-1294610"></a>

## ALODActor::HasValidSubActors

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 209 · prototype

```
const bool ALODActor::HasValidSubActors() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331054)

Комментарий исходника

```
Determines whether or not this LODActor has valid SubActors and can be built
@return true if the subactor(s) contain at least two static mesh components
```

<a id="sym-1294611"></a>

## ALODActor::HasAnySubActors

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 215 · prototype

```
const bool ALODActor::HasAnySubActors() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331056)

Комментарий исходника

```
Determines whether or not this LODActor has any SubActors
@return true if it contains any subactors
```

<a id="sym-1294612"></a>

## ALODActor::ToggleForceView

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 218 · prototype

```
void ALODActor::ToggleForceView()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331057)

Комментарий исходника

```
Toggles forcing the StaticMeshComponent drawing distance to 0 or LODDrawDistance
```

<a id="sym-1294613"></a>

## ALODActor::SetForcedView

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 221 · prototype

```
void ALODActor::SetForcedView(const bool InState)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331058)

Комментарий исходника

```
Sets forcing the StaticMeshComponent drawing distance to 0 or LODDrawDistance according to InState
```

<a id="sym-1294614"></a>

## ALODActor::SetHiddenFromEditorView

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 224 · prototype

```
void ALODActor::SetHiddenFromEditorView(const bool InState,const int32 ForceLODLevel)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331059)

Комментарий исходника

```
Sets the state of whether or not this LODActor is hidden from the Editor view, used for forcing a HLOD to show
```

<a id="sym-1294615"></a>

## ALODActor::GetNumTrianglesInSubActors

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 227 · prototype

```
const uint32 ALODActor::GetNumTrianglesInSubActors()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331060)

Комментарий исходника

```
Returns the number of triangles this LODActor's SubActors contain
```

<a id="sym-1294616"></a>

## ALODActor::GetNumTrianglesInMergedMesh

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 230 · prototype

```
const uint32 ALODActor::GetNumTrianglesInMergedMesh()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331061)

Комментарий исходника

```
Returns the number of triangles this LODActor's SubActors contain
```

<a id="sym-1294617"></a>

## ALODActor::UpdateSubActorLODParents

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 233 · prototype

```
void ALODActor::UpdateSubActorLODParents()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331067)

Комментарий исходника

```
Updates the LODParents for the SubActors (and the drawing distance)
```

<a id="sym-1294618"></a>

## ALODActor::DetermineShadowingFlags

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 236 · prototype

```
void ALODActor::DetermineShadowingFlags()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331051)

Комментарий исходника

```
This will determine the shadowing flags for the static mesh component according to all sub actors
```

<a id="sym-1294619"></a>

## ALODActor::CleanSubActorArray

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 239 · prototype

```
void ALODActor::CleanSubActorArray()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331068)

Комментарий исходника

```
Cleans the SubActor array (removes all NULL entries)
```

<a id="sym-1294620"></a>

## ALODActor::RecalculateDrawingDistance

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 242 · prototype

```
void ALODActor::RecalculateDrawingDistance(const float TransitionScreenSize)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331069)

Комментарий исходника

```
Recalculates the drawing distance according to a fixed FOV of 90 and the transition screen size
```

<a id="sym-1294621"></a>

## ALODActor::GetProxy

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 245 · function

```
UHLODProxy * ALODActor::GetProxy() const
```

AST · строки 245–245

```
245 Возвращает Proxy
```

<a id="sym-1294622"></a>

## ALODActor::GetProxyDesc

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 248 · function

```
const UHLODProxyDesc * ALODActor::GetProxyDesc() const
```

AST · строки 248–248

```
248 Возвращает ProxyDesc
```

<a id="sym-1294623"></a>

## ALODActor::UpdateProxyDesc

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 254 · prototype

```
bool ALODActor::UpdateProxyDesc()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331071)

Комментарий исходника

```
Update the proxy description that represent this LODActor
@return true if the description changed.
```

<a id="sym-1294624"></a>

## ALODActor::WasBuiltFromHLODDesc

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 257 · function

```
bool ALODActor::WasBuiltFromHLODDesc() const
```

AST · строки 257–257

```
257 Возвращает bBuiltFromHLODDesc
```

<a id="sym-1294625"></a>

## ALODActor::GetDetailedInfoInternal

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 261 · prototype

```
FString ALODActor::GetDetailedInfoInternal() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331012)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1294626"></a>

## ALODActor::PostLoad

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 262 · prototype

```
void ALODActor::PostLoad()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331013)

<a id="sym-1294627"></a>

## ALODActor::Serialize

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 263 · prototype

```
void ALODActor::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331085)

<a id="sym-1294628"></a>

## ALODActor::Modify

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 265 · prototype

```
bool ALODActor::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331040)

<a id="sym-1294629"></a>

## ALODActor::PreEditChange

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 266 · prototype

```
void ALODActor::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331041)

<a id="sym-1294630"></a>

## ALODActor::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 267 · prototype

```
void ALODActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331042)

<a id="sym-1294631"></a>

## ALODActor::PreSave

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 268 · prototype

```
void ALODActor::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331086)

<a id="sym-1294632"></a>

## ALODActor::GetStaticMeshComponent

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 314 · function

```
UStaticMeshComponent * ALODActor::GetStaticMeshComponent() const
```

AST · строки 314–314

```
314 Возвращает StaticMeshComponent
```

<a id="sym-1294633"></a>

## ALODActor::GetInstancedStaticMeshComponents

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 317 · function

```
TArray<UInstancedStaticMeshComponent * > ALODActor::GetInstancedStaticMeshComponents() const
```

AST · строки 317–317

```
317 Объявляет — TArray<typename TDecay<decltype(InstancedStaticMeshComponents[FHLODInstancingKey()])>::Type> ISM;
317 Вызывает InstancedStaticMeshComponents.GenerateValueArray(ISM)
317 Возвращает ISM
```

<a id="sym-1294634"></a>

## ALODActor::GetHLODDistanceOverride

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 320 · prototype

```
const TArray<float> & ALODActor::GetHLODDistanceOverride()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331018)

Комментарий исходника

```
Returns an array of distances that are used to override individual LOD actors min draw distances.
```

<a id="sym-1294635"></a>

## ALODActor::OnCVarsChanged

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 324 · prototype

```
void ALODActor::OnCVarsChanged()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331083)

Комментарий исходника

```
Called when CVars are changed to check to see if the maximum HLOD level value has changed
```

<a id="sym-1294636"></a>

## ALODActor::ParseOverrideDistancesCVar

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 325 · prototype

```
void ALODActor::ParseOverrideDistancesCVar()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331021)

<a id="sym-1294637"></a>

## ALODActor::UpdateOverrideTransitionDistance

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 329 · prototype

```
void ALODActor::UpdateOverrideTransitionDistance()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331019)

Комментарий исходника

```
Updates the transition distance according to values (if) set in r.HLOD.DistanceOverride
```

<a id="sym-1294638"></a>

## ALODActor::UpdateRegistrationToMatchMaximumLODLevel

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 332 · prototype

```
void ALODActor::UpdateRegistrationToMatchMaximumLODLevel()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331028)

Комментарий исходника

```
Called to make sure autoregistration/manual registration state matches based on the LOD override cvar and this actor's lod level
```

<a id="sym-1294639"></a>

## ALODActor::SetupComponent

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 335 · prototype

```
void ALODActor::SetupComponent(UStaticMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331011)

Комментарий исходника

```
Setup a LOD static mesh component.
```

<a id="sym-1294640"></a>

## ALODActor::SetComponentsMinDrawDistance

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 338 · prototype

```
void ALODActor::SetComponentsMinDrawDistance(float InMinDrawDistance,bool bInMarkRenderStateDirty)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331016)

Комментарий исходника

```
Utility methods to act on all static mesh components owned by this actor.
```

<a id="sym-1294641"></a>

## ALODActor::RegisterMeshComponents

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 339 · prototype

```
void ALODActor::RegisterMeshComponents()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331031)

<a id="sym-1294642"></a>

## ALODActor::UnregisterMeshComponents

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 340 · prototype

```
void ALODActor::UnregisterMeshComponents()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331033)

<a id="sym-1294643"></a>

## ALODActor::OnSubActorEndPlay

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 343 · prototype

```
void ALODActor::OnSubActorEndPlay(AActor * Actor,EEndPlayReason::Type Reason)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331030)

<a id="sym-1294644"></a>

## ALODActor::GetISMComponent

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 347 · prototype

```
UInstancedStaticMeshComponent * ALODActor::GetISMComponent(const FHLODInstancingKey & InstancingKey) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331077)

Комментарий исходника

```
Get/Create the LOD instanced static mesh component for a given imposter material.
```

<a id="sym-1294645"></a>

## ALODActor::GetOrCreateISMComponent

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 348 · prototype

```
UInstancedStaticMeshComponent * ALODActor::GetOrCreateISMComponent(const FHLODInstancingKey & InstancingKey)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331078)

<a id="sym-1294646"></a>

## ALODActor::GetLODComponentForActor

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 351 · prototype

```
UStaticMeshComponent * ALODActor::GetLODComponentForActor(const AActor * InActor,bool bFallbackToDefault=true) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331079)

Комментарий исходника

```
Get/Create the LOD static mesh component to use for a given actor.
```

<a id="sym-1294647"></a>

## ALODActor::GetOrCreateLODComponentForActor

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 352 · prototype

```
UStaticMeshComponent * ALODActor::GetOrCreateLODComponentForActor(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331080)

<a id="sym-1294648"></a>

## ALODActor::ShouldUseInstancing

Source/Runtime/Engine/Classes/Engine/LODActor.h, строка 355 · prototype

```
bool ALODActor::ShouldUseInstancing(const UStaticMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331072)

<a id="sym-1294649"></a>

## FLatentActionInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/LatentActionManager.h, строка 20 · prototype

```
FLatentActionInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1294650"></a>

## FLatentActionInfo::FLatentActionInfo

Source/Runtime/Engine/Classes/Engine/LatentActionManager.h, строка 38 · function

```
FLatentActionInfo::FLatentActionInfo()
```

AST · строки 38–44

```
39 Инициализирует — : Linkage(INDEX_NONE) , UUID(INDEX_NONE) , ExecutionFunction(NAME_None) , CallbackTarget(NULL)
43 Пустое тело функции.
```

<a id="sym-1294651"></a>

## FLatentActionInfo::FLatentActionInfo

Source/Runtime/Engine/Classes/Engine/LatentActionManager.h, строка 46 · function

```
FORCENOINLINE FLatentActionInfo::FLatentActionInfo(int32 InLinkage,int32 InUUID,const TCHAR * InFunctionName,UObject * InCallbackTarget)
```

Границы Ctags · строки 46–52

```
51 Пустое тело функции.
```

<a id="sym-1294652"></a>

## FLatentActionManager::OnLatentActionsChanged

Source/Runtime/Engine/Classes/Engine/LatentActionManager.h, строка 74 · function

```
FOnLatentActionsChanged & FLatentActionManager::OnLatentActionsChanged()
```

Границы Ctags · строки 74–74

```
74 Возвращает LatentActionsChangedDelegate
```

<a id="sym-1294653"></a>

## FLatentActionManager::ProcessLatentActions

Source/Runtime/Engine/Classes/Engine/LatentActionManager.h, строка 84 · prototype

```
void FLatentActionManager::ProcessLatentActions(UObject * InObject,float DeltaTime)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331096)

Комментарий исходника

```
Advance pending latent actions by DeltaTime.
If no object is specified it will process any outstanding actions for objects that have not been processed for this frame.

@param		InOject		Specific object pending action list to advance.
@param		DeltaTime	Delta time.
```

<a id="sym-1294654"></a>

## FLatentActionManager::FindExistingActionWithPredicate

Source/Runtime/Engine/Classes/Engine/LatentActionManager.h, строка 95 · function

```
ActionType * FLatentActionManager::FindExistingActionWithPredicate(UObject * InActionObject,int32 UUID,const PredicateType & FilterPredicate)
```

AST · строки 95–111

```
97 Объявляет — FObjectActions* ObjectActionList = GetActionsForObject(InActionObject);
98 Если ((ObjectActionList != nullptr) && (ObjectActionList->ActionList.Num(UUID) > 0))
100   Цикл — for (auto It = ObjectActionList->ActionList.CreateKeyIterator(UUID); It; ++It)
102     Объявляет — ActionType* Item = (ActionType*)(It.Value());
103     Если (FilterPredicate(Item))
105       Возвращает Item
110 Возвращает nullptr
```

<a id="sym-1294655"></a>

## FLatentActionManager::FindExistingAction

Source/Runtime/Engine/Classes/Engine/LatentActionManager.h, строка 121 · function

```
ActionType * FLatentActionManager::FindExistingAction(UObject * InActionObject,int32 UUID)
```

AST с фрагментами · строки 121–129

```
123 Операция — struct FFirstItemPredicate { FORCEINLINE bool operator()(void*) const { return true; } }
128 Возвращает FindExistingActionWithPredicate<ActionType, FFirstItemPredicate>(InActionObject, UUID, FFirstItemPredicate())
```

<a id="sym-1294656"></a>

## FLatentActionManager::FindExistingAction::FFirstItemPredicate::operator ()

Source/Runtime/Engine/Classes/Engine/LatentActionManager.h, строка 125 · function

```
bool FLatentActionManager::FindExistingAction::FFirstItemPredicate::operator ()(void *) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 125–125

```
125 Возвращает true
```

<a id="sym-1294657"></a>

## FLatentActionManager::RemoveActionsForObject

Source/Runtime/Engine/Classes/Engine/LatentActionManager.h, строка 138 · prototype

```
void FLatentActionManager::RemoveActionsForObject(TWeakObjectPtr<UObject> InObject)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331089)

Комментарий исходника

```
Removes all actions for given object. 
It the latent actions are being currently handled (so the function is called inside a ProcessLatentActions functions scope) 
there is no guarantee, that the action will be removed before its execution.

@param		InOject		Specific object
```

<a id="sym-1294658"></a>

## FLatentActionManager::AddNewAction

Source/Runtime/Engine/Classes/Engine/LatentActionManager.h, строка 143 · prototype

```
void FLatentActionManager::AddNewAction(UObject * InActionObject,int32 UUID,FPendingLatentAction * NewAction)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331088)

Комментарий исходника

```
Adds a new action to the action list under a given UUID
```

<a id="sym-1294659"></a>

## FLatentActionManager::BeginFrame

Source/Runtime/Engine/Classes/Engine/LatentActionManager.h, строка 146 · prototype

```
void FLatentActionManager::BeginFrame()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331092)

Комментарий исходника

```
Resets the list of objects we have processed the latent action list for.
```

<a id="sym-1294660"></a>

## FLatentActionManager::GetNumActionsForObject

Source/Runtime/Engine/Classes/Engine/LatentActionManager.h, строка 149 · prototype

```
int32 FLatentActionManager::GetNumActionsForObject(TWeakObjectPtr<UObject> InObject)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331091)

Комментарий исходника

```
Returns the number of actions for a given object
```

<a id="sym-1294661"></a>

## FLatentActionManager::GetActiveUUIDs

Source/Runtime/Engine/Classes/Engine/LatentActionManager.h, строка 159 · prototype

```
void FLatentActionManager::GetActiveUUIDs(UObject * InObject,TSet<int32> & UUIDList) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331104)

Комментарий исходника

```
Builds a set of the UUIDs of pending latent actions on a specific object.

@param	InObject	Object to query for latent actions
@param	UUIDList	Array to add the UUID of each pending latent action to.
```

<a id="sym-1294662"></a>

## FLatentActionManager::GetDescription

Source/Runtime/Engine/Classes/Engine/LatentActionManager.h, строка 168 · prototype

```
FString FLatentActionManager::GetDescription(UObject * InObject,int32 UUID) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331103)

Комментарий исходника

```
Gets the description string of a pending latent action with the specified UUID for a given object, or the empty string if it's an invalid UUID

@param		InOject		Object to get list of UUIDs for
@param		UUIDList	Array to add UUID to.
```

<a id="sym-1294663"></a>

## FLatentActionManager::~FLatentActionManager

Source/Runtime/Engine/Classes/Engine/LatentActionManager.h, строка 171 · prototype

```
FLatentActionManager::~FLatentActionManager()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331105)

<a id="sym-1294664"></a>

## FLatentActionManager::GetActionsForObject

Source/Runtime/Engine/Classes/Engine/LatentActionManager.h, строка 194 · function

```
const FObjectActions * FLatentActionManager::GetActionsForObject(const TWeakObjectPtr<UObject> & InObject) const
```

AST · строки 194–198

```
196 Объявляет — auto ObjectActionListPtr = ObjectToActionListMap.Find(InObject);
197 Возвращает ObjectActionListPtr ? ObjectActionListPtr->Get() : nullptr
```

<a id="sym-1294665"></a>

## FLatentActionManager::GetActionsForObject

Source/Runtime/Engine/Classes/Engine/LatentActionManager.h, строка 206 · function

```
FObjectActions * FLatentActionManager::GetActionsForObject(const TWeakObjectPtr<UObject> & InObject)
```

AST · строки 206–210

```
208 Объявляет — auto ObjectActionListPtr = ObjectToActionListMap.Find(InObject);
209 Возвращает ObjectActionListPtr ? ObjectActionListPtr->Get() : nullptr
```

<a id="sym-1294666"></a>

## FLatentActionManager::TickLatentActionForObject

Source/Runtime/Engine/Classes/Engine/LatentActionManager.h, строка 220 · prototype

```
void FLatentActionManager::TickLatentActionForObject(float DeltaTime,FActionList & ObjectActionList,UObject * InObject)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331102)

Комментарий исходника

```
Ticks the latent action for a single UObject.

@param		DeltaTime			time delta.
@param		ObjectActionList	the action list for the object
@param		InObject			the object itself.
```

<a id="sym-1294667"></a>

## FLevelActorFoldersHelper::SetUseActorFolders

Source/Runtime/Engine/Classes/Engine/Level.h, строка 53 · prototype

```
void FLevelActorFoldersHelper::SetUseActorFolders(ULevel * InLevel,bool bInEnabled)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331134)

<a id="sym-1294668"></a>

## FLevelActorFoldersHelper::AddActorFolder

Source/Runtime/Engine/Classes/Engine/Level.h, строка 54 · prototype

```
void FLevelActorFoldersHelper::AddActorFolder(ULevel * InLevel,UActorFolder * InActorFolder,bool bInShouldDirtyLevel,bool bInShouldBroadcast=true)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331135)

<a id="sym-1294669"></a>

## FLevelActorFoldersHelper::RenameFolder

Source/Runtime/Engine/Classes/Engine/Level.h, строка 55 · prototype

```
void FLevelActorFoldersHelper::RenameFolder(ULevel * InLevel,const FFolder & InOldFolder,const FFolder & InNewFolder)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331136)

<a id="sym-1294670"></a>

## FLevelActorFoldersHelper::DeleteFolder

Source/Runtime/Engine/Classes/Engine/Level.h, строка 56 · prototype

```
void FLevelActorFoldersHelper::DeleteFolder(ULevel * InLevel,const FFolder & InFolder)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331137)

<a id="sym-1294671"></a>

## FActorFolderSet::Add

Source/Runtime/Engine/Classes/Engine/Level.h, строка 93 · prototype

```
void FActorFolderSet::Add(UActorFolder * InActorFolder)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331138)

<a id="sym-1294672"></a>

## FActorFolderSet::Remove

Source/Runtime/Engine/Classes/Engine/Level.h, строка 94 · function

```
int32 FActorFolderSet::Remove(UActorFolder * InActorFolder)
```

Возвращает результат ActorFolders.Remove с аргументами InActorFolder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает ActorFolders.Remove(InActorFolder)
```

<a id="sym-1294673"></a>

## FActorFolderSet::IsEmpty

Source/Runtime/Engine/Classes/Engine/Level.h, строка 95 · function

```
bool FActorFolderSet::IsEmpty() const
```

Возвращает результат ActorFolders.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает ActorFolders.IsEmpty()
```

<a id="sym-1294674"></a>

## FActorFolderSet::GetActorFolders

Source/Runtime/Engine/Classes/Engine/Level.h, строка 96 · function

```
const TSet<TObjectPtr<UActorFolder>> & FActorFolderSet::GetActorFolders() const
```

Границы Ctags · строки 96–96

```
96 Возвращает ActorFolders
```

<a id="sym-1294675"></a>

## FStreamableTextureInstance::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Level.h, строка 111 · prototype

```
FStreamableTextureInstance::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1294676"></a>

## FDynamicTextureInstance::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Level.h, строка 140 · prototype

```
FDynamicTextureInstance::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1294677"></a>

## FPendingAutoReceiveInputActor::FPendingAutoReceiveInputActor

Source/Runtime/Engine/Classes/Engine/Level.h, строка 170 · prototype

```
FPendingAutoReceiveInputActor::FPendingAutoReceiveInputActor(AActor * InActor,const int32 InPlayerIndex)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331139)

<a id="sym-1294678"></a>

## FPendingAutoReceiveInputActor::~FPendingAutoReceiveInputActor

Source/Runtime/Engine/Classes/Engine/Level.h, строка 171 · prototype

```
FPendingAutoReceiveInputActor::~FPendingAutoReceiveInputActor()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331140)

<a id="sym-1294679"></a>

## operator <<

Source/Runtime/Engine/Classes/Engine/Level.h, строка 188 · function

```
FArchive & operator <<(FArchive & Ar,FPrecomputedVisibilityCell & D)
```

Границы Ctags · строки 188–192

```
190 Операция — Ar << D.Min << D.ChunkIndex << D.DataOffset
191 Возвращает Ar
```

<a id="sym-1294680"></a>

## operator <<

Source/Runtime/Engine/Classes/Engine/Level.h, строка 208 · function

```
FArchive & operator <<(FArchive & Ar,FCompressedVisibilityChunk & D)
```

Границы Ctags · строки 208–212

```
210 Операция — Ar << D.bCompressed << D.UncompressedSize << D.Data
211 Возвращает Ar
```

<a id="sym-1294681"></a>

## operator <<

Source/Runtime/Engine/Classes/Engine/Level.h, строка 228 · function

```
FArchive & operator <<(FArchive & Ar,FPrecomputedVisibilityBucket & D)
```

Границы Ctags · строки 228–232

```
230 Операция — Ar << D.CellDataSize << D.Cells << D.CellDataChunks
231 Возвращает Ar
```

<a id="sym-1294682"></a>

## FPrecomputedVisibilityHandler::FPrecomputedVisibilityHandler

Source/Runtime/Engine/Classes/Engine/Level.h, строка 240 · function

```
FPrecomputedVisibilityHandler::FPrecomputedVisibilityHandler()
```

AST · строки 240–244

```
240 Инициализирует — : Id(NextId)
243 Операция — NextId++
```

<a id="sym-1294683"></a>

## FPrecomputedVisibilityHandler::~FPrecomputedVisibilityHandler

Source/Runtime/Engine/Classes/Engine/Level.h, строка 246 · function

```
FPrecomputedVisibilityHandler::~FPrecomputedVisibilityHandler()
```

Передаёт управление UpdateVisibilityStats с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 246–249

```
248 Вызывает UpdateVisibilityStats(false)
```

<a id="sym-1294684"></a>

## FPrecomputedVisibilityHandler::UpdateVisibilityStats

Source/Runtime/Engine/Classes/Engine/Level.h, строка 252 · prototype

```
void FPrecomputedVisibilityHandler::UpdateVisibilityStats(bool bAllocating) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331141)

Комментарий исходника

```
Updates visibility stats.
```

<a id="sym-1294685"></a>

## FPrecomputedVisibilityHandler::UpdateScene

Source/Runtime/Engine/Classes/Engine/Level.h, строка 255 · prototype

```
void FPrecomputedVisibilityHandler::UpdateScene(FSceneInterface * Scene) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331142)

Комментарий исходника

```
Sets this visibility handler to be actively used by the rendering scene.
```

<a id="sym-1294686"></a>

## FPrecomputedVisibilityHandler::Invalidate

Source/Runtime/Engine/Classes/Engine/Level.h, строка 258 · prototype

```
void FPrecomputedVisibilityHandler::Invalidate(FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331143)

Комментарий исходника

```
Invalidates the level's precomputed visibility and frees any memory used by the handler.
```

<a id="sym-1294687"></a>

## FPrecomputedVisibilityHandler::ApplyWorldOffset

Source/Runtime/Engine/Classes/Engine/Level.h, строка 261 · prototype

```
void FPrecomputedVisibilityHandler::ApplyWorldOffset(const FVector & InOffset)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331144)

Комментарий исходника

```
Shifts origin of precomputed visibility volume by specified offset
```

<a id="sym-1294688"></a>

## FPrecomputedVisibilityHandler::GetId

Source/Runtime/Engine/Classes/Engine/Level.h, строка 264 · function

```
int32 FPrecomputedVisibilityHandler::GetId() const
```

AST · строки 264–264

```
264 Возвращает Id
```

<a id="sym-1294689"></a>

## FPrecomputedVolumeDistanceField::UpdateScene

Source/Runtime/Engine/Classes/Engine/Level.h, строка 303 · prototype

```
void FPrecomputedVolumeDistanceField::UpdateScene(FSceneInterface * Scene) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331146)

Комментарий исходника

```
Sets this volume distance field to be actively used by the rendering scene.
```

<a id="sym-1294690"></a>

## FPrecomputedVolumeDistanceField::Invalidate

Source/Runtime/Engine/Classes/Engine/Level.h, строка 306 · prototype

```
void FPrecomputedVolumeDistanceField::Invalidate(FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331147)

Комментарий исходника

```
Invalidates the level's volume distance field and frees any memory used by it.
```

<a id="sym-1294691"></a>

## FLevelSimplificationDetails::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Level.h, строка 331 · prototype

```
FLevelSimplificationDetails::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1294692"></a>

## FLevelSimplificationDetails::FLevelSimplificationDetails

Source/Runtime/Engine/Classes/Engine/Level.h, строка 364 · prototype

```
FLevelSimplificationDetails::FLevelSimplificationDetails()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331149)

<a id="sym-1294693"></a>

## FLevelSimplificationDetails::operator ==

Source/Runtime/Engine/Classes/Engine/Level.h, строка 365 · prototype

```
bool FLevelSimplificationDetails::operator ==(const FLevelSimplificationDetails & Other) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331150)

<a id="sym-1294694"></a>

## ULevel::TryAddActorToList

Source/Runtime/Engine/Classes/Engine/Level.h, строка 438 · prototype

```
bool ULevel::TryAddActorToList(AActor * InActor,bool bAddUnique)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331160)

Комментарий исходника

```
Add actor to list
```

<a id="sym-1294695"></a>

## ULevel::HasVisibilityChangeRequestPending

Source/Runtime/Engine/Classes/Engine/Level.h, строка 698 · prototype

```
bool ULevel::HasVisibilityChangeRequestPending() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331373)

Комментарий исходника

```
Whether the level is currently pending being made invisible or visible.
```

<a id="sym-1294696"></a>

## ULevel::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/Level.h, строка 701 · prototype

```
ULevel::DECLARE_MULTICAST_DELEGATE_OneParam(FLevelTransformEvent,const FTransform &)
```

Явное объявление · строки 701–701

```
Объявляет многоадресный делегат. Аргументы объявления — (FLevelTransformEvent,const FTransform &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1294697"></a>

## ULevel::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Engine/Level.h, строка 705 · prototype

```
ULevel::DECLARE_MULTICAST_DELEGATE(FLevelCleanupEvent)
```

Явное объявление · строки 705–705

```
Объявляет многоадресный делегат. Аргументы объявления — (FLevelCleanupEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1294698"></a>

## ULevel::DECLARE_EVENT

Source/Runtime/Engine/Classes/Engine/Level.h, строка 741 · prototype

```
ULevel::DECLARE_EVENT(ULevel,FLevelBoundsActorUpdatedEvent)
```

Явное объявление · строки 741–741

```
Объявляет событие. Аргументы объявления — (ULevel,FLevelBoundsActorUpdatedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1294699"></a>

## ULevel::LevelBoundsActorUpdated

Source/Runtime/Engine/Classes/Engine/Level.h, строка 742 · function

```
FLevelBoundsActorUpdatedEvent & ULevel::LevelBoundsActorUpdated()
```

Границы Ctags · строки 742–742

```
742 Возвращает LevelBoundsActorUpdatedEvent
```

<a id="sym-1294700"></a>

## ULevel::BroadcastLevelBoundsActorUpdated

Source/Runtime/Engine/Classes/Engine/Level.h, строка 744 · function

```
void ULevel::BroadcastLevelBoundsActorUpdated()
```

Передаёт управление LevelBoundsActorUpdatedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 744–744

```
744 Вызывает LevelBoundsActorUpdatedEvent.Broadcast()
```

<a id="sym-1294701"></a>

## ULevel::MarkLevelBoundsDirty

Source/Runtime/Engine/Classes/Engine/Level.h, строка 747 · prototype

```
void ULevel::MarkLevelBoundsDirty()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331233)

Комментарий исходника

```
Marks level bounds as dirty so they will be recalculated
```

<a id="sym-1294702"></a>

## ULevel::GetLevelBoundsFromAsset

Source/Runtime/Engine/Classes/Engine/Level.h, строка 750 · prototype

```
bool ULevel::GetLevelBoundsFromAsset(const FAssetData & Asset,FBox & OutLevelBounds)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331258)

<a id="sym-1294703"></a>

## ULevel::GetLevelBoundsFromPackage

Source/Runtime/Engine/Classes/Engine/Level.h, строка 751 · prototype

```
bool ULevel::GetLevelBoundsFromPackage(FName LevelPackage,FBox & OutLevelBounds)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331259)

<a id="sym-1294704"></a>

## ULevel::GetWorldExternalActorsReferencesFromAsset

Source/Runtime/Engine/Classes/Engine/Level.h, строка 753 · prototype

```
bool ULevel::GetWorldExternalActorsReferencesFromAsset(const FAssetData & Asset,TArray<FGuid> & OutWorldExternalActorsReferences)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331249)

<a id="sym-1294705"></a>

## ULevel::GetWorldExternalActorsReferencesFromPackage

Source/Runtime/Engine/Classes/Engine/Level.h, строка 754 · prototype

```
bool ULevel::GetWorldExternalActorsReferencesFromPackage(FName LevelPackage,TArray<FGuid> & OutWorldExternalActorsReferences)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331256)

<a id="sym-1294706"></a>

## ULevel::GetIsLevelPartitionedFromAsset

Source/Runtime/Engine/Classes/Engine/Level.h, строка 756 · prototype

```
bool ULevel::GetIsLevelPartitionedFromAsset(const FAssetData & Asset)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331236)

<a id="sym-1294707"></a>

## ULevel::GetIsLevelPartitionedFromPackage

Source/Runtime/Engine/Classes/Engine/Level.h, строка 757 · prototype

```
bool ULevel::GetIsLevelPartitionedFromPackage(FName LevelPackage)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331237)

<a id="sym-1294708"></a>

## ULevel::GetIsLevelUsingExternalActorsFromAsset

Source/Runtime/Engine/Classes/Engine/Level.h, строка 759 · prototype

```
bool ULevel::GetIsLevelUsingExternalActorsFromAsset(const FAssetData & Asset)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331239)

<a id="sym-1294709"></a>

## ULevel::GetIsLevelUsingExternalActorsFromPackage

Source/Runtime/Engine/Classes/Engine/Level.h, строка 760 · prototype

```
bool ULevel::GetIsLevelUsingExternalActorsFromPackage(FName LevelPackage)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331240)

<a id="sym-1294710"></a>

## ULevel::GetIsLevelUsingActorsDescsFromAsset

Source/Runtime/Engine/Classes/Engine/Level.h, строка 762 · prototype

```
bool ULevel::GetIsLevelUsingActorsDescsFromAsset(const FAssetData & Asset)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331242)

<a id="sym-1294711"></a>

## ULevel::GetIsLevelUsingActorsDescsFromPackage

Source/Runtime/Engine/Classes/Engine/Level.h, строка 763 · prototype

```
bool ULevel::GetIsLevelUsingActorsDescsFromPackage(FName LevelPackage)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331243)

<a id="sym-1294712"></a>

## ULevel::GetIsUsingActorFoldersFromAsset

Source/Runtime/Engine/Classes/Engine/Level.h, строка 765 · prototype

```
bool ULevel::GetIsUsingActorFoldersFromAsset(const FAssetData & Asset)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331245)

<a id="sym-1294713"></a>

## ULevel::GetIsUsingActorFoldersFromPackage

Source/Runtime/Engine/Classes/Engine/Level.h, строка 766 · prototype

```
bool ULevel::GetIsUsingActorFoldersFromPackage(FName LevelPackage)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331246)

<a id="sym-1294714"></a>

## ULevel::GetIsStreamingDisabledFromAsset

Source/Runtime/Engine/Classes/Engine/Level.h, строка 768 · prototype

```
bool ULevel::GetIsStreamingDisabledFromAsset(const FAssetData & Asset)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331248)

<a id="sym-1294715"></a>

## ULevel::GetIsStreamingDisabledFromPackage

Source/Runtime/Engine/Classes/Engine/Level.h, строка 769 · prototype

```
bool ULevel::GetIsStreamingDisabledFromPackage(FName LevelPackage)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331251)

<a id="sym-1294716"></a>

## ULevel::GetIsLevelCookedFromAsset

Source/Runtime/Engine/Classes/Engine/Level.h, строка 771 · prototype

```
bool ULevel::GetIsLevelCookedFromAsset(const FAssetData & Asset)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331253)

<a id="sym-1294717"></a>

## ULevel::GetIsLevelCookedFromPackage

Source/Runtime/Engine/Classes/Engine/Level.h, строка 772 · prototype

```
bool ULevel::GetIsLevelCookedFromPackage(FName LevelPackage)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331254)

<a id="sym-1294718"></a>

## ULevel::GetPartitionedLevelCanBeUsedByLevelInstanceFromAsset

Source/Runtime/Engine/Classes/Engine/Level.h, строка 775 · function

```
bool ULevel::GetPartitionedLevelCanBeUsedByLevelInstanceFromAsset(const FAssetData & Asset)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 775–775

```
775 Возвращает true
```

<a id="sym-1294719"></a>

## ULevel::GetPartitionedLevelCanBeUsedByLevelInstanceFromPackage

Source/Runtime/Engine/Classes/Engine/Level.h, строка 777 · function

```
bool ULevel::GetPartitionedLevelCanBeUsedByLevelInstanceFromPackage(FName LevelPackage)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 777–777

```
777 Возвращает true
```

<a id="sym-1294720"></a>

## ULevel::GetLevelScriptExternalActorsReferencesFromAsset

Source/Runtime/Engine/Classes/Engine/Level.h, строка 779 · function

```
bool ULevel::GetLevelScriptExternalActorsReferencesFromAsset(const FAssetData & Asset,TArray<FGuid> & OutLevelScriptExternalActorsReferences)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 779–779

```
779 Возвращает false
```

<a id="sym-1294721"></a>

## ULevel::GetLevelScriptExternalActorsReferencesFromPackage

Source/Runtime/Engine/Classes/Engine/Level.h, строка 781 · function

```
bool ULevel::GetLevelScriptExternalActorsReferencesFromPackage(FName LevelPackage,TArray<FGuid> & OutLevelScriptExternalActorsReferences)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 781–781

```
781 Возвращает false
```

<a id="sym-1294722"></a>

## ULevel::GetLevelInstancePivotOffsetFromAsset

Source/Runtime/Engine/Classes/Engine/Level.h, строка 783 · prototype

```
FVector ULevel::GetLevelInstancePivotOffsetFromAsset(const FAssetData & Asset)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331261)

<a id="sym-1294723"></a>

## ULevel::GetLevelInstancePivotOffsetFromPackage

Source/Runtime/Engine/Classes/Engine/Level.h, строка 784 · prototype

```
FVector ULevel::GetLevelInstancePivotOffsetFromPackage(FName LevelPackage)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331262)

<a id="sym-1294724"></a>

## ULevel::GetPromptWhenAddingToLevelOutsideBounds

Source/Runtime/Engine/Classes/Engine/Level.h, строка 790 · prototype

```
bool ULevel::GetPromptWhenAddingToLevelOutsideBounds() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331264)

<a id="sym-1294725"></a>

## ULevel::GetPromptWhenAddingToLevelBeforeCheckout

Source/Runtime/Engine/Classes/Engine/Level.h, строка 791 · prototype

```
bool ULevel::GetPromptWhenAddingToLevelBeforeCheckout() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331265)

<a id="sym-1294726"></a>

## ULevel::SetEditorPathOwner

Source/Runtime/Engine/Classes/Engine/Level.h, строка 793 · function

```
void ULevel::SetEditorPathOwner(UObject * InEditorPathOwner)
```

Выполняет присваивание EditorPathOwner из InEditorPathOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 793–793

```
793 Записывает в EditorPathOwner значение InEditorPathOwner
```

<a id="sym-1294727"></a>

## ULevel::GetEditorPathOwner

Source/Runtime/Engine/Classes/Engine/Level.h, строка 794 · function

```
UObject * ULevel::GetEditorPathOwner() const
```

Возвращает результат EditorPathOwner.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 794–794

```
794 Возвращает EditorPathOwner.Get()
```

<a id="sym-1294728"></a>

## ULevel::GetForceCantReuseUnloadedButStillAround

Source/Runtime/Engine/Classes/Engine/Level.h, строка 796 · function

```
bool ULevel::GetForceCantReuseUnloadedButStillAround() const
```

AST · строки 796–796

```
796 Возвращает bForceCantReuseUnloadedButStillAround
```

<a id="sym-1294729"></a>

## ULevel::SetForceCantReuseUnloadedButStillAround

Source/Runtime/Engine/Classes/Engine/Level.h, строка 797 · function

```
void ULevel::SetForceCantReuseUnloadedButStillAround(bool bNewValue)
```

Выполняет присваивание bForceCantReuseUnloadedButStillAround из bNewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 797–797

```
797 Записывает в bForceCantReuseUnloadedButStillAround значение bNewValue
```

<a id="sym-1294730"></a>

## ULevel::OnPreRegisterComponent

Source/Runtime/Engine/Classes/Engine/Level.h, строка 825 · function

```
void ULevel::OnPreRegisterComponent(UActorComponent * Component)
```

AST · строки 825–829

```
827 Вызывает check(IsValid(Component))
828 Вызывает PreRegisteringActorComponents.Add(Component)
```

<a id="sym-1294731"></a>

## ULevel::OnRemovedPreRegisteringComponent

Source/Runtime/Engine/Classes/Engine/Level.h, строка 831 · function

```
void ULevel::OnRemovedPreRegisteringComponent(UActorComponent * Component)
```

AST · строки 831–835

```
833 Вызывает check(IsValid(Component))
834 Вызывает verify(PreRegisteringActorComponents.Remove(Component))
```

<a id="sym-1294732"></a>

## ULevel::OnPreRegisteredComponent

Source/Runtime/Engine/Classes/Engine/Level.h, строка 837 · function

```
void ULevel::OnPreRegisteredComponent(UActorComponent * Component)
```

Передаёт управление OnRemovedPreRegisteringComponent с аргументами Component. Сам вызов записан как отдельная инструкция.

AST · строки 837–840

```
839 Вызывает OnRemovedPreRegisteringComponent(Component)
```

<a id="sym-1294733"></a>

## ULevel::HasPreRegisteringComponents

Source/Runtime/Engine/Classes/Engine/Level.h, строка 842 · function

```
bool ULevel::HasPreRegisteringComponents() const
```

AST · строки 842–845

```
844 Возвращает PreRegisteringActorComponents.Num() > 0
```

<a id="sym-1294734"></a>

## ULevel::OnPreUnregisterComponent

Source/Runtime/Engine/Classes/Engine/Level.h, строка 847 · function

```
void ULevel::OnPreUnregisterComponent(UActorComponent * Component)
```

AST · строки 847–851

```
849 Вызывает check(IsValid(Component))
850 Вызывает PreUnregisteringActorComponents.Add(Component)
```

<a id="sym-1294735"></a>

## ULevel::OnRemovedPreUnregisteringComponent

Source/Runtime/Engine/Classes/Engine/Level.h, строка 853 · function

```
void ULevel::OnRemovedPreUnregisteringComponent(UActorComponent * Component)
```

AST · строки 853–857

```
855 Вызывает check(IsValid(Component))
856 Вызывает verify(PreUnregisteringActorComponents.Remove(Component))
```

<a id="sym-1294736"></a>

## ULevel::OnPreUnregisteredComponent

Source/Runtime/Engine/Classes/Engine/Level.h, строка 859 · function

```
void ULevel::OnPreUnregisteredComponent(UActorComponent * Component)
```

Передаёт управление OnRemovedPreUnregisteringComponent с аргументами Component. Сам вызов записан как отдельная инструкция.

AST · строки 859–862

```
861 Вызывает OnRemovedPreUnregisteringComponent(Component)
```

<a id="sym-1294737"></a>

## ULevel::HasPreUnregisteringComponents

Source/Runtime/Engine/Classes/Engine/Level.h, строка 864 · function

```
bool ULevel::HasPreUnregisteringComponents() const
```

AST · строки 864–867

```
866 Возвращает PreUnregisteringActorComponents.Num() > 0
```

<a id="sym-1294738"></a>

## ULevel::IsNetActor

Source/Runtime/Engine/Classes/Engine/Level.h, строка 923 · prototype

```
bool ULevel::IsNetActor(const AActor * Actor)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331171)

Комментарий исходника

```
Used internally to determine which actors should go on the world's NetworkActor list
```

<a id="sym-1294739"></a>

## ULevel::CreateReplicatedDestructionInfo

Source/Runtime/Engine/Classes/Engine/Level.h, строка 926 · prototype

```
void ULevel::CreateReplicatedDestructionInfo(AActor * const Actor)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331168)

Комментарий исходника

```
Populate an entry for Actor in the DestroyedReplicatedStaticActors list
```

<a id="sym-1294740"></a>

## ULevel::GetDestroyedReplicatedStaticActors

Source/Runtime/Engine/Classes/Engine/Level.h, строка 928 · prototype

```
const TArray<FReplicatedStaticActorDestructionInfo> & ULevel::GetDestroyedReplicatedStaticActors() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331170)

<a id="sym-1294741"></a>

## ULevel::AddReplicatedDestructionInfo

Source/Runtime/Engine/Classes/Engine/Level.h, строка 931 · prototype

```
void ULevel::AddReplicatedDestructionInfo(AActor * const Actor)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331169)

Комментарий исходника

```
** DO NOT USE - Part of internal networking implentation iteration. */
```

<a id="sym-1294742"></a>

## ULevel::Initialize

Source/Runtime/Engine/Classes/Engine/Level.h, строка 937 · prototype

```
void ULevel::Initialize(const FURL & InURL)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331153)

Комментарий исходника

```
Constructor.
```

<a id="sym-1294743"></a>

## ULevel::ULevel

Source/Runtime/Engine/Classes/Engine/Level.h, строка 938 · prototype

```
ULevel::ULevel(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1332.md#sym-1331152)

<a id="sym-1294744"></a>

## ULevel::ULevel

Source/Runtime/Engine/Classes/Engine/Level.h, строка 941 · function

```
ULevel::ULevel(FVTableHelper & Helper)
```

AST · строки 941–944

```
942 Инициализирует — : Super(Helper) , Actors()
944 Пустое тело функции.
```

<a id="sym-1294745"></a>

## ULevel::~ULevel

Source/Runtime/Engine/Classes/Engine/Level.h, строка 946 · prototype

```
ULevel::~ULevel()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331154)

<a id="sym-1294746"></a>

## ULevel::PostInitProperties

Source/Runtime/Engine/Classes/Engine/Level.h, строка 949 · prototype

```
void ULevel::PostInitProperties()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331165)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1294747"></a>

## ULevel::Serialize

Source/Runtime/Engine/Classes/Engine/Level.h, строка 950 · prototype

```
void ULevel::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331166)

<a id="sym-1294748"></a>

## ULevel::BeginDestroy

Source/Runtime/Engine/Classes/Engine/Level.h, строка 951 · prototype

```
void ULevel::BeginDestroy()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331196)

<a id="sym-1294749"></a>

## ULevel::IsReadyForFinishDestroy

Source/Runtime/Engine/Classes/Engine/Level.h, строка 952 · prototype

```
bool ULevel::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331197)

<a id="sym-1294750"></a>

## ULevel::FinishDestroy

Source/Runtime/Engine/Classes/Engine/Level.h, строка 953 · prototype

```
void ULevel::FinishDestroy()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331198)

<a id="sym-1294751"></a>

## ULevel::GetWorld

Source/Runtime/Engine/Classes/Engine/Level.h, строка 954 · prototype

```
UWorld * ULevel::GetWorld() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331194)

<a id="sym-1294752"></a>

## ULevel::PreEditUndo

Source/Runtime/Engine/Classes/Engine/Level.h, строка 957 · prototype

```
void ULevel::PreEditUndo()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331228)

<a id="sym-1294753"></a>

## ULevel::PostEditUndo

Source/Runtime/Engine/Classes/Engine/Level.h, строка 958 · prototype

```
void ULevel::PostEditUndo()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331229)

<a id="sym-1294754"></a>

## ULevel::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/Level.h, строка 959 · prototype

```
void ULevel::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331231)

<a id="sym-1294755"></a>

## ULevel::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Classes/Engine/Level.h, строка 960 · prototype

```
void ULevel::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331357)

<a id="sym-1294756"></a>

## ULevel::ResolveSubobject

Source/Runtime/Engine/Classes/Engine/Level.h, строка 962 · prototype

```
bool ULevel::ResolveSubobject(const TCHAR * SubObjectPath,UObject * & OutObject,bool bLoadIfExists)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331361)

<a id="sym-1294757"></a>

## ULevel::PostLoad

Source/Runtime/Engine/Classes/Engine/Level.h, строка 963 · prototype

```
void ULevel::PostLoad()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331188)

<a id="sym-1294758"></a>

## ULevel::PreSave

Source/Runtime/Engine/Classes/Engine/Level.h, строка 964 · prototype

```
void ULevel::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331187)

<a id="sym-1294759"></a>

## ULevel::PreDuplicate

Source/Runtime/Engine/Classes/Engine/Level.h, строка 965 · prototype

```
void ULevel::PreDuplicate(FObjectDuplicationParameters & DupParams)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331193)

<a id="sym-1294760"></a>

## ULevel::CanBeClusterRoot

Source/Runtime/Engine/Classes/Engine/Level.h, строка 966 · prototype

```
bool ULevel::CanBeClusterRoot() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331191)

<a id="sym-1294761"></a>

## ULevel::CreateCluster

Source/Runtime/Engine/Classes/Engine/Level.h, строка 967 · prototype

```
void ULevel::CreateCluster()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331192)

<a id="sym-1294762"></a>

## ULevel::AddReferencedObjects

Source/Runtime/Engine/Classes/Engine/Level.h, строка 968 · prototype

```
void ULevel::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331155)

<a id="sym-1294763"></a>

## ULevel::PreSaveFromRoot

Source/Runtime/Engine/Classes/Engine/Level.h, строка 971 · prototype

```
void ULevel::PreSaveFromRoot(FObjectPreSaveRootContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331158)

<a id="sym-1294764"></a>

## ULevel::PostSaveFromRoot

Source/Runtime/Engine/Classes/Engine/Level.h, строка 972 · prototype

```
void ULevel::PostSaveFromRoot(FObjectPostSaveRootContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331159)

<a id="sym-1294765"></a>

## ULevel::PreRenameFromRoot

Source/Runtime/Engine/Classes/Engine/Level.h, строка 975 · prototype

```
void ULevel::PreRenameFromRoot(const FWorldRenameFromRootContext & RenameContext)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331156)

<a id="sym-1294766"></a>

## ULevel::PostRenameFromRoot

Source/Runtime/Engine/Classes/Engine/Level.h, строка 976 · prototype

```
void ULevel::PostRenameFromRoot(const FWorldRenameFromRootContext & RenameContext)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331157)

<a id="sym-1294767"></a>

## ULevel::InitializeTextureStreamingContainer

Source/Runtime/Engine/Classes/Engine/Level.h, строка 979 · prototype

```
void ULevel::InitializeTextureStreamingContainer(uint32 InPackedTextureStreamingQualityLevelFeatureLevel)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331224)

Комментарий исходника

```
~Begin ITextureStreamingContainer Interface.
```

<a id="sym-1294768"></a>

## ULevel::RegisterStreamableTexture

Source/Runtime/Engine/Classes/Engine/Level.h, строка 980 · prototype

```
uint16 ULevel::RegisterStreamableTexture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331225)

<a id="sym-1294769"></a>

## ULevel::RegisterStreamableTexture

Source/Runtime/Engine/Classes/Engine/Level.h, строка 982 · prototype

```
uint16 ULevel::RegisterStreamableTexture(const FString & InTextureName,const FGuid & InTextureGuid)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331226)

Комментарий исходника

```
~End ITextureStreamingContainer Interface.
```

<a id="sym-1294770"></a>

## ULevel::CleanupLevel

Source/Runtime/Engine/Classes/Engine/Level.h, строка 992 · prototype

```
void ULevel::CleanupLevel(bool bCleanupResources=true,bool bUnloadFromEditor=true)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331161)

Комментарий исходника

```
Flag this level instance for destruction.
This is called by UWorld::CleanupWorld to flag the level and its owned packages for destruction.

@param bCleanupResources Whether to uninit anything that was initialized through OnLevelLoaded()
@param bUnloadFromEditor Whether to also remove RF_Standalone flags in the editor on level-specific subassets so that they can be garbage collected
```

<a id="sym-1294771"></a>

## ULevel::ClearLevelComponents

Source/Runtime/Engine/Classes/Engine/Level.h, строка 998 · prototype

```
void ULevel::ClearLevelComponents()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331195)

Комментарий исходника

```
Clears all components of actors associated with this level (aka in Actors array) and 
also the BSP model components.
```

<a id="sym-1294772"></a>

## ULevel::UpdateLevelComponents

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1005 · prototype

```
void ULevel::UpdateLevelComponents(bool bRerunConstructionScripts,FRegisterComponentContext * Context=nullptr)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331201)

Комментарий исходника

```
Updates all components of actors associated with this level (aka in Actors array) and 
creates the BSP model components.
@param bRerunConstructionScripts	If we want to rerun construction scripts on actors in level
```

<a id="sym-1294773"></a>

## ULevel::IncrementalUpdateComponents

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1013 · prototype

```
void ULevel::IncrementalUpdateComponents(int32 NumComponentsToUpdate,bool bRerunConstructionScripts,FRegisterComponentContext * Context=nullptr)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331205)

Комментарий исходника

```
Incrementally updates all components of actors associated with this level.

@param NumComponentsToUpdate		Number of components to update in this run, 0 for all
@param bRerunConstructionScripts	If we want to rerun construction scripts on actors in level
```

<a id="sym-1294774"></a>

## ULevel::IncrementalUnregisterComponents

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1021 · prototype

```
bool ULevel::IncrementalUnregisterComponents(int32 NumComponentsToUnregister,FUnregisterComponentContext * Context=nullptr)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331214)

Комментарий исходника

```
Incrementally unregisters all components of actors associated with this level.
This is done at the granularity of actors (individual actors have all of their components unregistered)

@param NumComponentsToUnregister		Minimum number of components to unregister in this run, 0 for all
```

<a id="sym-1294775"></a>

## ULevel::InvalidateModelGeometry

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1027 · prototype

```
void ULevel::InvalidateModelGeometry()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331266)

Комментарий исходника

```
Invalidates the cached data used to render the level's UModel.
```

<a id="sym-1294776"></a>

## ULevel::MarkLevelComponentsRenderStateDirty

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1030 · prototype

```
void ULevel::MarkLevelComponentsRenderStateDirty()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331217)

Комментарий исходника

```
Marks all level components render state as dirty
```

<a id="sym-1294777"></a>

## ULevel::CreateModelComponents

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1034 · prototype

```
void ULevel::CreateModelComponents()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331221)

Комментарий исходника

```
Called to create ModelComponents for BSP rendering
```

<a id="sym-1294778"></a>

## ULevel::UpdateModelComponents

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1040 · prototype

```
void ULevel::UpdateModelComponents()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331227)

Комментарий исходника

```
Updates the model components associated with this level
```

<a id="sym-1294779"></a>

## ULevel::CommitModelSurfaces

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1045 · prototype

```
void ULevel::CommitModelSurfaces()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331268)

Комментарий исходника

```
Commits changes made to the UModel's surfaces.
```

<a id="sym-1294780"></a>

## ULevel::InvalidateModelSurface

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1051 · prototype

```
void ULevel::InvalidateModelSurface()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331267)

Комментарий исходника

```
Discards the cached data used to render the level's UModel.  Assumes that the
faces and vertex positions haven't changed, only the applied materials.
```

<a id="sym-1294781"></a>

## ULevel::SortActorList

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1058 · prototype

```
void ULevel::SortActorList()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331186)

Комментарий исходника

```
Sorts the actor list by net relevancy and static behaviour. First all not net relevant static
actors, then all net relevant static actors and then the rest. This is done to allow the dynamic
and net relevant actor iterators to skip large amounts of actors.
```

<a id="sym-1294782"></a>

## ULevel::AddLoadedActor

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1067 · prototype

```
void ULevel::AddLoadedActor(AActor * Actor,const FTransform * TransformToApply=nullptr)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331172)

Комментарий исходника

```
Add a dynamically loaded actor to this level, as if it was part of the original map load process.

@param Actor				The actor to add to the level
@param TransformToApply	The transform to apply to this actor if it's not already in the level
```

<a id="sym-1294783"></a>

## ULevel::AddLoadedActors

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1068 · prototype

```
void ULevel::AddLoadedActors(const TArray<AActor * > & ActorList,const FTransform * TransformToApply=nullptr)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331173)

<a id="sym-1294784"></a>

## ULevel::RemoveLoadedActor

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1076 · prototype

```
void ULevel::RemoveLoadedActor(AActor * Actor,const FTransform * TransformToRemove=nullptr)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331178)

Комментарий исходника

```
Remove a dynamically loaded actor from this level.

@param Actor				The actor to remove from the level
@param TransformToRemove	The transform that was applied to this actor when it was added to the level
```

<a id="sym-1294785"></a>

## ULevel::RemoveLoadedActors

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1077 · prototype

```
void ULevel::RemoveLoadedActors(const TArray<AActor * > & ActorList,const FTransform * TransformToRemove=nullptr)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331179)

<a id="sym-1294786"></a>

## ULevel::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1080 · prototype

```
ULevel::DECLARE_EVENT_OneParam(ULevel,FLoadedActorAddedToLevelPreEvent,const TArray<AActor * > &)
```

Явное объявление · строки 1080–1080

```
Объявляет событие. Аргументы объявления — (ULevel,FLoadedActorAddedToLevelPreEvent,const TArray<AActor * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1294787"></a>

## ULevel::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1084 · prototype

```
ULevel::DECLARE_EVENT_OneParam(ULevel,FLoadedActorAddedToLevelEvent,AActor &)
```

Явное объявление · строки 1084–1084

```
Объявляет событие. Аргументы объявления — (ULevel,FLoadedActorAddedToLevelEvent,AActor &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1294788"></a>

## ULevel::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1088 · prototype

```
ULevel::DECLARE_EVENT_OneParam(ULevel,FLoadedActorAddedToLevelPostEvent,const TArray<AActor * > &)
```

Явное объявление · строки 1088–1088

```
Объявляет событие. Аргументы объявления — (ULevel,FLoadedActorAddedToLevelPostEvent,const TArray<AActor * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1294789"></a>

## ULevel::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1092 · prototype

```
ULevel::DECLARE_EVENT_OneParam(ULevel,FLoadedActorRemovedFromLevelPreEvent,const TArray<AActor * > &)
```

Явное объявление · строки 1092–1092

```
Объявляет событие. Аргументы объявления — (ULevel,FLoadedActorRemovedFromLevelPreEvent,const TArray<AActor * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1294790"></a>

## ULevel::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1096 · prototype

```
ULevel::DECLARE_EVENT_OneParam(ULevel,FLoadedActorRemovedFromLevelEvent,AActor &)
```

Явное объявление · строки 1096–1096

```
Объявляет событие. Аргументы объявления — (ULevel,FLoadedActorRemovedFromLevelEvent,AActor &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1294791"></a>

## ULevel::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1100 · prototype

```
ULevel::DECLARE_EVENT_OneParam(ULevel,FLoadedActorRemovedFromLevelPostEvent,const TArray<AActor * > &)
```

Явное объявление · строки 1100–1100

```
Объявляет событие. Аргументы объявления — (ULevel,FLoadedActorRemovedFromLevelPostEvent,const TArray<AActor * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1294792"></a>

## ULevel::OnLevelLoaded

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1105 · prototype

```
void ULevel::OnLevelLoaded()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331281)

Комментарий исходника

```
Called when level is loaded.
```

<a id="sym-1294793"></a>

## ULevel::IsNameStableForNetworking

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1107 · function

```
bool ULevel::IsNameStableForNetworking() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1107–1107

```
1107 Возвращает true
```

<a id="sym-1294794"></a>

## ULevel::InitializeNetworkActors

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1110 · prototype

```
void ULevel::InitializeNetworkActors()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331291)

Комментарий исходника

```
Handles network initialization for actors in this level
```

<a id="sym-1294795"></a>

## ULevel::ClearActorsSeamlessTraveledFlag

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1112 · prototype

```
void ULevel::ClearActorsSeamlessTraveledFlag()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331292)

<a id="sym-1294796"></a>

## ULevel::InitializeRenderingResources

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1115 · prototype

```
void ULevel::InitializeRenderingResources()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331293)

Комментарий исходника

```
Initializes rendering resources for this level.
```

<a id="sym-1294797"></a>

## ULevel::ReleaseRenderingResources

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1118 · prototype

```
void ULevel::ReleaseRenderingResources()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331294)

Комментарий исходника

```
Releases rendering resources for this level.
```

<a id="sym-1294798"></a>

## ULevel::IsFinishedRouteActorInitialization

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1123 · function

```
bool ULevel::IsFinishedRouteActorInitialization() const
```

Результат определяет оператор == для левого операнда RouteActorInitializationState и правого операнда ERouteActorInitializationState::Finished.

AST · строки 1123–1123

```
1123 Возвращает RouteActorInitializationState == ERouteActorInitializationState::Finished
```

<a id="sym-1294799"></a>

## ULevel::ResetRouteActorInitializationState

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1128 · prototype

```
void ULevel::ResetRouteActorInitializationState()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331295)

Комментарий исходника

```
Method for resetting routing actor initialization for the next time this level is streamed.
```

<a id="sym-1294800"></a>

## ULevel::RouteActorInitialize

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1136 · prototype

```
void ULevel::RouteActorInitialize(int32 NumActorsToProcess)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331298)

Комментарий исходника

```
Routes pre and post initialize to actors and also sets volumes.

@param NumActorsToProcess	The maximum number of actors to update in this pass, 0 to process all actors.
@todo seamless worlds: this doesn't correctly handle volumes in the multi- level case
```

<a id="sym-1294801"></a>

## ULevel::BuildStreamingData

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1145 · prototype

```
void ULevel::BuildStreamingData(UWorld * World,ULevel * TargetLevel=NULL,UTexture2D * TargetTexture=NULL)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331282)

Комментарий исходника

```
Rebuilds static streaming data for all levels in the specified UWorld.

@param World				Which world to rebuild streaming data for. If NULL, all worlds will be processed.
@param TargetLevel		[opt] Specifies a single level to process. If NULL, all levels will be processed.
@param TargetTexture		[opt] Specifies a single texture to process. If NULL, all textures will be processed.
```

<a id="sym-1294802"></a>

## ULevel::GetDefaultBrush

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1152 · prototype

```
ABrush * ULevel::GetDefaultBrush() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331283)

Комментарий исходника

```
Returns the default brush for this level.

@return		The default brush for this level.
```

<a id="sym-1294803"></a>

## ULevel::GetWorldSettings

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1159 · prototype

```
AWorldSettings * ULevel::GetWorldSettings(bool bChecked=true) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331284)

Комментарий исходника

```
Returns the world info for this level.

@return		The AWorldSettings for this level.
```

<a id="sym-1294804"></a>

## ULevel::SetWorldSettings

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1161 · prototype

```
void ULevel::SetWorldSettings(AWorldSettings * NewWorldSettings)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331285)

<a id="sym-1294805"></a>

## ULevel::GetWorldDataLayers

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1168 · prototype

```
AWorldDataLayers * ULevel::GetWorldDataLayers() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331286)

Комментарий исходника

```
Returns the world data layers info for this level.

@return		The AWorldDataLayers for this level.
```

<a id="sym-1294806"></a>

## ULevel::SetWorldDataLayers

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1170 · prototype

```
void ULevel::SetWorldDataLayers(AWorldDataLayers * NewWorldDataLayers)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331287)

<a id="sym-1294807"></a>

## ULevel::GetWorldPartitionRuntimeCell

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1177 · prototype

```
const IWorldPartitionCell * ULevel::GetWorldPartitionRuntimeCell() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331288)

Комментарий исходника

```
Returns the RuntimeCell associated with this Level if it is a level representing a cell of a WorldPartition World.

@return		The cell associated with the level.
```

<a id="sym-1294808"></a>

## ULevel::IsWorldPartitionRuntimeCell

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1184 · function

```
bool ULevel::IsWorldPartitionRuntimeCell() const
```

AST · строки 1184–1184

```
1184 Возвращает !WorldPartitionRuntimeCell.GetUniqueID().IsNull()
```

<a id="sym-1294809"></a>

## ULevel::GetWorldPartition

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1191 · prototype

```
class:UWorldPartition * ULevel::GetWorldPartition() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331289)

Комментарий исходника

```
Returns the UWorldPartition for this level.

@return		The UWorldPartition for this level (nullptr if not found).
```

<a id="sym-1294810"></a>

## ULevel::GetLevelScriptActor

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1197 · prototype

```
class:ALevelScriptActor * ULevel::GetLevelScriptActor() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331290)

Комментарий исходника

```
Returns the level scripting actor associated with this level
@return	a pointer to the level scripting actor for this level (may be NULL)
```

<a id="sym-1294811"></a>

## ULevel::GetCachedLevelCollection

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1200 · function

```
FLevelCollection * ULevel::GetCachedLevelCollection() const
```

AST · строки 1200–1200

```
1200 Возвращает CachedLevelCollection
```

<a id="sym-1294812"></a>

## ULevel::SetCachedLevelCollection

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1203 · function

```
void ULevel::SetCachedLevelCollection(FLevelCollection * const InCachedLevelCollection)
```

Выполняет присваивание CachedLevelCollection из InCachedLevelCollection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1203–1203

```
1203 Записывает в CachedLevelCollection значение InCachedLevelCollection
```

<a id="sym-1294813"></a>

## ULevel::HasAnyActorsOfType

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1208 · prototype

```
bool ULevel::HasAnyActorsOfType(UClass * SearchType)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331307)

Комментарий исходника

```
Utility searches this level's actor list for any actors of the specified type.
```

<a id="sym-1294814"></a>

## ULevel::ResetNavList

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1213 · prototype

```
void ULevel::ResetNavList()
```

Комментарий исходника

```
Resets the level nav list.
```

<a id="sym-1294815"></a>

## ULevel::CreateMapBuildDataPackage

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1215 · prototype

```
UPackage * ULevel::CreateMapBuildDataPackage() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331302)

<a id="sym-1294816"></a>

## ULevel::GetOrCreateMapBuildData

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1217 · prototype

```
UMapBuildDataRegistry * ULevel::GetOrCreateMapBuildData()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331305)

<a id="sym-1294817"></a>

## ULevel::IsMapBuildDataOwner

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1219 · prototype

```
bool ULevel::IsMapBuildDataOwner() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331303)

<a id="sym-1294818"></a>

## ULevel::GetPendingVisibilityState

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1222 · prototype

```
ELevelPendingVisibilityState ULevel::GetPendingVisibilityState() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331304)

Комментарий исходника

```
Returns level's pending visibility state
```

<a id="sym-1294819"></a>

## ULevel::SetLightingScenario

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1225 · prototype

```
void ULevel::SetLightingScenario(bool bNewIsLightingScenario)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331306)

Комментарий исходника

```
Sets whether this level is a lighting scenario and handles propagating the change.
```

<a id="sym-1294820"></a>

## ULevel::HandleLegacyMapBuildData

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1228 · prototype

```
void ULevel::HandleLegacyMapBuildData()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332596)

Комментарий исходника

```
Creates UMapBuildDataRegistry entries for legacy lightmaps from components loaded for this level.
```

<a id="sym-1294821"></a>

## ULevel::GetActorPackageName

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1239 · prototype

```
FString ULevel::GetActorPackageName(UPackage * InLevelPackage,EActorPackagingScheme InActorPackagingScheme,const FString & InActorPath,const UObject * InLevelMountPointContext=nullptr)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331309)

Комментарий исходника

```
Get the package name for this actor
@param InLevelPackage the package to get the external actors package name of
@param InActorPackagingScheme the packaging scheme to use
@param InActorPath the fully qualified actor path, in the format: 'Outermost.Outer.Name'
@param InLevelMountPointContext an optional context object used to determine the mount point of the package
@return the package name
```

<a id="sym-1294822"></a>

## ULevel::ResolveRootPath

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1246 · prototype

```
FString ULevel::ResolveRootPath(const FString & LevelPackageName,const UObject * InLevelMountPointContext=nullptr)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331308)

Комментарий исходника

```
Returns a resolved level path using the level mount point context
@param InLevelPackage the level package name
@param InLevelMountPointContext an optional context object used to determine the mount point of the package
```

<a id="sym-1294823"></a>

## ULevel::GetActorPackageName

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1255 · prototype

```
FString ULevel::GetActorPackageName(const FString & InBaseDir,EActorPackagingScheme InActorPackagingScheme,const FString & InActorPath)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331310)

Комментарий исходника

```
Get the package name for this actor
@param InBaseDir the base directory used when building the actor package name
@param InActorPackagingScheme the packaging scheme to use
@param InActorPath the fully qualified actor path, in the format: 'Outermost.Outer.Name'
@return the package name
```

<a id="sym-1294824"></a>

## ULevel::GetExternalActorsPath

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1263 · prototype

```
FString ULevel::GetExternalActorsPath(const FString & InLevelPackageName,const FString & InPackageShortName=FString ())
```

[Разбор связанной реализации](symbols-1332.md#sym-1331318)

Комментарий исходника

```
Get the folder containing the external actors for this level path
@param InLevelPackageName The package name to get the external actors path of
@param InPackageShortName Optional short name to use instead of the package short name
@return the folder
```

<a id="sym-1294825"></a>

## ULevel::GetExternalActorsPaths

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1271 · prototype

```
TArray<FString> ULevel::GetExternalActorsPaths(const FString & InLevelPackageName,const FString & InPackageShortName=FString ())
```

[Разбор связанной реализации](symbols-1332.md#sym-1331311)

Комментарий исходника

```
Get the folders containing the external actors for this level path, including actor folders of registered plugins for this level 
@param InLevelPackageName The package name to get the external actors path of
@param InPackageShortName Optional short name to use instead of the package short name
@return the folder
```

<a id="sym-1294826"></a>

## ULevel::GetExternalActorsPath

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1279 · prototype

```
FString ULevel::GetExternalActorsPath(UPackage * InLevelPackage,const FString & InPackageShortName=FString ())
```

[Разбор связанной реализации](symbols-1332.md#sym-1331320)

Комментарий исходника

```
Get the folder containing the external actors for this level
@param InLevelPackage The package to get the external actors path of
@param InPackageShortName Optional short name to use instead of the package short name
@return the folder
```

<a id="sym-1294827"></a>

## ULevel::GetActorPackagingSchemeFromActorPackageName

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1284 · prototype

```
EActorPackagingScheme ULevel::GetActorPackagingSchemeFromActorPackageName(const FStringView InActorPackageName)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331321)

Комментарий исходника

```
Extract the packaging Scheme used by an external actor package based on the name of the package
```

<a id="sym-1294828"></a>

## ULevel::ScanLevelAssets

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1289 · prototype

```
void ULevel::ScanLevelAssets(const FString & InLevelPackageName)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331322)

Комментарий исходника

```
Scans/Updates all Level Assets (level package and external packages)
```

<a id="sym-1294829"></a>

## ULevel::GetExternalActorsFolderName

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1295 · prototype

```
const TCHAR * ULevel::GetExternalActorsFolderName()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331323)

Комментарий исходника

```
Get the folder name from which all external actors paths are created
@return folder name
```

<a id="sym-1294830"></a>

## ULevel::IsUsingExternalActors

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1298 · prototype

```
bool ULevel::IsUsingExternalActors() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331324)

Комментарий исходника

```
Returns true if the level uses external actors mode.
```

<a id="sym-1294831"></a>

## ULevel::SetUseExternalActors

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1301 · prototype

```
void ULevel::SetUseExternalActors(bool bEnable)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331325)

Комментарий исходника

```
Sets if the level uses external actors mode or not.
```

<a id="sym-1294832"></a>

## ULevel::GetExternalObjectsPaths

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1309 · prototype

```
TArray<FString> ULevel::GetExternalObjectsPaths(const FString & InLevelPackageName,const FString & InPackageShortName=FString ())
```

[Разбор связанной реализации](symbols-1332.md#sym-1331326)

Комментарий исходника

```
Get the folders containing the external objects for this level path
@param InLevelPackageName The package name to get the external objects path of
@param InPackageShortName Optional short name to use instead of the package short name
@return the folders
```

<a id="sym-1294833"></a>

## ULevel::IsUsingExternalObjects

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1312 · prototype

```
bool ULevel::IsUsingExternalObjects() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331327)

Комментарий исходника

```
Returns true if the level uses external objects.
```

<a id="sym-1294834"></a>

## ULevel::IsUsingActorFolders

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1315 · prototype

```
bool ULevel::IsUsingActorFolders() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331331)

Комментарий исходника

```
Returns true if the level uses actor folders mode.
```

<a id="sym-1294835"></a>

## ULevel::CreateOrUpdateActorFolders

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1318 · prototype

```
void ULevel::CreateOrUpdateActorFolders()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331334)

Комментарий исходника

```
Updates all actors/folders that refer to folders marked as deleted, reparent to valid folder, deletes folders marked as deleted.
```

<a id="sym-1294836"></a>

## ULevel::CleanupDeletedAndUnreferencedActorFolders

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1321 · prototype

```
void ULevel::CleanupDeletedAndUnreferencedActorFolders()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331338)

Комментарий исходника

```
Deletes all actor folders marked as deleted and unreferenced by neither an actor nor another actor folder
```

<a id="sym-1294837"></a>

## ULevel::SetUseActorFolders

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1324 · prototype

```
bool ULevel::SetUseActorFolders(bool bEnabled,bool bInteractive=false)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331332)

Комментарий исходника

```
Sets if the level uses actor folders mode or not. Returns true if succeeded.
```

<a id="sym-1294838"></a>

## ULevel::GetActorFolder

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1327 · prototype

```
UActorFolder * ULevel::GetActorFolder(const FGuid & InGuid,bool bSkipDeleted=true) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331330)

Комментарий исходника

```
Finds the level actor folder by its guid. Returns null if not found.
```

<a id="sym-1294839"></a>

## ULevel::GetActorFolder

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1330 · prototype

```
UActorFolder * ULevel::GetActorFolder(const FName & InPath) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331329)

Комментарий исходника

```
Finds the level actor folder by its path. Returns null if not found.
```

<a id="sym-1294840"></a>

## ULevel::ForEachActorFolder

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1333 · prototype

```
void ULevel::ForEachActorFolder(TFunctionRef<bool (UActorFolder *)> Operation,bool bSkipDeleted=false)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331339)

Комментарий исходника

```
Iterates on all valid level actor folders.
```

<a id="sym-1294841"></a>

## ULevel::ShouldCreateNewExternalActors

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1336 · prototype

```
bool ULevel::ShouldCreateNewExternalActors() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331340)

Комментарий исходника

```
Returns true if the level wants newly spawned actors to be external
```

<a id="sym-1294842"></a>

## ULevel::GetActorPackagingScheme

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1339 · function

```
EActorPackagingScheme ULevel::GetActorPackagingScheme() const
```

AST · строки 1339–1339

```
1339 Возвращает ActorPackagingScheme
```

<a id="sym-1294843"></a>

## ULevel::ConvertAllActorsToPackaging

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1346 · prototype

```
void ULevel::ConvertAllActorsToPackaging(bool bExternal)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331341)

Комментарий исходника

```
Convert this level actors to the specified loading strategy
@param bExternal if true will convert internal actors to external, will convert external actors to internal otherwise
@note does not affect the level bUseExternalActors flag
```

<a id="sym-1294844"></a>

## ULevel::GetExternalActorPackageInstanceName

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1352 · prototype

```
FString ULevel::GetExternalActorPackageInstanceName(const FString & LevelPackageName,const FString & ActorPackageName)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331342)

Комментарий исходника

```
Get a properly formated external actor package instance name for this level package to be used in FLinkerInstancingContext
@return external actor package instance name
```

<a id="sym-1294845"></a>

## ULevel::GetOnDiskExternalActorPackages

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1359 · prototype

```
TArray<FString> ULevel::GetOnDiskExternalActorPackages(const FString & ExternalActorsPath)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331343)

Комментарий исходника

```
Get the list of (on disk) external actor packages associated with this external actors path
@param ExternalActorsPath the path to scan for external actor packages
@return Array of packages associated with this level
```

<a id="sym-1294846"></a>

## ULevel::GetOnDiskExternalActorPackages

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1365 · prototype

```
TArray<FString> ULevel::GetOnDiskExternalActorPackages(bool bTryUsingPackageLoadedPath=false) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331345)

Комментарий исходника

```
Get the list of (on disk) external actor packages associated with this level
@return Array of packages associated with this level
```

<a id="sym-1294847"></a>

## ULevel::GetLoadedExternalObjectPackages

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1371 · prototype

```
TArray<UPackage * > ULevel::GetLoadedExternalObjectPackages() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331346)

Комментарий исходника

```
Get the list of (loaded) external object packages (actors/folders) associated with this level
@return Array of packages associated with this level
```

<a id="sym-1294848"></a>

## ULevel::CreateActorPackage

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1381 · prototype

```
UPackage * ULevel::CreateActorPackage(UPackage * InLevelPackage,EActorPackagingScheme InActorPackagingScheme,const FString & InActorPath,const UObject * InMountPointContext=nullptr)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331352)

Комментарий исходника

```
Create an package for this actor
@param InLevelPackage the level package used when building the actor package name
@param InActorPackagingScheme the packaging scheme to use
@param InActorPath the fully qualified actor path, in the format: 'Outermost.Outer.Name'
@param InMountPointContext an optional context object used to determine the mount point of the package
@return the created package
```

<a id="sym-1294849"></a>

## ULevel::OnApplyNewLightingData

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1387 · prototype

```
void ULevel::OnApplyNewLightingData(bool bLightingSuccessful)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331353)

Комментарий исходника

```
Called after lighting was built and data gets propagated to this level
 @param	bLightingSuccessful	 Whether lighting build was successful
```

<a id="sym-1294850"></a>

## ULevel::GetLevelScriptBlueprint

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1394 · prototype

```
class:ULevelScriptBlueprint * ULevel::GetLevelScriptBlueprint(bool bDontCreate=false)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331354)

Комментарий исходника

```
Grabs a reference to the level scripting blueprint for this level.  If none exists, it creates a new blueprint

@param	bDontCreate		If true, if no level scripting blueprint is found, none will be created
```

<a id="sym-1294851"></a>

## ULevel::CleanupLevelScriptBlueprint

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1399 · prototype

```
void ULevel::CleanupLevelScriptBlueprint()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331355)

Комментарий исходника

```
Nulls certain references related to the LevelScriptBlueprint. Called by UWorld::CleanupWorld.
```

<a id="sym-1294852"></a>

## ULevel::OnLevelScriptBlueprintChanged

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1404 · prototype

```
void ULevel::OnLevelScriptBlueprintChanged(class ULevelScriptBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331356)

Комментарий исходника

```
Called when the level script blueprint has been successfully changed and compiled.  Handles creating an instance of the blueprint class in LevelScriptActor
```

<a id="sym-1294853"></a>

## ULevel::FixupForPIE

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1409 · prototype

```
void ULevel::FixupForPIE(int32 PIEInstanceID)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331359)

Комментарий исходника

```
Call on a level that was loaded from disk instead of PIE-duplicating, to fixup actor references
```

<a id="sym-1294854"></a>

## ULevel::FixupForPIE

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1410 · prototype

```
void ULevel::FixupForPIE(int32 PIEInstanceID,TFunctionRef<void (int32,FSoftObjectPath &)> CustomFixupFunction)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331358)

<a id="sym-1294855"></a>

## ULevel::HasStaticMeshCompilationPending

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1415 · prototype

```
bool ULevel::HasStaticMeshCompilationPending()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331218)

Комментарий исходника

```
Returns true if the level contains static meshes that have not finished compiling yet.
```

<a id="sym-1294856"></a>

## ULevel::GetStaticNavigableGeometry

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1419 · function

```
TArray<FVector> const * ULevel::GetStaticNavigableGeometry() const
```

Применяет унарный оператор & к StaticNavigableGeometry и возвращает результат.

AST · строки 1419–1419

```
1419 Возвращает &StaticNavigableGeometry
```

<a id="sym-1294857"></a>

## ULevel::IsPersistentLevel

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1424 · prototype

```
bool ULevel::IsPersistentLevel() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331362)

Комментарий исходника

```
Is this the persistent level
```

<a id="sym-1294858"></a>

## ULevel::IsCurrentLevel

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1429 · prototype

```
bool ULevel::IsCurrentLevel() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331363)

Комментарий исходника

```
Is this the current level in the world it is owned by
```

<a id="sym-1294859"></a>

## ULevel::IsInstancedLevel

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1434 · prototype

```
bool ULevel::IsInstancedLevel() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331364)

Комментарий исходника

```
Is this a level instance
```

<a id="sym-1294860"></a>

## ULevel::ApplyWorldOffset

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1443 · prototype

```
void ULevel::ApplyWorldOffset(const FVector & InWorldOffset,bool bWorldShift)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331365)

Комментарий исходника

```
Shift level actors by specified offset
The offset vector will get subtracted from all actors positions and corresponding data structures

@param InWorldOffset	 Vector to shift all actors by
@param bWorldShift	 Whether this call is part of whole world shifting
```

<a id="sym-1294861"></a>

## ULevel::RegisterActorForAutoReceiveInput

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1446 · prototype

```
void ULevel::RegisterActorForAutoReceiveInput(AActor * Actor,const int32 PlayerIndex)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331368)

Комментарий исходника

```
Register an actor that should be added to a player's input stack when they are created
```

<a id="sym-1294862"></a>

## ULevel::PushPendingAutoReceiveInput

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1449 · prototype

```
void ULevel::PushPendingAutoReceiveInput(APlayerController * PC)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331369)

Комментарий исходника

```
Push any pending auto receive input actor's input components on to the player controller's input stack
```

<a id="sym-1294863"></a>

## ULevel::AddAssetUserData

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1452 · prototype

```
void ULevel::AddAssetUserData(UAssetUserData * InUserData)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331370)

Комментарий исходника

```
~ Begin IInterface_AssetUserData Interface
```

<a id="sym-1294864"></a>

## ULevel::RemoveUserDataOfClass

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1453 · prototype

```
void ULevel::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331372)

<a id="sym-1294865"></a>

## ULevel::GetAssetUserDataOfClass

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1454 · prototype

```
UAssetUserData * ULevel::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331371)

<a id="sym-1294866"></a>

## ULevel::GetEstimatedAddToWorldWorkUnitsRemaining

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1458 · prototype

```
int32 ULevel::GetEstimatedAddToWorldWorkUnitsRemaining() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331297)

Комментарий исходника

```
Estimate the amount of AddToWorld work for this level. Used by the adaptive level streaming timeslice (see s.AdaptiveAddToWorld.Enabled)
```

<a id="sym-1294867"></a>

## ULevel::GetEstimatedAddToWorldWorkUnitsTotal

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1460 · prototype

```
int32 ULevel::GetEstimatedAddToWorldWorkUnitsTotal() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331296)

Комментарий исходника

```
Estimate the total amount of AddToWorld work for this level. Used by the adaptive level streaming timeslice (see s.AdaptiveAddToWorld.Enabled)
```

<a id="sym-1294868"></a>

## ULevel::DECLARE_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1463 · prototype

```
ULevel::DECLARE_DELEGATE_ThreeParams(FLevelExternalActorsPathsProviderDelegate,const FString &,const FString &,TArray<FString> &)
```

Явное объявление · строки 1463–1463

```
Объявляет одноадресный делегат. Аргументы объявления — (FLevelExternalActorsPathsProviderDelegate,const FString &,const FString &,TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1294869"></a>

## ULevel::RegisterLevelExternalActorsPathsProvider

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1465 · prototype

```
FDelegateHandle ULevel::RegisterLevelExternalActorsPathsProvider(const FLevelExternalActorsPathsProviderDelegate & Provider)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331312)

Комментарий исходника

```
Registers a level external actor paths provider
```

<a id="sym-1294870"></a>

## ULevel::UnregisterLevelExternalActorsPathsProvider

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1467 · prototype

```
void ULevel::UnregisterLevelExternalActorsPathsProvider(const FDelegateHandle & ProviderDelegateHandle)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331313)

Комментарий исходника

```
Unregisters a level external actor paths provider
```

<a id="sym-1294871"></a>

## ULevel::DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1469 · prototype

```
ULevel::DECLARE_DELEGATE_RetVal_ThreeParams(bool,FLevelMountPointResolverDelegate,const FString &,const UObject *,FString &)
```

Явное объявление · строки 1469–1469

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FLevelMountPointResolverDelegate,const FString &,const UObject *,FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1294872"></a>

## ULevel::RegisterLevelMountPointResolver

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1471 · prototype

```
FDelegateHandle ULevel::RegisterLevelMountPointResolver(const FLevelMountPointResolverDelegate & Resolver)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331315)

Комментарий исходника

```
Registers a level mount point resolver
```

<a id="sym-1294873"></a>

## ULevel::UnregisterLevelMountPointResolver

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1473 · prototype

```
void ULevel::UnregisterLevelMountPointResolver(const FDelegateHandle & ResolverDelegateHandle)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331316)

Комментарий исходника

```
Unregisters a level mount point resolver
```

<a id="sym-1294874"></a>

## ULevel::GetOverrideSpawningLevelMountPointObject

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1475 · function

```
const UObject * ULevel::GetOverrideSpawningLevelMountPointObject()
```

Возвращает результат ULevel::OverrideSpawningLevelMountPointObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1475–1475

```
1475 Возвращает ULevel::OverrideSpawningLevelMountPointObject.Get()
```

<a id="sym-1294875"></a>

## ULevel::RouteActorEndPlayForRemoveFromWorld

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1479 · prototype

```
void ULevel::RouteActorEndPlayForRemoveFromWorld(int32 NumActorsToProcess)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331299)

<a id="sym-1294876"></a>

## ULevel::ResetRouteActorEndPlayForRemoveFromWorld

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1480 · prototype

```
void ULevel::ResetRouteActorEndPlayForRemoveFromWorld()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331300)

<a id="sym-1294877"></a>

## ULevel::IsFinishedRouteActorEndPlayForRemoveFromWorld

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1481 · prototype

```
bool ULevel::IsFinishedRouteActorEndPlayForRemoveFromWorld() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331301)

<a id="sym-1294878"></a>

## ULevel::IncrementalPreRegisterComponents

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1483 · prototype

```
bool ULevel::IncrementalPreRegisterComponents(FRegisterComponentContext & Context)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331207)

<a id="sym-1294879"></a>

## ULevel::IncrementalRegisterComponents

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1484 · prototype

```
bool ULevel::IncrementalRegisterComponents(FRegisterComponentContext & Context)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331209)

<a id="sym-1294880"></a>

## ULevel::IncrementalPreUnregisterComponents

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1485 · prototype

```
bool ULevel::IncrementalPreUnregisterComponents(FUnregisterComponentContext & Context)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331212)

<a id="sym-1294881"></a>

## ULevel::IncrementalRunConstructionScripts

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1487 · prototype

```
bool ULevel::IncrementalRunConstructionScripts(bool bProcessAllActors)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331211)

<a id="sym-1294882"></a>

## ULevel::DeferRunningConstructionScripts

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1506 · prototype

```
bool ULevel::DeferRunningConstructionScripts(AActor * InActor)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331220)

Комментарий исходника

```
Potentially defer the running of an actor's construction script on load
The running will be deferred if the actor's user construction script is non trivial 
and if there are outstanding asset compilation currently running (currently checks against static meshes)
@param InActor The actor to check
@return true if the running of the construction script was deferred
```

<a id="sym-1294883"></a>

## ULevel::RepairLevelScript

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1509 · prototype

```
void ULevel::RepairLevelScript()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331374)

Комментарий исходника

```
Attempts to detect and fix any issues with the level script blueprint and associated objects
```

<a id="sym-1294884"></a>

## ULevel::FixupActorFolders

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1512 · prototype

```
void ULevel::FixupActorFolders()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331273)

Комментарий исходника

```
Prepares/fixes actor folder objects once level is fully loaded.
```

<a id="sym-1294885"></a>

## ULevel::AddActorFolder

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1514 · prototype

```
void ULevel::AddActorFolder(UActorFolder * InActorFolder)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331269)

<a id="sym-1294886"></a>

## ULevel::RemoveActorFolder

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1515 · prototype

```
void ULevel::RemoveActorFolder(UActorFolder * InActorFolder)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331270)

<a id="sym-1294887"></a>

## ULevel::OnFolderMarkAsDeleted

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1516 · prototype

```
void ULevel::OnFolderMarkAsDeleted(UActorFolder * InActorFolder)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331271)

<a id="sym-1294888"></a>

## ULevel::OnFolderLabelChanged

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1517 · prototype

```
void ULevel::OnFolderLabelChanged(UActorFolder * InActorFolder,const FString & InOldFolderLabel)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331272)

<a id="sym-1294889"></a>

## ULevel::SetUseActorFoldersInternal

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1520 · prototype

```
void ULevel::SetUseActorFoldersInternal(bool bInEnabled)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331333)

Комментарий исходника

```
Sets the level to use or not the actor folder objects feature.
```

<a id="sym-1294890"></a>

## ULevel::GetDeletedAndUnreferencedActorFolders

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1523 · prototype

```
TSet<FGuid> ULevel::GetDeletedAndUnreferencedActorFolders() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331336)

Комментарий исходника

```
Returns unreferenced actor folders that are marked as deleted.
```

<a id="sym-1294891"></a>

## ULevel::RegenerateLevelScriptActor

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1534 · prototype

```
void ULevel::RegenerateLevelScriptActor()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331375)

Комментарий исходника

```
Replace the existing LSA (if set) by spawning a new one based on this level's script blueprint
```

<a id="sym-1294892"></a>

## ULevel::RemoveExtraLevelScriptActors

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1537 · prototype

```
void ULevel::RemoveExtraLevelScriptActors()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331376)

Комментарий исходника

```
Find and destroy any extra LSAs, as they will cause duplicated level script operations
```

<a id="sym-1294893"></a>

## ULevel::OnMultipleLSAsPopupClicked

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1541 · prototype

```
void ULevel::OnMultipleLSAsPopupClicked()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331377)

<a id="sym-1294894"></a>

## ULevel::OnMultipleLSAsPopupDismissed

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1542 · prototype

```
void ULevel::OnMultipleLSAsPopupDismissed()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331378)

<a id="sym-1294895"></a>

## ULevel::GetCookPackageName

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1545 · prototype

```
FName ULevel::GetCookPackageName() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331232)

Комментарий исходника

```
Returns the optional cook package name (used by FUpdateLevelVisibilityLevelInfo)
```

<a id="sym-1294896"></a>

## FLevelRemoveFromWorldAccessor::RouteActorEndPlayForRemoveFromWorld

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1555 · function

```
void FLevelRemoveFromWorldAccessor::RouteActorEndPlayForRemoveFromWorld(ULevel * InLevel,int32 InNumActorsToProcess)
```

Передаёт управление InLevel->RouteActorEndPlayForRemoveFromWorld с аргументами InNumActorsToProcess. Сам вызов записан как отдельная инструкция.

AST · строки 1555–1558

```
1557 Вызывает InLevel->RouteActorEndPlayForRemoveFromWorld(InNumActorsToProcess)
```

<a id="sym-1294897"></a>

## FLevelRemoveFromWorldAccessor::ResetRouteActorEndPlayForRemoveFromWorld

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1560 · function

```
void FLevelRemoveFromWorldAccessor::ResetRouteActorEndPlayForRemoveFromWorld(ULevel * InLevel)
```

Передаёт управление InLevel->ResetRouteActorEndPlayForRemoveFromWorld без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1560–1563

```
1562 Вызывает InLevel->ResetRouteActorEndPlayForRemoveFromWorld()
```

<a id="sym-1294898"></a>

## FLevelRemoveFromWorldAccessor::IsFinishedRouteActorEndPlayForRemoveFromWorld

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1565 · function

```
bool FLevelRemoveFromWorldAccessor::IsFinishedRouteActorEndPlayForRemoveFromWorld(ULevel * InLevel)
```

Возвращает результат InLevel->IsFinishedRouteActorEndPlayForRemoveFromWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1565–1568

```
1567 Возвращает InLevel->IsFinishedRouteActorEndPlayForRemoveFromWorld()
```

<a id="sym-1294899"></a>

## FLevelRegistrationAccessor::OnPreRegisterComponent

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1577 · function

```
void FLevelRegistrationAccessor::OnPreRegisterComponent(ULevel * InLevel,UActorComponent * InComponent)
```

Передаёт управление InLevel->OnPreRegisterComponent с аргументами InComponent. Сам вызов записан как отдельная инструкция.

AST · строки 1577–1580

```
1579 Вызывает InLevel->OnPreRegisterComponent(InComponent)
```

<a id="sym-1294900"></a>

## FLevelRegistrationAccessor::OnPreRegisteredComponent

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1582 · function

```
void FLevelRegistrationAccessor::OnPreRegisteredComponent(ULevel * InLevel,UActorComponent * InComponent)
```

Передаёт управление InLevel->OnPreRegisteredComponent с аргументами InComponent. Сам вызов записан как отдельная инструкция.

AST · строки 1582–1585

```
1584 Вызывает InLevel->OnPreRegisteredComponent(InComponent)
```

<a id="sym-1294901"></a>

## FLevelRegistrationAccessor::OnRemovedPreRegisteringComponent

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1587 · function

```
void FLevelRegistrationAccessor::OnRemovedPreRegisteringComponent(ULevel * InLevel,UActorComponent * InComponent)
```

Передаёт управление InLevel->OnRemovedPreRegisteringComponent с аргументами InComponent. Сам вызов записан как отдельная инструкция.

AST · строки 1587–1590

```
1589 Вызывает InLevel->OnRemovedPreRegisteringComponent(InComponent)
```

<a id="sym-1294902"></a>

## FLevelRegistrationAccessor::HasPreRegisteringComponents

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1592 · function

```
bool FLevelRegistrationAccessor::HasPreRegisteringComponents(const ULevel * InLevel)
```

Возвращает результат InLevel->HasPreRegisteringComponents без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1592–1595

```
1594 Возвращает InLevel->HasPreRegisteringComponents()
```

<a id="sym-1294903"></a>

## FLevelRegistrationAccessor::OnPreUnregisterComponent

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1597 · function

```
void FLevelRegistrationAccessor::OnPreUnregisterComponent(ULevel * InLevel,UActorComponent * InComponent)
```

Передаёт управление InLevel->OnPreUnregisterComponent с аргументами InComponent. Сам вызов записан как отдельная инструкция.

AST · строки 1597–1600

```
1599 Вызывает InLevel->OnPreUnregisterComponent(InComponent)
```

<a id="sym-1294904"></a>

## FLevelRegistrationAccessor::OnPreUnregisteredComponent

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1602 · function

```
void FLevelRegistrationAccessor::OnPreUnregisteredComponent(ULevel * InLevel,UActorComponent * InComponent)
```

Передаёт управление InLevel->OnPreUnregisteredComponent с аргументами InComponent. Сам вызов записан как отдельная инструкция.

AST · строки 1602–1605

```
1604 Вызывает InLevel->OnPreUnregisteredComponent(InComponent)
```

<a id="sym-1294905"></a>

## FLevelRegistrationAccessor::OnRemovedPreUnregisteringComponent

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1607 · function

```
void FLevelRegistrationAccessor::OnRemovedPreUnregisteringComponent(ULevel * InLevel,UActorComponent * InComponent)
```

Передаёт управление InLevel->OnRemovedPreUnregisteringComponent с аргументами InComponent. Сам вызов записан как отдельная инструкция.

AST · строки 1607–1610

```
1609 Вызывает InLevel->OnRemovedPreUnregisteringComponent(InComponent)
```

<a id="sym-1294906"></a>

## FLevelRegistrationAccessor::HasPreUnregisteringComponents

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1612 · function

```
bool FLevelRegistrationAccessor::HasPreUnregisteringComponents(const ULevel * InLevel)
```

Возвращает результат InLevel->HasPreUnregisteringComponents без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1612–1615

```
1614 Возвращает InLevel->HasPreUnregisteringComponents()
```

<a id="sym-1294907"></a>

## FLevelPendingVisibilityStateAccessor::SetPendingVisibilityState

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1625 · function

```
void FLevelPendingVisibilityStateAccessor::SetPendingVisibilityState(ULevel * InLevel,ELevelPendingVisibilityState InState)
```

Выполняет присваивание InLevel->PendingVisibilityState из InState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1625–1628

```
1627 Записывает в InLevel->PendingVisibilityState значение InState
```

<a id="sym-1294908"></a>

## FScopedOverrideSpawningLevelMountPointObject::FScopedOverrideSpawningLevelMountPointObject

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1636 · function

```
FScopedOverrideSpawningLevelMountPointObject::FScopedOverrideSpawningLevelMountPointObject(const UObject * InObject)
```

AST · строки 1636–1640

```
1638 Записывает в PreviousValue значение ULevel::OverrideSpawningLevelMountPointObject
1639 Записывает в ULevel::OverrideSpawningLevelMountPointObject значение InObject
```

<a id="sym-1294909"></a>

## FScopedOverrideSpawningLevelMountPointObject::~FScopedOverrideSpawningLevelMountPointObject

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1641 · function

```
FScopedOverrideSpawningLevelMountPointObject::~FScopedOverrideSpawningLevelMountPointObject()
```

Выполняет присваивание ULevel::OverrideSpawningLevelMountPointObject из PreviousValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1641–1644

```
1643 Записывает в ULevel::OverrideSpawningLevelMountPointObject значение PreviousValue
```

<a id="sym-1294910"></a>

## FSetWorldPartitionRuntimeCell::FSetWorldPartitionRuntimeCell

Source/Runtime/Engine/Classes/Engine/Level.h, строка 1652 · function

```
FSetWorldPartitionRuntimeCell::FSetWorldPartitionRuntimeCell(ULevel * InLevel,const FSoftObjectPath & InWorldPartitionRuntimeCell)
```

Выполняет присваивание InLevel->WorldPartitionRuntimeCell из InWorldPartitionRuntimeCell. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1652–1655

```
1654 Записывает в InLevel->WorldPartitionRuntimeCell значение InWorldPartitionRuntimeCell
```

<a id="sym-1294911"></a>

## ULevelActorContainer::CreateCluster

Source/Runtime/Engine/Classes/Engine/LevelActorContainer.h, строка 29 · prototype

```
void ULevelActorContainer::CreateCluster()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331418)

<a id="sym-1294912"></a>

## ULevelActorContainer::OnClusterMarkedAsPendingKill

Source/Runtime/Engine/Classes/Engine/LevelActorContainer.h, строка 30 · prototype

```
void ULevelActorContainer::OnClusterMarkedAsPendingKill()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331419)

<a id="sym-1294913"></a>

## ALevelBounds::ALevelBounds

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 24 · prototype

```
ALevelBounds::ALevelBounds(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331420)

<a id="sym-1294914"></a>

## ALevelBounds::PostLoad

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 35 · prototype

```
void ALevelBounds::PostLoad()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331421)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1294915"></a>

## ALevelBounds::GetComponentsBoundingBox

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 39 · prototype

```
FBox ALevelBounds::GetComponentsBoundingBox(bool bNonColliding=false,bool bIncludeFromChildActors=false) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331422)

Комментарий исходника

```
~ Begin AActor Interface.
```

<a id="sym-1294916"></a>

## ALevelBounds::IsLevelBoundsRelevant

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 40 · function

```
bool ALevelBounds::IsLevelBoundsRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–40

```
40 Возвращает false
```

<a id="sym-1294917"></a>

## ALevelBounds::CalculateLevelBounds

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 44 · prototype

```
FBox ALevelBounds::CalculateLevelBounds(const ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331423)

Комментарий исходника

```
@return Bounding box which includes all relevant actors bounding boxes belonging to specified level
```

<a id="sym-1294918"></a>

## ALevelBounds::PostEditUndo

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 47 · prototype

```
void ALevelBounds::PostEditUndo()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331424)

<a id="sym-1294919"></a>

## ALevelBounds::PostEditMove

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 48 · prototype

```
void ALevelBounds::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331425)

<a id="sym-1294920"></a>

## ALevelBounds::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 49 · prototype

```
void ALevelBounds::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331426)

<a id="sym-1294921"></a>

## ALevelBounds::PostRegisterAllComponents

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 50 · prototype

```
void ALevelBounds::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331427)

<a id="sym-1294922"></a>

## ALevelBounds::PostUnregisterAllComponents

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 51 · prototype

```
void ALevelBounds::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331428)

<a id="sym-1294923"></a>

## ALevelBounds::MarkLevelBoundsDirty

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 54 · prototype

```
void ALevelBounds::MarkLevelBoundsDirty()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331434)

Комментарий исходника

```
Marks level bounds as dirty so they will be recalculated on next tick
```

<a id="sym-1294924"></a>

## ALevelBounds::IsUsingDefaultBounds

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 57 · prototype

```
bool ALevelBounds::IsUsingDefaultBounds() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331435)

Комментарий исходника

```
@return True if there were no actors contributing to bounds and we are currently using the default bounds
```

<a id="sym-1294925"></a>

## ALevelBounds::UpdateLevelBoundsImmediately

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 60 · prototype

```
void ALevelBounds::UpdateLevelBoundsImmediately()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331436)

Комментарий исходника

```
Update level bounds immediately so the bounds are accurate when returning. Use only when needed because updating the bounds is slow
```

<a id="sym-1294926"></a>

## ALevelBounds::CanChangeIsSpatiallyLoadedFlag

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 62 · function

```
bool ALevelBounds::CanChangeIsSpatiallyLoadedFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–62

```
62 Возвращает false
```

<a id="sym-1294927"></a>

## ALevelBounds::Tick

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 66 · prototype

```
void ALevelBounds::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331429)

Комментарий исходника

```
FTickableGameObject interface, this ticks only in the editor regardless of viewport 'Realtime' option
```

<a id="sym-1294928"></a>

## ALevelBounds::GetTickableGameObjectWorld

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 67 · function

```
UWorld * ALevelBounds::GetTickableGameObjectWorld() const
```

Возвращает результат GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает GetWorld()
```

<a id="sym-1294929"></a>

## ALevelBounds::GetStatId

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 68 · prototype

```
TStatId ALevelBounds::GetStatId() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331430)

<a id="sym-1294930"></a>

## ALevelBounds::IsTickable

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 69 · prototype

```
bool ALevelBounds::IsTickable() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331431)

<a id="sym-1294931"></a>

## ALevelBounds::IsTickableInEditor

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 70 · prototype

```
bool ALevelBounds::IsTickableInEditor() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331432)

<a id="sym-1294932"></a>

## ALevelBounds::UpdateLevelBounds

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 73 · prototype

```
void ALevelBounds::UpdateLevelBounds()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331433)

Комментарий исходника

```
Updates this actor bounding box by summing all level actors bounding boxes
```

<a id="sym-1294933"></a>

## ALevelBounds::BroadcastLevelBoundsUpdated

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 76 · prototype

```
void ALevelBounds::BroadcastLevelBoundsUpdated()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331439)

Комментарий исходника

```
Broadcasts LevelBoundsActorUpdatedEvent in case this actor acts as a level bounds
```

<a id="sym-1294934"></a>

## ALevelBounds::OnLevelActorMoved

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 79 · prototype

```
void ALevelBounds::OnLevelActorMoved(AActor * InActor)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331437)

Комментарий исходника

```
Called whenever any actor moved
```

<a id="sym-1294935"></a>

## ALevelBounds::OnLevelActorAddedRemoved

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 82 · prototype

```
void ALevelBounds::OnLevelActorAddedRemoved(AActor * InActor)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331438)

Комментарий исходника

```
Called whenever any actor added or removed
```

<a id="sym-1294936"></a>

## ALevelBounds::SubscribeToUpdateEvents

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 85 · prototype

```
void ALevelBounds::SubscribeToUpdateEvents()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331440)

Комментарий исходника

```
Subscribes for actors transformation events
```

<a id="sym-1294937"></a>

## ALevelBounds::UnsubscribeFromUpdateEvents

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 88 · prototype

```
void ALevelBounds::UnsubscribeFromUpdateEvents()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331441)

Комментарий исходника

```
Unsubscribes from actors transformation events
```

<a id="sym-1294938"></a>

## ALevelBounds::ActorTypeIsMainWorldOnly

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 102 · function

```
bool ALevelBounds::ActorTypeIsMainWorldOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 102–102

```
102 Возвращает true
```

<a id="sym-1294939"></a>

## ALevelBounds::Tick

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 106 · function

```
void ALevelBounds::Tick(float DeltaTime)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-1294940"></a>

## ALevelBounds::GetStatId

Source/Runtime/Engine/Classes/Engine/LevelBounds.h, строка 107 · function

```
TStatId ALevelBounds::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает TStatId()
```

<a id="sym-1294941"></a>

## ALevelScriptActor::RemoteEvent

Source/Runtime/Engine/Classes/Engine/LevelScriptActor.h, строка 33 · prototype

```
bool ALevelScriptActor::RemoteEvent(FName EventName)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331914)

Комментарий исходника

```
Tries to find an event named "EventName" on all other levels, and calls it
```

<a id="sym-1294942"></a>

## ALevelScriptActor::SetCinematicMode

Source/Runtime/Engine/Classes/Engine/LevelScriptActor.h, строка 45 · prototype

```
void ALevelScriptActor::SetCinematicMode(bool bCinematicMode,bool bHidePlayer=true,bool bAffectsHUD=true,bool bAffectsMovement=false,bool bAffectsTurning=false)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331915)

Комментарий исходника

```
Sets the cinematic mode on all PlayerControllers

@param	bInCinematicMode	specify true if the player is entering cinematic mode; false if the player is leaving cinematic mode.
@param	bHidePlayer			specify true to hide the player's pawn (only relevant if bInCinematicMode is true)
@param	bAffectsHUD			specify true if we should show/hide the HUD to match the value of bCinematicMode
@param	bAffectsMovement	specify true to disable movement in cinematic mode, enable it when leaving
@param	bAffectsTurning		specify true to disable turning in cinematic mode or enable it when leaving
```

<a id="sym-1294943"></a>

## ALevelScriptActor::LevelReset

Source/Runtime/Engine/Classes/Engine/LevelScriptActor.h, строка 50 · prototype

```
void ALevelScriptActor::LevelReset()
```

Явное объявление · строки 50–50

```
50 Объявляет событие ALevelScriptActor::LevelReset для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1294944"></a>

## ALevelScriptActor::WorldOriginLocationChanged

Source/Runtime/Engine/Classes/Engine/LevelScriptActor.h, строка 59 · prototype

```
void ALevelScriptActor::WorldOriginLocationChanged(FIntVector OldOriginLocation,FIntVector NewOriginLocation)
```

Явное объявление · строки 59–59

```
59 Объявляет событие ALevelScriptActor::WorldOriginLocationChanged для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1294945"></a>

## ALevelScriptActor::PreInitializeComponents

Source/Runtime/Engine/Classes/Engine/LevelScriptActor.h, строка 62 · prototype

```
void ALevelScriptActor::PreInitializeComponents()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331913)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1294946"></a>

## ALevelScriptActor::EnableInput

Source/Runtime/Engine/Classes/Engine/LevelScriptActor.h, строка 66 · prototype

```
void ALevelScriptActor::EnableInput(class APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331916)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1294947"></a>

## ALevelScriptActor::DisableInput

Source/Runtime/Engine/Classes/Engine/LevelScriptActor.h, строка 67 · prototype

```
void ALevelScriptActor::DisableInput(class APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331917)

<a id="sym-1294948"></a>

## ALevelScriptActor::SupportsExternalPackaging

Source/Runtime/Engine/Classes/Engine/LevelScriptActor.h, строка 70 · function

```
bool ALevelScriptActor::SupportsExternalPackaging() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–70

```
70 Возвращает false
```

<a id="sym-1294949"></a>

## ALevelScriptActor::FindSiblingLevelScriptActors

Source/Runtime/Engine/Classes/Engine/LevelScriptActor.h, строка 73 · prototype

```
TArray<ALevelScriptActor * > ALevelScriptActor::FindSiblingLevelScriptActors() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331918)

Комментарий исходника

```
Utility function for finding a map corruption issue that can cause duplicate level scripting events
```

<a id="sym-1294950"></a>

## ALevelScriptActor::InputEnabled

Source/Runtime/Engine/Classes/Engine/LevelScriptActor.h, строка 77 · function

```
bool ALevelScriptActor::InputEnabled() const
```

AST · строки 77–77

```
77 Возвращает bInputEnabled
```

<a id="sym-1294951"></a>

## ULevelScriptBlueprint::GetLevel

Source/Runtime/Engine/Classes/Engine/LevelScriptBlueprint.h, строка 35 · function

```
ULevel * ULevelScriptBlueprint::GetLevel() const
```

AST · строки 35–38

```
37 Возвращает Cast<ULevel>(GetOuter())
```

<a id="sym-1294952"></a>

## ULevelScriptBlueprint::GetFriendlyName

Source/Runtime/Engine/Classes/Engine/LevelScriptBlueprint.h, строка 41 · prototype

```
FString ULevelScriptBlueprint::GetFriendlyName() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331920)

Комментарий исходника

```
~ Begin UBlueprint Interface
```

<a id="sym-1294953"></a>

## ULevelScriptBlueprint::CreateLevelScriptNameFromLevel

Source/Runtime/Engine/Classes/Engine/LevelScriptBlueprint.h, строка 45 · prototype

```
FString ULevelScriptBlueprint::CreateLevelScriptNameFromLevel(const class ULevel * Level)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331921)

Комментарий исходника

```
Generate a name for a level script blueprint from the current level
```

<a id="sym-1294954"></a>

## FNetLevelVisibilityState::InvalidateClientPendingRequest

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 43 · function

```
void FNetLevelVisibilityState::InvalidateClientPendingRequest()
```

AST · строки 43–47

```
45 Записывает в bHasClientPendingRequest значение false
46 Вызывает PendingRequestType.Reset()
```

<a id="sym-1294955"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 50 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLevelStreaming,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1294956"></a>

## FStreamLevelAction::FStreamLevelAction

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 64 · prototype

```
FStreamLevelAction::FStreamLevelAction(bool bIsLoading,const FName & InLevelName,bool bIsMakeVisibleAfterLoad,bool bShouldBlock,const FLatentActionInfo & InLatentInfo,UWorld * World)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331932)

<a id="sym-1294957"></a>

## FStreamLevelAction::MakeSafeLevelName

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 71 · prototype

```
FString FStreamLevelAction::MakeSafeLevelName(const FName & InLevelName,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331936)

Комментарий исходника

```
Given a level name, returns level name that will work with Play on Editor or Play on Console

@param	InLevelName		Raw level name (no UEDPIE or UED<console> prefix)
```

<a id="sym-1294958"></a>

## FStreamLevelAction::FindAndCacheLevelStreamingObject

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 79 · prototype

```
ULevelStreaming * FStreamLevelAction::FindAndCacheLevelStreamingObject(const FName LevelName,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331935)

Комментарий исходника

```
Helper function to potentially find a level streaming object by name and cache the result

@param	LevelName							Name of level to search streaming object for in case Level is NULL
@return	level streaming object or NULL if none was found
```

<a id="sym-1294959"></a>

## FStreamLevelAction::ActivateLevel

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 86 · prototype

```
void FStreamLevelAction::ActivateLevel(ULevelStreaming * LevelStreamingObject)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331937)

Комментарий исходника

```
Handles "Activated" for single ULevelStreaming object.

@param	LevelStreamingObject	LevelStreaming object to handle "Activated" for.
```

<a id="sym-1294960"></a>

## FStreamLevelAction::UpdateLevel

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 94 · prototype

```
bool FStreamLevelAction::UpdateLevel(ULevelStreaming * LevelStreamingObject)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331938)

Комментарий исходника

```
Handles "UpdateOp" for single ULevelStreaming object.

@param	LevelStreamingObject	LevelStreaming object to handle "UpdateOp" for.

@return true if operation has completed, false if still in progress
```

<a id="sym-1294961"></a>

## FStreamLevelAction::UpdateOperation

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 96 · prototype

```
void FStreamLevelAction::UpdateOperation(FLatentResponse & Response)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331933)

<a id="sym-1294962"></a>

## FStreamLevelAction::GetDescription

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 100 · prototype

```
FString FStreamLevelAction::GetDescription() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331934)

Комментарий исходника

```
Returns a human readable description of the latent operation's current state
```

<a id="sym-1294963"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 107 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FLevelStreamingLoadedStatus)
```

Явное объявление · строки 107–107

```
Объявляет многоадресный делегат. Аргументы объявления — (FLevelStreamingLoadedStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1294964"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 108 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FLevelStreamingVisibilityStatus)
```

Явное объявление · строки 108–108

```
Объявляет многоадресный делегат. Аргументы объявления — (FLevelStreamingVisibilityStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1294965"></a>

## EnumToString

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 121 · prototype

```
const TCHAR * EnumToString(ELevelStreamingState InState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1294966"></a>

## EnumToString

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 130 · prototype

```
const TCHAR * EnumToString(ELevelStreamingTargetState InTargetState)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331968)

<a id="sym-1294967"></a>

## ULevelStreaming::EnumToString

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 155 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const TCHAR * ULevelStreaming::EnumToString(ECurrentState InCurrentState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1294968"></a>

## operator ==

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 156 · function

```
bool operator ==(ELevelStreamingState A,ECurrentState B)
```

AST · строки 156–159

```
158 Возвращает A == (ELevelStreamingState)B
```

<a id="sym-1294969"></a>

## operator ==

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 160 · function

```
bool operator ==(ECurrentState A,ELevelStreamingState B)
```

AST · строки 160–163

```
162 Возвращает (ELevelStreamingState)A == (ELevelStreamingState)B
```

<a id="sym-1294970"></a>

## operator !=

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 164 · function

```
bool operator !=(ELevelStreamingState A,ECurrentState B)
```

AST · строки 164–167

```
166 Возвращает A != (ELevelStreamingState)B
```

<a id="sym-1294971"></a>

## operator !=

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 168 · function

```
bool operator !=(ECurrentState A,ELevelStreamingState B)
```

AST · строки 168–171

```
170 Возвращает (ELevelStreamingState)A != (ELevelStreamingState)B
```

<a id="sym-1294972"></a>

## ULevelStreaming::FindStreamingLevel

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 174 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS ULevelStreaming * ULevelStreaming::FindStreamingLevel(const ULevel * Level)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331974)

<a id="sym-1294973"></a>

## ULevelStreaming::RemoveLevelAnnotation

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 175 · prototype

```
void ULevelStreaming::RemoveLevelAnnotation(const ULevel * Level)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331973)

<a id="sym-1294974"></a>

## ULevelStreaming::FLevelAnnotation::FLevelAnnotation

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 180 · function

```
ULevelStreaming::FLevelAnnotation::FLevelAnnotation()
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-1294975"></a>

## ULevelStreaming::FLevelAnnotation::FLevelAnnotation

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 181 · function

```
ULevelStreaming::FLevelAnnotation::FLevelAnnotation(ULevelStreaming * InLevelStreaming)
```

AST · строки 181–181

```
181 Инициализирует — : LevelStreaming(InLevelStreaming)
181 Пустое тело функции.
```

<a id="sym-1294976"></a>

## ULevelStreaming::FLevelAnnotation::IsDefault

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 183 · function

```
bool ULevelStreaming::FLevelAnnotation::IsDefault()
```

Возвращает результат применения оператора ! к LevelStreaming.

AST · строки 183–186

```
185 Возвращает !LevelStreaming
```

<a id="sym-1294977"></a>

## ULevelStreaming::PostLoad

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 354 · prototype

```
void ULevelStreaming::PostLoad()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331942)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1294978"></a>

## ULevelStreaming::Serialize

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 355 · prototype

```
void ULevelStreaming::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331946)

<a id="sym-1294979"></a>

## ULevelStreaming::GetWorldPartitionCell

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 356 · function

```
const IWorldPartitionCell * ULevelStreaming::GetWorldPartitionCell() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 356–356

```
356 Возвращает nullptr
```

<a id="sym-1294980"></a>

## ULevelStreaming::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 358 · prototype

```
void ULevelStreaming::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332005)

<a id="sym-1294981"></a>

## ULevelStreaming::RemoveStreamingVolumeDuplicates

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 361 · prototype

```
void ULevelStreaming::RemoveStreamingVolumeDuplicates()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332006)

Комментарий исходника

```
Remove duplicates in EditorStreamingVolumes list
```

<a id="sym-1294982"></a>

## ULevelStreaming::GetCurrentState

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 368 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS ECurrentState ULevelStreaming::GetCurrentState() const
```

AST · строки 368–368

```
368 Возвращает (ECurrentState)GetLevelStreamingState()
```

<a id="sym-1294983"></a>

## ULevelStreaming::GetLevelStreamingState

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 371 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS ELevelStreamingState ULevelStreaming::GetLevelStreamingState() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331949)

<a id="sym-1294984"></a>

## ULevelStreaming::SetCurrentState

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 375 · prototype

```
void ULevelStreaming::SetCurrentState(ELevelStreamingState NewState)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331950)

Комментарий исходника

```
Updates the current state of the streaming level and notifies any observers.
```

<a id="sym-1294985"></a>

## ULevelStreaming::RequestVisibilityChange

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 381 · prototype

```
bool ULevelStreaming::RequestVisibilityChange(bool bVisible)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331957)

Комментарий исходника

```
Prepare the transition to the new state.
@return true if the state change can be performed, false otherwise.
```

<a id="sym-1294986"></a>

## ULevelStreaming::CanMakeVisible

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 384 · prototype

```
bool ULevelStreaming::CanMakeVisible()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331959)

Комментарий исходника

```
Returns whether the streaming level can make visible (can call AddToWorld).
```

<a id="sym-1294987"></a>

## ULevelStreaming::CanMakeInvisible

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 387 · prototype

```
bool ULevelStreaming::CanMakeInvisible()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331958)

Комментарий исходника

```
Returns whether the streaming level can make invisible (can call RemoveFromWorld).
```

<a id="sym-1294988"></a>

## ULevelStreaming::ShouldClientUseMakingInvisibleTransactionRequest

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 392 · prototype

```
bool ULevelStreaming::ShouldClientUseMakingInvisibleTransactionRequest() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331926)

Комментарий исходника

```
If true client will wait for acknowledgment from server before making streaming levels invisible
```

<a id="sym-1294989"></a>

## ULevelStreaming::ShouldClientUseMakingVisibleTransactionRequest

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 394 · prototype

```
bool ULevelStreaming::ShouldClientUseMakingVisibleTransactionRequest() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331927)

Комментарий исходника

```
If true client will wait for acknowledgment from server before making streaming levels visible
```

<a id="sym-1294990"></a>

## ULevelStreaming::ShouldWaitForServerAckBeforeChangingVisibilityState

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 396 · prototype

```
bool ULevelStreaming::ShouldWaitForServerAckBeforeChangingVisibilityState(ENetLevelVisibilityRequest InRequestType)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331956)

Комментарий исходника

```
Returns whether the streaming level should wait for the server ack before changing its visibility.
```

<a id="sym-1294991"></a>

## ULevelStreaming::AckNetVisibilityTransaction

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 398 · prototype

```
void ULevelStreaming::AckNetVisibilityTransaction(FNetLevelVisibilityTransactionId AckedClientTransactionId,bool bClientAckCanMakeVisible)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331962)

Комментарий исходника

```
Ack a client instigated visibility/streaming transaction
```

<a id="sym-1294992"></a>

## ULevelStreaming::DetermineTargetState

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 401 · prototype

```
ELevelStreamingTargetState ULevelStreaming::DetermineTargetState() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331952)

Комментарий исходника

```
Determine what the streaming level's target state should be.
```

<a id="sym-1294993"></a>

## ULevelStreaming::UpdateTargetState

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 404 · prototype

```
bool ULevelStreaming::UpdateTargetState()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331951)

Комментарий исходника

```
Determines a new target state, fires delegates, returns true if the level should continue to be considered for streaming.
```

<a id="sym-1294994"></a>

## ULevelStreaming::UpdateStreamingState

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 407 · prototype

```
void ULevelStreaming::UpdateStreamingState(bool & bOutUpdateAgain,bool & bOutRedetermineTarget,const TOptional<const UE::FTimeout> & InExternalTimeout)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331963)

Комментарий исходника

```
Update the load process of the streaming level. Out parameters instruct calling code how to proceed.
```

<a id="sym-1294995"></a>

## ULevelStreaming::OnLevelAdded

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 410 · prototype

```
void ULevelStreaming::OnLevelAdded()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331947)

Комментарий исходника

```
Update internal variables when the level is added from the streaming levels array
```

<a id="sym-1294996"></a>

## ULevelStreaming::OnLevelRemoved

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 413 · prototype

```
void ULevelStreaming::OnLevelRemoved()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331948)

Комментарий исходника

```
Update internal variables when the level is removed from the streaming levels array
```

<a id="sym-1294997"></a>

## ULevelStreaming::IsDesiredLevelLoaded

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 416 · prototype

```
bool ULevelStreaming::IsDesiredLevelLoaded() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331977)

Комментарий исходника

```
Internal function for checking if the desired level is the currently loaded level
```

<a id="sym-1294998"></a>

## ULevelStreaming::BeginClientNetVisibilityRequest

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 421 · prototype

```
void ULevelStreaming::BeginClientNetVisibilityRequest(bool bInShouldBeVisible)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331961)

Комментарий исходника

```
Begin a client instigated NetVisibility request
```

<a id="sym-1294999"></a>

## ULevelStreaming::IsWaitingForNetVisibilityTransactionAck

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 424 · prototype

```
bool ULevelStreaming::IsWaitingForNetVisibilityTransactionAck(ENetLevelVisibilityRequest InRequestType=ENetLevelVisibilityRequest::MakingInvisible) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331954)

Комментарий исходника

```
Check if we are waiting for a making visible or invisible streaming transaction
```

<a id="sym-1295000"></a>

## ULevelStreaming::UpdateNetVisibilityTransactionState

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 427 · prototype

```
void ULevelStreaming::UpdateNetVisibilityTransactionState(bool bInShouldBeVisible,FNetLevelVisibilityTransactionId TransactionId)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331960)

Комментарий исходника

```
Set the current state of the current visibility/streaming transaction
```


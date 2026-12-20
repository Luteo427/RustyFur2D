# Записи 899001–900000

[По модулям](README.md) · [Предыдущий том](symbols-0899.md) · [Следующий том](symbols-0901.md)

<a id="sym-899001"></a>

## FWebSocketMessageHandler::OnFieldRenamed

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 123 · prototype

```
void FWebSocketMessageHandler::OnFieldRenamed(URemoteControlPreset * Owner,FName OldFieldLabel,FName NewFieldLabel)
```

[Разбор связанной реализации](symbols-0899.md#sym-898935)

<a id="sym-899002"></a>

## FWebSocketMessageHandler::OnMetadataModified

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 124 · prototype

```
void FWebSocketMessageHandler::OnMetadataModified(URemoteControlPreset * Owner)
```

[Разбор связанной реализации](symbols-0899.md#sym-898936)

<a id="sym-899003"></a>

## FWebSocketMessageHandler::OnActorPropertyChanged

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 125 · prototype

```
void FWebSocketMessageHandler::OnActorPropertyChanged(URemoteControlPreset * Owner,FRemoteControlActor & Actor,UObject * ModifiedObject,FProperty * ModifiedProperty)
```

[Разбор связанной реализации](symbols-0899.md#sym-898937)

<a id="sym-899004"></a>

## FWebSocketMessageHandler::OnEntitiesModified

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 126 · prototype

```
void FWebSocketMessageHandler::OnEntitiesModified(URemoteControlPreset * Owner,const TSet<FGuid> & ModifiedEntities)
```

[Разбор связанной реализации](symbols-0899.md#sym-898938)

<a id="sym-899005"></a>

## FWebSocketMessageHandler::OnLayoutModified

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 127 · prototype

```
void FWebSocketMessageHandler::OnLayoutModified(URemoteControlPreset * Owner)
```

[Разбор связанной реализации](symbols-0899.md#sym-898939)

<a id="sym-899006"></a>

## FWebSocketMessageHandler::OnControllerAdded

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 130 · prototype

```
void FWebSocketMessageHandler::OnControllerAdded(URemoteControlPreset * Owner,FName NewControllerName,const FGuid & EntityId)
```

[Разбор связанной реализации](symbols-0899.md#sym-898942)

Комментарий исходника

```
Logic callbacks
```

<a id="sym-899007"></a>

## FWebSocketMessageHandler::OnControllerRemoved

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 131 · prototype

```
void FWebSocketMessageHandler::OnControllerRemoved(URemoteControlPreset * Owner,const FGuid & EntityId)
```

[Разбор связанной реализации](symbols-0899.md#sym-898943)

<a id="sym-899008"></a>

## FWebSocketMessageHandler::OnControllerRenamed

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 132 · prototype

```
void FWebSocketMessageHandler::OnControllerRenamed(URemoteControlPreset * Owner,FName OldControllerLabel,FName NewControllerLabel)
```

[Разбор связанной реализации](symbols-0899.md#sym-898944)

<a id="sym-899009"></a>

## FWebSocketMessageHandler::OnControllerModified

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 133 · prototype

```
void FWebSocketMessageHandler::OnControllerModified(URemoteControlPreset * Owner,const TSet<FGuid> & ModifiedControllerIds)
```

[Разбор связанной реализации](symbols-0899.md#sym-898945)

<a id="sym-899010"></a>

## FWebSocketMessageHandler::OnConnectionClosedCallback

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 136 · prototype

```
void FWebSocketMessageHandler::OnConnectionClosedCallback(FGuid ClientId)
```

[Разбор связанной реализации](symbols-0899.md#sym-898940)

Комментарий исходника

```
Callback when a websocket connection was closed. Let us clean out registrations
```

<a id="sym-899011"></a>

## FWebSocketMessageHandler::OnEndFrame

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 139 · prototype

```
void FWebSocketMessageHandler::OnEndFrame()
```

[Разбор связанной реализации](symbols-0899.md#sym-898941)

Комментарий исходника

```
End of frame callback to send cached property changed, preset changed messages
```

<a id="sym-899012"></a>

## FWebSocketMessageHandler::TimeOutTransactions

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 142 · prototype

```
void FWebSocketMessageHandler::TimeOutTransactions()
```

[Разбор связанной реализации](symbols-0899.md#sym-898946)

Комментарий исходника

```
Check if any transactions have timed out and end them.
```

<a id="sym-899013"></a>

## FWebSocketMessageHandler::ProcessChangedControllers

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 145 · prototype

```
void FWebSocketMessageHandler::ProcessChangedControllers()
```

[Разбор связанной реализации](symbols-0899.md#sym-898925)

Комментарий исходника

```
If controllers have changed during the frame, send out notifications to listeners
```

<a id="sym-899014"></a>

## FWebSocketMessageHandler::ProcessAddedControllers

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 148 · prototype

```
void FWebSocketMessageHandler::ProcessAddedControllers()
```

[Разбор связанной реализации](symbols-0899.md#sym-898926)

Комментарий исходника

```
If a new controller has been added during the frame, send out notifications to listeners
```

<a id="sym-899015"></a>

## FWebSocketMessageHandler::ProcessRemovedControllers

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 151 · prototype

```
void FWebSocketMessageHandler::ProcessRemovedControllers()
```

[Разбор связанной реализации](symbols-0899.md#sym-898928)

Комментарий исходника

```
If controllers has been removed during the frame, send out notifications to listeners
```

<a id="sym-899016"></a>

## FWebSocketMessageHandler::ProcessRenamedControllers

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 154 · prototype

```
void FWebSocketMessageHandler::ProcessRenamedControllers()
```

[Разбор связанной реализации](symbols-0899.md#sym-898929)

Комментарий исходника

```
If a controller has been renamed during the frame, snd out notifications to listeners
```

<a id="sym-899017"></a>

## FWebSocketMessageHandler::ProcessChangedProperties

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 157 · prototype

```
void FWebSocketMessageHandler::ProcessChangedProperties()
```

[Разбор связанной реализации](symbols-0899.md#sym-898930)

Комментарий исходника

```
If properties have changed during the frame, send out notifications to listeners
```

<a id="sym-899018"></a>

## FWebSocketMessageHandler::ProcessChangedActorProperties

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 160 · prototype

```
void FWebSocketMessageHandler::ProcessChangedActorProperties()
```

[Разбор связанной реализации](symbols-0899.md#sym-898931)

Комментарий исходника

```
If an exposed actor's properties have changed during the frame, send out notifications to listeners
```

<a id="sym-899019"></a>

## FWebSocketMessageHandler::ProcessAddedProperties

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 163 · prototype

```
void FWebSocketMessageHandler::ProcessAddedProperties()
```

[Разбор связанной реализации](symbols-0899.md#sym-898947)

Комментарий исходника

```
If new properties were exposed to a preset, send out notifications to listeners
```

<a id="sym-899020"></a>

## FWebSocketMessageHandler::ProcessRemovedProperties

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 166 · prototype

```
void FWebSocketMessageHandler::ProcessRemovedProperties()
```

[Разбор связанной реализации](symbols-0899.md#sym-898948)

Комментарий исходника

```
If properties were removed from a preset, send out notifications to listeners
```

<a id="sym-899021"></a>

## FWebSocketMessageHandler::ProcessRenamedFields

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 169 · prototype

```
void FWebSocketMessageHandler::ProcessRenamedFields()
```

[Разбор связанной реализации](symbols-0899.md#sym-898949)

Комментарий исходника

```
If fields were renamed, send out notifications to listeners
```

<a id="sym-899022"></a>

## FWebSocketMessageHandler::ProcessModifiedMetadata

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 172 · prototype

```
void FWebSocketMessageHandler::ProcessModifiedMetadata()
```

[Разбор связанной реализации](symbols-0899.md#sym-898950)

Комментарий исходника

```
If metadata was modified on a preset, notify listeners.
```

<a id="sym-899023"></a>

## FWebSocketMessageHandler::ProcessModifiedPresetLayouts

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 175 · prototype

```
void FWebSocketMessageHandler::ProcessModifiedPresetLayouts()
```

[Разбор связанной реализации](symbols-0899.md#sym-898951)

Комментарий исходника

```
If a preset layout is modified, notify listeners.
```

<a id="sym-899024"></a>

## FWebSocketMessageHandler::ProcessActorChanges

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 178 · prototype

```
void FWebSocketMessageHandler::ProcessActorChanges()
```

[Разбор связанной реализации](symbols-0899.md#sym-898952)

Комментарий исходника

```
If actors were added/removed/renamed, notify listeners.
```

<a id="sym-899025"></a>

## FWebSocketMessageHandler::GatherActorChangesForClass

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 187 · prototype

```
void FWebSocketMessageHandler::GatherActorChangesForClass(UClass * ActorClass,TMap<FString,FRCActorsChangedData> & OutChangesByClassPath,TMap<FGuid,TArray<FString>> & OutClientsToNotify)
```

[Разбор связанной реализации](symbols-0899.md#sym-898953)

Комментарий исходника

```
Gather all the changes in the last frame for an actor class.

@param ActorClass The class of actor for which to gather changes.
@param OutChangesByClassPath A map from class path to data about changes to actors of that class.
@param OutClientsToNotify A map from client ID to class paths with actor changes the client cares about.
```

<a id="sym-899026"></a>

## FWebSocketMessageHandler::GatherActorChangesForDeletedClass

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 196 · prototype

```
void FWebSocketMessageHandler::GatherActorChangesForDeletedClass(const FDeletedActorsData * DeletedActorsData,TMap<FString,FRCActorsChangedData> & OutChangesByClassPath,TMap<FGuid,TArray<FString>> & OutClientsToNotify)
```

Комментарий исходника

```
Gather all the changes in the last frame about an actor class that has already been deleted.

@param DeletedActorsData Data about the class and actors that have been deleted.
@param OutChangesByClassPath A map from class path to data about changes to actors of that class.
@param OutClientsToNotify A map from client ID to class paths with actor changes the client cares about.
```

<a id="sym-899027"></a>

## FWebSocketMessageHandler::BroadcastToPresetListeners

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 202 · prototype

```
void FWebSocketMessageHandler::BroadcastToPresetListeners(const FGuid & TargetPresetId,const TArray<uint8> & Payload)
```

[Разбор связанной реализации](symbols-0899.md#sym-898955)

Комментарий исходника

```
Send a payload to all clients bound to a certain preset.
@note: TargetPresetName must be in the PresetNotificationMap.
```

<a id="sym-899028"></a>

## FWebSocketMessageHandler::ShouldProcessEventForPreset

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 207 · prototype

```
bool FWebSocketMessageHandler::ShouldProcessEventForPreset(const FGuid & PresetId) const
```

[Разбор связанной реализации](symbols-0899.md#sym-898956)

Комментарий исходника

```
Returns whether an event targeting a particular preset should be processed.
```

<a id="sym-899029"></a>

## FWebSocketMessageHandler::WritePropertyChangeEventPayload

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 212 · prototype

```
bool FWebSocketMessageHandler::WritePropertyChangeEventPayload(URemoteControlPreset * InPreset,const TSet<FGuid> & InModifiedPropertyIds,int64 InSequenceNumber,TArray<uint8> & OutBuffer)
```

[Разбор связанной реализации](symbols-0899.md#sym-898958)

Комментарий исходника

```
Write the provided list of events to a buffer.
```

<a id="sym-899030"></a>

## FWebSocketMessageHandler::SendBoolProperties

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 221 · prototype

```
void FWebSocketMessageHandler::SendBoolProperties(URemoteControlPreset * InPreset,const FGuid & InTargetClientId,const TSet<FGuid> & InModifiedPropertyIds,int64 InSequenceNumber)
```

[Разбор связанной реализации](symbols-0899.md#sym-898959)

Комментарий исходника

```
Send a message for each boolean property. This is needed because multiple booleans have problems with the common workflow.
@param InPreset The current preset
@param InTargetClientId Client Id to send the message
@param InModifiedPropertyIds Set of modified properties already divided by type
@param InSequenceNumber SequenceNumber of the client
```

<a id="sym-899031"></a>

## FWebSocketMessageHandler::WriteControllerChangeEventPayload

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 226 · prototype

```
bool FWebSocketMessageHandler::WriteControllerChangeEventPayload(URemoteControlPreset * InPreset,const TSet<FGuid> & InModifiedControllerIds,int64 InSequenceNumber,TArray<uint8> & OutBuffer)
```

[Разбор связанной реализации](symbols-0899.md#sym-898957)

Комментарий исходника

```
Write the provided list of controller events to a buffer.
```

<a id="sym-899032"></a>

## FWebSocketMessageHandler::WriteActorPropertyChangePayload

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 231 · prototype

```
bool FWebSocketMessageHandler::WriteActorPropertyChangePayload(URemoteControlPreset * InPreset,const TMap<FRemoteControlActor,TArray<FRCObjectReference>> & InModifications,FMemoryWriter & InWriter)
```

[Разбор связанной реализации](symbols-0899.md#sym-898960)

Комментарий исходника

```
Write the provided list of actor modifications to a buffer.
```

<a id="sym-899033"></a>

## FWebSocketMessageHandler::OnActorAdded

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 236 · prototype

```
void FWebSocketMessageHandler::OnActorAdded(AActor * Actor)
```

[Разбор связанной реализации](symbols-0899.md#sym-898961)

Комментарий исходника

```
Called when an actor is added to the current world.
```

<a id="sym-899034"></a>

## FWebSocketMessageHandler::OnActorDeleted

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 241 · prototype

```
void FWebSocketMessageHandler::OnActorDeleted(AActor * Actor)
```

[Разбор связанной реализации](symbols-0899.md#sym-898963)

Комментарий исходника

```
Called when an actor is deleted from the current world.
```

<a id="sym-899035"></a>

## FWebSocketMessageHandler::OnWorldDestroyed

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 246 · prototype

```
void FWebSocketMessageHandler::OnWorldDestroyed(UWorld * World)
```

[Разбор связанной реализации](symbols-0899.md#sym-898966)

Комментарий исходника

```
Called when a world is destroyed.
```

<a id="sym-899036"></a>

## FWebSocketMessageHandler::OnActorListChanged

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 251 · prototype

```
void FWebSocketMessageHandler::OnActorListChanged()
```

[Разбор связанной реализации](symbols-0899.md#sym-898965)

Комментарий исходника

```
Called when an untracked change to the actor list happens in the editor.
```

<a id="sym-899037"></a>

## FWebSocketMessageHandler::OnObjectPropertyChanged

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 256 · prototype

```
void FWebSocketMessageHandler::OnObjectPropertyChanged(UObject * Object,struct FPropertyChangedEvent & Event)
```

[Разбор связанной реализации](symbols-0899.md#sym-898967)

Комментарий исходника

```
Called when an object's property is changed in the editor. Used to detect name changes on subscribed actors.
```

<a id="sym-899038"></a>

## FWebSocketMessageHandler::OnObjectTransacted

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 261 · prototype

```
void FWebSocketMessageHandler::OnObjectTransacted(UObject * Object,const class FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0899.md#sym-898968)

Комментарий исходника

```
Called when an object is affected by an editor transaction. Used to detect undo/redo of creating/deleting subscribed actors.
```

<a id="sym-899039"></a>

## FWebSocketMessageHandler::HandleTransactionStateChanged

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 267 · prototype

```
void FWebSocketMessageHandler::HandleTransactionStateChanged(const FTransactionContext & InTransactionContext,const ETransactionStateEventType InTransactionState)
```

[Разбор связанной реализации](symbols-0899.md#sym-898969)

Комментарий исходника

```
Called when the state of an editor transaction changes.
```

<a id="sym-899040"></a>

## FWebSocketMessageHandler::HandleTransactionEnded

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 273 · prototype

```
void FWebSocketMessageHandler::HandleTransactionEnded(const FGuid & TransactionGuid)
```

[Разбор связанной реализации](symbols-0899.md#sym-898970)

Комментарий исходника

```
Handle a transaction ending (either cancelled or finalized).
```

<a id="sym-899041"></a>

## FWebSocketMessageHandler::StartWatchingActor

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 278 · prototype

```
void FWebSocketMessageHandler::StartWatchingActor(AActor * Actor,UClass * WatchedClass)
```

[Разбор связанной реализации](symbols-0899.md#sym-898971)

Комментарий исходника

```
Start watching an actor because it's a member of the given class.
```

<a id="sym-899042"></a>

## FWebSocketMessageHandler::StopWatchingActor

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 284 · prototype

```
void FWebSocketMessageHandler::StopWatchingActor(AActor * Actor,UClass * WatchedClass)
```

[Разбор связанной реализации](symbols-0899.md#sym-898972)

Комментарий исходника

```
Stop watching an actor because it's a member of the given class.
This should only be called if nobody is watching for this class anymore.
```

<a id="sym-899043"></a>

## FWebSocketMessageHandler::UpdateWatchedActorName

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 289 · prototype

```
void FWebSocketMessageHandler::UpdateWatchedActorName(AActor * Actor,FWatchedActorData & ActorData)
```

Комментарий исходника

```
Update our cache of watched actor's name and notify any subscribers.
```

<a id="sym-899044"></a>

## FWebSocketMessageHandler::UnregisterClientForActorClass

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 294 · prototype

```
void FWebSocketMessageHandler::UnregisterClientForActorClass(const FGuid & ClientId,TSubclassOf<AActor> ActorClass)
```

[Разбор связанной реализации](symbols-0899.md#sym-898974)

Комментарий исходника

```
Unregister a client from messages about the given actor class.
```

<a id="sym-899045"></a>

## FWebSocketMessageHandler::UpdateSequenceNumber

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 299 · prototype

```
void FWebSocketMessageHandler::UpdateSequenceNumber(const FGuid & ClientId,int64 NewSequenceNumber)
```

[Разбор связанной реализации](symbols-0899.md#sym-898975)

Комментарий исходника

```
Update the sequence number for a client when a new one is received.
```

<a id="sym-899046"></a>

## FWebSocketMessageHandler::GetSequenceNumber

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 304 · prototype

```
int64 FWebSocketMessageHandler::GetSequenceNumber(const FGuid & ClientId) const
```

[Разбор связанной реализации](symbols-0899.md#sym-898976)

Комментарий исходника

```
Get the current sequence number for a client.
```

<a id="sym-899047"></a>

## FWebSocketMessageHandler::ContributeToTransaction

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 312 · prototype

```
bool FWebSocketMessageHandler::ContributeToTransaction(const FGuid & ClientId,int32 TransactionId)
```

[Разбор связанной реализации](symbols-0899.md#sym-898977)

Комментарий исходника

```
Indicate that a client is going to contribute to the transaction with the given ID.
This should be called whenever a change is made that will be part of the transaction, not just at the start.
Returns true if the client can contribute to a transaction with that ID.
```

<a id="sym-899048"></a>

## FWebSocketMessageHandler::EndClientTransaction

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 317 · prototype

```
void FWebSocketMessageHandler::EndClientTransaction(const FGuid & ClientId,int32 TransactionId)
```

[Разбор связанной реализации](symbols-0899.md#sym-898978)

Комментарий исходника

```
End the transaction with the given ID for the client with the given ID.
```

<a id="sym-899049"></a>

## FWebSocketMessageHandler::GetTransactionGuid

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 322 · prototype

```
FGuid FWebSocketMessageHandler::GetTransactionGuid(const FGuid & ClientId,int32 TransactionId) const
```

[Разбор связанной реализации](symbols-0899.md#sym-898979)

Комментарий исходника

```
Converts a client's transaction ID to its editor internal GUID.
```

<a id="sym-899050"></a>

## FWebSocketMessageHandler::GetClientTransactionId

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Private/WebSocketMessageHandler.h, строка 327 · prototype

```
int32 FWebSocketMessageHandler::GetClientTransactionId(const FGuid & ClientId,const FGuid & TransactionGuid) const
```

[Разбор связанной реализации](symbols-0899.md#sym-898980)

Комментарий исходника

```
Converts an internal transaction GUID to the ID used by the given client to refer to it.
```

<a id="sym-899051"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/IWebRemoteControlModule.h, строка 9 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnWebServerStarted,uint32)
```

Явное объявление · строки 9–9

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWebServerStarted,uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-899052"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/IWebRemoteControlModule.h, строка 10 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnWebSocketConnectionOpened,FGuid)
```

Явное объявление · строки 10–10

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWebSocketConnectionOpened,FGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-899053"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/IWebRemoteControlModule.h, строка 11 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnWebSocketConnectionClosed,FGuid)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWebSocketConnectionClosed,FGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-899054"></a>

## IWebRemoteControlModule::RegisterRequestPreprocessor

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/IWebRemoteControlModule.h, строка 30 · prototype

```
FDelegateHandle IWebRemoteControlModule::RegisterRequestPreprocessor(FHttpRequestHandler RequestPreprocessor)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899055"></a>

## IWebRemoteControlModule::UnregisterRequestPreprocessor

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/IWebRemoteControlModule.h, строка 36 · prototype

```
void IWebRemoteControlModule::UnregisterRequestPreprocessor(const FDelegateHandle & RequestPreprocessorHandle)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899056"></a>

## IWebRemoteControlModule::OnHttpServerStarted

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/IWebRemoteControlModule.h, строка 41 · prototype

```
FOnWebServerStarted & IWebRemoteControlModule::OnHttpServerStarted()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899057"></a>

## IWebRemoteControlModule::OnHttpServerStopped

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/IWebRemoteControlModule.h, строка 46 · prototype

```
FSimpleMulticastDelegate & IWebRemoteControlModule::OnHttpServerStopped()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899058"></a>

## IWebRemoteControlModule::IsHttpServerRunning

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/IWebRemoteControlModule.h, строка 51 · prototype

```
bool IWebRemoteControlModule::IsHttpServerRunning()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899059"></a>

## IWebRemoteControlModule::OnWebSocketServerStarted

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/IWebRemoteControlModule.h, строка 57 · prototype

```
FOnWebServerStarted & IWebRemoteControlModule::OnWebSocketServerStarted()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899060"></a>

## IWebRemoteControlModule::OnWebSocketServerStopped

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/IWebRemoteControlModule.h, строка 62 · prototype

```
FSimpleMulticastDelegate & IWebRemoteControlModule::OnWebSocketServerStopped()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899061"></a>

## IWebRemoteControlModule::IsWebSocketServerRunning

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/IWebRemoteControlModule.h, строка 67 · prototype

```
bool IWebRemoteControlModule::IsWebSocketServerRunning()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899062"></a>

## IWebRemoteControlModule::OnWebSocketConnectionOpened

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/IWebRemoteControlModule.h, строка 72 · prototype

```
FOnWebSocketConnectionOpened & IWebRemoteControlModule::OnWebSocketConnectionOpened()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899063"></a>

## IWebRemoteControlModule::OnWebSocketConnectionClosed

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/IWebRemoteControlModule.h, строка 77 · prototype

```
FOnWebSocketConnectionClosed & IWebRemoteControlModule::OnWebSocketConnectionClosed()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899064"></a>

## IWebRemoteControlModule::RegisterWebsocketRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/IWebRemoteControlModule.h, строка 83 · prototype

```
void IWebRemoteControlModule::RegisterWebsocketRoute(const FRemoteControlWebsocketRoute & Route)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899065"></a>

## IWebRemoteControlModule::UnregisterWebsocketRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/IWebRemoteControlModule.h, строка 89 · prototype

```
void IWebRemoteControlModule::UnregisterWebsocketRoute(const FRemoteControlWebsocketRoute & Route)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899066"></a>

## IWebRemoteControlModule::SendWebsocketMessage

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/IWebRemoteControlModule.h, строка 96 · prototype

```
void IWebRemoteControlModule::SendWebsocketMessage(const FGuid & InTargetClientId,const TArray<uint8> & InUTF8Payload)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899067"></a>

## IWebRemoteControlModule::SetExternalRemoteWebSocketLoggerConnection

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/IWebRemoteControlModule.h, строка 101 · prototype

```
void IWebRemoteControlModule::SetExternalRemoteWebSocketLoggerConnection(TSharedPtr<class INetworkingWebSocket> WebSocketLoggerConnection)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899068"></a>

## DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/RemoteControlWebsocketRoute.h, строка 17 · prototype

```
DECLARE_DELEGATE_OneParam(FWebSocketMessageDelegate,const FRemoteControlWebSocketMessage &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FWebSocketMessageDelegate,const FRemoteControlWebSocketMessage &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-899069"></a>

## FRemoteControlWebsocketRoute::FRemoteControlWebsocketRoute

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/RemoteControlWebsocketRoute.h, строка 21 · function

```
FRemoteControlWebsocketRoute::FRemoteControlWebsocketRoute(const FString & InRouteDescription,const FString & InMessageName,const FWebSocketMessageDelegate & InDelegate)
```

AST · строки 21–25

```
22 Инициализирует — : RouteDescription(InRouteDescription) , MessageName(InMessageName) , Delegate(InDelegate)
25 Пустое тело функции.
```

<a id="sym-899070"></a>

## GetTypeHash

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/RemoteControlWebsocketRoute.h, строка 34 · function

```
uint32 GetTypeHash(const FRemoteControlWebsocketRoute & Route)
```

Возвращает результат GetTypeHash с аргументами Route.MessageName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает GetTypeHash(Route.MessageName)
```

<a id="sym-899071"></a>

## operator ==

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/RemoteControlWebsocketRoute.h, строка 35 · function

```
bool operator ==(const FRemoteControlWebsocketRoute & LHS,const FRemoteControlWebsocketRoute & RHS)
```

Результат определяет оператор == для левого операнда LHS.MessageName и правого операнда RHS.MessageName.

AST · строки 35–35

```
35 Возвращает LHS.MessageName == RHS.MessageName
```

<a id="sym-899072"></a>

## FBlockDelimiters::GetBlockSize

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/RemoteControlWebsocketRoute.h, строка 44 · function

```
int64 FBlockDelimiters::GetBlockSize() const
```

AST · строки 44–44

```
44 Возвращает BlockEnd - BlockStart
```

<a id="sym-899073"></a>

## FRCRequest::~FRCRequest

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/RemoteControlWebsocketRoute.h, строка 55 · prototype

```
FRCRequest::~FRCRequest()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-899074"></a>

## FRCRequest::GetStructParameters

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/RemoteControlWebsocketRoute.h, строка 57 · function

```
TMap<FString,FBlockDelimiters> & FRCRequest::GetStructParameters()
```

Границы Ctags · строки 57–60

```
59 Возвращает StructParameters
```

<a id="sym-899075"></a>

## FRCRequest::GetParameterDelimiters

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/RemoteControlWebsocketRoute.h, строка 62 · function

```
FBlockDelimiters & FRCRequest::GetParameterDelimiters(const FString & ParameterName)
```

Возвращает результат StructParameters.FindChecked с аргументами ParameterName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62–65

```
64 Возвращает StructParameters.FindChecked(ParameterName)
```

<a id="sym-899076"></a>

## FRCRequest::AddStructParameter

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/RemoteControlWebsocketRoute.h, строка 74 · function

```
void FRCRequest::AddStructParameter(FString ParameterName)
```

AST · строки 74–77

```
76 Вызывает StructParameters.Add(MoveTemp(ParameterName), FBlockDelimiters())
```

<a id="sym-899077"></a>

## WebRemoteControlUtils::ConvertToTCHAR

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/WebRemoteControlUtils.h, строка 21 · prototype

```
void WebRemoteControlUtils::ConvertToTCHAR(TConstArrayView<uint8> InUTF8Payload,TArray<uint8> & OutTCHARPayload)
```

[Разбор связанной реализации](symbols-0899.md#sym-898891)

Комментарий исходника

```
Convert a UTF-8 payload to a TCHAR payload.
@param InUTF8Payload The UTF-8 payload in binary format.
@param OutTCHARPayload The converted TCHAR output in binary format.
```

<a id="sym-899078"></a>

## WebRemoteControlUtils::ConvertToUTF8

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/WebRemoteControlUtils.h, строка 28 · prototype

```
void WebRemoteControlUtils::ConvertToUTF8(TConstArrayView<uint8> InTCHARPayload,TArray<uint8> & OutUTF8Payload)
```

[Разбор связанной реализации](symbols-0899.md#sym-898892)

Комментарий исходника

```
Convert a TCHAR payload to UTF-8.
@param InTCHARPayload The TCHAR payload in binary format.
@param OutUTF8Payload The converted UTF-8 output in binary format.
```

<a id="sym-899079"></a>

## WebRemoteControlUtils::ConvertToUTF8

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/WebRemoteControlUtils.h, строка 35 · prototype

```
void WebRemoteControlUtils::ConvertToUTF8(const FString & InString,TArray<uint8> & OutUTF8Payload)
```

[Разбор связанной реализации](symbols-0899.md#sym-898893)

Комментарий исходника

```
Convert a FString to UTF-8.
@param InString The string to be converted.
@param OutUTF8Payload the converted UTF-8 output in binary format.
```

<a id="sym-899080"></a>

## WebRemoteControlUtils::CreateJsonSerializerBackend

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/WebRemoteControlUtils.h, строка 40 · prototype

```
TSharedRef<IStructSerializerBackend> WebRemoteControlUtils::CreateJsonSerializerBackend(FMemoryWriter & Writer)
```

[Разбор связанной реализации](symbols-0899.md#sym-898894)

Комментарий исходника

```
Create a JSON serializer backend for use with other WebRemoteControl functions.
```

<a id="sym-899081"></a>

## WebRemoteControlUtils::CreateJsonDeserializerBackend

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/WebRemoteControlUtils.h, строка 45 · prototype

```
TSharedRef<IStructDeserializerBackend> WebRemoteControlUtils::CreateJsonDeserializerBackend(FMemoryReaderView & Reader)
```

[Разбор связанной реализации](symbols-0899.md#sym-898895)

Комментарий исходника

```
Create a JSON deserializer backend for use with other WebRemoteControl functions.
```

<a id="sym-899082"></a>

## WebRemoteControlUtils::SerializeMessage

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/WebRemoteControlUtils.h, строка 53 · function

```
void WebRemoteControlUtils::SerializeMessage(const MessageType & InMessageObject,TArray<uint8> & OutMessagePayload)
```

AST · строки 53–60

```
55 Объявляет — TArray<uint8> WorkingBuffer;
56 Объявляет — FMemoryWriter Writer(WorkingBuffer);
57 Объявляет — TSharedRef<IStructSerializerBackend> SerializerBackend = CreateJsonSerializerBackend(Writer);
58 Вызывает FStructSerializer::Serialize(InMessageObject, SerializerBackend.Get(), FStructSerializerPolicies())
59 Вызывает ConvertToUTF8(WorkingBuffer, OutMessagePayload)
```

<a id="sym-899083"></a>

## WebRemoteControlUtils::DeserializeMessage

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/Public/WebRemoteControlUtils.h, строка 69 · function

```
bool WebRemoteControlUtils::DeserializeMessage(TConstArrayView<uint8> InTCHARPayload,MessageType & OutDeserializedMessage)
```

AST · строки 69–79

```
71 Объявляет — FMemoryReaderView Reader(InTCHARPayload);
72 Объявляет — TSharedRef<IStructDeserializerBackend> DeserializerBackend = CreateJsonDeserializerBackend(Reader);
73 Если (!FStructDeserializer::Deserialize(&OutDeserializedMessage, *MessageType::StaticStruct(), DeserializerBackend.Get(), FStructDeserializerPolicies()))
75   Возвращает false
78 Возвращает true
```

<a id="sym-899084"></a>

## FRemoteControlInterceptionModule::FRemoteControlInterceptionModule

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Private/RemoteControlInterceptionModule.h, строка 15 · prototype

```
FRemoteControlInterceptionModule::FRemoteControlInterceptionModule()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-899085"></a>

## FRemoteControlInterceptionModule::~FRemoteControlInterceptionModule

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Private/RemoteControlInterceptionModule.h, строка 16 · prototype

```
FRemoteControlInterceptionModule::~FRemoteControlInterceptionModule()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-899086"></a>

## IRemoteControlInterceptionCommands::~IRemoteControlInterceptionCommands

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 64 · prototype

```
IRemoteControlInterceptionCommands::~IRemoteControlInterceptionCommands()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-899087"></a>

## IRemoteControlInterceptionCommands::SetObjectProperties

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 74 · prototype

```
TResponseType IRemoteControlInterceptionCommands::SetObjectProperties(FRCIPropertiesMetadata & InObjectProperties)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899088"></a>

## IRemoteControlInterceptionCommands::ResetObjectProperties

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 84 · prototype

```
TResponseType IRemoteControlInterceptionCommands::ResetObjectProperties(FRCIObjectMetadata & InObject)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899089"></a>

## IRemoteControlInterceptionCommands::InvokeCall

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 93 · prototype

```
TResponseType IRemoteControlInterceptionCommands::InvokeCall(FRCIFunctionMetadata & InFunction)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899090"></a>

## IRemoteControlInterceptionCommands::SetPresetController

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 102 · prototype

```
TResponseType IRemoteControlInterceptionCommands::SetPresetController(FRCIControllerMetadata & InController)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899091"></a>

## FRCIObjectMetadata::FRCIObjectMetadata

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 112 · function

```
FRCIObjectMetadata::FRCIObjectMetadata()
```

AST · строки 112–113

```
113 Пустое тело функции.
```

<a id="sym-899092"></a>

## FRCIObjectMetadata::FRCIObjectMetadata

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 115 · function

```
FRCIObjectMetadata::FRCIObjectMetadata(const FString & InObjectPath,const FString & InPropertyPath,const FString & InPropertyPathInfo,const ERCIAccess InAccess)
```

AST · строки 115–122

```
116 Инициализирует — : ObjectPath(InObjectPath) , PropertyPath(InPropertyPath) , PropertyPathInfo(InPropertyPathInfo) , Access(InAccess)
121 Записывает в UniquePath значение *FString::Printf(TEXT("%s:%s"), *ObjectPath, *PropertyPath)
```

<a id="sym-899093"></a>

## FRCIObjectMetadata::~FRCIObjectMetadata

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 124 · prototype

```
FRCIObjectMetadata::~FRCIObjectMetadata()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-899094"></a>

## FRCIObjectMetadata::GetUniquePath

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 128 · function

```
const FName & FRCIObjectMetadata::GetUniquePath() const
```

Границы Ctags · строки 128–129

```
129 Возвращает UniquePath
```

<a id="sym-899095"></a>

## FRCIObjectMetadata::IsValid

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 132 · function

```
bool FRCIObjectMetadata::IsValid() const
```

AST · строки 132–135

```
134 Возвращает !ObjectPath.IsEmpty() && !PropertyPath.IsEmpty() && !PropertyPathInfo.IsEmpty()
```

<a id="sym-899096"></a>

## operator <<

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 145 · function

```
FArchive & operator <<(FArchive & Ar,FRCIObjectMetadata & Interception)
```

Границы Ctags · строки 145–152

```
147 Операция — Ar << Interception.ObjectPath
148 Операция — Ar << Interception.PropertyPath
149 Операция — Ar << Interception.PropertyPathInfo
150 Операция — Ar << Interception.Access
151 Возвращает Ar
```

<a id="sym-899097"></a>

## FRCIPropertiesMetadata::FRCIPropertiesMetadata

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 183 · prototype

```
FRCIPropertiesMetadata::FRCIPropertiesMetadata()
```

Явное объявление · строки 183–183

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-899098"></a>

## FRCIPropertiesMetadata::FRCIPropertiesMetadata

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 185 · function

```
FRCIPropertiesMetadata::FRCIPropertiesMetadata(const FString & InObjectPath,const FString & InPropertyPath,const FString & InPropertyPathInfo,const ERCIAccess InAccess,const ERCIPayloadType InPayloadType,const ERCIModifyOperation InOperation,const TArray<uint8> & InPayload)
```

AST · строки 185–190

```
186 Инициализирует — : FRCIObjectMetadata(InObjectPath, InPropertyPath, InPropertyPathInfo, InAccess) , PayloadType(InPayloadType) , Operation(InOperation) , Payload(InPayload)
190 Пустое тело функции.
```

<a id="sym-899099"></a>

## FRCIPropertiesMetadata::~FRCIPropertiesMetadata

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 192 · prototype

```
FRCIPropertiesMetadata::~FRCIPropertiesMetadata()
```

Явное объявление · строки 192–192

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-899100"></a>

## FRCIPropertiesMetadata::IsValid

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 196 · function

```
bool FRCIPropertiesMetadata::IsValid() const
```

AST · строки 196–199

```
198 Возвращает FRCIObjectMetadata::IsValid() && Payload.Num() > 0
```

<a id="sym-899101"></a>

## operator <<

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 210 · function

```
FArchive & operator <<(FArchive & Ar,FRCIPropertiesMetadata & Instance)
```

Границы Ctags · строки 210–221

```
213 Объявляет — FRCIObjectMetadata& Super = static_cast<FRCIObjectMetadata&>(Instance);
214 Операция — Ar << Super
216 Операция — Ar << Instance.PayloadType
217 Операция — Ar << Instance.Operation
219 Операция — Ar << const_cast<TArray<uint8>&>(Instance.Payload)
220 Возвращает Ar
```

<a id="sym-899102"></a>

## FRCIFunctionMetadata::FRCIFunctionMetadata

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 244 · function

```
FRCIFunctionMetadata::FRCIFunctionMetadata()
```

AST · строки 244–247

```
245 Инициализирует — : bGenerateTransaction(false) , PayloadType(ERCIPayloadType::Json)
247 Пустое тело функции.
```

<a id="sym-899103"></a>

## FRCIFunctionMetadata::FRCIFunctionMetadata

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 249 · function

```
FRCIFunctionMetadata::FRCIFunctionMetadata(const FString & InObjectPath,const FString & InFunctionPath,const bool bInGenerateTransaction,const ERCIPayloadType InPayloadType,const TArray<uint8> & InPayload)
```

AST · строки 249–257

```
250 Инициализирует — : ObjectPath(InObjectPath) , FunctionPath(InFunctionPath) , bGenerateTransaction(bInGenerateTransaction) , PayloadType(InPayloadType) , Payload(InPayload)
256 Записывает в UniquePath значение *FString::Printf(TEXT("%s:%s"), *ObjectPath, *FunctionPath)
```

<a id="sym-899104"></a>

## FRCIFunctionMetadata::GetUniquePath

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 261 · function

```
const FName & FRCIFunctionMetadata::GetUniquePath() const
```

Границы Ctags · строки 261–262

```
262 Возвращает UniquePath
```

<a id="sym-899105"></a>

## FRCIFunctionMetadata::IsValid

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 265 · function

```
bool FRCIFunctionMetadata::IsValid() const
```

AST · строки 265–268

```
267 Возвращает !ObjectPath.IsEmpty() && !FunctionPath.IsEmpty() && Payload.Num() > 0
```

<a id="sym-899106"></a>

## operator <<

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 278 · function

```
FArchive & operator <<(FArchive & Ar,FRCIFunctionMetadata & Interception)
```

Границы Ctags · строки 278–287

```
280 Операция — Ar << Interception.ObjectPath
281 Операция — Ar << Interception.FunctionPath
282 Операция — Ar << Interception.bGenerateTransaction
283 Операция — Ar << Interception.PayloadType
285 Операция — Ar << const_cast<TArray<uint8>&>(Interception.Payload)
286 Возвращает Ar
```

<a id="sym-899107"></a>

## FRCIControllerMetadata::FRCIControllerMetadata

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 321 · prototype

```
FRCIControllerMetadata::FRCIControllerMetadata()
```

Явное объявление · строки 321–321

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-899108"></a>

## FRCIControllerMetadata::FRCIControllerMetadata

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 323 · function

```
FRCIControllerMetadata::FRCIControllerMetadata(const FName InPreset,const FName InController,const TArray<uint8> & InPayload)
```

AST · строки 323–329

```
324 Инициализирует — : Preset(InPreset) , Controller(InController) , Payload(InPayload)
328 Записывает в UniquePath значение *FString::Printf(TEXT("%s:%s"), *Preset.ToString(), *Controller.ToString())
```

<a id="sym-899109"></a>

## FRCIControllerMetadata::GetUniquePath

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 333 · function

```
const FName & FRCIControllerMetadata::GetUniquePath() const
```

Границы Ctags · строки 333–336

```
335 Возвращает UniquePath
```

<a id="sym-899110"></a>

## FRCIControllerMetadata::IsValid

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 339 · function

```
bool FRCIControllerMetadata::IsValid() const
```

AST · строки 339–342

```
341 Возвращает !Preset.IsNone() && !Controller.IsNone() && Payload.Num() > 0
```

<a id="sym-899111"></a>

## operator <<

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionCommands.h, строка 352 · function

```
FArchive & operator <<(FArchive & Ar,FRCIControllerMetadata & Interception)
```

Границы Ctags · строки 352–359

```
354 Операция — Ar << Interception.Preset
355 Операция — Ar << Interception.Controller
357 Операция — Ar << const_cast<TArray<uint8>&>(Interception.Payload)
358 Возвращает Ar
```

<a id="sym-899112"></a>

## IRemoteControlInterceptionFeature::~IRemoteControlInterceptionFeature

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionFeature.h, строка 22 · prototype

```
IRemoteControlInterceptionFeature::~IRemoteControlInterceptionFeature()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-899113"></a>

## IRemoteControlInterceptionFeatureInterceptor::GetName

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionFeature.h, строка 33 · function

```
FName IRemoteControlInterceptionFeatureInterceptor::GetName()
```

AST · строки 33–37

```
35 Объявляет — static const FName FeatureName = TEXT("RemoteControlInterception_Feature_Interceptor");
36 Возвращает FeatureName
```

<a id="sym-899114"></a>

## IRemoteControlInterceptionFeatureProcessor::GetName

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/Public/IRemoteControlInterceptionFeature.h, строка 48 · function

```
FName IRemoteControlInterceptionFeatureProcessor::GetName()
```

AST · строки 48–52

```
50 Объявляет — static const FName FeatureName = TEXT("RemoteControlInterception_Feature_Processor");
51 Возвращает FeatureName
```

<a id="sym-899115"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::FRemoteControlDMXControlledProperty

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXControlledProperty.h, строка 20 · prototype

```
UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::FRemoteControlDMXControlledProperty(const TSharedRef<const FRemoteControlProperty> InExposedProperty)
```

[Разбор связанной реализации](symbols-0900.md#sym-899174)

<a id="sym-899116"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::GetEntities

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXControlledProperty.h, строка 23 · function

```
TArray<TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>> UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::GetEntities() const
```

AST · строки 23–23

```
23 Возвращает Entities
```

<a id="sym-899117"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::GetOwnerActor

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXControlledProperty.h, строка 26 · prototype

```
const UObject * UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::GetOwnerActor() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899177)

Комментарий исходника

```
Returns the owner object of this property
```

<a id="sym-899118"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::GetFixturePatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXControlledProperty.h, строка 29 · prototype

```
UDMXEntityFixturePatch * UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::GetFixturePatch() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899178)

Комментарий исходника

```
Returns the fixture patch of this property
```

<a id="sym-899119"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::GetEntityIndexChecked

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXControlledProperty.h, строка 32 · prototype

```
int32 UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::GetEntityIndexChecked(const TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>> & Entity)
```

[Разбор связанной реализации](symbols-0900.md#sym-899179)

Комментарий исходника

```
Returns the index of specified entity. Useful to enumerate attributes. The entity has to be owned by this DMX controlled property, checked.
```

<a id="sym-899120"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::InitializeNewEntities

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXControlledProperty.h, строка 39 · prototype

```
void UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::InitializeNewEntities()
```

[Разбор связанной реализации](symbols-0900.md#sym-899180)

Комментарий исходника

```
Initializes new entities
```

<a id="sym-899121"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::UnifyEntities

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXControlledProperty.h, строка 42 · prototype

```
void UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::UnifyEntities()
```

[Разбор связанной реализации](symbols-0900.md#sym-899182)

Комментарий исходника

```
Makes sure all entities use unfied properties where required.
```

<a id="sym-899122"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::GetSubobjectPath

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXControlledProperty.h, строка 45 · prototype

```
FString UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::GetSubobjectPath() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899183)

Комментарий исходника

```
Returns the subobject path for this property
```

<a id="sym-899123"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledPropertyPatch::FRemoteControlDMXControlledPropertyPatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXControlledPropertyPatch.h, строка 26 · prototype

```
UE::RemoteControl::DMX::FRemoteControlDMXControlledPropertyPatch::FRemoteControlDMXControlledPropertyPatch(URemoteControlDMXUserData & DMXUserData,const TArray<TSharedRef<FRemoteControlDMXControlledProperty>> & InDMXControlledProperties)
```

[Разбор связанной реализации](symbols-0900.md#sym-899184)

Комментарий исходника

```
Constructs the DMX controlled properties patch.
```

<a id="sym-899124"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledPropertyPatch::~FRemoteControlDMXControlledPropertyPatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXControlledPropertyPatch.h, строка 30 · prototype

```
UE::RemoteControl::DMX::FRemoteControlDMXControlledPropertyPatch::~FRemoteControlDMXControlledPropertyPatch()
```

[Разбор связанной реализации](symbols-0900.md#sym-899185)

<a id="sym-899125"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledPropertyPatch::GetDMXControlledProperties

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXControlledPropertyPatch.h, строка 33 · function

```
const TArray<TSharedRef<FRemoteControlDMXControlledProperty>> & UE::RemoteControl::DMX::FRemoteControlDMXControlledPropertyPatch::GetDMXControlledProperties() const
```

Границы Ctags · строки 33–33

```
33 Возвращает DMXControlledProperties
```

<a id="sym-899126"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledPropertyPatch::GetFixturePatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXControlledPropertyPatch.h, строка 36 · prototype

```
UDMXEntityFixturePatch * UE::RemoteControl::DMX::FRemoteControlDMXControlledPropertyPatch::GetFixturePatch() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899186)

Комментарий исходника

```
Returns the fixture patch corresponding to this property patch
```

<a id="sym-899127"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledPropertyPatch::GetOwnerActor

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXControlledPropertyPatch.h, строка 39 · prototype

```
const UObject * UE::RemoteControl::DMX::FRemoteControlDMXControlledPropertyPatch::GetOwnerActor() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899187)

Комментарий исходника

```
Returns the owner actor of this patch, or nullptr if there is no outer Actor.
```

<a id="sym-899128"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledPropertyPatch::OnFixtureTypeChanged

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXControlledPropertyPatch.h, строка 44 · prototype

```
void UE::RemoteControl::DMX::FRemoteControlDMXControlledPropertyPatch::OnFixtureTypeChanged(const UDMXEntityFixtureType * ChangedFixtureType)
```

[Разбор связанной реализации](symbols-0900.md#sym-899188)

Комментарий исходника

```
Called when a fixture type changed. Useful to adopt changed properties from the fixture type.
```

<a id="sym-899129"></a>

## URemoteControlDMXLibraryProxy::PostInitProperties

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 35 · prototype

```
void URemoteControlDMXLibraryProxy::PostInitProperties()
```

[Разбор связанной реализации](symbols-0900.md#sym-899190)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-899130"></a>

## URemoteControlDMXLibraryProxy::PostLoad

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 36 · prototype

```
void URemoteControlDMXLibraryProxy::PostLoad()
```

[Разбор связанной реализации](symbols-0900.md#sym-899191)

<a id="sym-899131"></a>

## URemoteControlDMXLibraryProxy::GetDMXLibrary

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 40 · prototype

```
UDMXLibrary * URemoteControlDMXLibraryProxy::GetDMXLibrary() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899192)

Комментарий исходника

```
Gets the DMX library of this proxy
```

<a id="sym-899132"></a>

## URemoteControlDMXLibraryProxy::GetPropertyPatches

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 43 · function

```
TArray<TSharedRef<FRemoteControlDMXControlledPropertyPatch>> URemoteControlDMXLibraryProxy::GetPropertyPatches() const
```

AST · строки 43–43

```
43 Возвращает PropertyPatches
```

<a id="sym-899133"></a>

## URemoteControlDMXLibraryProxy::RequestRefresh

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 46 · prototype

```
void URemoteControlDMXLibraryProxy::RequestRefresh()
```

[Разбор связанной реализации](symbols-0900.md#sym-899193)

Комментарий исходника

```
Refreshes the proxy on end frame
```

<a id="sym-899134"></a>

## URemoteControlDMXLibraryProxy::Refresh

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 49 · prototype

```
void URemoteControlDMXLibraryProxy::Refresh()
```

[Разбор связанной реализации](symbols-0900.md#sym-899194)

Комментарий исходника

```
Refreshes the proxy
```

<a id="sym-899135"></a>

## URemoteControlDMXLibraryProxy::Reset

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 52 · prototype

```
void URemoteControlDMXLibraryProxy::Reset()
```

[Разбор связанной реализации](symbols-0900.md#sym-899195)

Комментарий исходника

```
Resets the proxy so it no longer can receive DMX
```

<a id="sym-899136"></a>

## URemoteControlDMXLibraryProxy::ClearFixturePatches

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 59 · prototype

```
void URemoteControlDMXLibraryProxy::ClearFixturePatches()
```

[Разбор связанной реализации](symbols-0900.md#sym-899196)

Комментарий исходника

```
Clears Fixture Patches. This should be called after a DMX Library asset in use was force deleted.
Remote Control Protocol Entities keep a 'hard' reference to the DMX Library object, so need to be cleared here
```

<a id="sym-899137"></a>

## URemoteControlDMXLibraryProxy::FindPatchesThatExceedUniverseSize

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 62 · prototype

```
TArray<UDMXEntityFixturePatch * > URemoteControlDMXLibraryProxy::FindPatchesThatExceedUniverseSize() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899197)

Комментарий исходника

```
Finds fixture patches maintained by this proxy that exceed universe size
```

<a id="sym-899138"></a>

## URemoteControlDMXLibraryProxy::GetOnPrePropertyPatchesChanged

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 65 · function

```
FRemoteControlDMXPrePropertyPatchesChanged & URemoteControlDMXLibraryProxy::GetOnPrePropertyPatchesChanged()
```

Границы Ctags · строки 65–65

```
65 Возвращает OnPrePropertyPatchesChanged
```

<a id="sym-899139"></a>

## URemoteControlDMXLibraryProxy::GetOnPostPropertyPatchesChanged

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 68 · function

```
FSimpleMulticastDelegate & URemoteControlDMXLibraryProxy::GetOnPostPropertyPatchesChanged()
```

Границы Ctags · строки 68–68

```
68 Возвращает OnPostPropertyPatchesChanged
```

<a id="sym-899140"></a>

## URemoteControlDMXLibraryProxy::UpdatePropertyPatches

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 73 · prototype

```
void URemoteControlDMXLibraryProxy::UpdatePropertyPatches()
```

[Разбор связанной реализации](symbols-0900.md#sym-899198)

Комментарий исходника

```
Updates the property patches used in this proxy
```

<a id="sym-899141"></a>

## URemoteControlDMXLibraryProxy::BindOnFixturePatchesReceived

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 76 · prototype

```
void URemoteControlDMXLibraryProxy::BindOnFixturePatchesReceived()
```

[Разбор связанной реализации](symbols-0900.md#sym-899204)

Комментарий исходника

```
Binds to the OnFixturePatchReceived event for all patches in use
```

<a id="sym-899142"></a>

## URemoteControlDMXLibraryProxy::UnbindOnFixturePatchesReceived

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 79 · prototype

```
void URemoteControlDMXLibraryProxy::UnbindOnFixturePatchesReceived()
```

[Разбор связанной реализации](symbols-0900.md#sym-899205)

Комментарий исходника

```
Unbinds from the OnFixturePatchReceived event for all patches in use
```

<a id="sym-899143"></a>

## URemoteControlDMXLibraryProxy::UpdateEntitiesObserver

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 83 · prototype

```
void URemoteControlDMXLibraryProxy::UpdateEntitiesObserver()
```

[Разбор связанной реализации](symbols-0900.md#sym-899206)

Комментарий исходника

```
Updates the Entities Observer
```

<a id="sym-899144"></a>

## URemoteControlDMXLibraryProxy::OnFixturePatchReceived

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 88 · prototype

```
void URemoteControlDMXLibraryProxy::OnFixturePatchReceived(UDMXEntityFixturePatch * FixturePatch,const FDMXNormalizedAttributeValueMap & ValuePerAttribute)
```

[Разбор связанной реализации](symbols-0900.md#sym-899207)

Комментарий исходника

```
Called when a fixture patch was received
```

<a id="sym-899145"></a>

## URemoteControlDMXLibraryProxy::GetFixturePatches

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 91 · prototype

```
TArray<UDMXEntityFixturePatch * > URemoteControlDMXLibraryProxy::GetFixturePatches() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899208)

Комментарий исходника

```
Returns the current fixture patches in use
```

<a id="sym-899146"></a>

## URemoteControlDMXLibraryProxy::GetExposedProperties

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 94 · prototype

```
TArray<TSharedRef<FRemoteControlProperty>> URemoteControlDMXLibraryProxy::GetExposedProperties() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899211)

Комментарий исходника

```
Returns exposed properties of the preset that owns this proxy
```

<a id="sym-899147"></a>

## URemoteControlDMXLibraryProxy::GetMutableDMXUserDataChecked

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 97 · prototype

```
URemoteControlDMXUserData & URemoteControlDMXLibraryProxy::GetMutableDMXUserDataChecked()
```

[Разбор связанной реализации](symbols-0900.md#sym-899215)

Комментарий исходника

```
Returns the user data that holds this object
```

<a id="sym-899148"></a>

## URemoteControlDMXLibraryProxy::GetDMXUserDataChecked

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 100 · prototype

```
const URemoteControlDMXUserData & URemoteControlDMXLibraryProxy::GetDMXUserDataChecked() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899214)

Комментарий исходника

```
Returns the user data that holds this object
```

<a id="sym-899149"></a>

## URemoteControlDMXLibraryProxy::OnPostLoadRemoteControlPreset

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 103 · prototype

```
void URemoteControlDMXLibraryProxy::OnPostLoadRemoteControlPreset(URemoteControlPreset * Preset)
```

[Разбор связанной реализации](symbols-0900.md#sym-899216)

Комментарий исходника

```
Called when the remote control preset was fully loaded
```

<a id="sym-899150"></a>

## URemoteControlDMXLibraryProxy::OnEntityExposedOrUnexposed

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 106 · prototype

```
void URemoteControlDMXLibraryProxy::OnEntityExposedOrUnexposed(URemoteControlPreset * Preset,const FGuid & EntityId)
```

[Разбор связанной реализации](symbols-0900.md#sym-899217)

Комментарий исходника

```
Called when an entity was exposed or unexposed
```

<a id="sym-899151"></a>

## URemoteControlDMXLibraryProxy::OnEntityRebind

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 109 · prototype

```
void URemoteControlDMXLibraryProxy::OnEntityRebind(const FGuid & EntityId)
```

[Разбор связанной реализации](symbols-0900.md#sym-899218)

Комментарий исходника

```
Called when an entity was rebound
```

<a id="sym-899152"></a>

## URemoteControlDMXLibraryProxy::OnEntitiesUpdated

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 112 · prototype

```
void URemoteControlDMXLibraryProxy::OnEntitiesUpdated(URemoteControlPreset * Preset,const TSet<FGuid> & ModifiedEntities)
```

[Разбор связанной реализации](symbols-0900.md#sym-899219)

Комментарий исходника

```
Called when entities changed
```

<a id="sym-899153"></a>

## URemoteControlDMXLibraryProxy::OnPostLoadMapWithWorld

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/Library/RemoteControlDMXLibraryProxy.h, строка 115 · prototype

```
void URemoteControlDMXLibraryProxy::OnPostLoadMapWithWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0900.md#sym-899220)

Комментарий исходника

```
Called when a map was fully loaded
```

<a id="sym-899154"></a>

## DECLARE_EVENT_OneParam

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/RemoteControlDMXUserData.h, строка 26 · prototype

```
DECLARE_EVENT_OneParam(URemoteControlDMXUserData,FOnRemoteControlDMXUserDataChangedProperty,FPropertyChangedEvent &)
```

Явное объявление · строки 26–26

```
Объявляет событие. Аргументы объявления — (URemoteControlDMXUserData,FOnRemoteControlDMXUserDataChangedProperty,FPropertyChangedEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-899155"></a>

## URemoteControlDMXUserData::URemoteControlDMXUserData

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/RemoteControlDMXUserData.h, строка 38 · prototype

```
URemoteControlDMXUserData::URemoteControlDMXUserData()
```

[Разбор связанной реализации](symbols-0900.md#sym-899239)

<a id="sym-899156"></a>

## URemoteControlDMXUserData::PostEditChangeProperty

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/RemoteControlDMXUserData.h, строка 42 · prototype

```
void URemoteControlDMXUserData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0900.md#sym-899240)

<a id="sym-899157"></a>

## URemoteControlDMXUserData::PostLoad

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/RemoteControlDMXUserData.h, строка 44 · prototype

```
void URemoteControlDMXUserData::PostLoad()
```

[Разбор связанной реализации](symbols-0900.md#sym-899241)

<a id="sym-899158"></a>

## URemoteControlDMXUserData::BeginDestroy

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/RemoteControlDMXUserData.h, строка 45 · prototype

```
void URemoteControlDMXUserData::BeginDestroy()
```

[Разбор связанной реализации](symbols-0900.md#sym-899242)

<a id="sym-899159"></a>

## URemoteControlDMXUserData::GetOrCreateDMXUserData

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/RemoteControlDMXUserData.h, строка 49 · prototype

```
URemoteControlDMXUserData * URemoteControlDMXUserData::GetOrCreateDMXUserData(URemoteControlPreset * InPreset)
```

[Разбор связанной реализации](symbols-0900.md#sym-899243)

Комментарий исходника

```
Gets or creates DMX User Data in specified preset.
```

<a id="sym-899160"></a>

## URemoteControlDMXUserData::GetDMXLibrary

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/RemoteControlDMXUserData.h, строка 52 · function

```
UDMXLibrary * URemoteControlDMXUserData::GetDMXLibrary() const
```

AST · строки 52–52

```
52 Возвращает DMXLibrary
```

<a id="sym-899161"></a>

## URemoteControlDMXUserData::SetDMXLibrary

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/RemoteControlDMXUserData.h, строка 55 · prototype

```
void URemoteControlDMXUserData::SetDMXLibrary(UDMXLibrary * NewDMXLibrary)
```

[Разбор связанной реализации](symbols-0900.md#sym-899246)

Комментарий исходника

```
Sets the DMX Library held with this user data. Only valid DMX Libraries can be set.
```

<a id="sym-899162"></a>

## URemoteControlDMXUserData::GetDMXLibraryProxy

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/RemoteControlDMXUserData.h, строка 58 · function

```
URemoteControlDMXLibraryProxy * URemoteControlDMXUserData::GetDMXLibraryProxy() const
```

AST · строки 58–58

```
58 Возвращает DMXLibraryProxy
```

<a id="sym-899163"></a>

## URemoteControlDMXUserData::GetPreset

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/RemoteControlDMXUserData.h, строка 61 · prototype

```
URemoteControlPreset * URemoteControlDMXUserData::GetPreset() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899247)

Комментарий исходника

```
Returns the remote control preset this user data resides in
```

<a id="sym-899164"></a>

## URemoteControlDMXUserData::SetPatchGroupMode

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/RemoteControlDMXUserData.h, строка 64 · prototype

```
void URemoteControlDMXUserData::SetPatchGroupMode(ERemoteControlDMXPatchGroupMode NewPatchGroupMode)
```

[Разбор связанной реализации](symbols-0900.md#sym-899251)

Комментарий исходника

```
Sets the patch group mode
```

<a id="sym-899165"></a>

## URemoteControlDMXUserData::GetPatchGroupMode

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/RemoteControlDMXUserData.h, строка 67 · function

```
ERemoteControlDMXPatchGroupMode URemoteControlDMXUserData::GetPatchGroupMode() const
```

AST · строки 67–67

```
67 Возвращает PatchGroupMode
```

<a id="sym-899166"></a>

## URemoteControlDMXUserData::IsAutoPatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/RemoteControlDMXUserData.h, строка 70 · function

```
bool URemoteControlDMXUserData::IsAutoPatch() const
```

AST · строки 70–70

```
70 Возвращает bAutoPatch
```

<a id="sym-899167"></a>

## URemoteControlDMXUserData::SetAutoPatchEnabled

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/RemoteControlDMXUserData.h, строка 73 · prototype

```
void URemoteControlDMXUserData::SetAutoPatchEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0900.md#sym-899248)

Комментарий исходника

```
Sets if auto patching is enabled
```

<a id="sym-899168"></a>

## URemoteControlDMXUserData::SetAutoAssignFromUniverse

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/RemoteControlDMXUserData.h, строка 76 · prototype

```
void URemoteControlDMXUserData::SetAutoAssignFromUniverse(const int32 NewAutoAssignFromUniverse)
```

[Разбор связанной реализации](symbols-0900.md#sym-899250)

Комментарий исходника

```
Sets the universe from where patches should be generated.
```

<a id="sym-899169"></a>

## URemoteControlDMXUserData::GetAutoAssignFromUniverse

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/RemoteControlDMXUserData.h, строка 79 · prototype

```
int32 URemoteControlDMXUserData::GetAutoAssignFromUniverse() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899249)

Комментарий исходника

```
Returns the universe from where patches should be generated.
```

<a id="sym-899170"></a>

## URemoteControlDMXUserData::GetDMXLibraryMemberNameChecked

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/RemoteControlDMXUserData.h, строка 83 · function

```
const FName URemoteControlDMXUserData::GetDMXLibraryMemberNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами URemoteControlDMXUserData, DMXLibrary. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает GET_MEMBER_NAME_CHECKED(URemoteControlDMXUserData, DMXLibrary)
```

<a id="sym-899171"></a>

## URemoteControlDMXUserData::GetAutoPatchMemberNameChecked

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/RemoteControlDMXUserData.h, строка 84 · function

```
const FName URemoteControlDMXUserData::GetAutoPatchMemberNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами URemoteControlDMXUserData, DMXLibrary. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает GET_MEMBER_NAME_CHECKED(URemoteControlDMXUserData, DMXLibrary)
```

<a id="sym-899172"></a>

## URemoteControlDMXUserData::EnsureValidDMXLibrary

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/RemoteControlDMXUserData.h, строка 89 · prototype

```
void URemoteControlDMXUserData::EnsureValidDMXLibrary()
```

[Разбор связанной реализации](symbols-0900.md#sym-899252)

Комментарий исходника

```
Tests if there is a DMX Library, creates a new one if it is null
```

<a id="sym-899173"></a>

## URemoteControlDMXUserData::TryUpgradeFromLegacy

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Internal/RemoteControlDMXUserData.h, строка 93 · prototype

```
void URemoteControlDMXUserData::TryUpgradeFromLegacy()
```

[Разбор связанной реализации](symbols-0900.md#sym-899253)

Комментарий исходника

```
Upgrades assets created before 5.5 that did not use a DMX library
```

<a id="sym-899174"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::FRemoteControlDMXControlledProperty

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXControlledProperty.cpp, строка 11 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::FRemoteControlDMXControlledProperty(const TSharedRef<const FRemoteControlProperty> InExposedProperty)
```

AST · строки 11–29

```
12 Инициализирует — : ExposedProperty(InExposedProperty)
14 Вызывает Algo::TransformIf(ExposedProperty->ProtocolBindings, Entities, [](const FRemoteControlProtocolBinding& Binding) { return Binding.GetProtocolName() == FRemoteControlProtocolDMX::ProtocolName && Binding.GetRemoteControlProtocolEntityPtr().IsValid() && Binding.GetRemoteControlProtocolEntityPtr()->IsValid(); }, [](const FRemoteControlProtocolBinding& Binding) { return Binding.GetRemoteControlProtocolEntityPtr().ToSharedRef(); })
27 Вызывает InitializeNewEntities()
28 Вызывает UnifyEntities()
```

<a id="sym-899175"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::FRemoteControlDMXControlledProperty::__anoncec8b9710102

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXControlledProperty.cpp, строка 16 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::FRemoteControlDMXControlledProperty::__anoncec8b9710102(const FRemoteControlProtocolBinding& Binding)
```

Лямбда AST · строки 16–21

```
15 Захват лямбды — []
17 Возвращает Binding.GetProtocolName() == FRemoteControlProtocolDMX::ProtocolName && Binding.GetRemoteControlProtocolEntityPtr().IsValid() && Binding.GetRemoteControlProtocolEntityPtr()->IsValid()
```

<a id="sym-899176"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::FRemoteControlDMXControlledProperty::__anoncec8b9710202

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXControlledProperty.cpp, строка 23 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::FRemoteControlDMXControlledProperty::__anoncec8b9710202(const FRemoteControlProtocolBinding& Binding)
```

Лямбда AST · строки 23–25

```
22 Захват лямбды — []
24 Возвращает Binding.GetRemoteControlProtocolEntityPtr().ToSharedRef()
```

<a id="sym-899177"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::GetOwnerActor

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXControlledProperty.cpp, строка 31 · function

```
const UObject * UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::GetOwnerActor() const
```

AST · строки 31–51

```
33 Объявляет — const UObject* BoundObject = ExposedProperty->GetBoundObject();
34 Если (!BoundObject)
36   Возвращает nullptr
39 Если (const AActor* OwnerActor = BoundObject->GetTypedOuter<AActor>())
41   Возвращает OwnerActor
43 Иначе
43   Если (const AActor* Actor = Cast<AActor>(BoundObject))
45     Возвращает Actor
47   Иначе
49     Возвращает BoundObject
```

<a id="sym-899178"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::GetFixturePatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXControlledProperty.cpp, строка 53 · function

```
UDMXEntityFixturePatch * UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::GetFixturePatch() const
```

AST · строки 53–57

```
55 Объявляет — const FRemoteControlDMXProtocolEntity* FirstDMXEntity = !Entities.IsEmpty() && Entities[0]->IsValid() ? Entities[0]->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
56 Возвращает FirstDMXEntity ? FirstDMXEntity->ExtraSetting.FixturePatchReference.GetFixturePatch() : nullptr
```

<a id="sym-899179"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::GetEntityIndexChecked

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXControlledProperty.cpp, строка 59 · function

```
int32 UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::GetEntityIndexChecked(const TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>> & Entity)
```

AST · строки 59–65

```
61 Объявляет — const int32 EntityIndex = Entities.IndexOfByKey(Entity);
62 Вызывает check(EntityIndex != INDEX_NONE)
64 Возвращает EntityIndex
```

<a id="sym-899180"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::InitializeNewEntities

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXControlledProperty.cpp, строка 67 · function

```
void UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::InitializeNewEntities()
```

AST · строки 67–176

```
69 Цикл — for (int32 EntityIndex = 0; EntityIndex < Entities.Num(); EntityIndex++)
71   Объявляет — FRemoteControlDMXProtocolEntity* DMXEntity = Entities[EntityIndex]->IsValid() ? Entities[EntityIndex]->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
72   Если (!DMXEntity)
74     Переходит к следующей итерации — continue;
77   Если (DMXEntity->ExtraSetting.FunctionIndex == INDEX_NONE)
79     Объявляет — const FString AttributeName = [&DMXEntity, EntityIndex, this]() { const FString FieldPathInfo = ExposedProperty->FieldPathInfo.ToString(); if (Entities.Num() == 1) { // Use the fielpath info for single entities return FString::Printf(TEXT("%s"), *FieldPathInfo); } else if (Entities.Num() <= 3 && (FieldPathInfo.Contains(TEXT("Location")) || FieldPathInfo.Contains(TEXT("Scale")))) { // Use XYZ for entities containing "Location" or "Scale" and up to 3 components FString VectorComponent; if (DMXEntity->HasMask(ERCMask::MaskA)) { VectorComponent += TEXT("X"); } if (DMXEntity->HasMask(ERCMask::MaskB)) { VectorComponent += TEXT("Y"); } if (DMXEntity->HasMask(ERCMask::MaskC)) { VectorComponent += TEXT("Z"); } return VectorComponent.IsEmpty() ? *FieldPathInfo : FString::Printf(TEXT("%s_%s"), *FieldPathInfo, *VectorComponent); } else if (Entities.Num() <= 3 && FieldPathInfo.Contains(TEXT("Rotation"))) { // Use Yaw, Pitch, Roll for entities containing "Rotation" and up to 3 components FString VectorComponent; if (DMXEntity->HasMask(ERCMask::MaskA)) { VectorComponent += TEXT("Roll"); } if (DMXEntity->HasMask(ERCMask::MaskB)) { VectorComponent += TEXT("Pitch"); } if (DMXEntity->HasMask(ERCMask::MaskC)) { VectorComponent += TEXT("Yaw"); } return VectorComponent.IsEmpty() ? *FieldPathInfo : FString::Printf(TEXT("%s_%s"), *FieldPathInfo, *VectorComponent); } else if (Entities.Num() <= 4 && FieldPathInfo.Contains(TEXT("Color"))) { // Use RGBA for entities containing "Color" and up to 4 components FString ColorComponent; if (DMXEntity->HasMask(ERCMask::MaskA)) { ColorComponent += TEXT("R"); } if (DMXEntity->HasMask(ERCMask::MaskB)) { ColorComponent += TEXT("G"); } if (DMXEntity->HasMask(ERCMask::MaskC)) { ColorComponent += TEXT("B"); } if (DMXEntity->HasMask(ERCMask::MaskD)) { ColorComponent += TEXT("A"); } return ColorComponent.IsEmpty() ? *FieldPathInfo : FString::Printf(TEXT("%s_%s"), *FieldPathInfo, *ColorComponent); } else { // For other multi dimensional entities append the entity index return FString::Printf(TEXT("%s%i"), *FieldPathInfo, EntityIndex + 1); } }();
172     Записывает в DMXEntity->ExtraSetting.AttributeName значение *AttributeName
173     Записывает в DMXEntity->ExtraSetting.FunctionIndex значение EntityIndex
```

<a id="sym-899181"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::InitializeNewEntities::__anoncec8b9710302

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXControlledProperty.cpp, строка 80 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::InitializeNewEntities::__anoncec8b9710302()
```

Лямбда AST · строки 80–170

```
79 Захват лямбды — [&DMXEntity, EntityIndex, this]
81 Объявляет — const FString FieldPathInfo = ExposedProperty->FieldPathInfo.ToString();
82 Если (Entities.Num() == 1)
85   Возвращает FString::Printf(TEXT("%s"), *FieldPathInfo)
87 Иначе
87   Если (Entities.Num() <= 3 && (FieldPathInfo.Contains(TEXT("Location")) || FieldPathInfo.Contains(TEXT("Scale"))))
91     Объявляет — FString VectorComponent;
92     Если (DMXEntity->HasMask(ERCMask::MaskA))
94       Обновляет VectorComponent операцией += с TEXT("X")
97     Если (DMXEntity->HasMask(ERCMask::MaskB))
99       Обновляет VectorComponent операцией += с TEXT("Y")
102     Если (DMXEntity->HasMask(ERCMask::MaskC))
104       Обновляет VectorComponent операцией += с TEXT("Z")
107     Возвращает VectorComponent.IsEmpty() ? *FieldPathInfo : FString::Printf(TEXT("%s_%s"), *FieldPathInfo, *VectorComponent)
111   Иначе
111     Если (Entities.Num() <= 3 && FieldPathInfo.Contains(TEXT("Rotation")))
115       Объявляет — FString VectorComponent;
116       Если (DMXEntity->HasMask(ERCMask::MaskA))
118         Обновляет VectorComponent операцией += с TEXT("Roll")
121       Если (DMXEntity->HasMask(ERCMask::MaskB))
123         Обновляет VectorComponent операцией += с TEXT("Pitch")
126       Если (DMXEntity->HasMask(ERCMask::MaskC))
128         Обновляет VectorComponent операцией += с TEXT("Yaw")
131       Возвращает VectorComponent.IsEmpty() ? *FieldPathInfo : FString::Printf(TEXT("%s_%s"), *FieldPathInfo, *VectorComponent)
135     Иначе
135       Если (Entities.Num() <= 4 && FieldPathInfo.Contains(TEXT("Color")))
139         Объявляет — FString ColorComponent;
140         Если (DMXEntity->HasMask(ERCMask::MaskA))
142           Обновляет ColorComponent операцией += с TEXT("R")
145         Если (DMXEntity->HasMask(ERCMask::MaskB))
147           Обновляет ColorComponent операцией += с TEXT("G")
150         Если (DMXEntity->HasMask(ERCMask::MaskC))
152           Обновляет ColorComponent операцией += с TEXT("B")
156         Если (DMXEntity->HasMask(ERCMask::MaskD))
158           Обновляет ColorComponent операцией += с TEXT("A")
161         Возвращает ColorComponent.IsEmpty() ? *FieldPathInfo : FString::Printf(TEXT("%s_%s"), *FieldPathInfo, *ColorComponent)
165       Иначе
168         Возвращает FString::Printf(TEXT("%s%i"), *FieldPathInfo, EntityIndex + 1)
```

<a id="sym-899182"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::UnifyEntities

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXControlledProperty.cpp, строка 178 · function

```
void UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::UnifyEntities()
```

AST · строки 178–205

```
180 Объявляет — const FRemoteControlDMXProtocolEntity* FirstDMXEntity = !Entities.IsEmpty() && Entities[0]->IsValid() ? Entities[0]->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
181 Если (!FirstDMXEntity)
183   Завершает вызов без значения
186 Объявляет — UDMXEntityFixturePatch* UnifiedFixturePatch = FirstDMXEntity->ExtraSetting.FixturePatchReference.GetFixturePatch();
187 Объявляет — const bool bUnifiedIsPrimaryPatch = FirstDMXEntity->ExtraSetting.bIsPrimaryPatch;
189 Перебор — for (const TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>& Entity : Entities)
191   Объявляет — FRemoteControlDMXProtocolEntity* DMXEntity = Entity->IsValid() ? Entity->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
192   Если (!DMXEntity || DMXEntity == FirstDMXEntity)
194     Переходит к следующей итерации — continue;
198   Если (DMXEntity->ExtraSetting.FixturePatchReference.GetFixturePatch() != UnifiedFixturePatch || DMXEntity->ExtraSetting.bIsPrimaryPatch != bUnifiedIsPrimaryPatch)
201     Записывает в DMXEntity->ExtraSetting.FixturePatchReference значение UnifiedFixturePatch
202     Записывает в DMXEntity->ExtraSetting.bIsPrimaryPatch значение bUnifiedIsPrimaryPatch
```

<a id="sym-899183"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::GetSubobjectPath

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXControlledProperty.cpp, строка 207 · function

```
FString UE::RemoteControl::DMX::FRemoteControlDMXControlledProperty::GetSubobjectPath() const
```

AST · строки 207–219

```
209 Если (const UObject* OwnerObject = GetOwnerActor())
211   Объявляет — const FString OwnerName = OwnerObject->GetFName().ToString();
212   Объявляет — const FString BindingPath = ExposedProperty->GetLastBindingPath().ToString();
214   Объявляет — const int32 OwnerNameIndex = BindingPath.Find(OwnerName + TEXT("."));
215   Возвращает BindingPath.RightChop(OwnerNameIndex + OwnerName.Len() + 1)
218 Возвращает TEXT("")
```

<a id="sym-899184"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledPropertyPatch::FRemoteControlDMXControlledPropertyPatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXControlledPropertyPatch.cpp, строка 17 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXControlledPropertyPatch::FRemoteControlDMXControlledPropertyPatch(URemoteControlDMXUserData & DMXUserData,const TArray<TSharedRef<FRemoteControlDMXControlledProperty>> & InDMXControlledProperties)
```

AST · строки 17–26

```
20 Инициализирует — : DMXControlledProperties(InDMXControlledProperties)
22 Ветка препроцессора — #if WITH_EDITOR
24   Вызывает UDMXEntityFixtureType::GetOnFixtureTypeChanged().AddRaw(this, &FRemoteControlDMXControlledPropertyPatch::OnFixtureTypeChanged)
```

<a id="sym-899185"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledPropertyPatch::~FRemoteControlDMXControlledPropertyPatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXControlledPropertyPatch.cpp, строка 28 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXControlledPropertyPatch::~FRemoteControlDMXControlledPropertyPatch()
```

AST · строки 28–31

```
30 Вызывает UDMXEntityFixtureType::GetOnFixtureTypeChanged().RemoveAll(this)
```

<a id="sym-899186"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledPropertyPatch::GetFixturePatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXControlledPropertyPatch.cpp, строка 33 · function

```
UDMXEntityFixturePatch * UE::RemoteControl::DMX::FRemoteControlDMXControlledPropertyPatch::GetFixturePatch() const
```

AST · строки 33–36

```
35 Возвращает DMXControlledProperties.IsEmpty() ? nullptr : DMXControlledProperties[0]->GetFixturePatch()
```

<a id="sym-899187"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledPropertyPatch::GetOwnerActor

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXControlledPropertyPatch.cpp, строка 38 · function

```
const UObject * UE::RemoteControl::DMX::FRemoteControlDMXControlledPropertyPatch::GetOwnerActor() const
```

AST · строки 38–41

```
40 Возвращает DMXControlledProperties.IsEmpty() ? nullptr : DMXControlledProperties[0]->GetOwnerActor()
```

<a id="sym-899188"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledPropertyPatch::OnFixtureTypeChanged

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXControlledPropertyPatch.cpp, строка 44 · function

```
void UE::RemoteControl::DMX::FRemoteControlDMXControlledPropertyPatch::OnFixtureTypeChanged(const UDMXEntityFixtureType * ChangedFixtureType)
```

AST · строки 44–84

```
46 Объявляет — UDMXEntityFixturePatch* FixturePatch = GetFixturePatch();
47 Если (!FixturePatch || FixturePatch->GetFixtureType() != ChangedFixtureType)
49   Завершает вызов без значения
53 Перебор — for (const TSharedRef<FRemoteControlDMXControlledProperty>& DMXControlledProperty : DMXControlledProperties)
55   Перебор — for (const TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>& Entity : DMXControlledProperty->GetEntities())
57     Объявляет — FRemoteControlDMXProtocolEntity* DMXEntity = Entity->IsValid() ? Entity->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
58     Объявляет — const FDMXFixtureMode* ModePtr = FixturePatch ? FixturePatch->GetActiveMode() : nullptr;
59     Если (!DMXEntity || !ModePtr)
61       Переходит к следующей итерации — continue;
64     Объявляет — const FDMXFixtureFunction* FunctionPtr = Algo::FindBy(ModePtr->Functions, DMXEntity->ExtraSetting.AttributeName, &FDMXFixtureFunction::Attribute);
65     Если (FunctionPtr)
68       Записывает в DMXEntity->ExtraSetting.FunctionIndex значение ModePtr->Functions.IndexOfByPredicate( [&FunctionPtr](const FDMXFixtureFunction& Function) { return &Function == FunctionPtr; })
75     Если (ensureMsgf(ModePtr->Functions.IsValidIndex(DMXEntity->ExtraSetting.FunctionIndex), TEXT("Unexpected cannot find function for remote control protocol DMX entity. Cannot update entity.")))
78       Записывает в DMXEntity->ExtraSetting.AttributeName значение ModePtr->Functions[DMXEntity->ExtraSetting.FunctionIndex].Attribute.Name
79       Записывает в DMXEntity->ExtraSetting.DataType значение ModePtr->Functions[DMXEntity->ExtraSetting.FunctionIndex].DataType
80       Записывает в DMXEntity->ExtraSetting.bUseLSB значение ModePtr->Functions[DMXEntity->ExtraSetting.FunctionIndex].bUseLSBMode
```

<a id="sym-899189"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXControlledPropertyPatch::OnFixtureTypeChanged::__anon9ac965210102

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXControlledPropertyPatch.cpp, строка 70 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXControlledPropertyPatch::OnFixtureTypeChanged::__anon9ac965210102(const FDMXFixtureFunction& Function)
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [&FunctionPtr]
71 Возвращает &Function == FunctionPtr
```

<a id="sym-899190"></a>

## URemoteControlDMXLibraryProxy::PostInitProperties

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 26 · function

```
void URemoteControlDMXLibraryProxy::PostInitProperties()
```

AST · строки 26–48

```
28 Вызывает Super::PostInitProperties()
30 Если (IsTemplate())
32   Завершает вызов без значения
35 Объявляет — URemoteControlPreset* Preset = Cast<URemoteControlPreset>(GetMutableDMXUserDataChecked().GetOuter());
36 Если (!ensureMsgf(Preset, TEXT("Invalid outer preset for DMX library proxy. Cannot initialize proxy.")))
38   Завершает вызов без значения
41 Вызывает URemoteControlPreset::OnPostLoadRemoteControlPreset.AddUObject(this, &URemoteControlDMXLibraryProxy::OnPostLoadRemoteControlPreset)
42 Вызывает Preset->OnEntityExposed().AddUObject(this, &URemoteControlDMXLibraryProxy::OnEntityExposedOrUnexposed)
43 Вызывает Preset->OnEntityUnexposed().AddUObject(this, &URemoteControlDMXLibraryProxy::OnEntityExposedOrUnexposed)
44 Вызывает Preset->OnEntityRebind().AddUObject(this, &URemoteControlDMXLibraryProxy::OnEntityRebind)
45 Вызывает Preset->OnEntitiesUpdated().AddUObject(this, &URemoteControlDMXLibraryProxy::OnEntitiesUpdated)
47 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.AddUObject(this, &URemoteControlDMXLibraryProxy::OnPostLoadMapWithWorld)
```

<a id="sym-899191"></a>

## URemoteControlDMXLibraryProxy::PostLoad

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 50 · function

```
void URemoteControlDMXLibraryProxy::PostLoad()
```

AST · строки 50–58

```
52 Вызывает Super::PostLoad()
54 Если (!IsTemplate())
56   Вызывает UpdatePropertyPatches()
```

<a id="sym-899192"></a>

## URemoteControlDMXLibraryProxy::GetDMXLibrary

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 60 · function

```
UDMXLibrary * URemoteControlDMXLibraryProxy::GetDMXLibrary() const
```

AST · строки 60–71

```
62 Объявляет — URemoteControlDMXUserData* DMXUserData = Cast<URemoteControlDMXUserData>(GetOuter());
63 Объявляет — UDMXLibrary* DMXLibrary = DMXUserData ? DMXUserData->GetDMXLibrary() : nullptr;
64 Если (!ensureMsgf(DMXUserData, TEXT("Invalid outer for URemoteControlDMXUserData. The proxy expects URemoteControlDMXUserData resp. URemoteControlPreset as its outers.")) || !ensureMsgf(DMXLibrary, TEXT("Unexpected URemoteControlDMXUserData has no valid DMX Library.")))
67   Возвращает nullptr
70 Возвращает DMXLibrary
```

<a id="sym-899193"></a>

## URemoteControlDMXLibraryProxy::RequestRefresh

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 73 · function

```
void URemoteControlDMXLibraryProxy::RequestRefresh()
```

AST · строки 73–82

```
76 Если (!RefreshDelegateHandle.IsValid())
78   Вызывает UnbindOnFixturePatchesReceived()
80   Записывает в RefreshDelegateHandle значение FCoreDelegates::OnEndFrame.AddUObject(this, &URemoteControlDMXLibraryProxy::Refresh)
```

<a id="sym-899194"></a>

## URemoteControlDMXLibraryProxy::Refresh

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 84 · function

```
void URemoteControlDMXLibraryProxy::Refresh()
```

AST · строки 84–127

```
86 Объявляет — using namespace UE::RemoteControl::DMX;
88 Вызывает RefreshDelegateHandle.Reset()
89 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
92 Если (!IsValidChecked(this))
94   Завершает вызов без значения
97 Объявляет — URemoteControlDMXUserData* DMXUserData = Cast<URemoteControlDMXUserData>(GetOuter());
98 Объявляет — URemoteControlPreset* Preset = DMXUserData ? Cast<URemoteControlPreset>(DMXUserData->GetOuter()) : nullptr;
100 Если (Preset)
102   Вызывает UnbindOnFixturePatchesReceived()
104   Ветка препроцессора — #if WITH_EDITOR
106     Объявляет — const bool bIsDirty = Preset && Preset->GetPackage() && Preset->GetPackage()->IsDirty();
107     Если (bIsDirty)
109       Вызывает OnPrePropertyPatchesChanged.Broadcast(Preset)
113   Вызывает UpdatePropertyPatches()
115   Ветка препроцессора — #if WITH_EDITOR
116     Если (bIsDirty)
118       Вызывает OnPostPropertyPatchesChanged.Broadcast()
121       Вызывает UpdateEntitiesObserver()
125   Вызывает BindOnFixturePatchesReceived()
```

<a id="sym-899195"></a>

## URemoteControlDMXLibraryProxy::Reset

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 129 · function

```
void URemoteControlDMXLibraryProxy::Reset()
```

AST · строки 129–137

```
132 Вызывает RefreshDelegateHandle.Reset()
133 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
136 Вызывает PropertyPatches.Reset()
```

<a id="sym-899196"></a>

## URemoteControlDMXLibraryProxy::ClearFixturePatches

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 140 · function

```
void URemoteControlDMXLibraryProxy::ClearFixturePatches()
```

AST · строки 140–157

```
142 Перебор — for (const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& PropertyPatch : PropertyPatches)
144   Перебор — for (const TSharedRef<FRemoteControlDMXControlledProperty>& DMXControlledProperty : PropertyPatch->GetDMXControlledProperties())
146     Перебор — for (const TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>& Entity : DMXControlledProperty->GetEntities())
148       Объявляет — FRemoteControlDMXProtocolEntity* DMXEntity = Entity->IsValid() ? Entity->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
149       Если (!DMXEntity)
151         Переходит к следующей итерации — continue;
153       Записывает в DMXEntity->ExtraSetting.FixturePatchReference значение nullptr
```

<a id="sym-899197"></a>

## URemoteControlDMXLibraryProxy::FindPatchesThatExceedUniverseSize

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 161 · function

```
TArray<UDMXEntityFixturePatch * > URemoteControlDMXLibraryProxy::FindPatchesThatExceedUniverseSize() const
```

AST · строки 161–177

```
163 Объявляет — const URemoteControlDMXUserData& DMXUserData = GetDMXUserDataChecked();
164 Объявляет — const ERemoteControlDMXPatchGroupMode PatchGroupMode = DMXUserData.GetPatchGroupMode();
166 Объявляет — TArray<UDMXEntityFixturePatch*> PatchesThatExceedUniverseSize;
167 Перебор — for (const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& PropertyPatch : PropertyPatches)
169   Объявляет — UDMXEntityFixturePatch* FixturePatch = PropertyPatch->GetFixturePatch();
170   Если (FixturePatch && FixturePatch->GetChannelSpan() > DMX_UNIVERSE_SIZE)
172     Вызывает PatchesThatExceedUniverseSize.Add(FixturePatch)
176 Возвращает PatchesThatExceedUniverseSize
```

<a id="sym-899198"></a>

## URemoteControlDMXLibraryProxy::UpdatePropertyPatches

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 180 · function

```
void URemoteControlDMXLibraryProxy::UpdatePropertyPatches()
```

AST · строки 180–262

```
182 Объявляет — URemoteControlDMXUserData& DMXUserData = GetMutableDMXUserDataChecked();
183 Объявляет — UDMXLibrary* DMXLibrary = DMXUserData.GetDMXLibrary();
184 Если (!ensureMsgf(DMXLibrary, TEXT("Cannot create remote control DMX patches, library is invalid.")))
186   Завершает вызов без значения
189 Объявляет — const TSharedPtr<FRemoteControlProtocolDMX> DMXProtocol = StaticCastSharedPtr<FRemoteControlProtocolDMX>(IRemoteControlProtocolModule::Get().GetProtocolByName(FRemoteControlProtocolDMX::ProtocolName));
190 Если (!ensureMsgf(DMXProtocol.IsValid(), TEXT("Cannot create remote control DMX patches, DMX protocol is not available")))
192   Завершает вызов без значения
196 Объявляет — auto IsValidDMXBinding = [ProtocolBindings = DMXProtocol->GetProtocolBindings()](const FRemoteControlProtocolBinding& InBinding)->bool { return InBinding.GetProtocolName() == FRemoteControlProtocolDMX::ProtocolName && ProtocolBindings.ContainsByPredicate(FRemoteControlProtocol::CreateProtocolComparator(InBinding.GetPropertyId())); };
204 Объявляет — TArray<TSharedRef<FRemoteControlProperty>> ExposedProperties = GetExposedProperties();
206 Объявляет — TArray<TSharedRef<FRemoteControlDMXControlledProperty>> DMXControlledProperties;
207 Вызывает Algo::TransformIf(ExposedProperties, DMXControlledProperties, [&IsValidDMXBinding](const TSharedRef<FRemoteControlProperty>& ExposedProperty) { const bool bValidPreset = ExposedProperty->GetOwner() != nullptr; const bool bValidBoundObject = ExposedProperty->GetBoundObject() != nullptr; const bool bHasValidDMXBindings = Algo::AnyOf(ExposedProperty->ProtocolBindings, IsValidDMXBinding); return bValidPreset && bValidBoundObject && bHasValidDMXBindings; }, [](const TSharedRef<FRemoteControlProperty>& ExposedProperty) { return MakeShared<FRemoteControlDMXControlledProperty>(ExposedProperty); })
225 Объявляет — const ERemoteControlDMXPatchGroupMode PatchGroupMode = DMXUserData.GetPatchGroupMode();
227 Если (PatchGroupMode == ERemoteControlDMXPatchGroupMode::GroupByProperty)
229   Объявляет — TArray<TSharedRef<FRemoteControlDMXControlledPropertyPatch>> PerPropertyPatches;
230   Вызывает Algo::Transform(DMXControlledProperties, PerPropertyPatches, [&DMXUserData](const TSharedRef<FRemoteControlDMXControlledProperty>& DMXControlledProperty) { return MakeShared<FRemoteControlDMXControlledPropertyPatch>(DMXUserData, TArray<TSharedRef<FRemoteControlDMXControlledProperty>>({ DMXControlledProperty })); })
236   Записывает в PropertyPatches значение PerPropertyPatches
238 Иначе
238   Если (PatchGroupMode == ERemoteControlDMXPatchGroupMode::GroupByOwner)
240     Объявляет — TMap<const UObject*, TArray<TSharedRef<FRemoteControlDMXControlledProperty>>> OwnerToPropertiesMap;
241     Перебор — for (const TSharedRef<FRemoteControlDMXControlledProperty>& DMXControlledProperty : DMXControlledProperties)
243       Объявляет — const UObject* Owner = DMXControlledProperty->GetOwnerActor();
244       Если (ensureMsgf(Owner, TEXT("Cannot group property by owner. Property has no valid bound object.")))
246         Вызывает OwnerToPropertiesMap.FindOrAdd(Owner).Add(DMXControlledProperty)
250     Объявляет — TArray<TSharedRef<FRemoteControlDMXControlledPropertyPatch>> PatchesGroupedByOwner;
251     Вызывает Algo::Transform(OwnerToPropertiesMap, PatchesGroupedByOwner, [&DMXUserData](const TTuple<const UObject*, TArray<TSharedRef<FRemoteControlDMXControlledProperty>>>& ObjectToPropertiesPair) { return MakeShared<FRemoteControlDMXControlledPropertyPatch>(DMXUserData, ObjectToPropertiesPair.Value); })
256     Записывает в PropertyPatches значение PatchesGroupedByOwner
258   Иначе
260     Вызывает ensureMsgf(0, TEXT("Unhandled patch mode, cannot create DMX patch for Remote Control Preset"))
```

<a id="sym-899199"></a>

## URemoteControlDMXLibraryProxy::UpdatePropertyPatches::__anon5265fc6d0102

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 198 · function

```
bool URemoteControlDMXLibraryProxy::UpdatePropertyPatches::__anon5265fc6d0102(const FRemoteControlProtocolBinding& InBinding)
```

Лямбда AST · строки 198–201

```
197 Захват лямбды — [ProtocolBindings = DMXProtocol->GetProtocolBindings()]
199 Возвращает InBinding.GetProtocolName() == FRemoteControlProtocolDMX::ProtocolName && ProtocolBindings.ContainsByPredicate(FRemoteControlProtocol::CreateProtocolComparator(InBinding.GetPropertyId()))
```

<a id="sym-899200"></a>

## URemoteControlDMXLibraryProxy::UpdatePropertyPatches::__anon5265fc6d0202

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 209 · function

```
URemoteControlDMXLibraryProxy::UpdatePropertyPatches::__anon5265fc6d0202(const TSharedRef<FRemoteControlProperty>& ExposedProperty)
```

Лямбда AST · строки 209–218

```
208 Захват лямбды — [&IsValidDMXBinding]
210 Объявляет — const bool bValidPreset = ExposedProperty->GetOwner() != nullptr;
211 Объявляет — const bool bValidBoundObject = ExposedProperty->GetBoundObject() != nullptr;
212 Объявляет — const bool bHasValidDMXBindings = Algo::AnyOf(ExposedProperty->ProtocolBindings, IsValidDMXBinding);
214 Возвращает bValidPreset && bValidBoundObject && bHasValidDMXBindings
```

<a id="sym-899201"></a>

## URemoteControlDMXLibraryProxy::UpdatePropertyPatches::__anon5265fc6d0302

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 220 · function

```
URemoteControlDMXLibraryProxy::UpdatePropertyPatches::__anon5265fc6d0302(const TSharedRef<FRemoteControlProperty>& ExposedProperty)
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — []
221 Возвращает MakeShared<FRemoteControlDMXControlledProperty>(ExposedProperty)
```

<a id="sym-899202"></a>

## URemoteControlDMXLibraryProxy::UpdatePropertyPatches::__anon5265fc6d0402

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 232 · function

```
URemoteControlDMXLibraryProxy::UpdatePropertyPatches::__anon5265fc6d0402(const TSharedRef<FRemoteControlDMXControlledProperty>& DMXControlledProperty)
```

Лямбда AST · строки 232–234

```
231 Захват лямбды — [&DMXUserData]
233 Возвращает MakeShared<FRemoteControlDMXControlledPropertyPatch>(DMXUserData, TArray<TSharedRef<FRemoteControlDMXControlledProperty>>({ DMXControlledProperty }))
```

<a id="sym-899203"></a>

## URemoteControlDMXLibraryProxy::UpdatePropertyPatches::__anon5265fc6d0502

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 252 · function

```
URemoteControlDMXLibraryProxy::UpdatePropertyPatches::__anon5265fc6d0502(const TTuple<const UObject*, TArray<TSharedRef<FRemoteControlDMXControlledProperty>>>& ObjectToPropertiesPair)
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — [&DMXUserData]
253 Возвращает MakeShared<FRemoteControlDMXControlledPropertyPatch>(DMXUserData, ObjectToPropertiesPair.Value)
```

<a id="sym-899204"></a>

## URemoteControlDMXLibraryProxy::BindOnFixturePatchesReceived

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 264 · function

```
void URemoteControlDMXLibraryProxy::BindOnFixturePatchesReceived()
```

AST · строки 264–277

```
266 Объявляет — TArray<UDMXEntityFixturePatch*> FixturePatches = GetFixturePatches();
267 Перебор — for (UDMXEntityFixturePatch* FixturePatch : FixturePatches)
269   Если (!FixturePatch || FixturePatch->OnFixturePatchReceivedDMX.Contains(this, GET_FUNCTION_NAME_CHECKED(URemoteControlDMXLibraryProxy, OnFixturePatchReceived)))
272     Переходит к следующей итерации — continue;
275   Вызывает FixturePatch->OnFixturePatchReceivedDMX.AddDynamic(this, &URemoteControlDMXLibraryProxy::OnFixturePatchReceived)
```

<a id="sym-899205"></a>

## URemoteControlDMXLibraryProxy::UnbindOnFixturePatchesReceived

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 279 · function

```
void URemoteControlDMXLibraryProxy::UnbindOnFixturePatchesReceived()
```

AST · строки 279–292

```
281 Объявляет — TArray<UDMXEntityFixturePatch*> FixturePatches = GetFixturePatches();
282 Перебор — for (UDMXEntityFixturePatch* FixturePatch : FixturePatches)
284   Если (!FixturePatch || !FixturePatch->OnFixturePatchReceivedDMX.Contains(this, GET_FUNCTION_NAME_CHECKED(URemoteControlDMXLibraryProxy, OnFixturePatchReceived)))
287     Переходит к следующей итерации — continue;
290   Вызывает FixturePatch->OnFixturePatchReceivedDMX.RemoveAll(this)
```

<a id="sym-899206"></a>

## URemoteControlDMXLibraryProxy::UpdateEntitiesObserver

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 295 · function

```
void URemoteControlDMXLibraryProxy::UpdateEntitiesObserver()
```

AST · строки 295–307

```
297 Объявляет — TArray<TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>> Entities;
298 Перебор — for (const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& PropertyPatch : PropertyPatches)
300   Перебор — for (const TSharedRef<FRemoteControlDMXControlledProperty>& Property : PropertyPatch->GetDMXControlledProperties())
302     Вызывает Entities.Append(Property->GetEntities())
306 Записывает в EntitiesObserver значение MakeShared<FRemoteControlDMXProtocolEntityObserver>(Entities)
```

<a id="sym-899207"></a>

## URemoteControlDMXLibraryProxy::OnFixturePatchReceived

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 310 · function

```
void URemoteControlDMXLibraryProxy::OnFixturePatchReceived(UDMXEntityFixturePatch * FixturePatch,const FDMXNormalizedAttributeValueMap & ValuePerAttribute)
```

AST · строки 310–344

```
312 Объявляет — const TSharedPtr<IRemoteControlProtocol> DMXProtocol = IRemoteControlProtocolModule::Get().GetProtocolByName(FRemoteControlProtocolDMX::ProtocolName);
313 Если (!DMXProtocol.IsValid())
315   Завершает вызов без значения
318 Перебор — for (const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& PropertyPatch : PropertyPatches)
320   Если (PropertyPatch->GetFixturePatch() != FixturePatch)
322     Переходит к следующей итерации — continue;
325   Перебор — for (const TSharedRef<FRemoteControlDMXControlledProperty>& DMXControlledProperty : PropertyPatch->GetDMXControlledProperties())
327     Перебор — for (const TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>& Entity : DMXControlledProperty->GetEntities())
329       Объявляет — FRemoteControlDMXProtocolEntity* DMXEntity = Entity->IsValid() ? Entity->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
330       Если (!DMXEntity)
332         Переходит к следующей итерации — continue;
335       Объявляет — bool bSuccess = false;
336       Объявляет — const int32 DMXValue = FixturePatch->GetAttributeValue(DMXEntity->ExtraSetting.AttributeName, bSuccess);
337       Если (bSuccess)
339         Вызывает DMXProtocol->QueueValue(Entity, DMXValue)
```

<a id="sym-899208"></a>

## URemoteControlDMXLibraryProxy::GetFixturePatches

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 346 · function

```
TArray<UDMXEntityFixturePatch * > URemoteControlDMXLibraryProxy::GetFixturePatches() const
```

AST · строки 346–360

```
348 Объявляет — TArray<UDMXEntityFixturePatch*> FixturePatches;
349 Вызывает Algo::TransformIf(PropertyPatches, FixturePatches, [](const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& PropertyPatch) { return PropertyPatch->GetFixturePatch() != nullptr; }, [](const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& PropertyPatch) { return PropertyPatch->GetFixturePatch(); })
359 Возвращает FixturePatches
```

<a id="sym-899209"></a>

## URemoteControlDMXLibraryProxy::GetFixturePatches::__anon5265fc6d0602

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 351 · function

```
URemoteControlDMXLibraryProxy::GetFixturePatches::__anon5265fc6d0602(const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& PropertyPatch)
```

Лямбда AST · строки 351–353

```
350 Захват лямбды — []
352 Возвращает PropertyPatch->GetFixturePatch() != nullptr
```

<a id="sym-899210"></a>

## URemoteControlDMXLibraryProxy::GetFixturePatches::__anon5265fc6d0702

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 355 · function

```
URemoteControlDMXLibraryProxy::GetFixturePatches::__anon5265fc6d0702(const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& PropertyPatch)
```

Лямбда AST · строки 355–357

```
354 Захват лямбды — []
356 Возвращает PropertyPatch->GetFixturePatch()
```

<a id="sym-899211"></a>

## URemoteControlDMXLibraryProxy::GetExposedProperties

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 362 · function

```
TArray<TSharedRef<FRemoteControlProperty>> URemoteControlDMXLibraryProxy::GetExposedProperties() const
```

AST · строки 362–388

```
364 Объявляет — URemoteControlDMXUserData* DMXUserData = Cast<URemoteControlDMXUserData>(GetOuter());
365 Объявляет — URemoteControlPreset* Preset = DMXUserData ? Cast<URemoteControlPreset>(DMXUserData->GetOuter()) : nullptr;
367 Объявляет — UDMXLibrary* DMXLibrary = GetDMXLibrary();
368 Если (!ensureMsgf(DMXUserData, TEXT("Invalid outer for URemoteControlDMXUserData. The proxy expects URemoteControlDMXUserData resp. URemoteControlPreset as its outers.")) || !ensureMsgf(Preset, TEXT("Unexpected URemoteControlDMXUserData has no valid outer DMX User Data.")))
371   Возвращает {}
374 Объявляет — const TArray<TWeakPtr<FRemoteControlProperty>> WeakExposedProperties = Preset->GetExposedEntities<FRemoteControlProperty>();
376 Объявляет — TArray<TSharedRef<FRemoteControlProperty>> ExposedProperties;
377 Вызывает Algo::TransformIf(WeakExposedProperties, ExposedProperties, [](const TWeakPtr<FRemoteControlProperty>& WeakExposedProperty) { return WeakExposedProperty.IsValid(); }, [](const TWeakPtr<FRemoteControlProperty>& WeakExposedProperty) { return WeakExposedProperty.Pin().ToSharedRef(); })
387 Возвращает ExposedProperties
```

<a id="sym-899212"></a>

## URemoteControlDMXLibraryProxy::GetExposedProperties::__anon5265fc6d0802

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 379 · function

```
URemoteControlDMXLibraryProxy::GetExposedProperties::__anon5265fc6d0802(const TWeakPtr<FRemoteControlProperty>& WeakExposedProperty)
```

Лямбда AST · строки 379–381

```
378 Захват лямбды — []
380 Возвращает WeakExposedProperty.IsValid()
```

<a id="sym-899213"></a>

## URemoteControlDMXLibraryProxy::GetExposedProperties::__anon5265fc6d0902

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 383 · function

```
URemoteControlDMXLibraryProxy::GetExposedProperties::__anon5265fc6d0902(const TWeakPtr<FRemoteControlProperty>& WeakExposedProperty)
```

Лямбда AST · строки 383–385

```
382 Захват лямбды — []
384 Возвращает WeakExposedProperty.Pin().ToSharedRef()
```

<a id="sym-899214"></a>

## URemoteControlDMXLibraryProxy::GetDMXUserDataChecked

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 390 · function

```
const URemoteControlDMXUserData & URemoteControlDMXLibraryProxy::GetDMXUserDataChecked() const
```

Границы Ctags · строки 390–393

```
392 Возвращает *CastChecked<URemoteControlDMXUserData>(GetOuter())
```

<a id="sym-899215"></a>

## URemoteControlDMXLibraryProxy::GetMutableDMXUserDataChecked

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 395 · function

```
URemoteControlDMXUserData & URemoteControlDMXLibraryProxy::GetMutableDMXUserDataChecked()
```

Границы Ctags · строки 395–398

```
397 Возвращает *CastChecked<URemoteControlDMXUserData>(GetOuter())
```

<a id="sym-899216"></a>

## URemoteControlDMXLibraryProxy::OnPostLoadRemoteControlPreset

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 400 · function

```
void URemoteControlDMXLibraryProxy::OnPostLoadRemoteControlPreset(URemoteControlPreset * Preset)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 400–403

```
402 Вызывает RequestRefresh()
```

<a id="sym-899217"></a>

## URemoteControlDMXLibraryProxy::OnEntityExposedOrUnexposed

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 405 · function

```
void URemoteControlDMXLibraryProxy::OnEntityExposedOrUnexposed(URemoteControlPreset * Preset,const FGuid & EntityId)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 405–408

```
407 Вызывает RequestRefresh()
```

<a id="sym-899218"></a>

## URemoteControlDMXLibraryProxy::OnEntityRebind

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 410 · function

```
void URemoteControlDMXLibraryProxy::OnEntityRebind(const FGuid & EntityId)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 410–413

```
412 Вызывает RequestRefresh()
```

<a id="sym-899219"></a>

## URemoteControlDMXLibraryProxy::OnEntitiesUpdated

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 415 · function

```
void URemoteControlDMXLibraryProxy::OnEntitiesUpdated(URemoteControlPreset * Preset,const TSet<FGuid> & ModifiedEntities)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 415–418

```
417 Вызывает RequestRefresh()
```

<a id="sym-899220"></a>

## URemoteControlDMXLibraryProxy::OnPostLoadMapWithWorld

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXLibraryProxy.cpp, строка 420 · function

```
void URemoteControlDMXLibraryProxy::OnPostLoadMapWithWorld(UWorld * World)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 420–423

```
422 Вызывает RequestRefresh()
```

<a id="sym-899221"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityComparator::FRemoteControlDMXProtocolEntityComparator

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXProtocolEntityObserver.cpp, строка 14 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityComparator::FRemoteControlDMXProtocolEntityComparator(TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>> InEntity)
```

AST · строки 14–18

```
15 Инициализирует — : Entity(InEntity)
17 Вызывает UpdateCache()
```

<a id="sym-899222"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityComparator::DidPropertiesChange

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXProtocolEntityObserver.cpp, строка 20 · function

```
bool UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityComparator::DidPropertiesChange() const
```

AST · строки 20–37

```
22 Объявляет — const FRemoteControlDMXProtocolEntity* DMXEntity = Entity->IsValid() ? Entity->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
23 Если (DMXEntity)
25   Объявляет — const bool bChanged = DMXEntity->ExtraSetting.bUseLSB != bUseLSBMode || DMXEntity->ExtraSetting.DataType != DataType;
29   Если (bChanged)
31     Вызывает UpdateCache()
32     Возвращает true
36 Возвращает false
```

<a id="sym-899223"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityComparator::UpdateCache

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXProtocolEntityObserver.cpp, строка 39 · function

```
void UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityComparator::UpdateCache() const
```

AST · строки 39–47

```
41 Объявляет — const FRemoteControlDMXProtocolEntity* DMXEntity = Entity->IsValid() ? Entity->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
42 Если (DMXEntity)
44   Записывает в bUseLSBMode значение DMXEntity->ExtraSetting.bUseLSB
45   Записывает в DataType значение DMXEntity->ExtraSetting.DataType
```

<a id="sym-899224"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityObserver::FRemoteControlDMXProtocolEntityObserver

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXProtocolEntityObserver.cpp, строка 49 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityObserver::FRemoteControlDMXProtocolEntityObserver(const TArray<TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>> & Entities)
```

AST · строки 49–56

```
51 Вызывает Algo::Transform(Entities, Comparators, [](const TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>& Entity) { return FRemoteControlDMXProtocolEntityComparator(Entity); })
```

<a id="sym-899225"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityObserver::FRemoteControlDMXProtocolEntityObserver::__anon22beab2d0102

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXProtocolEntityObserver.cpp, строка 53 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityObserver::FRemoteControlDMXProtocolEntityObserver::__anon22beab2d0102(const TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>& Entity)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — []
54 Возвращает FRemoteControlDMXProtocolEntityComparator(Entity)
```

<a id="sym-899226"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityObserver::Tick

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXProtocolEntityObserver.cpp, строка 58 · function

```
void UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityObserver::Tick(float DeltaTime)
```

AST · строки 58–71

```
60 Перебор — for (const FRemoteControlDMXProtocolEntityComparator& Comparator : Comparators)
62   Если (Comparator.DidPropertiesChange())
64     Если (URemoteControlDMXLibraryProxy* DMXLibraryProxy = GetDMXLibraryProxy(Comparator.Entity))
66       Вызывает DMXLibraryProxy->RequestRefresh()
67       Завершает вызов без значения
```

<a id="sym-899227"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityObserver::GetStatId

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXProtocolEntityObserver.cpp, строка 73 · function

```
TStatId UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityObserver::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FRemoteControlDMXProtocolEntityObserver, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FRemoteControlDMXProtocolEntityObserver, STATGROUP_Tickables)
```

<a id="sym-899228"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityObserver::GetDMXLibraryProxy

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXProtocolEntityObserver.cpp, строка 78 · function

```
URemoteControlDMXLibraryProxy * UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityObserver::GetDMXLibraryProxy(const TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>> & Entity) const
```

AST · строки 78–89

```
80 Объявляет — const FRemoteControlProtocolEntity* EntityPtr = Entity->IsValid() ? Entity->Get() : nullptr;
81 Объявляет — URemoteControlPreset* Preset = EntityPtr ? EntityPtr->GetOwner().Get() : nullptr;
81 Операция — ;
82 Если (Preset)
84   Объявляет — URemoteControlDMXUserData* DMXUserData = URemoteControlDMXUserData::GetOrCreateDMXUserData(Preset);
85   Возвращает DMXUserData->GetDMXLibraryProxy()
88 Возвращает nullptr
```

<a id="sym-899229"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityComparator::FRemoteControlDMXProtocolEntityComparator

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXProtocolEntityObserver.h, строка 19 · prototype

```
UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityComparator::FRemoteControlDMXProtocolEntityComparator(TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>> InEntity)
```

[Разбор связанной реализации](symbols-0900.md#sym-899221)

<a id="sym-899230"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityComparator::DidPropertiesChange

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXProtocolEntityObserver.h, строка 22 · prototype

```
bool UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityComparator::DidPropertiesChange() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899222)

Комментарий исходника

```
Returns true if properties changed
```

<a id="sym-899231"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityComparator::UpdateCache

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXProtocolEntityObserver.h, строка 29 · prototype

```
void UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityComparator::UpdateCache() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899223)

Комментарий исходника

```
Updates cached values
```

<a id="sym-899232"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityObserver::FRemoteControlDMXProtocolEntityObserver

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXProtocolEntityObserver.h, строка 49 · prototype

```
UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityObserver::FRemoteControlDMXProtocolEntityObserver()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-899233"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityObserver::FRemoteControlDMXProtocolEntityObserver

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXProtocolEntityObserver.h, строка 50 · prototype

```
UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityObserver::FRemoteControlDMXProtocolEntityObserver(const TArray<TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>> & Entities)
```

[Разбор связанной реализации](symbols-0900.md#sym-899224)

<a id="sym-899234"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityObserver::IsTickableInEditor

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXProtocolEntityObserver.h, строка 54 · function

```
bool UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityObserver::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-899235"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityObserver::Tick

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXProtocolEntityObserver.h, строка 55 · prototype

```
void UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityObserver::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0900.md#sym-899226)

<a id="sym-899236"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityObserver::GetStatId

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXProtocolEntityObserver.h, строка 56 · prototype

```
TStatId UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityObserver::GetStatId() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899227)

<a id="sym-899237"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityObserver::GetDMXLibraryProxy

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/Library/RemoteControlDMXProtocolEntityObserver.h, строка 60 · prototype

```
URemoteControlDMXLibraryProxy * UE::RemoteControl::DMX::FRemoteControlDMXProtocolEntityObserver::GetDMXLibraryProxy(const TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>> & Entity) const
```

[Разбор связанной реализации](symbols-0900.md#sym-899228)

Комментарий исходника

```
Returns the DMX Library Proxy for the specified Entity
```

<a id="sym-899238"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlDMXLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogRemoteControlDMX,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-899239"></a>

## URemoteControlDMXUserData::URemoteControlDMXUserData

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlDMXUserData.cpp, строка 13 · function

```
URemoteControlDMXUserData::URemoteControlDMXUserData()
```

AST · строки 13–18

```
14 Инициализирует — : PatchGroupMode(ERemoteControlDMXPatchGroupMode::GroupByOwner)
16 Записывает в DMXLibrary значение CreateDefaultSubobject<UDMXLibrary>("Internal")
17 Записывает в DMXLibraryProxy значение CreateDefaultSubobject<URemoteControlDMXLibraryProxy>("DMXLibraryProxy")
```

<a id="sym-899240"></a>

## URemoteControlDMXUserData::PostEditChangeProperty

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlDMXUserData.cpp, строка 21 · function

```
void URemoteControlDMXUserData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 21–33

```
23 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
25 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(URemoteControlDMXUserData, DMXLibrary))
28   Вызывает EnsureValidDMXLibrary()
30   Вызывает check(DMXLibraryProxy)
31   Вызывает DMXLibraryProxy->RequestRefresh()
```

<a id="sym-899241"></a>

## URemoteControlDMXUserData::PostLoad

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlDMXUserData.cpp, строка 36 · function

```
void URemoteControlDMXUserData::PostLoad()
```

AST · строки 36–49

```
38 Вызывает Super::PostLoad()
40 Если (!IsTemplate())
44   Вызывает EnsureValidDMXLibrary()
46   Вызывает check(DMXLibraryProxy)
47   Вызывает DMXLibraryProxy->RequestRefresh()
```

<a id="sym-899242"></a>

## URemoteControlDMXUserData::BeginDestroy

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlDMXUserData.cpp, строка 51 · function

```
void URemoteControlDMXUserData::BeginDestroy()
```

AST · строки 51–60

```
53 Вызывает Super::BeginDestroy()
55 Если (!IsTemplate())
57   Вызывает check(DMXLibraryProxy)
58   Вызывает DMXLibraryProxy->Reset()
```

<a id="sym-899243"></a>

## URemoteControlDMXUserData::GetOrCreateDMXUserData

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlDMXUserData.cpp, строка 62 · function

```
URemoteControlDMXUserData * URemoteControlDMXUserData::GetOrCreateDMXUserData(URemoteControlPreset * InPreset)
```

AST · строки 62–94

```
64 Если (!InPreset)
66   Возвращает nullptr
69 Объявляет — const TObjectPtr<UObject>* DMXUserDataObjectPtr = Algo::FindByPredicate(InPreset->UserData, [](const TObjectPtr<UObject>& Object) { return Object && Object->GetClass() == URemoteControlDMXUserData::StaticClass(); });
74 Объявляет — URemoteControlDMXUserData* DMXUserData = [DMXUserDataObjectPtr, &InPreset]() { if (DMXUserDataObjectPtr) { return CastChecked<URemoteControlDMXUserData>(*DMXUserDataObjectPtr); } else { URemoteControlDMXUserData* NewDMXUserData = NewObject<URemoteControlDMXUserData>(InPreset); InPreset->UserData.Add(NewDMXUserData); #if WITH_EDITOR NewDMXUserData->TryUpgradeFromLegacy(); #endif // WITH_EDITOR return NewDMXUserData; } }();
93 Возвращает DMXUserData
```

<a id="sym-899244"></a>

## URemoteControlDMXUserData::GetOrCreateDMXUserData::__anonb525cf0b0102

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlDMXUserData.cpp, строка 70 · function

```
URemoteControlDMXUserData::GetOrCreateDMXUserData::__anonb525cf0b0102(const TObjectPtr<UObject>& Object)
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — []
71 Возвращает Object && Object->GetClass() == URemoteControlDMXUserData::StaticClass()
```

<a id="sym-899245"></a>

## URemoteControlDMXUserData::GetOrCreateDMXUserData::__anonb525cf0b0202

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlDMXUserData.cpp, строка 75 · function

```
URemoteControlDMXUserData::GetOrCreateDMXUserData::__anonb525cf0b0202()
```

Лямбда AST · строки 75–91

```
74 Захват лямбды — [DMXUserDataObjectPtr, &InPreset]
76 Если (DMXUserDataObjectPtr)
78   Возвращает CastChecked<URemoteControlDMXUserData>(*DMXUserDataObjectPtr)
80 Иначе
82   Объявляет — URemoteControlDMXUserData* NewDMXUserData = NewObject<URemoteControlDMXUserData>(InPreset);
83   Вызывает InPreset->UserData.Add(NewDMXUserData)
85   Ветка препроцессора — #if WITH_EDITOR
86     Вызывает NewDMXUserData->TryUpgradeFromLegacy()
89   Возвращает NewDMXUserData
```

<a id="sym-899246"></a>

## URemoteControlDMXUserData::SetDMXLibrary

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlDMXUserData.cpp, строка 96 · function

```
void URemoteControlDMXUserData::SetDMXLibrary(UDMXLibrary * NewDMXLibrary)
```

AST · строки 96–109

```
98 Если (ensureMsgf(NewDMXLibrary, TEXT("URemoteControlDMXUserData::SetDMXLibrary should not be called with null DMX Libraries. Ignoring call")))
100   Ветка препроцессора — #if WITH_EDITOR
101     Вызывает Modify()
104   Записывает в DMXLibrary значение NewDMXLibrary
106   Вызывает check(DMXLibraryProxy)
107   Вызывает DMXLibraryProxy->RequestRefresh()
```

<a id="sym-899247"></a>

## URemoteControlDMXUserData::GetPreset

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlDMXUserData.cpp, строка 111 · function

```
URemoteControlPreset * URemoteControlDMXUserData::GetPreset() const
```

AST · строки 111–114

```
113 Возвращает Cast<URemoteControlPreset>(GetOuter())
```

<a id="sym-899248"></a>

## URemoteControlDMXUserData::SetAutoPatchEnabled

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlDMXUserData.cpp, строка 116 · function

```
void URemoteControlDMXUserData::SetAutoPatchEnabled(bool bEnabled)
```

AST · строки 116–125

```
118 Записывает в bAutoPatch значение bEnabled
120 Если (bAutoPatch)
122   Вызывает check(DMXLibraryProxy)
123   Вызывает DMXLibraryProxy->RequestRefresh()
```

<a id="sym-899249"></a>

## URemoteControlDMXUserData::GetAutoAssignFromUniverse

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlDMXUserData.cpp, строка 127 · function

```
int32 URemoteControlDMXUserData::GetAutoAssignFromUniverse() const
```

Выбирает возвращаемое выражение по условию bAutoPatch. При истинном условии вычисляется AutoAssignFromUniverse, при ложном — 1.

AST · строки 127–131

```
130 Возвращает bAutoPatch ? AutoAssignFromUniverse : 1
```

<a id="sym-899250"></a>

## URemoteControlDMXUserData::SetAutoAssignFromUniverse

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlDMXUserData.cpp, строка 133 · function

```
void URemoteControlDMXUserData::SetAutoAssignFromUniverse(const int32 NewAutoAssignFromUniverse)
```

AST · строки 133–142

```
135 Если (AutoAssignFromUniverse != NewAutoAssignFromUniverse)
137   Записывает в AutoAssignFromUniverse значение FMath::Max(1, NewAutoAssignFromUniverse)
139   Вызывает check(DMXLibraryProxy)
140   Вызывает DMXLibraryProxy->RequestRefresh()
```

<a id="sym-899251"></a>

## URemoteControlDMXUserData::SetPatchGroupMode

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlDMXUserData.cpp, строка 144 · function

```
void URemoteControlDMXUserData::SetPatchGroupMode(ERemoteControlDMXPatchGroupMode NewPatchGroupMode)
```

AST · строки 144–150

```
146 Записывает в PatchGroupMode значение NewPatchGroupMode
148 Вызывает check(DMXLibraryProxy)
149 Вызывает DMXLibraryProxy->RequestRefresh()
```

<a id="sym-899252"></a>

## URemoteControlDMXUserData::EnsureValidDMXLibrary

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlDMXUserData.cpp, строка 152 · function

```
void URemoteControlDMXUserData::EnsureValidDMXLibrary()
```

AST · строки 152–167

```
154 Если (!DMXLibrary)
156   Объявляет — const FName UnqiueName = MakeUniqueObjectName(this, UDMXLibrary::StaticClass(), "Internal");
157   Записывает в DMXLibrary значение NewObject<UDMXLibrary>(this, UnqiueName, RF_Public | RF_Transactional)
159   Ветка препроцессора — #if WITH_EDITOR
163     Вызывает check(DMXLibraryProxy)
164     Вызывает DMXLibraryProxy->ClearFixturePatches()
```

<a id="sym-899253"></a>

## URemoteControlDMXUserData::TryUpgradeFromLegacy

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlDMXUserData.cpp, строка 170 · function

```
void URemoteControlDMXUserData::TryUpgradeFromLegacy()
```

AST с фрагментами · строки 170–268

```
173 Если (IsTemplate())
175   Завершает вызов без значения
178 Объявляет — URemoteControlPreset* Preset = Cast<URemoteControlPreset>(GetOuter());
179 Если (!ensureMsgf(Preset, TEXT("Unexpected invalid outer for DMX user data. Cannot try to upgrade Remote Control preset for DMX.")))
181   Завершает вызов без значения
184 Объявляет — const TArray<TWeakPtr<FRemoteControlProperty>> WeakExposedProperties = Preset->GetExposedEntities<FRemoteControlProperty>();
185 Объявляет — const bool bIsLegacy = Algo::AnyOf(WeakExposedProperties, [](const TWeakPtr<FRemoteControlProperty>& WeakProperty) { const TSharedPtr< FRemoteControlProperty> Property = WeakProperty.Pin(); if (!Property.IsValid()) { return false; } return Algo::AnyOf(Property->ProtocolBindings, [](const FRemoteControlProtocolBinding& Binding) { const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> Entity = Binding.GetRemoteControlProtocolEntityPtr(); const FRemoteControlDMXProtocolEntity* DMXEntity = Entity.IsValid() && Entity->IsValid() ? Entity->Cast<FRemoteControlDMXProtocolEntity>() : nullptr; PRAGMA_DISABLE_DEPRECATION_WARNINGS return DMXEntity && DMXEntity->ExtraSetting.Universe_DEPRECATED > -1 && DMXEntity->ExtraSetting.StartingChannel_DEPRECATED > -1; PRAGMA_ENABLE_DEPRECATION_WARNINGS }); });
210 Если (bIsLegacy)
213   Записывает в bAutoPatch значение false
214   Записывает в PatchGroupMode значение ERemoteControlDMXPatchGroupMode::GroupByProperty
216   Вызывает check(DMXLibraryProxy)
217   Вызывает DMXLibraryProxy->Refresh()
219   Перебор — for (const TWeakPtr<FRemoteControlProperty>& WeakProperty : WeakExposedProperties)
221     Объявляет — const TSharedPtr< FRemoteControlProperty> Property = WeakProperty.Pin();
222     Если (!Property.IsValid())
224       Переходит к следующей итерации — continue;
227     Перебор — for (const FRemoteControlProtocolBinding& Binding : Property->ProtocolBindings)
229       Объявляет — const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> Entity = Binding.GetRemoteControlProtocolEntityPtr();
231       Объявляет — FRemoteControlDMXProtocolEntity* DMXEntity = Entity.IsValid() && Entity->IsValid() ? Entity->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
235       Объявляет — UDMXEntityFixturePatch* FixturePatch = DMXEntity ? DMXEntity->ExtraSetting.FixturePatchReference.GetFixturePatch() : nullptr;
236       Если (!DMXEntity || !FixturePatch)
238         Переходит к следующей итерации — continue;
241       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const int32 Universe = DMXEntity->ExtraSetting.Universe_DEPRECATED;
243       Объявляет — const int32 StartingChannel = DMXEntity->ExtraSetting.StartingChannel_DEPRECATED;
244       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const int32 EndingChannel = StartingChannel + FixturePatch->GetChannelSpan() - 1;
249       Если (Universe > 0 && Universe <= DMX_MAX_UNIVERSE && StartingChannel > 0 && StartingChannel <= DMX_UNIVERSE_SIZE && EndingChannel > 0 && EndingChannel <= DMX_UNIVERSE_SIZE)
256         Вызывает FixturePatch->SetUniverseID(Universe)
257         Вызывает FixturePatch->SetStartingChannel(StartingChannel)
261       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DMXEntity->ExtraSetting.Universe_DEPRECATED = -1;
263       Записывает в DMXEntity->ExtraSetting.StartingChannel_DEPRECATED значение -1
264       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-899254"></a>

## URemoteControlDMXUserData::TryUpgradeFromLegacy::__anonb525cf0b0302

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlDMXUserData.cpp, строка 186 · function

```
URemoteControlDMXUserData::TryUpgradeFromLegacy::__anonb525cf0b0302(const TWeakPtr<FRemoteControlProperty>& WeakProperty)
```

Лямбда AST с фрагментами · строки 186–208

```
185 Захват лямбды — []
187 Объявляет — const TSharedPtr< FRemoteControlProperty> Property = WeakProperty.Pin();
188 Если (!Property.IsValid())
190   Возвращает false
193 Возвращает Algo::AnyOf(Property->ProtocolBindings, [](const FRemoteControlProtocolBinding& Binding) { const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> Entity = Binding.GetRemoteControlProtocolEntityPtr(); const FRemoteControlDMXProtocolEntity* DMXEntity = Entity.IsValid() && Entity->IsValid() ? Entity->Cast<FRemoteControlDMXProtocolEntity>() : nullptr; PRAGMA_DISABLE_DEPRECATION_WARNINGS return DMXEntity && DMXEntity->ExtraSetting.Universe_DEPRECATED > -1 && DMXEntity->ExtraSetting.StartingChannel_DEPRECATED > -1; PRAGMA_ENABLE_DEPRECATION_WARNINGS })
```

<a id="sym-899255"></a>

## URemoteControlDMXUserData::TryUpgradeFromLegacy::__anonb525cf0b0302::__anonb525cf0b0402

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlDMXUserData.cpp, строка 194 · function

```
URemoteControlDMXUserData::TryUpgradeFromLegacy::__anonb525cf0b0302::__anonb525cf0b0402(const FRemoteControlProtocolBinding& Binding)
```

Лямбда AST с фрагментами · строки 194–207

```
193 Захват лямбды — []
195 Объявляет — const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> Entity = Binding.GetRemoteControlProtocolEntityPtr();
197 Объявляет — const FRemoteControlDMXProtocolEntity* DMXEntity = Entity.IsValid() && Entity->IsValid() ? Entity->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
201 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return DMXEntity && DMXEntity->ExtraSetting.Universe_DEPRECATED > -1 && DMXEntity->ExtraSetting.StartingChannel_DEPRECATED > -1;
206 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-899256"></a>

## FRemoteControlDMXProtocolEntity::GetNumDMXChannels

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlProtocolDMX.cpp, строка 15 · function

```
uint8 FRemoteControlDMXProtocolEntity::GetNumDMXChannels() const
```

AST · строки 15–18

```
17 Возвращает static_cast<uint8>(ExtraSetting.DataType) + 1
```

<a id="sym-899257"></a>

## FRemoteControlDMXProtocolEntity::GetRangePropertySize

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlProtocolDMX.cpp, строка 20 · function

```
uint8 FRemoteControlDMXProtocolEntity::GetRangePropertySize() const
```

AST · строки 20–38

```
22 Выбор ветви — switch (ExtraSetting.DataType)
24   Ветка default
25   Ветка EDMXFixtureSignalFormat::E8Bit
26     Возвращает sizeof(uint8)
28   Ветка EDMXFixtureSignalFormat::E16Bit
29     Возвращает sizeof(uint16)
32   Ветка EDMXFixtureSignalFormat::E24Bit
33     Возвращает sizeof(uint32)
35   Ветка EDMXFixtureSignalFormat::E32Bit
36     Возвращает sizeof(uint32)
```

<a id="sym-899258"></a>

## FRemoteControlDMXProtocolEntity::GetRangePropertyMaxValue

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlProtocolDMX.cpp, строка 40 · function

```
const FString & FRemoteControlDMXProtocolEntity::GetRangePropertyMaxValue() const
```

Границы Ctags · строки 40–71

```
42 Выбор ветви — switch (ExtraSetting.DataType)
44   Ветка default
45   Ветка EDMXFixtureSignalFormat::E8Bit
47     Объявляет — static const FString UInt8Str = FString::FromInt(TNumericLimits<uint8>::Max());
48     Возвращает UInt8Str
51   Ветка EDMXFixtureSignalFormat::E16Bit
53     Объявляет — static const FString UInt16Str = FString::FromInt(TNumericLimits<uint16>::Max());
54     Возвращает UInt16Str
58   Ветка EDMXFixtureSignalFormat::E24Bit
60     Объявляет — static const FString UInt24Str = FString::FromInt((1 << 24) - 1);
61     Возвращает UInt24Str
64   Ветка EDMXFixtureSignalFormat::E32Bit
67     Объявляет — static const FString UInt32Str = FText::AsNumber(TNumericLimits<uint32>::Max(), &FNumberFormattingOptions::DefaultNoGrouping()).ToString();
68     Возвращает UInt32Str
```

<a id="sym-899259"></a>

## FRemoteControlDMXProtocolEntity::Invalidate

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlProtocolDMX.cpp, строка 73 · function

```
void FRemoteControlDMXProtocolEntity::Invalidate()
```

AST · строки 73–79

```
75 Если (URemoteControlDMXLibraryProxy* DMXLibraryProxy = GetDMXLibraryProxy(GetOwner().Get()))
77   Вызывает DMXLibraryProxy->RequestRefresh()
```

<a id="sym-899260"></a>

## FRemoteControlDMXProtocolEntity::GetAllDMXProtocolEntitiesInPreset

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlProtocolDMX.cpp, строка 81 · function

```
TArray<TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>> FRemoteControlDMXProtocolEntity::GetAllDMXProtocolEntitiesInPreset(URemoteControlPreset * Preset)
```

AST · строки 81–101

```
83 Объявляет — using namespace UE::RemoteControl::DMX;
85 Объявляет — URemoteControlDMXLibraryProxy* DMXLibraryProxy = GetDMXLibraryProxy(Preset);
86 Если (!DMXLibraryProxy)
88   Возвращает {}
91 Объявляет — TArray<TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>> AllEntities;
92 Перебор — for (const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& Patch : DMXLibraryProxy->GetPropertyPatches())
94   Перебор — for (const TSharedRef<FRemoteControlDMXControlledProperty>& Property : Patch->GetDMXControlledProperties())
96     Вызывает AllEntities.Append(Property->GetEntities())
100 Возвращает AllEntities
```

<a id="sym-899261"></a>

## FRemoteControlDMXProtocolEntity::FindEntitiesByProperty

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlProtocolDMX.cpp, строка 103 · function

```
TArray<TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>> FRemoteControlDMXProtocolEntity::FindEntitiesByProperty(const TSharedRef<FRemoteControlProperty> & Property)
```

AST · строки 103–128

```
105 Объявляет — using namespace UE::RemoteControl::DMX;
107 Объявляет — URemoteControlDMXLibraryProxy* DMXLibraryProxy = GetDMXLibraryProxy(Property->GetOwner());
108 Если (!DMXLibraryProxy)
110   Возвращает {}
113 Перебор — for (const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& Patch : DMXLibraryProxy->GetPropertyPatches())
115   Объявляет — const TSharedRef<FRemoteControlDMXControlledProperty>* DMXControlledPropertyPtr = Algo::FindByPredicate(Patch->GetDMXControlledProperties(), [&Property](const TSharedRef<FRemoteControlDMXControlledProperty>& DMXControlledProperty) { return DMXControlledProperty->ExposedProperty == Property; });
121   Если (DMXControlledPropertyPtr)
123     Возвращает (*DMXControlledPropertyPtr)->GetEntities()
127 Возвращает {}
```

<a id="sym-899262"></a>

## FRemoteControlDMXProtocolEntity::FindEntitiesByProperty::__anon57207ba40102

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlProtocolDMX.cpp, строка 117 · function

```
FRemoteControlDMXProtocolEntity::FindEntitiesByProperty::__anon57207ba40102(const TSharedRef<FRemoteControlDMXControlledProperty>& DMXControlledProperty)
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — [&Property]
118 Возвращает DMXControlledProperty->ExposedProperty == Property
```

<a id="sym-899263"></a>

## FRemoteControlDMXProtocolEntity::BindDMX

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlProtocolDMX.cpp, строка 130 · function

```
void FRemoteControlDMXProtocolEntity::BindDMX()
```

AST · строки 130–136

```
132 Если (URemoteControlDMXLibraryProxy* DMXLibraryProxy = GetDMXLibraryProxy(GetOwner().Get()))
134   Вызывает DMXLibraryProxy->RequestRefresh()
```

<a id="sym-899264"></a>

## FRemoteControlDMXProtocolEntity::UnbindDMX

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlProtocolDMX.cpp, строка 138 · function

```
void FRemoteControlDMXProtocolEntity::UnbindDMX()
```

AST · строки 138–144

```
140 Если (URemoteControlDMXLibraryProxy* DMXLibraryProxy = GetDMXLibraryProxy(GetOwner().Get()))
142   Вызывает DMXLibraryProxy->RequestRefresh()
```

<a id="sym-899265"></a>

## FRemoteControlDMXProtocolEntity::SetAttributeName

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlProtocolDMX.cpp, строка 147 · function

```
void FRemoteControlDMXProtocolEntity::SetAttributeName(const FName & AttributeName)
```

Выполняет присваивание ExtraSetting.AttributeName из AttributeName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–150

```
149 Записывает в ExtraSetting.AttributeName значение AttributeName
```

<a id="sym-899266"></a>

## FRemoteControlDMXProtocolEntity::Serialize

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlProtocolDMX.cpp, строка 153 · function

```
bool FRemoteControlDMXProtocolEntity::Serialize(FArchive & Ar)
```

AST · строки 153–159

```
155 Вызывает Ar.UsingCustomVersion(FRemoteControlProtocolDMXObjectVersion::GUID)
158 Возвращает false
```

<a id="sym-899267"></a>

## FRemoteControlDMXProtocolEntity::PostSerialize

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlProtocolDMX.cpp, строка 161 · function

```
void FRemoteControlDMXProtocolEntity::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 161–179

```
163 Ветка препроцессора — #if WITH_EDITOR
164   Если (Ar.IsLoading())
166     Если (Ar.CustomVer(FRemoteControlProtocolDMXObjectVersion::GUID) < FRemoteControlProtocolDMXObjectVersion::MoveRemoteControlProtocolDMXEntityPropertiesToExtraSettingStruct)
168       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Move relevant properties that were moved to the the ExtraSetting member in 5.0 to the ExtraSetting member, so they can be customized. ExtraSetting.bUseDefaultInputPort_DEPRECATED = bUseDefaultInputPort_DEPRECATED;
171       Записывает в ExtraSetting.bUseLSB значение bUseLSB_DEPRECATED
172       Записывает в ExtraSetting.DataType значение DataType_DEPRECATED
173       Записывает в ExtraSetting.InputPortId_DEPRECATED значение InputPortId_DEPRECATED
174       Записывает в ExtraSetting.Universe_DEPRECATED значение Universe_DEPRECATED
175       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-899268"></a>

## FRemoteControlDMXProtocolEntity::GetDMXLibraryProxy

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlProtocolDMX.cpp, строка 181 · function

```
URemoteControlDMXLibraryProxy * FRemoteControlDMXProtocolEntity::GetDMXLibraryProxy(URemoteControlPreset * Preset)
```

AST · строки 181–185

```
183 Объявляет — URemoteControlDMXUserData* DMXUserData = URemoteControlDMXUserData::GetOrCreateDMXUserData(Preset);
184 Возвращает DMXUserData ? DMXUserData->GetDMXLibraryProxy() : nullptr
```

<a id="sym-899269"></a>

## FRemoteControlProtocolDMX::Bind

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlProtocolDMX.cpp, строка 195 · function

```
void FRemoteControlProtocolDMX::Bind(FRemoteControlProtocolEntityPtr InRemoteControlProtocolEntityPtr)
```

AST · строки 195–224

```
197 Если (!ensure(InRemoteControlProtocolEntityPtr.IsValid()))
199   Завершает вызов без значения
202 Объявляет — FRemoteControlDMXProtocolEntity* DMXProtocolEntity = InRemoteControlProtocolEntityPtr->CastChecked<FRemoteControlDMXProtocolEntity>();
203 Вызывает DMXProtocolEntity->BindDMX()
205 Объявляет — FRemoteControlProtocolEntityWeakPtr* ExistingProtocolBindings = WeakProtocolsBindings.FindByPredicate([DMXProtocolEntity](const FRemoteControlProtocolEntityWeakPtr& InProtocolEntity) { if (const FRemoteControlProtocolEntityPtr& ProtocolEntity = InProtocolEntity.Pin()) { const FRemoteControlDMXProtocolEntity* ComparedDMXProtocolEntity = ProtocolEntity->CastChecked<FRemoteControlDMXProtocolEntity>(); if (ComparedDMXProtocolEntity->GetPropertyId() == DMXProtocolEntity->GetPropertyId()) { return true; } } return false; });
220 Если (!ExistingProtocolBindings)
222   Вызывает WeakProtocolsBindings.Emplace(InRemoteControlProtocolEntityPtr)
```

<a id="sym-899270"></a>

## FRemoteControlProtocolDMX::Bind::__anon57207ba40202

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlProtocolDMX.cpp, строка 206 · function

```
FRemoteControlProtocolDMX::Bind::__anon57207ba40202(const FRemoteControlProtocolEntityWeakPtr& InProtocolEntity)
```

Лямбда AST · строки 206–218

```
205 Захват лямбды — [DMXProtocolEntity]
207 Если (const FRemoteControlProtocolEntityPtr& ProtocolEntity = InProtocolEntity.Pin())
209   Объявляет — const FRemoteControlDMXProtocolEntity* ComparedDMXProtocolEntity = ProtocolEntity->CastChecked<FRemoteControlDMXProtocolEntity>();
211   Если (ComparedDMXProtocolEntity->GetPropertyId() == DMXProtocolEntity->GetPropertyId())
213     Возвращает true
217 Возвращает false
```

<a id="sym-899271"></a>

## FRemoteControlProtocolDMX::Unbind

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlProtocolDMX.cpp, строка 226 · function

```
void FRemoteControlProtocolDMX::Unbind(FRemoteControlProtocolEntityPtr InRemoteControlProtocolEntityPtr)
```

AST · строки 226–237

```
228 Если (!ensure(InRemoteControlProtocolEntityPtr.IsValid()))
230   Завершает вызов без значения
233 Объявляет — FRemoteControlDMXProtocolEntity* DMXProtocolEntity = InRemoteControlProtocolEntityPtr->CastChecked<FRemoteControlDMXProtocolEntity>();
234 Вызывает DMXProtocolEntity->UnbindDMX()
236 Вызывает WeakProtocolsBindings.RemoveAllSwap(CreateProtocolComparator(DMXProtocolEntity->GetPropertyId()))
```

<a id="sym-899272"></a>

## FRemoteControlProtocolDMX::RegisterColumns

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlProtocolDMX.cpp, строка 240 · function

```
void FRemoteControlProtocolDMX::RegisterColumns()
```

AST · строки 240–247

```
242 Вызывает FRemoteControlProtocol::RegisterColumns()
244 Вызывает REGISTER_COLUMN(FRemoteControlProtocolDMX::PatchColumnName, LOCTEXT("RCPresetPatchColumnHeader", "Patch"), ProtocolColumnConstants::ColumnSizeNormal)
```

<a id="sym-899273"></a>

## FRemoteControlProtocolDMX::UnbindAll

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlProtocolDMX.cpp, строка 250 · function

```
void FRemoteControlProtocolDMX::UnbindAll()
```

AST · строки 250–268

```
252 Перебор — for (const TWeakPtr<TStructOnScope<FRemoteControlProtocolEntity>>& WeakEntity : WeakProtocolsBindings)
254   Если (!WeakEntity.IsValid())
256     Переходит к следующей итерации — continue;
258   Объявляет — const TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>> Entity = WeakEntity.Pin().ToSharedRef();
260   Объявляет — FRemoteControlDMXProtocolEntity* DMXEntity = Entity->IsValid() ? Entity->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
261   Если (!DMXEntity)
263     Переходит к следующей итерации — continue;
267 Вызывает WeakProtocolsBindings.Empty()
```

<a id="sym-899274"></a>

## FRemoteControlProtocolDMXModule::StartupModule

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlProtocolDMXModule.cpp, строка 22 · function

```
void FRemoteControlProtocolDMXModule::StartupModule()
```

AST · строки 22–29

```
24 Объявляет — const IRemoteControlProtocolModule& RemoteControlProtocolModule = IRemoteControlProtocolModule::Get();
25 Если (!RemoteControlProtocolModule.IsRCProtocolsDisable())
27   Вызывает IRemoteControlProtocolModule::Get().AddProtocol(FRemoteControlProtocolDMX::ProtocolName, MakeShared<FRemoteControlProtocolDMX>())
```

<a id="sym-899275"></a>

## FRemoteControlProtocolDMXModule::ShutdownModule

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlProtocolDMXModule.cpp, строка 31 · function

```
void FRemoteControlProtocolDMXModule::ShutdownModule()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-899276"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlProtocolDMXModule.cpp, строка 40 · prototype

```
IMPLEMENT_MODULE(FRemoteControlProtocolDMXModule,RemoteControlProtocolDMX)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-899277"></a>

## FRemoteControlProtocolDMXObjectVersion::FRemoteControlProtocolDMXObjectVersion

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlProtocolDMXObjectVersion.h, строка 27 · function

```
FRemoteControlProtocolDMXObjectVersion::FRemoteControlProtocolDMXObjectVersion()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-899278"></a>

## URemoteControlProtocolDMXSettings::GetOrCreateDefaultInputPortId

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlProtocolDMXSettings.cpp, строка 8 · function

```
FGuid URemoteControlProtocolDMXSettings::GetOrCreateDefaultInputPortId()
```

Возвращает результат FGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–13

```
12 Возвращает FGuid()
```

<a id="sym-899279"></a>

## URemoteControlProtocolDMXSettings::GetOnRemoteControlProtocolDMXSettingsChanged

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Private/RemoteControlProtocolDMXSettings.cpp, строка 15 · function

```
FSimpleMulticastDelegate & URemoteControlProtocolDMXSettings::GetOnRemoteControlProtocolDMXSettingsChanged()
```

Границы Ctags · строки 15–18

```
17 Возвращает OnRemoteControlProtocolDMXSettingsChangedDelegate_DEPRECATED
```

<a id="sym-899280"></a>

## FRemoteControlDMXProtocolEntityExtraSetting::FRemoteControlDMXProtocolEntityExtraSetting

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 66 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FRemoteControlDMXProtocolEntityExtraSetting::FRemoteControlDMXProtocolEntityExtraSetting()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-899281"></a>

## FRemoteControlDMXProtocolEntityExtraSetting::FRemoteControlDMXProtocolEntityExtraSetting

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 67 · prototype

```
FRemoteControlDMXProtocolEntityExtraSetting::FRemoteControlDMXProtocolEntityExtraSetting(const FRemoteControlDMXProtocolEntityExtraSetting &)
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-899282"></a>

## FRemoteControlDMXProtocolEntityExtraSetting::FRemoteControlDMXProtocolEntityExtraSetting

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 68 · prototype

```
FRemoteControlDMXProtocolEntityExtraSetting::FRemoteControlDMXProtocolEntityExtraSetting(FRemoteControlDMXProtocolEntityExtraSetting &&)
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-899283"></a>

## FRemoteControlDMXProtocolEntityExtraSetting::operator =

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 69 · prototype

```
FRemoteControlDMXProtocolEntityExtraSetting & FRemoteControlDMXProtocolEntityExtraSetting::operator =(const FRemoteControlDMXProtocolEntityExtraSetting &)
```

Явное объявление · строки 69–69

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-899284"></a>

## FRemoteControlDMXProtocolEntityExtraSetting::operator =

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 70 · prototype

```
FRemoteControlDMXProtocolEntityExtraSetting & FRemoteControlDMXProtocolEntityExtraSetting::operator =(FRemoteControlDMXProtocolEntityExtraSetting &&)
```

Явное объявление · строки 70–70

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-899285"></a>

## FRemoteControlDMXProtocolEntity::GetNumDMXChannels

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 109 · prototype

```
uint8 FRemoteControlDMXProtocolEntity::GetNumDMXChannels() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899256)

Комментарий исходника

```
Returns the num DMX channels this setting spans
```

<a id="sym-899286"></a>

## FRemoteControlDMXProtocolEntity::GetRangePropertyName

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 112 · function

```
FName FRemoteControlDMXProtocolEntity::GetRangePropertyName() const
```

AST · строки 112–112

```
112 Возвращает NAME_UInt32Property
```

<a id="sym-899287"></a>

## FRemoteControlDMXProtocolEntity::GetRangePropertySize

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 113 · prototype

```
uint8 FRemoteControlDMXProtocolEntity::GetRangePropertySize() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899257)

<a id="sym-899288"></a>

## FRemoteControlDMXProtocolEntity::GetRangePropertyMaxValue

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 114 · prototype

```
const FString & FRemoteControlDMXProtocolEntity::GetRangePropertyMaxValue() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899258)

<a id="sym-899289"></a>

## FRemoteControlDMXProtocolEntity::Invalidate

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 118 · prototype

```
void FRemoteControlDMXProtocolEntity::Invalidate()
```

[Разбор связанной реализации](symbols-0900.md#sym-899259)

Комментарий исходника

```
Invalidates this entity. The entity will be updated on the next tick.
```

<a id="sym-899290"></a>

## FRemoteControlDMXProtocolEntity::GetAllDMXProtocolEntitiesInPreset

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 121 · prototype

```
TArray<TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>> FRemoteControlDMXProtocolEntity::GetAllDMXProtocolEntitiesInPreset(URemoteControlPreset * Preset)
```

[Разбор связанной реализации](symbols-0900.md#sym-899260)

Комментарий исходника

```
Finds remote control protocol DMX entities used by the specified property
```

<a id="sym-899291"></a>

## FRemoteControlDMXProtocolEntity::FindEntitiesByProperty

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 124 · prototype

```
TArray<TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>> FRemoteControlDMXProtocolEntity::FindEntitiesByProperty(const TSharedRef<FRemoteControlProperty> & Property)
```

[Разбор связанной реализации](symbols-0900.md#sym-899261)

Комментарий исходника

```
Finds remote control protocol DMX entities used by the specified property
```

<a id="sym-899292"></a>

## FRemoteControlDMXProtocolEntity::BindDMX

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 127 · prototype

```
void FRemoteControlDMXProtocolEntity::BindDMX()
```

[Разбор связанной реализации](symbols-0900.md#sym-899263)

Комментарий исходника

```
Binds this entity to DMX
```

<a id="sym-899293"></a>

## FRemoteControlDMXProtocolEntity::UnbindDMX

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 130 · prototype

```
void FRemoteControlDMXProtocolEntity::UnbindDMX()
```

[Разбор связанной реализации](symbols-0900.md#sym-899264)

Комментарий исходника

```
Unbinds this entity from DMX
```

<a id="sym-899294"></a>

## FRemoteControlDMXProtocolEntity::SetAttributeName

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 139 · prototype

```
void FRemoteControlDMXProtocolEntity::SetAttributeName(const FName & AttributeName)
```

[Разбор связанной реализации](symbols-0900.md#sym-899265)

Комментарий исходника

```
Sets the attribute name of the entity. 
Use with care, the attribute name needs to exist in the fixture patch's active mode for the entity to be functional.

@param AttributeName			The DMX attribute name the entity corresponds to.
```

<a id="sym-899295"></a>

## FRemoteControlDMXProtocolEntity::Serialize

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 143 · prototype

```
bool FRemoteControlDMXProtocolEntity::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0900.md#sym-899266)

Комментарий исходника

```
Called when the struct is serialized
```

<a id="sym-899296"></a>

## FRemoteControlDMXProtocolEntity::PostSerialize

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 146 · prototype

```
void FRemoteControlDMXProtocolEntity::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0900.md#sym-899267)

Комментарий исходника

```
Called after the struct is serialized
```

<a id="sym-899297"></a>

## FRemoteControlDMXProtocolEntity::GetDMXLibraryProxy

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 158 · prototype

```
URemoteControlDMXLibraryProxy * FRemoteControlDMXProtocolEntity::GetDMXLibraryProxy(URemoteControlPreset * Preset)
```

[Разбор связанной реализации](symbols-0900.md#sym-899268)

Комментарий исходника

```
Gets or creates the DMX library proxy
```

<a id="sym-899298"></a>

## FRemoteControlProtocolDMX::FRemoteControlProtocolDMX

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 197 · function

```
FRemoteControlProtocolDMX::FRemoteControlProtocolDMX()
```

AST · строки 197–199

```
198 Инициализирует — : FRemoteControlProtocol(ProtocolName)
199 Пустое тело функции.
```

<a id="sym-899299"></a>

## FRemoteControlProtocolDMX::GetProtocolBindings

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 201 · function

```
TConstArrayView<FRemoteControlProtocolEntityWeakPtr> FRemoteControlProtocolDMX::GetProtocolBindings() const
```

AST · строки 201–204

```
203 Возвращает WeakProtocolsBindings
```

<a id="sym-899300"></a>

## FRemoteControlProtocolDMX::Bind

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 207 · prototype

```
void FRemoteControlProtocolDMX::Bind(TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> InRemoteControlProtocolEntity)
```

Комментарий исходника

```
~ Begin IRemoteControlProtocol interface
```

<a id="sym-899301"></a>

## FRemoteControlProtocolDMX::Unbind

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 208 · prototype

```
void FRemoteControlProtocolDMX::Unbind(TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> InRemoteControlProtocolEntity)
```

Реализация для этой записи пока не установлена.

<a id="sym-899302"></a>

## FRemoteControlProtocolDMX::UnbindAll

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 209 · prototype

```
void FRemoteControlProtocolDMX::UnbindAll()
```

[Разбор связанной реализации](symbols-0900.md#sym-899273)

<a id="sym-899303"></a>

## FRemoteControlProtocolDMX::GetProtocolScriptStruct

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 210 · function

```
UScriptStruct * FRemoteControlProtocolDMX::GetProtocolScriptStruct() const
```

Возвращает результат FRemoteControlDMXProtocolEntity::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–210

```
210 Возвращает FRemoteControlDMXProtocolEntity::StaticStruct()
```

<a id="sym-899304"></a>

## FRemoteControlProtocolDMX::RegisterColumns

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMX.h, строка 225 · prototype

```
void FRemoteControlProtocolDMX::RegisterColumns()
```

[Разбор связанной реализации](symbols-0900.md#sym-899272)

Комментарий исходника

```
Populates protocol specific columns.
```

<a id="sym-899305"></a>

## URemoteControlProtocolDMXSettings::GetOrCreateDefaultInputPortId

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMXSettings.h, строка 21 · prototype

```
FGuid URemoteControlProtocolDMXSettings::GetOrCreateDefaultInputPortId()
```

[Разбор связанной реализации](symbols-0900.md#sym-899278)

<a id="sym-899306"></a>

## URemoteControlProtocolDMXSettings::GetOnRemoteControlProtocolDMXSettingsChanged

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMXSettings.h, строка 25 · prototype

```
FSimpleMulticastDelegate & URemoteControlProtocolDMXSettings::GetOnRemoteControlProtocolDMXSettingsChanged()
```

[Разбор связанной реализации](symbols-0900.md#sym-899279)

Комментарий исходника

```
Returns a delegate broadcast whenever the Remote Control Protocol DMX Settings changed
```

<a id="sym-899307"></a>

## URemoteControlProtocolDMXSettings::GetDefaultInputPortIdPropertyNameChecked

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/Public/RemoteControlProtocolDMXSettings.h, строка 29 · function

```
FName URemoteControlProtocolDMXSettings::GetDefaultInputPortIdPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами URemoteControlProtocolDMXSettings, DefaultInputPortId_DEPRECATED. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает GET_MEMBER_NAME_CHECKED(URemoteControlProtocolDMXSettings, DefaultInputPortId_DEPRECATED)
```

<a id="sym-899308"></a>

## UE::RemoteControl::DMX::FRemoteControlProtocolDMXPresetUserDataDetails::MakeInstance

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Customizations/RemoteControlProtocolDMXPresetUserDataDetails.cpp, строка 18 · function

```
TSharedRef<IDetailCustomization> UE::RemoteControl::DMX::FRemoteControlProtocolDMXPresetUserDataDetails::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShared<FRemoteControlProtocolDMXPresetUserDataDetails>()
```

<a id="sym-899309"></a>

## UE::RemoteControl::DMX::FRemoteControlProtocolDMXPresetUserDataDetails::CustomizeDetails

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Customizations/RemoteControlProtocolDMXPresetUserDataDetails.cpp, строка 23 · function

```
void UE::RemoteControl::DMX::FRemoteControlProtocolDMXPresetUserDataDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 23–33

```
25 Записывает в DMXLibraryHandle значение DetailBuilder.GetProperty(URemoteControlDMXUserData::GetDMXLibraryMemberNameChecked())
26 Вызывает DMXLibraryHandle->MarkHiddenByCustomization()
27 Вызывает DMXLibraryHandle->MarkResetToDefaultCustomized()
29 Объявляет — constexpr const TCHAR* NoCategoryName = TEXT("nocategory");
30 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(NoCategoryName);
32 Вызывает CategoryBuilder.AddProperty(DMXLibraryHandle)
```

<a id="sym-899310"></a>

## UE::RemoteControl::DMX::FRemoteControlProtocolDMXPresetUserDataDetails::MakeInstance

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Customizations/RemoteControlProtocolDMXPresetUserDataDetails.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> UE::RemoteControl::DMX::FRemoteControlProtocolDMXPresetUserDataDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0900.md#sym-899308)

Комментарий исходника

```
Creates a new instance of this details customization.
```

<a id="sym-899311"></a>

## UE::RemoteControl::DMX::FRemoteControlProtocolDMXPresetUserDataDetails::CustomizeDetails

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Customizations/RemoteControlProtocolDMXPresetUserDataDetails.h, строка 19 · prototype

```
void UE::RemoteControl::DMX::FRemoteControlProtocolDMXPresetUserDataDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0900.md#sym-899309)

Комментарий исходника

```
~ Begin IDetailCustomization interface
```

<a id="sym-899312"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::Register

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 20 · function

```
void UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::Register()
```

AST · строки 20–26

```
22 Объявляет — static TSharedRef<FRemoteControlDMXLibraryBuilder> Instance = MakeShared<FRemoteControlDMXLibraryBuilder>();
24 Вызывает URemoteControlDMXLibraryProxy::GetOnPrePropertyPatchesChanged().AddSP(Instance, &FRemoteControlDMXLibraryBuilder::PrePropertyPatchesChanged)
25 Вызывает URemoteControlDMXLibraryProxy::GetOnPostPropertyPatchesChanged().AddSP(Instance, &FRemoteControlDMXLibraryBuilder::PostPropertyPatchesChanged)
```

<a id="sym-899313"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::PrePropertyPatchesChanged

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 28 · function

```
void UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::PrePropertyPatchesChanged(URemoteControlPreset * InOutPreset)
```

AST · строки 28–64

```
31 Записывает в Preset значение InOutPreset
33 Объявляет — URemoteControlDMXLibraryProxy* DMXLibraryProxy = GetDMXLibraryProxy();
34 Объявляет — UDMXLibrary* DMXLibrary = GetDMXLibrary();
35 Если (DMXLibraryProxy && DMXLibrary)
38   Объявляет — const TArray<TSharedRef<FRemoteControlDMXControlledPropertyPatch>> PreEditChangePropertyPatches = DMXLibraryProxy->GetPropertyPatches();
40   Вызывает PreviousFixturePatches.Reset()
41   Вызывает Algo::TransformIf(PreEditChangePropertyPatches, PreviousFixturePatches, [](const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& PropertyPatch) { return PropertyPatch->GetOwnerActor() && PropertyPatch->GetFixturePatch(); }, [](const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& PropertyPatch) { return PropertyPatch->GetFixturePatch(); })
53   Вызывает PreviousFixtureTypes.Reset()
54   Вызывает Algo::TransformIf(PreviousFixturePatches, PreviousFixtureTypes, [](const UDMXEntityFixturePatch* FixturePatch) { return FixturePatch->GetFixtureType(); }, [](const UDMXEntityFixturePatch* FixturePatch) { return FixturePatch->GetFixtureType(); })
```

<a id="sym-899314"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::PrePropertyPatchesChanged::__anona28a6db90102

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 43 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::PrePropertyPatchesChanged::__anona28a6db90102(const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& PropertyPatch)
```

Лямбда AST · строки 43–47

```
42 Захват лямбды — []
44 Возвращает PropertyPatch->GetOwnerActor() && PropertyPatch->GetFixturePatch()
```

<a id="sym-899315"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::PrePropertyPatchesChanged::__anona28a6db90202

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 49 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::PrePropertyPatchesChanged::__anona28a6db90202(const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& PropertyPatch)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — []
50 Возвращает PropertyPatch->GetFixturePatch()
```

<a id="sym-899316"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::PrePropertyPatchesChanged::__anona28a6db90302

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 56 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::PrePropertyPatchesChanged::__anona28a6db90302(const UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — []
57 Возвращает FixturePatch->GetFixtureType()
```

<a id="sym-899317"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::PrePropertyPatchesChanged::__anona28a6db90402

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 60 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::PrePropertyPatchesChanged::__anona28a6db90402(const UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — []
61 Возвращает FixturePatch->GetFixtureType()
```

<a id="sym-899318"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::PostPropertyPatchesChanged

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 66 · function

```
void UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::PostPropertyPatchesChanged()
```

AST · строки 66–100

```
68 Если (URemoteControlDMXLibraryProxy* DMXLibraryProxy = GetDMXLibraryProxy())
70   Объявляет — const TArray<TSharedRef<FRemoteControlDMXControlledPropertyPatch>> PostEditChangePropertyPatches = DMXLibraryProxy->GetPropertyPatches();
71   Вызывает FRemoteControlDMXPatchBuilder::BuildFixturePatches(AsShared(), PostEditChangePropertyPatches)
73   Объявляет — const URemoteControlDMXUserData* DMXUserData = GetDMXUserData();
74   Объявляет — const bool bAutoAssign = DMXUserData && DMXUserData->IsAutoPatch();
75   Если (bAutoAssign)
77     Вызывает AutoAssignFixturePatches(PostEditChangePropertyPatches)
79   Иначе
82     Объявляет — TArray<TSharedRef<FRemoteControlDMXControlledPropertyPatch>> NewPropertyPatches;
83     Вызывает Algo::TransformIf(PostEditChangePropertyPatches, NewPropertyPatches, [this](const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& PropertyPatch) { return PropertyPatch->GetFixturePatch() && !PreviousFixturePatches.Contains(PropertyPatch->GetFixturePatch()); }, [this](const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& PropertyPatch) { return PropertyPatch; })
95     Вызывает AutoAssignFixturePatches(NewPropertyPatches)
98   Вызывает RemoveObsoleteFixturesFromDMXLibrary(PostEditChangePropertyPatches)
```

<a id="sym-899319"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::PostPropertyPatchesChanged::__anona28a6db90502

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 85 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::PostPropertyPatchesChanged::__anona28a6db90502(const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& PropertyPatch)
```

Лямбда AST · строки 85–89

```
84 Захват лямбды — [this]
86 Возвращает PropertyPatch->GetFixturePatch() && !PreviousFixturePatches.Contains(PropertyPatch->GetFixturePatch())
```

<a id="sym-899320"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::PostPropertyPatchesChanged::__anona28a6db90602

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 91 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::PostPropertyPatchesChanged::__anona28a6db90602(const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& PropertyPatch)
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — [this]
92 Возвращает PropertyPatch
```

<a id="sym-899321"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetDMXUserData

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 102 · function

```
URemoteControlDMXUserData * UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetDMXUserData() const
```

Возвращает результат URemoteControlDMXUserData::GetOrCreateDMXUserData с аргументами Preset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает URemoteControlDMXUserData::GetOrCreateDMXUserData(Preset)
```

<a id="sym-899322"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetDMXLibraryProxy

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 107 · function

```
URemoteControlDMXLibraryProxy * UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetDMXLibraryProxy() const
```

AST · строки 107–111

```
109 Объявляет — URemoteControlDMXUserData* DMXUserData = GetDMXUserData();
110 Возвращает DMXUserData ? DMXUserData->GetDMXLibraryProxy() : nullptr
```

<a id="sym-899323"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetDMXLibrary

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 113 · function

```
UDMXLibrary * UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetDMXLibrary() const
```

AST · строки 113–117

```
115 Объявляет — URemoteControlDMXLibraryProxy* DMXLibraryProxy = GetDMXLibraryProxy();
116 Возвращает DMXLibraryProxy ? DMXLibraryProxy->GetDMXLibrary() : nullptr
```

<a id="sym-899324"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::RemoveObsoleteFixturesFromDMXLibrary

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 119 · function

```
void UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::RemoveObsoleteFixturesFromDMXLibrary(const TArray<TSharedRef<FRemoteControlDMXControlledPropertyPatch>> & PostEditChangePropertyPatches)
```

AST · строки 119–168

```
121 Объявляет — UDMXLibrary* DMXLibrary = GetDMXLibrary();
122 Если (DMXLibrary)
124   Перебор — for (UDMXEntityFixturePatch* PreviousFixturePatch : PreviousFixturePatches)
126     Если (!PreviousFixturePatch || !PreviousFixturePatch->GetParentLibrary())
128       Переходит к следующей итерации — continue;
131     Объявляет — const bool bFixturePatchStillReferenced = Algo::AnyOf(PostEditChangePropertyPatches, [PreviousFixturePatch](const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& PropertyPatch) { if (PropertyPatch->GetFixturePatch() == PreviousFixturePatch) { return true; } return false; });
142     Если (!bFixturePatchStillReferenced)
144       Вызывает UDMXEntityFixturePatch::RemoveFixturePatchFromLibrary(PreviousFixturePatch)
148   Перебор — for (UDMXEntityFixtureType* PreviousFixtureType : PreviousFixtureTypes)
150     Если (!PreviousFixtureType || !PreviousFixtureType->GetParentLibrary())
152       Переходит к следующей итерации — continue;
155     Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatchesInLibrary = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
157     Объявляет — const bool bFixtureTypeStillReferenced = Algo::AnyOf(FixturePatchesInLibrary, [PreviousFixtureType](const UDMXEntityFixturePatch* FixturePatch) { return FixturePatch && FixturePatch->GetFixtureType() == PreviousFixtureType; });
162     Если (!bFixtureTypeStillReferenced)
164       Вызывает UDMXEntityFixtureType::RemoveFixtureTypeFromLibrary(PreviousFixtureType)
```

<a id="sym-899325"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::RemoveObsoleteFixturesFromDMXLibrary::__anona28a6db90702

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 133 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::RemoveObsoleteFixturesFromDMXLibrary::__anona28a6db90702(const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& PropertyPatch)
```

Лямбда AST · строки 133–140

```
132 Захват лямбды — [PreviousFixturePatch]
134 Если (PropertyPatch->GetFixturePatch() == PreviousFixturePatch)
136   Возвращает true
139 Возвращает false
```

<a id="sym-899326"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::RemoveObsoleteFixturesFromDMXLibrary::__anona28a6db90802

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 158 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::RemoveObsoleteFixturesFromDMXLibrary::__anona28a6db90802(const UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 158–160

```
157 Захват лямбды — [PreviousFixtureType]
159 Возвращает FixturePatch && FixturePatch->GetFixtureType() == PreviousFixtureType
```

<a id="sym-899327"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::AutoAssignFixturePatches

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 170 · function

```
void UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::AutoAssignFixturePatches(const TArray<TSharedRef<FRemoteControlDMXControlledPropertyPatch>> & PostEditChangePropertyPatches)
```

AST · строки 170–248

```
172 Объявляет — URemoteControlDMXUserData* DMXUserData = GetDMXUserData();
173 Объявляет — UDMXLibrary* DMXLibrary = GetDMXLibrary();
174 Если (!DMXUserData || !DMXLibrary)
176   Завершает вызов без значения
179 Объявляет — TArray<UDMXEntityFixturePatch*> FixturePatches;
180 Вызывает Algo::TransformIf(PostEditChangePropertyPatches, FixturePatches, [](const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& PropertyPatch) { return PropertyPatch->GetFixturePatch() != nullptr; }, [](const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& PropertyPatch) { return PropertyPatch->GetFixturePatch(); })
191 Объявляет — const int32 GroupIndex = GetOrCreateGroupIndex(*DMXLibrary, FixturePatches);
192 Объявляет — const FName Tag = *(RCFixtureGroupTag + FString::FromInt(GroupIndex));
193 Перебор — for (UDMXEntityFixturePatch* FixturePatch : FixturePatches)
195   Вызывает FixturePatch->CustomTags.AddUnique(Tag)
199 Объявляет — const TMap<int32, TArray<UDMXEntityFixturePatch*>> GroupIndexToRCFixturePatchesMap = GetGroupIndexToRCFixturePatchesMap(*DMXLibrary);
202 Перебор — for (const TTuple<int32, TArray<UDMXEntityFixturePatch*>>& GroupIndexToRCFixturePatchesPair : GroupIndexToRCFixturePatchesMap)
204   Перебор — for (UDMXEntityFixturePatch* FixturePatch : GroupIndexToRCFixturePatchesPair.Value)
206     Вызывает FixturePatch->PreEditChange(nullptr)
208     Вызывает FixturePatch->SetStartingChannel(1)
209     Вызывает FixturePatch->SetUniverseID(1)
214 Объявляет — UDMXEntityFixturePatch* PreviousFixturePatch = nullptr;
215 Перебор — for (const TTuple<int32, TArray<UDMXEntityFixturePatch*>>& GroupIndexToRCFixturePatchesPair : GroupIndexToRCFixturePatchesMap)
217   Перебор — for (UDMXEntityFixturePatch* FixturePatch : GroupIndexToRCFixturePatchesPair.Value)
219     Объявляет — const int32 AutoAssingFromUniverse = DMXUserData->GetAutoAssignFromUniverse();
220     Объявляет — const int32 DesiredAbsoluteStartingChannel = [PreviousFixturePatch, AutoAssingFromUniverse]() { if (PreviousFixturePatch && PreviousFixturePatch->GetUniverseID() >= AutoAssingFromUniverse) { return (int64)PreviousFixturePatch->GetUniverseID() * DMX_UNIVERSE_SIZE + PreviousFixturePatch->GetEndingChannel(); } else { return (int64)AutoAssingFromUniverse * DMX_UNIVERSE_SIZE; } }();
234     Объявляет — const bool bFitsUniverse = DesiredAbsoluteStartingChannel % DMX_UNIVERSE_SIZE + FixturePatch->GetChannelSpan() <= DMX_UNIVERSE_SIZE;
235     Объявляет — const int64 AbsoluteStartingChannel = bFitsUniverse ? DesiredAbsoluteStartingChannel : (DesiredAbsoluteStartingChannel / DMX_UNIVERSE_SIZE + 1) * DMX_UNIVERSE_SIZE;
237     Объявляет — const int32 Universe = AbsoluteStartingChannel / DMX_UNIVERSE_SIZE;
238     Объявляет — const int32 Channel = AbsoluteStartingChannel % DMX_UNIVERSE_SIZE + 1;
240     Вызывает FixturePatch->SetUniverseID(Universe)
241     Вызывает FixturePatch->SetStartingChannel(Channel)
243     Вызывает FixturePatch->PostEditChange()
245     Записывает в PreviousFixturePatch значение FixturePatch
```

<a id="sym-899328"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::AutoAssignFixturePatches::__anona28a6db90902

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 182 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::AutoAssignFixturePatches::__anona28a6db90902(const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& PropertyPatch)
```

Лямбда AST · строки 182–184

```
181 Захват лямбды — []
183 Возвращает PropertyPatch->GetFixturePatch() != nullptr
```

<a id="sym-899329"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::AutoAssignFixturePatches::__anona28a6db90a02

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 186 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::AutoAssignFixturePatches::__anona28a6db90a02(const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& PropertyPatch)
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — []
187 Возвращает PropertyPatch->GetFixturePatch()
```

<a id="sym-899330"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::AutoAssignFixturePatches::__anona28a6db90b02

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 221 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::AutoAssignFixturePatches::__anona28a6db90b02()
```

Лямбда AST · строки 221–232

```
220 Захват лямбды — [PreviousFixturePatch, AutoAssingFromUniverse]
222 Если (PreviousFixturePatch && PreviousFixturePatch->GetUniverseID() >= AutoAssingFromUniverse)
224   Возвращает (int64)PreviousFixturePatch->GetUniverseID() * DMX_UNIVERSE_SIZE + PreviousFixturePatch->GetEndingChannel()
228 Иначе
230   Возвращает (int64)AutoAssingFromUniverse * DMX_UNIVERSE_SIZE
```

<a id="sym-899331"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetGroupIndexToRCFixturePatchesMap

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 250 · function

```
TMap<int32,TArray<UDMXEntityFixturePatch * >> UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetGroupIndexToRCFixturePatchesMap(const UDMXLibrary & DMXLibrary) const
```

AST · строки 250–280

```
252 Объявляет — TMap<int32, TArray<UDMXEntityFixturePatch*>> Result;
254 Объявляет — const TArray<UDMXEntityFixturePatch*> AllFixturePatchesInLibrary = DMXLibrary.GetEntitiesTypeCast<UDMXEntityFixturePatch>();
255 Перебор — for (UDMXEntityFixturePatch* FixturePatch : AllFixturePatchesInLibrary)
257   Если (!FixturePatch)
259     Переходит к следующей итерации — continue;
262   Объявляет — const FName* GroupTagPtr = Algo::FindByPredicate(FixturePatch->CustomTags, [](const FName& Tag) { return Tag.ToString().StartsWith(RCFixtureGroupTag); });
267   Объявляет — const int32 GroupIndex = GroupTagPtr ? ExtractGroupIndex(*GroupTagPtr) : INDEX_NONE;
268   Если (GroupIndex != INDEX_NONE)
270     Вызывает Result.FindOrAdd(GroupIndex).Add(FixturePatch)
274 Вызывает Result.KeyStableSort([](const int32 GroupIndexA, const int32 GroupIndexB) { return GroupIndexA <= GroupIndexB; })
279 Возвращает Result
```

<a id="sym-899332"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetGroupIndexToRCFixturePatchesMap::__anona28a6db90c02

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 263 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetGroupIndexToRCFixturePatchesMap::__anona28a6db90c02(const FName& Tag)
```

Лямбда AST · строки 263–265

```
262 Захват лямбды — []
264 Возвращает Tag.ToString().StartsWith(RCFixtureGroupTag)
```

<a id="sym-899333"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetGroupIndexToRCFixturePatchesMap::__anona28a6db90d02

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 275 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetGroupIndexToRCFixturePatchesMap::__anona28a6db90d02(const int32 GroupIndexA, const int32 GroupIndexB)
```

Лямбда AST · строки 275–277

```
274 Захват лямбды — []
276 Возвращает GroupIndexA <= GroupIndexB
```

<a id="sym-899334"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetOrCreateGroupIndex

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 282 · function

```
int32 UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetOrCreateGroupIndex(const UDMXLibrary & DMXLibrary,const TArray<UDMXEntityFixturePatch * > & FixturePatches) const
```

AST · строки 282–336

```
284 Объявляет — const FName* PreviouslySetTagPtr = [&FixturePatches]() -> const FName* { for (UDMXEntityFixturePatch* FixturePatch : FixturePatches) { const FName* GroupTagPtr = FixturePatch ? Algo::FindByPredicate(FixturePatch->CustomTags, [](const FName& Tag) { return Tag.ToString().StartsWith(RCFixtureGroupTag); }) : nullptr; if (GroupTagPtr) { return GroupTagPtr; } } return nullptr; }();
304 Объявляет — const int32 GroupIndex = PreviouslySetTagPtr ? ExtractGroupIndex(*PreviouslySetTagPtr) : INDEX_NONE;
305 Если (GroupIndex != INDEX_NONE)
307   Возвращает GroupIndex
309 Иначе
312   Объявляет — const TArray<UDMXEntityFixturePatch*> AllFixturePatchesInLibrary = DMXLibrary.GetEntitiesTypeCast<UDMXEntityFixturePatch>();
313   Объявляет — int32 NextGroupIndex = 0;
315   Перебор — for (const UDMXEntityFixturePatch* FixturePatch : AllFixturePatchesInLibrary)
317     Если (!FixturePatch || FixturePatches.Contains(FixturePatch))
319       Переходит к следующей итерации — continue;
322     Объявляет — const FName* OtherRCTagPtr = Algo::FindByPredicate(FixturePatch->CustomTags, [](const FName& Tag) { return Tag.ToString().StartsWith(RCFixtureGroupTag); });
327     Объявляет — const int32 OtherGroupIndex = OtherRCTagPtr ? ExtractGroupIndex(*OtherRCTagPtr) : INDEX_NONE;
328     Если (OtherGroupIndex != INDEX_NONE)
330       Записывает в NextGroupIndex значение FMath::Max(NextGroupIndex, OtherGroupIndex + 1)
334   Возвращает NextGroupIndex
```

<a id="sym-899335"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetOrCreateGroupIndex::__anona28a6db90e02

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 285 · function

```
const FName * UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetOrCreateGroupIndex::__anona28a6db90e02()
```

Лямбда AST · строки 285–301

```
284 Захват лямбды — [&FixturePatches]
286 Перебор — for (UDMXEntityFixturePatch* FixturePatch : FixturePatches)
288   Объявляет — const FName* GroupTagPtr = FixturePatch ? Algo::FindByPredicate(FixturePatch->CustomTags, [](const FName& Tag) { return Tag.ToString().StartsWith(RCFixtureGroupTag); }) : nullptr;
295   Если (GroupTagPtr)
297     Возвращает GroupTagPtr
300 Возвращает nullptr
```

<a id="sym-899336"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetOrCreateGroupIndex::__anona28a6db90e02::__anona28a6db90f02

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 290 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetOrCreateGroupIndex::__anona28a6db90e02::__anona28a6db90f02(const FName& Tag)
```

Лямбда AST · строки 290–292

```
289 Захват лямбды — []
291 Возвращает Tag.ToString().StartsWith(RCFixtureGroupTag)
```

<a id="sym-899337"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetOrCreateGroupIndex::__anona28a6db91002

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 323 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetOrCreateGroupIndex::__anona28a6db91002(const FName& Tag)
```

Лямбда AST · строки 323–325

```
322 Захват лямбды — []
324 Возвращает Tag.ToString().StartsWith(RCFixtureGroupTag)
```

<a id="sym-899338"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::ExtractGroupIndex

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.cpp, строка 338 · function

```
int32 UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::ExtractGroupIndex(const FName & Tag) const
```

AST · строки 338–351

```
340 Объявляет — FString TagString = Tag.ToString();
341 Если (TagString.RemoveFromStart(RCFixtureGroupTag))
343   Объявляет — int32 Result;
344   Если (LexTryParseString(Result, *TagString))
346     Возвращает Result
350 Возвращает INDEX_NONE
```

<a id="sym-899339"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::Register

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.h, строка 21 · prototype

```
void UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::Register()
```

[Разбор связанной реализации](symbols-0900.md#sym-899312)

Комментарий исходника

```
Creates an instance of the DMX Library builder
```

<a id="sym-899340"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetDMXUserData

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.h, строка 24 · prototype

```
URemoteControlDMXUserData * UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetDMXUserData() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899321)

Комментарий исходника

```
Returns the DMX User Data of the Remote Control Preset
```

<a id="sym-899341"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetDMXLibraryProxy

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.h, строка 27 · prototype

```
URemoteControlDMXLibraryProxy * UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetDMXLibraryProxy() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899322)

Комментарий исходника

```
Returns the DMX Library Proxy of the Remote Control Preset
```

<a id="sym-899342"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetDMXLibrary

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.h, строка 30 · prototype

```
UDMXLibrary * UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetDMXLibrary() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899323)

Комментарий исходника

```
Returns the DMX Library of used with this Remote Control Preset
```

<a id="sym-899343"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::PrePropertyPatchesChanged

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.h, строка 34 · prototype

```
void UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::PrePropertyPatchesChanged(URemoteControlPreset * InOutPreset)
```

[Разбор связанной реализации](symbols-0900.md#sym-899313)

Комментарий исходника

```
Called before property patches are being changed
```

<a id="sym-899344"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::PostPropertyPatchesChanged

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.h, строка 37 · prototype

```
void UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::PostPropertyPatchesChanged()
```

[Разбор связанной реализации](symbols-0900.md#sym-899318)

Комментарий исходника

```
Called after property patches were changed
```

<a id="sym-899345"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::RemoveObsoleteFixturesFromDMXLibrary

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.h, строка 40 · prototype

```
void UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::RemoveObsoleteFixturesFromDMXLibrary(const TArray<TSharedRef<FRemoteControlDMXControlledPropertyPatch>> & PostEditChangePropertyPatches)
```

[Разбор связанной реализации](symbols-0900.md#sym-899324)

Комментарий исходника

```
Removes unused Fixture Types and Fixture Patches from the DMX Library
```

<a id="sym-899346"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::AutoAssignFixturePatches

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.h, строка 43 · prototype

```
void UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::AutoAssignFixturePatches(const TArray<TSharedRef<FRemoteControlDMXControlledPropertyPatch>> & PostEditChangePropertyPatches)
```

[Разбор связанной реализации](symbols-0900.md#sym-899327)

Комментарий исходника

```
Auto assigns fixture patches in the DMX Library
```

<a id="sym-899347"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetGroupIndexToRCFixturePatchesMap

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.h, строка 46 · prototype

```
TMap<int32,TArray<UDMXEntityFixturePatch * >> UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetGroupIndexToRCFixturePatchesMap(const UDMXLibrary & DMXLibrary) const
```

[Разбор связанной реализации](symbols-0900.md#sym-899331)

Комментарий исходника

```
Returns all Remote Control related Fixture Patches in the DMX Library, grouped by group index
```

<a id="sym-899348"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetOrCreateGroupIndex

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.h, строка 49 · prototype

```
int32 UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::GetOrCreateGroupIndex(const UDMXLibrary & DMXLibrary,const TArray<UDMXEntityFixturePatch * > & FixturePatches) const
```

[Разбор связанной реализации](symbols-0900.md#sym-899334)

Комментарий исходника

```
Gets or creates a Group Index for a group of Fixture Patches.
```

<a id="sym-899349"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::ExtractGroupIndex

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXLibraryBuilder.h, строка 52 · prototype

```
int32 UE::RemoteControl::DMX::FRemoteControlDMXLibraryBuilder::ExtractGroupIndex(const FName & Tag) const
```

[Разбор связанной реализации](symbols-0900.md#sym-899338)

Комментарий исходника

```
Extracts a group index from a Fixture Patch tag
```

<a id="sym-899350"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::FRCSinglePatchBuilder

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 38 · prototype

```
UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::FRCSinglePatchBuilder(const TSharedRef<FRemoteControlDMXLibraryBuilder> & InDMXLibraryBuilder,const TSharedRef<FRemoteControlDMXControlledPropertyPatch> & InDMXControlledPropertyPatch)
```

[Разбор связанной реализации](symbols-0900.md#sym-899369)

Комментарий исходника

```
Constructs a single fixture patch and related fixture type if required from a property patch.
```

<a id="sym-899351"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::RebuildFixturePatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 43 · prototype

```
void UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::RebuildFixturePatch()
```

[Разбор связанной реализации](symbols-0900.md#sym-899370)

Комментарий исходника

```
Rebuilds a fixture patch in the DMX Library
```

<a id="sym-899352"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::IsPrimary

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 46 · prototype

```
bool UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::IsPrimary() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899371)

Комментарий исходника

```
Returns true if this builder builds a primary patch
```

<a id="sym-899353"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::ShouldClearPatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 49 · prototype

```
bool UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::ShouldClearPatch() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899373)

Комментарий исходника

```
Returns true if the patch should be cleared
```

<a id="sym-899354"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::CacheFixturePatchData

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 52 · prototype

```
void UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::CacheFixturePatchData()
```

[Разбор связанной реализации](symbols-0900.md#sym-899377)

Комментарий исходника

```
Caches fixture patch data into the FixturePatchData member
```

<a id="sym-899355"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::ClearFixtureTypes

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 55 · prototype

```
void UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::ClearFixtureTypes()
```

[Разбор связанной реализации](symbols-0900.md#sym-899378)

Комментарий исходника

```
Clears all fixture types used by the entities of this patch
```

<a id="sym-899356"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::ClearFixturePatches

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 58 · prototype

```
void UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::ClearFixturePatches()
```

[Разбор связанной реализации](symbols-0900.md#sym-899379)

Комментарий исходника

```
Clears all fixture patches  by the entities of this patch
```

<a id="sym-899357"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::UpdatePrimaryFixturePatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 61 · prototype

```
void UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::UpdatePrimaryFixturePatch()
```

[Разбор связанной реализации](symbols-0900.md#sym-899375)

Комментарий исходника

```
Updates a primary fixture patch
```

<a id="sym-899358"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::UpdateSecondaryFixturePatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 64 · prototype

```
void UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::UpdateSecondaryFixturePatch()
```

[Разбор связанной реализации](symbols-0900.md#sym-899376)

Комментарий исходника

```
Updates a secondary fixture patch
```

<a id="sym-899359"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::FindFixtureType

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 67 · prototype

```
UDMXEntityFixtureType * UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::FindFixtureType(UDMXLibrary & DMXLibrary)
```

[Разбор связанной реализации](symbols-0900.md#sym-899380)

Комментарий исходника

```
Finds a fixture type that corresponds with this property patch
```

<a id="sym-899360"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::UpdateFixtureType

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 70 · prototype

```
void UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::UpdateFixtureType(UDMXLibrary & InDMXLibrary,UDMXEntityFixtureType * & InOutFixtureType)
```

[Разбор связанной реализации](symbols-0900.md#sym-899382)

Комментарий исходника

```
Updates an existing fixture type that corresponds with this property patch
```

<a id="sym-899361"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::FindFixturePatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 73 · prototype

```
UDMXEntityFixturePatch * UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::FindFixturePatch(UDMXEntityFixtureType * FixtureType) const
```

[Разбор связанной реализации](symbols-0900.md#sym-899384)

Комментарий исходника

```
Finds a fixture patch that corresponds with this property patch
```

<a id="sym-899362"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::UpdateFixturePatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 76 · prototype

```
void UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::UpdateFixturePatch(UDMXLibrary & DMXLibrary,UDMXEntityFixtureType * FixtureType,UDMXEntityFixturePatch * ReuseFixturePatch)
```

[Разбор связанной реализации](symbols-0900.md#sym-899385)

Комментарий исходника

```
Updates an existing fixture patch that corresponds with this property patch
```

<a id="sym-899363"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::SetFixturePatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 79 · prototype

```
void UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::SetFixturePatch(UDMXEntityFixturePatch * PrimaryFixturePatch)
```

[Разбор связанной реализации](symbols-0900.md#sym-899387)

Комментарий исходника

```
Sets the fixture patch for this property patch.
```

<a id="sym-899364"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::SetIsPrimaryFixturePatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 82 · prototype

```
void UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::SetIsPrimaryFixturePatch(bool bIsPrimaryFixturePatch)
```

[Разбор связанной реализации](symbols-0900.md#sym-899388)

Комментарий исходника

```
Sets if the patch is a primary fixture patch
```

<a id="sym-899365"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::GetFixturePatchesFromProperties

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 85 · prototype

```
TArray<UDMXEntityFixturePatch * > UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::GetFixturePatchesFromProperties() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899389)

Комментарий исходника

```
Returns the fixture patches currently stored in DMXControlledProperties. Useful when rebuilding the patch from new properties.
```

<a id="sym-899366"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::GetDesiredName

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 88 · prototype

```
FString UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::GetDesiredName() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899390)

Комментарий исходника

```
Returns the desired name for the patch
```

<a id="sym-899367"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::GetOwnerObjectName

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 91 · prototype

```
FString UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::GetOwnerObjectName() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899391)

Комментарий исходника

```
Returns the name of the owner object
```

<a id="sym-899368"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::GetOwnerObjectTransform

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 94 · prototype

```
FTransform UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::GetOwnerObjectTransform() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899392)

Комментарий исходника

```
Returns the transform of the owner object or Identity if the owner object has no transform
```

<a id="sym-899369"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::FRCSinglePatchBuilder

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 110 · function

```
UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::FRCSinglePatchBuilder(const TSharedRef<FRemoteControlDMXLibraryBuilder> & InDMXLibraryBuilder,const TSharedRef<FRemoteControlDMXControlledPropertyPatch> & InDMXControlledPropertyPatch)
```

AST · строки 110–119

```
113 Инициализирует — : DMXLibraryBuilder(InDMXLibraryBuilder) , DMXControlledPropertyPatch(InDMXControlledPropertyPatch)
116 Записывает в DMXControlledProperties значение DMXControlledPropertyPatch->GetDMXControlledProperties()
118 Вызывает CacheFixturePatchData()
```

<a id="sym-899370"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::RebuildFixturePatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 121 · function

```
void UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::RebuildFixturePatch()
```

AST · строки 121–136

```
123 Если (ShouldClearPatch())
125   Вызывает ClearFixturePatches()
126   Вызывает ClearFixtureTypes()
128 Иначе
128   Если (IsPrimary())
130     Вызывает UpdatePrimaryFixturePatch()
132   Иначе
134     Вызывает UpdateSecondaryFixturePatch()
```

<a id="sym-899371"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::IsPrimary

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 138 · function

```
bool UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::IsPrimary() const
```

AST · строки 138–148

```
140 Возвращает Algo::AnyOf(DMXControlledProperties, [](const TSharedRef<FRemoteControlDMXControlledProperty>& Property) { const TArray<TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>>& Entities = Property->GetEntities(); const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>>& FirstEntity = !Entities.IsEmpty() ? Entities[0].ToSharedPtr() : nullptr; const FRemoteControlDMXProtocolEntity* FirstDMXEntity = FirstEntity.IsValid() && FirstEntity->IsValid() ? Entities[0]->Cast<FRemoteControlDMXProtocolEntity>() : nullptr; return FirstDMXEntity ? FirstDMXEntity->ExtraSetting.bIsPrimaryPatch : true; })
```

<a id="sym-899372"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::IsPrimary::__anonb6762fd40102

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 141 · function

```
UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::IsPrimary::__anonb6762fd40102(const TSharedRef<FRemoteControlDMXControlledProperty>& Property)
```

Лямбда AST · строки 141–147

```
140 Захват лямбды — []
142 Объявляет — const TArray<TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>>& Entities = Property->GetEntities();
143 Объявляет — const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>>& FirstEntity = !Entities.IsEmpty() ? Entities[0].ToSharedPtr() : nullptr;
144 Объявляет — const FRemoteControlDMXProtocolEntity* FirstDMXEntity = FirstEntity.IsValid() && FirstEntity->IsValid() ? Entities[0]->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
146 Возвращает FirstDMXEntity ? FirstDMXEntity->ExtraSetting.bIsPrimaryPatch : true
```

<a id="sym-899373"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::ShouldClearPatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 150 · function

```
bool UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::ShouldClearPatch() const
```

AST · строки 150–160

```
152 Возвращает Algo::AnyOf(DMXControlledProperties, [](const TSharedRef<FRemoteControlDMXControlledProperty>& Property) { const TArray<TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>>& Entities = Property->GetEntities(); const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>>& FirstEntity = !Entities.IsEmpty() ? Entities[0].ToSharedPtr() : nullptr; const FRemoteControlDMXProtocolEntity* FirstDMXEntity = FirstEntity.IsValid() && FirstEntity->IsValid() ? Entities[0]->Cast<FRemoteControlDMXProtocolEntity>() : nullptr; return FirstDMXEntity ? FirstDMXEntity->ExtraSetting.bRequestClearPatch : false; })
```

<a id="sym-899374"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::ShouldClearPatch::__anonb6762fd40202

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 153 · function

```
UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::ShouldClearPatch::__anonb6762fd40202(const TSharedRef<FRemoteControlDMXControlledProperty>& Property)
```

Лямбда AST · строки 153–159

```
152 Захват лямбды — []
154 Объявляет — const TArray<TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>>& Entities = Property->GetEntities();
155 Объявляет — const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>>& FirstEntity = !Entities.IsEmpty() ? Entities[0].ToSharedPtr() : nullptr;
156 Объявляет — const FRemoteControlDMXProtocolEntity* FirstDMXEntity = FirstEntity.IsValid() && FirstEntity->IsValid() ? Entities[0]->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
158 Возвращает FirstDMXEntity ? FirstDMXEntity->ExtraSetting.bRequestClearPatch : false
```

<a id="sym-899375"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::UpdatePrimaryFixturePatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 162 · function

```
void UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::UpdatePrimaryFixturePatch()
```

AST · строки 162–180

```
164 Объявляет — URemoteControlDMXUserData* DMXUserData = DMXLibraryBuilder->GetDMXUserData();
165 Объявляет — URemoteControlDMXLibraryProxy* DMXLibraryProxy = DMXLibraryBuilder->GetDMXLibraryProxy();
166 Объявляет — UDMXLibrary* DMXLibrary = DMXLibraryBuilder->GetDMXLibrary();
167 Если (DMXUserData && DMXLibraryProxy && DMXLibrary)
170   Вызывает SetIsPrimaryFixturePatch(true)
173   Объявляет — UDMXEntityFixtureType* FixtureType = FindFixtureType(*DMXLibrary);
174   Вызывает UpdateFixtureType(*DMXLibrary, FixtureType)
177   Объявляет — UDMXEntityFixturePatch* ReuseFixturePatch = FindFixturePatch(FixtureType);
178   Вызывает UpdateFixturePatch(*DMXLibrary, FixtureType, ReuseFixturePatch)
```

<a id="sym-899376"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::UpdateSecondaryFixturePatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 182 · function

```
void UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::UpdateSecondaryFixturePatch()
```

AST · строки 182–211

```
184 Объявляет — UDMXLibrary* DMXLibrary = DMXLibraryBuilder->GetDMXLibrary();
185 Если (!DMXLibrary)
187   Завершает вызов без значения
191 Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatches = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
192 Объявляет — UDMXEntityFixturePatch* const* PrimaryFixturePatchPtr = Algo::FindBy(FixturePatches, FixturePatchData.MVRFixtureUUID, &UDMXEntityFixturePatch::GetMVRFixtureUUID);
194 Объявляет — UDMXEntityFixturePatch* PrimaryFixturePatch = PrimaryFixturePatchPtr ? *PrimaryFixturePatchPtr : nullptr;
196 Объявляет — const FDMXFixtureMode* ModePtr = PrimaryFixturePatch ? PrimaryFixturePatch->GetActiveMode() : nullptr;
199 Объявляет — const bool bCanFollowPrimaryPatch = PrimaryFixturePatch && PrimaryFixturePatch->GetFixtureType() == FindFixtureType(*DMXLibrary);
200 Если (bCanFollowPrimaryPatch)
202   Вызывает SetIsPrimaryFixturePatch(false)
203   Вызывает SetFixturePatch(PrimaryFixturePatch)
205 Иначе
208   Вызывает SetIsPrimaryFixturePatch(true)
209   Вызывает UpdatePrimaryFixturePatch()
```

<a id="sym-899377"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::CacheFixturePatchData

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 213 · function

```
void UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::CacheFixturePatchData()
```

AST · строки 213–225

```
215 Если (const UDMXEntityFixturePatch* FixturePatch = DMXControlledPropertyPatch->GetFixturePatch())
217   Записывает в FixturePatchData.MVRFixtureUUID значение FixturePatch->GetMVRFixtureUUID()
218   Записывает в FixturePatchData.FixtureID значение FixturePatch->GetFixtureID()
220 Иначе
222   Записывает в FixturePatchData.MVRFixtureUUID значение FGuid::NewGuid()
223   Записывает в FixturePatchData.FixtureID значение 1
```

<a id="sym-899378"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::ClearFixtureTypes

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 227 · function

```
void UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::ClearFixtureTypes()
```

AST · строки 227–242

```
229 Перебор — for (const TSharedRef<FRemoteControlDMXControlledProperty>& Property : DMXControlledProperties)
231   Перебор — for (const TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>& Entity : Property->GetEntities())
233     Объявляет — FRemoteControlDMXProtocolEntity* DMXEntity = Entity->IsValid() ? Entity->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
234     Объявляет — UDMXEntityFixturePatch* FixturePatch = DMXEntity ? DMXEntity->ExtraSetting.FixturePatchReference.GetFixturePatch() : nullptr;
235     Объявляет — UDMXEntityFixtureType* FixtureType = FixturePatch ? FixturePatch->GetFixtureType() : nullptr;
236     Если (FixturePatch)
238       Вызывает UDMXEntityFixtureType::RemoveFixtureTypeFromLibrary(FixtureType)
```

<a id="sym-899379"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::ClearFixturePatches

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 244 · function

```
void UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::ClearFixturePatches()
```

AST · строки 244–260

```
246 Перебор — for (const TSharedRef<FRemoteControlDMXControlledProperty>& Property : DMXControlledProperties)
248   Перебор — for (const TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>& Entity : Property->GetEntities())
250     Объявляет — FRemoteControlDMXProtocolEntity* DMXEntity = Entity->IsValid() ? Entity->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
251     Объявляет — UDMXEntityFixturePatch* FixturePatch = DMXEntity ? DMXEntity->ExtraSetting.FixturePatchReference.GetFixturePatch() : nullptr;
252     Если (FixturePatch)
254       Вызывает UDMXEntityFixturePatch::RemoveFixturePatchFromLibrary(FixturePatch)
256       Записывает в DMXEntity->ExtraSetting.FixturePatchReference значение nullptr
```

<a id="sym-899380"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::FindFixtureType

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 262 · function

```
UDMXEntityFixtureType * UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::FindFixtureType(UDMXLibrary & DMXLibrary)
```

AST · строки 262–313

```
264 Объявляет — TArray<const FRemoteControlDMXProtocolEntity*> DMXEntities;
265 Перебор — for (const TSharedRef<FRemoteControlDMXControlledProperty>& Property : DMXControlledProperties)
267   Перебор — for (const TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>& Entity : Property->GetEntities())
269     Объявляет — FRemoteControlDMXProtocolEntity* DMXEntity = Entity->IsValid() ? Entity->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
270     Если (DMXEntity)
272       Вызывает DMXEntities.Add(DMXEntity)
277 Объявляет — const TArray<UDMXEntityFixtureType*> FixtureTypes = DMXLibrary.GetEntitiesTypeCast<UDMXEntityFixtureType>();
278 Объявляет — UDMXEntityFixtureType* const* FixtureTypePtr = Algo::FindByPredicate(FixtureTypes, [&DMXEntities](const UDMXEntityFixtureType* FixtureType) { if (!FixtureType || FixtureType->Modes.IsEmpty()) { return false; } const FDMXFixtureMode& Mode = FixtureType->Modes[0]; if (Mode.Functions.Num() != DMXEntities.Num()) { return false; } for (int32 FunctionIndex = 0; FunctionIndex < Mode.Functions.Num(); FunctionIndex++) { const FDMXFixtureFunction& Function = Mode.Functions[FunctionIndex]; const FRemoteControlDMXProtocolEntity* DMXEntity = DMXEntities.IsValidIndex(FunctionIndex) ? DMXEntities[FunctionIndex] : nullptr; if (!DMXEntity) { continue; } if (DMXEntity->ExtraSetting.AttributeName != Function.Attribute.Name || DMXEntity->ExtraSetting.DataType != Function.DataType || DMXEntity->ExtraSetting.bUseLSB != Function.bUseLSBMode) { return false; } } return true; });
312 Возвращает FixtureTypePtr ? *FixtureTypePtr : nullptr
```

<a id="sym-899381"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::FindFixtureType::__anonb6762fd40302

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 279 · function

```
UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::FindFixtureType::__anonb6762fd40302(const UDMXEntityFixtureType* FixtureType)
```

Лямбда AST · строки 279–310

```
278 Захват лямбды — [&DMXEntities]
280 Если (!FixtureType || FixtureType->Modes.IsEmpty())
282   Возвращает false
284 Объявляет — const FDMXFixtureMode& Mode = FixtureType->Modes[0];
286 Если (Mode.Functions.Num() != DMXEntities.Num())
288   Возвращает false
291 Цикл — for (int32 FunctionIndex = 0; FunctionIndex < Mode.Functions.Num(); FunctionIndex++)
293   Объявляет — const FDMXFixtureFunction& Function = Mode.Functions[FunctionIndex];
294   Объявляет — const FRemoteControlDMXProtocolEntity* DMXEntity = DMXEntities.IsValidIndex(FunctionIndex) ? DMXEntities[FunctionIndex] : nullptr;
296   Если (!DMXEntity)
298     Переходит к следующей итерации — continue;
301   Если (DMXEntity->ExtraSetting.AttributeName != Function.Attribute.Name || DMXEntity->ExtraSetting.DataType != Function.DataType || DMXEntity->ExtraSetting.bUseLSB != Function.bUseLSBMode)
305     Возвращает false
309 Возвращает true
```

<a id="sym-899382"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::UpdateFixtureType

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 315 · function

```
void UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::UpdateFixtureType(UDMXLibrary & InDMXLibrary,UDMXEntityFixtureType * & InOutFixtureType)
```

AST · строки 315–386

```
318 Объявляет — FDMXFixtureMode NewMode;
319 Записывает в NewMode.ModeName значение TEXT("RemoteControl")
321 Объявляет — TMap<FName, int32> AttributeNameToCountMap;
322 Перебор — for (const TSharedRef<FRemoteControlDMXControlledProperty>& Property : DMXControlledProperties)
324   Перебор — for (const TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>& Entity : Property->GetEntities())
326     Объявляет — FRemoteControlDMXProtocolEntity* DMXEntity = Entity->IsValid() ? Entity->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
327     Если (!DMXEntity)
329       Переходит к следующей итерации — continue;
332     Объявляет — const int32 NextFreeChannel = [&NewMode]() { const FDMXFixtureFunction* MaxFunctionPtr = Algo::MaxElementBy(NewMode.Functions, &FDMXFixtureFunction::Channel); return MaxFunctionPtr ? MaxFunctionPtr->GetLastChannel() + 1 : 1; }();
339     Объявляет — const FName CleanAttributeName = *DMXEntity->ExtraSetting.AttributeName.GetPlainNameString();
341     Объявляет — const int32 AttributeCount = AttributeNameToCountMap.FindOrAdd(CleanAttributeName, 1)++;
342     Объявляет — FName AttributeName = AttributeCount > 1 ? FName(CleanAttributeName, AttributeCount) : DMXEntity->ExtraSetting.AttributeName;
347     Вызывает DMXEntity->SetAttributeName(AttributeName)
350     Объявляет — FDMXFixtureFunction NewFunction;
351     Записывает в NewFunction.Attribute значение AttributeName
352     Записывает в NewFunction.FunctionName значение Property->ExposedProperty->FieldPathInfo.ToString()
353     Записывает в NewFunction.Channel значение NextFreeChannel
354     Записывает в NewFunction.DataType значение DMXEntity->ExtraSetting.DataType
355     Записывает в NewFunction.bUseLSBMode значение DMXEntity->ExtraSetting.bUseLSB
357     Объявляет — const int32 FunctionIndex = NewMode.Functions.Add(NewFunction);
360     Записывает в DMXEntity->ExtraSetting.FunctionIndex значение FunctionIndex
365 Если (InOutFixtureType && !InOutFixtureType->Modes.IsEmpty())
367   Записывает в InOutFixtureType->Modes[0] значение NewMode
369 Иначе
372   Объявляет — FDMXEntityFixtureTypeConstructionParams FixtureTypeConstructionParams;
373   Записывает в FixtureTypeConstructionParams.DMXCategory значение FDMXFixtureCategory(TEXT("Remote Control"))
374   Записывает в FixtureTypeConstructionParams.ParentDMXLibrary значение &InDMXLibrary
375   Записывает в FixtureTypeConstructionParams.Modes значение { NewMode }
377   Записывает в InOutFixtureType значение UDMXEntityFixtureType::CreateFixtureTypeInLibrary(FixtureTypeConstructionParams)
378   Вызывает check(InOutFixtureType)
380   Объявляет — const FString DesiredFixtureTypeName = TEXT("FT_") + GetDesiredName();
381   Записывает в InOutFixtureType->Name значение DesiredFixtureTypeName
384 Объявляет — constexpr int32 RCModeIndex = 0;
385 Вызывает InOutFixtureType->UpdateChannelSpan(RCModeIndex)
```

<a id="sym-899383"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::UpdateFixtureType::__anonb6762fd40402

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 333 · function

```
UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::UpdateFixtureType::__anonb6762fd40402()
```

Лямбда AST · строки 333–337

```
332 Захват лямбды — [&NewMode]
334 Объявляет — const FDMXFixtureFunction* MaxFunctionPtr = Algo::MaxElementBy(NewMode.Functions, &FDMXFixtureFunction::Channel);
336 Возвращает MaxFunctionPtr ? MaxFunctionPtr->GetLastChannel() + 1 : 1
```

<a id="sym-899384"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::FindFixturePatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 388 · function

```
UDMXEntityFixturePatch * UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::FindFixturePatch(UDMXEntityFixtureType * FixtureType) const
```

AST · строки 388–402

```
390 Объявляет — const TArray<UDMXEntityFixturePatch*> PreviousFixturePatches = GetFixturePatchesFromProperties();
391 Если (PreviousFixturePatches.Num() == 1)
393   Объявляет — const bool bSameFixtureType = PreviousFixturePatches[0] && PreviousFixturePatches[0]->GetFixtureType() && PreviousFixturePatches[0]->GetFixtureType() == FixtureType;
398   Возвращает bSameFixtureType ? PreviousFixturePatches[0] : nullptr
401 Возвращает nullptr
```

<a id="sym-899385"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::UpdateFixturePatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 404 · function

```
void UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::UpdateFixturePatch(UDMXLibrary & DMXLibrary,UDMXEntityFixtureType * FixtureType,UDMXEntityFixturePatch * ReuseFixturePatch)
```

AST · строки 404–446

```
406 Если (!FixtureType || !IsValid(FixtureType->GetParentLibrary()) || !ReuseFixturePatch)
410   Вызывает ClearFixturePatches()
413 Объявляет — UDMXEntityFixturePatch* FixturePatch = ReuseFixturePatch;
414 Если (!FixturePatch && FixtureType)
416   Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatches = DMXLibrary.GetEntitiesTypeCast<UDMXEntityFixturePatch>();
417   Объявляет — const bool bMVRFixtureUUIDAlreadyUsed = Algo::AnyOf(FixturePatches, [this](const UDMXEntityFixturePatch* OtherFixturePatch) { return OtherFixturePatch && OtherFixturePatch->GetMVRFixtureUUID() == FixturePatchData.MVRFixtureUUID; });
424   Объявляет — const FGuid UniqueMVRFixtureUUID = bMVRFixtureUUIDAlreadyUsed ? FGuid::NewGuid() : FixturePatchData.MVRFixtureUUID;
427   Объявляет — FDMXEntityFixturePatchConstructionParams FixturePatchConstructionParams;
428   Записывает в FixturePatchConstructionParams.FixtureTypeRef значение FDMXEntityFixtureTypeRef(FixtureType)
429   Записывает в FixturePatchConstructionParams.ActiveMode значение 0
430   Записывает в FixturePatchConstructionParams.MVRFixtureUUID значение UniqueMVRFixtureUUID
431   Записывает в FixturePatchConstructionParams.DefaultTransform значение GetOwnerObjectTransform()
433   Записывает в FixturePatch значение UDMXEntityFixturePatch::CreateFixturePatchInLibrary(FixturePatchConstructionParams)
434   Вызывает check(FixturePatch)
436   Записывает в FixturePatch->Name значение FDMXRuntimeUtils::FindUniqueEntityName(&DMXLibrary, UDMXEntityFixturePatch::StaticClass(), GetDesiredName())
439 Если (FixturePatch && FixtureType)
441   Вызывает FixturePatch->SetFixtureType(FixtureType)
442   Вызывает FixturePatch->GenerateFixtureID(FixturePatchData.FixtureID)
444   Вызывает SetFixturePatch(FixturePatch)
```

<a id="sym-899386"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::UpdateFixturePatch::__anonb6762fd40502

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 418 · function

```
UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::UpdateFixturePatch::__anonb6762fd40502(const UDMXEntityFixturePatch* OtherFixturePatch)
```

Лямбда AST · строки 418–422

```
417 Захват лямбды — [this]
419 Возвращает OtherFixturePatch && OtherFixturePatch->GetMVRFixtureUUID() == FixturePatchData.MVRFixtureUUID
```

<a id="sym-899387"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::SetFixturePatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 448 · function

```
void UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::SetFixturePatch(UDMXEntityFixturePatch * PrimaryFixturePatch)
```

AST · строки 448–461

```
450 Перебор — for (const TSharedRef<FRemoteControlDMXControlledProperty>& Property : DMXControlledProperties)
452   Перебор — for (const TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>& Entity : Property->GetEntities())
454     Объявляет — FRemoteControlDMXProtocolEntity* DMXEntity = Entity->IsValid() ? Entity->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
455     Если (DMXEntity)
457       Записывает в DMXEntity->ExtraSetting.FixturePatchReference значение PrimaryFixturePatch
```

<a id="sym-899388"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::SetIsPrimaryFixturePatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 463 · function

```
void UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::SetIsPrimaryFixturePatch(bool bIsPrimaryFixturePatch)
```

AST · строки 463–476

```
465 Перебор — for (const TSharedRef<FRemoteControlDMXControlledProperty>& Property : DMXControlledProperties)
467   Перебор — for (const TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>& Entity : Property->GetEntities())
469     Объявляет — FRemoteControlDMXProtocolEntity* DMXEntity = Entity->IsValid() ? Entity->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
470     Если (DMXEntity)
472       Записывает в DMXEntity->ExtraSetting.bIsPrimaryPatch значение bIsPrimaryFixturePatch
```

<a id="sym-899389"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::GetFixturePatchesFromProperties

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 478 · function

```
TArray<UDMXEntityFixturePatch * > UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::GetFixturePatchesFromProperties() const
```

AST · строки 478–490

```
480 Объявляет — TArray<UDMXEntityFixturePatch*> FixturePatches;
481 Перебор — for (const TSharedRef<FRemoteControlDMXControlledProperty>& Property : DMXControlledProperties)
483   Если (UDMXEntityFixturePatch* FixturePatch = Property->GetFixturePatch())
485     Вызывает FixturePatches.AddUnique(FixturePatch)
489 Возвращает FixturePatches
```

<a id="sym-899390"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::GetDesiredName

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 492 · function

```
FString UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::GetDesiredName() const
```

AST · строки 492–514

```
494 Объявляет — URemoteControlDMXUserData* DMXUserData = DMXLibraryBuilder->GetDMXUserData();
495 Если (DMXUserData)
497   Объявляет — ERemoteControlDMXPatchGroupMode PatchGroupMode = DMXUserData->GetPatchGroupMode();
499   Если (DMXControlledProperties.IsEmpty())
501     Возвращает TEXT("EmptyPatch")
503   Иначе
503     Если (PatchGroupMode == ERemoteControlDMXPatchGroupMode::GroupByOwner)
505       Возвращает GetOwnerObjectName()
507     Иначе
507       Если (!DMXControlledProperties.IsEmpty())
509         Возвращает FString::Printf(TEXT("%s_%s"), *GetOwnerObjectName(), *DMXControlledProperties[0]->ExposedProperty->FieldName.ToString())
513 Возвращает FText(LOCTEXT("InvalidPatchName", "InvalidPatch")).ToString()
```

<a id="sym-899391"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::GetOwnerObjectName

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 516 · function

```
FString UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::GetOwnerObjectName() const
```

AST · строки 516–532

```
518 Объявляет — const UObject* OwnerObject = DMXControlledProperties.IsEmpty() ? nullptr : DMXControlledProperties[0]->GetOwnerActor();
519 Если (!OwnerObject)
521   Возвращает FText(LOCTEXT("ObjectNotLoadedInfo", "Object is not loaded")).ToString()
524 Если (const AActor* Actor = Cast<AActor>(OwnerObject))
526   Возвращает *Actor->GetActorLabel()
528 Иначе
530   Возвращает OwnerObject->GetName()
```

<a id="sym-899392"></a>

## UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::GetOwnerObjectTransform

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 534 · function

```
FTransform UE::RemoteControl::DMX::Internal::FRCSinglePatchBuilder::GetOwnerObjectTransform() const
```

AST · строки 534–562

```
536 Объявляет — const UObject* OwnerObject = DMXControlledProperties.IsEmpty() ? nullptr : DMXControlledProperties[0]->ExposedProperty->GetBoundObject();
537 Если (!OwnerObject)
539   Возвращает FTransform::Identity
542 Если (const USceneComponent* SceneComponent = Cast<USceneComponent>(OwnerObject))
544   Возвращает SceneComponent->GetComponentTransform()
546 Иначе
546   Если (const USceneComponent* OuterSceneComponent = OwnerObject->GetTypedOuter<USceneComponent>())
548     Возвращает OuterSceneComponent->GetComponentTransform()
550   Иначе
550     Если (const AActor* Actor = Cast<AActor>(OwnerObject))
552       Возвращает Actor->GetTransform()
554     Иначе
554       Если (const AActor* OuterActor = OwnerObject->GetTypedOuter<AActor>())
556         Возвращает OuterActor->GetTransform()
558       Иначе
560         Возвращает FTransform::Identity
```

<a id="sym-899393"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXPatchBuilder::BuildFixturePatches

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 567 · function

```
void UE::RemoteControl::DMX::FRemoteControlDMXPatchBuilder::BuildFixturePatches(const TSharedRef<FRemoteControlDMXLibraryBuilder> & InDMXLibraryBuilder,const TArray<TSharedRef<FRemoteControlDMXControlledPropertyPatch>> & InDMXControlledPropertyPatches)
```

AST · строки 567–588

```
571 Операция — using FRCSinglePatchBuilder = Internal::FRCSinglePatchBuilder;
574 Объявляет — TArray<TSharedRef<FRCSinglePatchBuilder>> Builders;
575 Вызывает Algo::Transform(InDMXControlledPropertyPatches, Builders, [&InDMXLibraryBuilder](const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& PropertyPatch) { return MakeShareable(new FRCSinglePatchBuilder(InDMXLibraryBuilder, PropertyPatch)); })
581 Вызывает Algo::StableSortBy(Builders, &FRCSinglePatchBuilder::IsPrimary)
584 Перебор — for (const TSharedRef<FRCSinglePatchBuilder>& Builder : Builders)
586   Вызывает Builder->RebuildFixturePatch()
```

<a id="sym-899394"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXPatchBuilder::BuildFixturePatches::__anonb6762fd40602

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.cpp, строка 577 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXPatchBuilder::BuildFixturePatches::__anonb6762fd40602(const TSharedRef<FRemoteControlDMXControlledPropertyPatch>& PropertyPatch)
```

Лямбда AST · строки 577–579

```
576 Захват лямбды — [&InDMXLibraryBuilder]
578 Возвращает MakeShareable(new FRCSinglePatchBuilder(InDMXLibraryBuilder, PropertyPatch))
```

<a id="sym-899395"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXPatchBuilder::BuildFixturePatches

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/Library/RemoteControlDMXPatchBuilder.h, строка 17 · prototype

```
void UE::RemoteControl::DMX::FRemoteControlDMXPatchBuilder::BuildFixturePatches(const TSharedRef<FRemoteControlDMXLibraryBuilder> & InDMXLibraryBuilder,const TArray<TSharedRef<FRemoteControlDMXControlledPropertyPatch>> & InDMXControlledPropertyPatches)
```

[Разбор связанной реализации](symbols-0900.md#sym-899393)

Комментарий исходника

```
Builds fixture patches from property patches. Updates both the DMX Library and Remote Control Protocol DMX Entities.
```

<a id="sym-899396"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXAutoBindHandler::Register

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXAutoBindHandler.cpp, строка 19 · function

```
void UE::RemoteControl::DMX::FRemoteControlDMXAutoBindHandler::Register()
```

AST · строки 19–22

```
21 Объявляет — static const FRemoteControlDMXAutoBindHandler Instance = FRemoteControlDMXAutoBindHandler();
```

<a id="sym-899397"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXAutoBindHandler::Tick

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXAutoBindHandler.cpp, строка 24 · function

```
void UE::RemoteControl::DMX::FRemoteControlDMXAutoBindHandler::Tick(float DeltaTime)
```

AST · строки 24–53

```
26 Если (!UObjectInitialized())
28   Завершает вызов без значения
31 Объявляет — const IRemoteControlProtocolWidgetsModule& RCWidgetsModule = IRemoteControlProtocolWidgetsModule::Get();
32 Объявляет — const TSharedPtr<IRCProtocolBindingList> BindingList = RCWidgetsModule.GetProtocolBindingList();
33 Если (!BindingList.IsValid())
35   Завершает вызов без значения
38 Объявляет — URemoteControlPreset* Preset = BindingList.IsValid() ? BindingList->GetPreset() : nullptr;
39 Объявляет — const URemoteControlDMXUserData* DMXUserData = URemoteControlDMXUserData::GetOrCreateDMXUserData(Preset);
40 Если (!DMXUserData)
42   Завершает вызов без значения
46 Если (!DMXUserData->IsAutoPatch())
48   Перебор — for (const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>>& Entity : BindingList->GetAwaitingProtocolEntities())
50     Вызывает ProcessAutoBinding(Entity)
```

<a id="sym-899398"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXAutoBindHandler::GetStatId

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXAutoBindHandler.cpp, строка 55 · function

```
TStatId UE::RemoteControl::DMX::FRemoteControlDMXAutoBindHandler::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FRemoteControlDMXAutoBindHandler, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FRemoteControlDMXAutoBindHandler, STATGROUP_Tickables)
```

<a id="sym-899399"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXAutoBindHandler::ProcessAutoBinding

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXAutoBindHandler.cpp, строка 60 · function

```
void UE::RemoteControl::DMX::FRemoteControlDMXAutoBindHandler::ProcessAutoBinding(const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> & ProtocolEntity)
```

AST · строки 60–181

```
63 Если (!GIsEditor)
65   Завершает вызов без значения
69 Объявляет — const FRemoteControlDMXProtocolEntity* DMXProtocolEntity = ProtocolEntity.IsValid() ? ProtocolEntity->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
70 Объявляет — URemoteControlPreset* Preset = DMXProtocolEntity ? DMXProtocolEntity->GetOwner().Get() : nullptr;
71 Объявляет — const URemoteControlDMXUserData* DMXUserData = URemoteControlDMXUserData::GetOrCreateDMXUserData(Preset);
72 Если (!DMXProtocolEntity || !Preset || !DMXUserData || DMXUserData->IsAutoPatch())
77   Завершает вызов без значения
81 Объявляет — UDMXEntityFixturePatch* FixturePatch = DMXProtocolEntity->ExtraSetting.FixturePatchReference.GetFixturePatch();
82 Объявляет — const UDMXLibrary* DMXLibrary = FixturePatch ? FixturePatch->GetParentLibrary() : nullptr;
83 Если (!FixturePatch || !DMXLibrary)
85   Завершает вызов без значения
89 Объявляет — int32 NumSignals = 0;
90 Объявляет — TMap<TSharedRef<FDMXInputPort>, TArray<TSharedRef<FDMXSignal>>> InputPortToSignalsMap;
91 Перебор — for (const TSharedRef<FDMXInputPort>& InputPort : DMXLibrary->GetInputPorts())
93   Перебор — for (const TTuple<int32, TSharedPtr<FDMXSignal>>& ExternUniverseToSignalPair : InputPort->GameThreadGetAllDMXSignals())
95     Если (ExternUniverseToSignalPair.Value.IsValid())
97       Вызывает InputPortToSignalsMap.FindOrAdd(InputPort).Add(ExternUniverseToSignalPair.Value.ToSharedRef())
98       Операция — NumSignals++
103 Перебор — for (const TTuple<TSharedRef<FDMXInputPort>, TArray<TSharedRef<FDMXSignal>>>& InputPortToSignalPair : InputPortToSignalsMap)
106   Объявляет — const TArray<TSharedRef<FDMXSignal>>* OldSignalsPtr = LastInputPortToSignalsMap.Find(InputPortToSignalPair.Key);
107   Если (!OldSignalsPtr)
109     Переходит к следующей итерации — continue;
111   Объявляет — const TArray<TSharedRef<FDMXSignal>>& OldSignals = *OldSignalsPtr;
112   Объявляет — const TArray<TSharedRef<FDMXSignal>>& NewSignals = InputPortToSignalPair.Value;
115   Если (OldSignals.Num() != NewSignals.Num() || OldSignals == NewSignals)
118     Переходит к следующей итерации — continue;
122   Объявляет — bool bFoundAutoBinding = false;
123   Цикл — for (int32 SignalIndex = 0; SignalIndex < OldSignals.Num(); SignalIndex++)
125     Объявляет — const TSharedRef<FDMXSignal> OldSignal = OldSignals[SignalIndex];
126     Объявляет — const TSharedRef<FDMXSignal> NewSignal = NewSignals[SignalIndex];
129     Если (OldSignal->ChannelData.IsEmpty() || OldSignal->ChannelData.Num() != NewSignal->ChannelData.Num())
132       Переходит к следующей итерации — continue;
135     Объявляет — const bool bDataChanged = FMemory::Memcmp(OldSignal->ChannelData.GetData(), NewSignal->ChannelData.GetData(), OldSignal->ChannelData.Num()) != 0;
136     Если (!bDataChanged)
138       Переходит к следующей итерации — continue;
142     Объявляет — TOptional<int32> ChangedChannel;
143     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < OldSignal->ChannelData.Num(); ChannelIndex++)
145       Если (OldSignal->ChannelData[ChannelIndex] != NewSignal->ChannelData[ChannelIndex])
147         Записывает в ChangedChannel значение ChannelIndex + 1
148         Выходит из ближайшего цикла или switch — break;
152     Если (ChangedChannel.IsSet())
154       Объявляет — const TSharedPtr<IRemoteControlProtocol> Protocol = IRemoteControlProtocolModule::Get().GetProtocolByName(FRemoteControlProtocolDMX::ProtocolName);
155       Если (!Protocol.IsValid())
157         Завершает вызов без значения
160       Объявляет — const int32 Universe = InputPortToSignalPair.Key->ConvertExternToLocalUniverseID(NewSignal->ExternUniverseID);
161       Вызывает Protocol->Unbind(ProtocolEntity)
163       Вызывает FixturePatch->SetUniverseID(Universe)
164       Вызывает FixturePatch->SetStartingChannel(ChangedChannel.GetValue())
166       Вызывает Protocol->Bind(ProtocolEntity)
168       Записывает в bFoundAutoBinding значение true
169       Выходит из ближайшего цикла или switch — break;
173   Если (bFoundAutoBinding)
175     Выходит из ближайшего цикла или switch — break;
180 Записывает в LastInputPortToSignalsMap значение InputPortToSignalsMap
```

<a id="sym-899400"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXAutoBindHandler::Register

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXAutoBindHandler.h, строка 22 · prototype

```
void UE::RemoteControl::DMX::FRemoteControlDMXAutoBindHandler::Register()
```

[Разбор связанной реализации](symbols-0900.md#sym-899396)

Комментарий исходника

```
Registers the auto-bind handler with the engine
```

<a id="sym-899401"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXAutoBindHandler::IsTickable

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXAutoBindHandler.h, строка 26 · function

```
bool UE::RemoteControl::DMX::FRemoteControlDMXAutoBindHandler::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-899402"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXAutoBindHandler::IsTickableInEditor

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXAutoBindHandler.h, строка 27 · function

```
bool UE::RemoteControl::DMX::FRemoteControlDMXAutoBindHandler::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-899403"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXAutoBindHandler::Tick

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXAutoBindHandler.h, строка 28 · prototype

```
void UE::RemoteControl::DMX::FRemoteControlDMXAutoBindHandler::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0900.md#sym-899397)

<a id="sym-899404"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXAutoBindHandler::GetStatId

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXAutoBindHandler.h, строка 29 · prototype

```
TStatId UE::RemoteControl::DMX::FRemoteControlDMXAutoBindHandler::GetStatId() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899398)

<a id="sym-899405"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXAutoBindHandler::ProcessAutoBinding

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXAutoBindHandler.h, строка 36 · prototype

```
void UE::RemoteControl::DMX::FRemoteControlDMXAutoBindHandler::ProcessAutoBinding(const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> & ProtocolEntity)
```

[Разбор связанной реализации](symbols-0900.md#sym-899399)

Комментарий исходника

```
Processes auto binding
@param InProtocolEntityPtr	Protocol entity pointer
```

<a id="sym-899406"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogRemoteControlDMXEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-899407"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesGroupPatchWidgetFactory::Register

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesGroupPatchWidgetFactory.cpp, строка 11 · function

```
void UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesGroupPatchWidgetFactory::Register()
```

AST · строки 11–15

```
13 Объявляет — IRemoteControlUIModule& RemoteControlUIModule = FModuleManager::LoadModuleChecked<IRemoteControlUIModule>("RemoteControlUI");
14 Вызывает RemoteControlUIModule.RegisterExposedEntitiesGroupWidgetFactory(MakeShared<FRemoteControlDMXExposedEntitiesGroupPatchWidgetFactory>())
```

<a id="sym-899408"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesGroupPatchWidgetFactory::GetColumnName

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesGroupPatchWidgetFactory.cpp, строка 17 · function

```
FName UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesGroupPatchWidgetFactory::GetColumnName() const
```

AST · строки 17–20

```
19 Возвращает FRemoteControlProtocolDMX::PatchColumnName
```

<a id="sym-899409"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesGroupPatchWidgetFactory::GetProtocolName

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesGroupPatchWidgetFactory.cpp, строка 22 · function

```
FName UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesGroupPatchWidgetFactory::GetProtocolName() const
```

AST · строки 22–25

```
24 Возвращает FRemoteControlProtocolDMX::ProtocolName
```

<a id="sym-899410"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesGroupPatchWidgetFactory::MakeWidget

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesGroupPatchWidgetFactory.cpp, строка 27 · function

```
TSharedRef<SWidget> UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesGroupPatchWidgetFactory::MakeWidget(const FRCPanelExposedEntitiesGroupWidgetFactoryArgs & Args)
```

Возвращает результат SNew с аргументами SRemoteControlDMXExposedEntitiesGroupPatch, Args.WeakPreset, Args.ChildProperties. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает SNew(SRemoteControlDMXExposedEntitiesGroupPatch, Args.WeakPreset, Args.ChildProperties)
```

<a id="sym-899411"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesGroupPatchWidgetFactory::~FRemoteControlDMXExposedEntitiesGroupPatchWidgetFactory

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesGroupPatchWidgetFactory.h, строка 19 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesGroupPatchWidgetFactory::~FRemoteControlDMXExposedEntitiesGroupPatchWidgetFactory()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-899412"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesGroupPatchWidgetFactory::Register

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesGroupPatchWidgetFactory.h, строка 22 · prototype

```
void UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesGroupPatchWidgetFactory::Register()
```

[Разбор связанной реализации](symbols-0900.md#sym-899407)

Комментарий исходника

```
Registers this factory with the engine
```

<a id="sym-899413"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesGroupPatchWidgetFactory::GetColumnName

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesGroupPatchWidgetFactory.h, строка 26 · prototype

```
FName UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesGroupPatchWidgetFactory::GetColumnName() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899408)

Комментарий исходника

```
~ Begin IRCPanelExposedEntitiesGroupWidgetFactory interface
```

<a id="sym-899414"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesGroupPatchWidgetFactory::GetProtocolName

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesGroupPatchWidgetFactory.h, строка 27 · prototype

```
FName UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesGroupPatchWidgetFactory::GetProtocolName() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899409)

<a id="sym-899415"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesGroupPatchWidgetFactory::MakeWidget

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesGroupPatchWidgetFactory.h, строка 28 · prototype

```
TSharedRef<SWidget> UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesGroupPatchWidgetFactory::MakeWidget(const FRCPanelExposedEntitiesGroupWidgetFactoryArgs & Args)
```

[Разбор связанной реализации](symbols-0900.md#sym-899410)

<a id="sym-899416"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesListSettings::Register

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesListSettings.cpp, строка 21 · function

```
void UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesListSettings::Register()
```

AST · строки 21–25

```
23 Объявляет — static TSharedRef<IRCPanelExposedEntitiesListSettingsForProtocol> Instance = MakeShared<FRemoteControlDMXExposedEntitiesListSettings>();
24 Вызывает IRemoteControlUIModule::Get().RegisterExposedEntitiesListSettingsForProtocol(Instance)
```

<a id="sym-899417"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesListSettings::GetProtocolName

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesListSettings.cpp, строка 27 · function

```
FName UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesListSettings::GetProtocolName() const
```

AST · строки 27–30

```
29 Возвращает FRemoteControlProtocolDMX::ProtocolName
```

<a id="sym-899418"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesListSettings::GetListSettings

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesListSettings.cpp, строка 32 · function

```
FRCPanelExposedEntitiesListSettingsData UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesListSettings::GetListSettings(URemoteControlPreset * Preset) const
```

AST · строки 32–41

```
34 Объявляет — const URemoteControlDMXPerPresetEditorSettings* EditorSettings = URemoteControlDMXPerPresetEditorSettings::GetOrCreatePerPresetEditorSettings(Preset);
35 Если (EditorSettings)
37   Возвращает EditorSettings->ExposedEntitiesListSettings
40 Возвращает FRCPanelExposedEntitiesListSettingsData()
```

<a id="sym-899419"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesListSettings::OnSettingsChanged

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesListSettings.cpp, строка 43 · function

```
void UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesListSettings::OnSettingsChanged(URemoteControlPreset * Preset,const FRCPanelExposedEntitiesListSettingsData & ListSettings)
```

AST · строки 43–88

```
45 Объявляет — URemoteControlDMXUserData* DMXUserData = GetUserData(Preset);
46 Объявляет — URemoteControlDMXLibraryProxy* DMXLibraryProxy = DMXUserData ? DMXUserData->GetDMXLibraryProxy() : nullptr;
47 Если (Preset && DMXUserData && DMXLibraryProxy)
50   Объявляет — URemoteControlDMXPerPresetEditorSettings* EditorSettings = URemoteControlDMXPerPresetEditorSettings::GetOrCreatePerPresetEditorSettings(Preset);
51   Если (EditorSettings)
53     Вызывает EditorSettings->Modify()
54     Записывает в EditorSettings->ExposedEntitiesListSettings значение ListSettings
58   Объявляет — const ERemoteControlDMXPatchGroupMode PreviousPatchGroupMode = DMXUserData->GetPatchGroupMode();
60   Объявляет — const bool bGroupByOwner = DMXUserData->IsAutoPatch() && ListSettings.FieldGroupType == ERCFieldGroupType::Owner;
61   Объявляет — const ERemoteControlDMXPatchGroupMode NewPatchGroupMode = bGroupByOwner ? ERemoteControlDMXPatchGroupMode::GroupByOwner : ERemoteControlDMXPatchGroupMode::GroupByProperty;
63   Объявляет — const bool bPatchGroupModeChanged = PreviousPatchGroupMode != NewPatchGroupMode;
64   Если (bPatchGroupModeChanged)
66     Вызывает DMXUserData->Modify()
67     Вызывает DMXUserData->SetPatchGroupMode(NewPatchGroupMode)
71   Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatchesThatExceedUniverseSize = DMXLibraryProxy->FindPatchesThatExceedUniverseSize();
72   Если (!FixturePatchesThatExceedUniverseSize.IsEmpty())
74     Объявляет — const FText WarningInfo = LOCTEXT("PatchesExceedUniverse", "Remote control generated DMX patches exceed the universe size. See log for details.");
76     Объявляет — FNotificationInfo Info(WarningInfo);
77     Записывает в Info.bUseSuccessFailIcons значение true
78     Записывает в Info.ExpireDuration значение 10.f
80     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
82     Перебор — for (const UDMXEntityFixturePatch* FixturePatch : FixturePatchesThatExceedUniverseSize)
84       Вызывает UE_LOGF(LogRemoteControlDMXEditor, Warning, "Remote control generated patch '%ls' exceeds 512 channels. Only the first 512 channels will be available.", *FixturePatch->Name)
```

<a id="sym-899420"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesListSettings::GetUserData

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesListSettings.cpp, строка 90 · function

```
URemoteControlDMXUserData * UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesListSettings::GetUserData(URemoteControlPreset * Preset) const
```

AST · строки 90–103

```
92 Если (!Preset)
94   Возвращает nullptr
97 Объявляет — const TObjectPtr<UObject>* DMXUserDataObjectPtr = Algo::FindByPredicate(Preset->UserData, [](const TObjectPtr<UObject>& Object) { return Object && Object->GetClass() == URemoteControlDMXUserData::StaticClass(); });
102 Возвращает DMXUserDataObjectPtr ? CastChecked<URemoteControlDMXUserData>(*DMXUserDataObjectPtr) : nullptr
```

<a id="sym-899421"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesListSettings::GetUserData::__anon6f5ec4630102

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesListSettings.cpp, строка 98 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesListSettings::GetUserData::__anon6f5ec4630102(const TObjectPtr<UObject>& Object)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — []
99 Возвращает Object && Object->GetClass() == URemoteControlDMXUserData::StaticClass()
```

<a id="sym-899422"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesListSettings::~FRemoteControlDMXExposedEntitiesListSettings

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesListSettings.h, строка 18 · prototype

```
UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesListSettings::~FRemoteControlDMXExposedEntitiesListSettings()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-899423"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesListSettings::Register

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesListSettings.h, строка 21 · prototype

```
void UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesListSettings::Register()
```

[Разбор связанной реализации](symbols-0900.md#sym-899416)

Комментарий исходника

```
Registers the exposed entities list settings with the engine
```

<a id="sym-899424"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesListSettings::GetProtocolName

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesListSettings.h, строка 24 · prototype

```
FName UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesListSettings::GetProtocolName() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899417)

Комментарий исходника

```
~ Begin IRCPanelExposedEntityListSettings
```

<a id="sym-899425"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesListSettings::GetListSettings

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesListSettings.h, строка 25 · prototype

```
FRCPanelExposedEntitiesListSettingsData UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesListSettings::GetListSettings(URemoteControlPreset * Preset) const
```

[Разбор связанной реализации](symbols-0900.md#sym-899418)

<a id="sym-899426"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesListSettings::OnSettingsChanged

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesListSettings.h, строка 26 · prototype

```
void UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesListSettings::OnSettingsChanged(URemoteControlPreset * Preset,const FRCPanelExposedEntitiesListSettingsData & ListSettings)
```

[Разбор связанной реализации](symbols-0900.md#sym-899419)

<a id="sym-899427"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesListSettings::GetUserData

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesListSettings.h, строка 31 · prototype

```
URemoteControlDMXUserData * UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesListSettings::GetUserData(URemoteControlPreset * Preset) const
```

[Разбор связанной реализации](symbols-0900.md#sym-899420)

Комментарий исходника

```
Returns the DMX user data of the preset
```

<a id="sym-899428"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesPanelExtender::Register

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesPanelExtender.cpp, строка 16 · function

```
void UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesPanelExtender::Register()
```

AST · строки 16–20

```
18 Объявляет — IRemoteControlUIModule& RemoteControlUIModule = FModuleManager::LoadModuleChecked<IRemoteControlUIModule>("RemoteControlUI");
19 Вызывает RemoteControlUIModule.RegisterExposedEntitiesPanelExtender(MakeShared<FRemoteControlDMXExposedEntitiesPanelExtender>())
```

<a id="sym-899429"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesPanelExtender::MakeWidget

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesPanelExtender.cpp, строка 22 · function

```
TSharedRef<SWidget> UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesPanelExtender::MakeWidget(URemoteControlPreset * Preset,const IRCExposedEntitiesPanelExtender::FArgs & Args)
```

AST · строки 22–68

```
24 Если (!ensureMsgf(Preset, TEXT("Unexpected invalid preset provided when trying to extend the Exposed Entities Panel, cannot create exposed entities panel for DMX")) || !ensureMsgf(Args.ActiveProtocolAttribute.IsBound(), TEXT("Unexpected ActiveProtocolAttribute is not bound, cannot create exposed entities panel for DMX.")))
27   Возвращает SNullWidget::NullWidget
31 Объявляет — URemoteControlDMXUserData* DMXUserData = [Preset]() { TObjectPtr<UObject>* DMXUserDataObjectPtr = Algo::FindByPredicate(Preset->UserData, [](const TObjectPtr<UObject>& Object) { return Object && Object->GetClass() == URemoteControlDMXUserData::StaticClass(); }); if (DMXUserDataObjectPtr) { return CastChecked<URemoteControlDMXUserData>(*DMXUserDataObjectPtr); } else { URemoteControlDMXUserData* NewDMXUserData = NewObject<URemoteControlDMXUserData>(Preset); Preset->Modify(); Preset->UserData.Add(NewDMXUserData); return NewDMXUserData; } }();
52 Вызывает check(DMXUserData)
55 Объявляет — const TSharedRef<SWidget> ExtensionWidget = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Visibility_Lambda([Args]() { const bool bIsActiveProtocolDMX = Args.ActiveProtocolAttribute.IsBound() && Args.ActiveProtocolAttribute.Get() == FRemoteControlProtocolDMX::ProtocolName; return bIsActiveProtocolDMX ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SRemoteControlDMXPresetUserData, DMXUserData) ];
67 Возвращает ExtensionWidget
```

<a id="sym-899430"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesPanelExtender::MakeWidget::__anon7e44c3450102

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesPanelExtender.cpp, строка 32 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesPanelExtender::MakeWidget::__anon7e44c3450102()
```

Лямбда AST · строки 32–51

```
31 Захват лямбды — [Preset]
33 Объявляет — TObjectPtr<UObject>* DMXUserDataObjectPtr = Algo::FindByPredicate(Preset->UserData, [](const TObjectPtr<UObject>& Object) { return Object && Object->GetClass() == URemoteControlDMXUserData::StaticClass(); });
38 Если (DMXUserDataObjectPtr)
40   Возвращает CastChecked<URemoteControlDMXUserData>(*DMXUserDataObjectPtr)
42 Иначе
44   Объявляет — URemoteControlDMXUserData* NewDMXUserData = NewObject<URemoteControlDMXUserData>(Preset);
46   Вызывает Preset->Modify()
47   Вызывает Preset->UserData.Add(NewDMXUserData)
49   Возвращает NewDMXUserData
```

<a id="sym-899431"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesPanelExtender::MakeWidget::__anon7e44c3450102::__anon7e44c3450202

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesPanelExtender.cpp, строка 34 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesPanelExtender::MakeWidget::__anon7e44c3450102::__anon7e44c3450202(const TObjectPtr<UObject>& Object)
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — []
35 Возвращает Object && Object->GetClass() == URemoteControlDMXUserData::StaticClass()
```

<a id="sym-899432"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesPanelExtender::MakeWidget::__anon7e44c3450302

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesPanelExtender.cpp, строка 59 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesPanelExtender::MakeWidget::__anon7e44c3450302()
```

Лямбда AST · строки 59–62

```
58 Захват лямбды — [Args]
60 Объявляет — const bool bIsActiveProtocolDMX = Args.ActiveProtocolAttribute.IsBound() && Args.ActiveProtocolAttribute.Get() == FRemoteControlProtocolDMX::ProtocolName;
61 Возвращает bIsActiveProtocolDMX ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-899433"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesPanelExtender::~FRemoteControlDMXExposedEntitiesPanelExtender

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesPanelExtender.h, строка 18 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesPanelExtender::~FRemoteControlDMXExposedEntitiesPanelExtender()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-899434"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesPanelExtender::Register

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesPanelExtender.h, строка 21 · prototype

```
void UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesPanelExtender::Register()
```

[Разбор связанной реализации](symbols-0900.md#sym-899428)

Комментарий исходника

```
Registers the extender with the engine
```

<a id="sym-899435"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesPanelExtender::MakeWidget

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntitiesPanelExtender.h, строка 25 · prototype

```
TSharedRef<SWidget> UE::RemoteControl::DMX::FRemoteControlDMXExposedEntitiesPanelExtender::MakeWidget(URemoteControlPreset * Preset,const IRCExposedEntitiesPanelExtender::FArgs & Args)
```

[Разбор связанной реализации](symbols-0900.md#sym-899429)

Комментарий исходника

```
~ Begin IRCExposedEntitiesPanelExtender interface
```

<a id="sym-899436"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntityPatchWidgetFactory::Register

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntityPatchWidgetFactory.cpp, строка 11 · function

```
void UE::RemoteControl::DMX::FRemoteControlDMXExposedEntityPatchWidgetFactory::Register()
```

AST · строки 11–15

```
13 Объявляет — IRemoteControlUIModule& RemoteControlUIModule = FModuleManager::LoadModuleChecked<IRemoteControlUIModule>("RemoteControlUI");
14 Вызывает RemoteControlUIModule.RegisterExposedEntityWidgetFactory(MakeShared<FRemoteControlDMXExposedEntityPatchWidgetFactory>())
```

<a id="sym-899437"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntityPatchWidgetFactory::GetColumnName

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntityPatchWidgetFactory.cpp, строка 17 · function

```
FName UE::RemoteControl::DMX::FRemoteControlDMXExposedEntityPatchWidgetFactory::GetColumnName() const
```

AST · строки 17–20

```
19 Возвращает FRemoteControlProtocolDMX::PatchColumnName
```

<a id="sym-899438"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntityPatchWidgetFactory::GetProtocolName

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntityPatchWidgetFactory.cpp, строка 22 · function

```
FName UE::RemoteControl::DMX::FRemoteControlDMXExposedEntityPatchWidgetFactory::GetProtocolName() const
```

AST · строки 22–25

```
24 Возвращает FRemoteControlProtocolDMX::ProtocolName
```

<a id="sym-899439"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntityPatchWidgetFactory::MakePropertyWidget

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntityPatchWidgetFactory.cpp, строка 27 · function

```
TSharedRef<SWidget> UE::RemoteControl::DMX::FRemoteControlDMXExposedEntityPatchWidgetFactory::MakePropertyWidget(const FRCPanelExposedPropertyWidgetArgs & Args)
```

Возвращает результат SNew с аргументами SRemoteControlDMXExposedEntityPatch, Args.WeakPreset, Args.Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает SNew(SRemoteControlDMXExposedEntityPatch, Args.WeakPreset, Args.Property)
```

<a id="sym-899440"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntityPatchWidgetFactory::~FRemoteControlDMXExposedEntityPatchWidgetFactory

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntityPatchWidgetFactory.h, строка 15 · function

```
UE::RemoteControl::DMX::FRemoteControlDMXExposedEntityPatchWidgetFactory::~FRemoteControlDMXExposedEntityPatchWidgetFactory()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-899441"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntityPatchWidgetFactory::Register

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntityPatchWidgetFactory.h, строка 18 · prototype

```
void UE::RemoteControl::DMX::FRemoteControlDMXExposedEntityPatchWidgetFactory::Register()
```

[Разбор связанной реализации](symbols-0900.md#sym-899436)

Комментарий исходника

```
Registers the factory with the engine
```

<a id="sym-899442"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntityPatchWidgetFactory::GetColumnName

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntityPatchWidgetFactory.h, строка 22 · prototype

```
FName UE::RemoteControl::DMX::FRemoteControlDMXExposedEntityPatchWidgetFactory::GetColumnName() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899437)

Комментарий исходника

```
~ Begin IRCPanelExposedEntitiesGroupWidgetFactory interface
```

<a id="sym-899443"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntityPatchWidgetFactory::GetProtocolName

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntityPatchWidgetFactory.h, строка 23 · prototype

```
FName UE::RemoteControl::DMX::FRemoteControlDMXExposedEntityPatchWidgetFactory::GetProtocolName() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899438)

<a id="sym-899444"></a>

## UE::RemoteControl::DMX::FRemoteControlDMXExposedEntityPatchWidgetFactory::MakePropertyWidget

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXExposedEntityPatchWidgetFactory.h, строка 24 · prototype

```
TSharedRef<SWidget> UE::RemoteControl::DMX::FRemoteControlDMXExposedEntityPatchWidgetFactory::MakePropertyWidget(const FRCPanelExposedPropertyWidgetArgs & Args)
```

[Разбор связанной реализации](symbols-0900.md#sym-899439)

<a id="sym-899445"></a>

## URemoteControlDMXPerPresetEditorSettings::GetOrCreatePerPresetEditorSettings

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXPerPresetEditorSettings.cpp, строка 8 · function

```
URemoteControlDMXPerPresetEditorSettings * URemoteControlDMXPerPresetEditorSettings::GetOrCreatePerPresetEditorSettings(URemoteControlPreset * Preset)
```

AST · строки 8–29

```
10 Объявляет — URemoteControlDMXUserData* DMXUserData = URemoteControlDMXUserData::GetOrCreateDMXUserData(Preset);
12 Если (DMXUserData->PerPresetEditorSettings && DMXUserData->PerPresetEditorSettings->GetClass() == URemoteControlDMXPerPresetEditorSettings::StaticClass())
14   Возвращает CastChecked<URemoteControlDMXPerPresetEditorSettings>(DMXUserData->PerPresetEditorSettings)
16 Иначе
18   Объявляет — URemoteControlDMXPerPresetEditorSettings* NewSettings = NewObject<URemoteControlDMXPerPresetEditorSettings>(DMXUserData, NAME_None);
21   Записывает в NewSettings->ExposedEntitiesListSettings.FieldGroupType значение ERCFieldGroupType::Owner
22   Записывает в NewSettings->ExposedEntitiesListSettings.FieldGroupOrder значение ERCFieldGroupOrder::Ascending
25   Записывает в DMXUserData->PerPresetEditorSettings значение NewSettings
27   Возвращает CastChecked<URemoteControlDMXPerPresetEditorSettings>(DMXUserData->PerPresetEditorSettings)
```

<a id="sym-899446"></a>

## URemoteControlDMXPerPresetEditorSettings::GetOrCreatePerPresetEditorSettings

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlDMXPerPresetEditorSettings.h, строка 21 · prototype

```
URemoteControlDMXPerPresetEditorSettings * URemoteControlDMXPerPresetEditorSettings::GetOrCreatePerPresetEditorSettings(URemoteControlPreset * Preset)
```

[Разбор связанной реализации](symbols-0900.md#sym-899445)

Комментарий исходника

```
Returns the remote control DMX editor settings for the specified preset
```

<a id="sym-899447"></a>

## FRemoteControlProtocolDMXEditorModule::StartupModule

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlProtocolDMXEditorModule.cpp, строка 22 · prototype

```
void FRemoteControlProtocolDMXEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0900.md#sym-899449)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-899448"></a>

## FRemoteControlProtocolDMXEditorModule::ShutdownModule

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlProtocolDMXEditorModule.cpp, строка 23 · prototype

```
void FRemoteControlProtocolDMXEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0900.md#sym-899450)

<a id="sym-899449"></a>

## FRemoteControlProtocolDMXEditorModule::StartupModule

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlProtocolDMXEditorModule.cpp, строка 27 · function

```
void FRemoteControlProtocolDMXEditorModule::StartupModule()
```

AST · строки 27–37

```
29 Объявляет — using namespace UE::RemoteControl::DMX;
31 Вызывает FRemoteControlDMXLibraryBuilder::Register()
32 Вызывает FRemoteControlDMXAutoBindHandler::Register()
33 Вызывает FRemoteControlDMXExposedEntitiesListSettings::Register()
34 Вызывает FRemoteControlDMXExposedEntitiesPanelExtender::Register()
35 Вызывает FRemoteControlDMXExposedEntitiesGroupPatchWidgetFactory::Register()
36 Вызывает FRemoteControlDMXExposedEntityPatchWidgetFactory::Register()
```

<a id="sym-899450"></a>

## FRemoteControlProtocolDMXEditorModule::ShutdownModule

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlProtocolDMXEditorModule.cpp, строка 39 · function

```
void FRemoteControlProtocolDMXEditorModule::ShutdownModule()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-899451"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/RemoteControlProtocolDMXEditorModule.cpp, строка 44 · prototype

```
IMPLEMENT_MODULE(FRemoteControlProtocolDMXEditorModule,RemoteControlProtocolDMXEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-899452"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::Construct

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.cpp, строка 21 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::Construct(const FArguments & InArgs,const TWeakObjectPtr<URemoteControlPreset> & InWeakPreset,const TArray<TSharedRef<FRemoteControlProperty>> & InChildProperties)
```

AST · строки 21–64

```
26 Записывает в WeakPreset значение InWeakPreset
27 Если (!InWeakPreset.IsValid() || InChildProperties.IsEmpty())
29   Завершает вызов без значения
31 Объявляет — URemoteControlPreset* Preset = WeakPreset.Get();
32 Вызывает check(Preset)
35 Перебор — for (const TSharedRef<FRemoteControlProperty>& Property : InChildProperties)
37   Перебор — for (const FRemoteControlProtocolBinding& Binding : Property->ProtocolBindings)
39     Объявляет — const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> Entity = Binding.GetRemoteControlProtocolEntityPtr();
40     Если (!Entity.IsValid() || !Entity->IsValid())
42       Переходит к следующей итерации — continue;
45     Объявляет — FRemoteControlDMXProtocolEntity* DMXEntity = Entity->Cast<FRemoteControlDMXProtocolEntity>();
46     Если (!DMXEntity)
48       Переходит к следующей итерации — continue;
51     Вызывает Entities.Add(Entity.ToSharedRef())
55 Вызывает RequestRefresh()
57 Вызывает URemoteControlDMXLibraryProxy::GetOnPostPropertyPatchesChanged().AddSP(this, &SRemoteControlDMXExposedEntitiesGroupPatch::RequestRefresh)
58 Вызывает UDMXEntityFixtureType::GetOnFixtureTypeChanged().AddSP(this, &SRemoteControlDMXExposedEntitiesGroupPatch::OnFixtureTypeChanged)
59 Вызывает UDMXEntityFixturePatch::GetOnFixturePatchChanged().AddSP(this, &SRemoteControlDMXExposedEntitiesGroupPatch::OnFixturePatchChanged)
60 Вызывает Preset->OnEntityExposed().AddSP(this, &SRemoteControlDMXExposedEntitiesGroupPatch::OnEntityExposedOrUnexposed)
61 Вызывает Preset->OnEntityUnexposed().AddSP(this, &SRemoteControlDMXExposedEntitiesGroupPatch::OnEntityExposedOrUnexposed)
62 Вызывает Preset->OnEntityRebind().AddSP(this, &SRemoteControlDMXExposedEntitiesGroupPatch::OnEntityRebind)
63 Вызывает Preset->OnEntitiesUpdated().AddSP(this, &SRemoteControlDMXExposedEntitiesGroupPatch::OnEntitiesUpdated)
```

<a id="sym-899453"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::Refresh

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.cpp, строка 66 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::Refresh()
```

AST · строки 66–151

```
68 Вызывает RefreshTimerHandle.Invalidate()
71 Объявляет — const URemoteControlDMXUserData* DMXUserData = GetDMXUserData();
72 Если (!DMXUserData || DMXUserData->GetPatchGroupMode() != ERemoteControlDMXPatchGroupMode::GroupByOwner)
74   Операция — ChildSlot [ SNullWidget::NullWidget ]
79   Завершает вызов без значения
83 Вызывает WeakFixturePatches.Reset()
85 Объявляет — const UDMXEntityFixturePatch* FixturePatch = GetFixturePatch();
86 Объявляет — const UDMXEntityFixtureType* FixtureType = FixturePatch ? FixturePatch->GetFixtureType() : nullptr;
87 Если (FixturePatch && FixtureType)
89   Объявляет — const TArray<TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>> AllEntities = FRemoteControlDMXProtocolEntity::GetAllDMXProtocolEntitiesInPreset(WeakPreset.Get());
90   Перебор — for (const TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>& Entity : AllEntities)
92     Объявляет — const FRemoteControlDMXProtocolEntity* DMXEntity = Entity->IsValid() ? Entity->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
93     Если (!DMXEntity || !DMXEntity->ExtraSetting.bIsPrimaryPatch)
96       Переходит к следующей итерации — continue;
99     Объявляет — UDMXEntityFixturePatch* OtherFixturePatch = DMXEntity->ExtraSetting.FixturePatchReference.GetFixturePatch();
100     Если (OtherFixturePatch && OtherFixturePatch != FixturePatch && OtherFixturePatch->GetFixtureType() == FixtureType)
104       Вызывает WeakFixturePatches.AddUnique(OtherFixturePatch)
109 Если (Entities.IsEmpty())
111   Операция — ChildSlot [ SNew(STextBlock) .Text(LOCTEXT("GroupCannotBePatchedInfo", "Not bound to DMX")) ]
117 Иначе
119   Операция — ChildSlot [ SNew(SComboButton) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([this]() { if (const UDMXEntityFixturePatch* FixturePatch = GetFixturePatch()) { const FText FixturePatchNameText = FText::FromString(FixturePatch->Name); if (IsPrimaryFixturePatch()) { return FixturePatchNameText; } else { return FText::Format(LOCTEXT("SecondaryFixturePatchText", "Same as {0}"), FixturePatchNameText); } } else { return LOCTEXT("NotPatchedInfo", "Not Patched"); } }) ] .MenuContent() [ CreateMenu() ] ]
```

<a id="sym-899454"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::Refresh::__anon1fd84f130102

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.cpp, строка 126 · function

```
UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::Refresh::__anon1fd84f130102()
```

Лямбда AST · строки 126–143

```
125 Захват лямбды — [this]
127 Если (const UDMXEntityFixturePatch* FixturePatch = GetFixturePatch())
129   Объявляет — const FText FixturePatchNameText = FText::FromString(FixturePatch->Name);
130   Если (IsPrimaryFixturePatch())
132     Возвращает FixturePatchNameText
134   Иначе
136     Возвращает FText::Format(LOCTEXT("SecondaryFixturePatchText", "Same as {0}"), FixturePatchNameText)
139 Иначе
141   Возвращает LOCTEXT("NotPatchedInfo", "Not Patched")
```

<a id="sym-899455"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::RequestRefresh

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.cpp, строка 153 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::RequestRefresh()
```

AST · строки 153–159

```
155 Если (!RefreshTimerHandle.IsValid())
157   Записывает в RefreshTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SRemoteControlDMXExposedEntitiesGroupPatch::Refresh))
```

<a id="sym-899456"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::CreateMenu

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.cpp, строка 161 · function

```
TSharedRef<SWidget> UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::CreateMenu()
```

AST · строки 161–244

```
163 Если (!ensureMsgf(!Entities.IsEmpty(), TEXT("Expected valid entities to create fixture patch combo box but got none")))
165   Возвращает SNullWidget::NullWidget
168 Объявляет — constexpr bool bShouldCloseWindowAfterSelection = true;
169 Объявляет — const TSharedPtr<FUICommandList> NullCommandList = nullptr;
170 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterSelection, NullCommandList);
172 Вызывает MenuBuilder.SetSearchable(true)
173 Вызывает MenuBuilder.AddSearchWidget()
175 Объявляет — const FName NoExtensionHook = NAME_None;
176 Объявляет — const FText NoLabel = FText::GetEmpty();
177 Объявляет — const FText NoTooltip = FText::GetEmpty();
180 Вызывает MenuBuilder.BeginSection("Actions", LOCTEXT("ActionsSectionLabel", "Actions"))
182 Если (GetFixturePatch())
185   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearPatchLabel", "Clear"), LOCTEXT("ClearPatchTooltip", "Clears the fixture patch. The properties will not receive DMX when the patch is cleared."), FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &SRemoteControlDMXExposedEntitiesGroupPatch::ClearPatch) ) )
196 Если (!GetFixturePatch() || !IsPrimaryFixturePatch())
199   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("GeneratePatchLabel", "Generate Patch"), LOCTEXT("GeneratePatchTooltip", "Generates a new fixture patch for this owner."), FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &SRemoteControlDMXExposedEntitiesGroupPatch::GeneratePatch) ) )
210 Вызывает MenuBuilder.EndSection()
213 Если (!WeakFixturePatches.IsEmpty())
215   Вызывает MenuBuilder.BeginSection("FixturePatch", LOCTEXT("FixturePatchSectionLabel", "Patch same as.."))
217   Перебор — for (const TWeakObjectPtr<UDMXEntityFixturePatch>& WeakFixturePatch : WeakFixturePatches)
219     Объявляет — UDMXEntityFixturePatch* FixturePatch = WeakFixturePatch.Get();
220     Если (!FixturePatch)
222       Переходит к следующей итерации — continue;
225     Вызывает MenuBuilder.AddMenuEntry ( FText::FromString(FixturePatch->Name), NoTooltip, FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &SRemoteControlDMXExposedEntitiesGroupPatch::OnFixturePatchSelected, WeakFixturePatch) ), NoExtensionHook, EUserInterfaceActionType::Button )
240   Вызывает MenuBuilder.EndSection()
243 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-899457"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::ClearPatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.cpp, строка 246 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::ClearPatch()
```

AST · строки 246–259

```
248 Перебор — for (const TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>& Entity : Entities)
250   Если (FRemoteControlDMXProtocolEntity* DMXEntity = Entity->Cast<FRemoteControlDMXProtocolEntity>())
252     Записывает в DMXEntity->ExtraSetting.bIsPrimaryPatch значение true
253     Записывает в DMXEntity->ExtraSetting.FixturePatchReference значение nullptr
254     Записывает в DMXEntity->ExtraSetting.bRequestClearPatch значение true
256     Вызывает DMXEntity->Invalidate()
```

<a id="sym-899458"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::GeneratePatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.cpp, строка 261 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::GeneratePatch()
```

AST · строки 261–273

```
263 Перебор — for (const TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>& Entity : Entities)
265   Если (FRemoteControlDMXProtocolEntity* DMXEntity = Entity->Cast<FRemoteControlDMXProtocolEntity>())
267     Записывает в DMXEntity->ExtraSetting.bIsPrimaryPatch значение true
268     Записывает в DMXEntity->ExtraSetting.bRequestClearPatch значение false
270     Вызывает DMXEntity->Invalidate()
```

<a id="sym-899459"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::SetAutoPatchEnabled

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.cpp, строка 275 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::SetAutoPatchEnabled(bool bEnabled)
```

AST · строки 275–281

```
277 Если (URemoteControlDMXUserData* DMXUserData = GetDMXUserData())
279   Вызывает DMXUserData->SetAutoPatchEnabled(bEnabled)
```

<a id="sym-899460"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnFixturePatchSelected

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.cpp, строка 283 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnFixturePatchSelected(TWeakObjectPtr<UDMXEntityFixturePatch> WeakFixturePatch)
```

AST · строки 283–304

```
285 Если (!ensureMsgf(WeakFixturePatch.IsValid(), TEXT("Trying to set fixture patch for remote control owner, but fixture patch is no longer valid.")))
287   Завершает вызов без значения
290 Перебор — for (const TSharedRef<TStructOnScope<FRemoteControlProtocolEntity>>& Entity : Entities)
292   Если (FRemoteControlDMXProtocolEntity* DMXEntity = Entity->Cast<FRemoteControlDMXProtocolEntity>())
294     Если (DMXEntity->ExtraSetting.FixturePatchReference.GetFixturePatch() != WeakFixturePatch.Get())
296       Записывает в DMXEntity->ExtraSetting.FixturePatchReference значение WeakFixturePatch.Get()
297       Записывает в DMXEntity->ExtraSetting.bIsPrimaryPatch значение false
298       Записывает в DMXEntity->ExtraSetting.bRequestClearPatch значение false
300       Вызывает DMXEntity->Invalidate()
```

<a id="sym-899461"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::IsPrimaryFixturePatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.cpp, строка 306 · function

```
bool UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::IsPrimaryFixturePatch() const
```

AST · строки 306–315

```
308 Если (Entities.IsEmpty() || !Entities[0]->IsValid())
310   Возвращает false
313 Объявляет — const FRemoteControlDMXProtocolEntity* DMXEntity = Entities[0]->Cast<FRemoteControlDMXProtocolEntity>();
314 Возвращает DMXEntity ? DMXEntity->ExtraSetting.bIsPrimaryPatch : false
```

<a id="sym-899462"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::GetFixturePatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.cpp, строка 317 · function

```
UDMXEntityFixturePatch * UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::GetFixturePatch() const
```

AST · строки 317–326

```
319 Если (Entities.IsEmpty() || !Entities[0]->IsValid())
321   Возвращает nullptr
324 Объявляет — const FRemoteControlDMXProtocolEntity* DMXEntity = Entities[0]->Cast<FRemoteControlDMXProtocolEntity>();
325 Возвращает DMXEntity ? DMXEntity->ExtraSetting.FixturePatchReference.GetFixturePatch() : nullptr
```

<a id="sym-899463"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::GetDMXUserData

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.cpp, строка 328 · function

```
URemoteControlDMXUserData * UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::GetDMXUserData() const
```

AST · строки 328–341

```
330 Если (WeakPreset.IsValid())
332   Возвращает nullptr
335 Объявляет — const TObjectPtr<UObject>* DMXUserDataObjectPtr = Algo::FindByPredicate(WeakPreset.Get()->UserData, [](const TObjectPtr<UObject>& Object) { return Object && Object->GetClass() == URemoteControlDMXUserData::StaticClass(); });
340 Возвращает DMXUserDataObjectPtr ? CastChecked<URemoteControlDMXUserData>(*DMXUserDataObjectPtr) : nullptr
```

<a id="sym-899464"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::GetDMXUserData::__anon1fd84f130202

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.cpp, строка 336 · function

```
UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::GetDMXUserData::__anon1fd84f130202(const TObjectPtr<UObject>& Object)
```

Лямбда AST · строки 336–338

```
335 Захват лямбды — []
337 Возвращает Object && Object->GetClass() == URemoteControlDMXUserData::StaticClass()
```

<a id="sym-899465"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnFixturePatchChanged

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.cpp, строка 343 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnFixturePatchChanged(const UDMXEntityFixturePatch * FixturePatch)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 343–346

```
345 Вызывает RequestRefresh()
```

<a id="sym-899466"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnFixtureTypeChanged

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.cpp, строка 348 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnFixtureTypeChanged(const UDMXEntityFixtureType * FixtureType)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 348–351

```
350 Вызывает RequestRefresh()
```

<a id="sym-899467"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnPostLoadRemoteControlPreset

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.cpp, строка 353 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnPostLoadRemoteControlPreset(URemoteControlPreset * Preset)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 353–356

```
355 Вызывает RequestRefresh()
```

<a id="sym-899468"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnEntityExposedOrUnexposed

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.cpp, строка 358 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnEntityExposedOrUnexposed(URemoteControlPreset * Preset,const FGuid & EntityId)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 358–361

```
360 Вызывает RequestRefresh()
```

<a id="sym-899469"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnEntityRebind

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.cpp, строка 363 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnEntityRebind(const FGuid & EntityId)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 363–366

```
365 Вызывает RequestRefresh()
```

<a id="sym-899470"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnEntitiesUpdated

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.cpp, строка 368 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnEntitiesUpdated(URemoteControlPreset * Preset,const TSet<FGuid> & ModifiedEntities)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 368–371

```
370 Вызывает RequestRefresh()
```

<a id="sym-899471"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.h, строка 25 · function

```
UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::SLATE_BEGIN_ARGS(SRemoteControlDMXExposedEntitiesGroupPatch)
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-899472"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.h, строка 28 · prototype

```
UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-899473"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::Refresh

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.h, строка 35 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::Refresh()
```

[Разбор связанной реализации](symbols-0900.md#sym-899453)

Комментарий исходника

```
Refreshes the widget
```

<a id="sym-899474"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::RequestRefresh

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.h, строка 38 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::RequestRefresh()
```

[Разбор связанной реализации](symbols-0900.md#sym-899455)

Комментарий исходника

```
Refreshes the widget on the next tick
```

<a id="sym-899475"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::CreateMenu

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.h, строка 41 · prototype

```
TSharedRef<SWidget> UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::CreateMenu()
```

[Разбор связанной реализации](symbols-0900.md#sym-899456)

Комментарий исходника

```
Creates the menu
```

<a id="sym-899476"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::ClearPatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.h, строка 44 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::ClearPatch()
```

[Разбор связанной реализации](symbols-0900.md#sym-899457)

Комментарий исходника

```
Clears the patch for all entities
```

<a id="sym-899477"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::GeneratePatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.h, строка 47 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::GeneratePatch()
```

[Разбор связанной реализации](symbols-0900.md#sym-899458)

Комментарий исходника

```
Generates a patch for all entities
```

<a id="sym-899478"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::SetAutoPatchEnabled

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.h, строка 50 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::SetAutoPatchEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0900.md#sym-899459)

Комментарий исходника

```
Enables or disables auto patching for the entities in this group
```

<a id="sym-899479"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnFixturePatchSelected

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.h, строка 53 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnFixturePatchSelected(TWeakObjectPtr<UDMXEntityFixturePatch> WeakFixturePatch)
```

[Разбор связанной реализации](symbols-0900.md#sym-899460)

Комментарий исходника

```
Called when a fixture patch was selected
```

<a id="sym-899480"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::IsPrimaryFixturePatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.h, строка 56 · prototype

```
bool UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::IsPrimaryFixturePatch() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899461)

Комментарий исходника

```
Returns true if a primary fixture patch is selected
```

<a id="sym-899481"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::GetFixturePatch

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.h, строка 59 · prototype

```
UDMXEntityFixturePatch * UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::GetFixturePatch() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899462)

Комментарий исходника

```
Returns the selected fixture patch or nullptr if no patch is selected
```

<a id="sym-899482"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::GetDMXUserData

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.h, строка 62 · prototype

```
URemoteControlDMXUserData * UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::GetDMXUserData() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899463)

Комментарий исходника

```
Returns the remote control DMX user data
```

<a id="sym-899483"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnFixturePatchChanged

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.h, строка 65 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnFixturePatchChanged(const UDMXEntityFixturePatch * FixturePatch)
```

[Разбор связанной реализации](symbols-0900.md#sym-899465)

Комментарий исходника

```
Called when a fixture patch changed
```

<a id="sym-899484"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnFixtureTypeChanged

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.h, строка 68 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnFixtureTypeChanged(const UDMXEntityFixtureType * FixtureType)
```

[Разбор связанной реализации](symbols-0900.md#sym-899466)

Комментарий исходника

```
Called when a fixture type changed
```

<a id="sym-899485"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnPostLoadRemoteControlPreset

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.h, строка 71 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnPostLoadRemoteControlPreset(URemoteControlPreset * Preset)
```

[Разбор связанной реализации](symbols-0900.md#sym-899467)

Комментарий исходника

```
Called when the remote control preset was fully loaded
```

<a id="sym-899486"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnEntityExposedOrUnexposed

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.h, строка 74 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnEntityExposedOrUnexposed(URemoteControlPreset * Preset,const FGuid & EntityId)
```

[Разбор связанной реализации](symbols-0900.md#sym-899468)

Комментарий исходника

```
Called when an entity was exposed or unexposed
```

<a id="sym-899487"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnEntityRebind

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.h, строка 77 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnEntityRebind(const FGuid & EntityId)
```

[Разбор связанной реализации](symbols-0900.md#sym-899469)

Комментарий исходника

```
Called when an entity was rebound
```

<a id="sym-899488"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnEntitiesUpdated

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntitiesGroupPatch.h, строка 80 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntitiesGroupPatch::OnEntitiesUpdated(URemoteControlPreset * Preset,const TSet<FGuid> & ModifiedEntities)
```

[Разбор связанной реализации](symbols-0900.md#sym-899470)

Комментарий исходника

```
Called when entities changed
```

<a id="sym-899489"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::Construct

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.cpp, строка 19 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::Construct(const FArguments & InArgs,const TWeakObjectPtr<URemoteControlPreset> & InPreset,const TSharedRef<FRemoteControlProperty> & InProperty)
```

AST · строки 19–38

```
21 Записывает в WeakPreset значение InPreset
22 Если (!WeakPreset.IsValid())
24   Завершает вызов без значения
26 Объявляет — URemoteControlPreset* Preset = WeakPreset.Get();
27 Вызывает check(Preset)
29 Записывает в Property значение InProperty
31 Вызывает URemoteControlDMXLibraryProxy::GetOnPostPropertyPatchesChanged().AddSP(this, &SRemoteControlDMXExposedEntityPatch::RequestRefresh)
32 Вызывает Preset->OnEntityExposed().AddSP(this, &SRemoteControlDMXExposedEntityPatch::OnEntityExposedOrUnexposed)
33 Вызывает Preset->OnEntityUnexposed().AddSP(this, &SRemoteControlDMXExposedEntityPatch::OnEntityExposedOrUnexposed)
34 Вызывает Preset->OnEntityRebind().AddSP(this, &SRemoteControlDMXExposedEntityPatch::OnEntityRebind)
35 Вызывает Preset->OnEntitiesUpdated().AddSP(this, &SRemoteControlDMXExposedEntityPatch::OnEntitiesUpdated)
37 Вызывает RequestRefresh()
```

<a id="sym-899490"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::RequestRefresh

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.cpp, строка 40 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::RequestRefresh()
```

AST · строки 40–46

```
42 Если (!RefreshTimerHandle.IsValid())
44   Записывает в RefreshTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SRemoteControlDMXExposedEntityPatch::Refresh))
```

<a id="sym-899491"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::Refresh

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.cpp, строка 48 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::Refresh()
```

AST · строки 48–93

```
50 Вызывает RefreshTimerHandle.Invalidate()
52 Объявляет — TPair<TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>>, int64> MinEntityAbsoluteAddressPair = { nullptr, std::numeric_limits<int64>::max() };
53 Перебор — for (const FRemoteControlProtocolBinding& Binding : Property->ProtocolBindings)
55   Объявляет — const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> Entity = Binding.GetRemoteControlProtocolEntityPtr();
56   Объявляет — const FRemoteControlDMXProtocolEntity* DMXEntity = Entity.IsValid() && Entity->IsValid() ? Entity->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
57   Объявляет — const UDMXEntityFixturePatch* FixturePatch = DMXEntity ? DMXEntity->ExtraSetting.FixturePatchReference.GetFixturePatch() : nullptr;
58   Объявляет — const FDMXFixtureMode* ActiveModePtr = FixturePatch ? FixturePatch->GetActiveMode() : nullptr;
60   Если (FixturePatch && ActiveModePtr && ActiveModePtr->Functions.IsValidIndex(DMXEntity->ExtraSetting.FunctionIndex))
64     Объявляет — const FDMXFixtureFunction& Function = ActiveModePtr->Functions[DMXEntity->ExtraSetting.FunctionIndex];
66     Объявляет — const int32 FunctionStartingChannel = FixturePatch->GetStartingChannel() + Function.Channel - 1;
67     Объявляет — const int64 AbsoluteAddress = (int64)FixturePatch->GetUniverseID() * DMX_UNIVERSE_SIZE + FunctionStartingChannel;
68     Объявляет — const int64 PreviousMinAbsoluteAddress = MinEntityAbsoluteAddressPair.Value;
70     Если (PreviousMinAbsoluteAddress > AbsoluteAddress)
72       Записывает в MinEntityAbsoluteAddressPair значение TPair<TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>>, int64>(Entity, AbsoluteAddress)
77 Если (!MinEntityAbsoluteAddressPair.Key.IsValid())
79   Завершает вызов без значения
82 Записывает в MinEntity значение MinEntityAbsoluteAddressPair.Key
84 Операция — ChildSlot [ SNew(SEditableTextBox) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Text(this, &SRemoteControlDMXExposedEntityPatch::GetUniverseChannelText) .ToolTipText(LOCTEXT("UniverseChannelTooltip", "The universe and channel in the form of Universe.Channe. E.g. '1.1' is universe 1 channel 1.")) .IsReadOnly(this, &SRemoteControlDMXExposedEntityPatch::IsReadOnly) .OnTextCommitted(this, &SRemoteControlDMXExposedEntityPatch::OnUniverseChannelTextCommitted) ]
```

<a id="sym-899492"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::GetUniverseChannelText

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.cpp, строка 95 · function

```
FText UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::GetUniverseChannelText() const
```

AST · строки 95–113

```
97 Объявляет — const FRemoteControlDMXProtocolEntity* DMXEntity = MinEntity.IsValid() && MinEntity->IsValid() ? MinEntity->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
98 Объявляет — const UDMXEntityFixturePatch* FixturePatch = DMXEntity ? DMXEntity->ExtraSetting.FixturePatchReference.GetFixturePatch() : nullptr;
99 Объявляет — const FDMXFixtureMode* ModePtr = FixturePatch ? FixturePatch->GetActiveMode() : nullptr;
101 Если (ModePtr && ModePtr->Functions.IsValidIndex(DMXEntity->ExtraSetting.FunctionIndex))
103   Объявляет — const FDMXFixtureFunction& Function = ModePtr->Functions[DMXEntity->ExtraSetting.FunctionIndex];
105   Объявляет — const int32 FunctionStartingChannel = FixturePatch->GetStartingChannel() + Function.Channel - 1;
106   Объявляет — const FString UniverseChannelString = FString::Printf(TEXT("%i.%i"), FixturePatch->GetUniverseID(), FunctionStartingChannel);
107   Возвращает FText::FromString(UniverseChannelString)
109 Иначе
111   Возвращает LOCTEXT("InvalidEntity", "Invalid Patch")
```

<a id="sym-899493"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnUniverseChannelTextCommitted

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.cpp, строка 115 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnUniverseChannelTextCommitted(const FText & InUniverseChannelText,ETextCommit::Type InCommitType)
```

AST · строки 115–142

```
117 Объявляет — const FRemoteControlDMXProtocolEntity* DMXEntity = MinEntity.IsValid() && MinEntity->IsValid() ? MinEntity->Cast<FRemoteControlDMXProtocolEntity>() : nullptr;
118 Объявляет — UDMXEntityFixturePatch* FixturePatch = DMXEntity ? DMXEntity->ExtraSetting.FixturePatchReference.GetFixturePatch() : nullptr;
119 Если (!FixturePatch)
121   Завершает вызов без значения
124 Объявляет — TArray<FString> UniverseChannelStrings;
125 Вызывает InUniverseChannelText.ToString().ParseIntoArray(UniverseChannelStrings, TEXT("."))
127 Объявляет — int32 Universe;
128 Объявляет — int32 Channel;
129 Если (UniverseChannelStrings.Num() == 2 && LexTryParseString(Universe, *UniverseChannelStrings[0]) && LexTryParseString(Channel, *UniverseChannelStrings[1]))
133   Объявляет — const FScopedTransaction ReassignFixturePatchTransaction(LOCTEXT("ReassignFixturePatchTransaction", "Reassign Remote Control DMX Patch"));
135   Вызывает FixturePatch->PreEditChange(nullptr)
137   Вызывает FixturePatch->SetUniverseID(Universe)
138   Вызывает FixturePatch->SetStartingChannel(Channel)
140   Вызывает FixturePatch->PostEditChange()
```

<a id="sym-899494"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::IsReadOnly

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.cpp, строка 144 · function

```
bool UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::IsReadOnly() const
```

AST · строки 144–148

```
146 Объявляет — const URemoteControlDMXUserData* DMXUserData = URemoteControlDMXUserData::GetOrCreateDMXUserData(WeakPreset.Get());
147 Возвращает DMXUserData ? DMXUserData->IsAutoPatch() : true
```

<a id="sym-899495"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnFixturePatchChanged

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.cpp, строка 150 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnFixturePatchChanged(const UDMXEntityFixturePatch * FixturePatch)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает RequestRefresh()
```

<a id="sym-899496"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnFixtureTypeChanged

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.cpp, строка 155 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnFixtureTypeChanged(const UDMXEntityFixtureType * FixtureType)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает RequestRefresh()
```

<a id="sym-899497"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnPostLoadRemoteControlPreset

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.cpp, строка 160 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnPostLoadRemoteControlPreset(URemoteControlPreset * Preset)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает RequestRefresh()
```

<a id="sym-899498"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnEntityExposedOrUnexposed

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.cpp, строка 165 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnEntityExposedOrUnexposed(URemoteControlPreset * Preset,const FGuid & EntityId)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает RequestRefresh()
```

<a id="sym-899499"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnEntityRebind

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.cpp, строка 170 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnEntityRebind(const FGuid & EntityId)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает RequestRefresh()
```

<a id="sym-899500"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnEntitiesUpdated

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.cpp, строка 175 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnEntitiesUpdated(URemoteControlPreset * Preset,const TSet<FGuid> & ModifiedEntities)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает RequestRefresh()
```

<a id="sym-899501"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.h, строка 22 · function

```
UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::SLATE_BEGIN_ARGS(SRemoteControlDMXExposedEntityPatch)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-899502"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.h, строка 25 · prototype

```
UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-899503"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::RequestRefresh

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.h, строка 32 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::RequestRefresh()
```

[Разбор связанной реализации](symbols-0900.md#sym-899490)

Комментарий исходника

```
Refreshes the widget on the next tick
```

<a id="sym-899504"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::Refresh

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.h, строка 35 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::Refresh()
```

[Разбор связанной реализации](symbols-0900.md#sym-899491)

Комментарий исходника

```
Refreshes the widget
```

<a id="sym-899505"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::GetUniverseChannelText

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.h, строка 38 · prototype

```
FText UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::GetUniverseChannelText() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899492)

Комментарий исходника

```
Returns the current universe channel text
```

<a id="sym-899506"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnUniverseChannelTextCommitted

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.h, строка 41 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnUniverseChannelTextCommitted(const FText & InUniverseChannelText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0900.md#sym-899493)

Комментарий исходника

```
Called when universe channel text was committed
```

<a id="sym-899507"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::IsReadOnly

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.h, строка 44 · prototype

```
bool UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899494)

Комментарий исходника

```
Returns true if the text block of this widget is read only
```

<a id="sym-899508"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnFixturePatchChanged

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.h, строка 47 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnFixturePatchChanged(const UDMXEntityFixturePatch * FixturePatch)
```

[Разбор связанной реализации](symbols-0900.md#sym-899495)

Комментарий исходника

```
Called when a fixture patch changed
```

<a id="sym-899509"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnFixtureTypeChanged

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.h, строка 50 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnFixtureTypeChanged(const UDMXEntityFixtureType * FixtureType)
```

[Разбор связанной реализации](symbols-0900.md#sym-899496)

Комментарий исходника

```
Called when a fixture type changed
```

<a id="sym-899510"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnPostLoadRemoteControlPreset

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.h, строка 53 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnPostLoadRemoteControlPreset(URemoteControlPreset * Preset)
```

[Разбор связанной реализации](symbols-0900.md#sym-899497)

Комментарий исходника

```
Called when the remote control preset was fully loaded
```

<a id="sym-899511"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnEntityExposedOrUnexposed

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.h, строка 56 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnEntityExposedOrUnexposed(URemoteControlPreset * Preset,const FGuid & EntityId)
```

[Разбор связанной реализации](symbols-0900.md#sym-899498)

Комментарий исходника

```
Called when an entity was exposed or unexposed
```

<a id="sym-899512"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnEntityRebind

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.h, строка 59 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnEntityRebind(const FGuid & EntityId)
```

[Разбор связанной реализации](symbols-0900.md#sym-899499)

Комментарий исходника

```
Called when an entity was rebound
```

<a id="sym-899513"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnEntitiesUpdated

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXExposedEntityPatch.h, строка 62 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXExposedEntityPatch::OnEntitiesUpdated(URemoteControlPreset * Preset,const TSet<FGuid> & ModifiedEntities)
```

[Разбор связанной реализации](symbols-0900.md#sym-899500)

Комментарий исходника

```
Called when entities changed
```

<a id="sym-899514"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::Construct

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXPresetUserData.cpp, строка 32 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::Construct(const FArguments & InArgs,URemoteControlDMXUserData * InDMXUserData)
```

AST · строки 32–149

```
34 Если (!ensureMsgf(InDMXUserData, TEXT("%hs: Invalid Remote Control DMX User Data provided, cannot draw widget."), __FUNCTION__))
36   Завершает вызов без значения
38 Записывает в DMXUserData значение InDMXUserData
41 Объявляет — FDetailsViewArgs DetailsViewArgs;
42 Записывает в DetailsViewArgs.bAllowSearch значение false
43 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
44 Записывает в DetailsViewArgs.bShowOptions значение false
46 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
47 Объявляет — const TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
49 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(URemoteControlDMXUserData::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FRemoteControlProtocolDMXPresetUserDataDetails::MakeInstance))
52 Вызывает DetailsView->SetObject(InDMXUserData)
54 Операция — ChildSlot [ SNew(SHorizontalBox) // Auto Patch option + SHorizontalBox::Slot() .Padding(FMargin(8.f, 0.f)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &SRemoteControlDMXPresetUserData::GetAutoPatchCheckState) .OnCheckStateChanged(this, &SRemoteControlDMXPresetUserData::OnAutoPatchCheckStateChanged) .ToolTipText(LOCTEXT("AutoPatchCheckBoxTooltip", "Enables auto assign patches. Note, in auto assign mode patches are created depening on the sort order..")) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(FMargin(8.f, 0.f)) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(LOCTEXT("AutoPatchCheckBoxLabel", "Auto Patch in List Order")) ] ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSeparator) .Orientation(Orient_Vertical) ] // Auto assign from universe + SHorizontalBox::Slot() .Padding(FMargin(8.f, 0.f)) .AutoWidth() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(FMargin(4.f, 0.f)) .Visibility(this, &SRemoteControlDMXPresetUserData::GetAutoAssignFromUniverseVisibility) [ SNew(SHorizontalBox) // Label + SHorizontalBox::Slot() .Padding(FMargin(4.f, 0.f)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("AutoAssignFromUniverseLabel", "Patch from Universe")) ] // Editable text block + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(4.f, 0.f)) .AutoWidth() [ SAssignNew(AutoAssignFromUniverseEditableTextBox, SEditableTextBox) .MinDesiredWidth(40.f) .TextFlowDirection(ETextFlowDirection::RightToLeft) .Text(this, &SRemoteControlDMXPresetUserData::GetAutoAssignFromUniverseText) .OnTextCommitted(this, &SRemoteControlDMXPresetUserData::OnAutoAssignFromUniverseTextCommitted) ] ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSeparator) .Orientation(Orient_Vertical) ] // Actions menu +SHorizontalBox::Slot() .Padding(FMargin(8.f, 0.f)) .VAlign(VAlign_Center) .FillWidth(1.f) [ GenerateActionsMenu() ] // DMXLibrary + SHorizontalBox::Slot() .Padding(FMargin(8.f, 0.f)) .VAlign(VAlign_Center) .AutoWidth() [ DetailsView ] ]
```

<a id="sym-899515"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::AddReferencedObjects

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXPresetUserData.cpp, строка 151 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами DMXUserData. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает Collector.AddReferencedObject(DMXUserData)
```

<a id="sym-899516"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::GetReferencerName

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXPresetUserData.cpp, строка 156 · function

```
FString UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SRemoteControlDMXPresetUserData". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает TEXT("SRemoteControlDMXPresetUserData")
```

<a id="sym-899517"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::GenerateActionsMenu

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXPresetUserData.cpp, строка 161 · function

```
TSharedRef<SWidget> UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::GenerateActionsMenu()
```

AST · строки 161–199

```
163 Объявляет — constexpr const TCHAR* MenuName = TEXT("RemoteControlProtocolDMXMenu");
165 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
166 Вызывает check(ToolMenus)
168 Если (!ToolMenus->IsMenuRegistered(MenuName))
170   Объявляет — const FName NoParentToolbar = NAME_None;
171   Вызывает ToolMenus->RegisterMenu(MenuName, NoParentToolbar, EMultiBoxType::SlimHorizontalToolBar)
174 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu(MenuName);
175 Вызывает check(Menu)
177 Объявляет — const FText NoLabel;
178 Объявляет — FToolMenuSection& ActionsSection = Menu->AddSection("Actions", NoLabel);
180 Объявляет — FToolMenuEntry ExportMVREntry = FToolMenuEntry::InitToolBarButton( "ExportMVR", FUIAction(FExecuteAction::CreateSP(this, &SRemoteControlDMXPresetUserData::OnExportAsMVRClicked)), LOCTEXT("ExportAsMVRLabel", "Export as MVR"), LOCTEXT("ExportAsMVRTooltip", "Exports the Remote Control DMX Library as MVR file"), FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.DMXLibraryToolbar.Export"));
187 Вызывает ActionsSection.AddEntry(ExportMVREntry)
189 Объявляет — FToolMenuEntry GenerateDMXLibraryEntry = FToolMenuEntry::InitToolBarButton( "GenerateDMXLibrary", FUIAction(FExecuteAction::CreateSP(this, &SRemoteControlDMXPresetUserData::OnCreateDMXLibraryClicked)), LOCTEXT("GenerateDMXLibraryLabel", "Create DMX Library"), LOCTEXT("GenerateDMXLibraryTooltip", "Creates a new DMX Library asset from this Remote Control Preset"), FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "ClassIcon.DMXLibrary"));
196 Вызывает ActionsSection.AddEntry(GenerateDMXLibraryEntry)
198 Возвращает ToolMenus->GenerateWidget(Menu)
```

<a id="sym-899518"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::OnExportAsMVRClicked

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXPresetUserData.cpp, строка 201 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::OnExportAsMVRClicked()
```

AST · строки 201–212

```
203 Объявляет — UDMXLibrary* DMXLibrary = DMXUserData ? DMXUserData->GetDMXLibrary() : nullptr;
204 Если (DMXLibrary)
206   Объявляет — URemoteControlPreset* RemoteControlPreset = Cast<URemoteControlPreset>(DMXUserData->GetOuter());
207   Объявляет — const FString DesiredFileName = RemoteControlPreset ? RemoteControlPreset->GetName() : FString();
209   Объявляет — const FDMXEditorModule& DMXEditorModule = FModuleManager::GetModuleChecked<FDMXEditorModule>("DMXEditor");
210   Вызывает DMXEditorModule.ExportDMXLibraryAsMVRFile(DMXLibrary, DesiredFileName)
```

<a id="sym-899519"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::OnCreateDMXLibraryClicked

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXPresetUserData.cpp, строка 214 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::OnCreateDMXLibraryClicked()
```

AST · строки 214–232

```
216 Если (DMXUserData)
218   Объявляет — UDMXLibraryFactory* DMXLibraryFactory = NewObject<UDMXLibraryFactory>();
221   Объявляет — FGCScopeGuard GCGuard;
223   Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
224   Объявляет — UObject* NewDMXLibraryObject = AssetToolsModule.Get().CreateAssetWithDialog(DMXLibraryFactory->GetSupportedClass(), DMXLibraryFactory);
227   Если (UDMXLibrary* NewDMXLibrary = Cast<UDMXLibrary>(NewDMXLibraryObject))
229     Вызывает DMXUserData->SetDMXLibrary(NewDMXLibrary)
```

<a id="sym-899520"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::GetAutoPatchCheckState

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXPresetUserData.cpp, строка 234 · function

```
ECheckBoxState UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::GetAutoPatchCheckState() const
```

AST · строки 234–237

```
236 Возвращает DMXUserData && DMXUserData->IsAutoPatch() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-899521"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::OnAutoPatchCheckStateChanged

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXPresetUserData.cpp, строка 239 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::OnAutoPatchCheckStateChanged(ECheckBoxState NewCheckState)
```

AST · строки 239–250

```
241 Объявляет — const bool bAutoPatch = NewCheckState == ECheckBoxState::Checked;
242 Вызывает DMXUserData->SetAutoPatchEnabled(bAutoPatch)
244 Объявляет — const IRemoteControlProtocolWidgetsModule& RCWidgetsModule = IRemoteControlProtocolWidgetsModule::Get();
245 Объявляет — const TSharedPtr<IRCProtocolBindingList> BindingList = RCWidgetsModule.GetProtocolBindingList();
246 Если (BindingList.IsValid())
248   Вызывает BindingList->Refresh()
```

<a id="sym-899522"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::GetAutoAssignFromUniverseVisibility

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXPresetUserData.cpp, строка 252 · function

```
EVisibility UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::GetAutoAssignFromUniverseVisibility() const
```

AST · строки 252–255

```
254 Возвращает DMXUserData && DMXUserData->IsAutoPatch() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-899523"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::GetAutoAssignFromUniverseText

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXPresetUserData.cpp, строка 257 · function

```
FText UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::GetAutoAssignFromUniverseText() const
```

AST · строки 257–267

```
259 Если (DMXUserData)
261   Объявляет — const int32 AutoAssignFromUniverse = DMXUserData->GetAutoAssignFromUniverse();
262   Объявляет — const FString AutoAssignFromUniverseString = FString::FromInt(AutoAssignFromUniverse);
263   Возвращает FText::FromString(AutoAssignFromUniverseString)
266 Возвращает FText::GetEmpty()
```

<a id="sym-899524"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::OnAutoAssignFromUniverseTextCommitted

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXPresetUserData.cpp, строка 269 · function

```
void UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::OnAutoAssignFromUniverseTextCommitted(const FText & InAutoAssignFromUniverseText,ETextCommit::Type InCommitType)
```

AST · строки 269–287

```
271 Объявляет — const FScopedTransaction ReassignFixturePatchTransaction(LOCTEXT("ReassignFixturePatchesTransaction", "Set Patch To DMX Universe"));
273 Объявляет — int32 AutoAssignFromUniverse = 0;
274 Если (DMXUserData && LexTryParseString(AutoAssignFromUniverse, *InAutoAssignFromUniverseText.ToString()) && AutoAssignFromUniverse > 0)
278   Вызывает DMXUserData->PreEditChange(nullptr)
279   Вызывает DMXUserData->SetAutoAssignFromUniverse(AutoAssignFromUniverse)
280   Вызывает DMXUserData->PostEditChange()
282 Иначе
282   Если (DMXUserData)
284     Объявляет — const FText AutoAssignFromUniverseText = FText::FromString(FString::FromInt(DMXUserData->GetAutoAssignFromUniverse()));
285     Вызывает AutoAssignFromUniverseEditableTextBox->SetText(AutoAssignFromUniverseText)
```

<a id="sym-899525"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXPresetUserData.h, строка 17 · function

```
UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::SLATE_BEGIN_ARGS(SRemoteControlDMXPresetUserData)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-899526"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXPresetUserData.h, строка 20 · prototype

```
UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-899527"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::AddReferencedObjects

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXPresetUserData.h, строка 27 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0900.md#sym-899515)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-899528"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::GetReferencerName

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXPresetUserData.h, строка 28 · prototype

```
FString UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899516)

<a id="sym-899529"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::GenerateActionsMenu

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXPresetUserData.h, строка 33 · prototype

```
TSharedRef<SWidget> UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::GenerateActionsMenu()
```

[Разбор связанной реализации](symbols-0900.md#sym-899517)

Комментарий исходника

```
Generates an Actions menu (e.g Export as MVR)
```

<a id="sym-899530"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::OnExportAsMVRClicked

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXPresetUserData.h, строка 36 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::OnExportAsMVRClicked()
```

[Разбор связанной реализации](symbols-0900.md#sym-899518)

Комментарий исходника

```
Called when the export as MVR button was clicked
```

<a id="sym-899531"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::OnCreateDMXLibraryClicked

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXPresetUserData.h, строка 39 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::OnCreateDMXLibraryClicked()
```

[Разбор связанной реализации](symbols-0900.md#sym-899519)

Комментарий исходника

```
Called when the Create DMX Library button was clicked
```

<a id="sym-899532"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::GetAutoPatchCheckState

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXPresetUserData.h, строка 42 · prototype

```
ECheckBoxState UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::GetAutoPatchCheckState() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899520)

Комментарий исходника

```
Returns true if the auto patch option is checked
```

<a id="sym-899533"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::OnAutoPatchCheckStateChanged

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXPresetUserData.h, строка 45 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::OnAutoPatchCheckStateChanged(ECheckBoxState NewCheckState)
```

[Разбор связанной реализации](symbols-0900.md#sym-899521)

Комментарий исходника

```
Called when the auto patch check state changed
```

<a id="sym-899534"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::GetAutoAssignFromUniverseVisibility

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXPresetUserData.h, строка 48 · prototype

```
EVisibility UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::GetAutoAssignFromUniverseVisibility() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899522)

Комментарий исходника

```
Returns the visibility of the auto assign from universe option
```

<a id="sym-899535"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::GetAutoAssignFromUniverseText

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXPresetUserData.h, строка 51 · prototype

```
FText UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::GetAutoAssignFromUniverseText() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899523)

Комментарий исходника

```
Returns the auto assign from universe as text
```

<a id="sym-899536"></a>

## UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::OnAutoAssignFromUniverseTextCommitted

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/Private/UI/SRemoteControlDMXPresetUserData.h, строка 54 · prototype

```
void UE::RemoteControl::DMX::SRemoteControlDMXPresetUserData::OnAutoAssignFromUniverseTextCommitted(const FText & InAutoAssignFromUniverseText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0900.md#sym-899524)

Комментарий исходника

```
Called when the auto assign from universe text was committed
```

<a id="sym-899537"></a>

## FRemoteControlMIDIDevice::ResolveDeviceId

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDI.cpp, строка 30 · function

```
int32 FRemoteControlMIDIDevice::ResolveDeviceId(const TArray<FFoundMIDIDevice> & InFoundDevices)
```

AST с фрагментами · строки 30–107

```
32 Если (InFoundDevices.Num() == 0)
35   Вызывает UE_LOGF(LogRemoteControlProtocolMIDI, Display, "RemoteControlProtocolMIDI bindings specified, but no devices are available.")
36   Возвращает ResolvedDeviceId = INDEX_NONE
40 Если (DeviceSelector == ERemoteControlMIDIDeviceSelector::ProjectSettings)
42   Объявляет — URemoteControlProtocolMIDISettings* MIDISettings = GetMutableDefault<URemoteControlProtocolMIDISettings>();
44   Если (!ensureMsgf(MIDISettings->DefaultDevice != *this, TEXT("DeviceSelector == ERemoteControlMIDIDeviceSelector::ProjectSettings on RemoteControlProtocolMIDISettings.DefaultDevice! This is not valid.")))
46     Возвращает ResolvedDeviceId = INDEX_NONE
50   Возвращает ResolvedDeviceId = MIDISettings->DefaultDevice.ResolveDeviceId(InFoundDevices)
54 Записывает в bDeviceIsAvailable значение true
55 Объявляет — int32 FoundDeviceId = INDEX_NONE;
57 Объявляет — const FString DeviceNameStr = DeviceName.ToString();
58 Перебор — for(const FFoundMIDIDevice& FoundDevice : InFoundDevices)
60   Если (DeviceSelector == ERemoteControlMIDIDeviceSelector::DeviceId && DeviceId >= 0)
63     Если (FoundDevice.DeviceID == DeviceId)
65       Если (FoundDevice.bIsAlreadyInUse)
67         Записывает в bDeviceIsAvailable значение false
68         Записывает в FoundDeviceId значение FoundDevice.DeviceID
69         Выходит из ближайшего цикла или switch — break;
72       Возвращает ResolvedDeviceId = FoundDevice.DeviceID
76   Если (DeviceSelector == ERemoteControlMIDIDeviceSelector::DeviceName && DeviceName != NAME_None)
78     Если (FoundDevice.DeviceName.Equals(DeviceNameStr, ESearchCase::IgnoreCase))
81       Возвращает ResolvedDeviceId = FoundDevice.DeviceID
86 Если (!bDeviceIsAvailable)
88   Вызывает UE_LOGF(LogRemoteControlProtocolMIDI, Warning, "MIDI Device with Id %i was found, but already in use and unavailable.", FoundDeviceId)
89   Записывает в bDeviceIsAvailable значение false
91   Возвращает ResolvedDeviceId = FoundDeviceId
95 Если (DeviceSelector == ERemoteControlMIDIDeviceSelector::DeviceId)
97   Вызывает UE_LOGF(LogRemoteControlProtocolMIDI, Warning, "MIDI Device with user specified Id %i was not found, using Device 1.", DeviceId)
99   Возвращает ResolvedDeviceId = InFoundDevices[0].DeviceID
101 Иначе
103   Вызывает UE_LOGF(LogRemoteControlProtocolMIDI, Warning, "MIDI Device with specified name %ls was not found, using Device 1.", *DeviceName.ToString())
105   Возвращает ResolvedDeviceId = InFoundDevices[0].DeviceID
```

<a id="sym-899538"></a>

## FRemoteControlMIDIDevice::SetDevice

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDI.cpp, строка 109 · function

```
void FRemoteControlMIDIDevice::SetDevice(const int32 InDeviceId,const FName & InDeviceName)
```

AST · строки 109–116

```
111 Записывает в DeviceSelector значение ERemoteControlMIDIDeviceSelector::DeviceName
114 Записывает в ResolvedDeviceId значение InDeviceId
115 Записывает в DeviceName значение InDeviceName
```

<a id="sym-899539"></a>

## FRemoteControlMIDIDevice::SetUseProjectSettings

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDI.cpp, строка 118 · function

```
void FRemoteControlMIDIDevice::SetUseProjectSettings()
```

Выполняет присваивание DeviceSelector из ERemoteControlMIDIDeviceSelector::ProjectSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–121

```
120 Записывает в DeviceSelector значение ERemoteControlMIDIDeviceSelector::ProjectSettings
```

<a id="sym-899540"></a>

## FRemoteControlMIDIDevice::SetUserDeviceId

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDI.cpp, строка 123 · function

```
void FRemoteControlMIDIDevice::SetUserDeviceId()
```

Выполняет присваивание DeviceSelector из ERemoteControlMIDIDeviceSelector::DeviceId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–126

```
125 Записывает в DeviceSelector значение ERemoteControlMIDIDeviceSelector::DeviceId
```

<a id="sym-899541"></a>

## FRemoteControlMIDIDevice::ToDisplayName

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDI.cpp, строка 128 · function

```
FText FRemoteControlMIDIDevice::ToDisplayName() const
```

AST · строки 128–131

```
130 Возвращает FText::Format(LOCTEXT("DeviceMenuItem", "[{0}]: {1}"), FText::AsNumber(ResolvedDeviceId), FText::FromName(DeviceName))
```

<a id="sym-899542"></a>

## FRemoteControlMIDIProtocolEntity::IsSame

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDI.cpp, строка 133 · function

```
bool FRemoteControlMIDIProtocolEntity::IsSame(const FRemoteControlProtocolEntity * InOther)
```

AST · строки 133–144

```
135 Если (const FRemoteControlMIDIProtocolEntity* Other = static_cast<const FRemoteControlMIDIProtocolEntity*>(InOther))
137   Возвращает Device.ResolvedDeviceId == Other->Device.ResolvedDeviceId && EventType == Other->EventType && Channel == Other->Channel && MessageData1 == Other->MessageData1
143 Возвращает false
```

<a id="sym-899543"></a>

## FRemoteControlMIDIProtocolEntity::RegisterProperties

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDI.cpp, строка 148 · function

```
void FRemoteControlMIDIProtocolEntity::RegisterProperties()
```

AST · строки 148–155

```
150 Вызывает EXPOSE_PROTOCOL_PROPERTY(RemoteControlMIDIProtocolColumns::Channel, FRemoteControlMIDIProtocolEntity, Channel)
152 Вызывает EXPOSE_PROTOCOL_PROPERTY(RemoteControlMIDIProtocolColumns::Identifier, FRemoteControlMIDIProtocolEntity, MessageData1)
154 Вызывает EXPOSE_PROTOCOL_PROPERTY(RemoteControlMIDIProtocolColumns::Type, FRemoteControlMIDIProtocolEntity, EventType)
```

<a id="sym-899544"></a>

## FRemoteControlProtocolMIDI::Bind

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDI.cpp, строка 159 · function

```
void FRemoteControlProtocolMIDI::Bind(FRemoteControlProtocolEntityPtr InRemoteControlProtocolEntityPtr)
```

AST · строки 159–217

```
161 Если (!ensure(InRemoteControlProtocolEntityPtr.IsValid()))
163   Завершает вызов без значения
166 Объявляет — FRemoteControlMIDIProtocolEntity* MIDIProtocolEntity = InRemoteControlProtocolEntityPtr->CastChecked<FRemoteControlMIDIProtocolEntity>();
168 Объявляет — TArray<FFoundMIDIDevice> Devices;
169 Вызывает UMIDIDeviceManager::FindMIDIDevices(Devices)
170 Вызывает MIDIProtocolEntity->Device.ResolveDeviceId(Devices)
172 Объявляет — const int32 MIDIDeviceId = MIDIProtocolEntity->Device.ResolvedDeviceId;
173 Вызывает ensureMsgf(MIDIDeviceId >= 0, TEXT("MIDI Resolved Device Id was -1, ensure ResolveDeviceId is called first!"))
175 Объявляет — TStrongObjectPtr<UMIDIDeviceInputController>* MIDIDeviceInputControllerPtr = MIDIDevices.Find(MIDIDeviceId);
176 Если (MIDIDeviceInputControllerPtr == nullptr)
178   Объявляет — TStrongObjectPtr<UMIDIDeviceInputController> MIDIDeviceInputController = TStrongObjectPtr<UMIDIDeviceInputController>(UMIDIDeviceManager::CreateMIDIDeviceInputController(MIDIDeviceId));
179   Если (!MIDIDeviceInputController.IsValid())
182     Завершает вызов без значения
184   Записывает в MIDIDeviceInputControllerPtr значение &MIDIDeviceInputController
186   Вызывает MIDIDeviceInputController->OnMIDIRawEvent.AddSP(this, &FRemoteControlProtocolMIDI::OnReceiveEvent)
187   Вызывает MIDIDevices.Add(MIDIDeviceId, MIDIDeviceInputController)
190 Если (MIDIProtocolEntity->EventType == EMIDIEventType::NoteOn)
192   Вызывает MIDIDeviceBindings_NoteOn.Add(MIDIProtocolEntity->GetPropertyId(), InRemoteControlProtocolEntityPtr)
194 Иначе
194   Если (MIDIProtocolEntity->EventType == EMIDIEventType::ChannelAfterTouch)
196     Вызывает MIDIDeviceBindings_ChannelAfterTouch.Add(MIDIProtocolEntity->GetPropertyId(), InRemoteControlProtocolEntityPtr)
198   Иначе
198     Если (MIDIProtocolEntity->EventType == EMIDIEventType::ControlChange)
200       Объявляет — TMap<int32, TArray<FRemoteControlProtocolEntityWeakPtr>>* EntityBindingsMapPtr = MIDIDeviceBindings_ControlChange.Find(MIDIDeviceInputControllerPtr->Get());
201       Если (EntityBindingsMapPtr == nullptr)
203         Записывает в EntityBindingsMapPtr значение &MIDIDeviceBindings_ControlChange.Add(MIDIDeviceInputControllerPtr->Get())
206       Если (TArray<FRemoteControlProtocolEntityWeakPtr>* ProtocolEntityBindingsArrayPtr = EntityBindingsMapPtr->Find(MIDIProtocolEntity->MessageData1))
208         Вызывает ProtocolEntityBindingsArrayPtr->Emplace(MoveTemp(InRemoteControlProtocolEntityPtr))
210       Иначе
212         Объявляет — TArray<FRemoteControlProtocolEntityWeakPtr> NewEntityBindingsArrayPtr { MoveTemp(InRemoteControlProtocolEntityPtr) };
214         Вызывает EntityBindingsMapPtr->Add(MIDIProtocolEntity->MessageData1, MoveTemp(NewEntityBindingsArrayPtr))
```

<a id="sym-899545"></a>

## FRemoteControlProtocolMIDI::Unbind

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDI.cpp, строка 219 · function

```
void FRemoteControlProtocolMIDI::Unbind(FRemoteControlProtocolEntityPtr InRemoteControlProtocolEntityPtr)
```

AST · строки 219–248

```
221 Если (!ensure(InRemoteControlProtocolEntityPtr.IsValid()))
223   Завершает вызов без значения
226 Объявляет — FRemoteControlMIDIProtocolEntity* MIDIProtocolEntity = InRemoteControlProtocolEntityPtr->CastChecked<FRemoteControlMIDIProtocolEntity>();
228 Если (MIDIProtocolEntity->EventType == EMIDIEventType::NoteOn)
230   Вызывает MIDIDeviceBindings_NoteOn.Remove(MIDIProtocolEntity->GetPropertyId())
232 Иначе
232   Если (MIDIProtocolEntity->EventType == EMIDIEventType::ChannelAfterTouch)
234     Вызывает MIDIDeviceBindings_ChannelAfterTouch.Remove(MIDIProtocolEntity->GetPropertyId())
236   Иначе
236     Если (MIDIProtocolEntity->EventType == EMIDIEventType::ControlChange)
238       Перебор — for (TPair<UMIDIDeviceInputController*, TMap<int32, TArray<FRemoteControlProtocolEntityWeakPtr>>>& BindingsPair : MIDIDeviceBindings_ControlChange)
240         Объявляет — TMap<int32, TArray<FRemoteControlProtocolEntityWeakPtr>>& BindingMap = BindingsPair.Value;
242         Перебор — for (TPair<int32, TArray<FRemoteControlProtocolEntityWeakPtr>>& BindingMapPair : BindingMap)
244           Вызывает BindingMapPair.Value.RemoveAllSwap(CreateProtocolComparator(MIDIProtocolEntity->GetPropertyId()))
```

<a id="sym-899546"></a>

## FRemoteControlProtocolMIDI::OnReceiveEvent

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDI.cpp, строка 250 · function

```
void FRemoteControlProtocolMIDI::OnReceiveEvent(UMIDIDeviceInputController * MIDIDeviceController,int32 Timestamp,int32 Type,int32 Channel,int32 MessageData1,int32 MessageData2)
```

AST · строки 250–352

```
252 Объявляет — const EMIDIEventType MIDIEventType = static_cast<EMIDIEventType>(Type);
254 Ветка препроцессора — #if WITH_EDITOR
255   Вызывает ProcessAutoBinding(MIDIEventType, Channel, MessageData1)
258 Ветка препроцессора — #if WITH_EDITOR
260   Вызывает FRemoteControlLogger::Get().Log(ProtocolName, [DeviceName = MIDIDeviceController->GetDeviceName(), Type, Channel, MessageData1, MessageData2] { const FString TypeName = StaticEnum<EMIDIEventType>()->GetNameStringByValue(Type); return FText::Format(LOCTEXT("MIDIEventLog","Device {0} Type {1} TypeName {2}, Channel {3}, MessageData1 {4}, MessageData2 {5}"), FText::FromString(DeviceName), Type, FText::FromString(TypeName), Channel, MessageData1, MessageData2); })
268 Если (MIDIEventType == EMIDIEventType::NoteOn || MIDIEventType == EMIDIEventType::NoteOff)
270   Перебор — for (const TPair<FGuid, FRemoteControlProtocolEntityWeakPtr>& MIDIDeviceBindingPair : MIDIDeviceBindings_NoteOn)
272     Если (const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> ProtocolEntityPtr = MIDIDeviceBindingPair.Value.Pin())
274       Объявляет — const FRemoteControlMIDIProtocolEntity* MIDIProtocolEntity = ProtocolEntityPtr->CastChecked<FRemoteControlMIDIProtocolEntity>();
277       Если (!MIDIProtocolEntity->IsEnabled())
279         Переходит к следующей итерации — continue;
283       Если (MessageData1 != MIDIProtocolEntity->MessageData1)
285         Переходит к следующей итерации — continue;
289       Объявляет — const bool bIsNoteToggle = MIDIProtocolEntity->EventType == EMIDIEventType::NoteOn && (MIDIEventType == EMIDIEventType::NoteOn || MIDIEventType == EMIDIEventType::NoteOff);
290       Если (!bIsNoteToggle && (MIDIEventType != MIDIProtocolEntity->EventType || Channel != MIDIProtocolEntity->Channel))
292         Переходит к следующей итерации — continue;
295       Записывает в MessageData2 значение MIDIEventType == EMIDIEventType::NoteOn ? 127 : 0
296       Вызывает QueueValue(ProtocolEntityPtr, MessageData2)
300 Иначе
300   Если (MIDIEventType == EMIDIEventType::ChannelAfterTouch)
302     Перебор — for (const TPair<FGuid, FRemoteControlProtocolEntityWeakPtr>& MIDIDeviceBindingPair : MIDIDeviceBindings_ChannelAfterTouch)
304       Если (const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> ProtocolEntityPtr = MIDIDeviceBindingPair.Value.Pin())
306         Объявляет — const FRemoteControlMIDIProtocolEntity* MIDIProtocolEntity = ProtocolEntityPtr->CastChecked<FRemoteControlMIDIProtocolEntity>();
309         Если (!MIDIProtocolEntity->IsEnabled())
311           Переходит к следующей итерации — continue;
314         Если (MIDIEventType != MIDIProtocolEntity->EventType || Channel != MIDIProtocolEntity->Channel)
316           Переходит к следующей итерации — continue;
319         Вызывает QueueValue(ProtocolEntityPtr, MessageData1)
323   Иначе
323     Если (MIDIEventType == EMIDIEventType::ControlChange)
325       Если (const TMap<int32, TArray<FRemoteControlProtocolEntityWeakPtr>>* MIDIMapBindingsPtr = MIDIDeviceBindings_ControlChange.Find(MIDIDeviceController))
327         Если (const TArray<FRemoteControlProtocolEntityWeakPtr>* ProtocolEntityArrayPtr = MIDIMapBindingsPtr->Find(MessageData1))
329           Перебор — for (const FRemoteControlProtocolEntityWeakPtr& ProtocolEntityWeakPtr : *ProtocolEntityArrayPtr)
331             Если (const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> ProtocolEntityPtr = ProtocolEntityWeakPtr.Pin())
333               Объявляет — const FRemoteControlMIDIProtocolEntity* MIDIProtocolEntity = ProtocolEntityPtr->CastChecked<FRemoteControlMIDIProtocolEntity>();
336               Если (!MIDIProtocolEntity->IsEnabled())
338                 Переходит к следующей итерации — continue;
341               Если (MIDIEventType != MIDIProtocolEntity->EventType || Channel != MIDIProtocolEntity->Channel)
343                 Переходит к следующей итерации — continue;
346               Вызывает QueueValue(ProtocolEntityPtr, MessageData2)
```

<a id="sym-899547"></a>

## FRemoteControlProtocolMIDI::OnReceiveEvent::__anon34166f320102

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDI.cpp, строка 261 · function

```
FRemoteControlProtocolMIDI::OnReceiveEvent::__anon34166f320102
```

Лямбда AST · строки 261–264

```
260 Захват лямбды — [DeviceName = MIDIDeviceController->GetDeviceName(), Type, Channel, MessageData1, MessageData2]
262 Объявляет — const FString TypeName = StaticEnum<EMIDIEventType>()->GetNameStringByValue(Type);
263 Возвращает FText::Format(LOCTEXT("MIDIEventLog","Device {0} Type {1} TypeName {2}, Channel {3}, MessageData1 {4}, MessageData2 {5}"), FText::FromString(DeviceName), Type, FText::FromString(TypeName), Channel, MessageData1, MessageData2)
```

<a id="sym-899548"></a>

## FRemoteControlProtocolMIDI::ProcessAutoBinding

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDI.cpp, строка 355 · function

```
void FRemoteControlProtocolMIDI::ProcessAutoBinding(EMIDIEventType MIDIEventType,int32 Channel,int32 MessageData1)
```

AST · строки 355–385

```
358 Если (!GIsEditor)
360   Завершает вызов без значения
363 Объявляет — IRemoteControlProtocolWidgetsModule& RCWidgetsModule = IRemoteControlProtocolWidgetsModule::Get();
364 Объявляет — const TSharedPtr<IRCProtocolBindingList> RCProtocolBindingList = RCWidgetsModule.GetProtocolBindingList();
365 Если (RCProtocolBindingList.IsValid())
367   Перебор — for (const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>>& ProtocolEntityPtr : RCProtocolBindingList->GetAwaitingProtocolEntities())
369     Если (ProtocolEntityPtr.IsValid())
371       Если ((*ProtocolEntityPtr)->GetBindingStatus() == ERCBindingStatus::Awaiting)
373         Вызывает Unbind(ProtocolEntityPtr)
375         Объявляет — FRemoteControlMIDIProtocolEntity* MIDIProtocolEntity = ProtocolEntityPtr->CastChecked<FRemoteControlMIDIProtocolEntity>();
376         Записывает в MIDIProtocolEntity->EventType значение MIDIEventType
377         Записывает в MIDIProtocolEntity->Channel значение Channel
378         Записывает в MIDIProtocolEntity->MessageData1 значение MessageData1
380         Вызывает Bind(ProtocolEntityPtr)
```

<a id="sym-899549"></a>

## FRemoteControlProtocolMIDI::RegisterColumns

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDI.cpp, строка 387 · function

```
void FRemoteControlProtocolMIDI::RegisterColumns()
```

AST · строки 387–402

```
389 Вызывает FRemoteControlProtocol::RegisterColumns()
391 Вызывает REGISTER_COLUMN(RemoteControlMIDIProtocolColumns::Channel , LOCTEXT("RCPresetChannelColumnHeader", "Channel") , ProtocolColumnConstants::ColumnSizeMicro)
395 Вызывает REGISTER_COLUMN(RemoteControlMIDIProtocolColumns::Identifier , LOCTEXT("RCPresetIdentifierColumnHeader", "ID") , ProtocolColumnConstants::ColumnSizeMicro)
399 Вызывает REGISTER_COLUMN(RemoteControlMIDIProtocolColumns::Type , LOCTEXT("RCPresetTypeColumnHeader", "Type") , ProtocolColumnConstants::ColumnSizeSmall)
```

<a id="sym-899550"></a>

## FRemoteControlProtocolMIDI::UnbindAll

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDI.cpp, строка 406 · function

```
void FRemoteControlProtocolMIDI::UnbindAll()
```

AST · строки 406–412

```
408 Вызывает MIDIDeviceBindings_NoteOn.Empty()
409 Вызывает MIDIDeviceBindings_ControlChange.Empty()
410 Вызывает MIDIDeviceBindings_ChannelAfterTouch.Empty()
411 Вызывает MIDIDevices.Empty()
```

<a id="sym-899551"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDIModule.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogRemoteControlProtocolMIDI)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-899552"></a>

## FRemoteControlProtocolMIDIModule::StartupModule

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDIModule.cpp, строка 22 · function

```
void FRemoteControlProtocolMIDIModule::StartupModule()
```

AST · строки 22–47

```
24 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("MIDIDevice"))
26 Ветка препроцессора — #if WITH_EDITOR
27   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
30   Если (SettingsModule != nullptr)
32     Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "Remote Control MIDI Protocol", LOCTEXT("ProjectSettings_Label", "Remote Control MIDI Protocol"), LOCTEXT("ProjectSettings_Description", "Configure MIDI remote control plugin global settings"), GetMutableDefault<URemoteControlProtocolMIDISettings>() )
41 Объявляет — const IRemoteControlProtocolModule& RemoteControlProtocolModule = IRemoteControlProtocolModule::Get();
42 Если (!RemoteControlProtocolModule.IsRCProtocolsDisable())
44   Вызывает IRemoteControlProtocolModule::Get().AddProtocol(FRemoteControlProtocolMIDI::ProtocolName, MakeShared<FRemoteControlProtocolMIDI>())
45   Вызывает GetOnMIDIDevicesUpdated().AddRaw(this, &FRemoteControlProtocolMIDIModule::HandleMIDIDevicesUpdated)
```

<a id="sym-899553"></a>

## FRemoteControlProtocolMIDIModule::ShutdownModule

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDIModule.cpp, строка 49 · function

```
void FRemoteControlProtocolMIDIModule::ShutdownModule()
```

AST · строки 49–61

```
51 Вызывает GetOnMIDIDevicesUpdated().RemoveAll(this)
53 Ветка препроцессора — #if WITH_EDITOR
55   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
56   Если (SettingsModule)
58     Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "Remote Control MIDI Protocol")
```

<a id="sym-899554"></a>

## FRemoteControlProtocolMIDIModule::HandleMIDIDevicesUpdated

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDIModule.cpp, строка 63 · function

```
void FRemoteControlProtocolMIDIModule::HandleMIDIDevicesUpdated(FMIDIDeviceCollection & InDevices)
```

AST · строки 63–94

```
65 Объявляет — static FName ProtocolName = "MIDI";
66 Объявляет — const TSharedPtr<IRemoteControlProtocol> RegisteredProtocol = IRemoteControlProtocolModule::Get().GetProtocolByName(ProtocolName);
67 Вызывает check(ProtocolName.IsValid())
70 Цикл — for(TObjectIterator<URemoteControlPreset> PresetIter; PresetIter; ++PresetIter)
72   Объявляет — URemoteControlPreset* Preset = *PresetIter;
73   Если (Preset != nullptr && IsValidChecked(Preset))
75     Если (!ensure(IsValid(Preset)))
77       Вызывает UE_LOGF(LogRemoteControlProtocolMIDI, Error, "Attempted to load an invalid Preset: %ls", *Preset->GetFName().ToString())
78       Завершает вызов без значения
82     Перебор — for(TWeakPtr<FRemoteControlProperty> ExposedProperty : Preset->GetExposedEntities<FRemoteControlProperty>())
84       Перебор — for(FRemoteControlProtocolBinding& Binding : ExposedProperty.Pin()->ProtocolBindings)
86         Если (Binding.GetProtocolName() == ProtocolName)
88           Вызывает RegisteredProtocol->Bind(Binding.GetRemoteControlProtocolEntityPtr())
```

<a id="sym-899555"></a>

## FRemoteControlProtocolMIDIModule::GetMIDIDevices

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDIModule.cpp, строка 96 · function

```
TFuture<TSharedPtr<TArray<FFoundMIDIDevice>,ESPMode::ThreadSafe>> FRemoteControlProtocolMIDIModule::GetMIDIDevices(bool bRefresh)
```

AST · строки 96–149

```
99 Если (!MIDIDeviceCache.IsValid())
101   Записывает в bRefresh значение true
102   Записывает в MIDIDeviceCache значение MakeShared<TArray<FFoundMIDIDevice>, ESPMode::ThreadSafe>()
105 Объявляет — auto Promise = MakeShared<TPromise<TSharedPtr<TArray<FFoundMIDIDevice>, ESPMode::ThreadSafe>>, ESPMode::ThreadSafe>();
106 Если (bRefresh && !bIsUpdatingDevices)
108   Вызывает bIsUpdatingDevices.store(true)
110   Вызывает MIDIDeviceCache->Empty(MIDIDeviceCache->Num())
111   Вызывает Async(EAsyncExecution::TaskGraph, [&]() { TArray<FFoundMIDIDevice> Devices; UMIDIDeviceManager::FindMIDIDevices(Devices); return Devices; }) .Next([this, Promise](TArray<FFoundMIDIDevice> InFoundDevices) { // Populate the cache for(FFoundMIDIDevice& FoundDevice : InFoundDevices) { // Only input devices if(FoundDevice.bCanReceiveFrom) { MIDIDeviceCache->Add(MoveTemp(FoundDevice)); } } bIsUpdatingDevices.store(false); if(OnMIDIDevicesUpdated.IsBound()) { AsyncTask(ENamedThreads::GameThread, [&]() { OnMIDIDevicesUpdated.Broadcast(MIDIDeviceCache); }); } Promise->EmplaceValue(MIDIDeviceCache); })
142 Иначе
145   Вызывает Promise->EmplaceValue(MIDIDeviceCache)
148 Возвращает Promise->GetFuture()
```

<a id="sym-899556"></a>

## FRemoteControlProtocolMIDIModule::GetMIDIDevices::__anon59e35d380102

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDIModule.cpp, строка 112 · function

```
FRemoteControlProtocolMIDIModule::GetMIDIDevices::__anon59e35d380102()
```

Лямбда AST · строки 112–116

```
111 Захват лямбды — [&]
113 Объявляет — TArray<FFoundMIDIDevice> Devices;
114 Вызывает UMIDIDeviceManager::FindMIDIDevices(Devices)
115 Возвращает Devices
```

<a id="sym-899557"></a>

## FRemoteControlProtocolMIDIModule::GetMIDIDevices::__anon59e35d380202

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDIModule.cpp, строка 118 · function

```
FRemoteControlProtocolMIDIModule::GetMIDIDevices::__anon59e35d380202(TArray<FFoundMIDIDevice> InFoundDevices)
```

Лямбда AST · строки 118–140

```
117 Захват лямбды — [this, Promise]
120 Перебор — for(FFoundMIDIDevice& FoundDevice : InFoundDevices)
123   Если (FoundDevice.bCanReceiveFrom)
125     Вызывает MIDIDeviceCache->Add(MoveTemp(FoundDevice))
129 Вызывает bIsUpdatingDevices.store(false)
131 Если (OnMIDIDevicesUpdated.IsBound())
133   Вызывает AsyncTask(ENamedThreads::GameThread, [&]() { OnMIDIDevicesUpdated.Broadcast(MIDIDeviceCache); })
139 Вызывает Promise->EmplaceValue(MIDIDeviceCache)
```

<a id="sym-899558"></a>

## FRemoteControlProtocolMIDIModule::GetMIDIDevices::__anon59e35d380202::__anon59e35d380302

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDIModule.cpp, строка 134 · function

```
FRemoteControlProtocolMIDIModule::GetMIDIDevices::__anon59e35d380202::__anon59e35d380302()
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — [&]
135 Вызывает OnMIDIDevicesUpdated.Broadcast(MIDIDeviceCache)
```

<a id="sym-899559"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDIModule.cpp, строка 153 · prototype

```
IMPLEMENT_MODULE(FRemoteControlProtocolMIDIModule,RemoteControlProtocolMIDI)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-899560"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDIModule.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRemoteControlProtocolMIDI,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-899561"></a>

## FRemoteControlProtocolMIDIModule::FRemoteControlProtocolMIDIModule

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDIModule.h, строка 20 · function

```
FRemoteControlProtocolMIDIModule::FRemoteControlProtocolMIDIModule()
```

AST · строки 20–22

```
21 Инициализирует — : bIsUpdatingDevices(false)
22 Пустое тело функции.
```

<a id="sym-899562"></a>

## FRemoteControlProtocolMIDIModule::StartupModule

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDIModule.h, строка 25 · prototype

```
void FRemoteControlProtocolMIDIModule::StartupModule()
```

[Разбор связанной реализации](symbols-0900.md#sym-899552)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-899563"></a>

## FRemoteControlProtocolMIDIModule::ShutdownModule

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDIModule.h, строка 27 · prototype

```
void FRemoteControlProtocolMIDIModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0900.md#sym-899553)

<a id="sym-899564"></a>

## FRemoteControlProtocolMIDIModule::GetMIDIDevices

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDIModule.h, строка 31 · prototype

```
TFuture<TSharedPtr<TArray<FFoundMIDIDevice>,ESPMode::ThreadSafe>> FRemoteControlProtocolMIDIModule::GetMIDIDevices(bool bRefresh=false)
```

[Разбор связанной реализации](symbols-0900.md#sym-899555)

Комментарий исходника

```
Get MIDI devices asynchronously. If bRefresh is true, device info is flushed and re-initialized.
```

<a id="sym-899565"></a>

## FRemoteControlProtocolMIDIModule::IsUpdatingDevices

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDIModule.h, строка 34 · function

```
bool FRemoteControlProtocolMIDIModule::IsUpdatingDevices() const
```

Возвращает результат bIsUpdatingDevices.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает bIsUpdatingDevices.load()
```

<a id="sym-899566"></a>

## FRemoteControlProtocolMIDIModule::GetOnMIDIDevicesUpdated

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDIModule.h, строка 37 · function

```
FOnMIDIDevicesUpdated & FRemoteControlProtocolMIDIModule::GetOnMIDIDevicesUpdated()
```

Границы Ctags · строки 37–37

```
37 Возвращает OnMIDIDevicesUpdated
```

<a id="sym-899567"></a>

## FRemoteControlProtocolMIDIModule::HandleMIDIDevicesUpdated

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDIModule.h, строка 41 · prototype

```
void FRemoteControlProtocolMIDIModule::HandleMIDIDevicesUpdated(FMIDIDeviceCollection & InDevices)
```

[Разбор связанной реализации](symbols-0900.md#sym-899554)

Комментарий исходника

```
Called when MIDI devices are updated, to attempt rebind.
```

<a id="sym-899568"></a>

## URemoteControlProtocolMIDISettings::PostEditChangeProperty

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDISettings.cpp, строка 9 · function

```
void URemoteControlProtocolMIDISettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 9–24

```
12 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(URemoteControlProtocolMIDISettings, DefaultDevice))
15   Объявляет — IRemoteControlProtocolMIDIModule& RemoteControlProtocolMIDI = FModuleManager::LoadModuleChecked<IRemoteControlProtocolMIDIModule>("RemoteControlProtocolMIDI");
16   Вызывает RemoteControlProtocolMIDI.GetMIDIDevices() .Next([&](const TSharedPtr<TArray<FFoundMIDIDevice>, ESPMode::ThreadSafe> InFoundDevices) { DefaultDevice.ResolveDeviceId(*InFoundDevices); })
23 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-899569"></a>

## URemoteControlProtocolMIDISettings::PostEditChangeProperty::__anon926b26a30102

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDISettings.cpp, строка 18 · function

```
URemoteControlProtocolMIDISettings::PostEditChangeProperty::__anon926b26a30102(const TSharedPtr<TArray<FFoundMIDIDevice>, ESPMode::ThreadSafe> InFoundDevices)
```

Лямбда AST · строки 18–20

```
17 Захват лямбды — [&]
19 Вызывает DefaultDevice.ResolveDeviceId(*InFoundDevices)
```

<a id="sym-899570"></a>

## URemoteControlProtocolMIDISettings::PostInitProperties

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDISettings.cpp, строка 27 · function

```
void URemoteControlProtocolMIDISettings::PostInitProperties()
```

AST · строки 27–38

```
29 Вызывает Super::PostInitProperties()
32 Объявляет — IRemoteControlProtocolMIDIModule& RemoteControlProtocolMIDI = FModuleManager::LoadModuleChecked<IRemoteControlProtocolMIDIModule>("RemoteControlProtocolMIDI");
33 Вызывает RemoteControlProtocolMIDI.GetMIDIDevices() .Next([&](const TSharedPtr<TArray<FFoundMIDIDevice>, ESPMode::ThreadSafe> InFoundDevices) { DefaultDevice.ResolveDeviceId(*InFoundDevices); })
```

<a id="sym-899571"></a>

## URemoteControlProtocolMIDISettings::PostInitProperties::__anon926b26a30202

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Private/RemoteControlProtocolMIDISettings.cpp, строка 35 · function

```
URemoteControlProtocolMIDISettings::PostInitProperties::__anon926b26a30202(const TSharedPtr<TArray<FFoundMIDIDevice>, ESPMode::ThreadSafe> InFoundDevices)
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — [&]
36 Вызывает DefaultDevice.ResolveDeviceId(*InFoundDevices)
```

<a id="sym-899572"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/IRemoteControlProtocolMIDIModule.h, строка 16 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnMIDIDevicesUpdated,FMIDIDeviceCollection &)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMIDIDevicesUpdated,FMIDIDeviceCollection &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-899573"></a>

## IRemoteControlProtocolMIDIModule::GetMIDIDevices

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/IRemoteControlProtocolMIDIModule.h, строка 25 · prototype

```
TFuture<TSharedPtr<TArray<FFoundMIDIDevice>,ESPMode::ThreadSafe>> IRemoteControlProtocolMIDIModule::GetMIDIDevices(bool bRefresh=false)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899574"></a>

## IRemoteControlProtocolMIDIModule::IsUpdatingDevices

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/IRemoteControlProtocolMIDIModule.h, строка 28 · prototype

```
bool IRemoteControlProtocolMIDIModule::IsUpdatingDevices() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899575"></a>

## IRemoteControlProtocolMIDIModule::GetOnMIDIDevicesUpdated

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/IRemoteControlProtocolMIDIModule.h, строка 31 · prototype

```
FOnMIDIDevicesUpdated & IRemoteControlProtocolMIDIModule::GetOnMIDIDevicesUpdated()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899576"></a>

## FRemoteControlMIDIDevice::FRemoteControlMIDIDevice

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDI.h, строка 38 · prototype

```
FRemoteControlMIDIDevice::FRemoteControlMIDIDevice()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-899577"></a>

## FRemoteControlMIDIDevice::FRemoteControlMIDIDevice

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDI.h, строка 41 · function

```
FRemoteControlMIDIDevice::FRemoteControlMIDIDevice(const int32 DeviceId,const FName & DeviceName)
```

AST · строки 41–46

```
42 Инициализирует — : DeviceSelector(ERemoteControlMIDIDeviceSelector::ProjectSettings) , ResolvedDeviceId(DeviceId) , DeviceName(DeviceName)
45 Пустое тело функции.
```

<a id="sym-899578"></a>

## FRemoteControlMIDIDevice::FRemoteControlMIDIDevice

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDI.h, строка 49 · function

```
FRemoteControlMIDIDevice::FRemoteControlMIDIDevice(const int32 DeviceId)
```

AST · строки 49–54

```
50 Инициализирует — : DeviceSelector(ERemoteControlMIDIDeviceSelector::DeviceId) , ResolvedDeviceId(DeviceId) , DeviceId(DeviceId)
53 Пустое тело функции.
```

<a id="sym-899579"></a>

## FRemoteControlMIDIDevice::ResolveDeviceId

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDI.h, строка 77 · prototype

```
int32 FRemoteControlMIDIDevice::ResolveDeviceId(const TArray<FFoundMIDIDevice> & InFoundDevices)
```

[Разбор связанной реализации](symbols-0900.md#sym-899537)

Комментарий исходника

```
Resolves the actual Midi Device Id given the FRemoteControlMIDIDevice configuration. Returns INDEX_NONE if device not found or invalid.
```

<a id="sym-899580"></a>

## FRemoteControlMIDIDevice::SetDevice

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDI.h, строка 80 · prototype

```
void FRemoteControlMIDIDevice::SetDevice(const int32 InDeviceId,const FName & InDeviceName)
```

[Разбор связанной реализации](symbols-0900.md#sym-899538)

Комментарий исходника

```
Sets DeviceId and DeviceName, disables bUseProjectSettings and bUseUserDeviceId.
```

<a id="sym-899581"></a>

## FRemoteControlMIDIDevice::SetUseProjectSettings

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDI.h, строка 83 · prototype

```
void FRemoteControlMIDIDevice::SetUseProjectSettings()
```

[Разбор связанной реализации](symbols-0900.md#sym-899539)

Комментарий исходника

```
Sets bUseProjectSettings = true, clears bUseUserDeviceId.
```

<a id="sym-899582"></a>

## FRemoteControlMIDIDevice::SetUserDeviceId

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDI.h, строка 86 · prototype

```
void FRemoteControlMIDIDevice::SetUserDeviceId()
```

[Разбор связанной реализации](symbols-0900.md#sym-899540)

Комментарий исходника

```
Sets bUseUserDeviceId = true, clears bUseProjectSettings.
```

<a id="sym-899583"></a>

## FRemoteControlMIDIDevice::ToDisplayName

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDI.h, строка 89 · prototype

```
FText FRemoteControlMIDIDevice::ToDisplayName() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899541)

Комментарий исходника

```
Creates a formatted string to display in the combobox
```

<a id="sym-899584"></a>

## GetTypeHash

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDI.h, строка 93 · function

```
uint64 GetTypeHash(const FRemoteControlMIDIDevice & InValue)
```

AST · строки 93–112

```
95 Объявляет — uint64 BaseHash;
96 Выбор ветви — switch (InValue.DeviceSelector)
98   Ветка default
99   Ветка ERemoteControlMIDIDeviceSelector::ProjectSettings
100     Записывает в BaseHash значение GetTypeHash(InValue.ResolvedDeviceId)
101     Выходит из ближайшего цикла или switch — break;
103   Ветка ERemoteControlMIDIDeviceSelector::DeviceName
104     Записывает в BaseHash значение GetTypeHash(InValue.DeviceName)
105     Выходит из ближайшего цикла или switch — break;
107   Ветка ERemoteControlMIDIDeviceSelector::DeviceId
108     Записывает в BaseHash значение GetTypeHash(InValue.DeviceId)
109     Выходит из ближайшего цикла или switch — break;
111 Возвращает HashCombine(BaseHash, GetTypeHash(InValue.DeviceSelector))
```

<a id="sym-899585"></a>

## operator ==

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDI.h, строка 114 · function

```
bool operator ==(const FRemoteControlMIDIDevice & Lhs,const FRemoteControlMIDIDevice & Rhs)
```

AST · строки 114–114

```
114 Возвращает GetTypeHash(Lhs) == GetTypeHash(Rhs)
```

<a id="sym-899586"></a>

## operator !=

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDI.h, строка 115 · function

```
bool operator !=(const FRemoteControlMIDIDevice & Lhs,const FRemoteControlMIDIDevice & Rhs)
```

AST · строки 115–115

```
115 Возвращает GetTypeHash(Lhs) != GetTypeHash(Rhs)
```

<a id="sym-899587"></a>

## FRemoteControlMIDIProtocolEntity::GetRangePropertyName

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDI.h, строка 127 · function

```
FName FRemoteControlMIDIProtocolEntity::GetRangePropertyName() const
```

AST · строки 127–127

```
127 Возвращает NAME_ByteProperty
```

<a id="sym-899588"></a>

## FRemoteControlMIDIProtocolEntity::IsSame

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDI.h, строка 155 · prototype

```
bool FRemoteControlMIDIProtocolEntity::IsSame(const FRemoteControlProtocolEntity * InOther)
```

[Разбор связанной реализации](symbols-0900.md#sym-899542)

Комментарий исходника

```
Checks if this entity has the same values as the Other.
Used to check for duplicate inputs.
```

<a id="sym-899589"></a>

## FRemoteControlMIDIProtocolEntity::RegisterProperties

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDI.h, строка 160 · prototype

```
void FRemoteControlMIDIProtocolEntity::RegisterProperties()
```

[Разбор связанной реализации](symbols-0900.md#sym-899543)

Комментарий исходника

```
Register(s) all the widgets of this protocol entity.
```

<a id="sym-899590"></a>

## FRemoteControlProtocolMIDI::FRemoteControlProtocolMIDI

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDI.h, строка 171 · function

```
FRemoteControlProtocolMIDI::FRemoteControlProtocolMIDI()
```

AST · строки 171–173

```
172 Инициализирует — : FRemoteControlProtocol(ProtocolName)
173 Пустое тело функции.
```

<a id="sym-899591"></a>

## FRemoteControlProtocolMIDI::Bind

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDI.h, строка 176 · prototype

```
void FRemoteControlProtocolMIDI::Bind(FRemoteControlProtocolEntityPtr InRemoteControlProtocolEntityPtr)
```

[Разбор связанной реализации](symbols-0900.md#sym-899544)

Комментарий исходника

```
~ Begin IRemoteControlProtocol interface
```

<a id="sym-899592"></a>

## FRemoteControlProtocolMIDI::Unbind

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDI.h, строка 177 · prototype

```
void FRemoteControlProtocolMIDI::Unbind(FRemoteControlProtocolEntityPtr InRemoteControlProtocolEntityPtr)
```

[Разбор связанной реализации](symbols-0900.md#sym-899545)

<a id="sym-899593"></a>

## FRemoteControlProtocolMIDI::UnbindAll

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDI.h, строка 178 · prototype

```
void FRemoteControlProtocolMIDI::UnbindAll()
```

[Разбор связанной реализации](symbols-0900.md#sym-899550)

<a id="sym-899594"></a>

## FRemoteControlProtocolMIDI::GetProtocolScriptStruct

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDI.h, строка 179 · function

```
UScriptStruct * FRemoteControlProtocolMIDI::GetProtocolScriptStruct() const
```

Возвращает результат FRemoteControlMIDIProtocolEntity::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает FRemoteControlMIDIProtocolEntity::StaticStruct()
```

<a id="sym-899595"></a>

## FRemoteControlProtocolMIDI::OnReceiveEvent

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDI.h, строка 191 · prototype

```
void FRemoteControlProtocolMIDI::OnReceiveEvent(UMIDIDeviceInputController * MIDIDeviceController,int32 Timestamp,int32 Type,int32 Channel,int32 MessageData1,int32 MessageData2)
```

[Разбор связанной реализации](symbols-0900.md#sym-899546)

Комментарий исходника

```
On receive MIDI buffer callback
@param	MIDIDeviceController	The MIDI Input Device Controller
@param	Timestamp				The MIDI timestamp
@param	Channel					The MIDI channel to send 
@param	MessageData1			The first part of the MIDI data
@param	MessageData2			The second part of the MIDI data
```

<a id="sym-899596"></a>

## FRemoteControlProtocolMIDI::ProcessAutoBinding

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDI.h, строка 200 · prototype

```
void FRemoteControlProtocolMIDI::ProcessAutoBinding(EMIDIEventType MIDIEventType,int32 Channel,int32 MessageData1)
```

[Разбор связанной реализации](symbols-0900.md#sym-899548)

Комментарий исходника

```
Process the AutoBinding to the Remote Control Entity
@param	MIDIEventType		The event type as specified in the EMIDIEventType struct
@param	Channel				The MIDI channel 
@param	MessageData1		The first part of the MIDI data
```

<a id="sym-899597"></a>

## FRemoteControlProtocolMIDI::RegisterColumns

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDI.h, строка 205 · prototype

```
void FRemoteControlProtocolMIDI::RegisterColumns()
```

[Разбор связанной реализации](symbols-0900.md#sym-899549)

Комментарий исходника

```
Populates protocol specific columns.
```

<a id="sym-899598"></a>

## URemoteControlProtocolMIDISettings::URemoteControlProtocolMIDISettings

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDISettings.h, строка 21 · function

```
URemoteControlProtocolMIDISettings::URemoteControlProtocolMIDISettings()
```

Выполняет присваивание DefaultDevice.DeviceSelector из ERemoteControlMIDIDeviceSelector::DeviceId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–25

```
24 Записывает в DefaultDevice.DeviceSelector значение ERemoteControlMIDIDeviceSelector::DeviceId
```

<a id="sym-899599"></a>

## URemoteControlProtocolMIDISettings::PostEditChangeProperty

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDISettings.h, строка 32 · prototype

```
void URemoteControlProtocolMIDISettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0900.md#sym-899568)

<a id="sym-899600"></a>

## URemoteControlProtocolMIDISettings::PostInitProperties

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/Public/RemoteControlProtocolMIDISettings.h, строка 35 · prototype

```
void URemoteControlProtocolMIDISettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0900.md#sym-899570)

<a id="sym-899601"></a>

## FRemoteControlMIDIDeviceCustomization::FRemoteControlMIDIDeviceCustomization

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.cpp, строка 32 · function

```
FRemoteControlMIDIDeviceCustomization::FRemoteControlMIDIDeviceCustomization()
```

AST · строки 32–36

```
34 Объявляет — IRemoteControlProtocolMIDIModule& RemoteControlProtocolMIDI = FModuleManager::LoadModuleChecked<IRemoteControlProtocolMIDIModule>("RemoteControlProtocolMIDI");
35 Вызывает RemoteControlProtocolMIDI.GetOnMIDIDevicesUpdated().AddRaw(this, &FRemoteControlMIDIDeviceCustomization::OnMIDIDevicesUpdated)
```

<a id="sym-899602"></a>

## FRemoteControlMIDIDeviceCustomization::~FRemoteControlMIDIDeviceCustomization

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.cpp, строка 38 · function

```
FRemoteControlMIDIDeviceCustomization::~FRemoteControlMIDIDeviceCustomization()
```

AST · строки 38–45

```
40 Если (FModuleManager::Get().IsModuleLoaded("RemoteControlProtocolMIDI"))
42   Объявляет — IRemoteControlProtocolMIDIModule& RemoteControlProtocolMIDI = FModuleManager::LoadModuleChecked<IRemoteControlProtocolMIDIModule>("RemoteControlProtocolMIDI");
43   Вызывает RemoteControlProtocolMIDI.GetOnMIDIDevicesUpdated().RemoveAll(this)
```

<a id="sym-899603"></a>

## FRemoteControlMIDIDeviceCustomization::CustomizeHeader

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.cpp, строка 47 · function

```
void FRemoteControlMIDIDeviceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 47–85

```
49 Записывает в PropertyHandle значение InPropertyHandle
50 Объявляет — const TSharedPtr<IPropertyUtilities> PropertyUtilities = InCustomizationUtils.GetPropertyUtilities();
52 Объявляет — TArray<UObject*> OuterObjects;
53 Вызывает InPropertyHandle->GetOuterObjects(OuterObjects)
55 Объявляет — bool bIsProjectSettings = false;
56 Если (OuterObjects.Num() > 0 && OuterObjects[0]->GetClass() == URemoteControlProtocolMIDISettings::StaticClass())
58   Записывает в bIsProjectSettings значение true
61 Вызывает check(CastFieldChecked<FStructProperty>(PropertyHandle->GetProperty())->Struct == FRemoteControlMIDIDevice::StaticStruct())
63 Объявляет — const TSharedPtr<IPropertyHandle> DeviceSelectorHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRemoteControlMIDIDevice, DeviceSelector));
64 Если (bIsProjectSettings)
66   Объявляет — UEnum* DeviceSelectorEnum = StaticEnum<ERemoteControlMIDIDeviceSelector>();
67   Объявляет — static FText RestrictReason = LOCTEXT("IsProjectSettings", "Project Settings can't inherit itself");
68   Объявляет — TSharedPtr<FPropertyRestriction> EnumRestriction = MakeShared<FPropertyRestriction>(RestrictReason);
69   Вызывает EnumRestriction->AddHiddenValue(DeviceSelectorEnum->GetNameStringByIndex(0))
70   Вызывает DeviceSelectorHandle->AddRestriction(EnumRestriction.ToSharedRef())
73 Вызывает InHeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(125.0f) .MaxDesiredWidth(0.0f) [ DeviceSelectorHandle->CreatePropertyValueWidget() ] .IsEnabled(MakeAttributeLambda([=]{ return !DeviceSelectorHandle->IsEditConst() && PropertyUtilities->IsPropertyEditingEnabled(); }))
```

<a id="sym-899604"></a>

## FRemoteControlMIDIDeviceCustomization::CustomizeHeader::__anon3497583e0102

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.cpp, строка 84 · function

```
FRemoteControlMIDIDeviceCustomization::CustomizeHeader::__anon3497583e0102
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — [=]
84 Возвращает !DeviceSelectorHandle->IsEditConst() && PropertyUtilities->IsPropertyEditingEnabled()
```

<a id="sym-899605"></a>

## FRemoteControlMIDIDeviceCustomization::CustomizeChildren

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.cpp, строка 87 · function

```
void FRemoteControlMIDIDeviceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 87–274

```
89 Объявляет — const TSharedPtr<IPropertyHandle> DeviceSelectorHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRemoteControlMIDIDevice, DeviceSelector));
93 Объявляет — TSharedPtr<SWidget> ProjectDeviceNameWidget;
94 Объявляет — TSharedPtr<SWidget> ProjectDeviceValueWidget;
95 Вызывает GetProjectDeviceWidgets(ProjectDeviceNameWidget, ProjectDeviceValueWidget)
97 Объявляет — FDetailWidgetRow& ProjectDeviceRow = InChildBuilder.AddCustomRow(LOCTEXT("UseProjectDeviceRow", "Project Device"));
98 Операция — ProjectDeviceRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([DeviceSelectorHandle]() { uint8 DeviceSelectorByte = 0; DeviceSelectorHandle->GetValue(DeviceSelectorByte); const ERemoteControlMIDIDeviceSelector DeviceSelector = static_cast<ERemoteControlMIDIDeviceSelector>(DeviceSelectorByte); return DeviceSelector == ERemoteControlMIDIDeviceSelector::ProjectSettings ? EVisibility::Visible : EVisibility::Collapsed; }))) .NameContent() [ ProjectDeviceNameWidget.ToSharedRef() ] .ValueContent() [ // Displays read-only info about project device ProjectDeviceValueWidget.ToSharedRef() ]
119 Операция — using FMIDIDevicePtr = TSharedPtr<FMIDIDeviceItem, ESPMode::ThreadSafe>;
120 Операция — using SDeviceNameListType = SListView<FMIDIDevicePtr>;
122 Объявляет — const TSharedPtr<IPropertyHandle> DeviceNameHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRemoteControlMIDIDevice, DeviceName));
123 Объявляет — IDetailPropertyRow& DeviceNameRow = InChildBuilder.AddProperty(DeviceNameHandle.ToSharedRef());
124 Операция — DeviceNameRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([DeviceSelectorHandle]() { uint8 DeviceSelectorByte = 0; DeviceSelectorHandle->GetValue(DeviceSelectorByte); const ERemoteControlMIDIDeviceSelector DeviceSelector = static_cast<ERemoteControlMIDIDeviceSelector>(DeviceSelectorByte); return DeviceSelector == ERemoteControlMIDIDeviceSelector::DeviceName ? EVisibility::Visible : EVisibility::Collapsed; }))) .ShouldAutoExpand(true) .CustomWidget() .NameContent() [ DeviceNameHandle->CreatePropertyNameWidget() ] .ValueContent() [ // Device name, with auto-discovery of device names. Allows entry of non-existent device (may not be on this particular users system) SAssignNew(DeviceNameComboButton, SComboButton) .ContentPadding(FMargin(0,0,5,0)) .CollapseMenuOnParentFocus(true) .ButtonContent() [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("NoBorder") ) .Padding(FMargin(0, 0, 5, 0)) [ SNew(SEditableTextBox) .Text_Lambda([DeviceNameHandle]() { FName DeviceName; DeviceNameHandle->GetValue(DeviceName); return FText::FromName(DeviceName); }) .OnTextCommitted_Lambda([DeviceNameHandle](const FText& InNewText, ETextCommit::Type InTextCommit) { DeviceNameHandle->SetValue(FName(InNewText.ToString())); }) .SelectAllTextWhenFocused(true) .RevertTextOnEscape(true) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] .OnGetMenuContent_Lambda([this, DeviceNameHandle]() { return SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .MaxHeight(400.0f) [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([&] { return DeviceSource.Num() > 0 ? 0 : 1; }) + SWidgetSwitcher::Slot() [ SAssignNew(DeviceNameListView, SDeviceNameListType) .ListItemsSource(&DeviceSource) .OnGenerateRow_Lambda([](FMIDIDevicePtr InItem, const TSharedRef<STableViewBase>& InOwnerTable) { return SNew(STableRow<FMIDIDevicePtr>, InOwnerTable) [ SNew(STextBlock).Text(InItem->DeviceName) .IsEnabled_Lambda([InItem] { return InItem->bIsAvailable; }) ]; }) .OnSelectionChanged_Lambda([this, DeviceNameHandle](FMIDIDevicePtr InProposedSelection, ESelectInfo::Type InSelectInfo) { if(InProposedSelection.IsValid()) { DeviceNameHandle->SetValue(FName(*InProposedSelection->DeviceName.ToString())); const TSharedRef<SWindow> ParentContextMenuWindow = FSlateApplication::Get().FindWidgetWindow(DeviceNameListView.ToSharedRef()).ToSharedRef(); FSlateApplication::Get().RequestDestroyWindow( ParentContextMenuWindow ); } }) ] + SWidgetSwitcher::Slot() [ SNew(STextBlock).Text(LOCTEXT("NoDevices", "No devices found")) ] ]; }) ]
213 Объявляет — const TSharedPtr<IPropertyHandle> DeviceIdHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRemoteControlMIDIDevice, DeviceId));
217 Объявляет — TArray<int32> DeviceIds;
218 Вызывает Algo::Transform(DeviceSource, DeviceIds, [](const TSharedPtr<FMIDIDeviceItem, ESPMode::ThreadSafe>& InDevice) { return InDevice->DeviceId; })
223 Объявляет — int32* MinDeviceId = Algo::MinElement(DeviceIds);
224 Объявляет — int32* MaxDeviceId = Algo::MaxElement(DeviceIds);
226 Если (MinDeviceId)
228   Вызывает DeviceIdHandle->SetInstanceMetaData(TEXT("UIMin"), FString::FormatAsNumber((*MinDeviceId)))
231 Вызывает DeviceIdHandle->SetInstanceMetaData(TEXT("UIMax"), FString::FormatAsNumber(MaxDeviceId ? *MaxDeviceId : 1))
234 Объявляет — IDetailPropertyRow& DeviceIdRow = InChildBuilder.AddProperty(DeviceIdHandle.ToSharedRef());
235 Операция — DeviceIdRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([DeviceSelectorHandle]() { uint8 DeviceSelectorByte = 0; DeviceSelectorHandle->GetValue(DeviceSelectorByte); const ERemoteControlMIDIDeviceSelector DeviceSelector = static_cast<ERemoteControlMIDIDeviceSelector>(DeviceSelectorByte); return DeviceSelector == ERemoteControlMIDIDeviceSelector::DeviceId ? EVisibility::Visible : EVisibility::Collapsed; }))) .CustomWidget() .NameContent() [ DeviceIdHandle->CreatePropertyNameWidget() ] .ValueContent() [ DeviceIdHandle->CreatePropertyValueWidget() ]
256 Объявляет — FDetailWidgetRow& RefreshDevicesRow = InChildBuilder.AddCustomRow(LOCTEXT("RefreshDevicesRow", "Refresh Devices"));
257 Операция — RefreshDevicesRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([DeviceSelectorHandle]() { uint8 DeviceSelectorByte = 0; DeviceSelectorHandle->GetValue(DeviceSelectorByte); const ERemoteControlMIDIDeviceSelector DeviceSelector = static_cast<ERemoteControlMIDIDeviceSelector>(DeviceSelectorByte); return DeviceSelector != ERemoteControlMIDIDeviceSelector::ProjectSettings ? EVisibility::Visible : EVisibility::Collapsed; }))) .ValueContent() [ MakeRefreshButton() ]
271 Объявляет — IRemoteControlProtocolMIDIModule& RemoteControlProtocolMIDI = FModuleManager::GetModuleChecked<IRemoteControlProtocolMIDIModule>("RemoteControlProtocolMIDI");
273 Вызывает RemoteControlProtocolMIDI.GetMIDIDevices().Next([&](auto InMIDIDevices) { OnMIDIDevicesUpdated(InMIDIDevices); })
```

<a id="sym-899606"></a>

## FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0202

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.cpp, строка 99 · function

```
FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0202()
```

Лямбда AST · строки 99–105

```
98 Захват лямбды — [DeviceSelectorHandle]
100 Объявляет — uint8 DeviceSelectorByte = 0;
101 Вызывает DeviceSelectorHandle->GetValue(DeviceSelectorByte)
102 Объявляет — const ERemoteControlMIDIDeviceSelector DeviceSelector = static_cast<ERemoteControlMIDIDeviceSelector>(DeviceSelectorByte);
104 Возвращает DeviceSelector == ERemoteControlMIDIDeviceSelector::ProjectSettings ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-899607"></a>

## FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0302

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.cpp, строка 125 · function

```
FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0302()
```

Лямбда AST · строки 125–131

```
124 Захват лямбды — [DeviceSelectorHandle]
126 Объявляет — uint8 DeviceSelectorByte = 0;
127 Вызывает DeviceSelectorHandle->GetValue(DeviceSelectorByte)
128 Объявляет — const ERemoteControlMIDIDeviceSelector DeviceSelector = static_cast<ERemoteControlMIDIDeviceSelector>(DeviceSelectorByte);
130 Возвращает DeviceSelector == ERemoteControlMIDIDeviceSelector::DeviceName ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-899608"></a>

## FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0402

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.cpp, строка 152 · function

```
FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0402()
```

Лямбда AST · строки 152–156

```
151 Захват лямбды — [DeviceNameHandle]
153 Объявляет — FName DeviceName;
154 Вызывает DeviceNameHandle->GetValue(DeviceName)
155 Возвращает FText::FromName(DeviceName)
```

<a id="sym-899609"></a>

## FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0502

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.cpp, строка 158 · function

```
FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0502(const FText& InNewText, ETextCommit::Type InTextCommit)
```

Лямбда AST · строки 158–160

```
157 Захват лямбды — [DeviceNameHandle]
159 Вызывает DeviceNameHandle->SetValue(FName(InNewText.ToString()))
```

<a id="sym-899610"></a>

## FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0602

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.cpp, строка 167 · function

```
FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0602()
```

Лямбда AST · строки 167–207

```
166 Захват лямбды — [this, DeviceNameHandle]
168 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .MaxHeight(400.0f) [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([&] { return DeviceSource.Num() > 0 ? 0 : 1; }) + SWidgetSwitcher::Slot() [ SAssignNew(DeviceNameListView, SDeviceNameListType) .ListItemsSource(&DeviceSource) .OnGenerateRow_Lambda([](FMIDIDevicePtr InItem, const TSharedRef<STableViewBase>& InOwnerTable) { return SNew(STableRow<FMIDIDevicePtr>, InOwnerTable) [ SNew(STextBlock).Text(InItem->DeviceName) .IsEnabled_Lambda([InItem] { return InItem->bIsAvailable; }) ]; }) .OnSelectionChanged_Lambda([this, DeviceNameHandle](FMIDIDevicePtr InProposedSelection, ESelectInfo::Type InSelectInfo) { if(InProposedSelection.IsValid()) { DeviceNameHandle->SetValue(FName(*InProposedSelection->DeviceName.ToString())); const TSharedRef<SWindow> ParentContextMenuWindow = FSlateApplication::Get().FindWidgetWindow(DeviceNameListView.ToSharedRef()).ToSharedRef(); FSlateApplication::Get().RequestDestroyWindow( ParentContextMenuWindow ); } }) ] + SWidgetSwitcher::Slot() [ SNew(STextBlock).Text(LOCTEXT("NoDevices", "No devices found")) ] ]
```

<a id="sym-899611"></a>

## FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0602::__anon3497583e0702

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.cpp, строка 175 · function

```
FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0602::__anon3497583e0702
```

Лямбда AST · строки 175–177

```
174 Захват лямбды — [&]
176 Возвращает DeviceSource.Num() > 0 ? 0 : 1
```

<a id="sym-899612"></a>

## FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0602::__anon3497583e0802

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.cpp, строка 183 · function

```
FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0602::__anon3497583e0802(FMIDIDevicePtr InItem, const TSharedRef<STableViewBase>& InOwnerTable)
```

Лямбда AST · строки 183–189

```
182 Захват лямбды — []
184 Возвращает SNew(STableRow<FMIDIDevicePtr>, InOwnerTable) [ SNew(STextBlock).Text(InItem->DeviceName) .IsEnabled_Lambda([InItem] { return InItem->bIsAvailable; }) ]
```

<a id="sym-899613"></a>

## FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0602::__anon3497583e0802::__anon3497583e0902

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.cpp, строка 187 · function

```
FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0602::__anon3497583e0802::__anon3497583e0902
```

Лямбда AST · строки 187–187

```
187 Захват лямбды — [InItem]
187 Возвращает InItem->bIsAvailable
```

<a id="sym-899614"></a>

## FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0602::__anon3497583e0a02

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.cpp, строка 191 · function

```
FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0602::__anon3497583e0a02(FMIDIDevicePtr InProposedSelection, ESelectInfo::Type InSelectInfo)
```

Лямбда AST · строки 191–199

```
190 Захват лямбды — [this, DeviceNameHandle]
192 Если (InProposedSelection.IsValid())
194   Вызывает DeviceNameHandle->SetValue(FName(*InProposedSelection->DeviceName.ToString()))
196   Объявляет — const TSharedRef<SWindow> ParentContextMenuWindow = FSlateApplication::Get().FindWidgetWindow(DeviceNameListView.ToSharedRef()).ToSharedRef();
197   Вызывает FSlateApplication::Get().RequestDestroyWindow( ParentContextMenuWindow )
```

<a id="sym-899615"></a>

## FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0b02

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.cpp, строка 219 · function

```
FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0b02(const TSharedPtr<FMIDIDeviceItem, ESPMode::ThreadSafe>& InDevice)
```

Лямбда AST · строки 219–221

```
218 Захват лямбды — []
220 Возвращает InDevice->DeviceId
```

<a id="sym-899616"></a>

## FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0c02

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.cpp, строка 236 · function

```
FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0c02()
```

Лямбда AST · строки 236–242

```
235 Захват лямбды — [DeviceSelectorHandle]
237 Объявляет — uint8 DeviceSelectorByte = 0;
238 Вызывает DeviceSelectorHandle->GetValue(DeviceSelectorByte)
239 Объявляет — const ERemoteControlMIDIDeviceSelector DeviceSelector = static_cast<ERemoteControlMIDIDeviceSelector>(DeviceSelectorByte);
241 Возвращает DeviceSelector == ERemoteControlMIDIDeviceSelector::DeviceId ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-899617"></a>

## FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0d02

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.cpp, строка 258 · function

```
FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0d02()
```

Лямбда AST · строки 258–264

```
257 Захват лямбды — [DeviceSelectorHandle]
259 Объявляет — uint8 DeviceSelectorByte = 0;
260 Вызывает DeviceSelectorHandle->GetValue(DeviceSelectorByte)
261 Объявляет — const ERemoteControlMIDIDeviceSelector DeviceSelector = static_cast<ERemoteControlMIDIDeviceSelector>(DeviceSelectorByte);
263 Возвращает DeviceSelector != ERemoteControlMIDIDeviceSelector::ProjectSettings ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-899618"></a>

## FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0e02

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.cpp, строка 273 · function

```
FRemoteControlMIDIDeviceCustomization::CustomizeChildren::__anon3497583e0e02(auto InMIDIDevices)
```

Лямбда AST · строки 273–273

```
273 Захват лямбды — [&]
273 Вызывает OnMIDIDevicesUpdated(InMIDIDevices)
```

<a id="sym-899619"></a>

## FRemoteControlMIDIDeviceCustomization::MakeRefreshButton

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.cpp, строка 276 · function

```
TSharedRef<SWidget> FRemoteControlMIDIDeviceCustomization::MakeRefreshButton() const
```

AST · строки 276–335

```
278 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, .0f, 0.0f) [ SNew(SButton) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("FlatButton.Default")) .IsEnabled_Lambda([]() { IRemoteControlProtocolMIDIModule& RemoteControlProtocolMIDI = FModuleManager::GetModuleChecked<IRemoteControlProtocolMIDIModule>("RemoteControlProtocolMIDI"); return !RemoteControlProtocolMIDI.IsUpdatingDevices(); }) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([]() { IRemoteControlProtocolMIDIModule& RemoteControlProtocolMIDI = FModuleManager::GetModuleChecked<IRemoteControlProtocolMIDIModule>("RemoteControlProtocolMIDI"); RemoteControlProtocolMIDI.GetMIDIDevices(true); return FReply::Handled(); }) .ToolTipText(LOCTEXT("BuildClustersAndMeshesToolTip", "Re-generates clusters and then proxy meshes for each of the generated clusters in the level. This dirties the level.")) [ SNew(SHorizontalBox) // icon + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "ContentBrowser.TopBar.Font") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(FEditorFontGlyphs::Recycle) ] // text + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) .Padding(4, 0, 0, 0) [ SNew(STextBlock) .TextStyle( FAppStyle::Get(), "ContentBrowser.TopBar.Font" ) .Text(LOCTEXT("RefreshDevices", "Refresh")) ] ] ] // matches DetailPropertyRow.cpp:869, adds spacer to the right where reset to defaults would be + SHorizontalBox::Slot() .Padding(4.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SSpacer) .Size(FVector2D(8.0f, 8.0f)) ]
```

<a id="sym-899620"></a>

## FRemoteControlMIDIDeviceCustomization::MakeRefreshButton::__anon3497583e0f02

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.cpp, строка 286 · function

```
FRemoteControlMIDIDeviceCustomization::MakeRefreshButton::__anon3497583e0f02()
```

Лямбда AST · строки 286–289

```
285 Захват лямбды — []
287 Объявляет — IRemoteControlProtocolMIDIModule& RemoteControlProtocolMIDI = FModuleManager::GetModuleChecked<IRemoteControlProtocolMIDIModule>("RemoteControlProtocolMIDI");
288 Возвращает !RemoteControlProtocolMIDI.IsUpdatingDevices()
```

<a id="sym-899621"></a>

## FRemoteControlMIDIDeviceCustomization::MakeRefreshButton::__anon3497583e1002

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.cpp, строка 293 · function

```
FRemoteControlMIDIDeviceCustomization::MakeRefreshButton::__anon3497583e1002()
```

Лямбда AST · строки 293–297

```
292 Захват лямбды — []
294 Объявляет — IRemoteControlProtocolMIDIModule& RemoteControlProtocolMIDI = FModuleManager::GetModuleChecked<IRemoteControlProtocolMIDIModule>("RemoteControlProtocolMIDI");
295 Вызывает RemoteControlProtocolMIDI.GetMIDIDevices(true)
296 Возвращает FReply::Handled()
```

<a id="sym-899622"></a>

## FRemoteControlMIDIDeviceCustomization::OnMIDIDevicesUpdated

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.cpp, строка 337 · function

```
void FRemoteControlMIDIDeviceCustomization::OnMIDIDevicesUpdated(TSharedPtr<TArray<FFoundMIDIDevice>,ESPMode::ThreadSafe> & InMIDIDevices)
```

AST · строки 337–347

```
340 Вызывает DeviceSource.Empty(DeviceSource.Num())
343 Перебор — for(const FFoundMIDIDevice& FoundDevice : *InMIDIDevices)
345   Вызывает DeviceSource.Add(MakeShared<FMIDIDeviceItem, ESPMode::ThreadSafe>(FoundDevice.DeviceID, FText::FromString(FoundDevice.DeviceName), !FoundDevice.bIsAlreadyInUse))
```

<a id="sym-899623"></a>

## FRemoteControlMIDIDeviceCustomization::GetProjectDeviceWidgets

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.cpp, строка 349 · function

```
void FRemoteControlMIDIDeviceCustomization::GetProjectDeviceWidgets(TSharedPtr<SWidget> & OutNameWidget,TSharedPtr<SWidget> & OutValueWidget)
```

AST · строки 349–409

```
353 Если (!CachedProjectDevicePropertyView.IsValid())
355   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
356   Объявляет — const TSharedPtr<ISinglePropertyView> PropertyView = PropertyEditorModule.CreateSingleProperty( GetMutableDefault<URemoteControlProtocolMIDISettings>(), GET_MEMBER_NAME_CHECKED(URemoteControlProtocolMIDISettings, DefaultDevice), {});
359   Записывает в CachedProjectDevicePropertyView значение PropertyView
362 Объявляет — const TSharedPtr<ISinglePropertyView> PropertyView = CachedProjectDevicePropertyView;
363 Объявляет — const TSharedPtr<IPropertyHandle> ProjectDeviceHandle = PropertyView->GetPropertyHandle();
364 Объявляет — TSharedPtr<IPropertyHandle> DeviceSelectorHandle = ProjectDeviceHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRemoteControlMIDIDevice, DeviceSelector));
365 Объявляет — const TSharedPtr<IPropertyHandle> DeviceNameHandle = ProjectDeviceHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRemoteControlMIDIDevice, DeviceName));
366 Объявляет — const TSharedPtr<IPropertyHandle> DeviceIdHandle = ProjectDeviceHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRemoteControlMIDIDevice, DeviceId));
368 Объявляет — auto GetSwitcherIndex = [this]() { const TSharedPtr<ISinglePropertyView> PropertyView = CachedProjectDevicePropertyView; const TSharedPtr<IPropertyHandle> ProjectDeviceHandle = PropertyView->GetPropertyHandle(); const TSharedPtr<IPropertyHandle> DeviceSelectorHandle = ProjectDeviceHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRemoteControlMIDIDevice, DeviceSelector)); uint8 DeviceSelectorByte = 0; DeviceSelectorHandle->GetValue(DeviceSelectorByte); const ERemoteControlMIDIDeviceSelector DeviceSelector = static_cast<ERemoteControlMIDIDeviceSelector>(DeviceSelectorByte); return static_cast<uint8>(DeviceSelector) - 1; // -1 to remove UseProjectSetting };
381 Записывает в OutNameWidget значение SNew(SWidgetSwitcher) .WidgetIndex_Lambda(GetSwitcherIndex) + SWidgetSwitcher::Slot() [ DeviceNameHandle->CreatePropertyNameWidget() ] + SWidgetSwitcher::Slot() [ DeviceIdHandle->CreatePropertyNameWidget() ]
393 Объявляет — TSharedRef<SWidget> ProjectDeviceNameValueWidget = DeviceNameHandle->CreatePropertyValueWidget();
394 Вызывает ProjectDeviceNameValueWidget->SetEnabled(false)
396 Объявляет — TSharedRef<SWidget> ProjectDeviceIdValueWidget = DeviceIdHandle->CreatePropertyValueWidget();
397 Вызывает ProjectDeviceIdValueWidget->SetEnabled(false)
399 Записывает в OutValueWidget значение SNew(SWidgetSwitcher) .WidgetIndex_Lambda(GetSwitcherIndex) + SWidgetSwitcher::Slot() [ ProjectDeviceNameValueWidget ] + SWidgetSwitcher::Slot() [ ProjectDeviceIdValueWidget ]
```

<a id="sym-899624"></a>

## FRemoteControlMIDIDeviceCustomization::GetProjectDeviceWidgets::__anon3497583e1102

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.cpp, строка 369 · function

```
FRemoteControlMIDIDeviceCustomization::GetProjectDeviceWidgets::__anon3497583e1102()
```

Лямбда AST · строки 369–379

```
368 Захват лямбды — [this]
370 Объявляет — const TSharedPtr<ISinglePropertyView> PropertyView = CachedProjectDevicePropertyView;
371 Объявляет — const TSharedPtr<IPropertyHandle> ProjectDeviceHandle = PropertyView->GetPropertyHandle();
372 Объявляет — const TSharedPtr<IPropertyHandle> DeviceSelectorHandle = ProjectDeviceHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRemoteControlMIDIDevice, DeviceSelector));
374 Объявляет — uint8 DeviceSelectorByte = 0;
375 Вызывает DeviceSelectorHandle->GetValue(DeviceSelectorByte)
376 Объявляет — const ERemoteControlMIDIDeviceSelector DeviceSelector = static_cast<ERemoteControlMIDIDeviceSelector>(DeviceSelectorByte);
378 Возвращает static_cast<uint8>(DeviceSelector) - 1
```

<a id="sym-899625"></a>

## FMIDIDeviceItem::FMIDIDeviceItem

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.h, строка 23 · function

```
FMIDIDeviceItem::FMIDIDeviceItem(const int32 InDeviceId,const FText & InDeviceName,const bool bInIsAvailable)
```

AST · строки 23–28

```
24 Инициализирует — : DeviceId(InDeviceId) , DeviceName(InDeviceName) , bIsAvailable(bInIsAvailable)
27 Пустое тело функции.
```

<a id="sym-899626"></a>

## FRemoteControlMIDIDeviceCustomization::FRemoteControlMIDIDeviceCustomization

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.h, строка 44 · prototype

```
FRemoteControlMIDIDeviceCustomization::FRemoteControlMIDIDeviceCustomization()
```

[Разбор связанной реализации](symbols-0900.md#sym-899601)

<a id="sym-899627"></a>

## FRemoteControlMIDIDeviceCustomization::~FRemoteControlMIDIDeviceCustomization

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.h, строка 45 · prototype

```
FRemoteControlMIDIDeviceCustomization::~FRemoteControlMIDIDeviceCustomization()
```

[Разбор связанной реализации](symbols-0900.md#sym-899602)

<a id="sym-899628"></a>

## FRemoteControlMIDIDeviceCustomization::MakeInstance

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.h, строка 48 · function

```
TSharedRef<IPropertyTypeCustomization> FRemoteControlMIDIDeviceCustomization::MakeInstance()
```

AST · строки 48–51

```
50 Возвращает MakeShared<FRemoteControlMIDIDeviceCustomization>()
```

<a id="sym-899629"></a>

## FRemoteControlMIDIDeviceCustomization::CustomizeHeader

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.h, строка 54 · prototype

```
void FRemoteControlMIDIDeviceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0900.md#sym-899603)

Комментарий исходника

```
~ IPropertyTypeCustomization interface begin
```

<a id="sym-899630"></a>

## FRemoteControlMIDIDeviceCustomization::CustomizeChildren

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.h, строка 55 · prototype

```
void FRemoteControlMIDIDeviceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0900.md#sym-899605)

<a id="sym-899631"></a>

## FRemoteControlMIDIDeviceCustomization::MakeRefreshButton

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.h, строка 60 · prototype

```
TSharedRef<SWidget> FRemoteControlMIDIDeviceCustomization::MakeRefreshButton() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899619)

Комментарий исходника

```
Creates a button to refresh MIDI devices
```

<a id="sym-899632"></a>

## FRemoteControlMIDIDeviceCustomization::OnMIDIDevicesUpdated

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.h, строка 63 · prototype

```
void FRemoteControlMIDIDeviceCustomization::OnMIDIDevicesUpdated(TSharedPtr<TArray<FFoundMIDIDevice>,ESPMode::ThreadSafe> & InMIDIDevices)
```

[Разбор связанной реализации](symbols-0900.md#sym-899622)

Комментарий исходника

```
Called when MIDI devices are updated
```

<a id="sym-899633"></a>

## FRemoteControlMIDIDeviceCustomization::GetProjectDeviceWidgets

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/DetailCustomizations/RemoteControlMIDIDeviceCustomization.h, строка 73 · prototype

```
void FRemoteControlMIDIDeviceCustomization::GetProjectDeviceWidgets(TSharedPtr<SWidget> & OutNameWidget,TSharedPtr<SWidget> & OutValueWidget)
```

[Разбор связанной реализации](symbols-0900.md#sym-899623)

Комментарий исходника

```
Get widgets for project device
```

<a id="sym-899634"></a>

## FRemoteControlProtocolMIDIEditorModule::StartupModule

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/RemoteControlProtocolMIDIEditorModule.cpp, строка 18 · function

```
void FRemoteControlProtocolMIDIEditorModule::StartupModule()
```

AST · строки 18–23

```
20 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
21 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(FRemoteControlMIDIDevice::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FRemoteControlMIDIDeviceCustomization::MakeInstance))
```

<a id="sym-899635"></a>

## FRemoteControlProtocolMIDIEditorModule::ShutdownModule

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/RemoteControlProtocolMIDIEditorModule.cpp, строка 25 · function

```
void FRemoteControlProtocolMIDIEditorModule::ShutdownModule()
```

AST · строки 25–33

```
27 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
29   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
30   Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout(FRemoteControlMIDIDevice::StaticStruct()->GetFName())
31   Вызывает PropertyEditorModule.NotifyCustomizationModuleChanged()
```

<a id="sym-899636"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/Private/RemoteControlProtocolMIDIEditorModule.cpp, строка 39 · prototype

```
IMPLEMENT_MODULE(FRemoteControlProtocolMIDIEditorModule,RemoteControlProtocolMIDIEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-899637"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSC.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogRemoteControlOSC,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-899638"></a>

## FRemoteControlOSCProtocolEntity::IsSame

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSC.cpp, строка 31 · function

```
bool FRemoteControlOSCProtocolEntity::IsSame(const FRemoteControlProtocolEntity * InOther)
```

AST · строки 31–39

```
33 Если (const FRemoteControlOSCProtocolEntity* Other = static_cast<const FRemoteControlOSCProtocolEntity*>(InOther))
35   Возвращает PathName == Other->PathName
38 Возвращает false
```

<a id="sym-899639"></a>

## FRemoteControlOSCProtocolEntity::RegisterProperties

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSC.cpp, строка 43 · function

```
void FRemoteControlOSCProtocolEntity::RegisterProperties()
```

Передаёт управление EXPOSE_PROTOCOL_PROPERTY с аргументами RemoteControlOSCProtocolColumns::Address, FRemoteControlOSCProtocolEntity, PathName. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает EXPOSE_PROTOCOL_PROPERTY(RemoteControlOSCProtocolColumns::Address, FRemoteControlOSCProtocolEntity, PathName)
```

<a id="sym-899640"></a>

## FRemoteControlProtocolOSC::Bind

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSC.cpp, строка 50 · function

```
void FRemoteControlProtocolOSC::Bind(FRemoteControlProtocolEntityPtr InRemoteControlProtocolEntityPtr)
```

AST с фрагментами · строки 50–66

```
52 Если (!ensure(InRemoteControlProtocolEntityPtr.IsValid()))
54   Завершает вызов без значения
57 Если (FRemoteControlOSCProtocolEntity* OSCProtocolEntity = InRemoteControlProtocolEntityPtr->Cast<FRemoteControlOSCProtocolEntity>())
59   Объявляет — TArray<FRemoteControlProtocolEntityWeakPtr>& BindingsEntitiesPtr = Bindings.FindOrAdd(OSCProtocolEntity->PathName);
60   Вызывает BindingsEntitiesPtr.Add(MoveTemp(InRemoteControlProtocolEntityPtr))
62 Иначе
64   Вызывает UE_LOGF(LogRemoteControlOSC, Warning, "Invalid Remote Control Protocol Entity.")
```

<a id="sym-899641"></a>

## FRemoteControlProtocolOSC::Unbind

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSC.cpp, строка 68 · function

```
void FRemoteControlProtocolOSC::Unbind(FRemoteControlProtocolEntityPtr InRemoteControlProtocolEntityPtr)
```

AST с фрагментами · строки 68–86

```
70 Если (!ensure(InRemoteControlProtocolEntityPtr.IsValid()))
72   Завершает вызов без значения
75 Если (FRemoteControlOSCProtocolEntity* OSCProtocolEntity = InRemoteControlProtocolEntityPtr->Cast<FRemoteControlOSCProtocolEntity>())
77   Перебор — for (TPair<FName, TArray<FRemoteControlProtocolEntityWeakPtr>>& BindingsPair : Bindings)
79     Вызывает BindingsPair.Value.RemoveAllSwap(CreateProtocolComparator(OSCProtocolEntity->GetPropertyId()))
82 Иначе
84   Вызывает UE_LOGF(LogRemoteControlOSC, Warning, "Invalid Remote Control Protocol Entity.")
```

<a id="sym-899642"></a>

## FRemoteControlProtocolOSC::OSCReceivedMessageEvent

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSC.cpp, строка 88 · function

```
void FRemoteControlProtocolOSC::OSCReceivedMessageEvent(const FOSCMessage & Message,const FString & IPAddress,uint16 Port)
```

AST · строки 88–139

```
90 Объявляет — const FOSCAddress& Address = Message.GetAddress();
92 Ветка препроцессора — #if WITH_EDITOR
93   Вызывает ProcessAutoBinding(Address)
96 Объявляет — TArray<float> FloatValues;
97 Вызывает UOSCManager::GetAllFloats(Message, FloatValues)
99 Ветка препроцессора — #if WITH_EDITOR
101   Вызывает FRemoteControlLogger::Get().Log(ProtocolName, [&IPAddress, &Address, &FloatValues] { FString FloatValuesString; for (int32 FloatValueIndex = 0; FloatValueIndex < FloatValues.Num(); ++FloatValueIndex) { const FString FloatValueString = FString::SanitizeFloat(FloatValues[FloatValueIndex]); if (FloatValueIndex == 0) { FloatValuesString += FloatValueString; } else { FloatValuesString += TEXT(", ") + FloatValueString; } } return FText::Format( LOCTEXT("OSCEventLog", "IPAddress {0}, FullPath {1}, FloatValues {2}"), FText::FromString(IPAddress), FText::FromString(Address.GetFullPath()), FText::FromString(FloatValuesString)); })
123 Объявляет — const TArray<FRemoteControlProtocolEntityWeakPtr>* ProtocolEntityArrayPtr = Bindings.Find(*Address.GetFullPath());
124 Если (ProtocolEntityArrayPtr == nullptr)
126   Завершает вызов без значения
129 Перебор — for (const float FloatValue : FloatValues)
131   Перебор — for (const FRemoteControlProtocolEntityWeakPtr& BindingPtr : *ProtocolEntityArrayPtr)
133     Если (const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> ProtocolEntityPtr = BindingPtr.Pin())
135       Вызывает QueueValue(ProtocolEntityPtr, FloatValue)
```

<a id="sym-899643"></a>

## FRemoteControlProtocolOSC::OSCReceivedMessageEvent::__anon9c0d53180102

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSC.cpp, строка 102 · function

```
FRemoteControlProtocolOSC::OSCReceivedMessageEvent::__anon9c0d53180102
```

Лямбда AST · строки 102–120

```
101 Захват лямбды — [&IPAddress, &Address, &FloatValues]
103 Объявляет — FString FloatValuesString;
104 Цикл — for (int32 FloatValueIndex = 0; FloatValueIndex < FloatValues.Num(); ++FloatValueIndex)
106   Объявляет — const FString FloatValueString = FString::SanitizeFloat(FloatValues[FloatValueIndex]);
107   Если (FloatValueIndex == 0)
109     Обновляет FloatValuesString операцией += с FloatValueString
111   Иначе
113     Обновляет FloatValuesString операцией += с TEXT(", ") + FloatValueString
117 Возвращает FText::Format( LOCTEXT("OSCEventLog", "IPAddress {0}, FullPath {1}, FloatValues {2}"), FText::FromString(IPAddress), FText::FromString(Address.GetFullPath()), FText::FromString(FloatValuesString))
```

<a id="sym-899644"></a>

## FRemoteControlProtocolOSC::ProcessAutoBinding

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSC.cpp, строка 142 · function

```
void FRemoteControlProtocolOSC::ProcessAutoBinding(const FOSCAddress & InAddress)
```

AST · строки 142–172

```
145 Если (!GIsEditor)
147   Завершает вызов без значения
150 Объявляет — IRemoteControlProtocolWidgetsModule& RCWidgetsModule = IRemoteControlProtocolWidgetsModule::Get();
151 Объявляет — const TSharedPtr<IRCProtocolBindingList> RCProtocolBindingList = RCWidgetsModule.GetProtocolBindingList();
152 Если (RCProtocolBindingList.IsValid())
154   Перебор — for (const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>>& ProtocolEntityPtr : RCProtocolBindingList->GetAwaitingProtocolEntities())
156     Если (ProtocolEntityPtr.IsValid())
158       Если ((*ProtocolEntityPtr)->GetBindingStatus() == ERCBindingStatus::Awaiting)
160         Вызывает Unbind(ProtocolEntityPtr)
162         Если (FRemoteControlOSCProtocolEntity* OSCProtocolEntity = ProtocolEntityPtr->Cast<FRemoteControlOSCProtocolEntity>())
164           Записывает в OSCProtocolEntity->PathName значение *InAddress.GetFullPath()
167         Вызывает Bind(ProtocolEntityPtr)
```

<a id="sym-899645"></a>

## FRemoteControlProtocolOSC::RegisterColumns

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSC.cpp, строка 174 · function

```
void FRemoteControlProtocolOSC::RegisterColumns()
```

AST · строки 174–181

```
176 Вызывает FRemoteControlProtocol::RegisterColumns()
178 Вызывает REGISTER_COLUMN(RemoteControlOSCProtocolColumns::Address , LOCTEXT("RCPresetAddressColumnHeader", "Address") , ProtocolColumnConstants::ColumnSizeMedium)
```

<a id="sym-899646"></a>

## FRemoteControlProtocolOSC::UnbindAll

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSC.cpp, строка 185 · function

```
void FRemoteControlProtocolOSC::UnbindAll()
```

Передаёт управление Bindings.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает Bindings.Empty()
```

<a id="sym-899647"></a>

## FRemoteControlOSCProtocolEntity::GetRangePropertyName

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSC.h, строка 23 · function

```
FName FRemoteControlOSCProtocolEntity::GetRangePropertyName() const
```

AST · строки 23–23

```
23 Возвращает NAME_FloatProperty
```

<a id="sym-899648"></a>

## FRemoteControlOSCProtocolEntity::IsSame

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSC.h, строка 38 · prototype

```
bool FRemoteControlOSCProtocolEntity::IsSame(const FRemoteControlProtocolEntity * InOther)
```

[Разбор связанной реализации](symbols-0900.md#sym-899638)

Комментарий исходника

```
Checks if this entity has the same values as the Other.
Used to check for duplicate inputs.
```

<a id="sym-899649"></a>

## FRemoteControlOSCProtocolEntity::RegisterProperties

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSC.h, строка 43 · prototype

```
void FRemoteControlOSCProtocolEntity::RegisterProperties()
```

[Разбор связанной реализации](symbols-0900.md#sym-899639)

Комментарий исходника

```
Register(s) all the widgets of this protocol entity.
```

<a id="sym-899650"></a>

## FRemoteControlProtocolOSC::FRemoteControlProtocolOSC

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSC.h, строка 54 · function

```
FRemoteControlProtocolOSC::FRemoteControlProtocolOSC()
```

AST · строки 54–56

```
55 Инициализирует — : FRemoteControlProtocol(ProtocolName)
56 Пустое тело функции.
```

<a id="sym-899651"></a>

## FRemoteControlProtocolOSC::Bind

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSC.h, строка 59 · prototype

```
void FRemoteControlProtocolOSC::Bind(FRemoteControlProtocolEntityPtr InRemoteControlProtocolEntityPtr)
```

[Разбор связанной реализации](symbols-0900.md#sym-899640)

Комментарий исходника

```
~ Begin IRemoteControlProtocol interface
```

<a id="sym-899652"></a>

## FRemoteControlProtocolOSC::Unbind

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSC.h, строка 60 · prototype

```
void FRemoteControlProtocolOSC::Unbind(FRemoteControlProtocolEntityPtr InRemoteControlProtocolEntityPtr)
```

[Разбор связанной реализации](symbols-0900.md#sym-899641)

<a id="sym-899653"></a>

## FRemoteControlProtocolOSC::UnbindAll

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSC.h, строка 61 · prototype

```
void FRemoteControlProtocolOSC::UnbindAll()
```

[Разбор связанной реализации](symbols-0900.md#sym-899646)

<a id="sym-899654"></a>

## FRemoteControlProtocolOSC::GetProtocolScriptStruct

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSC.h, строка 62 · function

```
UScriptStruct * FRemoteControlProtocolOSC::GetProtocolScriptStruct() const
```

Возвращает результат FRemoteControlOSCProtocolEntity::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает FRemoteControlOSCProtocolEntity::StaticStruct()
```

<a id="sym-899655"></a>

## FRemoteControlProtocolOSC::OSCReceivedMessageEvent

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSC.h, строка 66 · prototype

```
void FRemoteControlProtocolOSC::OSCReceivedMessageEvent(const FOSCMessage & Message,const FString & IPAddress,uint16 Port)
```

[Разбор связанной реализации](symbols-0900.md#sym-899642)

Комментарий исходника

```
Receive OSC server message handler
```

<a id="sym-899656"></a>

## FRemoteControlProtocolOSC::ProcessAutoBinding

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSC.h, строка 73 · prototype

```
void FRemoteControlProtocolOSC::ProcessAutoBinding(const FOSCAddress & InAddress)
```

[Разбор связанной реализации](symbols-0900.md#sym-899644)

Комментарий исходника

```
Process the AutoBinding to the Remote Control Entity
@param InAddress	OSC address structure
```

<a id="sym-899657"></a>

## FRemoteControlProtocolOSC::RegisterColumns

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSC.h, строка 78 · prototype

```
void FRemoteControlProtocolOSC::RegisterColumns()
```

[Разбор связанной реализации](symbols-0900.md#sym-899645)

Комментарий исходника

```
Populates protocol specific columns.
```

<a id="sym-899658"></a>

## FRemoteControlProtocolOSCModule::StartupModule

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSCModule.cpp, строка 21 · prototype

```
void FRemoteControlProtocolOSCModule::StartupModule()
```

[Разбор связанной реализации](symbols-0900.md#sym-899660)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-899659"></a>

## FRemoteControlProtocolOSCModule::ShutdownModule

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSCModule.cpp, строка 22 · prototype

```
void FRemoteControlProtocolOSCModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0900.md#sym-899661)

<a id="sym-899660"></a>

## FRemoteControlProtocolOSCModule::StartupModule

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSCModule.cpp, строка 26 · function

```
void FRemoteControlProtocolOSCModule::StartupModule()
```

AST · строки 26–53

```
28 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("OSC"))
30 Ветка препроцессора — #if WITH_EDITOR
31   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
34   Если (SettingsModule != nullptr)
36     Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "Remote Control OSC Protocol", LOCTEXT("ProjectSettings_Label", "Remote Control OSC Protocol"), LOCTEXT("ProjectSettings_Description", "Configure OSC remote control plugin global settings"), GetMutableDefault<URemoteControlProtocolOSCSettings>() )
44 Объявляет — const IRemoteControlProtocolModule& RemoteControlProtocolModule = IRemoteControlProtocolModule::Get();
45 Если (!RemoteControlProtocolModule.IsRCProtocolsDisable())
47   Вызывает IRemoteControlProtocolModule::Get().AddProtocol(FRemoteControlProtocolOSC::ProtocolName, MakeShared<FRemoteControlProtocolOSC>())
50   Объявляет — URemoteControlProtocolOSCSettings* OSCSettings = GetMutableDefault<URemoteControlProtocolOSCSettings>();
51   Вызывает OSCSettings->InitOSCServers()
```

<a id="sym-899661"></a>

## FRemoteControlProtocolOSCModule::ShutdownModule

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSCModule.cpp, строка 55 · function

```
void FRemoteControlProtocolOSCModule::ShutdownModule()
```

AST · строки 55–65

```
57 Ветка препроцессора — #if WITH_EDITOR
59   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
60   Если (SettingsModule)
62     Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "Remote Control OSC Protocol")
```

<a id="sym-899662"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSCModule.cpp, строка 69 · prototype

```
IMPLEMENT_MODULE(FRemoteControlProtocolOSCModule,RemoteControlProtocolOSC)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-899663"></a>

## FRemoteControlOSCServerSettings::InitOSCServer

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSCSettings.cpp, строка 12 · function

```
void FRemoteControlOSCServerSettings::InitOSCServer()
```

AST · строки 12–34

```
14 Объявляет — FIPv4Endpoint OSCServerEndpoint;
16 Если (FIPv4Endpoint::Parse(ServerAddress, OSCServerEndpoint))
18   Объявляет — const FString ServerName = FString::Printf(TEXT("FRemoteControlProtocolOSC_Server_%s"), *ServerAddress);
19   Объявляет — const bool bMulticastLoopback = OSCServerEndpoint.Address.IsMulticastAddress();
20   Объявляет — constexpr bool bStartListening = true;
21   Записывает в OSCServer значение TStrongObjectPtr<UOSCServer>(UOSCManager::CreateOSCServer(OSCServerEndpoint.Address.ToString(), OSCServerEndpoint.Port, bMulticastLoopback, bStartListening, ServerName, GetTransientPackage()))
22   Если (OSCServer.IsValid())
24     Ветка препроцессора — #if WITH_EDITOR
25       Вызывает OSCServer->SetTickInEditor(true)
28     Объявляет — TSharedPtr<FRemoteControlProtocolOSC> ControlProtocolOSC = StaticCastSharedPtr<FRemoteControlProtocolOSC>(IRemoteControlProtocolModule::Get().GetProtocolByName(FRemoteControlProtocolOSC::ProtocolName));
29     Вызывает check(ControlProtocolOSC.IsValid())
31     Вызывает OSCServer->OnOscMessageReceivedNative.AddSP(ControlProtocolOSC.Get(), &FRemoteControlProtocolOSC::OSCReceivedMessageEvent)
```

<a id="sym-899664"></a>

## URemoteControlProtocolOSCSettings::InitOSCServers

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSCSettings.cpp, строка 36 · function

```
void URemoteControlProtocolOSCSettings::InitOSCServers()
```

AST · строки 36–42

```
38 Перебор — for (FRemoteControlOSCServerSettings& ServerSettings : ServersSettings)
40   Вызывает ServerSettings.InitOSCServer()
```

<a id="sym-899665"></a>

## URemoteControlProtocolOSCSettings::PostEditChangeProperty

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSCSettings.cpp, строка 45 · function

```
void URemoteControlProtocolOSCSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 45–52

```
47 Если (PropertyChangedEvent.MemberProperty->GetFName() != PropertyChangedEvent.Property->GetFName() && PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(URemoteControlProtocolOSCSettings, ServersSettings))
50   Вызывает InitOSCServers()
```

<a id="sym-899666"></a>

## FRemoteControlOSCServerSettings::InitOSCServer

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSCSettings.h, строка 23 · prototype

```
void FRemoteControlOSCServerSettings::InitOSCServer()
```

[Разбор связанной реализации](symbols-0900.md#sym-899663)

Комментарий исходника

```
Initialize OSC servers from ip address and port
```

<a id="sym-899667"></a>

## URemoteControlProtocolOSCSettings::InitOSCServers

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSCSettings.h, строка 48 · prototype

```
void URemoteControlProtocolOSCSettings::InitOSCServers()
```

[Разбор связанной реализации](symbols-0900.md#sym-899664)

Комментарий исходника

```
Initialize all servers from settings at OSCServers map
```

<a id="sym-899668"></a>

## URemoteControlProtocolOSCSettings::PostEditChangeProperty

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/Private/RemoteControlProtocolOSCSettings.h, строка 52 · prototype

```
void URemoteControlProtocolOSCSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0900.md#sym-899665)

<a id="sym-899669"></a>

## RCWebInterface::IsWebInterfaceEnabled

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterface.cpp, строка 29 · function

```
bool RCWebInterface::IsWebInterfaceEnabled()
```

AST · строки 29–41

```
31 Объявляет — const bool bIsBuildMachine = FPlatformMisc::GetEnvironmentVariable(TEXT("IsBuildMachine")) == TEXT("1");
33 Объявляет — bool bIsEditor = false;
35 Ветка препроцессора — #if WITH_EDITOR
36   Записывает в bIsEditor значение GIsEditor
40 Возвращает (!bIsBuildMachine && !IsRunningCommandlet() && bIsEditor) || FParse::Param(FCommandLine::Get(), TEXT("RCWebInterfaceEnable"))
```

<a id="sym-899670"></a>

## FRemoteControlWebInterfaceModule::StartupModule

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterface.cpp, строка 44 · function

```
void FRemoteControlWebInterfaceModule::StartupModule()
```

AST · строки 44–86

```
46 Записывает в WebApp значение MakeShared<FRemoteControlWebInterfaceProcess>()
48 Если (!RCWebInterface::IsWebInterfaceEnabled())
50   Вызывает UE_LOGF(LogRemoteControlWebInterface, Display, "Remote Control Web Interface is disabled by default when running outside the editor. Use the -RCWebInterfaceEnable flag when launching in order to use it.")
51   Завершает вызов без значения
54 Если (CVarRCWebInterfaceAutoStart.GetValueOnGameThread() == 0)
56   Вызывает UE_LOGF(LogRemoteControlWebInterface, Display, "Remote Control Web Interface did not launch WebApp because CVar RCWebInterface.AutoStart is set to 0")
57   Завершает вызов без значения
60 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddLambda([WebAppWeak = WebApp.ToWeakPtr()]() { const TSharedPtr<FRemoteControlWebInterfaceProcess> WebApp = WebAppWeak.Pin(); if (WebApp.IsValid() && GetDefault<URemoteControlSettings>()->bAutoStartWebSocketServer) { WebApp->Start(); } })
69 Если (IWebRemoteControlModule* WebRemoteControlModule = FModuleManager::GetModulePtr<IWebRemoteControlModule>("WebRemoteControl"))
71   Записывает в WebSocketServerStartedDelegate значение WebRemoteControlModule->OnWebSocketServerStarted().AddLambda([this](uint32) { WebApp->Shutdown(); WebApp->Start(); })
78 Ветка препроцессора — #if WITH_EDITOR
79   Вызывает GetMutableDefault<URemoteControlSettings>()->OnSettingChanged().AddRaw(this, &FRemoteControlWebInterfaceModule::OnSettingsModified)
81   Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda([this]() { Customizations = MakePimpl<FRCWebInterfaceCustomizations>(WebApp); })
```

<a id="sym-899671"></a>

## FRemoteControlWebInterfaceModule::StartupModule::__anon23f9fd880102

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterface.cpp, строка 61 · function

```
FRemoteControlWebInterfaceModule::StartupModule::__anon23f9fd880102()
```

Лямбда AST · строки 61–67

```
60 Захват лямбды — [WebAppWeak = WebApp.ToWeakPtr()]
62 Объявляет — const TSharedPtr<FRemoteControlWebInterfaceProcess> WebApp = WebAppWeak.Pin();
63 Если (WebApp.IsValid() && GetDefault<URemoteControlSettings>()->bAutoStartWebSocketServer)
65   Вызывает WebApp->Start()
```

<a id="sym-899672"></a>

## FRemoteControlWebInterfaceModule::StartupModule::__anon23f9fd880202

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterface.cpp, строка 72 · function

```
FRemoteControlWebInterfaceModule::StartupModule::__anon23f9fd880202(uint32)
```

Лямбда AST · строки 72–75

```
71 Захват лямбды — [this]
73 Вызывает WebApp->Shutdown()
74 Вызывает WebApp->Start()
```

<a id="sym-899673"></a>

## FRemoteControlWebInterfaceModule::StartupModule::__anon23f9fd880302

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterface.cpp, строка 82 · function

```
FRemoteControlWebInterfaceModule::StartupModule::__anon23f9fd880302()
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [this]
83 Записывает в Customizations значение MakePimpl<FRCWebInterfaceCustomizations>(WebApp)
```

<a id="sym-899674"></a>

## FRemoteControlWebInterfaceModule::ShutdownModule

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterface.cpp, строка 88 · function

```
void FRemoteControlWebInterfaceModule::ShutdownModule()
```

AST · строки 88–109

```
90 Если (WebApp.IsValid())
92   Вызывает WebApp->Shutdown()
95 Вызывает WebApp.Reset()
96 Вызывает Customizations.Reset()
98 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.RemoveAll(this)
100 Ветка препроцессора — #if WITH_EDITOR
101   Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
104 Если (IWebRemoteControlModule* WebRemoteControlModule = FModuleManager::GetModulePtr<IWebRemoteControlModule>("WebRemoteControl"))
106   Вызывает WebRemoteControlModule->OnWebSocketServerStarted().Remove(WebSocketServerStartedDelegate)
107   Вызывает WebSocketServerStartedDelegate.Reset()
```

<a id="sym-899675"></a>

## FRemoteControlWebInterfaceModule::Exec

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterface.cpp, строка 111 · function

```
bool FRemoteControlWebInterfaceModule::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 111–154

```
113 Если (!FParse::Command(&Cmd, TEXT("RCWebInterface")))
115   Возвращает false
118 Объявляет — FRemoteControlWebInterfaceModule& RCWebInf = FRemoteControlWebInterfaceModule::Get();
119 Объявляет — const FRemoteControlWebInterfaceProcess::EStatus WebAppStatus = RCWebInf.WebApp->GetStatus();
121 Объявляет — const bool bIsCurrentlyRunning = ( WebAppStatus == FRemoteControlWebInterfaceProcess::EStatus::Running || WebAppStatus == FRemoteControlWebInterfaceProcess::EStatus::Launching );
126 Если (FParse::Command(&Cmd, TEXT("Start")))
128   Если (!bIsCurrentlyRunning)
130     Вызывает Ar.Log(TEXT("RCWebInterface: Starting WebApp"))
132     Вызывает RCWebInf.WebApp->Start()
134   Иначе
136     Вызывает Ar.Log(TEXT("RCWebInterface: WebApp was already running"))
139 Иначе
139   Если (FParse::Command(&Cmd, TEXT("Stop")))
141     Вызывает Ar.Log(TEXT("RCWebInterface: Stopping WebApp"))
143     Вызывает RCWebInf.WebApp->Shutdown()
145   Иначе
145     Если (FParse::Command(&Cmd, TEXT("Restart")))
147       Вызывает Ar.Log(TEXT("RCWebInterface: Restarting WebApp"))
149       Вызывает RCWebInf.WebApp->Shutdown()
150       Вызывает RCWebInf.WebApp->Start()
153 Возвращает true
```

<a id="sym-899676"></a>

## FRemoteControlWebInterfaceModule::OnSettingsModified

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterface.cpp, строка 156 · function

```
void FRemoteControlWebInterfaceModule::OnSettingsModified(UObject * Settings,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 156–177

```
158 Объявляет — FName PropertyName = PropertyChangedEvent.GetPropertyName();
160 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
162   Если (PropertyName == GET_MEMBER_NAME_CHECKED(URemoteControlSettings, RemoteControlWebInterfacePort) || PropertyName == GET_MEMBER_NAME_CHECKED(URemoteControlSettings, bForceWebAppBuildAtStartup) || PropertyName == GET_MEMBER_NAME_CHECKED(URemoteControlSettings, RemoteControlWebInterfaceBindAddress))
166     Вызывает WebApp->Shutdown()
167     Вызывает WebApp->Start()
172 Если (PropertyName == GET_MEMBER_NAME_CHECKED(URemoteControlSettings, bWebAppLogRequestDuration))
174   Объявляет — const URemoteControlSettings* RCSettings = CastChecked<URemoteControlSettings>(Settings);
175   Вызывает WebApp->SetExternalLoggerEnabled(RCSettings->bWebAppLogRequestDuration)
```

<a id="sym-899677"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterface.cpp, строка 181 · prototype

```
DEFINE_LOG_CATEGORY(LogRemoteControlWebInterface)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-899678"></a>

## RCWebInterface::GetSupportedWidgets

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 42 · function

```
TArray<FString> RCWebInterface::GetSupportedWidgets(FProperty * Property)
```

AST · строки 42–107

```
44 Если (!Property)
46   Возвращает TArray<FString>()
49 Объявляет — TArray<FString> Widgets;
50 Если (Property->IsA<FNumericProperty>() && !Property->IsA<FByteProperty>())
52   Записывает в Widgets значение { TEXT("Slider"), TEXT("Dial") }
54 Иначе
54   Если (Property->IsA<FBoolProperty>())
56     Записывает в Widgets значение { TEXT("Toggle") }
58   Иначе
58     Если (Property->IsA<FTextProperty>() || Property->IsA<FNameProperty>() || Property->IsA<FStrProperty>())
60       Записывает в Widgets значение { TEXT("Text") }
62     Иначе
62       Если (Property->IsA<FByteProperty>())
64         Объявляет — FByteProperty* ByteProperty = CastField<FByteProperty>(Property);
65         Если (ByteProperty->IsEnum())
67           Записывает в Widgets значение { TEXT("Dropdown") }
69         Иначе
71           Записывает в Widgets значение { TEXT("Slider"), TEXT("Dial") }
74       Иначе
74         Если (Property->IsA<FEnumProperty>())
76           Записывает в Widgets значение { TEXT("Dropdown") }
78         Иначе
78           Если (Property->IsA<FStructProperty>())
80             Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Property);
81             Если (UStruct* Struct = StructProperty->Struct)
83               Если (Struct->IsChildOf(TBaseStructure<FVector>::Get()))
85                 Записывает в Widgets значение { TEXT("Vector"), TEXT("Joystick"), TEXT("Sliders"), TEXT("Dials") }
87               Иначе
87                 Если (Struct->IsChildOf(TBaseStructure<FVector2D>::Get()))
89                   Записывает в Widgets значение { TEXT("Vector"), TEXT("Joystick"), TEXT("Sliders"), TEXT("Dials") }
91                 Иначе
91                   Если (Struct->IsChildOf(TBaseStructure<FRotator>::Get()))
93                     Записывает в Widgets значение { TEXT("Vector"), TEXT("Sliders"), TEXT("Dials") }
95                   Иначе
95                     Если (Struct->IsChildOf(TBaseStructure<FVector4>::Get()) || Struct->IsChildOf(TBaseStructure<FColor>::Get()) || Struct->IsChildOf(TBaseStructure<FLinearColor>::Get()))
97                       Записывает в Widgets значение { TEXT("Color Picker"), TEXT("Mini Color Picker") }
101           Иначе
101             Если (Property->IsA<FObjectPropertyBase>())
103               Записывает в Widgets значение { TEXT("Asset") }
106 Возвращает Widgets
```

<a id="sym-899679"></a>

## RCWebInterface::GetDefaultWidget

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 109 · function

```
FString RCWebInterface::GetDefaultWidget(FProperty * Property)
```

AST · строки 109–119

```
111 Объявляет — FString Widget;
112 Объявляет — TArray<FString> SupportedWidgets = GetSupportedWidgets(Property);
113 Если (SupportedWidgets.Num())
115   Записывает в Widget значение SupportedWidgets[0]
118 Возвращает Widget
```

<a id="sym-899680"></a>

## RCWebInterface::GetDefaultWidget

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 121 · function

```
FString RCWebInterface::GetDefaultWidget(URemoteControlPreset * Preset,const FGuid & Id)
```

AST · строки 121–140

```
123 Объявляет — FString Widget;
124 Если (const UScriptStruct* EntityStruct = Preset->GetExposedEntityType(Id))
126   Если (EntityStruct->IsChildOf(FRemoteControlProperty::StaticStruct()))
128     Если (TSharedPtr<FRemoteControlProperty> Property = Preset->GetExposedEntity<FRemoteControlProperty>(Id).Pin())
130       Записывает в Widget значение RCWebInterface::GetDefaultWidget(Property->GetProperty())
133   Иначе
133     Если (EntityStruct->IsChildOf(FRemoteControlFunction::StaticStruct()))
135       Записывает в Widget значение TEXT("Button")
139 Возвращает Widget
```

<a id="sym-899681"></a>

## RCWebInterface::GetSupportedWidgets

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 142 · function

```
TArray<FString> RCWebInterface::GetSupportedWidgets(URemoteControlPreset * Preset,const FGuid & Id)
```

AST · строки 142–161

```
144 Объявляет — TArray<FString> Widgets;
145 Если (const UScriptStruct* EntityStruct = Preset->GetExposedEntityType(Id))
147   Если (EntityStruct->IsChildOf(FRemoteControlProperty::StaticStruct()))
149     Если (TSharedPtr<FRemoteControlProperty> Property = Preset->GetExposedEntity<FRemoteControlProperty>(Id).Pin())
151       Записывает в Widgets значение GetSupportedWidgets(Property->GetProperty())
154   Иначе
154     Если (EntityStruct->IsChildOf(FRemoteControlFunction::StaticStruct()))
156       Записывает в Widgets значение { TEXT("Button") }
160 Возвращает Widgets
```

<a id="sym-899682"></a>

## FRCWebInterfaceCustomizations::FRCWebInterfaceCustomizations

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 164 · function

```
FRCWebInterfaceCustomizations::FRCWebInterfaceCustomizations(TSharedPtr<FRemoteControlWebInterfaceProcess> Process)
```

AST · строки 164–170

```
166 Записывает в WebApp значение MoveTemp(Process)
167 Вызывает RegisterPanelExtension()
168 Вызывает RegisterExposedEntityCallback()
169 Вызывает RegisterPanelMetadataCustomization()
```

<a id="sym-899683"></a>

## FRCWebInterfaceCustomizations::~FRCWebInterfaceCustomizations

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 172 · function

```
FRCWebInterfaceCustomizations::~FRCWebInterfaceCustomizations()
```

AST · строки 172–177

```
174 Вызывает UnregisterPanelMetadataCustomization()
175 Вызывает UnregisterExposedEntityCallback()
176 Вызывает UnregisterPanelExtension()
```

<a id="sym-899684"></a>

## FRCWebInterfaceCustomizations::RegisterPanelExtension

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 179 · function

```
void FRCWebInterfaceCustomizations::RegisterPanelExtension()
```

AST · строки 179–185

```
181 Если (IRemoteControlUIModule* RemoteControlUI = FModuleManager::GetModulePtr<IRemoteControlUIModule>("RemoteControlUI"))
183   Вызывает RemoteControlUI->GetExtensionGenerators().AddRaw(this, &FRCWebInterfaceCustomizations::GeneratePanelExtensions)
```

<a id="sym-899685"></a>

## FRCWebInterfaceCustomizations::UnregisterPanelExtension

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 187 · function

```
void FRCWebInterfaceCustomizations::UnregisterPanelExtension()
```

AST · строки 187–193

```
189 Если (IRemoteControlUIModule* RemoteControlUI = FModuleManager::GetModulePtr<IRemoteControlUIModule>("RemoteControlUI"))
191   Вызывает RemoteControlUI->GetExtensionGenerators().RemoveAll(this)
```

<a id="sym-899686"></a>

## FRCWebInterfaceCustomizations::GeneratePanelExtensions

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 195 · function

```
void FRCWebInterfaceCustomizations::GeneratePanelExtensions(TArray<TSharedRef<SWidget>> & OutExtensions)
```

AST · строки 195–307

```
197 Объявляет — auto GetDetailWidgetIndex = [this]() { if (WebApp->GetStatus() == FRemoteControlWebInterfaceProcess::EStatus::Launching) { return 0; } else { return 1; } };
209 Объявляет — TSharedPtr<SWidget> Throbber;
211 Вызывает OutExtensions.Add( SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton") .ToolTipText(LOCTEXT("AppPassphraseDisabled", "Warning: Passphrase is disabled!")) .Visibility_Lambda([]() { const URemoteControlSettings* RCSettings = GetDefault<URemoteControlSettings>(); bool bShouldWarn = RCSettings->bShowPassphraseDisabledWarning && !RCSettings->bEnforcePassphraseForRemoteClients; return bShouldWarn ? EVisibility::Visible : EVisibility::Collapsed; }) .OnClicked_Lambda([]() { URemoteControlSettings* RCSettings = GetMutableDefault<URemoteControlSettings>(); RCSettings->bShowPassphraseDisabledWarning = false; RCSettings->SaveConfig(); return FReply::Handled(); }) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NormalText.Important") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(FEditorFontGlyphs::Exclamation_Triangle) ] )
237 Вызывает OutExtensions.Add( SNew(SWidgetSwitcher) .WidgetIndex_Lambda(GetDetailWidgetIndex) + SWidgetSwitcher::Slot() [ SAssignNew(Throbber, SCircularThrobber) .Radius(10.f) ] + SWidgetSwitcher::Slot() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton") .ToolTipText_Lambda([this]() { switch (WebApp->GetStatus()) { case FRemoteControlWebInterfaceProcess::EStatus::Error: return LOCTEXT("AppErrorTooltip", "An error occurred when launching the web app.\r\nClick to change the Web App's settings."); case FRemoteControlWebInterfaceProcess::EStatus::Running: return LOCTEXT("AppRunningTooltip", "Open the web app in a web browser."); case FRemoteControlWebInterfaceProcess::EStatus::Stopped: return LOCTEXT("AppStoppedTooltip", "The web app is not currently running.\r\nClick to change the Web App's settings."); default: return FText(); } }) .OnClicked_Raw(this, &FRCWebInterfaceCustomizations::OpenWebApp) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.f, 2.f, 4.f, 2.f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NormalText.Important") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.14")) .Text_Lambda([this]() { switch (WebApp->GetStatus()) { case FRemoteControlWebInterfaceProcess::EStatus::Error: return FEditorFontGlyphs::Exclamation_Triangle; case FRemoteControlWebInterfaceProcess::EStatus::Running: return FEditorFontGlyphs::External_Link; case FRemoteControlWebInterfaceProcess::EStatus::Stopped: return FEditorFontGlyphs::Exclamation_Triangle; default: return FEditorFontGlyphs::Exclamation_Triangle; } }) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(1.f) .Padding(4.f, 2.f, 0.f, 2.f) [ SNew(STextBlock) .Text_Lambda([this]() { switch (WebApp->GetStatus()) { case FRemoteControlWebInterfaceProcess::EStatus::Error: return LOCTEXT("ErrorText", "Error"); case FRemoteControlWebInterfaceProcess::EStatus::Running: return LOCTEXT("RunningText", "Web App"); case FRemoteControlWebInterfaceProcess::EStatus::Stopped: return LOCTEXT("StoppedText", "Stopped"); default: return LOCTEXT("UnknownErrorText", "Unknown Error"); } }) ] ] ] )
306 Вызывает Throbber->SetToolTipText(LOCTEXT("AppLaunchingTooltip", "The web app is in the process of launching."))
```

<a id="sym-899687"></a>

## FRCWebInterfaceCustomizations::GeneratePanelExtensions::__anonc50ad9f40102

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 198 · function

```
FRCWebInterfaceCustomizations::GeneratePanelExtensions::__anonc50ad9f40102()
```

Лямбда AST · строки 198–207

```
197 Захват лямбды — [this]
199 Если (WebApp->GetStatus() == FRemoteControlWebInterfaceProcess::EStatus::Launching)
201   Возвращает 0
203 Иначе
205   Возвращает 1
```

<a id="sym-899688"></a>

## FRCWebInterfaceCustomizations::GeneratePanelExtensions::__anonc50ad9f40202

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 216 · function

```
FRCWebInterfaceCustomizations::GeneratePanelExtensions::__anonc50ad9f40202()
```

Лямбда AST · строки 216–220

```
215 Захват лямбды — []
217 Объявляет — const URemoteControlSettings* RCSettings = GetDefault<URemoteControlSettings>();
218 Объявляет — bool bShouldWarn = RCSettings->bShowPassphraseDisabledWarning && !RCSettings->bEnforcePassphraseForRemoteClients;
219 Возвращает bShouldWarn ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-899689"></a>

## FRCWebInterfaceCustomizations::GeneratePanelExtensions::__anonc50ad9f40302

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 222 · function

```
FRCWebInterfaceCustomizations::GeneratePanelExtensions::__anonc50ad9f40302()
```

Лямбда AST · строки 222–228

```
221 Захват лямбды — []
223 Объявляет — URemoteControlSettings* RCSettings = GetMutableDefault<URemoteControlSettings>();
224 Записывает в RCSettings->bShowPassphraseDisabledWarning значение false
225 Вызывает RCSettings->SaveConfig()
227 Возвращает FReply::Handled()
```

<a id="sym-899690"></a>

## FRCWebInterfaceCustomizations::GeneratePanelExtensions::__anonc50ad9f40402

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 250 · function

```
FRCWebInterfaceCustomizations::GeneratePanelExtensions::__anonc50ad9f40402()
```

Лямбда AST · строки 250–258

```
249 Захват лямбды — [this]
251 Выбор ветви — switch (WebApp->GetStatus())
253   Ветка FRemoteControlWebInterfaceProcess::EStatus::Error
253     Возвращает LOCTEXT("AppErrorTooltip", "An error occurred when launching the web app.\r\nClick to change the Web App's settings.")
254   Ветка FRemoteControlWebInterfaceProcess::EStatus::Running
254     Возвращает LOCTEXT("AppRunningTooltip", "Open the web app in a web browser.")
255   Ветка FRemoteControlWebInterfaceProcess::EStatus::Stopped
255     Возвращает LOCTEXT("AppStoppedTooltip", "The web app is not currently running.\r\nClick to change the Web App's settings.")
256   Ветка default
256     Возвращает FText()
```

<a id="sym-899691"></a>

## FRCWebInterfaceCustomizations::GeneratePanelExtensions::__anonc50ad9f40502

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 273 · function

```
FRCWebInterfaceCustomizations::GeneratePanelExtensions::__anonc50ad9f40502()
```

Лямбда AST · строки 273–281

```
272 Захват лямбды — [this]
274 Выбор ветви — switch (WebApp->GetStatus())
276   Ветка FRemoteControlWebInterfaceProcess::EStatus::Error
276     Возвращает FEditorFontGlyphs::Exclamation_Triangle
277   Ветка FRemoteControlWebInterfaceProcess::EStatus::Running
277     Возвращает FEditorFontGlyphs::External_Link
278   Ветка FRemoteControlWebInterfaceProcess::EStatus::Stopped
278     Возвращает FEditorFontGlyphs::Exclamation_Triangle
279   Ветка default
279     Возвращает FEditorFontGlyphs::Exclamation_Triangle
```

<a id="sym-899692"></a>

## FRCWebInterfaceCustomizations::GeneratePanelExtensions::__anonc50ad9f40602

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 292 · function

```
FRCWebInterfaceCustomizations::GeneratePanelExtensions::__anonc50ad9f40602()
```

Лямбда AST · строки 292–300

```
291 Захват лямбды — [this]
293 Выбор ветви — switch (WebApp->GetStatus())
295   Ветка FRemoteControlWebInterfaceProcess::EStatus::Error
295     Возвращает LOCTEXT("ErrorText", "Error")
296   Ветка FRemoteControlWebInterfaceProcess::EStatus::Running
296     Возвращает LOCTEXT("RunningText", "Web App")
297   Ветка FRemoteControlWebInterfaceProcess::EStatus::Stopped
297     Возвращает LOCTEXT("StoppedText", "Stopped")
298   Ветка default
298     Возвращает LOCTEXT("UnknownErrorText", "Unknown Error")
```

<a id="sym-899693"></a>

## FRCWebInterfaceCustomizations::OpenWebApp

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 309 · function

```
FReply FRCWebInterfaceCustomizations::OpenWebApp() const
```

AST · строки 309–334

```
311 Если (WebApp->GetStatus() == FRemoteControlWebInterfaceProcess::EStatus::Running)
313   Объявляет — const uint32 Port = GetDefault<URemoteControlSettings>()->RemoteControlWebInterfacePort;
314   Объявляет — FString ActivePreset;
315   Если (URemoteControlPreset* Preset = IRemoteControlUIModule::Get().GetActivePreset())
317     Записывает в ActivePreset значение Preset->GetPresetId().ToString()
319   Иначе
321     Вызывает ensureMsgf(false, TEXT("Active preset was invalid when the launch web app button was pressed."))
324   Объявляет — const FString Address = FString::Printf(TEXT("http://127.0.0.1:%d/?preset=%s"), Port, *ActivePreset);
326   Вызывает FPlatformProcess::LaunchURL(*Address, nullptr, nullptr)
328 Иначе
330   Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Project", "Plugins", "RemoteControlWebInterface")
333 Возвращает FReply::Handled()
```

<a id="sym-899694"></a>

## FRCWebInterfaceCustomizations::RegisterExposedEntityCallback

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 336 · function

```
void FRCWebInterfaceCustomizations::RegisterExposedEntityCallback() const
```

AST · строки 336–341

```
338 Объявляет — IRemoteControlModule& RemoteControlModule = FModuleManager::LoadModuleChecked<IRemoteControlModule>("RemoteControl");
339 Вызывает RemoteControlModule.RegisterDefaultEntityMetadata(RCWebInterface::MetadataKeyName_Widget, FEntityMetadataInitializer::CreateRaw(this, &FRCWebInterfaceCustomizations::OnInitializeWidgetMetadata))
340 Вызывает RemoteControlModule.RegisterDefaultEntityMetadata(RCWebInterface::MetadataKeyName_Description, FEntityMetadataInitializer::CreateLambda([](URemoteControlPreset* Preset, const FGuid& EntityId) { return FString(""); }))
```

<a id="sym-899695"></a>

## FRCWebInterfaceCustomizations::RegisterExposedEntityCallback::__anonc50ad9f40702

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 340 · function

```
FRCWebInterfaceCustomizations::RegisterExposedEntityCallback::__anonc50ad9f40702(URemoteControlPreset* Preset, const FGuid& EntityId)
```

Лямбда AST · строки 340–340

```
340 Захват лямбды — []
340 Возвращает FString("")
```

<a id="sym-899696"></a>

## FRCWebInterfaceCustomizations::UnregisterExposedEntityCallback

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 343 · function

```
void FRCWebInterfaceCustomizations::UnregisterExposedEntityCallback() const
```

AST · строки 343–350

```
345 Если (IRemoteControlModule* RemoteControlModule = FModuleManager::GetModulePtr<IRemoteControlModule>("RemoteControl"))
347   Вызывает RemoteControlModule->UnregisterDefaultEntityMetadata(RCWebInterface::MetadataKeyName_Widget)
348   Вызывает RemoteControlModule->UnregisterDefaultEntityMetadata(RCWebInterface::MetadataKeyName_Description)
```

<a id="sym-899697"></a>

## FRCWebInterfaceCustomizations::RegisterPanelMetadataCustomization

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 352 · function

```
void FRCWebInterfaceCustomizations::RegisterPanelMetadataCustomization()
```

AST · строки 352–359

```
354 Если (IRemoteControlUIModule* UIModule = FModuleManager::GetModulePtr<IRemoteControlUIModule>("RemoteControlUI"))
356   Вызывает UIModule->RegisterMetadataCustomization(RCWebInterface::MetadataKeyName_Widget, FOnCustomizeMetadataEntry::CreateRaw(this, &FRCWebInterfaceCustomizations::CustomizeWidgetTypeMetadata))
357   Вызывает UIModule->RegisterMetadataCustomization(RCWebInterface::MetadataKeyName_Description, FOnCustomizeMetadataEntry::CreateRaw(this, &FRCWebInterfaceCustomizations::CustomizeWidgetDescriptionMetadata))
```

<a id="sym-899698"></a>

## FRCWebInterfaceCustomizations::UnregisterPanelMetadataCustomization

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 361 · function

```
void FRCWebInterfaceCustomizations::UnregisterPanelMetadataCustomization()
```

AST · строки 361–368

```
363 Если (IRemoteControlUIModule* UIModule = FModuleManager::GetModulePtr<IRemoteControlUIModule>("RemoteControlUI"))
365   Вызывает UIModule->UnregisterMetadataCustomization(RCWebInterface::MetadataKeyName_Widget)
366   Вызывает UIModule->UnregisterMetadataCustomization(RCWebInterface::MetadataKeyName_Description)
```

<a id="sym-899699"></a>

## FRCWebInterfaceCustomizations::CustomizeWidgetTypeMetadata

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 370 · function

```
void FRCWebInterfaceCustomizations::CustomizeWidgetTypeMetadata(URemoteControlPreset * Preset,const FGuid & DisplayedEntityId,IDetailLayoutBuilder & LayoutBuilder,IDetailCategoryBuilder & CategoryBuilder)
```

AST · строки 370–422

```
372 Объявляет — const FSlateFontInfo FontInfo = LayoutBuilder.GetDetailFont();
373 Вызывает check(Preset)
375 Объявляет — TWeakPtr<FRemoteControlEntity> WeakEntity = Preset->GetExposedEntity<FRemoteControlEntity>(DisplayedEntityId);
376 Записывает в EntityBeingDisplayed значение WeakEntity
378 Объявляет — FString InitialWidgetTypeContent = EntityBeingDisplayed.IsValid() ? EntityBeingDisplayed.Pin()->GetMetadata().FindChecked(RCWebInterface::MetadataKeyName_Widget) : TEXT("");
380 Вызывает WidgetTypes.Reset()
381 Вызывает Algo::Transform(RCWebInterface::GetSupportedWidgets(Preset, DisplayedEntityId), WidgetTypes, [](const FString& InWidget) { return MakeShared<FString>(InWidget); })
383 Если (WidgetTypes.Num())
385   Объявляет — FDetailWidgetRow& WidgetTypeRow = CategoryBuilder.AddCustomRow( RCWebInterface::MetadataKey_Widget) .NameContent() [ SNew(STextBlock) .Font(FontInfo) .Text(RCWebInterface::MetadataKey_Widget) ] .ValueContent() [ SAssignNew(SearchableBox, SSearchableComboBox) .OnSelectionChanged_Raw(this, &FRCWebInterfaceCustomizations::OnWidgetSelectionChanged) .OnGenerateWidget_Lambda([](const TSharedPtr<FString>& InItem) { return SNew(STextBlock) .Text(InItem ? FText::FromString(*InItem) : FText::GetEmpty()); }) .OptionsSource(&WidgetTypes) .InitiallySelectedItem(MakeShared<FString>(MoveTemp(InitialWidgetTypeContent))) .Content() [ SNew(STextBlock) .Text_Lambda([WeakEntity]() { FText EntryText = FText::GetEmpty(); if (TSharedPtr<FRemoteControlEntity> Entity = WeakEntity.Pin()) { if (const FString* WidgetEntry = Entity->GetMetadata().Find(RCWebInterface::MetadataKeyName_Widget)) { EntryText = FText::FromString(*WidgetEntry); } } return EntryText; }) ] ];
```

<a id="sym-899700"></a>

## FRCWebInterfaceCustomizations::CustomizeWidgetTypeMetadata::__anonc50ad9f40802

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 381 · function

```
FRCWebInterfaceCustomizations::CustomizeWidgetTypeMetadata::__anonc50ad9f40802(const FString& InWidget)
```

Лямбда AST · строки 381–381

```
381 Захват лямбды — []
381 Возвращает MakeShared<FString>(InWidget)
```

<a id="sym-899701"></a>

## FRCWebInterfaceCustomizations::CustomizeWidgetTypeMetadata::__anonc50ad9f40902

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 397 · function

```
FRCWebInterfaceCustomizations::CustomizeWidgetTypeMetadata::__anonc50ad9f40902(const TSharedPtr<FString>& InItem)
```

Лямбда AST · строки 397–400

```
396 Захват лямбды — []
398 Возвращает SNew(STextBlock) .Text(InItem ? FText::FromString(*InItem) : FText::GetEmpty())
```

<a id="sym-899702"></a>

## FRCWebInterfaceCustomizations::CustomizeWidgetTypeMetadata::__anonc50ad9f40a02

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 407 · function

```
FRCWebInterfaceCustomizations::CustomizeWidgetTypeMetadata::__anonc50ad9f40a02()
```

Лямбда AST · строки 407–417

```
406 Захват лямбды — [WeakEntity]
408 Объявляет — FText EntryText = FText::GetEmpty();
409 Если (TSharedPtr<FRemoteControlEntity> Entity = WeakEntity.Pin())
411   Если (const FString* WidgetEntry = Entity->GetMetadata().Find(RCWebInterface::MetadataKeyName_Widget))
413     Записывает в EntryText значение FText::FromString(*WidgetEntry)
416 Возвращает EntryText
```

<a id="sym-899703"></a>

## FRCWebInterfaceCustomizations::CustomizeWidgetDescriptionMetadata

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 424 · function

```
void FRCWebInterfaceCustomizations::CustomizeWidgetDescriptionMetadata(URemoteControlPreset * Preset,const FGuid & DisplayedEntityId,IDetailLayoutBuilder & LayoutBuilder,IDetailCategoryBuilder & CategoryBuilder)
```

AST · строки 424–456

```
426 Объявляет — const FSlateFontInfo FontInfo = LayoutBuilder.GetDetailFont();
427 Вызывает check(Preset)
429 Объявляет — TWeakPtr<FRemoteControlEntity> WeakEntity = Preset->GetExposedEntity<FRemoteControlEntity>(DisplayedEntityId);
430 Записывает в EntityBeingDisplayed значение WeakEntity
432 Объявляет — FDetailWidgetRow& DescriptionRow = CategoryBuilder.AddCustomRow( RCWebInterface::MetadataKey_Description) .NameContent() [ SNew(STextBlock) .Font(FontInfo) .Text(RCWebInterface::MetadataKey_Description) ] .ValueContent() [ SAssignNew(DescriptionBox, SEditableTextBox) .OnTextCommitted_Raw(this, &FRCWebInterfaceCustomizations::OnWidgetDescriptionChanged) .Text_Lambda([WeakEntity]() { FText EntryText = FText::GetEmpty(); if (TSharedPtr<FRemoteControlEntity> Entity = WeakEntity.Pin()) { if (const FString* WidgetEntry = Entity->GetMetadata().Find(RCWebInterface::MetadataKeyName_Description)) { EntryText = FText::FromString(*WidgetEntry); } } return EntryText; }) ];
```

<a id="sym-899704"></a>

## FRCWebInterfaceCustomizations::CustomizeWidgetDescriptionMetadata::__anonc50ad9f40b02

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 444 · function

```
FRCWebInterfaceCustomizations::CustomizeWidgetDescriptionMetadata::__anonc50ad9f40b02()
```

Лямбда AST · строки 444–454

```
443 Захват лямбды — [WeakEntity]
445 Объявляет — FText EntryText = FText::GetEmpty();
446 Если (TSharedPtr<FRemoteControlEntity> Entity = WeakEntity.Pin())
448   Если (const FString* WidgetEntry = Entity->GetMetadata().Find(RCWebInterface::MetadataKeyName_Description))
450     Записывает в EntryText значение FText::FromString(*WidgetEntry)
453 Возвращает EntryText
```

<a id="sym-899705"></a>

## FRCWebInterfaceCustomizations::OnWidgetSelectionChanged

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 458 · function

```
void FRCWebInterfaceCustomizations::OnWidgetSelectionChanged(TSharedPtr<FString> InItem,ESelectInfo::Type) const
```

AST · строки 458–472

```
460 Если (InItem)
462   Если (TSharedPtr<FRemoteControlEntity> Entity = EntityBeingDisplayed.Pin())
464     Если (URemoteControlPreset* Owner= Entity->GetOwner())
466       Объявляет — FScopedTransaction Transaction(LOCTEXT("ModifyEntityMetadata", "Modify exposed entity metadata"));
467       Вызывает Owner->Modify()
468       Вызывает Entity->SetMetadataValue(RCWebInterface::MetadataKeyName_Widget, *InItem)
```

<a id="sym-899706"></a>

## FRCWebInterfaceCustomizations::OnWidgetDescriptionChanged

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 474 · function

```
void FRCWebInterfaceCustomizations::OnWidgetDescriptionChanged(const FText & InDescription,ETextCommit::Type) const
```

AST · строки 474–485

```
476 Если (TSharedPtr<FRemoteControlEntity> Entity = EntityBeingDisplayed.Pin())
478   Если (URemoteControlPreset* Owner = Entity->GetOwner())
480     Объявляет — FScopedTransaction Transaction(LOCTEXT("ModifyEntityMetadata", "Modify exposed entity metadata"));
481     Вызывает Owner->Modify()
482     Вызывает Entity->SetMetadataValue(RCWebInterface::MetadataKeyName_Description, InDescription.ToString())
```

<a id="sym-899707"></a>

## FRCWebInterfaceCustomizations::OnInitializeWidgetMetadata

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.cpp, строка 487 · function

```
FString FRCWebInterfaceCustomizations::OnInitializeWidgetMetadata(URemoteControlPreset * Preset,const FGuid & EntityId) const
```

AST · строки 487–519

```
489 Вызывает check(Preset)
490 Объявляет — FString Metadata;
492 Если (const UScriptStruct* EntityStruct = Preset->GetExposedEntityType(EntityId))
494   Если (EntityStruct->IsChildOf(FRemoteControlProperty::StaticStruct()))
496     Если (TSharedPtr<FRemoteControlProperty> Property = Preset->GetExposedEntity<FRemoteControlProperty>(EntityId).Pin())
498       Записывает в Metadata значение RCWebInterface::GetDefaultWidget(Property->GetProperty())
501   Иначе
501     Если (EntityStruct->IsChildOf(FRemoteControlFunction::StaticStruct()))
503       Записывает в Metadata значение TEXT("Button")
506 Иначе
506   Если (const URCVirtualPropertyBase* Controller = Preset->GetController(EntityId))
508     Если (FRCStatelessEventController::IsStatelessEventController(Controller))
510       Записывает в Metadata значение TEXT("Button")
512     Иначе
514       Записывает в Metadata значение RCWebInterface::GetDefaultWidget(const_cast<FProperty*>(Controller->GetProperty()))
518 Возвращает Metadata
```

<a id="sym-899708"></a>

## FRCWebInterfaceCustomizations::FRCWebInterfaceCustomizations

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.h, строка 26 · prototype

```
FRCWebInterfaceCustomizations::FRCWebInterfaceCustomizations(TSharedPtr<FRemoteControlWebInterfaceProcess> Process)
```

[Разбор связанной реализации](symbols-0900.md#sym-899682)

<a id="sym-899709"></a>

## FRCWebInterfaceCustomizations::~FRCWebInterfaceCustomizations

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.h, строка 27 · prototype

```
FRCWebInterfaceCustomizations::~FRCWebInterfaceCustomizations()
```

[Разбор связанной реализации](symbols-0900.md#sym-899683)

<a id="sym-899710"></a>

## FRCWebInterfaceCustomizations::RegisterPanelExtension

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.h, строка 31 · prototype

```
void FRCWebInterfaceCustomizations::RegisterPanelExtension()
```

[Разбор связанной реализации](symbols-0900.md#sym-899684)

Комментарий исходника

```
~ Handle registering a widget extension with the remote control panel to show the web app's status.
```

<a id="sym-899711"></a>

## FRCWebInterfaceCustomizations::UnregisterPanelExtension

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.h, строка 32 · prototype

```
void FRCWebInterfaceCustomizations::UnregisterPanelExtension()
```

[Разбор связанной реализации](symbols-0900.md#sym-899685)

<a id="sym-899712"></a>

## FRCWebInterfaceCustomizations::GeneratePanelExtensions

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.h, строка 35 · prototype

```
void FRCWebInterfaceCustomizations::GeneratePanelExtensions(TArray<TSharedRef<SWidget>> & OutExtensions)
```

[Разбор связанной реализации](symbols-0900.md#sym-899686)

Комментарий исходника

```
Handles adding the widget extension to the remote control panel.
```

<a id="sym-899713"></a>

## FRCWebInterfaceCustomizations::OpenWebApp

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.h, строка 38 · prototype

```
class:FReply FRCWebInterfaceCustomizations::OpenWebApp() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899693)

Комментарий исходника

```
Handles launching the web app through a web browser.
```

<a id="sym-899714"></a>

## FRCWebInterfaceCustomizations::RegisterExposedEntityCallback

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.h, строка 41 · prototype

```
void FRCWebInterfaceCustomizations::RegisterExposedEntityCallback() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899694)

Комментарий исходника

```
~ Register RC Interface metadata with the RC Module.
```

<a id="sym-899715"></a>

## FRCWebInterfaceCustomizations::UnregisterExposedEntityCallback

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.h, строка 42 · prototype

```
void FRCWebInterfaceCustomizations::UnregisterExposedEntityCallback() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899696)

<a id="sym-899716"></a>

## FRCWebInterfaceCustomizations::RegisterPanelMetadataCustomization

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.h, строка 45 · prototype

```
void FRCWebInterfaceCustomizations::RegisterPanelMetadataCustomization()
```

[Разбор связанной реализации](symbols-0900.md#sym-899697)

Комментарий исходника

```
~ Register/Unregister metadata customizations relevant to the web interface.
```

<a id="sym-899717"></a>

## FRCWebInterfaceCustomizations::UnregisterPanelMetadataCustomization

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.h, строка 46 · prototype

```
void FRCWebInterfaceCustomizations::UnregisterPanelMetadataCustomization()
```

[Разбор связанной реализации](symbols-0900.md#sym-899698)

<a id="sym-899718"></a>

## FRCWebInterfaceCustomizations::CustomizeWidgetTypeMetadata

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.h, строка 49 · prototype

```
void FRCWebInterfaceCustomizations::CustomizeWidgetTypeMetadata(URemoteControlPreset * Preset,const FGuid & DisplayedEntityId,IDetailLayoutBuilder & LayoutBuilder,IDetailCategoryBuilder & CategoryBuilder)
```

[Разбор связанной реализации](symbols-0900.md#sym-899699)

Комментарий исходника

```
Handles customizing the widget type metadata entry.
```

<a id="sym-899719"></a>

## FRCWebInterfaceCustomizations::CustomizeWidgetDescriptionMetadata

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.h, строка 52 · prototype

```
void FRCWebInterfaceCustomizations::CustomizeWidgetDescriptionMetadata(URemoteControlPreset * Preset,const FGuid & DisplayedEntityId,IDetailLayoutBuilder & LayoutBuilder,IDetailCategoryBuilder & CategoryBuilder)
```

[Разбор связанной реализации](symbols-0900.md#sym-899703)

Комментарий исходника

```
Handles customizing the widget description metadata entry.
```

<a id="sym-899720"></a>

## FRCWebInterfaceCustomizations::OnWidgetSelectionChanged

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.h, строка 55 · prototype

```
void FRCWebInterfaceCustomizations::OnWidgetSelectionChanged(TSharedPtr<FString> InItem,ESelectInfo::Type) const
```

[Разбор связанной реализации](symbols-0900.md#sym-899705)

Комментарий исходника

```
Handles selecting a different widget representation for an entity.
```

<a id="sym-899721"></a>

## FRCWebInterfaceCustomizations::OnWidgetDescriptionChanged

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.h, строка 58 · prototype

```
void FRCWebInterfaceCustomizations::OnWidgetDescriptionChanged(const FText & InDescription,ETextCommit::Type) const
```

[Разбор связанной реализации](symbols-0900.md#sym-899706)

Комментарий исходника

```
Handles widget description change.
```

<a id="sym-899722"></a>

## FRCWebInterfaceCustomizations::OnInitializeWidgetMetadata

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceCustomizations.h, строка 61 · prototype

```
FString FRCWebInterfaceCustomizations::OnInitializeWidgetMetadata(URemoteControlPreset * Preset,const FGuid & EntityId) const
```

[Разбор связанной реализации](symbols-0900.md#sym-899707)

Комментарий исходника

```
Handles initializing the widget metadata for entities.
```

<a id="sym-899723"></a>

## URCWebInterfaceBlueprintLibrary::FindMatchingActorsToRebind

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceLibrary.cpp, строка 19 · function

```
TMap<FString,AActor * > URCWebInterfaceBlueprintLibrary::FindMatchingActorsToRebind(const FString & PresetId,const TArray<FString> & PropertyIds)
```

AST · строки 19–107

```
21 Объявляет — TSet<AActor*> MatchesIntersection;
22 Если (URemoteControlPreset* RCPreset = URCWebInterfaceBlueprintLibrary::GetPreset(PresetId))
24   Перебор — for (const FString& PropertyId : PropertyIds)
26     Объявляет — const FGuid PropertyGuid(PropertyId);
27     Объявляет — TWeakPtr<FRemoteControlField> ExposedEntity = RCPreset->GetExposedEntity<FRemoteControlField>(PropertyGuid);
29     Объявляет — TSet<AActor*> MatchingActorsForProperty;
30     Если (TSharedPtr<FRemoteControlField> RemoteControlField = ExposedEntity.Pin())
32       Объявляет — TArray<UObject*> BoundObjects = RemoteControlField->GetBoundObjects();
33       Если (BoundObjects.Num() >= 1)
35         Объявляет — UObject* OwnerObject = BoundObjects[0];
36         Если (AActor* Actor = Cast<AActor>(OwnerObject))
38           Объявляет — TArray<AActor*> MatchingActors;
39           Вызывает UGameplayStatics::GetAllActorsOfClass(Actor->GetWorld(), Actor->GetClass(), MatchingActors)
40           Вызывает MatchingActorsForProperty.Append(MatchingActors)
42         Иначе
42           Если (UActorComponent* ActorComponent = Cast<UActorComponent>(OwnerObject))
44             Объявляет — AActor* OwnerActor = ActorComponent->GetOwner();
46             Объявляет — TArray<AActor*> MatchingActors;
47             Вызывает UGameplayStatics::GetAllActorsOfClass(OwnerActor->GetWorld(), OwnerActor->GetClass(), MatchingActors)
48             Перебор — for (AActor* MatchingActor : MatchingActors)
50               Если (UActorComponent* MatchingComponent = MatchingActor->GetComponentByClass(ActorComponent->GetClass()))
52                 Вызывает MatchingActorsForProperty.Add(MatchingActor)
57       Иначе
57         Если (UClass* SupportedBindingClass = RemoteControlField->GetSupportedBindingClass())
59           Объявляет — constexpr bool bAllowPIE = false;
60           Объявляет — UWorld* World = RCPreset->GetWorld(bAllowPIE);
61           Если (SupportedBindingClass->IsChildOf(AActor::StaticClass()))
63             Объявляет — TArray<AActor*> MatchingActors;
64             Вызывает UGameplayStatics::GetAllActorsOfClass(World, SupportedBindingClass, MatchingActors)
65             Вызывает MatchingActorsForProperty.Append(MatchingActors)
67           Иначе
67             Если (SupportedBindingClass->IsChildOf(UActorComponent::StaticClass()))
69               Объявляет — TArray<AActor*> MatchingActors;
70               Вызывает UGameplayStatics::GetAllActorsOfClass(World, AActor::StaticClass(), MatchingActors)
71               Перебор — for (AActor* MatchingActor : MatchingActors)
73                 Если (UActorComponent* MatchingComponent = MatchingActor->GetComponentByClass(SupportedBindingClass))
75                   Вызывает MatchingActorsForProperty.Add(MatchingActor)
82     Если (MatchesIntersection.Num() == 0)
84       Записывает в MatchesIntersection значение MatchingActorsForProperty
86     Иначе
88       Цикл — for (auto Iterator = MatchesIntersection.CreateIterator(); Iterator; ++Iterator)
90         Если (!MatchingActorsForProperty.Contains(*Iterator))
92           Вызывает Iterator.RemoveCurrent()
99 Объявляет — TMap<FString, AActor*> Matches;
100 Вызывает Matches.Reserve(MatchesIntersection.Num())
101 Перебор — for (AActor* MatchingActor : MatchesIntersection)
103   Вызывает Matches.Add(GetActorNameOrLabel(MatchingActor), MatchingActor)
106 Возвращает Matches
```

<a id="sym-899724"></a>

## URCWebInterfaceBlueprintLibrary::GetOwnerActorLabel

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceLibrary.cpp, строка 109 · function

```
FString URCWebInterfaceBlueprintLibrary::GetOwnerActorLabel(const FString & PresetId,const TArray<FString> & PropertyIds)
```

AST · строки 109–149

```
111 Объявляет — TSet<FString> Actors;
112 Если (URemoteControlPreset* RCPreset = URCWebInterfaceBlueprintLibrary::GetPreset(PresetId))
114   Перебор — for (const FString& PropertyId : PropertyIds)
116     Объявляет — const FGuid PropertyGuid(PropertyId);
117     Объявляет — TWeakPtr<FRemoteControlField> ExposedEntity = RCPreset->GetExposedEntity<FRemoteControlField>(PropertyGuid);
118     Если (TSharedPtr<FRemoteControlField> RemoteControlField = ExposedEntity.Pin())
120       Объявляет — TArray<UObject*> BoundObjects = RemoteControlField->GetBoundObjects();
121       Если (BoundObjects.Num() >= 1)
123         Объявляет — UObject* OwnerObject = BoundObjects[0];
124         Если (const AActor* Actor = Cast<AActor>(OwnerObject))
126           Вызывает Actors.Add(GetActorNameOrLabel(Actor))
128         Иначе
128           Если (const UActorComponent* ActorComponent = Cast<UActorComponent>(OwnerObject))
130             Объявляет — AActor* OwnerActor = ActorComponent->GetOwner();
131             Вызывает Actors.Add(GetActorNameOrLabel(OwnerActor))
138 Если (Actors.Num() == 1)
140   Возвращает Actors.Array()[0]
143 Если (Actors.Num() > 1)
145   Вызывает UE_LOGF(LogRemoteControlWebInterface, Warning, "Propreties have different owners")
148 Возвращает FString()
```

<a id="sym-899725"></a>

## URCWebInterfaceBlueprintLibrary::RebindProperties

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceLibrary.cpp, строка 151 · function

```
void URCWebInterfaceBlueprintLibrary::RebindProperties(const FString & PresetId,const TArray<FString> & PropertyIds,AActor * NewOwner)
```

AST · строки 151–165

```
153 Если (URemoteControlPreset* RCPreset = URCWebInterfaceBlueprintLibrary::GetPreset(PresetId))
155   Перебор — for (const FString& PropertyId : PropertyIds)
157     Объявляет — const FGuid PropertyGuid(PropertyId);
158     Объявляет — TWeakPtr<FRemoteControlField> ExposedEntity = RCPreset->GetExposedEntity<FRemoteControlField>(PropertyGuid);
159     Если (TSharedPtr<FRemoteControlField> RemoteControlField = ExposedEntity.Pin())
161       Вызывает RemoteControlField->BindObject(NewOwner)
```

<a id="sym-899726"></a>

## URCWebInterfaceBlueprintLibrary::GetPreset

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceLibrary.cpp, строка 167 · function

```
URemoteControlPreset * URCWebInterfaceBlueprintLibrary::GetPreset(const FString & PresetId)
```

AST · строки 167–179

```
169 Объявляет — FGuid Id;
170 Если (FGuid::ParseExact(PresetId, EGuidFormats::Digits, Id))
172   Если (URemoteControlPreset* ResolvedPreset = IRemoteControlModule::Get().ResolvePreset(Id))
174     Возвращает ResolvedPreset
178 Возвращает IRemoteControlModule::Get().ResolvePreset(*PresetId)
```

<a id="sym-899727"></a>

## URCWebInterfaceBlueprintLibrary::GetActorNameOrLabel

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceLibrary.cpp, строка 181 · function

```
FString URCWebInterfaceBlueprintLibrary::GetActorNameOrLabel(const AActor * Actor)
```

AST · строки 181–188

```
183 Ветка препроцессора — #if WITH_EDITOR
184   Возвращает Actor->GetActorLabel()
185   Ветка препроцессора — #else
186     Возвращает Actor->GetName()
```

<a id="sym-899728"></a>

## URCWebInterfaceBlueprintLibrary::FindAllActorsOfClass

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceLibrary.cpp, строка 190 · function

```
TMap<AActor *,FString> URCWebInterfaceBlueprintLibrary::FindAllActorsOfClass(UClass * Class)
```

AST · строки 190–208

```
192 Объявляет — UWorld* World = URemoteControlPreset::GetWorld(nullptr, false);
193 Если (!World || !Class)
195   Возвращает {}
198 Объявляет — TArray<AActor*> FoundActors;
199 Вызывает UGameplayStatics::GetAllActorsOfClass(World, Class, FoundActors)
201 Объявляет — TMap<AActor*, FString> Results;
202 Перебор — for (AActor* Actor : FoundActors)
204   Вызывает Results.Add(Actor, GetActorNameOrLabel(Actor))
207 Возвращает Results
```

<a id="sym-899729"></a>

## URCWebInterfaceBlueprintLibrary::SpawnActor

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceLibrary.cpp, строка 210 · function

```
AActor * URCWebInterfaceBlueprintLibrary::SpawnActor(UClass * Class)
```

AST · строки 210–219

```
212 Объявляет — UWorld* World = URemoteControlPreset::GetWorld(nullptr, false);
213 Если (!World || !Class)
215   Возвращает nullptr
218 Возвращает World->SpawnActor<AActor>(Class, FActorSpawnParameters())
```

<a id="sym-899730"></a>

## URCWebInterfaceBlueprintLibrary::GetValuesOfActorsByClass

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceLibrary.cpp, строка 221 · function

```
TMap<AActor *,FString> URCWebInterfaceBlueprintLibrary::GetValuesOfActorsByClass(UClass * Class)
```

AST · строки 221–249

```
223 Объявляет — UWorld* World = URemoteControlPreset::GetWorld(nullptr, false);
224 Если (!World || !Class)
226   Возвращает {}
229 Объявляет — TArray<AActor*> FoundActors;
230 Вызывает UGameplayStatics::GetAllActorsOfClass(World, Class, FoundActors)
232 Объявляет — TMap<AActor*, FString> Values;
233 Вызывает Values.Reserve(FoundActors.Num())
235 Перебор — for (AActor* Actor : FoundActors)
237   Объявляет — TArray<uint8> WorkingBuffer;
238   Объявляет — FMemoryWriter Writer(WorkingBuffer);
239   Объявляет — FJsonStructSerializerBackend SerializerBackend(Writer, EStructSerializerBackendFlags::Default);
241   Вызывает FStructSerializer::Serialize(Actor, *Class, SerializerBackend, FStructSerializerPolicies())
244   Вызывает WorkingBuffer.AddDefaulted(2)
245   Вызывает Values.Add(Actor, TCHAR_TO_UTF8(WorkingBuffer.GetData()))
248 Возвращает Values
```

<a id="sym-899731"></a>

## URCWebInterfaceBlueprintLibrary::FindMatchingActorsToRebind

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceLibrary.h, строка 19 · prototype

```
TMap<FString,AActor * > URCWebInterfaceBlueprintLibrary::FindMatchingActorsToRebind(const FString & PresetId,const TArray<FString> & PropertyIds)
```

[Разбор связанной реализации](symbols-0900.md#sym-899723)

Комментарий исходника

```
Get a list of compatible actors to rebind the remote control preset properties
returned value is a map, key is the actor label
```

<a id="sym-899732"></a>

## URCWebInterfaceBlueprintLibrary::GetOwnerActorLabel

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceLibrary.h, строка 26 · prototype

```
FString URCWebInterfaceBlueprintLibrary::GetOwnerActorLabel(const FString & PresetId,const TArray<FString> & PropertyIds)
```

[Разбор связанной реализации](symbols-0900.md#sym-899724)

Комментарий исходника

```
Get the label of the owner actor of the remote control preset properties
If the properties has different owners, an empty string will be returned
```

<a id="sym-899733"></a>

## URCWebInterfaceBlueprintLibrary::RebindProperties

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceLibrary.h, строка 32 · prototype

```
void URCWebInterfaceBlueprintLibrary::RebindProperties(const FString & PresetId,const TArray<FString> & PropertyIds,AActor * NewOwner)
```

[Разбор связанной реализации](symbols-0900.md#sym-899725)

Комментарий исходника

```
Rebind the remote control preset properties to a new owner
```

<a id="sym-899734"></a>

## URCWebInterfaceBlueprintLibrary::FindAllActorsOfClass

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceLibrary.h, строка 38 · prototype

```
TMap<AActor *,FString> URCWebInterfaceBlueprintLibrary::FindAllActorsOfClass(UClass * Class)
```

[Разбор связанной реализации](symbols-0900.md#sym-899728)

Комментарий исходника

```
Shortcut function to find all actors of a class
```

<a id="sym-899735"></a>

## URCWebInterfaceBlueprintLibrary::SpawnActor

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceLibrary.h, строка 44 · prototype

```
AActor * URCWebInterfaceBlueprintLibrary::SpawnActor(UClass * Class)
```

[Разбор связанной реализации](symbols-0900.md#sym-899729)

Комментарий исходника

```
Shortcut function to spawn an actor of a class
```

<a id="sym-899736"></a>

## URCWebInterfaceBlueprintLibrary::GetValuesOfActorsByClass

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceLibrary.h, строка 50 · prototype

```
TMap<AActor *,FString> URCWebInterfaceBlueprintLibrary::GetValuesOfActorsByClass(UClass * Class)
```

[Разбор связанной реализации](symbols-0900.md#sym-899730)

Комментарий исходника

```
Gets all properties values (as a json) of all actors of type Class
```

<a id="sym-899737"></a>

## URCWebInterfaceBlueprintLibrary::GetPreset

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceLibrary.h, строка 53 · prototype

```
class:URemoteControlPreset * URCWebInterfaceBlueprintLibrary::GetPreset(const FString & PresetId)
```

[Разбор связанной реализации](symbols-0900.md#sym-899726)

<a id="sym-899738"></a>

## URCWebInterfaceBlueprintLibrary::GetActorNameOrLabel

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceLibrary.h, строка 55 · prototype

```
FString URCWebInterfaceBlueprintLibrary::GetActorNameOrLabel(const AActor * Actor)
```

[Разбор связанной реализации](symbols-0900.md#sym-899727)

<a id="sym-899739"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfacePrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRemoteControlWebInterface,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-899740"></a>

## FRemoteControlWebInterfaceProcess::FRemoteControlWebInterfaceProcess

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceProcess.cpp, строка 21 · function

```
FRemoteControlWebInterfaceProcess::FRemoteControlWebInterfaceProcess()
```

AST · строки 21–24

```
22 Инициализирует — : Status(EStatus::Stopped)
23 Пустое тело функции.
```

<a id="sym-899741"></a>

## FRemoteControlWebInterfaceProcess::~FRemoteControlWebInterfaceProcess

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceProcess.cpp, строка 26 · function

```
FRemoteControlWebInterfaceProcess::~FRemoteControlWebInterfaceProcess()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-899742"></a>

## FRemoteControlWebInterfaceProcess::Start

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceProcess.cpp, строка 30 · function

```
void FRemoteControlWebInterfaceProcess::Start()
```

AST · строки 30–57

```
32 Вызывает Shutdown()
34 Записывает в Status значение EStatus::Launching
36 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
38 Объявляет — FString WebApp = IPluginManager::Get().FindPlugin("RemoteControlWebInterface")->GetBaseDir() / TEXT("WebApp");
39 Записывает в Root значение PlatformFile.ConvertToAbsolutePathForExternalAppForRead(*WebApp)
41 Если (!PlatformFile.DirectoryExists(*Root))
43   Вызывает UE_LOGF(LogRemoteControlWebInterface, Warning, "WebApp folder does not exists (%ls)", *Root)
44   Завершает вызов без значения
47 Объявляет — FAsyncTaskNotificationConfig NotificationConfig;
48 Записывает в NotificationConfig.bKeepOpenOnFailure значение true
49 Записывает в NotificationConfig.TitleText значение LOCTEXT("RemoteControlWebInterface_Launch", "Launching Remote Control Web Interface")
50 Ветка препроцессора — #if !NO_LOGGING
51   Записывает в NotificationConfig.LogCategory значение &LogRemoteControlWebInterface
53 Записывает в NotificationConfig.bIsHeadless значение FParse::Param(FCommandLine::Get(), TEXT("RemoteControlIsHeadless"))
54 Записывает в TaskNotification значение MakeUnique<FAsyncTaskNotification>(NotificationConfig)
56 Записывает в Thread значение FRunnableThread::Create(this, TEXT("FRemoteControlWebInterfaceProcess"), 8 * 1024, TPri_BelowNormal)
```

<a id="sym-899743"></a>

## FRemoteControlWebInterfaceProcess::Shutdown

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceProcess.cpp, строка 59 · function

```
void FRemoteControlWebInterfaceProcess::Shutdown()
```

AST · строки 59–77

```
61 Записывает в Status значение EStatus::Stopped
63 Вызывает SetExternalLoggerEnabled(false)
65 Если (Process.IsValid())
67   Вызывает FPlatformProcess::TerminateProc(Process, true)
68   Вызывает Process.Reset()
71 Если (Thread)
73   Вызывает Thread->Kill(true)
74   Операция — delete Thread
75   Записывает в Thread значение nullptr
```

<a id="sym-899744"></a>

## FRemoteControlWebInterfaceProcess::GetStatus

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceProcess.cpp, строка 79 · function

```
FRemoteControlWebInterfaceProcess::EStatus FRemoteControlWebInterfaceProcess::GetStatus() const
```

Возвращает результат Status.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает Status.load()
```

<a id="sym-899745"></a>

## FRemoteControlWebInterfaceProcess::SetExternalLoggerEnabled

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceProcess.cpp, строка 84 · function

```
void FRemoteControlWebInterfaceProcess::SetExternalLoggerEnabled(bool bEnableExternalLog)
```

AST · строки 84–105

```
86 Объявляет — TSharedPtr<INetworkingWebSocket> WebSocketLoggerConnection;
87 Если (bEnableExternalLog)
89   Объявляет — const URemoteControlSettings* RCSettings = GetDefault<URemoteControlSettings>();
91   Объявляет — TSharedRef<FInternetAddr> Address = ISocketSubsystem::Get()->CreateInternetAddr();
93   Объявляет — bool bIsValidIp = false;
94   Вызывает Address->SetIp(TEXT("127.0.0.1"), bIsValidIp)
95   Вызывает Address->SetPort(RCSettings->RemoteControlWebInterfacePort + 2)
96   Записывает в WebSocketLoggerConnection значение FModuleManager::LoadModuleChecked<IWebSocketNetworkingModule>(TEXT("WebSocketNetworking")).CreateConnection(*Address)
100 Объявляет — IWebRemoteControlModule* WebRemoteControlModule = FModuleManager::GetModulePtr<IWebRemoteControlModule>("WebRemoteControl");
101 Если (WebRemoteControlModule)
103   Вызывает WebRemoteControlModule->SetExternalRemoteWebSocketLoggerConnection(WebSocketLoggerConnection)
```

<a id="sym-899746"></a>

## FRemoteControlWebInterfaceProcess::Run

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceProcess.cpp, строка 107 · function

```
uint32 FRemoteControlWebInterfaceProcess::Run()
```

AST · строки 107–285

```
109 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
111 Ветка препроцессора — #if PLATFORM_WINDOWS
112   Объявляет — FString StartScript = Root / TEXT("Start.bat");
113   Ветка препроцессора — #else
114     Объявляет — FString StartScript = Root / TEXT("Start.sh");
117 Объявляет — FText ErrorTitle = LOCTEXT("RemoteControlWebInterface_ErrorTitle", "Failed to Launch the Remote Control Web Interface");
119 Если (!PlatformFile.FileExists(*StartScript))
121   Вызывает TaskNotification->SetComplete( ErrorTitle, LOCTEXT("RemoteControlWebInterface_FilesMissing", "Missing files in WebInterface folder"), false )
126   Записывает в Status значение EStatus::Error
127   Возвращает 0
130 Объявляет — const URemoteControlSettings* RCSettings = GetDefault<URemoteControlSettings>();
132 Объявляет — FString Args = FString::Printf(TEXT("--port %d --uews %d --uehttp %d --monitor --hostname %s "), RCSettings->RemoteControlWebInterfacePort, RCSettings->RemoteControlWebSocketServerPort, RCSettings->RemoteControlHttpServerPort, *RCSettings->RemoteControlWebInterfaceBindAddress);
138 Если (RCSettings->bForceWebAppBuildAtStartup)
140   Вызывает Args.Append(TEXT("--build "))
143 Если (RCSettings->bWebAppLogRequestDuration)
145   Вызывает Args.Append(TEXT("--log "))
148 Объявляет — void* ReadPipe = nullptr;
149 Объявляет — void* WritePipe = nullptr;
151 Если (!FPlatformProcess::CreatePipe(ReadPipe, WritePipe))
153   Вызывает TaskNotification->SetComplete( ErrorTitle, LOCTEXT("RemoteControlWebInterface_PipeFailed", "Failed to create Pipes for the RemoteControlWebInterface process"), false )
158   Записывает в Status значение EStatus::Error
159   Возвращает 0
162 Вызывает check(ReadPipe)
163 Вызывает check(WritePipe)
165 Ветка препроцессора — #if PLATFORM_MAC
166   Записывает в Args значение FString::Printf(TEXT("-l \"%s\" %s"), *StartScript, *Args)
167   Записывает в StartScript значение TEXT("/bin/sh")
170 Записывает в Process значение FPlatformProcess::CreateProc( *StartScript, /* Path to start script */ *Args, /* Arguments with port numbers */ false, /* bLaunchDetached */ true, /* bLaunchHidden */ true, /* bLaunchReallyHidden */ nullptr, /* OutProcessID */ 0, /* PriorityModifier */ *Root, /* OptionalWorkingDirectory */ WritePipe /* PipeWriteChild */ )
182 Если (!Process.IsValid())
184   Вызывает FPlatformProcess::ClosePipe(ReadPipe, WritePipe)
185   Вызывает TaskNotification->SetComplete( ErrorTitle, LOCTEXT("RemoteControlWebInterface_LaunchFailed", "Failed to start RemoteControlWebInterface process"), false )
191   Записывает в Status значение EStatus::Error
192   Возвращает 0
195 Объявляет — bool bLoadDone = false;
196 Объявляет — auto LogReadPipe = [&](void* InReadPipe) { FString ProcessOutput = FPlatformProcess::ReadPipe(InReadPipe); if (ProcessOutput.Len() > 0) { TArray<FString> Lines; ProcessOutput.ParseIntoArray(Lines, TEXT("\n"), false); for (const FString& Line : Lines) { if (Line.Len() == 0) { continue; } if (!bLoadDone) { if (Line.StartsWith(TEXT("ERROR: "))) { bLoadDone = true; const FString ErrorMessage = Line.Mid(7); TaskNotification->SetComplete(ErrorTitle, FText::FromString(ErrorMessage), false); Status = EStatus::Error; } else if (Line.StartsWith(TEXT("DONE: "))) { bLoadDone = true; const FString CompleteMessage = Line.Mid(6); TaskNotification->SetComplete( LOCTEXT("RemoteControlWebInterface_SuccessTitle", "Remote Control Web Interface is running"), FText::FromString(CompleteMessage), true); Status = EStatus::Running; if (RCSettings->bWebAppLogRequestDuration) { SetExternalLoggerEnabled(true); } } else { TaskNotification->SetProgressText(FText::FromString(Line)); } } else { UE_LOGF(LogRemoteControlWebInterface, Log, "%ls", *Line); } } } return ProcessOutput.Len(); };
251 Вызывает UE_LOGF(LogRemoteControlWebInterface, Log, "WebApp started, initial launch will take longer as it will be building the WebApp")
253 Цикл с условием — while (Status != EStatus::Stopped && FPlatformProcess::IsProcRunning(Process))
255   Объявляет — const int32 BytesRead = LogReadPipe(ReadPipe);
257   Если (!BytesRead)
259     Вызывает FPlatformProcess::Sleep(0.2f)
264 Вызывает LogReadPipe(ReadPipe)
266 Если (!bLoadDone)
268   Вызывает TaskNotification->SetComplete( ErrorTitle, LOCTEXT("RemoteControlWebInterface_AppExited", "WebApp exited"), false )
274 Иначе
276   Вызывает UE_LOGF(LogRemoteControlWebInterface, Log, "WebApp exited")
279 Записывает в Status значение EStatus::Stopped
281 Вызывает FPlatformProcess::ClosePipe(ReadPipe, WritePipe)
282 Вызывает Process.Reset()
284 Возвращает 0
```

<a id="sym-899747"></a>

## FRemoteControlWebInterfaceProcess::Run::__anon5685ef870102

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Private/RCWebInterfaceProcess.cpp, строка 196 · function

```
FRemoteControlWebInterfaceProcess::Run::__anon5685ef870102(void* InReadPipe)
```

Лямбда AST · строки 196–249

```
196 Захват лямбды — [&]
197 Объявляет — FString ProcessOutput = FPlatformProcess::ReadPipe(InReadPipe);
199 Если (ProcessOutput.Len() > 0)
201   Объявляет — TArray<FString> Lines;
202   Вызывает ProcessOutput.ParseIntoArray(Lines, TEXT("\n"), false)
204   Перебор — for (const FString& Line : Lines)
206     Если (Line.Len() == 0)
208       Переходит к следующей итерации — continue;
211     Если (!bLoadDone)
213       Если (Line.StartsWith(TEXT("ERROR: ")))
215         Записывает в bLoadDone значение true
216         Объявляет — const FString ErrorMessage = Line.Mid(7);
217         Вызывает TaskNotification->SetComplete(ErrorTitle, FText::FromString(ErrorMessage), false)
218         Записывает в Status значение EStatus::Error
220       Иначе
220         Если (Line.StartsWith(TEXT("DONE: ")))
222           Записывает в bLoadDone значение true
223           Объявляет — const FString CompleteMessage = Line.Mid(6);
224           Вызывает TaskNotification->SetComplete( LOCTEXT("RemoteControlWebInterface_SuccessTitle", "Remote Control Web Interface is running"), FText::FromString(CompleteMessage), true)
228           Записывает в Status значение EStatus::Running
231           Если (RCSettings->bWebAppLogRequestDuration)
233             Вызывает SetExternalLoggerEnabled(true)
236         Иначе
238           Вызывает TaskNotification->SetProgressText(FText::FromString(Line))
241     Иначе
243       Вызывает UE_LOGF(LogRemoteControlWebInterface, Log, "%ls", *Line)
248 Возвращает ProcessOutput.Len()
```

<a id="sym-899748"></a>

## FRemoteControlWebInterfaceModule::StartupModule

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Public/RCWebInterface.h, строка 19 · prototype

```
void FRemoteControlWebInterfaceModule::StartupModule()
```

[Разбор связанной реализации](symbols-0900.md#sym-899670)

Комментарий исходника

```
~ IModuleInterface
```

<a id="sym-899749"></a>

## FRemoteControlWebInterfaceModule::ShutdownModule

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Public/RCWebInterface.h, строка 20 · prototype

```
void FRemoteControlWebInterfaceModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0900.md#sym-899674)

<a id="sym-899750"></a>

## FRemoteControlWebInterfaceModule::Exec

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Public/RCWebInterface.h, строка 23 · prototype

```
bool FRemoteControlWebInterfaceModule::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0900.md#sym-899675)

Комментарий исходника

```
~ FSelfRegisteringExec interface
```

<a id="sym-899751"></a>

## FRemoteControlWebInterfaceModule::Get

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Public/RCWebInterface.h, строка 32 · function

```
FRemoteControlWebInterfaceModule & FRemoteControlWebInterfaceModule::Get()
```

Границы Ctags · строки 32–36

```
34 Объявляет — static const FName ModuleName = TEXT("RemoteControlWebInterface");
35 Возвращает FModuleManager::LoadModuleChecked<FRemoteControlWebInterfaceModule>(ModuleName)
```

<a id="sym-899752"></a>

## FRemoteControlWebInterfaceModule::OnSettingsModified

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Public/RCWebInterface.h, строка 40 · prototype

```
void FRemoteControlWebInterfaceModule::OnSettingsModified(UObject * Settings,struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0900.md#sym-899676)

Комментарий исходника

```
Handle Web Interface settings modifications.
```

<a id="sym-899753"></a>

## FRemoteControlWebInterfaceProcess::FRemoteControlWebInterfaceProcess

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Public/RCWebInterfaceProcess.h, строка 24 · prototype

```
FRemoteControlWebInterfaceProcess::FRemoteControlWebInterfaceProcess()
```

[Разбор связанной реализации](symbols-0900.md#sym-899740)

<a id="sym-899754"></a>

## FRemoteControlWebInterfaceProcess::~FRemoteControlWebInterfaceProcess

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Public/RCWebInterfaceProcess.h, строка 26 · prototype

```
FRemoteControlWebInterfaceProcess::~FRemoteControlWebInterfaceProcess()
```

[Разбор связанной реализации](symbols-0900.md#sym-899741)

<a id="sym-899755"></a>

## FRemoteControlWebInterfaceProcess::Start

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Public/RCWebInterfaceProcess.h, строка 29 · prototype

```
void FRemoteControlWebInterfaceProcess::Start()
```

[Разбор связанной реализации](symbols-0900.md#sym-899742)

Комментарий исходника

```
Starts the webapp external process, first launch will take some time as it needs to compile the webapp
```

<a id="sym-899756"></a>

## FRemoteControlWebInterfaceProcess::Shutdown

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Public/RCWebInterfaceProcess.h, строка 32 · prototype

```
void FRemoteControlWebInterfaceProcess::Shutdown()
```

[Разбор связанной реализации](symbols-0900.md#sym-899743)

Комментарий исходника

```
Shutdown the webapp external process
```

<a id="sym-899757"></a>

## FRemoteControlWebInterfaceProcess::GetStatus

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Public/RCWebInterfaceProcess.h, строка 35 · prototype

```
EStatus FRemoteControlWebInterfaceProcess::GetStatus() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899744)

Комментарий исходника

```
Get the webapp's status.
```

<a id="sym-899758"></a>

## FRemoteControlWebInterfaceProcess::SetExternalLoggerEnabled

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Public/RCWebInterfaceProcess.h, строка 38 · prototype

```
void FRemoteControlWebInterfaceProcess::SetExternalLoggerEnabled(bool bEnableExternalLog)
```

[Разбор связанной реализации](symbols-0900.md#sym-899745)

Комментарий исходника

```
Enable / disable external logger
```

<a id="sym-899759"></a>

## FRemoteControlWebInterfaceProcess::Run

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/Public/RCWebInterfaceProcess.h, строка 41 · prototype

```
uint32 FRemoteControlWebInterfaceProcess::Run()
```

[Разбор связанной реализации](symbols-0900.md#sym-899746)

<a id="sym-899760"></a>

## UintContainingFloatToFloat

Plugins/VirtualProduction/Rivermax/RivermaxCore/Shaders/Private/RivermaxShaders.usf, строка 545 · function

```
float UintContainingFloatToFloat(in uint Value)
```

AST · строки 545–555

```
547 Объявляет — int Sign = (Value >> 15) & 0x00000001;
548 Объявляет — int Exponent = (Value >> 10) & 0x0000001f;
549 Объявляет — int Mantissa = Value & 0x000003ff;
551 Записывает в Exponent значение Exponent + (127 - 15)
552 Записывает в Mantissa значение Mantissa << 13
554 Возвращает asfloat((Sign << 31) | (Exponent << 23) | Mantissa)
```

<a id="sym-899761"></a>

## GetEncodedFloatValue

Plugins/VirtualProduction/Rivermax/RivermaxCore/Shaders/Private/RivermaxShaders.usf, строка 557 · function

```
float GetEncodedFloatValue(in uint Value)
```

AST · строки 557–568

```
559 Объявляет — uint LowerWord = Value & 0xFFFF;
560 Объявляет — uint Swizzled = (LowerWord << 8);
561 Обновляет Swizzled операцией += с (LowerWord >> 8) & 0xFF
563 Ветка препроцессора — #if SM6_PROFILE
564   Возвращает UintContainingFloatToFloat(Swizzled)
565   Ветка препроцессора — #else
566     Возвращает f16tof32(Swizzled)
```

<a id="sym-899762"></a>

## UE::RivermaxCore::Private::FRawSRD::GetRowNumber

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.cpp, строка 9 · function

```
uint16 UE::RivermaxCore::Private::FRawSRD::GetRowNumber() const
```

AST · строки 9–12

```
11 Возвращает ((RowNumberHigh << 8) | RowNumberLow)
```

<a id="sym-899763"></a>

## UE::RivermaxCore::Private::FRawSRD::SetRowNumber

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.cpp, строка 14 · function

```
void UE::RivermaxCore::Private::FRawSRD::SetRowNumber(uint16 RowNumber)
```

AST · строки 14–18

```
16 Записывает в RowNumberHigh значение (RowNumber >> 8) & 0xFF
17 Записывает в RowNumberLow значение RowNumber & 0xFF
```

<a id="sym-899764"></a>

## UE::RivermaxCore::Private::FRawSRD::GetOffset

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.cpp, строка 20 · function

```
uint16 UE::RivermaxCore::Private::FRawSRD::GetOffset() const
```

AST · строки 20–23

```
22 Возвращает ((OffsetHigh << 8) | OffsetLow)
```

<a id="sym-899765"></a>

## UE::RivermaxCore::Private::FRawSRD::SetOffset

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.cpp, строка 25 · function

```
void UE::RivermaxCore::Private::FRawSRD::SetOffset(uint16 Offset)
```

AST · строки 25–29

```
27 Записывает в OffsetHigh значение (Offset >> 8) & 0xFF
28 Записывает в OffsetLow значение Offset & 0xFF
```

<a id="sym-899766"></a>

## UE::RivermaxCore::Private::GetRTPHeaderPointerVideo

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.cpp, строка 31 · function

```
const uint8 * UE::RivermaxCore::Private::GetRTPHeaderPointerVideo(const uint8 * InHeader)
```

AST · строки 31–55

```
33 Вызывает check(InHeader)
35 Объявляет — static constexpr uint32 ETH_TYPE_802_1Q = 0x8100;
36 Объявляет — static constexpr uint32 ETHERTYPE_OFFSET = 12;
37 Объявляет — uint16 ETHProto = 0;
39 Вызывает FMemory::Memcpy(&ETHProto, InHeader + ETHERTYPE_OFFSET, sizeof(ETHProto))
41 Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
42   Записывает в ETHProto значение ByteSwap(ETHProto)
46 Если (ETH_TYPE_802_1Q == ETHProto)
48   Обновляет InHeader операцией += с 46
50 Иначе
52   Обновляет InHeader операцией += с 42
54 Возвращает InHeader
```

<a id="sym-899767"></a>

## UE::RivermaxCore::Private::FRTPHeader::FRTPHeader

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.cpp, строка 57 · function

```
UE::RivermaxCore::Private::FRTPHeader::FRTPHeader(const FVideoRTPHeader & VideoRTP)
```

AST · строки 57–95

```
59 Записывает в Timestamp значение 0
61 Если (VideoRTP.RTPHeader.Version != 2)
63   Завершает вызов без значения
67 Записывает в SequenceNumber значение (ByteSwap((uint16)VideoRTP.RTPHeader.ExtendedSequenceNumber) << 16) | ByteSwap((uint16)VideoRTP.RTPHeader.SequenceNumber)
68 Записывает в Timestamp значение ByteSwap(VideoRTP.RTPHeader.Timestamp)
69 Записывает в bIsMarkerBit значение VideoRTP.RTPHeader.MarkerBit
71 Записывает в SyncSouceId значение VideoRTP.RTPHeader.SynchronizationSource
72 Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
73   Записывает в SyncSouceId значение ByteSwap(SyncSouceId)
76 Записывает в SRD1.Length значение ByteSwap((uint16)VideoRTP.SRD1.Length)
77 Записывает в SRD1.DataOffset значение VideoRTP.SRD1.GetOffset()
78 Записывает в SRD1.RowNumber значение VideoRTP.SRD1.GetRowNumber()
79 Записывает в SRD1.bIsFieldOne значение VideoRTP.SRD1.FieldIdentification
80 Записывает в SRD1.bHasContinuation значение VideoRTP.SRD1.ContinuationBit
82 Если (SRD1.bHasContinuation)
84   Записывает в SRD2.Length значение ByteSwap((uint16)VideoRTP.SRD2.Length)
85   Записывает в SRD2.DataOffset значение VideoRTP.SRD2.GetOffset()
86   Записывает в SRD2.RowNumber значение VideoRTP.SRD2.GetRowNumber()
87   Записывает в SRD2.bIsFieldOne значение VideoRTP.SRD2.FieldIdentification
88   Записывает в SRD2.bHasContinuation значение VideoRTP.SRD2.ContinuationBit
90   Если (SRD2.bHasContinuation == true)
92     Вызывает UE_LOGF(LogRivermax, Verbose, "Received SRD with more than 2 SRD which isn't supported.")
```

<a id="sym-899768"></a>

## UE::RivermaxCore::Private::FRTPHeader::GetTotalPayloadSize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.cpp, строка 97 · function

```
uint16 UE::RivermaxCore::Private::FRTPHeader::GetTotalPayloadSize() const
```

AST · строки 97–106

```
99 Объявляет — uint16 PayloadSize = SRD1.Length;
100 Если (SRD1.bHasContinuation)
102   Обновляет PayloadSize операцией += с SRD2.Length
105 Возвращает PayloadSize
```

<a id="sym-899769"></a>

## UE::RivermaxCore::Private::FRTPHeader::GetLastPayloadSize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.cpp, строка 108 · function

```
uint16 UE::RivermaxCore::Private::FRTPHeader::GetLastPayloadSize() const
```

AST · строки 108–116

```
110 Если (SRD1.bHasContinuation)
112   Возвращает SRD2.Length
115 Возвращает SRD1.Length
```

<a id="sym-899770"></a>

## UE::RivermaxCore::Private::FRTPHeader::GetLastRowOffset

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.cpp, строка 118 · function

```
uint16 UE::RivermaxCore::Private::FRTPHeader::GetLastRowOffset() const
```

AST · строки 118–126

```
120 Если (SRD1.bHasContinuation)
122   Возвращает SRD2.DataOffset
125 Возвращает SRD1.DataOffset
```

<a id="sym-899771"></a>

## UE::RivermaxCore::Private::FRTPHeader::GetLastRowNumber

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.cpp, строка 128 · function

```
uint16 UE::RivermaxCore::Private::FRTPHeader::GetLastRowNumber() const
```

AST · строки 128–136

```
130 Если (SRD1.bHasContinuation)
132   Возвращает SRD2.RowNumber
135 Возвращает SRD1.RowNumber
```

<a id="sym-899772"></a>

## UE::RivermaxCore::Private::FRawSRD::GetRowNumber

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 93 · prototype

```
uint16 UE::RivermaxCore::Private::FRawSRD::GetRowNumber() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899762)

Комментарий исходника

```
Returns SRD associated row number
```

<a id="sym-899773"></a>

## UE::RivermaxCore::Private::FRawSRD::SetRowNumber

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 96 · prototype

```
void UE::RivermaxCore::Private::FRawSRD::SetRowNumber(uint16 RowNumber)
```

[Разбор связанной реализации](symbols-0900.md#sym-899763)

Комментарий исходника

```
Sets SRD associated row number
```

<a id="sym-899774"></a>

## UE::RivermaxCore::Private::FRawSRD::GetOffset

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 99 · prototype

```
uint16 UE::RivermaxCore::Private::FRawSRD::GetOffset() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899764)

Комментарий исходника

```
Returns SRD pixel offset in its associated row
```

<a id="sym-899775"></a>

## UE::RivermaxCore::Private::FRawSRD::SetOffset

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 102 · prototype

```
void UE::RivermaxCore::Private::FRawSRD::SetOffset(uint16 Offset)
```

[Разбор связанной реализации](symbols-0900.md#sym-899765)

Комментарий исходника

```
Sets SRD pixel offset in its associated row
```

<a id="sym-899776"></a>

## UE::RivermaxCore::Private::FRTPHeader::FRTPHeader

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 144 · prototype

```
UE::RivermaxCore::Private::FRTPHeader::FRTPHeader()
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-899777"></a>

## UE::RivermaxCore::Private::FRTPHeader::FRTPHeader

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 145 · prototype

```
UE::RivermaxCore::Private::FRTPHeader::FRTPHeader(const FVideoRTPHeader & VideoRTP)
```

[Разбор связанной реализации](symbols-0900.md#sym-899767)

<a id="sym-899778"></a>

## UE::RivermaxCore::Private::FRTPHeader::GetTotalPayloadSize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 148 · prototype

```
uint16 UE::RivermaxCore::Private::FRTPHeader::GetTotalPayloadSize() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899768)

Комментарий исходника

```
Returns the total payload of this RTP
```

<a id="sym-899779"></a>

## UE::RivermaxCore::Private::FRTPHeader::GetLastPayloadSize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 151 · prototype

```
uint16 UE::RivermaxCore::Private::FRTPHeader::GetLastPayloadSize() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899769)

Комментарий исходника

```
Returns the payload size of the last SRD in this RTP
```

<a id="sym-899780"></a>

## UE::RivermaxCore::Private::FRTPHeader::GetLastRowOffset

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 154 · prototype

```
uint16 UE::RivermaxCore::Private::FRTPHeader::GetLastRowOffset() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899770)

Комментарий исходника

```
Returns the row offset of the last SRD in this RTP
```

<a id="sym-899781"></a>

## UE::RivermaxCore::Private::FRTPHeader::GetLastRowNumber

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 157 · prototype

```
uint16 UE::RivermaxCore::Private::FRTPHeader::GetLastRowNumber() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899771)

Комментарий исходника

```
Returns the row number of the last SRD in this RTP
```

<a id="sym-899782"></a>

## UE::RivermaxCore::Private::GetRTPHeaderPointerVideo

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 185 · prototype

```
const uint8 * UE::RivermaxCore::Private::GetRTPHeaderPointerVideo(const uint8 * InHeader)
```

[Разбор связанной реализации](symbols-0900.md#sym-899766)

Комментарий исходника

```
Returns RTPHeader pointer from a raw ethernet packet skipping 802, IP, UDP headers.
This only works for IPv4 2110-20 video single SRD or Two-srd RTP packets.
Will not work correctly for audio, ANC, or non-standard RTP packets.
Assumes InHeader has at least 14 bytes; no bounds checking is performed.
```

<a id="sym-899783"></a>

## UE::RivermaxCore::Private::FBigEndianHeaderPacker::FBigEndianHeaderPacker

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 242 · function

```
UE::RivermaxCore::Private::FBigEndianHeaderPacker::FBigEndianHeaderPacker(uint8 * BufferToFill,int32 MaxSize,bool bClearExisting=true)
```

AST · строки 242–259

```
243 Инициализирует — : Data(BufferToFill, MaxSize) , CurrentByte(0)
246 Вызывает check(MaxSize > 0)
247 Если (bClearExisting)
250   Вызывает memset(BufferToFill, 0, MaxSize)
253 Записывает в RemainingBitsInCurrentByte значение 8
255 Ветка препроцессора — #if RIVERMAX_PACKET_DEBUG
256   Вызывает FieldsInOrder.SetNum(MaxSize)
```

<a id="sym-899784"></a>

## UE::RivermaxCore::Private::FBigEndianHeaderPacker::AddField

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 266 · function

```
void UE::RivermaxCore::Private::FBigEndianHeaderPacker::AddField(uint32 InFieldData,int32 InNumBits,const FString & DebugString)
```

AST · строки 266–273

```
268 Объявляет — FFieldInfo Field;
269 Записывает в Field.Data значение InFieldData
270 Записывает в Field.NumBits значение InNumBits
271 Записывает в Field.FieldName значение DebugString
272 Вызывает Fields.Add(MoveTemp(Field))
```

<a id="sym-899785"></a>

## UE::RivermaxCore::Private::FBigEndianHeaderPacker::AddField

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 275 · function

```
void UE::RivermaxCore::Private::FBigEndianHeaderPacker::AddField(uint32 InFieldData,int32 InNumBits)
```

Передаёт управление AddFieldInternal с аргументами InFieldData, InNumBits, false /*bClear*/. Сам вызов записан как отдельная инструкция.

AST · строки 275–278

```
277 Вызывает AddFieldInternal(InFieldData, InNumBits, false /*bClear*/)
```

<a id="sym-899786"></a>

## UE::RivermaxCore::Private::FBigEndianHeaderPacker::UpdateField

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 285 · function

```
void UE::RivermaxCore::Private::FBigEndianHeaderPacker::UpdateField(uint32 InFieldData,int32 InNumBits,int32 FieldPositionInBits,const FString & DebugString)
```

AST · строки 285–307

```
291 Вызывает check(bFinalized)
293 Объявляет — constexpr int32 SizeOfAByteInBits = 8;
295 Объявляет — int32 Offset = FieldPositionInBits / SizeOfAByteInBits;
296 Объявляет — int32 PositionInByte = (FieldPositionInBits % SizeOfAByteInBits);
297 Записывает в RemainingBitsInCurrentByte значение (PositionInByte == 0) ? SizeOfAByteInBits : SizeOfAByteInBits - PositionInByte
299 Вызывает check(FieldPositionInBits + InNumBits <= Data.Num() * 8)
300 Записывает в CurrentByte значение Offset
301 Объявляет — constexpr bool bClearExisting = true;
302 Ветка препроцессора — #if RIVERMAX_PACKET_DEBUG
303   Вызывает AddFieldInternal(InFieldData, InNumBits, bClearExisting, DebugString)
304   Ветка препроцессора — #else
305     Вызывает AddFieldInternal(InFieldData, InNumBits, bClearExisting)
```

<a id="sym-899787"></a>

## UE::RivermaxCore::Private::FBigEndianHeaderPacker::WordAlign

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 313 · function

```
void UE::RivermaxCore::Private::FBigEndianHeaderPacker::WordAlign(const int32 InWorldAlign)
```

AST · строки 313–330

```
315 Вызывает check(InWorldAlign > 0)
316 Объявляет — constexpr int32 SizeOfAByteInBits = 8;
317 Объявляет — int32 NumBits = CountFieldBits();
318 Объявляет — const int32 WordBitsToAlignTo = (InWorldAlign * SizeOfAByteInBits);
319 Объявляет — int32 BitMisalignment = NumBits % WordBitsToAlignTo;
320 Объявляет — int32 BitsToAdd = (BitMisalignment == 0) ? 0 : WordBitsToAlignTo - BitMisalignment;
322 Если (BitsToAdd > 0)
324   Ветка препроцессора — #if RIVERMAX_PACKET_DEBUG
325     Вызывает AddField(0, BitsToAdd, "WordAlign")
326     Ветка препроцессора — #else
327       Вызывает AddField(0, BitsToAdd)
```

<a id="sym-899788"></a>

## UE::RivermaxCore::Private::FBigEndianHeaderPacker::Finalize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 336 · function

```
void UE::RivermaxCore::Private::FBigEndianHeaderPacker::Finalize()
```

AST · строки 336–357

```
338 Вызывает check(!bFinalized)
340 Записывает в bFinalized значение true
342 Ветка препроцессора — #if RIVERMAX_PACKET_DEBUG
343   Перебор — for (FFieldInfo& Field : Fields)
345     Вызывает AddFieldInternal(Field.Data, Field.NumBits, false, Field.FieldName)
349 Объявляет — constexpr int32 SizeOfAByteInBits = 8;
351 Если (CurrentByte > 0 && RemainingBitsInCurrentByte == SizeOfAByteInBits)
353   Операция — CurrentByte--
354   Записывает в RemainingBitsInCurrentByte значение 0
```

<a id="sym-899789"></a>

## UE::RivermaxCore::Private::FBigEndianHeaderPacker::CountFieldBits

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 359 · function

```
int32 UE::RivermaxCore::Private::FBigEndianHeaderPacker::CountFieldBits()
```

AST · строки 359–371

```
361 Объявляет — int32 TotalBits = 0;
362 Ветка препроцессора — #if RIVERMAX_PACKET_DEBUG
363   Перебор — for (FFieldInfo& Field : Fields)
365     Обновляет TotalBits операцией += с Field.NumBits
367   Ветка препроцессора — #else
368     Записывает в TotalBits значение ((CurrentByte + 1) * 8 - RemainingBitsInCurrentByte)
370 Возвращает TotalBits
```

<a id="sym-899790"></a>

## UE::RivermaxCore::Private::FBigEndianHeaderPacker::CountBytes

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 374 · function

```
int64 UE::RivermaxCore::Private::FBigEndianHeaderPacker::CountBytes()
```

AST · строки 374–378

```
376 Объявляет — constexpr int32 SizeOfAByteInBits = 8;
377 Возвращает (CountFieldBits() + SizeOfAByteInBits - 1) / SizeOfAByteInBits
```

<a id="sym-899791"></a>

## UE::RivermaxCore::Private::FBigEndianHeaderPacker::GetFieldsInOrderByRef

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 381 · function

```
const TArray<TArray<FFieldInfo>> & UE::RivermaxCore::Private::FBigEndianHeaderPacker::GetFieldsInOrderByRef()
```

Границы Ctags · строки 381–385

```
383 Вызывает check(bFinalized)
384 Возвращает FieldsInOrder
```

<a id="sym-899792"></a>

## UE::RivermaxCore::Private::FBigEndianHeaderPacker::AddFieldInternal

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 391 · function

```
void UE::RivermaxCore::Private::FBigEndianHeaderPacker::AddFieldInternal(uint32 InFieldData,int32 InNumBits,bool bClear,const FString & DebugString)
```

AST · строки 391–455

```
396 Вызывает check(InNumBits > 0 && InNumBits <= 32)
397 Объявляет — constexpr int32 SizeOfAByteInBits = 8;
398 Объявляет — int32 BitsLeftToPack = InNumBits;
401 Цикл с условием — while (BitsLeftToPack > 0)
403   Вызывает check(CurrentByte < Data.Num())
405   Ветка препроцессора — #if RIVERMAX_PACKET_DEBUG
406     Объявляет — uint8* CurrentBytePtr = &Data[CurrentByte];
407     Ветка препроцессора — #else
409       Объявляет — uint8* CurrentBytePtr = &Data.GetData()[CurrentByte];
412   Объявляет — int32 CurrentBitsToPack = FMath::Min(BitsLeftToPack, RemainingBitsInCurrentByte);
413   Обновляет BitsLeftToPack операцией -= с CurrentBitsToPack
416   Объявляет — uint32 Mask = (1u << CurrentBitsToPack) - 1;
418   Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
420     Объявляет — uint32 BitsToWrite = (InFieldData >> BitsLeftToPack) & Mask;
421     Ветка препроцессора — #else
422       Объявляет — uint32 BitsToWrite = InFieldData & Mask;
423       Обновляет InFieldData операцией >>= с CurrentBitsToPack
426   Объявляет — int32 BitPosition = RemainingBitsInCurrentByte - CurrentBitsToPack;
427   Обновляет BitsToWrite операцией <<= с BitPosition
429   Если (bClear)
431     Объявляет — uint8 ClearMask = static_cast<uint8>(Mask) << BitPosition;
432     Обновляет *CurrentBytePtr операцией &= с ~ClearMask
435   Обновляет *CurrentBytePtr операцией |= с BitsToWrite
438   Ветка препроцессора — #if RIVERMAX_PACKET_DEBUG
439     Объявляет — FFieldInfo Field;
440     Записывает в Field.BitPosition значение BitPosition
441     Записывает в Field.NumBits значение CurrentBitsToPack
442     Записывает в Field.FieldName значение DebugString
443     Вызывает FieldsInOrder[CurrentByte].Add(MoveTemp(Field))
446   Обновляет RemainingBitsInCurrentByte операцией -= с CurrentBitsToPack
447   Если (RemainingBitsInCurrentByte == 0)
449     Записывает в RemainingBitsInCurrentByte значение SizeOfAByteInBits
450     Операция — CurrentByte++
```

<a id="sym-899793"></a>

## UE::RivermaxCore::Private::FBigEndianHeaderUnpacker::FBigEndianHeaderUnpacker

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 465 · function

```
UE::RivermaxCore::Private::FBigEndianHeaderUnpacker::FBigEndianHeaderUnpacker(const uint8 * InBuffer,int32 InMaxSize)
```

AST · строки 465–469

```
466 Инициализирует — : Data(InBuffer, InMaxSize)
468 Вызывает check(InMaxSize > 0)
```

<a id="sym-899794"></a>

## UE::RivermaxCore::Private::FBigEndianHeaderUnpacker::GetNextField

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 471 · function

```
uint32 UE::RivermaxCore::Private::FBigEndianHeaderUnpacker::GetNextField(int32 InNumBits)
```

AST · строки 471–484

```
473 Вызывает check(InNumBits > 0 && InNumBits <= 32)
474 Объявляет — uint32 Result = 0;
475 Объявляет — const int32 EndBit = CurrentBit + InNumBits;
476 Цикл — for (int32 BitIdx = CurrentBit; BitIdx < EndBit; ++BitIdx)
478   Объявляет — const int32 ByteIdx = BitIdx / 8;
479   Объявляет — const int32 BitInByte = 7 - (BitIdx % 8);
480   Записывает в Result значение (Result << 1) | ((Data[ByteIdx] >> BitInByte) & 1u)
482 Записывает в CurrentBit значение EndBit
483 Возвращает Result
```

<a id="sym-899795"></a>

## UE::RivermaxCore::Private::FBigEndianHeaderUnpacker::SkipBits

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 487 · function

```
void UE::RivermaxCore::Private::FBigEndianHeaderUnpacker::SkipBits(int32 InNumBits)
```

AST · строки 487–491

```
489 Вызывает check(InNumBits >= 0)
490 Обновляет CurrentBit операцией += с InNumBits
```

<a id="sym-899796"></a>

## UE::RivermaxCore::Private::FBigEndianHeaderUnpacker::WordAlign

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 496 · function

```
void UE::RivermaxCore::Private::FBigEndianHeaderUnpacker::WordAlign(int32 InWordSizeByte)
```

AST · строки 496–505

```
498 Вызывает check(InWordSizeByte > 0)
499 Объявляет — const int32 WordBits = InWordSizeByte * 8;
500 Объявляет — const int32 Misalignment = CurrentBit % WordBits;
501 Если (Misalignment != 0)
503   Обновляет CurrentBit операцией += с WordBits - Misalignment
```

<a id="sym-899797"></a>

## UE::RivermaxCore::Private::FBigEndianHeaderUnpacker::CanRead

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 508 · function

```
bool UE::RivermaxCore::Private::FBigEndianHeaderUnpacker::CanRead(int32 InNumBits) const
```

AST · строки 508–511

```
510 Возвращает CurrentBit + InNumBits <= Data.Num() * 8
```

<a id="sym-899798"></a>

## UE::RivermaxCore::Private::FBigEndianHeaderUnpacker::GetBitPosition

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RTPHeader.h, строка 514 · function

```
int32 UE::RivermaxCore::Private::FBigEndianHeaderUnpacker::GetBitPosition() const
```

AST · строки 514–514

```
514 Возвращает CurrentBit
```

<a id="sym-899799"></a>

## UE::RivermaxCore::ParseFrameRate

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxBoundaryMonitor.cpp, строка 20 · function

```
FFrameRate UE::RivermaxCore::ParseFrameRate(const FString & Command)
```

AST · строки 20–37

```
22 Объявляет — int32 Numerator = 1;
23 Объявляет — int32 Denominator = 1;
24 Объявляет — int32 DividerIndex = INDEX_NONE;
25 Вызывает Command.FindChar('/', DividerIndex)
26 Если (DividerIndex != INDEX_NONE)
28   Записывает в Numerator значение FCString::Atoi(*Command.Left(DividerIndex))
29   Записывает в Denominator значение FCString::Atoi(*Command.Right(DividerIndex))
31 Иначе
33   Записывает в Numerator значение FCString::Atoi(*Command)
36 Возвращает FFrameRate(Numerator, Denominator)
```

<a id="sym-899800"></a>

## UE::RivermaxCore::__anon1644bc310102

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxBoundaryMonitor.cpp, строка 45 · function

```
UE::RivermaxCore::__anon1644bc310102(const TArray<FString>& Args)
```

Лямбда AST · строки 45–58

```
44 Захват лямбды — []
46 Если (Args.Num() > 0)
48   Объявляет — const FFrameRate DesiredRate = ParseFrameRate(Args[0]);
49   Если (DesiredRate.IsValid() && DesiredRate.Numerator > 0)
51     Если (!GBoundaryListeners.Contains(DesiredRate))
53       Объявляет — IRivermaxCoreModule& RivermaxModule = FModuleManager::GetModuleChecked<IRivermaxCoreModule>("RivermaxCore");
54       Записывает в GBoundaryListeners.FindOrAdd(DesiredRate) значение RivermaxModule.GetRivermaxBoundaryMonitor().StartMonitoring(DesiredRate)
```

<a id="sym-899801"></a>

## UE::RivermaxCore::__anon1644bc310202

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxBoundaryMonitor.cpp, строка 67 · function

```
UE::RivermaxCore::__anon1644bc310202(const TArray<FString>& Args)
```

Лямбда AST · строки 67–81

```
66 Захват лямбды — []
68 Если (Args.Num() > 0)
70   Объявляет — const FFrameRate DesiredRate = ParseFrameRate(Args[0]);
71   Если (DesiredRate.IsValid() && DesiredRate.Numerator > 0)
73     Если (GBoundaryListeners.Contains(DesiredRate))
75       Объявляет — IRivermaxCoreModule& RivermaxModule = FModuleManager::GetModuleChecked<IRivermaxCoreModule>("RivermaxCore");
76       Вызывает RivermaxModule.GetRivermaxBoundaryMonitor().StopMonitoring(GBoundaryListeners[DesiredRate], DesiredRate)
77       Вызывает GBoundaryListeners.Remove(DesiredRate)
```

<a id="sym-899802"></a>

## UE::RivermaxCore::FBoundaryMonitor::FBoundaryMonitor

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxBoundaryMonitor.cpp, строка 84 · function

```
UE::RivermaxCore::FBoundaryMonitor::FBoundaryMonitor(const FFrameRate & InRate)
```

AST · строки 84–95

```
85 Инициализирует — : Rate(InRate)
87 Объявляет — IRivermaxCoreModule& RivermaxModule = FModuleManager::GetModuleChecked<IRivermaxCoreModule>("RivermaxCore");
88 Записывает в RivermaxManager значение RivermaxModule.GetRivermaxManager()
90 Записывает в bIsEnabled значение true
92 Объявляет — const FString ThreadName = FString::Printf(TEXT("Rmax_Boundary_%d/%d"), Rate.Numerator, Rate.Denominator);
93 Объявляет — constexpr uint32 StackSize = 32 * 1024;
94 Вызывает WorkingThread.Reset(FRunnableThread::Create(this, *ThreadName, StackSize, TPri_AboveNormal))
```

<a id="sym-899803"></a>

## UE::RivermaxCore::FBoundaryMonitor::~FBoundaryMonitor

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxBoundaryMonitor.cpp, строка 97 · function

```
UE::RivermaxCore::FBoundaryMonitor::~FBoundaryMonitor()
```

AST · строки 97–101

```
99 Записывает в bIsEnabled значение false
100 Вызывает WorkingThread->Kill()
```

<a id="sym-899804"></a>

## UE::RivermaxCore::FBoundaryMonitor::Run

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxBoundaryMonitor.cpp, строка 103 · function

```
uint32 UE::RivermaxCore::FBoundaryMonitor::Run()
```

AST · строки 103–141

```
105 Объявляет — uint64 LastFrameNumber = UE::RivermaxCore::GetFrameNumber(RivermaxManager->GetTime(), Rate);
106 Цикл с условием — while (bIsEnabled)
108   Объявляет — const uint64 NextFrameNumber = LastFrameNumber + 1;
109   Объявляет — const uint64 TargetTimeNanosec = UE::RivermaxCore::GetAlignmentPointFromFrameNumber(NextFrameNumber, Rate);
110   Объявляет — const uint64 CurrentPTPTime = RivermaxManager->GetTime();
111   Объявляет — const double CurrentPlatformTime = FPlatformTime::Seconds();
113   Объявляет — double TimeLeftNanosec = 0.0;
114   Если (TargetTimeNanosec >= CurrentPTPTime)
116     Записывает в TimeLeftNanosec значение TargetTimeNanosec - CurrentPTPTime
119   Объявляет — const double WaitTimeSec = FMath::Clamp(TimeLeftNanosec / 1E9, 0.0, 5.0);
120   Объявляет — const double StartTime = FPlatformTime::Seconds();
121   Объявляет — double ActualWaitTime = 0.0;
123   Объявляет — static constexpr float SleepThresholdSec = 5.0f * (1.0f / 1000.0f);
124   Объявляет — static constexpr float SpinningTimeSec = 2.0f * (1.0f / 1000.0f);
125   Если (WaitTimeSec > SleepThresholdSec)
127     Вызывает FPlatformProcess::SleepNoStats(WaitTimeSec - SpinningTimeSec)
130   Цикл с условием — while (FPlatformTime::Seconds() < (CurrentPlatformTime + WaitTimeSec))
132     Вызывает FPlatformProcess::SleepNoStats(0.f)
136   Вызывает TRACE_BOOKMARK(TEXT("%d/%d: Frame %llu"), Rate.Numerator, Rate.Denominator, NextFrameNumber)
137   Записывает в LastFrameNumber значение NextFrameNumber
140 Возвращает 0
```

<a id="sym-899805"></a>

## UE::RivermaxCore::FRivermaxBoundaryMonitor::~FRivermaxBoundaryMonitor

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxBoundaryMonitor.cpp, строка 143 · function

```
UE::RivermaxCore::FRivermaxBoundaryMonitor::~FRivermaxBoundaryMonitor()
```

AST · строки 143–147

```
145 Объявляет — constexpr bool bEnableMonitoring = false;
146 Вызывает EnableMonitoring(bEnableMonitoring)
```

<a id="sym-899806"></a>

## UE::RivermaxCore::FRivermaxBoundaryMonitor::EnableMonitoring

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxBoundaryMonitor.cpp, строка 149 · function

```
void UE::RivermaxCore::FRivermaxBoundaryMonitor::EnableMonitoring(bool bEnable)
```

AST · строки 149–171

```
151 Объявляет — IRivermaxCoreModule* RivermaxModule = FModuleManager::GetModulePtr<IRivermaxCoreModule>("RivermaxCore");
152 Если (RivermaxModule && RivermaxModule->GetRivermaxManager()->IsLibraryInitialized())
154   Если (bEnable != bIsEnabled)
156     Записывает в bIsEnabled значение bEnable
158     Перебор — for (const TTuple<FFrameRate, TArray<FGuid>>& Listener : ListenersMap)
160       Если (bIsEnabled)
162         Вызывает StartMonitor(Listener.Key)
164       Иначе
166         Вызывает StopMonitor(Listener.Key)
```

<a id="sym-899807"></a>

## UE::RivermaxCore::FRivermaxBoundaryMonitor::StartMonitoring

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxBoundaryMonitor.cpp, строка 173 · function

```
FGuid UE::RivermaxCore::FRivermaxBoundaryMonitor::StartMonitoring(const FFrameRate & FrameRate)
```

AST · строки 173–184

```
175 Объявляет — const FGuid NewListener = FGuid::NewGuid();
176 Вызывает ListenersMap.FindOrAdd(FrameRate).Add(NewListener)
178 Если (bIsEnabled)
180   Вызывает StartMonitor(FrameRate)
183 Возвращает NewListener
```

<a id="sym-899808"></a>

## UE::RivermaxCore::FRivermaxBoundaryMonitor::StopMonitoring

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxBoundaryMonitor.cpp, строка 186 · function

```
void UE::RivermaxCore::FRivermaxBoundaryMonitor::StopMonitoring(const FGuid & Requester,const FFrameRate & FrameRate)
```

AST · строки 186–200

```
188 Объявляет — bool bNoMoreListeners = false;
189 Если (TArray<FGuid>* Listeners = ListenersMap.Find(FrameRate))
191   Вызывает Listeners->RemoveSingleSwap(Requester)
192   Записывает в bNoMoreListeners значение Listeners->Num() <= 0
195 Если (bNoMoreListeners)
197   Вызывает ListenersMap.Remove(FrameRate)
198   Вызывает StopMonitor(FrameRate)
```

<a id="sym-899809"></a>

## UE::RivermaxCore::FRivermaxBoundaryMonitor::StartMonitor

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxBoundaryMonitor.cpp, строка 202 · function

```
void UE::RivermaxCore::FRivermaxBoundaryMonitor::StartMonitor(const FFrameRate & FrameRate)
```

AST · строки 202–208

```
204 Если (!MonitorMap.Contains(FrameRate))
206   Вызывает MonitorMap.Add(FrameRate, MakeUnique<FBoundaryMonitor>(FrameRate))
```

<a id="sym-899810"></a>

## UE::RivermaxCore::FRivermaxBoundaryMonitor::StopMonitor

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxBoundaryMonitor.cpp, строка 210 · function

```
void UE::RivermaxCore::FRivermaxBoundaryMonitor::StopMonitor(const FFrameRate & FrameRate)
```

AST · строки 210–219

```
212 Объявляет — TUniquePtr<FBoundaryMonitor>* Monitor = MonitorMap.Find(FrameRate);
213 Если (Monitor)
215   Вызывает (*Monitor).Reset()
218 Вызывает MonitorMap.Remove(FrameRate)
```

<a id="sym-899811"></a>

## UE::RivermaxCore::FBoundaryMonitor::FBoundaryMonitor

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxBoundaryMonitor.h, строка 20 · prototype

```
UE::RivermaxCore::FBoundaryMonitor::FBoundaryMonitor(const FFrameRate & Rate)
```

[Разбор связанной реализации](symbols-0900.md#sym-899802)

<a id="sym-899812"></a>

## UE::RivermaxCore::FBoundaryMonitor::~FBoundaryMonitor

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxBoundaryMonitor.h, строка 21 · prototype

```
UE::RivermaxCore::FBoundaryMonitor::~FBoundaryMonitor()
```

[Разбор связанной реализации](symbols-0900.md#sym-899803)

<a id="sym-899813"></a>

## UE::RivermaxCore::FBoundaryMonitor::Run

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxBoundaryMonitor.h, строка 24 · prototype

```
uint32 UE::RivermaxCore::FBoundaryMonitor::Run()
```

[Разбор связанной реализации](symbols-0900.md#sym-899804)

Комментарий исходника

```
~ Begin FRunnable interface
```

<a id="sym-899814"></a>

## UE::RivermaxCore::FRivermaxBoundaryMonitor::~FRivermaxBoundaryMonitor

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxBoundaryMonitor.h, строка 49 · prototype

```
UE::RivermaxCore::FRivermaxBoundaryMonitor::~FRivermaxBoundaryMonitor()
```

[Разбор связанной реализации](symbols-0900.md#sym-899805)

<a id="sym-899815"></a>

## UE::RivermaxCore::FRivermaxBoundaryMonitor::EnableMonitoring

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxBoundaryMonitor.h, строка 53 · prototype

```
void UE::RivermaxCore::FRivermaxBoundaryMonitor::EnableMonitoring(bool bEnable)
```

[Разбор связанной реализации](symbols-0900.md#sym-899806)

Комментарий исходника

```
~ Begin IRivermaxBoundaryMonitor interface
```

<a id="sym-899816"></a>

## UE::RivermaxCore::FRivermaxBoundaryMonitor::StartMonitoring

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxBoundaryMonitor.h, строка 54 · prototype

```
FGuid UE::RivermaxCore::FRivermaxBoundaryMonitor::StartMonitoring(const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0900.md#sym-899807)

<a id="sym-899817"></a>

## UE::RivermaxCore::FRivermaxBoundaryMonitor::StopMonitoring

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxBoundaryMonitor.h, строка 55 · prototype

```
void UE::RivermaxCore::FRivermaxBoundaryMonitor::StopMonitoring(const FGuid & Requester,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0900.md#sym-899808)

<a id="sym-899818"></a>

## UE::RivermaxCore::FRivermaxBoundaryMonitor::StartMonitor

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxBoundaryMonitor.h, строка 61 · prototype

```
void UE::RivermaxCore::FRivermaxBoundaryMonitor::StartMonitor(const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0900.md#sym-899809)

Комментарий исходника

```
Starts monitoring a given frame rate
```

<a id="sym-899819"></a>

## UE::RivermaxCore::FRivermaxBoundaryMonitor::StopMonitor

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxBoundaryMonitor.h, строка 64 · prototype

```
void UE::RivermaxCore::FRivermaxBoundaryMonitor::StopMonitor(const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0900.md#sym-899810)

Комментарий исходника

```
Stops monitoring a given frame rate
```

<a id="sym-899820"></a>

## FRivermaxCoreModule::StartupModule

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxCoreModule.cpp, строка 22 · function

```
void FRivermaxCoreModule::StartupModule()
```

AST · строки 22–27

```
24 Записывает в RivermaxManager значение MakeShared<UE::RivermaxCore::Private::FRivermaxManager>()
25 Записывает в BoundaryMonitor значение MakeUnique<UE::RivermaxCore::FRivermaxBoundaryMonitor>()
26 Вызывает RivermaxManager->OnPostRivermaxManagerInit().AddRaw(this, &FRivermaxCoreModule::OnRivermaxManagerInitialized)
```

<a id="sym-899821"></a>

## FRivermaxCoreModule::ShutdownModule

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxCoreModule.cpp, строка 29 · function

```
void FRivermaxCoreModule::ShutdownModule()
```

Передаёт управление BoundaryMonitor->EnableMonitoring с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает BoundaryMonitor->EnableMonitoring(false)
```

<a id="sym-899822"></a>

## FRivermaxCoreModule::CreateInputStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxCoreModule.cpp, строка 34 · function

```
TUniquePtr<UE::RivermaxCore::IRivermaxInputStream> FRivermaxCoreModule::CreateInputStream(UE::RivermaxCore::ERivermaxStreamType StreamType,const TArray<char> & InSDPDescription)
```

AST · строки 34–49

```
36 Объявляет — using namespace UE::RivermaxCore::Private;
37 Выбор ветви — switch (StreamType)
39   Ветка UE::RivermaxCore::ERivermaxStreamType::ST2110_20
40     Возвращает MakeUnique<FRivermaxInputVideoStream>()
41   Ветка UE::RivermaxCore::ERivermaxStreamType::ST2110_40
42   Ветка UE::RivermaxCore::ERivermaxStreamType::ST2110_40_TC
43     Возвращает MakeUnique<FRivermaxInputAncStream>()
44   Ветка UE::RivermaxCore::ERivermaxStreamType::ST2110_30
45   Ветка default
46     Вызывает UE_LOG(LogRivermax, Warning, TEXT("CreateInputStream: Stream type %d is not supported."), (int32)StreamType)
47     Возвращает nullptr
```

<a id="sym-899823"></a>

## FRivermaxCoreModule::CreateOutputStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxCoreModule.cpp, строка 51 · function

```
TUniquePtr<UE::RivermaxCore::IRivermaxOutputStream> FRivermaxCoreModule::CreateOutputStream(UE::RivermaxCore::ERivermaxStreamType StreamType,const TArray<char> & InSDPDescription)
```

AST · строки 51–64

```
53 Объявляет — using namespace UE::RivermaxCore::Private;
54 Выбор ветви — switch (StreamType)
56   Ветка UE::RivermaxCore::ERivermaxStreamType::ST2110_20
57     Возвращает MakeUnique<FRivermaxOutputStreamVideo>(InSDPDescription)
58   Ветка UE::RivermaxCore::ERivermaxStreamType::ST2110_40_TC
59     Возвращает MakeUnique<FRivermaxOutputStreamAncTimecode>(InSDPDescription)
60   Ветка UE::RivermaxCore::ERivermaxStreamType::ST2110_30
61   Ветка default
62     Возвращает nullptr
```

<a id="sym-899824"></a>

## FRivermaxCoreModule::GetRivermaxManager

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxCoreModule.cpp, строка 66 · function

```
TSharedPtr<UE::RivermaxCore::IRivermaxManager> FRivermaxCoreModule::GetRivermaxManager()
```

AST · строки 66–69

```
68 Возвращает RivermaxManager
```

<a id="sym-899825"></a>

## FRivermaxCoreModule::GetRivermaxBoundaryMonitor

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxCoreModule.cpp, строка 71 · function

```
UE::RivermaxCore::IRivermaxBoundaryMonitor & FRivermaxCoreModule::GetRivermaxBoundaryMonitor()
```

Границы Ctags · строки 71–74

```
73 Возвращает *BoundaryMonitor
```

<a id="sym-899826"></a>

## FRivermaxCoreModule::OnRivermaxManagerInitialized

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxCoreModule.cpp, строка 76 · function

```
void FRivermaxCoreModule::OnRivermaxManagerInitialized()
```

AST · строки 76–90

```
78 Объявляет — FConsoleVariableDelegate OnBoundaryMonitorEnableValueChanged = FConsoleVariableDelegate::CreateLambda([](IConsoleVariable* CVar) { IRivermaxCoreModule* RivermaxModule = FModuleManager::GetModulePtr<IRivermaxCoreModule>("RivermaxCore"); if (RivermaxModule) { RivermaxModule->GetRivermaxBoundaryMonitor().EnableMonitoring(CVar->GetBool()); } });
86 Вызывает CVarRivermaxEnableBoundaryMonitor.AsVariable()->SetOnChangedCallback(OnBoundaryMonitorEnableValueChanged)
88 Объявляет — const bool bDoEnable = CVarRivermaxEnableBoundaryMonitor.GetValueOnGameThread() == 1;
89 Вызывает BoundaryMonitor->EnableMonitoring(bDoEnable)
```

<a id="sym-899827"></a>

## FRivermaxCoreModule::OnRivermaxManagerInitialized::__anon6d68efb40102

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxCoreModule.cpp, строка 79 · function

```
FRivermaxCoreModule::OnRivermaxManagerInitialized::__anon6d68efb40102(IConsoleVariable* CVar)
```

Лямбда AST · строки 79–85

```
78 Захват лямбды — []
80 Объявляет — IRivermaxCoreModule* RivermaxModule = FModuleManager::GetModulePtr<IRivermaxCoreModule>("RivermaxCore");
81 Если (RivermaxModule)
83   Вызывает RivermaxModule->GetRivermaxBoundaryMonitor().EnableMonitoring(CVar->GetBool())
```

<a id="sym-899828"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxCoreModule.cpp, строка 92 · prototype

```
IMPLEMENT_MODULE(FRivermaxCoreModule,RivermaxCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-899829"></a>

## FRivermaxCoreModule::StartupModule

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxCoreModule.h, строка 20 · prototype

```
void FRivermaxCoreModule::StartupModule()
```

[Разбор связанной реализации](symbols-0900.md#sym-899820)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-899830"></a>

## FRivermaxCoreModule::ShutdownModule

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxCoreModule.h, строка 21 · prototype

```
void FRivermaxCoreModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0900.md#sym-899821)

<a id="sym-899831"></a>

## FRivermaxCoreModule::CreateInputStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxCoreModule.h, строка 25 · prototype

```
TUniquePtr<UE::RivermaxCore::IRivermaxInputStream> FRivermaxCoreModule::CreateInputStream(UE::RivermaxCore::ERivermaxStreamType,const TArray<char> & InSDPDescription)
```

[Разбор связанной реализации](symbols-0900.md#sym-899822)

Комментарий исходника

```
~ Begin IRivermaxCoreModule interface
```

<a id="sym-899832"></a>

## FRivermaxCoreModule::CreateOutputStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxCoreModule.h, строка 26 · prototype

```
TUniquePtr<UE::RivermaxCore::IRivermaxOutputStream> FRivermaxCoreModule::CreateOutputStream(UE::RivermaxCore::ERivermaxStreamType,const TArray<char> & InSDPDescription)
```

[Разбор связанной реализации](symbols-0900.md#sym-899823)

<a id="sym-899833"></a>

## FRivermaxCoreModule::GetRivermaxManager

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxCoreModule.h, строка 27 · prototype

```
TSharedPtr<UE::RivermaxCore::IRivermaxManager> FRivermaxCoreModule::GetRivermaxManager()
```

[Разбор связанной реализации](symbols-0900.md#sym-899824)

<a id="sym-899834"></a>

## FRivermaxCoreModule::GetRivermaxBoundaryMonitor

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxCoreModule.h, строка 28 · prototype

```
UE::RivermaxCore::IRivermaxBoundaryMonitor & FRivermaxCoreModule::GetRivermaxBoundaryMonitor()
```

[Разбор связанной реализации](symbols-0900.md#sym-899825)

<a id="sym-899835"></a>

## FRivermaxCoreModule::OnRivermaxManagerInitialized

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxCoreModule.h, строка 34 · prototype

```
void FRivermaxCoreModule::OnRivermaxManagerInitialized()
```

[Разбор связанной реализации](symbols-0900.md#sym-899826)

Комментарий исходника

```
Called when manager has finished initializing
```

<a id="sym-899836"></a>

## UE::RivermaxCore::Private::FRivermaxDeviceFinder::FRivermaxDeviceFinder

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxDeviceFinder.cpp, строка 29 · function

```
UE::RivermaxCore::Private::FRivermaxDeviceFinder::FRivermaxDeviceFinder()
```

Передаёт управление FindDevices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает FindDevices()
```

<a id="sym-899837"></a>

## UE::RivermaxCore::Private::FRivermaxDeviceFinder::IsValidIP

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxDeviceFinder.cpp, строка 34 · function

```
bool UE::RivermaxCore::Private::FRivermaxDeviceFinder::IsValidIP(const FString & SourceIP) const
```

AST · строки 34–75

```
36 Объявляет — const uint32 IPHash = GetTypeHash(SourceIP);
37 Если (FQueriedIPInfo* FoundQuery = QueriesCache.Find(IPHash))
39   Возвращает FoundQuery->bIsValidIP
42 Объявляет — TArray<FString> SourceTokens;
43 Объявляет — bool bIsValid = SourceIP.ParseIntoArray(SourceTokens, TEXT("."), false /*CullEmpty*/) == 4;
44 Если (bIsValid)
46   Перебор — for (const FString& Token : SourceTokens)
48     Если (!FCString::IsNumeric(*Token))
51       Цикл — for (int32 Index = 0; Index < Token.Len(); ++Index)
53         Объявляет — const TCHAR& Character = Token[Index];
54         Если (!(FChar::IsDigit(Character) || Character == '*' || Character == '?'))
56           Записывает в bIsValid значение false
57           Выходит из ближайшего цикла или switch — break;
61       Если (!bIsValid)
63         Выходит из ближайшего цикла или switch — break;
69 Объявляет — FQueriedIPInfo& FoundQuery = QueriesCache.FindOrAdd(IPHash);
70 Записывает в FoundQuery.bIsValidIP значение bIsValid
71 Записывает в FoundQuery.SourceIP значение SourceIP
72 Записывает в FoundQuery.Tokens значение MoveTemp(SourceTokens)
74 Возвращает bIsValid
```

<a id="sym-899838"></a>

## UE::RivermaxCore::Private::FRivermaxDeviceFinder::ResolveIP

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxDeviceFinder.cpp, строка 77 · function

```
bool UE::RivermaxCore::Private::FRivermaxDeviceFinder::ResolveIP(const FString & SourceIP,FString & OutDeviceIP) const
```

AST · строки 77–131

```
79 Если (IsValidIP(SourceIP))
81   Объявляет — const uint32 IPHash = GetTypeHash(SourceIP);
82   Объявляет — FQueriedIPInfo& FoundQuery = QueriesCache[IPHash];
83   Если (FoundQuery.ResolvedDeviceIPHash.IsSet())
86     Записывает в OutDeviceIP значение DevicesCache[FoundQuery.ResolvedDeviceIPHash.GetValue()].DeviceIP
87     Возвращает true
90   Перебор — for (const FRivermaxDeviceInfo& Device : Devices)
92     Объявляет — const uint32 DeviceIPHash = GetTypeHash(Device.InterfaceAddress);
93     Если (DevicesCache.Contains(DeviceIPHash) == false)
95       Объявляет — FDeviceInfo& NewDevice = DevicesCache.FindOrAdd(DeviceIPHash);
96       Записывает в NewDevice.DeviceIP значение Device.InterfaceAddress
97       Вызывает verify(FIPv4Address::Parse(NewDevice.DeviceIP, NewDevice.Address))
98       Записывает в NewDevice.AddressTokens[0] значение NewDevice.Address.A
99       Записывает в NewDevice.AddressTokens[1] значение NewDevice.Address.B
100       Записывает в NewDevice.AddressTokens[2] значение NewDevice.Address.C
101       Записывает в NewDevice.AddressTokens[3] значение NewDevice.Address.D
104       Вызывает NewDevice.DeviceIP.ParseIntoArray(NewDevice.Tokens, TEXT("."), false /*CullEmpty*/)
107     Объявляет — const FDeviceInfo& CachedDevice = DevicesCache[DeviceIPHash];
109     Объявляет — bool bMatchingDeviceFound = true;
110     Цикл — for (int32 TokenIndex = 0; TokenIndex < 4; ++TokenIndex)
112       Объявляет — const FString& DesiredToken = FoundQuery.Tokens[TokenIndex];
113       Объявляет — const FString& DeviceToken = CachedDevice.Tokens[TokenIndex];
114       Если (!DeviceToken.MatchesWildcard(DesiredToken))
116         Записывает в bMatchingDeviceFound значение false
117         Выходит из ближайшего цикла или switch — break;
121     Если (bMatchingDeviceFound)
123       Записывает в FoundQuery.ResolvedDeviceIPHash значение DeviceIPHash
124       Записывает в OutDeviceIP значение CachedDevice.DeviceIP
125       Возвращает true
130 Возвращает false
```

<a id="sym-899839"></a>

## UE::RivermaxCore::Private::FRivermaxDeviceFinder::GetDevices

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxDeviceFinder.cpp, строка 133 · function

```
TConstArrayView<FRivermaxDeviceInfo> UE::RivermaxCore::Private::FRivermaxDeviceFinder::GetDevices() const
```

AST · строки 133–136

```
135 Возвращает Devices
```

<a id="sym-899840"></a>

## UE::RivermaxCore::Private::FRivermaxDeviceFinder::FindDevices

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxDeviceFinder.cpp, строка 138 · function

```
void UE::RivermaxCore::Private::FRivermaxDeviceFinder::FindDevices()
```

AST · строки 138–279

```
140 Ветка препроцессора — #if PLATFORM_WINDOWS
141   Объявляет — constexpr ULONG Flags = GAA_FLAG_INCLUDE_PREFIX | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_DNS_SERVER | GAA_FLAG_SKIP_FRIENDLY_NAME;
142   Объявляет — constexpr ULONG Family = AF_INET;
146   Объявляет — ULONG Size = 0;
147   Объявляет — ULONG Result = GetAdaptersAddresses(Family, Flags, NULL, NULL, &Size);
149   Если (Result != ERROR_BUFFER_OVERFLOW)
151     Завершает вызов без значения
154   Объявляет — PIP_ADAPTER_ADDRESSES AdapterAddresses = (PIP_ADAPTER_ADDRESSES)FMemory::Malloc(Size);
157   Записывает в Result значение GetAdaptersAddresses(Family, Flags, NULL, AdapterAddresses, &Size)
159   Если (Result == ERROR_SUCCESS)
162     Цикл — for (PIP_ADAPTER_ADDRESSES AdapterAddress = AdapterAddresses; AdapterAddress != NULL; AdapterAddress = AdapterAddress->Next)
164       Если (AdapterAddress->OperStatus == IfOperStatusUp)
166         Объявляет — const auto AdapterFilterFunc = [](const FString& Description) -> bool { // We could also look for Mellanox but it would also include management port which we would need to discard if (Description.Contains(TEXT("ConnectX"))) { return true; } return false; };
177         Объявляет — const FString Description = StringCast<TCHAR>(AdapterAddress->Description).Get();
178         Если (AdapterFilterFunc(Description))
180           Цикл — for (PIP_ADAPTER_UNICAST_ADDRESS UnicastAddress = AdapterAddress->FirstUnicastAddress; UnicastAddress != NULL; UnicastAddress = UnicastAddress->Next)
182             Объявляет — sockaddr_storage* RawAddress = reinterpret_cast<sockaddr_storage*>(UnicastAddress->Address.lpSockaddr);
185             Если (RawAddress->ss_family == AF_INET)
187               Объявляет — const sockaddr* AdapterUniAddress = reinterpret_cast<const sockaddr*>(RawAddress);
188               Объявляет — char IPString[NI_MAXHOST];
189               Если (getnameinfo(AdapterUniAddress, sizeof(sockaddr_in), IPString, NI_MAXHOST, nullptr, 0, NI_NUMERICHOST) == 0)
191                 Объявляет — FRivermaxDeviceInfo NewDevice;
192                 Записывает в NewDevice.Description значение Description
193                 Записывает в NewDevice.InterfaceAddress значение StringCast<TCHAR>(IPString).Get()
195                 Вызывает UE_LOGF(LogRivermax, Log, "Found adapter: Name: '%ls', IP: '%ls'", *NewDevice.Description, *NewDevice.InterfaceAddress)
196                 Вызывает Devices.Add(MoveTemp(NewDevice))
205   Вызывает FMemory::Free(AdapterAddresses)
207   Ветка препроцессора — #elif PLATFORM_LINUX
211     Объявляет — struct ifaddrs* InterfaceList = nullptr;
212     Если (getifaddrs(&InterfaceList) != 0)
214       Вызывает UE_LOG(LogRivermax, Warning, TEXT("getifaddrs() failed: no Rivermax devices found."))
215       Завершает вызов без значения
218     Цикл — for (struct ifaddrs* Interface = InterfaceList; Interface != nullptr; Interface = Interface->ifa_next)
221       Если (Interface->ifa_addr == nullptr || Interface->ifa_addr->sa_family != AF_INET)
223         Переходит к следующей итерации — continue;
227       Если (!(Interface->ifa_flags & IFF_UP) || !(Interface->ifa_flags & IFF_RUNNING))
229         Переходит к следующей итерации — continue;
232       Объявляет — const FString InterfaceName = UTF8_TO_TCHAR(Interface->ifa_name);
236       Объявляет — const FString VendorPath = FString::Printf(TEXT("/sys/class/net/%s/device/vendor"), *InterfaceName);
237       Объявляет — const int VendorFd = open(TCHAR_TO_UTF8(*VendorPath), O_RDONLY);
238       Если (VendorFd < 0)
242         Переходит к следующей итерации — continue;
244       Объявляет — char VendorBuf[32] = {};
245       Объявляет — const ssize_t BytesRead = read(VendorFd, VendorBuf, sizeof(VendorBuf) - 1);
246       Вызывает close(VendorFd)
247       Если (BytesRead <= 0)
249         Переходит к следующей итерации — continue;
252       Записывает в VendorBuf[strcspn(VendorBuf, "\n\r")] значение '\0'
255       Объявляет — constexpr int32 MellanoxVendorID = 0x15b3;
256       Объявляет — const int32 VendorID = static_cast<int32>(strtol(VendorBuf, nullptr, 0));
257       Если (VendorID != MellanoxVendorID)
259         Переходит к следующей итерации — continue;
263       Объявляет — const sockaddr_in* SockAddr = reinterpret_cast<const sockaddr_in*>(Interface->ifa_addr);
264       Объявляет — char IPString[INET_ADDRSTRLEN];
265       Если (inet_ntop(AF_INET, &SockAddr->sin_addr, IPString, INET_ADDRSTRLEN) != nullptr)
267         Объявляет — FRivermaxDeviceInfo NewDevice;
268         Записывает в NewDevice.Description значение FString::Printf(TEXT("ConnectX (%s)"), *InterfaceName)
269         Записывает в NewDevice.InterfaceAddress значение UTF8_TO_TCHAR(IPString)
271         Вызывает UE_LOG(LogRivermax, Log, TEXT("Found adapter: Name: '%s', IP: '%s'"), *NewDevice.Description, *NewDevice.InterfaceAddress)
272         Вызывает Devices.Add(MoveTemp(NewDevice))
276     Вызывает freeifaddrs(InterfaceList)
```

<a id="sym-899841"></a>

## UE::RivermaxCore::Private::FRivermaxDeviceFinder::FindDevices::__anon5e44772d0102

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxDeviceFinder.cpp, строка 167 · function

```
bool UE::RivermaxCore::Private::FRivermaxDeviceFinder::FindDevices::__anon5e44772d0102(const FString& Description)
```

Лямбда AST · строки 167–175

```
166 Захват лямбды — []
169 Если (Description.Contains(TEXT("ConnectX")))
171   Возвращает true
174 Возвращает false
```

<a id="sym-899842"></a>

## UE::RivermaxCore::Private::FRivermaxDeviceFinder::FRivermaxDeviceFinder

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxDeviceFinder.h, строка 16 · prototype

```
UE::RivermaxCore::Private::FRivermaxDeviceFinder::FRivermaxDeviceFinder()
```

[Разбор связанной реализации](symbols-0900.md#sym-899836)

<a id="sym-899843"></a>

## UE::RivermaxCore::Private::FRivermaxDeviceFinder::IsValidIP

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxDeviceFinder.h, строка 19 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxDeviceFinder::IsValidIP(const FString & SourceIP) const
```

[Разбор связанной реализации](symbols-0900.md#sym-899837)

Комментарий исходника

```
Tests whether provided string is a valid IP, containing 4 numeric values or wildcard (*) separated by dots.
```

<a id="sym-899844"></a>

## UE::RivermaxCore::Private::FRivermaxDeviceFinder::ResolveIP

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxDeviceFinder.h, строка 22 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxDeviceFinder::ResolveIP(const FString & SourceIP,FString & OutDeviceIP) const
```

[Разбор связанной реализации](symbols-0900.md#sym-899838)

Комментарий исходника

```
Resolves IP to a found Rivermax device interface.
```

<a id="sym-899845"></a>

## UE::RivermaxCore::Private::FRivermaxDeviceFinder::GetDevices

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxDeviceFinder.h, строка 25 · prototype

```
TConstArrayView<FRivermaxDeviceInfo> UE::RivermaxCore::Private::FRivermaxDeviceFinder::GetDevices() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899839)

Комментарий исходника

```
Returns list of found devices that can be used
```

<a id="sym-899846"></a>

## UE::RivermaxCore::Private::FRivermaxDeviceFinder::FindDevices

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxDeviceFinder.h, строка 30 · prototype

```
void UE::RivermaxCore::Private::FRivermaxDeviceFinder::FindDevices()
```

[Разбор связанной реализации](symbols-0900.md#sym-899840)

Комментарий исходника

```
Find all interfaces available
```

<a id="sym-899847"></a>

## UE::RivermaxCore::FStandardVideoFormat::GetVideoFormatInfo

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFormats.cpp, строка 27 · function

```
FVideoFormatInfo UE::RivermaxCore::FStandardVideoFormat::GetVideoFormatInfo(ESamplingType SamplingType)
```

AST · строки 27–35

```
29 Если (const FVideoFormatInfo* FoundInfo = AllSamplingTypes.FindByPredicate([SamplingType](const FVideoFormatInfo& Other) { return Other.Sampling == SamplingType; }))
31   Возвращает *FoundInfo
34 Возвращает FVideoFormatInfo()
```

<a id="sym-899848"></a>

## UE::RivermaxCore::FStandardVideoFormat::GetVideoFormatInfo::__anond8081e610102

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFormats.cpp, строка 29 · function

```
UE::RivermaxCore::FStandardVideoFormat::GetVideoFormatInfo::__anond8081e610102(const FVideoFormatInfo& Other)
```

Лямбда AST · строки 29–29

```
29 Захват лямбды — [SamplingType]
29 Возвращает Other.Sampling == SamplingType
```

<a id="sym-899849"></a>

## UE::RivermaxCore::FStandardVideoFormat::IsRGB

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFormats.cpp, строка 37 · function

```
bool UE::RivermaxCore::FStandardVideoFormat::IsRGB(ESamplingType SamplingType)
```

AST · строки 37–54

```
39 Выбор ветви — switch (SamplingType)
41   Ветка ESamplingType::RGB_8bit
42   Ветка ESamplingType::RGB_10bit
43   Ветка ESamplingType::RGB_12bit
44   Ветка ESamplingType::RGB_16bit
45   Ветка ESamplingType::RGB_16bitFloat
47     Возвращает true
49   Ветка default
51     Возвращает false
53 Операция — ;
```

<a id="sym-899850"></a>

## UE::RivermaxCore::FStandardVideoFormat::IsYUV

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFormats.cpp, строка 56 · function

```
bool UE::RivermaxCore::FStandardVideoFormat::IsYUV(ESamplingType SamplingType)
```

AST · строки 56–78

```
58 Выбор ветви — switch (SamplingType)
60   Ветка ESamplingType::YUV422_8bit
61   Ветка ESamplingType::YUV422_10bit
62   Ветка ESamplingType::YUV422_12bit
63   Ветка ESamplingType::YUV422_16bit
64   Ветка ESamplingType::YUV422_16bitFloat
65   Ветка ESamplingType::YUV444_8bit
66   Ветка ESamplingType::YUV444_10bit
67   Ветка ESamplingType::YUV444_12bit
68   Ветка ESamplingType::YUV444_16bit
69   Ветка ESamplingType::YUV444_16bitFloat
71     Возвращает true
73   Ветка default
75     Возвращает false
77 Операция — ;
```

<a id="sym-899851"></a>

## UE::RivermaxCore::FStandardVideoFormat::IsYUV422

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFormats.cpp, строка 80 · function

```
bool UE::RivermaxCore::FStandardVideoFormat::IsYUV422(ESamplingType SamplingType)
```

AST · строки 80–97

```
82 Выбор ветви — switch (SamplingType)
84   Ветка ESamplingType::YUV422_8bit
85   Ветка ESamplingType::YUV422_10bit
86   Ветка ESamplingType::YUV422_12bit
87   Ветка ESamplingType::YUV422_16bit
88   Ветка ESamplingType::YUV422_16bitFloat
90     Возвращает true
92   Ветка default
94     Возвращает false
96 Операция — ;
```

<a id="sym-899852"></a>

## UE::RivermaxCore::FStandardVideoFormat::IsYUV444

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFormats.cpp, строка 99 · function

```
bool UE::RivermaxCore::FStandardVideoFormat::IsYUV444(ESamplingType SamplingType)
```

AST · строки 99–116

```
101 Выбор ветви — switch (SamplingType)
103   Ветка ESamplingType::YUV444_8bit
104   Ветка ESamplingType::YUV444_10bit
105   Ветка ESamplingType::YUV444_12bit
106   Ветка ESamplingType::YUV444_16bit
107   Ветка ESamplingType::YUV444_16bitFloat
109     Возвращает true
111   Ветка default
113     Возвращает false
115 Операция — ;
```

<a id="sym-899853"></a>

## UE::RivermaxCore::Private::FGPUAllocator::FGPUAllocator

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.cpp, строка 28 · function

```
UE::RivermaxCore::Private::FGPUAllocator::FGPUAllocator(int32 InDesiredFrameSize,FOnFrameDataCopiedDelegate InOnDataCopiedDelegate)
```

AST · строки 28–32

```
29 Инициализирует — : Super(InDesiredFrameSize, InOnDataCopiedDelegate)
30 Пустое тело функции.
```

<a id="sym-899854"></a>

## UE::RivermaxCore::Private::FGPUAllocator::Allocate

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.cpp, строка 34 · function

```
bool UE::RivermaxCore::Private::FGPUAllocator::Allocate(int32 FrameCount,bool bAlignFrameMemory)
```

AST · строки 34–164

```
37 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Rmax::GPUAllocation)
39 Объявляет — FCUDAModule& CudaModule = FModuleManager::GetModuleChecked<FCUDAModule>("CUDA");
40 Вызывает CudaModule.DriverAPI()->cuCtxPushCurrent(CudaModule.GetCudaContext())
43 Объявляет — const int GPUIndex = CudaModule.GetCudaDeviceIndex();
44 Объявляет — CUdevice CudaDevice;
45 Объявляет — CUresult Status = CudaModule.DriverAPI()->cuDeviceGet(&CudaDevice, GPUIndex);
46 Если (Status != CUDA_SUCCESS)
48   Вызывает UE_LOGF(LogRivermax, Warning, "Can't allocate GPUMemory. Failed to get a Cuda device for GPU %d. Status: %d", GPUIndex, Status)
49   Возвращает false
52 Объявляет — CUmemAllocationProp AllocationProperties = {};
53 Записывает в AllocationProperties.type значение CU_MEM_ALLOCATION_TYPE_PINNED
54 Записывает в AllocationProperties.allocFlags.gpuDirectRDMACapable значение 1
55 Записывает в AllocationProperties.allocFlags.usage значение 0
56 Записывает в AllocationProperties.location.type значение CU_MEM_LOCATION_TYPE_DEVICE
57 Записывает в AllocationProperties.location.id значение CudaDevice
60 Объявляет — size_t Granularity;
61 Записывает в Status значение CudaModule.DriverAPI()->cuMemGetAllocationGranularity(&Granularity, &AllocationProperties, CU_MEM_ALLOC_GRANULARITY_RECOMMENDED)
62 Если (Status != CUDA_SUCCESS)
64   Вызывает UE_LOGF(LogRivermax, Warning, "Can't allocate GPUMemory. Failed to get allocation granularity. Status: %d", Status)
65   Возвращает false
71 Объявляет — const size_t CudaAlignedFrameSize = (DesiredFrameSize % Granularity) ? DesiredFrameSize + (Granularity - (DesiredFrameSize % Granularity)) : DesiredFrameSize;
72 Объявляет — const size_t TotalCudaAllocSize = CudaAlignedFrameSize * FrameCount;
75 Объявляет — CUdeviceptr CudaBaseAddress;
76 Объявляет — constexpr CUdeviceptr InitialAddress = 0;
77 Объявляет — constexpr int32 Flags = 0;
78 Записывает в Status значение CudaModule.DriverAPI()->cuMemAddressReserve(&CudaBaseAddress, TotalCudaAllocSize, Granularity, InitialAddress, Flags)
79 Если (Status != CUDA_SUCCESS)
81   Вызывает UE_LOGF(LogRivermax, Warning, "Can't allocate GPUMemory. Failed to reserve memory for %zu bytes. Status: %d", TotalCudaAllocSize, Status)
82   Возвращает false
86 Объявляет — CUmemGenericAllocationHandle Handle;
87 Записывает в Status значение CudaModule.DriverAPI()->cuMemCreate(&Handle, TotalCudaAllocSize, &AllocationProperties, Flags)
88 Если (Status != CUDA_SUCCESS)
90   Вызывает UE_LOGF(LogRivermax, Warning, "Can't allocate GPUMemory. Failed to create memory on device. Status: %d", Status)
91   Возвращает false
94 Объявляет — bool bExit = false;
95 Объявляет — constexpr int32 Offset = 0;
96 Записывает в Status значение CudaModule.DriverAPI()->cuMemMap(CudaBaseAddress, TotalCudaAllocSize, Offset, Handle, Flags)
97 Если (Status != CUDA_SUCCESS)
99   Вызывает UE_LOGF(LogRivermax, Warning, "Can't allocate GPUMemory. Failed to map memory. Status: %d", Status)
101   Записывает в bExit значение true
105 Записывает в CudaAllocatedMemory значение TotalCudaAllocSize
106 Записывает в CudaAllocatedMemoryBaseAddress значение reinterpret_cast<void*>(CudaBaseAddress)
108 Записывает в Status значение CudaModule.DriverAPI()->cuMemRelease(Handle)
109 Если (Status != CUDA_SUCCESS)
111   Вызывает UE_LOGF(LogRivermax, Warning, "Can't allocate GPUMemory. Failed to release handle. Status: %d", Status)
112   Возвращает false
115 Если (bExit)
117   Возвращает false
121 Объявляет — CUmemAccessDesc MemoryAccessDescription = {};
122 Записывает в MemoryAccessDescription.flags значение CU_MEM_ACCESS_FLAGS_PROT_READWRITE
123 Записывает в MemoryAccessDescription.location.type значение CU_MEM_LOCATION_TYPE_DEVICE
124 Записывает в MemoryAccessDescription.location.id значение CudaDevice
125 Объявляет — constexpr int32 Count = 1;
126 Записывает в Status значение CudaModule.DriverAPI()->cuMemSetAccess(CudaBaseAddress, TotalCudaAllocSize, &MemoryAccessDescription, Count)
127 Если (Status != CUDA_SUCCESS)
129   Вызывает UE_LOGF(LogRivermax, Warning, "Can't initialize output to use GPUDirect. Failed to configure memory access. Status: %d", Status)
130   Возвращает false
133 Объявляет — CUstream CudaStream;
134 Записывает в Status значение CudaModule.DriverAPI()->cuStreamCreate(&CudaStream, CU_STREAM_NON_BLOCKING)
135 Если (Status != CUDA_SUCCESS)
137   Вызывает UE_LOGF(LogRivermax, Warning, "Can't initialize output to use GPUDirect. Failed to create its stream. Status: %d", Status)
138   Возвращает false
141 Записывает в GPUStream значение CudaStream
143 Записывает в Status значение CudaModule.DriverAPI()->cuCtxSynchronize()
144 Если (Status != CUDA_SUCCESS)
146   Вызывает UE_LOGF(LogRivermax, Warning, "Can't initialize output to use GPUDirect. Failed to synchronize context. Status: %d", Status)
147   Возвращает false
150 Записывает в AllocatedFrameCount значение FrameCount
152 Если (bAlignFrameMemory)
154   Записывает в AllocatedFrameSize значение CudaAlignedFrameSize
156 Иначе
158   Записывает в AllocatedFrameSize значение DesiredFrameSize
161 Вызывает CudaModule.DriverAPI()->cuCtxPopCurrent(nullptr)
163 Возвращает true
```

<a id="sym-899855"></a>

## UE::RivermaxCore::Private::FGPUAllocator::Deallocate

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.cpp, строка 166 · function

```
void UE::RivermaxCore::Private::FGPUAllocator::Deallocate()
```

AST · строки 166–205

```
168 Если (CudaAllocatedMemory > 0)
170   Объявляет — FCUDAModule& CudaModule = FModuleManager::GetModuleChecked<FCUDAModule>("CUDA");
171   Вызывает CudaModule.DriverAPI()->cuCtxPushCurrent(CudaModule.GetCudaContext())
173   Перебор — for (const TPair<FBufferRHIRef, void*>& Entry : BufferCudaMemoryMap)
175     Если (Entry.Value)
177       Вызывает CudaModule.DriverAPI()->cuMemFree(reinterpret_cast<CUdeviceptr>(Entry.Value))
180   Вызывает BufferCudaMemoryMap.Empty()
182   Объявляет — const CUdeviceptr BaseAddress = reinterpret_cast<CUdeviceptr>(CudaAllocatedMemoryBaseAddress);
183   Объявляет — CUresult Status = CudaModule.DriverAPI()->cuMemUnmap(BaseAddress, CudaAllocatedMemory);
184   Если (Status != CUDA_SUCCESS)
186     Вызывает UE_LOGF(LogRivermax, Warning, "Failed to unmap cuda memory. Status: %d", Status)
189   Записывает в Status значение CudaModule.DriverAPI()->cuMemAddressFree(BaseAddress, CudaAllocatedMemory)
190   Если (Status != CUDA_SUCCESS)
192     Вызывает UE_LOGF(LogRivermax, Warning, "Failed to free cuda memory. Status: %d", Status)
195   Записывает в Status значение CudaModule.DriverAPI()->cuStreamDestroy(reinterpret_cast<CUstream>(GPUStream))
196   Если (Status != CUDA_SUCCESS)
198     Вызывает UE_LOGF(LogRivermax, Warning, "Failed to destroy cuda stream. Status: %d", Status)
200   Записывает в GPUStream значение nullptr
201   Записывает в AllocatedFrameCount значение 0
203   Вызывает CudaModule.DriverAPI()->cuCtxPopCurrent(nullptr)
```

<a id="sym-899856"></a>

## UE::RivermaxCore::Private::FGPUAllocator::GetFrameAddress

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.cpp, строка 207 · function

```
void * UE::RivermaxCore::Private::FGPUAllocator::GetFrameAddress(int32 FrameIndex) const
```

AST · строки 207–215

```
209 Если (FrameIndex >= 0 && FrameIndex < AllocatedFrameCount)
211   Возвращает reinterpret_cast<uint8*>(CudaAllocatedMemoryBaseAddress) + (FrameIndex * AllocatedFrameSize)
214 Возвращает nullptr
```

<a id="sym-899857"></a>

## UE::RivermaxCore::Private::FGPUAllocator::CopyData

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.cpp, строка 217 · function

```
bool UE::RivermaxCore::Private::FGPUAllocator::CopyData(const FCopyArgs & Args)
```

AST с фрагментами · строки 217–289

```
219 Вызывает check(Args.RHISourceMemory || Args.SourceMemory)
221 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Rmax::CudaCopyStart)
223 Объявляет — FCUDAModule& CudaModule = FModuleManager::GetModuleChecked<FCUDAModule>("CUDA");
224 Объявляет — CUresult Result = CudaModule.DriverAPI()->cuCtxPushCurrent(CudaModule.GetCudaContext());
226 Операция — ON_SCOPE_EXIT { FCUDAModule::CUDA().cuCtxPopCurrent(nullptr); }
232 Объявляет — void* SourceMemory = Args.SourceMemory;
233 Если (SourceMemory == nullptr)
235   Записывает в SourceMemory значение GetMappedAddress(Args.RHISourceMemory)
236   Если (SourceMemory == nullptr)
238     Вызывает UE_LOGF(LogRivermax, Error, "Failed to find a mapped memory address for captured buffer. Stopping capture.")
239     Возвращает false
243 Объявляет — const CUdeviceptr DestinationCudaPointer = reinterpret_cast<CUdeviceptr>(Args.DestinationMemory);
244 Объявляет — const CUdeviceptr BaseCudaPointer = reinterpret_cast<CUdeviceptr>(CudaAllocatedMemoryBaseAddress);
245 Если (DestinationCudaPointer < BaseCudaPointer || DestinationCudaPointer >= (BaseCudaPointer + CudaAllocatedMemory))
247   Вызывает UE_LOGF(LogRivermax, Error, "Trying to copy data outside of allocated buffer.")
248   Возвращает false
252 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Rmax::CudaMemcopyAsync)
253 Объявляет — const CUdeviceptr CudaMemoryPointer = reinterpret_cast<CUdeviceptr>(SourceMemory);
254 Записывает в Result значение CudaModule.DriverAPI()->cuMemcpyDtoDAsync(DestinationCudaPointer, CudaMemoryPointer, Args.SizeToCopy, reinterpret_cast<CUstream>(GPUStream))
255 Если (Result != CUDA_SUCCESS)
257   Вызывает UE_LOGF(LogRivermax, Error, "Failed to copy captured buffer to cuda memory. Stopping capture. Error: %d", Result)
258   Возвращает false
266 Объявляет — auto CudaCallback = [](void* UserData) { TRACE_CPUPROFILER_EVENT_SCOPE(Rmax::CudaCopyDone); FGPUAllocator* Allocator = reinterpret_cast<FGPUAllocator*>(UserData); TOptional<TSharedPtr<FBaseDataCopySideCar>> Sidecar = Allocator->PendingCopies.Dequeue(); if (Sidecar.IsSet()) { Allocator->OnDataCopiedDelegate.ExecuteIfBound(Sidecar.GetValue()); } };
279 Вызывает PendingCopies.Enqueue(Args.SideCar)
283 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Rmax::CudaLaunchHost)
284 Вызывает CudaModule.DriverAPI()->cuLaunchHostFunc(reinterpret_cast<CUstream>(GPUStream), CudaCallback, this)
287 Возвращает true
```

<a id="sym-899858"></a>

## UE::RivermaxCore::Private::FGPUAllocator::CopyData::__anon119c16b10102

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.cpp, строка 267 · function

```
UE::RivermaxCore::Private::FGPUAllocator::CopyData::__anon119c16b10102(void* UserData)
```

Лямбда AST · строки 267–276

```
266 Захват лямбды — []
268 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Rmax::CudaCopyDone)
270 Объявляет — FGPUAllocator* Allocator = reinterpret_cast<FGPUAllocator*>(UserData);
271 Объявляет — TOptional<TSharedPtr<FBaseDataCopySideCar>> Sidecar = Allocator->PendingCopies.Dequeue();
272 Если (Sidecar.IsSet())
274   Вызывает Allocator->OnDataCopiedDelegate.ExecuteIfBound(Sidecar.GetValue())
```

<a id="sym-899859"></a>

## UE::RivermaxCore::Private::FGPUAllocator::GetMappedAddress

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.cpp, строка 291 · function

```
void * UE::RivermaxCore::Private::FGPUAllocator::GetMappedAddress(const FBufferRHIRef & InBuffer)
```

AST · строки 291–370

```
294 Объявляет — const ERHIInterfaceType RHIType = RHIGetInterfaceType();
295 Вызывает check(RHIType == ERHIInterfaceType::D3D12)
298 Если (BufferCudaMemoryMap.Find((InBuffer)) == nullptr)
300   Объявляет — int64 BufferMemorySize = 0;
301   Объявляет — CUexternalMemory MappedExternalMemory = nullptr;
302   Объявляет — HANDLE D3D12BufferHandle = 0;
303   Объявляет — CUDA_EXTERNAL_MEMORY_HANDLE_DESC CudaExtMemHandleDesc = {};
307   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Rmax_D3D12CreateSharedHandle)
309   Объявляет — ID3D12Resource* NativeD3D12Resource = GetID3D12DynamicRHI()->RHIGetResource(InBuffer);
310   Записывает в BufferMemorySize значение GetID3D12DynamicRHI()->RHIGetResourceMemorySize(InBuffer)
312   Объявляет — TRefCountPtr<ID3D12Device> OwnerDevice;
313   Объявляет — HRESULT QueryResult;
314   Если ((QueryResult = NativeD3D12Resource->GetDevice(IID_PPV_ARGS(OwnerDevice.GetInitReference()))) != S_OK)
316     Вызывает UE_LOGF(LogRivermax, Error, "Failed to get D3D12 device for captured buffer ressource: %d)", QueryResult)
317     Возвращает nullptr
320   Если ((QueryResult = OwnerDevice->CreateSharedHandle(NativeD3D12Resource, NULL, GENERIC_ALL, NULL, &D3D12BufferHandle)) != S_OK)
322     Вызывает UE_LOGF(LogRivermax, Error, "Failed to create shared handle for captured buffer ressource: %d", QueryResult)
323     Возвращает nullptr
326   Записывает в CudaExtMemHandleDesc.type значение CU_EXTERNAL_MEMORY_HANDLE_TYPE_D3D12_RESOURCE
327   Записывает в CudaExtMemHandleDesc.handle.win32.name значение nullptr
328   Записывает в CudaExtMemHandleDesc.handle.win32.handle значение D3D12BufferHandle
329   Записывает в CudaExtMemHandleDesc.size значение BufferMemorySize
330   Обновляет CudaExtMemHandleDesc.flags операцией |= с CUDA_EXTERNAL_MEMORY_DEDICATED
334   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Rmax_CudaImportMemory)
336   Объявляет — const CUresult Result = FCUDAModule::CUDA().cuImportExternalMemory(&MappedExternalMemory, &CudaExtMemHandleDesc);
338   Если (D3D12BufferHandle)
340     Вызывает CloseHandle(D3D12BufferHandle)
343   Если (Result != CUDA_SUCCESS)
345     Вызывает UE_LOGF(LogRivermax, Error, "Failed to import shared buffer. Error: %d", Result)
346     Возвращает nullptr
351   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Rmax_MapCudaMemory)
353   Объявляет — CUDA_EXTERNAL_MEMORY_BUFFER_DESC BufferDescription = {};
354   Записывает в BufferDescription.offset значение 0
355   Записывает в BufferDescription.size значение BufferMemorySize
356   Объявляет — CUdeviceptr NewMemory;
357   Объявляет — const CUresult Result = FCUDAModule::CUDA().cuExternalMemoryGetMappedBuffer(&NewMemory, MappedExternalMemory, &BufferDescription);
358   Если (Result != CUDA_SUCCESS || NewMemory == 0)
360     Вызывает UE_LOGF(LogRivermax, Error, "Failed to get shared buffer mapped memory. Error: %d", Result)
361     Возвращает nullptr
364   Вызывает BufferCudaMemoryMap.Add(InBuffer, reinterpret_cast<void*>(NewMemory))
369 Возвращает BufferCudaMemoryMap[InBuffer]
```

<a id="sym-899860"></a>

## UE::RivermaxCore::Private::FSystemAllocator::Allocate

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.cpp, строка 374 · function

```
bool UE::RivermaxCore::Private::FSystemAllocator::Allocate(int32 FrameCount,bool bAlignFrameMemory)
```

AST · строки 374–390

```
376 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Rmax::SystemAllocation)
378 Объявляет — constexpr uint32 CacheLineSize = PLATFORM_CACHE_LINE_SIZE;
380 Записывает в AllocatedFrameSize значение bAlignFrameMemory ? Align(DesiredFrameSize, CacheLineSize) : DesiredFrameSize
381 Записывает в SystemMemoryBaseAddress значение FMemory::Malloc(AllocatedFrameSize * FrameCount, CacheLineSize)
383 Если (SystemMemoryBaseAddress)
385   Записывает в AllocatedFrameCount значение FrameCount
386   Возвращает true
389 Возвращает false
```

<a id="sym-899861"></a>

## UE::RivermaxCore::Private::FSystemAllocator::Deallocate

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.cpp, строка 392 · function

```
void UE::RivermaxCore::Private::FSystemAllocator::Deallocate()
```

AST · строки 392–400

```
394 Если (SystemMemoryBaseAddress)
396   Вызывает FMemory::Free(SystemMemoryBaseAddress)
397   Записывает в SystemMemoryBaseAddress значение nullptr
398   Записывает в AllocatedFrameCount значение 0
```

<a id="sym-899862"></a>

## UE::RivermaxCore::Private::FSystemAllocator::GetFrameAddress

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.cpp, строка 402 · function

```
void * UE::RivermaxCore::Private::FSystemAllocator::GetFrameAddress(int32 FrameIndex) const
```

AST · строки 402–410

```
404 Если (FrameIndex >= 0 && FrameIndex < AllocatedFrameCount)
406   Возвращает reinterpret_cast<uint8*>(SystemMemoryBaseAddress) + (FrameIndex * AllocatedFrameSize)
409 Возвращает nullptr
```

<a id="sym-899863"></a>

## UE::RivermaxCore::Private::FSystemAllocator::FSystemAllocator

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.cpp, строка 412 · function

```
UE::RivermaxCore::Private::FSystemAllocator::FSystemAllocator(int32 InDesiredFrameSize,FOnFrameDataCopiedDelegate InOnDataCopiedDelegate)
```

AST · строки 412–417

```
413 Инициализирует — : Super(InDesiredFrameSize, InOnDataCopiedDelegate)
415 Записывает в bUseParallelFor значение CVarRivermaxOutputEnableParallelCopy.GetValueOnAnyThread() != 0
416 Записывает в ParallelForThreadCount значение FMath::Clamp(CVarRivermaxOutputParallelCopyThreadCount.GetValueOnAnyThread(), 1, 100)
```

<a id="sym-899864"></a>

## UE::RivermaxCore::Private::FSystemAllocator::CopyData

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.cpp, строка 419 · function

```
bool UE::RivermaxCore::Private::FSystemAllocator::CopyData(const FCopyArgs & Args)
```

AST · строки 419–451

```
422 Если (Args.RHISourceMemory != nullptr)
424   Вызывает ensure(false)
425   Возвращает false
429 Если (bUseParallelFor)
431   Объявляет — const int32 ThreadCount = ParallelForThreadCount;
432   Объявляет — const uint32 SizePerThread = 1 + ((Args.SizeToCopy - 1) / ThreadCount);
433   Вызывает ParallelFor(ThreadCount, [SizePerThread, &Args](int32 BlockIndex) { const uint32 Offset = BlockIndex * SizePerThread; const uint32 MaxSize = Args.SizeToCopy - Offset; const uint32 CopySize = FMath::Min(SizePerThread, MaxSize); uint8* SourceAddress = reinterpret_cast<uint8*>(Args.SourceMemory) + Offset; uint8* DestinationAddress = reinterpret_cast<uint8*>(Args.DestinationMemory) + Offset; FMemory::Memcpy(DestinationAddress, SourceAddress, CopySize); })
443 Иначе
445   Вызывает FMemory::Memcpy(Args.DestinationMemory, Args.SourceMemory, Args.SizeToCopy)
448 Вызывает OnDataCopiedDelegate.ExecuteIfBound(Args.SideCar)
450 Возвращает true
```

<a id="sym-899865"></a>

## UE::RivermaxCore::Private::FSystemAllocator::CopyData::__anon119c16b10202

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.cpp, строка 434 · function

```
UE::RivermaxCore::Private::FSystemAllocator::CopyData::__anon119c16b10202(int32 BlockIndex)
```

Лямбда AST · строки 434–441

```
433 Захват лямбды — [SizePerThread, &Args]
435 Объявляет — const uint32 Offset = BlockIndex * SizePerThread;
436 Объявляет — const uint32 MaxSize = Args.SizeToCopy - Offset;
437 Объявляет — const uint32 CopySize = FMath::Min(SizePerThread, MaxSize);
438 Объявляет — uint8* SourceAddress = reinterpret_cast<uint8*>(Args.SourceMemory) + Offset;
439 Объявляет — uint8* DestinationAddress = reinterpret_cast<uint8*>(Args.DestinationMemory) + Offset;
440 Вызывает FMemory::Memcpy(DestinationAddress, SourceAddress, CopySize)
```

<a id="sym-899866"></a>

## UE::RivermaxCore::Private::FBaseFrameAllocator::FBaseFrameAllocator

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.cpp, строка 453 · function

```
UE::RivermaxCore::Private::FBaseFrameAllocator::FBaseFrameAllocator(int32 InDesiredFrameSize,FOnFrameDataCopiedDelegate InOnDataCopiedDelegate)
```

AST · строки 453–458

```
454 Инициализирует — : DesiredFrameSize(InDesiredFrameSize) , OnDataCopiedDelegate(MoveTemp(InOnDataCopiedDelegate))
456 Пустое тело функции.
```

<a id="sym-899867"></a>

## UE::RivermaxCore::Private::FBaseDataCopySideCar::~FBaseDataCopySideCar

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.h, строка 23 · prototype

```
UE::RivermaxCore::Private::FBaseDataCopySideCar::~FBaseDataCopySideCar()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-899868"></a>

## UE::RivermaxCore::Private::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.h, строка 48 · prototype

```
UE::RivermaxCore::Private::DECLARE_DELEGATE_OneParam(FOnFrameDataCopiedDelegate,const TSharedPtr<FBaseDataCopySideCar> &)
```

Явное объявление · строки 48–48

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFrameDataCopiedDelegate,const TSharedPtr<FBaseDataCopySideCar> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-899869"></a>

## UE::RivermaxCore::Private::FBaseFrameAllocator::FBaseFrameAllocator

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.h, строка 54 · prototype

```
UE::RivermaxCore::Private::FBaseFrameAllocator::FBaseFrameAllocator(int32 InDesiredFrameSize,FOnFrameDataCopiedDelegate InOnDataCopiedDelegate)
```

[Разбор связанной реализации](symbols-0900.md#sym-899866)

<a id="sym-899870"></a>

## UE::RivermaxCore::Private::FBaseFrameAllocator::~FBaseFrameAllocator

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.h, строка 55 · prototype

```
UE::RivermaxCore::Private::FBaseFrameAllocator::~FBaseFrameAllocator()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-899871"></a>

## UE::RivermaxCore::Private::FBaseFrameAllocator::Allocate

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.h, строка 61 · prototype

```
bool UE::RivermaxCore::Private::FBaseFrameAllocator::Allocate(int32 FrameCount,bool bAlignFrameMemory)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899872"></a>

## UE::RivermaxCore::Private::FBaseFrameAllocator::Deallocate

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.h, строка 64 · prototype

```
void UE::RivermaxCore::Private::FBaseFrameAllocator::Deallocate()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899873"></a>

## UE::RivermaxCore::Private::FBaseFrameAllocator::CopyData

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.h, строка 67 · prototype

```
bool UE::RivermaxCore::Private::FBaseFrameAllocator::CopyData(const FCopyArgs & Args)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899874"></a>

## UE::RivermaxCore::Private::FBaseFrameAllocator::GetFrameAddress

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.h, строка 70 · prototype

```
void * UE::RivermaxCore::Private::FBaseFrameAllocator::GetFrameAddress(int32 FrameIndex) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-899875"></a>

## UE::RivermaxCore::Private::FGPUAllocator::FGPUAllocator

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.h, строка 87 · prototype

```
UE::RivermaxCore::Private::FGPUAllocator::FGPUAllocator(int32 InDesiredFrameSize,FOnFrameDataCopiedDelegate InOnDataCopiedDelegate)
```

[Разбор связанной реализации](symbols-0900.md#sym-899853)

<a id="sym-899876"></a>

## UE::RivermaxCore::Private::FGPUAllocator::Allocate

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.h, строка 90 · prototype

```
bool UE::RivermaxCore::Private::FGPUAllocator::Allocate(int32 FrameCount,bool bAlignFrameMemory)
```

[Разбор связанной реализации](symbols-0900.md#sym-899854)

Комментарий исходника

```
~ Begin FBaseFrameAllocator interface
```

<a id="sym-899877"></a>

## UE::RivermaxCore::Private::FGPUAllocator::Deallocate

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.h, строка 91 · prototype

```
void UE::RivermaxCore::Private::FGPUAllocator::Deallocate()
```

[Разбор связанной реализации](symbols-0900.md#sym-899855)

<a id="sym-899878"></a>

## UE::RivermaxCore::Private::FGPUAllocator::CopyData

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.h, строка 92 · prototype

```
bool UE::RivermaxCore::Private::FGPUAllocator::CopyData(const FCopyArgs & Args)
```

[Разбор связанной реализации](symbols-0900.md#sym-899857)

<a id="sym-899879"></a>

## UE::RivermaxCore::Private::FGPUAllocator::GetFrameAddress

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.h, строка 93 · prototype

```
void * UE::RivermaxCore::Private::FGPUAllocator::GetFrameAddress(int32 FrameIndex) const
```

[Разбор связанной реализации](symbols-0900.md#sym-899856)

<a id="sym-899880"></a>

## UE::RivermaxCore::Private::FGPUAllocator::GetMappedAddress

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.h, строка 100 · prototype

```
void * UE::RivermaxCore::Private::FGPUAllocator::GetMappedAddress(const FBufferRHIRef & InBuffer)
```

[Разбор связанной реализации](symbols-0900.md#sym-899859)

Комментарий исходника

```
Get mapped address in cuda space for a given buffer. Cache will be updated if not found
```

<a id="sym-899881"></a>

## UE::RivermaxCore::Private::FSystemAllocator::FSystemAllocator

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.h, строка 132 · prototype

```
UE::RivermaxCore::Private::FSystemAllocator::FSystemAllocator(int32 InDesiredFrameSize,FOnFrameDataCopiedDelegate InOnDataCopiedDelegate)
```

[Разбор связанной реализации](symbols-0900.md#sym-899863)

<a id="sym-899882"></a>

## UE::RivermaxCore::Private::FSystemAllocator::Allocate

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.h, строка 135 · prototype

```
bool UE::RivermaxCore::Private::FSystemAllocator::Allocate(int32 FrameCount,bool bAlignFrameMemory)
```

[Разбор связанной реализации](symbols-0900.md#sym-899860)

Комментарий исходника

```
~ Begin FBaseFrameAllocator interface
```

<a id="sym-899883"></a>

## UE::RivermaxCore::Private::FSystemAllocator::Deallocate

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.h, строка 136 · prototype

```
void UE::RivermaxCore::Private::FSystemAllocator::Deallocate()
```

[Разбор связанной реализации](symbols-0900.md#sym-899861)

<a id="sym-899884"></a>

## UE::RivermaxCore::Private::FSystemAllocator::CopyData

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.h, строка 137 · prototype

```
bool UE::RivermaxCore::Private::FSystemAllocator::CopyData(const FCopyArgs & Args)
```

[Разбор связанной реализации](symbols-0900.md#sym-899864)

<a id="sym-899885"></a>

## UE::RivermaxCore::Private::FSystemAllocator::GetFrameAddress

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameAllocator.h, строка 138 · prototype

```
void * UE::RivermaxCore::Private::FSystemAllocator::GetFrameAddress(int32 FrameIndex) const
```

[Разбор связанной реализации](symbols-0900.md#sym-899862)

<a id="sym-899886"></a>

## UE::RivermaxCore::Private::FFrameManager::~FFrameManager

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameManager.cpp, строка 18 · function

```
UE::RivermaxCore::Private::FFrameManager::~FFrameManager()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает Cleanup()
```

<a id="sym-899887"></a>

## UE::RivermaxCore::Private::FFrameManager::Initialize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameManager.cpp, строка 23 · function

```
EFrameMemoryLocation UE::RivermaxCore::Private::FFrameManager::Initialize(const FFrameManagerSetupArgs & Args)
```

AST · строки 23–73

```
25 Записывает в RivermaxManager значение FModuleManager::GetModuleChecked<IRivermaxCoreModule>(TEXT("RivermaxCore")).GetRivermaxManager()
26 Вызывает check(RivermaxManager)
28 Записывает в OnFrameReadyDelegate значение Args.OnFrameReadyDelegate
29 Записывает в OnPreFrameReadyDelegate значение Args.OnPreFrameReadyDelegate
30 Записывает в OnFreeFrameDelegate значение Args.OnFreeFrameDelegate
31 Записывает в OnCriticalErrorDelegate значение Args.OnCriticalErrorDelegate
32 Записывает в FrameResolution значение Args.Resolution
33 Записывает в TotalFrameCount значение Args.NumberOfFrames
34 Объявляет — FOnFrameDataCopiedDelegate OnDataCopiedDelegate = FOnFrameDataCopiedDelegate::CreateRaw(this, &FFrameManager::OnDataCopied);
36 Ветка препроцессора — #if PLATFORM_WINDOWS
37   Если (Args.bTryGPUAllocation)
39     Записывает в FrameAllocator значение MakeUnique<FGPUAllocator>(Args.FrameDesiredSize, OnDataCopiedDelegate)
40     Если (FrameAllocator->Allocate(TotalFrameCount, Args.bAlignEachFrameAlloc))
42       Записывает в MemoryLocation значение EFrameMemoryLocation::GPU
47 Если (MemoryLocation == EFrameMemoryLocation::None)
49   Записывает в FrameAllocator значение MakeUnique<FSystemAllocator>(Args.FrameDesiredSize, OnDataCopiedDelegate)
50   Если (FrameAllocator->Allocate(TotalFrameCount, Args.bAlignEachFrameAlloc))
52     Записывает в MemoryLocation значение EFrameMemoryLocation::System
56 Если (MemoryLocation != EFrameMemoryLocation::None)
59   Записывает в FramePool значение MakeUnique<FRivermaxOutputFramePool>(TotalFrameCount)
60   Объявляет — TArray<TSharedPtr<FRivermaxOutputFrame>> AllocatedFrames;
61   Цикл — for (uint32 Index = 0; Index < TotalFrameCount; ++Index)
64     Объявляет — TSharedPtr<FRivermaxOutputFrame> Frame = FramePool->AcquireShared(true /*allocate memory*/);
65     Записывает в Frame->Buffer значение FrameAllocator->GetFrameAddress(Index)
66     Вызывает AllocatedFrames.Add(Frame)
68   Вызывает AllocatedFrames.Empty()
69   Вызывает FramePool->Tick()
72 Возвращает MemoryLocation
```

<a id="sym-899888"></a>

## UE::RivermaxCore::Private::FFrameManager::Cleanup

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameManager.cpp, строка 75 · function

```
void UE::RivermaxCore::Private::FFrameManager::Cleanup()
```

AST · строки 75–88

```
77 Если (FrameAllocator)
79   Вызывает FrameAllocator->Deallocate()
80   Вызывает FrameAllocator.Reset()
83 Если (FramePool.IsValid())
85   Вызывает FramePool->Reset()
86   Вызывает FramePool.Reset()
```

<a id="sym-899889"></a>

## UE::RivermaxCore::Private::FFrameManager::GetFreeFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameManager.cpp, строка 90 · function

```
TSharedPtr<FRivermaxOutputFrame> UE::RivermaxCore::Private::FFrameManager::GetFreeFrame()
```

Возвращает результат FramePool->AcquireShared с аргументами false /*don't allocate new items*/. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает FramePool->AcquireShared(false /*don't allocate new items*/)
```

<a id="sym-899890"></a>

## UE::RivermaxCore::Private::FFrameManager::DequeueFrameToSend

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameManager.cpp, строка 95 · function

```
TSharedPtr<FRivermaxOutputFrame> UE::RivermaxCore::Private::FFrameManager::DequeueFrameToSend()
```

AST · строки 95–105

```
97 Объявляет — FScopeLock Lock(&ContainersCritSec);
98 Если (FramesToBeSent.IsEmpty())
100   Возвращает nullptr
102 Объявляет — TSharedPtr<FRivermaxOutputFrame> ReadyToSendFrame;
103 Вызывает FramesToBeSent.Dequeue(ReadyToSendFrame)
104 Возвращает MoveTemp(ReadyToSendFrame)
```

<a id="sym-899891"></a>

## UE::RivermaxCore::Private::FFrameManager::IsFrameAvailableToSend

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameManager.cpp, строка 107 · function

```
bool UE::RivermaxCore::Private::FFrameManager::IsFrameAvailableToSend()
```

AST · строки 107–111

```
109 Объявляет — FScopeLock Lock(&ContainersCritSec);
110 Возвращает !FramesToBeSent.IsEmpty()
```

<a id="sym-899892"></a>

## UE::RivermaxCore::Private::FFrameManager::FrameSentEvent

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameManager.cpp, строка 113 · function

```
void UE::RivermaxCore::Private::FFrameManager::FrameSentEvent()
```

Передаёт управление OnFreeFrameDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 113–117

```
116 Вызывает OnFreeFrameDelegate.ExecuteIfBound()
```

<a id="sym-899893"></a>

## UE::RivermaxCore::Private::FFrameManager::EnqueFrameToSend

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameManager.cpp, строка 119 · function

```
void UE::RivermaxCore::Private::FFrameManager::EnqueFrameToSend(const TSharedPtr<FRivermaxOutputFrame> & Frame)
```

AST · строки 119–128

```
123 Объявляет — FScopeLock Lock(&ContainersCritSec);
124 Вызывает FramesToBeSent.Enqueue(Frame)
127 Вызывает OnFrameReadyDelegate.ExecuteIfBound()
```

<a id="sym-899894"></a>

## UE::RivermaxCore::Private::FFrameManager::SetFrameData

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameManager.cpp, строка 130 · function

```
bool UE::RivermaxCore::Private::FFrameManager::SetFrameData(TSharedPtr<FRivermaxOutputInfoVideo> NewFrameInfo,TSharedPtr<FRivermaxOutputFrame> ReservedFrame)
```

AST · строки 130–152

```
132 Объявляет — bool bSuccess = false;
133 Вызывает check(ReservedFrame.IsValid())
135 Объявляет — TSharedPtr<FFrameBufferCopyInfo> Sidecar = MakeShared<FFrameBufferCopyInfo>();
136 Записывает в Sidecar->CopiedFrame значение ReservedFrame
138 Объявляет — FCopyArgs Args;
139 Записывает в Args.RHISourceMemory значение NewFrameInfo->GPUBuffer
140 Записывает в Args.SourceMemory значение NewFrameInfo->CPUBuffer
141 Записывает в Args.DestinationMemory значение ReservedFrame->Buffer
142 Записывает в Args.SizeToCopy значение NewFrameInfo->Height * NewFrameInfo->Stride
143 Записывает в Args.SideCar значение MoveTemp(Sidecar)
144 Записывает в bSuccess значение FrameAllocator->CopyData(Args)
146 Если (!bSuccess)
148   Вызывает OnCriticalErrorDelegate.ExecuteIfBound()
151 Возвращает bSuccess
```

<a id="sym-899895"></a>

## UE::RivermaxCore::Private::FFrameManager::OnDataCopied

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameManager.cpp, строка 154 · function

```
void UE::RivermaxCore::Private::FFrameManager::OnDataCopied(const TSharedPtr<FBaseDataCopySideCar> & Payload)
```

AST · строки 154–165

```
156 Объявляет — TSharedPtr<FFrameBufferCopyInfo> CopyInfo = StaticCastSharedPtr<FFrameBufferCopyInfo>(Payload);
157 Если (ensure(CopyInfo && CopyInfo->CopiedFrame))
160   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FRivermaxTracingUtils::RmaxOutFrameReadyTraceEvents[CopyInfo->CopiedFrame->GetFrameCounter() % 10])
161   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FRivermaxTracingUtils::RmaxOutMediaCapturePipeTraceEvents[CopyInfo->CopiedFrame->GetFrameCounter() % 10])
162   Вызывает OnPreFrameReadyDelegate.ExecuteIfBound()
163   Вызывает EnqueFrameToSend(CopyInfo->CopiedFrame)
```

<a id="sym-899896"></a>

## UE::RivermaxCore::Private::DECLARE_DELEGATE

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameManager.h, строка 37 · prototype

```
UE::RivermaxCore::Private::DECLARE_DELEGATE(FOnFrameReadyDelegate)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFrameReadyDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-899897"></a>

## UE::RivermaxCore::Private::DECLARE_DELEGATE

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameManager.h, строка 38 · prototype

```
UE::RivermaxCore::Private::DECLARE_DELEGATE(FOnPreFrameReadyDelegate)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPreFrameReadyDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-899898"></a>

## UE::RivermaxCore::Private::DECLARE_DELEGATE

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameManager.h, строка 39 · prototype

```
UE::RivermaxCore::Private::DECLARE_DELEGATE(FOnFreeFrameDelegate)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFreeFrameDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-899899"></a>

## UE::RivermaxCore::Private::DECLARE_DELEGATE

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameManager.h, строка 40 · prototype

```
UE::RivermaxCore::Private::DECLARE_DELEGATE(FOnCriticalErrorDelegate)
```

Явное объявление · строки 40–40

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCriticalErrorDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-899900"></a>

## UE::RivermaxCore::Private::FFrameManager::~FFrameManager

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameManager.h, строка 107 · prototype

```
UE::RivermaxCore::Private::FFrameManager::~FFrameManager()
```

[Разбор связанной реализации](symbols-0900.md#sym-899886)

<a id="sym-899901"></a>

## UE::RivermaxCore::Private::FFrameManager::Initialize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameManager.h, строка 110 · prototype

```
EFrameMemoryLocation UE::RivermaxCore::Private::FFrameManager::Initialize(const FFrameManagerSetupArgs & Args)
```

[Разбор связанной реализации](symbols-0900.md#sym-899887)

Комментарий исходника

```
Initializes frame manager with a set of options. Returns where frames were allocated.
```

<a id="sym-899902"></a>

## UE::RivermaxCore::Private::FFrameManager::Cleanup

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameManager.h, строка 113 · prototype

```
void UE::RivermaxCore::Private::FFrameManager::Cleanup()
```

[Разбор связанной реализации](symbols-0900.md#sym-899888)

Комментарий исходника

```
Requests cleanup of allocated memory
```

<a id="sym-899903"></a>

## UE::RivermaxCore::Private::FFrameManager::GetFreeFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameManager.h, строка 116 · prototype

```
TSharedPtr<FRivermaxOutputFrame> UE::RivermaxCore::Private::FFrameManager::GetFreeFrame()
```

[Разбор связанной реализации](symbols-0900.md#sym-899889)

Комментарий исходника

```
Returns a frame not being used
```

<a id="sym-899904"></a>

## UE::RivermaxCore::Private::FFrameManager::DequeueFrameToSend

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameManager.h, строка 119 · prototype

```
TSharedPtr<FRivermaxOutputFrame> UE::RivermaxCore::Private::FFrameManager::DequeueFrameToSend()
```

[Разбор связанной реализации](symbols-0900.md#sym-899890)

Комментарий исходника

```
Returns next frame ready to be sent. Can be null.
```

<a id="sym-899905"></a>

## UE::RivermaxCore::Private::FFrameManager::EnqueFrameToSend

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameManager.h, строка 122 · prototype

```
void UE::RivermaxCore::Private::FFrameManager::EnqueFrameToSend(const TSharedPtr<FRivermaxOutputFrame> & Frame)
```

[Разбор связанной реализации](symbols-0900.md#sym-899893)

Комментарий исходника

```
Mark a frame as being ready to be sent
```

<a id="sym-899906"></a>

## UE::RivermaxCore::Private::FFrameManager::IsFrameAvailableToSend

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameManager.h, строка 125 · prototype

```
bool UE::RivermaxCore::Private::FFrameManager::IsFrameAvailableToSend()
```

[Разбор связанной реализации](symbols-0900.md#sym-899891)

Комментарий исходника

```
Returns next frame ready to be sent. Can be null.
```

<a id="sym-899907"></a>

## UE::RivermaxCore::Private::FFrameManager::FrameSentEvent

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameManager.h, строка 128 · prototype

```
void UE::RivermaxCore::Private::FFrameManager::FrameSentEvent()
```

[Разбор связанной реализации](symbols-0900.md#sym-899892)

Комментарий исходника

```
Mark a frame as sent
```

<a id="sym-899908"></a>

## UE::RivermaxCore::Private::FFrameManager::SetFrameData

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameManager.h, строка 131 · prototype

```
bool UE::RivermaxCore::Private::FFrameManager::SetFrameData(TSharedPtr<FRivermaxOutputInfoVideo> NewFrame,TSharedPtr<FRivermaxOutputFrame> ReservedFrame)
```

[Разбор связанной реализации](symbols-0900.md#sym-899894)

Комментарий исходника

```
Initiates memory copy for a given frame
```

<a id="sym-899909"></a>

## UE::RivermaxCore::Private::FFrameManager::OnDataCopied

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxFrameManager.h, строка 136 · prototype

```
void UE::RivermaxCore::Private::FFrameManager::OnDataCopied(const TSharedPtr<FBaseDataCopySideCar> & Sidecar)
```

[Разбор связанной реализации](symbols-0900.md#sym-899895)

Комментарий исходника

```
Called back when copy request was completed by allocator
```

<a id="sym-899910"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogRivermax)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-899911"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRivermax,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-899912"></a>

## UE::RivermaxCore::Private::RivermaxTimeHandler

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 78 · function

```
uint64_t UE::RivermaxCore::Private::RivermaxTimeHandler(void * Context)
```

AST · строки 78–87

```
80 Объявляет — IRivermaxCoreModule* RivermaxModule = FModuleManager::GetModulePtr<IRivermaxCoreModule>("RivermaxCore");
81 Если (RivermaxModule)
83   Возвращает RivermaxModule->GetRivermaxManager()->GetTime()
86 Возвращает 0
```

<a id="sym-899913"></a>

## UE::RivermaxCore::Private::FRivermaxManager::FRivermaxManager

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 89 · function

```
UE::RivermaxCore::Private::FRivermaxManager::FRivermaxManager()
```

AST · строки 89–102

```
90 Инициализирует — : DeviceFinder(MakeUnique<FRivermaxDeviceFinder>())
93 Ветка препроцессора — #if PLATFORM_WINDOWS
94   Если (CVarRivermaxEnableGPUDirectCapability.GetValueOnGameThread())
96     Вызывает FModuleManager::LoadModuleChecked<FCUDAModule>("CUDA")
101 Записывает в InitHandle значение FCoreDelegates::OnAllModuleLoadingPhasesComplete.AddRaw(this, &FRivermaxManager::InitializeLibrary)
```

<a id="sym-899914"></a>

## UE::RivermaxCore::Private::FRivermaxManager::~FRivermaxManager

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 104 · function

```
UE::RivermaxCore::Private::FRivermaxManager::~FRivermaxManager()
```

AST · строки 104–123

```
106 Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.Remove(InitHandle)
108 Если (bIsCleanupRequired)
110   Объявляет — rmx_status Status = GetApi()->rmx_cleanup();
111   Если (Status != RMX_OK)
113     Вызывает UE_LOGF(LogRivermax, Warning, "Failed to cleanup Rivermax Library. Status: %d", Status)
115   Вызывает UE_LOGF(LogRivermax, Log, "Rivermax Library has shutdown.")
118 Если (LibraryHandle != nullptr)
120   Вызывает FPlatformProcess::FreeDllHandle(LibraryHandle)
121   Записывает в LibraryHandle значение nullptr
```

<a id="sym-899915"></a>

## UE::RivermaxCore::Private::FRivermaxManager::IsManagerInitialized

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 125 · function

```
bool UE::RivermaxCore::Private::FRivermaxManager::IsManagerInitialized() const
```

AST · строки 125–128

```
127 Возвращает bIsInitialized
```

<a id="sym-899916"></a>

## UE::RivermaxCore::Private::FRivermaxManager::LoadRivermaxLibrary

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 130 · function

```
bool UE::RivermaxCore::Private::FRivermaxManager::LoadRivermaxLibrary()
```

AST · строки 130–200

```
132 Ветка препроцессора — #if defined(RIVERMAX_LIBRARY_PLATFORM_PATH) && defined(RIVERMAX_LIBRARY_NAME)
134   Объявляет — FString LibraryPath = TEXT(UE_STRINGIZE(RIVERMAX_LIBRARY_PLATFORM_PATH));
138   Объявляет — FString EnvVarRivermaxPath = FPlatformMisc::GetEnvironmentVariable(*RivermaxLibraryEnvironmentVariable);
139   Если (!EnvVarRivermaxPath.IsEmpty())
141     Если (FPaths::DirectoryExists(EnvVarRivermaxPath))
143       Записывает в LibraryPath значение EnvVarRivermaxPath
146   Иначе
148     Ветка препроцессора — #if PLATFORM_WINDOWS
150       Объявляет — FString MellanoxInstalledPath;
151       Объявляет — static const TCHAR* MLXFolder = TEXT("SOFTWARE\\Mellanox\\MLNX_WinOF2");
152       Объявляет — static const TCHAR* InstalledPathKey = TEXT("InstalledPath");
153       Объявляет — const bool bFoundKey = FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, MLXFolder, InstalledPathKey, MellanoxInstalledPath);
154       Если (bFoundKey)
157         Объявляет — const FString MellanoxRootDir = FPaths::Combine(MellanoxInstalledPath, TEXT("..\\Rivermax\\lib"));
158         Если (FPaths::DirectoryExists(MellanoxRootDir))
161           Записывает в LibraryPath значение MellanoxRootDir
164       Ветка препроцессора — #elif PLATFORM_LINUX
171   Объявляет — const FString LibraryName = TEXT(UE_STRINGIZE(RIVERMAX_LIBRARY_NAME));
172   Если (FPaths::DirectoryExists(LibraryPath))
174     Вызывает FPlatformProcess::PushDllDirectory(*LibraryPath)
175     Записывает в LibraryHandle значение FPlatformProcess::GetDllHandle(*LibraryName)
176     Вызывает FPlatformProcess::PopDllDirectory(*LibraryPath)
178   Ветка препроцессора — #if PLATFORM_LINUX
182     Если (LibraryHandle == nullptr)
184       Записывает в LibraryHandle значение FPlatformProcess::GetDllHandle(*LibraryName)
189 Объявляет — const bool bIsLibraryValid = LibraryHandle != nullptr;
190 Если (!bIsLibraryValid)
192   Вызывает UE_LOGF(LogRivermax, Log, "Failed to load Rivermax library.")
194 Иначе
196   Вызывает UE_LOGF(LogRivermax, Display, "Successfully loaded Rivermax library from '%ls'", *LibraryPath)
199 Возвращает bIsLibraryValid
```

<a id="sym-899917"></a>

## UE::RivermaxCore::Private::FRivermaxManager::GetTime

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 202 · function

```
uint64 UE::RivermaxCore::Private::FRivermaxManager::GetTime() const
```

AST · строки 202–235

```
204 Объявляет — uint64_t Time = 0;
206 Выбор ветви — switch (GetTimeSource())
208   Ветка ERivermaxTimeSource::PTP
211     Если (GetApi()->rmx_get_time(RMX_TIME_PTP, &Time) != RMX_OK)
213       Вызывает UE_LOGF(LogRivermax, Warning, "PTP time is the time source but was unavailable")
215     Выходит из ближайшего цикла или switch — break;
217   Ветка ERivermaxTimeSource::Engine
219     Записывает в Time значение uint64(FPlatformTime::Seconds() * 1E9)
220     Выходит из ближайшего цикла или switch — break;
222   Ветка ERivermaxTimeSource::System
225     Записывает в Time значение (uint64_t)std::chrono::duration_cast<std::chrono::nanoseconds>((std::chrono::system_clock::now()).time_since_epoch()).count()
226     Выходит из ближайшего цикла или switch — break;
228   Ветка default
230     Вызывает checkNoEntry()
234 Возвращает Time
```

<a id="sym-899918"></a>

## UE::RivermaxCore::Private::FRivermaxManager::LoadRivermaxFunctions

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 237 · function

```
bool UE::RivermaxCore::Private::FRivermaxManager::LoadRivermaxFunctions()
```

AST · строки 237–248

```
239 Вызывает memset(&FuncList, 0, sizeof(RIVERMAX_API_FUNCTION_LIST))
240 Записывает в bIsLibraryLoaded значение UE::RivermaxCore::Private::LoadLibraryFunctions(&FuncList, LibraryHandle)
242 Если (!bIsLibraryLoaded)
244   Вызывает UE_LOGF(LogRivermax, Log, "Failed to load Rivermax library functions.")
247 Возвращает bIsLibraryLoaded
```

<a id="sym-899919"></a>

## UE::RivermaxCore::Private::FRivermaxManager::GetTimeSource

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 250 · function

```
ERivermaxTimeSource UE::RivermaxCore::Private::FRivermaxManager::GetTimeSource() const
```

AST · строки 250–253

```
252 Возвращает TimeSource
```

<a id="sym-899920"></a>

## UE::RivermaxCore::Private::FRivermaxManager::SetCPUAffinity

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 255 · function

```
void UE::RivermaxCore::Private::FRivermaxManager::SetCPUAffinity(int32 CpuCore)
```

AST · строки 255–298

```
257 Если (CpuCore < 0)
259   Вызывает UE_LOGF(LogRivermax, Log, "Rivermax CPU affinity not set (CpuCore=%d)", CpuCore)
260   Завершает вызов без значения
263 Объявляет — const int32 NumLogicalCores = FPlatformMisc::NumberOfCoresIncludingHyperthreads();
264 Если (NumLogicalCores <= 0)
266   Вызывает UE_LOGF(LogRivermax, Warning, "Rivermax CPU affinity not set: could not query core count (CpuCore=%d)", CpuCore)
267   Завершает вызов без значения
270 Если (CpuCore >= NumLogicalCores)
272   Вызывает UE_LOGF(LogRivermax, Warning, "Rivermax CPU affinity not set: CpuCore=%d out of range [0..%d]", CpuCore, NumLogicalCores - 1)
273   Завершает вызов без значения
276 Объявляет — constexpr int32 BitsPerWord = 64;
277 Объявляет — const int32 NumBits = CpuCore + 1;
278 Объявляет — const int32 NumWords = (NumBits + BitsPerWord - 1) / BitsPerWord;
280 Объявляет — TArray<uint64_t> CpuMask;
281 Вызывает CpuMask.Init(0ull, NumWords)
283 Объявляет — const int32 WordIndex = CpuCore / BitsPerWord;
284 Объявляет — const int32 BitOffset = CpuCore % BitsPerWord;
285 Обновляет CpuMask[WordIndex] операцией |= с (1ULL << BitOffset)
287 Объявляет — const rmx_status Status = GetApi()->rmx_set_cpu_affinity(CpuMask.GetData(), static_cast<size_t>(NumBits));
289 Если (Status != RMX_OK)
291   Вызывает UE_LOGF(LogRivermax, Error, "Failed to set affinity to core %d (status=%d)", CpuCore, (int32)Status)
293 Иначе
295   Вызывает UE_LOGF(LogRivermax, Log, "Set CPU affinity to core %d", CpuCore)
```

<a id="sym-899921"></a>

## UE::RivermaxCore::Private::FRivermaxManager::InitializeLibrary

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 300 · function

```
void UE::RivermaxCore::Private::FRivermaxManager::InitializeLibrary()
```

AST · строки 300–405

```
302 Объявляет — bool bCanProceed = FApp::CanEverRender();
304 Если (bCanProceed)
306   Записывает в bCanProceed значение VerifyPrerequesites()
309 Если (bCanProceed)
311   Записывает в bCanProceed значение LoadRivermaxLibrary()
314 Если (bCanProceed)
316   Записывает в bCanProceed значение LoadRivermaxFunctions()
319 Если (bCanProceed)
322   Объявляет — const rmx_version Policy = { RMX_VERSION_MAJOR, RMX_VERSION_MINOR, RMX_VERSION_PATCH };
330   Вызывает GetApi()->rmx_enable_system_signal_handling()
332   Объявляет — const int32 Core = CVarRivermaxCoreAffinity.GetValueOnGameThread();
333   Вызывает SetCPUAffinity(Core)
335   Объявляет — const rmx_status Status = GetApi()->_rmx_init(&Policy);
336   Если (Status == RMX_OK)
338     Записывает в bIsCleanupRequired значение true
340     Объявляет — const URivermaxSettings* Settings = GetDefault<URivermaxSettings>();
341     Записывает в TimeSource значение Settings->TimeSource
342     Объявляет — bool bIsClockConfigured = InitializeClock(TimeSource);
344     Если (!bIsClockConfigured && TimeSource == ERivermaxTimeSource::PTP)
346       Записывает в TimeSource значение ERivermaxTimeSource::System
347       Записывает в bIsClockConfigured значение InitializeClock(TimeSource)
350     Если (bIsClockConfigured)
352       Объявляет — const rmx_version* CurrentVersion = GetApi()->rmx_get_version_numbers();
353       Если (CurrentVersion)
355         Если (CVarRivermaxEnableGPUDirectCapability.GetValueOnGameThread())
357           Вызывает VerifyGPUDirectCapability()
360         Вызывает InitializeTraceMarkupStrings()
362         Записывает в bIsLibraryInitialized значение true
363         Объявляет — const TCHAR* GPUDirectSupport = bIsGPUDirectSupported ? TEXT("with GPUDirect support.") : TEXT("without GPUDirect support.");
364         Если (RivermaxVersion[0] != CurrentVersion->major || RivermaxVersion[1] != CurrentVersion->minor || RivermaxVersion[2] != CurrentVersion->patch)
366           Вызывает UE_LOGF(LogRivermax, Warning, "Rivermax library version %d.%d.%d is not officially supported by this version of the engine.\n" "Please install version: %d.%d.%d or set the environment variable %ls to point to the lib folder of the Rivermax library.", CurrentVersion->major, CurrentVersion->minor, CurrentVersion->patch, RivermaxVersion[0], RivermaxVersion[1], RivermaxVersion[2], *RivermaxLibraryEnvironmentVariable)
371           Вызывает UE_LOGF(LogRivermax, Warning, "The engine will proceed with the current library version %ls However, there might be unexpected issues.", GPUDirectSupport)
373         Иначе
375           Вызывает UE_LOGF(LogRivermax, Log, "Rivermax library version %d.%d.%d successfully initialized, %ls", CurrentVersion->major, CurrentVersion->minor, CurrentVersion->patch, GPUDirectSupport)
378       Иначе
380         Вызывает UE_LOGF(LogRivermax, Log, "Failed to retrieve Rivermax library version. Status: %d", Status)
384   Иначе
384     Если (Status == RMX_LICENSE_ISSUE)
386       Вызывает UE_LOGF(LogRivermax, Warning, "Rivermax License could not be found. Have you configured RIVERMAX_LICENSE_PATH environment variable?")
388     Иначе
388       Если (Status > RMX_INVALID_PARAM_MIX && Status <= RMX_INVALID_PARAM_10)
390         Вызывает UE_LOGF(LogRivermax, Warning, "Rivermax initialization error, installed Rivermax SDK must be version %d.%d.%d.", RMX_VERSION_MAJOR, RMX_VERSION_MINOR, RMX_VERSION_PATCH)
393   Если (bIsLibraryInitialized == false)
395     Вызывает UE_LOGF(LogRivermax, Error, "Rivermax library failed to initialize. Status: %d", Status)
398 Иначе
400   Вызывает UE_LOGF(LogRivermax, Log, "Skipping Rivermax initialization. Library won't be usable.")
403 Записывает в bIsInitialized значение true
404 Вызывает PostInitDelegate.Broadcast()
```

<a id="sym-899922"></a>

## UE::RivermaxCore::Private::FRivermaxManager::GetDevices

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 407 · function

```
TConstArrayView<UE::RivermaxCore::FRivermaxDeviceInfo> UE::RivermaxCore::Private::FRivermaxManager::GetDevices() const
```

Возвращает результат DeviceFinder->GetDevices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает DeviceFinder->GetDevices()
```

<a id="sym-899923"></a>

## UE::RivermaxCore::Private::FRivermaxManager::GetMatchingDevice

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 412 · function

```
bool UE::RivermaxCore::Private::FRivermaxManager::GetMatchingDevice(const FString & InSourceIP,FString & OutDeviceIP) const
```

Возвращает результат DeviceFinder->ResolveIP с аргументами InSourceIP, OutDeviceIP. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–415

```
414 Возвращает DeviceFinder->ResolveIP(InSourceIP, OutDeviceIP)
```

<a id="sym-899924"></a>

## UE::RivermaxCore::Private::FRivermaxManager::IsValidIP

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 417 · function

```
bool UE::RivermaxCore::Private::FRivermaxManager::IsValidIP(const FString & InSourceIP) const
```

Возвращает результат DeviceFinder->IsValidIP с аргументами InSourceIP. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–420

```
419 Возвращает DeviceFinder->IsValidIP(InSourceIP)
```

<a id="sym-899925"></a>

## UE::RivermaxCore::Private::FRivermaxManager::IsGPUDirectSupported

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 422 · function

```
bool UE::RivermaxCore::Private::FRivermaxManager::IsGPUDirectSupported() const
```

AST · строки 422–425

```
424 Возвращает bIsGPUDirectSupported
```

<a id="sym-899926"></a>

## UE::RivermaxCore::Private::FRivermaxManager::VerifyGPUDirectCapability

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 427 · function

```
void UE::RivermaxCore::Private::FRivermaxManager::VerifyGPUDirectCapability()
```

AST · строки 427–491

```
429 Записывает в bIsGPUDirectSupported значение false
431 Ветка препроцессора — #if PLATFORM_WINDOWS
432   Объявляет — const ERHIInterfaceType RHIType = RHIGetInterfaceType();
433   Если (RHIType != ERHIInterfaceType::D3D12)
435     Вызывает UE_LOGF(LogRivermax, Log, "GPUDirect won't be available for Rivermax as it's only available with D3D12 RHI.")
436     Завершает вызов без значения
439   Объявляет — FCUDAModule* CudaModule = FModuleManager::GetModulePtr<FCUDAModule>("CUDA");
440   Если (CudaModule)
442     Объявляет — CUcontext Context = CudaModule->GetCudaContext();
443     Если (Context == nullptr)
445       Вызывает UE_LOGF(LogRivermax, Log, "GPUDirect won't be available for Rivermax since Cuda context can't be fetched.")
446       Завершает вызов без значения
449     Вызывает CudaModule->DriverAPI()->cuCtxPushCurrent(Context)
451     Объявляет — int DeviceCount = -1;
452     Объявляет — CUresult Result = CudaModule->DriverAPI()->cuDeviceGetCount(&DeviceCount);
453     Если (DeviceCount <= 0)
455       Вызывает UE_LOGF(LogRivermax, Log, "No Cuda compatible device found. GPUDirect won't be available for Rivermax. Cuda status: %d", Result)
456       Завершает вызов без значения
460     Объявляет — const int GPUIndex = CudaModule->GetCudaDeviceIndex();
461     Объявляет — CUdevice CudaDevice;
462     Записывает в Result значение CudaModule->DriverAPI()->cuDeviceGet(&CudaDevice, GPUIndex)
463     Если (Result != CUDA_SUCCESS)
465       Вызывает UE_LOGF(LogRivermax, Log, "Could not get a valid Cuda device. GPUDirect won't be available for Rivermax. Cuda status: %d", Result)
466       Завершает вызов без значения
470     Объявляет — int SupportsVMM = 0;
471     Записывает в Result значение CudaModule->DriverAPI()->cuDeviceGetAttribute(&SupportsVMM, CU_DEVICE_ATTRIBUTE_VIRTUAL_MEMORY_MANAGEMENT_SUPPORTED, CudaDevice)
472     Если (SupportsVMM != 1)
474       Вызывает UE_LOGF(LogRivermax, Log, "Cuda device doesn't support virtual memory management. GPUDirect won't be available for Rivermax. Cuda status: %d", Result)
475       Завершает вызов без значения
478     Объявляет — int SupportsRDMA = 0;
479     Записывает в Result значение CudaModule->DriverAPI()->cuDeviceGetAttribute(&SupportsRDMA, CU_DEVICE_ATTRIBUTE_GPU_DIRECT_RDMA_WITH_CUDA_VMM_SUPPORTED, CudaDevice)
480     Если (SupportsRDMA != 1)
482       Вызывает UE_LOGF(LogRivermax, Log, "Cuda device doesn't support RDMA. GPUDirect won't be available for Rivermax. Cuda status: %d", Result)
483       Завершает вызов без значения
486     Записывает в bIsGPUDirectSupported значение true
488   Ветка препроцессора — #else
489     Вызывает UE_LOG(LogRivermax, Log, TEXT("GPUDirect is not supported on this platform."))
```

<a id="sym-899927"></a>

## UE::RivermaxCore::Private::FRivermaxManager::InitializeClock

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 493 · function

```
bool UE::RivermaxCore::Private::FRivermaxManager::InitializeClock(ERivermaxTimeSource DesiredTimeSource)
```

AST · строки 493–570

```
495 Выбор ветви — switch (DesiredTimeSource)
497   Ветка ERivermaxTimeSource::PTP
499     Объявляет — FString PTPAddress;
500     Объявляет — const URivermaxSettings* Settings = GetDefault<URivermaxSettings>();
501     Если (DeviceFinder->ResolveIP(Settings->PTPInterfaceAddress, PTPAddress))
503       Объявляет — in_addr DeviceIPAddr;
504       Если (inet_pton(AF_INET, StringCast<ANSICHAR>(*PTPAddress).Get(), &DeviceIPAddr))
506         Вызывает UE_LOGF(LogRivermax, Display, "Configure Rivermax clock for PTP using device interface %ls", *PTPAddress)
507         Объявляет — rmx_device_iface DeviceInterface;
508         Объявляет — rmx_ip_addr RmaxDeviceAddr;
509         Записывает в RmaxDeviceAddr.family значение AF_INET
510         Записывает в RmaxDeviceAddr.addr.ipv4 значение DeviceIPAddr
511         Объявляет — rmx_status Status = GetApi()->rmx_retrieve_device_iface(&DeviceInterface, &RmaxDeviceAddr);
512         Если (Status == RMX_OK)
514           Объявляет — rmx_ptp_clock_params PTPClockParameters;
515           Вызывает GetApi()->rmx_init_ptp_clock(&PTPClockParameters)
516           Вызывает GetApi()->rmx_set_ptp_clock_device(&PTPClockParameters, &DeviceInterface)
517           Записывает в Status значение GetApi()->rmx_use_ptp_clock(&PTPClockParameters)
518           Если (Status == RMX_OK)
520             Возвращает true
522           Иначе
522             Если (Status == RMX_CLOCK_TYPE_NOT_SUPPORTED)
524               Вызывает UE_LOGF(LogRivermax, Warning, "PTP clock not supported on device interface %ls. Falling back to system clock.", *PTPAddress)
526             Иначе
528               Вызывает UE_LOGF(LogRivermax, Warning, "Failed to configure PTP clock on device interface %ls with error '%d'. Falling back to system clock.", *PTPAddress, Status)
531         Иначе
533           Вызывает UE_LOGF(LogRivermax, Warning, "Failed to get device with IP %ls during PTP clock configuration, Status: '%d'. Falling back to system clock.", *PTPAddress, Status)
536         Возвращает false
540     Вызывает UE_LOGF(LogRivermax, Warning, "Failed to configure PTP clock. Device interface %ls was invalid. Falling back to system clock.", *PTPAddress)
541     Возвращает false
543   Ветка ERivermaxTimeSource::Engine
545     Объявляет — rmx_user_clock_params UserClockParameters;
546     Вызывает FuncList.rmx_init_user_clock(&UserClockParameters)
547     Вызывает FuncList.rmx_set_user_clock_handler(&UserClockParameters, RivermaxTimeHandler)
549     Вызывает UE_LOGF(LogRivermax, Display, "Configure Rivermax clock for engine time")
550     Объявляет — const rmx_status Status = FuncList.rmx_use_user_clock(&UserClockParameters);
551     Если (Status != RMX_OK)
553       Вызывает UE_LOGF(LogRivermax, Warning, "Failed to configure clock to use engine time with error '%d'.", Status)
556     Возвращает Status == RMX_OK
558   Ветка ERivermaxTimeSource::System
561     Вызывает UE_LOGF(LogRivermax, Display, "Configure Rivermax clock for system time")
562     Возвращает true
564   Ветка default
566     Вызывает checkNoEntry()
567     Возвращает false
```

<a id="sym-899928"></a>

## UE::RivermaxCore::Private::FRivermaxManager::IsLibraryInitialized

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 572 · function

```
bool UE::RivermaxCore::Private::FRivermaxManager::IsLibraryInitialized() const
```

AST · строки 572–575

```
574 Возвращает bIsLibraryInitialized
```

<a id="sym-899929"></a>

## UE::RivermaxCore::Private::FRivermaxManager::ValidateLibraryIsLoaded

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 577 · function

```
bool UE::RivermaxCore::Private::FRivermaxManager::ValidateLibraryIsLoaded() const
```

AST · строки 577–595

```
579 Объявляет — static const FText ErrorText = LOCTEXT("RivermaxLibraryError", "Rivermax library was not initialized correctly. Did you install the Rivermax SDK?");
581 Если (!bIsLibraryInitialized)
583   Ветка препроцессора — #if WITH_EDITOR
584     Если (GEditor)
586       Объявляет — FNotificationInfo Info{ErrorText};
587       Записывает в Info.ExpireDuration значение 5.0f
588       Вызывает FSlateNotificationManager::Get().AddNotification(Info)
591   Вызывает UE_LOGF(LogRivermax, Warning, "%ls", *ErrorText.ToString())
594 Возвращает bIsLibraryInitialized
```

<a id="sym-899930"></a>

## UE::RivermaxCore::Private::FRivermaxManager::GetApi

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 597 · function

```
const UE::RivermaxCore::Private::RIVERMAX_API_FUNCTION_LIST * UE::RivermaxCore::Private::FRivermaxManager::GetApi() const
```

AST · строки 597–605

```
599 Если (bIsLibraryLoaded)
601   Возвращает &FuncList
604 Возвращает nullptr
```

<a id="sym-899931"></a>

## UE::RivermaxCore::Private::FRivermaxManager::OnPostRivermaxManagerInit

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 607 · function

```
FOnPostRivermaxManagerInit & UE::RivermaxCore::Private::FRivermaxManager::OnPostRivermaxManagerInit()
```

Границы Ctags · строки 607–610

```
609 Возвращает PostInitDelegate
```

<a id="sym-899932"></a>

## UE::RivermaxCore::Private::FRivermaxManager::VerifyPrerequesites

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 612 · function

```
bool UE::RivermaxCore::Private::FRivermaxManager::VerifyPrerequesites()
```

AST · строки 612–667

```
614 Объявляет — bool bSuccess = false;
616 Ветка препроцессора — #if PLATFORM_WINDOWS
619   Объявляет — FString RivermaxSetupValue;
620   Объявляет — static const TCHAR* MLXFolder = TEXT("SYSTEM\\CurrentControlSet\\Services\\mlx5\\Parameters");
621   Объявляет — static const TCHAR* RivermaxKey = TEXT("RivermaxSetup");
622   Объявляет — const bool bFoundKey = FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, MLXFolder, RivermaxKey, RivermaxSetupValue);
623   Если (bFoundKey)
625     Объявляет — int32 KeyValue = 0;
626     Вызывает LexFromString(KeyValue, *RivermaxSetupValue)
627     Если (KeyValue == 1)
629       Записывает в bSuccess значение true
630       Вызывает UE_LOGF(LogRivermax, Verbose, "Rivermax setup registry key was found and enabled.")
632     Иначе
634       Вызывает UE_LOGF(LogRivermax, Warning, "Rivermax setup registry key was found but not enabled.")
637   Иначе
639     Вызывает UE_LOGF(LogRivermax, Warning, "Could not find RivermaxSetup registry key. Verify installation and reboot your machine.")
641   Ветка препроцессора — #elif PLATFORM_LINUX
645     Если (access("/sys/module/mlx5_core", F_OK) == 0)
647       Записывает в bSuccess значение true
649     Иначе
651       Вызывает UE_LOG(LogRivermax, Warning, TEXT("mlx5_core kernel module is not loaded. Verify Mellanox/NVIDIA OFED driver installation."))
655 Если (bSuccess)
659   Записывает в bSuccess значение DeviceFinder->GetDevices().Num() > 0
660   Если (!bSuccess)
662     Вызывает UE_LOGF(LogRivermax, Warning, "Could not find any compatible Rivermax network adapters.")
666 Возвращает bSuccess
```

<a id="sym-899933"></a>

## UE::RivermaxCore::Private::FRivermaxManager::IsGPUDirectInputSupported

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 669 · function

```
bool UE::RivermaxCore::Private::FRivermaxManager::IsGPUDirectInputSupported() const
```

AST · строки 669–672

```
671 Возвращает bIsGPUDirectSupported && CVarRivermaxEnableGPUDirectInputCapability.GetValueOnAnyThread()
```

<a id="sym-899934"></a>

## UE::RivermaxCore::Private::FRivermaxManager::IsGPUDirectOutputSupported

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 674 · function

```
bool UE::RivermaxCore::Private::FRivermaxManager::IsGPUDirectOutputSupported() const
```

AST · строки 674–677

```
676 Возвращает bIsGPUDirectSupported && CVarRivermaxEnableGPUDirectOutputCapability.GetValueOnAnyThread()
```

<a id="sym-899935"></a>

## UE::RivermaxCore::Private::FRivermaxManager::EnableDynamicHeaderSupport

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 679 · function

```
bool UE::RivermaxCore::Private::FRivermaxManager::EnableDynamicHeaderSupport(const FString & Interface)
```

AST с фрагментами · строки 679–738

```
681 Если (uint32* Users = DynamicHeaderUsers.Find(Interface))
683   Операция — (*Users)++
684   Возвращает true
687 Объявляет — sockaddr_in RivermaxDevice;
688 Вызывает FMemory::Memset(&RivermaxDevice, 0, sizeof(RivermaxDevice))
689 Если (inet_pton(AF_INET, StringCast<ANSICHAR>(*Interface).Get(), &RivermaxDevice.sin_addr) != 1)
691   Вызывает UE_LOGF(LogRivermax, Warning, "Failed to use inet_pton for interface '%ls'", *Interface)
692   Возвращает false
695 Объявляет — rmx_device_iface DeviceInterface;
696 Объявляет — rmx_ip_addr RmaxDeviceAddr;
697 Записывает в RmaxDeviceAddr.family значение AF_INET
698 Записывает в RmaxDeviceAddr.addr.ipv4 значение RivermaxDevice.sin_addr
699 Объявляет — rmx_status Status = GetApi()->rmx_retrieve_device_iface(&DeviceInterface, &RmaxDeviceAddr);
700 Если (Status != RMX_OK)
702   Вызывает UE_LOGF(LogRivermax, Warning, "Failed to get device for interface '%ls'", *Interface)
703   Возвращает false
706 Объявляет — rmx_device_capabilities Capabilities;
707 Вызывает rmx_clear_device_capabilities_enquiry(&Capabilities)
708 Вызывает rmx_mark_device_capability_for_enquiry(&Capabilities, RMX_DEVICE_CAP_RTP_DYNAMIC_HDS)
709 Записывает в Status значение GetApi()->rmx_enquire_device_capabilities(&DeviceInterface, &Capabilities)
710 Если (Status != RMX_OK)
712   Вызывает UE_LOGF(LogRivermax, Warning, "Failed to query capabilities for device IP '%ls'", *Interface)
713   Возвращает false
716 Объявляет — const bool bIsDynamicHeaderSplitSupported = rmx_is_device_capability_supported(&Capabilities, RMX_DEVICE_CAP_RTP_DYNAMIC_HDS);
717 Если (!bIsDynamicHeaderSplitSupported)
719   Вызывает UE_LOGF(LogRivermax, Warning, "RTP dynamic header data split is not supported for device IP '%ls'.\nMake sure firmware is updated and FLEX_PARSER is configured according to deployment guide.", *Interface)
720   Возвращает false
723 Объявляет — rmx_device_config DeviceConfiguration;
724 Вызывает rmx_clear_device_config_attributes(&DeviceConfiguration)
725 Объявляет — constexpr rmx_device_config_attribute Attribute = RMX_DEVICE_CONFIG_RTP_SMPTE_2110_20_DYNAMIC_HDS;
726 Вызывает rmx_set_device_config_attribute(&DeviceConfiguration, Attribute)
728 Записывает в Status значение GetApi()->rmx_apply_device_config(&DeviceInterface, &DeviceConfiguration)
729 Если (Status != RMX_OK)
731   Вызывает UE_LOGF(LogRivermax, Warning, "Could not enable dynamic header split for device IP '%ls'. Error: %d", *Interface, Status)
732   Возвращает false
735 Вызывает UE_LOGF(LogRivermax, Log, "Dynamic header split for device IP '%ls' has been enabled.", *Interface)
736 Вызывает DynamicHeaderUsers.FindOrAdd(Interface, 1)
737 Возвращает true
```

<a id="sym-899936"></a>

## UE::RivermaxCore::Private::FRivermaxManager::DisableDynamicHeaderSupport

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 740 · function

```
void UE::RivermaxCore::Private::FRivermaxManager::DisableDynamicHeaderSupport(const FString & Interface)
```

AST · строки 740–794

```
742 Если (uint32* Users = DynamicHeaderUsers.Find(Interface))
744   Операция — (*Users)--
745   Если ((*Users) > 0)
747     Завершает вызов без значения
750   Объявляет — bool bCanUnsetDevice = true;
751   Объявляет — sockaddr_in DeviceToUse;
752   Вызывает FMemory::Memset(&DeviceToUse, 0, sizeof(DeviceToUse))
753   Если (inet_pton(AF_INET, StringCast<ANSICHAR>(*Interface).Get(), &DeviceToUse.sin_addr) != 1)
755     Вызывает UE_LOGF(LogRivermax, Warning, "Failed to use inet_pton for interface '%ls'", *Interface)
756     Записывает в bCanUnsetDevice значение false
759   Объявляет — rmx_device_iface DeviceInterface;
760   Если (bCanUnsetDevice)
762     Объявляет — rmx_ip_addr RmaxDeviceAddr;
763     Записывает в RmaxDeviceAddr.family значение AF_INET
764     Записывает в RmaxDeviceAddr.addr.ipv4 значение DeviceToUse.sin_addr
765     Объявляет — rmx_status Status = GetApi()->rmx_retrieve_device_iface(&DeviceInterface, &RmaxDeviceAddr);
766     Если (Status != RMX_OK)
768       Вызывает UE_LOGF(LogRivermax, Warning, "Failed to get device for interface '%ls'", *Interface)
769       Записывает в bCanUnsetDevice значение false
773   Если (bCanUnsetDevice)
776     Объявляет — rmx_device_config DeviceConfiguration;
777     Вызывает rmx_clear_device_config_attributes(&DeviceConfiguration)
778     Объявляет — constexpr rmx_device_config_attribute Attribute = RMX_DEVICE_CONFIG_RTP_SMPTE_2110_20_DYNAMIC_HDS;
779     Вызывает rmx_set_device_config_attribute(&DeviceConfiguration, Attribute)
781     Объявляет — const rmx_status Status = GetApi()->rmx_revert_device_config(&DeviceInterface, &DeviceConfiguration);
782     Если (Status != RMX_OK)
784       Вызывает UE_LOGF(LogRivermax, Warning, "Could not disable dynamic header split for device IP '%ls'. Error: %d", *Interface, Status)
786     Иначе
788       Вызывает UE_LOGF(LogRivermax, Log, "Dynamic header split for device IP '%ls' has been disabled.", *Interface)
792   Вызывает DynamicHeaderUsers.Remove(Interface)
```

<a id="sym-899937"></a>

## UE::RivermaxCore::Private::FRivermaxManager::InitializeTraceMarkupStrings

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.cpp, строка 796 · function

```
void UE::RivermaxCore::Private::FRivermaxManager::InitializeTraceMarkupStrings()
```

AST · строки 796–810

```
798 Объявляет — constexpr uint8 MarkupCount = 10;
800 Цикл — for (uint8 Index = 0; Index < MarkupCount; ++Index)
802   Вызывает FRivermaxTracingUtils::RmaxOutMediaCapturePipeTraceEvents.Add(Index, FString::Printf(TEXT("MediaCapturePipe: %u"), Index))
803   Вызывает FRivermaxTracingUtils::RmaxOutSendingFrameTraceEvents.Add(Index, FString::Printf(TEXT("RmaxOut Sending: %u"), Index))
804   Вызывает FRivermaxTracingUtils::RmaxOutFrameReadyTraceEvents.Add(Index, FString::Printf(TEXT("RmaxOut FrameReady: %u"), Index))
805   Вызывает FRivermaxTracingUtils::RmaxInStartingFrameTraceEvents.Add(Index, FString::Printf(TEXT("RmaxIn Starting: %u"), Index))
806   Вызывает FRivermaxTracingUtils::RmaxInReceivedFrameTraceEvents.Add(Index, FString::Printf(TEXT("RmaxIn Received: %u"), Index))
807   Вызывает FRivermaxTracingUtils::RmaxInSelectedFrameTraceEvents.Add(Index, FString::Printf(TEXT("RmaxIn Selected: %u"), Index))
808   Вызывает FRivermaxTracingUtils::RmaxOutAncSendingFrameTraceEvents.Add(Index, FString::Printf(TEXT("RmaxOut ANC Sending: %u"), Index))
```

<a id="sym-899938"></a>

## UE::RivermaxCore::Private::FRivermaxManager::FRivermaxManager

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 15 · prototype

```
UE::RivermaxCore::Private::FRivermaxManager::FRivermaxManager()
```

[Разбор связанной реализации](symbols-0900.md#sym-899913)

<a id="sym-899939"></a>

## UE::RivermaxCore::Private::FRivermaxManager::~FRivermaxManager

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 16 · prototype

```
UE::RivermaxCore::Private::FRivermaxManager::~FRivermaxManager()
```

[Разбор связанной реализации](symbols-0900.md#sym-899914)

<a id="sym-899940"></a>

## UE::RivermaxCore::Private::FRivermaxManager::IsManagerInitialized

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 20 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxManager::IsManagerInitialized() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899915)

Комментарий исходника

```
~ Begin IRivermaxManager interface
```

<a id="sym-899941"></a>

## UE::RivermaxCore::Private::FRivermaxManager::IsLibraryInitialized

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 21 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxManager::IsLibraryInitialized() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899928)

<a id="sym-899942"></a>

## UE::RivermaxCore::Private::FRivermaxManager::ValidateLibraryIsLoaded

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 22 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxManager::ValidateLibraryIsLoaded() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899929)

<a id="sym-899943"></a>

## UE::RivermaxCore::Private::FRivermaxManager::GetApi

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 23 · prototype

```
const RIVERMAX_API_FUNCTION_LIST * UE::RivermaxCore::Private::FRivermaxManager::GetApi() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 330](symbols-0900.md#sym-899921) · [строка 515](symbols-0900.md#sym-899927)

<a id="sym-899944"></a>

## UE::RivermaxCore::Private::FRivermaxManager::OnPostRivermaxManagerInit

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 24 · prototype

```
FOnPostRivermaxManagerInit & UE::RivermaxCore::Private::FRivermaxManager::OnPostRivermaxManagerInit()
```

[Разбор связанной реализации](symbols-0900.md#sym-899931)

<a id="sym-899945"></a>

## UE::RivermaxCore::Private::FRivermaxManager::GetTime

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 25 · prototype

```
uint64 UE::RivermaxCore::Private::FRivermaxManager::GetTime() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899917)

<a id="sym-899946"></a>

## UE::RivermaxCore::Private::FRivermaxManager::GetTimeSource

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 26 · prototype

```
ERivermaxTimeSource UE::RivermaxCore::Private::FRivermaxManager::GetTimeSource() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899919)

<a id="sym-899947"></a>

## UE::RivermaxCore::Private::FRivermaxManager::GetDevices

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 27 · prototype

```
TConstArrayView<FRivermaxDeviceInfo> UE::RivermaxCore::Private::FRivermaxManager::GetDevices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-899948"></a>

## UE::RivermaxCore::Private::FRivermaxManager::GetMatchingDevice

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 28 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxManager::GetMatchingDevice(const FString & InSourceIP,FString & OutDeviceIP) const
```

[Разбор связанной реализации](symbols-0900.md#sym-899923)

<a id="sym-899949"></a>

## UE::RivermaxCore::Private::FRivermaxManager::IsValidIP

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 29 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxManager::IsValidIP(const FString & InSourceIP) const
```

[Разбор связанной реализации](symbols-0900.md#sym-899924)

<a id="sym-899950"></a>

## UE::RivermaxCore::Private::FRivermaxManager::IsGPUDirectSupported

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 30 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxManager::IsGPUDirectSupported() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899925)

<a id="sym-899951"></a>

## UE::RivermaxCore::Private::FRivermaxManager::IsGPUDirectInputSupported

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 31 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxManager::IsGPUDirectInputSupported() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899933)

<a id="sym-899952"></a>

## UE::RivermaxCore::Private::FRivermaxManager::IsGPUDirectOutputSupported

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 32 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxManager::IsGPUDirectOutputSupported() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899934)

<a id="sym-899953"></a>

## UE::RivermaxCore::Private::FRivermaxManager::EnableDynamicHeaderSupport

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 33 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxManager::EnableDynamicHeaderSupport(const FString & Interface)
```

[Разбор связанной реализации](symbols-0900.md#sym-899935)

<a id="sym-899954"></a>

## UE::RivermaxCore::Private::FRivermaxManager::DisableDynamicHeaderSupport

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 34 · prototype

```
void UE::RivermaxCore::Private::FRivermaxManager::DisableDynamicHeaderSupport(const FString & Interface)
```

[Разбор связанной реализации](symbols-0900.md#sym-899936)

<a id="sym-899955"></a>

## UE::RivermaxCore::Private::FRivermaxManager::LoadRivermaxLibrary

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 40 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxManager::LoadRivermaxLibrary()
```

[Разбор связанной реализации](symbols-0900.md#sym-899916)

Комментарий исходника

```
Loads the rivermax dll shipping with engine
```

<a id="sym-899956"></a>

## UE::RivermaxCore::Private::FRivermaxManager::LoadRivermaxFunctions

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 43 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxManager::LoadRivermaxFunctions()
```

[Разбор связанной реализации](symbols-0900.md#sym-899918)

Комментарий исходника

```
Load function pointers from the DLL.
```

<a id="sym-899957"></a>

## UE::RivermaxCore::Private::FRivermaxManager::InitializeLibrary

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 46 · prototype

```
void UE::RivermaxCore::Private::FRivermaxManager::InitializeLibrary()
```

[Разбор связанной реализации](symbols-0900.md#sym-899921)

Комментарий исходника

```
Initializes rivermax library
```

<a id="sym-899958"></a>

## UE::RivermaxCore::Private::FRivermaxManager::SetCPUAffinity

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 49 · prototype

```
void UE::RivermaxCore::Private::FRivermaxManager::SetCPUAffinity(int32 CpuCore)
```

[Разбор связанной реализации](symbols-0900.md#sym-899920)

Комментарий исходника

```
Sets CPU affinity for Rivermax
```

<a id="sym-899959"></a>

## UE::RivermaxCore::Private::FRivermaxManager::VerifyGPUDirectCapability

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 52 · prototype

```
void UE::RivermaxCore::Private::FRivermaxManager::VerifyGPUDirectCapability()
```

[Разбор связанной реализации](symbols-0900.md#sym-899926)

Комментарий исходника

```
Verify if system is capable of doing GPUDirect
```

<a id="sym-899960"></a>

## UE::RivermaxCore::Private::FRivermaxManager::InitializeClock

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 55 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxManager::InitializeClock(ERivermaxTimeSource DesiredTimeSource)
```

[Разбор связанной реализации](symbols-0900.md#sym-899927)

Комментарий исходника

```
Initializes clock used by Rivermax internals
```

<a id="sym-899961"></a>

## UE::RivermaxCore::Private::FRivermaxManager::VerifyPrerequesites

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 58 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxManager::VerifyPrerequesites()
```

[Разбор связанной реализации](symbols-0900.md#sym-899932)

Комментарий исходника

```
Verify if all prerequesites to go through Rivermax initialization have been met
```

<a id="sym-899962"></a>

## UE::RivermaxCore::Private::FRivermaxManager::InitializeTraceMarkupStrings

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxManager.h, строка 61 · prototype

```
void UE::RivermaxCore::Private::FRivermaxManager::InitializeTraceMarkupStrings()
```

[Разбор связанной реализации](symbols-0900.md#sym-899937)

Комментарий исходника

```
Initializes maps of strings used in various trace events to avoid allocating them continuously
```

<a id="sym-899963"></a>

## UE::RivermaxCore::Private::FRivermaxOutputFrame::FRivermaxOutputFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxOutputFrame.cpp, строка 7 · function

```
UE::RivermaxCore::Private::FRivermaxOutputFrame::FRivermaxOutputFrame()
```

AST · строки 7–11

```
8 Инициализирует — : Buffer(nullptr)
10 Вызывает Clear()
```

<a id="sym-899964"></a>

## UE::RivermaxCore::Private::FRivermaxOutputFrame::Clear

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxOutputFrame.cpp, строка 13 · function

```
void UE::RivermaxCore::Private::FRivermaxOutputFrame::Clear()
```

AST · строки 13–17

```
15 Записывает в PacketCounter значение 0
16 Записывает в LineNumber значение 0
```

<a id="sym-899965"></a>

## UE::RivermaxCore::Private::FRivermaxOutputFrame::Reset

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxOutputFrame.cpp, строка 19 · function

```
void UE::RivermaxCore::Private::FRivermaxOutputFrame::Reset()
```

AST · строки 19–23

```
21 Записывает в bCaughtTimingIssue значение false
22 Вызывает Clear()
```

<a id="sym-899966"></a>

## UE::RivermaxCore::Private::FRivermaxOutputFrame::FRivermaxOutputFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxOutputFrame.h, строка 19 · prototype

```
UE::RivermaxCore::Private::FRivermaxOutputFrame::FRivermaxOutputFrame()
```

[Разбор связанной реализации](symbols-0900.md#sym-899963)

<a id="sym-899967"></a>

## UE::RivermaxCore::Private::FRivermaxOutputFrame::FRivermaxOutputFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxOutputFrame.h, строка 20 · prototype

```
UE::RivermaxCore::Private::FRivermaxOutputFrame::FRivermaxOutputFrame(const FRivermaxOutputFrame &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-899968"></a>

## UE::RivermaxCore::Private::FRivermaxOutputFrame::operator =

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxOutputFrame.h, строка 21 · prototype

```
FRivermaxOutputFrame & UE::RivermaxCore::Private::FRivermaxOutputFrame::operator =(const FRivermaxOutputFrame &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-899969"></a>

## UE::RivermaxCore::Private::FRivermaxOutputFrame::Clear

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxOutputFrame.h, строка 24 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutputFrame::Clear()
```

[Разбор связанной реализации](symbols-0900.md#sym-899964)

Комментарий исходника

```
Reset internal counters to make it resendable
```

<a id="sym-899970"></a>

## UE::RivermaxCore::Private::FRivermaxOutputFrame::Reset

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxOutputFrame.h, строка 27 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutputFrame::Reset()
```

[Разбор связанной реализации](symbols-0900.md#sym-899965)

Комментарий исходника

```
Reset identifier and internal counters to make it available
```

<a id="sym-899971"></a>

## UE::RivermaxCore::Private::FRivermaxOutputFrame::SetFrameCounter

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxOutputFrame.h, строка 70 · function

```
void UE::RivermaxCore::Private::FRivermaxOutputFrame::SetFrameCounter(uint64 InFrameCounter)
```

Выполняет присваивание FrameCounter из InFrameCounter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в FrameCounter значение InFrameCounter
```

<a id="sym-899972"></a>

## UE::RivermaxCore::Private::FRivermaxOutputFrame::GetFrameCounter

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxOutputFrame.h, строка 78 · function

```
uint64 UE::RivermaxCore::Private::FRivermaxOutputFrame::GetFrameCounter()
```

AST · строки 78–81

```
80 Возвращает FrameCounter
```

<a id="sym-899973"></a>

## UE::RivermaxCore::Private::FRivermaxOutputFrame::IsReadyForReuse

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxOutputFrame.h, строка 86 · function

```
bool UE::RivermaxCore::Private::FRivermaxOutputFrame::IsReadyForReuse()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–89

```
88 Возвращает true
```

<a id="sym-899974"></a>

## UE::RivermaxCore::Private::FRivermaxOutputFrame::ShutdownPoolable

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxOutputFrame.h, строка 94 · function

```
void UE::RivermaxCore::Private::FRivermaxOutputFrame::ShutdownPoolable()
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-899975"></a>

## UE::RivermaxCore::GetNextAlignmentPoint

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxPTPUtils.cpp, строка 10 · function

```
uint64 UE::RivermaxCore::GetNextAlignmentPoint(const uint64 InPTPTimeNanosec,const FFrameRate & InRate)
```

AST · строки 10–21

```
17 Объявляет — const uint64 CurrentFrameNumber = GetFrameNumber(InPTPTimeNanosec, InRate);
20 Возвращает GetAlignmentPointFromFrameNumber(CurrentFrameNumber + 1, InRate)
```

<a id="sym-899976"></a>

## UE::RivermaxCore::GetAlignmentPointFromFrameNumber

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxPTPUtils.cpp, строка 23 · function

```
uint64 UE::RivermaxCore::GetAlignmentPointFromFrameNumber(const uint64 InFrameNumber,const FFrameRate & InRate)
```

AST · строки 23–37

```
28 Объявляет — const uint64 Nanoscale = 1E9;
30 Объявляет — const uint64 NextAlignment = (InFrameNumber / InRate.Numerator) * InRate.Denominator;
31 Объявляет — const uint64 NextAlignmentRemainderInterm = (InFrameNumber % InRate.Numerator) * InRate.Denominator;
32 Объявляет — const uint64 NextAlignmentRemainder = (NextAlignmentRemainderInterm * Nanoscale) / InRate.Numerator;
35 Объявляет — const uint64 OneNanoUp = (NextAlignmentRemainderInterm * Nanoscale) % InRate.Numerator > 0 ? 1 : 0;
36 Возвращает (NextAlignment * Nanoscale) + NextAlignmentRemainder + OneNanoUp
```

<a id="sym-899977"></a>

## UE::RivermaxCore::GetFrameNumber

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxPTPUtils.cpp, строка 39 · function

```
uint64 UE::RivermaxCore::GetFrameNumber(const uint64 InPTPTimeNanosec,const FFrameRate & InRate)
```

AST · строки 39–66

```
41 Объявляет — const uint64 NanoScale = 1E9;
45 Объявляет — const uint64 PTPSeconds = InPTPTimeNanosec / NanoScale;
46 Объявляет — const uint64 PTPNanoSeconds = InPTPTimeNanosec % NanoScale;
49 Объявляет — const uint64 FSec = (PTPSeconds * InRate.Numerator) / InRate.Denominator;
55 Объявляет — const uint64 FNanoSec = (PTPNanoSeconds * InRate.Numerator) / (InRate.Denominator * NanoScale);
61 Объявляет — uint64 FractionalFrames = NanoScale * ((PTPSeconds * InRate.Numerator) % InRate.Denominator);
62 Обновляет FractionalFrames операцией += с (PTPNanoSeconds * InRate.Numerator) % (InRate.Denominator * NanoScale)
63 Записывает в FractionalFrames значение FractionalFrames / (InRate.Denominator * NanoScale)
65 Возвращает FSec + FNanoSec + FractionalFrames
```

<a id="sym-899978"></a>

## URivermaxSettings::GetCategoryName

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxSettings.cpp, строка 6 · function

```
FName URivermaxSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6–9

```
8 Возвращает TEXT("Plugins")
```

<a id="sym-899979"></a>

## URivermaxSettings::GetSectionText

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxSettings.cpp, строка 12 · function

```
FText URivermaxSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "RivermaxCorePlugin", "RivermaxSettingsSection", "NVIDIA Rivermax". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает NSLOCTEXT("RivermaxCorePlugin", "RivermaxSettingsSection", "NVIDIA Rivermax")
```

<a id="sym-899980"></a>

## UE::RivermaxCore::FRivermaxAncOutputOptions::FRivermaxAncOutputOptions

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxTypes.cpp, строка 9 · function

```
UE::RivermaxCore::FRivermaxAncOutputOptions::FRivermaxAncOutputOptions(uint8 InDID,uint8 InSDID)
```

AST · строки 9–17

```
11 Объявляет — using namespace UE::RivermaxCore::Private::Utils;
12 Записывает в DID значение MakeDataIdentificationWord(InDID)
13 Записывает в SDID значение MakeDataIdentificationWord(InSDID)
14 Записывает в DIDRaw значение InDID
15 Записывает в SDIDRaw значение InSDID
16 Записывает в Port значение 50010
```

<a id="sym-899981"></a>

## UE::RivermaxCore::Private::Utils::TimestampToFrameNumber

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxUtils.cpp, строка 18 · function

```
uint32 UE::RivermaxCore::Private::Utils::TimestampToFrameNumber(uint32 Timestamp,const FFrameRate & FrameRate)
```

AST · строки 18–24

```
20 Объявляет — using namespace UE::RivermaxCore::Private::Utils;
21 Объявляет — const double MediaFrameTime = Timestamp / MediaClockSampleRate;
22 Объявляет — const uint32 FrameNumber = FMath::RoundToInt(MediaFrameTime * FrameRate.AsDecimal());
23 Возвращает FrameNumber
```

<a id="sym-899982"></a>

## UE::RivermaxCore::Private::Utils::GetTimestampFromTime

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxUtils.cpp, строка 27 · function

```
uint32 UE::RivermaxCore::Private::Utils::GetTimestampFromTime(uint64 InTimeNanosec,double InMediaClockRate)
```

AST · строки 27–41

```
32 Объявляет — const uint64 Nanoscale = 1E9;
33 Объявляет — const uint64 Seconds = InTimeNanosec / Nanoscale;
34 Объявляет — const uint64 Nanoseconds = InTimeNanosec % Nanoscale;
35 Объявляет — const uint64 MediaFrameNumber = Seconds * InMediaClockRate;
36 Объявляет — const uint64 MediaSubFrameNumber = Nanoseconds * InMediaClockRate / Nanoscale;
37 Объявляет — const double Mask = 0x100000000;
38 Объявляет — const double MediaTime = FMath::Fmod(MediaFrameNumber, Mask);
39 Объявляет — const double MediaSubTime = FMath::Fmod(MediaSubFrameNumber, Mask);
40 Возвращает MediaTime + MediaSubTime
```

<a id="sym-899983"></a>

## UE::RivermaxCore::Private::Utils::GetTimecodeFromTime

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxUtils.cpp, строка 43 · function

```
FTimecode UE::RivermaxCore::Private::Utils::GetTimecodeFromTime(uint64 InTimeNanosec,double InMediaClockRate,const FFrameRate & FrameRate)
```

AST · строки 43–60

```
45 Объявляет — FTimespan Timespan = FTimespan(InTimeNanosec / ETimespan::NanosecondsPerTick);
48 Объявляет — constexpr int32 DaylightSavingTimeHourOffset = 0;
49 Объявляет — constexpr int32 UTCSecondsOffset = 37;
52 Обновляет Timespan операцией -= с FTimespan(DaylightSavingTimeHourOffset, 0, 0)
55 Обновляет Timespan операцией -= с FTimespan(0, 0, UTCSecondsOffset)
57 Объявляет — constexpr bool bRollOver = true;
59 Возвращает FTimecode::FromTimespan(Timespan, FrameRate, bRollOver)
```

<a id="sym-899984"></a>

## UE::RivermaxCore::Private::Utils::TimecodeToAtcUDW10

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxUtils.cpp, строка 63 · function

```
TArray<uint16> UE::RivermaxCore::Private::Utils::TimecodeToAtcUDW10(const FTimecode & InTimecode,const FFrameRate & Rate)
```

AST · строки 63–185

```
68 Объявляет — auto ToBCD = [](uint8 Value) -> uint8 { return uint8(((Value / 10) << 4) | (Value % 10)); };
73 Объявляет — uint8 BCDFrames = ToBCD(uint8(InTimecode.Frames));
74 Объявляет — uint8 BCDSeconds = ToBCD(uint8(InTimecode.Seconds));
75 Объявляет — uint8 BCDMinutes = ToBCD(uint8(InTimecode.Minutes));
76 Объявляет — uint8 BCDHours = ToBCD(uint8(InTimecode.Hours));
88 Объявляет — auto MakeUDW10 = [](uint8 Nibble, bool DistributedBinaryBits = false, uint8 ExtraMask = 0) -> uint16 { const uint16 Low8 = uint16(((Nibble & 0xF) << 4) | (DistributedBinaryBits ? 0x8 : 0x0) | (ExtraMask & 0xF0)); const uint16 ParityEvenBit = (FMath::CountBits(static_cast<uint32>(Low8)) & 1) ? 1u : 0u; const uint16 Bit9 = (~ParityEvenBit) & 0x1; return static_cast<uint16>(Low8 | (ParityEvenBit << 8) | (Bit9 << 9)); };
99 Объявляет — TArray<uint16> UserDataWords;
100 Вызывает UserDataWords.Reserve(16)
102 Объявляет — const FFrameRate TwentyNineNineSeven = FFrameRate(30000, 1001);
103 Объявляет — const FFrameRate FiftyNineNintyFour = FFrameRate(60000, 1001);
104 Объявляет — const bool bDropFrame = InTimecode.bDropFrameFormat || ((Rate == TwentyNineNineSeven) || (Rate == FiftyNineNintyFour));
108 Объявляет — constexpr bool bColorFrame = false;
112 Вызывает UserDataWords.Add(MakeUDW10((BCDFrames >> 0) & 0xF, /*DBB*/ false))
115 Вызывает UserDataWords.Add(MakeUDW10(0, false))
119 Объявляет — uint8 NibTensF = (BCDFrames >> 4) & 0xF;
120 Объявляет — uint8 Flags = 0;
121 Если (bDropFrame)
121   Обновляет Flags операцией |= с 0x40
122 Если (bColorFrame)
122   Обновляет Flags операцией |= с 0x80
125 Вызывает UserDataWords.Add(MakeUDW10(NibTensF, false, Flags))
128 Вызывает UserDataWords.Add(MakeUDW10(0, false))
133 Вызывает UserDataWords.Add(MakeUDW10((BCDSeconds >> 0) & 0xF, false))
136 Вызывает UserDataWords.Add(MakeUDW10(0, false))
141 Вызывает UserDataWords.Add(MakeUDW10((BCDSeconds >> 4) & 0xF, false /*DBB*/, 0 /*no flag*/))
144 Вызывает UserDataWords.Add(MakeUDW10(0, false))
149 Вызывает UserDataWords.Add(MakeUDW10((BCDMinutes >> 0) & 0xF, false))
152 Вызывает UserDataWords.Add(MakeUDW10(0, false))
157 Вызывает UserDataWords.Add(MakeUDW10((BCDMinutes >> 4) & 0xF, false, 0))
160 Вызывает UserDataWords.Add(MakeUDW10(0, false))
165 Вызывает UserDataWords.Add(MakeUDW10((BCDHours >> 0) & 0xF, false))
168 Вызывает UserDataWords.Add(MakeUDW10(0, false))
173 Вызывает UserDataWords.Add(MakeUDW10((BCDHours >> 4) & 0xF, false, 0))
176 Вызывает UserDataWords.Add(MakeUDW10(0, false))
180 Объявляет — constexpr uint16 MaxNumUDW = 255;
182 Вызывает check(UserDataWords.Num() <= MaxNumUDW)
184 Возвращает UserDataWords
```

<a id="sym-899985"></a>

## UE::RivermaxCore::Private::Utils::TimecodeToAtcUDW10::__anon5e9dd2560102

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxUtils.cpp, строка 69 · function

```
uint8 UE::RivermaxCore::Private::Utils::TimecodeToAtcUDW10::__anon5e9dd2560102(uint8 Value)
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — []
70 Возвращает uint8(((Value / 10) << 4) | (Value % 10))
```

<a id="sym-899986"></a>

## UE::RivermaxCore::Private::Utils::TimecodeToAtcUDW10::__anon5e9dd2560202

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxUtils.cpp, строка 89 · function

```
uint16 UE::RivermaxCore::Private::Utils::TimecodeToAtcUDW10::__anon5e9dd2560202(uint8 Nibble, bool DistributedBinaryBits = false, uint8 ExtraMask = 0)
```

Лямбда AST · строки 89–97

```
88 Захват лямбды — []
90 Объявляет — const uint16 Low8 = uint16(((Nibble & 0xF) << 4) | (DistributedBinaryBits ? 0x8 : 0x0) | (ExtraMask & 0xF0));
94 Объявляет — const uint16 ParityEvenBit = (FMath::CountBits(static_cast<uint32>(Low8)) & 1) ? 1u : 0u;
95 Объявляет — const uint16 Bit9 = (~ParityEvenBit) & 0x1;
96 Возвращает static_cast<uint16>(Low8 | (ParityEvenBit << 8) | (Bit9 << 9))
```

<a id="sym-899987"></a>

## UE::RivermaxCore::Private::Utils::GenerateRtpHeaderWithFields

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxUtils.cpp, строка 187 · function

```
void UE::RivermaxCore::Private::Utils::GenerateRtpHeaderWithFields(const FString & JsonFilePath,const FString & OutputJsonPath)
```

AST · строки 187–305

```
189 Ветка препроцессора — #if RIVERMAX_PACKET_DEBUG
190   Объявляет — constexpr int32 MaxSize = 200;
191   Объявляет — uint8 MemoryToDelete[MaxSize];
192   Объявляет — FBigEndianHeaderPacker HeaderPacker(MemoryToDelete, MaxSize, true /*bClearExistingData*/);
193   Объявляет — FString JsonContent;
195   Если (!FFileHelper::LoadFileToString(JsonContent, *JsonFilePath))
197     Вызывает UE_LOGF(LogTemp, Error, "Failed to load json: %ls", *JsonFilePath)
198     Завершает вызов без значения
201   Объявляет — TSharedPtr<FJsonObject> RootObject;
202   Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(JsonContent);
204   Если (!FJsonSerializer::Deserialize(Reader, RootObject) || !RootObject.IsValid())
206     Вызывает UE_LOGF(LogTemp, Error, "Failed to parse json")
207     Завершает вызов без значения
210   Объявляет — const TArray<TSharedPtr<FJsonValue>>* FieldArray;
211   Если (!RootObject->TryGetArrayField(TEXT("Fields"), FieldArray))
213     Вызывает UE_LOGF(LogTemp, Error, "Json does not contain \"Fields\" array")
214     Завершает вызов без значения
217   Перебор — for (const TSharedPtr<FJsonValue>& FieldValue : *FieldArray)
219     Объявляет — const TSharedPtr<FJsonObject> FieldObj = FieldValue->AsObject();
220     Если (!FieldObj.IsValid())
220       Переходит к следующей итерации — continue;
222     Объявляет — FString FieldName;
223     Объявляет — int32 Bits = 0;
225     Если (!FieldObj->TryGetStringField(TEXT("Field"), FieldName))
227       Вызывает UE_LOGF(LogTemp, Warning, "Missing member: \"Field\"")
228       Переходит к следующей итерации — continue;
230     Если (!FieldObj->TryGetNumberField(TEXT("Bits"), Bits))
232       Вызывает UE_LOGF(LogTemp, Warning, "Missing member: \"Bits\" for field %ls", *FieldName)
233       Переходит к следующей итерации — continue;
236     Вызывает HeaderPacker.AddField(0, Bits, *FieldName)
238   Вызывает HeaderPacker.Finalize()
240   Объявляет — TArray<TSharedPtr<FJsonValue>> OutputFields;
242   Объявляет — const FBigEndianHeaderPacker::FFieldInfo* PreviousBitField = nullptr;
244   Объявляет — FBigEndianHeaderPacker::FFieldInfo Record;
245   Записывает в Record.Data значение 0
246   Записывает в Record.NumBits значение 0
247   Записывает в Record.FieldName значение ""
249   Объявляет — const TArray<TArray<FBigEndianHeaderPacker::FFieldInfo>>& FieldsInOrder = HeaderPacker.GetFieldsInOrderByRef();
250   Перебор — for (const TArray<FBigEndianHeaderPacker::FFieldInfo>& FieldsPerByte : FieldsInOrder)
252     Цикл — for (int32 FieldIndex = FieldsPerByte.Num() - 1; FieldIndex >= 0; --FieldIndex)
254       Объявляет — const FBigEndianHeaderPacker::FFieldInfo* CurrentBitField = &FieldsPerByte[FieldIndex];
258       Если (PreviousBitField != nullptr)
260         Объявляет — TSharedPtr<FJsonObject> JsonField = MakeShared<FJsonObject>();
262         Обновляет Record.NumBits операцией += с PreviousBitField->NumBits
265         Если (PreviousBitField->FieldName != CurrentBitField->FieldName)
267           Вызывает JsonField->SetStringField(TEXT("Field"), PreviousBitField->FieldName)
268           Вызывает JsonField->SetNumberField(TEXT("Bits"), Record.NumBits)
269           Вызывает OutputFields.Add(MakeShared<FJsonValueObject>(JsonField))
270           Записывает в Record.NumBits значение 0
274       Записывает в PreviousBitField значение CurrentBitField
280   Если (PreviousBitField != nullptr)
282     Обновляет Record.NumBits операцией += с PreviousBitField->NumBits
283     Объявляет — TSharedPtr<FJsonObject> JsonField = MakeShared<FJsonObject>();
284     Вызывает JsonField->SetStringField(TEXT("Field"), PreviousBitField->FieldName)
285     Вызывает JsonField->SetNumberField(TEXT("Bits"), Record.NumBits)
286     Вызывает OutputFields.Add(MakeShared<FJsonValueObject>(JsonField))
289   Объявляет — TSharedPtr<FJsonObject> OutputRoot = MakeShared<FJsonObject>();
290   Вызывает OutputRoot->SetArrayField(TEXT("Fields"), OutputFields)
292   Объявляет — FString OutputString;
293   Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&OutputString);
294   Вызывает FJsonSerializer::Serialize(OutputRoot.ToSharedRef(), Writer)
296   Если (!FFileHelper::SaveStringToFile(OutputString, *OutputJsonPath))
298     Вызывает UE_LOGF(LogTemp, Error, "Unable to save json file: %ls", *OutputJsonPath)
300   Иначе
302     Вызывает UE_LOGF(LogTemp, Log, "Bit packed and byte ordered fields exported to json: %ls", *OutputJsonPath)
```

<a id="sym-899988"></a>

## UE::RivermaxCore::Private::Utils::ComputeAncChecksum

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxUtils.cpp, строка 307 · function

```
uint16 UE::RivermaxCore::Private::Utils::ComputeAncChecksum(uint16 DID,uint16 SDID,uint16 DataCount,const TArray<uint16> & UDWs)
```

AST · строки 307–322

```
309 Объявляет — static constexpr uint16 Mask9Bits = 0x01FFu;
310 Объявляет — uint32 Sum = 0;
311 Обновляет Sum операцией += с (DID & Mask9Bits)
312 Обновляет Sum операцией += с (SDID & Mask9Bits)
313 Обновляет Sum операцией += с (DataCount & Mask9Bits)
314 Перебор — for (uint16 Word : UDWs)
316   Обновляет Sum операцией += с (Word & Mask9Bits)
318 Объявляет — const uint16 Checksum9 = static_cast<uint16>(Sum & Mask9Bits);
319 Объявляет — const uint16 Bit8 = (Checksum9 >> 8) & 0x1u;
320 Объявляет — const uint16 Bit9 = (~Bit8) & 0x1u;
321 Возвращает static_cast<uint16>(Checksum9 | (Bit9 << 9))
```

<a id="sym-899989"></a>

## UE::RivermaxCore::AtcUDW10ToTimecode

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxUtils.cpp, строка 327 · function

```
FTimecode UE::RivermaxCore::AtcUDW10ToTimecode(const TArray<uint16> & UDWs)
```

AST · строки 327–354

```
329 Если (UDWs.Num() < 16)
331   Возвращает FTimecode()
335 Объявляет — auto GetNibble = [&](int32 Idx) -> int32 { return (UDWs[Idx] >> 4) & 0xF; };
337 Объявляет — const int32 FrameUnits = GetNibble(0);
338 Объявляет — const int32 FrameTens = GetNibble(2) & 0x3;
339 Объявляет — const bool bDropFrame = ((UDWs[2] >> 6) & 1) != 0;
340 Объявляет — const int32 SecUnits = GetNibble(4);
341 Объявляет — const int32 SecTens = GetNibble(6) & 0x7;
342 Объявляет — const int32 MinUnits = GetNibble(8);
343 Объявляет — const int32 MinTens = GetNibble(10) & 0x7;
344 Объявляет — const int32 HourUnits = GetNibble(12);
345 Объявляет — const int32 HourTens = GetNibble(14) & 0x3;
347 Объявляет — FTimecode Result;
348 Записывает в Result.Frames значение FrameTens * 10 + FrameUnits
349 Записывает в Result.Seconds значение SecTens * 10 + SecUnits
350 Записывает в Result.Minutes значение MinTens * 10 + MinUnits
351 Записывает в Result.Hours значение HourTens * 10 + HourUnits
352 Записывает в Result.bDropFrameFormat значение bDropFrame
353 Возвращает Result
```

<a id="sym-899990"></a>

## UE::RivermaxCore::AtcUDW10ToTimecode::__anon5e9dd2560302

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxUtils.cpp, строка 335 · function

```
int32 UE::RivermaxCore::AtcUDW10ToTimecode::__anon5e9dd2560302(int32 Idx)
```

Лямбда AST · строки 335–335

```
335 Захват лямбды — [&]
335 Возвращает (UDWs[Idx] >> 4) & 0xF
```

<a id="sym-899991"></a>

## UE::RivermaxCore::Private::Utils::TimestampToFrameNumber

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxUtils.h, строка 37 · prototype

```
uint32 UE::RivermaxCore::Private::Utils::TimestampToFrameNumber(uint32 Timestamp,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0900.md#sym-899981)

Комментарий исходника

```
Converts a timestamp in MediaClock period units to a frame number for a given frame rate
2110-20 streams uses a standard media clock rate of 90kHz
```

<a id="sym-899992"></a>

## UE::RivermaxCore::Private::Utils::GetTimestampFromTime

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxUtils.h, строка 40 · prototype

```
uint32 UE::RivermaxCore::Private::Utils::GetTimestampFromTime(uint64 InTimeNanosec,double InMediaClockRate)
```

[Разбор связанной реализации](symbols-0900.md#sym-899982)

Комментарий исходника

```
Returns a mediaclock timestamp, for rtp, based on a clock time
```

<a id="sym-899993"></a>

## UE::RivermaxCore::Private::Utils::GetTimecodeFromTime

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxUtils.h, строка 43 · prototype

```
FTimecode UE::RivermaxCore::Private::Utils::GetTimecodeFromTime(uint64 InTimeNanosec,double InMediaClockRate,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-0900.md#sym-899983)

Комментарий исходника

```
Convert PTP time to timecode.
```

<a id="sym-899994"></a>

## UE::RivermaxCore::Private::Utils::MakeDataIdentificationWord

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxUtils.h, строка 52 · function

```
uint16 UE::RivermaxCore::Private::Utils::MakeDataIdentificationWord(uint8 byte8)
```

AST · строки 52–58

```
54 Объявляет — const uint16 Data = byte8;
55 Объявляет — const uint16 ParityEven = (FMath::CountBits(Data) & 1) ? 1u : 0u;
56 Объявляет — const uint16 bit9 = (~ParityEven) & 1u;
57 Возвращает static_cast<uint16>(Data | (ParityEven << 8) | (bit9 << 9))
```

<a id="sym-899995"></a>

## UE::RivermaxCore::Private::Utils::TimecodeToAtcUDW10

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxUtils.h, строка 64 · prototype

```
TArray<uint16> UE::RivermaxCore::Private::Utils::TimecodeToAtcUDW10(const FTimecode & Tc,const FFrameRate & Rate)
```

[Разбор связанной реализации](symbols-0900.md#sym-899984)

Комментарий исходника

```
Packs the timecode into user data words (UDW) according to ST 12-2 and returns an array of UDWs already 
ready to be put into RTP packet.
```

<a id="sym-899996"></a>

## UE::RivermaxCore::Private::Utils::ComputeAncChecksum

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxUtils.h, строка 70 · prototype

```
uint16 UE::RivermaxCore::Private::Utils::ComputeAncChecksum(uint16 DID,uint16 SDID,uint16 DataCount,const TArray<uint16> & UDWs)
```

[Разбор связанной реализации](symbols-0900.md#sym-899988)

Комментарий исходника

```
Computes the 10-bit RFC8331 ANC checksum over DID, SDID, DataCount, and UDWs. Only the low 9 bits of each word are summed; bit 9 of the result is NOT b8.
Used by both output (packing) and input (verification).
```

<a id="sym-899997"></a>

## UE::RivermaxCore::Private::Utils::GenerateRtpHeaderWithFields

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxUtils.h, строка 101 · prototype

```
void UE::RivermaxCore::Private::Utils::GenerateRtpHeaderWithFields(const FString & JsonFilePath,const FString & OutputJsonPath)
```

[Разбор связанной реализации](symbols-0900.md#sym-899987)

Комментарий исходника

```
A helper function that reads a json file with a packet information and its bitfields and outputs json with alignment in platform endianness.
This function is only usable for debugging purposes and works only when RIVERMAX_PACKET_DEBUG is set.

Sample Input:
{
  "Fields": [
	{ "Field": "V",  "Bits":  2 },
	{ "Field": "P",  "Bits":  1 },
	{ "Field": "X",  "Bits":  1 },
	{ "Field": "CC", "Bits":  4 },
	{ "Field": "M",  "Bits":  1 },
	{ "Field": "PT", "Bits":  7 }
]
}

Sample Output:
{
 "Fields": [
	{"Field": "CC", "Bits": 4},
	{"Field": "X",  "Bits": 1},
	{"Field": "P",  "Bits": 1},
	{"Field": "V",  "Bits": 2},
	{"Field": "PT", "Bits": 7},
	{"Field": "M",  "Bits": 1}
 ]
}
```

<a id="sym-899998"></a>

## UE::RivermaxCore::Private::LoadLibraryFunctions

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxWrapper.cpp, строка 12 · function

```
bool UE::RivermaxCore::Private::LoadLibraryFunctions(RIVERMAX_API_FUNCTION_LIST * FunctionList,void * LibraryHandle)
```

AST · строки 12–290

```
14 Если (!LibraryHandle || !FunctionList)
16   Возвращает false
19 Записывает в FunctionList->rmx_get_version_numbers значение reinterpret_cast<PFNRMX_GET_VERSION_NUMBERS>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_get_version_numbers_v1")))
20 Записывает в FunctionList->rmx_get_version_string значение reinterpret_cast<PFNRMX_GET_VERSION_STRING>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_get_version_string_v1")))
21 Записывает в FunctionList->rmx_set_cpu_affinity значение reinterpret_cast<PFNRMX_SET_CPU_AFFINITY>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_set_cpu_affinity_v1")))
22 Записывает в FunctionList->rmx_enable_system_signal_handling значение reinterpret_cast<PFNRMX_ENABLE_SYSTEM_SIGNAL_HANDLING>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_enable_system_signal_handling_v1")))
23 Записывает в FunctionList->rmx_init_lib_param значение reinterpret_cast<PFNRMX_INIT_LIB_PARAM>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_init_lib_param_v1")))
24 Записывает в FunctionList->rmx_set_lib_param_name значение reinterpret_cast<PFNRMX_SET_LIB_PARAM_NAME>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_set_lib_param_name_v1")))
25 Записывает в FunctionList->rmx_set_lib_param_value значение reinterpret_cast<PFNRMX_SET_LIB_PARAM_VALUE>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_set_lib_param_value_v1")))
26 Записывает в FunctionList->rmx_set_lib_param_forced значение reinterpret_cast<PFNRMX_SET_LIB_PARAM_FORCED>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_set_lib_param_forced_v1")))
27 Записывает в FunctionList->rmx_apply_lib_param значение reinterpret_cast<PFNRMX_APPLY_LIB_PARAM>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_apply_lib_param_v1")))
28 Записывает в FunctionList->_rmx_init значение reinterpret_cast<PFN_RMX_INIT>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("_rmx_init")))
29 Записывает в FunctionList->rmx_cleanup значение reinterpret_cast<PFNRMX_CLEANUP>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_cleanup_v1")))
30 Записывает в FunctionList->rmx_get_device_list значение reinterpret_cast<PFNRMX_GET_DEVICE_LIST>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_get_device_list_v1")))
31 Записывает в FunctionList->rmx_free_device_list значение reinterpret_cast<PFNRMX_FREE_DEVICE_LIST>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_free_device_list_v1")))
32 Записывает в FunctionList->rmx_get_device_count значение reinterpret_cast<PFNRMX_GET_DEVICE_COUNT>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_get_device_count_v1")))
33 Записывает в FunctionList->rmx_get_device значение reinterpret_cast<PFNRMX_GET_DEVICE>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_get_device_v1")))
34 Записывает в FunctionList->rmx_get_device_interface_name значение reinterpret_cast<PFNRMX_GET_DEVICE_INTERFACE_NAME>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_get_device_interface_name_v1")))
35 Записывает в FunctionList->rmx_get_device_ip_count значение reinterpret_cast<PFNRMX_GET_DEVICE_IP_COUNT>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_get_device_ip_count_v1")))
36 Записывает в FunctionList->rmx_get_device_ip_address значение reinterpret_cast<PFNRMX_GET_DEVICE_IP_ADDRESS>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_get_device_ip_address_v1")))
37 Записывает в FunctionList->rmx_get_device_mac_address значение reinterpret_cast<PFNRMX_GET_DEVICE_MAC_ADDRESS>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_get_device_mac_address_v1")))
38 Записывает в FunctionList->rmx_get_device_id значение reinterpret_cast<PFNRMX_GET_DEVICE_ID>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_get_device_id_v1")))
39 Записывает в FunctionList->rmx_get_device_serial_number значение reinterpret_cast<PFNRMX_GET_DEVICE_SERIAL_NUMBER>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_get_device_serial_number_v1")))
40 Записывает в FunctionList->rmx_retrieve_device_iface значение reinterpret_cast<PFNRMX_RETRIEVE_DEVICE_IFACE>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_retrieve_device_iface_v1")))
41 Записывает в FunctionList->rmx_enquire_device_capabilities значение reinterpret_cast<PFNRMX_ENQUIRE_DEVICE_CAPABILITIES>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_enquire_device_capabilities_v1")))
42 Записывает в FunctionList->rmx_apply_device_config значение reinterpret_cast<PFNRMX_APPLY_DEVICE_CONFIG>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_apply_device_config_v1")))
43 Записывает в FunctionList->rmx_revert_device_config значение reinterpret_cast<PFNRMX_REVERT_DEVICE_CONFIG>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_revert_device_config_v1")))
44 Записывает в FunctionList->rmx_init_user_clock значение reinterpret_cast<PFNRMX_INIT_USER_CLOCK>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_init_user_clock_v1")))
45 Записывает в FunctionList->rmx_set_user_clock_handler значение reinterpret_cast<PFNRMX_SET_USER_CLOCK_HANDLER>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_set_user_clock_handler_v1")))
46 Записывает в FunctionList->rmx_set_user_clock_context значение reinterpret_cast<PFNRMX_SET_USER_CLOCK_CONTEXT>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_set_user_clock_context_v1")))
47 Записывает в FunctionList->rmx_use_user_clock значение reinterpret_cast<PFNRMX_USE_USER_CLOCK>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_use_user_clock_v1")))
48 Записывает в FunctionList->rmx_init_ptp_clock значение reinterpret_cast<PFNRMX_INIT_PTP_CLOCK>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_init_ptp_clock_v1")))
49 Записывает в FunctionList->rmx_set_ptp_clock_device значение reinterpret_cast<PFNRMX_SET_PTP_CLOCK_DEVICE>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_set_ptp_clock_device_v1")))
50 Записывает в FunctionList->rmx_use_ptp_clock значение reinterpret_cast<PFNRMX_USE_PTP_CLOCK>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_use_ptp_clock_v1")))
51 Записывает в FunctionList->rmx_check_clock_steady значение reinterpret_cast<PFNRMX_CHECK_CLOCK_STEADY>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_check_clock_steady_v1")))
52 Записывает в FunctionList->rmx_get_time значение reinterpret_cast<PFNRMX_GET_TIME>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_get_time_v1")))
53 Записывает в FunctionList->rmx_init_sockaddr_in значение reinterpret_cast<PFNRMX_INIT_SOCKADDR_IN>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_init_sockaddr_in_v1")))
54 Записывает в FunctionList->rmx_resolve_sockaddr значение reinterpret_cast<PFNRMX_RESOLVE_SOCKADDR>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_resolve_sockaddr_v1")))
55 Записывает в FunctionList->rmx_sockaddr_to_std_sockaddr значение reinterpret_cast<PFNRMX_SOCKADDR_TO_STD_SOCKADDR>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_sockaddr_to_std_sockaddr_v1")))
56 Записывает в FunctionList->rmx_init_event_channel значение reinterpret_cast<PFNRMX_INIT_EVENT_CHANNEL>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_init_event_channel_v1")))
57 Записывает в FunctionList->rmx_set_event_channel_handle значение reinterpret_cast<PFNRMX_SET_EVENT_CHANNEL_HANDLE>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_set_event_channel_handle_v1")))
58 Записывает в FunctionList->rmx_establish_event_channel значение reinterpret_cast<PFNRMX_ESTABLISH_EVENT_CHANNEL>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_establish_event_channel_v1")))
59 Записывает в FunctionList->rmx_init_notification значение reinterpret_cast<PFNRMX_INIT_NOTIFICATION>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_init_notification_v1")))
60 Ветка препроцессора — #if PLATFORM_WINDOWS
61   Записывает в FunctionList->rmx_set_notification_overlapped значение reinterpret_cast<PFNRMX_SET_NOTIFICATION_OVERLAPPED>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_set_notification_overlapped_v1")))
63 Записывает в FunctionList->rmx_request_notification значение reinterpret_cast<PFNRMX_REQUEST_NOTIFICATION>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_request_notification_v1")))
64 Записывает в FunctionList->rmx_init_mem_registry значение reinterpret_cast<PFNRMX_INIT_MEM_REGISTRY>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_init_mem_registry_v1")))
65 Записывает в FunctionList->rmx_set_mem_registry_option значение reinterpret_cast<PFNRMX_SET_MEM_REGISTRY_OPTION>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_set_mem_registry_option_v1")))
66 Записывает в FunctionList->rmx_register_memory значение reinterpret_cast<PFNRMX_REGISTER_MEMORY>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_register_memory_v1")))
67 Записывает в FunctionList->rmx_deregister_memory значение reinterpret_cast<PFNRMX_DEREGISTER_MEMORY>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_deregister_memory_v1")))
68 Записывает в FunctionList->rmx_input_init_stream значение reinterpret_cast<PFNRMX_INPUT_INIT_STREAM>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_input_init_stream_v1")))
69 Записывает в FunctionList->rmx_input_set_mem_capacity_in_packets значение reinterpret_cast<PFNRMX_INPUT_SET_MEM_CAPACITY_IN_PACKETS>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_input_set_mem_capacity_in_packets_v1")))
70 Записывает в FunctionList->rmx_input_set_stream_nic_address значение reinterpret_cast<PFNRMX_INPUT_SET_STREAM_NIC_ADDRESS>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_input_set_stream_nic_address_v1")))
71 Записывает в FunctionList->rmx_input_enable_stream_option значение reinterpret_cast<PFNRMX_INPUT_ENABLE_STREAM_OPTION>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_input_enable_stream_option_v1")))
72 Записывает в FunctionList->rmx_input_set_mem_sub_block_count значение reinterpret_cast<PFNRMX_INPUT_SET_MEM_SUB_BLOCK_COUNT>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_input_set_mem_sub_block_count_v1")))
73 Записывает в FunctionList->rmx_input_set_entry_size_range значение reinterpret_cast<PFNRMX_INPUT_SET_ENTRY_SIZE_RANGE>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_input_set_entry_size_range_v1")))
74 Записывает в FunctionList->rmx_input_determine_mem_layout значение reinterpret_cast<PFNRMX_INPUT_DETERMINE_MEM_LAYOUT>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_input_determine_mem_layout_v1")))
75 Записывает в FunctionList->rmx_input_get_mem_capacity_in_packets значение reinterpret_cast<PFNRMX_INPUT_GET_MEM_CAPACITY_IN_PACKETS>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_input_get_mem_capacity_in_packets_v1")))
76 Записывает в FunctionList->rmx_input_get_mem_block_buffer значение reinterpret_cast<PFNRMX_INPUT_GET_MEM_BLOCK_BUFFER>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_input_get_mem_block_buffer_v1")))
77 Записывает в FunctionList->rmx_input_get_stride_size значение reinterpret_cast<PFNRMX_INPUT_GET_STRIDE_SIZE>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_input_get_stride_size_v1")))
78 Записывает в FunctionList->rmx_input_set_timestamp_format значение reinterpret_cast<PFNRMX_INPUT_SET_TIMESTAMP_FORMAT>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_input_set_timestamp_format_v1")))
79 Записывает в FunctionList->rmx_input_create_stream значение reinterpret_cast<PFNRMX_INPUT_CREATE_STREAM>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_input_create_stream_v1")))
80 Записывает в FunctionList->rmx_input_destroy_stream значение reinterpret_cast<PFNRMX_INPUT_DESTROY_STREAM>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_input_destroy_stream_v1")))
81 Записывает в FunctionList->rmx_input_init_flow значение reinterpret_cast<PFNRMX_INPUT_INIT_FLOW>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_input_init_flow_v1")))
82 Записывает в FunctionList->rmx_input_set_flow_local_addr значение reinterpret_cast<PFNRMX_INPUT_SET_FLOW_LOCAL_ADDR>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_input_set_flow_local_addr_v1")))
83 Записывает в FunctionList->rmx_input_set_flow_remote_addr значение reinterpret_cast<PFNRMX_INPUT_SET_FLOW_REMOTE_ADDR>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_input_set_flow_remote_addr_v1")))
84 Записывает в FunctionList->rmx_input_set_flow_tag значение reinterpret_cast<PFNRMX_INPUT_SET_FLOW_TAG>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_input_set_flow_tag_v1")))
85 Записывает в FunctionList->rmx_input_attach_flow значение reinterpret_cast<PFNRMX_INPUT_ATTACH_FLOW>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_input_attach_flow_v1")))
86 Записывает в FunctionList->rmx_input_detach_flow значение reinterpret_cast<PFNRMX_INPUT_DETACH_FLOW>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_input_detach_flow_v1")))
87 Записывает в FunctionList->rmx_input_set_completion_moderation значение reinterpret_cast<PFNRMX_INPUT_SET_COMPLETION_MODERATION>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_input_set_completion_moderation_v1")))
88 Записывает в FunctionList->rmx_input_init_chunk_handle значение reinterpret_cast<PFNRMX_INPUT_INIT_CHUNK_HANDLE>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_input_init_chunk_handle_v1")))
89 Записывает в FunctionList->rmx_input_get_next_chunk значение reinterpret_cast<PFNRMX_INPUT_GET_NEXT_CHUNK>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_input_get_next_chunk_v2")))
90 Записывает в FunctionList->rmx_input_get_chunk_completion значение reinterpret_cast<PFNRMX_INPUT_GET_CHUNK_COMPLETION>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_input_get_chunk_completion_v1")))
91 Записывает в FunctionList->rmx_input_get_packet_info значение reinterpret_cast<PFNRMX_INPUT_GET_PACKET_INFO>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_input_get_packet_info_v1")))
92 Записывает в FunctionList->rmx_output_media_init значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_INIT>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_init_v2")))
93 Записывает в FunctionList->rmx_output_media_set_sdp значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_SET_SDP>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_set_sdp_v2")))
94 Записывает в FunctionList->rmx_output_media_set_idx_in_sdp значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_SET_IDX_IN_SDP>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_set_idx_in_sdp_v2")))
95 Записывает в FunctionList->rmx_output_media_set_packets_per_frame значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_SET_PACKETS_PER_FRAME>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_set_packets_per_frame_v2")))
96 Записывает в FunctionList->rmx_output_media_set_source_ports значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_SET_SOURCE_PORTS>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_set_source_ports_v2")))
97 Записывает в FunctionList->rmx_output_media_set_tx_adaptive_scheduling_factor значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_SET_TX_ADAPTIVE_SCHEDULING_FACTOR>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_set_tx_adaptive_scheduling_factor_v2")))
98 Записывает в FunctionList->rmx_output_media_set_pcp значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_SET_PCP>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_set_pcp_v2")))
99 Записывает в FunctionList->rmx_output_media_set_dscp значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_SET_DSCP>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_set_dscp_v2")))
100 Записывает в FunctionList->rmx_output_media_set_ecn значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_SET_ECN>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_set_ecn_v2")))
101 Записывает в FunctionList->rmx_output_media_init_mem_blocks значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_INIT_MEM_BLOCKS>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_init_mem_blocks_v1")))
102 Записывает в FunctionList->rmx_output_media_set_chunk_count значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_SET_CHUNK_COUNT>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_set_chunk_count_v1")))
103 Записывает в FunctionList->rmx_output_media_set_sub_block_count значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_SET_SUB_BLOCK_COUNT>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_set_sub_block_count_v1")))
104 Записывает в FunctionList->rmx_output_media_get_sub_block значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_GET_SUB_BLOCK>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_get_sub_block_v1")))
105 Записывает в FunctionList->rmx_output_media_get_dup_sub_block значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_GET_DUP_SUB_BLOCK>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_get_dup_sub_block_v1")))
106 Записывает в FunctionList->rmx_output_media_set_packet_layout значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_SET_PACKET_LAYOUT>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_set_packet_layout_v1")))
107 Записывает в FunctionList->rmx_output_media_assign_mem_blocks значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_ASSIGN_MEM_BLOCKS>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_assign_mem_blocks_v2")))
108 Записывает в FunctionList->rmx_output_media_set_packets_per_chunk значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_SET_PACKETS_PER_CHUNK>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_set_packets_per_chunk_v2")))
109 Записывает в FunctionList->rmx_output_media_set_stride_size значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_SET_STRIDE_SIZE>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_set_stride_size_v2")))
110 Записывает в FunctionList->rmx_output_media_create_stream значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_CREATE_STREAM>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_create_stream_v2")))
111 Записывает в FunctionList->rmx_output_media_destroy_stream значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_DESTROY_STREAM>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_destroy_stream_v1")))
112 Записывает в FunctionList->rmx_output_media_init_context значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_INIT_CONTEXT>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_init_context_v1")))
113 Записывает в FunctionList->rmx_output_media_set_context_block значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_SET_CONTEXT_BLOCK>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_set_context_block_v1")))
114 Записывает в FunctionList->rmx_output_media_get_local_address значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_GET_LOCAL_ADDRESS>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_get_local_address_v1")))
115 Записывает в FunctionList->rmx_output_media_get_remote_address значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_GET_REMOTE_ADDRESS>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_get_remote_address_v1")))
116 Записывает в FunctionList->rmx_output_media_init_chunk_handle значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_INIT_CHUNK_HANDLE>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_init_chunk_handle_v1")))
117 Записывает в FunctionList->rmx_output_media_set_chunk_packet_count значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_SET_CHUNK_PACKET_COUNT>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_set_chunk_packet_count_v1")))
118 Записывает в FunctionList->rmx_output_media_get_next_chunk значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_GET_NEXT_CHUNK>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_get_next_chunk_v1")))
119 Записывает в FunctionList->rmx_output_media_mark_chunk_for_tracking значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_MARK_CHUNK_FOR_TRACKING>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_mark_chunk_for_tracking_v1")))
120 Записывает в FunctionList->rmx_output_media_commit_chunk значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_COMMIT_CHUNK>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_commit_chunk_v1")))
121 Записывает в FunctionList->rmx_output_media_poll_for_completion значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_POLL_FOR_COMPLETION>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_poll_for_completion_v1")))
122 Записывает в FunctionList->rmx_output_media_get_last_completion значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_GET_LAST_COMPLETION>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_get_last_completion_v1")))
123 Записывает в FunctionList->rmx_output_media_cancel_unsent_chunks значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_CANCEL_UNSENT_CHUNKS>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_cancel_unsent_chunks_v1")))
124 Записывает в FunctionList->rmx_output_media_skip_chunks значение reinterpret_cast<PFNRMX_OUTPUT_MEDIA_SKIP_CHUNKS>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_media_skip_chunks_v1")))
125 Записывает в FunctionList->rmx_output_gen_init_stream значение reinterpret_cast<PFNRMX_OUTPUT_GEN_INIT_STREAM>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_gen_init_stream_v1")))
126 Записывает в FunctionList->rmx_output_gen_set_packets_per_chunk значение reinterpret_cast<PFNRMX_OUTPUT_GEN_SET_PACKETS_PER_CHUNK>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_gen_set_packets_per_chunk_v1")))
127 Записывает в FunctionList->rmx_output_gen_set_local_addr значение reinterpret_cast<PFNRMX_OUTPUT_GEN_SET_LOCAL_ADDR>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_gen_set_local_addr_v1")))
128 Записывает в FunctionList->rmx_output_gen_set_remote_addr значение reinterpret_cast<PFNRMX_OUTPUT_GEN_SET_REMOTE_ADDR>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_gen_set_remote_addr_v1")))
129 Записывает в FunctionList->rmx_output_gen_set_max_sub_blocks значение reinterpret_cast<PFNRMX_OUTPUT_GEN_SET_MAX_SUB_BLOCKS>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_gen_set_max_sub_blocks_v1")))
130 Записывает в FunctionList->rmx_output_gen_set_pcp значение reinterpret_cast<PFNRMX_OUTPUT_GEN_SET_PCP>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_gen_set_pcp_v1")))
131 Записывает в FunctionList->rmx_output_gen_set_dscp значение reinterpret_cast<PFNRMX_OUTPUT_GEN_SET_DSCP>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_gen_set_dscp_v1")))
132 Записывает в FunctionList->rmx_output_gen_set_ecn значение reinterpret_cast<PFNRMX_OUTPUT_GEN_SET_ECN>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_gen_set_ecn_v1")))
133 Записывает в FunctionList->rmx_output_gen_set_rate значение reinterpret_cast<PFNRMX_OUTPUT_GEN_SET_RATE>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_gen_set_rate_v1")))
134 Записывает в FunctionList->rmx_output_gen_create_stream значение reinterpret_cast<PFNRMX_OUTPUT_GEN_CREATE_STREAM>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_gen_create_stream_v1")))
135 Записывает в FunctionList->rmx_output_gen_destroy_stream значение reinterpret_cast<PFNRMX_OUTPUT_GEN_DESTROY_STREAM>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_gen_destroy_stream_v1")))
136 Записывает в FunctionList->rmx_output_gen_init_rate значение reinterpret_cast<PFNRMX_OUTPUT_GEN_INIT_RATE>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_gen_init_rate_v1")))
137 Записывает в FunctionList->rmx_output_gen_set_rate_max_burst значение reinterpret_cast<PFNRMX_OUTPUT_GEN_SET_RATE_MAX_BURST>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_gen_set_rate_max_burst_v1")))
138 Записывает в FunctionList->rmx_output_gen_set_rate_typical_packet_size значение reinterpret_cast<PFNRMX_OUTPUT_GEN_SET_RATE_TYPICAL_PACKET_SIZE>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_gen_set_rate_typical_packet_size_v1")))
139 Записывает в FunctionList->rmx_output_gen_update_rate значение reinterpret_cast<PFNRMX_OUTPUT_GEN_UPDATE_RATE>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_gen_update_rate_v1")))
140 Записывает в FunctionList->rmx_output_gen_update_remote_addr значение reinterpret_cast<PFNRMX_OUTPUT_GEN_UPDATE_REMOTE_ADDR>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_gen_update_remote_addr_v1")))
141 Записывает в FunctionList->rmx_output_gen_init_chunk_handle значение reinterpret_cast<PFNRMX_OUTPUT_GEN_INIT_CHUNK_HANDLE>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_gen_init_chunk_handle_v1")))
142 Записывает в FunctionList->rmx_output_gen_get_next_chunk значение reinterpret_cast<PFNRMX_OUTPUT_GEN_GET_NEXT_CHUNK>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_gen_get_next_chunk_v1")))
143 Записывает в FunctionList->rmx_output_gen_set_chunk_remote_addr значение reinterpret_cast<PFNRMX_OUTPUT_GEN_SET_CHUNK_REMOTE_ADDR>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_gen_set_chunk_remote_addr_v1")))
144 Записывает в FunctionList->rmx_output_gen_append_packet_to_chunk значение reinterpret_cast<PFNRMX_OUTPUT_GEN_APPEND_PACKET_TO_CHUNK>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_gen_append_packet_to_chunk_v1")))
145 Записывает в FunctionList->rmx_output_gen_mark_chunk_for_tracking значение reinterpret_cast<PFNRMX_OUTPUT_GEN_MARK_CHUNK_FOR_TRACKING>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_gen_mark_chunk_for_tracking_v1")))
146 Записывает в FunctionList->rmx_output_gen_commit_chunk значение reinterpret_cast<PFNRMX_OUTPUT_GEN_COMMIT_CHUNK>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_gen_commit_chunk_v1")))
147 Записывает в FunctionList->rmx_output_gen_poll_for_completion значение reinterpret_cast<PFNRMX_OUTPUT_GEN_POLL_FOR_COMPLETION>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_gen_poll_for_completion_v1")))
148 Записывает в FunctionList->rmx_output_gen_get_last_completion значение reinterpret_cast<PFNRMX_OUTPUT_GEN_GET_LAST_COMPLETION>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_gen_get_last_completion_v1")))
149 Записывает в FunctionList->rmx_output_get_chunk_count значение reinterpret_cast<PFNRMX_OUTPUT_GET_CHUNK_COUNT>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_get_chunk_count_v1")))
150 Записывает в FunctionList->rmx_output_update_dscp значение reinterpret_cast<PFNRMX_OUTPUT_UPDATE_DSCP>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_update_dscp_v1")))
151 Записывает в FunctionList->rmx_output_update_ecn значение reinterpret_cast<PFNRMX_OUTPUT_UPDATE_ECN>(FPlatformProcess::GetDllExport(LibraryHandle, TEXT("rmx_output_update_ecn_v1")))
154 Объявляет — bool bHasLoadedFunctions = true;
155 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_get_version_numbers
156 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_get_version_string
157 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_set_cpu_affinity
158 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_enable_system_signal_handling
159 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_init_lib_param
160 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_set_lib_param_name
161 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_set_lib_param_value
162 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_set_lib_param_forced
163 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_apply_lib_param
164 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->_rmx_init
165 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_cleanup
166 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_get_device_list
167 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_free_device_list
168 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_get_device_count
169 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_get_device
170 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_get_device_interface_name
171 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_get_device_ip_count
172 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_get_device_ip_address
173 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_get_device_mac_address
174 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_get_device_id
175 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_get_device_serial_number
176 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_retrieve_device_iface
177 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_enquire_device_capabilities
178 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_apply_device_config
179 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_revert_device_config
180 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_init_user_clock
181 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_set_user_clock_handler
182 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_set_user_clock_context
183 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_use_user_clock
184 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_init_ptp_clock
185 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_set_ptp_clock_device
186 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_use_ptp_clock
187 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_check_clock_steady
188 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_get_time
189 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_init_sockaddr_in
190 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_resolve_sockaddr
191 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_sockaddr_to_std_sockaddr
192 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_init_event_channel
193 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_set_event_channel_handle
194 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_establish_event_channel
195 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_init_notification
196 Ветка препроцессора — #if PLATFORM_WINDOWS
197   Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_set_notification_overlapped
199 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_request_notification
200 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_init_mem_registry
201 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_set_mem_registry_option
202 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_register_memory
203 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_deregister_memory
204 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_input_init_stream
205 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_input_set_mem_capacity_in_packets
206 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_input_set_stream_nic_address
207 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_input_enable_stream_option
208 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_input_set_mem_sub_block_count
209 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_input_set_entry_size_range
210 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_input_determine_mem_layout
211 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_input_get_mem_capacity_in_packets
212 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_input_get_mem_block_buffer
213 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_input_get_stride_size
214 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_input_set_timestamp_format
215 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_input_create_stream
216 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_input_destroy_stream
217 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_input_init_flow
218 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_input_set_flow_local_addr
219 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_input_set_flow_remote_addr
220 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_input_set_flow_tag
221 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_input_attach_flow
222 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_input_detach_flow
223 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_input_set_completion_moderation
224 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_input_init_chunk_handle
225 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_input_get_next_chunk
226 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_input_get_chunk_completion
227 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_input_get_packet_info
228 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_init
229 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_set_sdp
230 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_set_idx_in_sdp
231 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_set_packets_per_frame
232 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_set_source_ports
233 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_set_tx_adaptive_scheduling_factor
234 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_set_pcp
235 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_set_dscp
236 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_set_ecn
237 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_init_mem_blocks
238 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_set_chunk_count
239 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_set_sub_block_count
240 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_get_sub_block
241 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_get_dup_sub_block
242 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_set_packet_layout
243 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_assign_mem_blocks
244 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_set_packets_per_chunk
245 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_set_stride_size
246 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_create_stream
247 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_destroy_stream
248 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_init_context
249 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_set_context_block
250 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_get_local_address
251 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_get_remote_address
252 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_init_chunk_handle
253 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_set_chunk_packet_count
254 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_get_next_chunk
255 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_mark_chunk_for_tracking
256 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_commit_chunk
257 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_poll_for_completion
258 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_get_last_completion
259 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_cancel_unsent_chunks
260 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_media_skip_chunks
261 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_gen_init_stream
262 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_gen_set_packets_per_chunk
263 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_gen_set_local_addr
264 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_gen_set_remote_addr
265 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_gen_set_max_sub_blocks
266 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_gen_set_pcp
267 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_gen_set_dscp
268 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_gen_set_ecn
269 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_gen_set_rate
270 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_gen_create_stream
271 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_gen_destroy_stream
272 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_gen_init_rate
273 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_gen_set_rate_max_burst
274 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_gen_set_rate_typical_packet_size
275 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_gen_update_rate
276 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_gen_update_remote_addr
277 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_gen_init_chunk_handle
278 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_gen_get_next_chunk
279 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_gen_set_chunk_remote_addr
280 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_gen_append_packet_to_chunk
281 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_gen_mark_chunk_for_tracking
282 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_gen_commit_chunk
283 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_gen_poll_for_completion
284 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_gen_get_last_completion
285 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_get_chunk_count
286 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_update_dscp
287 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && FunctionList->rmx_output_update_ecn
289 Возвращает bHasLoadedFunctions
```

<a id="sym-899999"></a>

## UE::RivermaxCore::Private::LoadLibraryFunctions

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/RivermaxWrapper.h, строка 286 · prototype

```
bool UE::RivermaxCore::Private::LoadLibraryFunctions(RIVERMAX_API_FUNCTION_LIST * FunctionList,void * LibraryHandle)
```

[Разбор связанной реализации](symbols-0900.md#sym-899998)

<a id="sym-900000"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::FRivermaxInputAncStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.cpp, строка 12 · function

```
UE::RivermaxCore::Private::FRivermaxInputAncStream::FRivermaxInputAncStream()
```

Выполняет присваивание RivermaxStreamType из ERivermaxStreamType::ST2110_40. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 12–15

```
14 Записывает в RivermaxStreamType значение ERivermaxStreamType::ST2110_40
```


# Записи 1122001–1123000

[По модулям](README.md) · [Предыдущий том](symbols-1122.md) · [Следующий том](symbols-1124.md)

<a id="sym-1122001"></a>

## UE::Cook::FCookWorkerServer::GetWorkerId

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 68 · function

```
FWorkerId UE::Cook::FCookWorkerServer::GetWorkerId() const
```

AST · строки 68–68

```
68 Возвращает WorkerId
```

<a id="sym-1122002"></a>

## UE::Cook::FCookWorkerServer::AppendAssignments

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 71 · prototype

```
void UE::Cook::FCookWorkerServer::AppendAssignments(TArrayView<FPackageData * > Assignments,TMap<FPackageData *,FAssignPackageExtraData> && ExtraDatas,TArrayView<FPackageData * > InfoPackages,ECookDirectorThread TickThread)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121912)

Комментарий исходника

```
Add the given assignments for the CookWorker. They will be sent during Tick
```

<a id="sym-1122003"></a>

## UE::Cook::FCookWorkerServer::AbortAssignment

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 75 · prototype

```
void UE::Cook::FCookWorkerServer::AbortAssignment(FPackageData & PackageData,ECookDirectorThread TickThread,int32 CurrentHeartbeat,ENotifyRemote NotifyRemote=ENotifyRemote::NotifyRemote)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121915)

Комментарий исходника

```
Remove assignment of the package from local state and optionally from the connected Client.
```

<a id="sym-1122004"></a>

## UE::Cook::FCookWorkerServer::AbortAssignments

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 77 · prototype

```
void UE::Cook::FCookWorkerServer::AbortAssignments(TConstArrayView<FPackageData * > PackageData,ECookDirectorThread TickThread,int32 CurrentHeartbeat,ENotifyRemote NotifyRemote=ENotifyRemote::NotifyRemote)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121916)

<a id="sym-1122005"></a>

## UE::Cook::FCookWorkerServer::AbortAllAssignments

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 84 · prototype

```
void UE::Cook::FCookWorkerServer::AbortAllAssignments(TSet<FPackageData * > & OutPendingPackages,ECookDirectorThread TickThread,int32 CurrentHeartbeat)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121913)

Комментарий исходника

```
Remove assignment of all assigned packages from local state and from the connected Client.
Report all packages that were removed.
```

<a id="sym-1122006"></a>

## UE::Cook::FCookWorkerServer::AbortWorker

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 87 · prototype

```
void UE::Cook::FCookWorkerServer::AbortWorker(TSet<FPackageData * > & OutPendingPackages,ECookDirectorThread TickThread,int32 CurrentHeartbeat)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121917)

Комментарий исходника

```
AbortAllAssignments and tell the Client to gracefully terminate. Report all packages that were unassigned.
```

<a id="sym-1122007"></a>

## UE::Cook::FCookWorkerServer::TryHandleConnectMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 89 · prototype

```
bool UE::Cook::FCookWorkerServer::TryHandleConnectMessage(FWorkerConnectMessage & Message,FSocket * InSocket,TArray<UE::CompactBinaryTCP::FMarshalledMessage> && OtherPacketMessages,ECookDirectorThread TickThread)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121929)

Комментарий исходника

```
Take over the Socket for a CookWorker that has just connected.
```

<a id="sym-1122008"></a>

## UE::Cook::FCookWorkerServer::SendMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 93 · prototype

```
void UE::Cook::FCookWorkerServer::SendMessage(const IMPCollectorMessage & Message,ECookDirectorThread TickThread)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121943)

Комментарий исходника

```
Send the message immediately to the Socket. If cannot complete immediately, it will be finished during Tick.
```

<a id="sym-1122009"></a>

## UE::Cook::FCookWorkerServer::SendMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 94 · prototype

```
void UE::Cook::FCookWorkerServer::SendMessage(UE::CompactBinaryTCP::FMarshalledMessage && Message,ECookDirectorThread TickThread)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121944)

<a id="sym-1122010"></a>

## UE::Cook::FCookWorkerServer::AppendMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 99 · prototype

```
void UE::Cook::FCookWorkerServer::AppendMessage(const IMPCollectorMessage & Message,ECookDirectorThread TickThread)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121945)

Комментарий исходника

```
Queue the given message for sending; it will be sent during tick. Only needed for messages that have to be sent
after queued package assignments or other appended messages.
```

<a id="sym-1122011"></a>

## UE::Cook::FCookWorkerServer::AppendMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 100 · prototype

```
void UE::Cook::FCookWorkerServer::AppendMessage(UE::CompactBinaryTCP::FMarshalledMessage && Message,ECookDirectorThread TickThread)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121946)

<a id="sym-1122012"></a>

## UE::Cook::FCookWorkerServer::TickCommunication

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 103 · prototype

```
void UE::Cook::FCookWorkerServer::TickCommunication(ECookDirectorThread TickThread)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121930)

Комментарий исходника

```
Periodic Tick function to send and receive messages to the Client.
```

<a id="sym-1122013"></a>

## UE::Cook::FCookWorkerServer::SignalHeartbeat

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 105 · prototype

```
void UE::Cook::FCookWorkerServer::SignalHeartbeat(ECookDirectorThread TickThread,int32 HeartbeatNumber)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121931)

Комментарий исходника

```
Called when the COTFS wants to send a heartbeat message to the Client.
```

<a id="sym-1122014"></a>

## UE::Cook::FCookWorkerServer::SignalCookComplete

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 107 · prototype

```
void UE::Cook::FCookWorkerServer::SignalCookComplete(ECookDirectorThread TickThread)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121932)

Комментарий исходника

```
Called when the Server detects all packages are complete. Tell the CookWorker to flush messages and exit.
```

<a id="sym-1122015"></a>

## UE::Cook::FCookWorkerServer::HandleReceiveMessages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 112 · prototype

```
void UE::Cook::FCookWorkerServer::HandleReceiveMessages(ECookDirectorThread TickThread)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121940)

Комментарий исходника

```
Execute the respond for all messages that have been received and that can be executed from the given thread. 
This is the entry point for the scheduler thread to pick up messages that the CommunicationThread has queued.
```

<a id="sym-1122016"></a>

## UE::Cook::FCookWorkerServer::IsConnected

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 115 · prototype

```
bool UE::Cook::FCookWorkerServer::IsConnected() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121919)

Комментарий исходника

```
Is this done connecting and not yet shutting down?
```

<a id="sym-1122017"></a>

## UE::Cook::FCookWorkerServer::IsShuttingDown

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 117 · prototype

```
bool UE::Cook::FCookWorkerServer::IsShuttingDown() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121920)

Комментарий исходника

```
Is this either shutting down or completed shutdown of its remote Client?
```

<a id="sym-1122018"></a>

## UE::Cook::FCookWorkerServer::IsFlushingBeforeShutdown

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 119 · prototype

```
bool UE::Cook::FCookWorkerServer::IsFlushingBeforeShutdown() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121921)

Комментарий исходника

```
Is this executing graceful shutdown and is waiting for the CookWorker to transfer remaining messages?
```

<a id="sym-1122019"></a>

## UE::Cook::FCookWorkerServer::IsShutdownComplete

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 121 · prototype

```
bool UE::Cook::FCookWorkerServer::IsShutdownComplete() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121922)

Комментарий исходника

```
Is this not yet or no longer connected to a remote Client?
```

<a id="sym-1122020"></a>

## UE::Cook::FCookWorkerServer::NumAssignments

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 123 · prototype

```
int32 UE::Cook::FCookWorkerServer::NumAssignments() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121923)

Комментарий исходника

```
How many package assignments is the remote CookWorker supposed to save but hasn't yet?
```

<a id="sym-1122021"></a>

## UE::Cook::FCookWorkerServer::HasMessages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 125 · prototype

```
bool UE::Cook::FCookWorkerServer::HasMessages() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121924)

Комментарий исходника

```
Does this Server have any ReceivedMessages that need to be processed by the Scheduler thread?
```

<a id="sym-1122022"></a>

## UE::Cook::FCookWorkerServer::GetLastReceivedHeartbeatNumber

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 128 · prototype

```
int32 UE::Cook::FCookWorkerServer::GetLastReceivedHeartbeatNumber() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121925)

Комментарий исходника

```
Get the LastReceivedHeartbeatNumber.
```

<a id="sym-1122023"></a>

## UE::Cook::FCookWorkerServer::SetLastReceivedHeartbeatNumberInLock

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 133 · prototype

```
void UE::Cook::FCookWorkerServer::SetLastReceivedHeartbeatNumberInLock(int32 InHeartbeatNumber)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121926)

Комментарий исходника

```
Set the LastReceivedHeartbeatNumber. Assumes lock is already entered; can only be called from with a
HandleReceivedMessages callback.
```

<a id="sym-1122024"></a>

## UE::Cook::FCookWorkerServer::GetPackagesAssignedFenceMarker

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 135 · prototype

```
int32 UE::Cook::FCookWorkerServer::GetPackagesAssignedFenceMarker() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121927)

<a id="sym-1122025"></a>

## UE::Cook::FCookWorkerServer::GetPackagesRetiredFenceMarker

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 136 · prototype

```
int32 UE::Cook::FCookWorkerServer::GetPackagesRetiredFenceMarker() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121928)

<a id="sym-1122026"></a>

## UE::Cook::FCookWorkerServer::FTickState::FTickState

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 168 · prototype

```
UE::Cook::FCookWorkerServer::FTickState::FTickState()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121957)

<a id="sym-1122027"></a>

## UE::Cook::FCookWorkerServer::FCommunicationScopeLock::FCommunicationScopeLock

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 177 · prototype

```
UE::Cook::FCookWorkerServer::FCommunicationScopeLock::FCommunicationScopeLock(FCookWorkerServer * InServer,ECookDirectorThread TickThread,ETickAction TickAction)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121958)

<a id="sym-1122028"></a>

## UE::Cook::FCookWorkerServer::FCommunicationScopeLock::~FCommunicationScopeLock

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 178 · prototype

```
UE::Cook::FCookWorkerServer::FCommunicationScopeLock::~FCommunicationScopeLock()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121959)

<a id="sym-1122029"></a>

## UE::Cook::FCookWorkerServer::LaunchProcess

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 183 · prototype

```
void UE::Cook::FCookWorkerServer::LaunchProcess()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121933)

Комментарий исходника

```
Helper for PumpConnect, launch the remote Client process.
```

<a id="sym-1122030"></a>

## UE::Cook::FCookWorkerServer::TickWaitForConnect

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 185 · prototype

```
void UE::Cook::FCookWorkerServer::TickWaitForConnect()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121934)

Комментарий исходника

```
Helper for PumpConnect, wait for connect message from Client, set state to LostConnection if we timeout.
```

<a id="sym-1122031"></a>

## UE::Cook::FCookWorkerServer::TickWaitForDisconnect

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 187 · prototype

```
void UE::Cook::FCookWorkerServer::TickWaitForDisconnect()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121935)

Комментарий исходника

```
Helper for PumpConnect, wait for disconnect message from Client, set state to LostConnection if we timeout.
```

<a id="sym-1122032"></a>

## UE::Cook::FCookWorkerServer::PumpSendMessages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 189 · prototype

```
void UE::Cook::FCookWorkerServer::PumpSendMessages()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121936)

Комментарий исходника

```
Helper for Tick, pump send messages to a connected Client.
```

<a id="sym-1122033"></a>

## UE::Cook::FCookWorkerServer::SendPendingMessages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 191 · prototype

```
void UE::Cook::FCookWorkerServer::SendPendingMessages()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121937)

Комментарий исходника

```
Helper for PumpSendMessages; send messages that were queued up for sending during tick.
```

<a id="sym-1122034"></a>

## UE::Cook::FCookWorkerServer::SendPendingPackages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 193 · prototype

```
void UE::Cook::FCookWorkerServer::SendPendingPackages()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121938)

Комментарий исходника

```
Helper for SendPendingMessages; send a message for any PackagesToAssign we have.
```

<a id="sym-1122035"></a>

## UE::Cook::FCookWorkerServer::PumpReceiveMessages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 195 · prototype

```
void UE::Cook::FCookWorkerServer::PumpReceiveMessages()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121939)

Комментарий исходника

```
Helper for Tick, pump receive messages from a connected Client.
```

<a id="sym-1122036"></a>

## UE::Cook::FCookWorkerServer::AbortAllAssignmentsInLock

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 197 · prototype

```
void UE::Cook::FCookWorkerServer::AbortAllAssignmentsInLock(TSet<FPackageData * > & OutPendingPackages,int32 CurrentHeartbeat)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121914)

Комментарий исходника

```
The main implementation of AbortAllAssignments, only callable from inside the lock.
```

<a id="sym-1122037"></a>

## UE::Cook::FCookWorkerServer::SendMessageInLock

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 199 · prototype

```
void UE::Cook::FCookWorkerServer::SendMessageInLock(const IMPCollectorMessage & Message)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121947)

Комментарий исходника

```
Send the message immediately to the Socket. If cannot complete immediately, it will be finished during Tick.
```

<a id="sym-1122038"></a>

## UE::Cook::FCookWorkerServer::SendMessageInLock

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 200 · prototype

```
void UE::Cook::FCookWorkerServer::SendMessageInLock(UE::CompactBinaryTCP::FMarshalledMessage && Message)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121948)

<a id="sym-1122039"></a>

## UE::Cook::FCookWorkerServer::SendToState

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 202 · prototype

```
void UE::Cook::FCookWorkerServer::SendToState(EConnectStatus TargetStatus)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121918)

Комментарий исходника

```
Send this into the given state. Update any state-dependent variables.
```

<a id="sym-1122040"></a>

## UE::Cook::FCookWorkerServer::DetachFromRemoteProcess

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 204 · prototype

```
void UE::Cook::FCookWorkerServer::DetachFromRemoteProcess(EWorkerDetachType DetachType)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121908)

Комментарий исходника

```
Close the connection and connection resources to the remote process. Does not kill the process.
```

<a id="sym-1122041"></a>

## UE::Cook::FCookWorkerServer::SendCrashDiagnostics

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 206 · prototype

```
void UE::Cook::FCookWorkerServer::SendCrashDiagnostics()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121910)

Комментарий исходника

```
Report from the log of the crashed CookWorker.
```

<a id="sym-1122042"></a>

## UE::Cook::FCookWorkerServer::ShutdownRemoteProcess

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 208 · prototype

```
void UE::Cook::FCookWorkerServer::ShutdownRemoteProcess()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121911)

Комментарий исходника

```
Kill the Client process (non-graceful termination), and close the connection resources.
```

<a id="sym-1122043"></a>

## UE::Cook::FCookWorkerServer::HandleReceiveMessagesInternal

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 210 · prototype

```
void UE::Cook::FCookWorkerServer::HandleReceiveMessagesInternal()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121941)

Комментарий исходника

```
The main implementation of HandleReceiveMessages, only callable from inside the lock.
```

<a id="sym-1122044"></a>

## UE::Cook::FCookWorkerServer::HandleReceivedPackagePlatformMessages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 212 · prototype

```
void UE::Cook::FCookWorkerServer::HandleReceivedPackagePlatformMessages(FPackageData & PackageData,const ITargetPlatform * TargetPlatform,TArray<UE::CompactBinaryTCP::FMarshalledMessage> && Messages)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121942)

Комментарий исходника

```
Helper for PumpReceiveMessages: dispatch the messages received from the socket.
```

<a id="sym-1122045"></a>

## UE::Cook::FCookWorkerServer::RecordResults

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 215 · prototype

```
void UE::Cook::FCookWorkerServer::RecordResults(FPackageResultsMessage & Message)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121953)

Комментарий исходника

```
Add results from the client to the local CookOnTheFlyServer.
```

<a id="sym-1122046"></a>

## UE::Cook::FCookWorkerServer::LogInvalidMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 216 · prototype

```
void UE::Cook::FCookWorkerServer::LogInvalidMessage(const TCHAR * MessageTypeName)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121954)

<a id="sym-1122047"></a>

## UE::Cook::FCookWorkerServer::QueueDiscoveredPackage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 217 · prototype

```
void UE::Cook::FCookWorkerServer::QueueDiscoveredPackage(FDiscoveredPackageReplication && DiscoveredPackage)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121955)

<a id="sym-1122048"></a>

## UE::Cook::FCookWorkerServer::HandleGeneratorMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 218 · prototype

```
void UE::Cook::FCookWorkerServer::HandleGeneratorMessage(FGeneratorEventMessage & GeneratorMessage)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121956)

<a id="sym-1122049"></a>

## UE::Cook::MarshalToCompactBinaryTCP

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 254 · prototype

```
UE::CompactBinaryTCP::FMarshalledMessage UE::Cook::MarshalToCompactBinaryTCP(const IMPCollectorMessage & Message)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121960)

<a id="sym-1122050"></a>

## UE::Cook::operator <<

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 256 · prototype

```
FCbWriter & UE::Cook::operator <<(FCbWriter & Writer,const FInstigator & Instigator)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121968)

<a id="sym-1122051"></a>

## UE::Cook::LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 257 · prototype

```
bool UE::Cook::LoadFromCompactBinary(FCbFieldView Field,FInstigator & Instigator)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121969)

<a id="sym-1122052"></a>

## UE::Cook::FAssignPackageData::Write

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 276 · prototype

```
void UE::Cook::FAssignPackageData::Write(FCbWriter & Writer,TConstArrayView<const ITargetPlatform * > OrderedSessionPlatforms) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121964)

<a id="sym-1122053"></a>

## UE::Cook::FAssignPackageData::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 277 · prototype

```
bool UE::Cook::FAssignPackageData::TryRead(FCbFieldView Field,TConstArrayView<const ITargetPlatform * > OrderedSessionPlatforms)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121965)

<a id="sym-1122054"></a>

## UE::Cook::WriteToCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 279 · function

```
FCbWriter & UE::Cook::WriteToCompactBinary(FCbWriter & Writer,const FAssignPackageData & AssignData,TConstArrayView<const ITargetPlatform * > OrderedSessionPlatforms)
```

Границы Ctags · строки 279–284

```
282 Вызывает AssignData.Write(Writer, OrderedSessionPlatforms)
283 Возвращает Writer
```

<a id="sym-1122055"></a>

## UE::Cook::LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 285 · function

```
bool UE::Cook::LoadFromCompactBinary(FCbFieldView Field,FAssignPackageData & AssignData,TConstArrayView<const ITargetPlatform * > OrderedSessionPlatforms)
```

Возвращает результат AssignData.TryRead с аргументами Field, OrderedSessionPlatforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–289

```
288 Возвращает AssignData.TryRead(Field, OrderedSessionPlatforms)
```

<a id="sym-1122056"></a>

## UE::Cook::FPackageDataExistenceInfo::Write

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 301 · prototype

```
void UE::Cook::FPackageDataExistenceInfo::Write(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121966)

<a id="sym-1122057"></a>

## UE::Cook::FPackageDataExistenceInfo::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 302 · prototype

```
bool UE::Cook::FPackageDataExistenceInfo::TryRead(FCbFieldView Field)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121967)

<a id="sym-1122058"></a>

## UE::Cook::operator <<

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 304 · function

```
FCbWriter & UE::Cook::operator <<(FCbWriter & Writer,const FPackageDataExistenceInfo & ExistenceInfo)
```

Границы Ctags · строки 304–308

```
306 Вызывает ExistenceInfo.Write(Writer)
307 Возвращает Writer
```

<a id="sym-1122059"></a>

## UE::Cook::LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 309 · function

```
bool UE::Cook::LoadFromCompactBinary(FCbFieldView Field,FPackageDataExistenceInfo & ExistenceInfo)
```

Возвращает результат ExistenceInfo.TryRead с аргументами Field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает ExistenceInfo.TryRead(Field)
```

<a id="sym-1122060"></a>

## UE::Cook::FAssignPackagesMessage::FAssignPackagesMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 319 · prototype

```
UE::Cook::FAssignPackagesMessage::FAssignPackagesMessage()
```

Явное объявление · строки 319–319

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1122061"></a>

## UE::Cook::FAssignPackagesMessage::FAssignPackagesMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 320 · prototype

```
UE::Cook::FAssignPackagesMessage::FAssignPackagesMessage(TArray<FAssignPackageData> && InPackageDatas,TArray<FPackageDataExistenceInfo> && InExistenceInfos)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121961)

<a id="sym-1122062"></a>

## UE::Cook::FAssignPackagesMessage::Write

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 323 · prototype

```
void UE::Cook::FAssignPackagesMessage::Write(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121962)

<a id="sym-1122063"></a>

## UE::Cook::FAssignPackagesMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 324 · prototype

```
bool UE::Cook::FAssignPackagesMessage::TryRead(FCbObjectView Object)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121963)

<a id="sym-1122064"></a>

## UE::Cook::FAssignPackagesMessage::GetMessageType

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 325 · function

```
FGuid UE::Cook::FAssignPackagesMessage::GetMessageType() const
```

AST · строки 325–325

```
325 Возвращает MessageType
```

<a id="sym-1122065"></a>

## UE::Cook::FAssignPackagesMessage::GetDebugName

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 326 · function

```
const TCHAR * UE::Cook::FAssignPackagesMessage::GetDebugName() const
```

Возвращает результат TEXT с аргументами "AssignPackagesMessage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–326

```
326 Возвращает TEXT("AssignPackagesMessage")
```

<a id="sym-1122066"></a>

## UE::Cook::FAbortPackagesMessage::FAbortPackagesMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 339 · prototype

```
UE::Cook::FAbortPackagesMessage::FAbortPackagesMessage()
```

Явное объявление · строки 339–339

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1122067"></a>

## UE::Cook::FAbortPackagesMessage::FAbortPackagesMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 340 · prototype

```
UE::Cook::FAbortPackagesMessage::FAbortPackagesMessage(TArray<FName> && InPackageNames)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121970)

<a id="sym-1122068"></a>

## UE::Cook::FAbortPackagesMessage::Write

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 342 · prototype

```
void UE::Cook::FAbortPackagesMessage::Write(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121971)

<a id="sym-1122069"></a>

## UE::Cook::FAbortPackagesMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 343 · prototype

```
bool UE::Cook::FAbortPackagesMessage::TryRead(FCbObjectView Object)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121972)

<a id="sym-1122070"></a>

## UE::Cook::FAbortPackagesMessage::GetMessageType

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 344 · function

```
FGuid UE::Cook::FAbortPackagesMessage::GetMessageType() const
```

AST · строки 344–344

```
344 Возвращает MessageType
```

<a id="sym-1122071"></a>

## UE::Cook::FAbortPackagesMessage::GetDebugName

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 345 · function

```
const TCHAR * UE::Cook::FAbortPackagesMessage::GetDebugName() const
```

Возвращает результат TEXT с аргументами "AbortPackagesMessage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–345

```
345 Возвращает TEXT("AbortPackagesMessage")
```

<a id="sym-1122072"></a>

## UE::Cook::FAbortWorkerMessage::FAbortWorkerMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 366 · prototype

```
UE::Cook::FAbortWorkerMessage::FAbortWorkerMessage(EType InType=EType::Abort)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121973)

<a id="sym-1122073"></a>

## UE::Cook::FAbortWorkerMessage::Write

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 367 · prototype

```
void UE::Cook::FAbortWorkerMessage::Write(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121974)

<a id="sym-1122074"></a>

## UE::Cook::FAbortWorkerMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 368 · prototype

```
bool UE::Cook::FAbortWorkerMessage::TryRead(FCbObjectView Object)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121975)

<a id="sym-1122075"></a>

## UE::Cook::FAbortWorkerMessage::GetMessageType

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 369 · function

```
FGuid UE::Cook::FAbortWorkerMessage::GetMessageType() const
```

AST · строки 369–369

```
369 Возвращает MessageType
```

<a id="sym-1122076"></a>

## UE::Cook::FAbortWorkerMessage::GetDebugName

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 370 · function

```
const TCHAR * UE::Cook::FAbortWorkerMessage::GetDebugName() const
```

Возвращает результат TEXT с аргументами "AbortWorkerMessage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–370

```
370 Возвращает TEXT("AbortWorkerMessage")
```

<a id="sym-1122077"></a>

## UE::Cook::FInitialConfigMessage::Write

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 381 · prototype

```
void UE::Cook::FInitialConfigMessage::Write(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121977)

<a id="sym-1122078"></a>

## UE::Cook::FInitialConfigMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 382 · prototype

```
bool UE::Cook::FInitialConfigMessage::TryRead(FCbObjectView Object)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121978)

<a id="sym-1122079"></a>

## UE::Cook::FInitialConfigMessage::GetMessageType

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 383 · function

```
FGuid UE::Cook::FInitialConfigMessage::GetMessageType() const
```

AST · строки 383–383

```
383 Возвращает MessageType
```

<a id="sym-1122080"></a>

## UE::Cook::FInitialConfigMessage::GetDebugName

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 384 · function

```
const TCHAR * UE::Cook::FInitialConfigMessage::GetDebugName() const
```

Возвращает результат TEXT с аргументами "InitialConfigMessage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–384

```
384 Возвращает TEXT("InitialConfigMessage")
```

<a id="sym-1122081"></a>

## UE::Cook::FInitialConfigMessage::ReadFromLocal

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 386 · prototype

```
void UE::Cook::FInitialConfigMessage::ReadFromLocal(const UCookOnTheFlyServer & COTFS,const TConstArrayView<const ITargetPlatform * > & InOrderedSessionPlatforms,const FCookByTheBookOptions & InCookByTheBookOptions,const FCookOnTheFlyOptions & InCookOnTheFlyOptions,const FBeginCookContextForWorker & InBeginContext)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121976)

<a id="sym-1122082"></a>

## UE::Cook::FInitialConfigMessage::AddMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 389 · function

```
void UE::Cook::FInitialConfigMessage::AddMessage(UE::CompactBinaryTCP::FMarshalledMessage && InMarshalledMessage)
```

AST · строки 389–389

```
389 Вызывает MPCollectorMessages.Add(MoveTemp(InMarshalledMessage))
```

<a id="sym-1122083"></a>

## UE::Cook::FInitialConfigMessage::GetDirectorCookMode

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 391 · function

```
ECookMode::Type UE::Cook::FInitialConfigMessage::GetDirectorCookMode() const
```

AST · строки 391–391

```
391 Возвращает DirectorCookMode
```

<a id="sym-1122084"></a>

## UE::Cook::FInitialConfigMessage::GetCookInitializationFlags

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 392 · function

```
ECookInitializationFlags UE::Cook::FInitialConfigMessage::GetCookInitializationFlags() const
```

AST · строки 392–392

```
392 Возвращает CookInitializationFlags
```

<a id="sym-1122085"></a>

## UE::Cook::FInitialConfigMessage::ConsumeInitializeConfigSettings

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 393 · function

```
FInitializeConfigSettings && UE::Cook::FInitialConfigMessage::ConsumeInitializeConfigSettings()
```

Возвращает результат MoveTemp с аргументами InitialSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 393–393

```
393 Возвращает MoveTemp(InitialSettings)
```

<a id="sym-1122086"></a>

## UE::Cook::FInitialConfigMessage::ConsumeBeginCookConfigSettings

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 394 · function

```
FBeginCookConfigSettings && UE::Cook::FInitialConfigMessage::ConsumeBeginCookConfigSettings()
```

Возвращает результат MoveTemp с аргументами BeginCookSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 394–394

```
394 Возвращает MoveTemp(BeginCookSettings)
```

<a id="sym-1122087"></a>

## UE::Cook::FInitialConfigMessage::ConsumeCookByTheBookOptions

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 395 · function

```
FCookByTheBookOptions && UE::Cook::FInitialConfigMessage::ConsumeCookByTheBookOptions()
```

Возвращает результат MoveTemp с аргументами CookByTheBookOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 395–395

```
395 Возвращает MoveTemp(CookByTheBookOptions)
```

<a id="sym-1122088"></a>

## UE::Cook::FInitialConfigMessage::ConsumeCookOnTheFlyOptions

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 396 · function

```
FCookOnTheFlyOptions && UE::Cook::FInitialConfigMessage::ConsumeCookOnTheFlyOptions()
```

Возвращает результат MoveTemp с аргументами CookOnTheFlyOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 396–396

```
396 Возвращает MoveTemp(CookOnTheFlyOptions)
```

<a id="sym-1122089"></a>

## UE::Cook::FInitialConfigMessage::ConsumeCollectorMessages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 397 · function

```
TArray<UE::CompactBinaryTCP::FMarshalledMessage> && UE::Cook::FInitialConfigMessage::ConsumeCollectorMessages()
```

Возвращает результат MoveTemp с аргументами MPCollectorMessages. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 397–397

```
397 Возвращает MoveTemp(MPCollectorMessages)
```

<a id="sym-1122090"></a>

## UE::Cook::FInitialConfigMessage::GetBeginCookContext

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 399 · function

```
const FBeginCookContextForWorker & UE::Cook::FInitialConfigMessage::GetBeginCookContext() const
```

Границы Ctags · строки 399–399

```
399 Возвращает BeginCookContext
```

<a id="sym-1122091"></a>

## UE::Cook::FInitialConfigMessage::GetOrderedSessionPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 400 · function

```
const TArray<ITargetPlatform * > & UE::Cook::FInitialConfigMessage::GetOrderedSessionPlatforms() const
```

Границы Ctags · строки 400–400

```
400 Возвращает OrderedSessionPlatforms
```

<a id="sym-1122092"></a>

## UE::Cook::FInitialConfigMessage::IsZenStore

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 401 · function

```
bool UE::Cook::FInitialConfigMessage::IsZenStore() const
```

AST · строки 401–401

```
401 Возвращает bZenStore
```

<a id="sym-1122093"></a>

## UE::Cook::FDiscoveredPackageReplication::Write

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 432 · prototype

```
void UE::Cook::FDiscoveredPackageReplication::Write(FCbWriter & Writer,TConstArrayView<const ITargetPlatform * > OrderedSessionAndSpecialPlatforms) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121979)

<a id="sym-1122094"></a>

## UE::Cook::FDiscoveredPackageReplication::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 433 · prototype

```
bool UE::Cook::FDiscoveredPackageReplication::TryRead(FCbFieldView Field,TConstArrayView<const ITargetPlatform * > OrderedSessionAndSpecialPlatforms)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121980)

<a id="sym-1122095"></a>

## UE::Cook::WriteToCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 435 · function

```
void UE::Cook::WriteToCompactBinary(FCbWriter & Writer,const FDiscoveredPackageReplication & Package,TConstArrayView<const ITargetPlatform * > OrderedSessionAndSpecialPlatforms)
```

Передаёт управление Package.Write с аргументами Writer, OrderedSessionAndSpecialPlatforms. Сам вызов записан как отдельная инструкция.

AST · строки 435–439

```
438 Вызывает Package.Write(Writer, OrderedSessionAndSpecialPlatforms)
```

<a id="sym-1122096"></a>

## UE::Cook::LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 440 · function

```
bool UE::Cook::LoadFromCompactBinary(FCbFieldView Field,FDiscoveredPackageReplication & OutPackage,TConstArrayView<const ITargetPlatform * > OrderedSessionAndSpecialPlatforms)
```

Возвращает результат OutPackage.TryRead с аргументами Field, OrderedSessionAndSpecialPlatforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–444

```
443 Возвращает OutPackage.TryRead(Field, OrderedSessionAndSpecialPlatforms)
```

<a id="sym-1122097"></a>

## UE::Cook::FDiscoveredPackagesMessage::Write

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 454 · prototype

```
void UE::Cook::FDiscoveredPackagesMessage::Write(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121981)

<a id="sym-1122098"></a>

## UE::Cook::FDiscoveredPackagesMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 455 · prototype

```
bool UE::Cook::FDiscoveredPackagesMessage::TryRead(FCbObjectView Object)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121982)

<a id="sym-1122099"></a>

## UE::Cook::FDiscoveredPackagesMessage::GetMessageType

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 456 · function

```
FGuid UE::Cook::FDiscoveredPackagesMessage::GetMessageType() const
```

AST · строки 456–456

```
456 Возвращает MessageType
```

<a id="sym-1122100"></a>

## UE::Cook::FDiscoveredPackagesMessage::GetDebugName

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 457 · function

```
const TCHAR * UE::Cook::FDiscoveredPackagesMessage::GetDebugName() const
```

Возвращает результат TEXT с аргументами "DiscoveredPackagesMessage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–457

```
457 Возвращает TEXT("DiscoveredPackagesMessage")
```

<a id="sym-1122101"></a>

## UE::Cook::FGeneratorEventMessage::FGeneratorEventMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 489 · prototype

```
UE::Cook::FGeneratorEventMessage::FGeneratorEventMessage()
```

Явное объявление · строки 489–489

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1122102"></a>

## UE::Cook::FGeneratorEventMessage::FGeneratorEventMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 490 · prototype

```
UE::Cook::FGeneratorEventMessage::FGeneratorEventMessage(EGeneratorEvent InEvent,FName InPackageName)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121983)

<a id="sym-1122103"></a>

## UE::Cook::FGeneratorEventMessage::Write

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 492 · prototype

```
void UE::Cook::FGeneratorEventMessage::Write(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121984)

<a id="sym-1122104"></a>

## UE::Cook::FGeneratorEventMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 493 · prototype

```
bool UE::Cook::FGeneratorEventMessage::TryRead(FCbObjectView Object)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121985)

<a id="sym-1122105"></a>

## UE::Cook::FGeneratorEventMessage::GetMessageType

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 494 · function

```
FGuid UE::Cook::FGeneratorEventMessage::GetMessageType() const
```

AST · строки 494–494

```
494 Возвращает MessageType
```

<a id="sym-1122106"></a>

## UE::Cook::FGeneratorEventMessage::GetDebugName

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 495 · function

```
const TCHAR * UE::Cook::FGeneratorEventMessage::GetDebugName() const
```

Возвращает результат TEXT с аргументами "GeneratorEventMessage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–495

```
495 Возвращает TEXT("GeneratorEventMessage")
```

<a id="sym-1122107"></a>

## UE::Cook::FLogMessagesMessageHandler::FLogMessagesMessageHandler

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 510 · prototype

```
UE::Cook::FLogMessagesMessageHandler::FLogMessagesMessageHandler(ILogHandler & InCOTFSLogHandler)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121986)

<a id="sym-1122108"></a>

## UE::Cook::FLogMessagesMessageHandler::ClientReportLogMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 511 · prototype

```
void UE::Cook::FLogMessagesMessageHandler::ClientReportLogMessage(const FReplicatedLogData & LogData)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121987)

<a id="sym-1122109"></a>

## UE::Cook::FLogMessagesMessageHandler::GetMessageType

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 514 · function

```
FGuid UE::Cook::FLogMessagesMessageHandler::GetMessageType() const
```

AST · строки 514–514

```
514 Возвращает MessageType
```

<a id="sym-1122110"></a>

## UE::Cook::FLogMessagesMessageHandler::GetDebugName

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 515 · function

```
const TCHAR * UE::Cook::FLogMessagesMessageHandler::GetDebugName() const
```

Возвращает результат TEXT с аргументами "FLogMessagesMessageHandler". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–515

```
515 Возвращает TEXT("FLogMessagesMessageHandler")
```

<a id="sym-1122111"></a>

## UE::Cook::FLogMessagesMessageHandler::ClientTick

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 516 · prototype

```
void UE::Cook::FLogMessagesMessageHandler::ClientTick(FMPCollectorClientTickContext & Context)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121988)

<a id="sym-1122112"></a>

## UE::Cook::FLogMessagesMessageHandler::ServerReceiveMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 517 · prototype

```
void UE::Cook::FLogMessagesMessageHandler::ServerReceiveMessage(FMPCollectorServerMessageContext & Context,FCbObjectView Message)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121989)

<a id="sym-1122113"></a>

## UE::Cook::FHeartbeatMessage::FHeartbeatMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 538 · prototype

```
UE::Cook::FHeartbeatMessage::FHeartbeatMessage(int32 InHeartbeatNumber=-1)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121990)

<a id="sym-1122114"></a>

## UE::Cook::FHeartbeatMessage::Write

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 539 · prototype

```
void UE::Cook::FHeartbeatMessage::Write(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121991)

<a id="sym-1122115"></a>

## UE::Cook::FHeartbeatMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 540 · prototype

```
bool UE::Cook::FHeartbeatMessage::TryRead(FCbObjectView Object)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121992)

<a id="sym-1122116"></a>

## UE::Cook::FHeartbeatMessage::GetMessageType

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 541 · function

```
FGuid UE::Cook::FHeartbeatMessage::GetMessageType() const
```

AST · строки 541–541

```
541 Возвращает MessageType
```

<a id="sym-1122117"></a>

## UE::Cook::FHeartbeatMessage::GetDebugName

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 542 · function

```
const TCHAR * UE::Cook::FHeartbeatMessage::GetDebugName() const
```

Возвращает результат TEXT с аргументами "HeartbeatMessage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 542–542

```
542 Возвращает TEXT("HeartbeatMessage")
```

<a id="sym-1122118"></a>

## UE::Cook::FPackageWriterMPCollector::FPackageWriterMPCollector

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 552 · prototype

```
UE::Cook::FPackageWriterMPCollector::FPackageWriterMPCollector(UCookOnTheFlyServer & InCOTFS)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121993)

<a id="sym-1122119"></a>

## UE::Cook::FPackageWriterMPCollector::GetMessageType

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 553 · function

```
FGuid UE::Cook::FPackageWriterMPCollector::GetMessageType() const
```

AST · строки 553–553

```
553 Возвращает MessageType
```

<a id="sym-1122120"></a>

## UE::Cook::FPackageWriterMPCollector::GetDebugName

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 554 · function

```
const TCHAR * UE::Cook::FPackageWriterMPCollector::GetDebugName() const
```

Возвращает результат TEXT с аргументами "PackageWriter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 554–554

```
554 Возвращает TEXT("PackageWriter")
```

<a id="sym-1122121"></a>

## UE::Cook::FPackageWriterMPCollector::ClientTickPackage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 556 · prototype

```
void UE::Cook::FPackageWriterMPCollector::ClientTickPackage(FMPCollectorClientTickPackageContext & Context)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121994)

<a id="sym-1122122"></a>

## UE::Cook::FPackageWriterMPCollector::ServerReceiveMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 557 · prototype

```
void UE::Cook::FPackageWriterMPCollector::ServerReceiveMessage(FMPCollectorServerMessageContext & Context,FCbObjectView Message)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121995)

<a id="sym-1122123"></a>

## UE::Cook::FFileTransferMessage::Write

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 573 · prototype

```
void UE::Cook::FFileTransferMessage::Write(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121996)

<a id="sym-1122124"></a>

## UE::Cook::FFileTransferMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 574 · prototype

```
bool UE::Cook::FFileTransferMessage::TryRead(FCbObjectView Object)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121997)

<a id="sym-1122125"></a>

## UE::Cook::FFileTransferMessage::GetMessageType

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 575 · function

```
FGuid UE::Cook::FFileTransferMessage::GetMessageType() const
```

AST · строки 575–575

```
575 Возвращает MessageType
```

<a id="sym-1122126"></a>

## UE::Cook::FFileTransferMessage::GetDebugName

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 576 · function

```
const TCHAR * UE::Cook::FFileTransferMessage::GetDebugName() const
```

Возвращает результат TEXT с аргументами "FileTransferMessage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 576–576

```
576 Возвращает TEXT("FileTransferMessage")
```

<a id="sym-1122127"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDiff,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1122128"></a>

## UE::DiffWriter::FJsonDetailRecorder::FJsonDetailRecorder

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 45 · function

```
UE::DiffWriter::FJsonDetailRecorder::FJsonDetailRecorder(const FString & InFilename)
```

AST · строки 45–64

```
47 Объявляет — FString JsonFilename = InFilename;
48 Если (UE::GetMultiprocessId() > 0)
50   Объявляет — FString JsonUniqueFilename = FString::Printf(TEXT("%s-%d.%s"), *FPaths::GetBaseFilename(InFilename), UE::GetMultiprocessId(), *FPaths::GetExtension(InFilename));
52   Записывает в JsonFilename значение FPaths::Combine( FPaths::GetPath(InFilename), JsonUniqueFilename)
54 Вызывает UE_LOGF(LogDiff, Display, "Using Json details file %ls", *JsonFilename)
56 Вызывает JsonFile.Reset(IFileManager::Get().CreateFileWriter(*JsonFilename))
57 Записывает в JsonWriter значение TJsonWriterFactory<ANSICHAR>::Create(JsonFile.Get())
59 Вызывает JsonWriter->WriteObjectStart()
60 Вызывает JsonWriter->WriteValue("ProjectName", FApp::GetProjectName())
61 Вызывает JsonWriter->WriteValue("BuildVersion", FApp::GetBuildVersion())
63 Вызывает JsonWriter->WriteArrayStart("Packages")
```

<a id="sym-1122129"></a>

## UE::DiffWriter::FJsonDetailRecorder::~FJsonDetailRecorder

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 66 · function

```
UE::DiffWriter::FJsonDetailRecorder::~FJsonDetailRecorder()
```

AST · строки 66–77

```
68 Если (JsonFile.IsValid())
70   Вызывает JsonWriter->WriteArrayEnd()
71   Вызывает JsonWriter->WriteObjectEnd()
72   Вызывает JsonWriter->Close()
73   Вызывает JsonWriter.Reset()
75   Вызывает JsonFile.Reset()
```

<a id="sym-1122130"></a>

## UE::DiffWriter::FJsonDetailRecorder::BeginPackage

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 79 · function

```
void UE::DiffWriter::FJsonDetailRecorder::BeginPackage()
```

AST · строки 79–83

```
81 Вызывает check(State == EState::Idle)
82 Записывает в State значение EState::InPackage
```

<a id="sym-1122131"></a>

## UE::DiffWriter::FJsonDetailRecorder::BeginSection

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 85 · function

```
void UE::DiffWriter::FJsonDetailRecorder::BeginSection(const TCHAR * SectionFilename,EDiffWriterSectionType SectionType,const FPackageData & SourceSection,const FPackageData & DestSection)
```

AST · строки 85–99

```
88 Вызывает check(State == EState::InPackage)
90 Записывает в CurrentPackage.CurrentSectionIndex значение (int32)SectionType
91 Записывает в State значение EState::InSection
93 Объявляет — FSection& Section = GetSection();
94 Записывает в Section.SectionFilename значение SectionFilename
95 Записывает в Section.SourceSize значение SourceSection.Size
96 Записывает в Section.DestSize значение DestSection.Size
98 Записывает в GetSection().SectionFilename значение SectionFilename
```

<a id="sym-1122132"></a>

## UE::DiffWriter::FJsonDetailRecorder::RecordDiff

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 101 · function

```
void UE::DiffWriter::FJsonDetailRecorder::RecordDiff(int64 LocalOffset,const FCallstacks::FCallstackData * DifferenceCallstackData)
```

AST · строки 101–116

```
104 Вызывает check(State == EState::InSection)
105 Объявляет — FDiff& Diff = GetSection().Diffs.AddDefaulted_GetRef();
107 Записывает в Diff.LocalOffset значение LocalOffset
108 Записывает в Diff.Size значение 1
109 Если (DifferenceCallstackData)
111   Записывает в Diff.ObjectName значение DifferenceCallstackData->GetObjectName()
112   Записывает в Diff.PropertyName значение DifferenceCallstackData->GetPropertyName()
113   Записывает в Diff.Callstack значение DifferenceCallstackData->ToString(CallstackCutoffString)
115 Записывает в CurrentPackage.bHasDiffs значение true
```

<a id="sym-1122133"></a>

## UE::DiffWriter::FJsonDetailRecorder::ExtendPreviousDiff

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 118 · function

```
void UE::DiffWriter::FJsonDetailRecorder::ExtendPreviousDiff(int64 LocalOffset)
```

AST · строки 118–126

```
120 Вызывает check(State == EState::InSection)
121 Вызывает check(CurrentPackage.bHasDiffs)
122 Объявляет — FDiff& Diff = GetSection().Diffs.Last();
124 Вызывает check(Diff.LocalOffset <= LocalOffset)
125 Записывает в Diff.Size значение (LocalOffset - Diff.LocalOffset) + 1
```

<a id="sym-1122134"></a>

## UE::DiffWriter::FJsonDetailRecorder::IncrementPreviousDiff

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 128 · function

```
void UE::DiffWriter::FJsonDetailRecorder::IncrementPreviousDiff()
```

AST · строки 128–134

```
130 Вызывает check(State == EState::InSection)
131 Вызывает check(CurrentPackage.bHasDiffs)
132 Объявляет — FDiff& Diff = GetSection().Diffs.Last();
133 Операция — Diff.Count++
```

<a id="sym-1122135"></a>

## UE::DiffWriter::FJsonDetailRecorder::RecordUndiagnosedDiff

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 136 · function

```
void UE::DiffWriter::FJsonDetailRecorder::RecordUndiagnosedDiff()
```

AST · строки 136–142

```
138 Вызывает check(State == EState::InSection)
140 Записывает в CurrentPackage.bHasDiffs значение true
141 Записывает в GetSection().bUndiagnosedDiff значение true
```

<a id="sym-1122136"></a>

## UE::DiffWriter::FJsonDetailRecorder::RecordUnreportedDiffs

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 144 · function

```
void UE::DiffWriter::FJsonDetailRecorder::RecordUnreportedDiffs(int32 NumUnreportedDiffs)
```

AST · строки 144–150

```
146 Вызывает check(State == EState::InSection)
148 Записывает в CurrentPackage.bHasDiffs значение true
149 Записывает в GetSection().NumUnreportedDiffs значение NumUnreportedDiffs
```

<a id="sym-1122137"></a>

## UE::DiffWriter::FJsonDetailRecorder::RecordDetermismDiagnostics

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 152 · function

```
void UE::DiffWriter::FJsonDetailRecorder::RecordDetermismDiagnostics(const TCHAR * DeterminismLines)
```

AST · строки 152–156

```
154 Вызывает check(State == EState::InPackage)
155 Записывает в CurrentPackage.DeterminismDiagnostics значение DeterminismLines
```

<a id="sym-1122138"></a>

## UE::DiffWriter::FJsonDetailRecorder::RecordTableDifferences

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 158 · function

```
void UE::DiffWriter::FJsonDetailRecorder::RecordTableDifferences(const TCHAR * ItemName,const TCHAR * HumanReadableString)
```

AST · строки 158–165

```
160 Вызывает check(State == EState::InSection)
161 Объявляет — FTableDiff& TableDiff = GetSection().TableDiffs.AddDefaulted_GetRef();
162 Записывает в TableDiff.ItemName значение ItemName
163 Записывает в TableDiff.HumanReadableString значение HumanReadableString
164 Записывает в CurrentPackage.bHasDiffs значение true
```

<a id="sym-1122139"></a>

## UE::DiffWriter::FJsonDetailRecorder::EndSection

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 168 · function

```
void UE::DiffWriter::FJsonDetailRecorder::EndSection()
```

AST · строки 168–173

```
170 Вызывает check(State == EState::InSection)
171 Записывает в CurrentPackage.CurrentSectionIndex значение -1
172 Записывает в State значение EState::InPackage
```

<a id="sym-1122140"></a>

## UE::DiffWriter::FJsonDetailRecorder::EndPackage

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 175 · function

```
void UE::DiffWriter::FJsonDetailRecorder::EndPackage(const TCHAR * Filename,const FPackageData & SourcePackage,const FPackageData & DestPackage,const TCHAR * ClassName)
```

AST · строки 175–263

```
178 Объявляет — static const TCHAR* SectionNames[(int32)EDiffWriterSectionType::MAX] = { TEXT("Header"), TEXT("Exports"), };
184 Вызывает check(State == EState::InPackage)
186 Если (CurrentPackage.bHasDiffs)
188   Вызывает JsonWriter->WriteObjectStart()
189   Вызывает JsonWriter->WriteValue("Filename", GetSanitizedPaths(Filename))
190   Вызывает JsonWriter->WriteValue("ClassName", ClassName)
192   Цикл — for (int32 SectionIndex = 0; SectionIndex < (int32)EDiffWriterSectionType::MAX; SectionIndex++)
194     Объявляет — FSection& Section = CurrentPackage.Sections[SectionIndex];
195     Если (Section.Diffs.Num() > 0 || Section.TableDiffs.Num() > 0 || Section.bUndiagnosedDiff || Section.NumUnreportedDiffs)
197       Вызывает JsonWriter->WriteObjectStart( SectionNames[SectionIndex] )
198       Если (SectionIndex != (int32)EDiffWriterSectionType::Header || Section.SectionFilename != Filename)
200         Вызывает JsonWriter->WriteValue("Filename", GetSanitizedPaths(Section.SectionFilename))
202       Вызывает JsonWriter->WriteValue("SourceSize", Section.SourceSize)
203       Вызывает JsonWriter->WriteValue("DestSize", Section.DestSize)
205       Если (Section.bUndiagnosedDiff)
207         Вызывает JsonWriter->WriteValue("UndiagnosedDiff", true)
209       Если (Section.NumUnreportedDiffs > 0)
211         Вызывает JsonWriter->WriteValue("UnreportedDiffs", Section.NumUnreportedDiffs)
213       Если (Section.Diffs.Num() > 0)
215         Вызывает JsonWriter->WriteArrayStart("Diffs")
216         Перебор — for (const FDiff& Diff : Section.Diffs)
218           Вызывает JsonWriter->WriteObjectStart()
219           Вызывает JsonWriter->WriteValue("LocalOffset", Diff.LocalOffset)
220           Вызывает JsonWriter->WriteValue("Size", Diff.Size)
221           Если (Diff.Count > 1)
223             Вызывает JsonWriter->WriteValue("Count", Diff.Count)
225           Если (!Diff.Callstack.IsEmpty())
227             Вызывает JsonWriter->WriteValue("ObjectName", Diff.ObjectName)
228             Вызывает JsonWriter->WriteValue("PropertyName", Diff.PropertyName)
229             Вызывает JsonWriter->WriteValue("Callstack", GetSanitizedCallstack(Diff))
231           Вызывает JsonWriter->WriteObjectEnd()
233         Вызывает JsonWriter->WriteArrayEnd()
235       Если (Section.TableDiffs.Num() > 0)
237         Вызывает JsonWriter->WriteArrayStart("TableDiffs")
238         Перебор — for (const FTableDiff& TableDiff : Section.TableDiffs)
240           Вызывает JsonWriter->WriteObjectStart()
241           Вызывает JsonWriter->WriteValue("ItemName", TEXT("Map") + TableDiff.ItemName)
242           Вызывает JsonWriter->WriteValue("Detail", TableDiff.HumanReadableString.Replace(IndentToken,TEXT("")))
244           Вызывает JsonWriter->WriteObjectEnd()
246         Вызывает JsonWriter->WriteArrayEnd()
250       Вызывает JsonWriter->WriteObjectEnd()
254   Если (!CurrentPackage.DeterminismDiagnostics.IsEmpty())
256     Вызывает JsonWriter->WriteValue("Diagnostics", CurrentPackage.DeterminismDiagnostics)
258   Вызывает JsonWriter->WriteObjectEnd()
261 Записывает в CurrentPackage значение FCurrentPackage()
262 Записывает в State значение EState::Idle
```

<a id="sym-1122141"></a>

## UE::DiffWriter::FJsonDetailRecorder::GetSection

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 314 · function

```
FSection & UE::DiffWriter::FJsonDetailRecorder::GetSection()
```

Границы Ctags · строки 314–319

```
316 Вызывает check(CurrentPackage.CurrentSectionIndex != -1)
317 Вызывает check(State == EState::InSection)
318 Возвращает CurrentPackage.Sections[CurrentPackage.CurrentSectionIndex]
```

<a id="sym-1122142"></a>

## UE::DiffWriter::FJsonDetailRecorder::GetSanitizedPaths

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 321 · function

```
FString UE::DiffWriter::FJsonDetailRecorder::GetSanitizedPaths(const FString & Path) const
```

AST · строки 321–337

```
323 Объявляет — FStringView RelativePath;
324 Если (FPathViews::TryMakeChildPathRelativeTo(Path, FPaths::RootDir(), RelativePath))
326   Возвращает FString(RelativePath)
328 Иначе
331   Объявляет — FString Result = Path;
333   Вызывает Result.ReplaceCharInline('\\', '/')
334   Вызывает Result.ReplaceInline(*FPaths::RootDir(), TEXT(""))
335   Возвращает Result
```

<a id="sym-1122143"></a>

## UE::DiffWriter::FJsonDetailRecorder::GetSanitizedCallstack

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 340 · function

```
FString UE::DiffWriter::FJsonDetailRecorder::GetSanitizedCallstack(const FDiff & Diff) const
```

AST · строки 340–344

```
342 Объявляет — FString Result = Diff.Callstack.Replace(IndentToken, TEXT("")).Replace(TEXT("%DWA%"), TEXT(""));
343 Возвращает GetSanitizedPaths(Result)
```

<a id="sym-1122144"></a>

## UE::DiffWriter::FDiffPackageWriterMPCollector::FDiffPackageWriterMPCollector

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 351 · function

```
UE::DiffWriter::FDiffPackageWriterMPCollector::FDiffPackageWriterMPCollector(FDiffPackageWriter * InOwner)
```

AST · строки 351–351

```
351 Инициализирует — : Owner(InOwner)
351 Пустое тело функции.
```

<a id="sym-1122145"></a>

## UE::DiffWriter::FDiffPackageWriterMPCollector::GetMessageType

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 353 · function

```
FGuid UE::DiffWriter::FDiffPackageWriterMPCollector::GetMessageType() const
```

AST · строки 353–353

```
353 Возвращает MessageType
```

<a id="sym-1122146"></a>

## UE::DiffWriter::FDiffPackageWriterMPCollector::GetDebugName

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 354 · function

```
const TCHAR * UE::DiffWriter::FDiffPackageWriterMPCollector::GetDebugName() const
```

Возвращает результат TEXT с аргументами "DiffPackageWriterMPCollector". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–354

```
354 Возвращает TEXT("DiffPackageWriterMPCollector")
```

<a id="sym-1122147"></a>

## UE::DiffWriter::FDiffPackageWriterMPCollector::ClientTickPackage

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 356 · prototype

```
void UE::DiffWriter::FDiffPackageWriterMPCollector::ClientTickPackage(UE::Cook::FMPCollectorClientTickPackageContext & Context)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122149)

<a id="sym-1122148"></a>

## UE::DiffWriter::FDiffPackageWriterMPCollector::ServerReceiveMessage

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 357 · prototype

```
void UE::DiffWriter::FDiffPackageWriterMPCollector::ServerReceiveMessage(UE::Cook::FMPCollectorServerMessageContext & Context,FCbObjectView Message)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122150)

<a id="sym-1122149"></a>

## UE::DiffWriter::FDiffPackageWriterMPCollector::ClientTickPackage

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 369 · function

```
void UE::DiffWriter::FDiffPackageWriterMPCollector::ClientTickPackage(UE::Cook::FMPCollectorClientTickPackageContext & Context)
```

AST · строки 369–383

```
371 Объявляет — const FDiffPackageWriter::FPackageDiffStats* FoundStats = Owner->PackageDiffStats.Find(Context.GetPackageName());
372 Если (FoundStats != nullptr)
374   Объявляет — FCbWriter Writer;
375   Вызывает Writer.BeginObject()
376   Операция — Writer << "Package" << Context.GetPackageName()
377   Операция — Writer << "AssetClass" << FoundStats->AssetClass
378   Операция — Writer << "TotalDiffCount" << FoundStats->TotalDifferences
379   Операция — Writer << "TotalDiffBytes" << FoundStats->TotalSizeDifferenceBytes
380   Вызывает Writer.EndObject()
381   Вызывает Context.AddMessage(Writer.Save().AsObject())
```

<a id="sym-1122150"></a>

## UE::DiffWriter::FDiffPackageWriterMPCollector::ServerReceiveMessage

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 386 · function

```
void UE::DiffWriter::FDiffPackageWriterMPCollector::ServerReceiveMessage(UE::Cook::FMPCollectorServerMessageContext & Context,FCbObjectView Message)
```

AST · строки 386–411

```
388 Объявляет — FDiffPackageWriter::FPackageDiffStats ReceivedStats;
389 Объявляет — FName ReceivedPackageName;
390 Объявляет — bool bReadOK = LoadFromCompactBinary(Message["Package"], ReceivedPackageName);
391 Если (bReadOK)
393   Записывает в bReadOK значение LoadFromCompactBinary(Message["AssetClass"], ReceivedStats.AssetClass)
395 Если (bReadOK)
397   Записывает в bReadOK значение LoadFromCompactBinary(Message["TotalDiffCount"], ReceivedStats.TotalDifferences)
399 Если (bReadOK)
401   Записывает в bReadOK значение LoadFromCompactBinary(Message["TotalDiffBytes"], ReceivedStats.TotalSizeDifferenceBytes)
403 Если (bReadOK)
405   Вызывает Owner->PackageDiffStats.FindOrAdd(ReceivedPackageName, ReceivedStats)
407 Иначе
409   Вызывает UE_LOGF(LogCook, Error, "Failed to read diff status from MP collector")
```

<a id="sym-1122151"></a>

## FDiffPackageWriter::FDiffPackageWriter

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 416 · function

```
FDiffPackageWriter::FDiffPackageWriter(UCookOnTheFlyServer & InCOTFS,TUniquePtr<ICookedPackageWriter> && InInner,UE::Cook::FDeterminismManager * InDeterminismManager,EReportingMode ReportMode)
```

AST · строки 416–462

```
418 Инициализирует — : Inner(MoveTemp(InInner)) , COTFS(InCOTFS)
421 Вызывает AccumulatorGlobals.Reset(new UE::DiffWriter::FAccumulatorGlobals(Inner.Get()))
423 Вызывает GConfig->GetInt(TEXT("CookSettings"), TEXT("MaxDiffsToLog"), MaxDiffsToLog, GEditorIni)
425 Вызывает FParse::Value(FCommandLine::Get(), TEXT("MaxDiffstoLog="), MaxDiffsToLog)
427 Записывает в bSaveForDiff значение FParse::Param(FCommandLine::Get(), TEXT("SaveForDiff"))
428 Записывает в bDiffOptional значение FParse::Param(FCommandLine::Get(), TEXT("DiffOptional"))
430 Вызывает GConfig->GetBool(TEXT("CookSettings"), TEXT("IgnoreHeaderDiffs"), bIgnoreHeaderDiffs, GEditorIni)
432 Если (bIgnoreHeaderDiffs)
434   Записывает в bIgnoreHeaderDiffs значение !FParse::Param(FCommandLine::Get(), TEXT("HeaderDiffs"))
436 Иначе
438   Записывает в bIgnoreHeaderDiffs значение FParse::Param(FCommandLine::Get(), TEXT("IgnoreHeaderDiffs"))
441 Объявляет — FString JsonFile;
442 Если (FParse::Value(FCommandLine::Get(), TEXT("CookDiffJson="), JsonFile))
444   Записывает в AccumulatorGlobals->DetailRecorder значение MakeUnique<UE::DiffWriter::FJsonDetailRecorder>(JsonFile)
447 Вызывает ParseCmds()
449 Записывает в Indent значение FCString::Spc(FOutputDeviceHelper::FormatLogLine(ELogVerbosity::Warning, LogDiff.GetCategoryName(), TEXT(""), GPrintLogTimes).Len())
451 Записывает в NewLine значение TEXT("\n")
453 Вызывает check(InDeterminismManager)
454 Записывает в DeterminismManager значение InDeterminismManager
456 Если (ReportMode == EReportingMode::OutputPackageSummary)
458   Записывает в DiffStatCollector значение new UE::DiffWriter::FDiffPackageWriterMPCollector(this)
459   Вызывает COTFS.RegisterCollector(DiffStatCollector)
460   Записывает в bCollectDiffStats значение true
```

<a id="sym-1122152"></a>

## FDiffPackageWriter::~FDiffPackageWriter

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 464 · function

```
FDiffPackageWriter::~FDiffPackageWriter()
```

AST · строки 464–471

```
466 Если (DiffStatCollector != nullptr)
468   Вызывает COTFS.UnregisterCollector(DiffStatCollector)
469   Вызывает DiffStatCollector.SafeRelease()
```

<a id="sym-1122153"></a>

## FDiffPackageWriter::ParseCmds

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 473 · function

```
void FDiffPackageWriter::ParseCmds()
```

AST · строки 473–518

```
475 Объявляет — const TCHAR* DumpObjListParam = TEXT("dumpobjlist");
476 Объявляет — const TCHAR* DumpObjectsParam = TEXT("dumpobjects");
478 Объявляет — FString CmdsText;
479 Объявляет — const TCHAR* const CommandLine = FCommandLine::Get();
481 Если (FParse::Value(CommandLine, TEXT("-diffcmds="), CmdsText, false))
483   Записывает в CmdsText значение CmdsText.TrimQuotes()
484   Объявляет — TArray<FString> CmdsList;
485   Вызывает CmdsText.ParseIntoArray(CmdsList, TEXT(","))
486   Перебор — for (const FString& Cmd : CmdsList)
488     Если (Cmd.StartsWith(DumpObjListParam))
490       Записывает в bDumpObjList значение true
491       Вызывает ParseDumpObjList(*Cmd + FCString::Strlen(DumpObjListParam))
493     Иначе
493       Если (Cmd.StartsWith(DumpObjectsParam))
495         Записывает в bDumpObjects значение true
496         Вызывает ParseDumpObjects(*Cmd + FCString::Strlen(DumpObjectsParam))
501 Если (FParse::Param(CommandLine, TEXT("DiffDenyList")))
503   Перебор — for (FTopLevelAssetPath& DenyBaseClassPath : UE::EditorDomain::ConstructTargetIncrementalClassBlockList())
505     Объявляет — UClass* DenyBaseClass = FindObject<UClass>(DenyBaseClassPath);
506     Если (DenyBaseClass)
508       Вызывает CompareDenyListClasses.Add(DenyBaseClassPath)
509       Объявляет — TArray<UClass*> DerivedClasses;
510       Вызывает GetDerivedClasses(DenyBaseClass, DerivedClasses)
511       Перебор — for (UClass* DerivedClass : DerivedClasses)
513         Вызывает CompareDenyListClasses.Add(DerivedClass->GetClassPathName())
```

<a id="sym-1122154"></a>

## FDiffPackageWriter::ParseDumpObjList

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 520 · function

```
void FDiffPackageWriter::ParseDumpObjList(FString InParams)
```

AST · строки 520–529

```
522 Объявляет — const TCHAR* PackageFilterParam = TEXT("-packagefilter=");
523 Вызывает FParse::Value(*InParams, PackageFilterParam, PackageFilter)
524 Вызывает RemoveParam(InParams, PackageFilterParam)
528 Записывает в DumpObjListParams значение InParams
```

<a id="sym-1122155"></a>

## FDiffPackageWriter::ParseDumpObjects

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 531 · function

```
void FDiffPackageWriter::ParseDumpObjects(FString InParams)
```

AST · строки 531–540

```
533 Объявляет — const TCHAR* PackageFilterParam = TEXT("-packagefilter=");
534 Вызывает FParse::Value(*InParams, PackageFilterParam, PackageFilter)
535 Вызывает RemoveParam(InParams, PackageFilterParam)
537 Объявляет — const TCHAR* SortParam = TEXT("sort");
538 Записывает в bDumpObjectsSorted значение FParse::Param(*InParams, SortParam)
539 Вызывает RemoveParam(InParams, SortParam)
```

<a id="sym-1122156"></a>

## FDiffPackageWriter::RemoveParam

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 542 · function

```
void FDiffPackageWriter::RemoveParam(FString & InOutParams,const TCHAR * InParamToRemove)
```

AST · строки 542–555

```
544 Объявляет — int32 ParamIndex = InOutParams.Find(InParamToRemove);
545 Если (ParamIndex >= 0)
547   Объявляет — int32 NextParamIndex = InOutParams.Find(TEXT(" -"), ESearchCase::CaseSensitive, ESearchDir::FromStart, ParamIndex + 1);
549   Если (NextParamIndex < ParamIndex)
551     Записывает в NextParamIndex значение InOutParams.Len()
553   Записывает в InOutParams значение InOutParams.Mid(0, ParamIndex) + InOutParams.Mid(NextParamIndex)
```

<a id="sym-1122157"></a>

## FDiffPackageWriter::BeginPackage

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 557 · function

```
void FDiffPackageWriter::BeginPackage(const FBeginPackageInfo & Info)
```

AST · строки 557–564

```
559 Вызывает BeginPackageDiff(Info)
561 Вызывает ConditionallyDumpObjList()
562 Вызывает ConditionallyDumpObjects()
563 Вызывает Inner->BeginPackage(Info)
```

<a id="sym-1122158"></a>

## FDiffPackageWriter::CommitPackage

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 566 · function

```
void FDiffPackageWriter::CommitPackage(FCommitPackageInfo && Info)
```

AST · строки 566–580

```
568 Если (bHasStartedSecondSave && bSaveForDiff)
571   Вызывает EnumRemoveFlags(Info.WriteOptions, EWriteOptions::WriteSidecars)
572   Вызывает EnumAddFlags(Info.WriteOptions, EWriteOptions::SaveForDiff)
574 Иначе
576   Вызывает EnumRemoveFlags(Info.WriteOptions, EWriteOptions::Write)
578 Вызывает Inner->CommitPackage(MoveTemp(Info))
579 Записывает в Package значение nullptr
```

<a id="sym-1122159"></a>

## FDiffPackageWriter::WritePackageData

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 582 · function

```
void FDiffPackageWriter::WritePackageData(const FPackageInfo & Info,FLargeMemoryWriter & ExportsArchive,const TArray<FFileRegion> & FileRegions)
```

AST · строки 582–655

```
585 Вызывает check(Info.MultiOutputIndex < 2)
586 Вызывает check(Accumulators[Info.MultiOutputIndex].IsValid())
587 Объявляет — UE::DiffWriter::FAccumulator& Accumulator = *Accumulators[Info.MultiOutputIndex];
588 Объявляет — UE::DiffWriter::FDiffArchive& ExportsArchiveInternal =static_cast<UE::DiffWriter::FDiffArchive&>(ExportsArchive);
589 Вызывает check(&ExportsArchiveInternal.GetAccumulator() == &Accumulator)
591 Объявляет — FPackageInfo LocalInfo(Info);
592 Вызывает Inner->CompleteExportsArchiveForDiff(LocalInfo, ExportsArchive)
594 Если (!bHasStartedSecondSave)
596   Объявляет — ICookedPackageWriter::FPreviousCookedBytesData PreviousInnerData;
597   Если (!Inner->GetPreviousCookedBytes(LocalInfo, PreviousInnerData))
599     Вызывает PreviousInnerData.Data.Reset()
600     Записывает в PreviousInnerData.HeaderSize значение 0
601     Записывает в PreviousInnerData.Size значение 0
603   Вызывает check(PreviousInnerData.Data.Get() != nullptr || (PreviousInnerData.Size == 0 && PreviousInnerData.HeaderSize == 0))
605   Записывает в bNewPackage значение PreviousInnerData.Size == 0
606   Вызывает Accumulator.OnFirstSaveComplete(LocalInfo.LooseFilePath, LocalInfo.HeaderSize, Info.HeaderSize, MoveTemp(PreviousInnerData))
608   Записывает в bIsDifferent значение Accumulator.HasDifferences()
609   Если (bIsDifferent && !IsPackageDiffAllowed())
611     Записывает в bIsDifferent значение false
614   Если (bCollectDiffStats)
616     Объявляет — FPackageDiffStats& DiffStats = PackageDiffStats.Add(Info.PackageName);
617     Записывает в DiffStats значение { .AssetClass = Accumulator.GetAssetClass(), .TotalSizeDifferenceBytes = 0, .TotalDifferences = 0 }
624 Иначе
628   Объявляет — TGuardValueAccessors<bool> IsSavingPackageGuard([]() { return UE::IsSavingPackage(); }, UE::SetIsSavingPackage, false);
630   Вызывает Accumulator.OnSecondSaveComplete(LocalInfo.HeaderSize)
632   Объявляет — TMap<FName, FArchiveDiffStats> DiffStats;
633   Вызывает Accumulator.SetDeterminismManager(*DeterminismManager)
634   Вызывает Accumulator.CompareWithPrevious(CallstackCutoffString, DiffStats)
636   Если (bCollectDiffStats)
638     Объявляет — FPackageDiffStats* Stats = PackageDiffStats.Find(Info.PackageName);
639     Если (Stats)
641       Перебор — for (const TPair<FName, FArchiveDiffStats>& DiffStat : DiffStats)
643         Обновляет Stats->TotalSizeDifferenceBytes операцией += с FMath::Abs(DiffStat.Value.DiffSize)
644         Обновляет Stats->TotalDifferences операцией += с DiffStat.Value.NumDiffs
654 Вызывает Inner->WritePackageData(LocalInfo, ExportsArchive, FileRegions)
```

<a id="sym-1122160"></a>

## FDiffPackageWriter::WritePackageData::__anond49d7c690102

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 628 · function

```
FDiffPackageWriter::WritePackageData::__anond49d7c690102()
```

Лямбда AST · строки 628–628

```
628 Захват лямбды — []
628 Возвращает UE::IsSavingPackage()
```

<a id="sym-1122161"></a>

## FDiffPackageWriter::GetAssetClassDifferenceSummaries

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 657 · function

```
TMap<FName,FDiffPackageWriter::FPackageDiffAssetClassSummary> FDiffPackageWriter::GetAssetClassDifferenceSummaries() const
```

AST · строки 657–680

```
659 Объявляет — TMap<FName, FPackageDiffAssetClassSummary> AllSummaries;
660 Перебор — for (const TPair<FName, FPackageDiffStats>& PackageDiffStat : PackageDiffStats)
662   Если (PackageDiffStat.Value.TotalDifferences != 0 || PackageDiffStat.Value.TotalSizeDifferenceBytes != 0)
664     Объявляет — FPackageDiffAssetClassSummary& Summary = AllSummaries.FindOrAdd(PackageDiffStat.Value.AssetClass);
665     Операция — Summary.TotalPackageCount++
666     Обновляет Summary.TotalPackagesWithDifferences операцией += с PackageDiffStat.Value.TotalDifferences > 0 ? 1 : 0
667     Обновляет Summary.TotalDifferenceCount операцией += с PackageDiffStat.Value.TotalDifferences
672 Вызывает AllSummaries.KeySort([](const FName& A, const FName& B) { return A.LexicalLess(B); })
675 Вызывает AllSummaries.ValueStableSort([](const FPackageDiffAssetClassSummary& A, const FPackageDiffAssetClassSummary& B) { return A.TotalPackagesWithDifferences > B.TotalPackagesWithDifferences; })
679 Возвращает AllSummaries
```

<a id="sym-1122162"></a>

## FDiffPackageWriter::GetAssetClassDifferenceSummaries::__anond49d7c690202

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 672 · function

```
FDiffPackageWriter::GetAssetClassDifferenceSummaries::__anond49d7c690202(const FName& A, const FName& B)
```

Лямбда AST · строки 672–674

```
672 Захват лямбды — []
673 Возвращает A.LexicalLess(B)
```

<a id="sym-1122163"></a>

## FDiffPackageWriter::GetAssetClassDifferenceSummaries::__anond49d7c690302

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 675 · function

```
FDiffPackageWriter::GetAssetClassDifferenceSummaries::__anond49d7c690302(const FPackageDiffAssetClassSummary& A, const FPackageDiffAssetClassSummary& B)
```

Лямбда AST · строки 675–677

```
675 Захват лямбды — []
676 Возвращает A.TotalPackagesWithDifferences > B.TotalPackagesWithDifferences
```

<a id="sym-1122164"></a>

## FDiffPackageWriter::LogAssetClassDiffSummary

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 682 · function

```
void FDiffPackageWriter::LogAssetClassDiffSummary() const
```

AST · строки 682–700

```
684 Объявляет — const TMap<FName, FDiffPackageWriter::FPackageDiffAssetClassSummary> AllSummaries = GetAssetClassDifferenceSummaries();
685 Если (AllSummaries.Num() > 0)
687   Вызывает UE_LOGF(LogDiff, Display, "Differences detected per asset class:")
688   Вызывает UE_LOGF(LogDiff, Display, "\tAsset Class | Changed Packages | Avg. Differences per Package")
690 Перебор — for (const TPair<FName, FPackageDiffAssetClassSummary>& AssetClassDifferences : AllSummaries)
692   Объявляет — const FPackageDiffAssetClassSummary& Stats = AssetClassDifferences.Value;
693   Если (Stats.TotalPackagesWithDifferences > 0)
695     Объявляет — const float AverageDifferenceCount = Stats.TotalDifferenceCount / static_cast<float>(Stats.TotalPackagesWithDifferences);
696     Вызывает UE_LOGF(LogDiff, Display, "\t%ls | %lld of %lld | %.1f", *AssetClassDifferences.Key.ToString(), Stats.TotalPackagesWithDifferences, Stats.TotalPackageCount, AverageDifferenceCount)
```

<a id="sym-1122165"></a>

## FDiffPackageWriter::EndCook

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 702 · function

```
void FDiffPackageWriter::EndCook(const FCookInfo & Info)
```

AST · строки 702–711

```
704 Вызывает Inner->EndCook(Info)
706 Объявляет — const bool bShouldOutputClassDummary = COTFS.GetCookMode() != ECookMode::CookWorker;
707 Если (bShouldOutputClassDummary)
709   Вызывает LogAssetClassDiffSummary()
```

<a id="sym-1122166"></a>

## FDiffPackageWriter::IsPackageDiffAllowed

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 713 · function

```
bool FDiffPackageWriter::IsPackageDiffAllowed() const
```

AST · строки 713–734

```
715 Если (!CompareDenyListClasses.IsEmpty() && Package != nullptr)
717   Объявляет — bool bHasDenyClass = false;
718   Вызывает ForEachObjectWithPackage(Package, [this, &bHasDenyClass](UObject* Object) { FTopLevelAssetPath ClassPath = Object->GetClass()->GetClassPathName(); if (CompareDenyListClasses.Contains(ClassPath)) { bHasDenyClass = true; return false; // Stop iterating } return true; // Keep iterating })
728   Если (bHasDenyClass)
730     Возвращает false
733 Возвращает true
```

<a id="sym-1122167"></a>

## FDiffPackageWriter::IsPackageDiffAllowed::__anond49d7c690402

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 719 · function

```
FDiffPackageWriter::IsPackageDiffAllowed::__anond49d7c690402(UObject* Object)
```

Лямбда AST · строки 719–727

```
718 Захват лямбды — [this, &bHasDenyClass]
720 Объявляет — FTopLevelAssetPath ClassPath = Object->GetClass()->GetClassPathName();
721 Если (CompareDenyListClasses.Contains(ClassPath))
723   Записывает в bHasDenyClass значение true
724   Возвращает false
726 Возвращает true
```

<a id="sym-1122168"></a>

## FDiffPackageWriter::BeginPackageDiff

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 736 · function

```
void FDiffPackageWriter::BeginPackageDiff(const FBeginPackageInfo & Info)
```

AST · строки 736–746

```
738 Записывает в bIsDifferent значение false
739 Записывает в bNewPackage значение false
740 Записывает в bHasStartedSecondSave значение false
741 Вызывает Accumulators[0].SafeRelease()
742 Вызывает Accumulators[1].SafeRelease()
744 Записывает в BeginInfo значение Info
745 Записывает в Package значение FindObjectFast<UPackage>(nullptr, BeginInfo.PackageName)
```

<a id="sym-1122169"></a>

## FDiffPackageWriter::GetDiffWriterMessageCallback

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 748 · function

```
UE::DiffWriter::FMessageCallback FDiffPackageWriter::GetDiffWriterMessageCallback()
```

AST · строки 748–754

```
750 Возвращает UE::DiffWriter::FMessageCallback([this](ELogVerbosity::Type Verbosity, FStringView Message) { this->OnDiffWriterMessage(Verbosity, Message); })
```

<a id="sym-1122170"></a>

## FDiffPackageWriter::GetDiffWriterMessageCallback::__anond49d7c690502

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 751 · function

```
FDiffPackageWriter::GetDiffWriterMessageCallback::__anond49d7c690502(ELogVerbosity::Type Verbosity, FStringView Message)
```

Лямбда AST · строки 751–753

```
750 Захват лямбды — [this]
752 Вызывает this->OnDiffWriterMessage(Verbosity, Message)
```

<a id="sym-1122171"></a>

## FDiffPackageWriter::OnDiffWriterMessage

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 756 · function

```
void FDiffPackageWriter::OnDiffWriterMessage(ELogVerbosity::Type Verbosity,FStringView Message)
```

AST · строки 756–759

```
758 Вызывает FMsg::Logf(__FILE__, __LINE__, LogDiff.GetCategoryName(), Verbosity, TEXT("%s"), *ResolveText(Message))
```

<a id="sym-1122172"></a>

## FDiffPackageWriter::ResolveText

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 761 · function

```
FString FDiffPackageWriter::ResolveText(FStringView Message)
```

AST · строки 761–768

```
763 Объявляет — FString ResolvedText(Message);
764 Вызывает check(this->Indent && this->NewLine)
765 Вызывает ResolvedText.ReplaceInline(UE::DiffWriter::IndentToken, this->Indent)
766 Вызывает ResolvedText.ReplaceInline(UE::DiffWriter::NewLineToken, this->NewLine)
767 Возвращает ResolvedText
```

<a id="sym-1122173"></a>

## FDiffPackageWriter::ConstructAccumulator

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 770 · function

```
UE::DiffWriter::FAccumulator & FDiffPackageWriter::ConstructAccumulator(FName PackageName,UObject * Asset,uint16 MultiOutputIndex)
```

Границы Ctags · строки 770–786

```
773 Вызывает check(MultiOutputIndex < 2)
774 Объявляет — TRefCountPtr<UE::DiffWriter::FAccumulator>& Accumulator = Accumulators[MultiOutputIndex];
775 Если (!Accumulator.IsValid())
777   Объявляет — TSharedPtr<UE::DiffWriter::FDiffOutputRecorder> DiffOutputRecorder = MakeShared<UE::DiffWriter::FDiffOutputRecorder>(GetDiffWriterMessageCallback(), AccumulatorGlobals->DetailRecorder.Get());
781   Вызывает check(!bHasStartedSecondSave)
782   Записывает в Accumulator значение new UE::DiffWriter::FAccumulator(*AccumulatorGlobals, Asset, *PackageName.ToString(), MaxDiffsToLog, bIgnoreHeaderDiffs, DiffOutputRecorder, Inner->GetCookCapabilities().HeaderFormat)
785 Возвращает *Accumulator
```

<a id="sym-1122174"></a>

## FDiffPackageWriter::CreateLinkerArchive

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 788 · function

```
TUniquePtr<FLargeMemoryWriter> FDiffPackageWriter::CreateLinkerArchive(FName PackageName,UObject * Asset,uint16 MultiOutputIndex)
```

AST · строки 788–793

```
791 Объявляет — UE::DiffWriter::FAccumulator& Accumulator = ConstructAccumulator(PackageName, Asset, MultiOutputIndex);
792 Возвращает TUniquePtr<FLargeMemoryWriter>(new UE::DiffWriter::FDiffArchiveForLinker(Accumulator))
```

<a id="sym-1122175"></a>

## FDiffPackageWriter::CreateLinkerExportsArchive

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 795 · function

```
TUniquePtr<FLargeMemoryWriter> FDiffPackageWriter::CreateLinkerExportsArchive(FName PackageName,UObject * Asset,uint16 MultiOutputIndex)
```

AST · строки 795–800

```
798 Объявляет — UE::DiffWriter::FAccumulator& Accumulator = ConstructAccumulator(PackageName, Asset, MultiOutputIndex);
799 Возвращает TUniquePtr<FLargeMemoryWriter>(new UE::DiffWriter::FDiffArchiveForExports(Accumulator))
```

<a id="sym-1122176"></a>

## FDiffPackageWriter::UpdateSaveArguments

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 802 · function

```
void FDiffPackageWriter::UpdateSaveArguments(FSavePackageArgs & SaveArgs)
```

AST · строки 802–811

```
805 Если (bDiffOptional)
807   Обновляет SaveArgs.SaveFlags операцией |= с SAVE_Optional
810 Вызывает Inner->UpdateSaveArguments(SaveArgs)
```

<a id="sym-1122177"></a>

## FDiffPackageWriter::IsAnotherSaveNeeded

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 814 · function

```
bool FDiffPackageWriter::IsAnotherSaveNeeded(FSavePackageResultStruct & PreviousResult,FSavePackageArgs & SaveArgs)
```

AST · строки 814–851

```
816 Вызывает checkf(!Inner->IsAnotherSaveNeeded(PreviousResult, SaveArgs), TEXT("DiffPackageWriter does not support an Inner that needs multiple saves."))
818 Если (PreviousResult == ESavePackageResult::Timeout)
820   Возвращает false
826 Если (!bHasStartedSecondSave)
828   Записывает в bHasStartedSecondSave значение true
829   Если (PreviousResult.Result == ESavePackageResult::Success && bIsDifferent && !bNewPackage)
833     Объявляет — FCommitPackageInfo CommitInfo;
834     Записывает в CommitInfo.Status значение IPackageWriter::ECommitStatus::Success
835     Записывает в CommitInfo.PackageName значение BeginInfo.PackageName
836     Записывает в CommitInfo.WriteOptions значение EWriteOptions::None
837     Вызывает Inner->CommitPackage(MoveTemp(CommitInfo))
838     Вызывает Inner->BeginPackage(BeginInfo)
840     Возвращает true
842   Иначе
844     Возвращает false
847 Иначе
849   Возвращает false
```

<a id="sym-1122178"></a>

## FDiffPackageWriter::RegisterDeterminismHelper

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 853 · function

```
void FDiffPackageWriter::RegisterDeterminismHelper(UObject * SourceObject,const TRefCountPtr<UE::Cook::IDeterminismHelper> & DeterminismHelper)
```

Передаёт управление DeterminismManager->RegisterDeterminismHelper с аргументами SourceObject, DeterminismHelper. Сам вызов записан как отдельная инструкция.

AST · строки 853–857

```
856 Вызывает DeterminismManager->RegisterDeterminismHelper(SourceObject, DeterminismHelper)
```

<a id="sym-1122179"></a>

## FDiffPackageWriter::FilterPackageName

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 859 · function

```
bool FDiffPackageWriter::FilterPackageName(const FString & InWildcard)
```

AST · строки 859–877

```
861 Объявляет — bool bInclude = false;
862 Объявляет — FString PackageName = BeginInfo.PackageName.ToString();
863 Если (PackageName.MatchesWildcard(InWildcard))
865   Записывает в bInclude значение true
867 Иначе
867   Если (FPackageName::GetShortName(PackageName).MatchesWildcard(InWildcard))
869     Записывает в bInclude значение true
871   Иначе
873     Объявляет — const FString& Filename = BeginInfo.LooseFilePath;
874     Записывает в bInclude значение Filename.MatchesWildcard(InWildcard)
876 Возвращает bInclude
```

<a id="sym-1122180"></a>

## FDiffPackageWriter::ConditionallyDumpObjList

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 879 · function

```
void FDiffPackageWriter::ConditionallyDumpObjList()
```

AST · строки 879–895

```
881 Если (bDumpObjList)
883   Если (FilterPackageName(PackageFilter))
885     Объявляет — FString ObjListExec = TEXT("OBJ LIST ");
886     Обновляет ObjListExec операцией += с DumpObjListParams
888     Объявляет — TGuardValue GuardLogTimes(GPrintLogTimes, ELogTimes::None);
889     Объявляет — TGuardValue GuardLogCategory(GPrintLogCategory, false);
890     Объявляет — TGuardValue GuardPrintLogVerbosity(GPrintLogVerbosity, false);
892     Вызывает GEngine->Exec(nullptr, *ObjListExec)
```

<a id="sym-1122181"></a>

## FDiffPackageWriter::ConditionallyDumpObjects

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.cpp, строка 897 · function

```
void FDiffPackageWriter::ConditionallyDumpObjects()
```

AST · строки 897–923

```
899 Если (bDumpObjects)
901   Если (FilterPackageName(PackageFilter))
903     Объявляет — TArray<FString> AllObjects;
904     Цикл — for (FThreadSafeObjectIterator It; It; ++It)
906       Вызывает AllObjects.Add(*It->GetFullName())
908     Если (bDumpObjectsSorted)
910       Вызывает AllObjects.Sort()
913     Объявляет — TGuardValue GuardLogTimes(GPrintLogTimes, ELogTimes::None);
914     Объявляет — TGuardValue GuardLogCategory(GPrintLogCategory, false);
915     Объявляет — TGuardValue GuardPrintLogVerbosity(GPrintLogVerbosity, false);
917     Перебор — for (const FString& Obj : AllObjects)
919       Вызывает UE_LOGF(LogCook, Display, "%ls", *Obj)
```

<a id="sym-1122182"></a>

## FDiffPackageWriter::FDiffPackageWriter

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 22 · prototype

```
FDiffPackageWriter::FDiffPackageWriter(UCookOnTheFlyServer & InCOTFS,TUniquePtr<ICookedPackageWriter> && InInner,UE::Cook::FDeterminismManager * InDeterminismManager,EReportingMode ReportMode)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122151)

<a id="sym-1122183"></a>

## FDiffPackageWriter::~FDiffPackageWriter

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 24 · prototype

```
FDiffPackageWriter::~FDiffPackageWriter()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122152)

<a id="sym-1122184"></a>

## FDiffPackageWriter::SetCooker

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 26 · function

```
void FDiffPackageWriter::SetCooker(UE::PackageWriter::Private::ICookerInterface * CookerInterface)
```

AST · строки 26–29

```
27 Пустое тело функции.
```

<a id="sym-1122185"></a>

## FDiffPackageWriter::GetCapabilities

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 32 · function

```
FCapabilities FDiffPackageWriter::GetCapabilities() const
```

AST · строки 32–38

```
34 Объявляет — FCapabilities Result = Inner->GetCapabilities();
35 Записывает в Result.bIgnoreHeaderDiffs значение bIgnoreHeaderDiffs
36 Записывает в Result.bDeterminismDebug значение true
37 Возвращает Result
```

<a id="sym-1122186"></a>

## FDiffPackageWriter::BeginPackage

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 39 · prototype

```
void FDiffPackageWriter::BeginPackage(const FBeginPackageInfo & Info)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122157)

<a id="sym-1122187"></a>

## FDiffPackageWriter::CommitPackage

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 40 · prototype

```
void FDiffPackageWriter::CommitPackage(FCommitPackageInfo && Info)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122158)

<a id="sym-1122188"></a>

## FDiffPackageWriter::WritePackageData

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 41 · prototype

```
void FDiffPackageWriter::WritePackageData(const FPackageInfo & Info,FLargeMemoryWriter & ExportsArchive,const TArray<FFileRegion> & FileRegions)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122159)

<a id="sym-1122189"></a>

## FDiffPackageWriter::WriteBulkData

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 43 · function

```
void FDiffPackageWriter::WriteBulkData(const FBulkDataInfo & Info,const FIoBuffer & BulkData,const TArray<FFileRegion> & FileRegions)
```

Передаёт управление Inner->WriteBulkData с аргументами Info, BulkData, FileRegions. Сам вызов записан как отдельная инструкция.

AST · строки 43–47

```
46 Вызывает Inner->WriteBulkData(Info, BulkData, FileRegions)
```

<a id="sym-1122190"></a>

## FDiffPackageWriter::WriteAdditionalFile

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 48 · function

```
void FDiffPackageWriter::WriteAdditionalFile(const FAdditionalFileInfo & Info,const FIoBuffer & FileData)
```

Передаёт управление Inner->WriteAdditionalFile с аргументами Info, FileData. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает Inner->WriteAdditionalFile(Info, FileData)
```

<a id="sym-1122191"></a>

## FDiffPackageWriter::WriteLinkerAdditionalData

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 52 · function

```
void FDiffPackageWriter::WriteLinkerAdditionalData(const FLinkerAdditionalDataInfo & Info,const FIoBuffer & Data,const TArray<FFileRegion> & FileRegions)
```

Передаёт управление Inner->WriteLinkerAdditionalData с аргументами Info, Data, FileRegions. Сам вызов записан как отдельная инструкция.

AST · строки 52–56

```
55 Вызывает Inner->WriteLinkerAdditionalData(Info, Data, FileRegions)
```

<a id="sym-1122192"></a>

## FDiffPackageWriter::WritePackageTrailer

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 57 · function

```
void FDiffPackageWriter::WritePackageTrailer(const FPackageTrailerInfo & Info,const FIoBuffer & Data)
```

Передаёт управление Inner->WritePackageTrailer с аргументами Info, Data. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает Inner->WritePackageTrailer(Info, Data)
```

<a id="sym-1122193"></a>

## FDiffPackageWriter::GetExportsFooterSize

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 61 · function

```
int64 FDiffPackageWriter::GetExportsFooterSize()
```

Возвращает результат Inner->GetExportsFooterSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает Inner->GetExportsFooterSize()
```

<a id="sym-1122194"></a>

## FDiffPackageWriter::CreateLinkerArchive

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 65 · prototype

```
TUniquePtr<FLargeMemoryWriter> FDiffPackageWriter::CreateLinkerArchive(FName PackageName,UObject * Asset,uint16 MultiOutputIndex)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122174)

<a id="sym-1122195"></a>

## FDiffPackageWriter::CreateLinkerExportsArchive

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 66 · prototype

```
TUniquePtr<FLargeMemoryWriter> FDiffPackageWriter::CreateLinkerExportsArchive(FName PackageName,UObject * Asset,uint16 MultiOutputIndex)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122175)

<a id="sym-1122196"></a>

## FDiffPackageWriter::IsPreSaveCompleted

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 67 · function

```
bool FDiffPackageWriter::IsPreSaveCompleted() const
```

AST · строки 67–70

```
69 Возвращает bHasStartedSecondSave
```

<a id="sym-1122197"></a>

## FDiffPackageWriter::RegisterDeterminismHelper

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 71 · prototype

```
void FDiffPackageWriter::RegisterDeterminismHelper(UObject * SourceObject,const TRefCountPtr<UE::Cook::IDeterminismHelper> & DeterminismHelper)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122178)

<a id="sym-1122198"></a>

## FDiffPackageWriter::GetCookCapabilities

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 75 · function

```
FCookCapabilities FDiffPackageWriter::GetCookCapabilities() const
```

AST · строки 75–81

```
77 Объявляет — FCookCapabilities Result = Inner->GetCookCapabilities();
78 Записывает в Result.bDiffModeSupported значение false
79 Записывает в Result.bReadOnly значение true
80 Возвращает Result
```

<a id="sym-1122199"></a>

## FDiffPackageWriter::GetPreviousCookTime

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 82 · function

```
FDateTime FDiffPackageWriter::GetPreviousCookTime() const
```

Возвращает результат Inner->GetPreviousCookTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает Inner->GetPreviousCookTime()
```

<a id="sym-1122200"></a>

## FDiffPackageWriter::Initialize

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 86 · function

```
void FDiffPackageWriter::Initialize(const FCookInfo & Info)
```

Передаёт управление Inner->Initialize с аргументами Info. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает Inner->Initialize(Info)
```

<a id="sym-1122201"></a>

## FDiffPackageWriter::BeginCook

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 90 · function

```
void FDiffPackageWriter::BeginCook(const FCookInfo & Info)
```

Передаёт управление Inner->BeginCook с аргументами Info. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает Inner->BeginCook(Info)
```

<a id="sym-1122202"></a>

## FDiffPackageWriter::EndCook

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 94 · prototype

```
void FDiffPackageWriter::EndCook(const FCookInfo & Info)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122165)

<a id="sym-1122203"></a>

## FDiffPackageWriter::PopulateOplog

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 95 · function

```
void FDiffPackageWriter::PopulateOplog(const FAssetRegistryState & PreviousState,int32 & OutNumPackagesInOplog)
```

Передаёт управление Inner->PopulateOplog с аргументами PreviousState, OutNumPackagesInOplog. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает Inner->PopulateOplog(PreviousState, OutNumPackagesInOplog)
```

<a id="sym-1122204"></a>

## FDiffPackageWriter::UpdateLastReferenceDateAndPruneStaleOps

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 99 · function

```
void FDiffPackageWriter::UpdateLastReferenceDateAndPruneStaleOps(UE::Cook::Artifact::FUpdateOplogPackagesContext & OplogContext)
```

Передаёт управление Inner->UpdateLastReferenceDateAndPruneStaleOps с аргументами OplogContext. Сам вызов записан как отдельная инструкция.

AST · строки 99–103

```
102 Вызывает Inner->UpdateLastReferenceDateAndPruneStaleOps(OplogContext)
```

<a id="sym-1122205"></a>

## FDiffPackageWriter::GetOplogPackageNames

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 104 · function

```
TArray<FName> FDiffPackageWriter::GetOplogPackageNames()
```

Возвращает результат Inner->GetOplogPackageNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает Inner->GetOplogPackageNames()
```

<a id="sym-1122206"></a>

## FDiffPackageWriter::GetOplogAttachment

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 108 · function

```
FCbObject FDiffPackageWriter::GetOplogAttachment(FName PackageName,FUtf8StringView AttachmentKey)
```

Возвращает результат Inner->GetOplogAttachment с аргументами PackageName, AttachmentKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает Inner->GetOplogAttachment(PackageName, AttachmentKey)
```

<a id="sym-1122207"></a>

## FDiffPackageWriter::GetOplogAttachments

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 112 · function

```
void FDiffPackageWriter::GetOplogAttachments(TArrayView<FName> PackageNames,TArrayView<FUtf8StringView> AttachmentKeys,TUniqueFunction<void (FName PackageName,FUtf8StringView AttachmentKey,FCbObject && Attachment)> && Callback)
```

AST · строки 112–117

```
116 Возвращает Inner->GetOplogAttachments(PackageNames, AttachmentKeys, MoveTemp(Callback))
```

<a id="sym-1122208"></a>

## FDiffPackageWriter::GetBaseGameOplogAttachments

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 118 · function

```
void FDiffPackageWriter::GetBaseGameOplogAttachments(TArrayView<FName> PackageNames,TArrayView<FUtf8StringView> AttachmentKeys,TUniqueFunction<void (FName PackageName,FUtf8StringView AttachmentKey,FCbObject && Attachment)> && Callback)
```

AST · строки 118–123

```
122 Возвращает Inner->GetBaseGameOplogAttachments(PackageNames, AttachmentKeys, MoveTemp(Callback))
```

<a id="sym-1122209"></a>

## FDiffPackageWriter::GetCommitStatus

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 125 · function

```
ECommitStatus FDiffPackageWriter::GetCommitStatus(FName PackageName)
```

Возвращает результат Inner->GetCommitStatus с аргументами PackageName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает Inner->GetCommitStatus(PackageName)
```

<a id="sym-1122210"></a>

## FDiffPackageWriter::RemoveCookedPackages

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 129 · function

```
void FDiffPackageWriter::RemoveCookedPackages(TArrayView<const FName> PackageNamesToRemove)
```

Передаёт управление Inner->RemoveCookedPackages с аргументами PackageNamesToRemove. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает Inner->RemoveCookedPackages(PackageNamesToRemove)
```

<a id="sym-1122211"></a>

## FDiffPackageWriter::RemoveCookedPackages

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 133 · function

```
void FDiffPackageWriter::RemoveCookedPackages()
```

Передаёт управление Inner->RemoveCookedPackages без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает Inner->RemoveCookedPackages()
```

<a id="sym-1122212"></a>

## FDiffPackageWriter::UpdatePackageModifiedStatus

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 137 · function

```
void FDiffPackageWriter::UpdatePackageModifiedStatus(FUpdatePackageModifiedStatusContext & Context)
```

Передаёт управление Inner->UpdatePackageModifiedStatus с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает Inner->UpdatePackageModifiedStatus(Context)
```

<a id="sym-1122213"></a>

## FDiffPackageWriter::BeginCacheForCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 141 · function

```
EPackageWriterResult FDiffPackageWriter::BeginCacheForCookedPlatformData(FBeginCacheForCookedPlatformDataInfo & Info)
```

Возвращает результат Inner->BeginCacheForCookedPlatformData с аргументами Info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает Inner->BeginCacheForCookedPlatformData(Info)
```

<a id="sym-1122214"></a>

## FDiffPackageWriter::UpdateSaveArguments

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 145 · prototype

```
void FDiffPackageWriter::UpdateSaveArguments(FSavePackageArgs & SaveArgs)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122176)

<a id="sym-1122215"></a>

## FDiffPackageWriter::IsAnotherSaveNeeded

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 146 · prototype

```
bool FDiffPackageWriter::IsAnotherSaveNeeded(FSavePackageResultStruct & PreviousResult,FSavePackageArgs & SaveArgs)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122177)

<a id="sym-1122216"></a>

## FDiffPackageWriter::WriteMPCookMessageForPackage

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 147 · function

```
TFuture<FCbObject> FDiffPackageWriter::WriteMPCookMessageForPackage(FName PackageName)
```

Возвращает результат Inner->WriteMPCookMessageForPackage с аргументами PackageName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает Inner->WriteMPCookMessageForPackage(PackageName)
```

<a id="sym-1122217"></a>

## FDiffPackageWriter::TryReadMPCookMessageForPackage

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 151 · function

```
bool FDiffPackageWriter::TryReadMPCookMessageForPackage(FName PackageName,FCbObjectView Message)
```

Возвращает результат Inner->TryReadMPCookMessageForPackage с аргументами PackageName, Message. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает Inner->TryReadMPCookMessageForPackage(PackageName, Message)
```

<a id="sym-1122218"></a>

## FDiffPackageWriter::GetPackageHashes

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 155 · function

```
TMap<FName,TRefCountPtr<FPackageHashes>> & FDiffPackageWriter::GetPackageHashes()
```

Возвращает результат Inner->GetPackageHashes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 155–158

```
157 Возвращает Inner->GetPackageHashes()
```

<a id="sym-1122219"></a>

## FDiffPackageWriter::ParseCmds

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 177 · prototype

```
void FDiffPackageWriter::ParseCmds()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122153)

<a id="sym-1122220"></a>

## FDiffPackageWriter::ParseDumpObjList

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 178 · prototype

```
void FDiffPackageWriter::ParseDumpObjList(FString InParams)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122154)

<a id="sym-1122221"></a>

## FDiffPackageWriter::ParseDumpObjects

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 179 · prototype

```
void FDiffPackageWriter::ParseDumpObjects(FString InParams)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122155)

<a id="sym-1122222"></a>

## FDiffPackageWriter::RemoveParam

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 180 · prototype

```
void FDiffPackageWriter::RemoveParam(FString & InOutParams,const TCHAR * InParamToRemove)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122156)

<a id="sym-1122223"></a>

## FDiffPackageWriter::FilterPackageName

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 181 · prototype

```
bool FDiffPackageWriter::FilterPackageName(const FString & InWildcard)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122179)

<a id="sym-1122224"></a>

## FDiffPackageWriter::ConditionallyDumpObjList

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 182 · prototype

```
void FDiffPackageWriter::ConditionallyDumpObjList()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122180)

<a id="sym-1122225"></a>

## FDiffPackageWriter::ConditionallyDumpObjects

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 183 · prototype

```
void FDiffPackageWriter::ConditionallyDumpObjects()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122181)

<a id="sym-1122226"></a>

## FDiffPackageWriter::GetDiffWriterMessageCallback

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 184 · prototype

```
UE::DiffWriter::FMessageCallback FDiffPackageWriter::GetDiffWriterMessageCallback()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122169)

<a id="sym-1122227"></a>

## FDiffPackageWriter::OnDiffWriterMessage

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 185 · prototype

```
void FDiffPackageWriter::OnDiffWriterMessage(ELogVerbosity::Type Verbosity,FStringView Message)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122171)

<a id="sym-1122228"></a>

## FDiffPackageWriter::ResolveText

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 186 · prototype

```
FString FDiffPackageWriter::ResolveText(FStringView Message)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122172)

<a id="sym-1122229"></a>

## FDiffPackageWriter::ConstructAccumulator

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 187 · prototype

```
UE::DiffWriter::FAccumulator & FDiffPackageWriter::ConstructAccumulator(FName PackageName,UObject * Asset,uint16 MultiOutputIndex)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122173)

<a id="sym-1122230"></a>

## FDiffPackageWriter::IsPackageDiffAllowed

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 188 · prototype

```
bool FDiffPackageWriter::IsPackageDiffAllowed() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122166)

<a id="sym-1122231"></a>

## FDiffPackageWriter::LogAssetClassDiffSummary

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 189 · prototype

```
void FDiffPackageWriter::LogAssetClassDiffSummary() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122164)

<a id="sym-1122232"></a>

## FDiffPackageWriter::GetAssetClassDifferenceSummaries

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 190 · prototype

```
TMap<FName,FPackageDiffAssetClassSummary> FDiffPackageWriter::GetAssetClassDifferenceSummaries() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1122233"></a>

## FDiffPackageWriter::BeginPackageDiff

Source/Editor/UnrealEd/Private/Cooker/DiffPackageWriter.h, строка 198 · prototype

```
void FDiffPackageWriter::BeginPackageDiff(const FBeginPackageInfo & Info)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122168)

Комментарий исходника

```
When BeginPackage is called, CommitPackage must be called as well. But sometimes we don't want or don't need to do all this and we just want to
initialize the internal variables as if BeginPackage was called. That's what BeginPackageDiff does.
For example FIncrementalValidatePackageWriter can use an internal writer so FDiffPackageWriter::BeginPackage/CommitPackage will not be called, but to
make sure the internal variables are correct and the object behaves as expected, BeginPackageDiff is called instead.
```

<a id="sym-1122234"></a>

## UE::DiffWriter::FPackageHeaderData::FPackageHeaderData

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 48 · prototype

```
UE::DiffWriter::FPackageHeaderData::FPackageHeaderData(const TCHAR * InName,bool bInReadFromPackageStore,const FString & InAssetFilename,const FPackageData & InPackageData,EPackageHeaderFormat InFormat,FAccumulatorGlobals & InGlobals,TSharedRef<FDiffOutputRecorder> InDiffOutputRecorder)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122341)

<a id="sym-1122235"></a>

## UE::DiffWriter::FPackageHeaderData::~FPackageHeaderData

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 51 · prototype

```
UE::DiffWriter::FPackageHeaderData::~FPackageHeaderData()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122342)

<a id="sym-1122236"></a>

## UE::DiffWriter::FPackageHeaderData::Initialize

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 52 · prototype

```
void UE::DiffWriter::FPackageHeaderData::Initialize()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122343)

<a id="sym-1122237"></a>

## UE::DiffWriter::FPackageHeaderData::GetName

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 54 · prototype

```
const TCHAR * UE::DiffWriter::FPackageHeaderData::GetName() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122345)

<a id="sym-1122238"></a>

## UE::DiffWriter::FPackageHeaderData::GetAssetFilename

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 55 · prototype

```
const FString & UE::DiffWriter::FPackageHeaderData::GetAssetFilename() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122346)

<a id="sym-1122239"></a>

## UE::DiffWriter::FPackageHeaderData::GetPackageData

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 56 · prototype

```
const FPackageData & UE::DiffWriter::FPackageHeaderData::GetPackageData() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122347)

<a id="sym-1122240"></a>

## UE::DiffWriter::FPackageHeaderData::GetFormat

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 57 · prototype

```
EPackageHeaderFormat UE::DiffWriter::FPackageHeaderData::GetFormat() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122348)

<a id="sym-1122241"></a>

## UE::DiffWriter::FPackageHeaderData::GetGlobals

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 58 · prototype

```
FAccumulatorGlobals & UE::DiffWriter::FPackageHeaderData::GetGlobals() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122349)

<a id="sym-1122242"></a>

## UE::DiffWriter::FPackageHeaderData::GetDiffOutputRecorder

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 59 · prototype

```
const TSharedRef<FDiffOutputRecorder> & UE::DiffWriter::FPackageHeaderData::GetDiffOutputRecorder() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122350)

<a id="sym-1122243"></a>

## UE::DiffWriter::FPackageHeaderData::GetZenHeader

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 61 · prototype

```
FDiffWriterZenHeader & UE::DiffWriter::FPackageHeaderData::GetZenHeader() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122351)

<a id="sym-1122244"></a>

## UE::DiffWriter::FPackageHeaderData::GetLinker

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 62 · prototype

```
FLinkerLoad * UE::DiffWriter::FPackageHeaderData::GetLinker() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122352)

<a id="sym-1122245"></a>

## UE::DiffWriter::FPackageHeaderData::IsValid

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 64 · prototype

```
bool UE::DiffWriter::FPackageHeaderData::IsValid() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122353)

<a id="sym-1122246"></a>

## UE::DiffWriter::FPackageHeaderData::TryGetMappedName

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 65 · prototype

```
bool UE::DiffWriter::FPackageHeaderData::TryGetMappedName(int32 Index,int32 Number,FName & OutName) const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122354)

<a id="sym-1122247"></a>

## UE::DiffWriter::FPackageHeaderDataProxyArchive::FPackageHeaderDataProxyArchive

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 89 · prototype

```
UE::DiffWriter::FPackageHeaderDataProxyArchive::FPackageHeaderDataProxyArchive(FPackageHeaderData & InHeader,FArchive & InInner)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122355)

<a id="sym-1122248"></a>

## UE::DiffWriter::FPackageHeaderDataProxyArchive::operator <<

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 90 · prototype

```
FArchive & UE::DiffWriter::FPackageHeaderDataProxyArchive::operator <<(FName & Value)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122356)

<a id="sym-1122249"></a>

## UE::DiffWriter::DumpPackageHeaderDiffs

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 97 · prototype

```
void UE::DiffWriter::DumpPackageHeaderDiffs(FPackageHeaderData & SourceHeaderData,FPackageHeaderData & DestHeaderData,const int32 MaxDiffsToLog)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122340)

Комментарий исходника

```
Logs any mismatching header data.
```

<a id="sym-1122250"></a>

## UE::DiffWriter::CreateLinkerForPackage

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 101 · prototype

```
FLinkerLoad * UE::DiffWriter::CreateLinkerForPackage(FUObjectSerializeContext * LoadContext,const FString & InPackageName,const FString & InFilename,const FPackageData & PackageData)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122320)

Комментарий исходника

```
Returns a new linker for loading the specified package.
```

<a id="sym-1122251"></a>

## UE::DiffWriter::FCallstacks::FCallstackData::FCallstackData

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 108 · function

```
UE::DiffWriter::FCallstacks::FCallstackData::FCallstackData(TUniquePtr<ANSICHAR[]> && InCallstack,uint32 InCppCallstackHash,UObject * InSerializedObject,FProperty * InSerializedProperty)
```

Границы Ctags · строки 108–114

```
113 Пустое тело функции.
```

<a id="sym-1122252"></a>

## UE::DiffWriter::FCallstacks::FCallstackData::ToString

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 116 · function

```
FString UE::DiffWriter::FCallstacks::FCallstackData::ToString(const TCHAR * CallstackCutoffText) const
```

Границы Ctags · строки 116–174

```
118 Объявляет — FString HumanReadableString;
120 Объявляет — FString StackTraceText = Callstack.Get();
121 Если (CallstackCutoffText != nullptr)
124   Объявляет — int32 CutoffIndex = StackTraceText.Find(CallstackCutoffText, ESearchCase::CaseSensitive);
125   Если (CutoffIndex > 0)
127     Записывает в CutoffIndex значение StackTraceText.Find(TEXT("\n"), ESearchCase::CaseSensitive, ESearchDir::FromEnd, CutoffIndex - 1)
128     Если (CutoffIndex > 0)
130       Записывает в StackTraceText значение StackTraceText.Left(CutoffIndex + 1)
135 Объявляет — TArray<FString> StackLines;
136 Вызывает StackTraceText.ParseIntoArrayLines(StackLines)
137 Перебор — for (FString& StackLine : StackLines)
139   Если (StackLine.StartsWith(TEXT("0x")))
141     Объявляет — int32 CutoffIndex = StackLine.Find(TEXT(" "), ESearchCase::CaseSensitive);
142     Если (CutoffIndex >= -1 && CutoffIndex < StackLine.Len() - 2)
144       Вызывает StackLine.MidInline(CutoffIndex + 1, MAX_int32, EAllowShrinking::No)
147   Обновляет HumanReadableString операцией += с IndentToken
148   Обновляет HumanReadableString операцией += с StackLine
149   Обновляет HumanReadableString операцией += с NewLineToken
152 Объявляет — FString ObjectName = GetObjectName();
153 Если (!ObjectName.IsEmpty())
155   Обновляет HumanReadableString операцией += с NewLineToken
156   Обновляет HumanReadableString операцией += с IndentToken
157   Обновляет HumanReadableString операцией += с TEXT("Serialized Object: ")
158   Обновляет HumanReadableString операцией += с ObjectName
159   Обновляет HumanReadableString операцией += с NewLineToken
161 Объявляет — FString PropertyName = GetPropertyName();
162 Если (!PropertyName.IsEmpty())
164   Если (ObjectName.IsEmpty())
166     Обновляет HumanReadableString операцией += с NewLineToken
168   Обновляет HumanReadableString операцией += с IndentToken
169   Обновляет HumanReadableString операцией += с TEXT("Serialized Property: ")
170   Обновляет HumanReadableString операцией += с PropertyName
171   Обновляет HumanReadableString операцией += с NewLineToken
173 Возвращает HumanReadableString
```

<a id="sym-1122253"></a>

## UE::DiffWriter::FCallstacks::FCallstackData::Clone

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 176 · function

```
TRefCountPtr<FCallstacks::FCallstackData> UE::DiffWriter::FCallstacks::FCallstackData::Clone() const
```

Границы Ctags · строки 176–192

```
178 Объявляет — TUniquePtr<ANSICHAR[]> CallstackCopy;
179 Если (Callstack)
181   Если (const int32 Len = FCStringAnsi::Strlen(Callstack.Get()); Len > 0)
183     Записывает в CallstackCopy значение MakeUnique<ANSICHAR[]>(Len + 1)
184     Вызывает FMemory::Memcpy(CallstackCopy.Get(), Callstack.Get(), Len + 1)
188 Объявляет — TRefCountPtr<FCallstackData> Clone = new FCallstackData(MoveTemp(CallstackCopy), CppCallstackHash, SerializedObject, SerializedProp);
191 Возвращает Clone
```

<a id="sym-1122254"></a>

## UE::DiffWriter::FCallstacks::FCallstackData::GetKey

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 194 · function

```
FCallstackKey UE::DiffWriter::FCallstacks::FCallstackData::GetKey() const
```

Границы Ctags · строки 194–197

```
196 Возвращает FCallstackKey{ SerializedObject, SerializedProp, CppCallstackHash }
```

<a id="sym-1122255"></a>

## UE::DiffWriter::FCallstacks::FCallstackData::GetObjectName

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 199 · function

```
FString UE::DiffWriter::FCallstacks::FCallstackData::GetObjectName() const
```

Границы Ctags · строки 199–202

```
201 Возвращает SerializedObject ? SerializedObject->GetFullName() : FString()
```

<a id="sym-1122256"></a>

## UE::DiffWriter::FCallstacks::FCallstackData::GetPropertyName

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 204 · function

```
FString UE::DiffWriter::FCallstacks::FCallstackData::GetPropertyName() const
```

Границы Ctags · строки 204–207

```
206 Возвращает SerializedProp ? SerializedProp->GetFullName() : FString()
```

<a id="sym-1122257"></a>

## UE::DiffWriter::FCallstacks::FCallstacks

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 209 · function

```
UE::DiffWriter::FCallstacks::FCallstacks()
```

AST · строки 209–223

```
210 Инициализирует — : StackTraceSize(65535) , PreviousCppCallstackHash(MAX_uint32) , bCppCallstackDirty(true) , EndOffset(0)
215 Записывает в StackTrace значение MakeUnique<ANSICHAR[]>(StackTraceSize)
216 Записывает в StackTrace[0] значение 0
221 Вызывает CallstackAtOffsetMap.Reserve(1000)
222 Вызывает UniqueCallstacks.Reserve(1000)
```

<a id="sym-1122258"></a>

## UE::DiffWriter::FCallstacks::Reset

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 225 · function

```
void UE::DiffWriter::FCallstacks::Reset()
```

AST · строки 225–233

```
227 Вызывает CallstackAtOffsetMap.Reset()
228 Вызывает UniqueCallstacks.Reset()
229 Записывает в bCppCallstackDirty значение true
230 Записывает в PreviousCppCallstackHash значение MAX_uint32
231 Записывает в StackTrace[0] значение 0
232 Записывает в EndOffset значение 0
```

<a id="sym-1122259"></a>

## UE::DiffWriter::FCallstacks::AddUniqueCallstack

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 235 · function

```
TRefCountPtr<FCallstacks::FCallstackData> UE::DiffWriter::FCallstacks::AddUniqueCallstack(const FCallstackKey & Key)
```

AST · строки 235–252

```
237 Объявляет — ANSICHAR* Callstack = nullptr;
238 Объявляет — TRefCountPtr<FCallstackData>& Existing = UniqueCallstacks.FindOrAdd(Key);
239 Если (!Existing)
241   Объявляет — TUniquePtr<ANSICHAR[]> NewCallstack;
242   Если (StackTrace.Get()[0] != '\0')
244     Объявляет — const int32 Len = FCStringAnsi::Strlen(StackTrace.Get()) + 1;
245     Записывает в NewCallstack значение MakeUnique<ANSICHAR[]>(Len)
246     Вызывает FCStringAnsi::Strncpy(NewCallstack.Get(), StackTrace.Get(), Len)
248   Записывает в Existing значение new FCallstackData(MoveTemp(NewCallstack), Key.CppCallstackHash, Key.SerializedObject, Key.SerializedProperty)
251 Возвращает Existing
```

<a id="sym-1122260"></a>

## UE::DiffWriter::FCallstacks::Add

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 254 · function

```
void UE::DiffWriter::FCallstacks::Add(int64 Offset,int64 Length,UObject * SerializedObject,FProperty * SerializedProperty,TArrayView<const FName> DebugDataStack,bool bIsCollectingCallstacks,bool bCollectCurrentCallstack,int32 StackIgnoreCount)
```

AST · строки 254–417

```
264 Если (UE::ArchiveStackTrace::ShouldBypassDiff())
266   Завершает вызов без значения
268 Операция — ++StackIgnoreCount
270 Объявляет — const int64 CurrentOffset = Offset;
271 Записывает в EndOffset значение FMath::Max(EndOffset, CurrentOffset + Length)
273 Объявляет — const bool bShouldCollectCallstack = bIsCollectingCallstacks && bCollectCurrentCallstack && !UE::ArchiveStackTrace::ShouldIgnoreDiff();
274 Если (bShouldCollectCallstack)
276   Записывает в StackTrace[0] значение '\0'
277   Вызывает FPlatformStackWalk::StackWalkAndDump(StackTrace.Get(), StackTraceSize, StackIgnoreCount)
279   Если (DebugDataStack.Num() > 0)
281     Вызывает FCStringAnsi::StrncatTruncateDest(StackTrace.Get(), StackTraceSize, DebugDataStackMarker)
283     Объявляет — const FString SubIndent = FString(IndentToken) + FString(TEXT("    "));
285     Объявляет — bool bIsIndenting = true;
286     Перебор — for (const auto& DebugData : DebugDataStack)
288       Если (bIsIndenting)
290         Вызывает FCStringAnsi::StrncatTruncateDest(StackTrace.Get(), StackTraceSize, TCHAR_TO_ANSI(*SubIndent))
293       Объявляет — ANSICHAR DebugName[NAME_SIZE];
294       Вызывает DebugData.GetPlainANSIString(DebugName)
295       Вызывает FCStringAnsi::StrncatTruncateDest(StackTrace.Get(), StackTraceSize, DebugName)
298       Объявляет — const bool bIsPropertyLabel = (DebugData == TEXT("SerializeScriptProperties") || DebugData == TEXT("PropertySerialize") || DebugData == TEXT("SerializeTaggedProperty"));
299       Объявляет — const ANSICHAR* const LineEnd = bIsPropertyLabel ? ": " : "\r\n";
300       Вызывает FCStringAnsi::StrncatTruncateDest(StackTrace.Get(), StackTraceSize, LineEnd)
301       Записывает в bIsIndenting значение !bIsPropertyLabel
304   Записывает в bCppCallstackDirty значение true
306 Иначе
308   Записывает в bCppCallstackDirty значение StackTrace[0] != '\0'
309   Записывает в StackTrace[0] значение '\0'
312 Объявляет — FCallstackKey CallstackKey;
313 Записывает в CallstackKey.SerializedObject значение SerializedObject
314 Записывает в CallstackKey.SerializedProperty значение SerializedProperty
315 Если (bCppCallstackDirty)
317   Записывает в CallstackKey.CppCallstackHash значение FCrc::StrCrc32(StackTrace.Get())
318   Записывает в bCppCallstackDirty значение false
319   Записывает в PreviousCppCallstackHash значение CallstackKey.CppCallstackHash
321 Иначе
323   Записывает в CallstackKey.CppCallstackHash значение PreviousCppCallstackHash
325 Объявляет — TRefCountPtr<FCallstackData> CallstackData = AddUniqueCallstack(CallstackKey);
327 Объявляет — bool bSuppressLogging = UE::ArchiveStackTrace::ShouldIgnoreDiff();
328 Объявляет — FCallstackAtOffset NewBlock{ CurrentOffset, Length, CurrentOffset, Length, CallstackData, bSuppressLogging };
329 Объявляет — FCallstackAtOffset* LastBlock = CallstackAtOffsetMap.Num() ? &CallstackAtOffsetMap.Last() : nullptr;
330 Если (!LastBlock || CurrentOffset >= LastBlock->Offset + LastBlock->Length)
333   Вызывает CallstackAtOffsetMap.Add(NewBlock)
335 Иначе
339   Объявляет — const int32 OldBlockIndex = GetCallstackIndexAtOffset(CurrentOffset);
340   Вызывает check(OldBlockIndex != -1)
342   Объявляет — FCallstackAtOffset* OldBlock = &CallstackAtOffsetMap[OldBlockIndex];
344   Объявляет — int64 OldEnd = OldBlock->Offset + OldBlock->Length;
345   Объявляет — int64 NewEnd = NewBlock.Offset + NewBlock.Length;
346   Если (OldEnd <= NewEnd)
349     Вызывает check(OldBlock->Offset <= NewBlock.Offset)
350     Объявляет — bool bNewEntirelyContainsOld = OldBlock->Offset == NewBlock.Offset;
351     Объявляет — int32 StartRemoveIndex;
352     Если (bNewEntirelyContainsOld)
356       Записывает в *OldBlock значение NewBlock
357       Записывает в StartRemoveIndex значение OldBlockIndex + 1
359     Иначе
367       Если (OldEnd > NewBlock.Offset)
369         Записывает в OldBlock->Length значение NewBlock.Offset - OldBlock->Offset
371       Вызывает CallstackAtOffsetMap.Insert(NewBlock, OldBlockIndex + 1)
372       Записывает в OldBlock значение nullptr
373       Записывает в StartRemoveIndex значение OldBlockIndex + 2
375     Объявляет — int32 EndRemoveIndex = StartRemoveIndex;
376     Цикл с условием — while (EndRemoveIndex < CallstackAtOffsetMap.Num())
378       Записывает в OldBlock значение &CallstackAtOffsetMap[EndRemoveIndex]
379       Если (OldBlock->Offset >= NewEnd)
381         Выходит из ближайшего цикла или switch — break;
383       Записывает в OldEnd значение OldBlock->Offset + OldBlock->Length
384       Если (OldEnd > NewEnd)
387         Записывает в OldBlock->Length значение OldEnd - NewEnd
388         Записывает в OldBlock->Offset значение NewEnd
389         Выходит из ближайшего цикла или switch — break;
391       Иначе
394         Операция — ++EndRemoveIndex
397     Если (EndRemoveIndex > StartRemoveIndex)
399       Вызывает CallstackAtOffsetMap.RemoveAt(StartRemoveIndex, EndRemoveIndex - StartRemoveIndex, EAllowShrinking::No)
403   Иначе
408     Объявляет — FCallstackAtOffset SegmentAfterNewBlock = *OldBlock;
409     Записывает в SegmentAfterNewBlock.Offset значение NewEnd
410     Записывает в SegmentAfterNewBlock.Length значение OldEnd - NewEnd
411     Записывает в OldBlock->Length значение NewBlock.Offset - OldBlock->Offset
412     Вызывает CallstackAtOffsetMap.Insert(NewBlock, OldBlockIndex + 1)
413     Вызывает CallstackAtOffsetMap.Insert(SegmentAfterNewBlock, OldBlockIndex + 2)
414     Записывает в OldBlock значение nullptr
```

<a id="sym-1122261"></a>

## UE::DiffWriter::FCallstacks::GetCallstackIndexAtOffset

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 419 · function

```
int32 UE::DiffWriter::FCallstacks::GetCallstackIndexAtOffset(int64 Offset,int32 MinOffsetIndex,int64 * OutOffsetEnd) const
```

AST · строки 419–486

```
421 Если (Offset < 0 || Offset >= EndOffset || MinOffsetIndex >= CallstackAtOffsetMap.Num())
423   Если (OutOffsetEnd)
425     Записывает в (*OutOffsetEnd) значение -1
427   Возвращает -1
431 Объявляет — int32 OffsetForCallstackIndex = -1;
432 Записывает в MinOffsetIndex значение FMath::Max(MinOffsetIndex, 0)
433 Объявляет — int32 MaxOffsetIndex = CallstackAtOffsetMap.Num() - 1;
436 Цикл — for (; MinOffsetIndex <= MaxOffsetIndex; )
438   Объявляет — int32 SearchIndex = (MinOffsetIndex + MaxOffsetIndex) / 2;
439   Если (CallstackAtOffsetMap[SearchIndex].Offset < Offset)
441     Записывает в MinOffsetIndex значение SearchIndex + 1
443   Иначе
443     Если (CallstackAtOffsetMap[SearchIndex].Offset > Offset)
445       Записывает в MaxOffsetIndex значение SearchIndex - 1
447     Иначе
449       Записывает в OffsetForCallstackIndex значение SearchIndex
450       Выходит из ближайшего цикла или switch — break;
454 Если (OffsetForCallstackIndex == -1)
457   Записывает в MinOffsetIndex значение FMath::Min(MinOffsetIndex, CallstackAtOffsetMap.Num() - 1)
458   Цикл — for (int32 FirstLowerOffsetIndex = MinOffsetIndex; FirstLowerOffsetIndex >= 0; --FirstLowerOffsetIndex)
460     Если (CallstackAtOffsetMap[FirstLowerOffsetIndex].Offset < Offset)
462       Записывает в OffsetForCallstackIndex значение FirstLowerOffsetIndex
463       Выходит из ближайшего цикла или switch — break;
466   Если (OffsetForCallstackIndex != -1)
468     Вызывает check(CallstackAtOffsetMap[OffsetForCallstackIndex].Offset < Offset)
469     Вызывает check(OffsetForCallstackIndex == (CallstackAtOffsetMap.Num() - 1) || CallstackAtOffsetMap[OffsetForCallstackIndex + 1].Offset > Offset)
473 Если (OutOffsetEnd)
475   Если (OffsetForCallstackIndex != -1)
477     Записывает в (*OutOffsetEnd) значение CallstackAtOffsetMap[OffsetForCallstackIndex].Offset + CallstackAtOffsetMap[OffsetForCallstackIndex].Length - 1
479   Иначе
481     Записывает в (*OutOffsetEnd) значение -1
485 Возвращает OffsetForCallstackIndex
```

<a id="sym-1122262"></a>

## UE::DiffWriter::FCallstacks::RemoveRange

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 488 · function

```
void UE::DiffWriter::FCallstacks::RemoveRange(int64 StartOffset,int64 Length)
```

AST · строки 488–494

```
490 Вызывает CallstackAtOffsetMap.RemoveAll([StartOffset, Length](const FCallstackAtOffset& Entry) { return StartOffset <= Entry.Offset && Entry.Offset < StartOffset + Length; })
```

<a id="sym-1122263"></a>

## UE::DiffWriter::FCallstacks::RemoveRange::__anonad7d25ff0102

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 491 · function

```
UE::DiffWriter::FCallstacks::RemoveRange::__anonad7d25ff0102(const FCallstackAtOffset& Entry)
```

Лямбда AST · строки 491–493

```
490 Захват лямбды — [StartOffset, Length]
492 Возвращает StartOffset <= Entry.Offset && Entry.Offset < StartOffset + Length
```

<a id="sym-1122264"></a>

## UE::DiffWriter::FCallstacks::Append

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 496 · function

```
void UE::DiffWriter::FCallstacks::Append(const FCallstacks & Other,int64 OtherStartOffset)
```

AST · строки 496–521

```
498 Перебор — for (const FCallstackAtOffset& OtherOffset : Other.CallstackAtOffsetMap)
500   Объявляет — FCallstackAtOffset& New = CallstackAtOffsetMap.Add_GetRef(OtherOffset);
501   Обновляет New.Offset операцией += с OtherStartOffset
502   Обновляет New.SerializeCallOffset операцией += с OtherStartOffset
503   Если (New.Callstack)
505     Объявляет — FCallstackKey Key = New.Callstack->GetKey();
506     Объявляет — TRefCountPtr<FCallstackData>& Existing = UniqueCallstacks.FindOrAdd(Key);
507     Если (!Existing)
509       Записывает в Existing значение New.Callstack->Clone()
511     Записывает в New.Callstack значение Existing
515 Вызывает CallstackAtOffsetMap.Sort([](const FCallstackAtOffset& LHS,const FCallstackAtOffset& RHS) { return LHS.Offset < RHS.Offset; })
520 Записывает в EndOffset значение FMath::Max(EndOffset, Other.EndOffset + OtherStartOffset)
```

<a id="sym-1122265"></a>

## UE::DiffWriter::FCallstacks::Append::__anonad7d25ff0202

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 516 · function

```
UE::DiffWriter::FCallstacks::Append::__anonad7d25ff0202(const FCallstackAtOffset& LHS,const FCallstackAtOffset& RHS)
```

Лямбда AST · строки 516–518

```
515 Захват лямбды — []
517 Возвращает LHS.Offset < RHS.Offset
```

<a id="sym-1122266"></a>

## UE::DiffWriter::FBreakAtOffsetSettings::Initialize

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 529 · function

```
void UE::DiffWriter::FBreakAtOffsetSettings::Initialize()
```

AST · строки 529–561

```
531 Если (bInitialized)
533   Завершает вызов без значения
535 Записывает в bInitialized значение true
536 Записывает в OffsetToBreakOn значение -1
537 Вызывает PackageToBreakOn.Empty()
539 Если (!FParse::Param(FCommandLine::Get(), TEXT("cooksinglepackage")) && !FParse::Param(FCommandLine::Get(), TEXT("cooksinglepackagenorefs")))
542   Завершает вызов без значения
545 Объявляет — FString Package;
546 Если (!FParse::Value(FCommandLine::Get(), TEXT("map="), Package) && !FParse::Value(FCommandLine::Get(), TEXT("package="), Package))
549   Завершает вызов без значения
552 Объявляет — int64 Offset;
554 Если (!FParse::Value(FCommandLine::Get(), TEXT("diffonlybreakoffset="), Offset) || Offset <= 0)
556   Завершает вызов без значения
559 Записывает в OffsetToBreakOn значение Offset
560 Записывает в PackageToBreakOn значение TEXT("/") + FPackageName::GetShortName(Package)
```

<a id="sym-1122267"></a>

## UE::DiffWriter::FBreakAtOffsetSettings::MatchesFilename

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 563 · function

```
bool UE::DiffWriter::FBreakAtOffsetSettings::MatchesFilename(const FString & Filename) const
```

AST · строки 563–572

```
565 Объявляет — int32 SubnameIndex = Filename.Find(PackageToBreakOn, ESearchCase::IgnoreCase, ESearchDir::FromEnd);
566 Если (SubnameIndex < 0)
568   Возвращает false
570 Объявляет — int32 SubnameEndIndex = SubnameIndex + PackageToBreakOn.Len();
571 Возвращает SubnameEndIndex == Filename.Len() || Filename[SubnameEndIndex] == TEXT('.')
```

<a id="sym-1122268"></a>

## UE::DiffWriter::FCallstacks::RecordSerialize

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 577 · function

```
void UE::DiffWriter::FCallstacks::RecordSerialize(EOffsetFrame OffsetFrame,int64 CurrentOffset,int64 Length,const FAccumulator & Accumulator,FDiffArchive & Ar,int32 StackIgnoreCount)
```

AST · строки 577–645

```
580 Объявляет — int64 LinkerOffset = -1;
585 Если (!Accumulator.IsWriterUsingPostSaveTransforms() || Accumulator.bFirstSaveComplete)
587   Выбор ветви — switch (OffsetFrame)
589     Ветка EOffsetFrame::Linker
590       Записывает в LinkerOffset значение CurrentOffset
591       Выходит из ближайшего цикла или switch — break;
592     Ветка EOffsetFrame::Exports
593       Если (Accumulator.bFirstSaveComplete)
595         Записывает в LinkerOffset значение CurrentOffset + Accumulator.HeaderSize
597       Выходит из ближайшего цикла или switch — break;
598     Ветка default
599       Вызывает checkNoEntry()
600       Выходит из ближайшего цикла или switch — break;
604 Операция — ++StackIgnoreCount
606 Если (LinkerOffset >= 0)
608   Если (GBreakAtOffsetSettings.OffsetToBreakOn >= 0 && LinkerOffset <= GBreakAtOffsetSettings.OffsetToBreakOn && GBreakAtOffsetSettings.OffsetToBreakOn < LinkerOffset + Length)
611     Если (GBreakAtOffsetSettings.MatchesFilename(Accumulator.Filename))
613       Если (Accumulator.IsWriterUsingPostSaveTransforms() && OffsetFrame == EOffsetFrame::Linker && LinkerOffset < Accumulator.PreTransformHeaderSize)
621       Иначе
623         Если (!UE::ArchiveStackTrace::ShouldBypassDiff() && !UE::ArchiveStackTrace::ShouldIgnoreDiff())
625           Вызывает UE_DEBUG_BREAK()
632 Если (Length > 0)
634   Объявляет — UObject* SerializedObject = FUObjectThreadContext::Get().GetSerializeContext()->SerializedObject;
635   Объявляет — TArrayView<const FName> DebugStack = Ar.GetDebugDataStack();
637   Объявляет — const bool bCollectingCallstacks = Accumulator.bFirstSaveComplete;
638   Объявляет — const bool bCollectCurrentCallstack = bCollectingCallstacks && LinkerOffset >= 0 && (!Accumulator.IsWriterUsingPostSaveTransforms() || LinkerOffset >= Accumulator.HeaderSize) && Accumulator.DiffMap.ContainsOffset(LinkerOffset);
642   Вызывает Add(CurrentOffset, Length, SerializedObject, Ar.GetSerializedProperty(), DebugStack, bCollectingCallstacks, bCollectCurrentCallstack, StackIgnoreCount)
```

<a id="sym-1122269"></a>

## UE::DiffWriter::FAccumulatorGlobals::FAccumulatorGlobals

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 647 · function

```
UE::DiffWriter::FAccumulatorGlobals::FAccumulatorGlobals(ICookedPackageWriter * InnerPackageWriter)
```

AST · строки 647–650

```
648 Инициализирует — : PackageWriter(InnerPackageWriter)
649 Пустое тело функции.
```

<a id="sym-1122270"></a>

## UE::DiffWriter::FAccumulatorGlobals::Initialize

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 652 · function

```
void UE::DiffWriter::FAccumulatorGlobals::Initialize(EPackageHeaderFormat InFormat)
```

AST · строки 652–671

```
654 Если (bInitialized)
656   Завершает вызов без значения
658 Записывает в bInitialized значение true
659 Записывает в Format значение InFormat
660 Выбор ветви — switch (Format)
662   Ветка EPackageHeaderFormat::PackageFileSummary
663     Выходит из ближайшего цикла или switch — break;
664   Ветка EPackageHeaderFormat::ZenPackageSummary
665     Вызывает FPackageStoreOptimizer::FindScriptObjects(ScriptObjectsMap)
666     Выходит из ближайшего цикла или switch — break;
667   Ветка default
668     Вызывает checkNoEntry()
669     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1122271"></a>

## UE::DiffWriter::FDiffOutputRecorder::FDiffOutputRecorder

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 673 · function

```
UE::DiffWriter::FDiffOutputRecorder::FDiffOutputRecorder(FMessageCallback && InMessageCallback,IDetailRecorder * InDetailRecorder)
```

AST · строки 673–677

```
674 Инициализирует — : MessageCallback(MoveTemp(InMessageCallback)) , DetailRecorder(InDetailRecorder)
676 Пустое тело функции.
```

<a id="sym-1122272"></a>

## UE::DiffWriter::FDiffOutputRecorder::RecordHeaderSizeMismatch

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 679 · function

```
void UE::DiffWriter::FDiffOutputRecorder::RecordHeaderSizeMismatch(const TCHAR * Filename,int64 FirstHeaderSize,int64 SecondHeaderSize)
```

AST с фрагментами · строки 679–685

```
681 Вызывает MessageCallback(ELogVerbosity::Warning, FString::Printf( TEXT("%s: Indeterministic header size. When saving the package twice into memory, first header size %" INT64_FMT " != second header size %" INT64_FMT ". Callstacks for indeterminism in the exports will be incorrect.") TEXT("\n\tDumping differences from first and second memory saves."), Filename, FirstHeaderSize, SecondHeaderSize))
```

<a id="sym-1122273"></a>

## UE::DiffWriter::FDiffOutputRecorder::RecordUndiagnosedHeaderDifference

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 687 · function

```
void UE::DiffWriter::FDiffOutputRecorder::RecordUndiagnosedHeaderDifference(const TCHAR * Filename)
```

AST · строки 687–698

```
689 Вызывает MessageCallback(ELogVerbosity::Warning, FString::Printf( TEXT("%s: headers are different, but DumpPackageHeaderDiffs does not yet implement describing the difference."), Filename ))
694 Если (DetailRecorder != nullptr)
696   Вызывает DetailRecorder->RecordUndiagnosedDiff()
```

<a id="sym-1122274"></a>

## UE::DiffWriter::FDiffOutputRecorder::RecordTableDifferences

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 700 · function

```
void UE::DiffWriter::FDiffOutputRecorder::RecordTableDifferences(const TCHAR * Filename,const TCHAR * ItemName,int32 SourceTableNum,int32 DestTableNum,const TCHAR * HumanReadableString)
```

AST · строки 700–719

```
704 Вызывает MessageCallback(ELogVerbosity::Warning, FString::Printf( TEXT("%s: %s is different (%d %ss in source package vs %d %ss in dest package):%s%s"), Filename, ItemName, SourceTableNum, ItemName, DestTableNum, ItemName, NewLineToken, HumanReadableString))
715 Если (DetailRecorder != nullptr)
717   Вызывает DetailRecorder->RecordTableDifferences(ItemName, HumanReadableString)
```

<a id="sym-1122275"></a>

## UE::DiffWriter::FDiffOutputRecorder::RecordTableDifferences

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 721 · function

```
void UE::DiffWriter::FDiffOutputRecorder::RecordTableDifferences(const TCHAR * Filename,const TCHAR * ItemName,const TCHAR * HumanReadableString)
```

AST · строки 721–736

```
725 Вызывает MessageCallback(ELogVerbosity::Warning, FString::Printf( TEXT("%s: %s is different:%s%s"), Filename, ItemName, NewLineToken, HumanReadableString))
732 Если (DetailRecorder != nullptr)
734   Вызывает DetailRecorder->RecordTableDifferences(ItemName, HumanReadableString)
```

<a id="sym-1122276"></a>

## UE::DiffWriter::FDiffOutputRecorder::RecordSectionSizeMismatch

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 738 · function

```
void UE::DiffWriter::FDiffOutputRecorder::RecordSectionSizeMismatch(const TCHAR * SectionFilename,int64 SourceSize,int64 DestSize)
```

AST · строки 738–742

```
740 Вызывает MessageCallback(ELogVerbosity::Warning, FString::Printf( TEXT("%s: Size mismatch: on disk: %lld vs memory: %lld"), SectionFilename, SourceSize, DestSize))
```

<a id="sym-1122277"></a>

## UE::DiffWriter::FDiffOutputRecorder::RecordDiff

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 744 · function

```
void UE::DiffWriter::FDiffOutputRecorder::RecordDiff(const TCHAR * SectionFilename,int64 LocalOffset,int64 DestAbsoluteOffset,uint8 SourceByte,uint8 DestByte,bool bHasOptimizedHeader)
```

AST с фрагментами · строки 744–768

```
747 Если (bHasOptimizedHeader)
749   Вызывает MessageCallback(ELogVerbosity::Warning, FString::Printf( TEXT("%s: Difference at offset %lld (Combined/DiffBreak Offset: %" INT64_FMT "): OnDisk %d != %d InMemory.%s") TEXT("Callstack is unknown because the offset is in the header and the header has been optimized. See the output of DumpPackageHeaderDiffs to debug this difference."), SectionFilename, LocalOffset, DestAbsoluteOffset, SourceByte, DestByte, NewLineToken ))
755 Иначе
757   Вызывает MessageCallback(ELogVerbosity::Warning, FString::Printf( TEXT("%s: Difference at offset %lld (Combined/DiffBreak Offset: %" INT64_FMT "): OnDisk %d != %d InMemory.%s") TEXT("Callstack is unknown."), SectionFilename, LocalOffset, DestAbsoluteOffset, SourceByte, DestByte, NewLineToken ))
764 Если (DetailRecorder != nullptr)
766   Вызывает DetailRecorder->RecordDiff(LocalOffset, nullptr)
```

<a id="sym-1122278"></a>

## UE::DiffWriter::FDiffOutputRecorder::RecordDiff

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 770 · function

```
void UE::DiffWriter::FDiffOutputRecorder::RecordDiff(const TCHAR * SectionFilename,int64 LocalOffset,int64 DestAbsoluteOffset,uint8 SourceByte,uint8 DestByte,int64 DifferenceOffset,const TCHAR * LastDifferenceCallstackDataText,const FString & BeforePropertyVal,const FString & AfterPropertyVal,const FCallstacks::FCallstackData & DifferenceCallstackData)
```

AST с фрагментами · строки 770–806

```
775 Объявляет — FString DiffValues;
776 Если (BeforePropertyVal != AfterPropertyVal)
778   Записывает в DiffValues значение FString::Printf(TEXT("\r\n%sBefore: %s\r\n%sAfter:  %s"), IndentToken, *BeforePropertyVal, IndentToken, *AfterPropertyVal)
784 Объявляет — FString DebugDataStackText;
786 Объявляет — FString FullStackText = DifferenceCallstackData.Callstack.Get();
787 Объявляет — int32 DebugDataIndex = FullStackText.Find(ANSI_TO_TCHAR(DebugDataStackMarker), ESearchCase::CaseSensitive);
788 Если (DebugDataIndex > 0)
790   Записывает в DebugDataStackText значение FString::Printf(TEXT("\r\n%s"), IndentToken) + FullStackText.RightChop(DebugDataIndex + 2)
794 Вызывает MessageCallback(ELogVerbosity::Warning, FString::Printf( TEXT("%s: Difference at offset %lld (Combined/DiffBreak Offset: %" INT64_FMT "): OnDisk %d != %d InMemory.%s") TEXT("Difference occurs at index %lld within Serialize call at callstack:%s%s%s%s"), SectionFilename, LocalOffset, DestAbsoluteOffset, SourceByte, DestByte, NewLineToken, DifferenceOffset, NewLineToken, LastDifferenceCallstackDataText, *DiffValues, *DebugDataStackText ))
802 Если (DetailRecorder != nullptr)
804   Вызывает DetailRecorder->RecordDiff(LocalOffset, &DifferenceCallstackData)
```

<a id="sym-1122279"></a>

## UE::DiffWriter::FDiffOutputRecorder::ExtendPreviousDiff

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 808 · function

```
void UE::DiffWriter::FDiffOutputRecorder::ExtendPreviousDiff(int64 LocalOffset)
```

AST · строки 808–814

```
810 Если (DetailRecorder != nullptr)
812   Вызывает DetailRecorder->ExtendPreviousDiff(LocalOffset)
```

<a id="sym-1122280"></a>

## UE::DiffWriter::FDiffOutputRecorder::IncrementPreviousDiff

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 816 · function

```
void UE::DiffWriter::FDiffOutputRecorder::IncrementPreviousDiff()
```

AST · строки 816–822

```
818 Если (DetailRecorder != nullptr)
820   Вызывает DetailRecorder->IncrementPreviousDiff()
```

<a id="sym-1122281"></a>

## UE::DiffWriter::FDiffOutputRecorder::RecordDiffBytes

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 824 · function

```
void UE::DiffWriter::FDiffOutputRecorder::RecordDiffBytes(const TCHAR * SectionFilename,int32 BytesToLog,int64 LocalOffset,const FPackageData & SourcePackage,const FPackageData & DestPackage)
```

AST с фрагментами · строки 824–852

```
827 Вызывает MessageCallback(ELogVerbosity::Display, FString::Printf( TEXT("%s: Logging %d bytes around offset: %" INT64_FMT " (%016" INT64_X_FMT ") in the OnDisk package:"), SectionFilename, BytesToLog, LocalOffset, LocalOffset ))
832 Объявляет — TArray<FString> HexDumpLines = FCompressionUtil::HexDumpLines(SourcePackage.Data + SourcePackage.StartOffset, SourcePackage.Size - SourcePackage.StartOffset, LocalOffset - BytesToLog / 2, LocalOffset + BytesToLog / 2);
835 Перебор — for (FString& Line : HexDumpLines)
837   Вызывает MessageCallback(ELogVerbosity::Display, Line)
840 Вызывает MessageCallback(ELogVerbosity::Display, FString::Printf( TEXT("%s: Logging %d bytes around offset: %" INT64_FMT " (%016" INT64_X_FMT ") in the InMemory package:"), SectionFilename, BytesToLog, LocalOffset, LocalOffset ))
844 Записывает в HexDumpLines значение FCompressionUtil::HexDumpLines(DestPackage.Data + DestPackage.StartOffset, DestPackage.Size - DestPackage.StartOffset, LocalOffset - BytesToLog / 2, LocalOffset + BytesToLog / 2)
847 Перебор — for (FString& Line : HexDumpLines)
849   Вызывает MessageCallback(ELogVerbosity::Display, Line)
```

<a id="sym-1122282"></a>

## UE::DiffWriter::FDiffOutputRecorder::RecordUnreportedDiffs

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 854 · function

```
void UE::DiffWriter::FDiffOutputRecorder::RecordUnreportedDiffs(const TCHAR * SectionFilename,int32 NumUnreportedDiffs,int32 FirstUnreportedDiffIndex)
```

AST · строки 854–865

```
857 Вызывает MessageCallback(ELogVerbosity::Warning, FString::Printf( TEXT("%s: %d difference(s) not logged (first at offset: %d)."), SectionFilename,NumUnreportedDiffs, FirstUnreportedDiffIndex))
861 Если (DetailRecorder != nullptr)
863   Вызывает DetailRecorder->RecordUnreportedDiffs(NumUnreportedDiffs)
```

<a id="sym-1122283"></a>

## UE::DiffWriter::FDiffOutputRecorder::RecordDeterminismDiagnostics

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 867 · function

```
void UE::DiffWriter::FDiffOutputRecorder::RecordDeterminismDiagnostics(const FString & DeterminismLines)
```

AST · строки 867–878

```
869 Если (!DeterminismLines.IsEmpty())
871   Если (DetailRecorder != nullptr)
873     Вызывает DetailRecorder->RecordDetermismDiagnostics(*DeterminismLines)
876   Вызывает MessageCallback(ELogVerbosity::Display, FString(TEXT("DeterminismHelper Diagnostics:\n") + DeterminismLines))
```

<a id="sym-1122284"></a>

## UE::DiffWriter::FDiffOutputRecorder::RecordNewPackage

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 880 · function

```
void UE::DiffWriter::FDiffOutputRecorder::RecordNewPackage(const TCHAR * Filename)
```

AST · строки 880–883

```
882 Вызывает MessageCallback(ELogVerbosity::Warning, FString::Printf(TEXT("New package: %s"), Filename))
```

<a id="sym-1122285"></a>

## UE::DiffWriter::FDiffOutputRecorder::BeginPackage

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 885 · function

```
void UE::DiffWriter::FDiffOutputRecorder::BeginPackage(const TCHAR * Filename,const TCHAR * Classname)
```

AST · строки 885–894

```
887 Вызывает MessageCallback(ELogVerbosity::Display, FString::Printf(TEXT("Comparing: %s"), Filename))
888 Вызывает MessageCallback(ELogVerbosity::Warning, FString::Printf(TEXT("Asset class: %s"), Classname))
890 Если (DetailRecorder != nullptr)
892   Вызывает DetailRecorder->BeginPackage()
```

<a id="sym-1122286"></a>

## UE::DiffWriter::FDiffOutputRecorder::BeginSection

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 895 · function

```
void UE::DiffWriter::FDiffOutputRecorder::BeginSection(const TCHAR * SectionFilename,EDiffWriterSectionType SectionType,const FPackageData & SourceSection,const FPackageData & DestSection)
```

AST · строки 895–902

```
898 Если (DetailRecorder != nullptr)
900   Вызывает DetailRecorder->BeginSection(SectionFilename, SectionType, SourceSection, DestSection)
```

<a id="sym-1122287"></a>

## UE::DiffWriter::FDiffOutputRecorder::EndSection

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 903 · function

```
void UE::DiffWriter::FDiffOutputRecorder::EndSection()
```

AST · строки 903–909

```
905 Если (DetailRecorder != nullptr)
907   Вызывает DetailRecorder->EndSection()
```

<a id="sym-1122288"></a>

## UE::DiffWriter::FDiffOutputRecorder::EndPackage

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 910 · function

```
void UE::DiffWriter::FDiffOutputRecorder::EndPackage(const TCHAR * Filename,const FPackageData & SourcePackage,const FPackageData & DestPackage,const TCHAR * ClassName)
```

AST · строки 910–917

```
913 Если (DetailRecorder != nullptr)
915   Вызывает DetailRecorder->EndPackage(Filename, SourcePackage, DestPackage, ClassName)
```

<a id="sym-1122289"></a>

## UE::DiffWriter::FDiffOutputRecorder::GetMessageCallback

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 921 · function

```
const FMessageCallback & UE::DiffWriter::FDiffOutputRecorder::GetMessageCallback() const
```

Границы Ctags · строки 921–924

```
923 Возвращает MessageCallback
```

<a id="sym-1122290"></a>

## UE::DiffWriter::FDiffOutputRecorder::GetDetailRecorder

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 926 · function

```
IDetailRecorder * UE::DiffWriter::FDiffOutputRecorder::GetDetailRecorder() const
```

AST · строки 926–929

```
928 Возвращает DetailRecorder
```

<a id="sym-1122291"></a>

## UE::DiffWriter::FAccumulator::FAccumulator

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 934 · function

```
UE::DiffWriter::FAccumulator::FAccumulator(FAccumulatorGlobals & InGlobals,UObject * InAsset,FName InPackageName,int32 InMaxDiffsToLog,bool bInIgnoreHeaderDiffs,TSharedPtr<FDiffOutputRecorder> InDiffOutputRecorder,EPackageHeaderFormat InPackageHeaderFormat)
```

AST · строки 934–948

```
937 Инициализирует — : LinkerCallstacks() , ExportsCallstacks() , Globals(InGlobals) , DiffOutputRecorder(InDiffOutputRecorder) , PackageName(InPackageName) , Asset(InAsset) , MaxDiffsToLog(InMaxDiffsToLog) , PackageHeaderFormat(InPackageHeaderFormat) , bIgnoreHeaderDiffs(bInIgnoreHeaderDiffs)
947 Вызывает GBreakAtOffsetSettings.Initialize()
```

<a id="sym-1122292"></a>

## UE::DiffWriter::FAccumulator::~FAccumulator

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 950 · function

```
UE::DiffWriter::FAccumulator::~FAccumulator()
```

AST · строки 950–952

```
951 Пустое тело функции.
```

<a id="sym-1122293"></a>

## UE::DiffWriter::FAccumulator::SetHeaderSize

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 954 · function

```
void UE::DiffWriter::FAccumulator::SetHeaderSize(int64 InHeaderSize)
```

Выполняет присваивание HeaderSize из InHeaderSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 954–957

```
956 Записывает в HeaderSize значение InHeaderSize
```

<a id="sym-1122294"></a>

## UE::DiffWriter::FAccumulator::SetDeterminismManager

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 959 · function

```
void UE::DiffWriter::FAccumulator::SetDeterminismManager(UE::Cook::FDeterminismManager & InDeterminismManager)
```

AST · строки 959–962

```
961 Записывает в DeterminismManager значение &InDeterminismManager
```

<a id="sym-1122295"></a>

## UE::DiffWriter::FAccumulator::GetAssetClass

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 964 · function

```
FName UE::DiffWriter::FAccumulator::GetAssetClass() const
```

AST · строки 964–967

```
966 Возвращает Asset != nullptr ? Asset->GetClass()->GetFName() : NAME_None
```

<a id="sym-1122296"></a>

## UE::DiffWriter::FAccumulator::IsWriterUsingPostSaveTransforms

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 969 · function

```
bool UE::DiffWriter::FAccumulator::IsWriterUsingPostSaveTransforms() const
```

Результат определяет оператор != для левого операнда PackageHeaderFormat и правого операнда EPackageHeaderFormat::PackageFileSummary.

AST · строки 969–972

```
971 Возвращает PackageHeaderFormat != EPackageHeaderFormat::PackageFileSummary
```

<a id="sym-1122297"></a>

## UE::DiffWriter::FAccumulator::OnFirstSaveComplete

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 974 · function

```
void UE::DiffWriter::FAccumulator::OnFirstSaveComplete(FStringView LooseFilePath,int64 InHeaderSize,int64 InPreTransformHeaderSize,ICookedPackageWriter::FPreviousCookedBytesData && InPreviousPackageData)
```

AST · строки 974–1015

```
977 Записывает в Filename значение LooseFilePath
978 Записывает в HeaderSize значение InHeaderSize
979 Записывает в PreTransformHeaderSize значение InPreTransformHeaderSize
980 Записывает в PreviousPackageData значение MoveTemp(InPreviousPackageData)
982 Если (IsWriterUsingPostSaveTransforms())
985   Вызывает LinkerCallstacks.RemoveRange(0, PreTransformHeaderSize)
987 Вызывает LinkerCallstacks.Append(ExportsCallstacks, HeaderSize)
988 Вызывает ExportsCallstacks.Reset()
990 Вызывает GenerateDiffMap()
991 Если (HasDifferences())
994   Вызывает check(LinkerArchive)
995   Вызывает FirstSaveLinkerData.Empty(LinkerArchive->TotalSize())
996   Вызывает FirstSaveLinkerData.Append(LinkerArchive->GetData(), LinkerArchive->TotalSize())
999 Вызывает LinkerCallstacks.Reset()
1000 Записывает в bFirstSaveComplete значение true
1003 Если (IsWriterUsingPostSaveTransforms() && GBreakAtOffsetSettings.MatchesFilename(Filename) && GBreakAtOffsetSettings.OffsetToBreakOn < HeaderSize)
1013   Вызывает UE_DEBUG_BREAK()
```

<a id="sym-1122298"></a>

## UE::DiffWriter::FAccumulator::OnSecondSaveComplete

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1017 · function

```
void UE::DiffWriter::FAccumulator::OnSecondSaveComplete(int64 InHeaderSize)
```

AST · строки 1017–1062

```
1019 Вызывает Globals.Initialize(PackageHeaderFormat)
1021 Вызывает check(bFirstSaveComplete)
1022 Если (HeaderSize != InHeaderSize)
1024   Вызывает check(bFirstSaveComplete)
1025   Вызывает check(FirstSaveLinkerData.Num() >= HeaderSize)
1026   Вызывает check(LinkerArchive && LinkerArchive->TotalSize() >= InHeaderSize)
1028   Объявляет — FPackageData FirstSaveHeaderSegment{ FirstSaveLinkerData.GetData(), HeaderSize};
1029   Объявляет — FPackageData SecondSaveHeaderSegment{ LinkerArchive->GetData(), InHeaderSize };
1030   Объявляет — int32 NumHeaderDiffMessages = 0;
1031   Объявляет — FMessageCallback HeaderMessageCallback = [&NumHeaderDiffMessages, this](ELogVerbosity::Type Verbosity, FStringView Message) { DiffOutputRecorder->GetMessageCallback()(Verbosity, Message); ++NumHeaderDiffMessages; };
1038   Объявляет — TSharedRef<FDiffOutputRecorder> HeaderDiffOutputRecorder = MakeShared<FDiffOutputRecorder>( MoveTemp(HeaderMessageCallback), nullptr);
1041   Вызывает HeaderDiffOutputRecorder->RecordHeaderSizeMismatch(*this->Filename, HeaderSize, InHeaderSize)
1043   Объявляет — FPackageHeaderData FirstSaveHeader(TEXT("source"), false /* bReadFromPackageStore */, Filename, FirstSaveHeaderSegment, PackageHeaderFormat, Globals, HeaderDiffOutputRecorder);
1045   Объявляет — FPackageHeaderData SecondSaveHeader(TEXT("dest"), false /* bReadFromPackageStore */, Filename, SecondSaveHeaderSegment, PackageHeaderFormat, Globals, HeaderDiffOutputRecorder);
1048   Вызывает DumpPackageHeaderDiffs(FirstSaveHeader, SecondSaveHeader, MaxDiffsToLog)
1049   Если (NumHeaderDiffMessages == 0)
1051     Вызывает HeaderDiffOutputRecorder->RecordUndiagnosedHeaderDifference(*Filename)
1055 Если (IsWriterUsingPostSaveTransforms())
1058   Вызывает LinkerCallstacks.RemoveRange(0, PreTransformHeaderSize)
1060 Вызывает LinkerCallstacks.Append(ExportsCallstacks, HeaderSize)
1061 Вызывает ExportsCallstacks.Reset()
```

<a id="sym-1122299"></a>

## UE::DiffWriter::FAccumulator::OnSecondSaveComplete::__anonad7d25ff0302

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1032 · function

```
UE::DiffWriter::FAccumulator::OnSecondSaveComplete::__anonad7d25ff0302(ELogVerbosity::Type Verbosity, FStringView Message)
```

Лямбда AST · строки 1032–1035

```
1031 Захват лямбды — [&NumHeaderDiffMessages, this]
1033 Вызывает DiffOutputRecorder->GetMessageCallback()(Verbosity, Message)
1034 Операция — ++NumHeaderDiffMessages
```

<a id="sym-1122300"></a>

## UE::DiffWriter::FAccumulator::HasDifferences

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1064 · function

```
bool UE::DiffWriter::FAccumulator::HasDifferences() const
```

AST · строки 1064–1067

```
1066 Возвращает bHasDifferences
```

<a id="sym-1122301"></a>

## UE::DiffWriter::FDiffArchive::FDiffArchive

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1069 · function

```
UE::DiffWriter::FDiffArchive::FDiffArchive(FAccumulator & InAccumulator)
```

AST · строки 1069–1073

```
1070 Инициализирует — : Accumulator(&InAccumulator)
1072 Вызывает SetIsPersistent(true /* bIsPersistent */)
```

<a id="sym-1122302"></a>

## UE::DiffWriter::FDiffArchive::GetArchiveName

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1075 · function

```
FString UE::DiffWriter::FDiffArchive::GetArchiveName() const
```

AST · строки 1075–1078

```
1077 Возвращает Accumulator->Filename
```

<a id="sym-1122303"></a>

## UE::DiffWriter::FDiffArchive::PushDebugDataString

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1080 · function

```
void UE::DiffWriter::FDiffArchive::PushDebugDataString(const FName & DebugData)
```

Передаёт управление DebugDataStack.Push с аргументами DebugData. Сам вызов записан как отдельная инструкция.

AST · строки 1080–1083

```
1082 Вызывает DebugDataStack.Push(DebugData)
```

<a id="sym-1122304"></a>

## UE::DiffWriter::FDiffArchive::PopDebugDataString

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1085 · function

```
void UE::DiffWriter::FDiffArchive::PopDebugDataString()
```

Передаёт управление DebugDataStack.Pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1085–1088

```
1087 Вызывает DebugDataStack.Pop()
```

<a id="sym-1122305"></a>

## UE::DiffWriter::FDiffArchive::GetDebugDataStack

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1090 · function

```
TArray<FName> & UE::DiffWriter::FDiffArchive::GetDebugDataStack()
```

Границы Ctags · строки 1090–1093

```
1092 Возвращает DebugDataStack
```

<a id="sym-1122306"></a>

## UE::DiffWriter::FDiffArchiveForLinker::FDiffArchiveForLinker

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1095 · function

```
UE::DiffWriter::FDiffArchiveForLinker::FDiffArchiveForLinker(FAccumulator & InAccumulator)
```

AST · строки 1095–1102

```
1096 Инициализирует — : FDiffArchive(InAccumulator)
1100 Вызывает check(!Accumulator->LinkerArchive)
1101 Записывает в Accumulator->LinkerArchive значение this
```

<a id="sym-1122307"></a>

## UE::DiffWriter::FDiffArchiveForLinker::~FDiffArchiveForLinker

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1104 · function

```
UE::DiffWriter::FDiffArchiveForLinker::~FDiffArchiveForLinker()
```

AST с фрагментами · строки 1104–1108

```
1106 Вызывает check(Accumulator->LinkerArchive == this)
1107 Записывает в Accumulator->LinkerArchive значение nullptr
```

<a id="sym-1122308"></a>

## UE::DiffWriter::FDiffArchiveForLinker::Serialize

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1110 · function

```
void UE::DiffWriter::FDiffArchiveForLinker::Serialize(void * InData,int64 Num)
```

AST · строки 1110–1117

```
1112 Объявляет — int32 StackIgnoreCount = 1;
1113 Объявляет — int64 CurrentOffset = Tell();
1114 Вызывает Accumulator->LinkerCallstacks.RecordSerialize(EOffsetFrame::Linker, CurrentOffset, Num, *Accumulator, *this, StackIgnoreCount)
1116 Вызывает FDiffArchive::Serialize(InData, Num)
```

<a id="sym-1122309"></a>

## UE::DiffWriter::FDiffArchiveForExports::FDiffArchiveForExports

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1119 · function

```
UE::DiffWriter::FDiffArchiveForExports::FDiffArchiveForExports(FAccumulator & InAccumulator)
```

AST · строки 1119–1126

```
1120 Инициализирует — : FDiffArchive(InAccumulator)
1124 Вызывает check(!Accumulator->ExportsArchive)
1125 Записывает в Accumulator->ExportsArchive значение this
```

<a id="sym-1122310"></a>

## UE::DiffWriter::FDiffArchiveForExports::~FDiffArchiveForExports

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1128 · function

```
UE::DiffWriter::FDiffArchiveForExports::~FDiffArchiveForExports()
```

AST · строки 1128–1132

```
1130 Вызывает check(Accumulator->ExportsArchive == this)
1131 Записывает в Accumulator->ExportsArchive значение nullptr
```

<a id="sym-1122311"></a>

## UE::DiffWriter::FDiffArchiveForExports::Serialize

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1134 · function

```
void UE::DiffWriter::FDiffArchiveForExports::Serialize(void * InData,int64 Num)
```

AST · строки 1134–1141

```
1136 Объявляет — int32 StackIgnoreCount = 1;
1137 Объявляет — int64 CurrentOffset = Tell();
1138 Вызывает Accumulator->ExportsCallstacks.RecordSerialize(EOffsetFrame::Exports, CurrentOffset, Num, *Accumulator, *this, StackIgnoreCount)
1140 Вызывает FDiffArchive::Serialize(InData, Num)
```

<a id="sym-1122312"></a>

## UE::DiffWriter::ShouldDumpPropertyValueState

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1143 · function

```
bool UE::DiffWriter::ShouldDumpPropertyValueState(FProperty * Prop)
```

AST · строки 1143–1183

```
1145 Если (Prop->IsA<FNumericProperty>() || Prop->IsA<FStrProperty>() || Prop->IsA<FBoolProperty>() || Prop->IsA<FNameProperty>())
1150   Возвращает true
1153 Если (FArrayProperty* ArrayProp = CastField<FArrayProperty>(Prop))
1155   Возвращает ShouldDumpPropertyValueState(ArrayProp->Inner)
1158 Если (FMapProperty* MapProp = CastField<FMapProperty>(Prop))
1160   Возвращает ShouldDumpPropertyValueState(MapProp->KeyProp) && ShouldDumpPropertyValueState(MapProp->ValueProp)
1163 Если (FSetProperty* SetProp = CastField<FSetProperty>(Prop))
1165   Возвращает ShouldDumpPropertyValueState(SetProp->ElementProp)
1168 Если (FStructProperty* StructProp = CastField<FStructProperty>(Prop))
1170   Если (StructProp->Struct == TBaseStructure<FVector>::Get() || StructProp->Struct == TBaseStructure<FGuid>::Get())
1173     Возвращает true
1177 Если (FOptionalProperty* OptionalProp = CastField<FOptionalProperty>(Prop))
1179   Возвращает ShouldDumpPropertyValueState(OptionalProp->GetValueProperty())
1182 Возвращает false
```

<a id="sym-1122313"></a>

## UE::DiffWriter::FAccumulator::CompareWithPreviousForSection

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1185 · function

```
void UE::DiffWriter::FAccumulator::CompareWithPreviousForSection(const FPackageData & SourcePackage,const FPackageData & DestPackage,FPackageHeaderData & SourceHeader,FPackageHeaderData & DestHeader,const TCHAR * CallstackCutoffText,int32 & InOutDiffsLogged,TMap<FName,FArchiveDiffStats> & OutStats,const FString & SectionFilename)
```

AST · строки 1185–1427

```
1190 Объявляет — FCallstacks& Callstacks = this->LinkerCallstacks;
1191 Объявляет — const int64 SourceSize = SourcePackage.Size - SourcePackage.StartOffset;
1192 Объявляет — const int64 DestSize = DestPackage.Size - DestPackage.StartOffset;
1193 Объявляет — const int64 SizeToCompare = FMath::Min(SourceSize, DestSize);
1194 Объявляет — const FName AssetClass = GetAssetClass();
1196 Объявляет — FString LastDifferenceCallstackDataText;
1197 Объявляет — int32 LastDifferenceCallstackOffsetIndex = -1;
1198 Объявляет — int64 NumDiffsLocal = 0;
1199 Объявляет — int64 NumDiffsForLogStatLocal = 0;
1200 Объявляет — int64 NumDiffsLoggedLocal = 0;
1201 Объявляет — int64 FirstUnreportedDiffIndex = -1;
1212 Объявляет — int64 DestAbsoluteEndOffsetForActiveDiff = -1;
1219 Объявляет — int64 ActiveDiffLocalOffset = -1;
1226 Объявляет — int64 DestAbsoluteEndOffsetForDuplicateDiff = -1;
1228 Цикл — for (int64 LocalOffset = 0; LocalOffset < SizeToCompare; ++LocalOffset)
1230   Объявляет — const int64 SourceAbsoluteOffset = LocalOffset + SourcePackage.StartOffset;
1231   Объявляет — const int64 DestAbsoluteOffset = LocalOffset + DestPackage.StartOffset;
1232   Если (DestAbsoluteEndOffsetForActiveDiff != -1 && DestAbsoluteOffset > DestAbsoluteEndOffsetForActiveDiff)
1234     Вызывает DiffOutputRecorder->ExtendPreviousDiff(ActiveDiffLocalOffset)
1235     Записывает в DestAbsoluteEndOffsetForActiveDiff значение -1
1236     Записывает в ActiveDiffLocalOffset значение -1
1238   Если (DestAbsoluteEndOffsetForDuplicateDiff != -1 && DestAbsoluteOffset > DestAbsoluteEndOffsetForDuplicateDiff)
1240     Вызывает DiffOutputRecorder->IncrementPreviousDiff()
1241     Записывает в DestAbsoluteEndOffsetForDuplicateDiff значение -1
1244   Объявляет — const uint8 SourceByte = SourcePackage.Data[SourceAbsoluteOffset];
1245   Объявляет — const uint8 DestByte = DestPackage .Data[DestAbsoluteOffset];
1246   Если (SourceByte == DestByte)
1248     Переходит к следующей итерации — continue;
1250   Записывает в ActiveDiffLocalOffset значение LocalOffset
1252   Объявляет — constexpr int BytesToLog = 128;
1253   Объявляет — int64 DestAbsoluteEndOffset = -1;
1254   Объявляет — int32 DifferenceCallstackOffsetIndex = Callstacks.GetCallstackIndexAtOffset(DestAbsoluteOffset, LastDifferenceCallstackOffsetIndex < 0 ? 0 : LastDifferenceCallstackOffsetIndex, &DestAbsoluteEndOffset);
1259   Если (NumDiffsLocal > 0 && DifferenceCallstackOffsetIndex == LastDifferenceCallstackOffsetIndex)
1262     Переходит к следующей итерации — continue;
1266   Объявляет — const FCallstacks::FCallstackAtOffset* CallstackAtOffsetPtr = nullptr;
1267   Объявляет — const FCallstacks::FCallstackData* DifferenceCallstackDataPtr = nullptr;
1268   Объявляет — FString DifferenceCallstackDataText;
1269   Объявляет — bool bCallstackSuppressLogging = false;
1270   Если (DifferenceCallstackOffsetIndex >= 0)
1272     Записывает в CallstackAtOffsetPtr значение &Callstacks.GetCallstack(DifferenceCallstackOffsetIndex)
1273     Записывает в bCallstackSuppressLogging значение CallstackAtOffsetPtr->bSuppressLogging
1275     Записывает в DifferenceCallstackDataPtr значение Callstacks.GetCallstackData(*CallstackAtOffsetPtr).GetReference()
1276     Записывает в DifferenceCallstackDataText значение DifferenceCallstackDataPtr->ToString(CallstackCutoffText)
1277     Если (NumDiffsLocal > 0 && LastDifferenceCallstackDataText.Compare(DifferenceCallstackDataText, ESearchCase::CaseSensitive) == 0)
1280       Записывает в DestAbsoluteEndOffsetForDuplicateDiff значение DestAbsoluteEndOffset
1281       Переходит к следующей итерации — continue;
1286   Операция — OutStats.FindOrAdd(AssetClass).NumDiffs++
1287   Операция — NumDiffsLocal++
1289   Записывает в LastDifferenceCallstackOffsetIndex значение DifferenceCallstackOffsetIndex
1290   Записывает в LastDifferenceCallstackDataText значение MoveTemp(DifferenceCallstackDataText)
1293   Если (bCallstackSuppressLogging)
1295     Завершает вызов без значения
1298   Объявляет — bool bIsHeaderDiff = DestAbsoluteOffset < HeaderSize;
1299   Если (bIgnoreHeaderDiffs && bIsHeaderDiff)
1301     Переходит к следующей итерации — continue;
1306   Операция — NumDiffsForLogStatLocal++
1309   Если (bCallstackSuppressLogging || (MaxDiffsToLog >= 0 && InOutDiffsLogged >= MaxDiffsToLog))
1311     Если (FirstUnreportedDiffIndex == -1)
1313       Записывает в FirstUnreportedDiffIndex значение LocalOffset
1315     Переходит к следующей итерации — continue;
1319   Операция — InOutDiffsLogged++
1320   Операция — NumDiffsLoggedLocal++
1322   Если (DifferenceCallstackOffsetIndex < 0)
1324     Объявляет — const bool bHasOptimizedHeader = (IsWriterUsingPostSaveTransforms() && DestAbsoluteOffset < HeaderSize);
1325     Вызывает DiffOutputRecorder->RecordDiff(*SectionFilename, LocalOffset, DestAbsoluteOffset, SourceByte, DestByte, bHasOptimizedHeader)
1327   Иначе
1329     Вызывает check(CallstackAtOffsetPtr && DifferenceCallstackDataPtr)
1330     Объявляет — const FCallstacks::FCallstackAtOffset& CallstackAtOffset = *CallstackAtOffsetPtr;
1331     Объявляет — const FCallstacks::FCallstackData& DifferenceCallstackData = *DifferenceCallstackDataPtr;
1332     Если (DeterminismManager)
1334       Вызывает DeterminismManager->RecordExportModified(DifferenceCallstackData.GetObjectName())
1337     Объявляет — FString BeforePropertyVal;
1338     Объявляет — FString AfterPropertyVal;
1339     Объявляет — FProperty* SerProp = DifferenceCallstackData.SerializedProp;
1340     Если (SerProp && !bIsHeaderDiff)
1349       Если ((SourceSize == DestSize) && (InOutDiffsLogged < 2) && ShouldDumpPropertyValueState(SerProp))
1352         Объявляет — int64 OffsetX = DestAbsoluteOffset;
1353         Цикл — for (;;)
1355           Если (OffsetX == 0)
1357             Выходит из ближайшего цикла или switch — break;
1360           Объявляет — const int32 CallstackIndex = Callstacks.GetCallstackIndexAtOffset(OffsetX - 1, 0);
1361           Если (CallstackIndex < 0)
1363             Выходит из ближайшего цикла или switch — break;
1365           Объявляет — const FCallstacks::FCallstackAtOffset& PreviousCallstack = Callstacks.GetCallstack(CallstackIndex);
1366           Объявляет — const FCallstacks::FCallstackData& PreviousCallstackData = *Callstacks.GetCallstackData(PreviousCallstack);
1367           Если (PreviousCallstackData.SerializedProp != SerProp)
1369             Выходит из ближайшего цикла или switch — break;
1372           Операция — --OffsetX
1375         Объявляет — FPropertyTempVal SourceVal(SerProp);
1376         Объявляет — FPropertyTempVal DestVal(SerProp);
1378         Объявляет — FStaticMemoryReader SourceReader(&SourcePackage.Data[SourceAbsoluteOffset - (DestAbsoluteOffset - OffsetX)], SourcePackage.Size - SourceAbsoluteOffset);
1379         Объявляет — FStaticMemoryReader DestReader(&DestPackage.Data[OffsetX], DestPackage.Size - DestAbsoluteOffset);
1380         Вызывает SourceHeader.Initialize()
1381         Вызывает DestHeader.Initialize()
1382         Объявляет — FPackageHeaderDataProxyArchive SourceAr(SourceHeader, SourceReader);
1383         Объявляет — FPackageHeaderDataProxyArchive DestAr(DestHeader, DestReader);
1385         Вызывает SourceVal.Serialize(SourceAr)
1386         Вызывает DestVal.Serialize(DestAr)
1388         Если (!SourceReader.IsError() && !DestReader.IsError())
1390           Вызывает SourceVal.ExportText(BeforePropertyVal)
1391           Вызывает DestVal.ExportText(AfterPropertyVal)
1396     Вызывает DiffOutputRecorder->RecordDiff(*SectionFilename, LocalOffset, DestAbsoluteOffset, SourceByte, DestByte, DestAbsoluteOffset - CallstackAtOffset.SerializeCallOffset, *LastDifferenceCallstackDataText, BeforePropertyVal, AfterPropertyVal, DifferenceCallstackData)
1399     Записывает в DestAbsoluteEndOffsetForActiveDiff значение DestAbsoluteEndOffset
1402   Вызывает DiffOutputRecorder->RecordDiffBytes(*SectionFilename, BytesToLog, LocalOffset, SourcePackage, DestPackage)
1405 Если (DestAbsoluteEndOffsetForActiveDiff != -1)
1407   Вызывает DiffOutputRecorder->ExtendPreviousDiff(ActiveDiffLocalOffset)
1409 Если (DestAbsoluteEndOffsetForDuplicateDiff != -1)
1411   Вызывает DiffOutputRecorder->IncrementPreviousDiff()
1414 Если (SourceSize != DestSize)
1416   Вызывает DiffOutputRecorder->RecordSectionSizeMismatch(*SectionFilename, SourceSize, DestSize)
1417   Объявляет — int64 SizeDiff = DestPackage.Size - SourcePackage.Size;
1418   Обновляет OutStats.FindOrAdd(AssetClass).DiffSize операцией += с SizeDiff
1419   Операция — OutStats.FindOrAdd(AssetClass).NumDiffs++
1420   Операция — InOutDiffsLogged++
1423 Если (MaxDiffsToLog >= 0 && NumDiffsForLogStatLocal > NumDiffsLoggedLocal)
1425   Вызывает DiffOutputRecorder->RecordUnreportedDiffs(*SectionFilename, NumDiffsForLogStatLocal - NumDiffsLoggedLocal, FirstUnreportedDiffIndex)
```

<a id="sym-1122314"></a>

## UE::DiffWriter::FAccumulator::CompareWithPrevious

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1429 · function

```
void UE::DiffWriter::FAccumulator::CompareWithPrevious(const TCHAR * CallstackCutoffText,TMap<FName,FArchiveDiffStats> & OutStats)
```

AST · строки 1429–1603

```
1432 Вызывает check(LinkerArchive)
1434 Вызывает Globals.Initialize(PackageHeaderFormat)
1436 Объявляет — const FName AssetClass = GetAssetClass();
1437 Записывает в OutStats.FindOrAdd(AssetClass).NewFileTotalSize значение LinkerArchive->TotalSize()
1438 Если (PreviousPackageData.Size == 0)
1440   Вызывает DiffOutputRecorder->RecordNewPackage(*Filename)
1441   Записывает в OutStats.FindOrAdd(AssetClass).DiffSize значение OutStats.FindOrAdd(AssetClass).NewFileTotalSize
1442   Завершает вызов без значения
1445 Объявляет — FPackageData SourcePackage;
1446 Записывает в SourcePackage.Data значение PreviousPackageData.Data.Get()
1447 Записывает в SourcePackage.Size значение PreviousPackageData.Size
1448 Записывает в SourcePackage.HeaderSize значение PreviousPackageData.HeaderSize
1449 Записывает в SourcePackage.StartOffset значение PreviousPackageData.StartOffset
1451 Объявляет — FPackageData DestPackage;
1452 Записывает в DestPackage.Data значение LinkerArchive->GetData()
1453 Записывает в DestPackage.Size значение LinkerArchive->TotalSize()
1454 Записывает в DestPackage.HeaderSize значение HeaderSize
1455 Записывает в DestPackage.StartOffset значение 0
1457 Вызывает DiffOutputRecorder->BeginPackage(*Filename, *AssetClass.ToString())
1458 Если (DeterminismManager)
1460   Вызывает DeterminismManager->RecordPackageModified(Asset)
1463 Объявляет — int32 NumLoggedDiffs = 0;
1465 Объявляет — FPackageData SourceHeaderSegment = SourcePackage;
1466 Записывает в SourceHeaderSegment.Size значение SourcePackage.HeaderSize
1467 Записывает в SourceHeaderSegment.HeaderSize значение 0
1468 Записывает в SourceHeaderSegment.StartOffset значение 0
1470 Объявляет — FPackageData DestHeaderSegment = DestPackage;
1471 Записывает в DestHeaderSegment.Size значение HeaderSize
1472 Записывает в DestHeaderSegment.HeaderSize значение 0
1473 Записывает в DestHeaderSegment.StartOffset значение 0
1475 Объявляет — int32 NumHeaderDiffMessages = 0;
1476 Объявляет — FMessageCallback HeaderMessageCallback = [&NumHeaderDiffMessages, this](ELogVerbosity::Type Verbosity, FStringView Message) { DiffOutputRecorder->GetMessageCallback()(Verbosity, Message); ++NumHeaderDiffMessages; };
1481 Объявляет — TSharedRef<FDiffOutputRecorder> HeaderDiffOutputRecorder = MakeShared<FDiffOutputRecorder>( MoveTemp(HeaderMessageCallback), DiffOutputRecorder->GetDetailRecorder());
1484 Объявляет — FPackageHeaderData SourceHeader(TEXT("source"), true /* bReadFromPackageStore */, Filename, SourcePackage, PackageHeaderFormat, Globals, HeaderDiffOutputRecorder);
1486 Объявляет — FPackageHeaderData DestHeader(TEXT("dest"), false /* bReadFromPackageStore */, Filename, DestPackage, PackageHeaderFormat, Globals, HeaderDiffOutputRecorder);
1489 Вызывает DiffOutputRecorder->BeginSection(*Filename, EDiffWriterSectionType::Header, SourceHeaderSegment, DestHeaderSegment)
1490 Вызывает CompareWithPreviousForSection(SourceHeaderSegment, DestHeaderSegment, SourceHeader, DestHeader, CallstackCutoffText, NumLoggedDiffs, OutStats, Filename)
1492 Если (HeaderSize > 0 && OutStats.FindOrAdd(AssetClass).NumDiffs > 0)
1494   Вызывает DumpPackageHeaderDiffs(SourceHeader, DestHeader, MaxDiffsToLog)
1495   Если (NumHeaderDiffMessages == 0)
1497     Вызывает DiffOutputRecorder->RecordUndiagnosedHeaderDifference(*Filename)
1500 Вызывает DiffOutputRecorder->EndSection()
1503 Объявляет — FPackageData SourcePackageExports = SourcePackage;
1504 Записывает в SourcePackageExports.HeaderSize значение 0
1505 Записывает в SourcePackageExports.StartOffset значение PreviousPackageData.HeaderSize
1507 Объявляет — FPackageData DestPackageExports = DestPackage;
1508 Записывает в DestPackageExports.HeaderSize значение 0
1509 Записывает в DestPackageExports.StartOffset значение HeaderSize
1511 Объявляет — FString ExportsFilename;
1512 Если (DestPackage.HeaderSize > 0)
1514   Записывает в ExportsFilename значение FPaths::ChangeExtension(Filename, TEXT("uexp"))
1516 Иначе
1518   Записывает в ExportsFilename значение Filename
1522 Вызывает DiffOutputRecorder->BeginSection(*ExportsFilename, EDiffWriterSectionType::Exports, SourcePackageExports, DestPackageExports)
1523 Вызывает CompareWithPreviousForSection(SourcePackageExports, DestPackageExports, SourceHeader, DestHeader, CallstackCutoffText, NumLoggedDiffs, OutStats, ExportsFilename)
1525 Вызывает DiffOutputRecorder->EndSection()
1529 Если (DeterminismManager)
1531   Объявляет — FString DeterminismLines = DeterminismManager->GetCurrentPackageDiagnosticsAsText();
1532   Вызывает DiffOutputRecorder->RecordDeterminismDiagnostics(DeterminismLines)
1536 Объявляет — const FArchiveDiffStats& Stats = OutStats.FindOrAdd(AssetClass);
1537 Если (Stats.NumDiffs > 0)
1539   Объявляет — static struct FDiffOutputSettings { FString DiffOutputDir; FDiffOutputSettings() { FString Dir; if (!FParse::Value(FCommandLine::Get(), TEXT("diffoutputdir="), Dir)) { return; } FPaths::NormalizeDirectoryName(Dir); DiffOutputDir = MoveTemp(Dir) + TEXT("/"); } } DiffOutputSettings;
1557   Если (!DiffOutputSettings.DiffOutputDir.IsEmpty())
1559     Объявляет — FString OutputFilename = FPaths::ConvertRelativePathToFull(Filename);
1560     Объявляет — FString SavedDir = FPaths::ConvertRelativePathToFull(FPaths::ProjectSavedDir());
1561     Если (OutputFilename.StartsWith(SavedDir))
1563       Вызывает OutputFilename.ReplaceInline(*SavedDir, *DiffOutputSettings.DiffOutputDir)
1565       Объявляет — IFileManager& FileManager = IFileManager::Get();
1569       Объявляет — TUniquePtr<FArchive> DiffUAssetArchive(FileManager.CreateFileWriter( *FPaths::SetExtension(OutputFilename, TEXT(".before.") + FPaths::GetExtension(Filename))));
1571       Вызывает DiffUAssetArchive->Serialize(SourceHeaderSegment.Data + SourceHeaderSegment.StartOffset, SourceHeaderSegment.Size - SourceHeaderSegment.StartOffset)
1575       Объявляет — TUniquePtr<FArchive> DiffUExpArchive(FileManager.CreateFileWriter( *FPaths::SetExtension(OutputFilename, TEXT(".before.uexp"))));
1577       Вызывает DiffUExpArchive->Serialize(SourcePackageExports.Data + SourcePackageExports.StartOffset, SourcePackageExports.Size - SourcePackageExports.StartOffset)
1583       Объявляет — TUniquePtr<FArchive> DiffUAssetArchive(FileManager.CreateFileWriter( *FPaths::SetExtension(OutputFilename, TEXT(".after.") + FPaths::GetExtension(Filename))));
1585       Вызывает DiffUAssetArchive->Serialize(DestHeaderSegment.Data + DestHeaderSegment.StartOffset, DestHeaderSegment.Size - DestHeaderSegment.StartOffset)
1589       Объявляет — TUniquePtr<FArchive> DiffUExpArchive(FileManager.CreateFileWriter( *FPaths::SetExtension(OutputFilename, TEXT(".after.uexp"))));
1591       Вызывает DiffUExpArchive->Serialize(DestPackageExports.Data + DestPackageExports.StartOffset, DestPackageExports.Size - DestPackageExports.StartOffset)
1595     Иначе
1597       Вызывает DiffOutputRecorder->GetMessageCallback()(ELogVerbosity::Warning, FString::Printf(TEXT("Package '%s' doesn't seem to be writing to the Saved directory - skipping writing diff"), *OutputFilename))
1602 Вызывает DiffOutputRecorder->EndPackage(*Filename, SourcePackage, DestPackage, *AssetClass.ToString())
```

<a id="sym-1122315"></a>

## UE::DiffWriter::FAccumulator::CompareWithPrevious::__anonad7d25ff0402

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1477 · function

```
UE::DiffWriter::FAccumulator::CompareWithPrevious::__anonad7d25ff0402(ELogVerbosity::Type Verbosity, FStringView Message)
```

Лямбда AST · строки 1477–1480

```
1476 Захват лямбды — [&NumHeaderDiffMessages, this]
1478 Вызывает DiffOutputRecorder->GetMessageCallback()(Verbosity, Message)
1479 Операция — ++NumHeaderDiffMessages
```

<a id="sym-1122316"></a>

## UE::DiffWriter::FAccumulator::CompareWithPrevious::FDiffOutputSettings::FDiffOutputSettings

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1543 · function

```
UE::DiffWriter::FAccumulator::CompareWithPrevious::FDiffOutputSettings::FDiffOutputSettings()
```

AST · строки 1543–1553

```
1545 Объявляет — FString Dir;
1546 Если (!FParse::Value(FCommandLine::Get(), TEXT("diffoutputdir="), Dir))
1548   Завершает вызов без значения
1551 Вызывает FPaths::NormalizeDirectoryName(Dir)
1552 Записывает в DiffOutputDir значение MoveTemp(Dir) + TEXT("/")
```

<a id="sym-1122317"></a>

## UE::DiffWriter::FAccumulator::GenerateDiffMapForSection

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1605 · function

```
void UE::DiffWriter::FAccumulator::GenerateDiffMapForSection(const FPackageData & SourcePackage,const FPackageData & DestPackage,bool & bOutSectionIdentical)
```

AST · строки 1605–1669

```
1608 Объявляет — FCallstacks& Callstacks = this->LinkerCallstacks;
1609 Объявляет — bool bIdentical = true;
1610 Объявляет — int32 LastDifferenceCallstackOffsetIndex = -1;
1611 Объявляет — FCallstacks::FCallstackData* DifferenceCallstackData = nullptr;
1613 Объявляет — const int64 SourceSize = SourcePackage.Size - SourcePackage.StartOffset;
1614 Объявляет — const int64 DestSize = DestPackage.Size - DestPackage.StartOffset;
1615 Объявляет — const int64 SizeToCompare = FMath::Min(SourceSize, DestSize);
1617 Цикл — for (int64 LocalOffset = 0; LocalOffset < SizeToCompare; ++LocalOffset)
1619   Объявляет — const int64 SourceAbsoluteOffset = LocalOffset + SourcePackage.StartOffset;
1620   Объявляет — const int64 DestAbsoluteOffset = LocalOffset + DestPackage.StartOffset;
1621   Если (SourcePackage.Data[SourceAbsoluteOffset] != DestPackage.Data[DestAbsoluteOffset])
1623     Записывает в bIdentical значение false
1624     Если (DiffMap.Num() < MaxDiffsToLog)
1626       Объявляет — const int32 DifferenceCallstackOffsetIndex = Callstacks.GetCallstackIndexAtOffset(DestAbsoluteOffset, FMath::Max<int32>(LastDifferenceCallstackOffsetIndex, 0));
1627       Если (DifferenceCallstackOffsetIndex >= 0 && DifferenceCallstackOffsetIndex != LastDifferenceCallstackOffsetIndex)
1629         Объявляет — const FCallstacks::FCallstackAtOffset& CallstackAtOffset = Callstacks.GetCallstack(DifferenceCallstackOffsetIndex);
1630         Если (!CallstackAtOffset.bSuppressLogging)
1632           Вызывает DiffMap.Add(FDiffInfo(CallstackAtOffset.SerializeCallOffset, CallstackAtOffset.SerializeCallLength))
1636       Записывает в LastDifferenceCallstackOffsetIndex значение DifferenceCallstackOffsetIndex
1641 Если (SourceSize < DestSize)
1643   Записывает в bIdentical значение false
1646   Цикл — for (int32 OffsetIndex = LastDifferenceCallstackOffsetIndex + 1; OffsetIndex < Callstacks.Num() && DiffMap.Num() < MaxDiffsToLog; ++OffsetIndex)
1648     Объявляет — const FCallstacks::FCallstackAtOffset& CallstackAtOffset = Callstacks.GetCallstack(OffsetIndex);
1650     Если (CallstackAtOffset.Offset < DestPackage.Size)
1652       Если (!CallstackAtOffset.bSuppressLogging)
1654         Вызывает DiffMap.Add(FDiffInfo(CallstackAtOffset.SerializeCallOffset, CallstackAtOffset.SerializeCallLength))
1658     Иначе
1660       Выходит из ближайшего цикла или switch — break;
1664 Иначе
1664   Если (SourceSize > DestSize)
1666     Записывает в bIdentical значение false
1668 Записывает в bOutSectionIdentical значение bIdentical
```

<a id="sym-1122318"></a>

## UE::DiffWriter::FAccumulator::GenerateDiffMap

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1671 · function

```
void UE::DiffWriter::FAccumulator::GenerateDiffMap()
```

AST · строки 1671–1732

```
1673 Вызывает check(MaxDiffsToLog > 0)
1675 Вызывает check(LinkerArchive != nullptr)
1677 Записывает в bHasDifferences значение true
1678 Вызывает DiffMap.Reset()
1680 Объявляет — FPackageData SourcePackage;
1681 Записывает в SourcePackage.Data значение PreviousPackageData.Data.Get()
1682 Записывает в SourcePackage.Size значение PreviousPackageData.Size
1683 Записывает в SourcePackage.HeaderSize значение PreviousPackageData.HeaderSize
1684 Записывает в SourcePackage.StartOffset значение PreviousPackageData.StartOffset
1686 Объявляет — bool bIdentical = true;
1687 Объявляет — bool bHeaderIdentical = true;
1688 Объявляет — bool bExportsIdentical = true;
1690 Объявляет — FPackageData DestPackage;
1691 Записывает в DestPackage.Data значение LinkerArchive->GetData()
1692 Записывает в DestPackage.Size значение LinkerArchive->TotalSize()
1693 Записывает в DestPackage.HeaderSize значение HeaderSize
1694 Записывает в DestPackage.StartOffset значение 0
1697 Объявляет — FPackageData SourcePackageHeader = SourcePackage;
1698 Записывает в SourcePackageHeader.Size значение SourcePackage.HeaderSize
1699 Записывает в SourcePackageHeader.HeaderSize значение 0
1700 Записывает в SourcePackageHeader.StartOffset значение 0
1702 Объявляет — FPackageData DestPackageHeader = DestPackage;
1703 Записывает в DestPackageHeader.Size значение HeaderSize
1704 Записывает в DestPackageHeader.HeaderSize значение 0
1705 Записывает в DestPackageHeader.StartOffset значение 0
1707 Вызывает GenerateDiffMapForSection(SourcePackageHeader, DestPackageHeader, bHeaderIdentical)
1711 Объявляет — FPackageData SourcePackageExports = SourcePackage;
1712 Записывает в SourcePackageExports.HeaderSize значение 0
1713 Записывает в SourcePackageExports.StartOffset значение SourcePackage.HeaderSize
1715 Объявляет — FPackageData DestPackageExports = DestPackage;
1716 Записывает в DestPackageExports.HeaderSize значение 0
1717 Записывает в DestPackageExports.StartOffset значение HeaderSize
1719 Вызывает GenerateDiffMapForSection(SourcePackageExports, DestPackageExports, bExportsIdentical)
1722 Записывает в bIdentical значение bHeaderIdentical && bExportsIdentical
1723 Записывает в bHasDifferences значение !bIdentical
1724 Объявляет — static bool bForceDiff = []() { return FParse::Param(FCommandLine::Get(), TEXT("cookforcediff")); }();
1728 Если (bForceDiff)
1730   Записывает в bHasDifferences значение true
```

<a id="sym-1122319"></a>

## UE::DiffWriter::FAccumulator::GenerateDiffMap::__anonad7d25ff0502

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1725 · function

```
UE::DiffWriter::FAccumulator::GenerateDiffMap::__anonad7d25ff0502()
```

Лямбда AST · строки 1725–1727

```
1724 Захват лямбды — []
1726 Возвращает FParse::Param(FCommandLine::Get(), TEXT("cookforcediff"))
```

<a id="sym-1122320"></a>

## UE::DiffWriter::CreateLinkerForPackage

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1734 · function

```
FLinkerLoad * UE::DiffWriter::CreateLinkerForPackage(FUObjectSerializeContext * LoadContext,const FString & InPackageName,const FString & InFilename,const FPackageData & PackageData)
```

AST · строки 1734–1752

```
1737 Объявляет — UPackage* Package = FindObjectFast<UPackage>(nullptr, *InPackageName);
1738 Если (!Package)
1740   Записывает в Package значение CreatePackage(*InPackageName)
1743 Объявляет — FLargeMemoryReader* PackageReader = new FLargeMemoryReader(PackageData.Data, PackageData.Size, ELargeMemoryReaderFlags::None, *InPackageName);
1744 Объявляет — FLinkerLoad* Linker = FLinkerLoad::CreateLinker(LoadContext, Package, FPackagePath::FromLocalPath(InFilename), LOAD_NoVerify, PackageReader);
1746 Если (Linker && Package)
1748   Вызывает Package->SetPackageFlags(PKG_ForDiffing)
1751 Возвращает Linker
```

<a id="sym-1122321"></a>

## UE::DiffWriter::TTableItem::TTableItem

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1765 · function

```
UE::DiffWriter::TTableItem::TTableItem(FString && InKey,const T * InItem,int32 InIndex)
```

AST · строки 1765–1770

```
1766 Инициализирует — : Key(MoveTemp(InKey)) , Item(InItem) , Index(InIndex)
1769 Пустое тело функции.
```

<a id="sym-1122322"></a>

## UE::DiffWriter::GetTypeHash

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1772 · function

```
FORCENOINLINE uint32 UE::DiffWriter::GetTypeHash(const TTableItem & TableItem)
```

Возвращает результат GetTypeHash с аргументами TableItem.Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1772–1775

```
1774 Возвращает GetTypeHash(TableItem.Key)
```

<a id="sym-1122323"></a>

## UE::DiffWriter::operator ==

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1777 · function

```
FORCENOINLINE bool UE::DiffWriter::operator ==(const TTableItem & Lhs,const TTableItem & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.Key и правого операнда Rhs.Key.

AST · строки 1777–1780

```
1779 Возвращает Lhs.Key == Rhs.Key
```

<a id="sym-1122324"></a>

## UE::DiffWriter::Equal

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1783 · function

```
bool UE::DiffWriter::Equal(const TOptional<FZenPackageVersioningInfo> & SourceInfo,const TOptional<FZenPackageVersioningInfo> & DestInfo)
```

AST · строки 1783–1830

```
1785 Объявляет — TStringBuilder<256> Message;
1786 Если (SourceInfo.IsSet() != DestInfo.IsSet())
1788   Возвращает false
1790 Иначе
1790   Если (!SourceInfo.IsSet())
1792     Возвращает true
1794   Иначе
1796     Если (SourceInfo->ZenVersion != DestInfo->ZenVersion)
1798       Возвращает false
1800     Если (SourceInfo->PackageVersion != DestInfo->PackageVersion)
1802       Возвращает false
1804     Если (SourceInfo->LicenseeVersion != DestInfo->LicenseeVersion)
1806       Возвращает false
1808     Перебор — for (const FCustomVersion& SrcVersion : SourceInfo->CustomVersions.GetAllVersions())
1810       Объявляет — const FCustomVersion* DestVersion = DestInfo->CustomVersions.GetVersion(SrcVersion.Key);
1811       Если (!DestVersion)
1813         Возвращает false
1815       Иначе
1815         Если (SrcVersion.Version != DestVersion->Version)
1817           Возвращает false
1820     Перебор — for (const FCustomVersion& DestVersion : DestInfo->CustomVersions.GetAllVersions())
1822       Объявляет — const FCustomVersion* SrcVersion = SourceInfo->CustomVersions.GetVersion(DestVersion.Key);
1823       Если (!SrcVersion)
1825         Возвращает false
1828     Возвращает true
```

<a id="sym-1122325"></a>

## UE::DiffWriter::DumpDifferences

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1833 · function

```
void UE::DiffWriter::DumpDifferences(ContextProvider & SourceContext,const TCHAR * AssetFilename,const TOptional<FZenPackageVersioningInfo> & SourceInfo,const TOptional<FZenPackageVersioningInfo> & DestInfo)
```

AST · строки 1833–1898

```
1836 Объявляет — TStringBuilder<256> Message;
1837 Если (SourceInfo.IsSet() != DestInfo.IsSet())
1839   Операция — Message << NewLineToken << TEXT("VersioningInfo present in source package vs not present in dest package.")
1841 Иначе
1841   Если (SourceInfo.IsSet())
1843     Если (SourceInfo->ZenVersion != DestInfo->ZenVersion)
1845       Операция — Message << NewLineToken << IndentToken
1846       Вызывает Message.Appendf(TEXT("-ZenVersion: %u"), (uint32)SourceInfo->ZenVersion)
1847       Операция — Message << NewLineToken << IndentToken
1848       Вызывает Message.Appendf(TEXT("+ZenVersion: %u"), (uint32)DestInfo->ZenVersion)
1850     Если (SourceInfo->PackageVersion != DestInfo->PackageVersion)
1852       Операция — Message << NewLineToken << IndentToken
1853       Вызывает Message.Appendf(TEXT("-PackageVersion: %d"), (uint32)SourceInfo->PackageVersion.ToValue())
1854       Операция — Message << NewLineToken << IndentToken
1855       Вызывает Message.Appendf(TEXT("+PackageVersion: %d"), (uint32)DestInfo->PackageVersion.ToValue())
1857     Если (SourceInfo->LicenseeVersion != DestInfo->LicenseeVersion)
1859       Операция — Message << NewLineToken << IndentToken
1860       Вызывает Message.Appendf(TEXT("-LicenseeVersion: %d"), (uint32)SourceInfo->LicenseeVersion)
1861       Операция — Message << NewLineToken << IndentToken
1862       Вызывает Message.Appendf(TEXT("+LicenseeVersion: %d"), (uint32)DestInfo->LicenseeVersion)
1864     Перебор — for (const FCustomVersion& SrcVersion : SourceInfo->CustomVersions.GetAllVersions())
1866       Объявляет — const FCustomVersion* DestVersion = DestInfo->CustomVersions.GetVersion(SrcVersion.Key);
1867       Если (!DestVersion)
1869         Операция — Message << NewLineToken << IndentToken
1870         Вызывает Message.Appendf(TEXT("-CustomVersion: %s == %d"), *SrcVersion.Key.ToString(), SrcVersion.Version)
1872       Иначе
1872         Если (SrcVersion.Version != DestVersion->Version)
1874           Операция — Message << NewLineToken << IndentToken
1875           Вызывает Message.Appendf(TEXT("-CustomVersion: %s == %d"), *SrcVersion.Key.ToString(), SrcVersion.Version)
1876           Операция — Message << NewLineToken << IndentToken
1877           Вызывает Message.Appendf(TEXT("+CustomVersion: %s == %d"), *DestVersion->Key.ToString(), DestVersion->Version)
1880     Перебор — for (const FCustomVersion& DestVersion : DestInfo->CustomVersions.GetAllVersions())
1882       Объявляет — const FCustomVersion* SrcVersion = SourceInfo->CustomVersions.GetVersion(DestVersion.Key);
1883       Если (!SrcVersion)
1885         Операция — Message << NewLineToken << IndentToken
1886         Вызывает Message.Appendf(TEXT("+CustomVersion: %s == %d"), *DestVersion.Key.ToString(), DestVersion.Version)
1891 Если (Message.Len() == 0)
1893   Операция — Message << NewLineToken << IndentToken << TEXT("<Unknown Difference>")
1895 Вызывает SourceContext.LogMessage(ELogVerbosity::Warning, FString::Printf( TEXT("%s: VersioningInfo is different:%s"), AssetFilename, *Message))
```

<a id="sym-1122326"></a>

## UE::DiffWriter::DumpTableDifferences

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1902 · function

```
void UE::DiffWriter::DumpTableDifferences(ContextProvider & SourceContext,ContextProvider & DestContext,TConstArrayView<T> SourceTable,TConstArrayView<T> DestTable,const TCHAR * AssetFilename,const TCHAR * ItemName,const int32 MaxDiffsToLog)
```

AST · строки 1902–1981

```
1911 Объявляет — FString HumanReadableString;
1912 Объявляет — int32 LoggedDiffs = 0;
1913 Объявляет — int32 NumDiffs = 0;
1915 Объявляет — TSet<TTableItem<T>> SourceSet;
1916 Объявляет — TSet<TTableItem<T>> DestSet;
1918 Вызывает SourceSet.Reserve(SourceTable.Num())
1919 Вызывает DestSet.Reserve(DestTable.Num())
1921 Цикл — for (int32 Index = 0; Index < SourceTable.Num(); ++Index)
1923   Объявляет — const T& Item = SourceTable[Index];
1924   Вызывает SourceSet.Add(TTableItem<T>(SourceContext.GetTableKey(Item), &Item, Index))
1926 Цикл — for (int32 Index = 0; Index < DestTable.Num(); ++Index)
1928   Объявляет — const T& Item = DestTable[Index];
1929   Вызывает DestSet.Add(TTableItem<T>(DestContext.GetTableKey(Item), &Item, Index))
1933 Объявляет — TSet<TTableItem<T>> RemovedItems = SourceSet.Difference(DestSet);
1934 Объявляет — TSet<TTableItem<T>> AddedItems = DestSet.Difference(SourceSet);
1937 Перебор — for (const TTableItem<T>& ChangedSourceItem : SourceSet)
1939   Если (const TTableItem<T>* ChangedDestItem = DestSet.Find(ChangedSourceItem))
1941     Если (!SourceContext.CompareTableItem(DestContext, *ChangedSourceItem.Item, *ChangedDestItem->Item))
1944       Вызывает RemovedItems.Add(ChangedSourceItem)
1945       Вызывает AddedItems .Add(*ChangedDestItem)
1951 Вызывает RemovedItems.Sort([](const TTableItem<T>& Lhs, const TTableItem<T>& Rhs){ return Lhs.Index < Rhs.Index; })
1952 Вызывает AddedItems. Sort([](const TTableItem<T>& Lhs, const TTableItem<T>& Rhs){ return Lhs.Index < Rhs.Index; })
1955 Перебор — for (const TTableItem<T>& RemovedItem : RemovedItems)
1957   Обновляет HumanReadableString операцией += с IndentToken
1958   Обновляет HumanReadableString операцией += с FString::Printf(TEXT("-[%d] %s"), RemovedItem.Index, *SourceContext.ConvertItemToText(*RemovedItem.Item))
1959   Обновляет HumanReadableString операцией += с NewLineToken
1961 Перебор — for (const TTableItem<T>& AddedItem : AddedItems)
1963   Обновляет HumanReadableString операцией += с IndentToken
1964   Обновляет HumanReadableString операцией += с FString::Printf(TEXT("+[%d] %s"), AddedItem.Index, *DestContext.ConvertItemToText(*AddedItem.Item))
1965   Обновляет HumanReadableString операцией += с NewLineToken
1969 Записывает в NumDiffs значение RemovedItems.Num() + AddedItems.Num()
1970 Записывает в LoggedDiffs значение NumDiffs
1972 Если (NumDiffs > LoggedDiffs)
1974   Обновляет HumanReadableString операцией += с IndentToken
1975   Обновляет HumanReadableString операцией += с FString::Printf(TEXT("+ %d differences not logged."), (NumDiffs - LoggedDiffs))
1976   Обновляет HumanReadableString операцией += с NewLineToken
1979 Вызывает SourceContext.GetDiffOutputRecorder()->RecordTableDifferences(AssetFilename, ItemName, SourceTable.Num(), DestTable.Num(), *HumanReadableString)
```

<a id="sym-1122327"></a>

## UE::DiffWriter::DumpTableDifferences::__anonad7d25ff0602

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1951 · function

```
UE::DiffWriter::DumpTableDifferences::__anonad7d25ff0602(const TTableItem<T>& Lhs, const TTableItem<T>& Rhs)
```

Лямбда AST · строки 1951–1951

```
1951 Захват лямбды — []
1951 Возвращает Lhs.Index < Rhs.Index
```

<a id="sym-1122328"></a>

## UE::DiffWriter::DumpTableDifferences::__anonad7d25ff0702

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1952 · function

```
UE::DiffWriter::DumpTableDifferences::__anonad7d25ff0702(const TTableItem<T>& Lhs, const TTableItem<T>& Rhs)
```

Лямбда AST · строки 1952–1952

```
1952 Захват лямбды — []
1952 Возвращает Lhs.Index < Rhs.Index
```

<a id="sym-1122329"></a>

## UE::DiffWriter::DumpOrderedArrayDifferences

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 1983 · function

```
void UE::DiffWriter::DumpOrderedArrayDifferences(int32 SourceNum,int32 DestNum,TFunctionRef<bool (int32 Index)> IsElementsAtIndexEqual,TFunctionRef<FString (int32 Index)> ConvertSourceIndexToText,TFunctionRef<FString (int32 Index)> ConvertDestIndexToText,TFunctionRef<void (ELogVerbosity::Type,FString)> LogMessage,const TCHAR * AssetFilename,const TCHAR * ItemName,const int32 MaxDiffsToLog,UE::DiffWriter::FDiffOutputRecorder & DiffOutputRecorder)
```

AST · строки 1983–2049

```
1996 Объявляет — FString HumanReadableString;
1997 Объявляет — int32 LoggedDiffs = 0;
1998 Объявляет — int32 NumDiffs = 0;
2000 Объявляет — int32 MaxIndex = FMath::Max(SourceNum, DestNum);
2001 Цикл — for (int32 Index = 0; Index < MaxIndex; ++Index)
2003   Если (Index >= DestNum)
2005     Если (MaxDiffsToLog < 0 || NumDiffs < MaxDiffsToLog)
2007       Обновляет HumanReadableString операцией += с IndentToken
2008       Обновляет HumanReadableString операцией += с FString::Printf(TEXT("-[%d] %s"), Index, *ConvertSourceIndexToText(Index))
2009       Обновляет HumanReadableString операцией += с NewLineToken
2010       Операция — ++LoggedDiffs
2012     Операция — ++NumDiffs
2014   Иначе
2014     Если (Index >= SourceNum)
2016       Если (MaxDiffsToLog < 0 || NumDiffs < MaxDiffsToLog)
2018         Обновляет HumanReadableString операцией += с IndentToken
2019         Обновляет HumanReadableString операцией += с FString::Printf(TEXT("+[%d] %s"), Index, *ConvertDestIndexToText(Index))
2020         Обновляет HumanReadableString операцией += с NewLineToken
2021         Операция — ++LoggedDiffs
2023       Операция — ++NumDiffs
2025     Иначе
2025       Если (!IsElementsAtIndexEqual(Index))
2027         Если (MaxDiffsToLog < 0 || NumDiffs < MaxDiffsToLog)
2029           Обновляет HumanReadableString операцией += с IndentToken
2030           Обновляет HumanReadableString операцией += с FString::Printf(TEXT("-[%d] %s"), Index, *ConvertSourceIndexToText(Index))
2031           Обновляет HumanReadableString операцией += с NewLineToken
2032           Обновляет HumanReadableString операцией += с IndentToken
2033           Обновляет HumanReadableString операцией += с FString::Printf(TEXT("+[%d] %s"), Index, *ConvertDestIndexToText(Index))
2034           Обновляет HumanReadableString операцией += с NewLineToken
2035           Операция — ++LoggedDiffs
2037         Операция — ++NumDiffs
2041 Если (NumDiffs > LoggedDiffs)
2043   Обновляет HumanReadableString операцией += с IndentToken
2044   Обновляет HumanReadableString операцией += с FString::Printf(TEXT("+ %d differences not logged."), (NumDiffs - LoggedDiffs))
2045   Обновляет HumanReadableString операцией += с NewLineToken
2048 Вызывает DiffOutputRecorder.RecordTableDifferences(AssetFilename, ItemName, *HumanReadableString)
```

<a id="sym-1122330"></a>

## UE::DiffWriter::DumpPackageHeaderDiffs_LinkerLoad

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2051 · function

```
void UE::DiffWriter::DumpPackageHeaderDiffs_LinkerLoad(FPackageHeaderData & SourceHeaderData,FPackageHeaderData & DestHeaderData,const int32 MaxDiffsToLog)
```

AST · строки 2051–2084

```
2054 Вызывает SourceHeaderData.Initialize()
2055 Вызывает DestHeaderData.Initialize()
2056 Объявляет — const FString& AssetFilename = SourceHeaderData.GetAssetFilename();
2057 Объявляет — FLinkerLoad* SourceLinker = SourceHeaderData.GetLinker();
2058 Объявляет — FLinkerLoad* DestLinker = DestHeaderData.GetLinker();
2059 Если (!SourceLinker || !DestLinker)
2061   Завершает вызов без значения
2064 Объявляет — FDiffWriterLinkerLoadHeader SourceContext(SourceLinker, SourceHeaderData.GetDiffOutputRecorder());
2065 Объявляет — FDiffWriterLinkerLoadHeader DestContext(DestLinker, SourceHeaderData.GetDiffOutputRecorder());
2067 Если (SourceLinker->NameMap != DestLinker->NameMap)
2069   Вызывает DumpTableDifferences<FNameEntryId>(SourceContext, DestContext, SourceLinker->NameMap, DestLinker->NameMap, *AssetFilename, TEXT("NameMap"), MaxDiffsToLog)
2073 Если (!SourceContext.IsImportMapIdentical(DestContext))
2075   Вызывает DumpTableDifferences<FObjectImport>(SourceContext, DestContext, SourceLinker->ImportMap, DestLinker->ImportMap, *AssetFilename, TEXT("ImportMap"), MaxDiffsToLog)
2079 Если (!SourceContext.IsExportMapIdentical(DestContext))
2081   Вызывает DumpTableDifferences<FObjectExport>(SourceContext, DestContext, SourceLinker->ExportMap, DestLinker->ExportMap, *AssetFilename, TEXT("ExportMap"), MaxDiffsToLog)
```

<a id="sym-1122331"></a>

## UE::DiffWriter::DumpPackageHeaderDiffs_ZenPackage

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2086 · function

```
void UE::DiffWriter::DumpPackageHeaderDiffs_ZenPackage(FPackageHeaderData & SourceHeaderData,FPackageHeaderData & DestHeaderData,const int32 MaxDiffsToLog)
```

AST · строки 2086–2219

```
2089 Вызывает SourceHeaderData.Initialize()
2090 Вызывает DestHeaderData.Initialize()
2092 Объявляет — const FString& AssetFilename = SourceHeaderData.GetAssetFilename();
2093 Объявляет — FDiffWriterZenHeader& SourceHeader = SourceHeaderData.GetZenHeader();
2094 Объявляет — FDiffWriterZenHeader& DestHeader = DestHeaderData.GetZenHeader();
2095 Если (!SourceHeaderData.IsValid() || !DestHeaderData.IsValid())
2098   Завершает вызов без значения
2100 Объявляет — const FZenPackageHeader& SourceZenHeader = SourceHeader.GetPackageHeader();
2101 Объявляет — const FZenPackageHeader& DestZenHeader = DestHeader.GetPackageHeader();
2103 Объявляет — TArray<FName> SourceNames;
2104 Объявляет — TArray<FName> DestNames;
2105 Объявляет — TArray<FString> SourceNameStrings;
2106 Объявляет — TArray<FString> DestNameStrings;
2107 Вызывает SourceNames.Reset(SourceZenHeader.NameMap.Num())
2108 Перебор — for (FDisplayNameEntryId Id : SourceZenHeader.NameMap)
2110   Вызывает SourceNames.Add(Id.ToName(0))
2112 Вызывает DestNames.Reset(DestZenHeader.NameMap.Num())
2113 Перебор — for (FDisplayNameEntryId Id : DestZenHeader.NameMap)
2115   Вызывает DestNames.Add(Id.ToName(0))
2118 Если (!Equal(SourceZenHeader.VersioningInfo, DestZenHeader.VersioningInfo))
2120   Вызывает DumpDifferences(SourceHeader, *AssetFilename, SourceZenHeader.VersioningInfo, DestZenHeader.VersioningInfo)
2123 Объявляет — bool bFoundDifferenceInLinkerTableData = false;
2124 Если (!SourceHeader.IsNameMapIdentical(SourceNames, DestNames, SourceNameStrings, DestNameStrings))
2126   Записывает в bFoundDifferenceInLinkerTableData значение true
2127   Вызывает DumpTableDifferences<FString>(SourceHeader, DestHeader, SourceNameStrings, DestNameStrings, *AssetFilename, TEXT("NameMap"), MaxDiffsToLog)
2133 Если (!SourceHeader.IsNameMapIdentical(SourceZenHeader.ImportedPackageNames, DestZenHeader.ImportedPackageNames, SourceNameStrings, DestNameStrings))
2136   Записывает в bFoundDifferenceInLinkerTableData значение true
2137   Вызывает DumpTableDifferences<FString>(SourceHeader, DestHeader, SourceNameStrings, DestNameStrings, *AssetFilename, TEXT("ImportedPackageNames"), MaxDiffsToLog)
2141 Если (!SourceHeader.IsImportMapIdentical(DestHeader))
2143   Записывает в bFoundDifferenceInLinkerTableData значение true
2144   Вызывает DumpTableDifferences<FPackageObjectIndex>(SourceHeader, DestHeader, SourceZenHeader.ImportMap, DestZenHeader.ImportMap, *AssetFilename, TEXT("ImportMap"), MaxDiffsToLog)
2148 Если (!SourceHeader.IsExportMapIdentical(DestHeader))
2150   Записывает в bFoundDifferenceInLinkerTableData значение true
2151   Объявляет — int32 SourceNum = SourceZenHeader.ExportMap.Num();
2152   Объявляет — int32 DestNum = DestZenHeader.ExportMap.Num();
2153   Объявляет — TArray<FZenHeaderIndexIntoExportMap> SourceIndices;
2154   Вызывает SourceIndices.Reserve(SourceNum)
2155   Цикл — for (int N = 0; N < SourceNum; ++N)
2157     Вызывает SourceIndices.Add(FZenHeaderIndexIntoExportMap{ N })
2159   Объявляет — TArray<FZenHeaderIndexIntoExportMap> DestIndices;
2160   Вызывает DestIndices.Reserve(DestNum)
2161   Цикл — for (int N = 0; N < DestNum; ++N)
2163     Вызывает DestIndices.Add(FZenHeaderIndexIntoExportMap{ N })
2165   Вызывает DumpTableDifferences<FZenHeaderIndexIntoExportMap>(SourceHeader, DestHeader, SourceIndices, DestIndices, *AssetFilename, TEXT("ExportMap"), MaxDiffsToLog)
2172 Если (!bFoundDifferenceInLinkerTableData)
2174   Если (!SourceHeader.IsExportBundlesIdentical(DestHeader))
2176     Вызывает DumpOrderedArrayDifferences(SourceZenHeader.ExportBundleEntries.Num(), DestZenHeader.ExportBundleEntries.Num(), [&SourceHeader, &DestHeader](int32 Index) { return SourceHeader.IsExportBundleIdentical(DestHeader, Index); }, [&SourceHeader](int32 Index) { return SourceHeader.ConvertExportBundleToText(Index); }, [&DestHeader](int32 Index) { return DestHeader.ConvertExportBundleToText(Index); }, [&SourceHeader](ELogVerbosity::Type Verbosity, FString Message) { SourceHeader.LogMessage(Verbosity, Message); }, *AssetFilename, TEXT("ExportBundles"), MaxDiffsToLog, *SourceHeader.GetDiffOutputRecorder())
2196   Если (!SourceHeader.IsDependencyBundlesIdentical(DestHeader))
2198     Вызывает DumpOrderedArrayDifferences(SourceZenHeader.DependencyBundleHeaders.Num(), DestZenHeader.DependencyBundleHeaders.Num(), [&SourceHeader, &DestHeader](int32 Index) { return SourceHeader.IsDependencyBundleIdentical(DestHeader, Index); }, [&SourceHeader](int32 Index) { return SourceHeader.ConvertDependencyBundleToText(Index); }, [&DestHeader](int32 Index) { return DestHeader.ConvertDependencyBundleToText(Index); }, [&SourceHeader](ELogVerbosity::Type Verbosity, FString Message) { SourceHeader.LogMessage(Verbosity, Message); }, *AssetFilename, TEXT("DependencyBundles"), MaxDiffsToLog, *SourceHeader.GetDiffOutputRecorder())
```

<a id="sym-1122332"></a>

## UE::DiffWriter::DumpPackageHeaderDiffs_ZenPackage::__anonad7d25ff0802

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2179 · function

```
UE::DiffWriter::DumpPackageHeaderDiffs_ZenPackage::__anonad7d25ff0802(int32 Index)
```

Лямбда AST · строки 2179–2181

```
2178 Захват лямбды — [&SourceHeader, &DestHeader]
2180 Возвращает SourceHeader.IsExportBundleIdentical(DestHeader, Index)
```

<a id="sym-1122333"></a>

## UE::DiffWriter::DumpPackageHeaderDiffs_ZenPackage::__anonad7d25ff0902

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2183 · function

```
UE::DiffWriter::DumpPackageHeaderDiffs_ZenPackage::__anonad7d25ff0902(int32 Index)
```

Лямбда AST · строки 2183–2185

```
2182 Захват лямбды — [&SourceHeader]
2184 Возвращает SourceHeader.ConvertExportBundleToText(Index)
```

<a id="sym-1122334"></a>

## UE::DiffWriter::DumpPackageHeaderDiffs_ZenPackage::__anonad7d25ff0a02

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2187 · function

```
UE::DiffWriter::DumpPackageHeaderDiffs_ZenPackage::__anonad7d25ff0a02(int32 Index)
```

Лямбда AST · строки 2187–2189

```
2186 Захват лямбды — [&DestHeader]
2188 Возвращает DestHeader.ConvertExportBundleToText(Index)
```

<a id="sym-1122335"></a>

## UE::DiffWriter::DumpPackageHeaderDiffs_ZenPackage::__anonad7d25ff0b02

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2191 · function

```
UE::DiffWriter::DumpPackageHeaderDiffs_ZenPackage::__anonad7d25ff0b02(ELogVerbosity::Type Verbosity, FString Message)
```

Лямбда AST · строки 2191–2193

```
2190 Захват лямбды — [&SourceHeader]
2192 Вызывает SourceHeader.LogMessage(Verbosity, Message)
```

<a id="sym-1122336"></a>

## UE::DiffWriter::DumpPackageHeaderDiffs_ZenPackage::__anonad7d25ff0c02

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2201 · function

```
UE::DiffWriter::DumpPackageHeaderDiffs_ZenPackage::__anonad7d25ff0c02(int32 Index)
```

Лямбда AST · строки 2201–2203

```
2200 Захват лямбды — [&SourceHeader, &DestHeader]
2202 Возвращает SourceHeader.IsDependencyBundleIdentical(DestHeader, Index)
```

<a id="sym-1122337"></a>

## UE::DiffWriter::DumpPackageHeaderDiffs_ZenPackage::__anonad7d25ff0d02

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2205 · function

```
UE::DiffWriter::DumpPackageHeaderDiffs_ZenPackage::__anonad7d25ff0d02(int32 Index)
```

Лямбда AST · строки 2205–2207

```
2204 Захват лямбды — [&SourceHeader]
2206 Возвращает SourceHeader.ConvertDependencyBundleToText(Index)
```

<a id="sym-1122338"></a>

## UE::DiffWriter::DumpPackageHeaderDiffs_ZenPackage::__anonad7d25ff0e02

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2209 · function

```
UE::DiffWriter::DumpPackageHeaderDiffs_ZenPackage::__anonad7d25ff0e02(int32 Index)
```

Лямбда AST · строки 2209–2211

```
2208 Захват лямбды — [&DestHeader]
2210 Возвращает DestHeader.ConvertDependencyBundleToText(Index)
```

<a id="sym-1122339"></a>

## UE::DiffWriter::DumpPackageHeaderDiffs_ZenPackage::__anonad7d25ff0f02

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2213 · function

```
UE::DiffWriter::DumpPackageHeaderDiffs_ZenPackage::__anonad7d25ff0f02(ELogVerbosity::Type Verbosity, FString Message)
```

Лямбда AST · строки 2213–2215

```
2212 Захват лямбды — [&SourceHeader]
2214 Вызывает SourceHeader.LogMessage(Verbosity, Message)
```

<a id="sym-1122340"></a>

## UE::DiffWriter::DumpPackageHeaderDiffs

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2221 · function

```
void UE::DiffWriter::DumpPackageHeaderDiffs(FPackageHeaderData & SourceHeaderData,FPackageHeaderData & DestHeaderData,const int32 MaxDiffsToLog)
```

AST · строки 2221–2235

```
2224 Выбор ветви — switch (SourceHeaderData.GetFormat())
2226   Ветка EPackageHeaderFormat::PackageFileSummary
2227     Вызывает DumpPackageHeaderDiffs_LinkerLoad(SourceHeaderData, DestHeaderData, MaxDiffsToLog)
2228     Выходит из ближайшего цикла или switch — break;
2229   Ветка EPackageHeaderFormat::ZenPackageSummary
2230     Вызывает DumpPackageHeaderDiffs_ZenPackage(SourceHeaderData, DestHeaderData, MaxDiffsToLog)
2231     Выходит из ближайшего цикла или switch — break;
2232   Ветка default
2233     Вызывает unimplemented()
```

<a id="sym-1122341"></a>

## UE::DiffWriter::FPackageHeaderData::FPackageHeaderData

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2237 · function

```
UE::DiffWriter::FPackageHeaderData::FPackageHeaderData(const TCHAR * InName,bool bInReadFromPackageStore,const FString & InAssetFilename,const FPackageData & InPackageData,EPackageHeaderFormat InFormat,FAccumulatorGlobals & InGlobals,TSharedRef<FDiffOutputRecorder> InDiffOutputRecorder)
```

AST · строки 2237–2248

```
2240 Инициализирует — : Name(InName) , AssetFilename(InAssetFilename) , PackageData(InPackageData) , Globals(InGlobals) , DiffOutputRecorder(MoveTemp(InDiffOutputRecorder)) , Format(InFormat) , bReadFromPackageStore(bInReadFromPackageStore)
2247 Пустое тело функции.
```

<a id="sym-1122342"></a>

## UE::DiffWriter::FPackageHeaderData::~FPackageHeaderData

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2250 · function

```
UE::DiffWriter::FPackageHeaderData::~FPackageHeaderData()
```

AST · строки 2250–2256

```
2252 Если (Linker)
2254   Вызывает UE::ArchiveStackTrace::ForceKillPackageAndLinker(Linker)
```

<a id="sym-1122343"></a>

## UE::DiffWriter::FPackageHeaderData::Initialize

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2258 · function

```
void UE::DiffWriter::FPackageHeaderData::Initialize()
```

AST · строки 2258–2305

```
2260 Если (bInitialized)
2262   Завершает вызов без значения
2264 Записывает в bInitialized значение true
2266 Выбор ветви — switch (Format)
2268   Ветка EPackageHeaderFormat::PackageFileSummary
2270     Объявляет — FString AssetPathName = FPaths::Combine( *FPaths::GetPath(AssetFilename.Mid(AssetFilename.Find(TEXT(":"), ESearchCase::CaseSensitive) + 1)), *FPaths::GetBaseFilename(AssetFilename));
2275     Перебор — for (TCHAR c : FStringView(INVALID_LONGPACKAGE_CHARACTERS))
2277       Вызывает AssetPathName.ReplaceCharInline(c, TEXT('_'), ESearchCase::CaseSensitive)
2279     Объявляет — FString AssetPackageName = FPaths::Combine(TEXT("/Memory"), WriteToString<32>(TEXT("/%sForDiff"), Name), *AssetPathName);
2282     Вызывает check(FPackageName::IsValidLongPackageName(AssetPackageName, true /* bIncludeReadOnlyRoots */))
2284     Объявляет — TGuardValueAccessors<bool> IsSavingPackageGuard([]() { return UE::IsSavingPackage(); }, UE::SetIsSavingPackage, false);
2285     Объявляет — TGuardValue<int32> GuardAllowUnversionedContentInEditor(GAllowUnversionedContentInEditor, 1);
2286     Объявляет — TGuardValue<int32> GuardAllowCookedDataInEditorBuilds(GAllowCookedDataInEditorBuilds, 1);
2290     Объявляет — TRefCountPtr<FUObjectSerializeContext> LinkerLoadContext(FUObjectThreadContext::Get().GetSerializeContext());
2291     Вызывает BeginLoad(LinkerLoadContext)
2292     Записывает в Linker значение CreateLinkerForPackage(LinkerLoadContext, AssetPackageName, AssetFilename, PackageData)
2293     Вызывает EndLoad(LinkerLoadContext)
2295     Выходит из ближайшего цикла или switch — break;
2297   Ветка EPackageHeaderFormat::ZenPackageSummary
2298     Записывает в ZenHeader значение MakeUnique<FDiffWriterZenHeader>(Globals, DiffOutputRecorder, bReadFromPackageStore, PackageData, AssetFilename, Name)
2300     Выходит из ближайшего цикла или switch — break;
2301   Ветка default
2302     Вызывает unimplemented()
2303     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1122344"></a>

## UE::DiffWriter::FPackageHeaderData::Initialize::__anonad7d25ff1002

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2284 · function

```
UE::DiffWriter::FPackageHeaderData::Initialize::__anonad7d25ff1002()
```

Лямбда AST · строки 2284–2284

```
2284 Захват лямбды — []
2284 Возвращает UE::IsSavingPackage()
```

<a id="sym-1122345"></a>

## UE::DiffWriter::FPackageHeaderData::GetName

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2307 · function

```
const TCHAR * UE::DiffWriter::FPackageHeaderData::GetName() const
```

AST · строки 2307–2310

```
2309 Возвращает Name
```

<a id="sym-1122346"></a>

## UE::DiffWriter::FPackageHeaderData::GetAssetFilename

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2312 · function

```
const FString & UE::DiffWriter::FPackageHeaderData::GetAssetFilename() const
```

Границы Ctags · строки 2312–2315

```
2314 Возвращает AssetFilename
```

<a id="sym-1122347"></a>

## UE::DiffWriter::FPackageHeaderData::GetPackageData

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2317 · function

```
const FPackageData & UE::DiffWriter::FPackageHeaderData::GetPackageData() const
```

Границы Ctags · строки 2317–2320

```
2319 Возвращает PackageData
```

<a id="sym-1122348"></a>

## UE::DiffWriter::FPackageHeaderData::GetFormat

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2322 · function

```
EPackageHeaderFormat UE::DiffWriter::FPackageHeaderData::GetFormat() const
```

AST · строки 2322–2325

```
2324 Возвращает Format
```

<a id="sym-1122349"></a>

## UE::DiffWriter::FPackageHeaderData::GetGlobals

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2327 · function

```
FAccumulatorGlobals & UE::DiffWriter::FPackageHeaderData::GetGlobals() const
```

Границы Ctags · строки 2327–2330

```
2329 Возвращает Globals
```

<a id="sym-1122350"></a>

## UE::DiffWriter::FPackageHeaderData::GetDiffOutputRecorder

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2332 · function

```
const TSharedRef<FDiffOutputRecorder> & UE::DiffWriter::FPackageHeaderData::GetDiffOutputRecorder() const
```

Границы Ctags · строки 2332–2335

```
2334 Возвращает DiffOutputRecorder
```

<a id="sym-1122351"></a>

## UE::DiffWriter::FPackageHeaderData::GetZenHeader

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2337 · function

```
FDiffWriterZenHeader & UE::DiffWriter::FPackageHeaderData::GetZenHeader() const
```

Границы Ctags · строки 2337–2342

```
2339 Вызывает check(Format == EPackageHeaderFormat::ZenPackageSummary && bInitialized)
2340 Вызывает check(ZenHeader.IsValid())
2341 Возвращает *ZenHeader
```

<a id="sym-1122352"></a>

## UE::DiffWriter::FPackageHeaderData::GetLinker

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2344 · function

```
FLinkerLoad * UE::DiffWriter::FPackageHeaderData::GetLinker() const
```

AST · строки 2344–2348

```
2346 Вызывает check(Format == EPackageHeaderFormat::PackageFileSummary && bInitialized)
2347 Возвращает Linker
```

<a id="sym-1122353"></a>

## UE::DiffWriter::FPackageHeaderData::IsValid

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2350 · function

```
bool UE::DiffWriter::FPackageHeaderData::IsValid() const
```

AST · строки 2350–2367

```
2352 Если (!bInitialized)
2354   Возвращает false
2356 Выбор ветви — switch (Format)
2358   Ветка EPackageHeaderFormat::PackageFileSummary
2359     Возвращает Linker != nullptr
2360   Ветка EPackageHeaderFormat::ZenPackageSummary
2361     Вызывает check(ZenHeader)
2362     Возвращает ZenHeader->IsValid()
2363   Ветка default
2364     Вызывает unimplemented()
2365     Возвращает false
```

<a id="sym-1122354"></a>

## UE::DiffWriter::FPackageHeaderData::TryGetMappedName

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2369 · function

```
bool UE::DiffWriter::FPackageHeaderData::TryGetMappedName(int32 Index,int32 Number,FName & OutName) const
```

AST · строки 2369–2395

```
2371 Если (!bInitialized || !IsValid())
2373   Возвращает false
2376 Выбор ветви — switch (Format)
2378   Ветка EPackageHeaderFormat::PackageFileSummary
2379     Вызывает check(Linker)
2380     Если (!Linker->NameMap.IsValidIndex(Index))
2382       Возвращает false
2384     Записывает в OutName значение FName::CreateFromDisplayId(Linker->NameMap[Index], Number)
2385     Возвращает true
2386   Ветка EPackageHeaderFormat::ZenPackageSummary
2387     Вызывает check(ZenHeader)
2388     Возвращает ZenHeader->GetPackageHeader().NameMap.TryGetName( FMappedName::Create((uint32)Index, (uint32)Number, FMappedName::EType::Package), OutName)
2391   Ветка default
2392     Вызывает unimplemented()
2393     Возвращает false
```

<a id="sym-1122355"></a>

## UE::DiffWriter::FPackageHeaderDataProxyArchive::FPackageHeaderDataProxyArchive

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2397 · function

```
UE::DiffWriter::FPackageHeaderDataProxyArchive::FPackageHeaderDataProxyArchive(FPackageHeaderData & InHeader,FArchive & InInner)
```

AST · строки 2397–2401

```
2398 Инициализирует — : FArchiveProxy(InInner) , Header(InHeader)
2400 Пустое тело функции.
```

<a id="sym-1122356"></a>

## UE::DiffWriter::FPackageHeaderDataProxyArchive::operator <<

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.cpp, строка 2403 · function

```
FArchive & UE::DiffWriter::FPackageHeaderDataProxyArchive::operator <<(FName & Value)
```

Границы Ctags · строки 2403–2414

```
2405 Объявляет — int32 Index;
2406 Объявляет — int32 Number;
2408 Операция — InnerArchive << Index << Number
2409 Если (!Header.TryGetMappedName(Index, Number, Value))
2411   Записывает в Value значение NAME_None
2413 Возвращает *this
```

<a id="sym-1122357"></a>

## UE::DiffWriter::FDiffInfo::FDiffInfo

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 57 · function

```
UE::DiffWriter::FDiffInfo::FDiffInfo()
```

AST · строки 57–61

```
58 Инициализирует — : Offset(0) , Size(0)
60 Пустое тело функции.
```

<a id="sym-1122358"></a>

## UE::DiffWriter::FDiffInfo::FDiffInfo

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 62 · function

```
UE::DiffWriter::FDiffInfo::FDiffInfo(int64 InOffset,int64 InSize)
```

AST · строки 62–66

```
63 Инициализирует — : Offset(InOffset) , Size(InSize)
65 Пустое тело функции.
```

<a id="sym-1122359"></a>

## UE::DiffWriter::FDiffInfo::operator ==

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 67 · function

```
bool UE::DiffWriter::FDiffInfo::operator ==(const FDiffInfo & InOther) const
```

Результат определяет оператор == для левого операнда Offset и правого операнда InOther.Offset.

AST · строки 67–70

```
69 Возвращает Offset == InOther.Offset
```

<a id="sym-1122360"></a>

## UE::DiffWriter::FDiffInfo::operator <

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 71 · function

```
bool UE::DiffWriter::FDiffInfo::operator <(const FDiffInfo & InOther) const
```

Результат определяет оператор < для левого операнда Offset и правого операнда InOther.Offset.

AST · строки 71–74

```
73 Возвращает Offset < InOther.Offset
```

<a id="sym-1122361"></a>

## UE::DiffWriter::operator <<

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 75 · function

```
FArchive & UE::DiffWriter::operator <<(FArchive & Ar,FDiffInfo & InDiffInfo)
```

Границы Ctags · строки 75–80

```
77 Операция — Ar << InDiffInfo.Offset
78 Операция — Ar << InDiffInfo.Size
79 Возвращает Ar
```

<a id="sym-1122362"></a>

## UE::DiffWriter::FDiffMap::ContainsOffset

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 86 · function

```
bool UE::DiffWriter::FDiffMap::ContainsOffset(int64 Offset) const
```

AST · строки 86–97

```
88 Перебор — for (const FDiffInfo& Diff : *this)
90   Если (Diff.Offset <= Offset && Offset < (Diff.Offset + Diff.Size))
92     Возвращает true
96 Возвращает false
```

<a id="sym-1122363"></a>

## UE::DiffWriter::FCallstackKey::operator ==

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 110 · function

```
bool UE::DiffWriter::FCallstackKey::operator ==(const FCallstackKey & Other) const
```

AST · строки 110–115

```
112 Возвращает Other.SerializedObject == SerializedObject && Other.SerializedProperty == SerializedProperty && Other.CppCallstackHash == CppCallstackHash
```

<a id="sym-1122364"></a>

## UE::DiffWriter::GetTypeHash

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 116 · function

```
uint32 UE::DiffWriter::GetTypeHash(const FCallstackKey & Key)
```

AST · строки 116–128

```
118 Объявляет — constexpr uint32 Prime = 101;
119 Объявляет — const uint32* WordPtr = reinterpret_cast<const uint32*>(&Key);
120 Объявляет — const uint32* WordPtrEnd = WordPtr + sizeof(Key) / sizeof(uint32);
121 Объявляет — uint32 Hash = 0;
122 Цикл с условием — while (WordPtr < WordPtrEnd)
124   Записывает в Hash значение Hash * Prime + *WordPtr
125   Операция — ++WordPtr
127 Возвращает Hash
```

<a id="sym-1122365"></a>

## UE::DiffWriter::FCallstacks::FCallstackData::FCallstackData

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 150 · prototype

```
UE::DiffWriter::FCallstacks::FCallstackData::FCallstackData()
```

Явное объявление · строки 150–150

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1122366"></a>

## UE::DiffWriter::FCallstacks::FCallstackData::FCallstackData

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 151 · prototype

```
UE::DiffWriter::FCallstacks::FCallstackData::FCallstackData(TUniquePtr<ANSICHAR[]> && InCallstack,uint32 InCppCallstackHash,UObject * InSerializedObject,FProperty * InSerializedProperty)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122251)

<a id="sym-1122367"></a>

## UE::DiffWriter::FCallstacks::FCallstackData::FCallstackData

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 152 · prototype

```
UE::DiffWriter::FCallstacks::FCallstackData::FCallstackData(FCallstackData &&)
```

Явное объявление · строки 152–152

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1122368"></a>

## UE::DiffWriter::FCallstacks::FCallstackData::FCallstackData

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 153 · prototype

```
UE::DiffWriter::FCallstacks::FCallstackData::FCallstackData(const FCallstackData &)
```

Явное объявление · строки 153–153

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1122369"></a>

## UE::DiffWriter::FCallstacks::FCallstackData::operator =

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 155 · prototype

```
FCallstackData & UE::DiffWriter::FCallstacks::FCallstackData::operator =(FCallstackData &&)
```

Явное объявление · строки 155–155

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1122370"></a>

## UE::DiffWriter::FCallstacks::FCallstackData::operator =

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 156 · prototype

```
FCallstackData & UE::DiffWriter::FCallstacks::FCallstackData::operator =(const FCallstackData &)
```

Явное объявление · строки 156–156

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1122371"></a>

## UE::DiffWriter::FCallstacks::FCallstackData::ToString

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 159 · prototype

```
FString UE::DiffWriter::FCallstacks::FCallstackData::ToString(const TCHAR * CallstackCutoffText) const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122252)

Комментарий исходника

```
Converts the callstack and associated data to human readable string
```

<a id="sym-1122372"></a>

## UE::DiffWriter::FCallstacks::FCallstackData::Clone

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 162 · prototype

```
TRefCountPtr<FCallstackData> UE::DiffWriter::FCallstacks::FCallstackData::Clone() const
```

Комментарий исходника

```
Clone the callstack data
```

<a id="sym-1122373"></a>

## UE::DiffWriter::FCallstacks::FCallstackData::GetKey

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 164 · prototype

```
FCallstackKey UE::DiffWriter::FCallstacks::FCallstackData::GetKey() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122254)

Комментарий исходника

```
Get the key under which this FCallstackData is stored.
```

<a id="sym-1122374"></a>

## UE::DiffWriter::FCallstacks::FCallstackData::GetObjectName

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 165 · prototype

```
FString UE::DiffWriter::FCallstacks::FCallstackData::GetObjectName() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122255)

<a id="sym-1122375"></a>

## UE::DiffWriter::FCallstacks::FCallstackData::GetPropertyName

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 166 · prototype

```
FString UE::DiffWriter::FCallstacks::FCallstackData::GetPropertyName() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122256)

<a id="sym-1122376"></a>

## UE::DiffWriter::FCallstacks::FCallstacks

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 192 · prototype

```
UE::DiffWriter::FCallstacks::FCallstacks()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122257)

<a id="sym-1122377"></a>

## UE::DiffWriter::FCallstacks::Num

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 195 · function

```
int32 UE::DiffWriter::FCallstacks::Num() const
```

Возвращает результат CallstackAtOffsetMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает CallstackAtOffsetMap.Num()
```

<a id="sym-1122378"></a>

## UE::DiffWriter::FCallstacks::Reset

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 199 · prototype

```
void UE::DiffWriter::FCallstacks::Reset()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122258)

<a id="sym-1122379"></a>

## UE::DiffWriter::FCallstacks::RecordSerialize

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 201 · prototype

```
FORCENOINLINE void UE::DiffWriter::FCallstacks::RecordSerialize(EOffsetFrame OffsetFrame,int64 CurrentOffset,int64 Length,const FAccumulator & Accumulator,FDiffArchive & Ar,int32 StackIgnoreCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1122380"></a>

## UE::DiffWriter::FCallstacks::Add

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 205 · prototype

```
void UE::DiffWriter::FCallstacks::Add(int64 Offset,int64 Length,UObject * SerializedObject,FProperty * SerializedProperty,TArrayView<const FName> DebugDataStack,bool bIsCollectingCallstacks,bool bCollectCurrentCallstack,int32 StackIgnoreCount)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122260)

Комментарий исходника

```
Capture and append the current callstack.
```

<a id="sym-1122381"></a>

## UE::DiffWriter::FCallstacks::RemoveRange

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 219 · prototype

```
void UE::DiffWriter::FCallstacks::RemoveRange(int64 StartOffset,int64 Length)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122262)

Комментарий исходника

```
Remove offset->callstack entries reported for a range of offsets. Only removes entries that start within the
range, does not remove entries that start before the range but end in or after it.
```

<a id="sym-1122382"></a>

## UE::DiffWriter::FCallstacks::Append

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 222 · prototype

```
void UE::DiffWriter::FCallstacks::Append(const FCallstacks & Other,int64 OtherStartOffset)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122264)

Комментарий исходника

```
Append other offset->callstacks entries and callstacks they refer to.
```

<a id="sym-1122383"></a>

## UE::DiffWriter::FCallstacks::GetCallstackIndexAtOffset

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 225 · prototype

```
int32 UE::DiffWriter::FCallstacks::GetCallstackIndexAtOffset(int64 Offset,int32 MinOffsetIndex=0,int64 * OutOffsetEnd=nullptr) const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122261)

Комментарий исходника

```
Finds a callstack associated with data at the specified offset
```

<a id="sym-1122384"></a>

## UE::DiffWriter::FCallstacks::GetCallstack

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 228 · function

```
const FCallstackAtOffset & UE::DiffWriter::FCallstacks::GetCallstack(int32 CallstackIndex) const
```

Возвращает результат индексирования CallstackAtOffsetMap значением CallstackIndex. Проверка допустимости индекса внутри оператора [] зависит от типа CallstackAtOffsetMap.

Границы Ctags · строки 228–231

```
230 Возвращает CallstackAtOffsetMap[CallstackIndex]
```

<a id="sym-1122385"></a>

## UE::DiffWriter::FCallstacks::GetCallstackData

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 233 · function

```
const TRefCountPtr<FCallstackData> & UE::DiffWriter::FCallstacks::GetCallstackData(const FCallstackAtOffset & CallstackOffset) const
```

Границы Ctags · строки 233–236

```
235 Возвращает CallstackOffset.Callstack
```

<a id="sym-1122386"></a>

## UE::DiffWriter::FCallstacks::GetEndOffset

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 238 · function

```
int64 UE::DiffWriter::FCallstacks::GetEndOffset() const
```

AST · строки 238–241

```
240 Возвращает EndOffset
```

<a id="sym-1122387"></a>

## UE::DiffWriter::FCallstacks::AddUniqueCallstack

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 245 · prototype

```
TRefCountPtr<FCallstackData> UE::DiffWriter::FCallstacks::AddUniqueCallstack(const FCallstackKey & Key)
```

Комментарий исходника

```
Adds a unique callstack to UniqueCallstacks map
```

<a id="sym-1122388"></a>

## UE::DiffWriter::IDetailRecorder::BeginPackage

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 282 · prototype

```
void UE::DiffWriter::IDetailRecorder::BeginPackage()
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122389"></a>

## UE::DiffWriter::IDetailRecorder::BeginSection

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 283 · prototype

```
void UE::DiffWriter::IDetailRecorder::BeginSection(const TCHAR * SectionFilename,EDiffWriterSectionType SectionType,const FPackageData & SourceSection,const FPackageData & DestSection)
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122390"></a>

## UE::DiffWriter::IDetailRecorder::RecordDiff

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 285 · prototype

```
void UE::DiffWriter::IDetailRecorder::RecordDiff(int64 LocalOffset,const FCallstacks::FCallstackData * DifferenceCallstackData)
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122391"></a>

## UE::DiffWriter::IDetailRecorder::ExtendPreviousDiff

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 286 · prototype

```
void UE::DiffWriter::IDetailRecorder::ExtendPreviousDiff(int64 LocalOffset)
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122392"></a>

## UE::DiffWriter::IDetailRecorder::IncrementPreviousDiff

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 287 · prototype

```
void UE::DiffWriter::IDetailRecorder::IncrementPreviousDiff()
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122393"></a>

## UE::DiffWriter::IDetailRecorder::RecordUndiagnosedDiff

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 288 · prototype

```
void UE::DiffWriter::IDetailRecorder::RecordUndiagnosedDiff()
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122394"></a>

## UE::DiffWriter::IDetailRecorder::RecordUnreportedDiffs

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 289 · prototype

```
void UE::DiffWriter::IDetailRecorder::RecordUnreportedDiffs(int32 NumUnreportedDiffs)
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122395"></a>

## UE::DiffWriter::IDetailRecorder::RecordTableDifferences

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 290 · prototype

```
void UE::DiffWriter::IDetailRecorder::RecordTableDifferences(const TCHAR * ItemName,const TCHAR * HumanReadableString)
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122396"></a>

## UE::DiffWriter::IDetailRecorder::RecordDetermismDiagnostics

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 291 · prototype

```
void UE::DiffWriter::IDetailRecorder::RecordDetermismDiagnostics(const TCHAR * DeterminismLines)
```

Явное объявление · строки 291–291

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122397"></a>

## UE::DiffWriter::IDetailRecorder::EndSection

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 292 · prototype

```
void UE::DiffWriter::IDetailRecorder::EndSection()
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122398"></a>

## UE::DiffWriter::IDetailRecorder::EndPackage

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 293 · prototype

```
void UE::DiffWriter::IDetailRecorder::EndPackage(const TCHAR * Filename,const FPackageData & SourcePackage,const FPackageData & DestPackage,const TCHAR * ClassName)
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122399"></a>

## UE::DiffWriter::IDetailRecorder::~IDetailRecorder

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 296 · prototype

```
UE::DiffWriter::IDetailRecorder::~IDetailRecorder()
```

Явное объявление · строки 296–296

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1122400"></a>

## UE::DiffWriter::FDiffOutputRecorder::FDiffOutputRecorder

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 303 · prototype

```
UE::DiffWriter::FDiffOutputRecorder::FDiffOutputRecorder(FMessageCallback && InMessageCallback,IDetailRecorder * InDetailRecorder)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122271)

<a id="sym-1122401"></a>

## UE::DiffWriter::FDiffOutputRecorder::RecordNewPackage

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 305 · prototype

```
void UE::DiffWriter::FDiffOutputRecorder::RecordNewPackage(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122284)

<a id="sym-1122402"></a>

## UE::DiffWriter::FDiffOutputRecorder::BeginPackage

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 307 · prototype

```
void UE::DiffWriter::FDiffOutputRecorder::BeginPackage(const TCHAR * Filename,const TCHAR * ClassName)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122285)

<a id="sym-1122403"></a>

## UE::DiffWriter::FDiffOutputRecorder::BeginSection

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 308 · prototype

```
void UE::DiffWriter::FDiffOutputRecorder::BeginSection(const TCHAR * SectionFilename,EDiffWriterSectionType SectionType,const FPackageData & SourceSection,const FPackageData & DestSection)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122286)

<a id="sym-1122404"></a>

## UE::DiffWriter::FDiffOutputRecorder::EndSection

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 310 · prototype

```
void UE::DiffWriter::FDiffOutputRecorder::EndSection()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122287)

<a id="sym-1122405"></a>

## UE::DiffWriter::FDiffOutputRecorder::EndPackage

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 311 · prototype

```
void UE::DiffWriter::FDiffOutputRecorder::EndPackage(const TCHAR * Filename,const FPackageData & SourcePackage,const FPackageData & DestPackage,const TCHAR * ClassName)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122288)

<a id="sym-1122406"></a>

## UE::DiffWriter::FDiffOutputRecorder::RecordHeaderSizeMismatch

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 313 · prototype

```
void UE::DiffWriter::FDiffOutputRecorder::RecordHeaderSizeMismatch(const TCHAR * Filename,int64 FirstHeaderSize,int64 SecondHeaderSize)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122272)

<a id="sym-1122407"></a>

## UE::DiffWriter::FDiffOutputRecorder::RecordUndiagnosedHeaderDifference

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 314 · prototype

```
void UE::DiffWriter::FDiffOutputRecorder::RecordUndiagnosedHeaderDifference(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122273)

<a id="sym-1122408"></a>

## UE::DiffWriter::FDiffOutputRecorder::RecordTableDifferences

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 315 · prototype

```
void UE::DiffWriter::FDiffOutputRecorder::RecordTableDifferences(const TCHAR * Filename,const TCHAR * ItemName,int32 SourceTableNum,int32 DestTableNum,const TCHAR * HumanReadableString)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122274)

<a id="sym-1122409"></a>

## UE::DiffWriter::FDiffOutputRecorder::RecordTableDifferences

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 317 · prototype

```
void UE::DiffWriter::FDiffOutputRecorder::RecordTableDifferences(const TCHAR * Filename,const TCHAR * ItemName,const TCHAR * HumanReadableString)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122275)

<a id="sym-1122410"></a>

## UE::DiffWriter::FDiffOutputRecorder::RecordSectionSizeMismatch

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 318 · prototype

```
void UE::DiffWriter::FDiffOutputRecorder::RecordSectionSizeMismatch(const TCHAR * SectionFilename,int64 SourceSize,int64 DestSize)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122276)

<a id="sym-1122411"></a>

## UE::DiffWriter::FDiffOutputRecorder::RecordDiff

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 319 · prototype

```
void UE::DiffWriter::FDiffOutputRecorder::RecordDiff(const TCHAR * SectionFilename,int64 LocalOffset,int64 DestAbsoluteOffset,uint8 SourceByte,uint8 DestByte,bool bHasOptimizedHeader)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122277)

<a id="sym-1122412"></a>

## UE::DiffWriter::FDiffOutputRecorder::RecordDiff

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 321 · prototype

```
void UE::DiffWriter::FDiffOutputRecorder::RecordDiff(const TCHAR * SectionFilename,int64 LocalOffset,int64 DestAbsoluteOffset,uint8 SourceByte,uint8 DestByte,int64 DifferenceOffset,const TCHAR * LastDifferenceCallstackDataText,const FString & BeforePropertyVal,const FString & AfterPropertyVal,const FCallstacks::FCallstackData & DifferenceCallstackData)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122278)

<a id="sym-1122413"></a>

## UE::DiffWriter::FDiffOutputRecorder::ExtendPreviousDiff

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 324 · prototype

```
void UE::DiffWriter::FDiffOutputRecorder::ExtendPreviousDiff(int64 LocalOffset)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122279)

<a id="sym-1122414"></a>

## UE::DiffWriter::FDiffOutputRecorder::IncrementPreviousDiff

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 325 · prototype

```
void UE::DiffWriter::FDiffOutputRecorder::IncrementPreviousDiff()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122280)

<a id="sym-1122415"></a>

## UE::DiffWriter::FDiffOutputRecorder::RecordDiffBytes

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 327 · prototype

```
void UE::DiffWriter::FDiffOutputRecorder::RecordDiffBytes(const TCHAR * SectionFilename,int32 BytesToLog,int64 LocalOffset,const FPackageData & SourcePackage,const FPackageData & DestPackage)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122281)

<a id="sym-1122416"></a>

## UE::DiffWriter::FDiffOutputRecorder::RecordUnreportedDiffs

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 329 · prototype

```
void UE::DiffWriter::FDiffOutputRecorder::RecordUnreportedDiffs(const TCHAR * SectionFilename,int32 NumUnreportedDiffs,int32 FirstUnreportedDiffIndex)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122282)

<a id="sym-1122417"></a>

## UE::DiffWriter::FDiffOutputRecorder::RecordDeterminismDiagnostics

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 331 · prototype

```
void UE::DiffWriter::FDiffOutputRecorder::RecordDeterminismDiagnostics(const FString & DeterminismLines)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122283)

<a id="sym-1122418"></a>

## UE::DiffWriter::FDiffOutputRecorder::GetMessageCallback

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 333 · prototype

```
const FMessageCallback & UE::DiffWriter::FDiffOutputRecorder::GetMessageCallback() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122289)

<a id="sym-1122419"></a>

## UE::DiffWriter::FDiffOutputRecorder::GetDetailRecorder

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 334 · prototype

```
IDetailRecorder * UE::DiffWriter::FDiffOutputRecorder::GetDetailRecorder() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122290)

<a id="sym-1122420"></a>

## UE::DiffWriter::FAccumulatorGlobals::FAccumulatorGlobals

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 360 · prototype

```
UE::DiffWriter::FAccumulatorGlobals::FAccumulatorGlobals(ICookedPackageWriter * InnerPackageWriter=nullptr)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122269)

<a id="sym-1122421"></a>

## UE::DiffWriter::FAccumulatorGlobals::Initialize

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 361 · prototype

```
void UE::DiffWriter::FAccumulatorGlobals::Initialize(EPackageHeaderFormat Format)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122270)

<a id="sym-1122422"></a>

## UE::DiffWriter::FAccumulator::FAccumulator

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 376 · prototype

```
UE::DiffWriter::FAccumulator::FAccumulator(FAccumulatorGlobals & InGlobals,UObject * InAsset,FName InPackageName,int32 InMaxDiffsToLog,bool bInIgnoreHeaderDiffs,TSharedPtr<FDiffOutputRecorder> InDiffOutputRecorder,EPackageHeaderFormat InPackageHeaderFormat)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122291)

<a id="sym-1122423"></a>

## UE::DiffWriter::FAccumulator::~FAccumulator

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 378 · prototype

```
UE::DiffWriter::FAccumulator::~FAccumulator()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122292)

<a id="sym-1122424"></a>

## UE::DiffWriter::FAccumulator::OnFirstSaveComplete

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 380 · prototype

```
void UE::DiffWriter::FAccumulator::OnFirstSaveComplete(FStringView InLooseFilePath,int64 InHeaderSize,int64 InPreTransformHeaderSize,ICookedPackageWriter::FPreviousCookedBytesData && InPreviousPackageData)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122297)

<a id="sym-1122425"></a>

## UE::DiffWriter::FAccumulator::OnSecondSaveComplete

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 382 · prototype

```
void UE::DiffWriter::FAccumulator::OnSecondSaveComplete(int64 InHeaderSize)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122298)

<a id="sym-1122426"></a>

## UE::DiffWriter::FAccumulator::HasDifferences

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 383 · prototype

```
bool UE::DiffWriter::FAccumulator::HasDifferences() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122300)

<a id="sym-1122427"></a>

## UE::DiffWriter::FAccumulator::CompareWithPrevious

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 386 · prototype

```
void UE::DiffWriter::FAccumulator::CompareWithPrevious(const TCHAR * CallstackCutoffText,TMap<FName,FArchiveDiffStats> & OutStats)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122314)

Комментарий исходника

```
Compares results from the second save with the previous cook results in PreviousPackagedata.
```

<a id="sym-1122428"></a>

## UE::DiffWriter::FAccumulator::SetHeaderSize

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 388 · prototype

```
void UE::DiffWriter::FAccumulator::SetHeaderSize(int64 InHeaderSize)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122293)

<a id="sym-1122429"></a>

## UE::DiffWriter::FAccumulator::SetDeterminismManager

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 389 · prototype

```
void UE::DiffWriter::FAccumulator::SetDeterminismManager(UE::Cook::FDeterminismManager & InDeterminismManager)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122294)

<a id="sym-1122430"></a>

## UE::DiffWriter::FAccumulator::SetCollectingCallstacks

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 390 · prototype

```
void UE::DiffWriter::FAccumulator::SetCollectingCallstacks(bool bInCollectingCallstacks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1122431"></a>

## UE::DiffWriter::FAccumulator::GetAssetClass

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 391 · prototype

```
FName UE::DiffWriter::FAccumulator::GetAssetClass() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122295)

<a id="sym-1122432"></a>

## UE::DiffWriter::FAccumulator::IsWriterUsingPostSaveTransforms

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 392 · prototype

```
bool UE::DiffWriter::FAccumulator::IsWriterUsingPostSaveTransforms() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122296)

<a id="sym-1122433"></a>

## UE::DiffWriter::FAccumulator::GenerateDiffMapForSection

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 395 · prototype

```
void UE::DiffWriter::FAccumulator::GenerateDiffMapForSection(const FPackageData & SourcePackage,const FPackageData & DestPackage,bool & bOutSectionIdentical)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122317)

<a id="sym-1122434"></a>

## UE::DiffWriter::FAccumulator::GenerateDiffMap

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 396 · prototype

```
void UE::DiffWriter::FAccumulator::GenerateDiffMap()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122318)

<a id="sym-1122435"></a>

## UE::DiffWriter::FAccumulator::CompareWithPreviousForSection

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 398 · prototype

```
void UE::DiffWriter::FAccumulator::CompareWithPreviousForSection(const FPackageData & SourcePackage,const FPackageData & DestPackage,FPackageHeaderData & SourceHeader,FPackageHeaderData & DestHeader,const TCHAR * CallstackCutoffText,int32 & InOutLoggedDiffs,TMap<FName,FArchiveDiffStats> & OutStats,const FString & SectionFilename)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122313)

Комментарий исходника

```
Compares two packages and logs the differences and calltacks.
```

<a id="sym-1122436"></a>

## UE::DiffWriter::FDiffArchive::FDiffArchive

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 437 · prototype

```
UE::DiffWriter::FDiffArchive::FDiffArchive(FAccumulator & InAccumulator)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122301)

<a id="sym-1122437"></a>

## UE::DiffWriter::FDiffArchive::GetArchiveName

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 440 · prototype

```
FString UE::DiffWriter::FDiffArchive::GetArchiveName() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122302)

Комментарий исходника

```
FLargeMemoryWriterBase interface
```

<a id="sym-1122438"></a>

## UE::DiffWriter::FDiffArchive::PushDebugDataString

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 441 · prototype

```
void UE::DiffWriter::FDiffArchive::PushDebugDataString(const FName & DebugData)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122303)

<a id="sym-1122439"></a>

## UE::DiffWriter::FDiffArchive::PopDebugDataString

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 442 · prototype

```
void UE::DiffWriter::FDiffArchive::PopDebugDataString()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122304)

<a id="sym-1122440"></a>

## UE::DiffWriter::FDiffArchive::GetAccumulator

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 445 · function

```
FAccumulator & UE::DiffWriter::FDiffArchive::GetAccumulator()
```

Границы Ctags · строки 445–445

```
445 Возвращает *Accumulator
```

<a id="sym-1122441"></a>

## UE::DiffWriter::FDiffArchive::GetDebugDataStack

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 446 · prototype

```
TArray<FName> & UE::DiffWriter::FDiffArchive::GetDebugDataStack()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122305)

<a id="sym-1122442"></a>

## UE::DiffWriter::FDiffArchiveForLinker::FDiffArchiveForLinker

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 460 · prototype

```
UE::DiffWriter::FDiffArchiveForLinker::FDiffArchiveForLinker(FAccumulator & InAccumulator)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122306)

<a id="sym-1122443"></a>

## UE::DiffWriter::FDiffArchiveForLinker::~FDiffArchiveForLinker

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 461 · prototype

```
UE::DiffWriter::FDiffArchiveForLinker::~FDiffArchiveForLinker()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122307)

<a id="sym-1122444"></a>

## UE::DiffWriter::FDiffArchiveForLinker::Serialize

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 464 · prototype

```
FORCENOINLINE void UE::DiffWriter::FDiffArchiveForLinker::Serialize(void * InData,int64 Num)
```

Комментарий исходника

```
FLargeMemoryWriter interface
```

<a id="sym-1122445"></a>

## UE::DiffWriter::FDiffArchiveForExports::FDiffArchiveForExports

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 476 · prototype

```
UE::DiffWriter::FDiffArchiveForExports::FDiffArchiveForExports(FAccumulator & InAccumulator)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122309)

<a id="sym-1122446"></a>

## UE::DiffWriter::FDiffArchiveForExports::~FDiffArchiveForExports

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 477 · prototype

```
UE::DiffWriter::FDiffArchiveForExports::~FDiffArchiveForExports()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122310)

<a id="sym-1122447"></a>

## UE::DiffWriter::FDiffArchiveForExports::Serialize

Source/Editor/UnrealEd/Private/Cooker/DiffWriterArchive.h, строка 480 · prototype

```
FORCENOINLINE void UE::DiffWriter::FDiffArchiveForExports::Serialize(void * InData,int64 Num)
```

Комментарий исходника

```
FLargeMemoryWriter interface
```

<a id="sym-1122448"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::FDiffWriterLinkerLoadHeader

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.cpp, строка 10 · function

```
UE::DiffWriter::FDiffWriterLinkerLoadHeader::FDiffWriterLinkerLoadHeader(FLinkerLoad * InLinker,TSharedRef<FDiffOutputRecorder> InDiffOutputRecorder)
```

AST · строки 10–15

```
11 Инициализирует — : Linker(InLinker) , DiffOutputRecorder(MoveTemp(InDiffOutputRecorder))
14 Записывает в Linker значение InLinker
```

<a id="sym-1122449"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::GetTableKey

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.cpp, строка 16 · function

```
FString UE::DiffWriter::FDiffWriterLinkerLoadHeader::GetTableKey(const FObjectExport & Export)
```

AST · строки 16–23

```
18 Объявляет — FName ClassName = Export.ClassIndex.IsNull() ? FName(NAME_Class) : Linker->ImpExp(Export.ClassIndex).ObjectName;
19 Возвращает FString::Printf(TEXT("%s %s.%s"), *ClassName.ToString(), !Export.OuterIndex.IsNull() ? *Linker->ImpExp(Export.OuterIndex).ObjectName.ToString() : *FPackageName::GetShortName(Linker->LinkerRoot), *Export.ObjectName.ToString())
```

<a id="sym-1122450"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::GetTableKey

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.cpp, строка 24 · function

```
FString UE::DiffWriter::FDiffWriterLinkerLoadHeader::GetTableKey(const FObjectImport & Import)
```

AST · строки 24–30

```
26 Возвращает FString::Printf(TEXT("%s %s.%s"), *Import.ClassName.ToString(), !Import.OuterIndex.IsNull() ? *Linker->ImpExp(Import.OuterIndex).ObjectName.ToString() : TEXT("NULL"), *Import.ObjectName.ToString())
```

<a id="sym-1122451"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::GetTableKey

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.cpp, строка 31 · function

```
FString UE::DiffWriter::FDiffWriterLinkerLoadHeader::GetTableKey(const FName & Name)
```

AST · строки 31–34

```
33 Возвращает *Name.ToString()
```

<a id="sym-1122452"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::GetTableKey

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.cpp, строка 36 · function

```
FString UE::DiffWriter::FDiffWriterLinkerLoadHeader::GetTableKey(FNameEntryId Id)
```

AST · строки 36–39

```
38 Возвращает FName::GetEntry(Id)->GetPlainNameString()
```

<a id="sym-1122453"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::GetTableKeyForIndex

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.cpp, строка 41 · function

```
FString UE::DiffWriter::FDiffWriterLinkerLoadHeader::GetTableKeyForIndex(FPackageIndex Index)
```

AST · строки 41–55

```
43 Если (Index.IsNull())
45   Возвращает TEXT("NULL")
47 Иначе
47   Если (Index.IsExport())
49     Возвращает GetTableKey(Linker->Exp(Index))
51   Иначе
53     Возвращает GetTableKey(Linker->Imp(Index))
```

<a id="sym-1122454"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::CompareTableItem

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.cpp, строка 57 · function

```
bool UE::DiffWriter::FDiffWriterLinkerLoadHeader::CompareTableItem(FDiffWriterLinkerLoadHeader & DestContext,const FName & SourceName,const FName & DestName)
```

Результат определяет оператор == для левого операнда SourceName и правого операнда DestName.

AST · строки 57–61

```
60 Возвращает SourceName == DestName
```

<a id="sym-1122455"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::CompareTableItem

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.cpp, строка 63 · function

```
bool UE::DiffWriter::FDiffWriterLinkerLoadHeader::CompareTableItem(FDiffWriterLinkerLoadHeader & DestContext,FNameEntryId SourceName,FNameEntryId DestName)
```

Результат определяет оператор == для левого операнда SourceName и правого операнда DestName.

AST · строки 63–67

```
66 Возвращает SourceName == DestName
```

<a id="sym-1122456"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::ConvertItemToText

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.cpp, строка 69 · function

```
FString UE::DiffWriter::FDiffWriterLinkerLoadHeader::ConvertItemToText(const FName & Name)
```

Возвращает результат Name.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает Name.ToString()
```

<a id="sym-1122457"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::ConvertItemToText

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.cpp, строка 74 · function

```
FString UE::DiffWriter::FDiffWriterLinkerLoadHeader::ConvertItemToText(FNameEntryId Id)
```

AST · строки 74–77

```
76 Возвращает FName::GetEntry(Id)->GetPlainNameString()
```

<a id="sym-1122458"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::CompareTableItem

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.cpp, строка 79 · function

```
bool UE::DiffWriter::FDiffWriterLinkerLoadHeader::CompareTableItem(FDiffWriterLinkerLoadHeader & DestContext,const FObjectImport & SourceImport,const FObjectImport & DestImport)
```

AST · строки 79–94

```
82 Если (SourceImport.ObjectName != DestImport.ObjectName || SourceImport.ClassName != DestImport.ClassName || SourceImport.ClassPackage != DestImport.ClassPackage || !ComparePackageIndices(DestContext, SourceImport.OuterIndex, DestImport.OuterIndex))
88   Возвращает false
90 Иначе
92   Возвращает true
```

<a id="sym-1122459"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::ConvertItemToText

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.cpp, строка 96 · function

```
FString UE::DiffWriter::FDiffWriterLinkerLoadHeader::ConvertItemToText(const FObjectImport & Import)
```

AST · строки 96–103

```
98 Возвращает FString::Printf( TEXT("%s ClassPackage: %s"), *GetTableKey(Import), *Import.ClassPackage.ToString() )
```

<a id="sym-1122460"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::CompareTableItem

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.cpp, строка 105 · function

```
bool UE::DiffWriter::FDiffWriterLinkerLoadHeader::CompareTableItem(FDiffWriterLinkerLoadHeader & DestContext,const FObjectExport & SourceExport,const FObjectExport & DestExport)
```

AST · строки 105–134

```
108 Если (SourceExport.ObjectName != DestExport.ObjectName || SourceExport.PackageFlags != DestExport.PackageFlags || SourceExport.ObjectFlags != DestExport.ObjectFlags || SourceExport.SerialSize != DestExport.SerialSize || SourceExport.bForcedExport != DestExport.bForcedExport || SourceExport.bNotForClient != DestExport.bNotForClient || SourceExport.bNotForServer != DestExport.bNotForServer || SourceExport.bNotAlwaysLoadedForEditorGame != DestExport.bNotAlwaysLoadedForEditorGame || SourceExport.bIsAsset != DestExport.bIsAsset || SourceExport.bIsInheritedInstance != DestExport.bIsInheritedInstance || SourceExport.bGeneratePublicHash != DestExport.bGeneratePublicHash || !ComparePackageIndices(DestContext, SourceExport.TemplateIndex, DestExport.TemplateIndex) || !ComparePackageIndices(DestContext, SourceExport.OuterIndex, DestExport.OuterIndex) || !ComparePackageIndices(DestContext, SourceExport.ClassIndex, DestExport.ClassIndex) || !ComparePackageIndices(DestContext, SourceExport.SuperIndex, DestExport.SuperIndex))
128   Возвращает false
130 Иначе
132   Возвращает true
```

<a id="sym-1122461"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::IsImportMapIdentical

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.cpp, строка 136 · function

```
bool UE::DiffWriter::FDiffWriterLinkerLoadHeader::IsImportMapIdentical(FDiffWriterLinkerLoadHeader & DestContext)
```

AST · строки 136–154

```
138 Объявляет — FLinkerLoad* SourceLinker = this->Linker;
139 Объявляет — FLinkerLoad* DestLinker = DestContext.Linker;
140 Объявляет — bool bIdentical = (SourceLinker->ImportMap.Num() == DestLinker->ImportMap.Num());
141 Если (bIdentical)
143   Цикл — for (int32 ImportIndex = 0; ImportIndex < SourceLinker->ImportMap.Num(); ++ImportIndex)
145     Если (!CompareTableItem(DestContext, SourceLinker->ImportMap[ImportIndex], DestLinker->ImportMap[ImportIndex]))
148       Записывает в bIdentical значение false
149       Выходит из ближайшего цикла или switch — break;
153 Возвращает bIdentical
```

<a id="sym-1122462"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::ComparePackageIndices

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.cpp, строка 156 · function

```
bool UE::DiffWriter::FDiffWriterLinkerLoadHeader::ComparePackageIndices(FDiffWriterLinkerLoadHeader & DestContext,const FPackageIndex & SourceIndex,const FPackageIndex & DestIndex)
```

AST · строки 156–212

```
159 Если (SourceIndex.IsNull() && DestIndex.IsNull())
161   Возвращает true
163 Объявляет — FDiffWriterLinkerLoadHeader& SourceContext = *this;
164 Объявляет — FLinkerLoad* SourceLinker = SourceContext.Linker;
165 Объявляет — FLinkerLoad* DestLinker = DestContext.Linker;
167 Если (SourceIndex.IsExport() && DestIndex.IsExport())
169   Объявляет — int32 SourceArrayIndex = SourceIndex.ToExport();
170   Объявляет — int32 DestArrayIndex = DestIndex.ToExport();
172   Если (!SourceLinker->ExportMap.IsValidIndex(SourceArrayIndex) || !DestLinker->ExportMap.IsValidIndex(DestArrayIndex))
174     Вызывает LogMessage(ELogVerbosity::Warning, FString::Printf( TEXT("Invalid export indices found, source: %d (of %d), dest: %d (of %d)"), SourceArrayIndex, SourceLinker->ExportMap.Num(), DestArrayIndex, DestLinker->ExportMap.Num()))
177     Возвращает false
180   Объявляет — const FObjectExport& SourceOuterExport = SourceLinker->Exp(SourceIndex);
181   Объявляет — const FObjectExport& DestOuterExport = DestLinker->Exp(DestIndex);
183   Объявляет — FString SourceOuterExportKey = SourceContext.GetTableKey(SourceOuterExport);
184   Объявляет — FString DestOuterExportKey = DestContext.GetTableKey(DestOuterExport);
186   Возвращает SourceOuterExportKey == DestOuterExportKey
189 Если (SourceIndex.IsImport() && DestIndex.IsImport())
191   Объявляет — int32 SourceArrayIndex = SourceIndex.ToImport();
192   Объявляет — int32 DestArrayIndex = DestIndex.ToImport();
194   Если (!SourceLinker->ImportMap.IsValidIndex(SourceArrayIndex) || !DestLinker->ImportMap.IsValidIndex(DestArrayIndex))
196     Вызывает LogMessage(ELogVerbosity::Warning, FString::Printf( TEXT("Invalid import indices found, source: %d (of %d), dest: %d (of %d)"), SourceArrayIndex, SourceLinker->ImportMap.Num(), DestArrayIndex, DestLinker->ImportMap.Num()))
199     Возвращает false
202   Объявляет — const FObjectImport& SourceOuterImport = SourceLinker->Imp(SourceIndex);
203   Объявляет — const FObjectImport& DestOuterImport = DestLinker->Imp(DestIndex);
205   Объявляет — FString SourceOuterImportKey = SourceContext.GetTableKey(SourceOuterImport);
206   Объявляет — FString DestOuterImportKey = DestContext.GetTableKey(DestOuterImport);
208   Возвращает SourceOuterImportKey == DestOuterImportKey
211 Возвращает false
```

<a id="sym-1122463"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::ConvertItemToText

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.cpp, строка 214 · function

```
FString UE::DiffWriter::FDiffWriterLinkerLoadHeader::ConvertItemToText(const FObjectExport & Export)
```

AST · строки 214–230

```
216 Возвращает FString::Printf(TEXT("%s Super: %s, Template: %s, Flags: %d, Size: %lld, PackageFlags: %d, ForcedExport: %d, NotForClient: %d, NotForServer: %d, NotAlwaysLoadedForEditorGame: %d, IsAsset: %d, IsInheritedInstance: %d, GeneratePublicHash: %d"), *GetTableKey(Export), *GetTableKeyForIndex(Export.SuperIndex), *GetTableKeyForIndex(Export.TemplateIndex), (int32)Export.ObjectFlags, Export.SerialSize, Export.PackageFlags, Export.bForcedExport, Export.bNotForClient, Export.bNotForServer, Export.bNotAlwaysLoadedForEditorGame, Export.bIsAsset, Export.bIsInheritedInstance, Export.bGeneratePublicHash)
```

<a id="sym-1122464"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::IsExportMapIdentical

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.cpp, строка 232 · function

```
bool UE::DiffWriter::FDiffWriterLinkerLoadHeader::IsExportMapIdentical(FDiffWriterLinkerLoadHeader & DestContext)
```

AST · строки 232–250

```
234 Объявляет — FLinkerLoad* SourceLinker = this->Linker;
235 Объявляет — FLinkerLoad* DestLinker = DestContext.Linker;
236 Объявляет — bool bIdentical = (SourceLinker->ExportMap.Num() == DestLinker->ExportMap.Num());
237 Если (bIdentical)
239   Цикл — for (int32 ExportIndex = 0; ExportIndex < SourceLinker->ExportMap.Num(); ++ExportIndex)
241     Если (!CompareTableItem(DestContext, SourceLinker->ExportMap[ExportIndex], DestLinker->ExportMap[ExportIndex]))
244       Записывает в bIdentical значение false
245       Выходит из ближайшего цикла или switch — break;
249 Возвращает bIdentical
```

<a id="sym-1122465"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::LogMessage

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.cpp, строка 252 · function

```
void UE::DiffWriter::FDiffWriterLinkerLoadHeader::LogMessage(ELogVerbosity::Type Verbosity,FStringView Message)
```

AST · строки 252–255

```
254 Вызывает DiffOutputRecorder->GetMessageCallback()(Verbosity, Message)
```

<a id="sym-1122466"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::FDiffWriterLinkerLoadHeader

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.h, строка 23 · prototype

```
UE::DiffWriter::FDiffWriterLinkerLoadHeader::FDiffWriterLinkerLoadHeader(FLinkerLoad * InLinker,TSharedRef<FDiffOutputRecorder> InDiffOutputRecorder)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122448)

Комментарий исходника

```
Constructor
```

<a id="sym-1122467"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::GetTableKey

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.h, строка 26 · prototype

```
FString UE::DiffWriter::FDiffWriterLinkerLoadHeader::GetTableKey(const FObjectExport & Export)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122449)

Комментарий исходника

```
API for DumpTableDifferences
```

<a id="sym-1122468"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::GetTableKey

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.h, строка 27 · prototype

```
FString UE::DiffWriter::FDiffWriterLinkerLoadHeader::GetTableKey(const FObjectImport & Import)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122450)

<a id="sym-1122469"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::GetTableKey

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.h, строка 28 · prototype

```
FString UE::DiffWriter::FDiffWriterLinkerLoadHeader::GetTableKey(const FName & Name)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122451)

<a id="sym-1122470"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::GetTableKey

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.h, строка 29 · prototype

```
FString UE::DiffWriter::FDiffWriterLinkerLoadHeader::GetTableKey(FNameEntryId Id)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122452)

<a id="sym-1122471"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::GetTableKeyForIndex

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.h, строка 30 · prototype

```
FString UE::DiffWriter::FDiffWriterLinkerLoadHeader::GetTableKeyForIndex(FPackageIndex Index)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122453)

<a id="sym-1122472"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::ConvertItemToText

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.h, строка 31 · prototype

```
FString UE::DiffWriter::FDiffWriterLinkerLoadHeader::ConvertItemToText(const FObjectExport & Export)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122463)

<a id="sym-1122473"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::ConvertItemToText

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.h, строка 32 · prototype

```
FString UE::DiffWriter::FDiffWriterLinkerLoadHeader::ConvertItemToText(const FName & Name)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122456)

<a id="sym-1122474"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::ConvertItemToText

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.h, строка 33 · prototype

```
FString UE::DiffWriter::FDiffWriterLinkerLoadHeader::ConvertItemToText(FNameEntryId Id)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122457)

<a id="sym-1122475"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::ConvertItemToText

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.h, строка 34 · prototype

```
FString UE::DiffWriter::FDiffWriterLinkerLoadHeader::ConvertItemToText(const FObjectImport & Import)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122459)

<a id="sym-1122476"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::CompareTableItem

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.h, строка 35 · prototype

```
bool UE::DiffWriter::FDiffWriterLinkerLoadHeader::CompareTableItem(FDiffWriterLinkerLoadHeader & DestContext,const FName & SourceName,const FName & DestName)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122454)

<a id="sym-1122477"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::CompareTableItem

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.h, строка 36 · prototype

```
bool UE::DiffWriter::FDiffWriterLinkerLoadHeader::CompareTableItem(FDiffWriterLinkerLoadHeader & DestContext,FNameEntryId SourceName,FNameEntryId DestName)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122455)

<a id="sym-1122478"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::CompareTableItem

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.h, строка 37 · prototype

```
bool UE::DiffWriter::FDiffWriterLinkerLoadHeader::CompareTableItem(FDiffWriterLinkerLoadHeader & DestContext,const FObjectImport & SourceImport,const FObjectImport & DestImport)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122458)

<a id="sym-1122479"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::CompareTableItem

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.h, строка 39 · prototype

```
bool UE::DiffWriter::FDiffWriterLinkerLoadHeader::CompareTableItem(FDiffWriterLinkerLoadHeader & DestContext,const FObjectExport & SourceExport,const FObjectExport & DestExport)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122460)

<a id="sym-1122480"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::ComparePackageIndices

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.h, строка 41 · prototype

```
bool UE::DiffWriter::FDiffWriterLinkerLoadHeader::ComparePackageIndices(FDiffWriterLinkerLoadHeader & DestContext,const FPackageIndex & SourceIndex,const FPackageIndex & DestIndex)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122462)

<a id="sym-1122481"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::IsImportMapIdentical

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.h, строка 43 · prototype

```
bool UE::DiffWriter::FDiffWriterLinkerLoadHeader::IsImportMapIdentical(FDiffWriterLinkerLoadHeader & DestContext)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122461)

<a id="sym-1122482"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::IsExportMapIdentical

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.h, строка 44 · prototype

```
bool UE::DiffWriter::FDiffWriterLinkerLoadHeader::IsExportMapIdentical(FDiffWriterLinkerLoadHeader & DestContext)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122464)

<a id="sym-1122483"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::LogMessage

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.h, строка 45 · prototype

```
void UE::DiffWriter::FDiffWriterLinkerLoadHeader::LogMessage(ELogVerbosity::Type Verbosity,FStringView Message)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122465)

<a id="sym-1122484"></a>

## UE::DiffWriter::FDiffWriterLinkerLoadHeader::GetDiffOutputRecorder

Source/Editor/UnrealEd/Private/Cooker/DiffWriterLinkerLoadHeader.h, строка 46 · function

```
const TSharedRef<FDiffOutputRecorder> & UE::DiffWriter::FDiffWriterLinkerLoadHeader::GetDiffOutputRecorder() const
```

Границы Ctags · строки 46–49

```
48 Возвращает DiffOutputRecorder
```

<a id="sym-1122485"></a>

## UE::DiffWriter::FDiffWriterZenHeader::FDiffWriterZenHeader

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 12 · function

```
UE::DiffWriter::FDiffWriterZenHeader::FDiffWriterZenHeader(FAccumulatorGlobals & InGlobals,TSharedRef<FDiffOutputRecorder> InDiffOutputRecorder,bool bInUseZenStoreForImports,const FPackageData & Package,const FString & AssetFilename,const TCHAR * WhichComparisonPackage)
```

AST · строки 12–29

```
15 Инициализирует — : Globals(InGlobals) , DiffOutputRecorder(MoveTemp(InDiffOutputRecorder)) , bUseZenStoreForImports(bInUseZenStoreForImports)
19 Объявляет — FString ErrorMessage;
20 Записывает в PackageHeader значение FZenPackageHeader::MakeView(FMemoryView(Package.Data, Package.Size), ErrorMessage)
21 Если (!ErrorMessage.IsEmpty())
23   Вызывает DiffOutputRecorder->GetMessageCallback()(ELogVerbosity::Warning, FString::Printf( TEXT("%s: header is different, but cannot display differences. Package data for %s is invalid: %s"), *AssetFilename, WhichComparisonPackage, *ErrorMessage))
26   Записывает в PackageHeader значение FZenPackageHeader()
27   Записывает в bValid значение false
```

<a id="sym-1122486"></a>

## UE::DiffWriter::FDiffWriterZenHeader::IsValid

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 31 · function

```
bool UE::DiffWriter::FDiffWriterZenHeader::IsValid() const
```

AST · строки 31–34

```
33 Возвращает bValid
```

<a id="sym-1122487"></a>

## UE::DiffWriter::FDiffWriterZenHeader::GetPackageHeader

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 36 · function

```
const FZenPackageHeader & UE::DiffWriter::FDiffWriterZenHeader::GetPackageHeader() const
```

Границы Ctags · строки 36–39

```
38 Возвращает PackageHeader
```

<a id="sym-1122488"></a>

## UE::DiffWriter::FDiffWriterZenHeader::GetObjectIndexPathName

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 41 · function

```
FStringView UE::DiffWriter::FDiffWriterZenHeader::GetObjectIndexPathName(FPackageObjectIndex PackageObjectIndex)
```

AST с фрагментами · строки 41–114

```
43 Объявляет — FString* PathName = &ObjectIndexPathNames.FindOrAdd(PackageObjectIndex);
44 Если (!PathName->IsEmpty())
46   Возвращает *PathName
49 Если (PackageObjectIndex.IsExport())
51   Объявляет — uint32 ExportIndex = PackageObjectIndex.ToExport();
52   Если (!PackageHeader.ExportMap.IsValidIndex(ExportIndex))
54     Записывает в *PathName значение TEXT("InvalidExport")
55     Возвращает *PathName
57   Объявляет — const FExportMapEntry& Export = PackageHeader.ExportMap[ExportIndex];
58   Если (Export.OuterIndex.IsNull())
60     Вызывает PackageHeader.NameMap.GetName(Export.ObjectName).ToString(*PathName)
62   Иначе
64     Записывает в *PathName значение TEXT("<Cycle>")
65     Объявляет — FStringView ParentText = GetObjectIndexPathName(Export.OuterIndex);
67     Записывает в PathName значение ObjectIndexPathNames.Find(PackageObjectIndex)
68     Вызывает check(PathName)
69     Записывает в *PathName значение ParentText
70     Вызывает PathName->AppendChar('/')
71     Вызывает PackageHeader.NameMap.GetName(Export.ObjectName).AppendString(*PathName)
74 Иначе
74   Если (PackageObjectIndex.IsScriptImport())
76     Объявляет — FPackageStoreOptimizer::FScriptObjectData* ObjectData = Globals.ScriptObjectsMap.Find(PackageObjectIndex);
77     Если (ObjectData)
79       Записывает в *PathName значение ObjectData->FullName
81     Иначе
83       Записывает в *PathName значение FString::Printf(TEXT("<UnknownScriptImport:%" UINT64_FMT ">"), PackageObjectIndex.Value())
86   Иначе
86     Если (PackageObjectIndex.IsPackageImport())
88       Объявляет — FPackageImportReference Ref = PackageObjectIndex.ToPackageImportRef();
89       Если (PackageHeader.ImportedPackageNames.IsValidIndex(Ref.GetImportedPackageIndex()))
91         Объявляет — FName PackageName = PackageHeader.ImportedPackageNames[Ref.GetImportedPackageIndex()];
92         Объявляет — FZenPackageExportsForDiff& PackageExports = ImportedPackageExports.FindOrAdd(PackageName);
93         Вызывает PackageExports.Initialize(Globals, PackageName, bUseZenStoreForImports)
94         Объявляет — uint64 ExportHash = PackageHeader.ImportedPublicExportHashes[Ref.GetImportedPublicExportHashIndex()];
95         Объявляет — FStringView ExportName = PackageExports.GetExportPackageRelativePath(ExportHash);
96         Если (ExportName.StartsWith('/'))
98           Вызывает ExportName.RightChopInline(1)
100         Записывает в *PathName значение FString::Printf(TEXT("%s.%.*s"), *WriteToString<256>(PackageName), ExportName.Len(), ExportName.GetData())
103       Иначе
105         Записывает в *PathName значение TEXT("<UnknownPackageImport>")
108     Иначе
110       Вызывает check(PackageObjectIndex.IsNull())
111       Записывает в *PathName значение TEXT("NULL")
113 Возвращает *PathName
```

<a id="sym-1122489"></a>

## UE::DiffWriter::FDiffWriterZenHeader::IsNameMapIdentical

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 116 · function

```
bool UE::DiffWriter::FDiffWriterZenHeader::IsNameMapIdentical(const TArray<FName> & SourceNames,const TArray<FName> & DestNames,TArray<FString> & OutSourceStrings,TArray<FString> & OutDestStrings)
```

AST · строки 116–178

```
121 Объявляет — int32 NumSourceNames = SourceNames.Num();
122 Если (NumSourceNames == DestNames.Num())
124   Объявляет — bool bPermutationEqual = true;
125   Цикл — for (int32 Index = 0; Index < NumSourceNames; ++Index)
127     Если (SourceNames[Index].GetDisplayIndex() != DestNames[Index].GetDisplayIndex())
129       Записывает в bPermutationEqual значение false
130       Выходит из ближайшего цикла или switch — break;
134   Если (bPermutationEqual)
136     Возвращает true
142 Вызывает OutSourceStrings.Reset(NumSourceNames)
143 Вызывает OutDestStrings.Reset(DestNames.Num())
144 Перебор — for (FName Name : SourceNames)
146   Вызывает OutSourceStrings.Add(Name.ToString())
148 Перебор — for (FName Name : DestNames)
150   Вызывает OutDestStrings.Add(Name.ToString())
153 Объявляет — auto StringSortByNoCaseThenCase = [](const FString& A, const FString& B) { int32 NoCase = A.Compare(B, ESearchCase::IgnoreCase); if (NoCase != 0) { return NoCase < 0; } int32 Case = A.Compare(B, ESearchCase::CaseSensitive); return Case < 0; };
163 Вызывает Algo::Sort(OutSourceStrings, StringSortByNoCaseThenCase)
164 Вызывает Algo::Sort(OutDestStrings, StringSortByNoCaseThenCase)
166 Если (NumSourceNames != DestNames.Num())
168   Возвращает false
170 Цикл — for (int32 Index = 0; Index < NumSourceNames; ++Index)
172   Если (OutSourceStrings[Index].Compare(OutDestStrings[Index], ESearchCase::CaseSensitive) != 0)
174     Возвращает false
177 Возвращает true
```

<a id="sym-1122490"></a>

## UE::DiffWriter::FDiffWriterZenHeader::IsNameMapIdentical::__anon7fd8d0930102

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 154 · function

```
UE::DiffWriter::FDiffWriterZenHeader::IsNameMapIdentical::__anon7fd8d0930102(const FString& A, const FString& B)
```

Лямбда AST · строки 154–162

```
153 Захват лямбды — []
155 Объявляет — int32 NoCase = A.Compare(B, ESearchCase::IgnoreCase);
156 Если (NoCase != 0)
158   Возвращает NoCase < 0
160 Объявляет — int32 Case = A.Compare(B, ESearchCase::CaseSensitive);
161 Возвращает Case < 0
```

<a id="sym-1122491"></a>

## UE::DiffWriter::FDiffWriterZenHeader::GetTableKey

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 180 · function

```
FString UE::DiffWriter::FDiffWriterZenHeader::GetTableKey(const FString & Id)
```

AST · строки 180–183

```
182 Возвращает Id
```

<a id="sym-1122492"></a>

## UE::DiffWriter::FDiffWriterZenHeader::CompareTableItem

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 185 · function

```
bool UE::DiffWriter::FDiffWriterZenHeader::CompareTableItem(FDiffWriterZenHeader & DestContext,const FString & SourceName,const FString & DestName)
```

AST · строки 185–189

```
188 Возвращает SourceName.Compare(DestName, ESearchCase::CaseSensitive) == 0
```

<a id="sym-1122493"></a>

## UE::DiffWriter::FDiffWriterZenHeader::ConvertItemToText

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 191 · function

```
FString UE::DiffWriter::FDiffWriterZenHeader::ConvertItemToText(const FString & Id)
```

AST · строки 191–194

```
193 Возвращает Id
```

<a id="sym-1122494"></a>

## UE::DiffWriter::FDiffWriterZenHeader::IsImportMapIdentical

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 196 · function

```
bool UE::DiffWriter::FDiffWriterZenHeader::IsImportMapIdentical(FDiffWriterZenHeader & DestContext)
```

AST · строки 196–213

```
198 Объявляет — int32 NumImports = PackageHeader.ImportMap.Num();
199 Если (NumImports != DestContext.PackageHeader.ImportMap.Num())
201   Возвращает false
204 Цикл — for (int32 Index = 0; Index < NumImports; ++Index)
206   Если (!CompareTableItem(DestContext, PackageHeader.ImportMap[Index], DestContext.PackageHeader.ImportMap[Index]))
209     Возвращает false
212 Возвращает true
```

<a id="sym-1122495"></a>

## UE::DiffWriter::FDiffWriterZenHeader::GetTableKey

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 215 · function

```
FString UE::DiffWriter::FDiffWriterZenHeader::GetTableKey(FPackageObjectIndex Id)
```

AST · строки 215–220

```
219 Возвращает FString(GetObjectIndexPathName(Id))
```

<a id="sym-1122496"></a>

## UE::DiffWriter::FDiffWriterZenHeader::CompareTableItem

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 222 · function

```
bool UE::DiffWriter::FDiffWriterZenHeader::CompareTableItem(FDiffWriterZenHeader & DestContext,const FPackageObjectIndex & SourceIndex,const FPackageObjectIndex & DestIndex)
```

AST · строки 222–248

```
225 Если (SourceIndex.IsImport())
227   Если (!DestIndex.IsImport())
229     Возвращает false
233   Возвращает GetObjectIndexPathName(SourceIndex) == DestContext.GetObjectIndexPathName(DestIndex)
235 Иначе
235   Если (SourceIndex.IsExport())
237     Если (!DestIndex.IsExport())
239       Возвращает false
241     Возвращает GetObjectIndexPathName(SourceIndex) == DestContext.GetObjectIndexPathName(DestIndex)
243   Иначе
245     Вызывает check(SourceIndex.IsNull())
246     Возвращает DestIndex.IsNull()
```

<a id="sym-1122497"></a>

## UE::DiffWriter::FDiffWriterZenHeader::ConvertItemToText

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 250 · function

```
FString UE::DiffWriter::FDiffWriterZenHeader::ConvertItemToText(FPackageObjectIndex Id)
```

AST · строки 250–253

```
252 Возвращает FString(GetObjectIndexPathName(Id))
```

<a id="sym-1122498"></a>

## UE::DiffWriter::FDiffWriterZenHeader::IsExportMapIdentical

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 255 · function

```
bool UE::DiffWriter::FDiffWriterZenHeader::IsExportMapIdentical(FDiffWriterZenHeader & DestContext)
```

AST · строки 255–272

```
257 Объявляет — int32 NumExports = PackageHeader.ExportMap.Num();
258 Если (NumExports != DestContext.PackageHeader.ExportMap.Num())
260   Возвращает false
263 Цикл — for (int32 ExportIndex = 0; ExportIndex < NumExports; ++ExportIndex)
265   Объявляет — FZenHeaderIndexIntoExportMap ExportIndexStruct{ ExportIndex };
266   Если (!CompareTableItem(DestContext, ExportIndexStruct, ExportIndexStruct))
268     Возвращает false
271 Возвращает true
```

<a id="sym-1122499"></a>

## UE::DiffWriter::FDiffWriterZenHeader::GetTableKey

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 274 · function

```
FString UE::DiffWriter::FDiffWriterZenHeader::GetTableKey(const FZenHeaderIndexIntoExportMap & Index)
```

AST · строки 274–277

```
276 Возвращает FString(GetObjectIndexPathName(FPackageObjectIndex::FromExportIndex(Index.Index)))
```

<a id="sym-1122500"></a>

## UE::DiffWriter::FDiffWriterZenHeader::CompareTableItem

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 279 · function

```
bool UE::DiffWriter::FDiffWriterZenHeader::CompareTableItem(FDiffWriterZenHeader & DestContext,const FZenHeaderIndexIntoExportMap & SourceExportIndex,const FZenHeaderIndexIntoExportMap & DestExportIndex)
```

AST · строки 279–303

```
282 Если (!PackageHeader.ExportMap.IsValidIndex(SourceExportIndex.Index) || !DestContext.PackageHeader.ExportMap.IsValidIndex(DestExportIndex.Index))
285   Возвращает false
287 Объявляет — const FExportMapEntry& SourceExport = PackageHeader.ExportMap[SourceExportIndex.Index];
288 Объявляет — const FExportMapEntry& DestExport = DestContext.PackageHeader.ExportMap[DestExportIndex.Index];
291 Если (SourceExport.CookedSerialSize != DestExport.CookedSerialSize)
291   Возвращает false
292 Если (PackageHeader.NameMap.GetName(SourceExport.ObjectName) != DestContext.PackageHeader.NameMap.GetName(DestExport.ObjectName))
293   Возвращает false
294 Если (!CompareTableItem(DestContext, SourceExport.OuterIndex, DestExport.OuterIndex))
294   Возвращает false
295 Если (!CompareTableItem(DestContext, SourceExport.ClassIndex, DestExport.ClassIndex))
295   Возвращает false
296 Если (!CompareTableItem(DestContext, SourceExport.SuperIndex, DestExport.SuperIndex))
296   Возвращает false
297 Если (!CompareTableItem(DestContext, SourceExport.TemplateIndex, DestExport.TemplateIndex))
297   Возвращает false
298 Если (SourceExport.PublicExportHash != DestExport.PublicExportHash)
298   Возвращает false
299 Если (SourceExport.ObjectFlags != DestExport.ObjectFlags)
299   Возвращает false
300 Если (SourceExport.FilterFlags != DestExport.FilterFlags)
300   Возвращает false
302 Возвращает true
```

<a id="sym-1122501"></a>

## UE::DiffWriter::FDiffWriterZenHeader::ConvertItemToText

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 305 · function

```
FString UE::DiffWriter::FDiffWriterZenHeader::ConvertItemToText(const FZenHeaderIndexIntoExportMap & Index)
```

AST с фрагментами · строки 305–325

```
307 Если (!PackageHeader.ExportMap.IsValidIndex(Index.Index))
309   Возвращает TEXT("<InvalidExport>")
311 Объявляет — const FExportMapEntry& Export = PackageHeader.ExportMap[Index.Index];
312 Объявляет — FString ClassName = FString(GetObjectIndexPathName(Export.ClassIndex));
313 Объявляет — FString PathName = FString(GetObjectIndexPathName(FPackageObjectIndex::FromExportIndex(Index.Index)));
314 Объявляет — FString SuperName = FString(GetObjectIndexPathName(Export.SuperIndex));
315 Объявляет — FString TemplateName = FString(GetObjectIndexPathName(Export.TemplateIndex));
317 Возвращает FString::Printf(TEXT("%s %s Super: %s, Template: %s, Flags: %d, Size: %" INT64_FMT ", FilterFlags: %d"), *ClassName, *PathName, *SuperName, *TemplateName, (int32)Export.ObjectFlags, Export.CookedSerialSize, (int32)Export.FilterFlags)
```

<a id="sym-1122502"></a>

## UE::DiffWriter::FDiffWriterZenHeader::IsExportBundlesIdentical

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 327 · function

```
bool UE::DiffWriter::FDiffWriterZenHeader::IsExportBundlesIdentical(FDiffWriterZenHeader & DestContext)
```

AST · строки 327–343

```
329 Объявляет — int32 NumBundles = PackageHeader.ExportBundleEntries.Num();
330 Если (NumBundles != DestContext.PackageHeader.ExportBundleEntries.Num())
332   Возвращает false
335 Цикл — for (int32 BundleIndex = 0; BundleIndex < NumBundles; ++BundleIndex)
337   Если (!IsExportBundleIdentical(DestContext, BundleIndex))
339     Возвращает false
342 Возвращает true
```

<a id="sym-1122503"></a>

## UE::DiffWriter::FDiffWriterZenHeader::IsExportBundleIdentical

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 345 · function

```
bool UE::DiffWriter::FDiffWriterZenHeader::IsExportBundleIdentical(FDiffWriterZenHeader & DestContext,int32 Index)
```

AST · строки 345–356

```
347 Если (!PackageHeader.ExportBundleEntries.IsValidIndex(Index) || !DestContext.PackageHeader.ExportBundleEntries.IsValidIndex(Index))
350   Возвращает false
352 Объявляет — const FExportBundleEntry& Src = PackageHeader.ExportBundleEntries[Index];
353 Объявляет — const FExportBundleEntry& Dest = DestContext.PackageHeader.ExportBundleEntries[Index];
354 Возвращает Src.LocalExportIndex == Dest.LocalExportIndex && Src.CommandType == Dest.CommandType
```

<a id="sym-1122504"></a>

## UE::DiffWriter::FDiffWriterZenHeader::ConvertExportBundleToText

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 358 · function

```
FString UE::DiffWriter::FDiffWriterZenHeader::ConvertExportBundleToText(int32 Index)
```

AST · строки 358–366

```
360 Если (!PackageHeader.ExportBundleEntries.IsValidIndex(Index))
362   Возвращает TEXT("<InvalidIndex>")
364 Объявляет — const FExportBundleEntry& Entry = PackageHeader.ExportBundleEntries[Index];
365 Возвращает FString::Printf(TEXT("[%d,%d]"), Entry.LocalExportIndex, Entry.CommandType)
```

<a id="sym-1122505"></a>

## UE::DiffWriter::FDiffWriterZenHeader::IsDependencyBundlesIdentical

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 368 · function

```
bool UE::DiffWriter::FDiffWriterZenHeader::IsDependencyBundlesIdentical(FDiffWriterZenHeader & DestContext)
```

AST · строки 368–384

```
370 Объявляет — int32 NumBundles = PackageHeader.DependencyBundleHeaders.Num();
371 Если (NumBundles != DestContext.PackageHeader.DependencyBundleHeaders.Num())
373   Возвращает false
376 Цикл — for (int32 BundleIndex = 0; BundleIndex < NumBundles; ++BundleIndex)
378   Если (!IsDependencyBundleIdentical(DestContext, BundleIndex))
380     Возвращает false
383 Возвращает true
```

<a id="sym-1122506"></a>

## UE::DiffWriter::FDiffWriterZenHeader::IsDependencyBundleIdentical

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 386 · function

```
bool UE::DiffWriter::FDiffWriterZenHeader::IsDependencyBundleIdentical(FDiffWriterZenHeader & DestContext,int32 Index)
```

AST · строки 386–432

```
388 Если (!PackageHeader.DependencyBundleHeaders.IsValidIndex(Index) || !DestContext.PackageHeader.DependencyBundleHeaders.IsValidIndex(Index))
391   Возвращает false
393 Объявляет — const FDependencyBundleHeader& SrcHeader = PackageHeader.DependencyBundleHeaders[Index];
394 Объявляет — const FDependencyBundleHeader& DestHeader = DestContext.PackageHeader.DependencyBundleHeaders[Index];
395 Если (SrcHeader.FirstEntryIndex == -1)
397   Возвращает DestHeader.FirstEntryIndex == -1
399 Если (DestHeader.FirstEntryIndex == -1)
401   Возвращает false
403 Объявляет — TArrayView<const FDependencyBundleEntry> SrcEntries = PackageHeader.DependencyBundleEntries;
404 Объявляет — TArrayView<const FDependencyBundleEntry> DestEntries = DestContext.PackageHeader.DependencyBundleEntries;
405 Объявляет — int32 SrcIndex = SrcHeader.FirstEntryIndex;
406 Объявляет — int32 DestIndex = DestHeader.FirstEntryIndex;
407 Цикл — for (uint32 FromType = 0; FromType < (uint32)FExportBundleEntry::ExportCommandType_Count; ++FromType)
409   Цикл — for (uint32 ToType = 0; ToType < (uint32)FExportBundleEntry::ExportCommandType_Count; ++ToType)
411     Объявляет — int32 EntryCount = SrcHeader.EntryCount[FromType][ToType];
412     Если (EntryCount != DestHeader.EntryCount[FromType][ToType])
414       Возвращает false
416     Цикл — for (int32 IndexWithinEntry = 0; IndexWithinEntry < EntryCount; ++IndexWithinEntry)
418       Если (SrcIndex >= SrcEntries.Num() || DestIndex >= DestEntries.Num())
420         Возвращает false
422       Если (SrcEntries[SrcIndex].LocalImportOrExportIndex != DestEntries[DestIndex].LocalImportOrExportIndex)
424         Возвращает false
426       Операция — ++SrcIndex
427       Операция — ++DestIndex
431 Возвращает true
```

<a id="sym-1122507"></a>

## UE::DiffWriter::FDiffWriterZenHeader::ConvertDependencyBundleToText

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 434 · function

```
FString UE::DiffWriter::FDiffWriterZenHeader::ConvertDependencyBundleToText(int32 Index)
```

AST · строки 434–477

```
436 Если (!PackageHeader.DependencyBundleEntries.IsValidIndex(Index))
438   Возвращает TEXT("<InvalidIndex>")
440 Объявляет — TStringBuilder<256> Result;
442 Объявляет — const FDependencyBundleHeader& BundleHeader = PackageHeader.DependencyBundleHeaders[Index];
443 Объявляет — TArrayView<const FDependencyBundleEntry> Entries = PackageHeader.DependencyBundleEntries;
444 Объявляет — int32 EntryIndex = BundleHeader.FirstEntryIndex;
445 Цикл — for (uint32 FromType = 0; FromType < (uint32)FExportBundleEntry::ExportCommandType_Count; ++FromType)
447   Цикл — for (uint32 ToType = 0; ToType < (uint32)FExportBundleEntry::ExportCommandType_Count; ++ToType)
449     Операция — Result << TEXT("[")
450     Объявляет — int32 CountWithinEntry = BundleHeader.EntryCount[FromType][ToType];
451     Если (Entries.IsValidIndex(EntryIndex) && CountWithinEntry > 0)
453       Цикл — for (int32 IndexWithinEntry = 0; IndexWithinEntry < CountWithinEntry; ++IndexWithinEntry)
455         Если (Entries.IsValidIndex(EntryIndex))
457           Объявляет — FPackageIndex PackageIndex = Entries[EntryIndex].LocalImportOrExportIndex;
458           Если (PackageIndex.IsExport())
460             Операция — Result << TEXT("Export[") << PackageIndex.ToExport() << TEXT("]")
462           Иначе
464             Операция — Result << TEXT("Import[") << PackageIndex.ToImport() << TEXT("]")
466           Операция — Result << ","
467           Операция — ++EntryIndex
470       Вызывает Result.RemoveSuffix(1)
472     Операция — Result << TEXT("],")
475 Вызывает Result.RemoveSuffix(1)
476 Возвращает FString(Result)
```

<a id="sym-1122508"></a>

## UE::DiffWriter::FDiffWriterZenHeader::LogMessage

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 479 · function

```
void UE::DiffWriter::FDiffWriterZenHeader::LogMessage(ELogVerbosity::Type Verbosity,FStringView Message)
```

AST · строки 479–482

```
481 Вызывает DiffOutputRecorder->GetMessageCallback()(Verbosity, Message)
```

<a id="sym-1122509"></a>

## UE::DiffWriter::FZenPackageExportsForDiff::Initialize

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 484 · function

```
void UE::DiffWriter::FZenPackageExportsForDiff::Initialize(FAccumulatorGlobals & Globals,FName InPackageName,bool bUseZenStore)
```

AST · строки 484–502

```
486 Если (!PackageName.IsNone())
488   Завершает вызов без значения
490 Записывает в PackageName значение InPackageName
491 Вызывает ExportPaths.Reset()
492 Если (bUseZenStore)
494   Если (TryInitializeFromZenStore(Globals))
496     Завершает вызов без значения
501 Операция — (void) TryInitializeFromMemory(Globals)
```

<a id="sym-1122510"></a>

## UE::DiffWriter::FZenPackageExportsForDiff::TryInitializeFromZenStore

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 504 · function

```
bool UE::DiffWriter::FZenPackageExportsForDiff::TryInitializeFromZenStore(FAccumulatorGlobals & Globals)
```

AST · строки 504–600

```
506 Если (!Globals.PackageWriter)
508   Возвращает false
511 Объявляет — FPackageId PackageId = FPackageId::FromName(PackageName);
512 Объявляет — IPackageWriter::FPackageInfo PackageInfo;
513 Объявляет — uint16 MultiOutputIndex = 0;
514 Записывает в PackageInfo.ChunkId значение CreateIoChunkId(PackageId.Value(), MultiOutputIndex, EIoChunkType::ExportBundleData)
515 Объявляет — ICookedPackageWriter::FPreviousCookedBytesData PackageBytes;
516 Если (!Globals.PackageWriter->GetPreviousCookedBytes(PackageInfo, PackageBytes))
518   Возвращает false
520 Объявляет — FString Error;
521 Объявляет — FZenPackageHeader PackageHeader = FZenPackageHeader::MakeView( FMemoryView(PackageBytes.Data.Get(), PackageBytes.Size), Error);
523 Если (!Error.IsEmpty())
525   Возвращает false
528 Объявляет — TArray<FString> LocalPackageRelativePaths;
529 Объявляет — FString EmptyPath;
530 Объявляет — FString UnknownImportPath(TEXT("<UnknownImportInOtherPackage>"));
531 Объявляет — FString InvalidExportIndex(TEXT("<InvalidExportIndex>"));
532 Объявляет — FString InvalidCycleText(TEXT("<Cycle>"));
533 Объявляет — TFunction<const FString& (FPackageObjectIndex)> FindOrConstructPackageRelativePath;
534 Записывает в FindOrConstructPackageRelativePath значение [&FindOrConstructPackageRelativePath /** Recursive calls */, &LocalPackageRelativePaths, &PackageHeader, &EmptyPath, &UnknownImportPath, &InvalidExportIndex, &InvalidCycleText] (FPackageObjectIndex Index) -> const FString& { if (Index.IsNull()) { return EmptyPath; } if (Index.IsExport()) { uint32 ExportIndex = Index.ToExport(); if (!LocalPackageRelativePaths.IsValidIndex(ExportIndex)) { return InvalidExportIndex; } FString& PackageRelativePath = LocalPackageRelativePaths[ExportIndex]; if (!PackageRelativePath.IsEmpty()) { return PackageRelativePath; } // Avoid cycles by setting ObjectName before the recursive call to FindOrConstructPackageRelativePath PackageRelativePath = InvalidCycleText; check(PackageHeader.ExportMap.IsValidIndex(ExportIndex)); // LocalExportNames is the same length and was checked above const FExportMapEntry& Export = PackageHeader.ExportMap[ExportIndex]; FName LeafName; if (!PackageHeader.NameMap.TryGetName(Export.ObjectName, LeafName) || LeafName.IsNone()) { PackageRelativePath = InvalidExportIndex; return PackageRelativePath; } const FString& ParentPackageRelativePath = FindOrConstructPackageRelativePath(Export.OuterIndex); // Every path name is ParentPath (even if empty) + / + LeafName. PackageRelativePaths when parent is empty start with / PackageRelativePath = ParentPackageRelativePath; PackageRelativePath.Append(TEXT("/")); LeafName.AppendString(PackageRelativePath); // Down-case the path names to match the behavior for the path names constructed from UObjects in memory // by FPackageStoreOptimizer::AppendPathForPublicExportHash PackageRelativePath.ToLowerInline(); return PackageRelativePath; } else { return UnknownImportPath; } }
585 Объявляет — uint32 NumExports = static_cast<uint32>(PackageHeader.ExportMap.Num());
586 Вызывает LocalPackageRelativePaths.SetNum(NumExports)
587 Цикл — for (uint32 ExportIndex = 0; ExportIndex < NumExports; ++ExportIndex)
589   Вызывает FindOrConstructPackageRelativePath(FPackageObjectIndex::FromExportIndex(ExportIndex))
592 Вызывает ExportPaths.Reserve(NumExports)
593 Цикл — for (uint32 ExportIndex = 0; ExportIndex < NumExports; ++ExportIndex)
595   Объявляет — const FExportMapEntry& Export = PackageHeader.ExportMap[ExportIndex];
596   Вызывает ExportPaths.Add(Export.PublicExportHash, LocalPackageRelativePaths[ExportIndex])
599 Возвращает true
```

<a id="sym-1122511"></a>

## UE::DiffWriter::FZenPackageExportsForDiff::TryInitializeFromZenStore::__anon7fd8d0930202

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 538 · function

```
const FString & UE::DiffWriter::FZenPackageExportsForDiff::TryInitializeFromZenStore::__anon7fd8d0930202(FPackageObjectIndex Index)
```

Лямбда AST · строки 538–583

```
535 Захват лямбды — [&FindOrConstructPackageRelativePath /** Recursive calls */, &LocalPackageRelativePaths, &PackageHeader, &EmptyPath, &UnknownImportPath, &InvalidExportIndex, &InvalidCycleText]
539 Если (Index.IsNull())
541   Возвращает EmptyPath
543 Если (Index.IsExport())
545   Объявляет — uint32 ExportIndex = Index.ToExport();
546   Если (!LocalPackageRelativePaths.IsValidIndex(ExportIndex))
548     Возвращает InvalidExportIndex
550   Объявляет — FString& PackageRelativePath = LocalPackageRelativePaths[ExportIndex];
551   Если (!PackageRelativePath.IsEmpty())
553     Возвращает PackageRelativePath
556   Записывает в PackageRelativePath значение InvalidCycleText
558   Вызывает check(PackageHeader.ExportMap.IsValidIndex(ExportIndex))
559   Объявляет — const FExportMapEntry& Export = PackageHeader.ExportMap[ExportIndex];
560   Объявляет — FName LeafName;
561   Если (!PackageHeader.NameMap.TryGetName(Export.ObjectName, LeafName) || LeafName.IsNone())
563     Записывает в PackageRelativePath значение InvalidExportIndex
564     Возвращает PackageRelativePath
566   Объявляет — const FString& ParentPackageRelativePath = FindOrConstructPackageRelativePath(Export.OuterIndex);
569   Записывает в PackageRelativePath значение ParentPackageRelativePath
570   Вызывает PackageRelativePath.Append(TEXT("/"))
571   Вызывает LeafName.AppendString(PackageRelativePath)
575   Вызывает PackageRelativePath.ToLowerInline()
577   Возвращает PackageRelativePath
579 Иначе
581   Возвращает UnknownImportPath
```

<a id="sym-1122512"></a>

## UE::DiffWriter::FZenPackageExportsForDiff::TryInitializeFromMemory

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 602 · function

```
bool UE::DiffWriter::FZenPackageExportsForDiff::TryInitializeFromMemory(FAccumulatorGlobals & Globals)
```

AST · строки 602–624

```
604 Объявляет — UPackage* Package = FindPackage(nullptr, *WriteToString<256>(PackageName));
605 Если (!Package)
607   Возвращает false
612 Вызывает ForEachObjectWithOuter(Package, [this](UObject* Object) { TStringBuilder<256> PackageRelativePath; FPackageStoreOptimizer::AppendPathForPublicExportHash(Object, PackageRelativePath); uint64 PublicExportHash; if (FPackageStoreOptimizer::TryGetPublicExportHash(PackageRelativePath, PublicExportHash)) { ExportPaths.Add(PublicExportHash, FString(PackageRelativePath)); } }, EGetObjectsFlags::IncludeNestedObjects)
623 Возвращает true
```

<a id="sym-1122513"></a>

## UE::DiffWriter::FZenPackageExportsForDiff::TryInitializeFromMemory::__anon7fd8d0930302

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 613 · function

```
UE::DiffWriter::FZenPackageExportsForDiff::TryInitializeFromMemory::__anon7fd8d0930302(UObject* Object)
```

Лямбда AST · строки 613–621

```
612 Захват лямбды — [this]
614 Объявляет — TStringBuilder<256> PackageRelativePath;
615 Вызывает FPackageStoreOptimizer::AppendPathForPublicExportHash(Object, PackageRelativePath)
616 Объявляет — uint64 PublicExportHash;
617 Если (FPackageStoreOptimizer::TryGetPublicExportHash(PackageRelativePath, PublicExportHash))
619   Вызывает ExportPaths.Add(PublicExportHash, FString(PackageRelativePath))
```

<a id="sym-1122514"></a>

## UE::DiffWriter::FZenPackageExportsForDiff::GetExportPackageRelativePath

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.cpp, строка 626 · function

```
FStringView UE::DiffWriter::FZenPackageExportsForDiff::GetExportPackageRelativePath(uint64 PublicExportHash)
```

AST с фрагментами · строки 626–634

```
628 Объявляет — FString& ExportPath = ExportPaths.FindOrAdd(PublicExportHash);
629 Если (ExportPath.IsEmpty())
631   Записывает в ExportPath значение FString::Printf(TEXT("<UnknownExport.%" UINT64_FMT ">"), PublicExportHash)
633 Возвращает ExportPath
```

<a id="sym-1122515"></a>

## UE::DiffWriter::FZenPackageExportsForDiff::Initialize

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 20 · prototype

```
void UE::DiffWriter::FZenPackageExportsForDiff::Initialize(FAccumulatorGlobals & Globals,FName InPackageName,bool bUseZenStore)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122509)

<a id="sym-1122516"></a>

## UE::DiffWriter::FZenPackageExportsForDiff::GetExportPackageRelativePath

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 21 · prototype

```
FStringView UE::DiffWriter::FZenPackageExportsForDiff::GetExportPackageRelativePath(uint64 PublicExportHash)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122514)

<a id="sym-1122517"></a>

## UE::DiffWriter::FZenPackageExportsForDiff::TryInitializeFromZenStore

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 24 · prototype

```
bool UE::DiffWriter::FZenPackageExportsForDiff::TryInitializeFromZenStore(FAccumulatorGlobals & Globals)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122510)

<a id="sym-1122518"></a>

## UE::DiffWriter::FZenPackageExportsForDiff::TryInitializeFromMemory

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 25 · prototype

```
bool UE::DiffWriter::FZenPackageExportsForDiff::TryInitializeFromMemory(FAccumulatorGlobals & Globals)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122512)

<a id="sym-1122519"></a>

## UE::DiffWriter::FDiffWriterZenHeader::FDiffWriterZenHeader

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 47 · prototype

```
UE::DiffWriter::FDiffWriterZenHeader::FDiffWriterZenHeader(FAccumulatorGlobals & InGlobals,TSharedRef<FDiffOutputRecorder> InDiffOutputRecorder,bool bInUseZenStoreForImports,const FPackageData & Package,const FString & AssetFilename,const TCHAR * WhichComparisonPackage)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122485)

Комментарий исходника

```
Constructor and simple data readers
```

<a id="sym-1122520"></a>

## UE::DiffWriter::FDiffWriterZenHeader::IsValid

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 50 · prototype

```
bool UE::DiffWriter::FDiffWriterZenHeader::IsValid() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122486)

<a id="sym-1122521"></a>

## UE::DiffWriter::FDiffWriterZenHeader::GetPackageHeader

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 51 · prototype

```
const FZenPackageHeader & UE::DiffWriter::FDiffWriterZenHeader::GetPackageHeader() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122487)

<a id="sym-1122522"></a>

## UE::DiffWriter::FDiffWriterZenHeader::GetObjectIndexPathName

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 54 · prototype

```
FStringView UE::DiffWriter::FDiffWriterZenHeader::GetObjectIndexPathName(FPackageObjectIndex PackageObjectIndex)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122488)

Комментарий исходника

```
Optional data loaded on demand
```

<a id="sym-1122523"></a>

## UE::DiffWriter::FDiffWriterZenHeader::IsNameMapIdentical

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 57 · prototype

```
bool UE::DiffWriter::FDiffWriterZenHeader::IsNameMapIdentical(const TArray<FName> & SourceNames,const TArray<FName> & DestNames,TArray<FString> & OutSourceStrings,TArray<FString> & OutDestStrings)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122489)

Комментарий исходника

```
API for DumpTableDifferences
```

<a id="sym-1122524"></a>

## UE::DiffWriter::FDiffWriterZenHeader::GetTableKey

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 59 · prototype

```
FString UE::DiffWriter::FDiffWriterZenHeader::GetTableKey(const FString & Id)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122491)

<a id="sym-1122525"></a>

## UE::DiffWriter::FDiffWriterZenHeader::CompareTableItem

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 60 · prototype

```
bool UE::DiffWriter::FDiffWriterZenHeader::CompareTableItem(FDiffWriterZenHeader & DestContext,const FString & SourceText,const FString & DestText)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122492)

<a id="sym-1122526"></a>

## UE::DiffWriter::FDiffWriterZenHeader::ConvertItemToText

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 61 · prototype

```
FString UE::DiffWriter::FDiffWriterZenHeader::ConvertItemToText(const FString & Id)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122493)

<a id="sym-1122527"></a>

## UE::DiffWriter::FDiffWriterZenHeader::IsImportMapIdentical

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 63 · prototype

```
bool UE::DiffWriter::FDiffWriterZenHeader::IsImportMapIdentical(FDiffWriterZenHeader & DestContext)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122494)

<a id="sym-1122528"></a>

## UE::DiffWriter::FDiffWriterZenHeader::GetTableKey

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 64 · prototype

```
FString UE::DiffWriter::FDiffWriterZenHeader::GetTableKey(FPackageObjectIndex Id)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122495)

<a id="sym-1122529"></a>

## UE::DiffWriter::FDiffWriterZenHeader::CompareTableItem

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 65 · prototype

```
bool UE::DiffWriter::FDiffWriterZenHeader::CompareTableItem(FDiffWriterZenHeader & DestContext,const FPackageObjectIndex & SourceIndex,const FPackageObjectIndex & DestIndex)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122496)

<a id="sym-1122530"></a>

## UE::DiffWriter::FDiffWriterZenHeader::ConvertItemToText

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 67 · prototype

```
FString UE::DiffWriter::FDiffWriterZenHeader::ConvertItemToText(FPackageObjectIndex Id)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122497)

<a id="sym-1122531"></a>

## UE::DiffWriter::FDiffWriterZenHeader::IsExportMapIdentical

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 69 · prototype

```
bool UE::DiffWriter::FDiffWriterZenHeader::IsExportMapIdentical(FDiffWriterZenHeader & DestContext)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122498)

<a id="sym-1122532"></a>

## UE::DiffWriter::FDiffWriterZenHeader::GetTableKey

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 70 · prototype

```
FString UE::DiffWriter::FDiffWriterZenHeader::GetTableKey(const FZenHeaderIndexIntoExportMap & Id)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122499)

<a id="sym-1122533"></a>

## UE::DiffWriter::FDiffWriterZenHeader::CompareTableItem

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 71 · prototype

```
bool UE::DiffWriter::FDiffWriterZenHeader::CompareTableItem(FDiffWriterZenHeader & DestContext,const FZenHeaderIndexIntoExportMap & SourceExport,const FZenHeaderIndexIntoExportMap & DestExport)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122500)

<a id="sym-1122534"></a>

## UE::DiffWriter::FDiffWriterZenHeader::ConvertItemToText

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 73 · prototype

```
FString UE::DiffWriter::FDiffWriterZenHeader::ConvertItemToText(const FZenHeaderIndexIntoExportMap & Id)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122501)

<a id="sym-1122535"></a>

## UE::DiffWriter::FDiffWriterZenHeader::IsExportBundlesIdentical

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 75 · prototype

```
bool UE::DiffWriter::FDiffWriterZenHeader::IsExportBundlesIdentical(FDiffWriterZenHeader & DestContext)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122502)

<a id="sym-1122536"></a>

## UE::DiffWriter::FDiffWriterZenHeader::IsExportBundleIdentical

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 76 · prototype

```
bool UE::DiffWriter::FDiffWriterZenHeader::IsExportBundleIdentical(FDiffWriterZenHeader & DestContext,int32 Index)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122503)

<a id="sym-1122537"></a>

## UE::DiffWriter::FDiffWriterZenHeader::ConvertExportBundleToText

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 77 · prototype

```
FString UE::DiffWriter::FDiffWriterZenHeader::ConvertExportBundleToText(int32 Index)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122504)

<a id="sym-1122538"></a>

## UE::DiffWriter::FDiffWriterZenHeader::IsDependencyBundlesIdentical

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 79 · prototype

```
bool UE::DiffWriter::FDiffWriterZenHeader::IsDependencyBundlesIdentical(FDiffWriterZenHeader & DestContext)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122505)

<a id="sym-1122539"></a>

## UE::DiffWriter::FDiffWriterZenHeader::IsDependencyBundleIdentical

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 80 · prototype

```
bool UE::DiffWriter::FDiffWriterZenHeader::IsDependencyBundleIdentical(FDiffWriterZenHeader & DestContext,int32 Index)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122506)

<a id="sym-1122540"></a>

## UE::DiffWriter::FDiffWriterZenHeader::ConvertDependencyBundleToText

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 81 · prototype

```
FString UE::DiffWriter::FDiffWriterZenHeader::ConvertDependencyBundleToText(int32 Index)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122507)

<a id="sym-1122541"></a>

## UE::DiffWriter::FDiffWriterZenHeader::LogMessage

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 83 · prototype

```
void UE::DiffWriter::FDiffWriterZenHeader::LogMessage(ELogVerbosity::Type Verbosity,FStringView Message)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122508)

<a id="sym-1122542"></a>

## UE::DiffWriter::FDiffWriterZenHeader::GetDiffOutputRecorder

Source/Editor/UnrealEd/Private/Cooker/DiffWriterZenHeader.h, строка 85 · function

```
const TSharedRef<FDiffOutputRecorder> & UE::DiffWriter::FDiffWriterZenHeader::GetDiffOutputRecorder() const
```

Границы Ctags · строки 85–88

```
87 Возвращает DiffOutputRecorder
```

<a id="sym-1122543"></a>

## FExternalCookOnTheFlyServer::FExternalCookOnTheFlyServer

Source/Editor/UnrealEd/Private/Cooker/ExternalCookOnTheFlyServer.cpp, строка 35 · function

```
FExternalCookOnTheFlyServer::FExternalCookOnTheFlyServer()
```

AST · строки 35–48

```
36 Инициализирует — : CookOnTheFlyModule(FModuleManager::LoadModuleChecked<UE::Cook::ICookOnTheFlyModule>(TEXT("CookOnTheFly"))) , AssetRegistry(FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get()) , ServiceId(GenerateServiceId())
40 Записывает в MessageEndpoint значение FMessageEndpoint::Builder("FCookOnTheFly") .Handling<FZenCookOnTheFlyRegisterServiceMessage>(this, &FExternalCookOnTheFlyServer::HandleRegisterServiceMessage) .ReceivingOnThread(ENamedThreads::GameThread)
44 Если (MessageEndpoint.IsValid())
46   Вызывает MessageEndpoint->Subscribe<FZenCookOnTheFlyRegisterServiceMessage>()
```

<a id="sym-1122544"></a>

## FExternalCookOnTheFlyServer::~FExternalCookOnTheFlyServer

Source/Editor/UnrealEd/Private/Cooker/ExternalCookOnTheFlyServer.cpp, строка 50 · function

```
FExternalCookOnTheFlyServer::~FExternalCookOnTheFlyServer()
```

AST · строки 50–53

```
52 Вызывает AssetRegistry.OnAssetUpdatedOnDisk().RemoveAll(this)
```

<a id="sym-1122545"></a>

## FExternalCookOnTheFlyServer::HandleRegisterServiceMessage

Source/Editor/UnrealEd/Private/Cooker/ExternalCookOnTheFlyServer.cpp, строка 55 · function

```
void FExternalCookOnTheFlyServer::HandleRegisterServiceMessage(const FZenCookOnTheFlyRegisterServiceMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 55–76

```
57 Если (Message.ServiceId != ServiceId)
59   Вызывает UE_LOGF(LogCookOnTheFly, Verbose, "Rejecting service from %ls", *Context->GetSender().ToString())
60   Завершает вызов без значения
62 Вызывает UE_LOGF(LogCookOnTheFly, Verbose, "Accepting service from %ls", *Context->GetSender().ToString())
63 Объявляет — UE::Cook::FCookOnTheFlyHostOptions HostOptions;
64 Вызывает HostOptions.Hosts.Add(FString::Printf(TEXT("127.0.0.1:%d"), Message.Port))
66 Записывает в CookOnTheFlyServerConnection значение CookOnTheFlyModule.ConnectToServer(HostOptions)
67 Если (CookOnTheFlyServerConnection)
69   Вызывает UE_LOGF(LogCookOnTheFly, Display, "Connected to server")
70   Вызывает AssetRegistry.OnAssetUpdatedOnDisk().AddRaw(this, &FExternalCookOnTheFlyServer::AssetUpdatedOnDisk)
72 Иначе
74   Вызывает UE_LOGF(LogCookOnTheFly, Warning, "Failed connecting to server")
```

<a id="sym-1122546"></a>

## FExternalCookOnTheFlyServer::Tick

Source/Editor/UnrealEd/Private/Cooker/ExternalCookOnTheFlyServer.cpp, строка 78 · function

```
void FExternalCookOnTheFlyServer::Tick(float DeltaSeconds)
```

AST · строки 78–107

```
81 Объявляет — FScopeLock _(&AllPackagesToRecookCritical);
82 Если (!AllPackagesToRecook.IsEmpty())
84   Объявляет — TArray<FPackageId> PackageIdsToRecook;
85   Вызывает PackageIdsToRecook.Reserve(AllPackagesToRecook.Num())
86   Перебор — for (FName PackageName : AllPackagesToRecook)
88     Вызывает PackageIdsToRecook.Add(FPackageId::FromName(PackageName))
90   Вызывает AllPackagesToRecook.Empty()
92   Объявляет — UE::Cook::FCookOnTheFlyRequest Request(UE::Cook::ECookOnTheFlyMessage::RecookPackages);
93   Вызывает Request.SetBodyTo(UE::ZenCookOnTheFly::Messaging::FRecookPackagesRequest{ MoveTemp(PackageIdsToRecook) })
94   Объявляет — UE::Cook::FCookOnTheFlyResponse Response = CookOnTheFlyServerConnection->SendRequest(Request).Get();
95   Если (!Response.IsOk())
97     Вызывает UE_LOGF(LogCookOnTheFly, Warning, "Failed to send RecookPackages request")
101 Если (CookOnTheFlyServerConnection && !CookOnTheFlyServerConnection->IsConnected())
103   Вызывает AssetRegistry.OnAssetUpdatedOnDisk().RemoveAll(this)
104   Вызывает CookOnTheFlyServerConnection.Reset()
105   Вызывает UE_LOGF(LogCookOnTheFly, Display, "Disconnected from server")
```

<a id="sym-1122547"></a>

## FExternalCookOnTheFlyServer::IsTickable

Source/Editor/UnrealEd/Private/Cooker/ExternalCookOnTheFlyServer.cpp, строка 109 · function

```
bool FExternalCookOnTheFlyServer::IsTickable() const
```

Возвращает результат CookOnTheFlyServerConnection.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает CookOnTheFlyServerConnection.IsValid()
```

<a id="sym-1122548"></a>

## FExternalCookOnTheFlyServer::AssetUpdatedOnDisk

Source/Editor/UnrealEd/Private/Cooker/ExternalCookOnTheFlyServer.cpp, строка 114 · function

```
void FExternalCookOnTheFlyServer::AssetUpdatedOnDisk(const FAssetData & AssetData)
```

AST · строки 114–139

```
116 Объявляет — FScopeLock _(&AllPackagesToRecookCritical);
117 Если (AllPackagesToRecook.Contains(AssetData.PackageName))
119   Завершает вызов без значения
122 Объявляет — TArray<FName> ModifiedPackagesToRecurse;
123 Вызывает ModifiedPackagesToRecurse.Push(AssetData.PackageName)
124 Вызывает AllPackagesToRecook.Add(AssetData.PackageName)
125 Цикл с условием — while (!ModifiedPackagesToRecurse.IsEmpty())
127   Объявляет — FName ModifiedPackage = ModifiedPackagesToRecurse.Pop(EAllowShrinking::No);
128   Объявляет — TArray<FName> Referencers;
129   Вызывает AssetRegistry.GetReferencers(ModifiedPackage, Referencers, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::EDependencyQuery::Hard)
130   Перебор — for (FName Referencer : Referencers)
132     Если (!AllPackagesToRecook.Contains(Referencer))
134       Вызывает ModifiedPackagesToRecurse.Push(Referencer)
135       Вызывает AllPackagesToRecook.Add(Referencer)
```

<a id="sym-1122549"></a>

## FExternalCookOnTheFlyServer::GenerateServiceId

Source/Editor/UnrealEd/Private/Cooker/ExternalCookOnTheFlyServer.cpp, строка 141 · function

```
FString FExternalCookOnTheFlyServer::GenerateServiceId()
```

AST · строки 141–150

```
143 Объявляет — TStringBuilder<256> ServiceIdString;
144 Вызывает ServiceIdString.Append(FPlatformProcess::UserName())
145 Вызывает ServiceIdString.Append("@")
146 Вызывает ServiceIdString.Append(FPlatformProcess::ComputerName())
147 Вызывает ServiceIdString.Append(":")
148 Вызывает FPathViews::ToAbsolutePath(FPaths::GetProjectFilePath(), ServiceIdString)
149 Возвращает FMD5::HashBytes((unsigned char*)*ServiceIdString, ServiceIdString.Len() * sizeof(TCHAR))
```

<a id="sym-1122550"></a>

## FExternalCookOnTheFlyServer::FExternalCookOnTheFlyServer

Source/Editor/UnrealEd/Private/Cooker/ExternalCookOnTheFlyServer.h, строка 29 · prototype

```
FExternalCookOnTheFlyServer::FExternalCookOnTheFlyServer()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122543)

<a id="sym-1122551"></a>

## FExternalCookOnTheFlyServer::~FExternalCookOnTheFlyServer

Source/Editor/UnrealEd/Private/Cooker/ExternalCookOnTheFlyServer.h, строка 30 · prototype

```
FExternalCookOnTheFlyServer::~FExternalCookOnTheFlyServer()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122544)

<a id="sym-1122552"></a>

## FExternalCookOnTheFlyServer::HandleRegisterServiceMessage

Source/Editor/UnrealEd/Private/Cooker/ExternalCookOnTheFlyServer.h, строка 31 · prototype

```
void FExternalCookOnTheFlyServer::HandleRegisterServiceMessage(const FZenCookOnTheFlyRegisterServiceMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122545)

<a id="sym-1122553"></a>

## FExternalCookOnTheFlyServer::GenerateServiceId

Source/Editor/UnrealEd/Private/Cooker/ExternalCookOnTheFlyServer.h, строка 33 · prototype

```
FString FExternalCookOnTheFlyServer::GenerateServiceId()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122549)

<a id="sym-1122554"></a>

## FExternalCookOnTheFlyServer::Tick

Source/Editor/UnrealEd/Private/Cooker/ExternalCookOnTheFlyServer.h, строка 36 · prototype

```
void FExternalCookOnTheFlyServer::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122546)

<a id="sym-1122555"></a>

## FExternalCookOnTheFlyServer::IsTickable

Source/Editor/UnrealEd/Private/Cooker/ExternalCookOnTheFlyServer.h, строка 37 · prototype

```
bool FExternalCookOnTheFlyServer::IsTickable() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122547)

<a id="sym-1122556"></a>

## FExternalCookOnTheFlyServer::GetStatId

Source/Editor/UnrealEd/Private/Cooker/ExternalCookOnTheFlyServer.h, строка 38 · function

```
TStatId FExternalCookOnTheFlyServer::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает TStatId()
```

<a id="sym-1122557"></a>

## FExternalCookOnTheFlyServer::AssetUpdatedOnDisk

Source/Editor/UnrealEd/Private/Cooker/ExternalCookOnTheFlyServer.h, строка 40 · prototype

```
void FExternalCookOnTheFlyServer::AssetUpdatedOnDisk(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122548)

<a id="sym-1122558"></a>

## FZenCookOnTheFlyRegisterServiceMessage::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Private/Cooker/ExternalCookOnTheFlyServer.h, строка 54 · prototype

```
FZenCookOnTheFlyRegisterServiceMessage::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1122559"></a>

## UE::Cook::TFifoSet::Add

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 29 · prototype

```
void UE::Cook::TFifoSet::Add(TNotNull<T> Key)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122573)

Комментарий исходника

```
Add Key to the container if it does not already exist.
nullptr is a special value and is not permitted in the container.
```

<a id="sym-1122560"></a>

## UE::Cook::TFifoSet::Remove

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 31 · prototype

```
int32 UE::Cook::TFifoSet::Remove(const T & Key)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122574)

Комментарий исходника

```
Remove Key if it exists in the container and return 1 if it does, else 0.
```

<a id="sym-1122561"></a>

## UE::Cook::TFifoSet::Contains

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 32 · prototype

```
bool UE::Cook::TFifoSet::Contains(const T & Key) const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122575)

<a id="sym-1122562"></a>

## UE::Cook::TFifoSet::Pop

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 34 · prototype

```
T UE::Cook::TFifoSet::Pop()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122576)

Комментарий исходника

```
Remove and return the oldest element in the container. Returns null if empty.
```

<a id="sym-1122563"></a>

## UE::Cook::TFifoSet::Empty

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 35 · prototype

```
void UE::Cook::TFifoSet::Empty()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122577)

<a id="sym-1122564"></a>

## UE::Cook::TFifoSet::Num

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 36 · prototype

```
int32 UE::Cook::TFifoSet::Num() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122578)

<a id="sym-1122565"></a>

## UE::Cook::TFifoSet::IsEmpty

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 37 · prototype

```
bool UE::Cook::TFifoSet::IsEmpty() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122579)

<a id="sym-1122566"></a>

## UE::Cook::TFifoSet::FIterator::FIterator

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 43 · prototype

```
UE::Cook::TFifoSet::FIterator::FIterator(const TFifoSet<T> & InSet,int32 InIndex)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122581)

<a id="sym-1122567"></a>

## UE::Cook::TFifoSet::FIterator::operator !=

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 46 · prototype

```
bool UE::Cook::TFifoSet::FIterator::operator !=(const FIterator & Other) const
```

Комментарий исходника

```
Used only in range for. Assumes that Other is an iterator from the same set.
```

<a id="sym-1122568"></a>

## UE::Cook::TFifoSet::FIterator::operator *

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 47 · prototype

```
const T & UE::Cook::TFifoSet::FIterator::operator *() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122583)

<a id="sym-1122569"></a>

## UE::Cook::TFifoSet::FIterator::operator ++

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 48 · prototype

```
FIterator & UE::Cook::TFifoSet::FIterator::operator ++()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122584)

<a id="sym-1122570"></a>

## UE::Cook::begin

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 55 · function

```
FIterator UE::Cook::begin(const TFifoSet<T> & Set)
```

AST · строки 55–58

```
57 Возвращает TFifoSet<T>::FIterator(Set, -1)
```

<a id="sym-1122571"></a>

## UE::Cook::end

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 59 · function

```
FIterator UE::Cook::end(const TFifoSet<T> & Set)
```

AST · строки 59–62

```
61 Возвращает TFifoSet<T>::FIterator(Set, Set.PopOrder.Num())
```

<a id="sym-1122572"></a>

## UE::Cook::TFifoSet::ReIndex

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 63 · prototype

```
void UE::Cook::TFifoSet::ReIndex()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122580)

<a id="sym-1122573"></a>

## UE::Cook::TFifoSet::Add

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 71 · function

```
void UE::Cook::TFifoSet::Add(TNotNull<T> Key)
```

AST · строки 71–101

```
73 Объявляет — int32* StoredIndex = &KeyToIndex.FindOrAdd(Key, PopOrder.Num());
74 Если (*StoredIndex < PopOrder.Num())
77   Завершает вызов без значения
80 Если (PopOrder.Num() == PopOrder.Max() && PopOrder.Max() > 0)
84   Объявляет — constexpr int32 MinimumRatioToBeWorthReIndex = 2;
85   Если (KeyToIndex.Num() * MinimumRatioToBeWorthReIndex < PopOrder.Max())
87     Вызывает ReIndex()
90     Записывает в StoredIndex значение KeyToIndex.Find(Key)
91     Вызывает check(StoredIndex != nullptr)
95     Записывает в *StoredIndex значение PopOrder.Num()
100 Вызывает PopOrder.Add(Key)
```

<a id="sym-1122574"></a>

## UE::Cook::TFifoSet::Remove

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 104 · function

```
int32 UE::Cook::TFifoSet::Remove(const T & Key)
```

AST · строки 104–114

```
106 Объявляет — int32 Index;
107 Если (KeyToIndex.RemoveAndCopyValue(Key, Index))
109   Вызывает check(PopOrder[Index] == Key)
110   Записывает в PopOrder[Index] значение nullptr
111   Возвращает 1
113 Возвращает 0
```

<a id="sym-1122575"></a>

## UE::Cook::TFifoSet::Contains

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 117 · function

```
bool UE::Cook::TFifoSet::Contains(const T & Key) const
```

Возвращает результат KeyToIndex.Contains с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает KeyToIndex.Contains(Key)
```

<a id="sym-1122576"></a>

## UE::Cook::TFifoSet::Pop

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 123 · function

```
T UE::Cook::TFifoSet::Pop()
```

AST · строки 123–141

```
125 Цикл с условием — while (NextPop < PopOrder.Num())
127   Если (!PopOrder[NextPop])
129     Операция — ++NextPop
130     Переходит к следующей итерации — continue;
132   Объявляет — T Result = MoveTemp(PopOrder[NextPop]);
133   Записывает в PopOrder[NextPop] значение nullptr
134   Объявляет — int32 StoredIndex = 0;
135   Объявляет — bool bRemoved = KeyToIndex.RemoveAndCopyValue(Result, StoredIndex);
136   Вызывает check(bRemoved && StoredIndex == NextPop)
137   Операция — ++NextPop
138   Возвращает Result
140 Возвращает nullptr
```

<a id="sym-1122577"></a>

## UE::Cook::TFifoSet::Empty

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 144 · function

```
void UE::Cook::TFifoSet::Empty()
```

AST · строки 144–149

```
146 Вызывает KeyToIndex.Empty()
147 Вызывает PopOrder.Empty()
148 Записывает в NextPop значение 0
```

<a id="sym-1122578"></a>

## UE::Cook::TFifoSet::Num

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 152 · function

```
int32 UE::Cook::TFifoSet::Num() const
```

Возвращает результат KeyToIndex.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает KeyToIndex.Num()
```

<a id="sym-1122579"></a>

## UE::Cook::TFifoSet::IsEmpty

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 158 · function

```
bool UE::Cook::TFifoSet::IsEmpty() const
```

Возвращает результат KeyToIndex.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает KeyToIndex.IsEmpty()
```

<a id="sym-1122580"></a>

## UE::Cook::TFifoSet::ReIndex

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 164 · function

```
void UE::Cook::TFifoSet::ReIndex()
```

AST · строки 164–182

```
168 Объявляет — TArray<T> NewPopOrder;
169 Вызывает NewPopOrder.Reserve(KeyToIndex.Num())
170 Перебор — for (const T& Key : PopOrder)
172   Если (Key)
174     Объявляет — int32* Index = KeyToIndex.Find(Key);
175     Вызывает check(Index != nullptr)
176     Записывает в *Index значение NewPopOrder.Num()
177     Вызывает NewPopOrder.Add(Key)
180 Записывает в PopOrder значение MoveTemp(NewPopOrder)
181 Записывает в NextPop значение 0
```

<a id="sym-1122581"></a>

## UE::Cook::TFifoSet::FIterator::FIterator

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 185 · function

```
UE::Cook::TFifoSet::FIterator::FIterator(const TFifoSet<T> & InSet,int32 InIndex)
```

Границы Ctags с фрагментами · строки 185–193

```
189 Если (Index < 0)
191   Вызывает this->operator++()
```

<a id="sym-1122582"></a>

## UE::Cook::TFifoSet::FIterator::operator !=

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 196 · function

```
bool UE::Cook::TFifoSet::FIterator::operator !=(const TFifoSet<T>::FIterator & Other) const
```

Результат определяет оператор != для левого операнда Index и правого операнда Other.Index.

Границы Ctags · строки 196–199

```
198 Возвращает Index != Other.Index
```

<a id="sym-1122583"></a>

## UE::Cook::TFifoSet::FIterator::operator *

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 202 · function

```
const T & UE::Cook::TFifoSet::FIterator::operator *() const
```

Возвращает результат индексирования Set.PopOrder значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Set.PopOrder.

Границы Ctags · строки 202–205

```
204 Возвращает Set.PopOrder[Index]
```

<a id="sym-1122584"></a>

## UE::Cook::TFifoSet::FIterator::operator ++

Source/Editor/UnrealEd/Private/Cooker/FifoSet.h, строка 208 · function

```
TFifoSet<T>::FIterator & UE::Cook::TFifoSet::FIterator::operator ++()
```

Границы Ctags · строки 208–217

```
210 Вызывает check(Index < Set.PopOrder.Num())
211 Операция — ++Index
212 Цикл с условием — while (Index < Set.PopOrder.Num() && Set.PopOrder[Index] == nullptr)
214   Операция — ++Index
216 Возвращает *this
```

<a id="sym-1122585"></a>

## FFifoSetTest::RunTest

Source/Editor/UnrealEd/Private/Cooker/FifoSetTest.cpp, строка 12 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFifoSetTest,"System.Core.Cooker.FifoSet",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FFifoSetTest::RunTest(const FString & Parameters)
```

AST · строки 12–131

```
14 Объявляет — using namespace UE::Cook;
16 Объявляет — int32 NumKeySet = 1000;
19 Объявляет — int32 NumKeyBuffer = NumKeySet + 1;
20 Объявляет — TArray<int32> KeyBuffer;
21 Вызывает KeyBuffer.SetNum(NumKeyBuffer)
22 Цикл — for (int32 Index = 0; Index < NumKeyBuffer; ++Index)
24   Записывает в KeyBuffer[Index] значение Index
31 Объявляет — TArray<int32*> Keys;
32 Вызывает Keys.SetNum(NumKeySet)
33 Цикл — for (int32 Index = 0; Index < NumKeySet; ++Index)
35   Объявляет — int32 BufferIndex = (NumKeySet / 2) + ((Index % 2) ? -1 : 1) * ((Index + 2) / 2);
36   Вызывает check(0 <= BufferIndex && BufferIndex < NumKeyBuffer)
37   Записывает в Keys[Index] значение &KeyBuffer[BufferIndex]
40 Объявляет — TFifoSet<int32*> Set;
43 Объявляет — int32 NumKeys = 100;
44 Цикл — for (int32 Index = 0; Index < NumKeys; ++Index)
46   Вызывает Set.Add(Keys[Index])
48 Объявляет — int32 Index = 0;
49 Перебор — for (int32* Iter : Set)
51   Вызывает TestEqual(TEXT("Adds followed by Pops iteration is in order"), Iter, Keys[Index])
52   Операция — ++Index
54 Цикл — for (Index = 0; Index < NumKeys; ++Index)
56   Объявляет — int32* Key = Set.Pop();
57   Вызывает TestEqual(TEXT("Adds followed by Pops keep order"), Key, Keys[Index])
59 Вызывает TestTrue(TEXT("Adds followed by Pops return the set to empty"), Set.IsEmpty())
62 Объявляет — int32 Batch;
63 Цикл — for (Batch = 0; Batch < NumKeys; ++Batch)
65   Вызывает Set.Add(Keys[2 * Batch])
66   Вызывает Set.Add(Keys[2 * Batch + 1])
67   Объявляет — int32* Popped = Set.Pop();
68   Вызывает TestEqual(TEXT("Interleaved Adds and Pops keep order"), Popped, Keys[Batch])
70 Записывает в Index значение NumKeys
71 Перебор — for (int32* Iter : Set)
73   Вызывает TestEqual(TEXT("Interleaved Adds and Pops iteration is in order"), Iter, Keys[Index])
74   Операция — ++Index
76 Цикл — for (Index = NumKeys; Index < 2*NumKeys; ++Index)
78   Объявляет — int32* Key = Set.Pop();
79   Вызывает TestEqual(TEXT("Interleaved Adds and Pops keep order"), Key, Keys[Index])
81 Вызывает TestTrue(TEXT("Interleaved Adds and Pops return the set to empty"), Set.IsEmpty())
84 Цикл — for (Batch = 0; Batch < NumKeys; ++Batch)
86   Вызывает Set.Add(Keys[2 * Batch])
87   Вызывает Set.Add(Keys[2 * Batch + 1])
88   Вызывает TestEqual(TEXT("Interleaved Adds and Removes remove successfully"), Set.Remove(Keys[Batch]), 1)
90 Записывает в Index значение NumKeys
91 Перебор — for (int32* Iter : Set)
93   Вызывает TestEqual(TEXT("Interleaved Adds and Removes iteration is in order"), Iter, Keys[Index])
94   Операция — ++Index
96 Записывает в Index значение NumKeys
97 Цикл — for (Batch = 0; Batch < NumKeys; ++Batch)
99   Объявляет — int32* Key = Set.Pop();
100   Вызывает TestEqual(TEXT("Interleaved Adds and Removes keep order"), Key, Keys[Index])
101   Операция — ++Index
103 Вызывает TestTrue(TEXT("Interleaved Adds and Removes return the set to empty"), Set.IsEmpty())
106 Объявляет — int32 NumKeysSmall = 5;
107 Цикл — for (Index = 0; Index < NumKeysSmall; ++Index)
109   Вызывает Set.Add(Keys[Index])
111 Вызывает Set.Add(Keys[0])
112 Вызывает TestEqual(TEXT("Add of an existing item does not change num"), Set.Num(), NumKeysSmall)
113 Записывает в Index значение 0
114 Перебор — for (int32* Iter : Set)
116   Вызывает TestEqual(TEXT("Add of an existing item does not change order"), Iter, Keys[Index])
117   Операция — ++Index
120 Вызывает Set.Empty()
121 Вызывает TestEqual(TEXT("Empty clears Num -> 0"), Set.Num(), 0)
122 Вызывает TestEqual(TEXT("Empty clears IsEmpty -> true"), Set.IsEmpty(), true)
123 Записывает в Index значение 0
124 Перебор — for (int32* Iter : Set)
126   Операция — ++Index
128 Вызывает TestEqual(TEXT("Empty clears iteration -> empty"), Index == 0, true)
130 Возвращает true
```

<a id="sym-1122586"></a>

## UE::Cook::FGlobalCookArtifact::FGlobalCookArtifact

Source/Editor/UnrealEd/Private/Cooker/GlobalCookArtifact.cpp, строка 33 · function

```
UE::Cook::FGlobalCookArtifact::FGlobalCookArtifact(UCookOnTheFlyServer & InCOTFS)
```

AST · строки 33–36

```
34 Инициализирует — : COTFS(InCOTFS)
35 Пустое тело функции.
```

<a id="sym-1122587"></a>

## UE::Cook::FGlobalCookArtifact::GetArtifactName

Source/Editor/UnrealEd/Private/Cooker/GlobalCookArtifact.cpp, строка 38 · function

```
FString UE::Cook::FGlobalCookArtifact::GetArtifactName() const
```

AST · строки 38–41

```
40 Возвращает FString(TEXT("global"))
```

<a id="sym-1122588"></a>

## UE::Cook::FGlobalCookArtifact::CalculateCurrentSettings

Source/Editor/UnrealEd/Private/Cooker/GlobalCookArtifact.cpp, строка 49 · function

```
FConfigFile UE::Cook::FGlobalCookArtifact::CalculateCurrentSettings(ICookInfo & CookInfo,const ITargetPlatform * TargetPlatform)
```

AST · строки 49–137

```
51 Объявляет — TMap<FName, FString> CookSettingStrings;
52 Объявляет — const FName NAME_CookMode(TEXT("CookMode"));
54 Объявляет — TArray<FModuleStatus> Modules;
55 Вызывает FModuleManager::Get().QueryModules(Modules)
56 Вызывает Modules.Sort([](const FModuleStatus& A, const FModuleStatus& B) { return A.FilePath.Compare(B.FilePath, ESearchCase::IgnoreCase) < 0; })
60 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
62 Вызывает CookSettingStrings.Add(FName(TEXT("Version")), TEXT("21F52B9EDD4D456AB1AF381CA172BD28"))
63 Вызывает CookSettingStrings.Add(FName(TEXT("LegacyBuildDependencies")), ::LexToString(COTFS.bLegacyBuildDependencies))
64 Вызывает CookSettingStrings.Add(FName(TEXT("DependencyTrackingEnabled")), ::LexToString(COTFS.bDependencyTrackingEnabled))
66 Если (!COTFS.bLegacyBuildDependencies)
70   Вызывает CookSettingStrings.Add(FName(TEXT("CookIncrementalVersion")), CookIncrementalVersion.ToString())
71   Вызывает CookSettingStrings.Add(FName(TEXT("ProjectCookIncrementalVersion")), ProjectCookIncrementalVersion.ToString())
73 Иначе
78   Если (COTFS.bLegacyIterativeCalculateExe)
80     Объявляет — FString InvalidModule;
81     Объявляет — bool bValid = true;
82     Объявляет — FXxHash64Builder Hasher;
83     Объявляет — TArray<uint8> Buffer;
84     Перебор — for (FModuleStatus& ModuleStatus : Modules)
86       Объявляет — TUniquePtr<IFileHandle> FileHandle(PlatformFile.OpenRead(*ModuleStatus.FilePath));
87       Если (!FileHandle)
89         Записывает в InvalidModule значение ModuleStatus.FilePath
90         Выходит из ближайшего цикла или switch — break;
92       Объявляет — int64 FileSize = FileHandle->Size();
93       Вызывает Buffer.SetNumUninitialized(FileSize, EAllowShrinking::No)
94       Если (!FileHandle->Read(Buffer.GetData(), FileSize))
96         Записывает в InvalidModule значение ModuleStatus.FilePath
97         Выходит из ближайшего цикла или switch — break;
99       Вызывает Hasher.Update(Buffer.GetData(), FileSize)
101     Если (InvalidModule.IsEmpty())
103       Вызывает CookSettingStrings.Add(ExecutableHashName, FString(*WriteToString<64>(Hasher.Finalize())))
105     Иначе
107       Вызывает CookSettingStrings.Add(ExecutableHashInvalidModuleName, InvalidModule)
112 Если (CookInfo.GetCookType() == ECookType::ByTheBook)
114   Вызывает CookSettingStrings.Add(NAME_CookMode, TEXT("CookByTheBook"))
115   Вызывает CookSettingStrings.Add(FName(TEXT("DLCName")), CookInfo.GetDLCName())
116   Если (!CookInfo.GetDLCName().IsEmpty() || !CookInfo.GetCreateReleaseVersion().IsEmpty())
118     Вызывает CookSettingStrings.Add(FName(TEXT("BasedOnReleaseVersion")), CookInfo.GetBasedOnReleaseVersion())
121 Иначе
123   Вызывает check(CookInfo.GetCookType() == ECookType::OnTheFly)
124   Вызывает CookSettingStrings.Add(NAME_CookMode, TEXT("CookOnTheFly"))
127 Вызывает CookSettingStrings.Add(FName(TEXT_CookInProgress), TEXT("true"))
129 Объявляет — FConfigSection ConfigSection;
130 Объявляет — FConfigFile ConfigFile;
131 Перебор — for (TPair<FName, FString>& CurrentSetting : CookSettingStrings)
133   Вызывает ConfigSection.Add(CurrentSetting.Key, FConfigValue(MoveTemp(CurrentSetting.Value)))
135 Вызывает ConfigFile.Add(TEXT_CookSettings, MoveTemp(ConfigSection))
136 Возвращает ConfigFile
```

<a id="sym-1122589"></a>

## UE::Cook::FGlobalCookArtifact::CalculateCurrentSettings::__anonb6b5b5520102

Source/Editor/UnrealEd/Private/Cooker/GlobalCookArtifact.cpp, строка 57 · function

```
UE::Cook::FGlobalCookArtifact::CalculateCurrentSettings::__anonb6b5b5520102(const FModuleStatus& A, const FModuleStatus& B)
```

Лямбда AST · строки 57–59

```
56 Захват лямбды — []
58 Возвращает A.FilePath.Compare(B.FilePath, ESearchCase::IgnoreCase) < 0
```

<a id="sym-1122590"></a>

## UE::Cook::FGlobalCookArtifact::CompareSettings

Source/Editor/UnrealEd/Private/Cooker/GlobalCookArtifact.cpp, строка 139 · function

```
void UE::Cook::FGlobalCookArtifact::CompareSettings(UE::Cook::Artifact::FCompareSettingsContext & Context)
```

AST · строки 139–231

```
142 Объявляет — const ITargetPlatform* TargetPlatform = Context.GetTargetPlatform();
144 Объявляет — const FConfigSection* PreviousSettings = Context.GetPrevious().FindSection(TEXT_CookSettings);
145 Если (PreviousSettings == nullptr)
147   Вызывает UE_LOGF(LogCook, Display, "Cook invalidated for platform %ls because CookSettings file %ls is invalid. Clearing previously cooked packages.", *TargetPlatform->PlatformName(), *Context.GetPreviousFileName())
149   Вызывает Context.RequestFullRecook(true)
150   Завершает вызов без значения
153 Объявляет — TSet<FName> IgnoreKeys;
154 Вызывает IgnoreKeys.Add(FName(TEXT_CookInProgress))
155 Вызывает IgnoreKeys.Add(ExecutableHashName)
156 Вызывает IgnoreKeys.Add(ExecutableHashInvalidModuleName)
158 Объявляет — const FConfigSection* CurrentSettings = Context.GetCurrent().FindSection(TEXT_CookSettings);
159 Вызывает check(CurrentSettings)
160 Перебор — for (const TPair<FName, FConfigValue>& CurrentSetting : *CurrentSettings)
162   Если (IgnoreKeys.Contains(CurrentSetting.Key))
164     Переходит к следующей итерации — continue;
166   Объявляет — const FConfigValue* PreviousSetting = PreviousSettings->Find(CurrentSetting.Key);
167   Если (!PreviousSetting || PreviousSetting->GetValue() != CurrentSetting.Value.GetValue())
169     Вызывает UE_LOGF(LogCook, Display, "Cook invalidated for platform %ls because %ls has changed. Old: %ls, New: %ls. Clearing previously cooked packages.", *TargetPlatform->PlatformName(), *CurrentSetting.Key.ToString(), PreviousSetting ? *PreviousSetting->GetValue() : TEXT(""), *CurrentSetting.Value.GetValue())
173     Вызывает Context.RequestFullRecook(true)
174     Завершает вызов без значения
178 Если (GIsBuildMachine)
180   Объявляет — bool bCookInProgress;
181   Если (Context.GetPrevious().GetBool(TEXT_CookSettings, TEXT_CookInProgress, bCookInProgress) && bCookInProgress)
183     Вызывает UE_LOGF(LogCook, Display, "Cook invalidated for platform %ls because the previous cook crashed (or otherwise did not report completion)." " CookSettings file %ls still has [%ls]:%ls=true. Clearing previously cooked packages.", *TargetPlatform->PlatformName(), *Context.GetPreviousFileName(), TEXT_CookSettings, TEXT_CookInProgress)
185     Вызывает Context.RequestFullRecook(true)
186     Завершает вызов без значения
190 Если (!COTFS.bLegacyIterativeIgnoreIni && COTFS.bLegacyBuildDependencies && COTFS.IniSettingsOutOfDate(TargetPlatform))
192   Вызывает UE_LOGF(LogCook, Display, "Cook invalidated for platform %ls because ini settings have changed. Clearing previously cooked packages.", *TargetPlatform->PlatformName())
194   Вызывает Context.RequestFullRecook(true)
195   Завершает вызов без значения
198 Если (!COTFS.bLegacyIterativeIgnoreExe && COTFS.bLegacyBuildDependencies)
200   Объявляет — const FConfigValue* CurrentHash = CurrentSettings->Find(ExecutableHashName);
201   Если (!CurrentHash)
203     Вызывает UE_LOGF(LogCook, Display, "Cook invalidated for platform %ls because current executable hash is invalid. Invalid module=%ls. Clearing previously cooked packages.", *TargetPlatform->PlatformName(), *CurrentSettings->FindRef(ExecutableHashInvalidModuleName).GetValue())
205     Вызывает Context.RequestFullRecook(true)
206     Завершает вызов без значения
208   Объявляет — const FConfigValue* PreviousHash = PreviousSettings->Find(ExecutableHashName);
209   Если (!PreviousHash)
211     Объявляет — const FConfigValue* InvalidModuleName = PreviousSettings->Find(ExecutableHashInvalidModuleName);
212     Вызывает UE_LOGF(LogCook, Display, "Cook invalidated for platform %ls because old executable hash is invalid. Invalid module=%ls. Clearing previously cooked packages.", *TargetPlatform->PlatformName(), InvalidModuleName ? *InvalidModuleName->GetValue() : TEXT(""))
214     Вызывает Context.RequestFullRecook(true)
215     Завершает вызов без значения
217   Если (!CurrentHash->GetValue().Equals(*PreviousHash->GetValue(), ESearchCase::CaseSensitive))
219     Вызывает UE_LOGF(LogCook, Display, "Cook invalidated for platform %ls because executable hash has changed. Old: %ls, New: %ls. Clearing previously cooked packages.", *TargetPlatform->PlatformName(), *PreviousHash->GetValue(), *CurrentHash->GetValue())
221     Вызывает Context.RequestFullRecook(true)
222     Завершает вызов без значения
226 Если (!TryLoadPreviousAssetRegistry(Context))
229   Завершает вызов без значения
```

<a id="sym-1122591"></a>

## UE::Cook::FGlobalCookArtifact::TryLoadPreviousAssetRegistry

Source/Editor/UnrealEd/Private/Cooker/GlobalCookArtifact.cpp, строка 233 · function

```
bool UE::Cook::FGlobalCookArtifact::TryLoadPreviousAssetRegistry(UE::Cook::Artifact::FCompareSettingsContext & Context)
```

AST · строки 233–276

```
238 Объявляет — const ITargetPlatform* TargetPlatform = Context.GetTargetPlatform();
239 Объявляет — FPlatformData* PlatformData = COTFS.PlatformManager->GetPlatformData(TargetPlatform);
240 Вызывает check(PlatformData)
241 Объявляет — FString PreviousAssetRegistryFile;
242 Если (!PlatformData->bLegacyIterativeSharedBuild)
244   Записывает в PreviousAssetRegistryFile значение FPaths::Combine(Context.GetCookInfo().GetCookMetadataOutputFolder(TargetPlatform), GetDevelopmentAssetRegistryFilename())
247 Иначе
249   Записывает в PreviousAssetRegistryFile значение FPaths::Combine(*FPaths::ProjectSavedDir(), TEXT("SharedIterativeBuild"), *TargetPlatform->PlatformName(), TEXT("Metadata"), GetDevelopmentAssetRegistryFilename())
253 Объявляет — TUniquePtr<FArchive> Reader(Context.GetArtifactReader().CreateFileReader(*PreviousAssetRegistryFile));
255 Если (!Reader)
257   Вызывает UE_LOGFMT(LogCook, Display, "Cook invalidated for platform {Platform} because the previous AssetRegistry is not available. " "Unable to load '{AssetRegistryFile}'. Clearing previously cooked packages.", *TargetPlatform->PlatformName(), *PreviousAssetRegistryFile)
260   Вызывает Context.RequestFullRecook(true)
261   Возвращает false
264 Объявляет — TUniquePtr<FAssetRegistryState> PreviousState = MakeUnique<FAssetRegistryState>();
265 Если (!PreviousState->Load(*Reader))
267   Вызывает UE_LOGFMT(LogCook, Display, "Cook invalidated for platform {Platform} because the previous AssetRegistry is not available. " "Error during reading '{AssetRegistryFile}'. Clearing previously cooked packages.", *TargetPlatform->PlatformName(), *PreviousAssetRegistryFile)
270   Вызывает Context.RequestFullRecook(true)
271   Возвращает false
274 Вызывает PreviousAssetRegistries.Add(TargetPlatform, MoveTemp(PreviousState))
275 Возвращает true
```

<a id="sym-1122592"></a>

## UE::Cook::FGlobalCookArtifact::DetachAssetRegistry

Source/Editor/UnrealEd/Private/Cooker/GlobalCookArtifact.cpp, строка 278 · function

```
TUniquePtr<FAssetRegistryState> UE::Cook::FGlobalCookArtifact::DetachAssetRegistry(const ITargetPlatform * TargetPlatform)
```

AST · строки 278–283

```
280 Объявляет — TUniquePtr<FAssetRegistryState> Result;
281 Вызывает PreviousAssetRegistries.RemoveAndCopyValue(TargetPlatform, Result)
282 Возвращает Result
```

<a id="sym-1122593"></a>

## UE::Cook::FGlobalCookArtifact::UpdateOplogPackages

Source/Editor/UnrealEd/Private/Cooker/GlobalCookArtifact.cpp, строка 285 · function

```
void UE::Cook::FGlobalCookArtifact::UpdateOplogPackages(UE::Cook::Artifact::FUpdateOplogPackagesContext & Context)
```

AST · строки 285–294

```
287 Объявляет — const ITargetPlatform* TargetPlatform = Context.GetTargetPlatform();
288 Объявляет — FPlatformData* PlatformData = COTFS.PlatformManager->GetPlatformData(TargetPlatform);
289 Вызывает check(PlatformData && PlatformData->RegistryGenerator)
290 Объявляет — FAssetRegistryGenerator& Generator = *PlatformData->RegistryGenerator;
292 Вызывает Generator.RemoveStalePackages(Context.GetOplogPackages())
293 Вызывает Generator.AddGlobalsToCookedAssetRegistry(COTFS)
```

<a id="sym-1122594"></a>

## UE::Cook::FGlobalCookArtifact::StoreDataInOplog

Source/Editor/UnrealEd/Private/Cooker/GlobalCookArtifact.cpp, строка 296 · function

```
void UE::Cook::FGlobalCookArtifact::StoreDataInOplog(UE::Cook::Artifact::FStoreDataInOplogContext & Context)
```

AST · строки 296–318

```
298 Если (!COTFS.CookByTheBookOptions)
300   Завершает вызов без значения
302 Объявляет — const TSet<FName>& StartupPackages = COTFS.CookByTheBookOptions->StartupPackages;
303 Если (StartupPackages.IsEmpty())
305   Завершает вызов без значения
308 Объявляет — FCbWriter Writer;
309 Вызывает Writer.BeginObject()
310 Вызывает Writer.BeginArray("StartupPackages")
311 Перебор — for (const FName& PackageName : StartupPackages)
313   Операция — Writer << PackageName
315 Вызывает Writer.EndArray()
316 Вызывает Writer.EndObject()
317 Вызывает Context.AppendOp(TEXT("Cook.StartupPackages"), Writer.Save().AsObject())
```

<a id="sym-1122595"></a>

## UE::Cook::FGlobalCookArtifact::AppendPackageMetadata

Source/Editor/UnrealEd/Private/Cooker/GlobalCookArtifact.cpp, строка 320 · function

```
void UE::Cook::FGlobalCookArtifact::AppendPackageMetadata(UE::Cook::Artifact::FAppendPackageMetaDataContext & Context)
```

AST · строки 320–357

```
322 Если (!Context.Package)
324   Завершает вызов без значения
327 Объявляет — static const FName MetadataKey = TEXT("meta.cook.package");
329 Если (UObject* Asset = Context.Package->FindAssetInPackage())
331   Объявляет — FString ClassPath;
332   Если (UClass* AssetAsClass = Cast<UClass>(Asset))
335     Записывает в ClassPath значение AssetAsClass->GetClassPathName().ToString()
337   Иначе
337     Если (Asset->GetClass())
339       Записывает в ClassPath значение Asset->GetClass()->GetClassPathName().ToString()
342   Объявляет — FCbWriter Writer;
343   Вызывает Writer.BeginObject()
345   Если (!ClassPath.IsEmpty())
347     Операция — Writer << "class" << ClassPath
349   Если (Asset->IsA(UPrimaryDataAsset::StaticClass()))
351     Операция — Writer << "isprimaryasset" << true
354   Вызывает Writer.EndObject()
355   Вызывает Context.SetAttachment(MetadataKey, Writer.Save().AsObject(), UE::Cook::Artifact::Inline)
```

<a id="sym-1122596"></a>

## UCookOnTheFlyServer::ClearCookInProgressFlagFromGlobalCookSettings

Source/Editor/UnrealEd/Private/Cooker/GlobalCookArtifact.cpp, строка 361 · function

```
void UCookOnTheFlyServer::ClearCookInProgressFlagFromGlobalCookSettings(const ITargetPlatform * TargetPlatform) const
```

AST · строки 361–373

```
363 Объявляет — using namespace UE::Cook;
365 Объявляет — UE::ConfigAccessTracking::FIgnoreScope IgnoreScope;
366 Объявляет — FConfigFile ConfigFile;
367 Вызывает check(GlobalArtifact)
368 Объявляет — FString ArtifactName = GlobalArtifact->GetArtifactName();
369 Объявляет — FString Filename = GetCookSettingsFileName(TargetPlatform, ArtifactName);
370 Вызывает ConfigFile.Read(Filename)
371 Вызывает ConfigFile.RemoveKeyFromSection(TEXT_CookSettings, TEXT_CookInProgress)
372 Вызывает SaveCookSettings(ConfigFile, TargetPlatform, ArtifactName)
```

<a id="sym-1122597"></a>

## UE::Cook::FGlobalCookArtifact::FGlobalCookArtifact

Source/Editor/UnrealEd/Private/Cooker/GlobalCookArtifact.h, строка 23 · prototype

```
UE::Cook::FGlobalCookArtifact::FGlobalCookArtifact(UCookOnTheFlyServer & InCOTFS)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122586)

<a id="sym-1122598"></a>

## UE::Cook::FGlobalCookArtifact::GetArtifactName

Source/Editor/UnrealEd/Private/Cooker/GlobalCookArtifact.h, строка 25 · prototype

```
FString UE::Cook::FGlobalCookArtifact::GetArtifactName() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122587)

<a id="sym-1122599"></a>

## UE::Cook::FGlobalCookArtifact::RegisterOnCookWorker

Source/Editor/UnrealEd/Private/Cooker/GlobalCookArtifact.h, строка 26 · function

```
bool UE::Cook::FGlobalCookArtifact::RegisterOnCookWorker() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-1122600"></a>

## UE::Cook::FGlobalCookArtifact::CalculateCurrentSettings

Source/Editor/UnrealEd/Private/Cooker/GlobalCookArtifact.h, строка 27 · prototype

```
FConfigFile UE::Cook::FGlobalCookArtifact::CalculateCurrentSettings(ICookInfo & CookInfo,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122588)

<a id="sym-1122601"></a>

## UE::Cook::FGlobalCookArtifact::CompareSettings

Source/Editor/UnrealEd/Private/Cooker/GlobalCookArtifact.h, строка 28 · prototype

```
void UE::Cook::FGlobalCookArtifact::CompareSettings(UE::Cook::Artifact::FCompareSettingsContext & Context)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122590)

<a id="sym-1122602"></a>

## UE::Cook::FGlobalCookArtifact::UpdateOplogPackages

Source/Editor/UnrealEd/Private/Cooker/GlobalCookArtifact.h, строка 29 · prototype

```
void UE::Cook::FGlobalCookArtifact::UpdateOplogPackages(UE::Cook::Artifact::FUpdateOplogPackagesContext & Context)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122593)

<a id="sym-1122603"></a>

## UE::Cook::FGlobalCookArtifact::StoreDataInOplog

Source/Editor/UnrealEd/Private/Cooker/GlobalCookArtifact.h, строка 30 · prototype

```
void UE::Cook::FGlobalCookArtifact::StoreDataInOplog(UE::Cook::Artifact::FStoreDataInOplogContext & Context)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122594)

<a id="sym-1122604"></a>

## UE::Cook::FGlobalCookArtifact::AppendPackageMetadata

Source/Editor/UnrealEd/Private/Cooker/GlobalCookArtifact.h, строка 31 · prototype

```
void UE::Cook::FGlobalCookArtifact::AppendPackageMetadata(UE::Cook::Artifact::FAppendPackageMetaDataContext & Context)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122595)

<a id="sym-1122605"></a>

## UE::Cook::FGlobalCookArtifact::DetachAssetRegistry

Source/Editor/UnrealEd/Private/Cooker/GlobalCookArtifact.h, строка 33 · prototype

```
TUniquePtr<FAssetRegistryState> UE::Cook::FGlobalCookArtifact::DetachAssetRegistry(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122592)

<a id="sym-1122606"></a>

## UE::Cook::FGlobalCookArtifact::TryLoadPreviousAssetRegistry

Source/Editor/UnrealEd/Private/Cooker/GlobalCookArtifact.h, строка 36 · prototype

```
bool UE::Cook::FGlobalCookArtifact::TryLoadPreviousAssetRegistry(UE::Cook::Artifact::FCompareSettingsContext & Context)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122591)

<a id="sym-1122607"></a>

## UE::Cook::IWorkerRequests::~IWorkerRequests

Source/Editor/UnrealEd/Private/Cooker/IWorkerRequests.h, строка 25 · prototype

```
UE::Cook::IWorkerRequests::~IWorkerRequests()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1122608"></a>

## UE::Cook::IWorkerRequests::HasExternalRequests

Source/Editor/UnrealEd/Private/Cooker/IWorkerRequests.h, строка 37 · prototype

```
bool UE::Cook::IWorkerRequests::HasExternalRequests() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122609"></a>

## UE::Cook::IWorkerRequests::GetNumExternalRequests

Source/Editor/UnrealEd/Private/Cooker/IWorkerRequests.h, строка 45 · prototype

```
int32 UE::Cook::IWorkerRequests::GetNumExternalRequests() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122610"></a>

## UE::Cook::IWorkerRequests::DequeueNextCluster

Source/Editor/UnrealEd/Private/Cooker/IWorkerRequests.h, строка 53 · prototype

```
EExternalRequestType UE::Cook::IWorkerRequests::DequeueNextCluster(TArray<FSchedulerCallback> & OutCallbacks,TArray<FFilePlatformRequest> & OutBuildRequests)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122611"></a>

## UE::Cook::IWorkerRequests::DequeueSchedulerCallbacks

Source/Editor/UnrealEd/Private/Cooker/IWorkerRequests.h, строка 55 · prototype

```
bool UE::Cook::IWorkerRequests::DequeueSchedulerCallbacks(TArray<FSchedulerCallback> & OutCallbacks)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122612"></a>

## UE::Cook::IWorkerRequests::DequeueAllExternal

Source/Editor/UnrealEd/Private/Cooker/IWorkerRequests.h, строка 60 · prototype

```
void UE::Cook::IWorkerRequests::DequeueAllExternal(TArray<FSchedulerCallback> & OutCallbacks,TArray<FFilePlatformRequest> & OutCookRequests)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122613"></a>

## UE::Cook::IWorkerRequests::QueueDiscoveredPackage

Source/Editor/UnrealEd/Private/Cooker/IWorkerRequests.h, строка 64 · prototype

```
void UE::Cook::IWorkerRequests::QueueDiscoveredPackage(UCookOnTheFlyServer & COTFS,FPackageData & PackageData,FInstigator && Instigator,FDiscoveredPlatformSet && ReachablePlatforms,EUrgency Urgency,FGenerationHelper * ParentGenerationHelper)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122614"></a>

## UE::Cook::IWorkerRequests::EndQueueGeneratedPackages

Source/Editor/UnrealEd/Private/Cooker/IWorkerRequests.h, строка 67 · prototype

```
void UE::Cook::IWorkerRequests::EndQueueGeneratedPackages(UCookOnTheFlyServer & COTFS,FGenerationHelper & GenerationHelper)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122615"></a>

## UE::Cook::IWorkerRequests::AddStartCookByTheBookRequest

Source/Editor/UnrealEd/Private/Cooker/IWorkerRequests.h, строка 70 · prototype

```
void UE::Cook::IWorkerRequests::AddStartCookByTheBookRequest(FFilePlatformRequest && Request)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122616"></a>

## UE::Cook::IWorkerRequests::InitializeCookOnTheFly

Source/Editor/UnrealEd/Private/Cooker/IWorkerRequests.h, строка 73 · prototype

```
void UE::Cook::IWorkerRequests::InitializeCookOnTheFly()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122617"></a>

## UE::Cook::IWorkerRequests::AddCookOnTheFlyRequest

Source/Editor/UnrealEd/Private/Cooker/IWorkerRequests.h, строка 74 · prototype

```
void UE::Cook::IWorkerRequests::AddCookOnTheFlyRequest(FFilePlatformRequest && Request)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122618"></a>

## UE::Cook::IWorkerRequests::AddCookOnTheFlyCallback

Source/Editor/UnrealEd/Private/Cooker/IWorkerRequests.h, строка 75 · prototype

```
void UE::Cook::IWorkerRequests::AddCookOnTheFlyCallback(FSchedulerCallback && Callback)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122619"></a>

## UE::Cook::IWorkerRequests::WaitForCookOnTheFlyEvents

Source/Editor/UnrealEd/Private/Cooker/IWorkerRequests.h, строка 76 · prototype

```
void UE::Cook::IWorkerRequests::WaitForCookOnTheFlyEvents(int TimeoutMs)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122620"></a>

## UE::Cook::IWorkerRequests::AddEditorActionCallback

Source/Editor/UnrealEd/Private/Cooker/IWorkerRequests.h, строка 79 · prototype

```
void UE::Cook::IWorkerRequests::AddEditorActionCallback(FSchedulerCallback && Callback)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122621"></a>

## UE::Cook::IWorkerRequests::AddPublicInterfaceRequest

Source/Editor/UnrealEd/Private/Cooker/IWorkerRequests.h, строка 80 · prototype

```
void UE::Cook::IWorkerRequests::AddPublicInterfaceRequest(FFilePlatformRequest && Request,bool bForceFrontOfQueue)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122622"></a>

## UE::Cook::IWorkerRequests::RemapTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/IWorkerRequests.h, строка 84 · prototype

```
void UE::Cook::IWorkerRequests::RemapTargetPlatforms(const TMap<ITargetPlatform *,ITargetPlatform * > & Remap)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122623"></a>

## UE::Cook::IWorkerRequests::OnRemoveSessionPlatform

Source/Editor/UnrealEd/Private/Cooker/IWorkerRequests.h, строка 86 · prototype

```
void UE::Cook::IWorkerRequests::OnRemoveSessionPlatform(const ITargetPlatform * TargetPlatform)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122624"></a>

## UE::Cook::IWorkerRequests::ReportDemotion

Source/Editor/UnrealEd/Private/Cooker/IWorkerRequests.h, строка 89 · prototype

```
void UE::Cook::IWorkerRequests::ReportDemotion(UE::Cook::FPackageData & PackageData,ESuppressCookReason Reason)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122625"></a>

## UE::Cook::IWorkerRequests::ReportPromoteToSaveComplete

Source/Editor/UnrealEd/Private/Cooker/IWorkerRequests.h, строка 90 · prototype

```
void UE::Cook::IWorkerRequests::ReportPromoteToSaveComplete(UE::Cook::FPackageData & PackageData)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122626"></a>

## UE::Cook::IWorkerRequests::GetInitializeConfigSettings

Source/Editor/UnrealEd/Private/Cooker/IWorkerRequests.h, строка 93 · prototype

```
void UE::Cook::IWorkerRequests::GetInitializeConfigSettings(UCookOnTheFlyServer & COTFS,const FString & OutputDirectoryOverride,UE::Cook::FInitializeConfigSettings & Settings)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122627"></a>

## UE::Cook::IWorkerRequests::GetBeginCookConfigSettings

Source/Editor/UnrealEd/Private/Cooker/IWorkerRequests.h, строка 95 · prototype

```
void UE::Cook::IWorkerRequests::GetBeginCookConfigSettings(UCookOnTheFlyServer & COTFS,FBeginCookContext & BeginContext,UE::Cook::FBeginCookConfigSettings & Settings)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122628"></a>

## UE::Cook::IWorkerRequests::GetBeginCookIncrementalFlags

Source/Editor/UnrealEd/Private/Cooker/IWorkerRequests.h, строка 97 · prototype

```
void UE::Cook::IWorkerRequests::GetBeginCookIncrementalFlags(UCookOnTheFlyServer & COTFS,FBeginCookContext & BeginContext)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122629"></a>

## UE::Cook::IWorkerRequests::GetDirectorCookMode

Source/Editor/UnrealEd/Private/Cooker/IWorkerRequests.h, строка 98 · prototype

```
ECookMode::Type UE::Cook::IWorkerRequests::GetDirectorCookMode(UCookOnTheFlyServer & COTFS)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122630"></a>

## UE::Cook::IWorkerRequests::LogAllRequestedFiles

Source/Editor/UnrealEd/Private/Cooker/IWorkerRequests.h, строка 101 · prototype

```
void UE::Cook::IWorkerRequests::LogAllRequestedFiles()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1122631"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogIncrementalValidate,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1122632"></a>

## FIncrementalValidateMPCollector::FIncrementalValidateMPCollector

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 27 · function

```
FIncrementalValidateMPCollector::FIncrementalValidateMPCollector(FIncrementalValidatePackageWriter * InOwner)
```

AST · строки 27–27

```
27 Инициализирует — : Owner(InOwner)
27 Пустое тело функции.
```

<a id="sym-1122633"></a>

## FIncrementalValidateMPCollector::GetMessageType

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 29 · function

```
FGuid FIncrementalValidateMPCollector::GetMessageType() const
```

AST · строки 29–29

```
29 Возвращает MessageType
```

<a id="sym-1122634"></a>

## FIncrementalValidateMPCollector::GetDebugName

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 30 · function

```
const TCHAR * FIncrementalValidateMPCollector::GetDebugName() const
```

Возвращает результат TEXT с аргументами "IncrementalValidateMPCollector". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает TEXT("IncrementalValidateMPCollector")
```

<a id="sym-1122635"></a>

## FIncrementalValidateMPCollector::ServerTick

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 32 · prototype

```
void FIncrementalValidateMPCollector::ServerTick(UE::Cook::FMPCollectorServerTickContext & Context)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122649)

<a id="sym-1122636"></a>

## FIncrementalValidateMPCollector::ClientTickPackage

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 33 · prototype

```
void FIncrementalValidateMPCollector::ClientTickPackage(UE::Cook::FMPCollectorClientTickPackageContext & Context)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122650)

<a id="sym-1122637"></a>

## FIncrementalValidateMPCollector::ServerTickPackage

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 34 · prototype

```
void FIncrementalValidateMPCollector::ServerTickPackage(UE::Cook::FMPCollectorServerTickPackageContext & Context)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122651)

<a id="sym-1122638"></a>

## FIncrementalValidateMPCollector::ClientReceiveMessage

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 36 · prototype

```
void FIncrementalValidateMPCollector::ClientReceiveMessage(UE::Cook::FMPCollectorClientMessageContext & Context,FCbObjectView Message)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122652)

<a id="sym-1122639"></a>

## FIncrementalValidateMPCollector::ServerReceiveMessage

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 37 · prototype

```
void FIncrementalValidateMPCollector::ServerReceiveMessage(UE::Cook::FMPCollectorServerMessageContext & Context,FCbObjectView Message)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122653)

<a id="sym-1122640"></a>

## FIncrementalValidateMPCollector::TryWritePackageStatus

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 51 · prototype

```
bool FIncrementalValidateMPCollector::TryWritePackageStatus(FCbWriter & Writer,FName PackageName)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122654)

<a id="sym-1122641"></a>

## FIncrementalValidateMPCollector::ReadAndSyncPackageStatus

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 52 · prototype

```
void FIncrementalValidateMPCollector::ReadAndSyncPackageStatus(FCbObjectView Message,FName PackageName)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122655)

<a id="sym-1122642"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 56 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FIncrementalValidatePackageWriter::FMessage & Message)
```

Границы Ctags · строки 56–66

```
58 Вызывает Writer.BeginObject()
59 Операция — Writer << "Text" << Message.Text
61 Операция — static_assert(sizeof(Message.Verbosity) == sizeof(uint8));
62 Операция — Writer << "Verbosity" << (uint8)Message.Verbosity
64 Вызывает Writer.EndObject()
65 Возвращает Writer
```

<a id="sym-1122643"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 68 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FIncrementalValidatePackageWriter::FMessage & Message)
```

AST · строки 68–85

```
70 Объявляет — bool bOk = !Field.HasError();
71 Если (bOk && LoadFromCompactBinary(Field["Text"], Message.Text))
73   Объявляет — uint8 Verbosity = ELogVerbosity::NumVerbosity;
74   Записывает в bOk значение LoadFromCompactBinary(Field["Verbosity"], Verbosity) && Verbosity < ELogVerbosity::NumVerbosity
75   Если (bOk)
77     Записывает в Message.Verbosity значение (ELogVerbosity::Type)Verbosity
80 Если (!bOk)
82   Записывает в Message значение FIncrementalValidatePackageWriter::FMessage()
84 Возвращает bOk
```

<a id="sym-1122644"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 87 · function

```
FCbWriter & operator <<(FCbWriter & Writer,FIncrementalValidatePackageWriter::EPackageStatus Status)
```

Границы Ctags · строки 87–91

```
89 Операция — Writer << (uint8)Status
90 Возвращает Writer
```

<a id="sym-1122645"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 93 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FIncrementalValidatePackageWriter::EPackageStatus & Status)
```

AST · строки 93–110

```
95 Объявляет — uint8 StatusInteger = (uint8)FIncrementalValidatePackageWriter::EPackageStatus::Count;
96 Если (!LoadFromCompactBinary(Field, StatusInteger))
98   Вызывает UE_LOGF(LogIncrementalValidate, Error, "Failed to deserialize package status.")
100 Иначе
100   Если (StatusInteger >= (uint8)FIncrementalValidatePackageWriter::EPackageStatus::Count)
102     Вызывает UE_LOGF(LogIncrementalValidate, Error, "Unexpected package status deserialized: %d", StatusInteger)
104   Иначе
106     Записывает в Status значение (FIncrementalValidatePackageWriter::EPackageStatus)StatusInteger
107     Возвращает true
109 Возвращает false
```

<a id="sym-1122646"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 112 · function

```
FArchive & operator <<(FArchive & Ar,FIncrementalValidatePackageWriter::FPackageStatusInfo & Info)
```

Границы Ctags · строки 112–122

```
114 Операция — Ar << Info.Status
115 Объявляет — bool bHasAssetClass = Info.AssetClass.IsValid();
116 Операция — Ar << bHasAssetClass
117 Если (bHasAssetClass)
119   Операция — Ar << Info.AssetClass
121 Возвращает Ar
```

<a id="sym-1122647"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 124 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FIncrementalValidatePackageWriter::FPackageStatusInfo & Info)
```

Границы Ctags · строки 124–134

```
126 Вызывает Writer.BeginArray()
127 Операция — Writer << Info.Status
128 Если (Info.AssetClass.IsValid())
130   Операция — Writer << Info.AssetClass
132 Вызывает Writer.EndArray()
133 Возвращает Writer
```

<a id="sym-1122648"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 136 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FIncrementalValidatePackageWriter::FPackageStatusInfo & Info)
```

AST · строки 136–151

```
138 Объявляет — FCbArrayView ArrayField = Field.AsArrayView();
139 Если (ArrayField.Num() < 1)
141   Возвращает false
143 Объявляет — FCbFieldViewIterator Iter = ArrayField.CreateViewIterator();
144 Объявляет — bool bOk = true;
145 Записывает в bOk значение LoadFromCompactBinary(*(Iter++), Info.Status) & bOk
146 Если (ArrayField.Num() >= 2)
148   Записывает в bOk значение LoadFromCompactBinary(*(Iter++), Info.AssetClass) & bOk
150 Возвращает bOk
```

<a id="sym-1122649"></a>

## FIncrementalValidateMPCollector::ServerTick

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 153 · function

```
void FIncrementalValidateMPCollector::ServerTick(UE::Cook::FMPCollectorServerTickContext & Context)
```

AST · строки 153–167

```
155 Операция — static_assert(sizeof(EMessageSubtype) == sizeof(uint8));
157 Если (Context.GetEventType() == UE::Cook::FMPCollectorServerTickContext::EServerEventType::WorkerStartup)
159   Объявляет — FCbWriter Writer;
160   Вызывает Writer.BeginObject()
161   Операция — Writer << "MessageSubtype" << (uint8)EMessageSubtype::ServerToClient_WorkerStartup
162   Операция — Writer << "PackageStatusMap" << Owner->PackageStatusMap
163   Операция — Writer << "PackageMessageMap" << Owner->PackageMessageMap
164   Вызывает Writer.EndObject()
165   Вызывает Context.AddMessage(Writer.Save().AsObject())
```

<a id="sym-1122650"></a>

## FIncrementalValidateMPCollector::ClientTickPackage

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 169 · function

```
void FIncrementalValidateMPCollector::ClientTickPackage(UE::Cook::FMPCollectorClientTickPackageContext & Context)
```

AST с фрагментами · строки 169–190

```
171 Операция — static_assert(sizeof(EMessageSubtype) == sizeof(uint8));
173 Объявляет — FCbWriter Writer;
174 Вызывает Writer.BeginObject()
175 Операция — Writer << "MessageSubtype" << (uint8)EMessageSubtype::ClientToServer_ReplIsAnotherSaveNeeded
177 Объявляет — const FName PackageName = Context.GetPackageName();
178 Если (PackageName.IsNone())
180   Вызывает UE_LOGF(LogCook, Error, "Context does not contain a valid package name.")
185 Если (TryWritePackageStatus(Writer, PackageName))
187   Вызывает Writer.EndObject()
188   Вызывает Context.AddMessage(Writer.Save().AsObject())
```

<a id="sym-1122651"></a>

## FIncrementalValidateMPCollector::ServerTickPackage

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 192 · function

```
void FIncrementalValidateMPCollector::ServerTickPackage(UE::Cook::FMPCollectorServerTickPackageContext & Context)
```

AST с фрагментами · строки 192–213

```
194 Операция — static_assert(sizeof(EMessageSubtype) == sizeof(uint8));
196 Объявляет — FCbWriter Writer;
197 Вызывает Writer.BeginObject()
198 Операция — Writer << "MessageSubtype" << (uint8)EMessageSubtype::ServerToClient_ReplUpdatePackageModificationStatus
200 Объявляет — const FName PackageName = Context.GetPackageName();
201 Если (PackageName.IsNone())
203   Вызывает UE_LOGF(LogCook, Error, "Context does not contain a valid package name.")
208 Если (TryWritePackageStatus(Writer, PackageName))
210   Вызывает Writer.EndObject()
211   Вызывает Context.AddMessage(Writer.Save().AsObject())
```

<a id="sym-1122652"></a>

## FIncrementalValidateMPCollector::ClientReceiveMessage

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 215 · function

```
void FIncrementalValidateMPCollector::ClientReceiveMessage(UE::Cook::FMPCollectorClientMessageContext & Context,FCbObjectView Message)
```

AST · строки 215–249

```
217 Объявляет — uint8 MessageSubtypeAsInteger = (uint8)EMessageSubtype::Invalid;
218 Если (LoadFromCompactBinary(Message["MessageSubtype"], MessageSubtypeAsInteger))
220   Выбор ветви — switch ((EMessageSubtype)MessageSubtypeAsInteger)
222     Ветка EMessageSubtype::ServerToClient_WorkerStartup
224       Объявляет — bool bOk = LoadFromCompactBinary(Message["PackageStatusMap"], Owner->PackageStatusMap);
225       Записывает в bOk значение bOk && LoadFromCompactBinary(Message["PackageMessageMap"], Owner->PackageMessageMap)
226       Вызывает check(bOk)
227       Выходит из ближайшего цикла или switch — break;
229     Ветка EMessageSubtype::ServerToClient_ReplUpdatePackageModificationStatus
231       Объявляет — FName PackageName = Context.GetPackageName();
232       Если (!PackageName.IsNone())
234         Вызывает ReadAndSyncPackageStatus(Message, PackageName)
236       Иначе
238         Вызывает UE_LOGF(LogCook, Error, "Cannot process ServerToClient_ReplUpdatePackageModificationStatus without a valid package name in the current context.")
240       Выходит из ближайшего цикла или switch — break;
242     Ветка default
244       Вызывает UE_LOGF(LogCook, Error, "Unexpected message type: %d", MessageSubtypeAsInteger)
245       Выходит из ближайшего цикла или switch — break;
247   Операция — ;
```

<a id="sym-1122653"></a>

## FIncrementalValidateMPCollector::ServerReceiveMessage

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 251 · function

```
void FIncrementalValidateMPCollector::ServerReceiveMessage(UE::Cook::FMPCollectorServerMessageContext & Context,FCbObjectView Message)
```

AST · строки 251–275

```
253 Объявляет — uint8 MessageSubtypeAsInteger = (uint8)EMessageSubtype::Invalid;
254 Если (LoadFromCompactBinary(Message["MessageSubtype"], MessageSubtypeAsInteger))
256   Объявляет — FName PackageName = Context.GetPackageName();
257   Если (PackageName.IsNone())
259     Вызывает UE_LOGF(LogCook, Error, "Cannot process messages on server without a valid package name in the current context.")
261   Иначе
261     Если (MessageSubtypeAsInteger == (uint8)EMessageSubtype::ClientToServer_ReplIsAnotherSaveNeeded)
263       Вызывает ReadAndSyncPackageStatus(Message, PackageName)
264       Вызывает Owner->MarkPackageCompletedOnDirector(PackageName, Context.GetWorkerId())
266     Иначе
268       Вызывает UE_LOGF(LogCook, Error, "Unexpected message received. MessageSubtype == %d", MessageSubtypeAsInteger)
271 Иначе
273   Вызывает UE_LOGF(LogCook, Error, "Invalid message received. No MessageSubtype field available.")
```

<a id="sym-1122654"></a>

## FIncrementalValidateMPCollector::TryWritePackageStatus

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 279 · function

```
bool FIncrementalValidateMPCollector::TryWritePackageStatus(FCbWriter & Writer,FName PackageName)
```

AST · строки 279–296

```
281 Объявляет — const FIncrementalValidatePackageWriter::FPackageStatusInfo* PackageStatus = Owner->PackageStatusMap.Find(PackageName);
284 Если (PackageStatus && PackageStatus->Status != FIncrementalValidatePackageWriter::EPackageStatus::NotYetProcessed)
286   Операция — Writer << "Status" << *PackageStatus
288   Объявляет — const TArray<FIncrementalValidatePackageWriter::FMessage>* Messages = Owner->PackageMessageMap.Find(PackageName);
289   Если (Messages != nullptr)
291     Операция — Writer << "MessageArray" << *Messages
293   Возвращает true
295 Возвращает false
```

<a id="sym-1122655"></a>

## FIncrementalValidateMPCollector::ReadAndSyncPackageStatus

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 298 · function

```
void FIncrementalValidateMPCollector::ReadAndSyncPackageStatus(FCbObjectView Message,FName PackageName)
```

AST · строки 298–318

```
300 Объявляет — FIncrementalValidatePackageWriter::FPackageStatusInfo Info;
301 Объявляет — bool bOk = LoadFromCompactBinary(Message["Status"], Info);
303 Если (bOk)
305   Записывает в Owner->PackageStatusMap.FindOrAdd(PackageName) значение MoveTemp(Info)
306   Если (Message.FindView("MessageArray").HasValue())
308     Объявляет — TArray<FIncrementalValidatePackageWriter::FMessage>& MessageArray = Owner->PackageMessageMap.FindOrAdd(PackageName);
309     Записывает в bOk значение LoadFromCompactBinary(Message["MessageArray"], MessageArray)
313 Если (!bOk)
315   Вызывает UE_LOGF(LogCook, Error, "Invalid message received in ReadAndSyncPackageStatus. Failed to load Info from Message[\"Status\"] for package \"%ls\"", *PackageName.ToString())
```

<a id="sym-1122656"></a>

## FIncrementalValidatePackageWriter::FIncrementalValidatePackageWriter

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 320 · function

```
FIncrementalValidatePackageWriter::FIncrementalValidatePackageWriter(UCookOnTheFlyServer & InCOTFS,TUniquePtr<ICookedPackageWriter> && InInner,EPhase InPhase,const FString & ResolvedMetadataPath,UE::Cook::FDeterminismManager * InDeterminismManager)
```

AST · строки 320–359

```
323 Инициализирует — : FDiffPackageWriter(InCOTFS, MoveTemp(InInner), InDeterminismManager, FDiffPackageWriter::EReportingMode::NoPackageSummary) , MetadataPath(ResolvedMetadataPath) , Phase(InPhase)
327 Вызывает COTFS.RegisterCollector(new FIncrementalValidateMPCollector(this))
329 Записывает в Indent значение FCString::Spc(FOutputDeviceHelper::FormatLogLine(ELogVerbosity::Warning, LogIncrementalValidate.GetCategoryName(), TEXT(""), GPrintLogTimes).Len())
332 Объявляет — TArray<FString> IncrementalValidatePackageIgnoreList;
333 Вызывает GConfig->GetArray(TEXT("IncrementalValidate"), TEXT("PackageIgnoreList"), IncrementalValidatePackageIgnoreList, GEditorIni)
335 Вызывает PackageIgnoreList.Reserve(IncrementalValidatePackageIgnoreList.Num())
336 Перебор — for (const FString& PackageName : IncrementalValidatePackageIgnoreList)
338   Вызывает PackageIgnoreList.Add(FName(FStringView(PackageName)))
341 Записывает в LoggingSoftMaximum значение -1
342 Вызывает GConfig->GetValue(TEXT("IncrementalValidate"), TEXT("LoggingSoftMaximum"), LoggingSoftMaximum, GEditorIni)
344 Выбор ветви — switch (Phase)
346   Ветка EPhase::AllInOnePhase
347     Записывает в bReadOnly значение !FParse::Param(FCommandLine::Get(), TEXT("IncrementalValidateAllowWrite"))
348     Выходит из ближайшего цикла или switch — break;
349   Ветка EPhase::Phase1
350     Записывает в bReadOnly значение false
351     Выходит из ближайшего цикла или switch — break;
352   Ветка EPhase::Phase2
353     Записывает в bReadOnly значение false
354     Выходит из ближайшего цикла или switch — break;
355   Ветка default
356     Вызывает checkNoEntry()
357     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1122657"></a>

## FIncrementalValidatePackageWriter::BeginPackage

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 361 · function

```
void FIncrementalValidatePackageWriter::BeginPackage(const FBeginPackageInfo & Info)
```

AST · строки 361–422

```
363 Записывает в bPackageFirstPass значение true
364 Выбор ветви — switch (Phase)
366   Ветка EPhase::AllInOnePhase
367     Если (GetPackageStatus(Info.PackageName) == EPackageStatus::DeclaredUnmodified_NotYetProcessed)
370       Записывает в SaveAction значение ESaveAction::CheckForDiffs
371       Вызывает Super::BeginPackage(Info)
373     Иначе
375       Вызывает BeginPackageDiff(Info)
378       Если (bReadOnly)
380         Записывает в SaveAction значение ESaveAction::IgnoreResults
382       Иначе
384         Записывает в SaveAction значение ESaveAction::SaveToInner
385         Вызывает Inner->BeginPackage(Info)
388     Выходит из ближайшего цикла или switch — break;
389   Ветка EPhase::Phase1
390     Записывает в SaveAction значение ESaveAction::CheckForDiffs
391     Вызывает Super::BeginPackage(Info)
392     Выходит из ближайшего цикла или switch — break;
393   Ветка EPhase::Phase2
395     Объявляет — EPackageStatus PackageStatus = GetPackageStatus(Info.PackageName);
396     Если (PackageStatus == EPackageStatus::DeclaredUnmodified_ConfirmedUnmodified || PackageStatus == EPackageStatus::DeclaredUnmodified_FoundModified_OnIgnoreList)
400       Записывает в SaveAction значение ESaveAction::IgnoreResults
401       Вызывает BeginPackageDiff(Info)
403     Иначе
403       Если (PackageStatus == EPackageStatus::DeclaredUnmodified_FoundModified_IndeterminismOrFalsePositive)
405         Записывает в SaveAction значение ESaveAction::CheckForDiffs
406         Вызывает Super::BeginPackage(Info)
408       Иначе
412         Записывает в SaveAction значение ESaveAction::SaveToInner
413         Вызывает BeginPackageDiff(Info)
414         Вызывает Inner->BeginPackage(Info)
416     Выходит из ближайшего цикла или switch — break;
418   Ветка default
419     Вызывает checkNoEntry()
420     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1122658"></a>

## FIncrementalValidatePackageWriter::CommitPackage

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 424 · function

```
void FIncrementalValidatePackageWriter::CommitPackage(FCommitPackageInfo && Info)
```

AST · строки 424–440

```
426 Выбор ветви — switch (SaveAction)
428   Ветка ESaveAction::CheckForDiffs
429     Вызывает Super::CommitPackage(MoveTemp(Info))
430     Выходит из ближайшего цикла или switch — break;
431   Ветка ESaveAction::SaveToInner
432     Вызывает Inner->CommitPackage(MoveTemp(Info))
433     Выходит из ближайшего цикла или switch — break;
434   Ветка ESaveAction::IgnoreResults
435     Выходит из ближайшего цикла или switch — break;
436   Ветка default
437     Вызывает checkNoEntry()
438     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1122659"></a>

## FIncrementalValidatePackageWriter::WritePackageData

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 442 · function

```
void FIncrementalValidatePackageWriter::WritePackageData(const FPackageInfo & Info,FLargeMemoryWriter & ExportsArchive,const TArray<FFileRegion> & FileRegions)
```

AST · строки 442–459

```
445 Выбор ветви — switch (SaveAction)
447   Ветка ESaveAction::CheckForDiffs
448     Вызывает Super::WritePackageData(Info, ExportsArchive, FileRegions)
449     Выходит из ближайшего цикла или switch — break;
450   Ветка ESaveAction::SaveToInner
451     Вызывает Inner->WritePackageData(Info, ExportsArchive, FileRegions)
452     Выходит из ближайшего цикла или switch — break;
453   Ветка ESaveAction::IgnoreResults
454     Выходит из ближайшего цикла или switch — break;
455   Ветка default
456     Вызывает checkNoEntry()
457     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1122660"></a>

## FIncrementalValidatePackageWriter::WriteBulkData

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 461 · function

```
void FIncrementalValidatePackageWriter::WriteBulkData(const FBulkDataInfo & Info,const FIoBuffer & BulkData,const TArray<FFileRegion> & FileRegions)
```

AST · строки 461–478

```
464 Выбор ветви — switch (SaveAction)
466   Ветка ESaveAction::CheckForDiffs
467     Вызывает Super::WriteBulkData(Info, BulkData, FileRegions)
468     Выходит из ближайшего цикла или switch — break;
469   Ветка ESaveAction::SaveToInner
470     Вызывает Inner->WriteBulkData(Info, BulkData, FileRegions)
471     Выходит из ближайшего цикла или switch — break;
472   Ветка ESaveAction::IgnoreResults
473     Выходит из ближайшего цикла или switch — break;
474   Ветка default
475     Вызывает checkNoEntry()
476     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1122661"></a>

## FIncrementalValidatePackageWriter::WriteAdditionalFile

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 480 · function

```
void FIncrementalValidatePackageWriter::WriteAdditionalFile(const FAdditionalFileInfo & Info,const FIoBuffer & FileData)
```

AST · строки 480–496

```
482 Выбор ветви — switch (SaveAction)
484   Ветка ESaveAction::CheckForDiffs
485     Вызывает Super::WriteAdditionalFile(Info, FileData)
486     Выходит из ближайшего цикла или switch — break;
487   Ветка ESaveAction::SaveToInner
488     Вызывает Inner->WriteAdditionalFile(Info, FileData)
489     Выходит из ближайшего цикла или switch — break;
490   Ветка ESaveAction::IgnoreResults
491     Выходит из ближайшего цикла или switch — break;
492   Ветка default
493     Вызывает checkNoEntry()
494     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1122662"></a>

## FIncrementalValidatePackageWriter::WriteLinkerAdditionalData

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 497 · function

```
void FIncrementalValidatePackageWriter::WriteLinkerAdditionalData(const FLinkerAdditionalDataInfo & Info,const FIoBuffer & Data,const TArray<FFileRegion> & FileRegions)
```

AST · строки 497–514

```
500 Выбор ветви — switch (SaveAction)
502   Ветка ESaveAction::CheckForDiffs
503     Вызывает Super::WriteLinkerAdditionalData(Info, Data, FileRegions)
504     Выходит из ближайшего цикла или switch — break;
505   Ветка ESaveAction::SaveToInner
506     Вызывает Inner->WriteLinkerAdditionalData(Info, Data, FileRegions)
507     Выходит из ближайшего цикла или switch — break;
508   Ветка ESaveAction::IgnoreResults
509     Выходит из ближайшего цикла или switch — break;
510   Ветка default
511     Вызывает checkNoEntry()
512     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1122663"></a>

## FIncrementalValidatePackageWriter::WritePackageTrailer

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 516 · function

```
void FIncrementalValidatePackageWriter::WritePackageTrailer(const FPackageTrailerInfo & Info,const FIoBuffer & Data)
```

AST · строки 516–532

```
518 Выбор ветви — switch (SaveAction)
520   Ветка ESaveAction::CheckForDiffs
521     Вызывает Super::WritePackageTrailer(Info, Data)
522     Выходит из ближайшего цикла или switch — break;
523   Ветка ESaveAction::SaveToInner
524     Вызывает Inner->WritePackageTrailer(Info, Data)
525     Выходит из ближайшего цикла или switch — break;
526   Ветка ESaveAction::IgnoreResults
527     Выходит из ближайшего цикла или switch — break;
528   Ветка default
529     Вызывает checkNoEntry()
530     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1122664"></a>

## FIncrementalValidatePackageWriter::GetExportsFooterSize

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 534 · function

```
int64 FIncrementalValidatePackageWriter::GetExportsFooterSize()
```

AST · строки 534–548

```
536 Выбор ветви — switch (SaveAction)
538   Ветка ESaveAction::CheckForDiffs
539     Возвращает Super::GetExportsFooterSize()
540   Ветка ESaveAction::SaveToInner
541     Возвращает Inner->GetExportsFooterSize()
542   Ветка ESaveAction::IgnoreResults
543     Возвращает 0
544   Ветка default
545     Вызывает checkNoEntry()
546     Возвращает 0
```

<a id="sym-1122665"></a>

## FIncrementalValidatePackageWriter::CreateLinkerArchive

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 550 · function

```
TUniquePtr<FLargeMemoryWriter> FIncrementalValidatePackageWriter::CreateLinkerArchive(FName PackageName,UObject * Asset,uint16 MultiOutputIndex)
```

AST · строки 550–569

```
552 Если (Asset)
554   Записывает в PackageStatusMap.FindOrAdd(PackageName).AssetClass значение Asset->GetClass()->GetClassPathName()
557 Выбор ветви — switch (SaveAction)
559   Ветка ESaveAction::CheckForDiffs
560     Возвращает Super::CreateLinkerArchive(PackageName, Asset, MultiOutputIndex)
561   Ветка ESaveAction::SaveToInner
562     Возвращает Inner->CreateLinkerArchive(PackageName, Asset, MultiOutputIndex)
563   Ветка ESaveAction::IgnoreResults
564     Возвращает MakeUnique<FLargeMemoryWriter>()
565   Ветка default
566     Вызывает checkNoEntry()
567     Возвращает TUniquePtr<FLargeMemoryWriter>()
```

<a id="sym-1122666"></a>

## FIncrementalValidatePackageWriter::CreateLinkerExportsArchive

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 571 · function

```
TUniquePtr<FLargeMemoryWriter> FIncrementalValidatePackageWriter::CreateLinkerExportsArchive(FName PackageName,UObject * Asset,uint16 MultiOutputIndex)
```

AST · строки 571–585

```
573 Выбор ветви — switch (SaveAction)
575   Ветка ESaveAction::CheckForDiffs
576     Возвращает Super::CreateLinkerExportsArchive(PackageName, Asset, MultiOutputIndex)
577   Ветка ESaveAction::SaveToInner
578     Возвращает Inner->CreateLinkerExportsArchive(PackageName, Asset, MultiOutputIndex)
579   Ветка ESaveAction::IgnoreResults
580     Возвращает MakeUnique<FLargeMemoryWriter>()
581   Ветка default
582     Вызывает checkNoEntry()
583     Возвращает TUniquePtr<FLargeMemoryWriter>()
```

<a id="sym-1122667"></a>

## FIncrementalValidatePackageWriter::IsPreSaveCompleted

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 587 · function

```
bool FIncrementalValidatePackageWriter::IsPreSaveCompleted() const
```

Возвращает результат применения оператора ! к bPackageFirstPass.

AST · строки 587–590

```
589 Возвращает !bPackageFirstPass
```

<a id="sym-1122668"></a>

## FIncrementalValidatePackageWriter::GetCookCapabilities

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 592 · function

```
ICookedPackageWriter::FCookCapabilities FIncrementalValidatePackageWriter::GetCookCapabilities() const
```

AST · строки 592–598

```
594 Объявляет — FCookCapabilities Result = Super::GetCookCapabilities();
595 Записывает в Result.bReadOnly значение bReadOnly
596 Записывает в Result.bOverridesPackageModificationStatus значение true
597 Возвращает Result
```

<a id="sym-1122669"></a>

## FIncrementalValidatePackageWriter::Initialize

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 600 · function

```
void FIncrementalValidatePackageWriter::Initialize(const FCookInfo & CookInfo)
```

AST · строки 600–634

```
602 Выбор ветви — switch (Phase)
604   Ветка EPhase::AllInOnePhase
605     Если (CookInfo.bFullBuild)
607       Вызывает UE_CLOGF(COTFS.GetCookMode() != ECookMode::CookWorker, LogIncrementalValidate, Display, "The cook is running non-incrementally. All packages are reported \"modified\" and will be resaved as in a normal cook.")
610       Вызывает check(!bReadOnly)
612     Выходит из ближайшего цикла или switch — break;
613   Ветка EPhase::Phase1
614     Если (CookInfo.bFullBuild)
616       Вызывает UE_CLOGF(COTFS.GetCookMode() != ECookMode::CookWorker, LogIncrementalValidate, Display, "The cook is running non-incrementally. All packages are reported \"modified\" and will be resaved during the final IncrementalValidate phase.")
620     Выходит из ближайшего цикла или switch — break;
621   Ветка EPhase::Phase2
622     Если (CookInfo.bFullBuild)
624       Вызывает UE_CLOGF(COTFS.GetCookMode() != ECookMode::CookWorker, LogIncrementalValidate, Display, "The cook is running non-incrementally. Packages that were incrementally skipped and found valid will be resaved anyway.")
628     Выходит из ближайшего цикла или switch — break;
629   Ветка default
630     Вызывает checkNoEntry()
631     Выходит из ближайшего цикла или switch — break;
633 Вызывает Super::Initialize(CookInfo)
```

<a id="sym-1122670"></a>

## FIncrementalValidatePackageWriter::UpdatePackageModifiedStatus

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 636 · function

```
void FIncrementalValidatePackageWriter::UpdatePackageModifiedStatus(FUpdatePackageModifiedStatusContext & Context)
```

AST · строки 636–726

```
641 Объявляет — bool bKnownGenerator = false;
642 Если (Context.bIncrementallyUnmodified)
645   Объявляет — UE::Cook::FPackageData* PackageData = COTFS.PackageDatas->FindPackageDataByPackageName(Context.PackageName);
646   Если (PackageData)
648     Объявляет — TRefCountPtr<UE::Cook::FGenerationHelper> GenerationHelper = PackageData->GetGenerationHelper();
649     Если (GenerationHelper)
651       Записывает в bKnownGenerator значение true
656 Выбор ветви — switch (Phase)
658   Ветка EPhase::AllInOnePhase
660     Если (Context.bIncrementallyUnmodified)
662       Вызывает SetPackageStatus(Context.PackageName, EPackageStatus::DeclaredUnmodified_NotYetProcessed)
663       Записывает в Context.bInOutShouldIncrementallySkip значение false
665     Иначе
667       Если (Context.bPreviouslyCooked)
669         Вызывает SetPackageStatus(Context.PackageName, EPackageStatus::DeclaredModified_WillNotVerify_Cooked)
671       Иначе
673         Вызывает SetPackageStatus(Context.PackageName, EPackageStatus::DeclaredModified_WillNotVerify_NotCooked)
675       Если (!bKnownGenerator && bReadOnly)
677         Записывает в Context.bInOutShouldIncrementallySkip значение true
680     Выходит из ближайшего цикла или switch — break;
681   Ветка EPhase::Phase1
684     Записывает в Context.bInOutShouldIncrementallySkip значение !Context.bIncrementallyUnmodified && !bKnownGenerator
685     Если (!Context.bIncrementallyUnmodified)
687       Если (Context.bPreviouslyCooked)
689         Вызывает SetPackageStatus(Context.PackageName, EPackageStatus::DeclaredModified_WillNotVerify_Cooked)
691       Иначе
693         Вызывает SetPackageStatus(Context.PackageName, EPackageStatus::DeclaredModified_WillNotVerify_NotCooked)
696     Иначе
698       Вызывает SetPackageStatus(Context.PackageName, EPackageStatus::DeclaredUnmodified_NotYetProcessed)
700     Выходит из ближайшего цикла или switch — break;
701   Ветка EPhase::Phase2
708     Объявляет — EPackageStatus PackageStatus = GetPackageStatus(Context.PackageName);
709     Записывает в Context.bInOutShouldIncrementallySkip значение (PackageStatus == EPackageStatus::DeclaredUnmodified_ConfirmedUnmodified || PackageStatus == EPackageStatus::DeclaredUnmodified_FoundModified_OnIgnoreList) && !bKnownGenerator
713     Выходит из ближайшего цикла или switch — break;
715   Ветка default
716     Вызывает checkNoEntry()
717     Выходит из ближайшего цикла или switch — break;
720 Объявляет — FUpdatePackageModifiedStatusContext InnerContext = Context;
721 Записывает в InnerContext.bIncrementallyUnmodified значение Context.bInOutShouldIncrementallySkip
722 Записывает в InnerContext.bInOutShouldIncrementallySkip значение Context.bInOutShouldIncrementallySkip
723 Вызывает Inner->UpdatePackageModifiedStatus(InnerContext)
724 Вызывает checkf(InnerContext.bInOutShouldIncrementallySkip == InnerContext.bIncrementallyUnmodified, TEXT("FIncrementalValidatePackageWriter is not supported with an Inner that modifies bInOutShouldIncrementallySkip."))
```

<a id="sym-1122671"></a>

## FIncrementalValidatePackageWriter::BeginCook

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 728 · function

```
void FIncrementalValidatePackageWriter::BeginCook(const FCookInfo & Info)
```

AST · строки 728–783

```
730 Выбор ветви — switch (Phase)
732   Ветка EPhase::AllInOnePhase
733     Если (bReadOnly)
735       Вызывает UE_CLOGF(COTFS.GetCookMode() != ECookMode::CookWorker, LogIncrementalValidate, Display, "-IncrementalValidateAllowWrite not present, read-only mode. Running -diffonly on all packages that were found to be incrementally unmodified.")
739     Иначе
741       Вызывает UE_CLOGF(COTFS.GetCookMode() != ECookMode::CookWorker, LogIncrementalValidate, Display, "-IncrementalValidateAllowWrite is present, writable mode. Resaving packages as in a normal cook, but also running -diffonly on all packages that were found to be incrementally unmodified.")
745     Если (Info.bFullBuild)
747       Вызывает UE_CLOGF(COTFS.GetCookMode() != ECookMode::CookWorker, LogIncrementalValidate, Error, "IncrementalValidate was bypassed on this run; it is a full cook and all packages are marked incrementally modified.")
751     Выходит из ближайшего цикла или switch — break;
752   Ветка EPhase::Phase1
753     Вызывает UE_CLOGF(COTFS.GetCookMode() != ECookMode::CookWorker, LogIncrementalValidate, Display, "Phase1: running -diffonly and a resave on all packages discovered to be incrementally unmodified.")
756     Если (Info.bFullBuild)
758       Вызывает UE_CLOGF(COTFS.GetCookMode() != ECookMode::CookWorker, LogIncrementalValidate, Error, "IncrementalValidate was bypassed on this run; it is a full cook and all packages are marked incrementally modified.")
762     Выходит из ближайшего цикла или switch — break;
763   Ветка EPhase::Phase2
765     Вызывает Load()
766     Объявляет — FStatusCounts StatusCounts = CountPackagesByStatus();
767     Вызывает UE_CLOGF(COTFS.GetCookMode() != ECookMode::CookWorker, LogIncrementalValidate, Display, "Phase2: %d packages were found during Phase1 to be incrementally unmodified but had differences. " "Running -diffonly on them again to check whether the differences are due to indeterminism or to FalsePositiveIncrementalSkips.", StatusCounts[EPackageStatus::DeclaredUnmodified_FoundModified_IndeterminismOrFalsePositive])
772     Вызывает UE_CLOGF(COTFS.GetCookMode() != ECookMode::CookWorker, LogIncrementalValidate, Display, "%d packages were found during Phase1 to be modified or new and will be resaved.", StatusCounts[EPackageStatus::DeclaredModified_WillNotVerify_Cooked])
776     Выходит из ближайшего цикла или switch — break;
778   Ветка default
779     Вызывает checkNoEntry()
780     Выходит из ближайшего цикла или switch — break;
782 Вызывает Super::BeginCook(Info)
```

<a id="sym-1122672"></a>

## FIncrementalValidatePackageWriter::EndCook

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 785 · function

```
void FIncrementalValidatePackageWriter::EndCook(const FCookInfo & Info)
```

AST · строки 785–922

```
787 Вызывает Super::EndCook(Info)
788 Объявляет — FStatusCounts StatusCounts = CountPackagesByStatus();
790 Выбор ветви — switch (Phase)
792   Ветка EPhase::AllInOnePhase
794     Объявляет — int32 DetectedUnmodified = StatusCounts[EPackageStatus::DeclaredUnmodified_ConfirmedUnmodified] + StatusCounts[EPackageStatus::DeclaredUnmodified_FoundModified_FalsePositive] + StatusCounts[EPackageStatus::DeclaredUnmodified_FoundModified_OnIgnoreList];
797     Вызывает UE_CLOGF(COTFS.GetCookMode() != ECookMode::CookWorker, LogIncrementalValidate, Display, "Modified: %d. DetectedUnmodified: %d. ValidatedUnmodified: %d. IncrementalSkipFalsePositive: %d.", StatusCounts[EPackageStatus::DeclaredModified_WillNotVerify_Cooked], DetectedUnmodified, StatusCounts[EPackageStatus::DeclaredUnmodified_ConfirmedUnmodified] + StatusCounts[EPackageStatus::DeclaredUnmodified_FoundModified_OnIgnoreList], StatusCounts[EPackageStatus::DeclaredUnmodified_FoundModified_FalsePositive])
805     Объявляет — FString Message = FString::Printf(TEXT("Packages Incrementally Skipped: %d: IncrementalSkipFalsePositive: %d."), DetectedUnmodified, StatusCounts[EPackageStatus::DeclaredUnmodified_FoundModified_FalsePositive]);
808     Если (StatusCounts[EPackageStatus::DeclaredUnmodified_FoundModified_FalsePositive] > 0)
810       Объявляет — TStringBuilder<1024> MessageWithDiagnostics;
811       Операция — MessageWithDiagnostics << Message
812       Объявляет — TMap<FTopLevelAssetPath, TArray<FName>> ClassFalsePositiveCounts = GetClassStatusSummary( EPackageStatus::DeclaredUnmodified_FoundModified_FalsePositive);
814       Объявляет — int32 NumClassesPrinted = 0;
815       Объявляет — constexpr int32 MaxNumClassesPrinted = 25;
816       Перебор — for (const TPair<FTopLevelAssetPath, TArray<FName>>& Pair : ClassFalsePositiveCounts)
818         Операция — MessageWithDiagnostics << TEXT("\n\t") << WriteToString<256>(Pair.Key) << TEXT(": ") << Pair.Value.Num()
820         Объявляет — int32 NumPackagesPrinted = 0;
821         Объявляет — constexpr int32 MaxNumPackagesPrinted = 10;
822         Перебор — for (FName PackageName : Pair.Value)
824           Операция — MessageWithDiagnostics << TEXT("\n\t\t") << PackageName
825           Если (++NumPackagesPrinted >= MaxNumPackagesPrinted)
827             Выходит из ближайшего цикла или switch — break;
830         Если (Pair.Value.Num() > NumPackagesPrinted)
832           Операция — MessageWithDiagnostics << TEXT("\n\t\t...")
835         Если (++NumClassesPrinted >= MaxNumClassesPrinted)
837           Выходит из ближайшего цикла или switch — break;
840       Если (ClassFalsePositiveCounts.Num() > NumClassesPrinted)
842         Операция — MessageWithDiagnostics << TEXT("\n\t...")
844       Вызывает UE_CLOGF(COTFS.GetCookMode() != ECookMode::CookWorker, LogIncrementalValidate, Error, "%ls", *MessageWithDiagnostics)
847     Иначе
847       Если (StatusCounts[EPackageStatus::DeclaredUnmodified_FoundModified_OnIgnoreList] > 0)
849         Записывает в Message значение FString::Printf(TEXT("Packages Incrementally Skipped: %d: IncrementalSkipFalsePositive (Ignored): %d."), DetectedUnmodified, StatusCounts[EPackageStatus::DeclaredUnmodified_FoundModified_OnIgnoreList])
852         Вызывает UE_CLOGF(COTFS.GetCookMode() != ECookMode::CookWorker, LogIncrementalValidate, Warning, "%ls", *Message)
855       Иначе
857         Вызывает UE_CLOGF(COTFS.GetCookMode() != ECookMode::CookWorker, LogIncrementalValidate, Display, "%ls", *Message)
860     Выходит из ближайшего цикла или switch — break;
862   Ветка EPhase::Phase1
864     Объявляет — int32 DetectedUnmodified = StatusCounts[EPackageStatus::DeclaredUnmodified_ConfirmedUnmodified] + StatusCounts[EPackageStatus::DeclaredUnmodified_FoundModified_IndeterminismOrFalsePositive] + StatusCounts[EPackageStatus::DeclaredUnmodified_FoundModified_OnIgnoreList];
867     Вызывает UE_CLOGF(COTFS.GetCookMode() != ECookMode::CookWorker, LogIncrementalValidate, Display, "Modified: %d. DetectedUnmodified: %d. ValidatedUnmodified: %d. IncrementalSkipFalsePositiveOrIndeterminism: %d.", StatusCounts[EPackageStatus::DeclaredModified_WillNotVerify_Cooked], DetectedUnmodified, StatusCounts[EPackageStatus::DeclaredUnmodified_ConfirmedUnmodified] + StatusCounts[EPackageStatus::DeclaredUnmodified_FoundModified_OnIgnoreList], StatusCounts[EPackageStatus::DeclaredUnmodified_FoundModified_IndeterminismOrFalsePositive])
875     Вызывает Save()
876     Выходит из ближайшего цикла или switch — break;
878   Ветка EPhase::Phase2
880     Объявляет — int32 DetectedUnmodified = StatusCounts[EPackageStatus::DeclaredUnmodified_ConfirmedUnmodified] + StatusCounts[EPackageStatus::DeclaredUnmodified_FoundModified_IndeterminismOrFalsePositive] + StatusCounts[EPackageStatus::DeclaredUnmodified_FoundModified_Indeterminism] + StatusCounts[EPackageStatus::DeclaredUnmodified_FoundModified_FalsePositive] + StatusCounts[EPackageStatus::DeclaredUnmodified_FoundModified_OnIgnoreList];
885     Вызывает UE_CLOGF(COTFS.GetCookMode() != ECookMode::CookWorker, LogIncrementalValidate, Display, "Modified: %d. DetectedUnmodified: %d. ValidatedUnmodified: %d. Indeterminism: %d. IncrementalSkipFalsePositive: %d.", StatusCounts[EPackageStatus::DeclaredModified_WillNotVerify_Cooked], DetectedUnmodified, StatusCounts[EPackageStatus::DeclaredUnmodified_ConfirmedUnmodified] + StatusCounts[EPackageStatus::DeclaredUnmodified_FoundModified_OnIgnoreList], StatusCounts[EPackageStatus::DeclaredUnmodified_FoundModified_Indeterminism], StatusCounts[EPackageStatus::DeclaredUnmodified_FoundModified_FalsePositive] )
895     Объявляет — FString Message = FString::Printf(TEXT("Packages Incrementally Skipped: %d: IncrementalSkipFalsePositive: %d."), DetectedUnmodified, StatusCounts[EPackageStatus::DeclaredUnmodified_FoundModified_FalsePositive]);
898     Если (StatusCounts[EPackageStatus::DeclaredUnmodified_FoundModified_FalsePositive] > 0)
900       Вызывает UE_CLOGF(COTFS.GetCookMode() != ECookMode::CookWorker, LogIncrementalValidate, Error, "%ls", *Message)
903     Иначе
903       Если (StatusCounts[EPackageStatus::DeclaredUnmodified_FoundModified_OnIgnoreList] > 0)
905         Записывает в Message значение FString::Printf(TEXT("Packages Incrementally Skipped: %d: IncrementalSkipFalsePositive (Ignored): %d."), DetectedUnmodified, StatusCounts[EPackageStatus::DeclaredUnmodified_FoundModified_FalsePositive])
908         Вызывает UE_CLOGF(COTFS.GetCookMode() != ECookMode::CookWorker, LogIncrementalValidate, Warning, "%ls", *Message)
911       Иначе
913         Вызывает UE_CLOGF(COTFS.GetCookMode() != ECookMode::CookWorker, LogIncrementalValidate, Display, "%ls", *Message)
916     Выходит из ближайшего цикла или switch — break;
918   Ветка default
919     Вызывает checkNoEntry()
920     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1122673"></a>

## FIncrementalValidatePackageWriter::UpdateSaveArguments

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 924 · function

```
void FIncrementalValidatePackageWriter::UpdateSaveArguments(FSavePackageArgs & SaveArgs)
```

AST · строки 924–940

```
926 Выбор ветви — switch (SaveAction)
928   Ветка ESaveAction::CheckForDiffs
929     Вызывает Super::UpdateSaveArguments(SaveArgs)
930     Выходит из ближайшего цикла или switch — break;
931   Ветка ESaveAction::SaveToInner
932     Вызывает Inner->UpdateSaveArguments(SaveArgs)
933     Выходит из ближайшего цикла или switch — break;
934   Ветка ESaveAction::IgnoreResults
935     Выходит из ближайшего цикла или switch — break;
936   Ветка default
937     Вызывает checkNoEntry()
938     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1122674"></a>

## FIncrementalValidatePackageWriter::IsAnotherSaveNeeded

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 942 · function

```
bool FIncrementalValidatePackageWriter::IsAnotherSaveNeeded(FSavePackageResultStruct & PreviousResult,FSavePackageArgs & SaveArgs)
```

AST · строки 942–951

```
944 Объявляет — bool bResult = IsAnotherSaveNeededInternal(PreviousResult, SaveArgs);
945 Если (!bResult && COTFS.GetCookMode() != ECookMode::CookWorker)
947   Вызывает MarkPackageCompletedOnDirector(BeginInfo.PackageName, UE::Cook::FWorkerId::Local())
949 Возвращает bResult
```

<a id="sym-1122675"></a>

## FIncrementalValidatePackageWriter::IsAnotherSaveNeededInternal

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 953 · function

```
bool FIncrementalValidatePackageWriter::IsAnotherSaveNeededInternal(FSavePackageResultStruct & PreviousResult,FSavePackageArgs & SaveArgs)
```

AST · строки 953–1091

```
956 Записывает в bPackageFirstPass значение false
957 Вызывает checkf(!Inner->IsAnotherSaveNeeded(PreviousResult, SaveArgs), TEXT("FIncrementalValidatePackageWriter does not support an Inner that needs multiple saves."))
959 Если (PreviousResult == ESavePackageResult::Timeout)
961   Возвращает false
963 Выбор ветви — switch (SaveAction)
965   Ветка ESaveAction::CheckForDiffs
966     Выходит из ближайшего цикла или switch — break;
967   Ветка ESaveAction::SaveToInner
969     Возвращает false
970   Ветка ESaveAction::IgnoreResults
972     Возвращает false
973   Ветка default
974     Вызывает checkNoEntry()
975     Выходит из ближайшего цикла или switch — break;
978 Выбор ветви — switch (Phase)
980   Ветка EPhase::AllInOnePhase
981     Вызывает check(GetPackageStatus(BeginInfo.PackageName) == EPackageStatus::DeclaredUnmodified_NotYetProcessed)
982     Если (Super::IsAnotherSaveNeeded(PreviousResult, SaveArgs))
984       Возвращает true
986     Иначе
989       Объявляет — FCommitPackageInfo CommitInfo;
990       Записывает в CommitInfo.Status значение IPackageWriter::ECommitStatus::Success
991       Записывает в CommitInfo.PackageName значение BeginInfo.PackageName
992       Записывает в CommitInfo.WriteOptions значение EWriteOptions::None
993       Вызывает Super::CommitPackage(MoveTemp(CommitInfo))
995       Если (bIsDifferent && !bNewPackage)
997         Если (!PackageIgnoreList.Contains(BeginInfo.PackageName))
999           Вызывает SetPackageStatus(BeginInfo.PackageName, EPackageStatus::DeclaredUnmodified_FoundModified_FalsePositive)
1001         Иначе
1003           Вызывает SetPackageStatus(BeginInfo.PackageName, EPackageStatus::DeclaredUnmodified_FoundModified_OnIgnoreList)
1006       Иначе
1006         Если (!bNewPackage)
1008           Вызывает SetPackageStatus(BeginInfo.PackageName, EPackageStatus::DeclaredUnmodified_ConfirmedUnmodified)
1010         Иначе
1012           Вызывает SetPackageStatus(BeginInfo.PackageName, EPackageStatus::DeclaredModified_WillNotVerify_Cooked)
1015       Если (bReadOnly)
1017         Записывает в SaveAction значение ESaveAction::IgnoreResults
1018         Возвращает false
1020       Иначе
1022         Вызывает Inner->BeginPackage(BeginInfo)
1023         Записывает в SaveAction значение ESaveAction::SaveToInner
1024         Возвращает true
1027   Ветка EPhase::Phase1
1028     Если (Super::IsAnotherSaveNeeded(PreviousResult, SaveArgs))
1030       Возвращает true
1032     Иначе
1032       Если (bIsDifferent && !bNewPackage)
1036         Объявляет — FCommitPackageInfo CommitInfo;
1037         Записывает в CommitInfo.Status значение IPackageWriter::ECommitStatus::Success
1038         Записывает в CommitInfo.PackageName значение BeginInfo.PackageName
1039         Записывает в CommitInfo.WriteOptions значение EWriteOptions::None
1040         Вызывает Super::CommitPackage(MoveTemp(CommitInfo))
1041         Вызывает Inner->BeginPackage(BeginInfo)
1042         Записывает в SaveAction значение ESaveAction::SaveToInner
1044         Если (!PackageIgnoreList.Contains(BeginInfo.PackageName))
1048           Вызывает SetPackageStatus(BeginInfo.PackageName, EPackageStatus::DeclaredUnmodified_FoundModified_IndeterminismOrFalsePositive)
1050         Иначе
1052           Вызывает SetPackageStatus(BeginInfo.PackageName, EPackageStatus::DeclaredUnmodified_FoundModified_OnIgnoreList)
1055         Возвращает true
1057       Иначе
1057         Если (!bNewPackage)
1062           Вызывает SetPackageStatus(BeginInfo.PackageName, EPackageStatus::DeclaredUnmodified_ConfirmedUnmodified)
1064           Объявляет — TArray<FMessage> Messages;
1065           Вызывает PackageMessageMap.RemoveAndCopyValue(BeginInfo.PackageName, Messages)
1066           Перебор — for (FMessage& Message : Messages)
1069             Вызывает check(Message.Verbosity > ELogVerbosity::Warning)
1071           Возвращает false
1073         Иначе
1078           Вызывает SetPackageStatus(BeginInfo.PackageName, EPackageStatus::DeclaredModified_WillNotVerify_Cooked)
1079           Возвращает false
1081   Ветка EPhase::Phase2
1082     Вызывает LogIncrementalDifferences()
1086     Возвращает false
1087   Ветка default
1088     Вызывает checkNoEntry()
1089     Возвращает false
```

<a id="sym-1122676"></a>

## FIncrementalValidatePackageWriter::IsReadOnly

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 1093 · function

```
bool FIncrementalValidatePackageWriter::IsReadOnly() const
```

AST · строки 1093–1096

```
1095 Возвращает bReadOnly
```

<a id="sym-1122677"></a>

## FIncrementalValidatePackageWriter::OnDiffWriterMessage

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 1098 · function

```
void FIncrementalValidatePackageWriter::OnDiffWriterMessage(ELogVerbosity::Type Verbosity,FStringView Message)
```

AST · строки 1098–1101

```
1100 Вызывает PackageMessageMap.FindOrAdd(BeginInfo.PackageName).Add(FMessage{ FString(Message), Verbosity })
```

<a id="sym-1122678"></a>

## FIncrementalValidatePackageWriter::MarkPackageCompletedOnDirector

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 1103 · function

```
void FIncrementalValidatePackageWriter::MarkPackageCompletedOnDirector(FName PackageName,UE::Cook::FWorkerId WorkerId)
```

AST · строки 1103–1141

```
1106 Объявляет — FPackageStatusInfo* Status = PackageStatusMap.Find(PackageName);
1107 Объявляет — TArray<FMessage>* Messages = PackageMessageMap.Find(PackageName);
1109 Если (!Status || !Messages)
1111   Завершает вызов без значения
1114 Объявляет — int32& TotalCount = TotalStatusCounts.FindOrAdd(Status->Status, 0);
1115 Объявляет — TArray<FName>& ClassStatusArray = ClassStatusSummary.FindOrAdd(Status->AssetClass).FindOrAdd(Status->Status);
1116 Операция — ++TotalCount
1117 Вызывает ClassStatusArray.Add(PackageName)
1118 Если (LoggingSoftMaximum >= 0 && TotalCount > LoggingSoftMaximum && ClassStatusArray.Num() > 1)
1121   Завершает вызов без значения
1124 Выбор ветви — switch (Phase)
1126   Ветка EPhase::AllInOnePhase
1127     Перебор — for (FMessage& Message : *Messages)
1129       Вызывает FMsg::Logf(__FILE__, __LINE__, LogIncrementalValidate.GetCategoryName(), Message.Verbosity, TEXT("%s"), *ResolveText(Message.Text))
1132     Выходит из ближайшего цикла или switch — break;
1133   Ветка EPhase::Phase1
1134     Выходит из ближайшего цикла или switch — break;
1135   Ветка EPhase::Phase2
1136     Выходит из ближайшего цикла или switch — break;
1137   Ветка default
1138     Вызывает checkNoEntry()
1139     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1122679"></a>

## FIncrementalValidatePackageWriter::LogIncrementalDifferences

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 1143 · function

```
void FIncrementalValidatePackageWriter::LogIncrementalDifferences()
```

AST · строки 1143–1169

```
1150 Объявляет — bool bHasDeterminismIssue = bIsDifferent;
1151 Если (bHasDeterminismIssue)
1153   Вызывает UE_LOGF(LogIncrementalValidate, Display, "Could not validate %ls because it has a non-deterministic save.", *BeginInfo.PackageName.ToString())
1155   Вызывает SetPackageStatus(BeginInfo.PackageName, EPackageStatus::DeclaredUnmodified_FoundModified_Indeterminism)
1156   Завершает вызов без значения
1160 Вызывает SetPackageStatus(BeginInfo.PackageName, EPackageStatus::DeclaredUnmodified_FoundModified_FalsePositive)
1161 Вызывает FMsg::Logf(__FILE__, __LINE__, LogIncrementalValidate.GetCategoryName(), ELogVerbosity::Warning, TEXT("IncrementalSkipFalsePositive package %s."), *BeginInfo.PackageName.ToString())
1163 Объявляет — TArray<FMessage>& Messages = PackageMessageMap.FindOrAdd(BeginInfo.PackageName);
1164 Перебор — for (const FMessage& Message : Messages)
1166   Вызывает FMsg::Logf(__FILE__, __LINE__, LogIncrementalValidate.GetCategoryName(), Message.Verbosity, TEXT("%s"), *ResolveText(Message.Text))
```

<a id="sym-1122680"></a>

## FIncrementalValidatePackageWriter::Save

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 1171 · function

```
void FIncrementalValidatePackageWriter::Save()
```

AST · строки 1171–1185

```
1173 Объявляет — FString IncrementalValidatePath = GetIncrementalValidatePath();
1174 Объявляет — TUniquePtr<FArchive> DiskArchive(IFileManager::Get().CreateFileWriter(*IncrementalValidatePath));
1176 Если (!DiskArchive)
1178   Вызывает UE_LOGF(LogIncrementalValidate, Error, "Could not write to file %ls. This file is needed to store results for the -IncrementalValidate cook.", *IncrementalValidatePath)
1181   Завершает вызов без значения
1183 Объявляет — FNameAsStringProxyArchive Ar(*DiskArchive);
1184 Вызывает Serialize(Ar)
```

<a id="sym-1122681"></a>

## FIncrementalValidatePackageWriter::Load

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 1187 · function

```
void FIncrementalValidatePackageWriter::Load()
```

AST · строки 1187–1204

```
1189 Объявляет — FString IncrementalValidatePath = GetIncrementalValidatePath();
1190 Объявляет — TUniquePtr<FArchive> DiskArchive(IFileManager::Get().CreateFileReader(*IncrementalValidatePath));
1191 Если (!DiskArchive)
1193   Вызывает UE_LOGF(LogIncrementalValidate, Fatal, "Could not load file %ls. This file is required and should have been written by the -IncrementalValidatePhase1 cook.", *IncrementalValidatePath)
1196   Завершает вызов без значения
1198 Объявляет — FNameAsStringProxyArchive Ar(*DiskArchive);
1199 Вызывает Serialize(Ar)
1200 Если (Ar.IsError())
1202   Вызывает UE_LOGF(LogIncrementalValidate, Fatal, "Corrupt file %ls", *IncrementalValidatePath)
```

<a id="sym-1122682"></a>

## FIncrementalValidatePackageWriter::Serialize

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 1206 · function

```
void FIncrementalValidatePackageWriter::Serialize(FArchive & Ar)
```

AST · строки 1206–1218

```
1208 Объявляет — constexpr int32 LatestVersion = 0;
1209 Объявляет — int32 Version = LatestVersion;
1210 Операция — Ar << Version
1211 Если (Ar.IsLoading() && Version != LatestVersion)
1213   Вызывает Ar.SetError()
1214   Завершает вызов без значения
1216 Операция — Ar << PackageStatusMap
1217 Операция — Ar << PackageMessageMap
```

<a id="sym-1122683"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 1220 · function

```
FArchive & operator <<(FArchive & Ar,FIncrementalValidatePackageWriter::FMessage & Message)
```

Границы Ctags · строки 1220–1229

```
1222 Объявляет — uint8 Verbosity = static_cast<uint8>(Message.Verbosity);
1223 Операция — Ar << Verbosity << Message.Text
1224 Если (Ar.IsLoading())
1226   Записывает в Message.Verbosity значение static_cast<ELogVerbosity::Type>(Verbosity)
1228 Возвращает Ar
```

<a id="sym-1122684"></a>

## FIncrementalValidatePackageWriter::GetIncrementalValidatePath

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 1231 · function

```
FString FIncrementalValidatePackageWriter::GetIncrementalValidatePath() const
```

AST · строки 1231–1234

```
1233 Возвращает FPaths::Combine(MetadataPath, FString(IncrementalValidateFilename))
```

<a id="sym-1122685"></a>

## FIncrementalValidatePackageWriter::GetPackageStatus

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 1236 · function

```
FIncrementalValidatePackageWriter::EPackageStatus FIncrementalValidatePackageWriter::GetPackageStatus(FName PackageName) const
```

AST · строки 1236–1243

```
1238 Если (const FPackageStatusInfo* Info = PackageStatusMap.Find(PackageName))
1240   Возвращает Info->Status
1242 Возвращает EPackageStatus::NotYetProcessed
```

<a id="sym-1122686"></a>

## FIncrementalValidatePackageWriter::SetPackageStatus

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 1245 · function

```
void FIncrementalValidatePackageWriter::SetPackageStatus(FName PackageName,EPackageStatus NewStatus)
```

AST · строки 1245–1260

```
1247 Объявляет — FPackageStatusInfo& Info = PackageStatusMap.FindOrAdd(PackageName);
1248 Записывает в Info.Status значение NewStatus
1249 Выбор ветви — switch (NewStatus)
1251   Ветка EPackageStatus::DeclaredUnmodified_ConfirmedUnmodified
1251     Операция — [[fallthrough]];
1252   Ветка EPackageStatus::DeclaredModified_WillNotVerify_Cooked
1252     Операция — [[fallthrough]];
1253   Ветка EPackageStatus::DeclaredModified_WillNotVerify_NotCooked
1255     Записывает в Info.AssetClass значение FTopLevelAssetPath()
1256     Выходит из ближайшего цикла или switch — break;
1257   Ветка default
1258     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1122687"></a>

## FIncrementalValidatePackageWriter::CountPackagesByStatus

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 1262 · function

```
FIncrementalValidatePackageWriter::FStatusCounts FIncrementalValidatePackageWriter::CountPackagesByStatus()
```

AST · строки 1262–1272

```
1264 Объявляет — FIncrementalValidatePackageWriter::FStatusCounts StatusCounts;
1266 Перебор — for (const TPair<FName,FPackageStatusInfo>& Pair : PackageStatusMap)
1268   Операция — StatusCounts[Pair.Value.Status]++
1271 Возвращает StatusCounts
```

<a id="sym-1122688"></a>

## FIncrementalValidatePackageWriter::GetClassStatusSummary

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 1274 · function

```
TMap<FTopLevelAssetPath,TArray<FName>> FIncrementalValidatePackageWriter::GetClassStatusSummary(EPackageStatus PackageStatus)
```

AST · строки 1274–1291

```
1276 Объявляет — TMap<FTopLevelAssetPath, TArray<FName>> Result;
1277 Перебор — for (const TPair<FTopLevelAssetPath, TMap<EPackageStatus, TArray<FName>>>& Pair : ClassStatusSummary)
1279   Объявляет — const TArray<FName>* Packages = Pair.Value.Find(PackageStatus);
1280   Если (Packages)
1282     Вызывает Result.Add(Pair.Key, *Packages)
1286 Вызывает Result.ValueSort([](const TArray<FName>& A, const TArray<FName>& B) { return A.Num() > B.Num(); })
1290 Возвращает Result
```

<a id="sym-1122689"></a>

## FIncrementalValidatePackageWriter::GetClassStatusSummary::__anon7abf826c0102

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.cpp, строка 1287 · function

```
FIncrementalValidatePackageWriter::GetClassStatusSummary::__anon7abf826c0102(const TArray<FName>& A, const TArray<FName>& B)
```

Лямбда AST · строки 1287–1289

```
1286 Захват лямбды — []
1288 Возвращает A.Num() > B.Num()
```

<a id="sym-1122690"></a>

## FIncrementalValidatePackageWriter::FIncrementalValidatePackageWriter

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 24 · prototype

```
FIncrementalValidatePackageWriter::FIncrementalValidatePackageWriter(UCookOnTheFlyServer & InCOTFS,TUniquePtr<ICookedPackageWriter> && InInner,EPhase InPhase,const FString & ResolvedMetadataPath,UE::Cook::FDeterminismManager * InDeterminismManager)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122656)

<a id="sym-1122691"></a>

## FIncrementalValidatePackageWriter::BeginPackage

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 29 · prototype

```
void FIncrementalValidatePackageWriter::BeginPackage(const FBeginPackageInfo & Info)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122657)

Комментарий исходника

```
IPackageWriter
```

<a id="sym-1122692"></a>

## FIncrementalValidatePackageWriter::CommitPackage

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 30 · prototype

```
void FIncrementalValidatePackageWriter::CommitPackage(FCommitPackageInfo && Info)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122658)

<a id="sym-1122693"></a>

## FIncrementalValidatePackageWriter::WritePackageData

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 31 · prototype

```
void FIncrementalValidatePackageWriter::WritePackageData(const FPackageInfo & Info,FLargeMemoryWriter & ExportsArchive,const TArray<FFileRegion> & FileRegions)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122659)

<a id="sym-1122694"></a>

## FIncrementalValidatePackageWriter::WriteBulkData

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 33 · prototype

```
void FIncrementalValidatePackageWriter::WriteBulkData(const FBulkDataInfo & Info,const FIoBuffer & BulkData,const TArray<FFileRegion> & FileRegions)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122660)

<a id="sym-1122695"></a>

## FIncrementalValidatePackageWriter::WriteAdditionalFile

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 35 · prototype

```
void FIncrementalValidatePackageWriter::WriteAdditionalFile(const FAdditionalFileInfo & Info,const FIoBuffer & FileData)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122661)

<a id="sym-1122696"></a>

## FIncrementalValidatePackageWriter::WriteLinkerAdditionalData

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 36 · prototype

```
void FIncrementalValidatePackageWriter::WriteLinkerAdditionalData(const FLinkerAdditionalDataInfo & Info,const FIoBuffer & Data,const TArray<FFileRegion> & FileRegions)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122662)

<a id="sym-1122697"></a>

## FIncrementalValidatePackageWriter::WritePackageTrailer

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 38 · prototype

```
void FIncrementalValidatePackageWriter::WritePackageTrailer(const FPackageTrailerInfo & Info,const FIoBuffer & Data)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122663)

<a id="sym-1122698"></a>

## FIncrementalValidatePackageWriter::GetExportsFooterSize

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 39 · prototype

```
int64 FIncrementalValidatePackageWriter::GetExportsFooterSize()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122664)

<a id="sym-1122699"></a>

## FIncrementalValidatePackageWriter::CreateLinkerArchive

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 40 · prototype

```
TUniquePtr<FLargeMemoryWriter> FIncrementalValidatePackageWriter::CreateLinkerArchive(FName PackageName,UObject * Asset,uint16 MultiOutputIndex)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122665)

<a id="sym-1122700"></a>

## FIncrementalValidatePackageWriter::CreateLinkerExportsArchive

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 41 · prototype

```
TUniquePtr<FLargeMemoryWriter> FIncrementalValidatePackageWriter::CreateLinkerExportsArchive(FName PackageName,UObject * Asset,uint16 MultiOutputIndex)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122666)

<a id="sym-1122701"></a>

## FIncrementalValidatePackageWriter::IsPreSaveCompleted

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 42 · prototype

```
bool FIncrementalValidatePackageWriter::IsPreSaveCompleted() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122667)

<a id="sym-1122702"></a>

## FIncrementalValidatePackageWriter::GetCookCapabilities

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 45 · prototype

```
FCookCapabilities FIncrementalValidatePackageWriter::GetCookCapabilities() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122668)

Комментарий исходника

```
ICookedPackageWriter
```

<a id="sym-1122703"></a>

## FIncrementalValidatePackageWriter::Initialize

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 46 · prototype

```
void FIncrementalValidatePackageWriter::Initialize(const FCookInfo & CookInfo)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122669)

<a id="sym-1122704"></a>

## FIncrementalValidatePackageWriter::UpdatePackageModifiedStatus

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 47 · prototype

```
void FIncrementalValidatePackageWriter::UpdatePackageModifiedStatus(FUpdatePackageModifiedStatusContext & Context)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122670)

<a id="sym-1122705"></a>

## FIncrementalValidatePackageWriter::BeginCook

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 48 · prototype

```
void FIncrementalValidatePackageWriter::BeginCook(const FCookInfo & Info)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122671)

<a id="sym-1122706"></a>

## FIncrementalValidatePackageWriter::EndCook

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 49 · prototype

```
void FIncrementalValidatePackageWriter::EndCook(const FCookInfo & Info)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122672)

<a id="sym-1122707"></a>

## FIncrementalValidatePackageWriter::UpdateSaveArguments

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 50 · prototype

```
void FIncrementalValidatePackageWriter::UpdateSaveArguments(FSavePackageArgs & SaveArgs)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122673)

<a id="sym-1122708"></a>

## FIncrementalValidatePackageWriter::IsAnotherSaveNeeded

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 51 · prototype

```
bool FIncrementalValidatePackageWriter::IsAnotherSaveNeeded(FSavePackageResultStruct & PreviousResult,FSavePackageArgs & SaveArgs)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122674)

<a id="sym-1122709"></a>

## FIncrementalValidatePackageWriter::IsReadOnly

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 54 · prototype

```
bool FIncrementalValidatePackageWriter::IsReadOnly() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122676)

Комментарий исходника

```
FIncrementalValidatePackageWriter-specific public functions
```

<a id="sym-1122710"></a>

## FIncrementalValidatePackageWriter::FStatusCounts::FStatusCounts

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 87 · function

```
FIncrementalValidatePackageWriter::FStatusCounts::FStatusCounts()
```

AST · строки 87–90

```
89 Записывает в Data значение MakeUniformStaticArray<uint32, (uint32)EPackageStatus::Count>(0)
```

<a id="sym-1122711"></a>

## FIncrementalValidatePackageWriter::FStatusCounts::operator []

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 92 · function

```
uint32 & FIncrementalValidatePackageWriter::FStatusCounts::operator [](EPackageStatus PackageStatus)
```

Границы Ctags · строки 92–95

```
94 Возвращает Data[(uint32)PackageStatus]
```

<a id="sym-1122712"></a>

## FIncrementalValidatePackageWriter::OnDiffWriterMessage

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 108 · prototype

```
void FIncrementalValidatePackageWriter::OnDiffWriterMessage(ELogVerbosity::Type Verbosity,FStringView Message)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122677)

<a id="sym-1122713"></a>

## FIncrementalValidatePackageWriter::LogIncrementalDifferences

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 109 · prototype

```
void FIncrementalValidatePackageWriter::LogIncrementalDifferences()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122679)

<a id="sym-1122714"></a>

## FIncrementalValidatePackageWriter::Save

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 110 · prototype

```
void FIncrementalValidatePackageWriter::Save()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122680)

<a id="sym-1122715"></a>

## FIncrementalValidatePackageWriter::Load

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 111 · prototype

```
void FIncrementalValidatePackageWriter::Load()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122681)

<a id="sym-1122716"></a>

## FIncrementalValidatePackageWriter::Serialize

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 112 · prototype

```
void FIncrementalValidatePackageWriter::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122682)

<a id="sym-1122717"></a>

## FIncrementalValidatePackageWriter::GetIncrementalValidatePath

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 113 · prototype

```
FString FIncrementalValidatePackageWriter::GetIncrementalValidatePath() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122684)

<a id="sym-1122718"></a>

## FIncrementalValidatePackageWriter::GetPackageStatus

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 114 · prototype

```
EPackageStatus FIncrementalValidatePackageWriter::GetPackageStatus(FName PackageName) const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122685)

<a id="sym-1122719"></a>

## FIncrementalValidatePackageWriter::SetPackageStatus

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 115 · prototype

```
void FIncrementalValidatePackageWriter::SetPackageStatus(FName PackageName,EPackageStatus NewStatus)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122686)

<a id="sym-1122720"></a>

## FIncrementalValidatePackageWriter::CountPackagesByStatus

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 116 · prototype

```
FStatusCounts FIncrementalValidatePackageWriter::CountPackagesByStatus()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122687)

<a id="sym-1122721"></a>

## FIncrementalValidatePackageWriter::GetClassStatusSummary

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 117 · prototype

```
TMap<FTopLevelAssetPath,TArray<FName>> FIncrementalValidatePackageWriter::GetClassStatusSummary(EPackageStatus PackageStatus)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122688)

<a id="sym-1122722"></a>

## FIncrementalValidatePackageWriter::IsAnotherSaveNeededInternal

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 118 · prototype

```
bool FIncrementalValidatePackageWriter::IsAnotherSaveNeededInternal(FSavePackageResultStruct & PreviousResult,FSavePackageArgs & SaveArgs)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122675)

<a id="sym-1122723"></a>

## FIncrementalValidatePackageWriter::MarkPackageCompletedOnDirector

Source/Editor/UnrealEd/Private/Cooker/IncrementalValidatePackageWriter.h, строка 119 · prototype

```
void FIncrementalValidatePackageWriter::MarkPackageCompletedOnDirector(FName PackageName,UE::Cook::FWorkerId WorkerId)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122678)

<a id="sym-1122724"></a>

## FPackageRegistry::Add

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 34 · function

```
void FPackageRegistry::Add(TArrayView<FAssetData> Assets)
```

AST · строки 34–42

```
36 Объявляет — FScopeLock _(&CriticalSection);
38 Перебор — for (const FAssetData& Asset : Assets)
40   Вызывает PackageIdToName.Add(FPackageId::FromName(Asset.PackageName), Asset.PackageName)
```

<a id="sym-1122725"></a>

## FPackageRegistry::Add

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 44 · function

```
void FPackageRegistry::Add(FName PackageName)
```

AST · строки 44–48

```
46 Объявляет — FScopeLock _(&CriticalSection);
47 Вызывает PackageIdToName.Add(FPackageId::FromName(PackageName), PackageName)
```

<a id="sym-1122726"></a>

## FPackageRegistry::Get

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 50 · function

```
FName FPackageRegistry::Get(FPackageId PackageId) const
```

AST · строки 50–54

```
52 Объявляет — FScopeLock _(&CriticalSection);
53 Возвращает PackageIdToName.FindRef(PackageId)
```

<a id="sym-1122727"></a>

## FPackageRegistry::Num

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 56 · function

```
uint64 FPackageRegistry::Num() const
```

AST · строки 56–60

```
58 Объявляет — FScopeLock _(&CriticalSection);
59 Возвращает PackageIdToName.Num()
```

<a id="sym-1122728"></a>

## FPackageRegistry::ForEachPackage

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 65 · function

```
void FPackageRegistry::ForEachPackage(TFunction<void (const FPackageId &,const FName &)> Visitor) const
```

AST · строки 65–72

```
67 Объявляет — FScopeLock _(&CriticalSection);
68 Перебор — for (const TPair<FPackageId, FName>& Entry : PackageIdToName)
70   Вызывает Visitor(Entry.Key, Entry.Value)
```

<a id="sym-1122729"></a>

## FIoStoreCookOnTheFlyRequestManager::FIoStoreCookOnTheFlyRequestManager

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 83 · function

```
FIoStoreCookOnTheFlyRequestManager::FIoStoreCookOnTheFlyRequestManager(UE::Cook::ICookOnTheFlyServer & InCookOnTheFlyServer,const IAssetRegistry * AssetRegistry,TSharedRef<UE::Cook::ICookOnTheFlyNetworkServer> InConnectionServer)
```

AST · строки 83–98

```
84 Инициализирует — : CookOnTheFlyServer(InCookOnTheFlyServer) , ConnectionServer(InConnectionServer) , ServiceId(FExternalCookOnTheFlyServer::GenerateServiceId())
88 Объявляет — using namespace UE::Cook;
90 Вызывает ConnectionServer->OnClientConnected().AddRaw(this, &FIoStoreCookOnTheFlyRequestManager::OnClientConnected)
91 Вызывает ConnectionServer->OnClientDisconnected().AddRaw(this, &FIoStoreCookOnTheFlyRequestManager::OnClientDisconnected)
92 Вызывает ConnectionServer->OnRequest(ECookOnTheFlyMessage::GetCookedPackages).BindRaw(this, &FIoStoreCookOnTheFlyRequestManager::HandleClientRequest)
93 Вызывает ConnectionServer->OnRequest(ECookOnTheFlyMessage::CookPackage).BindRaw(this, &FIoStoreCookOnTheFlyRequestManager::HandleClientRequest)
94 Вызывает ConnectionServer->OnRequest(ECookOnTheFlyMessage::RecookPackages).BindRaw(this, &FIoStoreCookOnTheFlyRequestManager::HandleClientRequest)
95 Вызывает ConnectionServer->OnRequest(ECookOnTheFlyMessage::GetAllOnDiskPackages).BindRaw(this, &FIoStoreCookOnTheFlyRequestManager::HandleClientRequest)
97 Записывает в MessageEndpoint значение FMessageEndpoint::Builder("FCookOnTheFly")
```

<a id="sym-1122730"></a>

## FIoStoreCookOnTheFlyRequestManager::FPlatformContext::FPlatformContext

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 118 · function

```
FIoStoreCookOnTheFlyRequestManager::FPlatformContext::FPlatformContext(FIoStoreCookOnTheFlyRequestManager & InManager,FName InPlatformName,IPackageStoreWriter * InPackageWriter)
```

AST · строки 118–123

```
119 Инициализирует — : PlatformName(InPlatformName) , Manager(InManager) , PackageWriter(InPackageWriter)
122 Пустое тело функции.
```

<a id="sym-1122731"></a>

## FIoStoreCookOnTheFlyRequestManager::FPlatformContext::~FPlatformContext

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 125 · function

```
FIoStoreCookOnTheFlyRequestManager::FPlatformContext::~FPlatformContext()
```

AST · строки 125–143

```
127 Если (PackageCookedEvent)
129   Вызывает FPlatformProcess::ReturnSynchEventToPool(PackageCookedEvent)
131 Объявляет — FScopeLock _(&GetLock());
132 Если (bCookSessionRequested)
138   Вызывает check(!bCookSessionRequestInProgress)
139   Вызывает Manager.CookOnTheFlyServer.RemovePlatform(PlatformName)
140   Записывает в bCookSessionRequested значение false
141   Вызывает CookerReadyForRequests->Reset()
```

<a id="sym-1122732"></a>

## FIoStoreCookOnTheFlyRequestManager::FPlatformContext::GetLock

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 145 · function

```
FCriticalSection & FIoStoreCookOnTheFlyRequestManager::FPlatformContext::GetLock()
```

Границы Ctags · строки 145–148

```
147 Возвращает CriticalSection
```

<a id="sym-1122733"></a>

## FIoStoreCookOnTheFlyRequestManager::FPlatformContext::GetCompletedPackages

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 150 · function

```
void FIoStoreCookOnTheFlyRequestManager::FPlatformContext::GetCompletedPackages(UE::ZenCookOnTheFly::Messaging::FCompletedPackages & OutCompletedPackages)
```

AST · строки 150–164

```
152 Вызывает OutCompletedPackages.CookedPackages.Reserve(OutCompletedPackages.CookedPackages.Num() + Packages.Num())
153 Перебор — for (const auto& KV : Packages)
155   Если (KV.Value->Status == EPackageStatus::Cooked)
157     Вызывает OutCompletedPackages.CookedPackages.Add(KV.Value->Entry)
159   Иначе
159     Если (KV.Value->Status == EPackageStatus::Failed)
161       Вызывает OutCompletedPackages.FailedPackages.Add(KV.Key)
```

<a id="sym-1122734"></a>

## FIoStoreCookOnTheFlyRequestManager::FPlatformContext::OnSessionStarted

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 166 · function

```
void FIoStoreCookOnTheFlyRequestManager::FPlatformContext::OnSessionStarted()
```

AST · строки 166–180

```
168 Объявляет — FScopeLock _(&GetLock());
169 Если (bCookSessionRequested)
171   Завершает вызов без значения
174 Если (bCookSessionRequestInProgress)
176   Записывает в bCookSessionRequested значение true
177   Записывает в bCookSessionRequestInProgress значение false
179 Вызывает CookerReadyForRequests->Trigger()
```

<a id="sym-1122735"></a>

## FIoStoreCookOnTheFlyRequestManager::FPlatformContext::RequestCookSessionAndWait

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 182 · function

```
void FIoStoreCookOnTheFlyRequestManager::FPlatformContext::RequestCookSessionAndWait()
```

AST · строки 182–218

```
184 Объявляет — bool bCallOnSessionStartedManually = false;
186 Объявляет — FScopeLock _(&GetLock());
187 Если (bCookSessionRequested)
189   Завершает вызов без значения
191 Если (!bCookSessionRequestInProgress)
193   Записывает в bCookSessionRequestInProgress значение true
194   Объявляет — bool bAlreadyInitialized = false;
195   Вызывает Manager.CookOnTheFlyServer.AddPlatform(PlatformName, bAlreadyInitialized)
196   Если (bAlreadyInitialized)
200     Записывает в bCallOnSessionStartedManually значение true
204 Если (bCallOnSessionStartedManually)
206   Вызывает Manager.OnSessionStarted(PlatformName, false /* bFirstSessionInThisProcess */)
209 Если (CookerReadyForRequests->Wait(0))
211   Завершает вызов без значения
216 Вызывает check(!Manager.CookOnTheFlyServer.IsSchedulerThread())
217 Вызывает CookerReadyForRequests->Wait()
```

<a id="sym-1122736"></a>

## FIoStoreCookOnTheFlyRequestManager::FPlatformContext::RequestCook

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 220 · function

```
EPackageStoreEntryStatus FIoStoreCookOnTheFlyRequestManager::FPlatformContext::RequestCook(UE::Cook::ICookOnTheFlyServer & InCookOnTheFlyServer,const FPackageId & PackageId,FPackageStoreEntryResource & OutEntry)
```

AST · строки 220–261

```
222 Объявляет — FPackage& Package = GetPackage(PackageId);
223 Вызывает check(Manager.bCookerGlobalsInitialized)
224 Объявляет — FName PackageName = Manager.PackageRegistry.Get(PackageId);
225 Если (Package.Status == EPackageStatus::Cooked)
227   Вызывает UE_LOGF(LogCookOnTheFly, Verbose, "0x%ls was already cooked", *LexToString(PackageId))
228   Записывает в OutEntry значение Package.Entry
229   Возвращает EPackageStoreEntryStatus::Ok
231 Иначе
231   Если (Package.Status == EPackageStatus::Failed)
233     Вызывает UE_LOGF(LogCookOnTheFly, Warning, "Failed to cook package 0x%ls '%ls'", *LexToString(PackageId), *PackageName.ToString())
234     Возвращает EPackageStoreEntryStatus::Missing
236   Иначе
236     Если (Package.Status == EPackageStatus::Cooking)
238       Вызывает UE_LOGF(LogCookOnTheFly, Verbose, "0x%ls was already cooking", *LexToString(PackageId))
239       Возвращает EPackageStoreEntryStatus::Pending
241 Если (PackageName.IsNone())
243   Вызывает UE_LOGF(LogCookOnTheFly, Warning, "Received cook request for unknown package 0x%ls", *LexToString(PackageId))
244   Возвращает EPackageStoreEntryStatus::Missing
246 Объявляет — FString Filename;
247 Если (FPackageName::TryConvertLongPackageNameToFilename(PackageName.ToString(), Filename))
249   Вызывает UE_LOGF(LogCookOnTheFly, Verbose, "Cooking package 0x%ls '%ls'", *LexToString(PackageId), *PackageName.ToString())
250   Записывает в Package.Status значение EPackageStatus::Cooking
251   Объявляет — const bool bEnqueued = InCookOnTheFlyServer.EnqueueCookRequest(UE::Cook::FCookPackageRequest{ PlatformName, Filename });
252   Вызывает check(bEnqueued)
253   Возвращает EPackageStoreEntryStatus::Pending
255 Иначе
257   Вызывает UE_LOGF(LogCookOnTheFly, Warning, "Failed to cook package 0x%ls '%ls' (File not found)", *LexToString(PackageId), *PackageName.ToString())
258   Записывает в Package.Status значение EPackageStatus::Failed
259   Возвращает EPackageStoreEntryStatus::Missing
```

<a id="sym-1122737"></a>

## FIoStoreCookOnTheFlyRequestManager::FPlatformContext::RequestRecook

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 263 · function

```
void FIoStoreCookOnTheFlyRequestManager::FPlatformContext::RequestRecook(UE::Cook::ICookOnTheFlyServer & InCookOnTheFlyServer,const FPackageId & PackageId,const FName & PackageName)
```

AST · строки 263–284

```
265 Объявляет — FPackage& Package = GetPackage(PackageId);
266 Если (Package.Status != EPackageStatus::Cooked && Package.Status != EPackageStatus::Failed)
268   Вызывает UE_LOGF(LogCookOnTheFly, Verbose, "Skipping recook of package 0x%ls '%ls' that was not cooked", *LexToString(PackageId), *PackageName.ToString())
269   Завершает вызов без значения
271 Объявляет — FString Filename;
272 Если (FPackageName::TryConvertLongPackageNameToFilename(PackageName.ToString(), Filename))
274   Вызывает UE_LOGF(LogCookOnTheFly, Verbose, "Recooking package 0x%ls '%ls'", *LexToString(PackageId), *PackageName.ToString())
275   Записывает в Package.Status значение EPackageStatus::Cooking
276   Объявляет — const bool bEnqueued = InCookOnTheFlyServer.EnqueueCookRequest(UE::Cook::FCookPackageRequest{ PlatformName, Filename });
277   Вызывает check(bEnqueued)
279 Иначе
281   Вызывает UE_LOGF(LogCookOnTheFly, Warning, "Failed to recook package 0x%ls '%ls' (File not found)", *LexToString(PackageId), *PackageName.ToString())
282   Записывает в Package.Status значение EPackageStatus::Failed
```

<a id="sym-1122738"></a>

## FIoStoreCookOnTheFlyRequestManager::FPlatformContext::MarkAsFailed

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 286 · function

```
void FIoStoreCookOnTheFlyRequestManager::FPlatformContext::MarkAsFailed(FPackageId PackageId,FName PackageName,UE::ZenCookOnTheFly::Messaging::FCompletedPackages & OutCompletedPackages)
```

AST · строки 286–296

```
290 Объявляет — FPackage& Package = GetPackage(PackageId);
291 Записывает в Package.Status значение EPackageStatus::Failed
292 Если (PackageCookedEvent)
294   Вызывает PackageCookedEvent->Trigger()
```

<a id="sym-1122739"></a>

## FIoStoreCookOnTheFlyRequestManager::FPlatformContext::MarkAsCooked

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 298 · function

```
void FIoStoreCookOnTheFlyRequestManager::FPlatformContext::MarkAsCooked(FPackageId PackageId,const FPackageStoreEntryResource & Entry,UE::ZenCookOnTheFly::Messaging::FCompletedPackages & OutCompletedPackages)
```

AST · строки 298–309

```
300 Вызывает UE_LOGF(LogCookOnTheFly, Verbose, "0x%ls cooked", *LexToString(PackageId))
301 Объявляет — FPackage& Package = GetPackage(PackageId);
302 Записывает в Package.Status значение EPackageStatus::Cooked
303 Записывает в Package.Entry значение Entry
304 Вызывает OutCompletedPackages.CookedPackages.Add(Entry)
305 Если (PackageCookedEvent)
307   Вызывает PackageCookedEvent->Trigger()
```

<a id="sym-1122740"></a>

## FIoStoreCookOnTheFlyRequestManager::FPlatformContext::AddExistingPackages

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 311 · function

```
void FIoStoreCookOnTheFlyRequestManager::FPlatformContext::AddExistingPackages(TArrayView<const FPackageStoreEntryResource> Entries,TArrayView<const IPackageStoreWriter::FOplogCookInfo> CookInfos)
```

AST · строки 311–333

```
313 Вызывает Packages.Reserve(Entries.Num())
315 Цикл — for (int32 EntryIndex = 0, Num = Entries.Num(); EntryIndex < Num; ++EntryIndex)
317   Объявляет — const FPackageStoreEntryResource& Entry = Entries[EntryIndex];
318   Объявляет — const IPackageStoreWriter::FOplogCookInfo& CookInfo = CookInfos[EntryIndex];
319   Объявляет — const FPackageId PackageId = Entry.GetPackageId();
321   Объявляет — FPackage& Package = GetPackage(PackageId);
323   Если (CookInfo.bUpToDate)
325     Записывает в Package.Status значение EPackageStatus::Cooked
326     Записывает в Package.Entry значение Entry
328   Иначе
330     Записывает в Package.Status значение EPackageStatus::None
```

<a id="sym-1122741"></a>

## FIoStoreCookOnTheFlyRequestManager::FPlatformContext::GetPackage

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 335 · function

```
FPackage & FIoStoreCookOnTheFlyRequestManager::FPlatformContext::GetPackage(FPackageId PackageId)
```

Границы Ctags · строки 335–340

```
337 Объявляет — TUniquePtr<FPackage>& Package = Packages.FindOrAdd(PackageId, MakeUnique<FPackage>());
338 Вызывает check(Package.IsValid())
339 Возвращает *Package
```

<a id="sym-1122742"></a>

## FIoStoreCookOnTheFlyRequestManager::FPlatformContext::AddSingleThreadedClient

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 342 · function

```
void FIoStoreCookOnTheFlyRequestManager::FPlatformContext::AddSingleThreadedClient()
```

AST · строки 342–349

```
344 Операция — ++SingleThreadedClientsCount
345 Если (!PackageCookedEvent)
347   Записывает в PackageCookedEvent значение FPlatformProcess::GetSynchEventFromPool()
```

<a id="sym-1122743"></a>

## FIoStoreCookOnTheFlyRequestManager::FPlatformContext::RemoveSingleThreadedClient

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 351 · function

```
void FIoStoreCookOnTheFlyRequestManager::FPlatformContext::RemoveSingleThreadedClient()
```

AST · строки 351–359

```
353 Вызывает check(SingleThreadedClientsCount >= 0)
354 Если (!SingleThreadedClientsCount)
356   Вызывает FPlatformProcess::ReturnSynchEventToPool(PackageCookedEvent)
357   Записывает в PackageCookedEvent значение nullptr
```

<a id="sym-1122744"></a>

## FIoStoreCookOnTheFlyRequestManager::FPlatformContext::WaitForCook

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 361 · function

```
void FIoStoreCookOnTheFlyRequestManager::FPlatformContext::WaitForCook()
```

AST · строки 361–365

```
363 Вызывает check(PackageCookedEvent)
364 Вызывает PackageCookedEvent->Wait()
```

<a id="sym-1122745"></a>

## FIoStoreCookOnTheFlyRequestManager::Initialize

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 380 · function

```
bool FIoStoreCookOnTheFlyRequestManager::Initialize()
```

AST · строки 380–393

```
382 Объявляет — using namespace UE::Cook;
384 Объявляет — TArray<TSharedPtr<FInternetAddr>> ListenAddresses;
385 Если (MessageEndpoint.IsValid() && ConnectionServer->GetAddressList(ListenAddresses))
387   Объявляет — FZenCookOnTheFlyRegisterServiceMessage* RegisterServiceMessage = FMessageEndpoint::MakeMessage<FZenCookOnTheFlyRegisterServiceMessage>();
388   Записывает в RegisterServiceMessage->ServiceId значение ServiceId
389   Записывает в RegisterServiceMessage->Port значение ListenAddresses[0]->GetPort()
390   Вызывает MessageEndpoint->Publish(RegisterServiceMessage)
392 Возвращает true
```

<a id="sym-1122746"></a>

## FIoStoreCookOnTheFlyRequestManager::InitializeCookSessionGlobals

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 395 · function

```
void FIoStoreCookOnTheFlyRequestManager::InitializeCookSessionGlobals()
```

AST с фрагментами · строки 395–410

```
400 Если (bCookerGlobalsInitialized)
402   Завершает вызов без значения
404 Операция — ON_SCOPE_EXIT{ bCookerGlobalsInitialized = true; }
406 Объявляет — TArray<FAssetData> AllAssets;
407 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
408 Вызывает AssetRegistry->GetAllAssets(AllAssets, true)
409 Вызывает PackageRegistry.Add(AllAssets)
```

<a id="sym-1122747"></a>

## FIoStoreCookOnTheFlyRequestManager::OnSessionStarted

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 412 · function

```
void FIoStoreCookOnTheFlyRequestManager::OnSessionStarted(FName PlatformName,bool bFirstSessionInThisProcess)
```

AST · строки 412–420

```
414 Вызывает InitializeCookSessionGlobals()
415 Объявляет — FPlatformContext* Context = FindContext(PlatformName);
416 Если (Context)
418   Вызывает Context->OnSessionStarted()
```

<a id="sym-1122748"></a>

## FIoStoreCookOnTheFlyRequestManager::Shutdown

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 422 · function

```
void FIoStoreCookOnTheFlyRequestManager::Shutdown()
```

AST · строки 422–424

```
423 Пустое тело функции.
```

<a id="sym-1122749"></a>

## FIoStoreCookOnTheFlyRequestManager::OnPackageGenerated

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 426 · function

```
void FIoStoreCookOnTheFlyRequestManager::OnPackageGenerated(const FName & PackageName)
```

AST · строки 426–431

```
428 Объявляет — FPackageId PackageId = FPackageId::FromName(PackageName);
429 Вызывает UE_LOGF(LogCookOnTheFly, Verbose, "Package 0x%ls '%ls' generated", *LexToString(PackageId), *PackageName.ToString())
430 Вызывает PackageRegistry.Add(PackageName)
```

<a id="sym-1122750"></a>

## FIoStoreCookOnTheFlyRequestManager::TickRecookPackages

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 433 · function

```
void FIoStoreCookOnTheFlyRequestManager::TickRecookPackages()
```

AST · строки 433–496

```
435 Объявляет — TArray<FPackageId, TInlineAllocator<128>> PackageIds;
437 Объявляет — FScopeLock _(&PackagesToRecookCritical);
438 Если (PackagesToRecook.IsEmpty())
440   Завершает вызов без значения
442 Записывает в PackageIds значение PackagesToRecook.Array()
443 Вызывает PackagesToRecook.Empty()
450 Вызывает check(bCookerGlobalsInitialized)
452 Объявляет — TArray<FName, TInlineAllocator<128>> PackageNames;
453 Вызывает PackageNames.Reserve(PackageIds.Num())
455 Вызывает CollectGarbage(RF_NoFlags)
457 Перебор — for (FPackageId PackageId : PackageIds)
459   Объявляет — FName PackageName = PackageRegistry.Get(PackageId);
460   Если (!PackageName.IsNone())
462     Вызывает PackageNames.Add(PackageName)
464     Объявляет — UPackage* Package = FindObjectFast<UPackage>(nullptr, PackageName);
465     Если (Package)
467       Вызывает UE_LOGF(LogCookOnTheFly, Warning, "Can't recook package '%ls'", *PackageName.ToString())
468       Вызывает FReferenceChainSearch::FindAndPrintStaleReferencesToObject(Package, EPrintStaleReferencesOptions::Display)
470     Иначе
472       Вызывает UE_LOGF(LogCookOnTheFly, Verbose, "Recooking package '%ls'", *PackageName.ToString())
477 Перебор — for (const FName& PackageName : PackageNames)
479   Вызывает CookOnTheFlyServer.MarkPackageDirty(PackageName)
482 Вызывает ForEachContext([this, &PackageIds, &PackageNames](FPlatformContext& Context) { FScopeLock _(&Context.GetLock()); for (int32 PackageIndex = 0; PackageIndex < PackageNames.Num(); ++PackageIndex) { const FPackageId& PackageId = PackageIds[PackageIndex]; const FName& PackageName = PackageNames[PackageIndex]; if (!PackageName.IsNone()) { Context.RequestRecook(CookOnTheFlyServer, PackageId, PackageName); } } return true; })
```

<a id="sym-1122751"></a>

## FIoStoreCookOnTheFlyRequestManager::TickRecookPackages::__anon377c5b650102

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 483 · function

```
FIoStoreCookOnTheFlyRequestManager::TickRecookPackages::__anon377c5b650102(FPlatformContext& Context)
```

Лямбда AST · строки 483–495

```
482 Захват лямбды — [this, &PackageIds, &PackageNames]
484 Объявляет — FScopeLock _(&Context.GetLock());
485 Цикл — for (int32 PackageIndex = 0; PackageIndex < PackageNames.Num(); ++PackageIndex)
487   Объявляет — const FPackageId& PackageId = PackageIds[PackageIndex];
488   Объявляет — const FName& PackageName = PackageNames[PackageIndex];
489   Если (!PackageName.IsNone())
491     Вызывает Context.RequestRecook(CookOnTheFlyServer, PackageId, PackageName)
494 Возвращает true
```

<a id="sym-1122752"></a>

## FIoStoreCookOnTheFlyRequestManager::Tick

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 498 · function

```
void FIoStoreCookOnTheFlyRequestManager::Tick()
```

Передаёт управление TickRecookPackages без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 498–501

```
500 Вызывает TickRecookPackages()
```

<a id="sym-1122753"></a>

## FIoStoreCookOnTheFlyRequestManager::ShouldUseLegacyScheduling

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 503 · function

```
bool FIoStoreCookOnTheFlyRequestManager::ShouldUseLegacyScheduling()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 503–506

```
505 Возвращает false
```

<a id="sym-1122754"></a>

## FIoStoreCookOnTheFlyRequestManager::OnClientConnected

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 509 · function

```
void FIoStoreCookOnTheFlyRequestManager::OnClientConnected(UE::Cook::ICookOnTheFlyClientConnection & Connection)
```

AST · строки 509–552

```
511 Объявляет — const ITargetPlatform* TargetPlatform = Connection.GetTargetPlatform();
512 Если (TargetPlatform)
514   Объявляет — IPackageStoreWriter* PackageWriter = CookOnTheFlyServer.GetPackageWriter(TargetPlatform).AsPackageStoreWriter();
515   Вызывает check(PackageWriter)
516   Объявляет — FZenStoreWriter* ZenStoreWriter = PackageWriter->AsZenStoreWriter();
517   Если (ZenStoreWriter != nullptr)
519     Объявляет — FZenStoreWriter::ZenHostInfo HostInfo = ZenStoreWriter->GetHostInfo();
520     Вызывает Connection.SetZenInfo(HostInfo.ProjectId, HostInfo.OplogId, HostInfo.HostName, HostInfo.HostPort)
522   Объявляет — FName PlatformName = Connection.GetPlatformName();
523   Объявляет — FScopeLock _(&ContextsCriticalSection);
524   Если (!PlatformContexts.Contains(PlatformName))
526     Объявляет — TUniquePtr<FPlatformContext>& Context = PlatformContexts.Add(PlatformName, MakeUnique<FPlatformContext>(*this, PlatformName, PackageWriter));
529     Вызывает PackageWriter->GetEntries([&Context](TArrayView<const FPackageStoreEntryResource> Entries, TArrayView<const IPackageStoreWriter::FOplogCookInfo> CookInfos) { Context->AddExistingPackages(Entries, CookInfos); })
535     Вызывает PackageWriter->OnEntryCreated().AddRaw(this, &FIoStoreCookOnTheFlyRequestManager::OnPackageStoreEntryCreated)
536     Вызывает PackageWriter->OnCommit().AddRaw(this, &FIoStoreCookOnTheFlyRequestManager::OnPackageCooked)
537     Вызывает PackageWriter->OnMarkUpToDate().AddRaw(this, &FIoStoreCookOnTheFlyRequestManager::OnPackagesMarkedUpToDate)
539   Объявляет — FPlatformContext& Context = GetContext(PlatformName);
540   Объявляет — FScopeLock __(&Context.GetLock());
541   Если (Connection.GetIsSingleThreaded())
543     Вызывает Context.AddSingleThreadedClient()
547 Вызывает UE_LOGF(LogCookOnTheFly, Display, "New client connected")
549 Объявляет — FScopeLock _(&ClientsCriticalSection);
550 Вызывает Clients.Add(&Connection)
```

<a id="sym-1122755"></a>

## FIoStoreCookOnTheFlyRequestManager::OnClientConnected::__anon377c5b650202

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 531 · function

```
FIoStoreCookOnTheFlyRequestManager::OnClientConnected::__anon377c5b650202(TArrayView<const FPackageStoreEntryResource> Entries, TArrayView<const IPackageStoreWriter::FOplogCookInfo> CookInfos)
```

Лямбда AST · строки 531–533

```
529 Захват лямбды — [&Context]
532 Вызывает Context->AddExistingPackages(Entries, CookInfos)
```

<a id="sym-1122756"></a>

## FIoStoreCookOnTheFlyRequestManager::OnClientDisconnected

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 554 · function

```
void FIoStoreCookOnTheFlyRequestManager::OnClientDisconnected(UE::Cook::ICookOnTheFlyClientConnection & Connection)
```

AST · строки 554–570

```
557 Объявляет — FScopeLock _(&ClientsCriticalSection);
558 Вызывает Clients.Remove(&Connection)
560 Объявляет — FName PlatformName = Connection.GetPlatformName();
561 Если (!PlatformName.IsNone())
563   Если (Connection.GetIsSingleThreaded())
565     Объявляет — FPlatformContext& Context = GetContext(PlatformName);
566     Объявляет — FScopeLock __(&Context.GetLock());
567     Вызывает Context.RemoveSingleThreadedClient()
```

<a id="sym-1122757"></a>

## FIoStoreCookOnTheFlyRequestManager::HandleClientRequest

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 572 · function

```
bool FIoStoreCookOnTheFlyRequestManager::HandleClientRequest(UE::Cook::ICookOnTheFlyClientConnection & Connection,const UE::Cook::FCookOnTheFlyRequest & Request)
```

AST · строки 572–618

```
574 Объявляет — using namespace UE::Cook;
576 Объявляет — const double StartTime = FPlatformTime::Seconds();
578 Вызывает UE_LOGF(LogCookOnTheFly, Verbose, "Received: %ls, Size='%lld'", *Request.GetHeader().ToString(), Request.TotalSize())
580 Объявляет — FCookOnTheFlyResponse Response(Request);
581 Объявляет — bool bRequestOk = false;
583 Вызывает UE_LOGF(LogCookOnTheFly, Verbose, "New request, Type='%ls', Client='%ls'", LexToString(Request.GetHeader().MessageType), *Connection.GetPlatformName().ToString())
585 Выбор ветви — switch (Request.GetMessageType())
587   Ветка UE::Cook::ECookOnTheFlyMessage::CookPackage
588     Записывает в bRequestOk значение HandleCookPackageRequest(Connection.GetPlatformName(), Connection.GetIsSingleThreaded(), Request, Response)
589     Выходит из ближайшего цикла или switch — break;
590   Ветка UE::Cook::ECookOnTheFlyMessage::GetCookedPackages
591     Записывает в bRequestOk значение HandleGetCookedPackagesRequest(Connection.GetPlatformName(), Request, Response)
592     Выходит из ближайшего цикла или switch — break;
593   Ветка UE::Cook::ECookOnTheFlyMessage::RecookPackages
594     Записывает в bRequestOk значение HandleRecookPackagesRequest(Connection.GetPlatformName(), Request, Response)
595     Выходит из ближайшего цикла или switch — break;
596   Ветка UE::Cook::ECookOnTheFlyMessage::GetAllOnDiskPackages
597     Записывает в bRequestOk значение HandleGetAllOnDiskPackagesRequest(Connection.GetPlatformName(), Request, Response)
598     Выходит из ближайшего цикла или switch — break;
599   Ветка default
600     Возвращает false
603 Если (!bRequestOk)
605   Вызывает Response.SetStatus(UE::Cook::ECookOnTheFlyMessageStatus::Error)
607 Записывает в bRequestOk значение Connection.SendMessage(Response)
609 Объявляет — const double Duration = FPlatformTime::Seconds() - StartTime;
611 Вызывает UE_LOGF(LogCookOnTheFly, Verbose, "Request handled, Type='%ls', Client='%ls', Status='%ls', Duration='%.6lfs'", LexToString(Request.GetMessageType()), *Connection.GetPlatformName().ToString(), bRequestOk ? TEXT("Ok") : TEXT("Failed"), Duration)
617 Возвращает bRequestOk
```

<a id="sym-1122758"></a>

## FIoStoreCookOnTheFlyRequestManager::HandleGetCookedPackagesRequest

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 620 · function

```
bool FIoStoreCookOnTheFlyRequestManager::HandleGetCookedPackagesRequest(const FName & PlatformName,const UE::Cook::FCookOnTheFlyRequest & Request,UE::Cook::FCookOnTheFlyResponse & Response)
```

AST · строки 620–645

```
622 Объявляет — using namespace UE::Cook;
623 Объявляет — using namespace UE::ZenCookOnTheFly::Messaging;
625 Если (PlatformName.IsNone())
627   Вызывает UE_LOGF(LogCookOnTheFly, Warning, "GetCookedPackagesRequest from editor client")
628   Вызывает Response.SetStatus(ECookOnTheFlyMessageStatus::Error)
629   Возвращает true
631 Иначе
633   Объявляет — FPlatformContext& Context = GetContext(PlatformName);
634   Вызывает Context.RequestCookSessionAndWait()
635   Объявляет — FScopeLock __(&Context.GetLock());
636   Объявляет — FCompletedPackages CompletedPackages;
637   Вызывает Context.GetCompletedPackages(CompletedPackages)
639   Вызывает Response.SetBodyTo(MoveTemp(CompletedPackages))
642 Вызывает Response.SetStatus(ECookOnTheFlyMessageStatus::Ok)
644 Возвращает true
```

<a id="sym-1122759"></a>

## FIoStoreCookOnTheFlyRequestManager::HandleCookPackageRequest

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 647 · function

```
bool FIoStoreCookOnTheFlyRequestManager::HandleCookPackageRequest(const FName & PlatformName,bool bIsSingleThreaded,const UE::Cook::FCookOnTheFlyRequest & Request,UE::Cook::FCookOnTheFlyResponse & Response)
```

AST · строки 647–707

```
649 Объявляет — using namespace UE::ZenCookOnTheFly::Messaging;
651 Если (PlatformName.IsNone())
653   Вызывает UE_LOGF(LogCookOnTheFly, Warning, "Received cook package request for unknown platform '%ls'", *PlatformName.ToString())
654   Вызывает Response.SetStatus(UE::Cook::ECookOnTheFlyMessageStatus::Error)
655   Возвращает true
658 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CookOnTheFly::HandleCookPackageRequest)
660 Объявляет — FPlatformContext& Context = GetContext(PlatformName);
661 Вызывает Context.RequestCookSessionAndWait()
663 Объявляет — FCookPackageRequest CookRequest = Request.GetBodyAs<FCookPackageRequest>();
664 Объявляет — FCookPackageResponse CookResponse;
666 Перебор — for (const FPackageId& PackageId : CookRequest.PackageIds)
668   Вызывает UE_LOGF(LogCookOnTheFly, Verbose, "Received cook request 0x%ls", *LexToString(PackageId))
670   Объявляет — FPackageStoreEntryResource Entry;
671   Объявляет — EPackageStoreEntryStatus PackageStatus = EPackageStoreEntryStatus::Pending;
672   Если (bIsSingleThreaded)
674     Цикл — for (;;)
677       Объявляет — FScopeLock _(&Context.GetLock());
678       Записывает в PackageStatus значение Context.RequestCook(CookOnTheFlyServer, PackageId, Entry)
680       Если (PackageStatus != EPackageStoreEntryStatus::Pending)
682         Выходит из ближайшего цикла или switch — break;
684       Вызывает Context.WaitForCook()
687   Иначе
689     Объявляет — FScopeLock _(&Context.GetLock());
690     Записывает в PackageStatus значение Context.RequestCook(CookOnTheFlyServer, PackageId, Entry)
693   Если (PackageStatus == EPackageStoreEntryStatus::Ok)
695     Вызывает CookResponse.CookedPackages.Add(MoveTemp(Entry))
697   Иначе
697     Если (PackageStatus == EPackageStoreEntryStatus::Missing)
699       Вызывает CookResponse.FailedPackages.Add(PackageId)
703 Вызывает Response.SetBodyTo(MoveTemp(CookResponse))
704 Вызывает Response.SetStatus(UE::Cook::ECookOnTheFlyMessageStatus::Ok)
706 Возвращает true
```

<a id="sym-1122760"></a>

## FIoStoreCookOnTheFlyRequestManager::HandleRecookPackagesRequest

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 709 · function

```
bool FIoStoreCookOnTheFlyRequestManager::HandleRecookPackagesRequest(const FName & PlatformName,const UE::Cook::FCookOnTheFlyRequest & Request,UE::Cook::FCookOnTheFlyResponse & Response)
```

AST · строки 709–733

```
711 Объявляет — using namespace UE::ZenCookOnTheFly::Messaging;
713 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CookOnTheFly::HandleRecookPackagesRequest)
715 Объявляет — FPlatformContext& Context = GetContext(PlatformName);
716 Вызывает Context.RequestCookSessionAndWait()
718 Объявляет — FRecookPackagesRequest RecookRequest = Request.GetBodyAs<FRecookPackagesRequest>();
720 Вызывает UE_LOGF(LogCookOnTheFly, Display, "Received recook request for %d packages", RecookRequest.PackageIds.Num())
723 Объявляет — FScopeLock _(&PackagesToRecookCritical);
724 Перебор — for (FPackageId PackageId : RecookRequest.PackageIds)
726   Вызывает PackagesToRecook.Add(PackageId)
730 Вызывает Response.SetStatus(UE::Cook::ECookOnTheFlyMessageStatus::Ok)
732 Возвращает true
```

<a id="sym-1122761"></a>

## FIoStoreCookOnTheFlyRequestManager::HandleGetAllOnDiskPackagesRequest

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 735 · function

```
bool FIoStoreCookOnTheFlyRequestManager::HandleGetAllOnDiskPackagesRequest(const FName & PlatformName,const UE::Cook::FCookOnTheFlyRequest & Request,UE::Cook::FCookOnTheFlyResponse & Response)
```

AST · строки 735–771

```
737 Объявляет — using namespace UE::ZenCookOnTheFly::Messaging;
739 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CookOnTheFly::HandleGetAllOnDiskPackagesRequest)
741 Если (PlatformName.IsNone())
743   Вызывает UE_LOGF(LogCookOnTheFly, Warning, "GetAllOnDiskPackages from editor client")
744   Вызывает Response.SetStatus(UE::Cook::ECookOnTheFlyMessageStatus::Error)
745   Возвращает true
747 Иначе
749   Объявляет — FPlatformContext& Context = GetContext(PlatformName);
750   Вызывает Context.RequestCookSessionAndWait()
753   Вызывает check(bCookerGlobalsInitialized)
755   Объявляет — FGetAllOnDiskPackagesRequest AllOnDiskPackages;
756   Вызывает AllOnDiskPackages.PackageIds.Reserve(PackageRegistry.Num())
758   Объявляет — FScopeLock __(&Context.GetLock());
759   Вызывает PackageRegistry.ForEachPackage([&AllOnDiskPackages](const FPackageId& ID, const FName& Name) { AllOnDiskPackages.PackageIds.Emplace(ID); })
765   Вызывает Response.SetBodyTo(MoveTemp(AllOnDiskPackages))
768 Вызывает Response.SetStatus(UE::Cook::ECookOnTheFlyMessageStatus::Ok)
770 Возвращает true
```

<a id="sym-1122762"></a>

## FIoStoreCookOnTheFlyRequestManager::HandleGetAllOnDiskPackagesRequest::__anon377c5b650302

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 760 · function

```
FIoStoreCookOnTheFlyRequestManager::HandleGetAllOnDiskPackagesRequest::__anon377c5b650302(const FPackageId& ID, const FName& Name)
```

Лямбда AST · строки 760–762

```
759 Захват лямбды — [&AllOnDiskPackages]
761 Вызывает AllOnDiskPackages.PackageIds.Emplace(ID)
```

<a id="sym-1122763"></a>

## FIoStoreCookOnTheFlyRequestManager::BroadcastMessage

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 773 · function

```
bool FIoStoreCookOnTheFlyRequestManager::BroadcastMessage(const UE::Cook::FCookOnTheFlyMessage & Message,const FName & PlatformName=NAME_None)
```

AST · строки 773–805

```
775 Объявляет — using namespace UE::Cook;
777 Вызывает UE_LOGF(LogCookOnTheFly, Verbose, "Sending: %ls, Size='%lld'", *Message.GetHeader().ToString(), Message.TotalSize())
779 Объявляет — TArray<ICookOnTheFlyClientConnection*, TInlineAllocator<4>> ClientsToBroadcast;
781 Объявляет — FScopeLock _(&ClientsCriticalSection);
783 Перебор — for (ICookOnTheFlyClientConnection* Client : Clients)
785   Если (PlatformName.IsNone() || Client->GetPlatformName() == PlatformName)
787     Вызывает ClientsToBroadcast.Add(Client)
792 Объявляет — bool bBroadcasted = true;
793 Перебор — for (ICookOnTheFlyClientConnection* Client : ClientsToBroadcast)
795   Если (!Client->SendMessage(Message))
797     Вызывает UE_LOGF(LogCookOnTheFly, Warning, "Failed to send message '%ls' to client (Platform='%ls')", LexToString(Message.GetHeader().MessageType), *Client->GetPlatformName().ToString())
800     Записывает в bBroadcasted значение false
804 Возвращает bBroadcasted
```

<a id="sym-1122764"></a>

## FIoStoreCookOnTheFlyRequestManager::OnPackageStoreEntryCreated

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 807 · function

```
void FIoStoreCookOnTheFlyRequestManager::OnPackageStoreEntryCreated(const IPackageStoreWriter::FEntryCreatedEventArgs & EventArgs)
```

AST · строки 807–818

```
809 Объявляет — FPlatformContext& Context = GetContext(EventArgs.PlatformName);
810 Вызывает Context.RequestCookSessionAndWait()
812 Объявляет — FScopeLock _(&Context.GetLock());
813 Перебор — for (const FPackageId& ImportedPackageId : EventArgs.Entry.ImportedPackageIds)
815   Объявляет — FPackageStoreEntryResource DummyEntry;
816   Объявляет — EPackageStoreEntryStatus PackageStatus = Context.RequestCook(CookOnTheFlyServer, ImportedPackageId, DummyEntry);
```

<a id="sym-1122765"></a>

## FIoStoreCookOnTheFlyRequestManager::OnPackageCooked

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 820 · function

```
void FIoStoreCookOnTheFlyRequestManager::OnPackageCooked(const IPackageStoreWriter::FCommitEventArgs & EventArgs)
```

AST · строки 820–866

```
822 Объявляет — using namespace UE::Cook;
823 Объявляет — using namespace UE::ZenCookOnTheFly::Messaging;
825 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CookOnTheFly::OnPackageCooked)
827 Если (EventArgs.AdditionalFiles.Num())
829   Объявляет — TArray<FString> Filenames;
830   Объявляет — TArray<FIoChunkId> ChunkIds;
832   Перебор — for (const ICookedPackageWriter::FAdditionalFileInfo& FileInfo : EventArgs.AdditionalFiles)
834     Вызывает UE_LOGF(LogCookOnTheFly, Verbose, "Sending additional cooked file '%ls'", *FileInfo.Filename)
835     Вызывает Filenames.Add(FileInfo.Filename)
836     Вызывает ChunkIds.Add(FileInfo.ChunkId)
839   Объявляет — FCookOnTheFlyMessage Message(ECookOnTheFlyMessage::FilesAdded);
841   Объявляет — TUniquePtr<FArchive> Ar = Message.WriteBody();
842   Операция — *Ar << Filenames
843   Операция — *Ar << ChunkIds
846   Вызывает BroadcastMessage(Message, EventArgs.PlatformName)
849 Объявляет — FCompletedPackages NewCompletedPackages;
851 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CookOnTheFly::MarkAsCooked)
853 Объявляет — FPlatformContext& Context = GetContext(EventArgs.PlatformName);
854 Объявляет — FScopeLock _(&Context.GetLock());
856 Если (EventArgs.EntryIndex >= 0)
858   Вызывает Context.MarkAsCooked(FPackageId::FromName(EventArgs.PackageName), EventArgs.Entries[EventArgs.EntryIndex], NewCompletedPackages)
860 Иначе
862   Вызывает Context.MarkAsFailed(FPackageId::FromName(EventArgs.PackageName), EventArgs.PackageName, NewCompletedPackages)
865 Вызывает BroadcastCompletedPackages(EventArgs.PlatformName, MoveTemp(NewCompletedPackages))
```

<a id="sym-1122766"></a>

## FIoStoreCookOnTheFlyRequestManager::OnPackagesMarkedUpToDate

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 868 · function

```
void FIoStoreCookOnTheFlyRequestManager::OnPackagesMarkedUpToDate(const IPackageStoreWriter::FMarkUpToDateEventArgs & EventArgs)
```

AST · строки 868–886

```
870 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CookOnTheFly::OnPackagesMarkedUpToDate)
872 Объявляет — UE::ZenCookOnTheFly::Messaging::FCompletedPackages NewCompletedPackages;
874 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CookOnTheFly::MarkAsCooked)
876 Объявляет — FPlatformContext& Context = GetContext(EventArgs.PlatformName);
877 Объявляет — FScopeLock _(&Context.GetLock());
879 Перебор — for (int32 EntryIndex : EventArgs.PackageIndexes)
881   Объявляет — FName PackageName = EventArgs.Entries[EntryIndex].PackageName;
882   Вызывает Context.MarkAsCooked(FPackageId::FromName(PackageName), EventArgs.Entries[EntryIndex], NewCompletedPackages)
885 Вызывает BroadcastCompletedPackages(EventArgs.PlatformName, MoveTemp(NewCompletedPackages))
```

<a id="sym-1122767"></a>

## FIoStoreCookOnTheFlyRequestManager::BroadcastCompletedPackages

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 888 · function

```
void FIoStoreCookOnTheFlyRequestManager::BroadcastCompletedPackages(FName PlatformName,UE::ZenCookOnTheFly::Messaging::FCompletedPackages && NewCompletedPackages)
```

AST · строки 888–905

```
890 Объявляет — using namespace UE::Cook;
891 Объявляет — using namespace UE::ZenCookOnTheFly::Messaging;
892 Если (NewCompletedPackages.CookedPackages.Num() || NewCompletedPackages.FailedPackages.Num())
894   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CookOnTheFly::SendCookedPackagesMessage)
896   Вызывает UE_LOGF(LogCookOnTheFly, Verbose, "Sending '%ls' message, Cooked='%d', Failed='%d'", LexToString(ECookOnTheFlyMessage::PackagesCooked), NewCompletedPackages.CookedPackages.Num(), NewCompletedPackages.FailedPackages.Num())
901   Объявляет — FCookOnTheFlyMessage Message(ECookOnTheFlyMessage::PackagesCooked);
902   Вызывает Message.SetBodyTo<FCompletedPackages>(MoveTemp(NewCompletedPackages))
903   Вызывает BroadcastMessage(Message, PlatformName)
```

<a id="sym-1122768"></a>

## FIoStoreCookOnTheFlyRequestManager::FindContext

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 907 · function

```
FPlatformContext * FIoStoreCookOnTheFlyRequestManager::FindContext(FName PlatformName)
```

AST · строки 907–917

```
909 Объявляет — FScopeLock _(&ContextsCriticalSection);
910 Объявляет — TUniquePtr<FPlatformContext>* Ctx = PlatformContexts.Find(PlatformName);
911 Если (!Ctx)
913   Возвращает nullptr
915 Вызывает check(Ctx->IsValid())
916 Возвращает Ctx->Get()
```

<a id="sym-1122769"></a>

## FIoStoreCookOnTheFlyRequestManager::GetContext

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 919 · function

```
FPlatformContext & FIoStoreCookOnTheFlyRequestManager::GetContext(FName PlatformName)
```

Границы Ctags · строки 919–925

```
921 Объявляет — FScopeLock _(&ContextsCriticalSection);
922 Объявляет — TUniquePtr<FPlatformContext>& Ctx = PlatformContexts.FindChecked(PlatformName);
923 Вызывает check(Ctx.IsValid())
924 Возвращает *Ctx
```

<a id="sym-1122770"></a>

## FIoStoreCookOnTheFlyRequestManager::ForEachContext

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 927 · function

```
void FIoStoreCookOnTheFlyRequestManager::ForEachContext(TFunctionRef<bool (FPlatformContext &)> Callback)
```

AST · строки 927–939

```
929 Объявляет — FScopeLock _(&ContextsCriticalSection);
930 Перебор — for (auto& KV : PlatformContexts)
932   Объявляет — TUniquePtr<FPlatformContext>& Ctx = KV.Value;
933   Вызывает check(Ctx.IsValid())
934   Если (!Callback(*Ctx))
936     Завершает вызов без значения
```

<a id="sym-1122771"></a>

## UE::Cook::MakeIoStoreCookOnTheFlyRequestManager

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.cpp, строка 958 · function

```
TUniquePtr<ICookOnTheFlyRequestManager> UE::Cook::MakeIoStoreCookOnTheFlyRequestManager(ICookOnTheFlyServer & CookOnTheFlyServer,const IAssetRegistry * AssetRegistry,TSharedRef<ICookOnTheFlyNetworkServer> ConnectionServer)
```

AST · строки 958–961

```
960 Возвращает MakeUnique<FIoStoreCookOnTheFlyRequestManager>(CookOnTheFlyServer, AssetRegistry, ConnectionServer)
```

<a id="sym-1122772"></a>

## UE::Cook::MakeIoStoreCookOnTheFlyRequestManager

Source/Editor/UnrealEd/Private/Cooker/IoStoreCookOnTheFlyRequestManager.h, строка 17 · prototype

```
TUniquePtr<ICookOnTheFlyRequestManager> UE::Cook::MakeIoStoreCookOnTheFlyRequestManager(ICookOnTheFlyServer & CookOnTheFlyServer,const IAssetRegistry * AssetRegistry,TSharedRef<ICookOnTheFlyNetworkServer> ConnectionServer)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122771)

<a id="sym-1122773"></a>

## UE::Cook::FCookGraphLoadBalancer::FCookGraphLoadBalancer

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 33 · prototype

```
UE::Cook::FCookGraphLoadBalancer::FCookGraphLoadBalancer(TConstArrayView<FWorkerId> InWorkerIds,TConstArrayView<TConstArrayView<Algo::Graph::FVertex>> InGraph,TArray<FWorkerId> & OutAssignments,bool bInLogResults)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122789)

Комментарий исходника

```
Constructor stores and calculates variables shared by helper functions.

@param InWorkerIds Element n is the id to store in OutAssignments[j] if package j is assigned to worker n.
@param InGraph Dependency graph of packages, vertex j in this graph is a package and we write its assignment into
       OutAssignments[j]. For format of the graph, @see Algo::Graph::ConvertToGraph. The vertices of the graph
       must be topologically sorted from root to leaf.
@param OutAssignments Out vector overwritten with OutAssignments[j] <- the worker package j is assigned to.
```

<a id="sym-1122774"></a>

## UE::Cook::FCookGraphLoadBalancer::LoadBalance

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 37 · prototype

```
void UE::Cook::FCookGraphLoadBalancer::LoadBalance()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122790)

Комментарий исходника

```
Run the LoadBalancing assignment and populate the OutAssignments array that was passed into the constructor.
```

<a id="sym-1122775"></a>

## UE::Cook::FCookGraphLoadBalancer::FWorkerLoad::FWorkerLoad

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 43 · function

```
UE::Cook::FCookGraphLoadBalancer::FWorkerLoad::FWorkerLoad(FCookGraphLoadBalancer & InBalancer)
```

AST · строки 43–43

```
43 Инициализирует — : Balancer(InBalancer)
43 Пустое тело функции.
```

<a id="sym-1122776"></a>

## UE::Cook::FCookGraphLoadBalancer::FWorkerLoad::UpdateAllCosts

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 45 · prototype

```
void UE::Cook::FCookGraphLoadBalancer::FWorkerLoad::UpdateAllCosts(TConstArrayView<int32> VertexSharedWorkerCount)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122801)

<a id="sym-1122777"></a>

## UE::Cook::FCookGraphLoadBalancer::FWorkerLoad::UpdateTotalCost

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 46 · prototype

```
void UE::Cook::FCookGraphLoadBalancer::FWorkerLoad::UpdateTotalCost()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122800)

<a id="sym-1122778"></a>

## UE::Cook::FCookGraphLoadBalancer::FWorkerLoad::UpdateLoadBurdenFromSaveAssignment

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 47 · prototype

```
void UE::Cook::FCookGraphLoadBalancer::FWorkerLoad::UpdateLoadBurdenFromSaveAssignment()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122802)

<a id="sym-1122779"></a>

## UE::Cook::FCookGraphLoadBalancer::GetSaveCost

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 60 · prototype

```
double UE::Cook::FCookGraphLoadBalancer::GetSaveCost(Algo::Graph::FVertex Vertex)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122798)

Комментарий исходника

```
Read packagedata to calculate the savecost of the package's vertex.
```

<a id="sym-1122780"></a>

## UE::Cook::FCookGraphLoadBalancer::GetLoadCost

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 62 · prototype

```
double UE::Cook::FCookGraphLoadBalancer::GetLoadCost(Algo::Graph::FVertex Vertex)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122799)

Комментарий исходника

```
Read packagedata to calculate the loadcost of the package's vertex.
```

<a id="sym-1122781"></a>

## UE::Cook::FCookGraphLoadBalancer::BalanceLoadBurdens

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 64 · prototype

```
void UE::Cook::FCookGraphLoadBalancer::BalanceLoadBurdens()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122791)

Комментарий исходника

```
Split the graph into buckets that minimize the long pole of load costs.
```

<a id="sym-1122782"></a>

## UE::Cook::FCookGraphLoadBalancer::BalanceSaveBurdens

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 66 · prototype

```
void UE::Cook::FCookGraphLoadBalancer::BalanceSaveBurdens()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122792)

Комментарий исходника

```
Starting from each worker's loadcost, assign saves to reduce the total cost.
```

<a id="sym-1122783"></a>

## UE::Cook::FCookGraphLoadBalancer::AssignSingleWorkerSaves

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 68 · prototype

```
void UE::Cook::FCookGraphLoadBalancer::AssignSingleWorkerSaves(TArray<TBitArray<>> & VertexLoadedBys,TArray<int32> & VertexSharedWorkerCount)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122793)

Комментарий исходника

```
Assign the vertices that are loaded by only a single worker to that worker.
```

<a id="sym-1122784"></a>

## UE::Cook::FCookGraphLoadBalancer::AssignSharedWorkerSaves

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 70 · prototype

```
void UE::Cook::FCookGraphLoadBalancer::AssignSharedWorkerSaves(TArray<TBitArray<>> & VertexLoadedBys,TArray<int32> & VertexSharedWorkerCount)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122794)

Комментарий исходника

```
Assign vertices loaded by multiple workers to the worker that minimizes cookcost longpoleandspread.
```

<a id="sym-1122785"></a>

## UE::Cook::FCookGraphLoadBalancer::LogResults

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 71 · prototype

```
void UE::Cook::FCookGraphLoadBalancer::LogResults()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122797)

<a id="sym-1122786"></a>

## UE::Cook::LoadBalanceStriped

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 84 · function

```
void UE::Cook::LoadBalanceStriped(TConstArrayView<FWorkerId> AllWorkers,TArrayView<FPackageData * > Requests,TMap<FPackageData *,TArray<FPackageData * >> && RequestGraph,TArray<FWorkerId> & OutAssignments,bool bInLogResults)
```

AST · строки 84–95

```
88 Объявляет — int32 AllWorkersIndex = 0;
89 Объявляет — int32 NumWorkers = AllWorkers.Num();
90 Перебор — for (FPackageData* Request : Requests)
92   Вызывает OutAssignments.Add(AllWorkers[AllWorkersIndex])
93   Записывает в AllWorkersIndex значение (AllWorkersIndex + 1) % NumWorkers
```

<a id="sym-1122787"></a>

## UE::Cook::LoadBalanceCookBurden

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 97 · function

```
void UE::Cook::LoadBalanceCookBurden(TConstArrayView<FWorkerId> AllWorkers,TArrayView<FPackageData * > Requests,TMap<FPackageData *,TArray<FPackageData * >> && RequestGraph,TArray<FWorkerId> & OutAssignments,bool bInLogResults)
```

AST · строки 97–148

```
101 Объявляет — using namespace Algo::Graph;
103 Если (AllWorkers.Num() <= 1 || Requests.Num() <= 2)
105   Возвращает LoadBalanceStriped(AllWorkers, Requests, MoveTemp(RequestGraph), OutAssignments, bInLogResults)
113 Объявляет — int32 NumVertices = Requests.Num();
114 Объявляет — TArray<FPackageData*> RootToLeafPackages;
115 Вызывает RootToLeafPackages.Reserve(NumVertices)
116 Цикл — for (int32 Index = NumVertices - 1; Index >= 0; --Index)
118   Вызывает RootToLeafPackages.Add(Requests[Index])
121 Объявляет — TArray64<FVertex> EdgesBuffer;
122 Объявляет — TArray<TConstArrayView<FVertex>> Edges;
124 Вызывает ConvertToGraph(RootToLeafPackages, [&RequestGraph](FPackageData* Vertex) { TArray<FPackageData*>* Edges = RequestGraph.Find(Vertex); if (!Edges) { return TConstArrayView<FPackageData*>(); } return TConstArrayView<FPackageData*>(*Edges); }, EdgesBuffer, Edges, EConvertToGraphOptions::Shrink)
136 Вызывает RequestGraph.Empty()
138 Объявляет — FCookGraphLoadBalancer LoadBalancer(AllWorkers, Edges, OutAssignments, bInLogResults);
139 Вызывает LoadBalancer.LoadBalance()
144 Цикл — for (int32 Index = 0; Index < NumVertices / 2; ++Index)
146   Вызывает Swap(OutAssignments[Index], OutAssignments[NumVertices - 1 - Index])
```

<a id="sym-1122788"></a>

## UE::Cook::LoadBalanceCookBurden::__anon7dad23190102

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 125 · function

```
UE::Cook::LoadBalanceCookBurden::__anon7dad23190102(FPackageData* Vertex)
```

Лямбда AST · строки 125–132

```
124 Захват лямбды — [&RequestGraph]
126 Объявляет — TArray<FPackageData*>* Edges = RequestGraph.Find(Vertex);
127 Если (!Edges)
129   Возвращает TConstArrayView<FPackageData*>()
131 Возвращает TConstArrayView<FPackageData*>(*Edges)
```

<a id="sym-1122789"></a>

## UE::Cook::FCookGraphLoadBalancer::FCookGraphLoadBalancer

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 150 · function

```
UE::Cook::FCookGraphLoadBalancer::FCookGraphLoadBalancer(TConstArrayView<FWorkerId> InWorkerIds,TConstArrayView<TConstArrayView<Algo::Graph::FVertex>> InGraph,TArray<FWorkerId> & OutAssignments,bool bInLogResults)
```

AST · строки 150–175

```
153 Инициализирует — : Graph(InGraph) , WorkerIds(InWorkerIds) , Assignments(OutAssignments) , bLogResults(bInLogResults)
158 Вызывает Algo::Graph::ConstructReachabilityGraph(Graph, ReachabilityGraphBuffer, ReachabilityGraph)
160 Вызывает OutAssignments.SetNumUninitialized(Graph.Num())
161 Перебор — for (FWorkerId& WorkerId : OutAssignments)
163   Записывает в WorkerId значение FWorkerId::Invalid()
166 Записывает в NumVertices значение Graph.Num()
167 Записывает в NumWorkers значение WorkerIds.Num()
168 Вызывает check(NumVertices >= 1 && NumWorkers >= 2)
170 Вызывает WorkerLoads.Reserve(NumWorkers)
171 Цикл — for (int32 WorkerLoad = 0; WorkerLoad < NumWorkers; ++WorkerLoad)
173   Вызывает WorkerLoads.Emplace(*this)
```

<a id="sym-1122790"></a>

## UE::Cook::FCookGraphLoadBalancer::LoadBalance

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 177 · function

```
void UE::Cook::FCookGraphLoadBalancer::LoadBalance()
```

AST · строки 177–185

```
179 Вызывает BalanceLoadBurdens()
180 Вызывает BalanceSaveBurdens()
181 Если (bLogResults)
183   Вызывает LogResults()
```

<a id="sym-1122791"></a>

## UE::Cook::FCookGraphLoadBalancer::BalanceLoadBurdens

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 187 · function

```
void UE::Cook::FCookGraphLoadBalancer::BalanceLoadBurdens()
```

AST · строки 187–204

```
189 Объявляет — using namespace Algo::Graph;
191 Объявляет — FLoadBalanceContext Context;
192 Объявляет — TArray<TArray<FVertex>> LoadBurdens;
193 Записывает в Context.Graph значение Graph
194 Записывает в Context.ReachabilityGraph значение ReachabilityGraph
195 Записывает в Context.OutAssignments значение &LoadBurdens
196 Записывает в Context.OutRootAssignments значение nullptr
197 Записывает в Context.NumBuckets значение NumWorkers
198 Вызывает ConstructLoadBalance(Context)
199 Цикл — for (int32 WorkerIndex = 0; WorkerIndex < NumWorkers; ++WorkerIndex)
201   Объявляет — FWorkerLoad& WorkerLoad = WorkerLoads[WorkerIndex];
202   Записывает в WorkerLoad.LoadBurden значение MoveTemp(LoadBurdens[WorkerIndex])
```

<a id="sym-1122792"></a>

## UE::Cook::FCookGraphLoadBalancer::BalanceSaveBurdens

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 207 · function

```
void UE::Cook::FCookGraphLoadBalancer::BalanceSaveBurdens()
```

AST · строки 207–241

```
209 Объявляет — using namespace Algo::Graph;
212 Объявляет — TArray<TBitArray<>> VertexLoadedBys;
213 Объявляет — TArray<int32> VertexSharedWorkerCount;
214 Вызывает VertexLoadedBys.SetNum(NumVertices)
215 Вызывает VertexSharedWorkerCount.SetNumZeroed(NumVertices)
216 Перебор — for (TBitArray<>& VertexLoadedBy : VertexLoadedBys)
218   Вызывает VertexLoadedBy.Init(false, NumWorkers)
220 Цикл — for (int32 WorkerIndex = 0; WorkerIndex < NumWorkers; ++WorkerIndex)
222   Объявляет — FWorkerLoad& Worker = WorkerLoads[WorkerIndex];
223   Перебор — for (FVertex Vertex : Worker.LoadBurden)
225     Записывает в VertexLoadedBys[Vertex][WorkerIndex] значение true
226     Операция — ++VertexSharedWorkerCount[Vertex]
228   Вызывает Worker.UnassignedLoads.Reset()
229   Вызывает Worker.UnassignedLoads.Append(Worker.LoadBurden)
233 Вызывает AssignSingleWorkerSaves(VertexLoadedBys, VertexSharedWorkerCount)
236 Вызывает AssignSharedWorkerSaves(VertexLoadedBys, VertexSharedWorkerCount)
```

<a id="sym-1122793"></a>

## UE::Cook::FCookGraphLoadBalancer::AssignSingleWorkerSaves

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 243 · function

```
void UE::Cook::FCookGraphLoadBalancer::AssignSingleWorkerSaves(TArray<TBitArray<>> & VertexLoadedBys,TArray<int32> & VertexSharedWorkerCount)
```

AST · строки 243–270

```
246 Объявляет — using namespace Algo::Graph;
250 Цикл — for (int32 WorkerIndex = 0; WorkerIndex < NumWorkers; ++WorkerIndex)
252   Объявляет — FWorkerLoad& Worker = WorkerLoads[WorkerIndex];
253   Цикл — for (TArray<FVertex>::TIterator Iter(Worker.UnassignedLoads); Iter; ++Iter)
255     Объявляет — FVertex Vertex = *Iter;
257     Вызывает check(VertexSharedWorkerCount[Vertex] >= 1)
258     Если (VertexSharedWorkerCount[Vertex] > 1)
260       Переходит к следующей итерации — continue;
264     Вызывает check(Assignments[Vertex].IsInvalid())
265     Записывает в Assignments[Vertex] значение WorkerIds[WorkerIndex]
266     Вызывает Worker.SaveAssignment.Add(Vertex)
267     Вызывает Iter.RemoveCurrentSwap()
```

<a id="sym-1122794"></a>

## UE::Cook::FCookGraphLoadBalancer::AssignSharedWorkerSaves

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 272 · function

```
void UE::Cook::FCookGraphLoadBalancer::AssignSharedWorkerSaves(TArray<TBitArray<>> & VertexLoadedBys,TArray<int32> & VertexSharedWorkerCount)
```

AST · строки 272–395

```
275 Объявляет — using namespace Algo::Graph;
277 Объявляет — constexpr double Epsilon = 1e-3;
280 Цикл — for (int32 WorkerIndex = 0; WorkerIndex < NumWorkers; ++WorkerIndex)
282   Объявляет — FWorkerLoad& Worker = WorkerLoads[WorkerIndex];
283   Вызывает Worker.UpdateAllCosts(VertexSharedWorkerCount)
289 Объявляет — TArray<int32> WorkersHighToLow;
290 Вызывает WorkersHighToLow.Reserve(NumWorkers)
291 Цикл — for (int32 WorkerIndex = 0; WorkerIndex < NumWorkers; ++WorkerIndex)
293   Вызывает WorkersHighToLow.Add(WorkerIndex)
295 Объявляет — auto WorkerCostIsHigher = [this](int32 A, int32 B) { return WorkerLoads[A].TotalCost > WorkerLoads[B].TotalCost; };
299 Вызывает Algo::Sort(WorkersHighToLow, WorkerCostIsHigher)
301 Цикл с условием — while (true)
304   Объявляет — int32 MinWorkerIndexInSorted = WorkersHighToLow.FindLastByPredicate([this](int32 WorkerIndexInWorkerLoads) { return !WorkerLoads[WorkerIndexInWorkerLoads].UnassignedLoads.IsEmpty(); });
306   Если (MinWorkerIndexInSorted == INDEX_NONE)
309     Выходит из ближайшего цикла или switch — break;
311   Объявляет — int32 MinWorkerIndex = WorkersHighToLow[MinWorkerIndexInSorted];
312   Объявляет — FWorkerLoad& MinWorker = WorkerLoads[MinWorkerIndex];
315   Объявляет — FVertex BestSharedVertex = InvalidVertex;
316   Объявляет — int32 BestSharedVertexIndexInUnassignedLoads = INDEX_NONE;
317   Объявляет — int32 BestSharedVertexIndexInWorkersHighToLow = NumWorkers;
318   Цикл — for (TArray<FVertex>::TIterator Iter(MinWorker.UnassignedLoads); Iter; ++Iter)
320     Объявляет — FVertex Vertex = *Iter;
321     Если (Assignments[Vertex].IsValid())
324       Вызывает Iter.RemoveCurrentSwap()
325       Переходит к следующей итерации — continue;
328     Объявляет — TBitArray<>& VertexLoadedBy = VertexLoadedBys[Vertex];
329     Объявляет — int32 IndexInWorkersHighToLow = 0;
330     Цикл — for (; IndexInWorkersHighToLow < NumWorkers; ++IndexInWorkersHighToLow)
332       Объявляет — int32 WorkerIndex = WorkersHighToLow[IndexInWorkersHighToLow];
333       Если (VertexLoadedBy[WorkerIndex])
335         Выходит из ближайшего цикла или switch — break;
338     Вызывает check(IndexInWorkersHighToLow < NumWorkers)
339     Если (IndexInWorkersHighToLow < BestSharedVertexIndexInWorkersHighToLow)
341       Записывает в BestSharedVertex значение Vertex
342       Записывает в BestSharedVertexIndexInWorkersHighToLow значение IndexInWorkersHighToLow
343       Записывает в BestSharedVertexIndexInUnassignedLoads значение Iter.GetIndex()
344       Если (IndexInWorkersHighToLow == 0)
346         Выходит из ближайшего цикла или switch — break;
350   Если (BestSharedVertex == InvalidVertex)
354     Переходит к следующей итерации — continue;
357   Объявляет — double VertexSaveCost = GetSaveCost(BestSharedVertex);
358   Объявляет — double ExpectedVertexSaveCostDueToLoadBurden = VertexSaveCost / VertexSharedWorkerCount[BestSharedVertex];
361   Вызывает check(Assignments[BestSharedVertex].IsInvalid())
362   Записывает в Assignments[BestSharedVertex] значение WorkerIds[MinWorkerIndex]
363   Вызывает MinWorker.SaveAssignment.Add(BestSharedVertex)
364   Обновляет MinWorker.SaveCost операцией += с VertexSaveCost
365   Обновляет MinWorker.TotalCost операцией += с VertexSaveCost
368   Вызывает MinWorker.UnassignedLoads.RemoveAtSwap(BestSharedVertexIndexInUnassignedLoads)
371   Цикл — for (TConstSetBitIterator<> VertexLoadedByIt(VertexLoadedBys[BestSharedVertex]); VertexLoadedByIt; ++VertexLoadedByIt)
374     Объявляет — int32 WorkerIndex = VertexLoadedByIt.GetIndex();
375     Объявляет — FWorkerLoad& Worker = WorkerLoads[WorkerIndex];
376     Обновляет Worker.ExpectedSaveCostDueToLoadBurden операцией -= с ExpectedVertexSaveCostDueToLoadBurden
377     Обновляет Worker.TotalCost операцией -= с ExpectedVertexSaveCostDueToLoadBurden
379     Вызывает check(Worker.ExpectedSaveCostDueToLoadBurden > -Epsilon)
381   Вызывает Algo::Sort(WorkersHighToLow, WorkerCostIsHigher)
385 Объявляет — int32 NumAssignedVertices = 0;
386 Перебор — for (FWorkerLoad& Worker : WorkerLoads)
388   Обновляет NumAssignedVertices операцией += с Worker.SaveAssignment.Num()
389   Вызывает check(Worker.UnassignedLoads.IsEmpty())
390   Вызывает check(Worker.ExpectedSaveCostDueToLoadBurden < Epsilon)
391   Записывает в Worker.ExpectedSaveCostDueToLoadBurden значение 0
392   Вызывает Worker.UpdateTotalCost()
394 Вызывает check(NumAssignedVertices == NumVertices)
```

<a id="sym-1122795"></a>

## UE::Cook::FCookGraphLoadBalancer::AssignSharedWorkerSaves::__anon7dad23190202

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 296 · function

```
UE::Cook::FCookGraphLoadBalancer::AssignSharedWorkerSaves::__anon7dad23190202(int32 A, int32 B)
```

Лямбда AST · строки 296–298

```
295 Захват лямбды — [this]
297 Возвращает WorkerLoads[A].TotalCost > WorkerLoads[B].TotalCost
```

<a id="sym-1122796"></a>

## UE::Cook::FCookGraphLoadBalancer::AssignSharedWorkerSaves::__anon7dad23190302

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 305 · function

```
UE::Cook::FCookGraphLoadBalancer::AssignSharedWorkerSaves::__anon7dad23190302(int32 WorkerIndexInWorkerLoads)
```

Лямбда AST · строки 305–305

```
304 Захват лямбды — [this]
305 Возвращает !WorkerLoads[WorkerIndexInWorkerLoads].UnassignedLoads.IsEmpty()
```

<a id="sym-1122797"></a>

## UE::Cook::FCookGraphLoadBalancer::LogResults

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 397 · function

```
void UE::Cook::FCookGraphLoadBalancer::LogResults()
```

AST · строки 397–436

```
399 Объявляет — using namespace Algo::Graph;
401 Перебор — for (FWorkerId& WorkerId : Assignments)
403   Вызывает checkf(WorkerId.IsValid(), TEXT("Vertex was not assigned, which should be impossible."))
405 Перебор — for (FWorkerLoad& Worker : WorkerLoads)
407   Вызывает Worker.UpdateLoadBurdenFromSaveAssignment()
408   Вызывает Worker.UpdateAllCosts(TConstArrayView<int32>())
410 Объявляет — double SingleProcessCost = 0.;
411 Цикл — for (FVertex Vertex = 0; Vertex < NumVertices; ++Vertex)
413   Обновляет SingleProcessCost операцией += с GetSaveCost(Vertex) + GetLoadCost(Vertex)
415 Объявляет — int32 WorkerWideLoadCount = 0;
416 Объявляет — int32 WorkerWideSaveCount = 0;
417 Вызывает UE_LOGF(LogCook, Display, "CookMultiprocess loadbalanced %d packages across %d CookWorkers.", NumVertices, WorkerIds.Num())
419 Вызывает UE_LOGF(LogCook, Display, "\t   SingleProcess: Saves=%d, Loads=%d, Cost=%.3f, FractionOfSingleProcessCost=%.3f", NumVertices, NumVertices, SingleProcessCost, SingleProcessCost / SingleProcessCost)
421 Цикл — for (int32 WorkerIndex = 0; WorkerIndex < WorkerIds.Num(); ++WorkerIndex)
423   Объявляет — FWorkerLoad& WorkerLoad = WorkerLoads[WorkerIndex];
424   Объявляет — FWorkerId WorkerId = WorkerIds[WorkerIndex];
425   Объявляет — int32 NumSaves = WorkerLoad.SaveAssignment.Num();
426   Объявляет — int32 NumLoads = WorkerLoad.LoadBurden.Num();
427   Обновляет WorkerWideSaveCount операцией += с NumSaves
428   Обновляет WorkerWideLoadCount операцией += с NumLoads
429   Вызывает UE_LOGF(LogCook, Display, "\tCookWorker %5ls: Saves=%d, Loads=%d, Cost=%.3f, FractionOfSingleProcessCost=%.3f", WorkerId.IsLocal() ? TEXT("Local") : *WriteToString<16>(WorkerId.GetRemoteIndex()), NumSaves, NumLoads, WorkerLoad.TotalCost, WorkerLoad.TotalCost/SingleProcessCost)
433 Вызывает check(WorkerWideSaveCount == NumVertices)
434 Вызывает UE_LOGF(LogCook, Display, "\tCookWorker duplicated load effort: %d/%d loads = %.3f", WorkerWideLoadCount, NumVertices, ((float)WorkerWideLoadCount) / NumVertices)
```

<a id="sym-1122798"></a>

## UE::Cook::FCookGraphLoadBalancer::GetSaveCost

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 439 · function

```
double UE::Cook::FCookGraphLoadBalancer::GetSaveCost(Algo::Graph::FVertex Vertex)
```

AST · строки 439–444

```
443 Возвращает 1.
```

<a id="sym-1122799"></a>

## UE::Cook::FCookGraphLoadBalancer::GetLoadCost

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 445 · function

```
double UE::Cook::FCookGraphLoadBalancer::GetLoadCost(Algo::Graph::FVertex Vertex)
```

AST · строки 445–448

```
447 Возвращает 3.
```

<a id="sym-1122800"></a>

## UE::Cook::FCookGraphLoadBalancer::FWorkerLoad::UpdateTotalCost

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 450 · function

```
void UE::Cook::FCookGraphLoadBalancer::FWorkerLoad::UpdateTotalCost()
```

Границы Ctags · строки 450–453

```
452 Записывает в TotalCost значение LoadCost + SaveCost + ExpectedSaveCostDueToLoadBurden
```

<a id="sym-1122801"></a>

## UE::Cook::FCookGraphLoadBalancer::FWorkerLoad::UpdateAllCosts

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 455 · function

```
void UE::Cook::FCookGraphLoadBalancer::FWorkerLoad::UpdateAllCosts(TConstArrayView<int32> VertexSharedWorkerCount)
```

Границы Ctags · строки 455–482

```
457 Объявляет — using namespace Algo::Graph;
459 Записывает в LoadCost значение 0
460 Перебор — for (FVertex Vertex : LoadBurden)
462   Обновляет LoadCost операцией += с Balancer.GetLoadCost(Vertex)
465 Записывает в SaveCost значение 0
466 Перебор — for (FVertex Vertex : SaveAssignment)
468   Обновляет SaveCost операцией += с Balancer.GetSaveCost(Vertex)
471 Записывает в ExpectedSaveCostDueToLoadBurden значение 0
472 Если (VertexSharedWorkerCount.Num() == Balancer.NumVertices)
474   Перебор — for (FVertex Vertex : UnassignedLoads)
476     Если (VertexSharedWorkerCount[Vertex] > 0)
478       Обновляет ExpectedSaveCostDueToLoadBurden операцией += с Balancer.GetSaveCost(Vertex) / VertexSharedWorkerCount[Vertex]
```

<a id="sym-1122802"></a>

## UE::Cook::FCookGraphLoadBalancer::FWorkerLoad::UpdateLoadBurdenFromSaveAssignment

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.cpp, строка 484 · function

```
void UE::Cook::FCookGraphLoadBalancer::FWorkerLoad::UpdateLoadBurdenFromSaveAssignment()
```

Границы Ctags · строки 484–506

```
486 Объявляет — using namespace Algo::Graph;
488 Вызывает LoadBurden.Empty()
489 Объявляет — TSet<FVertex> LoadBurdenSet;
490 Записывает в LoadCost значение 0
491 Перебор — for (FVertex Vertex : SaveAssignment)
493   Перебор — for (FVertex Reachable : Balancer.ReachabilityGraph[Vertex])
495     Объявляет — bool bExisted;
496     Вызывает LoadBurdenSet.Add(Reachable, &bExisted)
497     Если (!bExisted)
499       Обновляет LoadCost операцией += с Balancer.GetLoadCost(Reachable)
503 Записывает в LoadBurden значение LoadBurdenSet.Array()
504 Вызывает LoadBurdenSet.Reset()
505 Вызывает UpdateTotalCost()
```

<a id="sym-1122803"></a>

## UE::Cook::LoadBalanceStriped

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.h, строка 16 · prototype

```
void UE::Cook::LoadBalanceStriped(TConstArrayView<FWorkerId> Workers,TArrayView<FPackageData * > Requests,TMap<FPackageData *,TArray<FPackageData * >> && RequestGraph,TArray<FWorkerId> & OutAssignments,bool bInLogResults)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122786)

Комментарий исходника

```
Divides requests evenly without considering dependencies or load/save burden.
```

<a id="sym-1122804"></a>

## UE::Cook::LoadBalanceCookBurden

Source/Editor/UnrealEd/Private/Cooker/LoadBalanceCookBurden.h, строка 20 · prototype

```
void UE::Cook::LoadBalanceCookBurden(TConstArrayView<FWorkerId> Workers,TArrayView<FPackageData * > Requests,TMap<FPackageData *,TArray<FPackageData * >> && RequestGraph,TArray<FWorkerId> & OutAssignments,bool bInLogResults)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122787)

Комментарий исходника

```
Balances "CookBurden" (considers load and save cost) across the CookWorkers.
```

<a id="sym-1122805"></a>

## LLM_DEFINE_TAG

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 26 · prototype

```
LLM_DEFINE_TAG(Cooker_PackageStoreManifest)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1122806"></a>

## FLooseCookedPackageWriter::FLooseCookedPackageWriter

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 28 · function

```
FLooseCookedPackageWriter::FLooseCookedPackageWriter(const FString & InOutputPath,const FString & InMetadataDirectoryPath,const ITargetPlatform * InTargetPlatform,FAsyncIODelete & InAsyncIODelete,UE::Cook::FCookSandbox & InSandboxFile,TSharedRef<FLooseFilesCookArtifactReader> InCookArtifactReader)
```

AST · строки 28–38

```
31 Инициализирует — : CookArtifactReader(InCookArtifactReader) , OutputPath(InOutputPath) , MetadataDirectoryPath(InMetadataDirectoryPath) , TargetPlatform(*InTargetPlatform) , SandboxFile(InSandboxFile) , AsyncIODelete(InAsyncIODelete)
37 Пустое тело функции.
```

<a id="sym-1122807"></a>

## FLooseCookedPackageWriter::~FLooseCookedPackageWriter

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 40 · function

```
FLooseCookedPackageWriter::~FLooseCookedPackageWriter()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1122808"></a>

## FLooseCookedPackageWriter::BeginPackage

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 44 · function

```
void FLooseCookedPackageWriter::BeginPackage(const FBeginPackageInfo & Info)
```

AST · строки 44–53

```
46 Вызывает Super::BeginPackage(Info)
47 Вызывает LLM_SCOPE_BYTAG(Cooker_PackageStoreManifest)
48 Объявляет — FScopeLock Lock(&OplogLock);
49 Объявляет — FOplogPackageInfo& PackageInfo = Oplog.FindOrAdd(Info.PackageName);
50 Записывает в PackageInfo.PackageName значение Info.PackageName
51 Вызывает PackageInfo.PackageDataChunks.Reset()
52 Вызывает PackageInfo.BulkDataChunks.Reset()
```

<a id="sym-1122809"></a>

## FLooseCookedPackageWriter::CommitPackageInternal

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 55 · function

```
void FLooseCookedPackageWriter::CommitPackageInternal(FPackageWriterRecords::FPackage && BaseRecord,const FCommitPackageInfo & Info)
```

AST · строки 55–72

```
58 Объявляет — FFilePackageWriterUtil::FRecord& Record = static_cast<FFilePackageWriterUtil::FRecord&>(BaseRecord);
59 Объявляет — FFilePackageWriterUtil::FWritePackageParameters Parameters(Record, Info);
60 Записывает в Parameters.Cooker значение Cooker
61 Записывает в Parameters.AllPackageHashes значение &AllPackageHashes
62 Записывает в Parameters.PackageHashesLock значение &PackageHashesLock
63 Записывает в Parameters.bProvidePerPackageResult значение bProvidePerPackageResults
64 Вызывает FFilePackageWriterUtil::WritePackage(Parameters)
67 Если (Info.Status != IPackageWriter::ECommitStatus::Canceled && Info.Status != IPackageWriter::ECommitStatus::NotCommitted)
69   Объявляет — FPackageWriterRecords::FPackage& Record = static_cast<FPackageWriterRecords::FPackage&>(BaseRecord);
70   Вызывает UpdateManifest(Record)
```

<a id="sym-1122810"></a>

## FLooseCookedPackageWriter::CompleteExportsArchiveForDiff

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 74 · function

```
void FLooseCookedPackageWriter::CompleteExportsArchiveForDiff(FPackageInfo & Info,FLargeMemoryWriter & ExportsArchive)
```

AST · строки 74–109

```
76 Объявляет — FPackageWriterRecords::FPackage& BaseRecord = Records.FindRecordChecked(Info.PackageName);
77 Объявляет — FFilePackageWriterUtil::FRecord& Record = static_cast<FFilePackageWriterUtil::FRecord&>(BaseRecord);
78 Записывает в Record.bCompletedExportsArchiveForDiff значение true
81 Перебор — for (FBulkDataRecord& BulkRecord : Record.BulkDatas)
83   Если (BulkRecord.Info.BulkDataType == FBulkDataInfo::AppendToExports && BulkRecord.Info.MultiOutputIndex == Info.MultiOutputIndex)
85     Вызывает ExportsArchive.Serialize(const_cast<void*>(BulkRecord.Buffer.GetData()), BulkRecord.Buffer.GetSize())
89 Перебор — for (FLinkerAdditionalDataRecord& AdditionalRecord : Record.LinkerAdditionalDatas)
91   Если (AdditionalRecord.Info.MultiOutputIndex == Info.MultiOutputIndex)
93     Вызывает ExportsArchive.Serialize(const_cast<void*>(AdditionalRecord.Buffer.GetData()), AdditionalRecord.Buffer.GetSize())
98 Объявляет — uint32 FooterData = PACKAGE_FILE_TAG;
99 Операция — ExportsArchive << FooterData
101 Перебор — for (FPackageTrailerRecord& PackageTrailer : Record.PackageTrailers)
103   Если (PackageTrailer.Info.MultiOutputIndex == Info.MultiOutputIndex)
105     Вызывает ExportsArchive.Serialize(const_cast<void*>(PackageTrailer.Buffer.GetData()), PackageTrailer.Buffer.GetSize())
```

<a id="sym-1122811"></a>

## FLooseCookedPackageWriter::GetExportsFooterSize

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 111 · function

```
int64 FLooseCookedPackageWriter::GetExportsFooterSize()
```

Возвращает результат sizeof с аргументами uint32. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает sizeof(uint32)
```

<a id="sym-1122812"></a>

## FLooseCookedPackageWriter::ConstructRecord

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 116 · function

```
FPackageWriterRecords::FPackage * FLooseCookedPackageWriter::ConstructRecord()
```

AST · строки 116–120

```
119 Возвращает new FFilePackageWriterUtil::FRecord()
```

<a id="sym-1122813"></a>

## FLooseCookedPackageWriter::UpdateManifest

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 122 · function

```
void FLooseCookedPackageWriter::UpdateManifest(const FPackageWriterRecords::FPackage & Record)
```

AST · строки 122–147

```
124 Вызывает LLM_SCOPE_BYTAG(Cooker_PackageStoreManifest)
125 Объявляет — FScopeLock Lock(&OplogLock);
126 Перебор — for (const FPackageWriterRecords::FWritePackage& Package : Record.Packages)
128   Объявляет — FOplogPackageInfo* PackageInfo = Oplog.Find(Package.Info.PackageName);
129   Вызывает check(PackageInfo)
130   Объявляет — FOplogChunkInfo& ChunkInfo = PackageInfo->PackageDataChunks.AddDefaulted_GetRef();
131   Записывает в ChunkInfo.ChunkId значение Package.Info.ChunkId
132   Объявляет — FStringView RelativePathView;
133   Вызывает FPathViews::TryMakeChildPathRelativeTo(Package.Info.LooseFilePath, OutputPath, RelativePathView)
134   Записывает в ChunkInfo.RelativeFileName значение RelativePathView
137 Перебор — for (const FPackageWriterRecords::FBulkData& BulkData : Record.BulkDatas)
139   Объявляет — FOplogPackageInfo* PackageInfo = Oplog.Find(BulkData.Info.PackageName);
140   Вызывает check(PackageInfo)
141   Объявляет — FOplogChunkInfo& ChunkInfo = PackageInfo->BulkDataChunks.AddDefaulted_GetRef();
142   Записывает в ChunkInfo.ChunkId значение BulkData.Info.ChunkId
143   Объявляет — FStringView RelativePathView;
144   Вызывает FPathViews::TryMakeChildPathRelativeTo(BulkData.Info.LooseFilePath, OutputPath, RelativePathView)
145   Записывает в ChunkInfo.RelativeFileName значение RelativePathView
```

<a id="sym-1122814"></a>

## FLooseCookedPackageWriter::GetPreviousCookedBytes

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 149 · function

```
bool FLooseCookedPackageWriter::GetPreviousCookedBytes(const FPackageInfo & Info,FPreviousCookedBytesData & OutData)
```

AST · строки 149–159

```
151 Объявляет — UE::ArchiveStackTrace::FPackageData ExistingPackageData;
152 Объявляет — TUniquePtr<uint8, UE::ArchiveStackTrace::FDeleteByFree> Bytes;
153 Вызывает UE::ArchiveStackTrace::LoadPackageIntoMemory(*Info.LooseFilePath, ExistingPackageData, Bytes)
154 Записывает в OutData.Size значение ExistingPackageData.Size
155 Записывает в OutData.HeaderSize значение ExistingPackageData.HeaderSize
156 Записывает в OutData.StartOffset значение ExistingPackageData.StartOffset
157 Вызывает OutData.Data.Reset(Bytes.Release())
158 Возвращает OutData.Data.IsValid()
```

<a id="sym-1122815"></a>

## FLooseCookedPackageWriter::GetPreviousCookTime

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 161 · function

```
FDateTime FLooseCookedPackageWriter::GetPreviousCookTime() const
```

AST · строки 161–165

```
163 Объявляет — const FString PreviousAssetRegistry = FPaths::Combine(MetadataDirectoryPath, GetDevelopmentAssetRegistryFilename());
164 Возвращает IFileManager::Get().GetTimeStamp(*PreviousAssetRegistry)
```

<a id="sym-1122816"></a>

## FLooseCookedPackageWriter::RegisterDeterminismHelper

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 167 · function

```
void FLooseCookedPackageWriter::RegisterDeterminismHelper(UObject * SourceObject,const TRefCountPtr<UE::Cook::IDeterminismHelper> & DeterminismHelper)
```

AST · строки 167–174

```
170 Если (Cooker)
172   Вызывает Cooker->RegisterDeterminismHelper(this, SourceObject, DeterminismHelper)
```

<a id="sym-1122817"></a>

## FLooseCookedPackageWriter::Initialize

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 176 · function

```
void FLooseCookedPackageWriter::Initialize(const FCookInfo & Info)
```

AST · строки 176–193

```
178 Записывает в bLegacyIterativeSharedBuild значение Info.bLegacyIterativeSharedBuild
179 Если (Info.bFullBuild && !Info.bWorkerOnSharedSandbox)
181   Вызывает DeleteSandboxDirectory()
183 Если (!Info.bWorkerOnSharedSandbox)
185   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SaveScriptObjects)
186   Объявляет — FPackageStoreOptimizer PackageStoreOptimizer;
187   Вызывает PackageStoreOptimizer.Initialize()
188   Объявляет — FIoBuffer ScriptObjectsBuffer = PackageStoreOptimizer.CreateScriptObjectsBuffer();
189   Вызывает FFileHelper::SaveArrayToFile( MakeArrayView(ScriptObjectsBuffer.Data(), ScriptObjectsBuffer.DataSize()), *(MetadataDirectoryPath / TEXT("scriptobjects.bin")))
```

<a id="sym-1122818"></a>

## FLooseCookedPackageWriter::BeginCacheForCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 195 · function

```
EPackageWriterResult FLooseCookedPackageWriter::BeginCacheForCookedPlatformData(FBeginCacheForCookedPlatformDataInfo & Info)
```

AST · строки 195–200

```
198 Вызывает check(Cooker)
199 Возвращает Cooker->CookerBeginCacheForCookedPlatformData(Info)
```

<a id="sym-1122819"></a>

## FLooseCookedPackageWriter::WriteOplogEntry

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 202 · function

```
void FLooseCookedPackageWriter::WriteOplogEntry(FCbWriter & Writer,const FOplogPackageInfo & PackageInfo)
```

AST · строки 202–231

```
204 Вызывает Writer.BeginObject()
206 Вызывает Writer.BeginObject("packagestoreentry")
207 Операция — Writer << "packagename" << PackageInfo.PackageName
208 Вызывает Writer.EndObject()
210 Вызывает Writer.BeginArray("packagedata")
211 Перебор — for (const FOplogChunkInfo& ChunkInfo : PackageInfo.PackageDataChunks)
213   Вызывает Writer.BeginObject()
214   Операция — Writer << "id" << ChunkInfo.ChunkId
215   Операция — Writer << "filename" << ChunkInfo.RelativeFileName
216   Вызывает Writer.EndObject()
218 Вызывает Writer.EndArray()
220 Вызывает Writer.BeginArray("bulkdata")
221 Перебор — for (const FOplogChunkInfo& ChunkInfo : PackageInfo.BulkDataChunks)
223   Вызывает Writer.BeginObject()
224   Операция — Writer << "id" << ChunkInfo.ChunkId
225   Операция — Writer << "filename" << ChunkInfo.RelativeFileName
226   Вызывает Writer.EndObject()
228 Вызывает Writer.EndArray()
230 Вызывает Writer.EndObject()
```

<a id="sym-1122820"></a>

## FLooseCookedPackageWriter::ReadOplogEntry

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 233 · function

```
bool FLooseCookedPackageWriter::ReadOplogEntry(FOplogPackageInfo & PackageInfo,const FCbFieldView & Field)
```

AST · строки 233–263

```
235 Объявляет — FCbObjectView PackageStoreEntryObjectView = Field["packagestoreentry"].AsObjectView();
236 Если (!PackageStoreEntryObjectView)
238   Возвращает false
240 Записывает в PackageInfo.PackageName значение FName(PackageStoreEntryObjectView["packagename"].AsString())
242 Объявляет — FCbArrayView PackageDataView = Field["packagedata"].AsArrayView();
243 Вызывает PackageInfo.PackageDataChunks.Reset()
244 Вызывает PackageInfo.PackageDataChunks.Reserve(PackageDataView.Num())
245 Перебор — for (const FCbFieldView& ChunkEntry : PackageDataView)
247   Объявляет — FOplogChunkInfo& ChunkInfo = PackageInfo.PackageDataChunks.AddDefaulted_GetRef();
248   Вызывает ChunkInfo.ChunkId.Set(ChunkEntry["id"].AsObjectId().GetView())
249   Записывает в ChunkInfo.RelativeFileName значение FString(ChunkEntry["filename"].AsString())
252 Объявляет — FCbArrayView BulkDataView = Field["bulkdata"].AsArrayView();
253 Вызывает PackageInfo.BulkDataChunks.Reset()
254 Вызывает PackageInfo.BulkDataChunks.Reserve(BulkDataView.Num())
255 Перебор — for (const FCbFieldView& ChunkEntry : BulkDataView)
257   Объявляет — FOplogChunkInfo& ChunkInfo = PackageInfo.BulkDataChunks.AddDefaulted_GetRef();
258   Вызывает ChunkInfo.ChunkId.Set(ChunkEntry["id"].AsObjectId().GetView())
259   Записывает в ChunkInfo.RelativeFileName значение FString(ChunkEntry["filename"].AsString())
262 Возвращает true
```

<a id="sym-1122821"></a>

## FLooseCookedPackageWriter::GetPackageHashes

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 265 · function

```
TMap<FName,TRefCountPtr<FPackageHashes>> & FLooseCookedPackageWriter::GetPackageHashes()
```

Границы Ctags · строки 265–268

```
267 Возвращает AllPackageHashes
```

<a id="sym-1122822"></a>

## FLooseCookedPackageWriter::BeginCook

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 270 · function

```
void FLooseCookedPackageWriter::BeginCook(const FCookInfo & Info)
```

AST · строки 270–300

```
272 Если (!Info.bWorkerOnSharedSandbox)
274   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LoadPackageStoreManifest)
275   Объявляет — FString PackageStoreManifestFilePath = FPaths::Combine(MetadataDirectoryPath, TEXT("packagestore.manifest"));
276   Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileReader(*PackageStoreManifestFilePath));
277   Если (Ar)
279     Объявляет — FCbField ManifestField = LoadCompactBinary(*Ar);
280     Объявляет — FCbField OplogField = ManifestField["oplog"];
281     Если (OplogField)
283       Объявляет — FCbArray EntriesArray = OplogField["entries"].AsArray();
284       Объявляет — FScopeLock Lock(&OplogLock);
285       Вызывает Oplog.Reserve(EntriesArray.Num())
286       Перебор — for (const FCbField& EntryField : EntriesArray)
288         Объявляет — FOplogPackageInfo PackageInfo;
289         Вызывает ReadOplogEntry(PackageInfo, EntryField)
290         Вызывает Oplog.Add(PackageInfo.PackageName, MoveTemp(PackageInfo))
295 Иначе
297   Записывает в bProvidePerPackageResults значение true
299 Вызывает AllPackageHashes.Empty()
```

<a id="sym-1122823"></a>

## FLooseCookedPackageWriter::EndCook

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 302 · function

```
void FLooseCookedPackageWriter::EndCook(const FCookInfo & Info)
```

AST · строки 302–342

```
304 Если (!Info.bWorkerOnSharedSandbox)
306   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SavePackageStoreManifest)
307   Объявляет — FScopeLock Lock(&OplogLock);
309   Объявляет — TArray<const FOplogPackageInfo*> SortedPackages;
310   Вызывает SortedPackages.Reserve(Oplog.Num())
311   Перебор — for (const auto& KV : Oplog)
313     Вызывает SortedPackages.Add(&KV.Value)
315   Вызывает Algo::Sort(SortedPackages, [](const FOplogPackageInfo* A, const FOplogPackageInfo* B) { return A->PackageName.LexicalLess(B->PackageName); })
319   Объявляет — FCbWriter ManifestWriter;
320   Вызывает ManifestWriter.BeginObject()
321   Вызывает ManifestWriter.BeginObject("oplog")
322   Вызывает ManifestWriter.BeginArray("entries")
323   Перебор — for (const FOplogPackageInfo* Package : SortedPackages)
325     Вызывает WriteOplogEntry(ManifestWriter, *Package)
327   Вызывает ManifestWriter.EndArray()
328   Вызывает ManifestWriter.EndObject()
329   Вызывает ManifestWriter.EndObject()
331   Объявляет — FString PackageStoreManifestFilePath = FPaths::Combine(MetadataDirectoryPath, TEXT("packagestore.manifest"));
332   Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileWriter(*PackageStoreManifestFilePath));
333   Если (Ar)
335     Вызывает SaveCompactBinary(*Ar, ManifestWriter.Save())
337   Иначе
339     Вызывает UE_LOGF(LogSavePackage, Error, "Failed saving package store manifest file '%ls'", *PackageStoreManifestFilePath)
```

<a id="sym-1122824"></a>

## FLooseCookedPackageWriter::EndCook::__anon1689eb670102

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 316 · function

```
FLooseCookedPackageWriter::EndCook::__anon1689eb670102(const FOplogPackageInfo* A, const FOplogPackageInfo* B)
```

Лямбда AST · строки 316–318

```
315 Захват лямбды — []
317 Возвращает A->PackageName.LexicalLess(B->PackageName)
```

<a id="sym-1122825"></a>

## FLooseCookedPackageWriter::PopulateOplog

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 344 · function

```
void FLooseCookedPackageWriter::PopulateOplog(const FAssetRegistryState & PreviousState,int32 & OutNumPackagesInOplog)
```

AST · строки 344–391

```
346 Вызывает PackageNameToCookedFiles.Reset()
350 Если (!bLegacyIterativeSharedBuild)
353   Вызывает GetAllCookedFiles()
354   Объявляет — TSet<FName> RemoveFromDisk;
355   Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
356   Перебор — for (const TPair<FName, TArray<FString>>& Pair : PackageNameToCookedFiles)
358     Объявляет — FName PackageName = Pair.Key;
360     Если (!AssetRegistry.DoesPackageExistOnDisk(PackageName))
364       Объявляет — bool bIsCookedOnly = false;
365       Вызывает PreviousState.EnumerateAssetsByPackageName(PackageName, [&bIsCookedOnly](const FAssetData* AssetData) { bIsCookedOnly |= !!(AssetData->PackageFlags & PKG_CookGenerated); return true; // Keep iterating })
370       Если (!bIsCookedOnly)
372         Вызывает RemoveFromDisk.Add(PackageName)
376   Если (RemoveFromDisk.Num())
378     Вызывает RemoveCookedPackagesByPackageName(RemoveFromDisk.Array(), true /* bRemoveRecords */)
380   Записывает в OutNumPackagesInOplog значение PackageNameToCookedFiles.Num()
382 Иначе
386   Вызывает DeleteSandboxDirectory()
389   Записывает в OutNumPackagesInOplog значение PreviousState.GetNumPackages()
```

<a id="sym-1122826"></a>

## FLooseCookedPackageWriter::PopulateOplog::__anon1689eb670202

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 366 · function

```
FLooseCookedPackageWriter::PopulateOplog::__anon1689eb670202(const FAssetData* AssetData)
```

Лямбда AST · строки 366–369

```
365 Захват лямбды — [&bIsCookedOnly]
367 Обновляет bIsCookedOnly операцией |= с !!(AssetData->PackageFlags & PKG_CookGenerated)
368 Возвращает true
```

<a id="sym-1122827"></a>

## FLooseCookedPackageWriter::UpdateLastReferenceDateAndPruneStaleOps

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 393 · function

```
void FLooseCookedPackageWriter::UpdateLastReferenceDateAndPruneStaleOps(UE::Cook::Artifact::FUpdateOplogPackagesContext & OplogContext)
```

AST · строки 393–399

```
395 Пустое тело функции.
```

<a id="sym-1122828"></a>

## FLooseCookedPackageWriter::GetOplogPackageNames

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 401 · function

```
TArray<FName> FLooseCookedPackageWriter::GetOplogPackageNames()
```

AST · строки 401–406

```
403 Объявляет — TArray<FName> Result;
404 Вызывает PackageNameToCookedFiles.GenerateKeyArray(Result)
405 Возвращает Result
```

<a id="sym-1122829"></a>

## FLooseCookedPackageWriter::GetOplogAttachment

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 408 · function

```
FCbObject FLooseCookedPackageWriter::GetOplogAttachment(FName PackageName,FUtf8StringView AttachmentKey)
```

Возвращает результат FCbObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–412

```
411 Возвращает FCbObject()
```

<a id="sym-1122830"></a>

## FLooseCookedPackageWriter::GetOplogAttachments

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 414 · function

```
void FLooseCookedPackageWriter::GetOplogAttachments(TArrayView<FName> PackageNames,TArrayView<FUtf8StringView> AttachmentKeys,TUniqueFunction<void (FName PackageName,FUtf8StringView AttachmentKey,FCbObject && Attachment)> && Callback)
```

AST · строки 414–426

```
419 Перебор — for (FName PackageName: PackageNames)
421   Перебор — for (FUtf8StringView AttachmentKey: AttachmentKeys)
423     Вызывает Callback(PackageName, AttachmentKey, FCbObject())
```

<a id="sym-1122831"></a>

## FLooseCookedPackageWriter::GetBaseGameOplogAttachments

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 428 · function

```
void FLooseCookedPackageWriter::GetBaseGameOplogAttachments(TArrayView<FName> PackageNames,TArrayView<FUtf8StringView> AttachmentKeys,TUniqueFunction<void (FName PackageName,FUtf8StringView AttachmentKey,FCbObject && Attachment)> && Callback)
```

AST · строки 428–440

```
433 Перебор — for (FName PackageName : PackageNames)
435   Перебор — for (FUtf8StringView AttachmentKey : AttachmentKeys)
437     Вызывает Callback(PackageName, AttachmentKey, FCbObject())
```

<a id="sym-1122832"></a>

## FLooseCookedPackageWriter::GetCommitStatus

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 442 · function

```
IPackageWriter::ECommitStatus FLooseCookedPackageWriter::GetCommitStatus(FName PackageName)
```

AST · строки 442–446

```
445 Возвращает ECommitStatus::NotCommitted
```

<a id="sym-1122833"></a>

## FLooseCookedPackageWriter::RemoveCookedPackages

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 448 · function

```
void FLooseCookedPackageWriter::RemoveCookedPackages(TArrayView<const FName> PackageNamesToRemove)
```

AST · строки 448–462

```
450 Если (PackageNameToCookedFiles.IsEmpty())
452   Вызывает FindAndDeleteCookedFilesForPackages(PackageNamesToRemove)
453   Завершает вызов без значения
458 Вызывает UPackage::WaitForAsyncFileWrites()
459 Вызывает RemoveCookedPackagesByPackageName(PackageNamesToRemove, false /* bRemoveRecords */)
461 Вызывает PackageNameToCookedFiles.Empty()
```

<a id="sym-1122834"></a>

## FLooseCookedPackageWriter::RemoveCookedPackagesByPackageName

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 464 · function

```
void FLooseCookedPackageWriter::RemoveCookedPackagesByPackageName(TArrayView<const FName> PackageNamesToRemove,bool bRemoveRecords)
```

AST · строки 464–487

```
466 Объявляет — auto DeletePackageLambda = [&PackageNamesToRemove, this](int32 PackageIndex) { FName PackageName = PackageNamesToRemove[PackageIndex]; TArray<FString>* CookedFileNames = PackageNameToCookedFiles.Find(PackageName); if (CookedFileNames) { for (const FString& CookedFileName : *CookedFileNames) { IFileManager::Get().Delete(*CookedFileName, true, true, true); } } };
478 Вызывает ParallelFor(PackageNamesToRemove.Num(), DeletePackageLambda)
480 Если (bRemoveRecords)
482   Перебор — for (FName PackageName : PackageNamesToRemove)
484     Вызывает PackageNameToCookedFiles.Remove(PackageName)
```

<a id="sym-1122835"></a>

## FLooseCookedPackageWriter::RemoveCookedPackagesByPackageName::__anon1689eb670302

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 467 · function

```
FLooseCookedPackageWriter::RemoveCookedPackagesByPackageName::__anon1689eb670302(int32 PackageIndex)
```

Лямбда AST · строки 467–477

```
466 Захват лямбды — [&PackageNamesToRemove, this]
468 Объявляет — FName PackageName = PackageNamesToRemove[PackageIndex];
469 Объявляет — TArray<FString>* CookedFileNames = PackageNameToCookedFiles.Find(PackageName);
470 Если (CookedFileNames)
472   Перебор — for (const FString& CookedFileName : *CookedFileNames)
474     Вызывает IFileManager::Get().Delete(*CookedFileName, true, true, true)
```

<a id="sym-1122836"></a>

## FLooseCookedPackageWriter::WriteMPCookMessageForPackage

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 489 · function

```
TFuture<FCbObject> FLooseCookedPackageWriter::WriteMPCookMessageForPackage(FName PackageName)
```

AST · строки 489–549

```
491 Объявляет — FCbFieldIterator OplogEntryField;
493 Объявляет — FOplogPackageInfo PackageInfo;
494 Объявляет — bool bValid = false;
496 Объявляет — FScopeLock Lock(&OplogLock);
497 Записывает в bValid значение Oplog.RemoveAndCopyValue(PackageName, PackageInfo)
499 Если (bValid)
501   Вызывает check(PackageName == PackageInfo.PackageName)
502   Объявляет — FCbWriter OplogEntryWriter;
503   Вызывает WriteOplogEntry(OplogEntryWriter, PackageInfo)
504   Записывает в OplogEntryField значение OplogEntryWriter.Save()
508 Объявляет — TRefCountPtr<FPackageHashes> PackageHashes;
510 Объявляет — FScopeLock PackageHashesScopeLock(&PackageHashesLock);
511 Вызывает AllPackageHashes.RemoveAndCopyValue(PackageName, PackageHashes)
514 Объявляет — auto ComposeMessage = [OplogEntryField = MoveTemp(OplogEntryField)](FPackageHashes* PackageHashes) { FCbWriter Writer; Writer.BeginObject(); if (OplogEntryField.HasValue()) { Writer << "OplogEntry" << OplogEntryField; } if (PackageHashes) { Writer << "PackageHash" << PackageHashes->PackageHash; Writer << "ChunkHashes" << PackageHashes->ChunkHashes; } Writer.EndObject(); return Writer.Save().AsObject(); };
531 Если (PackageHashes && PackageHashes->CompletionFuture.IsValid())
533   Объявляет — TUniquePtr<TPromise<FCbObject>> Promise(new TPromise<FCbObject>());
534   Объявляет — TFuture<FCbObject> ResultFuture = Promise->GetFuture();
535   Вызывает PackageHashes->CompletionFuture.Next( [PackageHashes, Promise = MoveTemp(Promise), ComposeMessage = MoveTemp(ComposeMessage)] (int) { Promise->SetValue(ComposeMessage(PackageHashes.GetReference())); })
541   Возвращает ResultFuture
543 Иначе
545   Объявляет — TPromise<FCbObject> Promise;
546   Вызывает Promise.SetValue(ComposeMessage(PackageHashes.GetReference()))
547   Возвращает Promise.GetFuture()
```

<a id="sym-1122837"></a>

## FLooseCookedPackageWriter::WriteMPCookMessageForPackage::__anon1689eb670402

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 515 · function

```
FLooseCookedPackageWriter::WriteMPCookMessageForPackage::__anon1689eb670402(FPackageHashes* PackageHashes)
```

Лямбда AST · строки 515–529

```
514 Захват лямбды — [OplogEntryField = MoveTemp(OplogEntryField)]
516 Объявляет — FCbWriter Writer;
517 Вызывает Writer.BeginObject()
518 Если (OplogEntryField.HasValue())
520   Операция — Writer << "OplogEntry" << OplogEntryField
522 Если (PackageHashes)
524   Операция — Writer << "PackageHash" << PackageHashes->PackageHash
525   Операция — Writer << "ChunkHashes" << PackageHashes->ChunkHashes
527 Вызывает Writer.EndObject()
528 Возвращает Writer.Save().AsObject()
```

<a id="sym-1122838"></a>

## FLooseCookedPackageWriter::WriteMPCookMessageForPackage::__anon1689eb670502

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 538 · function

```
FLooseCookedPackageWriter::WriteMPCookMessageForPackage::__anon1689eb670502(int)
```

Лямбда AST · строки 538–540

```
536 Захват лямбды — [PackageHashes, Promise = MoveTemp(Promise), ComposeMessage = MoveTemp(ComposeMessage)]
539 Вызывает Promise->SetValue(ComposeMessage(PackageHashes.GetReference()))
```

<a id="sym-1122839"></a>

## FLooseCookedPackageWriter::TryReadMPCookMessageForPackage

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 551 · function

```
bool FLooseCookedPackageWriter::TryReadMPCookMessageForPackage(FName PackageName,FCbObjectView Message)
```

AST · строки 551–585

```
553 Объявляет — FOplogPackageInfo PackageInfo;
554 Объявляет — FCbFieldView OplogEntryField(Message["OplogEntry"]);
555 Если (ReadOplogEntry(PackageInfo, OplogEntryField))
557   Вызывает check(PackageName == PackageInfo.PackageName)
558   Объявляет — FScopeLock Lock(&OplogLock);
559   Вызывает Oplog.Add(PackageName, MoveTemp(PackageInfo))
562 Объявляет — bool bOk = true;
563 Объявляет — TRefCountPtr<FPackageHashes> ThisPackageHashes(new FPackageHashes());
564 Если (LoadFromCompactBinary(Message["PackageHash"], ThisPackageHashes->PackageHash))
566   Записывает в bOk значение LoadFromCompactBinary(Message["ChunkHashes"], ThisPackageHashes->ChunkHashes) & bOk
567   Если (bOk)
569     Объявляет — bool bAlreadyExisted = false;
571     Объявляет — FScopeLock PackageHashesScopeLock(&PackageHashesLock);
572     Объявляет — TRefCountPtr<FPackageHashes>& ExistingPackageHashes = AllPackageHashes.FindOrAdd(PackageName);
573     Записывает в bAlreadyExisted значение ExistingPackageHashes.IsValid()
574     Записывает в ExistingPackageHashes значение ThisPackageHashes
576     Если (bAlreadyExisted)
578       Вызывает UE_LOGF(LogSavePackage, Error, "FLooseCookedPackageWriter encountered the same package twice in a cook! (%ls)", *PackageName.ToString())
584 Возвращает bOk
```

<a id="sym-1122840"></a>

## FLooseCookedPackageWriter::RemoveCookedPackages

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 587 · function

```
void FLooseCookedPackageWriter::RemoveCookedPackages()
```

Передаёт управление DeleteSandboxDirectory без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 587–590

```
589 Вызывает DeleteSandboxDirectory()
```

<a id="sym-1122841"></a>

## FLooseCookedPackageWriter::DeleteSandboxDirectory

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 592 · function

```
void FLooseCookedPackageWriter::DeleteSandboxDirectory()
```

AST · строки 592–602

```
596 Вызывает UPackage::WaitForAsyncFileWrites()
598 Объявляет — FString SandboxDirectory = OutputPath;
599 Вызывает FPaths::NormalizeDirectoryName(SandboxDirectory)
601 Вызывает AsyncIODelete.DeleteDirectory(SandboxDirectory)
```

<a id="sym-1122842"></a>

## FPackageSearchVisitor::FPackageSearchVisitor

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 608 · function

```
FPackageSearchVisitor::FPackageSearchVisitor(TArray<FString> & InFoundFiles)
```

AST · строки 608–610

```
609 Инициализирует — : FoundFiles(InFoundFiles)
610 Пустое тело функции.
```

<a id="sym-1122843"></a>

## FPackageSearchVisitor::Visit

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 611 · function

```
bool FPackageSearchVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 611–627

```
613 Если (bIsDirectory == false)
615   Объявляет — FString Filename(FilenameOrDirectory);
616   Объявляет — FStringView Extension(FPathViews::GetExtension(Filename, true /* bIncludeDot */));
617   Если (!Extension.IsEmpty())
619     Объявляет — EPackageExtension ExtensionEnum = FPackagePath::ParseExtension(Extension);
620     Если (ExtensionEnum != EPackageExtension::Unspecified && ExtensionEnum != EPackageExtension::Custom)
622       Вызывает FoundFiles.Add(Filename)
626 Возвращает true
```

<a id="sym-1122844"></a>

## FLooseCookedPackageWriter::GetAllCookedFiles

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 630 · function

```
void FLooseCookedPackageWriter::GetAllCookedFiles()
```

AST · строки 630–657

```
632 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLooseCookedPackageWriter::GetAllCookedFiles)
634 Объявляет — const FString& SandboxRootDir = OutputPath;
635 Объявляет — TArray<FString> CookedFiles;
637 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
638 Объявляет — FPackageSearchVisitor PackageSearch(CookedFiles);
639 Вызывает PlatformFile.IterateDirectoryRecursively(*SandboxRootDir, PackageSearch)
642 Объявляет — const FString SandboxProjectDir = FPaths::Combine(OutputPath, FApp::GetProjectName()) + TEXT("/");
644 Объявляет — UE::Cook::FCookSandboxConvertCookedPathToPackageNameContext Context;
645 Записывает в Context.SandboxRootDir значение SandboxRootDir
646 Записывает в Context.SandboxProjectDir значение SandboxProjectDir
647 Вызывает SandboxFile.FillContext(Context)
649 Перебор — for (const FString& CookedFile : CookedFiles)
651   Объявляет — const FName PackageName = SandboxFile.ConvertCookedPathToPackageName(CookedFile, Context);
652   Если (!PackageName.IsNone())
654     Вызывает PackageNameToCookedFiles.FindOrAdd(PackageName).Add(CookedFile)
```

<a id="sym-1122845"></a>

## FLooseCookedPackageWriter::FindAndDeleteCookedFilesForPackages

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 659 · function

```
void FLooseCookedPackageWriter::FindAndDeleteCookedFilesForPackages(TConstArrayView<FName> PackageNames)
```

AST · строки 659–708

```
661 Объявляет — const FString& SandboxRootDir = OutputPath;
662 Объявляет — const FString SandboxProjectDir = FPaths::Combine(OutputPath, FApp::GetProjectName()) + TEXT("/");
664 Объявляет — UE::Cook::FCookSandboxConvertCookedPathToPackageNameContext Context;
665 Записывает в Context.SandboxRootDir значение SandboxRootDir
666 Записывает в Context.SandboxProjectDir значение SandboxProjectDir
667 Вызывает SandboxFile.FillContext(Context)
669 Перебор — for (FName PackageName : PackageNames)
671   Объявляет — FString CookedFileName = SandboxFile.ConvertPackageNameToCookedPath(WriteToString<256>(PackageName), Context);
672   Если (CookedFileName.IsEmpty())
674     Переходит к следующей итерации — continue;
676   Объявляет — FStringView ParentDir;
677   Объявляет — FStringView BaseName;
678   Объявляет — FStringView Extension;
679   Вызывает FPathViews::Split(CookedFileName, ParentDir, BaseName, Extension)
681   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
682   Объявляет — TArray<FString, TInlineAllocator<3>> FilesToRemove;
683   Вызывает PlatformFile.IterateDirectory(*WriteToString<1024>(ParentDir), [BaseName, ParentDir, &FilesToRemove](const TCHAR* FoundFullPath, bool bDirectory) { FStringView FoundParentDir; FStringView FoundBaseName; FStringView FoundExtension; FPathViews::Split(FoundFullPath, FoundParentDir, FoundBaseName, FoundExtension); if (FoundBaseName == BaseName) { if (FoundParentDir.IsEmpty()) { FilesToRemove.Add(FPaths::ConvertRelativePathToFull(FString(ParentDir), FString(FoundFullPath))); } else { FilesToRemove.Add(FString(FoundFullPath)); } } return true; })
703   Перебор — for (const FString& FileName : FilesToRemove)
705     Вызывает PlatformFile.DeleteFile(*FileName)
```

<a id="sym-1122846"></a>

## FLooseCookedPackageWriter::FindAndDeleteCookedFilesForPackages::__anon1689eb670602

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 685 · function

```
FLooseCookedPackageWriter::FindAndDeleteCookedFilesForPackages::__anon1689eb670602(const TCHAR* FoundFullPath, bool bDirectory)
```

Лямбда AST · строки 685–702

```
684 Захват лямбды — [BaseName, ParentDir, &FilesToRemove]
686 Объявляет — FStringView FoundParentDir;
687 Объявляет — FStringView FoundBaseName;
688 Объявляет — FStringView FoundExtension;
689 Вызывает FPathViews::Split(FoundFullPath, FoundParentDir, FoundBaseName, FoundExtension)
690 Если (FoundBaseName == BaseName)
692   Если (FoundParentDir.IsEmpty())
694     Вызывает FilesToRemove.Add(FPaths::ConvertRelativePathToFull(FString(ParentDir), FString(FoundFullPath)))
696   Иначе
698     Вызывает FilesToRemove.Add(FString(FoundFullPath))
701 Возвращает true
```

<a id="sym-1122847"></a>

## FLooseCookedPackageWriter::BulkDataTypeToExtension

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.cpp, строка 710 · function

```
EPackageExtension FLooseCookedPackageWriter::BulkDataTypeToExtension(FBulkDataInfo::EType BulkDataType)
```

AST · строки 710–726

```
712 Выбор ветви — switch (BulkDataType)
714   Ветка FBulkDataInfo::AppendToExports
715     Возвращает EPackageExtension::Exports
716   Ветка FBulkDataInfo::BulkSegment
717     Возвращает EPackageExtension::BulkDataDefault
718   Ветка FBulkDataInfo::Mmap
719     Возвращает EPackageExtension::BulkDataMemoryMapped
720   Ветка FBulkDataInfo::Optional
721     Возвращает EPackageExtension::BulkDataOptional
722   Ветка default
723     Вызывает checkNoEntry()
724     Возвращает EPackageExtension::Unspecified
```

<a id="sym-1122848"></a>

## FLooseCookedPackageWriter::FLooseCookedPackageWriter

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 26 · prototype

```
FLooseCookedPackageWriter::FLooseCookedPackageWriter(const FString & OutputPath,const FString & MetadataDirectoryPath,const ITargetPlatform * TargetPlatform,FAsyncIODelete & InAsyncIODelete,UE::Cook::FCookSandbox & InSandboxFile,TSharedRef<FLooseFilesCookArtifactReader> CookArtifactReader)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122806)

<a id="sym-1122849"></a>

## FLooseCookedPackageWriter::~FLooseCookedPackageWriter

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 29 · prototype

```
FLooseCookedPackageWriter::~FLooseCookedPackageWriter()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122807)

<a id="sym-1122850"></a>

## FLooseCookedPackageWriter::SetCooker

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 31 · function

```
void FLooseCookedPackageWriter::SetCooker(UE::PackageWriter::Private::ICookerInterface * CookerInterface)
```

Выполняет присваивание Cooker из CookerInterface. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в Cooker значение CookerInterface
```

<a id="sym-1122851"></a>

## FLooseCookedPackageWriter::GetCapabilities

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 36 · function

```
FCapabilities FLooseCookedPackageWriter::GetCapabilities() const
```

AST · строки 36–41

```
38 Объявляет — FCapabilities Result = Super::GetCapabilities();
39 Записывает в Result.bDeterminismDebug значение Cooker ? Cooker->IsDeterminismDebug() : false
40 Возвращает Result
```

<a id="sym-1122852"></a>

## FLooseCookedPackageWriter::GetCookCapabilities

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 43 · function

```
FCookCapabilities FLooseCookedPackageWriter::GetCookCapabilities() const
```

AST · строки 43–48

```
45 Объявляет — FCookCapabilities Result = Super::GetCookCapabilities();
46 Записывает в Result.bDiffModeSupported значение true
47 Возвращает Result
```

<a id="sym-1122853"></a>

## FLooseCookedPackageWriter::BeginPackage

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 50 · prototype

```
void FLooseCookedPackageWriter::BeginPackage(const FBeginPackageInfo & Info)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122808)

<a id="sym-1122854"></a>

## FLooseCookedPackageWriter::GetExportsFooterSize

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 51 · prototype

```
int64 FLooseCookedPackageWriter::GetExportsFooterSize()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122811)

<a id="sym-1122855"></a>

## FLooseCookedPackageWriter::GetPreviousCookTime

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 53 · prototype

```
FDateTime FLooseCookedPackageWriter::GetPreviousCookTime() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122815)

<a id="sym-1122856"></a>

## FLooseCookedPackageWriter::RegisterDeterminismHelper

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 54 · prototype

```
void FLooseCookedPackageWriter::RegisterDeterminismHelper(UObject * SourceObject,const TRefCountPtr<UE::Cook::IDeterminismHelper> & DeterminismHelper)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122816)

<a id="sym-1122857"></a>

## FLooseCookedPackageWriter::Initialize

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 56 · prototype

```
void FLooseCookedPackageWriter::Initialize(const FCookInfo & Info)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122817)

<a id="sym-1122858"></a>

## FLooseCookedPackageWriter::BeginCook

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 57 · prototype

```
void FLooseCookedPackageWriter::BeginCook(const FCookInfo & Info)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122822)

<a id="sym-1122859"></a>

## FLooseCookedPackageWriter::EndCook

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 58 · prototype

```
void FLooseCookedPackageWriter::EndCook(const FCookInfo & Info)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122823)

<a id="sym-1122860"></a>

## FLooseCookedPackageWriter::PopulateOplog

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 59 · prototype

```
void FLooseCookedPackageWriter::PopulateOplog(const FAssetRegistryState & PreviousState,int32 & OutNumOplogPackages)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122825)

<a id="sym-1122861"></a>

## FLooseCookedPackageWriter::UpdateLastReferenceDateAndPruneStaleOps

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 60 · prototype

```
void FLooseCookedPackageWriter::UpdateLastReferenceDateAndPruneStaleOps(UE::Cook::Artifact::FUpdateOplogPackagesContext & OplogContext)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122827)

<a id="sym-1122862"></a>

## FLooseCookedPackageWriter::GetOplogPackageNames

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 62 · prototype

```
TArray<FName> FLooseCookedPackageWriter::GetOplogPackageNames()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122828)

<a id="sym-1122863"></a>

## FLooseCookedPackageWriter::GetOplogAttachment

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 63 · prototype

```
FCbObject FLooseCookedPackageWriter::GetOplogAttachment(FName PackageName,FUtf8StringView AttachmentKey)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122829)

<a id="sym-1122864"></a>

## FLooseCookedPackageWriter::GetOplogAttachments

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 64 · prototype

```
void FLooseCookedPackageWriter::GetOplogAttachments(TArrayView<FName> PackageNames,TArrayView<FUtf8StringView> AttachmentKeys,TUniqueFunction<void (FName PackageName,FUtf8StringView AttachmentKey,FCbObject && Attachment)> && Callback)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122830)

<a id="sym-1122865"></a>

## FLooseCookedPackageWriter::GetBaseGameOplogAttachments

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 67 · prototype

```
void FLooseCookedPackageWriter::GetBaseGameOplogAttachments(TArrayView<FName> PackageNames,TArrayView<FUtf8StringView> AttachmentKeys,TUniqueFunction<void (FName PackageName,FUtf8StringView AttachmentKey,FCbObject && Attachment)> && Callback)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122831)

<a id="sym-1122866"></a>

## FLooseCookedPackageWriter::GetCommitStatus

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 70 · prototype

```
ECommitStatus FLooseCookedPackageWriter::GetCommitStatus(FName PackageName)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122832)

<a id="sym-1122867"></a>

## FLooseCookedPackageWriter::RemoveCookedPackages

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 71 · prototype

```
void FLooseCookedPackageWriter::RemoveCookedPackages(TArrayView<const FName> PackageNamesToRemove)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122833)

<a id="sym-1122868"></a>

## FLooseCookedPackageWriter::RemoveCookedPackages

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 72 · prototype

```
void FLooseCookedPackageWriter::RemoveCookedPackages()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122840)

<a id="sym-1122869"></a>

## FLooseCookedPackageWriter::WriteMPCookMessageForPackage

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 73 · prototype

```
TFuture<FCbObject> FLooseCookedPackageWriter::WriteMPCookMessageForPackage(FName PackageName)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122836)

<a id="sym-1122870"></a>

## FLooseCookedPackageWriter::TryReadMPCookMessageForPackage

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 74 · prototype

```
bool FLooseCookedPackageWriter::TryReadMPCookMessageForPackage(FName PackageName,FCbObjectView Message)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122839)

<a id="sym-1122871"></a>

## FLooseCookedPackageWriter::GetPreviousCookedBytes

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 75 · prototype

```
bool FLooseCookedPackageWriter::GetPreviousCookedBytes(const FPackageInfo & Info,FPreviousCookedBytesData & OutData)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122814)

<a id="sym-1122872"></a>

## FLooseCookedPackageWriter::CompleteExportsArchiveForDiff

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 76 · prototype

```
void FLooseCookedPackageWriter::CompleteExportsArchiveForDiff(FPackageInfo & Info,FLargeMemoryWriter & ExportsArchive)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122810)

<a id="sym-1122873"></a>

## FLooseCookedPackageWriter::BeginCacheForCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 77 · prototype

```
EPackageWriterResult FLooseCookedPackageWriter::BeginCacheForCookedPlatformData(FBeginCacheForCookedPlatformDataInfo & Info)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122818)

<a id="sym-1122874"></a>

## FLooseCookedPackageWriter::CommitPackageInternal

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 79 · prototype

```
void FLooseCookedPackageWriter::CommitPackageInternal(FPackageWriterRecords::FPackage && BaseRecord,const FCommitPackageInfo & Info)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122809)

<a id="sym-1122875"></a>

## FLooseCookedPackageWriter::ConstructRecord

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 80 · prototype

```
FPackageWriterRecords::FPackage * FLooseCookedPackageWriter::ConstructRecord()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122812)

<a id="sym-1122876"></a>

## FLooseCookedPackageWriter::BulkDataTypeToExtension

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 82 · prototype

```
EPackageExtension FLooseCookedPackageWriter::BulkDataTypeToExtension(FBulkDataInfo::EType BulkDataType)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122847)

<a id="sym-1122877"></a>

## FLooseCookedPackageWriter::DeleteSandboxDirectory

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 100 · prototype

```
void FLooseCookedPackageWriter::DeleteSandboxDirectory()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122841)

Комментарий исходника

```
Delete the sandbox directory (asynchronously) in preparation for a clean cook
```

<a id="sym-1122878"></a>

## FLooseCookedPackageWriter::GetAllCookedFiles

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 102 · prototype

```
void FLooseCookedPackageWriter::GetAllCookedFiles()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122844)

Комментарий исходника

```
Searches the disk for all the cooked files in the sandbox. Stores results in PackageNameToCookedFiles.
```

<a id="sym-1122879"></a>

## FLooseCookedPackageWriter::FindAndDeleteCookedFilesForPackages

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 103 · prototype

```
void FLooseCookedPackageWriter::FindAndDeleteCookedFilesForPackages(TConstArrayView<FName> PackageNames)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122845)

<a id="sym-1122880"></a>

## FLooseCookedPackageWriter::RemoveCookedPackagesByPackageName

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 105 · prototype

```
void FLooseCookedPackageWriter::RemoveCookedPackagesByPackageName(TArrayView<const FName> PackageNamesToRemove,bool bRemoveRecords)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122834)

<a id="sym-1122881"></a>

## FLooseCookedPackageWriter::UpdateManifest

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 107 · prototype

```
void FLooseCookedPackageWriter::UpdateManifest(const FPackageWriterRecords::FPackage & Record)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122813)

<a id="sym-1122882"></a>

## FLooseCookedPackageWriter::WriteOplogEntry

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 108 · prototype

```
void FLooseCookedPackageWriter::WriteOplogEntry(FCbWriter & Writer,const FOplogPackageInfo & PackageInfo)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122819)

<a id="sym-1122883"></a>

## FLooseCookedPackageWriter::ReadOplogEntry

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 109 · prototype

```
bool FLooseCookedPackageWriter::ReadOplogEntry(FOplogPackageInfo & PackageInfo,const FCbFieldView & Field)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122820)

<a id="sym-1122884"></a>

## FLooseCookedPackageWriter::GetPackageHashes

Source/Editor/UnrealEd/Private/Cooker/LooseCookedPackageWriter.h, строка 111 · prototype

```
TMap<FName,TRefCountPtr<FPackageHashes>> & FLooseCookedPackageWriter::GetPackageHashes()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122821)

<a id="sym-1122885"></a>

## FNetworkFileCookOnTheFlyRequestManager::FNetworkFileCookOnTheFlyRequestManager

Source/Editor/UnrealEd/Private/Cooker/NetworkFileCookOnTheFlyRequestManager.cpp, строка 27 · function

```
FNetworkFileCookOnTheFlyRequestManager::FNetworkFileCookOnTheFlyRequestManager(UE::Cook::ICookOnTheFlyServer & InCookOnTheFlyServer,TSharedRef<UE::Cook::ICookOnTheFlyNetworkServer> NetworkServer)
```

AST · строки 27–37

```
28 Инициализирует — : CookOnTheFlyServer(InCookOnTheFlyServer)
30 Объявляет — FNetworkFileDelegateContainer Delegates;
31 Записывает в Delegates.FileRequestDelegate значение FFileRequestDelegate::CreateRaw(this, &FNetworkFileCookOnTheFlyRequestManager::OnFileRequest)
32 Записывает в Delegates.SandboxPathOverrideDelegate значение FSandboxPathDelegate::CreateRaw(this, &FNetworkFileCookOnTheFlyRequestManager::OnGetSandboxPath)
33 Записывает в Delegates.OnFileModifiedCallback значение &FileModifiedDelegate
35 Вызывает NetworkFileServer.Reset(FModuleManager::LoadModuleChecked<INetworkFileSystemModule>("NetworkFileSystem") .CreateNetworkFileServer(NetworkServer, Delegates))
```

<a id="sym-1122886"></a>

## FNetworkFileCookOnTheFlyRequestManager::~FNetworkFileCookOnTheFlyRequestManager

Source/Editor/UnrealEd/Private/Cooker/NetworkFileCookOnTheFlyRequestManager.cpp, строка 39 · function

```
FNetworkFileCookOnTheFlyRequestManager::~FNetworkFileCookOnTheFlyRequestManager()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает Shutdown()
```

<a id="sym-1122887"></a>

## FNetworkFileCookOnTheFlyRequestManager::Initialize

Source/Editor/UnrealEd/Private/Cooker/NetworkFileCookOnTheFlyRequestManager.cpp, строка 44 · function

```
bool FNetworkFileCookOnTheFlyRequestManager::Initialize()
```

Возвращает результат NetworkFileServer.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает NetworkFileServer.IsValid()
```

<a id="sym-1122888"></a>

## FNetworkFileCookOnTheFlyRequestManager::Tick

Source/Editor/UnrealEd/Private/Cooker/NetworkFileCookOnTheFlyRequestManager.cpp, строка 49 · function

```
void FNetworkFileCookOnTheFlyRequestManager::Tick()
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-1122889"></a>

## FNetworkFileCookOnTheFlyRequestManager::Shutdown

Source/Editor/UnrealEd/Private/Cooker/NetworkFileCookOnTheFlyRequestManager.cpp, строка 53 · function

```
void FNetworkFileCookOnTheFlyRequestManager::Shutdown()
```

AST · строки 53–60

```
55 Если (NetworkFileServer.IsValid())
57   Вызывает NetworkFileServer->Shutdown()
58   Вызывает NetworkFileServer.Reset()
```

<a id="sym-1122890"></a>

## FNetworkFileCookOnTheFlyRequestManager::OnPackageGenerated

Source/Editor/UnrealEd/Private/Cooker/NetworkFileCookOnTheFlyRequestManager.cpp, строка 62 · function

```
void FNetworkFileCookOnTheFlyRequestManager::OnPackageGenerated(const FName & PackageName)
```

AST · строки 62–64

```
63 Пустое тело функции.
```

<a id="sym-1122891"></a>

## FNetworkFileCookOnTheFlyRequestManager::ShouldUseLegacyScheduling

Source/Editor/UnrealEd/Private/Cooker/NetworkFileCookOnTheFlyRequestManager.cpp, строка 66 · function

```
bool FNetworkFileCookOnTheFlyRequestManager::ShouldUseLegacyScheduling()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–69

```
68 Возвращает true
```

<a id="sym-1122892"></a>

## FNetworkFileCookOnTheFlyRequestManager::OnFileRequest

Source/Editor/UnrealEd/Private/Cooker/NetworkFileCookOnTheFlyRequestManager.cpp, строка 72 · function

```
void FNetworkFileCookOnTheFlyRequestManager::OnFileRequest(FString & Filename,const FString & PlatformNameStr,TArray<FString> & UnsolicitedFiles)
```

AST · строки 72–103

```
74 Объявляет — using namespace UE::Cook;
76 Объявляет — FName PlatformName(*PlatformNameStr);
77 Объявляет — const bool bIsCookable = FPackageName::IsPackageExtension(*FPaths::GetExtension(Filename, true));
79 Если (bIsCookable)
81   Объявляет — FEvent* CookCompletedEvent = FPlatformProcess::GetSynchEventFromPool();
82   Объявляет — FCompletionCallback CookRequestCompleted = [this, CookCompletedEvent](UE::Cook::FPackageData*) { CookCompletedEvent->Trigger(); };
87   Объявляет — const bool bEnqueued = CookOnTheFlyServer.EnqueueCookRequest(UE::Cook::FCookPackageRequest { PlatformName, Filename, MoveTemp(CookRequestCompleted) });
93   Вызывает check(bEnqueued)
95   Вызывает CookCompletedEvent->Wait()
96   Вызывает FPlatformProcess::ReturnSynchEventToPool(CookCompletedEvent)
97   Вызывает CookOnTheFlyServer.GetUnsolicitedFiles(PlatformName, Filename, bIsCookable, UnsolicitedFiles)
99 Иначе
101   Вызывает CookOnTheFlyServer.GetUnsolicitedFiles(PlatformName, Filename, bIsCookable, UnsolicitedFiles)
```

<a id="sym-1122893"></a>

## FNetworkFileCookOnTheFlyRequestManager::OnFileRequest::__anonca2860ea0102

Source/Editor/UnrealEd/Private/Cooker/NetworkFileCookOnTheFlyRequestManager.cpp, строка 83 · function

```
FNetworkFileCookOnTheFlyRequestManager::OnFileRequest::__anonca2860ea0102(UE::Cook::FPackageData*)
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — [this, CookCompletedEvent]
84 Вызывает CookCompletedEvent->Trigger()
```

<a id="sym-1122894"></a>

## FNetworkFileCookOnTheFlyRequestManager::OnGetSandboxPath

Source/Editor/UnrealEd/Private/Cooker/NetworkFileCookOnTheFlyRequestManager.cpp, строка 105 · function

```
FString FNetworkFileCookOnTheFlyRequestManager::OnGetSandboxPath()
```

Возвращает результат CookOnTheFlyServer.GetSandboxDirectory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает CookOnTheFlyServer.GetSandboxDirectory()
```

<a id="sym-1122895"></a>

## UE::Cook::MakeNetworkFileCookOnTheFlyRequestManager

Source/Editor/UnrealEd/Private/Cooker/NetworkFileCookOnTheFlyRequestManager.cpp, строка 118 · function

```
TUniquePtr<ICookOnTheFlyRequestManager> UE::Cook::MakeNetworkFileCookOnTheFlyRequestManager(ICookOnTheFlyServer & CookOnTheFlyServer,TSharedRef<ICookOnTheFlyNetworkServer> NetworkServer)
```

AST · строки 118–121

```
120 Возвращает MakeUnique<FNetworkFileCookOnTheFlyRequestManager>(CookOnTheFlyServer, NetworkServer)
```

<a id="sym-1122896"></a>

## UE::Cook::MakeNetworkFileCookOnTheFlyRequestManager

Source/Editor/UnrealEd/Private/Cooker/NetworkFileCookOnTheFlyRequestManager.h, строка 15 · prototype

```
TUniquePtr<ICookOnTheFlyRequestManager> UE::Cook::MakeNetworkFileCookOnTheFlyRequestManager(ICookOnTheFlyServer & CookOnTheFlyServer,TSharedRef<ICookOnTheFlyNetworkServer> NetworkServer)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122895)

<a id="sym-1122897"></a>

## UE::Cook::UE_COOK_DEPENDENCY_FUNCTION

Source/Editor/UnrealEd/Private/Cooker/ObjectRedirectCookDependency.cpp, строка 12 · prototype

```
UE::Cook::UE_COOK_DEPENDENCY_FUNCTION(ObjectRedirectDependency,ValidateObjectRedirectDependency)
```

[Одноимённые определения макроса](macros.md#macro-1910)

<a id="sym-1122898"></a>

## UE::Cook::CreateObjectRedirectDependency

Source/Editor/UnrealEd/Private/Cooker/ObjectRedirectCookDependency.cpp, строка 14 · function

```
FCookDependency UE::Cook::CreateObjectRedirectDependency(const FName & PackageName)
```

AST · строки 14–22

```
16 Объявляет — FCbWriter Writer;
17 Вызывает Writer.AddString(PackageName.ToString())
19 Объявляет — FCbFieldIterator Fields = Writer.Save();
21 Возвращает FCookDependency::Function(UE_COOK_DEPENDENCY_FUNCTION_CALL(ObjectRedirectDependency), MoveTemp(Fields))
```

<a id="sym-1122899"></a>

## UE::Cook::ValidateObjectRedirectDependency

Source/Editor/UnrealEd/Private/Cooker/ObjectRedirectCookDependency.cpp, строка 24 · function

```
void UE::Cook::ValidateObjectRedirectDependency(FCbFieldViewIterator Args,FCookDependencyContext & Context)
```

AST · строки 24–34

```
26 Объявляет — FUtf8StringView PackageNameAsString = Args.AsString();
27 Объявляет — FName PackageName(PackageNameAsString);
29 Объявляет — FBlake3 Hasher;
30 Вызывает FCoreRedirects::GetObjectRedirectHashAffectingPackage(PackageName, Hasher)
32 Объявляет — FBlake3Hash Hash = Hasher.Finalize();
33 Вызывает Context.Update(&Hash, sizeof(Hash))
```

<a id="sym-1122900"></a>

## UE::Cook::CreateObjectRedirectDependency

Source/Editor/UnrealEd/Private/Cooker/ObjectRedirectCookDependency.h, строка 14 · prototype

```
FCookDependency UE::Cook::CreateObjectRedirectDependency(const FName & PackageName)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122898)

Комментарий исходника

```
Create a function dependency tracking the object redirect for a given package.
```

<a id="sym-1122901"></a>

## UE::Cook::ValidateObjectRedirectDependency

Source/Editor/UnrealEd/Private/Cooker/ObjectRedirectCookDependency.h, строка 17 · prototype

```
void UE::Cook::ValidateObjectRedirectDependency(FCbFieldViewIterator Args,FCookDependencyContext & Context)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122899)

Комментарий исходника

```
Deserialize the function dependency parameters and recompute the hash value.
```

<a id="sym-1122902"></a>

## UE::Cook::FODSCClientDataAccess::TryFindInContentBundle

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.cpp, строка 48 · prototype

```
FODSCClientData::FWorldPartitionAssets * UE::Cook::FODSCClientDataAccess::TryFindInContentBundle(FSoftObjectPath & AssetSoftPath)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122913)

<a id="sym-1122903"></a>

## UE::Cook::FODSCClientData::OnClientConnected

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.cpp, строка 51 · function

```
void UE::Cook::FODSCClientData::OnClientConnected(const void * ConnectionPtr)
```

AST · строки 51–53

```
52 Пустое тело функции.
```

<a id="sym-1122904"></a>

## UE::Cook::FODSCClientData::OnClientDisconnected

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.cpp, строка 55 · function

```
void UE::Cook::FODSCClientData::OnClientDisconnected(const void * ConnectionPtr)
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-1122905"></a>

## UE::Cook::FODSCClientData::PurgeMaterialShaderMaps

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.cpp, строка 59 · function

```
void UE::Cook::FODSCClientData::PurgeMaterialShaderMaps(int32 Lifetime,int32 NumMapsToDelete,FODSCClientPersistentData::Value & MaterialShaderMapsKeptAlive)
```

AST · строки 59–80

```
62 Если (NumMapsToDelete <= 0)
64   Завершает вызов без значения
67 Цикл — for (FODSCClientPersistentData::Value::TIterator Iter = MaterialShaderMapsKeptAlive.CreateIterator(); Iter; ++Iter)
69   Объявляет — int32& ShaderMapLifetime = Iter.Value();
71   Операция — ++ShaderMapLifetime
72   Объявляет — FMaterialShaderMap* MaterialShaderMap = Iter.Key();
73   Если ((Lifetime >= 0) && (ShaderMapLifetime > Lifetime) && (NumMapsToDelete > 0))
75     Вызывает MaterialShaderMap->RemoveCompilingMaterialExternalDependency()
76     Вызывает Iter.RemoveCurrent()
77     Операция — --NumMapsToDelete
```

<a id="sym-1122906"></a>

## UE::Cook::FODSCClientData::FlushClientPersistentData

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.cpp, строка 82 · function

```
void UE::Cook::FODSCClientData::FlushClientPersistentData(const void * ConnectionPtr)
```

AST · строки 82–87

```
84 Объявляет — FScopeLock PollablesScopeLock(&ODSCClientPersistentDataLock);
85 Объявляет — int32 NumMapsToDelete = (GODSCNumShaderMapsBeforeGC >= 0) ? ODSCClientPersistentData.MaterialShaderMapsKeptAlive.Num() - GODSCNumShaderMapsBeforeGC : 0;
86 Вызывает PurgeMaterialShaderMaps(GODSCShaderMapsLifetime, NumMapsToDelete, ODSCClientPersistentData.MaterialShaderMapsKeptAlive)
```

<a id="sym-1122907"></a>

## UE::Cook::FODSCClientData::KeepClientPersistentData

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.cpp, строка 89 · function

```
void UE::Cook::FODSCClientData::KeepClientPersistentData(const void * ConnectionPtr,const TArray<TStrongObjectPtr<UMaterialInterface>> & LoadedMaterialsToRecompile)
```

AST · строки 89–121

```
91 Объявляет — FScopeLock PollablesScopeLock(&ODSCClientPersistentDataLock);
92 Перебор — for (const TStrongObjectPtr<UMaterialInterface>& MaterialInterface : LoadedMaterialsToRecompile)
94   Цикл — for (int32 QualityLevelIndex = 0; QualityLevelIndex <= EMaterialQualityLevel::Num; ++QualityLevelIndex)
96     Цикл — for (int32 ShaderPlatformIndex = 0; ShaderPlatformIndex < EShaderPlatform::SP_NumPlatforms; ++ShaderPlatformIndex)
98       Объявляет — const FMaterialResource* MaterialResource = MaterialInterface->GetMaterialResource((EShaderPlatform)ShaderPlatformIndex, (EMaterialQualityLevel::Type)QualityLevelIndex);
99       Если (!MaterialResource)
101         Переходит к следующей итерации — continue;
103       Объявляет — FMaterialShaderMap* CompilingShaderMap = FMaterialShaderMap::FindCompilingShaderMap(MaterialResource->GetGameThreadCompilingShaderMapId());
104       Если (!CompilingShaderMap)
106         Переходит к следующей итерации — continue;
109       Объявляет — int32& Lifetime = ODSCClientPersistentData.MaterialShaderMapsKeptAlive.FindOrAdd(CompilingShaderMap, -1);
111       Если (Lifetime == -1)
113         Вызывает CompilingShaderMap->AddCompilingMaterialExternalDependency()
115       Записывает в Lifetime значение 0
119   Вызывает CleanupWorldPartitionAssets()
```

<a id="sym-1122908"></a>

## UE::Cook::FODSCClientData::CleanupWorldPartitionAssets

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.cpp, строка 127 · function

```
void UE::Cook::FODSCClientData::CleanupWorldPartitionAssets()
```

AST · строки 127–155

```
129 Объявляет — TSet<UPackage*> PackagesToUnloadSet;
130 Цикл — for (auto Iter = WorldPartitionAssets.CreateIterator(); Iter; ++Iter)
132   Объявляет — FWorldPartitionAssets& DynamicMaterialData = Iter.Value();
133   Если (DynamicMaterialData.PackagePtr.IsValid())
135     Вызывает PackagesToUnloadSet.FindOrAdd(DynamicMaterialData.PackagePtr.Get())
136     Записывает в DynamicMaterialData.PackagePtr значение nullptr
140 Объявляет — TArray<UPackage*> PackagesToUnloadArray;
141 Перебор — for (UPackage* Package : PackagesToUnloadSet)
143   Вызывает PackagesToUnloadArray.Add(Package)
146 Объявляет — FText OutErrorMessage;
149 Вызывает UPackageTools::UnloadPackages(PackagesToUnloadArray, OutErrorMessage, true /*bUnloadDirtyPackages*/)
151 Если (!OutErrorMessage.IsEmpty())
153   Вызывает UE_LOGF(LogShaders, Error, "UPackageTools::UnloadPackages: %ls", *OutErrorMessage.ToString())
```

<a id="sym-1122909"></a>

## UE::Cook::ExtractMaterialPath

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.cpp, строка 157 · function

```
bool UE::Cook::ExtractMaterialPath(FSoftObjectPath & MaterialPath,FSoftObjectPath & ActorPath,const FString & MaterialKey)
```

AST · строки 157–196

```
159 Объявляет — FString MaterialPathString;
160 Объявляет — FString ActorPathString;
161 Объявляет — int32 ActorSeparatorIndex = MaterialKey.Find(":::");
162 Если (ActorSeparatorIndex != INDEX_NONE)
164   Записывает в MaterialPathString значение MaterialKey.Left(ActorSeparatorIndex)
165   Записывает в ActorPathString значение MaterialKey.Right(MaterialKey.Len() - ActorSeparatorIndex - 3)
167 Иначе
169   Записывает в MaterialPathString значение MaterialKey
172 Объявляет — bool bValidActorPath = false;
173 Если (!ActorPathString.IsEmpty())
175   Если (!FWorldPartitionHelpers::ConvertRuntimePathToEditorPath(ActorPathString, ActorPath))
177     Вызывает ActorPathString.ReplaceInline(TEXT("/_Generated_/"), TEXT("/"))
178     Записывает в ActorPath значение ActorPathString
180   Иначе
182     Записывает в bValidActorPath значение true
186 Если (!FWorldPartitionHelpers::ConvertRuntimePathToEditorPath(MaterialPathString, MaterialPath))
188   Вызывает MaterialPathString.ReplaceInline(TEXT("/_Generated_/"), TEXT("/"))
189   Записывает в MaterialPath значение MaterialPathString
190   Если (!bValidActorPath)
192     Возвращает false
195 Возвращает true
```

<a id="sym-1122910"></a>

## UE::Cook::FODSCClientData::FindMaterial

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.cpp, строка 198 · function

```
UMaterialInterface * UE::Cook::FODSCClientData::FindMaterial(const FString & InMaterialKey)
```

AST с фрагментами · строки 198–246

```
200 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("FODSCClientData_FindMaterial %s"), *InMaterialKey))
202 Вызывает UE_CALL_ONCE([](){ SetupClassExclusionList(); })
205 Объявляет — TArray<FCoreRedirect> CoreRedirectExcludedPackages;
206 Объявляет — FName InvalidPath(TEXT("/ODSC/Invalid/Path"));
208 Вызывает CoreRedirectExcludedPackages.Reserve(ExcludedPackageNames.Num())
209 Перебор — for (FName ExcludedPackage : ExcludedPackageNames)
211   Вызывает CoreRedirectExcludedPackages.Add(FCoreRedirect(ECoreRedirectFlags::Type_Package, ExcludedPackage.ToString(), InvalidPath.ToString()))
215 Вызывает FCoreRedirects::AddRedirectList(CoreRedirectExcludedPackages, InvalidPath.ToString())
217 Операция — ON_SCOPE_EXIT { FCoreRedirects::RemoveRedirectList(CoreRedirectExcludedPackages, InvalidPath.ToString()); }
222 Объявляет — FSoftObjectPath MaterialPath;
223 Объявляет — FSoftObjectPath ActorPath;
224 Объявляет — bool bIsWorldPartitionPath = ExtractMaterialPath(MaterialPath, ActorPath, InMaterialKey);
226 Объявляет — UMaterialInterface* MaterialInterface = nullptr;
228 Если (bIsWorldPartitionPath)
230   Записывает в MaterialInterface значение TryFindWorldPartitionMaterial(MaterialPath, ActorPath)
231   Если (MaterialInterface)
233     Возвращает MaterialInterface
237 Записывает в MaterialInterface значение FindObject<UMaterialInterface>(nullptr, *MaterialPath.ToString())
238 Если (MaterialInterface)
240   Возвращает MaterialInterface
243 Записывает в MaterialInterface значение LoadObject<UMaterialInterface>(nullptr, *MaterialPath.ToString())
245 Возвращает MaterialInterface
```

<a id="sym-1122911"></a>

## UE::Cook::FODSCClientData::FindMaterial::__anond46fc0830102

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.cpp, строка 202 · function

```
UE::Cook::FODSCClientData::FindMaterial::__anond46fc0830102()
```

Лямбда AST · строки 202–202

```
202 Захват лямбды — []
202 Вызывает SetupClassExclusionList()
```

<a id="sym-1122912"></a>

## UE::Cook::GetWorldPartitionActorPath

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.cpp, строка 248 · function

```
FSoftObjectPath UE::Cook::GetWorldPartitionActorPath(const FSoftObjectPath & InMaterialSoftPath)
```

AST · строки 248–261

```
250 Объявляет — FString PathToProxy = InMaterialSoftPath.ToString();
252 Объявляет — FString LandscapeMaterialInstanceConstantClassName = ULandscapeMaterialInstanceConstant::StaticClass()->GetFName().ToString();
253 Объявляет — int32 SubObjectNameChopIndex = PathToProxy.Find(FString(".") + LandscapeMaterialInstanceConstantClassName, ESearchCase::IgnoreCase, ESearchDir::FromEnd);
254 Если (SubObjectNameChopIndex != INDEX_NONE)
256   Вызывает PathToProxy.LeftChopInline(PathToProxy.Len() - SubObjectNameChopIndex)
257   Возвращает FSoftObjectPath(PathToProxy)
260 Возвращает FSoftObjectPath()
```

<a id="sym-1122913"></a>

## UE::Cook::FODSCClientDataAccess::TryFindInContentBundle

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.cpp, строка 263 · function

```
FODSCClientData::FWorldPartitionAssets * UE::Cook::FODSCClientDataAccess::TryFindInContentBundle(FSoftObjectPath & AssetSoftPath)
```

AST · строки 263–287

```
265 Объявляет — TStringBuilder<256> ActualMountPointPackageName;
266 Объявляет — TStringBuilder<256> ActualMountPointFilePath;
267 Объявляет — TStringBuilder<256> ActualRelPath;
269 Вызывает FPackageName::TryGetMountPointForPath(AssetSoftPath.ToString(), ActualMountPointPackageName, ActualMountPointFilePath, ActualRelPath)
271 Объявляет — FString ActualRelPathString(ActualRelPath);
273 Объявляет — FODSCClientData::FWorldPartitionAssets* DynamicMaterialData = nullptr;
275 Если (ActualRelPathString.StartsWith(TEXT("CB/")))
277   Объявляет — FString ActualRelPathStringCopy(TEXT("/Game"));
278   Обновляет ActualRelPathStringCopy операцией += с ActualRelPathString.Right(ActualRelPathString.Len() - 2)
279   Записывает в DynamicMaterialData значение FODSCClientData::WorldPartitionAssets.Find(ActualRelPathStringCopy)
280   Если (DynamicMaterialData)
282     Вызывает AssetSoftPath.SetPath(ActualRelPathStringCopy)
286 Возвращает DynamicMaterialData
```

<a id="sym-1122914"></a>

## UE::Cook::FODSCClientData::TryFindWorldPartitionMaterial

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.cpp, строка 290 · function

```
UMaterialInterface * UE::Cook::FODSCClientData::TryFindWorldPartitionMaterial(const FSoftObjectPath & InMaterialSoftPath,const FSoftObjectPath & InActorSoftPath)
```

AST · строки 290–363

```
292 Объявляет — FSoftObjectPath ActorSoftPath(InActorSoftPath);
293 Объявляет — FSoftObjectPath MaterialSoftPath(InMaterialSoftPath);
295 Вызывает ScanWorldPartitionAssets(MaterialSoftPath.GetAssetPath().GetPackageName().ToString())
296 Вызывает ScanWorldPartitionAssets(ActorSoftPath.GetAssetPath().GetPackageName().ToString())
298 Объявляет — FWorldPartitionAssets* DynamicMaterialData = WorldPartitionAssets.Find(*MaterialSoftPath.ToString());
300 Если (DynamicMaterialData == nullptr && !ActorSoftPath.IsValid())
302   Записывает в ActorSoftPath значение GetWorldPartitionActorPath(MaterialSoftPath)
305 Если (DynamicMaterialData == nullptr && ActorSoftPath.IsValid())
307   Записывает в DynamicMaterialData значение WorldPartitionAssets.Find(ActorSoftPath.ToString())
310 Если (DynamicMaterialData == nullptr && MaterialSoftPath.IsValid())
312   Записывает в DynamicMaterialData значение FODSCClientDataAccess::TryFindInContentBundle(MaterialSoftPath)
315 Если (DynamicMaterialData == nullptr && ActorSoftPath.IsValid())
317   Записывает в DynamicMaterialData значение FODSCClientDataAccess::TryFindInContentBundle(ActorSoftPath)
320 Если (DynamicMaterialData == nullptr)
322   Возвращает nullptr
325 Если (!DynamicMaterialData->PackagePtr)
327   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("FODSCClientData_LoadPackage %s"), *DynamicMaterialData->PackageName))
328   Записывает в DynamicMaterialData->PackagePtr значение TStrongObjectPtr<UPackage>(LoadPackage(nullptr, *DynamicMaterialData->PackageName, LOAD_None))
331 Объявляет — TArray<FString> MaterialPathsToTry;
332 Вызывает MaterialPathsToTry.Add(MaterialSoftPath.ToString())
336 Объявляет — FTopLevelAssetPath MaterialTopPath;
337 Вызывает MaterialTopPath.TrySetPath(FName(DynamicMaterialData->PackageName), MaterialSoftPath.GetAssetPath().GetAssetName())
338 Объявляет — FSoftObjectPath MaterialSoftPathCopy(MaterialTopPath, MaterialSoftPath.GetSubPathString());
339 Вызывает MaterialPathsToTry.Add(MaterialSoftPathCopy.ToString())
342 Объявляет — UMaterialInterface* MaterialInterface = nullptr;
343 Перебор — for (const FString& MaterialPathToTry : MaterialPathsToTry)
345   Записывает в MaterialInterface значение FindObject<UMaterialInterface>(nullptr, *MaterialPathToTry)
346   Если (MaterialInterface)
348     Возвращает MaterialInterface
352 Перебор — for (const FString& MaterialPathToTry : MaterialPathsToTry)
354   Записывает в MaterialInterface значение LoadObject<UMaterialInterface>(nullptr, *MaterialPathToTry)
355   Если (MaterialInterface)
357     Возвращает MaterialInterface
361 Возвращает MaterialInterface
```

<a id="sym-1122915"></a>

## UE::Cook::FODSCClientData::ScanWorldPartitionAssets

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.cpp, строка 365 · function

```
void UE::Cook::FODSCClientData::ScanWorldPartitionAssets(const FString & InAssetPath)
```

AST · строки 365–435

```
367 Если (InAssetPath.IsEmpty())
369   Завершает вызов без значения
372 Объявляет — bool bAlreadySeenPath;
373 Вызывает ScannedWorldPartitionPaths.FindOrAdd(InAssetPath, &bAlreadySeenPath)
374 Если (bAlreadySeenPath)
376   Завершает вызов без значения
379 Объявляет — FString AssetPath = InAssetPath;
381 Объявляет — TArray<FString> PathsToScan;
382 Вызывает PathsToScan.Add(AssetPath)
383 Вызывает PathsToScan.Append(ULevel::GetExternalObjectsPaths(AssetPath))
386 Объявляет — TStringBuilder<256> ActualMountPointPackageName;
387 Объявляет — TStringBuilder<256> ActualMountPointFilePath;
388 Объявляет — TStringBuilder<256> ActualRelPath;
390 Вызывает FPackageName::TryGetMountPointForPath(InAssetPath, ActualMountPointPackageName, ActualMountPointFilePath, ActualRelPath)
393 Объявляет — FString ActualMountPointPackageNameString(ActualMountPointPackageName);
394 Если (!ActualMountPointPackageNameString.StartsWith(TEXT("/Game/")))
396   Объявляет — FString ActualRelPathStr(ActualRelPath);
397   Если (ActualRelPathStr.StartsWith(TEXT("CB/")))
399     Вызывает PathsToScan.Add(ActualMountPointPackageNameString + FPackagePath::GetExternalActorsFolderName() + TEXT("/ContentBundle/"))
400     Вызывает PathsToScan.Add(ActualMountPointPackageNameString + FPackagePath::GetExternalObjectsFolderName() + TEXT("/ContentBundle/"))
407 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
409 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FODSCClientData_ScanSynchronous)
410 Вызывает AssetRegistry.ScanSynchronous(PathsToScan, TArray<FString>(), UE::AssetRegistry::EScanFlags::IgnoreInvalidPathWarning)
413 Объявляет — FARFilter Filter;
414 Записывает в Filter.bRecursivePaths значение true
415 Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
416 Перебор — for (FString& PackagePath : PathsToScan)
418   Вызывает Filter.PackagePaths.Add(*PackagePath)
421 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GetAssets)
422 Объявляет — TArray<FAssetData> Assets;
423 Вызывает AssetRegistry.GetAssets(Filter, Assets)
425 Перебор — for (FAssetData& AssetData : Assets)
427   Объявляет — FWorldPartitionAssets DynamicMaterialData{};
428   Записывает в DynamicMaterialData.PackageName значение AssetData.PackageName.ToString()
429   Вызывает WorldPartitionAssets.Add(AssetData.GetSoftObjectPath().ToString(), DynamicMaterialData)
```

<a id="sym-1122916"></a>

## UE::Cook::DetectIsUAssetByNames

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.cpp, строка 437 · function

```
bool UE::Cook::DetectIsUAssetByNames(FStringView PackageName,FStringView ObjectPathName)
```

AST · строки 437–448

```
439 Объявляет — FStringView PackageBaseName;
442 Объявляет — int32 IndexOfLastSlash = INDEX_NONE;
443 Вызывает PackageName.FindLastChar(TEXT('/'), IndexOfLastSlash)
444 Записывает в PackageBaseName значение PackageName.Mid(IndexOfLastSlash + 1)
447 Возвращает PackageBaseName.Equals(ObjectPathName, ESearchCase::IgnoreCase)
```

<a id="sym-1122917"></a>

## UE::Cook::AddUClassPackagesToExclusionList

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.cpp, строка 450 · function

```
void UE::Cook::AddUClassPackagesToExclusionList(TSet<FName> & ExcludedPackageNames,const FString & ClassName)
```

AST · строки 450–477

```
452 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
453 Объявляет — FARFilter Filter;
454 Записывает в Filter.bRecursiveClasses значение true
455 Вызывает Filter.ClassPaths.Add(FTopLevelAssetPath(ClassName))
456 Объявляет — TSet<FTopLevelAssetPath> DerivedClassNames;
457 Вызывает AssetRegistry.GetDerivedClassNames(Filter.ClassPaths, {}, DerivedClassNames)
460 Перебор — for (FTopLevelAssetPath& DerivedClassName : DerivedClassNames)
462   Объявляет — FString ObjectName = DerivedClassName.GetAssetName().ToString();
464   Вызывает ObjectName.RemoveFromEnd(TEXT("_C"))
466   Объявляет — bool bIsUAsset = DetectIsUAssetByNames(DerivedClassName.GetPackageName().ToString(), ObjectName);
467   Если (!bIsUAsset)
469     Переходит к следующей итерации — continue;
472   Вызывает UE_LOGF(LogShaders, Display, "FODSCClientData excluding package '%ls' because '%ls' is a uasset inheriting from %ls", *DerivedClassName.GetPackageName().ToString(), *DerivedClassName.ToString(), *ClassName)
475   Вызывает ExcludedPackageNames.Add(FName(DerivedClassName.GetPackageName().ToString()))
```

<a id="sym-1122918"></a>

## UE::Cook::FODSCClientData::SetupClassExclusionList

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.cpp, строка 479 · function

```
void UE::Cook::FODSCClientData::SetupClassExclusionList()
```

AST · строки 479–488

```
481 Объявляет — TArray<FString> ClassNames;
483 Вызывает GODSCExludedClasses.ParseIntoArray(ClassNames, TEXT("|"))
484 Перебор — for (FString& ClassName : ClassNames)
486   Вызывает AddUClassPackagesToExclusionList(ExcludedPackageNames, ClassName)
```

<a id="sym-1122919"></a>

## UE::Cook::FODSCClientData::OnClientConnected

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.h, строка 17 · prototype

```
void UE::Cook::FODSCClientData::OnClientConnected(const void * ConnectionPtr)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122903)

<a id="sym-1122920"></a>

## UE::Cook::FODSCClientData::OnClientDisconnected

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.h, строка 18 · prototype

```
void UE::Cook::FODSCClientData::OnClientDisconnected(const void * ConnectionPtr)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122904)

<a id="sym-1122921"></a>

## UE::Cook::FODSCClientData::KeepClientPersistentData

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.h, строка 19 · prototype

```
void UE::Cook::FODSCClientData::KeepClientPersistentData(const void * ConnectionPtr,const TArray<TStrongObjectPtr<UMaterialInterface>> & LoadedMaterialsToRecompile)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122907)

<a id="sym-1122922"></a>

## UE::Cook::FODSCClientData::FlushClientPersistentData

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.h, строка 20 · prototype

```
void UE::Cook::FODSCClientData::FlushClientPersistentData(const void * ConnectionPtr)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122906)

<a id="sym-1122923"></a>

## UE::Cook::FODSCClientData::FindMaterial

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.h, строка 22 · prototype

```
UMaterialInterface * UE::Cook::FODSCClientData::FindMaterial(const FString & MaterialKey)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122910)

<a id="sym-1122924"></a>

## UE::Cook::FODSCClientData::TryFindWorldPartitionMaterial

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.h, строка 27 · prototype

```
UMaterialInterface * UE::Cook::FODSCClientData::TryFindWorldPartitionMaterial(const FSoftObjectPath & MaterialSoftPath,const FSoftObjectPath & ActorSoftPath)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122914)

<a id="sym-1122925"></a>

## UE::Cook::FODSCClientData::ScanWorldPartitionAssets

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.h, строка 29 · prototype

```
void UE::Cook::FODSCClientData::ScanWorldPartitionAssets(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122915)

<a id="sym-1122926"></a>

## UE::Cook::FODSCClientData::SetupClassExclusionList

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.h, строка 30 · prototype

```
void UE::Cook::FODSCClientData::SetupClassExclusionList()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122918)

<a id="sym-1122927"></a>

## UE::Cook::FODSCClientData::CleanupWorldPartitionAssets

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.h, строка 32 · prototype

```
void UE::Cook::FODSCClientData::CleanupWorldPartitionAssets()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122908)

<a id="sym-1122928"></a>

## UE::Cook::FODSCClientData::PurgeMaterialShaderMaps

Source/Editor/UnrealEd/Private/Cooker/OnDemandShaderCompilation.h, строка 49 · prototype

```
void UE::Cook::FODSCClientData::PurgeMaterialShaderMaps(int32 Lifetime,int32 NumMapsToDelete,FODSCClientPersistentData::Value & MaterialShaderMapsKeptAlive)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122905)

<a id="sym-1122929"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPackageBuildDependencyTracker,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1122930"></a>

## FPackageBuildDependencyTracker::Disable

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.cpp, строка 27 · function

```
void FPackageBuildDependencyTracker::Disable()
```

AST · строки 27–37

```
29 Если (bEnabled)
31   Вызывает UE::CoreUObject::RemoveObjectHandleReadCallback(ObjectHandleReadHandle)
32   Записывает в ObjectHandleReadHandle значение UE::CoreUObject::FObjectHandleTrackingCallbackId {}
33   Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().RemoveAll(this)
35   Записывает в bEnabled значение false
```

<a id="sym-1122931"></a>

## FPackageBuildDependencyTracker::IsEnabled

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.cpp, строка 39 · function

```
bool FPackageBuildDependencyTracker::IsEnabled() const
```

AST · строки 39–42

```
41 Возвращает bEnabled
```

<a id="sym-1122932"></a>

## FPackageBuildDependencyTracker::DumpStats

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.cpp, строка 44 · function

```
void FPackageBuildDependencyTracker::DumpStats() const
```

AST · строки 44–77

```
46 Если (!IsEnabled())
48   Завершает вызов без значения
51 Объявляет — UE::TUniqueLock RecordsScopeLock(RecordsLock);
52 Объявляет — uint64 ReferencingPackageCount = 0;
53 Объявляет — uint64 ReferenceCount = 0;
54 Перебор — for (const TPair<FName, TMap<FBuildDependencyAccessData, FResultProjectionList>>& PackageAccessRecord : Records)
56   Операция — ++ReferencingPackageCount
57   Перебор — for (const TPair<FBuildDependencyAccessData, FResultProjectionList>& AccessedData : PackageAccessRecord.Value)
59     Операция — ++ReferenceCount
62 Вызывает UE_LOGF(LogPackageBuildDependencyTracker, Display, "Package Accesses (%llu referencing packages with a total of %llu unique accesses)", ReferencingPackageCount, ReferenceCount)
64 Объявляет — constexpr bool bDetailedDump = false;
65 Если (bDetailedDump)
67   Вызывает UE_LOGF(LogPackageBuildDependencyTracker, Display, "=========================================================================")
68   Перебор — for (const TPair<FName, TMap<FBuildDependencyAccessData, FResultProjectionList>>& PackageAccessRecord : Records)
70     Вызывает UE_LOGF(LogPackageBuildDependencyTracker, Display, "%ls:", *PackageAccessRecord.Key.ToString())
71     Перебор — for (const TPair<FBuildDependencyAccessData, FResultProjectionList>& AccessedData : PackageAccessRecord.Value)
73       Вызывает UE_LOGF(LogPackageBuildDependencyTracker, Display, "    %ls", *AccessedData.Key.ReferencedPackage.ToString())
```

<a id="sym-1122933"></a>

## FPackageBuildDependencyTracker::GetAccessDatas

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.cpp, строка 79 · function

```
TArray<TPair<FBuildDependencyAccessData,FResultProjectionList>> FPackageBuildDependencyTracker::GetAccessDatas(FName ReferencerPackage) const
```

AST · строки 79–88

```
81 Объявляет — UE::TUniqueLock RecordsScopeLock(Singleton.RecordsLock);
82 Объявляет — const TMap<FBuildDependencyAccessData, FResultProjectionList>* ReferencerMap = Records.Find(ReferencerPackage);
83 Если (!ReferencerMap)
85   Возвращает TArray<TPair<FBuildDependencyAccessData, FResultProjectionList>>()
87 Возвращает ReferencerMap->Array()
```

<a id="sym-1122934"></a>

## FPackageBuildDependencyTracker::FPackageBuildDependencyTracker

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.cpp, строка 90 · function

```
FPackageBuildDependencyTracker::FPackageBuildDependencyTracker()
```

AST · строки 90–96

```
92 Записывает в ObjectHandleReadHandle значение UE::CoreUObject::AddObjectHandleReadCallback(StaticOnObjectHandleRead)
93 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().AddRaw(this, &FPackageBuildDependencyTracker::PostGarbageCollect)
95 Записывает в bEnabled значение true
```

<a id="sym-1122935"></a>

## FPackageBuildDependencyTracker::~FPackageBuildDependencyTracker

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.cpp, строка 98 · function

```
FPackageBuildDependencyTracker::~FPackageBuildDependencyTracker()
```

Передаёт управление Disable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает Disable()
```

<a id="sym-1122936"></a>

## ShouldSkipDependency

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.cpp, строка 103 · function

```
bool ShouldSkipDependency(const UObject * Object)
```

AST · строки 103–128

```
105 Если (!Object)
107   Возвращает true
109 Если (!GUObjectArray.IsValidIndex(Object))
111   Возвращает true
113 Если (!Object->HasAnyFlags(RF_Public))
115   Возвращает true
117 Если (Object->GetClass() == UClass::StaticClass())
119   Возвращает true
123 Если (Object->IsNative())
125   Возвращает true
127 Возвращает false
```

<a id="sym-1122937"></a>

## FPackageBuildDependencyTracker::StaticOnObjectHandleRead

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.cpp, строка 132 · function

```
void FPackageBuildDependencyTracker::StaticOnObjectHandleRead(const TArrayView<const UObject * const> & Objects)
```

AST · строки 132–224

```
134 Объявляет — const int32 Count = Objects.Num();
135 Если (Count == 0 || (Count == 1 && ShouldSkipDependency(Objects[0])))
137   Завершает вызов без значения
140 Объявляет — PackageAccessTracking_Private::FTrackedData* AccumulatedScopeData = PackageAccessTracking_Private::FPackageAccessRefScope::GetCurrentThreadAccumulatedData();
141 Если (!AccumulatedScopeData)
143   Завершает вызов без значения
146 Объявляет — FName Referencer = AccumulatedScopeData->PackageName;
147 Объявляет — FName CookResultProjection = AccumulatedScopeData->CookResultProjection;
148 Если (AccumulatedScopeData->BuildOpName.IsNone() | CookResultProjection == UE::Cook::ResultProjection::None // -V792 | Referencer.IsNone() // -V792 | Referencer == NAME_EngineTransient)
153   Завершает вызов без значения
156 Перебор — for (const UObject* ReadObject : Objects)
159   Если (Count > 1 && ShouldSkipDependency(ReadObject))
161     Переходит к следующей итерации — continue;
164   Объявляет — UPackage* ReferencedPackage = ReadObject->GetOutermost();
165   Объявляет — FName Referenced = ReferencedPackage->GetFName();
166   Если ((Referencer == Referenced) || ReferencedPackage->HasAnyPackageFlags(PKG_CompiledIn) || Referenced == NAME_EngineTransient)
169     Переходит к следующей итерации — continue;
172   Если (AccumulatedScopeData->OpName == PackageAccessTrackingOps::NAME_NoAccessExpected)
174     Вызывает UE_LOGF(LogPackageBuildDependencyTracker, Warning, "Object %ls is referencing object %ls inside of a NAME_NoAccessExpected scope. Programmer should narrow the scope or debug the reference.", *Referencer.ToString(), *Referenced.ToString())
178   Вызывает LLM_SCOPE_BYNAME("PackageBuildDependencyTracker")
180   Объявляет — FBuildDependencyAccessData AccessData{ Referenced, AccumulatedScopeData->TargetPlatform };
181   Объявляет — UE::TUniqueLock RecordsScopeLock(Singleton.RecordsLock);
183   Объявляет — bool bNeedsAdd = true;
184   Если (Referencer == Singleton.LastReferencer)
186     Если (AccessData == Singleton.LastAccessData)
188       Если (CookResultProjection == UE::Cook::ResultProjection::All && Singleton.LastCookResultProjection == UE::Cook::ResultProjection::All)
191         Записывает в bNeedsAdd значение false
193       Иначе
195         Записывает в Singleton.LastCookResultProjection значение CookResultProjection
198     Иначе
200       Записывает в Singleton.LastCookResultProjection значение CookResultProjection
201       Записывает в Singleton.LastAccessData значение AccessData
204   Иначе
206     Записывает в Singleton.LastCookResultProjection значение CookResultProjection
207     Записывает в Singleton.LastAccessData значение AccessData
208     Записывает в Singleton.LastReferencer значение Referencer
209     Записывает в Singleton.LastReferencerMap значение &Singleton.Records.FindOrAdd(Referencer)
211   Если (bNeedsAdd)
213     Если (CookResultProjection == UE::Cook::ResultProjection::All)
215       Вызывает Singleton.LastReferencerMap->FindOrAdd(AccessData).AddProjectionAll()
217     Иначе
219       Вызывает Singleton.LastReferencerMap->FindOrAdd(AccessData).AddProjection(CookResultProjection, ReadObject->GetClass()->GetClassPathName())
```

<a id="sym-1122938"></a>

## FPackageBuildDependencyTracker::PostGarbageCollect

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.cpp, строка 226 · function

```
void FPackageBuildDependencyTracker::PostGarbageCollect()
```

AST · строки 226–247

```
234 Объявляет — UE::TUniqueLock RecordsScopeLock(Singleton.RecordsLock);
235 Цикл — for (TMap<FName, TMap<FBuildDependencyAccessData, FResultProjectionList>>::TIterator Iter(Records); Iter; ++Iter)
237   Объявляет — FName PackageName = Iter.Key();
238   Если (!FindPackage(nullptr, *WriteToString<256>(PackageName)))
240     Вызывает Iter.RemoveCurrent()
243 Записывает в Singleton.LastReferencer значение NAME_None
244 Записывает в Singleton.LastReferencerMap значение nullptr
245 Записывает в Singleton.LastAccessData значение FBuildDependencyAccessData{ NAME_None, nullptr }
246 Записывает в Singleton.LastCookResultProjection значение NAME_None
```

<a id="sym-1122939"></a>

## FResultProjectionList::AddProjectionAll

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.cpp, строка 249 · function

```
void FResultProjectionList::AddProjectionAll(bool * bOutExists)
```

AST · строки 249–266

```
251 Если (bHasAll)
253   Если (bOutExists)
255     Записывает в *bOutExists значение true
257   Завершает вызов без значения
259 Записывает в bHasAll значение true
260 Вызывает Classes.Empty()
261 Вызывает ResultProjections.Empty()
262 Если (bOutExists)
264   Записывает в *bOutExists значение false
```

<a id="sym-1122940"></a>

## FResultProjectionList::AddProjection

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.cpp, строка 268 · function

```
void FResultProjectionList::AddProjection(FName CookResultProjection,FTopLevelAssetPath ClassPath,bool * bOutExists)
```

AST · строки 268–291

```
270 Если (bHasAll)
272   Если (bOutExists)
274     Записывает в *bOutExists значение true
276   Завершает вызов без значения
279 Если (CookResultProjection == UE::Cook::ResultProjection::PackageAndClass)
281   Вызывает Classes.Add(ClassPath, bOutExists)
282   Вызывает ResultProjections.Add(CookResultProjection)
284 Иначе
287   Вызывает check(CookResultProjection != UE::Cook::ResultProjection::None)
288   Вызывает check(CookResultProjection != UE::Cook::ResultProjection::All)
289   Вызывает ResultProjections.Add(CookResultProjection, bOutExists)
```

<a id="sym-1122941"></a>

## DumpBuildDependencyTrackerStats

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.cpp, строка 295 · function

```
void DumpBuildDependencyTrackerStats()
```

AST · строки 295–303

```
297 Ветка препроцессора — #if UE_WITH_PACKAGE_ACCESS_TRACKING
298   Вызывает FPackageBuildDependencyTracker::Get().DumpStats()
300 Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING && UE_WITH_OBJECT_HANDLE_TRACKING
301   Вызывает UE::ConfigAccessTracking::FCookConfigAccessTracker::Get().DumpStats()
```

<a id="sym-1122942"></a>

## GetTypeHash

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.h, строка 20 · function

```
uint32 GetTypeHash(const FBuildDependencyAccessData & Data)
```

AST · строки 20–23

```
22 Возвращает HashCombine(GetTypeHash(Data.ReferencedPackage), GetTypeHash(Data.TargetPlatform))
```

<a id="sym-1122943"></a>

## FBuildDependencyAccessData::operator ==

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.h, строка 24 · function

```
bool FBuildDependencyAccessData::operator ==(const FBuildDependencyAccessData & Other) const
```

AST · строки 24–27

```
26 Возвращает ReferencedPackage == Other.ReferencedPackage && TargetPlatform == Other.TargetPlatform
```

<a id="sym-1122944"></a>

## FBuildDependencyAccessData::operator !=

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.h, строка 28 · function

```
bool FBuildDependencyAccessData::operator !=(const FBuildDependencyAccessData & Other) const
```

AST · строки 28–31

```
30 Возвращает !(*this == Other)
```

<a id="sym-1122945"></a>

## FResultProjectionList::AddProjectionAll

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.h, строка 40 · prototype

```
void FResultProjectionList::AddProjectionAll(bool * bOutExists=nullptr)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122939)

<a id="sym-1122946"></a>

## FResultProjectionList::AddProjection

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.h, строка 41 · prototype

```
void FResultProjectionList::AddProjection(FName CookResultProjection,FTopLevelAssetPath ClassPath,bool * bOutExists=nullptr)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122940)

<a id="sym-1122947"></a>

## FPackageBuildDependencyTracker::Get

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.h, строка 47 · function

```
FPackageBuildDependencyTracker & FPackageBuildDependencyTracker::Get()
```

Границы Ctags · строки 47–47

```
47 Возвращает Singleton
```

<a id="sym-1122948"></a>

## FPackageBuildDependencyTracker::Disable

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.h, строка 49 · prototype

```
void FPackageBuildDependencyTracker::Disable()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122930)

<a id="sym-1122949"></a>

## FPackageBuildDependencyTracker::IsEnabled

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.h, строка 50 · prototype

```
bool FPackageBuildDependencyTracker::IsEnabled() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122931)

<a id="sym-1122950"></a>

## FPackageBuildDependencyTracker::DumpStats

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.h, строка 51 · prototype

```
void FPackageBuildDependencyTracker::DumpStats() const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122932)

<a id="sym-1122951"></a>

## FPackageBuildDependencyTracker::GetAccessDatas

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.h, строка 52 · prototype

```
TArray<TPair<FBuildDependencyAccessData,FResultProjectionList>> FPackageBuildDependencyTracker::GetAccessDatas(FName ReferencerPackage) const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122933)

<a id="sym-1122952"></a>

## FPackageBuildDependencyTracker::FPackageBuildDependencyTracker

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.h, строка 55 · prototype

```
FPackageBuildDependencyTracker::FPackageBuildDependencyTracker()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122934)

<a id="sym-1122953"></a>

## FPackageBuildDependencyTracker::~FPackageBuildDependencyTracker

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.h, строка 56 · prototype

```
FPackageBuildDependencyTracker::~FPackageBuildDependencyTracker()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122935)

<a id="sym-1122954"></a>

## FPackageBuildDependencyTracker::PostGarbageCollect

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.h, строка 57 · prototype

```
void FPackageBuildDependencyTracker::PostGarbageCollect()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122938)

<a id="sym-1122955"></a>

## FPackageBuildDependencyTracker::StaticOnObjectHandleRead

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.h, строка 60 · prototype

```
void FPackageBuildDependencyTracker::StaticOnObjectHandleRead(const TArrayView<const UObject * const> & Objects)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122937)

Комментарий исходника

```
Track object reference reads
```

<a id="sym-1122956"></a>

## DumpBuildDependencyTrackerStats

Source/Editor/UnrealEd/Private/Cooker/PackageBuildDependencyTracker.h, строка 79 · prototype

```
void DumpBuildDependencyTrackerStats()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122941)

<a id="sym-1122957"></a>

## UE::Cook::FPackageRemoteResult::FPlatformResult::ReleaseMessages

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.cpp, строка 11 · function

```
TArray<UE::CompactBinaryTCP::FMarshalledMessage> UE::Cook::FPackageRemoteResult::FPlatformResult::ReleaseMessages()
```

Границы Ctags · строки 11–16

```
13 Объявляет — TArray<UE::CompactBinaryTCP::FMarshalledMessage> Result = MoveTemp(Messages);
14 Вызывает Messages.Empty()
15 Возвращает Result
```

<a id="sym-1122958"></a>

## UE::Cook::FPackageRemoteResult::ReleaseMessages

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.cpp, строка 18 · function

```
TArray<UE::CompactBinaryTCP::FMarshalledMessage> UE::Cook::FPackageRemoteResult::ReleaseMessages()
```

AST · строки 18–23

```
20 Объявляет — TArray<UE::CompactBinaryTCP::FMarshalledMessage> Result = MoveTemp(Messages);
21 Вызывает Messages.Empty()
22 Возвращает Result
```

<a id="sym-1122959"></a>

## UE::Cook::FPackageRemoteResult::AddPackageMessage

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.cpp, строка 25 · function

```
void UE::Cook::FPackageRemoteResult::AddPackageMessage(const FGuid & MessageType,FCbObject && Object)
```

AST · строки 25–28

```
27 Вызывает Messages.Add(UE::CompactBinaryTCP::FMarshalledMessage{ MessageType, MoveTemp(Object) })
```

<a id="sym-1122960"></a>

## UE::Cook::FPackageRemoteResult::AddAsyncPackageMessage

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.cpp, строка 30 · function

```
void UE::Cook::FPackageRemoteResult::AddAsyncPackageMessage(const FGuid & MessageType,TFuture<FCbObject> && ObjectFuture)
```

AST · строки 30–35

```
32 Объявляет — FAsyncMessage& AsyncMessage = AsyncMessages.Emplace_GetRef();
33 Записывает в AsyncMessage.MessageType значение MessageType
34 Записывает в AsyncMessage.Future значение MoveTemp(ObjectFuture)
```

<a id="sym-1122961"></a>

## UE::Cook::FPackageRemoteResult::AddPlatformMessage

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.cpp, строка 37 · function

```
void UE::Cook::FPackageRemoteResult::AddPlatformMessage(const ITargetPlatform * TargetPlatform,const FGuid & MessageType,FCbObject && Object)
```

AST · строки 37–46

```
40 Вызывает check(TargetPlatform != nullptr)
41 Объявляет — FPlatformResult* Result = Platforms.FindByPredicate([TargetPlatform](const FPlatformResult& Result) { return Result.Platform == TargetPlatform; } );
44 Вызывает check(Result)
45 Вызывает Result->Messages.Add(UE::CompactBinaryTCP::FMarshalledMessage{ MessageType, MoveTemp(Object) })
```

<a id="sym-1122962"></a>

## UE::Cook::FPackageRemoteResult::AddPlatformMessage::__anon09ac4a0a0102

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.cpp, строка 42 · function

```
UE::Cook::FPackageRemoteResult::AddPlatformMessage::__anon09ac4a0a0102(const FPlatformResult& Result)
```

Лямбда AST · строки 42–42

```
41 Захват лямбды — [TargetPlatform]
42 Возвращает Result.Platform == TargetPlatform
```

<a id="sym-1122963"></a>

## UE::Cook::FPackageRemoteResult::AddAsyncPlatformMessage

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.cpp, строка 48 · function

```
void UE::Cook::FPackageRemoteResult::AddAsyncPlatformMessage(const ITargetPlatform * TargetPlatform,const FGuid & MessageType,TFuture<FCbObject> && ObjectFuture)
```

AST · строки 48–56

```
51 Вызывает check(TargetPlatform != nullptr)
52 Объявляет — FAsyncMessage& AsyncMessage = AsyncMessages.Emplace_GetRef();
53 Записывает в AsyncMessage.MessageType значение MessageType
54 Записывает в AsyncMessage.Future значение MoveTemp(ObjectFuture)
55 Записывает в AsyncMessage.TargetPlatform значение TargetPlatform
```

<a id="sym-1122964"></a>

## UE::Cook::FPackageRemoteResult::IsComplete

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.cpp, строка 58 · function

```
bool UE::Cook::FPackageRemoteResult::IsComplete()
```

AST · строки 58–63

```
60 Вызывает FinalizeAsyncMessages()
61 Объявляет — FScopeLock AsyncWorkScopeLock(&AsyncSupport->AsyncWorkLock);
62 Возвращает bAsyncMessagesComplete
```

<a id="sym-1122965"></a>

## UE::Cook::FPackageRemoteResult::GetCompletionFuture

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.cpp, строка 65 · function

```
TFuture<int> UE::Cook::FPackageRemoteResult::GetCompletionFuture()
```

AST · строки 65–69

```
67 Вызывает FinalizeAsyncMessages()
68 Возвращает AsyncSupport->CompletionFuture.GetFuture()
```

<a id="sym-1122966"></a>

## UE::Cook::FPackageRemoteResult::FinalizeAsyncMessages

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.cpp, строка 71 · function

```
void UE::Cook::FPackageRemoteResult::FinalizeAsyncMessages()
```

AST · строки 71–118

```
73 Если (bAsyncMessagesFinalized)
75   Завершает вызов без значения
77 Записывает в bAsyncMessagesFinalized значение true
78 Записывает в AsyncSupport значение MakeUnique<FAsyncSupport>()
80 Если (AsyncMessages.IsEmpty())
82   Записывает в bAsyncMessagesComplete значение true
83   Вызывает AsyncSupport->CompletionFuture.EmplaceValue(0)
84   Завершает вызов без значения
88 Записывает в NumIncompleteAsyncWork значение AsyncMessages.Num()
89 Перебор — for (FAsyncMessage& Message : AsyncMessages)
91   Вызывает Message.Future.Next([this, Message = &Message](FCbObject Object) { bool bLocalAsyncMessagesComplete = false; { FScopeLock AsyncWorkScopeLock(&AsyncSupport->AsyncWorkLock); check(!Message->bCompleted); Message->bCompleted = true; if (!Message->TargetPlatform) { AddPackageMessage(Message->MessageType, MoveTemp(Object)); } else { AddPlatformMessage(Message->TargetPlatform, Message->MessageType, MoveTemp(Object)); } if (--NumIncompleteAsyncWork == 0) { bAsyncMessagesComplete = true; bLocalAsyncMessagesComplete = true; } } if (bLocalAsyncMessagesComplete) { AsyncSupport->CompletionFuture.EmplaceValue(0); } })
```

<a id="sym-1122967"></a>

## UE::Cook::FPackageRemoteResult::FinalizeAsyncMessages::__anon09ac4a0a0202

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.cpp, строка 92 · function

```
UE::Cook::FPackageRemoteResult::FinalizeAsyncMessages::__anon09ac4a0a0202(FCbObject Object)
```

Лямбда AST · строки 92–116

```
91 Захват лямбды — [this, Message = &Message]
93 Объявляет — bool bLocalAsyncMessagesComplete = false;
95 Объявляет — FScopeLock AsyncWorkScopeLock(&AsyncSupport->AsyncWorkLock);
96 Вызывает check(!Message->bCompleted)
97 Записывает в Message->bCompleted значение true
98 Если (!Message->TargetPlatform)
100   Вызывает AddPackageMessage(Message->MessageType, MoveTemp(Object))
102 Иначе
104   Вызывает AddPlatformMessage(Message->TargetPlatform, Message->MessageType, MoveTemp(Object))
106 Если (--NumIncompleteAsyncWork == 0)
108   Записывает в bAsyncMessagesComplete значение true
109   Записывает в bLocalAsyncMessagesComplete значение true
112 Если (bLocalAsyncMessagesComplete)
114   Вызывает AsyncSupport->CompletionFuture.EmplaceValue(0)
```

<a id="sym-1122968"></a>

## UE::Cook::FPackageRemoteResult::SetPlatforms

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.cpp, строка 120 · function

```
void UE::Cook::FPackageRemoteResult::SetPlatforms(TConstArrayView<ITargetPlatform * > OrderedSessionPlatforms)
```

AST · строки 120–128

```
122 Вызывает Platforms.Reserve(OrderedSessionPlatforms.Num())
123 Перебор — for (ITargetPlatform* TargetPlatform : OrderedSessionPlatforms)
125   Объявляет — FPackageRemoteResult::FPlatformResult& PlatformResult = Platforms.Emplace_GetRef();
126   Записывает в PlatformResult.Platform значение TargetPlatform
```

<a id="sym-1122969"></a>

## UE::Cook::FPackageResultsMessage::Write

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.cpp, строка 130 · function

```
void UE::Cook::FPackageResultsMessage::Write(FCbWriter & Writer) const
```

AST · строки 130–158

```
132 Вызывает Writer.BeginArray("R")
133 Перебор — for (const FPackageRemoteResult& Result : Results)
135   Вызывает Writer.BeginObject()
137   Операция — Writer << "N" << Result.PackageName
138   Операция — Writer << "R" << (uint8) Result.SuppressCookReason
139   Вызывает WriteMessagesArray(Writer, Result.Messages)
140   Вызывает Writer.BeginArray("P")
141   Перебор — for (const FPackageRemoteResult::FPlatformResult& PlatformResult : Result.Platforms)
143     Вызывает Writer.BeginObject()
144     Операция — Writer << "C" << PlatformResult.WasCommitted()
145     Операция — Writer << "S" << (uint8) PlatformResult.GetCookResults()
146     Вызывает WriteMessagesArray(Writer, PlatformResult.Messages)
147     Вызывает Writer.EndObject()
149   Вызывает Writer.EndArray()
150   Если (!Result.ExternalActorDependencies.IsEmpty())
152     Операция — Writer << "EAD" << Result.ExternalActorDependencies
155   Вызывает Writer.EndObject()
157 Вызывает Writer.EndArray()
```

<a id="sym-1122970"></a>

## UE::Cook::FPackageResultsMessage::WriteMessagesArray

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.cpp, строка 160 · function

```
void UE::Cook::FPackageResultsMessage::WriteMessagesArray(FCbWriter & Writer,TConstArrayView<UE::CompactBinaryTCP::FMarshalledMessage> InMessages)
```

AST · строки 160–174

```
163 Если (!InMessages.IsEmpty())
166   Вызывает Writer.BeginArray("M")
167   Перебор — for (const UE::CompactBinaryTCP::FMarshalledMessage& Message : InMessages)
169     Операция — Writer << Message.MessageType
170     Операция — Writer << Message.Object
172   Вызывает Writer.EndArray()
```

<a id="sym-1122971"></a>

## UE::Cook::FPackageResultsMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.cpp, строка 176 · function

```
bool UE::Cook::FPackageResultsMessage::TryRead(FCbObjectView Object)
```

AST · строки 176–227

```
178 Вызывает Results.Reset()
179 Перебор — for (FCbFieldView ResultField : Object["R"])
181   Объявляет — FCbObjectView ResultObject = ResultField.AsObjectView();
182   Объявляет — FPackageRemoteResult& Result = Results.Emplace_GetRef();
183   Вызывает LoadFromCompactBinary(ResultObject["N"], Result.PackageName)
184   Если (Result.PackageName.IsNone())
186     Возвращает false
188   Объявляет — int32 LocalSuppressCookReason = ResultObject["R"].AsUInt8(MAX_uint8);
189   Если (LocalSuppressCookReason == MAX_uint8)
191     Возвращает false
193   Записывает в Result.SuppressCookReason значение static_cast<ESuppressCookReason>(LocalSuppressCookReason)
194   Если (!TryReadMessagesArray(ResultObject, Result.Messages))
196     Возвращает false
198   Вызывает Result.Platforms.Reset()
199   Перебор — for (FCbFieldView PlatformField : ResultObject["P"])
201     Объявляет — FPackageRemoteResult::FPlatformResult& PlatformResult = Result.Platforms.Emplace_GetRef();
202     Объявляет — FCbObjectView PlatformObject = PlatformField.AsObjectView();
204     Вызывает PlatformResult.SetWasCommitted(PlatformObject["C"].AsBool())
205     Объявляет — uint8 CookResultsInt = PlatformObject["S"].AsUInt8();
206     Если (CookResultsInt >= (uint8)ECookResult::Count)
208       Возвращает false
210     Вызывает PlatformResult.SetCookResults((ECookResult)CookResultsInt)
212     Если (!TryReadMessagesArray(PlatformObject, PlatformResult.Messages))
214       Возвращает false
217   Объявляет — FCbFieldView ExternalActorDependenciesField = ResultObject["EAD"];
218   Если (ExternalActorDependenciesField.IsArray())
220     Если (!LoadFromCompactBinary(ExternalActorDependenciesField, Result.ExternalActorDependencies))
222       Возвращает false
226 Возвращает true
```

<a id="sym-1122972"></a>

## UE::Cook::FPackageResultsMessage::TryReadMessagesArray

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.cpp, строка 229 · function

```
bool UE::Cook::FPackageResultsMessage::TryReadMessagesArray(FCbObjectView ObjectWithMessageField,TArray<UE::CompactBinaryTCP::FMarshalledMessage> & InMessages)
```

AST · строки 229–253

```
233 Объявляет — FCbArrayView MessagesArray = ObjectWithMessageField["M"].AsArrayView();
234 Вызывает InMessages.Reset(MessagesArray.Num() / 2)
235 Объявляет — FCbFieldViewIterator MessageField = MessagesArray.CreateViewIterator();
236 Цикл с условием — while (MessageField)
238   Объявляет — UE::CompactBinaryTCP::FMarshalledMessage& Message = InMessages.Emplace_GetRef();
239   Записывает в Message.MessageType значение MessageField->AsUuid()
240   Если (MessageField.HasError())
242     Возвращает false
244   Операция — ++MessageField
245   Записывает в Message.Object значение FCbObject::Clone(MessageField->AsObjectView())
246   Если (MessageField.HasError())
248     Возвращает false
250   Операция — ++MessageField
252 Возвращает true
```

<a id="sym-1122973"></a>

## UE::Cook::FPackageRemoteResult::FPlatformResult::GetPlatform

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 34 · prototype

```
const ITargetPlatform * UE::Cook::FPackageRemoteResult::FPlatformResult::GetPlatform() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123013)

<a id="sym-1122974"></a>

## UE::Cook::FPackageRemoteResult::FPlatformResult::SetPlatform

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 35 · prototype

```
void UE::Cook::FPackageRemoteResult::FPlatformResult::SetPlatform(const ITargetPlatform * InPlatform)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123014)

<a id="sym-1122975"></a>

## UE::Cook::FPackageRemoteResult::FPlatformResult::GetMessages

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 37 · prototype

```
TConstArrayView<UE::CompactBinaryTCP::FMarshalledMessage> UE::Cook::FPackageRemoteResult::FPlatformResult::GetMessages() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123015)

<a id="sym-1122976"></a>

## UE::Cook::FPackageRemoteResult::FPlatformResult::ReleaseMessages

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 38 · prototype

```
TArray<UE::CompactBinaryTCP::FMarshalledMessage> UE::Cook::FPackageRemoteResult::FPlatformResult::ReleaseMessages()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122957)

<a id="sym-1122977"></a>

## UE::Cook::FPackageRemoteResult::FPlatformResult::WasCommitted

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 40 · prototype

```
bool UE::Cook::FPackageRemoteResult::FPlatformResult::WasCommitted() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123016)

<a id="sym-1122978"></a>

## UE::Cook::FPackageRemoteResult::FPlatformResult::SetWasCommitted

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 41 · prototype

```
void UE::Cook::FPackageRemoteResult::FPlatformResult::SetWasCommitted(bool bValue)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123017)

<a id="sym-1122979"></a>

## UE::Cook::FPackageRemoteResult::FPlatformResult::GetCookResults

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 43 · prototype

```
ECookResult UE::Cook::FPackageRemoteResult::FPlatformResult::GetCookResults() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123018)

<a id="sym-1122980"></a>

## UE::Cook::FPackageRemoteResult::FPlatformResult::SetCookResults

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 44 · prototype

```
void UE::Cook::FPackageRemoteResult::FPlatformResult::SetCookResults(ECookResult Value)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123019)

<a id="sym-1122981"></a>

## UE::Cook::FPackageRemoteResult::FPackageRemoteResult

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 56 · prototype

```
UE::Cook::FPackageRemoteResult::FPackageRemoteResult()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1122982"></a>

## UE::Cook::FPackageRemoteResult::FPackageRemoteResult

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 57 · prototype

```
UE::Cook::FPackageRemoteResult::FPackageRemoteResult(FPackageRemoteResult &&)
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1122983"></a>

## UE::Cook::FPackageRemoteResult::FPackageRemoteResult

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 58 · prototype

```
UE::Cook::FPackageRemoteResult::FPackageRemoteResult(const FPackageRemoteResult &)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1122984"></a>

## UE::Cook::FPackageRemoteResult::operator =

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 59 · prototype

```
FPackageRemoteResult & UE::Cook::FPackageRemoteResult::operator =(FPackageRemoteResult &&)
```

Явное объявление · строки 59–59

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1122985"></a>

## UE::Cook::FPackageRemoteResult::operator =

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 60 · prototype

```
FPackageRemoteResult & UE::Cook::FPackageRemoteResult::operator =(const FPackageRemoteResult &)
```

Явное объявление · строки 60–60

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1122986"></a>

## UE::Cook::FPackageRemoteResult::GetPackageName

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 62 · prototype

```
FName UE::Cook::FPackageRemoteResult::GetPackageName() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123020)

<a id="sym-1122987"></a>

## UE::Cook::FPackageRemoteResult::SetPackageName

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 63 · prototype

```
void UE::Cook::FPackageRemoteResult::SetPackageName(FName InPackageName)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123021)

<a id="sym-1122988"></a>

## UE::Cook::FPackageRemoteResult::GetSuppressCookReason

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 65 · prototype

```
ESuppressCookReason UE::Cook::FPackageRemoteResult::GetSuppressCookReason() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123022)

<a id="sym-1122989"></a>

## UE::Cook::FPackageRemoteResult::SetSuppressCookReason

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 66 · prototype

```
void UE::Cook::FPackageRemoteResult::SetSuppressCookReason(ESuppressCookReason InSuppressCookReason)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123023)

<a id="sym-1122990"></a>

## UE::Cook::FPackageRemoteResult::AddPackageMessage

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 68 · prototype

```
void UE::Cook::FPackageRemoteResult::AddPackageMessage(const FGuid & MessageType,FCbObject && Object)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122959)

<a id="sym-1122991"></a>

## UE::Cook::FPackageRemoteResult::AddAsyncPackageMessage

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 69 · prototype

```
void UE::Cook::FPackageRemoteResult::AddAsyncPackageMessage(const FGuid & MessageType,TFuture<FCbObject> && ObjectFuture)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122960)

<a id="sym-1122992"></a>

## UE::Cook::FPackageRemoteResult::AddPlatformMessage

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 70 · prototype

```
void UE::Cook::FPackageRemoteResult::AddPlatformMessage(const ITargetPlatform * TargetPlatform,const FGuid & MessageType,FCbObject && Object)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122961)

<a id="sym-1122993"></a>

## UE::Cook::FPackageRemoteResult::AddAsyncPlatformMessage

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 71 · prototype

```
void UE::Cook::FPackageRemoteResult::AddAsyncPlatformMessage(const ITargetPlatform * TargetPlatform,const FGuid & MessageType,TFuture<FCbObject> && ObjectFuture)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122963)

<a id="sym-1122994"></a>

## UE::Cook::FPackageRemoteResult::GetMessages

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 74 · prototype

```
TConstArrayView<UE::CompactBinaryTCP::FMarshalledMessage> UE::Cook::FPackageRemoteResult::GetMessages() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123024)

Комментарий исходника

```
GetMessages and ReleaseMessages are not thread-safe until IsComplete returns true or GetCompletionFuture().Get()/.Next().
```

<a id="sym-1122995"></a>

## UE::Cook::FPackageRemoteResult::ReleaseMessages

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 75 · prototype

```
TArray<UE::CompactBinaryTCP::FMarshalledMessage> UE::Cook::FPackageRemoteResult::ReleaseMessages()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122958)

<a id="sym-1122996"></a>

## UE::Cook::FPackageRemoteResult::IsComplete

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 77 · prototype

```
bool UE::Cook::FPackageRemoteResult::IsComplete()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122964)

<a id="sym-1122997"></a>

## UE::Cook::FPackageRemoteResult::GetCompletionFuture

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 78 · prototype

```
TFuture<int> UE::Cook::FPackageRemoteResult::GetCompletionFuture()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122965)

<a id="sym-1122998"></a>

## UE::Cook::FPackageRemoteResult::GetPlatforms

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 80 · prototype

```
TArray<FPlatformResult,TInlineAllocator<1>> & UE::Cook::FPackageRemoteResult::GetPlatforms()
```

Реализация для этой записи пока не установлена.

<a id="sym-1122999"></a>

## UE::Cook::FPackageRemoteResult::SetPlatforms

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 81 · prototype

```
void UE::Cook::FPackageRemoteResult::SetPlatforms(TConstArrayView<ITargetPlatform * > OrderedSessionPlatforms)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122968)

<a id="sym-1123000"></a>

## UE::Cook::FPackageRemoteResult::SetExternalActorDependencies

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 83 · prototype

```
void UE::Cook::FPackageRemoteResult::SetExternalActorDependencies(TArray<FName> && InExternalActorDependencies)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123026)


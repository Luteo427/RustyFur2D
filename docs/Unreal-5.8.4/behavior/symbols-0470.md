# Записи 469001–470000

[По модулям](README.md) · [Предыдущий том](symbols-0469.md) · [Следующий том](symbols-0471.md)

<a id="sym-469001"></a>

## UE::PixelStreaming2::FMockPlayer::OnRoomStateUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 303 · function

```
void UE::PixelStreaming2::FMockPlayer::OnRoomStateUpdate(const EpicRtcRoomState State)
```

AST · строки 303–306

```
305 Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Log, "FMockPlayer::OnRoomStateUpdate({0})", ToString(State))
```

<a id="sym-469002"></a>

## UE::PixelStreaming2::FMockPlayer::OnRoomJoinedUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 308 · function

```
void UE::PixelStreaming2::FMockPlayer::OnRoomJoinedUpdate(EpicRtcParticipantInterface * Participant)
```

AST · строки 308–311

```
310 Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Log, "FMockPlayer::OnRoomJoinedUpdate(Participant [{0}] joined the room.)", ToString(Participant->GetId()))
```

<a id="sym-469003"></a>

## UE::PixelStreaming2::FMockPlayer::OnRoomLeftUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 313 · function

```
void UE::PixelStreaming2::FMockPlayer::OnRoomLeftUpdate(const EpicRtcStringView ParticipantId)
```

AST · строки 313–316

```
315 Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Log, "FMockPlayer::OnRoomLeftUpdate(Participant [{0}] left the room.)", ToString(ParticipantId))
```

<a id="sym-469004"></a>

## UE::PixelStreaming2::FMockPlayer::OnRoomErrorUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 318 · function

```
void UE::PixelStreaming2::FMockPlayer::OnRoomErrorUpdate(const EpicRtcErrorCode Error)
```

AST · строки 318–321

```
320 Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Log, "FMockPlayer::OnRoomErrorUpdate({0})", ToString(Error))
```

<a id="sym-469005"></a>

## UE::PixelStreaming2::FMockPlayer::OnSessionStateUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 323 · function

```
void UE::PixelStreaming2::FMockPlayer::OnSessionStateUpdate(const EpicRtcSessionState StateUpdate)
```

AST · строки 323–338

```
325 Выбор ветви — switch (StateUpdate)
327   Ветка EpicRtcSessionState::New
328   Ветка EpicRtcSessionState::Pending
329   Ветка EpicRtcSessionState::Connected
330   Ветка EpicRtcSessionState::Disconnected
331   Ветка EpicRtcSessionState::Failed
332   Ветка EpicRtcSessionState::Exiting
333     Записывает в SessionState значение StateUpdate
334     Выходит из ближайшего цикла или switch — break;
335   Ветка default
336     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-469006"></a>

## UE::PixelStreaming2::FMockPlayer::OnDataTrackMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 340 · function

```
void UE::PixelStreaming2::FMockPlayer::OnDataTrackMessage(EpicRtcDataTrackInterface * InDataTrack,const EpicRtcDataFrame & InDataFrame)
```

AST · строки 340–352

```
344 Объявляет — TWeakPtr<FMockPlayer> WeakPlayer = AsShared();
345 Объявляет — const TArray<uint8> Data(InDataFrame._data, InDataFrame._size);
346 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakPlayer, Data]() { if (TSharedPtr<FMockPlayer> PinnedPlayer = WeakPlayer.Pin()) { PinnedPlayer->OnMessageReceived.Broadcast(Data); } })
```

<a id="sym-469007"></a>

## UE::PixelStreaming2::FMockPlayer::OnDataTrackMessage::__anonc075fadc0102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 346 · function

```
UE::PixelStreaming2::FMockPlayer::OnDataTrackMessage::__anonc075fadc0102()
```

Лямбда AST · строки 346–351

```
346 Захват лямбды — [WeakPlayer, Data]
347 Если (TSharedPtr<FMockPlayer> PinnedPlayer = WeakPlayer.Pin())
349   Вызывает PinnedPlayer->OnMessageReceived.Broadcast(Data)
```

<a id="sym-469008"></a>

## UE::PixelStreaming2::FMockPlayer::OnDataTrackState

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 354 · function

```
void UE::PixelStreaming2::FMockPlayer::OnDataTrackState(EpicRtcDataTrackInterface *,const EpicRtcTrackState)
```

AST · строки 354–354

```
354 Пустое тело функции.
```

<a id="sym-469009"></a>

## UE::PixelStreaming2::FMockPlayer::OnDataTrackUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 356 · function

```
void UE::PixelStreaming2::FMockPlayer::OnDataTrackUpdate(EpicRtcParticipantInterface *,EpicRtcDataTrackInterface * InDataTrack)
```

AST · строки 356–359

```
358 Записывает в DataTrack значение FEpicRtcDataTrack::Create(InDataTrack, ToStreamerProtocol)
```

<a id="sym-469010"></a>

## UE::PixelStreaming2::FMockPlayer::OnLocalSdpUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 361 · function

```
EpicRtcSdpInterface * UE::PixelStreaming2::FMockPlayer::OnLocalSdpUpdate(EpicRtcParticipantInterface * Participant,EpicRtcSdpInterface * Sdp)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 361–364

```
363 Возвращает nullptr
```

<a id="sym-469011"></a>

## UE::PixelStreaming2::FMockPlayer::OnRemoteSdpUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 366 · function

```
EpicRtcSdpInterface * UE::PixelStreaming2::FMockPlayer::OnRemoteSdpUpdate(EpicRtcParticipantInterface * Participant,EpicRtcSdpInterface * Sdp)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 366–369

```
368 Возвращает nullptr
```

<a id="sym-469012"></a>

## UE::PixelStreaming2::FMockPlayer::OnDataTrackError

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 371 · function

```
void UE::PixelStreaming2::FMockPlayer::OnDataTrackError(EpicRtcDataTrackInterface * InDataTrack,const EpicRtcErrorCode Error)
```

AST · строки 371–373

```
372 Пустое тело функции.
```

<a id="sym-469013"></a>

## UE::PixelStreaming2::FMockPlayer::OnAudioTrackUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 375 · function

```
void UE::PixelStreaming2::FMockPlayer::OnAudioTrackUpdate(EpicRtcParticipantInterface * Participant,EpicRtcAudioTrackInterface * AudioTrack)
```

AST · строки 375–389

```
377 Объявляет — FString ParticipantId{ (int32)Participant->GetId()._length, Participant->GetId()._ptr };
378 Объявляет — FString AudioTrackId{ (int32)AudioTrack->GetId()._length, AudioTrack->GetId()._ptr };
379 Вызывает UE_LOGFMT(LogPixelStreaming2RTC, VeryVerbose, "FMockPlayer::OnAudioTrackUpdate(Participant [{0}], AudioTrack [{1}], Remote [{2}])", ParticipantId, AudioTrackId, static_cast<bool>(AudioTrack->IsRemote()))
381 Если (AudioTrack->IsRemote())
383   Записывает в bHasRemoteAudioTrack значение true
385 Иначе
387   Записывает в bHasLocalAudioTrack значение true
```

<a id="sym-469014"></a>

## UE::PixelStreaming2::FMockPlayer::OnAudioTrackMuted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 391 · function

```
void UE::PixelStreaming2::FMockPlayer::OnAudioTrackMuted(EpicRtcAudioTrackInterface * AudioTrack,EpicRtcBool bIsMuted)
```

AST · строки 391–393

```
392 Пустое тело функции.
```

<a id="sym-469015"></a>

## UE::PixelStreaming2::FMockPlayer::OnAudioTrackFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 395 · function

```
void UE::PixelStreaming2::FMockPlayer::OnAudioTrackFrame(EpicRtcAudioTrackInterface * AudioTrack,const EpicRtcAudioFrame & Frame)
```

AST · строки 395–397

```
396 Пустое тело функции.
```

<a id="sym-469016"></a>

## UE::PixelStreaming2::FMockPlayer::OnAudioTrackState

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 399 · function

```
void UE::PixelStreaming2::FMockPlayer::OnAudioTrackState(EpicRtcAudioTrackInterface * AudioTrack,const EpicRtcTrackState)
```

AST · строки 399–401

```
400 Пустое тело функции.
```

<a id="sym-469017"></a>

## UE::PixelStreaming2::FMockPlayer::Disconnect

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 403 · function

```
void UE::PixelStreaming2::FMockPlayer::Disconnect(const FString & Reason)
```

AST · строки 403–430

```
405 Объявляет — TRefCountPtr<EpicRtcSessionInterface> SafeSession = EpicRtcSession;
406 Если (!SafeSession)
408   Завершает вызов без значения
411 Если (TRefCountPtr<EpicRtcRoomInterface> SafeRoom = EpicRtcRoom; SafeRoom)
413   Вызывает SafeRoom->Leave()
414   Вызывает SafeSession->RemoveRoom(ToEpicRtcStringView(TargetStreamer))
415   Записывает в EpicRtcRoom значение nullptr
418 Объявляет — FUtf8String Utf8Reason = *Reason;
419 Если (const EpicRtcErrorCode Result = SafeSession->Disconnect(ToEpicRtcStringView(Utf8Reason)); Result != EpicRtcErrorCode::Ok)
421   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "FMockPlayer failed to disconnect EpicRtcSession. Disconnect returned {0}", ToString(Result))
422   Завершает вызов без значения
425 Если (TRefCountPtr<EpicRtcConferenceInterface> SafeConference = EpicRtcConference; SafeConference)
427   Вызывает SafeConference->RemoveSession(ToEpicRtcStringView(PlayerName))
428   Записывает в EpicRtcSession значение nullptr
```

<a id="sym-469018"></a>

## UE::PixelStreaming2::FMockPlayer::IsConnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 432 · function

```
bool UE::PixelStreaming2::FMockPlayer::IsConnected() const
```

Результат определяет оператор == для левого операнда SessionState и правого операнда EpicRtcSessionState::Connected.

AST · строки 432–435

```
434 Возвращает SessionState == EpicRtcSessionState::Connected
```

<a id="sym-469019"></a>

## UE::PixelStreaming2::FMockPlayer::IsDisconnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 437 · function

```
bool UE::PixelStreaming2::FMockPlayer::IsDisconnected() const
```

Результат определяет оператор == для левого операнда SessionState и правого операнда EpicRtcSessionState::Disconnected.

AST · строки 437–440

```
439 Возвращает SessionState == EpicRtcSessionState::Disconnected
```

<a id="sym-469020"></a>

## UE::PixelStreaming2::FMockVideoSink::OnFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 48 · prototype

```
void UE::PixelStreaming2::FMockVideoSink::OnFrame(const EpicRtcVideoFrame & Frame)
```

[Разбор связанной реализации](symbols-0469.md#sym-468987)

<a id="sym-469021"></a>

## UE::PixelStreaming2::FMockVideoSink::HasReceivedFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 49 · function

```
bool UE::PixelStreaming2::FMockVideoSink::HasReceivedFrame() const
```

AST · строки 49–49

```
49 Возвращает bReceivedFrame
```

<a id="sym-469022"></a>

## UE::PixelStreaming2::FMockVideoSink::ResetReceivedFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 50 · prototype

```
void UE::PixelStreaming2::FMockVideoSink::ResetReceivedFrame()
```

[Разбор связанной реализации](symbols-0469.md#sym-468988)

<a id="sym-469023"></a>

## UE::PixelStreaming2::FMockVideoSink::GetReceivedBuffer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 51 · function

```
TRefCountPtr<EpicRtcVideoBufferInterface> UE::PixelStreaming2::FMockVideoSink::GetReceivedBuffer()
```

AST · строки 51–51

```
51 Возвращает VideoBuffer
```

<a id="sym-469024"></a>

## UE::PixelStreaming2::FMockPlayer::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 73 · prototype

```
TSharedPtr<FMockPlayer> UE::PixelStreaming2::FMockPlayer::Create(FMockPlayerConfig Config={ .AudioDirection = EMediaDirection::RecvOnly, .VideoDirection = EMediaDirection::RecvOnly })
```

[Разбор связанной реализации](symbols-0469.md#sym-468989)

<a id="sym-469025"></a>

## UE::PixelStreaming2::FMockPlayer::~FMockPlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 74 · prototype

```
UE::PixelStreaming2::FMockPlayer::~FMockPlayer()
```

[Разбор связанной реализации](symbols-0469.md#sym-468991)

<a id="sym-469026"></a>

## UE::PixelStreaming2::FMockPlayer::Connect

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 76 · prototype

```
void UE::PixelStreaming2::FMockPlayer::Connect(int StreamerPort,const FString & StreamerId)
```

[Разбор связанной реализации](symbols-0469.md#sym-468992)

<a id="sym-469027"></a>

## UE::PixelStreaming2::FMockPlayer::Disconnect

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 77 · prototype

```
void UE::PixelStreaming2::FMockPlayer::Disconnect(const FString & Reason)
```

[Разбор связанной реализации](symbols-0470.md#sym-469017)

<a id="sym-469028"></a>

## UE::PixelStreaming2::FMockPlayer::IsConnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 78 · prototype

```
bool UE::PixelStreaming2::FMockPlayer::IsConnected() const
```

[Разбор связанной реализации](symbols-0470.md#sym-469018)

<a id="sym-469029"></a>

## UE::PixelStreaming2::FMockPlayer::IsDisconnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 79 · prototype

```
bool UE::PixelStreaming2::FMockPlayer::IsDisconnected() const
```

[Разбор связанной реализации](symbols-0470.md#sym-469019)

<a id="sym-469030"></a>

## UE::PixelStreaming2::FMockPlayer::SendMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 82 · function

```
bool UE::PixelStreaming2::FMockPlayer::SendMessage(FString MessageType,Args...VarArgs)
```

AST · строки 82–90

```
84 Если (!DataTrack)
86   Возвращает false
89 Возвращает DataTrack->SendMessage(MessageType, VarArgs...)
```

<a id="sym-469031"></a>

## UE::PixelStreaming2::FMockPlayer::DataChannelAvailable

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 92 · function

```
bool UE::PixelStreaming2::FMockPlayer::DataChannelAvailable()
```

Возвращает результат DataTrack.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает DataTrack.IsValid()
```

<a id="sym-469032"></a>

## UE::PixelStreaming2::FMockPlayer::GetVideoSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 94 · function

```
TSharedPtr<FMockVideoSink> UE::PixelStreaming2::FMockPlayer::GetVideoSink()
```

AST · строки 94–94

```
94 Возвращает VideoSink
```

<a id="sym-469033"></a>

## UE::PixelStreaming2::FMockPlayer::GetToStreamerProtocol

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 95 · function

```
TSharedPtr<IPixelStreaming2DataProtocol> UE::PixelStreaming2::FMockPlayer::GetToStreamerProtocol()
```

AST · строки 95–95

```
95 Возвращает ToStreamerProtocol
```

<a id="sym-469034"></a>

## UE::PixelStreaming2::FMockPlayer::GetHasLocalAudioTrack

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 97 · function

```
bool UE::PixelStreaming2::FMockPlayer::GetHasLocalAudioTrack() const
```

AST · строки 97–97

```
97 Возвращает bHasLocalAudioTrack
```

<a id="sym-469035"></a>

## UE::PixelStreaming2::FMockPlayer::GetHasRemoteAudioTrack

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 98 · function

```
bool UE::PixelStreaming2::FMockPlayer::GetHasRemoteAudioTrack() const
```

AST · строки 98–98

```
98 Возвращает bHasRemoteAudioTrack
```

<a id="sym-469036"></a>

## UE::PixelStreaming2::FMockPlayer::GetHasLocalVideoTrack

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 99 · function

```
bool UE::PixelStreaming2::FMockPlayer::GetHasLocalVideoTrack() const
```

AST · строки 99–99

```
99 Возвращает bHasLocalVideoTrack
```

<a id="sym-469037"></a>

## UE::PixelStreaming2::FMockPlayer::GetHasRemoteVideoTrack

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 100 · function

```
bool UE::PixelStreaming2::FMockPlayer::GetHasRemoteVideoTrack() const
```

AST · строки 100–100

```
100 Возвращает bHasRemoteVideoTrack
```

<a id="sym-469038"></a>

## UE::PixelStreaming2::FMockPlayer::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 102 · prototype

```
UE::PixelStreaming2::FMockPlayer::DECLARE_MULTICAST_DELEGATE_OneParam(FOnMessageReceived,const TArray<uint8> &)
```

Явное объявление · строки 102–102

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMessageReceived,const TArray<uint8> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-469039"></a>

## UE::PixelStreaming2::FMockPlayer::OnSessionStateUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 107 · prototype

```
void UE::PixelStreaming2::FMockPlayer::OnSessionStateUpdate(const EpicRtcSessionState StateUpdate)
```

[Разбор связанной реализации](symbols-0470.md#sym-469005)

Комментарий исходника

```
Begin IPixelStreaming2SessionObserver
```

<a id="sym-469040"></a>

## UE::PixelStreaming2::FMockPlayer::OnSessionErrorUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 108 · prototype

```
void UE::PixelStreaming2::FMockPlayer::OnSessionErrorUpdate(const EpicRtcErrorCode ErrorUpdate)
```

[Разбор связанной реализации](symbols-0469.md#sym-469000)

<a id="sym-469041"></a>

## UE::PixelStreaming2::FMockPlayer::OnSessionRoomsAvailableUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 109 · prototype

```
void UE::PixelStreaming2::FMockPlayer::OnSessionRoomsAvailableUpdate(EpicRtcStringArrayInterface * RoomsList)
```

[Разбор связанной реализации](symbols-0469.md#sym-468999)

<a id="sym-469042"></a>

## UE::PixelStreaming2::FMockPlayer::OnRoomStateUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 113 · prototype

```
void UE::PixelStreaming2::FMockPlayer::OnRoomStateUpdate(const EpicRtcRoomState State)
```

[Разбор связанной реализации](symbols-0470.md#sym-469001)

Комментарий исходника

```
Begin IPixelStreaming2RoomObserver
```

<a id="sym-469043"></a>

## UE::PixelStreaming2::FMockPlayer::OnRoomJoinedUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 114 · prototype

```
void UE::PixelStreaming2::FMockPlayer::OnRoomJoinedUpdate(EpicRtcParticipantInterface * Participant)
```

[Разбор связанной реализации](symbols-0470.md#sym-469002)

<a id="sym-469044"></a>

## UE::PixelStreaming2::FMockPlayer::OnRoomLeftUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 115 · prototype

```
void UE::PixelStreaming2::FMockPlayer::OnRoomLeftUpdate(const EpicRtcStringView ParticipantId)
```

[Разбор связанной реализации](symbols-0470.md#sym-469003)

<a id="sym-469045"></a>

## UE::PixelStreaming2::FMockPlayer::OnAudioTrackUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 116 · prototype

```
void UE::PixelStreaming2::FMockPlayer::OnAudioTrackUpdate(EpicRtcParticipantInterface * Participant,EpicRtcAudioTrackInterface * AudioTrack)
```

[Разбор связанной реализации](symbols-0470.md#sym-469013)

<a id="sym-469046"></a>

## UE::PixelStreaming2::FMockPlayer::OnVideoTrackUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 117 · prototype

```
void UE::PixelStreaming2::FMockPlayer::OnVideoTrackUpdate(EpicRtcParticipantInterface * Participant,EpicRtcVideoTrackInterface * VideoTrack)
```

[Разбор связанной реализации](symbols-0469.md#sym-468993)

<a id="sym-469047"></a>

## UE::PixelStreaming2::FMockPlayer::OnDataTrackUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 118 · prototype

```
void UE::PixelStreaming2::FMockPlayer::OnDataTrackUpdate(EpicRtcParticipantInterface * Participant,EpicRtcDataTrackInterface * DataTrack)
```

[Разбор связанной реализации](symbols-0470.md#sym-469009)

<a id="sym-469048"></a>

## UE::PixelStreaming2::FMockPlayer::OnLocalSdpUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 119 · prototype

```
EpicRtcSdpInterface * UE::PixelStreaming2::FMockPlayer::OnLocalSdpUpdate(EpicRtcParticipantInterface * Participant,EpicRtcSdpInterface * Sdp)
```

[Разбор связанной реализации](symbols-0470.md#sym-469010)

<a id="sym-469049"></a>

## UE::PixelStreaming2::FMockPlayer::OnRemoteSdpUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 120 · prototype

```
EpicRtcSdpInterface * UE::PixelStreaming2::FMockPlayer::OnRemoteSdpUpdate(EpicRtcParticipantInterface * Participant,EpicRtcSdpInterface * Sdp)
```

[Разбор связанной реализации](symbols-0470.md#sym-469011)

<a id="sym-469050"></a>

## UE::PixelStreaming2::FMockPlayer::OnRoomErrorUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 121 · prototype

```
void UE::PixelStreaming2::FMockPlayer::OnRoomErrorUpdate(const EpicRtcErrorCode Error)
```

[Разбор связанной реализации](symbols-0470.md#sym-469004)

<a id="sym-469051"></a>

## UE::PixelStreaming2::FMockPlayer::OnAudioTrackMuted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 125 · prototype

```
void UE::PixelStreaming2::FMockPlayer::OnAudioTrackMuted(EpicRtcAudioTrackInterface * AudioTrack,EpicRtcBool bIsMuted)
```

[Разбор связанной реализации](symbols-0470.md#sym-469014)

Комментарий исходника

```
Begin IPixelStreaming2AudioTrackObserver
```

<a id="sym-469052"></a>

## UE::PixelStreaming2::FMockPlayer::OnAudioTrackFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 126 · prototype

```
void UE::PixelStreaming2::FMockPlayer::OnAudioTrackFrame(EpicRtcAudioTrackInterface * AudioTrack,const EpicRtcAudioFrame & Frame)
```

[Разбор связанной реализации](symbols-0470.md#sym-469015)

<a id="sym-469053"></a>

## UE::PixelStreaming2::FMockPlayer::OnAudioTrackState

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 127 · prototype

```
void UE::PixelStreaming2::FMockPlayer::OnAudioTrackState(EpicRtcAudioTrackInterface * AudioTrack,const EpicRtcTrackState State)
```

[Разбор связанной реализации](symbols-0470.md#sym-469016)

<a id="sym-469054"></a>

## UE::PixelStreaming2::FMockPlayer::OnVideoTrackMuted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 131 · prototype

```
void UE::PixelStreaming2::FMockPlayer::OnVideoTrackMuted(EpicRtcVideoTrackInterface * VideoTrack,EpicRtcBool bIsMuted)
```

[Разбор связанной реализации](symbols-0469.md#sym-468995)

Комментарий исходника

```
Begin IPixelStreaming2VideoTrackObserver
```

<a id="sym-469055"></a>

## UE::PixelStreaming2::FMockPlayer::OnVideoTrackFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 132 · prototype

```
void UE::PixelStreaming2::FMockPlayer::OnVideoTrackFrame(EpicRtcVideoTrackInterface * VideoTrack,const EpicRtcVideoFrame & Frame)
```

[Разбор связанной реализации](symbols-0469.md#sym-468994)

<a id="sym-469056"></a>

## UE::PixelStreaming2::FMockPlayer::OnVideoTrackState

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 133 · prototype

```
void UE::PixelStreaming2::FMockPlayer::OnVideoTrackState(EpicRtcVideoTrackInterface * VideoTrack,const EpicRtcTrackState State)
```

[Разбор связанной реализации](symbols-0469.md#sym-468996)

<a id="sym-469057"></a>

## UE::PixelStreaming2::FMockPlayer::OnVideoTrackEncodedFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 134 · prototype

```
void UE::PixelStreaming2::FMockPlayer::OnVideoTrackEncodedFrame(EpicRtcStringView ParticipantId,EpicRtcVideoTrackInterface * VideoTrack,const EpicRtcEncodedVideoFrame & EncodedFrame)
```

[Разбор связанной реализации](symbols-0469.md#sym-468997)

<a id="sym-469058"></a>

## UE::PixelStreaming2::FMockPlayer::Enabled

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 135 · prototype

```
EpicRtcBool UE::PixelStreaming2::FMockPlayer::Enabled() const
```

[Разбор связанной реализации](symbols-0469.md#sym-468998)

<a id="sym-469059"></a>

## UE::PixelStreaming2::FMockPlayer::OnDataTrackState

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 139 · prototype

```
void UE::PixelStreaming2::FMockPlayer::OnDataTrackState(EpicRtcDataTrackInterface * DataTrack,const EpicRtcTrackState State)
```

[Разбор связанной реализации](symbols-0470.md#sym-469008)

Комментарий исходника

```
Begin IPixelStreaming2DataTrackObserver
```

<a id="sym-469060"></a>

## UE::PixelStreaming2::FMockPlayer::OnDataTrackMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 140 · prototype

```
void UE::PixelStreaming2::FMockPlayer::OnDataTrackMessage(EpicRtcDataTrackInterface * DataTrack,const EpicRtcDataFrame & DataFrame)
```

[Разбор связанной реализации](symbols-0470.md#sym-469006)

<a id="sym-469061"></a>

## UE::PixelStreaming2::FMockPlayer::OnDataTrackError

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 141 · prototype

```
void UE::PixelStreaming2::FMockPlayer::OnDataTrackError(EpicRtcDataTrackInterface * DataTrack,const EpicRtcErrorCode Error)
```

[Разбор связанной реализации](symbols-0470.md#sym-469012)

<a id="sym-469062"></a>

## UE::PixelStreaming2::FMockPlayer::FMockPlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.h, строка 160 · prototype

```
UE::PixelStreaming2::FMockPlayer::FMockPlayer(FMockPlayerConfig Config)
```

[Разбор связанной реализации](symbols-0469.md#sym-468990)

<a id="sym-469063"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_FOUR_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 16 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_FOUR_PARAMETER(FWaitForStreamConnected,double,TimeoutSeconds,TSharedPtr<IPixelStreaming2Streamer>,OutStreamer,TSharedPtr<bool>,bIsConnected,TSharedPtr<bool>,bIsDisconnected)
```

[Одноимённые определения макроса](macros.md#macro-417)

<a id="sym-469064"></a>

## UE::PixelStreaming2::FWaitForStreamConnected::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 17 · function

```
bool UE::PixelStreaming2::FWaitForStreamConnected::Update()
```

AST · строки 17–44

```
19 Если (!OutStreamer.IsValid())
21   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Streamer not found")
22   Возвращает true
25 Объявляет — double DeltaTime = FPlatformTime::Seconds() - StartTime;
26 Если (DeltaTime > TimeoutSeconds)
28   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Timed out waiting for streamer to dis/connect to signalling server.")
29   Возвращает true
32 Если (*bIsDisconnected.Get() == true)
34   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Streamer should not be Disconnected")
37 Если (*bIsConnected.Get() == true)
39   Вызывает UE_LOGF(LogPixelStreaming2RTC, Log, "Streamer is Connected as expected")
40   Возвращает true
43 Возвращает false
```

<a id="sym-469065"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 46 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FWaitForStreamDisconnected,double,TimeoutSeconds,TSharedPtr<IPixelStreaming2Streamer>,OutStreamer,TSharedPtr<bool>,bIsStateChanged)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-469066"></a>

## UE::PixelStreaming2::FWaitForStreamDisconnected::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 47 · function

```
bool UE::PixelStreaming2::FWaitForStreamDisconnected::Update()
```

AST · строки 47–69

```
49 Если (!OutStreamer.IsValid())
51   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Streamer not found")
52   Возвращает true
55 Объявляет — double DeltaTime = FPlatformTime::Seconds() - StartTime;
56 Если (DeltaTime > TimeoutSeconds)
58   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Timed out waiting for streamer to dis/connect to signalling server.")
59   Возвращает true
62 Если (*bIsStateChanged.Get() == true)
64   Вызывает UE_LOGF(LogPixelStreaming2RTC, Log, "Streamer is Disconnected as expected")
65   Возвращает true
68 Возвращает false
```

<a id="sym-469067"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 71 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FWaitForServerOrTimeout,TSharedPtr<UE::PixelStreaming2Servers::IServer>,Server)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-469068"></a>

## UE::PixelStreaming2::FWaitForServerOrTimeout::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 72 · function

```
bool UE::PixelStreaming2::FWaitForServerOrTimeout::Update()
```

AST · строки 72–75

```
74 Возвращает Server->IsTimedOut() || Server->IsReady()
```

<a id="sym-469069"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 77 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FDisconnectStreamer,TSharedPtr<IPixelStreaming2Streamer>,Streamer)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-469070"></a>

## UE::PixelStreaming2::FDisconnectStreamer::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 78 · function

```
bool UE::PixelStreaming2::FDisconnectStreamer::Update()
```

AST · строки 78–82

```
80 Вызывает Streamer->StopStreaming()
81 Возвращает true
```

<a id="sym-469071"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 84 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FCleanupServer,TSharedPtr<UE::PixelStreaming2Servers::IServer>,Server)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-469072"></a>

## UE::PixelStreaming2::FCleanupServer::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 85 · function

```
bool UE::PixelStreaming2::FCleanupServer::Update()
```

AST · строки 85–90

```
87 Вызывает Server->Stop()
88 Вызывает Server.Reset()
89 Возвращает true
```

<a id="sym-469073"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 92 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FCleanupStreamer,TSharedPtr<IPixelStreaming2Streamer>,Streamer)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-469074"></a>

## UE::PixelStreaming2::FCleanupStreamer::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 93 · function

```
bool UE::PixelStreaming2::FCleanupStreamer::Update()
```

AST · строки 93–98

```
95 Вызывает Streamer->StopStreaming()
96 Вызывает Streamer.Reset()
97 Возвращает true
```

<a id="sym-469075"></a>

## UE::PixelStreaming2::FCheckNumConnected::FCheckNumConnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 103 · function

```
UE::PixelStreaming2::FCheckNumConnected::FCheckNumConnected(double InTimeoutSeconds,TSharedPtr<UE::PixelStreaming2Servers::IServer> InSignallingServer,uint16 InNumExpected)
```

AST · строки 103–112

```
106 Инициализирует — : TimeoutSeconds(InTimeoutSeconds) , SignallingServer(InSignallingServer) , NumExpected(InNumExpected) , bRequestedNumStreamers(false) , bHasNumStreamers(false) , NumStreamers(0)
112 Пустое тело функции.
```

<a id="sym-469076"></a>

## UE::PixelStreaming2::FCheckNumConnected::~FCheckNumConnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 113 · prototype

```
UE::PixelStreaming2::FCheckNumConnected::~FCheckNumConnected()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469077"></a>

## UE::PixelStreaming2::FCheckNumConnected::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 114 · prototype

```
bool UE::PixelStreaming2::FCheckNumConnected::Update()
```

[Разбор связанной реализации](symbols-0470.md#sym-469078)

<a id="sym-469078"></a>

## UE::PixelStreaming2::FCheckNumConnected::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 125 · function

```
bool UE::PixelStreaming2::FCheckNumConnected::Update()
```

AST · строки 125–164

```
127 Если (!bRequestedNumStreamers)
129   Записывает в bRequestedNumStreamers значение true
130   Вызывает SignallingServer->GetNumStreamers([this](uint16 InNumStreamers) { NumStreamers = InNumStreamers; bHasNumStreamers = true; })
136 Если (bHasNumStreamers)
138   Если (NumStreamers == NumExpected)
140     Вызывает UE_LOGF(LogPixelStreaming2RTC, Log, "Expected %d streamers and found %d", NumExpected, NumStreamers)
141     Возвращает true
143   Иначе
145     Записывает в bRequestedNumStreamers значение false
149 Объявляет — double DeltaTime = FPlatformTime::Seconds() - StartTime;
150 Если (DeltaTime > TimeoutSeconds)
152   Если (bHasNumStreamers)
154     Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Expected %d streamers but found %d", NumExpected, NumStreamers)
156   Иначе
158     Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Timed out waiting for number of streamers to be retrieved.")
160   Возвращает true
163 Возвращает false
```

<a id="sym-469079"></a>

## UE::PixelStreaming2::FCheckNumConnected::Update::__anon33c5b23c0102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 130 · function

```
UE::PixelStreaming2::FCheckNumConnected::Update::__anon33c5b23c0102(uint16 InNumStreamers)
```

Лямбда AST · строки 130–133

```
130 Захват лямбды — [this]
131 Записывает в NumStreamers значение InNumStreamers
132 Записывает в bHasNumStreamers значение true
```

<a id="sym-469080"></a>

## UE::PixelStreaming2::FPS2MultipleSignallingConnectionsTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 167 · function

```
bool UE::PixelStreaming2::FPS2MultipleSignallingConnectionsTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 167–234

```
169 Вызывает UE_LOGF(LogPixelStreaming2RTC, Log, "----------- ConnectAndDisconnectMultipleStreamersEmbeddedCirrus -----------")
171 Объявляет — int32 StreamerPort = TestUtils::NextStreamerPort();
172 Объявляет — const int HttpPort = 85;
174 Объявляет — TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = UE::PixelStreaming2Servers::MakeSignallingServer();
175 Объявляет — UE::PixelStreaming2Servers::FLaunchArgs LaunchArgs;
176 Записывает в LaunchArgs.bPollUntilReady значение true
177 Записывает в LaunchArgs.ReconnectionTimeoutSeconds значение 30.0f
178 Записывает в LaunchArgs.ReconnectionIntervalSeconds значение 2.0f
179 Записывает в LaunchArgs.ProcessArgs значение FString::Printf(TEXT("--HttpPort=%d --StreamerPort=%d"), HttpPort, StreamerPort)
181 Вызывает SignallingServer->OnReady.AddLambda([this](TMap<UE::PixelStreaming2Servers::EEndpoint, FURL> Endpoints) { TestTrue("Got server OnReady.", true); })
185 Вызывает SignallingServer->OnFailedToReady.AddLambda([this]() { TestTrue("Server was not ready.", false); })
189 Объявляет — bool bLaunched = SignallingServer->Launch(LaunchArgs);
190 Вызывает UE_LOGF(LogPixelStreaming2RTC, Log, "Embedded cirrus launched: %ls", bLaunched ? TEXT("true") : TEXT("false"))
191 Вызывает TestTrue("Embedded cirrus launched.", bLaunched)
193 Если (!bLaunched)
195   Возвращает false
199 Объявляет — FString StreamerName1 = FString("Streamer1");
200 Объявляет — FString StreamerName2 = FString("Streamer2");
201 Объявляет — TSharedPtr<IPixelStreaming2Streamer> Streamer1 = CreateStreamer(StreamerName1, StreamerPort);
202 Объявляет — TSharedPtr<IPixelStreaming2Streamer> Streamer2 = CreateStreamer(StreamerName2, StreamerPort);
204 Объявляет — TSharedPtr<bool> stream1Connected = MakeShared<bool>(false);
205 Объявляет — TSharedPtr<bool> stream2Connected = MakeShared<bool>(false);
206 Объявляет — TSharedPtr<bool> stream1Disconnected = MakeShared<bool>(false);
207 Объявляет — TSharedPtr<bool> stream2Disconnected = MakeShared<bool>(false);
208 Вызывает Streamer1->OnStreamingStarted().AddLambda([stream1Connected](IPixelStreaming2Streamer*) { *stream1Connected.Get() = true; })
209 Вызывает Streamer2->OnStreamingStarted().AddLambda([stream2Connected](IPixelStreaming2Streamer*) { *stream2Connected.Get() = true; })
210 Вызывает Streamer1->OnStreamingStopped().AddLambda([stream1Disconnected](IPixelStreaming2Streamer*) { *stream1Disconnected.Get() = true; })
211 Вызывает Streamer2->OnStreamingStopped().AddLambda([stream2Disconnected](IPixelStreaming2Streamer*) { *stream2Disconnected.Get() = true; })
213 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([Streamer1]() { Streamer1->StartStreaming(); }))
214 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([Streamer2]() { Streamer2->StartStreaming(); }))
216 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForServerOrTimeout(SignallingServer))
217 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForStreamConnected(5.0f, Streamer1, stream1Connected, stream1Disconnected))
218 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForStreamConnected(5.0f, Streamer2, stream2Connected, stream2Disconnected))
219 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckNumConnected(5.0f, SignallingServer, 2))
221 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FDisconnectStreamer(Streamer1))
222 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForStreamDisconnected(5.0f, Streamer1, stream1Disconnected))
223 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckNumConnected(5.0f, SignallingServer, 1))
225 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FDisconnectStreamer(Streamer2))
226 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForStreamDisconnected(5.0f, Streamer2, stream2Disconnected))
227 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckNumConnected(5.0f, SignallingServer, 0))
229 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCleanupStreamer(Streamer1))
230 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCleanupStreamer(Streamer2))
231 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCleanupServer(SignallingServer))
233 Возвращает true
```

<a id="sym-469081"></a>

## UE::PixelStreaming2::FPS2MultipleSignallingConnectionsTest::RunTest::__anon33c5b23c0202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 181 · function

```
UE::PixelStreaming2::FPS2MultipleSignallingConnectionsTest::RunTest::__anon33c5b23c0202(TMap<UE::PixelStreaming2Servers::EEndpoint, FURL> Endpoints)
```

Лямбда AST · строки 181–183

```
181 Захват лямбды — [this]
182 Вызывает TestTrue("Got server OnReady.", true)
```

<a id="sym-469082"></a>

## UE::PixelStreaming2::FPS2MultipleSignallingConnectionsTest::RunTest::__anon33c5b23c0302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 185 · function

```
UE::PixelStreaming2::FPS2MultipleSignallingConnectionsTest::RunTest::__anon33c5b23c0302()
```

Лямбда AST · строки 185–187

```
185 Захват лямбды — [this]
186 Вызывает TestTrue("Server was not ready.", false)
```

<a id="sym-469083"></a>

## UE::PixelStreaming2::FPS2MultipleSignallingConnectionsTest::RunTest::__anon33c5b23c0402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 208 · function

```
UE::PixelStreaming2::FPS2MultipleSignallingConnectionsTest::RunTest::__anon33c5b23c0402(IPixelStreaming2Streamer*)
```

Лямбда AST · строки 208–208

```
208 Захват лямбды — [stream1Connected]
208 Записывает в *stream1Connected.Get() значение true
```

<a id="sym-469084"></a>

## UE::PixelStreaming2::FPS2MultipleSignallingConnectionsTest::RunTest::__anon33c5b23c0502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 209 · function

```
UE::PixelStreaming2::FPS2MultipleSignallingConnectionsTest::RunTest::__anon33c5b23c0502(IPixelStreaming2Streamer*)
```

Лямбда AST · строки 209–209

```
209 Захват лямбды — [stream2Connected]
209 Записывает в *stream2Connected.Get() значение true
```

<a id="sym-469085"></a>

## UE::PixelStreaming2::FPS2MultipleSignallingConnectionsTest::RunTest::__anon33c5b23c0602

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 210 · function

```
UE::PixelStreaming2::FPS2MultipleSignallingConnectionsTest::RunTest::__anon33c5b23c0602(IPixelStreaming2Streamer*)
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — [stream1Disconnected]
210 Записывает в *stream1Disconnected.Get() значение true
```

<a id="sym-469086"></a>

## UE::PixelStreaming2::FPS2MultipleSignallingConnectionsTest::RunTest::__anon33c5b23c0702

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 211 · function

```
UE::PixelStreaming2::FPS2MultipleSignallingConnectionsTest::RunTest::__anon33c5b23c0702(IPixelStreaming2Streamer*)
```

Лямбда AST · строки 211–211

```
211 Захват лямбды — [stream2Disconnected]
211 Записывает в *stream2Disconnected.Get() значение true
```

<a id="sym-469087"></a>

## UE::PixelStreaming2::FPS2MultipleSignallingConnectionsTest::RunTest::__anon33c5b23c0802

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 213 · function

```
UE::PixelStreaming2::FPS2MultipleSignallingConnectionsTest::RunTest::__anon33c5b23c0802()
```

Лямбда AST · строки 213–213

```
213 Захват лямбды — [Streamer1]
213 Вызывает Streamer1->StartStreaming()
```

<a id="sym-469088"></a>

## UE::PixelStreaming2::FPS2MultipleSignallingConnectionsTest::RunTest::__anon33c5b23c0902

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 214 · function

```
UE::PixelStreaming2::FPS2MultipleSignallingConnectionsTest::RunTest::__anon33c5b23c0902()
```

Лямбда AST · строки 214–214

```
214 Захват лямбды — [Streamer2]
214 Вызывает Streamer2->StartStreaming()
```

<a id="sym-469089"></a>

## UE::PixelStreaming2::FPS2ProtocolTestAddMessage::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/ProtocolTest.cpp, строка 19 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2ProtocolTestAddMessage,"System.Plugins.PixelStreaming2.FPS2ProtocolTestAddMessage",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2ProtocolTestAddMessage::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 19–93

```
22 Вызывает SetCodec(EVideoCodec::VP8)
24 Объявляет — int32 StreamerPort = TestUtils::NextStreamerPort();
25 Объявляет — int32 PlayerPort = TestUtils::NextPlayerPort();
27 Объявляет — TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = CreateSignallingServer(StreamerPort, PlayerPort);
29 Объявляет — FString StreamerName(FString::Printf(TEXT("MockStreamer%d"), StreamerPort));
30 Объявляет — TSharedPtr<IPixelStreaming2Streamer> Streamer = CreateStreamer(StreamerName, StreamerPort);
31 Объявляет — TSharedPtr<IPixelStreaming2InputHandler> InputHandler = Streamer->GetInputHandler().Pin();
33 Объявляет — const FString CustomMessageName = FString(TEXT("CustomMessage"));
36 Объявляет — TSharedPtr<IPixelStreaming2InputMessage> Message = InputHandler->GetToStreamerProtocol()->Add(CustomMessageName, { EPixelStreaming2MessageTypes::Uint16 });
38 Объявляет — const TFunction<void(FString, FMemoryReader)> Handler = [this](FString, FMemoryReader Ar) { /* Do nothing */ };
40 Вызывает InputHandler->RegisterMessageHandler(CustomMessageName, Handler)
42 Объявляет — TSharedPtr<FMockPlayer> Player = CreatePlayer();
43 Вызывает Player->GetToStreamerProtocol()->Add(CustomMessageName, { EPixelStreaming2MessageTypes::Uint16 })
44 Объявляет — TSharedPtr<FMockVideoSink> VideoSink = Player->GetVideoSink();
46 Объявляет — TSharedPtr<bool> bComplete = MakeShared<bool>(false);
47 Объявляет — TFunction<void(const TArray<uint8>&)> Callback = [bComplete, CustomMessageName](const TArray<uint8>& RawBuffer) { const uint8 Type = RawBuffer[0]; if (Type == 255 && RawBuffer.Num() > 1) { const size_t DescriptorSize = (RawBuffer.Num() - 1) / sizeof(TCHAR); const TCHAR* DescPtr = reinterpret_cast<const TCHAR*>(RawBuffer.GetData() + 1); const FString JsonRaw(DescriptorSize, DescPtr); TSharedPtr<FJsonObject> JsonParsed; TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(JsonRaw); if (FJsonSerializer::Deserialize(JsonReader, JsonParsed)) { double Direction = JsonParsed->GetNumberField(TEXT("Direction")); if (!(Direction == static_cast<double>(EPixelStreaming2MessageDirection::ToStreamer))) { return; } if (JsonParsed->HasField(CustomMessageName)) { *bComplete.Get() = true; } else { UE_LOGF(LogPixelStreaming2RTC, Error, "Expected custom message definition to be in the received protocol."); } } } };
77 Объявляет — TSharedPtr<bool> bStreamingStarted = MakeShared<bool>(false);
78 Вызывает Streamer->OnStreamingStarted().AddLambda([bStreamingStarted](IPixelStreaming2Streamer*) { *(bStreamingStarted.Get()) = true; })
82 Вызывает Player->OnMessageReceived.AddLambda(Callback)
84 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([Streamer]() { Streamer->StartStreaming(); }))
85 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckLambdaOrTimeout(TEXT("check streaming started"), [bStreamingStarted]() { return *bStreamingStarted.Get(); }, 5.0))
86 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([Player, PlayerPort, StreamerName]() { Player->Connect(PlayerPort, StreamerName); }))
87 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckLambdaOrTimeout(TEXT("check player connected"), [Player]() { return Player->IsConnected(); }, 5.0))
88 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForDataChannelOrTimeout(5.0, Player))
89 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FSendCustomMessageToStreamer(Player, CustomMessageName, 1337))
90 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForDataChannelMessageOrTimeout(15.0, Player, Callback, bComplete))
91 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCleanupAllPlayers(SignallingServer, Streamer, { Player }))
92 Возвращает true
```

<a id="sym-469090"></a>

## UE::PixelStreaming2::FPS2ProtocolTestAddMessage::RunTest::__anonea1709d70102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/ProtocolTest.cpp, строка 38 · function

```
UE::PixelStreaming2::FPS2ProtocolTestAddMessage::RunTest::__anonea1709d70102(FString, FMemoryReader Ar)
```

Лямбда AST · строки 38–38

```
38 Захват лямбды — [this]
38 Пустое тело функции.
```

<a id="sym-469091"></a>

## UE::PixelStreaming2::FPS2ProtocolTestAddMessage::RunTest::__anonea1709d70202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/ProtocolTest.cpp, строка 47 · function

```
UE::PixelStreaming2::FPS2ProtocolTestAddMessage::RunTest::__anonea1709d70202(const TArray<uint8>& RawBuffer)
```

Лямбда AST · строки 47–75

```
47 Захват лямбды — [bComplete, CustomMessageName]
48 Объявляет — const uint8 Type = RawBuffer[0];
49 Если (Type == 255 && RawBuffer.Num() > 1)
51   Объявляет — const size_t DescriptorSize = (RawBuffer.Num() - 1) / sizeof(TCHAR);
52   Объявляет — const TCHAR* DescPtr = reinterpret_cast<const TCHAR*>(RawBuffer.GetData() + 1);
53   Объявляет — const FString JsonRaw(DescriptorSize, DescPtr);
55   Объявляет — TSharedPtr<FJsonObject> JsonParsed;
56   Объявляет — TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(JsonRaw);
57   Если (FJsonSerializer::Deserialize(JsonReader, JsonParsed))
59     Объявляет — double Direction = JsonParsed->GetNumberField(TEXT("Direction"));
60     Если (!(Direction == static_cast<double>(EPixelStreaming2MessageDirection::ToStreamer)))
62       Завершает вызов без значения
65     Если (JsonParsed->HasField(CustomMessageName))
67       Записывает в *bComplete.Get() значение true
69     Иначе
71       Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Expected custom message definition to be in the received protocol.")
```

<a id="sym-469092"></a>

## UE::PixelStreaming2::FPS2ProtocolTestAddMessage::RunTest::__anonea1709d70302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/ProtocolTest.cpp, строка 78 · function

```
UE::PixelStreaming2::FPS2ProtocolTestAddMessage::RunTest::__anonea1709d70302(IPixelStreaming2Streamer*)
```

Лямбда AST · строки 78–80

```
78 Захват лямбды — [bStreamingStarted]
79 Записывает в *(bStreamingStarted.Get()) значение true
```

<a id="sym-469093"></a>

## UE::PixelStreaming2::FPS2ProtocolTestAddMessage::RunTest::__anonea1709d70402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/ProtocolTest.cpp, строка 84 · function

```
UE::PixelStreaming2::FPS2ProtocolTestAddMessage::RunTest::__anonea1709d70402()
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — [Streamer]
84 Вызывает Streamer->StartStreaming()
```

<a id="sym-469094"></a>

## UE::PixelStreaming2::FPS2ProtocolTestAddMessage::RunTest::__anonea1709d70502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/ProtocolTest.cpp, строка 85 · function

```
UE::PixelStreaming2::FPS2ProtocolTestAddMessage::RunTest::__anonea1709d70502()
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [bStreamingStarted]
85 Возвращает *bStreamingStarted.Get()
```

<a id="sym-469095"></a>

## UE::PixelStreaming2::FPS2ProtocolTestAddMessage::RunTest::__anonea1709d70602

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/ProtocolTest.cpp, строка 86 · function

```
UE::PixelStreaming2::FPS2ProtocolTestAddMessage::RunTest::__anonea1709d70602()
```

Лямбда AST · строки 86–86

```
86 Захват лямбды — [Player, PlayerPort, StreamerName]
86 Вызывает Player->Connect(PlayerPort, StreamerName)
```

<a id="sym-469096"></a>

## UE::PixelStreaming2::FPS2ProtocolTestAddMessage::RunTest::__anonea1709d70702

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/ProtocolTest.cpp, строка 87 · function

```
UE::PixelStreaming2::FPS2ProtocolTestAddMessage::RunTest::__anonea1709d70702()
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — [Player]
87 Возвращает Player->IsConnected()
```

<a id="sym-469097"></a>

## UE::PixelStreaming2::FPS2ProtocolTestUseCustomMessage::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/ProtocolTest.cpp, строка 96 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2ProtocolTestUseCustomMessage,"System.Plugins.PixelStreaming2.FPS2ProtocolTestUseCustomMessage",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2ProtocolTestUseCustomMessage::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 96–145

```
99 Вызывает SetCodec(EVideoCodec::VP8)
101 Объявляет — int32 StreamerPort = TestUtils::NextStreamerPort();
102 Объявляет — int32 PlayerPort = TestUtils::NextPlayerPort();
104 Объявляет — TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = CreateSignallingServer(StreamerPort, PlayerPort);
106 Объявляет — FString StreamerName(FString::Printf(TEXT("MockStreamer%d"), StreamerPort));
107 Объявляет — TSharedPtr<IPixelStreaming2Streamer> Streamer = CreateStreamer(StreamerName, StreamerPort);
108 Объявляет — TSharedPtr<IPixelStreaming2InputHandler> InputHandler = Streamer->GetInputHandler().Pin();
111 Объявляет — const FString CustomMessageName = FString(TEXT("CustomMessage"));
112 Объявляет — TSharedPtr<IPixelStreaming2InputMessage> Message = InputHandler->GetToStreamerProtocol()->Add(CustomMessageName, { EPixelStreaming2MessageTypes::Uint16 });
115 Объявляет — TSharedPtr<bool> bComplete = MakeShared<bool>(false);
116 Объявляет — const TFunction<void(FString, FMemoryReader)> Handler = [this, bComplete](FString, FMemoryReader Ar) { *bComplete.Get() = true; uint16 Out; Ar << Out; TestTrue(TEXT("Expected message content to be 1337."), Out == 1337); };
123 Вызывает InputHandler->RegisterMessageHandler(CustomMessageName, Handler)
125 Объявляет — TFunction<void(const TArray<uint8>&)> Callback = [](const TArray<uint8>&) { /* Do nothing */ };
127 Объявляет — TSharedPtr<FMockPlayer> Player = CreatePlayer();
128 Вызывает Player->GetToStreamerProtocol()->Add(CustomMessageName, { EPixelStreaming2MessageTypes::Uint16 })
129 Объявляет — TSharedPtr<FMockVideoSink> VideoSink = Player->GetVideoSink();
131 Объявляет — TSharedPtr<bool> bStreamingStarted = MakeShared<bool>(false);
132 Вызывает Streamer->OnStreamingStarted().AddLambda([bStreamingStarted](IPixelStreaming2Streamer*) { *(bStreamingStarted.Get()) = true; })
136 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([Streamer]() { Streamer->StartStreaming(); }))
137 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckLambdaOrTimeout(TEXT("check streaming started"), [bStreamingStarted]() { return *bStreamingStarted.Get(); }, 5.0))
138 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([Player, PlayerPort, StreamerName]() { Player->Connect(PlayerPort, StreamerName); }))
139 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckLambdaOrTimeout(TEXT("check player connected"), [Player]() { return Player->IsConnected(); }, 5.0))
140 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForDataChannelOrTimeout(5.0, Player))
141 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FSendCustomMessageToStreamer(Player, CustomMessageName, 1337))
142 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForDataChannelMessageOrTimeout(15.0, Player, Callback, bComplete))
143 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCleanupAllPlayers(SignallingServer, Streamer, { Player }))
144 Возвращает true
```

<a id="sym-469098"></a>

## UE::PixelStreaming2::FPS2ProtocolTestUseCustomMessage::RunTest::__anonea1709d70802

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/ProtocolTest.cpp, строка 116 · function

```
UE::PixelStreaming2::FPS2ProtocolTestUseCustomMessage::RunTest::__anonea1709d70802(FString, FMemoryReader Ar)
```

Лямбда AST · строки 116–121

```
116 Захват лямбды — [this, bComplete]
117 Записывает в *bComplete.Get() значение true
118 Объявляет — uint16 Out;
119 Операция — Ar << Out
120 Вызывает TestTrue(TEXT("Expected message content to be 1337."), Out == 1337)
```

<a id="sym-469099"></a>

## UE::PixelStreaming2::FPS2ProtocolTestUseCustomMessage::RunTest::__anonea1709d70902

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/ProtocolTest.cpp, строка 125 · function

```
UE::PixelStreaming2::FPS2ProtocolTestUseCustomMessage::RunTest::__anonea1709d70902(const TArray<uint8>&)
```

Лямбда AST · строки 125–125

```
125 Захват лямбды — []
125 Пустое тело функции.
```

<a id="sym-469100"></a>

## UE::PixelStreaming2::FPS2ProtocolTestUseCustomMessage::RunTest::__anonea1709d70a02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/ProtocolTest.cpp, строка 132 · function

```
UE::PixelStreaming2::FPS2ProtocolTestUseCustomMessage::RunTest::__anonea1709d70a02(IPixelStreaming2Streamer*)
```

Лямбда AST · строки 132–134

```
132 Захват лямбды — [bStreamingStarted]
133 Записывает в *(bStreamingStarted.Get()) значение true
```

<a id="sym-469101"></a>

## UE::PixelStreaming2::FPS2ProtocolTestUseCustomMessage::RunTest::__anonea1709d70b02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/ProtocolTest.cpp, строка 136 · function

```
UE::PixelStreaming2::FPS2ProtocolTestUseCustomMessage::RunTest::__anonea1709d70b02()
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [Streamer]
136 Вызывает Streamer->StartStreaming()
```

<a id="sym-469102"></a>

## UE::PixelStreaming2::FPS2ProtocolTestUseCustomMessage::RunTest::__anonea1709d70c02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/ProtocolTest.cpp, строка 137 · function

```
UE::PixelStreaming2::FPS2ProtocolTestUseCustomMessage::RunTest::__anonea1709d70c02()
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — [bStreamingStarted]
137 Возвращает *bStreamingStarted.Get()
```

<a id="sym-469103"></a>

## UE::PixelStreaming2::FPS2ProtocolTestUseCustomMessage::RunTest::__anonea1709d70d02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/ProtocolTest.cpp, строка 138 · function

```
UE::PixelStreaming2::FPS2ProtocolTestUseCustomMessage::RunTest::__anonea1709d70d02()
```

Лямбда AST · строки 138–138

```
138 Захват лямбды — [Player, PlayerPort, StreamerName]
138 Вызывает Player->Connect(PlayerPort, StreamerName)
```

<a id="sym-469104"></a>

## UE::PixelStreaming2::FPS2ProtocolTestUseCustomMessage::RunTest::__anonea1709d70e02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/ProtocolTest.cpp, строка 139 · function

```
UE::PixelStreaming2::FPS2ProtocolTestUseCustomMessage::RunTest::__anonea1709d70e02()
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — [Player]
139 Возвращает Player->IsConnected()
```

<a id="sym-469105"></a>

## UE::PixelStreaming2::TestUtils::NextStreamerPort

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.cpp, строка 21 · function

```
int32 UE::PixelStreaming2::TestUtils::NextStreamerPort()
```

AST · строки 21–27

```
24 Объявляет — static int NextStreamerPort = 49152;
25 Записывает в NextStreamerPort значение GetNextAvailablePort(NextStreamerPort)
26 Возвращает NextStreamerPort
```

<a id="sym-469106"></a>

## UE::PixelStreaming2::TestUtils::NextPlayerPort

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.cpp, строка 29 · function

```
int32 UE::PixelStreaming2::TestUtils::NextPlayerPort()
```

AST · строки 29–35

```
32 Объявляет — static int NextPlayerPort = 57344;
33 Записывает в NextPlayerPort значение GetNextAvailablePort(NextPlayerPort)
34 Возвращает NextPlayerPort
```

<a id="sym-469107"></a>

## UE::PixelStreaming2::FWaitSeconds::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.cpp, строка 39 · function

```
bool UE::PixelStreaming2::FWaitSeconds::Update()
```

AST · строки 39–47

```
41 Объявляет — double DeltaTime = FPlatformTime::Seconds() - StartTime;
42 Если (DeltaTime > WaitSeconds)
44   Возвращает true
46 Возвращает false
```

<a id="sym-469108"></a>

## UE::PixelStreaming2::FSendSolidColorFrame::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.cpp, строка 49 · function

```
bool UE::PixelStreaming2::FSendSolidColorFrame::Update()
```

AST · строки 49–71

```
51 Объявляет — TSharedPtr<FPixelCaptureBufferI420> Buffer = MakeShared<FPixelCaptureBufferI420>(FrameConfig.Width, FrameConfig.Height);
53 Объявляет — uint8_t* yData = Buffer->GetMutableDataY();
54 Объявляет — uint8_t* uData = Buffer->GetMutableDataU();
55 Объявляет — uint8_t* vData = Buffer->GetMutableDataV();
56 Цикл — for (int y = 0; y < Buffer->GetHeight(); ++y)
58   Цикл — for (int x = 0; x < Buffer->GetWidth(); ++x)
60     Объявляет — const int x2 = x / 2;
61     Объявляет — const int y2 = y / 2;
63     Записывает в yData[x + (y * Buffer->GetStrideY())] значение FrameConfig.Y
64     Записывает в uData[x2 + (y2 * Buffer->GetStrideUV())] значение FrameConfig.U
65     Записывает в vData[x2 + (y2 * Buffer->GetStrideUV())] значение FrameConfig.V
69 Вызывает VideoProducer->PushFrame(FPixelCaptureInputFrameI420(Buffer))
70 Возвращает true
```

<a id="sym-469109"></a>

## UE::PixelStreaming2::FSendCustomMessageToStreamer::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.cpp, строка 73 · function

```
bool UE::PixelStreaming2::FSendCustomMessageToStreamer::Update()
```

AST · строки 73–89

```
75 Вызывает UE_LOGF(LogPixelStreaming2RTC, Log, "FSendCustomMessageToStreamer: %ls", *MessageType)
76 Если (Player->DataChannelAvailable())
78   Если (!Player->SendMessage(MessageType, Body))
80     Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Data channel send message failed.")
83 Иначе
85   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "No DataChannel on player.")
88 Возвращает true
```

<a id="sym-469110"></a>

## UE::PixelStreaming2::FSendDataChannelMessageToStreamer::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.cpp, строка 91 · function

```
bool UE::PixelStreaming2::FSendDataChannelMessageToStreamer::Update()
```

AST · строки 91–107

```
93 Вызывает UE_LOGF(LogPixelStreaming2RTC, Log, "SendDataChannelMessageToStreamer: %ls, %ls", *MessageType, *Body)
94 Если (Player->DataChannelAvailable())
96   Если (!Player->SendMessage(MessageType, Body))
98     Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Data channel send message failed.")
101 Иначе
103   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "No DataChannel on player.")
106 Возвращает true
```

<a id="sym-469111"></a>

## UE::PixelStreaming2::FSendDataChannelMessageFromStreamer::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.cpp, строка 109 · function

```
bool UE::PixelStreaming2::FSendDataChannelMessageFromStreamer::Update()
```

AST · строки 109–122

```
111 Вызывает UE_LOGF(LogPixelStreaming2RTC, Log, "SendDataChannelMessageFromStreamer: %ls, %ls", *MessageType, *Body)
112 Если (Streamer)
114   Вызывает Streamer->SendAllPlayersMessage(MessageType, Body)
116 Иначе
118   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "No DataChannel on player.")
121 Возвращает true
```

<a id="sym-469112"></a>

## UE::PixelStreaming2::FWaitForFrameReceived::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.cpp, строка 124 · function

```
bool UE::PixelStreaming2::FWaitForFrameReceived::Update()
```

AST · строки 124–203

```
126 Если (VideoSink && VideoSink->HasReceivedFrame())
128   Вызывает UE_LOGF(LogPixelStreaming2RTC, Log, "Successfully received streamed frame.")
130   Объявляет — TRefCountPtr<EpicRtcVideoBufferInterface> Buffer = VideoSink->GetReceivedBuffer();
132   Объявляет — FString WidthTestString = FString::Printf(TEXT("Expected frame res=%dx%d, actual res=%dx%d"), FrameConfig.Width, FrameConfig.Height, Buffer->GetWidth(), Buffer->GetHeight());
138   Если (FrameConfig.Width != Buffer->GetWidth() || FrameConfig.Height != Buffer->GetHeight())
140     Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "%ls", *WidthTestString)
142   Иначе
144     Вызывает UE_LOGF(LogPixelStreaming2RTC, Log, "%ls", *WidthTestString)
147   Объявляет — FEpicRtcVideoBuffer* const BaseFrameBuffer = static_cast<FEpicRtcVideoBuffer*>(Buffer.GetReference());
148   Если (!BaseFrameBuffer)
150     Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Invalid frame buffer")
151     Возвращает true
154   Если (BaseFrameBuffer->GetBufferFormat() != PixelCaptureBufferFormat::FORMAT_I420)
156     Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Invalid Pixel Format")
157     Возвращает true
160   Объявляет — uint8_t* DataY = reinterpret_cast<uint8_t*>(Buffer->GetData());
161   Объявляет — uint8_t* DataU = DataY + Buffer->GetWidth() * Buffer->GetHeight();
162   Объявляет — uint8_t* DataV = DataU + ((Buffer->GetWidth() + 1) / 2) * ((Buffer->GetHeight() + 1) / 2);
167   Объявляет — FString PixelTestString = FString::Printf(TEXT("Expected solid color frame.| Expect: Y=%d, Actual: Y=%d | Expected: U=%d, Actual: U=%d | Expected: V=%d, Actual: V=%d"), FrameConfig.Y, DataY[0], FrameConfig.U, DataU[0], FrameConfig.V, DataV[0]);
175   Объявляет — const int YDelta = FMath::Max(FrameConfig.Y, DataY[0]) - FMath::Min(FrameConfig.Y, DataY[0]);
176   Объявляет — const int UDelta = FMath::Max(FrameConfig.U, DataU[0]) - FMath::Min(FrameConfig.U, DataU[0]);
177   Объявляет — const int VDelta = FMath::Max(FrameConfig.V, DataV[0]) - FMath::Min(FrameConfig.V, DataV[0]);
178   Объявляет — const int Tolerance = 10;
181   Если (YDelta > Tolerance || UDelta > Tolerance || VDelta > Tolerance)
183     Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "%ls", *PixelTestString)
185   Иначе
187     Вызывает UE_LOGF(LogPixelStreaming2RTC, Log, "%ls", *PixelTestString)
191   Вызывает VideoSink->ResetReceivedFrame()
193   Возвращает true
196 Объявляет — double DeltaTime = FPlatformTime::Seconds() - StartTime;
197 Если (DeltaTime > TimeoutSeconds)
199   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Timed out waiting to receive a frame of video through the video sink.")
200   Возвращает true
202 Возвращает false
```

<a id="sym-469113"></a>

## UE::PixelStreaming2::FWaitForDataChannelOrTimeout::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.cpp, строка 205 · function

```
bool UE::PixelStreaming2::FWaitForDataChannelOrTimeout::Update()
```

AST · строки 205–219

```
207 Если (OutPlayer->DataChannelAvailable())
209   Возвращает true
212 Объявляет — double DeltaTime = FPlatformTime::Seconds() - StartTime;
213 Если (DeltaTime > TimeoutSeconds)
215   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Timed out waiting to data channel to be available.")
216   Возвращает true
218 Возвращает false
```

<a id="sym-469114"></a>

## UE::PixelStreaming2::FWaitForDataChannelMessageOrTimeout::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.cpp, строка 221 · function

```
bool UE::PixelStreaming2::FWaitForDataChannelMessageOrTimeout::Update()
```

AST · строки 221–230

```
223 Объявляет — double DeltaTime = FPlatformTime::Seconds() - StartTime;
224 Если (DeltaTime > TimeoutSeconds)
226   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Player timed out waiting for a datachannel message.")
227   Возвращает true
229 Возвращает *bComplete.Get()
```

<a id="sym-469115"></a>

## UE::PixelStreaming2::FWaitForBoolOrTimeout::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.cpp, строка 232 · function

```
bool UE::PixelStreaming2::FWaitForBoolOrTimeout::Update()
```

AST · строки 232–249

```
234 Объявляет — double DeltaTime = FPlatformTime::Seconds() - StartTime;
235 Если (DeltaTime > WaitSeconds)
237   Если ((*bCheck.Get()) != bExpectedValue)
239     Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "{0} failed. Expected [{1}] but got [{2}]", CheckName, bExpectedValue, *bCheck.Get())
241   Возвращает true
244 Если ((*bCheck.Get()) == bExpectedValue)
246   Возвращает true
248 Возвращает false
```

<a id="sym-469116"></a>

## UE::PixelStreaming2::FCleanupAllPlayers::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.cpp, строка 251 · function

```
bool UE::PixelStreaming2::FCleanupAllPlayers::Update()
```

AST · строки 251–285

```
253 Объявляет — bool bPlayersReset = false;
254 Перебор — for (TSharedPtr<FMockPlayer>& Player : OutPlayers)
256   Если (Player)
258     Вызывает Player.Reset()
259     Записывает в bPlayersReset значение true
263 Если (bPlayersReset)
266   Возвращает false
269 Если (OutStreamer)
271   Вызывает OutStreamer->StopStreaming()
272   Вызывает OutStreamer.Reset()
275 Если (OutSignallingServer)
277   Вызывает OutSignallingServer->Stop()
278   Вызывает OutSignallingServer.Reset()
282 Вызывает SetMediaDirection(EMediaType::Audio, EMediaDirection::Bidirectional)
283 Вызывает SetMediaDirection(EMediaType::Video, EMediaDirection::Bidirectional)
284 Возвращает true
```

<a id="sym-469117"></a>

## UE::PixelStreaming2::FExecuteLambda::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.cpp, строка 287 · function

```
bool UE::PixelStreaming2::FExecuteLambda::Update()
```

AST · строки 287–291

```
289 Вызывает Func()
290 Возвращает true
```

<a id="sym-469118"></a>

## UE::PixelStreaming2::FCheckLambdaOrTimeout::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.cpp, строка 293 · function

```
bool UE::PixelStreaming2::FCheckLambdaOrTimeout::Update()
```

AST · строки 293–303

```
295 Объявляет — const double DeltaTime = FPlatformTime::Seconds() - StartTime;
296 Если (DeltaTime > TimeoutSeconds)
298   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Timed out waiting for lambda [{0}] to return true.", CheckName)
299   Возвращает true
302 Возвращает Func()
```

<a id="sym-469119"></a>

## UE::PixelStreaming2::SetCodec

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.cpp, строка 307 · function

```
void UE::PixelStreaming2::SetCodec(EVideoCodec Codec)
```

AST · строки 307–313

```
310 Вызывает UE::PixelStreaming2::DoOnGameThreadAndWait(MAX_uint32, [Codec]() { UPixelStreaming2PluginSettings::CVarEncoderCodec.AsVariable()->Set(*UE::PixelStreaming2::GetCVarStringFromEnum(Codec)); })
```

<a id="sym-469120"></a>

## UE::PixelStreaming2::SetCodec::__anon0a410a360102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.cpp, строка 310 · function

```
UE::PixelStreaming2::SetCodec::__anon0a410a360102()
```

Лямбда AST · строки 310–312

```
310 Захват лямбды — [Codec]
311 Вызывает UPixelStreaming2PluginSettings::CVarEncoderCodec.AsVariable()->Set(*UE::PixelStreaming2::GetCVarStringFromEnum(Codec))
```

<a id="sym-469121"></a>

## UE::PixelStreaming2::SetMediaDirection

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.cpp, строка 315 · function

```
void UE::PixelStreaming2::SetMediaDirection(EMediaType MediaType,EMediaDirection Direction)
```

AST · строки 315–331

```
317 Объявляет — bool bTransmit = Direction == EMediaDirection::SendOnly || Direction == EMediaDirection::Bidirectional;
318 Объявляет — bool bReceive = Direction == EMediaDirection::RecvOnly || Direction == EMediaDirection::Bidirectional;
319 Вызывает DoOnGameThreadAndWait(MAX_uint32, [MediaType, bTransmit, bReceive]() { if (MediaType == EMediaType::Audio) { UPixelStreaming2PluginSettings::CVarWebRTCDisableTransmitAudio->SetWithCurrentPriority(!bTransmit); UPixelStreaming2PluginSettings::CVarWebRTCDisableReceiveAudio->SetWithCurrentPriority(!bReceive); } else if (MediaType == EMediaType::Video) { UPixelStreaming2PluginSettings::CVarWebRTCDisableTransmitVideo->SetWithCurrentPriority(!bTransmit); UPixelStreaming2PluginSettings::CVarWebRTCDisableReceiveVideo->SetWithCurrentPriority(!bReceive); } })
```

<a id="sym-469122"></a>

## UE::PixelStreaming2::SetMediaDirection::__anon0a410a360202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.cpp, строка 319 · function

```
UE::PixelStreaming2::SetMediaDirection::__anon0a410a360202()
```

Лямбда AST · строки 319–330

```
319 Захват лямбды — [MediaType, bTransmit, bReceive]
320 Если (MediaType == EMediaType::Audio)
322   Вызывает UPixelStreaming2PluginSettings::CVarWebRTCDisableTransmitAudio->SetWithCurrentPriority(!bTransmit)
323   Вызывает UPixelStreaming2PluginSettings::CVarWebRTCDisableReceiveAudio->SetWithCurrentPriority(!bReceive)
325 Иначе
325   Если (MediaType == EMediaType::Video)
327     Вызывает UPixelStreaming2PluginSettings::CVarWebRTCDisableTransmitVideo->SetWithCurrentPriority(!bTransmit)
328     Вызывает UPixelStreaming2PluginSettings::CVarWebRTCDisableReceiveVideo->SetWithCurrentPriority(!bReceive)
```

<a id="sym-469123"></a>

## UE::PixelStreaming2::CreateStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.cpp, строка 333 · function

```
TSharedPtr<IPixelStreaming2Streamer> UE::PixelStreaming2::CreateStreamer(const FString & StreamerName,int StreamerPort)
```

AST · строки 333–344

```
335 Объявляет — TSharedPtr<IPixelStreaming2Streamer> OutStreamer = IPixelStreaming2Module::Get().CreateStreamer(StreamerName);
336 Вызывает OutStreamer->SetVideoProducer(FVideoProducerBase::Create())
337 Вызывает OutStreamer->SetConnectionURL(FString::Printf(TEXT("ws://127.0.0.1:%d"), StreamerPort))
339 Вызывает OutStreamer->OnStreamingStarted().AddLambda([](IPixelStreaming2Streamer*) { UE_LOGF(LogPixelStreaming2RTC, Verbose, "CreateStreamer: Streamer Connected"); })
343 Возвращает OutStreamer
```

<a id="sym-469124"></a>

## UE::PixelStreaming2::CreateStreamer::__anon0a410a360302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.cpp, строка 339 · function

```
UE::PixelStreaming2::CreateStreamer::__anon0a410a360302(IPixelStreaming2Streamer*)
```

Лямбда AST · строки 339–341

```
339 Захват лямбды — []
340 Вызывает UE_LOGF(LogPixelStreaming2RTC, Verbose, "CreateStreamer: Streamer Connected")
```

<a id="sym-469125"></a>

## UE::PixelStreaming2::CreatePlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.cpp, строка 346 · function

```
TSharedPtr<FMockPlayer> UE::PixelStreaming2::CreatePlayer(FMockPlayerConfig Config)
```

AST · строки 346–351

```
348 Объявляет — TSharedPtr<FMockPlayer> OutPlayer = FMockPlayer::Create(Config);
350 Возвращает OutPlayer
```

<a id="sym-469126"></a>

## UE::PixelStreaming2::CreateSignallingServer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.cpp, строка 353 · function

```
TSharedPtr<UE::PixelStreaming2Servers::IServer> UE::PixelStreaming2::CreateSignallingServer(int StreamerPort,int PlayerPort)
```

AST · строки 353–367

```
356 Объявляет — TSharedPtr<UE::PixelStreaming2Servers::IServer> OutSignallingServer = UE::PixelStreaming2Servers::MakeSignallingServer();
358 Объявляет — UE::PixelStreaming2Servers::FLaunchArgs LaunchArgs;
359 Записывает в LaunchArgs.ProcessArgs значение FString::Printf(TEXT("--StreamerPort=%d --HttpPort=%d"), StreamerPort, PlayerPort)
360 Объявляет — bool bLaunchedSignallingServer = OutSignallingServer->Launch(LaunchArgs);
361 Если (!bLaunchedSignallingServer)
363   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Failed to launch signalling server.")
365 Вызывает UE_LOGF(LogPixelStreaming2RTC, Log, "Signalling server launched=%ls", bLaunchedSignallingServer ? TEXT("true") : TEXT("false"))
366 Возвращает OutSignallingServer
```

<a id="sym-469127"></a>

## UE::PixelStreaming2::TestUtils::NextStreamerPort

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.h, строка 24 · prototype

```
int32 UE::PixelStreaming2::TestUtils::NextStreamerPort()
```

[Разбор связанной реализации](symbols-0470.md#sym-469105)

<a id="sym-469128"></a>

## UE::PixelStreaming2::TestUtils::NextPlayerPort

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.h, строка 25 · prototype

```
int32 UE::PixelStreaming2::TestUtils::NextPlayerPort()
```

[Разбор связанной реализации](symbols-0470.md#sym-469106)

<a id="sym-469129"></a>

## UE::PixelStreaming2::FWaitForDataChannelMessageOrTimeout::FWaitForDataChannelMessageOrTimeout

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.h, строка 32 · function

```
UE::PixelStreaming2::FWaitForDataChannelMessageOrTimeout::FWaitForDataChannelMessageOrTimeout(double InTimeoutSeconds,TSharedPtr<FMockPlayer> InPlayer,TFunction<void (const TArray<uint8> &)> & InCallback,TSharedPtr<bool> InbComplete)
```

AST · строки 32–41

```
33 Инициализирует — : TimeoutSeconds(InTimeoutSeconds) , Player(InPlayer) , Callback(InCallback) , bComplete(InbComplete)
38 Записывает в MessageReceivedHandle значение Player->OnMessageReceived.AddLambda([MessageCallback = this->Callback](const TArray<uint8>& RawBuffer) { MessageCallback(RawBuffer); })
```

<a id="sym-469130"></a>

## UE::PixelStreaming2::FWaitForDataChannelMessageOrTimeout::FWaitForDataChannelMessageOrTimeout::__anon91fe2ddb0102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.h, строка 38 · function

```
UE::PixelStreaming2::FWaitForDataChannelMessageOrTimeout::FWaitForDataChannelMessageOrTimeout::__anon91fe2ddb0102(const TArray<uint8>& RawBuffer)
```

Лямбда AST · строки 38–40

```
38 Захват лямбды — [MessageCallback = this->Callback]
39 Вызывает MessageCallback(RawBuffer)
```

<a id="sym-469131"></a>

## UE::PixelStreaming2::FWaitForDataChannelMessageOrTimeout::~FWaitForDataChannelMessageOrTimeout

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.h, строка 43 · function

```
UE::PixelStreaming2::FWaitForDataChannelMessageOrTimeout::~FWaitForDataChannelMessageOrTimeout()
```

Передаёт управление Player->OnMessageReceived.Remove с аргументами MessageReceivedHandle. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает Player->OnMessageReceived.Remove(MessageReceivedHandle)
```

<a id="sym-469132"></a>

## UE::PixelStreaming2::FWaitForDataChannelMessageOrTimeout::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.h, строка 47 · prototype

```
bool UE::PixelStreaming2::FWaitForDataChannelMessageOrTimeout::Update()
```

[Разбор связанной реализации](symbols-0470.md#sym-469114)

<a id="sym-469133"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.h, строка 57 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FWaitSeconds,double,WaitSeconds)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-469134"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.h, строка 58 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER(FSendSolidColorFrame,TSharedPtr<IPixelStreaming2VideoProducer>,VideoProducer,FMockVideoFrameConfig,FrameConfig)
```

[Одноимённые определения макроса](macros.md#macro-420)

<a id="sym-469135"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.h, строка 59 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FWaitForFrameReceived,double,TimeoutSeconds,TSharedPtr<FMockVideoSink>,VideoSink,FMockVideoFrameConfig,FrameConfig)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-469136"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.h, строка 60 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FCleanupAllPlayers,TSharedPtr<UE::PixelStreaming2Servers::IServer>,OutSignallingServer,TSharedPtr<IPixelStreaming2Streamer>,OutStreamer,TArray<TSharedPtr<FMockPlayer>>,OutPlayers)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-469137"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.h, строка 61 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER(FWaitForDataChannelOrTimeout,double,TimeoutSeconds,TSharedPtr<FMockPlayer>,OutPlayer)
```

[Одноимённые определения макроса](macros.md#macro-420)

<a id="sym-469138"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.h, строка 62 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FSendDataChannelMessageToStreamer,TSharedPtr<FMockPlayer>,Player,FString,MessageType,const FString,Body)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-469139"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.h, строка 63 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FSendDataChannelMessageFromStreamer,TSharedPtr<IPixelStreaming2Streamer>,Streamer,FString,MessageType,const FString,Body)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-469140"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.h, строка 64 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FSendCustomMessageToStreamer,TSharedPtr<FMockPlayer>,Player,FString,MessageType,uint16,Body)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-469141"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_FIVE_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.h, строка 65 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_FIVE_PARAMETER(FWaitForBoolOrTimeout,const FString,CheckName,double,WaitSeconds,TSharedPtr<IPixelStreaming2Streamer>,Streamer,TSharedPtr<bool>,bCheck,bool,bExpectedValue)
```

[Одноимённые определения макроса](macros.md#macro-416)

<a id="sym-469142"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.h, строка 66 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FExecuteLambda,const TFunction<void ()>,Func)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-469143"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.h, строка 67 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FCheckLambdaOrTimeout,const FString,CheckName,const TFunction<bool ()>,Func,double,TimeoutSeconds)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-469144"></a>

## UE::PixelStreaming2::CreateStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.h, строка 69 · prototype

```
TSharedPtr<IPixelStreaming2Streamer> UE::PixelStreaming2::CreateStreamer(const FString & StreamerName,int StreamerPort)
```

[Разбор связанной реализации](symbols-0470.md#sym-469123)

<a id="sym-469145"></a>

## UE::PixelStreaming2::CreatePlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.h, строка 70 · prototype

```
TSharedPtr<FMockPlayer> UE::PixelStreaming2::CreatePlayer(FMockPlayerConfig Config={ .AudioDirection = EMediaDirection::RecvOnly, .VideoDirection = EMediaDirection::RecvOnly })
```

[Разбор связанной реализации](symbols-0470.md#sym-469125)

<a id="sym-469146"></a>

## UE::PixelStreaming2::CreateSignallingServer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.h, строка 71 · prototype

```
TSharedPtr<UE::PixelStreaming2Servers::IServer> UE::PixelStreaming2::CreateSignallingServer(int StreamerPort,int PlayerPort)
```

[Разбор связанной реализации](symbols-0470.md#sym-469126)

<a id="sym-469147"></a>

## UE::PixelStreaming2::SetCodec

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.h, строка 72 · prototype

```
void UE::PixelStreaming2::SetCodec(EVideoCodec Codec)
```

[Разбор связанной реализации](symbols-0470.md#sym-469119)

<a id="sym-469148"></a>

## UE::PixelStreaming2::SetMediaDirection

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/TestUtils.h, строка 73 · prototype

```
void UE::PixelStreaming2::SetMediaDirection(EMediaType Media,EMediaDirection Direction)
```

[Разбор связанной реализации](symbols-0470.md#sym-469121)

<a id="sym-469149"></a>

## UE::PixelStreaming2::FPS2H264ProfileLevelToString::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/UtilsTest.cpp, строка 12 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2H264ProfileLevelToString,"System.Plugins.PixelStreaming2.FPS2H264ProfileLevelToString",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2H264ProfileLevelToString::RunTest(const FString & Parameters)
```

AST · строки 12–32

```
15 Вызывает TestEqual("EH264Profile::ConstrainedBaseline and EH264Level::Level_3_1 returns \"42e01f\"", "42e01f", *H264ProfileLevelToString(EH264Profile::ConstrainedBaseline, EH264Level::Level_3_1))
16 Вызывает TestEqual("EH264Profile::Baseline and EH264Level::Level_1 returns \"42000a\"", "42000a", *H264ProfileLevelToString(EH264Profile::Baseline, EH264Level::Level_1))
17 Вызывает TestEqual("EH264Profile::Main and EH264Level::Level_3_1 returns \"4d001f\"", "4d001f", *H264ProfileLevelToString(EH264Profile::Main, EH264Level::Level_3_1))
18 Вызывает TestEqual("EH264Profile::ConstrainedHigh and EH264Level::Level_4_2 returns \"640c2a\"", "640c2a", *H264ProfileLevelToString(EH264Profile::ConstrainedHigh, EH264Level::Level_4_2))
19 Вызывает TestEqual("EH264Profile::High and EH264Level::Level_4_2 returns \"64002a\"", "64002a", *H264ProfileLevelToString(EH264Profile::High, EH264Level::Level_4_2))
22 Вызывает TestEqual("EH264Profile::ConstrainedBaseline and EH264Level::Level_1b returns \"42f00b\"", "42f00b", *H264ProfileLevelToString(EH264Profile::ConstrainedBaseline, EH264Level::Level_1b))
23 Вызывает TestEqual("EH264Profile::Baseline and EH264Level::Level_1b returns \"42100b\"", "42100b", *H264ProfileLevelToString(EH264Profile::Baseline, EH264Level::Level_1b))
24 Вызывает TestEqual("EH264Profile::Main and EH264Level::Level_1b returns \"4d100b\"", "4d100b", *H264ProfileLevelToString(EH264Profile::Main, EH264Level::Level_1b))
27 Вызывает TestFalse("EH264Profile::High and EH264Level::Level_1b doesn't return a valid profile", H264ProfileLevelToString(EH264Profile::High, EH264Level::Level_1b).IsSet())
28 Вызывает TestFalse("EH264Profile::ConstrainedHigh and EH264Level::Level_1b doesn't return a valid profile", H264ProfileLevelToString(EH264Profile::ConstrainedHigh, EH264Level::Level_1b).IsSet())
29 Вызывает TestFalse("EH264Profile::(255) and EH264Level::Level_3_1 returns doesn't return a valid profile", H264ProfileLevelToString(static_cast<EH264Profile>(255), EH264Level::Level_3_1).IsSet())
31 Возвращает true
```

<a id="sym-469150"></a>

## UE::PixelStreaming2::FPS2VP8FrameReceivedTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/VP8Tests.cpp, строка 11 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2VP8FrameReceivedTest,"System.Plugins.PixelStreaming2.FPS2VP8FrameReceivedTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2VP8FrameReceivedTest::RunTest(const FString & Parameters)
```

AST · строки 11–16

```
13 Вызывает SetCodec(EVideoCodec::VP8)
14 Вызывает DoFrameReceiveTest()
15 Возвращает true
```

<a id="sym-469151"></a>

## UE::PixelStreaming2::FPS2VP8FrameResizeTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/VP8Tests.cpp, строка 19 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2VP8FrameResizeTest,"System.Plugins.PixelStreaming2.FPS2VP8FrameResizeTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2VP8FrameResizeTest::RunTest(const FString & Parameters)
```

AST · строки 19–24

```
21 Вызывает SetCodec(EVideoCodec::VP8)
22 Вызывает DoFrameResizeMultipleTimesTest()
23 Возвращает true
```

<a id="sym-469152"></a>

## UE::PixelStreaming2::FPS2VP9FrameReceivedTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/VP9Tests.cpp, строка 11 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2VP9FrameReceivedTest,"System.Plugins.PixelStreaming2.FPS2VP9FrameReceivedTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2VP9FrameReceivedTest::RunTest(const FString & Parameters)
```

AST · строки 11–16

```
13 Вызывает SetCodec(EVideoCodec::VP9)
14 Вызывает DoFrameReceiveTest()
15 Возвращает true
```

<a id="sym-469153"></a>

## UE::PixelStreaming2::FPS2VP9FrameResizeTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/VP9Tests.cpp, строка 19 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2VP9FrameResizeTest,"System.Plugins.PixelStreaming2.FPS2VP9FrameResizeTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2VP9FrameResizeTest::RunTest(const FString & Parameters)
```

AST · строки 19–24

```
21 Вызывает SetCodec(EVideoCodec::VP9)
22 Вызывает DoFrameResizeMultipleTimesTest()
23 Возвращает true
```

<a id="sym-469154"></a>

## UE::PixelStreaming2::H264LevelToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/UtilsCodecs.h, строка 91 · function

```
FString UE::PixelStreaming2::H264LevelToString(EH264Level Level)
```

AST · строки 91–133

```
93 Выбор ветви — switch (Level)
95   Ветка EH264Level::Level_1b
96     Возвращает TEXT("Level_1b")
97   Ветка EH264Level::Level_1
98     Возвращает TEXT("Level_1")
99   Ветка EH264Level::Level_1_1
100     Возвращает TEXT("Level_1_1")
101   Ветка EH264Level::Level_1_2
102     Возвращает TEXT("Level_1_2")
103   Ветка EH264Level::Level_1_3
104     Возвращает TEXT("Level_1_3")
105   Ветка EH264Level::Level_2
106     Возвращает TEXT("Level_2")
107   Ветка EH264Level::Level_2_1
108     Возвращает TEXT("Level_2_1")
109   Ветка EH264Level::Level_2_2
110     Возвращает TEXT("Level_2_2")
111   Ветка EH264Level::Level_3
112     Возвращает TEXT("Level_3")
113   Ветка EH264Level::Level_3_1
114     Возвращает TEXT("Level_3_1")
115   Ветка EH264Level::Level_3_2
116     Возвращает TEXT("Level_3_2")
117   Ветка EH264Level::Level_4
118     Возвращает TEXT("Level_4")
119   Ветка EH264Level::Level_4_1
120     Возвращает TEXT("Level_4_1")
121   Ветка EH264Level::Level_4_2
122     Возвращает TEXT("Level_4_2")
123   Ветка EH264Level::Level_5
124     Возвращает TEXT("Level_5")
125   Ветка EH264Level::Level_5_1
126     Возвращает TEXT("Level_5_1")
127   Ветка EH264Level::Level_5_2
128     Возвращает TEXT("Level_5_2")
129   Ветка default
130     Вызывает checkNoEntry()
131     Возвращает TEXT("")
```

<a id="sym-469155"></a>

## UE::PixelStreaming2::H264ProfileLevelToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/UtilsCodecs.h, строка 135 · function

```
TOptional<FString> UE::PixelStreaming2::H264ProfileLevelToString(EH264Profile Profile,EH264Level Level)
```

AST · строки 135–188

```
137 Объявляет — FString ProfileString;
138 Если (Level == EH264Level::Level_1b)
140   Выбор ветви — switch (Profile)
142     Ветка EH264Profile::ConstrainedBaseline
143       Записывает в ProfileString значение TEXT("42f00b")
144       Выходит из ближайшего цикла или switch — break;
145     Ветка EH264Profile::Baseline
146       Записывает в ProfileString значение TEXT("42100b")
147       Выходит из ближайшего цикла или switch — break;
148     Ветка EH264Profile::Main
149       Записывает в ProfileString значение TEXT("4d100b")
150       Выходит из ближайшего цикла или switch — break;
152     Ветка default
153       Возвращает TOptional<FString>()
156 Иначе
158   Объявляет — FString ProfileIdcIopString;
159   Выбор ветви — switch (Profile)
161     Ветка EH264Profile::ConstrainedBaseline
162       Записывает в ProfileIdcIopString значение TEXT("42e0")
163       Выходит из ближайшего цикла или switch — break;
164     Ветка EH264Profile::Baseline
165       Записывает в ProfileIdcIopString значение TEXT("4200")
166       Выходит из ближайшего цикла или switch — break;
167     Ветка EH264Profile::Main
168       Записывает в ProfileIdcIopString значение TEXT("4d00")
169       Выходит из ближайшего цикла или switch — break;
170     Ветка EH264Profile::ConstrainedHigh
171       Записывает в ProfileIdcIopString значение TEXT("640c")
172       Выходит из ближайшего цикла или switch — break;
173     Ветка EH264Profile::High
174       Записывает в ProfileIdcIopString значение TEXT("6400")
175       Выходит из ближайшего цикла или switch — break;
176     Ветка EH264Profile::High444
177       Записывает в ProfileIdcIopString значение TEXT("f400")
178       Выходит из ближайшего цикла или switch — break;
180     Ветка default
181       Возвращает TOptional<FString>()
184   Записывает в ProfileString значение FString::Printf(TEXT("%s%02x"), *ProfileIdcIopString, static_cast<uint32>(Level))
187 Возвращает ProfileString
```

<a id="sym-469156"></a>

## UE::PixelStreaming2::CreateH264Format

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/UtilsCodecs.h, строка 190 · function

```
FEpicRtcParameterPairArray * UE::PixelStreaming2::CreateH264Format(EH264Profile Profile,EH264Level Level)
```

AST · строки 190–205

```
192 Объявляет — TOptional<FString> ProfileString = H264ProfileLevelToString(Profile, Level);
193 Если (!ProfileString.IsSet())
195   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Unable to create H264 profile string from profile ({0}) and level ({1})", StaticEnum<EH264Profile>()->GetNameStringByValue((int32)Profile), H264LevelToString(Level))
196   Возвращает nullptr
199 Возвращает new FEpicRtcParameterPairArray( { new FEpicRtcParameterPair(new FEpicRtcString(TEXT("profile-level-id")), new FEpicRtcString(*ProfileString)), // new FEpicRtcParameterPair(new FEpicRtcString(TEXT("packetization-mode")), new FEpicRtcString(TEXT("1"))), // new FEpicRtcParameterPair(new FEpicRtcString(TEXT("level-asymmetry-allowed")), new FEpicRtcString(TEXT("1"))) // })
```

<a id="sym-469157"></a>

## UE::PixelStreaming2::CreateVP9Format

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/UtilsCodecs.h, строка 208 · function

```
FEpicRtcParameterPairArray * UE::PixelStreaming2::CreateVP9Format(EProfile Profile)
```

AST · строки 208–215

```
210 Объявляет — FString ProfileIdString = FString::Printf(TEXT("%d"), EnumToUnderlyingType(Profile));
211 Возвращает new FEpicRtcParameterPairArray( { new FEpicRtcParameterPair(new FEpicRtcString(TEXT("profile-id")), new FEpicRtcString(ProfileIdString)) // })
```

<a id="sym-469158"></a>

## UE::PixelStreaming2::ToEpicRtcVideoCodec

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/UtilsCodecs.h, строка 217 · function

```
EpicRtcVideoCodec UE::PixelStreaming2::ToEpicRtcVideoCodec(EVideoCodec Codec)
```

AST · строки 217–233

```
219 Выбор ветви — switch (Codec)
221   Ветка EVideoCodec::VP8
222     Возвращает EpicRtcVideoCodec::VP8
223   Ветка EVideoCodec::VP9
224     Возвращает EpicRtcVideoCodec::VP9
225   Ветка EVideoCodec::H264
226     Возвращает EpicRtcVideoCodec::H264
227   Ветка EVideoCodec::AV1
228     Возвращает EpicRtcVideoCodec::AV1
229   Ветка default
230     Вызывает checkNoEntry()
231     Возвращает EpicRtcVideoCodec::VP8
```

<a id="sym-469159"></a>

## UE::PixelStreaming2::IsSFU

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/UtilsCommon.h, строка 10 · function

```
bool UE::PixelStreaming2::IsSFU(const FString & InPlayerId)
```

Возвращает результат InPlayerId.StartsWith с аргументами SFU_PLAYER_ID_PREFIX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает InPlayerId.StartsWith(SFU_PLAYER_ID_PREFIX)
```

<a id="sym-469160"></a>

## IPixelStreaming2RTCModule::Get

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Public/IPixelStreaming2RTCModule.h, строка 25 · function

```
IPixelStreaming2RTCModule & IPixelStreaming2RTCModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<IPixelStreaming2RTCModule>("PixelStreaming2RTC")
```

<a id="sym-469161"></a>

## IPixelStreaming2RTCModule::IsAvailable

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Public/IPixelStreaming2RTCModule.h, строка 35 · function

```
bool IPixelStreaming2RTCModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded("PixelStreaming2RTC")
```

<a id="sym-469162"></a>

## IPixelStreaming2RTCModule::DECLARE_EVENT_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Public/IPixelStreaming2RTCModule.h, строка 43 · prototype

```
IPixelStreaming2RTCModule::DECLARE_EVENT_OneParam(IPixelStreaming2RTCModule,FReadyEvent,IPixelStreaming2RTCModule &)
```

Явное объявление · строки 43–43

```
Объявляет событие. Аргументы объявления — (IPixelStreaming2RTCModule,FReadyEvent,IPixelStreaming2RTCModule &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-469163"></a>

## IPixelStreaming2RTCModule::OnReady

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Public/IPixelStreaming2RTCModule.h, строка 49 · prototype

```
FReadyEvent & IPixelStreaming2RTCModule::OnReady()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469164"></a>

## IPixelStreaming2RTCModule::IsReady

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Public/IPixelStreaming2RTCModule.h, строка 55 · prototype

```
bool IPixelStreaming2RTCModule::IsReady()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469165"></a>

## IPixelStreaming2Stats::Get

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Public/IPixelStreaming2Stats.h, строка 20 · prototype

```
UE_API IPixelStreaming2Stats & IPixelStreaming2Stats::Get()
```

[Разбор связанной реализации](symbols-0469.md#sym-468676)

Комментарий исходника

```
Singleton-like access to the Pixel Streaming stats public API.
@return Returns singleton instance of Pixel Streaming stats.
```

<a id="sym-469166"></a>

## IPixelStreaming2Stats::GraphValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Public/IPixelStreaming2Stats.h, строка 31 · prototype

```
void IPixelStreaming2Stats::GraphValue(FName InName,float Value,int InSamples,float InMinRange,float InMaxRange,float InRefValue=0.0f)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469167"></a>

## UE::PixelStreaming2::GetNextAvailablePort

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Internal/SocketUtils.h, строка 9 · prototype

```
int UE::PixelStreaming2::GetNextAvailablePort(TOptional<int> StartingPort=FNullOpt (0))
```

[Разбор связанной реализации](symbols-0470.md#sym-469284)

<a id="sym-469168"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/Logging.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogPixelStreaming2Servers)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-469169"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/Logging.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPixelStreaming2Servers,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-469170"></a>

## UE::PixelStreaming2Servers::MakeSignallingServer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/PixelStreaming2Servers.cpp, строка 8 · function

```
TSharedPtr<IServer> UE::PixelStreaming2Servers::MakeSignallingServer()
```

AST · строки 8–11

```
10 Возвращает MakeShared<FSignallingServer>()
```

<a id="sym-469171"></a>

## UE::PixelStreaming2Servers::DownloadPixelStreaming2Servers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/PixelStreaming2Servers.cpp, строка 13 · function

```
TSharedPtr<FMonitoredProcess> UE::PixelStreaming2Servers::DownloadPixelStreaming2Servers(bool bSkipIfPresent)
```

Возвращает результат Utils::DownloadPixelStreaming2Servers с аргументами bSkipIfPresent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает Utils::DownloadPixelStreaming2Servers(bSkipIfPresent)
```

<a id="sym-469172"></a>

## FPixelStreaming2ServersModule::Get

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/PixelStreaming2ServersModule.cpp, строка 5 · function

```
FPixelStreaming2ServersModule & FPixelStreaming2ServersModule::Get()
```

Границы Ctags · строки 5–8

```
7 Возвращает FModuleManager::LoadModuleChecked<FPixelStreaming2ServersModule>("PixelStreaming2Servers")
```

<a id="sym-469173"></a>

## FPixelStreaming2ServersModule::StartupModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/PixelStreaming2ServersModule.cpp, строка 10 · function

```
void FPixelStreaming2ServersModule::StartupModule()
```

AST · строки 10–13

```
11 Пустое тело функции.
```

<a id="sym-469174"></a>

## FPixelStreaming2ServersModule::~FPixelStreaming2ServersModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/PixelStreaming2ServersModule.h, строка 10 · prototype

```
FPixelStreaming2ServersModule::~FPixelStreaming2ServersModule()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469175"></a>

## FPixelStreaming2ServersModule::StartupModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/PixelStreaming2ServersModule.h, строка 11 · prototype

```
void FPixelStreaming2ServersModule::StartupModule()
```

[Разбор связанной реализации](symbols-0470.md#sym-469173)

<a id="sym-469176"></a>

## FPixelStreaming2ServersModule::Get

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/PixelStreaming2ServersModule.h, строка 14 · prototype

```
FPixelStreaming2ServersModule & FPixelStreaming2ServersModule::Get()
```

[Разбор связанной реализации](symbols-0470.md#sym-469172)

<a id="sym-469177"></a>

## UE::PixelStreaming2Servers::FServerBase::FServerBase

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerBase.cpp, строка 8 · function

```
UE::PixelStreaming2Servers::FServerBase::FServerBase()
```

AST · строки 8–11

```
9 Инициализирует — : FTickableGameObject(ETickableTickType::Never)
10 Пустое тело функции.
```

<a id="sym-469178"></a>

## UE::PixelStreaming2Servers::FServerBase::~FServerBase

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerBase.cpp, строка 13 · function

```
UE::PixelStreaming2Servers::FServerBase::~FServerBase()
```

Передаёт управление SetTickableTickType с аргументами ETickableTickType::Never. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает SetTickableTickType(ETickableTickType::Never)
```

<a id="sym-469179"></a>

## UE::PixelStreaming2Servers::FServerBase::Launch

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerBase.cpp, строка 18 · function

```
bool UE::PixelStreaming2Servers::FServerBase::Launch(FLaunchArgs & InLaunchArgs)
```

AST · строки 18–28

```
20 Вызывает SetTickableTickType(ETickableTickType::Always)
22 Записывает в LaunchArgs значение InLaunchArgs
23 Записывает в bPollUntilReady значение InLaunchArgs.bPollUntilReady
25 Записывает в bHasLaunched значение LaunchImpl(InLaunchArgs, Endpoints)
26 Записывает в PollingStartedSeconds значение FPlatformTime::Seconds()
27 Возвращает bHasLaunched
```

<a id="sym-469180"></a>

## UE::PixelStreaming2Servers::FServerBase::IsReady

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerBase.cpp, строка 30 · function

```
bool UE::PixelStreaming2Servers::FServerBase::IsReady()
```

AST · строки 30–33

```
32 Возвращает bIsReady
```

<a id="sym-469181"></a>

## UE::PixelStreaming2Servers::FServerBase::IsTickableWhenPaused

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerBase.cpp, строка 35 · function

```
bool UE::PixelStreaming2Servers::FServerBase::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-469182"></a>

## UE::PixelStreaming2Servers::FServerBase::IsTickableInEditor

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerBase.cpp, строка 40 · function

```
bool UE::PixelStreaming2Servers::FServerBase::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–43

```
42 Возвращает true
```

<a id="sym-469183"></a>

## UE::PixelStreaming2Servers::FServerBase::IsAllowedToTick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerBase.cpp, строка 45 · function

```
bool UE::PixelStreaming2Servers::FServerBase::IsAllowedToTick() const
```

AST · строки 45–48

```
47 Возвращает bAllowedToTick
```

<a id="sym-469184"></a>

## UE::PixelStreaming2Servers::FServerBase::Tick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerBase.cpp, строка 50 · function

```
void UE::PixelStreaming2Servers::FServerBase::Tick(float DeltaTime)
```

AST · строки 50–97

```
53 Если (!bPollUntilReady)
55   Завершает вызов без значения
59 Если (!bHasLaunched || bIsReady)
61   Завершает вызов без значения
64 Объявляет — float SecondsElapsedPolling = FPlatformTime::Seconds() - PollingStartedSeconds;
65 Объявляет — float SecondsSinceReconnect = FPlatformTime::Seconds() - LastReconnectionTimeSeconds;
67 Если (SecondsElapsedPolling < LaunchArgs.ReconnectionTimeoutSeconds)
69   Если (SecondsSinceReconnect < LaunchArgs.ReconnectionIntervalSeconds)
71     Завершает вызов без значения
74   Если (TestConnection())
76     Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Connected to the server. Server is now ready.  - Broadcasting OnReady event...")
77     Вызывает OnReady.Broadcast(Endpoints)
79     Записывает в bAllowedToTick значение false
80     Записывает в bIsReady значение true
81     Завершает вызов без значения
83   Иначе
85     Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Polling again in another %.f seconds for server to become ready...", LaunchArgs.ReconnectionIntervalSeconds)
86     Записывает в LastReconnectionTimeSeconds значение FPlatformTime::Seconds()
89 Иначе
92   Вызывает UE_LOGF(LogPixelStreaming2Servers, Error, "Server was not ready after %.f seconds, polling timed out.", LaunchArgs.ReconnectionTimeoutSeconds)
93   Записывает в bAllowedToTick значение false
94   Записывает в bTimedOut значение true
95   Вызывает OnFailedToReady.Broadcast()
```

<a id="sym-469185"></a>

## UE::PixelStreaming2Servers::FServerBase::HasLaunched

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerBase.cpp, строка 99 · function

```
bool UE::PixelStreaming2Servers::FServerBase::HasLaunched()
```

AST · строки 99–102

```
101 Возвращает bHasLaunched
```

<a id="sym-469186"></a>

## UE::PixelStreaming2Servers::FServerBase::IsTimedOut

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerBase.cpp, строка 104 · function

```
bool UE::PixelStreaming2Servers::FServerBase::IsTimedOut()
```

AST · строки 104–107

```
106 Возвращает bTimedOut
```

<a id="sym-469187"></a>

## UE::PixelStreaming2Servers::FServerBase::FServerBase

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerBase.h, строка 15 · prototype

```
UE::PixelStreaming2Servers::FServerBase::FServerBase()
```

[Разбор связанной реализации](symbols-0470.md#sym-469177)

<a id="sym-469188"></a>

## UE::PixelStreaming2Servers::FServerBase::Stop

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerBase.h, строка 19 · prototype

```
void UE::PixelStreaming2Servers::FServerBase::Stop()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469189"></a>

## UE::PixelStreaming2Servers::FServerBase::HasLaunched

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerBase.h, строка 20 · prototype

```
bool UE::PixelStreaming2Servers::FServerBase::HasLaunched()
```

[Разбор связанной реализации](symbols-0470.md#sym-469185)

<a id="sym-469190"></a>

## UE::PixelStreaming2Servers::FServerBase::Launch

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerBase.h, строка 21 · prototype

```
bool UE::PixelStreaming2Servers::FServerBase::Launch(FLaunchArgs & InLaunchArgs)
```

[Разбор связанной реализации](symbols-0470.md#sym-469179)

<a id="sym-469191"></a>

## UE::PixelStreaming2Servers::FServerBase::IsReady

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerBase.h, строка 22 · prototype

```
bool UE::PixelStreaming2Servers::FServerBase::IsReady()
```

[Разбор связанной реализации](symbols-0470.md#sym-469180)

<a id="sym-469192"></a>

## UE::PixelStreaming2Servers::FServerBase::IsTimedOut

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerBase.h, строка 23 · prototype

```
bool UE::PixelStreaming2Servers::FServerBase::IsTimedOut()
```

[Разбор связанной реализации](symbols-0470.md#sym-469186)

<a id="sym-469193"></a>

## UE::PixelStreaming2Servers::FServerBase::GetNumStreamers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerBase.h, строка 24 · prototype

```
void UE::PixelStreaming2Servers::FServerBase::GetNumStreamers(TFunction<void (uint16)> OnNumStreamersReceived)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469194"></a>

## UE::PixelStreaming2Servers::FServerBase::IsTickableWhenPaused

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerBase.h, строка 28 · prototype

```
bool UE::PixelStreaming2Servers::FServerBase::IsTickableWhenPaused() const
```

[Разбор связанной реализации](symbols-0470.md#sym-469181)

Комментарий исходника

```
Begin FTickableGameObject
```

<a id="sym-469195"></a>

## UE::PixelStreaming2Servers::FServerBase::IsTickableInEditor

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerBase.h, строка 29 · prototype

```
bool UE::PixelStreaming2Servers::FServerBase::IsTickableInEditor() const
```

[Разбор связанной реализации](symbols-0470.md#sym-469182)

<a id="sym-469196"></a>

## UE::PixelStreaming2Servers::FServerBase::Tick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerBase.h, строка 30 · prototype

```
void UE::PixelStreaming2Servers::FServerBase::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0470.md#sym-469184)

<a id="sym-469197"></a>

## UE::PixelStreaming2Servers::FServerBase::IsAllowedToTick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerBase.h, строка 31 · prototype

```
bool UE::PixelStreaming2Servers::FServerBase::IsAllowedToTick() const
```

[Разбор связанной реализации](symbols-0470.md#sym-469183)

<a id="sym-469198"></a>

## UE::PixelStreaming2Servers::FServerBase::GetStatId

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerBase.h, строка 32 · function

```
TStatId UE::PixelStreaming2Servers::FServerBase::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами PixelStreaming2Servers, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 32–32

```
32 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(PixelStreaming2Servers, STATGROUP_Tickables)
```

<a id="sym-469199"></a>

## UE::PixelStreaming2Servers::FServerBase::TestConnection

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerBase.h, строка 40 · prototype

```
bool UE::PixelStreaming2Servers::FServerBase::TestConnection()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469200"></a>

## UE::PixelStreaming2Servers::FServerBase::LaunchImpl

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerBase.h, строка 48 · prototype

```
bool UE::PixelStreaming2Servers::FServerBase::LaunchImpl(FLaunchArgs & InLaunchArgs,TMap<EEndpoint,FURL> & OutEndpoints)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469201"></a>

## UE::PixelStreaming2Servers::Utils::LaunchChildProcess

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerUtils.cpp, строка 19 · function

```
TSharedPtr<FMonitoredProcess> UE::PixelStreaming2Servers::Utils::LaunchChildProcess(FString ExecutableAbsPath,FString Args,FString LogPrefix,bool bRunAsScript)
```

AST с фрагментами · строки 19–67

```
22 Объявляет — IPlatformFile& FileManager = FPlatformFileManager::Get().GetPlatformFile();
23 Если (!FileManager.FileExists(*ExecutableAbsPath))
25   Вызывает UE_LOGF(LogPixelStreaming2Servers, Error, "Cannot start child process - the specified file did not exist. File=%ls", *ExecutableAbsPath)
26   Возвращает TSharedPtr<FMonitoredProcess>()
29 Если (bRunAsScript)
32   Ветка препроцессора — #if PLATFORM_WINDOWS
33     Записывает в Args значение FString::Printf(TEXT("/c \"\"%s\" %s\""), *ExecutableAbsPath, *Args)
34     Записывает в ExecutableAbsPath значение TEXT("cmd.exe")
36     Ветка препроцессора — #elif PLATFORM_LINUX
37       Записывает в Args значение FString::Printf(TEXT(" -- \"%s\" %s --nosudo"), *ExecutableAbsPath, *Args)
38       Записывает в ExecutableAbsPath значение TEXT("/usr/bin/bash")
39       Ветка препроцессора — #elif PLATFORM_MAC
40         Записывает в Args значение FString::Printf(TEXT(" -- \"%s\" %s --nosudo"), *ExecutableAbsPath, *Args)
41         Записывает в ExecutableAbsPath значение TEXT("/bin/bash")
42         Ветка препроцессора — #else
43           Вызывает UE_LOGF(LogPixelStreaming2Servers, Error, "Unsupported platform for Pixel Streaming.")
44           Возвращает TSharedPtr<FMonitoredProcess>()
48 Объявляет — TSharedPtr<FMonitoredProcess> ChildProcess = MakeShared<FMonitoredProcess>( ExecutableAbsPath, Args, true, #if PLATFORM_MAC // Pipes cause UE to lockup when destroying on Mac false #else true #endif );
60 Вызывает ChildProcess->OnOutput().BindLambda([LogPrefix](FString Output) { UE_LOGF(LogPixelStreaming2Servers, Log, "%ls - %ls", *LogPrefix, *Output); })
64 Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Launch child process - %ls %ls", *ExecutableAbsPath, *Args)
65 Вызывает ChildProcess->Launch()
66 Возвращает ChildProcess
```

<a id="sym-469202"></a>

## UE::PixelStreaming2Servers::Utils::LaunchChildProcess::__anon20ce292c0102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerUtils.cpp, строка 60 · function

```
UE::PixelStreaming2Servers::Utils::LaunchChildProcess::__anon20ce292c0102(FString Output)
```

Лямбда AST · строки 60–62

```
60 Захват лямбды — [LogPrefix]
61 Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "%ls - %ls", *LogPrefix, *Output)
```

<a id="sym-469203"></a>

## UE::PixelStreaming2Servers::Utils::ExtractValueFromArgs

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerUtils.cpp, строка 69 · function

```
bool UE::PixelStreaming2Servers::Utils::ExtractValueFromArgs(FString ArgsString,FString ArgKey,FString FallbackValue,FString & OutValue)
```

AST · строки 69–96

```
72 Объявляет — TArray<FString> ArgTokens;
73 Вызывает ArgsString.ParseIntoArray(ArgTokens, TEXT(" "), true)
75 Перебор — for (FString& Token : ArgTokens)
77   Вызывает Token.TrimStartAndEndInline()
79   Если (!Token.StartsWith(ArgKey, ESearchCase::Type::CaseSensitive))
81     Переходит к следующей итерации — continue;
85   Объявляет — FString RightStr;
86   Если (!Token.Split(TEXT("="), nullptr, &RightStr))
88     Переходит к следующей итерации — continue;
91   Записывает в OutValue значение RightStr
92   Возвращает true
94 Записывает в OutValue значение FallbackValue
95 Возвращает false
```

<a id="sym-469204"></a>

## UE::PixelStreaming2Servers::Utils::QueryOrSetProcessArgs

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerUtils.cpp, строка 98 · function

```
FString UE::PixelStreaming2Servers::Utils::QueryOrSetProcessArgs(FLaunchArgs & LaunchArgs,FString ArgKey,FString FallbackArgValue)
```

AST · строки 98–110

```
100 Объявляет — FString OutValue;
101 Объявляет — bool bExtractedValue = ExtractValueFromArgs(LaunchArgs.ProcessArgs, ArgKey, FallbackArgValue, OutValue);
104 Если (!bExtractedValue)
106   Обновляет LaunchArgs.ProcessArgs операцией += с FString::Printf(TEXT(" %s%s"), *ArgKey, *FallbackArgValue)
109 Возвращает OutValue
```

<a id="sym-469205"></a>

## UE::PixelStreaming2Servers::Utils::GetResourcesDir

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerUtils.cpp, строка 112 · function

```
bool UE::PixelStreaming2Servers::Utils::GetResourcesDir(FString & OutResourcesDir)
```

AST · строки 112–127

```
114 Ветка препроцессора — #if WITH_EDITOR
115   Записывает в OutResourcesDir значение FPaths::EnginePluginsDir() / TEXT("Media") / TEXT("PixelStreaming2") / TEXT("Resources")
116   Ветка препроцессора — #else
117     Записывает в OutResourcesDir значение FPaths::ProjectDir() / TEXT("Samples") / TEXT("PixelStreaming2")
120 Записывает в OutResourcesDir значение FPaths::ConvertRelativePathToFull(OutResourcesDir)
122 Если (FPaths::DirectoryExists(OutResourcesDir))
124   Возвращает true
126 Возвращает false
```

<a id="sym-469206"></a>

## UE::PixelStreaming2Servers::Utils::GetWebServersDir

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerUtils.cpp, строка 129 · function

```
bool UE::PixelStreaming2Servers::Utils::GetWebServersDir(FString & OutWebServersAbsPath)
```

AST · строки 129–145

```
131 Объявляет — bool bResourceDirExists = GetResourcesDir(OutWebServersAbsPath);
133 Если (!bResourceDirExists)
135   Возвращает false
138 Записывает в OutWebServersAbsPath значение OutWebServersAbsPath / TEXT("WebServers")
140 Если (FPaths::DirectoryExists(OutWebServersAbsPath))
142   Возвращает true
144 Возвращает false
```

<a id="sym-469207"></a>

## UE::PixelStreaming2Servers::Utils::GetDownloadedServer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerUtils.cpp, строка 147 · function

```
bool UE::PixelStreaming2Servers::Utils::GetDownloadedServer(FString & OutAbsPath,FString ServerDirectoryName)
```

AST · строки 147–174

```
149 Объявляет — bool bServersDirExists = GetWebServersDir(OutAbsPath);
151 Если (!bServersDirExists)
153   Возвращает false
156 Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_LINUX || PLATFORM_MAC
158   Записывает в OutAbsPath значение OutAbsPath / ServerDirectoryName / TEXT("platform_scripts")
159   Ветка препроцессора — #if PLATFORM_WINDOWS
160     Записывает в OutAbsPath значение OutAbsPath / TEXT("cmd") / TEXT("run_local.bat")
161     Ветка препроцессора — #else
162       Записывает в OutAbsPath значение OutAbsPath / TEXT("bash") / TEXT("run_local.sh")
165   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
166   Если (PlatformFile.FileExists(*OutAbsPath))
168     Возвращает true
170   Ветка препроцессора — #else
171     Вызывает UE_LOGF(LogPixelStreaming2Servers, Error, "Unsupported platform for Pixel Streaming scripts.")
173 Возвращает false
```

<a id="sym-469208"></a>

## UE::PixelStreaming2Servers::Utils::DownloadPixelStreaming2Servers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerUtils.cpp, строка 176 · function

```
TSharedPtr<FMonitoredProcess> UE::PixelStreaming2Servers::Utils::DownloadPixelStreaming2Servers(bool bSkipIfPresent)
```

AST · строки 176–207

```
178 Объявляет — FString OutScriptPath;
179 Если (bSkipIfPresent && GetDownloadedServer(OutScriptPath, FString(TEXT("SignallingWebServer"))))
181   Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Found pixel streaming servers, skipping download.")
183   Возвращает TSharedPtr<FMonitoredProcess>()
186 Объявляет — bool bHasWebServersDir = GetWebServersDir(OutScriptPath);
188 Если (!bHasWebServersDir)
190   Вызывает UE_LOGF(LogPixelStreaming2Servers, Error, "Could not download ps servers, no PixelStreaming2/Resources/WebServers directory found.")
193 Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_LINUX || PLATFORM_MAC
194   Объявляет — FString Args = TEXT("");
196   Ветка препроцессора — #if PLATFORM_WINDOWS
197     Записывает в OutScriptPath значение OutScriptPath / TEXT("get_ps_servers.bat")
198     Ветка препроцессора — #else
199       Записывает в OutScriptPath значение OutScriptPath / TEXT("get_ps_servers.sh")
201   Возвращает LaunchChildProcess(OutScriptPath, Args, FString(TEXT("Download ps servers")), true /*bRunAsScript*/)
202   Ветка препроцессора — #else
203     Вызывает UE_LOGF(LogPixelStreaming2Servers, Error, "Unsupported platform for Pixel Streaming scripts.")
205     Возвращает TSharedPtr<FMonitoredProcess>()
```

<a id="sym-469209"></a>

## UE::PixelStreaming2Servers::Utils::PopulateCirrusEndPoints

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerUtils.cpp, строка 209 · function

```
bool UE::PixelStreaming2Servers::Utils::PopulateCirrusEndPoints(FLaunchArgs & InLaunchArgs,TMap<EEndpoint,FURL> & OutEndPoints)
```

AST · строки 209–275

```
211 Объявляет — FPixelStreaming2ServersModule& Module = FPixelStreaming2ServersModule::Get();
214 Объявляет — int FallbackStreamerPort = UE::PixelStreaming2::GetNextAvailablePort();
215 Объявляет — int FallbackSFUPort = UE::PixelStreaming2::GetNextAvailablePort();
216 Объявляет — int FallbackHttpPort = UE::PixelStreaming2::GetNextAvailablePort();
217 Объявляет — int FallbackHttpsPort = UE::PixelStreaming2::GetNextAvailablePort();
218 Если (FallbackStreamerPort == -1)
220   Вызывает UE_LOGFMT(LogPixelStreaming2Servers, Warning, "Failed to find an available port for streamer connections")
221   Возвращает false
223 Если (FallbackSFUPort == -1)
225   Вызывает UE_LOGFMT(LogPixelStreaming2Servers, Warning, "Failed to find an available port for SFU connections")
226   Возвращает false
228 Если (FallbackHttpPort == -1)
230   Вызывает UE_LOGFMT(LogPixelStreaming2Servers, Warning, "Failed to find an available port for http connections")
231   Возвращает false
233 Объявляет — FString StreamerPort = Utils::QueryOrSetProcessArgs(InLaunchArgs, TEXT("--StreamerPort="), FString::FromInt(FallbackStreamerPort));
234 Объявляет — FString SFUPort = Utils::QueryOrSetProcessArgs(InLaunchArgs, TEXT("--SFUPort="), FString::FromInt(FallbackSFUPort));
235 Объявляет — FString HttpPort = Utils::QueryOrSetProcessArgs(InLaunchArgs, TEXT("--HttpPort="), FString::FromInt(FallbackHttpPort));
236 Объявляет — FString ServeHttps = Utils::QueryOrSetProcessArgs(InLaunchArgs, TEXT("--ServeHttps="), TEXT("false"));
237 Объявляет — bool bServeHttps = ServeHttps == TEXT("true");
242 Объявляет — FURL SignallingStreamerUrl;
243 Записывает в SignallingStreamerUrl.Protocol значение TEXT("ws")
244 Записывает в SignallingStreamerUrl.Host значение TEXT("127.0.0.1")
245 Записывает в SignallingStreamerUrl.Port значение FCString::Atoi(*StreamerPort)
246 Записывает в SignallingStreamerUrl.Map значение FString()
249 Объявляет — FURL PlayersUrl;
250 Записывает в PlayersUrl.Protocol значение TEXT("ws")
251 Записывает в PlayersUrl.Host значение TEXT("127.0.0.1")
252 Записывает в PlayersUrl.Port значение FCString::Atoi(*HttpPort)
253 Записывает в PlayersUrl.Map значение FString()
256 Объявляет — FURL WebServerUrl;
257 Записывает в WebServerUrl.Protocol значение bServeHttps ? TEXT("https") : TEXT("http")
258 Записывает в WebServerUrl.Host значение TEXT("127.0.0.1")
259 Записывает в WebServerUrl.Port значение FCString::Atoi(*HttpPort)
260 Записывает в WebServerUrl.Map значение FString()
263 Объявляет — FURL SFUUrl;
264 Записывает в SFUUrl.Protocol значение TEXT("ws")
265 Записывает в SFUUrl.Host значение TEXT("127.0.0.1")
266 Записывает в SFUUrl.Port значение FCString::Atoi(*SFUPort)
267 Записывает в SFUUrl.Map значение FString()
269 Вызывает OutEndPoints.Add(EEndpoint::Signalling_Streamer, SignallingStreamerUrl)
270 Вызывает OutEndPoints.Add(EEndpoint::Signalling_Players, PlayersUrl)
271 Вызывает OutEndPoints.Add(EEndpoint::Signalling_SFU, SFUUrl)
272 Вызывает OutEndPoints.Add(EEndpoint::Signalling_Webserver, WebServerUrl)
274 Возвращает true
```

<a id="sym-469210"></a>

## UE::PixelStreaming2Servers::Utils::ToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerUtils.cpp, строка 277 · function

```
FString UE::PixelStreaming2Servers::Utils::ToString(FURL Url)
```

AST · строки 277–280

```
279 Возвращает FString::Printf(TEXT("%s://%s:%d"), *(Url.Protocol), *(Url.Host), Url.Port)
```

<a id="sym-469211"></a>

## UE::PixelStreaming2Servers::Utils::ToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerUtils.cpp, строка 282 · function

```
FString UE::PixelStreaming2Servers::Utils::ToString(TArrayView<uint8> UTF8Bytes)
```

AST · строки 282–287

```
284 Объявляет — FUTF8ToTCHAR Converted((const ANSICHAR*)UTF8Bytes.GetData(), UTF8Bytes.Num());
285 Объявляет — FString OutString(Converted.Length(), Converted.Get());
286 Возвращает OutString
```

<a id="sym-469212"></a>

## UE::PixelStreaming2Servers::Utils::ToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerUtils.cpp, строка 289 · function

```
FString UE::PixelStreaming2Servers::Utils::ToString(TSharedPtr<FJsonObject> JSONObj)
```

AST · строки 289–299

```
291 Объявляет — FString Res;
292 Объявляет — auto JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&Res);
293 Объявляет — bool bSerialized = FJsonSerializer::Serialize(JSONObj.ToSharedRef(), JsonWriter);
294 Если (!bSerialized)
296   Вызывает UE_LOGF(LogPixelStreaming2Servers, Error, "Failed to stringify JSON object.")
298 Возвращает Res
```

<a id="sym-469213"></a>

## UE::PixelStreaming2Servers::Utils::ToJSON

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerUtils.cpp, строка 301 · function

```
TSharedPtr<FJsonObject> UE::PixelStreaming2Servers::Utils::ToJSON(const FString & InString)
```

AST · строки 301–310

```
303 Объявляет — TSharedPtr<FJsonObject> OutJSON = MakeShared<FJsonObject>();
304 Объявляет — const auto JsonReader = TJsonReaderFactory<TCHAR>::Create(InString);
305 Если (FJsonSerializer::Deserialize(JsonReader, OutJSON))
307   Возвращает OutJSON
309 Возвращает nullptr
```

<a id="sym-469214"></a>

## UE::PixelStreaming2Servers::Utils::QueryOrSetProcessArgs

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerUtils.h, строка 21 · prototype

```
FString UE::PixelStreaming2Servers::Utils::QueryOrSetProcessArgs(FLaunchArgs & LaunchArgs,FString ArgKey,FString FallbackArgValue)
```

[Разбор связанной реализации](symbols-0470.md#sym-469204)

Комментарий исходника

```
Inspects the `LaunchArgs.ProcessArgs` for a string key matching `ArgKey`.
We assume `LaunchArgs.ProcessArgs` are passed as `--key=value` in a String.
@param LaunchArgs The launch args to get/set the ProcessArgs of.
@param ArgKey The key to look for in the `LaunchArgs.ProcessArgs`
@param FallbackArgValue If the key does not exist in the `LaunchArgs.ProcessArgs` this value to set for it in-place.
@return The extracted/set process arg.
```

<a id="sym-469215"></a>

## UE::PixelStreaming2Servers::Utils::LaunchChildProcess

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerUtils.h, строка 31 · prototype

```
TSharedPtr<FMonitoredProcess> UE::PixelStreaming2Servers::Utils::LaunchChildProcess(FString ExecutableAbsPath,FString Args,FString LogPrefix,bool bRunAsScript)
```

[Разбор связанной реализации](symbols-0470.md#sym-469201)

Комментарий исходника

```
Launches an executable or script as a child process of Unreal Engine.
Note: When running scripts they must be launchable through cmd.exe on Windows or bash on Linux.
@param ExecutableAbsPath The absolute path to the executable or script we want to run.
@param Args The argument to pass to the child process we are launching.
@param LogPrefix If the child process has output the prefix to put on the UE log message for that output.
@param bRunAsScript If true the `ExecutableAbsPath` will be passed to cmd/bash.
```

<a id="sym-469216"></a>

## UE::PixelStreaming2Servers::Utils::GetResourcesDir

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerUtils.h, строка 39 · prototype

```
bool UE::PixelStreaming2Servers::Utils::GetResourcesDir(FString & OutResourcesDir)
```

[Разбор связанной реализации](symbols-0470.md#sym-469205)

Комментарий исходника

```
Get the absolute path to the Pixel Streaming resources dir (changes based on whether called in editor or not.)
In editor this PixelStreaming2/Resources in a game this is Samples/PixelStreaming2
@param OutResourcesDir The absolute path to "resources" dir.
@return True if the returned path exists.
```

<a id="sym-469217"></a>

## UE::PixelStreaming2Servers::Utils::GetWebServersDir

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerUtils.h, строка 46 · prototype

```
bool UE::PixelStreaming2Servers::Utils::GetWebServersDir(FString & OutWebServersAbsPath)
```

[Разбор связанной реализации](symbols-0470.md#sym-469206)

Комментарий исходника

```
Get the absolute path to the webservers (changes based on whether called in editor or not.)
@param OutWebServersAbsPath The absolute path to the webservers.
@return True if the returned path exists.
```

<a id="sym-469218"></a>

## UE::PixelStreaming2Servers::Utils::GetDownloadedServer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerUtils.h, строка 55 · prototype

```
bool UE::PixelStreaming2Servers::Utils::GetDownloadedServer(FString & OutAbsPath,FString ServerDirectoryName)
```

[Разбор связанной реализации](symbols-0470.md#sym-469207)

Комментарий исходника

```
Attempts to get the absolute path to a downloaded server residing in the /Resources directory
of the Pixel Streaming plugin, if it exists.
@param OutAbsPath The absolute path of the downloaded server.
@param ServerDirectoryName The directory name of the server we should look for under /Resources
@return True if the scripts to launch the server exist at this location.
```

<a id="sym-469219"></a>

## UE::PixelStreaming2Servers::Utils::DownloadPixelStreaming2Servers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerUtils.h, строка 62 · prototype

```
TSharedPtr<FMonitoredProcess> UE::PixelStreaming2Servers::Utils::DownloadPixelStreaming2Servers(bool bSkipIfPresent)
```

[Разбор связанной реализации](symbols-0470.md#sym-469208)

Комментарий исходника

```
Download the Pixel Streaming servers using the `get_ps_servers` scripts.
@param bSkipIfPresent Servers will not be downloaded if they are already present.
@return The child process that is used to download the servers.
```

<a id="sym-469220"></a>

## UE::PixelStreaming2Servers::Utils::PopulateCirrusEndPoints

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerUtils.h, строка 70 · prototype

```
bool UE::PixelStreaming2Servers::Utils::PopulateCirrusEndPoints(FLaunchArgs & InLaunchArgs,TMap<EEndpoint,FURL> & OutEndPoints)
```

[Разбор связанной реализации](symbols-0470.md#sym-469209)

Комментарий исходника

```
Populates the cirrus endpoints by extracting endpoint information from the `InLaunchArgs.ProcessArgs`, and if not found, using defaults.
@param InLaunchArgs The launch args containing the process args that we will be inspecting.
@param OutEndPoints The end points for the server if we launch it with these launch args.
@param return True if the end point was added.
```

<a id="sym-469221"></a>

## UE::PixelStreaming2Servers::Utils::ToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerUtils.h, строка 77 · prototype

```
FString UE::PixelStreaming2Servers::Utils::ToString(FURL Url)
```

[Разбор связанной реализации](symbols-0470.md#sym-469210)

Комментарий исходника

```
Convert a `FURL` into a `FString`. `FURL::ToString()` already exists; however, it appends a problematic trailing slash to the output string.
@param Url The url to format into a string.
@return The url formatted without a trailing slash (the trailing slash messes up the Websocket clients).
```

<a id="sym-469222"></a>

## UE::PixelStreaming2Servers::Utils::ToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerUtils.h, строка 84 · prototype

```
FString UE::PixelStreaming2Servers::Utils::ToString(TArrayView<uint8> UTF8Bytes)
```

[Разбор связанной реализации](symbols-0470.md#sym-469211)

Комментарий исходника

```
Convert a UTF8 byte array to an FString
@param UTF8Bytes Byte array of UTF8 characters.
@return A string representation of the byte array.
```

<a id="sym-469223"></a>

## UE::PixelStreaming2Servers::Utils::ToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerUtils.h, строка 91 · prototype

```
FString UE::PixelStreaming2Servers::Utils::ToString(TSharedPtr<FJsonObject> JSONObj)
```

[Разбор связанной реализации](symbols-0470.md#sym-469212)

Комментарий исходника

```
Convert JSON object to FString.
@param JSONObj A JSON object.
@return The stringified JSON object.
```

<a id="sym-469224"></a>

## UE::PixelStreaming2Servers::Utils::ToJSON

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/ServerUtils.h, строка 98 · prototype

```
TSharedPtr<FJsonObject> UE::PixelStreaming2Servers::Utils::ToJSON(const FString & InString)
```

[Разбор связанной реализации](symbols-0470.md#sym-469213)

Комментарий исходника

```
Convert a JSON formatted string into a JSON object, if possible.
@param InString The JSON object expressed as a string.
@return The output json object or null on failure.
```

<a id="sym-469225"></a>

## UE::PixelStreaming2Servers::FSignallingServer::FSignallingServer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 13 · function

```
UE::PixelStreaming2Servers::FSignallingServer::FSignallingServer()
```

AST · строки 13–24

```
15 Вызывает StreamerMessageHandlers.Add("endpointId").BindRaw(this, &FSignallingServer::OnStreamerIdMessage)
16 Вызывает StreamerMessageHandlers.Add("ping").BindRaw(this, &FSignallingServer::OnStreamerPingMessage)
17 Вызывает StreamerMessageHandlers.Add("disconnectPlayer").BindRaw(this, &FSignallingServer::OnStreamerDisconnectMessage)
19 Вызывает PlayerMessageHandlers.Add("listStreamers").BindRaw(this, &FSignallingServer::OnPlayerListStreamersMessage)
20 Вызывает PlayerMessageHandlers.Add("subscribe").BindRaw(this, &FSignallingServer::OnPlayerSubscribeMessage)
21 Вызывает PlayerMessageHandlers.Add("unsubscribe").BindRaw(this, &FSignallingServer::OnPlayerUnsubscribeMessage)
22 Вызывает PlayerMessageHandlers.Add("stats").BindRaw(this, &FSignallingServer::OnPlayerStatsMessage)
23 Вызывает PlayerMessageHandlers.Add("ping").BindRaw(this, &FSignallingServer::OnPlayerPingMessage)
```

<a id="sym-469226"></a>

## UE::PixelStreaming2Servers::FSignallingServer::Stop

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 26 · function

```
void UE::PixelStreaming2Servers::FSignallingServer::Stop()
```

AST · строки 26–37

```
28 Если (StreamersWS)
30   Вызывает StreamersWS->Stop()
31   Вызывает StreamersWS.Reset()
33 Если (Probe)
35   Вызывает Probe.Reset()
```

<a id="sym-469227"></a>

## UE::PixelStreaming2Servers::FSignallingServer::TestConnection

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 39 · function

```
bool UE::PixelStreaming2Servers::FSignallingServer::TestConnection()
```

AST · строки 39–62

```
41 Если (bIsReady)
43   Возвращает true
45 Иначе
47   Объявляет — const bool bConnected = Probe && Probe->Probe();
48   Если (bConnected)
51     Вызывает Probe->Close()
52     Вызывает Probe.Reset()
55     Возвращает true
57   Иначе
59     Возвращает false
```

<a id="sym-469228"></a>

## UE::PixelStreaming2Servers::OriginHasPort

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 67 · function

```
bool UE::PixelStreaming2Servers::OriginHasPort(const FString & InOrigin)
```

AST · строки 67–89

```
69 Объявляет — int32 SchemeEnd;
70 Если (InOrigin.FindChar(TEXT('/'), SchemeEnd) && InOrigin.Mid(SchemeEnd).StartsWith(TEXT("//")))
72   Объявляет — FString AfterScheme = InOrigin.Mid(SchemeEnd + 3);
75   Если (AfterScheme.StartsWith(TEXT("[")))
77     Объявляет — int32 BracketEnd;
78     Если (AfterScheme.FindChar(TEXT(']'), BracketEnd))
80       Возвращает AfterScheme.Mid(BracketEnd + 1).StartsWith(TEXT(":"))
82     Возвращает false
86   Возвращает AfterScheme.Contains(TEXT(":"))
88 Возвращает false
```

<a id="sym-469229"></a>

## UE::PixelStreaming2Servers::FSignallingServer::FilterConnection

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 91 · function

```
EWebsocketConnectionFilterResult UE::PixelStreaming2Servers::FSignallingServer::FilterConnection(FString Origin,FString ClientIP)
```

AST · строки 91–123

```
94 Если (AllowedOrigins.Num() == 0)
96   Возвращает EWebsocketConnectionFilterResult::ConnectionAccepted
100 Если (AllowedOrigins.Contains(TEXT("*:*")))
102   Возвращает EWebsocketConnectionFilterResult::ConnectionAccepted
106 Объявляет — FString NormalizedOrigin = Origin;
107 Если (!OriginHasPort(NormalizedOrigin))
109   Обновляет NormalizedOrigin операцией += с TEXT(":*")
113 Перебор — for (const FString& AllowedOrigin : AllowedOrigins)
115   Если (NormalizedOrigin.MatchesWildcard(AllowedOrigin, ESearchCase::IgnoreCase))
117     Возвращает EWebsocketConnectionFilterResult::ConnectionAccepted
121 Вызывает UE_LOGFMT(LogPixelStreaming2Servers, Warning, "Rejected WebSocket connection from origin '{0}' (client IP: {1}). Allowed origins: [{2}]", Origin, ClientIP, FString::Join(AllowedOrigins, TEXT(", ")))
122 Возвращает EWebsocketConnectionFilterResult::ConnectionRefused
```

<a id="sym-469230"></a>

## UE::PixelStreaming2Servers::FSignallingServer::LaunchImpl

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 125 · function

```
bool UE::PixelStreaming2Servers::FSignallingServer::LaunchImpl(FLaunchArgs & InLaunchArgs,TMap<EEndpoint,FURL> & OutEndpoints)
```

AST · строки 125–231

```
127 Вызывает Utils::PopulateCirrusEndPoints(InLaunchArgs, OutEndpoints)
128 Объявляет — FURL PlayersURL = OutEndpoints[EEndpoint::Signalling_Players];
129 Объявляет — FURL StreamerURL = OutEndpoints[EEndpoint::Signalling_Streamer];
132 Объявляет — FString AllowedOriginsArg = Utils::QueryOrSetProcessArgs(InLaunchArgs, TEXT("--AllowedOrigins="), TEXT(""));
133 Если (!AllowedOriginsArg.IsEmpty())
135   Вызывает AllowedOriginsArg.ParseIntoArray(AllowedOrigins, TEXT(","), true)
136   Перебор — for (FString& AllowedOrigin : AllowedOrigins)
138     Вызывает AllowedOrigin.TrimStartAndEndInline()
140     Если (!OriginHasPort(AllowedOrigin))
142       Обновляет AllowedOrigin операцией += с TEXT(":*")
145   Вызывает UE_LOGFMT(LogPixelStreaming2Servers, Log, "CORS filtering enabled. Allowed origins: {0}", AllowedOriginsArg)
149 Объявляет — FString EnableIPv6Str = Utils::QueryOrSetProcessArgs(InLaunchArgs, TEXT("--EnableIPv6="), TEXT("false"));
150 Объявляет — IWebSocketServer::ENetworkProtocol PlayerProtocol = IWebSocketServer::ENetworkProtocol::IPv4;
151 Если (EnableIPv6Str == TEXT("true"))
153   Записывает в PlayerProtocol значение IWebSocketServer::ENetworkProtocol::IPv4 | IWebSocketServer::ENetworkProtocol::IPv6
159 Записывает в StreamersWS значение MakeUnique<FWebSocketServerWrapper>()
161 Если (AllowedOrigins.Num() > 0)
163   Объявляет — FWebSocketFilterConnectionCallback FilterCallback;
164   Вызывает FilterCallback.BindRaw(this, &FSignallingServer::FilterConnection)
165   Вызывает StreamersWS->SetFilterConnectionCallback(MoveTemp(FilterCallback))
167 Вызывает StreamersWS->OnMessage.AddRaw(this, &FSignallingServer::OnStreamerMessage)
168 Вызывает StreamersWS->OnOpenConnection.AddRaw(this, &FSignallingServer::OnStreamerConnected)
169 Вызывает StreamersWS->OnClosedConnection.AddRaw(this, &FSignallingServer::OnStreamerDisconnected)
170 Объявляет — bool bLaunchedStreamerServer = StreamersWS->Launch(StreamerURL.Port);
172 Если (!bLaunchedStreamerServer)
174   Вызывает UE_LOGF(LogPixelStreaming2Servers, Error, "Failed to launch websocket server for streamers on port=%d", StreamerURL.Port)
175   Возвращает false
178 Объявляет — FString ServeHttpsString = Utils::QueryOrSetProcessArgs(InLaunchArgs, TEXT("--ServeHttps="), TEXT("false"));
179 Объявляет — bool bServeHttps = ServeHttpsString == TEXT("true");
180 Объявляет — FWebSocketServerCertificates Certificates;
181 Если (bServeHttps)
183   Объявляет — FString CertificatePath = Utils::QueryOrSetProcessArgs(InLaunchArgs, TEXT("--CertificatePath="), TEXT(""));
184   Если (!CertificatePath.IsEmpty())
186     Вызывает Certificates.SetCertificateFilePath(CertificatePath)
189   Объявляет — FString PrivateKeyPath = Utils::QueryOrSetProcessArgs(InLaunchArgs, TEXT("--PrivateKeyPath="), TEXT(""));
190   Если (!PrivateKeyPath.IsEmpty())
192     Вызывает Certificates.SetPrivateKeyFilePath(PrivateKeyPath)
199 Записывает в PlayersWS значение MakeUnique<FWebSocketServerWrapper>()
200 Вызывает PlayersWS->SetNetworkProtocol(PlayerProtocol)
201 Если (AllowedOrigins.Num() > 0)
203   Объявляет — FWebSocketFilterConnectionCallback FilterCallback;
204   Вызывает FilterCallback.BindRaw(this, &FSignallingServer::FilterConnection)
205   Вызывает PlayersWS->SetFilterConnectionCallback(MoveTemp(FilterCallback))
207 Вызывает PlayersWS->EnableWebServer(GenerateDirectoriesToServe(), bServeHttps, Certificates)
208 Вызывает PlayersWS->OnMessage.AddRaw(this, &FSignallingServer::OnPlayerMessage)
209 Вызывает PlayersWS->OnOpenConnection.AddRaw(this, &FSignallingServer::OnPlayerConnected)
210 Вызывает PlayersWS->OnClosedConnection.AddRaw(this, &FSignallingServer::OnPlayerDisconnected)
211 Объявляет — bool bLaunchedPlayerServer = PlayersWS->Launch(PlayersURL.Port);
213 Если (!bLaunchedPlayerServer)
215   Вызывает UE_LOGF(LogPixelStreaming2Servers, Error, "Failed to launch websocket server for players on port=%d", PlayersURL.Port)
216   Возвращает false
223 Если (bPollUntilReady)
225   Объявляет — TArray<FString> Protocols;
226   Вызывает Protocols.Add(FString(TEXT("binary")))
227   Записывает в Probe значение MakeUnique<FWebSocketProbe>(StreamerURL, Protocols)
230 Возвращает true
```

<a id="sym-469231"></a>

## UE::PixelStreaming2Servers::FSignallingServer::GetPathOnDisk

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 233 · function

```
FString UE::PixelStreaming2Servers::FSignallingServer::GetPathOnDisk()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает FString()
```

<a id="sym-469232"></a>

## UE::PixelStreaming2Servers::FSignallingServer::GenerateDirectoriesToServe

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 238 · function

```
TArray<FWebSocketHttpMount> UE::PixelStreaming2Servers::FSignallingServer::GenerateDirectoriesToServe() const
```

AST · строки 238–281

```
240 Объявляет — FString ServersDir;
241 Объявляет — bool bServersDirExists = Utils::GetWebServersDir(ServersDir);
242 Если (bServersDirExists)
244   Записывает в ServersDir значение ServersDir / TEXT("SignallingWebServer")
245   Записывает в bServersDirExists значение FPaths::DirectoryExists(ServersDir)
248 Объявляет — TArray<FWebSocketHttpMount> MountsArr;
250 Ветка препроцессора — #if WITH_EDITOR
253   Если (!bServersDirExists)
255     Объявляет — FString OutResourcesDir;
256     Объявляет — bool bResourcesDirExists = Utils::GetResourcesDir(OutResourcesDir);
257     Объявляет — FString NotFoundDir = OutResourcesDir / TEXT("NotFound");
259     Если (bResourcesDirExists && FPaths::DirectoryExists(NotFoundDir))
261       Объявляет — FWebSocketHttpMount Mount;
262       Вызывает Mount.SetPathOnDisk(NotFoundDir)
263       Вызывает Mount.SetWebPath(FString(TEXT("/")))
264       Вызывает Mount.SetDefaultFile(FString(TEXT("not_found.html")))
265       Вызывает MountsArr.Add(Mount)
266       Возвращает MountsArr
272 Объявляет — FWebSocketHttpMount PublicMount;
273 Вызывает PublicMount.SetPathOnDisk(ServersDir / TEXT("www"))
274 Вызывает PublicMount.SetWebPath(FString(TEXT("/")))
275 Вызывает PublicMount.SetDefaultFile(FString(TEXT("player.html")))
276 Вызывает MountsArr.Add(PublicMount)
280 Возвращает MountsArr
```

<a id="sym-469233"></a>

## UE::PixelStreaming2Servers::FSignallingServer::CreateConfigJSON

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 283 · function

```
TSharedRef<FJsonObject> UE::PixelStreaming2Servers::FSignallingServer::CreateConfigJSON() const
```

AST · строки 283–295

```
286 Объявляет — TArray<TSharedPtr<FJsonValue>> IceServersArr;
288 Объявляет — TSharedPtr<FJsonObject> PeerConnectionOptionsJSON = MakeShared<FJsonObject>();
289 Вызывает PeerConnectionOptionsJSON->SetArrayField(FString(TEXT("iceServers")), IceServersArr)
291 Объявляет — TSharedRef<FJsonObject> ConfigJSON = MakeShared<FJsonObject>();
292 Вызывает ConfigJSON->SetStringField(FString(TEXT("type")), FString(TEXT("config")))
293 Вызывает ConfigJSON->SetObjectField(FString(TEXT("peerConnectionOptions")), PeerConnectionOptionsJSON)
294 Возвращает ConfigJSON
```

<a id="sym-469234"></a>

## UE::PixelStreaming2Servers::FSignallingServer::ParseMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 297 · function

```
TSharedPtr<FJsonObject> UE::PixelStreaming2Servers::FSignallingServer::ParseMessage(const FString & InMessage,FString & OutMessageType) const
```

AST · строки 297–313

```
299 Объявляет — TSharedPtr<FJsonObject> JSONObj = Utils::ToJSON(InMessage);
300 Если (!JSONObj)
302   Вызывает UE_LOGF(LogPixelStreaming2Servers, Error, "Failed to parse message: %ls", *InMessage)
303   Возвращает nullptr
306 Если (!JSONObj->TryGetStringField(TEXT("type"), OutMessageType))
308   Вызывает UE_LOGF(LogPixelStreaming2Servers, Warning, "Incoming message did not contain a 'type' field: %ls", *InMessage)
309   Возвращает nullptr
312 Возвращает JSONObj
```

<a id="sym-469235"></a>

## UE::PixelStreaming2Servers::FSignallingServer::SubscribePlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 315 · function

```
void UE::PixelStreaming2Servers::FSignallingServer::SubscribePlayer(uint16 PlayerConnectionId,const FString & StreamerName)
```

AST · строки 315–352

```
317 Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Subscribing player %d to streamer %ls", PlayerConnectionId, *StreamerName)
319 Объявляет — uint16 StreamerConnectionId;
320 Если (!StreamersWS->GetNamedConnection(StreamerName, StreamerConnectionId))
322   Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Streamer name %ls does not exist", *StreamerName)
323   Завершает вызов без значения
326 Если (!StreamersWS->GetConnections().Contains(StreamerConnectionId))
328   Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Streamer %d does not exist", StreamerConnectionId)
329   Завершает вызов без значения
332 Если (PlayerSubscriptions.Contains(PlayerConnectionId))
335   Вызывает UnsubscribePlayer(PlayerConnectionId)
339 Объявляет — FWebSocketConnection* PlayerWS = (*PlayersWS->GetConnections().Find(PlayerConnectionId)).Get();
340 Объявляет — bool bUESendsOffer = !PlayerWS->GetUrlArgs().Contains(TEXT("OfferToReceive=true"));
343 Объявляет — TSharedRef<FJsonObject> OnPlayerConnectedJSON = MakeShared<FJsonObject>();
344 Вызывает OnPlayerConnectedJSON->SetStringField(TEXT("type"), "playerConnected")
345 Вызывает OnPlayerConnectedJSON->SetStringField(TEXT("playerId"), FString::FromInt(PlayerConnectionId))
346 Вызывает OnPlayerConnectedJSON->SetBoolField(TEXT("dataChannel"), true)
347 Вызывает OnPlayerConnectedJSON->SetBoolField(TEXT("sfu"), false)
348 Вызывает OnPlayerConnectedJSON->SetBoolField(TEXT("sendOffer"), bUESendsOffer)
349 Вызывает SendStreamerMessage(StreamerConnectionId, OnPlayerConnectedJSON)
351 Вызывает PlayerSubscriptions.Add(PlayerConnectionId, StreamerConnectionId)
```

<a id="sym-469236"></a>

## UE::PixelStreaming2Servers::FSignallingServer::UnsubscribePlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 354 · function

```
void UE::PixelStreaming2Servers::FSignallingServer::UnsubscribePlayer(uint16 PlayerConnectionId)
```

AST · строки 354–369

```
356 Если (PlayerSubscriptions.Contains(PlayerConnectionId))
358   Объявляет — const uint16 StreamerConnectionId = PlayerSubscriptions[PlayerConnectionId];
359   Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Unsubscribing player %d from streamer %d", PlayerConnectionId, StreamerConnectionId)
362   Объявляет — TSharedRef<FJsonObject> OnPlayerDisconnectedJSON = MakeShared<FJsonObject>();
363   Вызывает OnPlayerDisconnectedJSON->SetStringField(TEXT("type"), "playerDisconnected")
364   Вызывает OnPlayerDisconnectedJSON->SetStringField(TEXT("playerId"), FString::FromInt(PlayerConnectionId))
365   Вызывает SendStreamerMessage(StreamerConnectionId, OnPlayerDisconnectedJSON)
367   Вызывает PlayerSubscriptions.Remove(PlayerConnectionId)
```

<a id="sym-469237"></a>

## UE::PixelStreaming2Servers::FSignallingServer::SendPlayerMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 371 · function

```
void UE::PixelStreaming2Servers::FSignallingServer::SendPlayerMessage(uint16 PlayerId,TSharedPtr<FJsonObject> JSONObj,bool bLog)
```

AST · строки 371–379

```
373 Объявляет — const FString MessageString = Utils::ToString(JSONObj);
374 Если (bLog)
376   Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Sending to player id=%d: %ls", PlayerId, *MessageString)
378 Вызывает PlayersWS->Send(PlayerId, MessageString)
```

<a id="sym-469238"></a>

## UE::PixelStreaming2Servers::FSignallingServer::SendStreamerMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 381 · function

```
void UE::PixelStreaming2Servers::FSignallingServer::SendStreamerMessage(uint16 StreamerId,TSharedPtr<FJsonObject> JSONObj,bool bLog)
```

AST · строки 381–389

```
383 Объявляет — const FString MessageString = Utils::ToString(JSONObj);
384 Если (bLog)
386   Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Sending to streamer id=%d: %ls", StreamerId, *MessageString)
388 Вызывает StreamersWS->Send(StreamerId, MessageString)
```

<a id="sym-469239"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnStreamerConnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 391 · function

```
void UE::PixelStreaming2Servers::FSignallingServer::OnStreamerConnected(uint16 ConnectionId)
```

AST · строки 391–405

```
393 Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Streamer websocket connected, id=%d", ConnectionId)
396 Объявляет — TSharedPtr<FJsonObject> JSONObj = CreateConfigJSON();
397 Вызывает SendStreamerMessage(ConnectionId, JSONObj)
400 Объявляет — TSharedRef<FJsonObject> idJSON = MakeShared<FJsonObject>();
401 Вызывает idJSON->SetStringField(TEXT("type"), "identify")
402 Вызывает SendStreamerMessage(ConnectionId, idJSON)
404 Вызывает StreamersWS->NameConnection(ConnectionId, LEGACY_NAME)
```

<a id="sym-469240"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnStreamerDisconnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 407 · function

```
void UE::PixelStreaming2Servers::FSignallingServer::OnStreamerDisconnected(uint16 ConnectionId)
```

AST · строки 407–420

```
409 Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Streamer websocket disconnected, id=%d", ConnectionId)
411 Перебор — for (auto& ConnectionPair : PlayerSubscriptions)
413   Объявляет — const uint16 StreamerConnectionId = ConnectionPair.Key;
414   Объявляет — const uint16 PlayerConnectionId = ConnectionPair.Value;
415   Если (StreamerConnectionId == ConnectionId)
417     Вызывает UnsubscribePlayer(PlayerConnectionId)
```

<a id="sym-469241"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnStreamerMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 422 · function

```
void UE::PixelStreaming2Servers::FSignallingServer::OnStreamerMessage(uint16 ConnectionId,TArrayView<uint8> Message)
```

AST · строки 422–454

```
424 Объявляет — const FString Msg = Utils::ToString(Message);
426 Объявляет — FString MsgType;
427 Объявляет — TSharedPtr<FJsonObject> JSONObj = ParseMessage(Msg, MsgType);
428 Если (!JSONObj)
430   Вызывает UE_LOGF(LogPixelStreaming2Servers, Error, "Failed to parse incoming streamer message.")
431   Завершает вызов без значения
434 Если (auto* Handler = StreamerMessageHandlers.Find(MsgType))
436   Вызывает UE_LOGFMT(LogPixelStreaming2Servers, Log, "From Streamer id={0}: {1}", ConnectionId, Msg)
437   Вызывает Handler->Execute(ConnectionId, JSONObj)
439 Иначе
442   Объявляет — uint16 PlayerConnectionId;
443   Если (!JSONObj->TryGetNumberField(TEXT("playerId"), PlayerConnectionId))
445     Вызывает UE_LOGF(LogPixelStreaming2Servers, Warning, "Message did not contain a field called 'playerId' - message=%ls", *Msg)
446     Завершает вызов без значения
450   Вызывает JSONObj->RemoveField(TEXT("playerId"))
451   Вызывает UE_LOGFMT(LogPixelStreaming2Servers, Log, "Forwarding from Streamer [{0}] to Player [{1}]: {2}", ConnectionId, PlayerConnectionId, Msg)
452   Вызывает SendPlayerMessage(PlayerConnectionId, JSONObj, false /* don't log outgoing message as we just did it here */)
```

<a id="sym-469242"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnPlayerConnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 456 · function

```
void UE::PixelStreaming2Servers::FSignallingServer::OnPlayerConnected(uint16 ConnectionId)
```

AST · строки 456–461

```
459 Объявляет — TSharedPtr<FJsonObject> ConfigJSON = CreateConfigJSON();
460 Вызывает SendPlayerMessage(ConnectionId, ConfigJSON)
```

<a id="sym-469243"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnPlayerDisconnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 463 · function

```
void UE::PixelStreaming2Servers::FSignallingServer::OnPlayerDisconnected(uint16 ConnectionId)
```

Передаёт управление UnsubscribePlayer с аргументами ConnectionId. Сам вызов записан как отдельная инструкция.

AST · строки 463–466

```
465 Вызывает UnsubscribePlayer(ConnectionId)
```

<a id="sym-469244"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnPlayerMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 468 · function

```
void UE::PixelStreaming2Servers::FSignallingServer::OnPlayerMessage(uint16 ConnectionId,TArrayView<uint8> Message)
```

AST · строки 468–505

```
470 Объявляет — const FString Msg = Utils::ToString(Message);
472 Объявляет — FString MsgType;
473 Объявляет — TSharedPtr<FJsonObject> JSONObj = ParseMessage(Msg, MsgType);
474 Если (!JSONObj)
476   Вызывает UE_LOGF(LogPixelStreaming2Servers, Error, "Failed to parse incoming player message.")
477   Завершает вызов без значения
480 Если (auto* Handler = PlayerMessageHandlers.Find(MsgType))
482   Вызывает UE_LOGFMT(LogPixelStreaming2Servers, Log, "From Player id={0}: {1}", ConnectionId, Msg)
483   Вызывает Handler->Execute(ConnectionId, JSONObj)
485 Иначе
487   Если (!PlayerSubscriptions.Contains(ConnectionId))
489     Объявляет — TArray<FString> StreamerConnections = StreamersWS->GetConnectionNames();
490     Если (StreamerConnections.Num() == 0)
492       Вызывает UE_LOGFMT(LogPixelStreaming2Servers, Error, "Player {0} sent a message, but no streamers were connected", ConnectionId)
493       Завершает вызов без значения
496     Вызывает UE_LOGFMT(LogPixelStreaming2Servers, Log, "Player {0} attempted to send an outgoing message without having subscribed first. Defaulting to {1}", ConnectionId, StreamerConnections[0])
497     Вызывает SubscribePlayer(ConnectionId, StreamerConnections[0])
501   Вызывает JSONObj->SetStringField(TEXT("playerId"), FString::FromInt(ConnectionId))
502   Вызывает UE_LOGFMT(LogPixelStreaming2Servers, Log, "Forwarding from Player [{0}] to Streamer [{1}]: {2}", ConnectionId, PlayerSubscriptions[ConnectionId], Msg)
503   Вызывает SendStreamerMessage(PlayerSubscriptions[ConnectionId], JSONObj, false /* don't log outgoing message as we just did it here */)
```

<a id="sym-469245"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnStreamerIdMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 507 · function

```
void UE::PixelStreaming2Servers::FSignallingServer::OnStreamerIdMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

AST · строки 507–515

```
509 Объявляет — FString StreamerName;
510 Если (JSONObj->TryGetStringField(TEXT("id"), StreamerName))
512   Вызывает StreamersWS->NameConnection(ConnectionId, StreamerName)
513   Вызывает StreamersWS->RemoveName(LEGACY_NAME)
```

<a id="sym-469246"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnStreamerPingMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 517 · function

```
void UE::PixelStreaming2Servers::FSignallingServer::OnStreamerPingMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

AST · строки 517–524

```
519 Объявляет — const double UnixTime = FDateTime::UtcNow().ToUnixTimestamp();
520 Объявляет — TSharedRef<FJsonObject> PongJSON = MakeShared<FJsonObject>();
521 Вызывает PongJSON->SetStringField(TEXT("type"), "pong")
522 Вызывает PongJSON->SetNumberField(TEXT("time"), UnixTime)
523 Вызывает SendStreamerMessage(ConnectionId, PongJSON)
```

<a id="sym-469247"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnStreamerDisconnectMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 526 · function

```
void UE::PixelStreaming2Servers::FSignallingServer::OnStreamerDisconnectMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

AST · строки 526–538

```
528 Объявляет — uint16 PlayerConnectionId;
529 Если (!JSONObj->TryGetNumberField(TEXT("playerId"), PlayerConnectionId))
531   Вызывает UE_LOGF(LogPixelStreaming2Servers, Warning, "Disconnect message did not contain a field called 'playerId'")
532   Завершает вызов без значения
536 Вызывает UnsubscribePlayer(PlayerConnectionId)
537 Вызывает PlayersWS->Close(PlayerConnectionId)
```

<a id="sym-469248"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnPlayerPingMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 540 · function

```
void UE::PixelStreaming2Servers::FSignallingServer::OnPlayerPingMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

AST · строки 540–547

```
542 Объявляет — const double UnixTime = FDateTime::UtcNow().ToUnixTimestamp();
543 Объявляет — TSharedRef<FJsonObject> PongJSON = MakeShared<FJsonObject>();
544 Вызывает PongJSON->SetStringField(TEXT("type"), "pong")
545 Вызывает PongJSON->SetNumberField(TEXT("time"), UnixTime)
546 Вызывает SendPlayerMessage(ConnectionId, PongJSON)
```

<a id="sym-469249"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnPlayerListStreamersMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 549 · function

```
void UE::PixelStreaming2Servers::FSignallingServer::OnPlayerListStreamersMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

AST · строки 549–561

```
551 Объявляет — TSharedRef<FJsonObject> listJSON = MakeShared<FJsonObject>();
552 Объявляет — const TArray<FString> Names = StreamersWS->GetConnectionNames();
553 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonNames;
554 Перебор — for (const FString& Name : Names)
556   Вызывает JsonNames.Add(MakeShared<FJsonValueString>(Name))
558 Вызывает listJSON->SetStringField(TEXT("type"), TEXT("streamerList"))
559 Вызывает listJSON->SetArrayField(TEXT("ids"), JsonNames)
560 Вызывает SendPlayerMessage(ConnectionId, listJSON)
```

<a id="sym-469250"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnPlayerSubscribeMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 563 · function

```
void UE::PixelStreaming2Servers::FSignallingServer::OnPlayerSubscribeMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

AST · строки 563–574

```
565 Объявляет — FString StreamerName;
566 Если (!JSONObj->TryGetStringField(TEXT("streamerId"), StreamerName))
568   Вызывает UE_LOGF(LogPixelStreaming2Servers, Error, "Player %d subscribe message missing streamerId.", ConnectionId)
570 Иначе
572   Вызывает SubscribePlayer(ConnectionId, StreamerName)
```

<a id="sym-469251"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnPlayerUnsubscribeMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 576 · function

```
void UE::PixelStreaming2Servers::FSignallingServer::OnPlayerUnsubscribeMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

Передаёт управление UnsubscribePlayer с аргументами ConnectionId. Сам вызов записан как отдельная инструкция.

AST · строки 576–579

```
578 Вызывает UnsubscribePlayer(ConnectionId)
```

<a id="sym-469252"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnPlayerStatsMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 581 · function

```
void UE::PixelStreaming2Servers::FSignallingServer::OnPlayerStatsMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

AST · строки 581–584

```
583 Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Player %d stats = \n %ls", ConnectionId, *Utils::ToString(JSONObj.ToSharedRef()))
```

<a id="sym-469253"></a>

## UE::PixelStreaming2Servers::FSignallingServer::GetNumStreamers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.cpp, строка 586 · function

```
void UE::PixelStreaming2Servers::FSignallingServer::GetNumStreamers(TFunction<void (uint16)> OnNumStreamersReceived)
```

AST · строки 586–603

```
588 Если (StreamersWS)
590   Объявляет — int NConnections = StreamersWS->Count();
592   Если (Probe && Probe->IsConnected())
594     Записывает в NConnections значение NConnections - 1
596   Вызывает OnNumStreamersReceived(NConnections)
598 Иначе
601   Вызывает OnNumStreamersReceived(0)
```

<a id="sym-469254"></a>

## UE::PixelStreaming2Servers::FSignallingServer::FSignallingServer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 20 · prototype

```
UE::PixelStreaming2Servers::FSignallingServer::FSignallingServer()
```

[Разбор связанной реализации](symbols-0470.md#sym-469225)

<a id="sym-469255"></a>

## UE::PixelStreaming2Servers::FSignallingServer::~FSignallingServer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 21 · prototype

```
UE::PixelStreaming2Servers::FSignallingServer::~FSignallingServer()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469256"></a>

## UE::PixelStreaming2Servers::FSignallingServer::Stop

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 24 · prototype

```
void UE::PixelStreaming2Servers::FSignallingServer::Stop()
```

[Разбор связанной реализации](symbols-0470.md#sym-469226)

Комментарий исходника

```
Begin FServerBase
```

<a id="sym-469257"></a>

## UE::PixelStreaming2Servers::FSignallingServer::TestConnection

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 25 · prototype

```
bool UE::PixelStreaming2Servers::FSignallingServer::TestConnection()
```

[Разбор связанной реализации](symbols-0470.md#sym-469227)

<a id="sym-469258"></a>

## UE::PixelStreaming2Servers::FSignallingServer::LaunchImpl

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 26 · prototype

```
bool UE::PixelStreaming2Servers::FSignallingServer::LaunchImpl(FLaunchArgs & InLaunchArgs,TMap<EEndpoint,FURL> & OutEndpoints)
```

[Разбор связанной реализации](symbols-0470.md#sym-469230)

<a id="sym-469259"></a>

## UE::PixelStreaming2Servers::FSignallingServer::GetPathOnDisk

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 27 · prototype

```
FString UE::PixelStreaming2Servers::FSignallingServer::GetPathOnDisk()
```

[Разбор связанной реализации](symbols-0470.md#sym-469231)

<a id="sym-469260"></a>

## UE::PixelStreaming2Servers::FSignallingServer::GetNumStreamers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 28 · prototype

```
void UE::PixelStreaming2Servers::FSignallingServer::GetNumStreamers(TFunction<void (uint16)> OnNumStreamersReceived)
```

[Разбор связанной реализации](symbols-0470.md#sym-469253)

<a id="sym-469261"></a>

## UE::PixelStreaming2Servers::FSignallingServer::GenerateDirectoriesToServe

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 32 · prototype

```
TArray<FWebSocketHttpMount> UE::PixelStreaming2Servers::FSignallingServer::GenerateDirectoriesToServe() const
```

[Разбор связанной реализации](symbols-0470.md#sym-469232)

<a id="sym-469262"></a>

## UE::PixelStreaming2Servers::FSignallingServer::CreateConfigJSON

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 33 · prototype

```
TSharedRef<FJsonObject> UE::PixelStreaming2Servers::FSignallingServer::CreateConfigJSON() const
```

[Разбор связанной реализации](symbols-0470.md#sym-469233)

<a id="sym-469263"></a>

## UE::PixelStreaming2Servers::FSignallingServer::ParseMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 34 · prototype

```
TSharedPtr<FJsonObject> UE::PixelStreaming2Servers::FSignallingServer::ParseMessage(const FString & InMessage,FString & OutMessageType) const
```

[Разбор связанной реализации](symbols-0470.md#sym-469234)

<a id="sym-469264"></a>

## UE::PixelStreaming2Servers::FSignallingServer::SubscribePlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 36 · prototype

```
void UE::PixelStreaming2Servers::FSignallingServer::SubscribePlayer(uint16 PlayerConnectionId,const FString & StreamerName)
```

[Разбор связанной реализации](symbols-0470.md#sym-469235)

<a id="sym-469265"></a>

## UE::PixelStreaming2Servers::FSignallingServer::UnsubscribePlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 37 · prototype

```
void UE::PixelStreaming2Servers::FSignallingServer::UnsubscribePlayer(uint16 PlayerConnectionId)
```

[Разбор связанной реализации](symbols-0470.md#sym-469236)

<a id="sym-469266"></a>

## UE::PixelStreaming2Servers::FSignallingServer::SendPlayerMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 39 · prototype

```
void UE::PixelStreaming2Servers::FSignallingServer::SendPlayerMessage(uint16 PlayerId,TSharedPtr<FJsonObject> JSONObj,bool bLog=true)
```

[Разбор связанной реализации](symbols-0470.md#sym-469237)

<a id="sym-469267"></a>

## UE::PixelStreaming2Servers::FSignallingServer::SendStreamerMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 40 · prototype

```
void UE::PixelStreaming2Servers::FSignallingServer::SendStreamerMessage(uint16 StreamerId,TSharedPtr<FJsonObject> JSONObj,bool bLog=true)
```

[Разбор связанной реализации](symbols-0470.md#sym-469238)

<a id="sym-469268"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnStreamerConnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 43 · prototype

```
void UE::PixelStreaming2Servers::FSignallingServer::OnStreamerConnected(uint16 ConnectionId)
```

[Разбор связанной реализации](symbols-0470.md#sym-469239)

Комментарий исходника

```
event handlers
```

<a id="sym-469269"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnStreamerDisconnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 44 · prototype

```
void UE::PixelStreaming2Servers::FSignallingServer::OnStreamerDisconnected(uint16 ConnectionId)
```

[Разбор связанной реализации](symbols-0470.md#sym-469240)

<a id="sym-469270"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnStreamerMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 45 · prototype

```
void UE::PixelStreaming2Servers::FSignallingServer::OnStreamerMessage(uint16 ConnectionId,TArrayView<uint8> Message)
```

[Разбор связанной реализации](symbols-0470.md#sym-469241)

<a id="sym-469271"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnPlayerConnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 46 · prototype

```
void UE::PixelStreaming2Servers::FSignallingServer::OnPlayerConnected(uint16 ConnectionId)
```

[Разбор связанной реализации](symbols-0470.md#sym-469242)

<a id="sym-469272"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnPlayerDisconnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 47 · prototype

```
void UE::PixelStreaming2Servers::FSignallingServer::OnPlayerDisconnected(uint16 ConnectionId)
```

[Разбор связанной реализации](symbols-0470.md#sym-469243)

<a id="sym-469273"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnPlayerMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 48 · prototype

```
void UE::PixelStreaming2Servers::FSignallingServer::OnPlayerMessage(uint16 ConnectionId,TArrayView<uint8> Message)
```

[Разбор связанной реализации](symbols-0470.md#sym-469244)

<a id="sym-469274"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnStreamerIdMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 51 · prototype

```
void UE::PixelStreaming2Servers::FSignallingServer::OnStreamerIdMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

[Разбор связанной реализации](symbols-0470.md#sym-469245)

Комментарий исходника

```
message handlers
```

<a id="sym-469275"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnStreamerPingMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 52 · prototype

```
void UE::PixelStreaming2Servers::FSignallingServer::OnStreamerPingMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

[Разбор связанной реализации](symbols-0470.md#sym-469246)

<a id="sym-469276"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnStreamerDisconnectMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 53 · prototype

```
void UE::PixelStreaming2Servers::FSignallingServer::OnStreamerDisconnectMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

[Разбор связанной реализации](symbols-0470.md#sym-469247)

<a id="sym-469277"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnPlayerPingMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 54 · prototype

```
void UE::PixelStreaming2Servers::FSignallingServer::OnPlayerPingMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

[Разбор связанной реализации](symbols-0470.md#sym-469248)

<a id="sym-469278"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnPlayerListStreamersMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 55 · prototype

```
void UE::PixelStreaming2Servers::FSignallingServer::OnPlayerListStreamersMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

[Разбор связанной реализации](symbols-0470.md#sym-469249)

<a id="sym-469279"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnPlayerSubscribeMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 56 · prototype

```
void UE::PixelStreaming2Servers::FSignallingServer::OnPlayerSubscribeMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

[Разбор связанной реализации](symbols-0470.md#sym-469250)

<a id="sym-469280"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnPlayerUnsubscribeMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 57 · prototype

```
void UE::PixelStreaming2Servers::FSignallingServer::OnPlayerUnsubscribeMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

[Разбор связанной реализации](symbols-0470.md#sym-469251)

<a id="sym-469281"></a>

## UE::PixelStreaming2Servers::FSignallingServer::OnPlayerStatsMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 58 · prototype

```
void UE::PixelStreaming2Servers::FSignallingServer::OnPlayerStatsMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

[Разбор связанной реализации](symbols-0470.md#sym-469252)

<a id="sym-469282"></a>

## UE::PixelStreaming2Servers::FSignallingServer::FilterConnection

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 60 · prototype

```
EWebsocketConnectionFilterResult UE::PixelStreaming2Servers::FSignallingServer::FilterConnection(FString Origin,FString ClientIP)
```

[Разбор связанной реализации](symbols-0470.md#sym-469229)

<a id="sym-469283"></a>

## UE::PixelStreaming2Servers::FSignallingServer::DECLARE_DELEGATE_TwoParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SignallingServer.h, строка 70 · prototype

```
UE::PixelStreaming2Servers::FSignallingServer::DECLARE_DELEGATE_TwoParams(FMessageHandler,uint16,TSharedPtr<FJsonObject>)
```

Явное объявление · строки 70–70

```
Объявляет одноадресный делегат. Аргументы объявления — (FMessageHandler,uint16,TSharedPtr<FJsonObject>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-469284"></a>

## UE::PixelStreaming2::GetNextAvailablePort

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/SocketUtils.cpp, строка 12 · function

```
int UE::PixelStreaming2::GetNextAvailablePort(TOptional<int> StartingPort)
```

AST · строки 12–32

```
14 Объявляет — int32 CandidateNextPort = StartingPort.Get((4000 + NextGeneratedPort.Increment()) % 65535);
15 Объявляет — int32 NumRemainingPorts = 65535 - CandidateNextPort;
16 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
17 Объявляет — TSharedRef<FInternetAddr> LocalHostAddr = SocketSubsystem->CreateInternetAddr(FNetworkProtocolTypes::IPv4);
18 Вызывает LocalHostAddr->SetPort(CandidateNextPort)
22 Объявляет — FUniqueSocket Socket = SocketSubsystem->CreateUniqueSocket(NAME_Stream, TEXT("DummySocket"), FNetworkProtocolTypes::IPv4);
23 Объявляет — int32 BoundPort = SocketSubsystem->BindNextPort(Socket.Get(), LocalHostAddr.Get(), NumRemainingPorts, 1);
24 Если (BoundPort == 0)
26   Вызывает UE_LOGFMT(LogPixelStreaming2Servers, Warning, "Failed to find an available port!")
27   Возвращает -1
29 Записывает в CandidateNextPort значение BoundPort
31 Возвращает CandidateNextPort
```

<a id="sym-469285"></a>

## UE::PixelStreaming2Servers::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/Tests/ServerTests.cpp, строка 26 · prototype

```
UE::PixelStreaming2Servers::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FWaitForServerOrTimeout,TSharedPtr<IServer>,Server)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-469286"></a>

## UE::PixelStreaming2Servers::FWaitForServerOrTimeout::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/Tests/ServerTests.cpp, строка 27 · function

```
bool UE::PixelStreaming2Servers::FWaitForServerOrTimeout::Update()
```

AST · строки 27–34

```
29 Если (Server)
31   Возвращает Server->IsTimedOut() || Server->IsReady()
33 Возвращает true
```

<a id="sym-469287"></a>

## UE::PixelStreaming2Servers::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/Tests/ServerTests.cpp, строка 36 · prototype

```
UE::PixelStreaming2Servers::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FCleanupServer,TSharedPtr<IServer>,Server)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-469288"></a>

## UE::PixelStreaming2Servers::FCleanupServer::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/Tests/ServerTests.cpp, строка 37 · function

```
bool UE::PixelStreaming2Servers::FCleanupServer::Update()
```

AST · строки 37–44

```
39 Если (Server)
41   Вызывает Server->Stop()
43 Возвращает true
```

<a id="sym-469289"></a>

## UE::PixelStreaming2Servers::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/Tests/ServerTests.cpp, строка 46 · prototype

```
UE::PixelStreaming2Servers::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER(FCheckNumStreamers,TSharedPtr<IServer>,Server,uint16,ExpectedNumStreamers)
```

[Одноимённые определения макроса](macros.md#macro-420)

<a id="sym-469290"></a>

## UE::PixelStreaming2Servers::FCheckNumStreamers::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/Tests/ServerTests.cpp, строка 47 · function

```
bool UE::PixelStreaming2Servers::FCheckNumStreamers::Update()
```

AST · строки 47–71

```
49 Если (Server && Server->IsReady())
51   Объявляет — uint16 ActualNumberOfStreamers = 0;
53   Вызывает Server->GetNumStreamers([&ActualNumberOfStreamers](uint16 NumStreamers) { ActualNumberOfStreamers = NumStreamers; })
57   Объявляет — bool bTestPassed = ActualNumberOfStreamers == ExpectedNumStreamers;
58   Объявляет — FString LogString = FString::Printf(TEXT("Testing num ws connections. Actual=%d | Expected=%d"), ActualNumberOfStreamers, ExpectedNumStreamers);
59   Если (bTestPassed)
61     Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Success: %ls", *LogString)
62     Возвращает true
64   Иначе
64     Если (GetCurrentRunTime() > 2.0f)
66       Вызывает UE_LOGF(LogPixelStreaming2Servers, Error, "Failed (timed out after 2s): %ls", *LogString)
67       Возвращает true
70 Возвращает false
```

<a id="sym-469291"></a>

## UE::PixelStreaming2Servers::FCheckNumStreamers::Update::__anon0dad95500102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/Tests/ServerTests.cpp, строка 53 · function

```
UE::PixelStreaming2Servers::FCheckNumStreamers::Update::__anon0dad95500102(uint16 NumStreamers)
```

Лямбда AST · строки 53–55

```
53 Захват лямбды — [&ActualNumberOfStreamers]
54 Записывает в ActualNumberOfStreamers значение NumStreamers
```

<a id="sym-469292"></a>

## UE::PixelStreaming2Servers::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/Tests/ServerTests.cpp, строка 73 · prototype

```
UE::PixelStreaming2Servers::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FStartWebsocketClient,TSharedPtr<IServer>,Server,TSharedPtr<FWebSocketProbe>,Probe,FURL,WSStreamerURL)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-469293"></a>

## UE::PixelStreaming2Servers::FStartWebsocketClient::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/Tests/ServerTests.cpp, строка 74 · function

```
bool UE::PixelStreaming2Servers::FStartWebsocketClient::Update()
```

AST · строки 74–102

```
76 Если (GetCurrentRunTime() > 2.0f)
78   Вызывает UE_LOGF(LogPixelStreaming2Servers, Error, "Timed out after 2s of waiting for websocket to connect")
79   Возвращает true
83 Если (!Server || !Server->IsReady())
85   Возвращает false
88 Если (!Probe)
90   Возвращает false
93 Если (Probe->Probe())
95   Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Websocket client probe connected.")
96   Возвращает true
98 Иначе
100   Возвращает false
```

<a id="sym-469294"></a>

## UE::PixelStreaming2Servers::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/Tests/ServerTests.cpp, строка 104 · prototype

```
UE::PixelStreaming2Servers::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER(FCloseWebsocketClient,TSharedPtr<IServer>,Server,TSharedPtr<FWebSocketProbe>,Probe)
```

[Одноимённые определения макроса](macros.md#macro-420)

<a id="sym-469295"></a>

## UE::PixelStreaming2Servers::FCloseWebsocketClient::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/Tests/ServerTests.cpp, строка 105 · function

```
bool UE::PixelStreaming2Servers::FCloseWebsocketClient::Update()
```

AST · строки 105–136

```
107 Если (GetCurrentRunTime() > 2.0f)
109   Вызывает UE_LOGF(LogPixelStreaming2Servers, Error, "Timed out after 2s of waiting for websocket to close")
110   Возвращает true
114 Если (!Server || !Server->IsReady())
116   Возвращает false
120 Если (!Probe)
122   Возвращает false
125 Если (Probe->IsConnected())
127   Вызывает Probe->Close()
128   Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Asked websocket client probe to close.")
129   Возвращает false
131 Иначе
133   Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Websocket client probe closed.")
134   Возвращает true
```

<a id="sym-469296"></a>

## UE::PixelStreaming2Servers::FPS2LaunchEmbeddedCirrus::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/Tests/ServerTests.cpp, строка 139 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2LaunchEmbeddedCirrus,"System.Plugins.PixelStreaming2.FPS2LaunchEmbeddedCirrus",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2Servers::FPS2LaunchEmbeddedCirrus::RunTest(const FString & Parameters)
```

AST · строки 139–186

```
141 Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "----------- LaunchEmbeddedCirrusTest -----------")
143 Объявляет — TSharedPtr<IServer> SignallingServer = MakeSignallingServer();
144 Объявляет — FLaunchArgs LaunchArgs;
145 Записывает в LaunchArgs.bPollUntilReady значение true
146 Записывает в LaunchArgs.ReconnectionTimeoutSeconds значение 30.0f
147 Записывает в LaunchArgs.ReconnectionIntervalSeconds значение 2.0f
148 Записывает в LaunchArgs.ProcessArgs значение FString::Printf(TEXT("--HttpPort=%d --StreamerPort=%d"), HttpPort, StreamerPort)
150 Объявляет — bool bLaunched = SignallingServer->Launch(LaunchArgs);
151 Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Embedded cirrus launched: %ls", bLaunched ? TEXT("true") : TEXT("false"))
152 Вызывает TestTrue("Embedded cirrus launched.", bLaunched)
154 Если (!bLaunched)
156   Возвращает false
159 Вызывает SignallingServer->OnReady.AddLambda([this](TMap<EEndpoint, FURL> Endpoints) { TestTrue("Got server OnReady.", true); FString ActualWebserverUrl = Utils::ToString(Endpoints[EEndpoint::Signalling_Webserver]); UE_LOGF(LogPixelStreaming2Servers, Log, "Http address for webserver. Actual=%ls | Expected=%ls", *ActualWebserverUrl, *ExpectedWebserverAddress); TestTrue(FString::Printf(TEXT("Http address for webserver. Actual=%s | Expected=%s"), *ActualWebserverUrl, *ExpectedWebserverAddress), ActualWebserverUrl == ExpectedWebserverAddress); FString ActualStreamerUrl = Utils::ToString(Endpoints[EEndpoint::Signalling_Streamer]); UE_LOGF(LogPixelStreaming2Servers, Log, "Websocket address for streamer messages. Actual=%ls | Expected=%ls", *ActualStreamerUrl, *ExpectedStreamerAddress); TestTrue(FString::Printf(TEXT("Websocket address for streamer messages. Actual=%s | Expected=%s"), *ActualStreamerUrl, *ExpectedStreamerAddress), ActualStreamerUrl == ExpectedStreamerAddress); FString ActualPlayersUrl = Utils::ToString(Endpoints[EEndpoint::Signalling_Players]); UE_LOGF(LogPixelStreaming2Servers, Log, "Websocket address for player messages. Actual=%ls | Expected=%ls", *ActualPlayersUrl, *ExpectedPlayerWSAddress); TestTrue(FString::Printf(TEXT("Websocket address for player messages. Actual=%s | Expected=%s"), *ActualPlayersUrl, *ExpectedPlayerWSAddress), ActualPlayersUrl == ExpectedPlayerWSAddress); })
178 Вызывает SignallingServer->OnFailedToReady.AddLambda([this]() { TestTrue("Server was not ready.", false); })
182 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForServerOrTimeout(SignallingServer))
183 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCleanupServer(SignallingServer))
185 Возвращает true
```

<a id="sym-469297"></a>

## UE::PixelStreaming2Servers::FPS2LaunchEmbeddedCirrus::RunTest::__anon0dad95500202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/Tests/ServerTests.cpp, строка 159 · function

```
UE::PixelStreaming2Servers::FPS2LaunchEmbeddedCirrus::RunTest::__anon0dad95500202(TMap<EEndpoint, FURL> Endpoints)
```

Лямбда AST · строки 159–176

```
159 Захват лямбды — [this]
160 Вызывает TestTrue("Got server OnReady.", true)
162 Объявляет — FString ActualWebserverUrl = Utils::ToString(Endpoints[EEndpoint::Signalling_Webserver]);
163 Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Http address for webserver. Actual=%ls | Expected=%ls", *ActualWebserverUrl, *ExpectedWebserverAddress)
164 Вызывает TestTrue(FString::Printf(TEXT("Http address for webserver. Actual=%s | Expected=%s"), *ActualWebserverUrl, *ExpectedWebserverAddress), ActualWebserverUrl == ExpectedWebserverAddress)
167 Объявляет — FString ActualStreamerUrl = Utils::ToString(Endpoints[EEndpoint::Signalling_Streamer]);
168 Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Websocket address for streamer messages. Actual=%ls | Expected=%ls", *ActualStreamerUrl, *ExpectedStreamerAddress)
169 Вызывает TestTrue(FString::Printf(TEXT("Websocket address for streamer messages. Actual=%s | Expected=%s"), *ActualStreamerUrl, *ExpectedStreamerAddress), ActualStreamerUrl == ExpectedStreamerAddress)
172 Объявляет — FString ActualPlayersUrl = Utils::ToString(Endpoints[EEndpoint::Signalling_Players]);
173 Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Websocket address for player messages. Actual=%ls | Expected=%ls", *ActualPlayersUrl, *ExpectedPlayerWSAddress)
174 Вызывает TestTrue(FString::Printf(TEXT("Websocket address for player messages. Actual=%s | Expected=%s"), *ActualPlayersUrl, *ExpectedPlayerWSAddress), ActualPlayersUrl == ExpectedPlayerWSAddress)
```

<a id="sym-469298"></a>

## UE::PixelStreaming2Servers::FPS2LaunchEmbeddedCirrus::RunTest::__anon0dad95500302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/Tests/ServerTests.cpp, строка 178 · function

```
UE::PixelStreaming2Servers::FPS2LaunchEmbeddedCirrus::RunTest::__anon0dad95500302()
```

Лямбда AST · строки 178–180

```
178 Захват лямбды — [this]
179 Вызывает TestTrue("Server was not ready.", false)
```

<a id="sym-469299"></a>

## UE::PixelStreaming2Servers::FPS2TwoWebsocketToEmbeddedCirrusTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/Tests/ServerTests.cpp, строка 189 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2TwoWebsocketToEmbeddedCirrusTest,"System.Plugins.PixelStreaming2.FPS2TwoWebsocketToEmbeddedCirrusTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2Servers::FPS2TwoWebsocketToEmbeddedCirrusTest::RunTest(const FString & Parameters)
```

AST · строки 189–251

```
191 Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "----------- TwoWebsocketToEmbeddedCirrus -----------")
193 Объявляет — TSharedPtr<IServer> SignallingServer = MakeSignallingServer();
194 Объявляет — FLaunchArgs LaunchArgs;
195 Записывает в LaunchArgs.bPollUntilReady значение true
196 Записывает в LaunchArgs.ReconnectionTimeoutSeconds значение 30.0f
197 Записывает в LaunchArgs.ReconnectionIntervalSeconds значение 2.0f
198 Записывает в LaunchArgs.ProcessArgs значение FString::Printf(TEXT("--HttpPort=%d --StreamerPort=%d"), HttpPort, StreamerPort)
200 Объявляет — bool bLaunched = SignallingServer->Launch(LaunchArgs);
201 Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Embedded cirrus launched: %ls", bLaunched ? TEXT("true") : TEXT("false"))
202 Вызывает TestTrue("Embedded cirrus launched.", bLaunched)
204 Если (!bLaunched)
206   Возвращает false
209 Объявляет — FURL WSStreamerURL;
210 Записывает в WSStreamerURL.Protocol значение TEXT("ws")
211 Записывает в WSStreamerURL.Host значение TEXT("127.0.0.1")
212 Записывает в WSStreamerURL.Port значение StreamerPort
213 Записывает в WSStreamerURL.Map значение FString()
215 Вызывает SignallingServer->OnReady.AddLambda([this](TMap<EEndpoint, FURL> Endpoints) { TestTrue("Got server OnReady.", true); })
219 Вызывает SignallingServer->OnFailedToReady.AddLambda([this]() { TestTrue("Server was not ready.", false); })
224 Объявляет — TArray<FString> Protocols;
225 Вызывает Protocols.Add(FString(TEXT("binary")))
226 Объявляет — TSharedPtr<FWebSocketProbe> Client1 = TSharedPtr<FWebSocketProbe>(new FWebSocketProbe(WSStreamerURL, Protocols));
227 Объявляет — TSharedPtr<FWebSocketProbe> Client2 = TSharedPtr<FWebSocketProbe>(new FWebSocketProbe(WSStreamerURL, Protocols));
229 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForServerOrTimeout(SignallingServer))
231 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckNumStreamers(SignallingServer, 0))
233 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FStartWebsocketClient(SignallingServer, Client1, WSStreamerURL))
235 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckNumStreamers(SignallingServer, 1))
237 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FStartWebsocketClient(SignallingServer, Client2, WSStreamerURL))
239 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckNumStreamers(SignallingServer, 2))
241 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCloseWebsocketClient(SignallingServer, Client1))
243 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckNumStreamers(SignallingServer, 1))
245 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCloseWebsocketClient(SignallingServer, Client2))
247 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckNumStreamers(SignallingServer, 0))
249 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCleanupServer(SignallingServer))
250 Возвращает true
```

<a id="sym-469300"></a>

## UE::PixelStreaming2Servers::FPS2TwoWebsocketToEmbeddedCirrusTest::RunTest::__anon0dad95500402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/Tests/ServerTests.cpp, строка 215 · function

```
UE::PixelStreaming2Servers::FPS2TwoWebsocketToEmbeddedCirrusTest::RunTest::__anon0dad95500402(TMap<EEndpoint, FURL> Endpoints)
```

Лямбда AST · строки 215–217

```
215 Захват лямбды — [this]
216 Вызывает TestTrue("Got server OnReady.", true)
```

<a id="sym-469301"></a>

## UE::PixelStreaming2Servers::FPS2TwoWebsocketToEmbeddedCirrusTest::RunTest::__anon0dad95500502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/Tests/ServerTests.cpp, строка 219 · function

```
UE::PixelStreaming2Servers::FPS2TwoWebsocketToEmbeddedCirrusTest::RunTest::__anon0dad95500502()
```

Лямбда AST · строки 219–221

```
219 Захват лямбды — [this]
220 Вызывает TestTrue("Server was not ready.", false)
```

<a id="sym-469302"></a>

## UE::PixelStreaming2Servers::FWebSocketProbe::FWebSocketProbe

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketProbe.h, строка 26 · function

```
UE::PixelStreaming2Servers::FWebSocketProbe::FWebSocketProbe(FURL Url,TArray<FString> Protocols=TArray<FString> ())
```

AST · строки 26–35

```
27 Инициализирует — : WebSocket(FWebSocketsModule::Get().CreateWebSocket(Utils::ToString(Url), Protocols)) , bShouldAttemptReconnect(true) , bCloseRequested(false)
31 Вызывает WebSocket->OnConnectionError().AddLambda([Url, &bShouldAttemptReconnect = bShouldAttemptReconnect](const FString& Error) { UE_LOGF(LogPixelStreaming2Servers, Log, "Probing websocket %ls | Msg= \"%ls\" | Retrying...", *Utils::ToString(Url), *Error); bShouldAttemptReconnect = true; })
```

<a id="sym-469303"></a>

## UE::PixelStreaming2Servers::FWebSocketProbe::FWebSocketProbe::__anon39ceada80102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketProbe.h, строка 31 · function

```
UE::PixelStreaming2Servers::FWebSocketProbe::FWebSocketProbe::__anon39ceada80102(const FString& Error)
```

Лямбда AST · строки 31–34

```
31 Захват лямбды — [Url, &bShouldAttemptReconnect = bShouldAttemptReconnect]
32 Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Probing websocket %ls | Msg= \"%ls\" | Retrying...", *Utils::ToString(Url), *Error)
33 Записывает в bShouldAttemptReconnect значение true
```

<a id="sym-469304"></a>

## UE::PixelStreaming2Servers::FWebSocketProbe::Close

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketProbe.h, строка 37 · function

```
void UE::PixelStreaming2Servers::FWebSocketProbe::Close()
```

AST · строки 37–43

```
39 Если (WebSocket->IsConnected() && !bCloseRequested.AtomicSet(true))
41   Вызывает WebSocket->Close()
```

<a id="sym-469305"></a>

## UE::PixelStreaming2Servers::FWebSocketProbe::IsConnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketProbe.h, строка 45 · function

```
bool UE::PixelStreaming2Servers::FWebSocketProbe::IsConnected() const
```

Возвращает результат WebSocket->IsConnected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает WebSocket->IsConnected()
```

<a id="sym-469306"></a>

## UE::PixelStreaming2Servers::FWebSocketProbe::Probe

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketProbe.h, строка 50 · function

```
bool UE::PixelStreaming2Servers::FWebSocketProbe::Probe()
```

AST · строки 50–62

```
52 Объявляет — bool bIsConnected = WebSocket->IsConnected();
54 Если (!bIsConnected && bShouldAttemptReconnect)
56   Вызывает WebSocket->Connect()
57   Записывает в bShouldAttemptReconnect значение false
58   Записывает в bCloseRequested значение false
61 Возвращает bIsConnected
```

<a id="sym-469307"></a>

## UE::PixelStreaming2Servers::FWebSocketConnection::FWebSocketConnection

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 17 · function

```
UE::PixelStreaming2Servers::FWebSocketConnection::FWebSocketConnection(INetworkingWebSocket * InSocketConnection)
```

AST · строки 17–22

```
18 Инициализирует — : Id(IdGenerator.Increment()) , SocketConnection(InSocketConnection)
21 Записывает в UrlArgs значение SocketConnection->GetUrlArgs()
```

<a id="sym-469308"></a>

## UE::PixelStreaming2Servers::FWebSocketConnection::~FWebSocketConnection

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 24 · function

```
UE::PixelStreaming2Servers::FWebSocketConnection::~FWebSocketConnection()
```

AST · строки 24–31

```
26 Если (SocketConnection)
28   Операция — delete SocketConnection
29   Записывает в SocketConnection значение nullptr
```

<a id="sym-469309"></a>

## UE::PixelStreaming2Servers::FWebSocketConnection::GetId

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 33 · function

```
uint16 UE::PixelStreaming2Servers::FWebSocketConnection::GetId() const
```

AST · строки 33–36

```
35 Возвращает Id
```

<a id="sym-469310"></a>

## UE::PixelStreaming2Servers::FWebSocketConnection::GetUrlArgs

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 38 · function

```
TArray<FString> UE::PixelStreaming2Servers::FWebSocketConnection::GetUrlArgs() const
```

AST · строки 38–41

```
40 Возвращает UrlArgs
```

<a id="sym-469311"></a>

## UE::PixelStreaming2Servers::FWebSocketConnection::Send

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 43 · function

```
bool UE::PixelStreaming2Servers::FWebSocketConnection::Send(FString Message) const
```

AST · строки 43–51

```
46 Объявляет — FTCHARToUTF8 UTF8String(*Message);
50 Возвращает SocketConnection->Send((const uint8*)UTF8String.Get(), UTF8String.Length(), false)
```

<a id="sym-469312"></a>

## UE::PixelStreaming2Servers::FWebSocketConnection::SetCallbacks

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 53 · function

```
void UE::PixelStreaming2Servers::FWebSocketConnection::SetCallbacks()
```

AST · строки 53–60

```
55 Если (SocketConnection)
57   Вызывает SocketConnection->SetReceiveCallBack(OnPacketReceivedCallback)
58   Вызывает SocketConnection->SetSocketClosedCallBack(OnClosedCallback)
```

<a id="sym-469313"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::FWebSocketServerWrapper

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 66 · function

```
UE::PixelStreaming2Servers::FWebSocketServerWrapper::FWebSocketServerWrapper()
```

AST · строки 66–70

```
67 Инициализирует — : FTickableGameObject(ETickableTickType::Never) , bLaunched(false)
69 Пустое тело функции.
```

<a id="sym-469314"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::~FWebSocketServerWrapper

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 72 · function

```
UE::PixelStreaming2Servers::FWebSocketServerWrapper::~FWebSocketServerWrapper()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает Stop()
```

<a id="sym-469315"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::EnableWebServer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 77 · function

```
void UE::PixelStreaming2Servers::FWebSocketServerWrapper::EnableWebServer(TArray<FWebSocketHttpMount> InDirectoriesToServe,bool bInServeHttps,const FWebSocketServerCertificates & InCertificates)
```

AST · строки 77–83

```
79 Записывает в bEnableWebServer значение true
80 Записывает в DirectoriesToServe значение InDirectoriesToServe
81 Записывает в bServeHttps значение bInServeHttps
82 Записывает в Certificates значение InCertificates
```

<a id="sym-469316"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::SetFilterConnectionCallback

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 85 · function

```
void UE::PixelStreaming2Servers::FWebSocketServerWrapper::SetFilterConnectionCallback(FWebSocketFilterConnectionCallback InFilterConnectionCallback)
```

AST · строки 85–92

```
87 Записывает в FilterConnectionCallback значение MoveTemp(InFilterConnectionCallback)
88 Если (WSServer)
90   Вызывает WSServer->SetFilterConnectionCallback(FilterConnectionCallback)
```

<a id="sym-469317"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::Launch

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 94 · function

```
bool UE::PixelStreaming2Servers::FWebSocketServerWrapper::Launch(uint16 Port)
```

AST · строки 94–128

```
96 Вызывает SetTickableTickType(ETickableTickType::Always)
98 Записывает в WSServer значение FModuleManager::Get().LoadModuleChecked<IWebSocketNetworkingModule>(TEXT("WebSocketNetworking")).CreateServer()
100 Если (bEnableWebServer)
102   Вызывает WSServer->EnableHTTPServer(DirectoriesToServe, bServeHttps, Certificates)
105 Если (FilterConnectionCallback.IsBound())
107   Вызывает WSServer->SetFilterConnectionCallback(FilterConnectionCallback)
110 Вызывает WSServer->SetNetworkProtocol(NetworkProtocol)
112 Вызывает OnClientConnectedCallback.BindRaw(this, &FWebSocketServerWrapper::OnConnectionOpened)
113 Записывает в bLaunched значение WSServer->Init(Port, OnClientConnectedCallback)
114 Если (!bLaunched)
116   Вызывает UE_LOGF(LogPixelStreaming2Servers, Error, "Failed to launch Websocket server on port %d", Port)
117   Вызывает WSServer.Reset()
118   Вызывает OnClientConnectedCallback.Unbind()
120 Иначе
122   Объявляет — const bool bIPv4 = EnumHasAnyFlags(NetworkProtocol, IWebSocketServer::ENetworkProtocol::IPv4);
123   Объявляет — const bool bIPv6 = EnumHasAnyFlags(NetworkProtocol, IWebSocketServer::ENetworkProtocol::IPv6);
124   Объявляет — const TCHAR* ProtocolStr = (bIPv4 && bIPv6) ? TEXT("IPv4+IPv6") : bIPv6 ? TEXT("IPv6") : TEXT("IPv4");
125   Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Started Websocket server on port %d (%ls)", Port, ProtocolStr)
127 Возвращает bLaunched
```

<a id="sym-469318"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::IsLaunched

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 130 · function

```
bool UE::PixelStreaming2Servers::FWebSocketServerWrapper::IsLaunched() const
```

AST · строки 130–133

```
132 Возвращает bLaunched
```

<a id="sym-469319"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::HasConnections

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 135 · function

```
bool UE::PixelStreaming2Servers::FWebSocketServerWrapper::HasConnections() const
```

AST · строки 135–138

```
137 Возвращает Connections.Num() > 0
```

<a id="sym-469320"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::GetFirstConnection

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 140 · function

```
bool UE::PixelStreaming2Servers::FWebSocketServerWrapper::GetFirstConnection(uint16 & OutConnectionId) const
```

AST · строки 140–148

```
142 Если (Connections.Num() > 0)
144   Записывает в OutConnectionId значение Connections.CreateConstIterator().Key()
145   Возвращает true
147 Возвращает false
```

<a id="sym-469321"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::NameConnection

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 150 · function

```
void UE::PixelStreaming2Servers::FWebSocketServerWrapper::NameConnection(uint16 ConnectionId,const FString & Name)
```

AST · строки 150–156

```
152 Если (auto* Connection = Connections.Find(ConnectionId))
154   Записывает в NamedConnections.FindOrAdd(Name) значение ConnectionId
```

<a id="sym-469322"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::RemoveName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 158 · function

```
void UE::PixelStreaming2Servers::FWebSocketServerWrapper::RemoveName(const FString & Name)
```

Передаёт управление NamedConnections.Remove с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает NamedConnections.Remove(Name)
```

<a id="sym-469323"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::GetNamedConnection

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 163 · function

```
bool UE::PixelStreaming2Servers::FWebSocketServerWrapper::GetNamedConnection(const FString & Name,uint16 & OutConnectionId) const
```

AST · строки 163–171

```
165 Если (auto* ConnectionId = NamedConnections.Find(Name))
167   Записывает в OutConnectionId значение *ConnectionId
168   Возвращает true
170 Возвращает false
```

<a id="sym-469324"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::GetConnectionNames

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 173 · function

```
TArray<FString> UE::PixelStreaming2Servers::FWebSocketServerWrapper::GetConnectionNames() const
```

AST · строки 173–181

```
175 Объявляет — TArray<FString> Names;
176 Перебор — for (auto [Name, ConnectionId] : NamedConnections)
178   Вызывает Names.Add(Name)
180 Возвращает Names
```

<a id="sym-469325"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::Stop

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 183 · function

```
void UE::PixelStreaming2Servers::FWebSocketServerWrapper::Stop()
```

AST · строки 183–191

```
185 Вызывает SetTickableTickType(ETickableTickType::Never)
187 Записывает в bLaunched значение false
188 Вызывает Connections.Empty()
189 Вызывает OnClientConnectedCallback.Unbind()
190 Вызывает WSServer.Reset()
```

<a id="sym-469326"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::Close

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 193 · function

```
bool UE::PixelStreaming2Servers::FWebSocketServerWrapper::Close(uint16 ConnectionId)
```

AST · строки 193–209

```
195 Цикл — for (const FString* Key = NamedConnections.FindKey(ConnectionId); Key; Key = NamedConnections.FindKey(ConnectionId))
197   Вызывает NamedConnections.Remove(*Key)
200 Если (Connections.Contains(ConnectionId))
202   Возвращает Connections.Remove(ConnectionId) > 0
204 Иначе
206   Вызывает UE_LOGF(LogPixelStreaming2Servers, Warning, "Could not close websocket connection because there was no connection=%d.", ConnectionId)
207   Возвращает false
```

<a id="sym-469327"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::Send

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 211 · function

```
bool UE::PixelStreaming2Servers::FWebSocketServerWrapper::Send(uint16 ConnectionId,FString Message) const
```

AST · строки 211–222

```
213 Если (Connections.Contains(ConnectionId))
215   Возвращает Connections[ConnectionId]->Send(Message)
217 Иначе
219   Вызывает UE_LOGF(LogPixelStreaming2Servers, Warning, "Did not send websocket message because there was no connection=%d.", ConnectionId)
220   Возвращает false
```

<a id="sym-469328"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::Send

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 224 · function

```
bool UE::PixelStreaming2Servers::FWebSocketServerWrapper::Send(const FString & ConnectionName,FString Message) const
```

AST · строки 224–231

```
226 Если (auto* ConnectionId = NamedConnections.Find(ConnectionName))
228   Возвращает Send(*ConnectionId, Message)
230 Возвращает false
```

<a id="sym-469329"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::OnConnectionOpened

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 233 · function

```
void UE::PixelStreaming2Servers::FWebSocketServerWrapper::OnConnectionOpened(INetworkingWebSocket * Socket)
```

AST · строки 233–258

```
235 Если (!Socket)
237   Вызывает UE_LOGF(LogPixelStreaming2Servers, Error, "Websocket client connected with a null socket.")
238   Завершает вызов без значения
240 Иначе
242   Вызывает UE_LOGF(LogPixelStreaming2Servers, Log, "Websocket client connected. Remote=%ls | Local=%ls", *Socket->RemoteEndPoint(true), *Socket->LocalEndPoint(true))
246 Объявляет — TUniquePtr<FWebSocketConnection> Connection = MakeUnique<FWebSocketConnection>(Socket);
247 Объявляет — const uint16 Id = Connection->GetId();
250 Вызывает Connection->OnPacketReceivedCallback.BindRaw(this, &FWebSocketServerWrapper::OnPacketReceived, Id)
251 Вызывает Connection->OnClosedCallback.BindRaw(this, &FWebSocketServerWrapper::OnConnectionClosed, Id)
252 Вызывает Connection->SetCallbacks()
254 Вызывает Connections.Add(Id, MoveTemp(Connection))
257 Вызывает OnOpenConnection.Broadcast(Id)
```

<a id="sym-469330"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::OnPacketReceived

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 260 · function

```
void UE::PixelStreaming2Servers::FWebSocketServerWrapper::OnPacketReceived(void * Data,int32 Size,uint16 ConnectionId)
```

AST · строки 260–267

```
262 Если (Size > 0)
264   Объявляет — TArrayView<uint8> DataView = MakeArrayView(static_cast<uint8*>(Data), Size);
265   Вызывает OnMessage.Broadcast(ConnectionId, DataView)
```

<a id="sym-469331"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::OnConnectionClosed

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 269 · function

```
void UE::PixelStreaming2Servers::FWebSocketServerWrapper::OnConnectionClosed(uint16 ConnectionId)
```

AST · строки 269–278

```
271 Цикл — for (const FString* Key = NamedConnections.FindKey(ConnectionId); Key; Key = NamedConnections.FindKey(ConnectionId))
273   Вызывает NamedConnections.Remove(*Key)
276 Вызывает Connections.Remove(ConnectionId)
277 Вызывает OnClosedConnection.Broadcast(ConnectionId)
```

<a id="sym-469332"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::Tick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.cpp, строка 280 · function

```
void UE::PixelStreaming2Servers::FWebSocketServerWrapper::Tick(float DeltaTime)
```

AST · строки 280–292

```
282 Если (!IsLaunched())
284   Завершает вызов без значения
287 Если (WSServer)
290   Вызывает WSServer->Tick()
```

<a id="sym-469333"></a>

## UE::PixelStreaming2Servers::FWebSocketConnection::FWebSocketConnection

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 16 · prototype

```
UE::PixelStreaming2Servers::FWebSocketConnection::FWebSocketConnection(INetworkingWebSocket * InSocketConnection)
```

[Разбор связанной реализации](symbols-0470.md#sym-469307)

<a id="sym-469334"></a>

## UE::PixelStreaming2Servers::FWebSocketConnection::~FWebSocketConnection

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 17 · prototype

```
UE::PixelStreaming2Servers::FWebSocketConnection::~FWebSocketConnection()
```

[Разбор связанной реализации](symbols-0470.md#sym-469308)

<a id="sym-469335"></a>

## UE::PixelStreaming2Servers::FWebSocketConnection::GetId

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 18 · prototype

```
uint16 UE::PixelStreaming2Servers::FWebSocketConnection::GetId() const
```

[Разбор связанной реализации](symbols-0470.md#sym-469309)

<a id="sym-469336"></a>

## UE::PixelStreaming2Servers::FWebSocketConnection::GetUrlArgs

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 19 · prototype

```
TArray<FString> UE::PixelStreaming2Servers::FWebSocketConnection::GetUrlArgs() const
```

[Разбор связанной реализации](symbols-0470.md#sym-469310)

<a id="sym-469337"></a>

## UE::PixelStreaming2Servers::FWebSocketConnection::Send

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 20 · prototype

```
bool UE::PixelStreaming2Servers::FWebSocketConnection::Send(FString Message) const
```

[Разбор связанной реализации](symbols-0470.md#sym-469311)

<a id="sym-469338"></a>

## UE::PixelStreaming2Servers::FWebSocketConnection::SetCallbacks

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 21 · prototype

```
void UE::PixelStreaming2Servers::FWebSocketConnection::SetCallbacks()
```

[Разбор связанной реализации](symbols-0470.md#sym-469312)

<a id="sym-469339"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::FWebSocketServerWrapper

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 37 · prototype

```
UE::PixelStreaming2Servers::FWebSocketServerWrapper::FWebSocketServerWrapper()
```

[Разбор связанной реализации](symbols-0470.md#sym-469313)

<a id="sym-469340"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::~FWebSocketServerWrapper

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 38 · prototype

```
UE::PixelStreaming2Servers::FWebSocketServerWrapper::~FWebSocketServerWrapper()
```

[Разбор связанной реализации](symbols-0470.md#sym-469314)

<a id="sym-469341"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::EnableWebServer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 39 · prototype

```
void UE::PixelStreaming2Servers::FWebSocketServerWrapper::EnableWebServer(TArray<FWebSocketHttpMount> InDirectoriesToServe,bool bServeHttps,const FWebSocketServerCertificates & Certificates)
```

[Разбор связанной реализации](symbols-0470.md#sym-469315)

<a id="sym-469342"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::SetFilterConnectionCallback

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 40 · prototype

```
void UE::PixelStreaming2Servers::FWebSocketServerWrapper::SetFilterConnectionCallback(FWebSocketFilterConnectionCallback InFilterConnectionCallback)
```

[Разбор связанной реализации](symbols-0470.md#sym-469316)

<a id="sym-469343"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::SetNetworkProtocol

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 41 · function

```
void UE::PixelStreaming2Servers::FWebSocketServerWrapper::SetNetworkProtocol(IWebSocketServer::ENetworkProtocol Protocol)
```

Выполняет присваивание NetworkProtocol из Protocol. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в NetworkProtocol значение Protocol
```

<a id="sym-469344"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::Launch

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 42 · prototype

```
bool UE::PixelStreaming2Servers::FWebSocketServerWrapper::Launch(uint16 Port)
```

[Разбор связанной реализации](symbols-0470.md#sym-469317)

<a id="sym-469345"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::Stop

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 43 · prototype

```
void UE::PixelStreaming2Servers::FWebSocketServerWrapper::Stop()
```

[Разбор связанной реализации](symbols-0470.md#sym-469325)

<a id="sym-469346"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::IsLaunched

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 44 · prototype

```
bool UE::PixelStreaming2Servers::FWebSocketServerWrapper::IsLaunched() const
```

[Разбор связанной реализации](symbols-0470.md#sym-469318)

<a id="sym-469347"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::HasConnections

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 45 · prototype

```
bool UE::PixelStreaming2Servers::FWebSocketServerWrapper::HasConnections() const
```

[Разбор связанной реализации](symbols-0470.md#sym-469319)

<a id="sym-469348"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::Close

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 46 · prototype

```
bool UE::PixelStreaming2Servers::FWebSocketServerWrapper::Close(uint16 ConnectionId)
```

[Разбор связанной реализации](symbols-0470.md#sym-469326)

<a id="sym-469349"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::Send

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 52 · prototype

```
bool UE::PixelStreaming2Servers::FWebSocketServerWrapper::Send(uint16 ConnectionId,FString Message) const
```

[Разбор связанной реализации](symbols-0470.md#sym-469327)

Комментарий исходника

```
Send message to a particular websocket connection.
Note: This message is sent as binary using the websocket protocol because of the WS implementation that is used.
@return True if the message able to be sent.
```

<a id="sym-469350"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::Send

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 53 · prototype

```
bool UE::PixelStreaming2Servers::FWebSocketServerWrapper::Send(const FString & ConnectionName,FString Message) const
```

[Разбор связанной реализации](symbols-0470.md#sym-469328)

<a id="sym-469351"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::GetFirstConnection

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 54 · prototype

```
bool UE::PixelStreaming2Servers::FWebSocketServerWrapper::GetFirstConnection(uint16 & OutConnectionId) const
```

[Разбор связанной реализации](symbols-0470.md#sym-469320)

<a id="sym-469352"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::GetConnections

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 55 · function

```
TMap<uint16,TUniquePtr<FWebSocketConnection>> & UE::PixelStreaming2Servers::FWebSocketServerWrapper::GetConnections()
```

Границы Ctags · строки 55–55

```
55 Возвращает Connections
```

<a id="sym-469353"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::NameConnection

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 57 · prototype

```
void UE::PixelStreaming2Servers::FWebSocketServerWrapper::NameConnection(uint16 ConnectionId,const FString & Name)
```

[Разбор связанной реализации](symbols-0470.md#sym-469321)

<a id="sym-469354"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::RemoveName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 58 · prototype

```
void UE::PixelStreaming2Servers::FWebSocketServerWrapper::RemoveName(const FString & Name)
```

[Разбор связанной реализации](symbols-0470.md#sym-469322)

<a id="sym-469355"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::GetNamedConnection

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 59 · prototype

```
bool UE::PixelStreaming2Servers::FWebSocketServerWrapper::GetNamedConnection(const FString & Name,uint16 & OutConnectionId) const
```

[Разбор связанной реализации](symbols-0470.md#sym-469323)

<a id="sym-469356"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::GetConnectionNames

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 60 · prototype

```
TArray<FString> UE::PixelStreaming2Servers::FWebSocketServerWrapper::GetConnectionNames() const
```

[Разбор связанной реализации](symbols-0470.md#sym-469324)

<a id="sym-469357"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::IsTickableWhenPaused

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 63 · function

```
bool UE::PixelStreaming2Servers::FWebSocketServerWrapper::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–63

```
63 Возвращает true
```

<a id="sym-469358"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::IsTickableInEditor

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 64 · function

```
bool UE::PixelStreaming2Servers::FWebSocketServerWrapper::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–64

```
64 Возвращает true
```

<a id="sym-469359"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::Tick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 65 · prototype

```
void UE::PixelStreaming2Servers::FWebSocketServerWrapper::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0470.md#sym-469332)

<a id="sym-469360"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::IsAllowedToTick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 66 · function

```
bool UE::PixelStreaming2Servers::FWebSocketServerWrapper::IsAllowedToTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-469361"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::GetStatId

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 67 · function

```
TStatId UE::PixelStreaming2Servers::FWebSocketServerWrapper::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FWebSocketServerWrapper, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 67–67

```
67 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FWebSocketServerWrapper, STATGROUP_Tickables)
```

<a id="sym-469362"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::Count

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 70 · function

```
int32 UE::PixelStreaming2Servers::FWebSocketServerWrapper::Count() const
```

Возвращает результат Connections.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает Connections.Num()
```

<a id="sym-469363"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 73 · prototype

```
UE::PixelStreaming2Servers::FWebSocketServerWrapper::DECLARE_MULTICAST_DELEGATE_OneParam(FOnNewWebSocketConnection,uint16)
```

Явное объявление · строки 73–73

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNewWebSocketConnection,uint16). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-469364"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 76 · prototype

```
UE::PixelStreaming2Servers::FWebSocketServerWrapper::DECLARE_MULTICAST_DELEGATE_OneParam(FOnClosedWebSocketConnection,uint16)
```

Явное объявление · строки 76–76

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClosedWebSocketConnection,uint16). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-469365"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 79 · prototype

```
UE::PixelStreaming2Servers::FWebSocketServerWrapper::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMessageWebSocketConnection,uint16,TArrayView<uint8>)
```

Явное объявление · строки 79–79

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMessageWebSocketConnection,uint16,TArrayView<uint8>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-469366"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::OnConnectionOpened

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 83 · prototype

```
void UE::PixelStreaming2Servers::FWebSocketServerWrapper::OnConnectionOpened(INetworkingWebSocket * Socket)
```

[Разбор связанной реализации](symbols-0470.md#sym-469329)

<a id="sym-469367"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::OnPacketReceived

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 84 · prototype

```
void UE::PixelStreaming2Servers::FWebSocketServerWrapper::OnPacketReceived(void * Data,int32 Size,uint16 ConnectionId)
```

[Разбор связанной реализации](symbols-0470.md#sym-469330)

<a id="sym-469368"></a>

## UE::PixelStreaming2Servers::FWebSocketServerWrapper::OnConnectionClosed

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Private/WebSocketServerWrapper.h, строка 85 · prototype

```
void UE::PixelStreaming2Servers::FWebSocketServerWrapper::OnConnectionClosed(uint16 ConnectionId)
```

[Разбор связанной реализации](symbols-0470.md#sym-469331)

<a id="sym-469369"></a>

## UE::PixelStreaming2Servers::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Public/PixelStreaming2Servers.h, строка 57 · prototype

```
UE::PixelStreaming2Servers::DECLARE_MULTICAST_DELEGATE_OneParam(FOnReady,const FEndpoints &)
```

Явное объявление · строки 57–57

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReady,const FEndpoints &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-469370"></a>

## UE::PixelStreaming2Servers::IServer::~IServer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Public/PixelStreaming2Servers.h, строка 66 · prototype

```
UE::PixelStreaming2Servers::IServer::~IServer()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469371"></a>

## UE::PixelStreaming2Servers::IServer::Stop

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Public/PixelStreaming2Servers.h, строка 71 · prototype

```
void UE::PixelStreaming2Servers::IServer::Stop()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469372"></a>

## UE::PixelStreaming2Servers::IServer::GetPathOnDisk

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Public/PixelStreaming2Servers.h, строка 76 · prototype

```
FString UE::PixelStreaming2Servers::IServer::GetPathOnDisk()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469373"></a>

## UE::PixelStreaming2Servers::IServer::HasLaunched

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Public/PixelStreaming2Servers.h, строка 81 · prototype

```
bool UE::PixelStreaming2Servers::IServer::HasLaunched()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469374"></a>

## UE::PixelStreaming2Servers::IServer::Launch

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Public/PixelStreaming2Servers.h, строка 88 · prototype

```
bool UE::PixelStreaming2Servers::IServer::Launch(FLaunchArgs & InLaunchArgs)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469375"></a>

## UE::PixelStreaming2Servers::IServer::IsReady

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Public/PixelStreaming2Servers.h, строка 93 · prototype

```
bool UE::PixelStreaming2Servers::IServer::IsReady()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469376"></a>

## UE::PixelStreaming2Servers::IServer::IsTimedOut

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Public/PixelStreaming2Servers.h, строка 98 · prototype

```
bool UE::PixelStreaming2Servers::IServer::IsTimedOut()
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469377"></a>

## UE::PixelStreaming2Servers::IServer::GetNumStreamers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Public/PixelStreaming2Servers.h, строка 104 · prototype

```
void UE::PixelStreaming2Servers::IServer::GetNumStreamers(TFunction<void (uint16)> OnNumStreamersReceived)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469378"></a>

## UE::PixelStreaming2Servers::IServer::DECLARE_MULTICAST_DELEGATE

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Public/PixelStreaming2Servers.h, строка 110 · prototype

```
UE::PixelStreaming2Servers::IServer::DECLARE_MULTICAST_DELEGATE(FOnFailedToReady)
```

Явное объявление · строки 110–110

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFailedToReady). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-469379"></a>

## UE::PixelStreaming2Servers::MakeSignallingServer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Public/PixelStreaming2Servers.h, строка 122 · prototype

```
TSharedPtr<IServer> UE::PixelStreaming2Servers::MakeSignallingServer()
```

[Разбор связанной реализации](symbols-0470.md#sym-469170)

Комментарий исходника

```
Creates a native C++ signalling server (similar to cirrus.js) with no dependencies launched inside the Unreal Engine process.
Note: Calling this method does not launch the server. You should call Launch() yourself
once you have bound to appropriate delegates such as OnReady.
@return	The embedded signalling server.
```

<a id="sym-469380"></a>

## UE::PixelStreaming2Servers::DownloadPixelStreaming2Servers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Servers/Public/PixelStreaming2Servers.h, строка 129 · prototype

```
TSharedPtr<FMonitoredProcess> UE::PixelStreaming2Servers::DownloadPixelStreaming2Servers(bool bSkipIfPresent)
```

[Разбор связанной реализации](symbols-0470.md#sym-469171)

Комментарий исходника

```
Download the Pixel Streaming servers using the `get_ps_servers` scripts.
@param bSkipIfPresent Servers will not be downloaded if they are already present.
@return The child process that is used to download the servers.
```

<a id="sym-469381"></a>

## UE::PixelStreaming2::GetEnumFromCVar

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 29 · function

```
TEnumType UE::PixelStreaming2::GetEnumFromCVar(const TAutoConsoleVariable<FString> & CVar)
```

AST · строки 29–34

```
31 Объявляет — uint64 OutEnum = StaticEnum<TEnumType>()->GetIndexByNameString(CVar.GetValueOnAnyThread());
32 Вызывает checkf(OutEnum != INDEX_NONE, TEXT("CVar was not containing valid enum string"))
33 Возвращает static_cast<TEnumType>(StaticEnum<TEnumType>()->GetValueByIndex(OutEnum))
```

<a id="sym-469382"></a>

## UE::PixelStreaming2::GetEnumFromString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 37 · function

```
TEnumType UE::PixelStreaming2::GetEnumFromString(const FString & EnumString)
```

AST · строки 37–42

```
39 Объявляет — uint64 OutEnum = StaticEnum<TEnumType>()->GetIndexByNameString(EnumString);
40 Вызывает checkf(OutEnum != INDEX_NONE, TEXT("EnumString was not containing valid enum string"))
41 Возвращает static_cast<TEnumType>(StaticEnum<TEnumType>()->GetValueByIndex(OutEnum))
```

<a id="sym-469383"></a>

## UE::PixelStreaming2::GetCVarStringFromEnum

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 45 · function

```
FString UE::PixelStreaming2::GetCVarStringFromEnum(TEnumType Value)
```

AST · строки 45–48

```
47 Возвращает StaticEnum<TEnumType>()->GetNameStringByValue((int32)Value)
```

<a id="sym-469384"></a>

## ENUM_CLASS_FLAGS

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 70 · prototype

```
ENUM_CLASS_FLAGS(EPortAllocatorFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-469385"></a>

## UPixelStreaming2PluginSettings::~UPixelStreaming2PluginSettings

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 87 · prototype

```
UE_API UPixelStreaming2PluginSettings::~UPixelStreaming2PluginSettings()
```

[Разбор связанной реализации](symbols-0470.md#sym-469448)

<a id="sym-469386"></a>

## UPixelStreaming2PluginSettings::GetCodecPreferences

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 438 · prototype

```
UE_API TArray<EVideoCodec> UPixelStreaming2PluginSettings::GetCodecPreferences()
```

[Разбор связанной реализации](symbols-0470.md#sym-469444)

<a id="sym-469387"></a>

## UPixelStreaming2PluginSettings::GetPortAllocationFlags

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 456 · prototype

```
UE_API EPortAllocatorFlags UPixelStreaming2PluginSettings::GetPortAllocationFlags()
```

[Разбор связанной реализации](symbols-0470.md#sym-469445)

<a id="sym-469388"></a>

## UPixelStreaming2PluginSettings::GetCategoryName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 626 · prototype

```
UE_API FName UPixelStreaming2PluginSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0470.md#sym-469449)

Комментарий исходника

```
Begin UDeveloperSettings Interface
```

<a id="sym-469389"></a>

## UPixelStreaming2PluginSettings::GetSectionText

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 629 · prototype

```
UE_API FText UPixelStreaming2PluginSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0470.md#sym-469450)

<a id="sym-469390"></a>

## UPixelStreaming2PluginSettings::PostEditChangeProperty

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 631 · prototype

```
UE_API void UPixelStreaming2PluginSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0470.md#sym-469451)

<a id="sym-469391"></a>

## UPixelStreaming2PluginSettings::VerifyVideoSettings

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 633 · prototype

```
UE_API void UPixelStreaming2PluginSettings::VerifyVideoSettings()
```

[Разбор связанной реализации](symbols-0470.md#sym-469452)

<a id="sym-469392"></a>

## UPixelStreaming2PluginSettings::PostInitProperties

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 638 · prototype

```
UE_API void UPixelStreaming2PluginSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0470.md#sym-469459)

Комментарий исходника

```
Begin UObject Interface
```

<a id="sym-469393"></a>

## UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 643 · prototype

```
UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnScalabilityModeChanged,IConsoleVariable *)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-469394"></a>

## UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 646 · prototype

```
UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnSimulcastEnabledChanged,IConsoleVariable *)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-469395"></a>

## UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 649 · prototype

```
UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnCaptureUseFenceChanged,IConsoleVariable *)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-469396"></a>

## UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 652 · prototype

```
UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnUseMediaCaptureChanged,IConsoleVariable *)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-469397"></a>

## UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 655 · prototype

```
UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnWebRTCFpsChanged,IConsoleVariable *)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-469398"></a>

## UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 658 · prototype

```
UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnWebRTCBitrateChanged,IConsoleVariable *)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-469399"></a>

## UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 661 · prototype

```
UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnWebRTCDisableStatsChanged,IConsoleVariable *)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-469400"></a>

## UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 664 · prototype

```
UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnLogStatsChanged,IConsoleVariable *)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-469401"></a>

## UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 667 · prototype

```
UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnInputKeyFilterChanged,IConsoleVariable *)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-469402"></a>

## UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 670 · prototype

```
UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnEncoderDebugDumpFrameChanged,IConsoleVariable *)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-469403"></a>

## UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 673 · prototype

```
UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnDebugDumpAudioChanged,IConsoleVariable *)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-469404"></a>

## UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 676 · prototype

```
UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnDecoupleFramerateChanged,IConsoleVariable *)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-469405"></a>

## UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 679 · prototype

```
UPixelStreaming2PluginSettings::FDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnEpicRtcLogFilterChanged,IConsoleVariable *)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-469406"></a>

## UPixelStreaming2PluginSettings::Delegates

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 683 · prototype

```
UE_API FDelegates * UPixelStreaming2PluginSettings::Delegates()
```

[Разбор связанной реализации](symbols-0470.md#sym-469460)

<a id="sym-469407"></a>

## UPixelStreaming2PluginSettings::SetCVarAndPropertyFromValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 686 · prototype

```
UE_API void UPixelStreaming2PluginSettings::SetCVarAndPropertyFromValue(const FString & CVarName,FProperty * Property,const FString & Value)
```

[Разбор связанной реализации](symbols-0470.md#sym-469453)

<a id="sym-469408"></a>

## UPixelStreaming2PluginSettings::SetCVarFromProperty

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 687 · prototype

```
UE_API void UPixelStreaming2PluginSettings::SetCVarFromProperty(const FString & CVarName,FProperty * Property)
```

[Разбор связанной реализации](symbols-0470.md#sym-469454)

<a id="sym-469409"></a>

## UPixelStreaming2PluginSettings::InitializeCVarsFromProperties

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 689 · prototype

```
UE_API void UPixelStreaming2PluginSettings::InitializeCVarsFromProperties()
```

[Разбор связанной реализации](symbols-0470.md#sym-469455)

<a id="sym-469410"></a>

## UPixelStreaming2PluginSettings::ValidateCommandLineArgs

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 690 · prototype

```
UE_API void UPixelStreaming2PluginSettings::ValidateCommandLineArgs()
```

[Разбор связанной реализации](symbols-0470.md#sym-469456)

<a id="sym-469411"></a>

## UPixelStreaming2PluginSettings::ParseCommandlineArgs

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 691 · prototype

```
UE_API void UPixelStreaming2PluginSettings::ParseCommandlineArgs()
```

[Разбор связанной реализации](symbols-0470.md#sym-469457)

<a id="sym-469412"></a>

## UPixelStreaming2PluginSettings::ParseLegacyCommandlineArgs

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 692 · prototype

```
UE_API void UPixelStreaming2PluginSettings::ParseLegacyCommandlineArgs()
```

[Разбор связанной реализации](symbols-0470.md#sym-469458)

<a id="sym-469413"></a>

## UPixelStreaming2PluginSettings::GetVideoCodecOptions

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 697 · prototype

```
UE_API TArray<FString> UPixelStreaming2PluginSettings::GetVideoCodecOptions() const
```

[Разбор связанной реализации](symbols-0470.md#sym-469461)

<a id="sym-469414"></a>

## UPixelStreaming2PluginSettings::GetScalabilityModeOptions

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 700 · prototype

```
UE_API TArray<FString> UPixelStreaming2PluginSettings::GetScalabilityModeOptions() const
```

[Разбор связанной реализации](symbols-0470.md#sym-469462)

<a id="sym-469415"></a>

## UPixelStreaming2PluginSettings::GetWebRTCCodecPreferencesOptions

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 703 · prototype

```
UE_API TArray<FString> UPixelStreaming2PluginSettings::GetWebRTCCodecPreferencesOptions() const
```

[Разбор связанной реализации](symbols-0470.md#sym-469463)

<a id="sym-469416"></a>

## UPixelStreaming2PluginSettings::GetDefaultStreamerTypeOptions

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Internal/PixelStreaming2PluginSettings.h, строка 706 · prototype

```
UE_API TArray<FString> UPixelStreaming2PluginSettings::GetDefaultStreamerTypeOptions() const
```

[Разбор связанной реализации](symbols-0470.md#sym-469464)

<a id="sym-469417"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/Logging.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogPixelStreaming2Settings)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-469418"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/Logging.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPixelStreaming2Settings,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-469419"></a>

## __anond5019b690111::CheckConsoleEnum

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 15 · function

```
void __anond5019b690111::CheckConsoleEnum(IConsoleVariable * InConsoleVariable)
```

AST · строки 15–32

```
17 Объявляет — FString ConsoleString = InConsoleVariable->GetString();
18 Если (StaticEnum<TEnumType>()->GetIndexByNameString(ConsoleString) == INDEX_NONE)
21   Если (ConsoleString = ConsoleString.Replace(TEXT("_"), TEXT("")); StaticEnum<TEnumType>()->GetIndexByNameString(ConsoleString) != INDEX_NONE)
23     Вызывает InConsoleVariable->Set(*ConsoleString, ECVF_SetByConsole)
25   Иначе
27     Объявляет — FString ConsoleObjectName = IConsoleManager::Get().FindConsoleObjectName(InConsoleVariable);
28     Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Warning, "Invalid value {0} received for enum {1} of type {2}", ConsoleString, ConsoleObjectName, StaticEnum<TEnumType>()->GetName())
29     Вызывает InConsoleVariable->Set(*InConsoleVariable->GetDefaultValue(), ECVF_SetByConsole)
```

<a id="sym-469420"></a>

## __anond5019b690111::VerifyCVarVideoSettings

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 34 · function

```
void __anond5019b690111::VerifyCVarVideoSettings(IConsoleVariable *)
```

AST · строки 34–63

```
36 Объявляет — IConsoleVariable* SimulcastCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("PixelStreaming2.Encoder.EnableSimulcast"));
37 Объявляет — IConsoleVariable* CodecCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("PixelStreaming2.Encoder.Codec"));
38 Объявляет — IConsoleVariable* ScalabilityModeCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("PixelStreaming2.Encoder.ScalabilityMode"));
41 Вызывает CheckConsoleEnum<EVideoCodec>(CodecCVar)
42 Вызывает CheckConsoleEnum<EScalabilityMode>(ScalabilityModeCVar)
44 Если (SimulcastCVar->GetBool())
47   Объявляет — FString Codec = CodecCVar->GetString();
48   Если (Codec != TEXT("H264") && Codec != TEXT("VP8"))
50     Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Warning, "Selected codec doesn't support simulcast! Resetting default codec to {0}", CodecCVar->GetDefaultValue())
51     Вызывает CodecCVar->Set(*CodecCVar->GetDefaultValue(), ECVF_SetByConsole)
55 Объявляет — FString Codec = CodecCVar->GetString();
56 Объявляет — FString ScalabilityMode = ScalabilityModeCVar->GetString();
57 Если ((Codec == TEXT("H264") || Codec == TEXT("VP8")) && (ScalabilityMode != TEXT("L1T1") && ScalabilityMode != TEXT("L1T2") && ScalabilityMode != TEXT("L1T3")))
60   Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Warning, "Selected codec doesn't support the {0} scalability mode! Resetting scalability mode to {1}", ScalabilityMode, ScalabilityModeCVar->GetDefaultValue())
61   Вызывает ScalabilityModeCVar->Set(*ScalabilityModeCVar->GetDefaultValue(), ECVF_SetByConsole)
```

<a id="sym-469421"></a>

## __anond5019b690111::VerifyCVarDefaultStreamerType

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 65 · function

```
void __anond5019b690111::VerifyCVarDefaultStreamerType(IConsoleVariable * CVar)
```

AST · строки 65–91

```
67 Объявляет — TArray<FString> AvailableFactoryTypes = IPixelStreaming2StreamerFactory::GetAvailableFactoryTypes();
68 Объявляет — FString SpecifiedFactory = CVar->GetString();
70 Если (AvailableFactoryTypes.Num() == 0)
73   Завершает вызов без значения
76 Объявляет — bool bValid = false;
77 Перебор — for (const FString& AvailableFactory : AvailableFactoryTypes)
79   Если (SpecifiedFactory == AvailableFactory)
81     Записывает в bValid значение true
82     Выходит из ближайшего цикла или switch — break;
86 Если (!bValid)
88   Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Warning, "\"{0}\" isn't a registered streamer type. Valid types: [{1}]. Restoring to \"{2}\"", SpecifiedFactory, FString::Join(AvailableFactoryTypes, TEXT(",")), CVar->GetDefaultValue())
89   Вызывает CVar->SetWithCurrentPriority(*CVar->GetDefaultValue())
```

<a id="sym-469422"></a>

## __anond5019b690111::ConsoleVariableToCommandArgValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 93 · function

```
FString __anond5019b690111::ConsoleVariableToCommandArgValue(const FString InCVarName)
```

AST · строки 93–98

```
97 Возвращает InCVarName.Replace(TEXT("."), TEXT("")).Replace(TEXT("PixelStreaming2"), TEXT("PixelStreaming")).Append(TEXT("="))
```

<a id="sym-469423"></a>

## __anond5019b690111::ConsoleVariableToCommandArgParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 100 · function

```
FString __anond5019b690111::ConsoleVariableToCommandArgParam(const FString InCVarName)
```

AST · строки 100–104

```
103 Возвращает InCVarName.Replace(TEXT("."), TEXT("")).Replace(TEXT("PixelStreaming2"), TEXT("PixelStreaming"))
```

<a id="sym-469424"></a>

## __anond5019b690111::ParseLegacyCommandLineValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 106 · function

```
void __anond5019b690111::ParseLegacyCommandLineValue(const TCHAR * Match,TAutoConsoleVariable<FString> & CVar)
```

AST · строки 106–113

```
108 Объявляет — FString Value;
109 Если (FParse::Value(FCommandLine::Get(), Match, Value))
111   Вызывает CVar->Set(*Value, ECVF_SetByCommandline)
```

<a id="sym-469425"></a>

## __anond5019b690111::ParseLegacyCommandLineOption

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 115 · function

```
void __anond5019b690111::ParseLegacyCommandLineOption(const TCHAR * Match,TAutoConsoleVariable<bool> & CVar)
```

AST · строки 115–135

```
117 Объявляет — FString ValueMatch(Match);
118 Вызывает ValueMatch.Append(TEXT("="))
119 Объявляет — FString Value;
120 Если (FParse::Value(FCommandLine::Get(), *ValueMatch, Value))
122   Если (Value.Equals(FString(TEXT("true")), ESearchCase::IgnoreCase))
124     Вызывает CVar->Set(true, ECVF_SetByCommandline)
126   Иначе
126     Если (Value.Equals(FString(TEXT("false")), ESearchCase::IgnoreCase))
128       Вызывает CVar->Set(false, ECVF_SetByCommandline)
131 Иначе
131   Если (FParse::Param(FCommandLine::Get(), Match))
133     Вызывает CVar->Set(true, ECVF_SetByCommandline)
```

<a id="sym-469426"></a>

## __anond5019b690111::FindPropertyFromCVar

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 137 · function

```
FString __anond5019b690111::FindPropertyFromCVar(const TSet<TPair<FString,FString>> Set,const FString & Key)
```

AST · строки 137–148

```
139 Перебор — for (const TPair<FString, FString>& Pair : Set)
141   Если (Pair.Key == Key)
143     Возвращает Pair.Value
147 Возвращает ""
```

<a id="sym-469427"></a>

## __anond5019b690111::FindCVarFromProperty

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 150 · function

```
FString __anond5019b690111::FindCVarFromProperty(const TSet<TPair<FString,FString>> Set,const FString & Value)
```

AST · строки 150–161

```
152 Перебор — for (const TPair<FString, FString>& Pair : Set)
154   Если (Pair.Value == Value)
156     Возвращает Pair.Key
160 Возвращает ""
```

<a id="sym-469428"></a>

## __anond5019b690202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 259 · function

```
__anond5019b690202(IConsoleVariable* Var)
```

Лямбда AST · строки 259–264

```
258 Захват лямбды — []
260 Если (FDelegates *Delegations = Delegates())
262   Вызывает Delegations->OnLogStatsChanged.Broadcast(Var)
```

<a id="sym-469429"></a>

## __anond5019b690302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 272 · function

```
__anond5019b690302(IConsoleVariable* Var)
```

Лямбда AST · строки 272–277

```
271 Захват лямбды — []
273 Если (FDelegates* Delegations = Delegates())
275   Вызывает Delegations->OnEpicRtcLogFilterChanged.Broadcast(Var)
```

<a id="sym-469430"></a>

## __anond5019b690402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 297 · function

```
__anond5019b690402(IConsoleVariable* Var)
```

Лямбда AST · строки 297–302

```
296 Захват лямбды — []
298 Если (FDelegates* Delegations = Delegates())
300   Вызывает Delegations->OnDecoupleFramerateChanged.Broadcast(Var)
```

<a id="sym-469431"></a>

## __anond5019b690502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 334 · function

```
__anond5019b690502(IConsoleVariable* Var)
```

Лямбда AST · строки 334–339

```
333 Захват лямбды — []
335 Если (FDelegates* Delegations = Delegates())
337   Вызывает Delegations->OnUseMediaCaptureChanged.Broadcast(Var)
```

<a id="sym-469432"></a>

## __anond5019b690602

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 358 · function

```
__anond5019b690602(IConsoleVariable* Var)
```

Лямбда AST · строки 358–358

```
358 Захват лямбды — []
358 Вызывает VerifyCVarDefaultStreamerType(Var)
```

<a id="sym-469433"></a>

## __anond5019b690702

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 380 · function

```
__anond5019b690702(IConsoleVariable* Var)
```

Лямбда AST · строки 380–385

```
379 Захват лямбды — []
381 Если (FDelegates* Delegations = Delegates())
383   Вызывает Delegations->OnCaptureUseFenceChanged.Broadcast(Var)
```

<a id="sym-469434"></a>

## __anond5019b690802

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 393 · function

```
__anond5019b690802(IConsoleVariable* Var)
```

Лямбда AST · строки 393–398

```
392 Захват лямбды — []
394 Если (FDelegates* Delegations = Delegates())
396   Вызывает Delegations->OnDebugDumpAudioChanged.Broadcast(Var)
```

<a id="sym-469435"></a>

## __anond5019b690902

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 451 · function

```
__anond5019b690902(IConsoleVariable* Var)
```

Лямбда AST · строки 451–457

```
450 Захват лямбды — []
452 Вызывает VerifyCVarVideoSettings(nullptr)
453 Если (FDelegates* Delegations = Delegates())
455   Вызывает Delegations->OnSimulcastEnabledChanged.Broadcast(Var)
```

<a id="sym-469436"></a>

## __anond5019b690a02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 466 · function

```
__anond5019b690a02(IConsoleVariable* Var)
```

Лямбда AST · строки 466–466

```
466 Захват лямбды — []
466 Записывает в UE::PixelStreaming2::GSelectedCodec значение Var->GetString()
466 Вызывает VerifyCVarVideoSettings(nullptr)
```

<a id="sym-469437"></a>

## __anond5019b690b02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 474 · function

```
__anond5019b690b02(IConsoleVariable* Var)
```

Лямбда AST · строки 474–480

```
473 Захват лямбды — []
475 Вызывает VerifyCVarVideoSettings(nullptr)
476 Если (FDelegates* Delegations = Delegates())
478   Вызывает Delegations->OnScalabilityModeChanged.Broadcast(Var)
```

<a id="sym-469438"></a>

## __anond5019b690c02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 494 · function

```
__anond5019b690c02(IConsoleVariable* Var)
```

Лямбда AST · строки 494–499

```
493 Захват лямбды — []
495 Если (FDelegates* Delegations = Delegates())
497   Вызывает Delegations->OnEncoderDebugDumpFrameChanged.Broadcast(Var)
```

<a id="sym-469439"></a>

## __anond5019b690d02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 509 · function

```
__anond5019b690d02(IConsoleVariable* Var)
```

Лямбда AST · строки 509–514

```
508 Захват лямбды — []
510 Если (FDelegates* Delegations = Delegates())
512   Вызывает Delegations->OnWebRTCFpsChanged.Broadcast(Var)
```

<a id="sym-469440"></a>

## __anond5019b690e02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 529 · function

```
__anond5019b690e02(IConsoleVariable* Var)
```

Лямбда AST · строки 529–534

```
528 Захват лямбды — []
530 Если (FDelegates* Delegations = Delegates())
532   Вызывает Delegations->OnWebRTCBitrateChanged.Broadcast(Var)
```

<a id="sym-469441"></a>

## __anond5019b690f02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 542 · function

```
__anond5019b690f02(IConsoleVariable* Var)
```

Лямбда AST · строки 542–547

```
541 Захват лямбды — []
543 Если (FDelegates* Delegations = Delegates())
545   Вызывает Delegations->OnWebRTCBitrateChanged.Broadcast(Var)
```

<a id="sym-469442"></a>

## __anond5019b691002

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 591 · function

```
__anond5019b691002(IConsoleVariable* Var)
```

Лямбда AST · строки 591–596

```
590 Захват лямбды — []
592 Если (FDelegates* Delegations = Delegates())
594   Вызывает Delegations->OnWebRTCDisableStatsChanged.Broadcast(Var)
```

<a id="sym-469443"></a>

## __anond5019b691102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 720 · function

```
__anond5019b691102(IConsoleVariable* Var)
```

Лямбда AST · строки 720–725

```
719 Захват лямбды — []
721 Если (FDelegates* Delegations = Delegates())
723   Вызывает Delegations->OnInputKeyFilterChanged.Broadcast(Var)
```

<a id="sym-469444"></a>

## UPixelStreaming2PluginSettings::GetCodecPreferences

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 737 · function

```
TArray<EVideoCodec> UPixelStreaming2PluginSettings::GetCodecPreferences()
```

AST · строки 737–756

```
739 Объявляет — TArray<EVideoCodec> OutCodecPreferences;
740 Объявляет — FString StringOptions = UPixelStreaming2PluginSettings::CVarWebRTCCodecPreferences.GetValueOnAnyThread();
741 Если (StringOptions.IsEmpty())
743   Возвращает OutCodecPreferences
746 Объявляет — TArray<FString> CodecArray;
747 Вызывает StringOptions.ParseIntoArray(CodecArray, TEXT(","), true)
748 Перебор — for (const FString& CodecString : CodecArray)
750   Объявляет — uint64 EnumIndex = StaticEnum<EVideoCodec>()->GetIndexByNameString(CodecString);
751   Вызывает checkf(EnumIndex != INDEX_NONE, TEXT("CVar was not containing valid enum string"))
752   Вызывает OutCodecPreferences.Add(static_cast<EVideoCodec>(StaticEnum<EVideoCodec>()->GetValueByIndex(EnumIndex)))
755 Возвращает OutCodecPreferences
```

<a id="sym-469445"></a>

## UPixelStreaming2PluginSettings::GetPortAllocationFlags

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 758 · function

```
EPortAllocatorFlags UPixelStreaming2PluginSettings::GetPortAllocationFlags()
```

AST · строки 758–839

```
760 Объявляет — EPortAllocatorFlags OutPortAllocatorFlags = EPortAllocatorFlags::None;
761 Объявляет — FString StringOptions = UPixelStreaming2PluginSettings::CVarWebRTCPortAllocatorFlags.GetValueOnAnyThread();
762 Если (StringOptions.IsEmpty())
764   Возвращает OutPortAllocatorFlags
767 Объявляет — TArray<FString> FlagArray;
768 Вызывает StringOptions.ParseIntoArray(FlagArray, TEXT(","), true)
769 Объявляет — int OptionCount = FlagArray.Num();
770 Цикл с условием — while (OptionCount > 0)
772   Объявляет — FString Flag = FlagArray[OptionCount - 1];
775   Если (Flag == "DISABLE_UDP")
777     Обновляет OutPortAllocatorFlags операцией |= с EPortAllocatorFlags::DisableUdp
779   Иначе
779     Если (Flag == "DISABLE_STUN")
781       Обновляет OutPortAllocatorFlags операцией |= с EPortAllocatorFlags::DisableStun
783     Иначе
783       Если (Flag == "DISABLE_RELAY")
785         Обновляет OutPortAllocatorFlags операцией |= с EPortAllocatorFlags::DisableRelay
787       Иначе
787         Если (Flag == "DISABLE_TCP")
789           Обновляет OutPortAllocatorFlags операцией |= с EPortAllocatorFlags::DisableTcp
791         Иначе
791           Если (Flag == "ENABLE_IPV6")
793             Обновляет OutPortAllocatorFlags операцией |= с EPortAllocatorFlags::EnableIPV6
795           Иначе
795             Если (Flag == "ENABLE_SHARED_SOCKET")
797               Обновляет OutPortAllocatorFlags операцией |= с EPortAllocatorFlags::EnableSharedSocket
799             Иначе
799               Если (Flag == "ENABLE_STUN_RETRANSMIT_ATTRIBUTE")
801                 Обновляет OutPortAllocatorFlags операцией |= с EPortAllocatorFlags::EnableStunRetransmitAttribute
803               Иначе
803                 Если (Flag == "DISABLE_ADAPTER_ENUMERATION")
805                   Обновляет OutPortAllocatorFlags операцией |= с EPortAllocatorFlags::DisableAdapterEnumeration
807                 Иначе
807                   Если (Flag == "DISABLE_DEFAULT_LOCAL_CANDIDATE")
809                     Обновляет OutPortAllocatorFlags операцией |= с EPortAllocatorFlags::DisableDefaultLocalCandidate
811                   Иначе
811                     Если (Flag == "DISABLE_UDP_RELAY")
813                       Обновляет OutPortAllocatorFlags операцией |= с EPortAllocatorFlags::DisableUdpRelay
815                     Иначе
815                       Если (Flag == "DISABLE_COSTLY_NETWORKS")
817                         Обновляет OutPortAllocatorFlags операцией |= с EPortAllocatorFlags::DisableCostlyNetworks
819                       Иначе
819                         Если (Flag == "ENABLE_IPV6_ON_WIFI")
821                           Обновляет OutPortAllocatorFlags операцией |= с EPortAllocatorFlags::EnableIPV6OnWifi
823                         Иначе
823                           Если (Flag == "ENABLE_ANY_ADDRESS_PORTS")
825                             Обновляет OutPortAllocatorFlags операцией |= с EPortAllocatorFlags::EnableAnyAddressPort
827                           Иначе
827                             Если (Flag == "DISABLE_LINK_LOCAL_NETWORKS")
829                               Обновляет OutPortAllocatorFlags операцией |= с EPortAllocatorFlags::DisableLinkLocalNetworks
831                             Иначе
833                               Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Warning, "Unknown port allocator flag: {0}", Flag)
835   Операция — OptionCount--
838 Возвращает OutPortAllocatorFlags
```

<a id="sym-469446"></a>

## SetPortAllocationCVarFromProperty

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 841 · function

```
void SetPortAllocationCVarFromProperty(UObject * This,FProperty * Property)
```

AST · строки 841–920

```
843 Объявляет — const FNumericProperty* EnumProperty = CastField<const FNumericProperty>(Property);
844 Объявляет — void* PropertyAddress = EnumProperty->ContainerPtrToValuePtr<void>(This);
845 Объявляет — EPortAllocatorFlags CurrentValue = static_cast<EPortAllocatorFlags>(EnumProperty->GetSignedIntPropertyValue(PropertyAddress));
847 Объявляет — FString CVarString = TEXT("");
849 Если (static_cast<bool>(CurrentValue & EPortAllocatorFlags::DisableUdp))
851   Обновляет CVarString операцией += с "DISABLE_UDP,"
854 Если (static_cast<bool>(CurrentValue & EPortAllocatorFlags::DisableStun))
856   Обновляет CVarString операцией += с "DISABLE_STUN,"
859 Если (static_cast<bool>(CurrentValue & EPortAllocatorFlags::DisableRelay))
861   Обновляет CVarString операцией += с "DISABLE_RELAY,"
864 Если (static_cast<bool>(CurrentValue & EPortAllocatorFlags::DisableTcp))
866   Обновляет CVarString операцией += с "DISABLE_TCP,"
869 Если (static_cast<bool>(CurrentValue & EPortAllocatorFlags::EnableIPV6))
871   Обновляет CVarString операцией += с "ENABLE_IPV6,"
874 Если (static_cast<bool>(CurrentValue & EPortAllocatorFlags::EnableSharedSocket))
876   Обновляет CVarString операцией += с "ENABLE_SHARED_SOCKET,"
879 Если (static_cast<bool>(CurrentValue & EPortAllocatorFlags::EnableStunRetransmitAttribute))
881   Обновляет CVarString операцией += с "ENABLE_STUN_RETRANSMIT_ATTRIBUTE,"
884 Если (static_cast<bool>(CurrentValue & EPortAllocatorFlags::DisableAdapterEnumeration))
886   Обновляет CVarString операцией += с "DISABLE_ADAPTER_ENUMERATION,"
889 Если (static_cast<bool>(CurrentValue & EPortAllocatorFlags::DisableDefaultLocalCandidate))
891   Обновляет CVarString операцией += с "DISABLE_DEFAULT_LOCAL_CANDIDATE,"
894 Если (static_cast<bool>(CurrentValue & EPortAllocatorFlags::DisableUdpRelay))
896   Обновляет CVarString операцией += с "DISABLE_UDP_RELAY,"
899 Если (static_cast<bool>(CurrentValue & EPortAllocatorFlags::DisableCostlyNetworks))
901   Обновляет CVarString операцией += с "DISABLE_COSTLY_NETWORKS,"
904 Если (static_cast<bool>(CurrentValue & EPortAllocatorFlags::EnableIPV6OnWifi))
906   Обновляет CVarString операцией += с "ENABLE_IPV6_ON_WIFI,"
909 Если (static_cast<bool>(CurrentValue & EPortAllocatorFlags::EnableAnyAddressPort))
911   Обновляет CVarString операцией += с "ENABLE_ANY_ADDRESS_PORTS,"
914 Если (static_cast<bool>(CurrentValue & EPortAllocatorFlags::DisableLinkLocalNetworks))
916   Обновляет CVarString операцией += с "DISABLE_LINK_LOCAL_NETWORKS,"
919 Вызывает UPixelStreaming2PluginSettings::CVarWebRTCPortAllocatorFlags.AsVariable()->Set(*CVarString, ECVF_SetByProjectSetting)
```

<a id="sym-469447"></a>

## SetPortAllocationCVarAndPropertyFromValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 922 · function

```
void SetPortAllocationCVarAndPropertyFromValue(UObject * This,FProperty * Property,const FString & Value)
```

AST · строки 922–929

```
924 Вызывает UPixelStreaming2PluginSettings::CVarWebRTCPortAllocatorFlags.AsVariable()->Set(*Value, ECVF_SetByCommandline)
926 Объявляет — const FNumericProperty* EnumProperty = CastField<const FNumericProperty>(Property);
927 Объявляет — int64* PropertyAddress = EnumProperty->ContainerPtrToValuePtr<int64>(This);
928 Записывает в *PropertyAddress значение static_cast<int64>(UPixelStreaming2PluginSettings::GetPortAllocationFlags())
```

<a id="sym-469448"></a>

## UPixelStreaming2PluginSettings::~UPixelStreaming2PluginSettings

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 975 · function

```
UPixelStreaming2PluginSettings::~UPixelStreaming2PluginSettings()
```

Выполняет присваивание DelegateSingleton из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 975–978

```
977 Записывает в DelegateSingleton значение nullptr
```

<a id="sym-469449"></a>

## UPixelStreaming2PluginSettings::GetCategoryName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 980 · function

```
FName UPixelStreaming2PluginSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 980–983

```
982 Возвращает TEXT("Plugins")
```

<a id="sym-469450"></a>

## UPixelStreaming2PluginSettings::GetSectionText

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 986 · function

```
FText UPixelStreaming2PluginSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "PixelStreaming2Plugin", "PixelStreaming2SettingsSection", "PixelStreaming2". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 986–989

```
988 Возвращает NSLOCTEXT("PixelStreaming2Plugin", "PixelStreaming2SettingsSection", "PixelStreaming2")
```

<a id="sym-469451"></a>

## UPixelStreaming2PluginSettings::PostEditChangeProperty

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 991 · function

```
void UPixelStreaming2PluginSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 991–1022

```
993 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
995 Если (!PropertyChangedEvent.Property)
997   Завершает вызов без значения
1000 Объявляет — FString PropertyName = PropertyChangedEvent.Property->GetNameCPP();
1002 Объявляет — FString CVarName;
1003 Если (CVarName = FindCVarFromProperty(GetCmdArg, PropertyName); !CVarName.IsEmpty())
1005   Если (PropertyName == "WebRTCPortAllocatorFlags")
1007     Вызывает SetPortAllocationCVarFromProperty(this, PropertyChangedEvent.Property)
1009   Иначе
1009     Если (PropertyName == "Codec" || PropertyName == "ScalabilityMode" || PropertyName == "EnableSimulcast")
1011       Вызывает VerifyVideoSettings()
1013     Иначе
1015       Вызывает SetCVarFromProperty(CVarName, PropertyChangedEvent.Property)
1018 Иначе
1018   Если (CVarName = FindCVarFromProperty(GetMappedCmdArg, PropertyName); !CVarName.IsEmpty())
1020     Вызывает SetCVarFromProperty(CVarName, PropertyChangedEvent.Property)
```

<a id="sym-469452"></a>

## UPixelStreaming2PluginSettings::VerifyVideoSettings

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 1024 · function

```
void UPixelStreaming2PluginSettings::VerifyVideoSettings()
```

AST · строки 1024–1058

```
1026 Объявляет — FProperty* SimulcastProperty = GetClass()->FindPropertyByName(TEXT("EnableSimulcast"));
1027 Объявляет — FBoolProperty* SimulcastBoolProperty = CastField<FBoolProperty>(SimulcastProperty);
1028 Объявляет — bool bSimulcastEnabled = SimulcastBoolProperty->GetPropertyValue_InContainer(this);
1030 Объявляет — FProperty* CodecProperty = GetClass()->FindPropertyByName(TEXT("Codec"));
1031 Объявляет — FStrProperty* CodecStrProperty = CastField<FStrProperty>(CodecProperty);
1032 Объявляет — FString CodecString = CodecStrProperty->GetPropertyValue_InContainer(this);
1034 Объявляет — FProperty* ScalabilityModeProperty = GetClass()->FindPropertyByName(TEXT("ScalabilityMode"));
1035 Объявляет — FStrProperty* ScalabilityModeStrProperty = CastField<FStrProperty>(ScalabilityModeProperty);
1036 Объявляет — FString ScalabilityModeString = ScalabilityModeStrProperty->GetPropertyValue_InContainer(this);
1038 Если (bSimulcastEnabled)
1040   Если (CodecString != TEXT("H264") && CodecString != TEXT("VP8"))
1042     Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Warning, "Default codec ({0}) doesn't support simulcast! Resetting default codec to H.264", CodecString)
1043     Вызывает CodecStrProperty->SetPropertyValue_InContainer(this, TEXT("H264"))
1047 Записывает в CodecString значение CodecStrProperty->GetPropertyValue_InContainer(this)
1048 Если ((CodecString == TEXT("H264") || CodecString == TEXT("VP8")) && (ScalabilityModeString != TEXT("L1T1") && ScalabilityModeString != TEXT("L1T2") && ScalabilityModeString != TEXT("L1T3")))
1051   Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Warning, "Default codec ({0}) doesn't support the {1} scalability mode! Resetting scalability mode to L1T1", CodecString, ScalabilityModeString)
1052   Вызывает ScalabilityModeStrProperty->SetPropertyValue_InContainer(this, TEXT("L1T1"))
1055 Вызывает SetCVarFromProperty(FindCVarFromProperty(GetCmdArg, SimulcastProperty->GetNameCPP()), SimulcastProperty)
1056 Вызывает SetCVarFromProperty(FindCVarFromProperty(GetCmdArg, CodecProperty->GetNameCPP()), CodecProperty)
1057 Вызывает SetCVarFromProperty(FindCVarFromProperty(GetCmdArg, ScalabilityModeProperty->GetNameCPP()), ScalabilityModeProperty)
```

<a id="sym-469453"></a>

## UPixelStreaming2PluginSettings::SetCVarAndPropertyFromValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 1061 · function

```
void UPixelStreaming2PluginSettings::SetCVarAndPropertyFromValue(const FString & CVarName,FProperty * Property,const FString & Value)
```

AST · строки 1061–1146

```
1063 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*CVarName);
1064 Если (!CVar)
1066   Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Warning, "Failed to find CVar: {0}", CVarName)
1067   Завершает вызов без значения
1070 Если (FByteProperty* ByteProperty = CastField<FByteProperty>(Property); ByteProperty != NULL && ByteProperty->Enum != NULL)
1072   Вызывает CVar->Set(FCString::Atoi(*Value), ECVF_SetByCommandline)
1073   Вызывает ByteProperty->SetPropertyValue_InContainer(this, FCString::Atoi(*Value))
1074   Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Log, "Setting CVar [{0}] and Property [{1}] to [{2}] from command line", CVarName, Property->GetNameCPP(), FCString::Atoi(*Value))
1076 Иначе
1076   Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
1078     Объявляет — int64 EnumIndex = EnumProperty->GetEnum()->GetIndexByNameString(Value.Replace(TEXT("_"), TEXT("")));
1079     Если (EnumIndex != INDEX_NONE)
1081       Вызывает CVar->Set(*EnumProperty->GetEnum()->GetNameStringByIndex(EnumIndex), ECVF_SetByCommandline)
1083       Объявляет — FNumericProperty* UnderlyingProp = EnumProperty->GetUnderlyingProperty();
1084       Объявляет — int64* PropertyAddress = EnumProperty->ContainerPtrToValuePtr<int64>(this);
1085       Записывает в *PropertyAddress значение EnumProperty->GetEnum()->GetValueByIndex(EnumIndex)
1087       Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Log, "Setting CVar [{0}] and Property [{1}] to [{2}] from command line", CVarName, Property->GetNameCPP(), EnumProperty->GetEnum()->GetNameStringByIndex(EnumIndex))
1089     Иначе
1091       Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Warning, "{0} is not a valid enum value for {1}", Value, EnumProperty->GetEnum()->CppType)
1094   Иначе
1094     Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
1096       Объявляет — bool bValue = false;
1097       Если (Value.Equals(FString(TEXT("true")), ESearchCase::IgnoreCase))
1099         Записывает в bValue значение true
1101       Иначе
1101         Если (Value.Equals(FString(TEXT("false")), ESearchCase::IgnoreCase))
1103           Записывает в bValue значение false
1105       Вызывает CVar->Set(bValue, ECVF_SetByCommandline)
1106       Вызывает BoolProperty->SetPropertyValue_InContainer(this, bValue)
1107       Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Log, "Setting CVar [{0}] and Property [{1}] to [{2}] from command line", CVarName, Property->GetNameCPP(), bValue)
1109     Иначе
1109       Если (FIntProperty* IntProperty = CastField<FIntProperty>(Property))
1111         Вызывает CVar->Set(FCString::Atoi(*Value), ECVF_SetByCommandline)
1112         Вызывает IntProperty->SetPropertyValue_InContainer(this, FCString::Atoi(*Value))
1113         Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Log, "Setting CVar [{0}] and Property [{1}] to [{2}] from command line", CVarName, Property->GetNameCPP(), FCString::Atoi(*Value))
1115       Иначе
1115         Если (FFloatProperty* FloatProperty = CastField<FFloatProperty>(Property))
1117           Вызывает CVar->Set(FCString::Atof(*Value), ECVF_SetByCommandline)
1118           Вызывает FloatProperty->SetPropertyValue_InContainer(this, FCString::Atof(*Value))
1119           Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Log, "Setting CVar [{0}] and Property [{1}] to [{2}] from command line", CVarName, Property->GetNameCPP(), FCString::Atof(*Value))
1121         Иначе
1121           Если (FStrProperty* StringProperty = CastField<FStrProperty>(Property))
1123             Вызывает CVar->Set(*Value, ECVF_SetByCommandline)
1124             Вызывает StringProperty->SetPropertyValue_InContainer(this, *Value)
1125             Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Log, "Setting CVar [{0}] and Property [{1}] to [\"{2}\"] from command line", CVarName, Property->GetNameCPP(), Value)
1127           Иначе
1127             Если (FNameProperty* NameProperty = CastField<FNameProperty>(Property))
1129               Вызывает CVar->Set(*Value, ECVF_SetByCommandline)
1130               Вызывает NameProperty->SetPropertyValue_InContainer(this, FName(*Value))
1131               Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Log, "Setting CVar [{0}] and Property [{1}] to [\"{2}\"] from command line", CVarName, Property->GetNameCPP(), Value)
1133             Иначе
1133               Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
1136                 Вызывает CVar->Set(*Value, ECVF_SetByCommandline)
1138                 Объявляет — TArray<FString> StringArray;
1139                 Вызывает Value.ParseIntoArray(StringArray, TEXT(","), true)
1141                 Объявляет — TArray<FString>& Array = *ArrayProperty->ContainerPtrToValuePtr<TArray<FString>>(this);
1142                 Записывает в Array значение StringArray
1144                 Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Log, "Setting CVar [{0}] and Property [{1}] to [\"{2}\"] from command line", CVarName, Property->GetNameCPP(), Value)
```

<a id="sym-469454"></a>

## UPixelStreaming2PluginSettings::SetCVarFromProperty

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 1148 · function

```
void UPixelStreaming2PluginSettings::SetCVarFromProperty(const FString & CVarName,FProperty * Property)
```

AST · строки 1148–1201

```
1150 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*CVarName);
1151 Если (!CVar)
1153   Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Warning, "Failed to find CVar: {0}", CVarName)
1154   Завершает вызов без значения
1157 Если (FByteProperty* ByteProperty = CastField<FByteProperty>(Property); ByteProperty != NULL && ByteProperty->Enum != NULL)
1159   Вызывает CVar->Set(ByteProperty->GetPropertyValue_InContainer(this), ECVF_SetByProjectSetting)
1160   Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Log, "Setting CVar [{0}] to [{1}] from Property [{2}]", CVarName, ByteProperty->GetPropertyValue_InContainer(this), Property->GetNameCPP())
1162 Иначе
1162   Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
1164     Объявляет — void* PropertyAddress = EnumProperty->ContainerPtrToValuePtr<void>(this);
1165     Объявляет — int64 CurrentValue = EnumProperty->GetUnderlyingProperty()->GetSignedIntPropertyValue(PropertyAddress);
1166     Вызывает CVar->Set(*EnumProperty->GetEnum()->GetNameStringByValue(CurrentValue), ECVF_SetByProjectSetting)
1167     Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Log, "Setting CVar [{0}] to [{1}] from Property [{2}]", CVarName, EnumProperty->GetEnum()->GetNameStringByValue(CurrentValue), Property->GetNameCPP())
1169   Иначе
1169     Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
1171       Вызывает CVar->Set(BoolProperty->GetPropertyValue_InContainer(this), ECVF_SetByProjectSetting)
1172       Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Log, "Setting CVar [{0}] to [{1}] from Property [{2}]", CVarName, BoolProperty->GetPropertyValue_InContainer(this), Property->GetNameCPP())
1174     Иначе
1174       Если (FIntProperty* IntProperty = CastField<FIntProperty>(Property))
1176         Вызывает CVar->Set(IntProperty->GetPropertyValue_InContainer(this), ECVF_SetByProjectSetting)
1177         Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Log, "Setting CVar [{0}] to [{1}] from Property [{2}]", CVarName, IntProperty->GetPropertyValue_InContainer(this), Property->GetNameCPP())
1179       Иначе
1179         Если (FFloatProperty* FloatProperty = CastField<FFloatProperty>(Property))
1181           Вызывает CVar->Set(FloatProperty->GetPropertyValue_InContainer(this), ECVF_SetByProjectSetting)
1182           Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Log, "Setting CVar [{0}] to [{1}] from Property [{2}]", CVarName, FloatProperty->GetPropertyValue_InContainer(this), Property->GetNameCPP())
1184         Иначе
1184           Если (FStrProperty* StringProperty = CastField<FStrProperty>(Property))
1186             Вызывает CVar->Set(*StringProperty->GetPropertyValue_InContainer(this), ECVF_SetByProjectSetting)
1187             Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Log, "Setting CVar [{0}] to [\"{1}\"] from Property [{2}]", CVarName, StringProperty->GetPropertyValue_InContainer(this), Property->GetNameCPP())
1189           Иначе
1189             Если (FNameProperty* NameProperty = CastField<FNameProperty>(Property))
1191               Вызывает CVar->Set(*NameProperty->GetPropertyValue_InContainer(this).ToString(), ECVF_SetByProjectSetting)
1192               Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Log, "Setting CVar [{0}] to [\"{1}\"] from Property [{2}]", CVarName, NameProperty->GetPropertyValue_InContainer(this), Property->GetNameCPP())
1194             Иначе
1194               Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
1197                 Объявляет — TArray<FString> Array = *ArrayProperty->ContainerPtrToValuePtr<TArray<FString>>(this);
1198                 Вызывает CVar->Set(*FString::Join(Array, TEXT(",")), ECVF_SetByProjectSetting)
1199                 Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Log, "Setting CVar [{0}] to [\"{1}\"] from Property [{2}]", CVarName, FString::Join(Array, TEXT(",")), Property->GetNameCPP())
```

<a id="sym-469455"></a>

## UPixelStreaming2PluginSettings::InitializeCVarsFromProperties

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 1203 · function

```
void UPixelStreaming2PluginSettings::InitializeCVarsFromProperties()
```

AST · строки 1203–1232

```
1205 Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Log, "Initializing CVars from ini")
1206 Цикл — for (FProperty* Property = GetClass()->PropertyLink; Property; Property = Property->PropertyLinkNext)
1208   Если (!Property->HasAnyPropertyFlags(CPF_Config))
1210     Переходит к следующей итерации — continue;
1214   Если (Property->GetNameCPP() == "WebRTCPortAllocatorFlags")
1216     Вызывает SetPortAllocationCVarFromProperty(this, Property)
1217     Переходит к следующей итерации — continue;
1220   Объявляет — FString CVarName;
1221   Если (CVarName = FindCVarFromProperty(GetCmdArg, Property->GetNameCPP()); !CVarName.IsEmpty())
1223     Вызывает SetCVarFromProperty(CVarName, Property)
1224     Переходит к следующей итерации — continue;
1226   Иначе
1226     Если (CVarName = FindCVarFromProperty(GetMappedCmdArg, Property->GetNameCPP()); !CVarName.IsEmpty())
1228       Вызывает SetCVarFromProperty(CVarName, Property)
1229       Переходит к следующей итерации — continue;
```

<a id="sym-469456"></a>

## UPixelStreaming2PluginSettings::ValidateCommandLineArgs

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 1234 · function

```
void UPixelStreaming2PluginSettings::ValidateCommandLineArgs()
```

AST · строки 1234–1298

```
1236 Объявляет — FString CommandLine = FCommandLine::Get();
1238 Объявляет — TArray<FString> CommandArray;
1239 Вызывает CommandLine.ParseIntoArray(CommandArray, TEXT(" "), true)
1241 Перебор — for (FString Command : CommandArray)
1243   Вызывает Command.RemoveFromStart(TEXT("-"))
1244   Если (!Command.StartsWith("PixelStreaming"))
1246     Переходит к следующей итерации — continue;
1250   Объявляет — FString CurrentCommandLineArg = Command;
1251   Если (Command.Contains("="))
1253     Вызывает Command.Split(TEXT("="), &CurrentCommandLineArg, nullptr)
1256   Объявляет — bool bValidArg = false;
1257   Перебор — for (const TPair<FString, FString>& Pair : GetCmdArg)
1259     Объявляет — FString ValidCommandLineArg = ConsoleVariableToCommandArgParam(Pair.Key);
1260     Если (CurrentCommandLineArg == ValidCommandLineArg)
1262       Записывает в bValidArg значение true
1263       Выходит из ближайшего цикла или switch — break;
1267   Если (!bValidArg)
1269     Перебор — for (const TPair<FString, FString>& Pair : GetMappedCmdArg)
1271       Объявляет — FString ValidCommandLineArg = ConsoleVariableToCommandArgParam(Pair.Key);
1272       Если (CurrentCommandLineArg == ValidCommandLineArg)
1274         Записывает в bValidArg значение true
1275         Выходит из ближайшего цикла или switch — break;
1280   Если (!bValidArg)
1282     Перебор — for (const TPair<FString, FString>& Pair : GetLegacyCmdArg)
1284       Объявляет — FString ValidCommandLineArg = ConsoleVariableToCommandArgParam(Pair.Key);
1285       Если (CurrentCommandLineArg == ValidCommandLineArg)
1287         Записывает в bValidArg значение true
1288         Выходит из ближайшего цикла или switch — break;
1293   Если (!bValidArg)
1295     Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Warning, "Unknown PixelStreaming command line arg: {0}", CurrentCommandLineArg)
```

<a id="sym-469457"></a>

## UPixelStreaming2PluginSettings::ParseCommandlineArgs

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 1300 · function

```
void UPixelStreaming2PluginSettings::ParseCommandlineArgs()
```

AST · строки 1300–1354

```
1302 Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Verbose, "Updating CVars and properties with command line args")
1303 Перебор — for (const TPair<FString, FString>& Pair : GetCmdArg)
1305   Объявляет — FString CVarString = Pair.Key;
1306   Объявляет — FString PropertyName = Pair.Value;
1308   Объявляет — FProperty* Property = GetClass()->FindPropertyByName(FName(*PropertyName));
1309   Если (!Property || !Property->HasAnyPropertyFlags(CPF_Config))
1311     Переходит к следующей итерации — continue;
1314   Если (PropertyName == "WebRTCPortAllocatorFlags")
1316     Объявляет — FString ConsoleString;
1317     Если (FParse::Value(FCommandLine::Get(), *ConsoleVariableToCommandArgValue(CVarString), ConsoleString))
1319       Вызывает SetPortAllocationCVarAndPropertyFromValue(this, Property, ConsoleString)
1321     Переходит к следующей итерации — continue;
1325   Объявляет — FString ConsoleString;
1326   Если (FParse::Value(FCommandLine::Get(), *ConsoleVariableToCommandArgValue(CVarString), ConsoleString))
1328     Вызывает SetCVarAndPropertyFromValue(CVarString, Property, ConsoleString)
1330   Иначе
1330     Если (FParse::Param(FCommandLine::Get(), *ConsoleVariableToCommandArgParam(CVarString)))
1332       Вызывает SetCVarAndPropertyFromValue(CVarString, Property, TEXT("true"))
1336 Перебор — for (const TPair<FString, FString>& Pair : GetMappedCmdArg)
1338   Объявляет — FString CVarString = Pair.Key;
1339   Объявляет — FString PropertyName = Pair.Value;
1341   Объявляет — FProperty* Property = GetClass()->FindPropertyByName(FName(*PropertyName));
1342   Если (!Property || !Property->HasAnyPropertyFlags(CPF_Config))
1344     Переходит к следующей итерации — continue;
1348   Объявляет — FString ConsoleString;
1349   Если (FParse::Value(FCommandLine::Get(), *ConsoleVariableToCommandArgValue(CVarString), ConsoleString))
1351     Вызывает SetCVarAndPropertyFromValue(CVarString, Property, ConsoleString)
```

<a id="sym-469458"></a>

## UPixelStreaming2PluginSettings::ParseLegacyCommandlineArgs

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 1356 · function

```
void UPixelStreaming2PluginSettings::ParseLegacyCommandlineArgs()
```

AST · строки 1356–1448

```
1358 Объявляет — FString SignallingServerIP;
1359 Объявляет — FString SignallingServerPort;
1361 Перебор — for (const TPair<FString, FString>& Pair : GetLegacyCmdArg)
1363   Объявляет — FString LegacyCVarString = Pair.Key;
1364   Объявляет — FString PropertyName = Pair.Value;
1366   Объявляет — FProperty* Property = GetClass()->FindPropertyByName(FName(*PropertyName));
1367   Если (!Property || !Property->HasAnyPropertyFlags(CPF_Config))
1369     Переходит к следующей итерации — continue;
1372   Объявляет — FString NewCVarString;
1373   Если (FString CmdArgCVar = FindCVarFromProperty(GetCmdArg, PropertyName); !CmdArgCVar.IsEmpty())
1375     Записывает в NewCVarString значение CmdArgCVar
1377   Иначе
1377     Если (FString MappedCmdArgCVar = FindCVarFromProperty(GetMappedCmdArg, PropertyName); !MappedCmdArgCVar.IsEmpty())
1379       Записывает в NewCVarString значение MappedCmdArgCVar
1381     Иначе
1383       Переходит к следующей итерации — continue;
1386   Если (LegacyCVarString == "PixelStreaming2.Encoder.MinQp")
1388     Объявляет — int32 MinQP;
1389     Если (FParse::Value(FCommandLine::Get(), *ConsoleVariableToCommandArgValue(LegacyCVarString), MinQP))
1391       Объявляет — int32 ScaledQuality = 100.0f * (1.0f - (FMath::Clamp<int32>(MinQP, 0, 51) / 51.0f));
1392       Вызывает SetCVarAndPropertyFromValue(NewCVarString, Property, FString::Printf(TEXT("%d"), ScaledQuality))
1393       Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Warning, "PixelStreamingEncoderMinQp is a legacy setting, converted to PixelStreamingEncoderMaxQuality={0}", CVarEncoderMaxQuality.GetValueOnAnyThread())
1394       Переходит к следующей итерации — continue;
1397   Иначе
1397     Если (LegacyCVarString == "PixelStreaming2.Encoder.MaxQp")
1399       Объявляет — int32 MaxQP;
1400       Если (FParse::Value(FCommandLine::Get(), *ConsoleVariableToCommandArgValue(LegacyCVarString), MaxQP))
1402         Объявляет — int32 ScaledQuality = 100.0f * (1.0f - (FMath::Clamp<int32>(MaxQP, 0, 51) / 51.0f));
1403         Вызывает SetCVarAndPropertyFromValue(NewCVarString, Property, FString::Printf(TEXT("%d"), ScaledQuality))
1404         Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Warning, "PixelStreamingEncoderMaxQp is a legacy setting, converted to PixelStreamingEncoderMinQuality={0}", CVarEncoderMinQuality.GetValueOnAnyThread())
1405         Переходит к следующей итерации — continue;
1408     Иначе
1408       Если (LegacyCVarString == "PixelStreaming2.IP" || LegacyCVarString == "PixelStreaming2.Port")
1410         Если (LegacyCVarString == "PixelStreaming2.IP")
1412           Вызывает FParse::Value(FCommandLine::Get(), *ConsoleVariableToCommandArgValue(LegacyCVarString), SignallingServerIP)
1414         Иначе
1414           Если (LegacyCVarString == "PixelStreaming2.Port")
1416             Вызывает FParse::Value(FCommandLine::Get(), *ConsoleVariableToCommandArgValue(LegacyCVarString), SignallingServerPort)
1419         Если (!SignallingServerIP.IsEmpty() && !SignallingServerPort.IsEmpty())
1421           Объявляет — FString LegacyUrl = TEXT("ws://") + SignallingServerIP + TEXT(":") + SignallingServerPort;
1422           Вызывает SetCVarAndPropertyFromValue(NewCVarString, Property, LegacyUrl)
1423           Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Warning, "PixelStreamingIP and PixelStreamingPort are legacy settings converted to -PixelStreamingConnectionURL={0}", CVarConnectionURL.GetValueOnAnyThread())
1426         Переходит к следующей итерации — continue;
1429   Объявляет — FString ConsoleString;
1430   Если (FParse::Value(FCommandLine::Get(), *ConsoleVariableToCommandArgValue(LegacyCVarString), ConsoleString))
1432     Вызывает SetCVarAndPropertyFromValue(NewCVarString, Property, ConsoleString)
1434   Иначе
1434     Если (FParse::Param(FCommandLine::Get(), *ConsoleVariableToCommandArgParam(LegacyCVarString)))
1436       Вызывает SetCVarAndPropertyFromValue(NewCVarString, Property, TEXT("true"))
1438     Иначе
1440       Переходит к следующей итерации — continue;
1443   Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Warning, "{0} is a legacy setting and has been converted to {1}", ConsoleVariableToCommandArgParam(LegacyCVarString), ConsoleVariableToCommandArgParam(NewCVarString))
1446 Вызывает ParseLegacyCommandLineOption(TEXT("PixelStreamingDebugDumpFrame"), CVarEncoderDebugDumpFrame)
```

<a id="sym-469459"></a>

## UPixelStreaming2PluginSettings::PostInitProperties

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 1450 · function

```
void UPixelStreaming2PluginSettings::PostInitProperties()
```

AST · строки 1450–1471

```
1452 Вызывает Super::PostInitProperties()
1454 Вызывает UE_LOGFMT(LogPixelStreaming2Settings, Log, "Initialising Pixel Streaming settings.")
1457 Вызывает InitializeCVarsFromProperties()
1460 Вызывает ValidateCommandLineArgs()
1463 Вызывает ParseCommandlineArgs()
1466 Вызывает ParseLegacyCommandlineArgs()
1469 Вызывает ParseLegacyCommandLineOption(*ConsoleVariableToCommandArgParam(TEXT("PixelStreaming2.Encoder.DumpDebugFrames")), CVarEncoderDebugDumpFrame)
1470 Вызывает ParseLegacyCommandLineOption(*ConsoleVariableToCommandArgParam(TEXT("PixelStreaming2.DumpDebugAudio")), CVarDebugDumpAudio)
```

<a id="sym-469460"></a>

## UPixelStreaming2PluginSettings::Delegates

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 1473 · function

```
UPixelStreaming2PluginSettings::FDelegates * UPixelStreaming2PluginSettings::Delegates()
```

AST · строки 1473–1481

```
1475 Если (DelegateSingleton == nullptr && !IsEngineExitRequested())
1477   Записывает в DelegateSingleton значение new UPixelStreaming2PluginSettings::FDelegates()
1478   Возвращает DelegateSingleton
1480 Возвращает DelegateSingleton
```

<a id="sym-469461"></a>

## UPixelStreaming2PluginSettings::GetVideoCodecOptions

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 1483 · function

```
TArray<FString> UPixelStreaming2PluginSettings::GetVideoCodecOptions() const
```

AST · строки 1483–1503

```
1485 Объявляет — FProperty* Property = GetClass()->FindPropertyByName(TEXT("EnableSimulcast"));
1486 Объявляет — FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property);
1487 Объявляет — bool bSimulcastEnabled = BoolProperty->GetPropertyValue_InContainer(this);
1489 Если (bSimulcastEnabled)
1491   Возвращает { UE::PixelStreaming2::GetCVarStringFromEnum(EVideoCodec::H264), UE::PixelStreaming2::GetCVarStringFromEnum(EVideoCodec::VP8) }
1497 Возвращает { UE::PixelStreaming2::GetCVarStringFromEnum(EVideoCodec::AV1), UE::PixelStreaming2::GetCVarStringFromEnum(EVideoCodec::H264), UE::PixelStreaming2::GetCVarStringFromEnum(EVideoCodec::VP8), UE::PixelStreaming2::GetCVarStringFromEnum(EVideoCodec::VP9) }
```

<a id="sym-469462"></a>

## UPixelStreaming2PluginSettings::GetScalabilityModeOptions

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 1505 · function

```
TArray<FString> UPixelStreaming2PluginSettings::GetScalabilityModeOptions() const
```

AST · строки 1505–1529

```
1507 Объявляет — FProperty* Property = GetClass()->FindPropertyByName(TEXT("Codec"));
1508 Объявляет — FStrProperty* StrProperty = CastField<FStrProperty>(Property);
1509 Объявляет — FString SelectedCodec = StrProperty->GetPropertyValue_InContainer(this);
1511 Объявляет — bool bRestrictModes = SelectedCodec == TEXT("H264") || SelectedCodec == TEXT("VP8");
1513 Если (bRestrictModes)
1515   Возвращает { UE::PixelStreaming2::GetCVarStringFromEnum(EScalabilityMode::L1T1), UE::PixelStreaming2::GetCVarStringFromEnum(EScalabilityMode::L1T2), UE::PixelStreaming2::GetCVarStringFromEnum(EScalabilityMode::L1T3), }
1522 Объявляет — TArray<FString> ScalabilityModes;
1523 Цикл — for (uint32 i = 0; i <= static_cast<uint32>(EScalabilityMode::None); i++)
1525   Вызывает ScalabilityModes.Add(UE::PixelStreaming2::GetCVarStringFromEnum(static_cast<EScalabilityMode>(i)))
1528 Возвращает ScalabilityModes
```

<a id="sym-469463"></a>

## UPixelStreaming2PluginSettings::GetWebRTCCodecPreferencesOptions

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 1531 · function

```
TArray<FString> UPixelStreaming2PluginSettings::GetWebRTCCodecPreferencesOptions() const
```

AST · строки 1531–1550

```
1533 Объявляет — TSet<FString> PossibleCodecs = { UE::PixelStreaming2::GetCVarStringFromEnum(EVideoCodec::AV1), UE::PixelStreaming2::GetCVarStringFromEnum(EVideoCodec::H264), UE::PixelStreaming2::GetCVarStringFromEnum(EVideoCodec::VP9), UE::PixelStreaming2::GetCVarStringFromEnum(EVideoCodec::VP8) };
1540 Объявляет — FProperty* Property = GetClass()->FindPropertyByName(TEXT("WebRTCCodecPreferences"));
1541 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property);
1542 Объявляет — TArray<FString> CurrentCodecArray = *ArrayProperty->ContainerPtrToValuePtr<TArray<FString>>(this);
1544 Перебор — for (FString VideoCodec : CurrentCodecArray)
1546   Вызывает PossibleCodecs.Remove(VideoCodec)
1549 Возвращает PossibleCodecs.Array()
```

<a id="sym-469464"></a>

## UPixelStreaming2PluginSettings::GetDefaultStreamerTypeOptions

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2PluginSettings.cpp, строка 1552 · function

```
TArray<FString> UPixelStreaming2PluginSettings::GetDefaultStreamerTypeOptions() const
```

Возвращает результат IPixelStreaming2StreamerFactory::GetAvailableFactoryTypes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1552–1555

```
1554 Возвращает IPixelStreaming2StreamerFactory::GetAvailableFactoryTypes()
```

<a id="sym-469465"></a>

## FPixelStreaming2SettingsModule::StartupModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2SettingsModule.cpp, строка 7 · function

```
void FPixelStreaming2SettingsModule::StartupModule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-469466"></a>

## FPixelStreaming2SettingsModule::ShutdownModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2SettingsModule.cpp, строка 11 · function

```
void FPixelStreaming2SettingsModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-469467"></a>

## IMPLEMENT_MODULE

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Settings/Private/PixelStreaming2SettingsModule.cpp, строка 16 · prototype

```
IMPLEMENT_MODULE(FPixelStreaming2SettingsModule,PixelStreaming2Settings)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-469468"></a>

## EpicRtcEventListenerHandleInterface::~EpicRtcEventListenerHandleInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/common/common.h, строка 19 · prototype

```
EpicRtcEventListenerHandleInterface::~EpicRtcEventListenerHandleInterface()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469469"></a>

## EpicRtcEventListenerHandleInterface::Unsubscribe

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/common/common.h, строка 20 · prototype

```
EpicRtcBool EpicRtcEventListenerHandleInterface::Unsubscribe()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469470"></a>

## EpicRtcCommon::FourValueEnumBigEndian

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/common/common.h, строка 484 · function

```
uint32_t EpicRtcCommon::FourValueEnumBigEndian(char a,char b,char c,char d)
```

AST · строки 484–487

```
486 Возвращает static_cast<uint32_t>(d | (c << 8) | (b << 16) | (a << 24))
```

<a id="sym-469471"></a>

## EpicRtcCommon::FourValueEnumLittleEndian

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/common/common.h, строка 489 · function

```
uint32_t EpicRtcCommon::FourValueEnumLittleEndian(char a,char b,char c,char d)
```

AST · строки 489–492

```
491 Возвращает static_cast<uint32_t>(a | (b << 8) | (c << 16) | (d << 24))
```

<a id="sym-469472"></a>

## EpicRtcCommon::FourValueEnum

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/common/common.h, строка 495 · function

```
uint32_t EpicRtcCommon::FourValueEnum(char a,char b,char c,char d)
```

AST · строки 495–509

```
497 Операция — enum HlEndianness : uint32_t { HlLittleEndian = 0x00000001, HlBigEndian = 0x01000000, }
503 Если ((1 & 0xFFFFFFFF) == HlLittleEndian)
505   Возвращает FourValueEnumLittleEndian(a, b, c, d)
508 Возвращает FourValueEnumBigEndian(a, b, c, d)
```

<a id="sym-469473"></a>

## _bit_cast

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/common/defines.h, строка 53 · function

```
std::enable_if_t<sizeof (To)==sizeof (From)&& std::is_trivially_copyable_v<From> && std::is_trivially_copyable_v<To>,To> _bit_cast(const From & src)
```

AST · строки 53–62

```
55 Операция — static_assert(std::is_trivially_constructible_v<To>, "This implementation additionally requires " "destination type to be trivially constructible");
59 Объявляет — To dst;
60 Вызывает std::memcpy(&dst, &src, sizeof(To))
61 Возвращает dst
```

<a id="sym-469474"></a>

## EpicRtcLoggerInterface::Log

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/common/logging.h, строка 56 · prototype

```
void EpicRtcLoggerInterface::Log(const EpicRtcLogMessage & message)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469475"></a>

## EpicRtcLoggerInterface::EpicRtcLoggerInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/common/logging.h, строка 59 · prototype

```
EpicRtcLoggerInterface::EpicRtcLoggerInterface(const EpicRtcLoggerInterface &)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469476"></a>

## EpicRtcLoggerInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/common/logging.h, строка 60 · prototype

```
EpicRtcLoggerInterface & EpicRtcLoggerInterface::operator =(const EpicRtcLoggerInterface &)
```

Явное объявление · строки 60–60

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469477"></a>

## EpicRtcLoggerInterface::EpicRtcLoggerInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/common/logging.h, строка 64 · prototype

```
EpicRtcLoggerInterface::EpicRtcLoggerInterface()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469478"></a>

## EpicRtcLoggerInterface::~EpicRtcLoggerInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/common/logging.h, строка 65 · prototype

```
EpicRtcLoggerInterface::~EpicRtcLoggerInterface()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469479"></a>

## EpicRtcMemoryInterface::Allocate

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/common/memory.h, строка 17 · prototype

```
void * EpicRtcMemoryInterface::Allocate(uint64_t size,uint64_t alignment,const char * tag)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469480"></a>

## EpicRtcMemoryInterface::Reallocate

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/common/memory.h, строка 18 · prototype

```
void * EpicRtcMemoryInterface::Reallocate(void * pointer,uint64_t size,uint64_t alignment,const char * tag)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469481"></a>

## EpicRtcMemoryInterface::Free

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/common/memory.h, строка 19 · prototype

```
void EpicRtcMemoryInterface::Free(void * pointer)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469482"></a>

## EpicRtcMemoryInterface::~EpicRtcMemoryInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/common/memory.h, строка 20 · prototype

```
EpicRtcMemoryInterface::~EpicRtcMemoryInterface()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469483"></a>

## EpicRtcStringArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 37 · prototype

```
EpicRtcStringInterface * const * EpicRtcStringArrayInterface::Get() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469484"></a>

## EpicRtcStringArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 43 · prototype

```
EpicRtcStringInterface ** EpicRtcStringArrayInterface::Get()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469485"></a>

## EpicRtcStringArrayInterface::Size

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 49 · prototype

```
uint64_t EpicRtcStringArrayInterface::Size() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469486"></a>

## EpicRtcStringArrayInterface::EpicRtcStringArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 52 · prototype

```
EpicRtcStringArrayInterface::EpicRtcStringArrayInterface(const EpicRtcStringArrayInterface &)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469487"></a>

## EpicRtcStringArrayInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 53 · prototype

```
EpicRtcStringArrayInterface & EpicRtcStringArrayInterface::operator =(const EpicRtcStringArrayInterface &)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469488"></a>

## EpicRtcStringArrayInterface::EpicRtcStringArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 57 · prototype

```
EpicRtcStringArrayInterface::EpicRtcStringArrayInterface()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469489"></a>

## EpicRtcStringArrayInterface::~EpicRtcStringArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 58 · prototype

```
EpicRtcStringArrayInterface::~EpicRtcStringArrayInterface()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469490"></a>

## EpicRtcInt32ArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 71 · prototype

```
const int32_t * EpicRtcInt32ArrayInterface::Get() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469491"></a>

## EpicRtcInt32ArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 77 · prototype

```
int32_t * EpicRtcInt32ArrayInterface::Get()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469492"></a>

## EpicRtcInt32ArrayInterface::Size

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 83 · prototype

```
uint64_t EpicRtcInt32ArrayInterface::Size() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469493"></a>

## EpicRtcInt32ArrayInterface::EpicRtcInt32ArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 86 · prototype

```
EpicRtcInt32ArrayInterface::EpicRtcInt32ArrayInterface(const EpicRtcInt32ArrayInterface &)
```

Явное объявление · строки 86–86

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469494"></a>

## EpicRtcInt32ArrayInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 87 · prototype

```
EpicRtcInt32ArrayInterface & EpicRtcInt32ArrayInterface::operator =(const EpicRtcInt32ArrayInterface &)
```

Явное объявление · строки 87–87

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469495"></a>

## EpicRtcInt32ArrayInterface::EpicRtcInt32ArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 91 · prototype

```
EpicRtcInt32ArrayInterface::EpicRtcInt32ArrayInterface()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469496"></a>

## EpicRtcInt32ArrayInterface::~EpicRtcInt32ArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 92 · prototype

```
EpicRtcInt32ArrayInterface::~EpicRtcInt32ArrayInterface()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469497"></a>

## EpicRtcBoolArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 105 · prototype

```
const EpicRtcBool * EpicRtcBoolArrayInterface::Get() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469498"></a>

## EpicRtcBoolArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 111 · prototype

```
EpicRtcBool * EpicRtcBoolArrayInterface::Get()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469499"></a>

## EpicRtcBoolArrayInterface::Size

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 117 · prototype

```
uint64_t EpicRtcBoolArrayInterface::Size() const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469500"></a>

## EpicRtcBoolArrayInterface::EpicRtcBoolArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 120 · prototype

```
EpicRtcBoolArrayInterface::EpicRtcBoolArrayInterface(const EpicRtcBoolArrayInterface &)
```

Явное объявление · строки 120–120

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469501"></a>

## EpicRtcBoolArrayInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 121 · prototype

```
EpicRtcBoolArrayInterface & EpicRtcBoolArrayInterface::operator =(const EpicRtcBoolArrayInterface &)
```

Явное объявление · строки 121–121

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469502"></a>

## EpicRtcBoolArrayInterface::EpicRtcBoolArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 125 · prototype

```
EpicRtcBoolArrayInterface::EpicRtcBoolArrayInterface()
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469503"></a>

## EpicRtcBoolArrayInterface::~EpicRtcBoolArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 126 · prototype

```
EpicRtcBoolArrayInterface::~EpicRtcBoolArrayInterface()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469504"></a>

## EpicRtcVideoScalabilityModeArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 139 · prototype

```
const EpicRtcVideoScalabilityMode * EpicRtcVideoScalabilityModeArrayInterface::Get() const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469505"></a>

## EpicRtcVideoScalabilityModeArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 145 · prototype

```
EpicRtcVideoScalabilityMode * EpicRtcVideoScalabilityModeArrayInterface::Get()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469506"></a>

## EpicRtcVideoScalabilityModeArrayInterface::Size

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 151 · prototype

```
uint64_t EpicRtcVideoScalabilityModeArrayInterface::Size() const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469507"></a>

## EpicRtcVideoScalabilityModeArrayInterface::EpicRtcVideoScalabilityModeArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 154 · prototype

```
EpicRtcVideoScalabilityModeArrayInterface::EpicRtcVideoScalabilityModeArrayInterface(const EpicRtcVideoScalabilityModeArrayInterface &)
```

Явное объявление · строки 154–154

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469508"></a>

## EpicRtcVideoScalabilityModeArrayInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 155 · prototype

```
EpicRtcVideoScalabilityModeArrayInterface & EpicRtcVideoScalabilityModeArrayInterface::operator =(const EpicRtcVideoScalabilityModeArrayInterface &)
```

Явное объявление · строки 155–155

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469509"></a>

## EpicRtcVideoScalabilityModeArrayInterface::EpicRtcVideoScalabilityModeArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 159 · prototype

```
EpicRtcVideoScalabilityModeArrayInterface::EpicRtcVideoScalabilityModeArrayInterface()
```

Явное объявление · строки 159–159

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469510"></a>

## EpicRtcVideoScalabilityModeArrayInterface::~EpicRtcVideoScalabilityModeArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 160 · prototype

```
EpicRtcVideoScalabilityModeArrayInterface::~EpicRtcVideoScalabilityModeArrayInterface()
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469511"></a>

## EpicRtcVideoResolutionBitrateLimitsArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 173 · prototype

```
const EpicRtcVideoResolutionBitrateLimits * EpicRtcVideoResolutionBitrateLimitsArrayInterface::Get() const
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469512"></a>

## EpicRtcVideoResolutionBitrateLimitsArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 179 · prototype

```
EpicRtcVideoResolutionBitrateLimits * EpicRtcVideoResolutionBitrateLimitsArrayInterface::Get()
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469513"></a>

## EpicRtcVideoResolutionBitrateLimitsArrayInterface::Size

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 185 · prototype

```
uint64_t EpicRtcVideoResolutionBitrateLimitsArrayInterface::Size() const
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469514"></a>

## EpicRtcVideoResolutionBitrateLimitsArrayInterface::EpicRtcVideoResolutionBitrateLimitsArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 188 · prototype

```
EpicRtcVideoResolutionBitrateLimitsArrayInterface::EpicRtcVideoResolutionBitrateLimitsArrayInterface(const EpicRtcVideoResolutionBitrateLimitsArrayInterface &)
```

Явное объявление · строки 188–188

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469515"></a>

## EpicRtcVideoResolutionBitrateLimitsArrayInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 189 · prototype

```
EpicRtcVideoResolutionBitrateLimitsArrayInterface & EpicRtcVideoResolutionBitrateLimitsArrayInterface::operator =(const EpicRtcVideoResolutionBitrateLimitsArrayInterface &)
```

Явное объявление · строки 189–189

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469516"></a>

## EpicRtcVideoResolutionBitrateLimitsArrayInterface::EpicRtcVideoResolutionBitrateLimitsArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 193 · prototype

```
EpicRtcVideoResolutionBitrateLimitsArrayInterface::EpicRtcVideoResolutionBitrateLimitsArrayInterface()
```

Явное объявление · строки 193–193

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469517"></a>

## EpicRtcVideoResolutionBitrateLimitsArrayInterface::~EpicRtcVideoResolutionBitrateLimitsArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 194 · prototype

```
EpicRtcVideoResolutionBitrateLimitsArrayInterface::~EpicRtcVideoResolutionBitrateLimitsArrayInterface()
```

Явное объявление · строки 194–194

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469518"></a>

## EpicRtcPixelFormatArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 207 · prototype

```
const EpicRtcPixelFormat * EpicRtcPixelFormatArrayInterface::Get() const
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469519"></a>

## EpicRtcPixelFormatArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 213 · prototype

```
EpicRtcPixelFormat * EpicRtcPixelFormatArrayInterface::Get()
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469520"></a>

## EpicRtcPixelFormatArrayInterface::Size

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 219 · prototype

```
uint64_t EpicRtcPixelFormatArrayInterface::Size() const
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469521"></a>

## EpicRtcPixelFormatArrayInterface::EpicRtcPixelFormatArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 222 · prototype

```
EpicRtcPixelFormatArrayInterface::EpicRtcPixelFormatArrayInterface(const EpicRtcPixelFormatArrayInterface &)
```

Явное объявление · строки 222–222

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469522"></a>

## EpicRtcPixelFormatArrayInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 223 · prototype

```
EpicRtcPixelFormatArrayInterface & EpicRtcPixelFormatArrayInterface::operator =(const EpicRtcPixelFormatArrayInterface &)
```

Явное объявление · строки 223–223

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469523"></a>

## EpicRtcPixelFormatArrayInterface::EpicRtcPixelFormatArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 227 · prototype

```
EpicRtcPixelFormatArrayInterface::EpicRtcPixelFormatArrayInterface()
```

Явное объявление · строки 227–227

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469524"></a>

## EpicRtcPixelFormatArrayInterface::~EpicRtcPixelFormatArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 228 · prototype

```
EpicRtcPixelFormatArrayInterface::~EpicRtcPixelFormatArrayInterface()
```

Явное объявление · строки 228–228

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469525"></a>

## EpicRtcVideoCodecInfoArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 241 · prototype

```
EpicRtcVideoCodecInfoInterface * const * EpicRtcVideoCodecInfoArrayInterface::Get() const
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469526"></a>

## EpicRtcVideoCodecInfoArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 247 · prototype

```
EpicRtcVideoCodecInfoInterface ** EpicRtcVideoCodecInfoArrayInterface::Get()
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469527"></a>

## EpicRtcVideoCodecInfoArrayInterface::Size

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 253 · prototype

```
uint64_t EpicRtcVideoCodecInfoArrayInterface::Size() const
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469528"></a>

## EpicRtcVideoCodecInfoArrayInterface::EpicRtcVideoCodecInfoArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 256 · prototype

```
EpicRtcVideoCodecInfoArrayInterface::EpicRtcVideoCodecInfoArrayInterface(const EpicRtcVideoCodecInfoArrayInterface &)
```

Явное объявление · строки 256–256

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469529"></a>

## EpicRtcVideoCodecInfoArrayInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 257 · prototype

```
EpicRtcVideoCodecInfoArrayInterface & EpicRtcVideoCodecInfoArrayInterface::operator =(const EpicRtcVideoCodecInfoArrayInterface &)
```

Явное объявление · строки 257–257

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469530"></a>

## EpicRtcVideoCodecInfoArrayInterface::EpicRtcVideoCodecInfoArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 261 · prototype

```
EpicRtcVideoCodecInfoArrayInterface::EpicRtcVideoCodecInfoArrayInterface()
```

Явное объявление · строки 261–261

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469531"></a>

## EpicRtcVideoCodecInfoArrayInterface::~EpicRtcVideoCodecInfoArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 262 · prototype

```
EpicRtcVideoCodecInfoArrayInterface::~EpicRtcVideoCodecInfoArrayInterface()
```

Явное объявление · строки 262–262

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469532"></a>

## EpicRtcParameterPairArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 272 · prototype

```
EpicRtcParameterPairInterface * const * EpicRtcParameterPairArrayInterface::Get() const
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469533"></a>

## EpicRtcParameterPairArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 278 · prototype

```
EpicRtcParameterPairInterface ** EpicRtcParameterPairArrayInterface::Get()
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469534"></a>

## EpicRtcParameterPairArrayInterface::Size

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 284 · prototype

```
uint64_t EpicRtcParameterPairArrayInterface::Size() const
```

Явное объявление · строки 284–284

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469535"></a>

## EpicRtcParameterPairArrayInterface::EpicRtcParameterPairArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 287 · prototype

```
EpicRtcParameterPairArrayInterface::EpicRtcParameterPairArrayInterface(const EpicRtcParameterPairArrayInterface &)
```

Явное объявление · строки 287–287

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469536"></a>

## EpicRtcParameterPairArrayInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 288 · prototype

```
EpicRtcParameterPairArrayInterface & EpicRtcParameterPairArrayInterface::operator =(const EpicRtcParameterPairArrayInterface &)
```

Явное объявление · строки 288–288

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469537"></a>

## EpicRtcParameterPairArrayInterface::EpicRtcParameterPairArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 292 · prototype

```
EpicRtcParameterPairArrayInterface::EpicRtcParameterPairArrayInterface()
```

Явное объявление · строки 292–292

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469538"></a>

## EpicRtcParameterPairArrayInterface::~EpicRtcParameterPairArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 293 · prototype

```
EpicRtcParameterPairArrayInterface::~EpicRtcParameterPairArrayInterface()
```

Явное объявление · строки 293–293

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469539"></a>

## EpicRtcAudioCodecInfoArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 306 · prototype

```
const EpicRtcAudioCodecInfo * EpicRtcAudioCodecInfoArrayInterface::Get() const
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469540"></a>

## EpicRtcAudioCodecInfoArrayInterface::Size

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 312 · prototype

```
uint64_t EpicRtcAudioCodecInfoArrayInterface::Size() const
```

Явное объявление · строки 312–312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469541"></a>

## EpicRtcVideoFrameTypeArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 324 · prototype

```
const EpicRtcVideoFrameType * EpicRtcVideoFrameTypeArrayInterface::Get() const
```

Явное объявление · строки 324–324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469542"></a>

## EpicRtcVideoFrameTypeArrayInterface::Size

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 330 · prototype

```
uint64_t EpicRtcVideoFrameTypeArrayInterface::Size() const
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469543"></a>

## EpicRtcVideoFrameTypeArrayInterface::EpicRtcVideoFrameTypeArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 333 · prototype

```
EpicRtcVideoFrameTypeArrayInterface::EpicRtcVideoFrameTypeArrayInterface(const EpicRtcVideoFrameTypeArrayInterface &)
```

Явное объявление · строки 333–333

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469544"></a>

## EpicRtcVideoFrameTypeArrayInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 334 · prototype

```
EpicRtcVideoFrameTypeArrayInterface & EpicRtcVideoFrameTypeArrayInterface::operator =(const EpicRtcVideoFrameTypeArrayInterface &)
```

Явное объявление · строки 334–334

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469545"></a>

## EpicRtcVideoFrameTypeArrayInterface::EpicRtcVideoFrameTypeArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 338 · prototype

```
EpicRtcVideoFrameTypeArrayInterface::EpicRtcVideoFrameTypeArrayInterface()
```

Явное объявление · строки 338–338

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469546"></a>

## EpicRtcVideoFrameTypeArrayInterface::~EpicRtcVideoFrameTypeArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 339 · prototype

```
EpicRtcVideoFrameTypeArrayInterface::~EpicRtcVideoFrameTypeArrayInterface()
```

Явное объявление · строки 339–339

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469547"></a>

## EpicRtcSpatialLayerArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 352 · prototype

```
const EpicRtcSpatialLayer * EpicRtcSpatialLayerArrayInterface::Get() const
```

Явное объявление · строки 352–352

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469548"></a>

## EpicRtcSpatialLayerArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 358 · prototype

```
EpicRtcSpatialLayer * EpicRtcSpatialLayerArrayInterface::Get()
```

Явное объявление · строки 358–358

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469549"></a>

## EpicRtcSpatialLayerArrayInterface::Size

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 364 · prototype

```
uint64_t EpicRtcSpatialLayerArrayInterface::Size() const
```

Явное объявление · строки 364–364

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469550"></a>

## EpicRtcSpatialLayerArrayInterface::EpicRtcSpatialLayerArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 367 · prototype

```
EpicRtcSpatialLayerArrayInterface::EpicRtcSpatialLayerArrayInterface(const EpicRtcSpatialLayerArrayInterface &)
```

Явное объявление · строки 367–367

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469551"></a>

## EpicRtcSpatialLayerArrayInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 368 · prototype

```
EpicRtcSpatialLayerArrayInterface & EpicRtcSpatialLayerArrayInterface::operator =(const EpicRtcSpatialLayerArrayInterface &)
```

Явное объявление · строки 368–368

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469552"></a>

## EpicRtcSpatialLayerArrayInterface::EpicRtcSpatialLayerArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 372 · prototype

```
EpicRtcSpatialLayerArrayInterface::EpicRtcSpatialLayerArrayInterface()
```

Явное объявление · строки 372–372

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469553"></a>

## EpicRtcSpatialLayerArrayInterface::~EpicRtcSpatialLayerArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 373 · prototype

```
EpicRtcSpatialLayerArrayInterface::~EpicRtcSpatialLayerArrayInterface()
```

Явное объявление · строки 373–373

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469554"></a>

## EpicRtcDecodeTargetIndicationArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 386 · prototype

```
const EpicRtcDecodeTargetIndication * EpicRtcDecodeTargetIndicationArrayInterface::Get() const
```

Явное объявление · строки 386–386

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469555"></a>

## EpicRtcDecodeTargetIndicationArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 392 · prototype

```
EpicRtcDecodeTargetIndication * EpicRtcDecodeTargetIndicationArrayInterface::Get()
```

Явное объявление · строки 392–392

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469556"></a>

## EpicRtcDecodeTargetIndicationArrayInterface::Size

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 398 · prototype

```
uint64_t EpicRtcDecodeTargetIndicationArrayInterface::Size() const
```

Явное объявление · строки 398–398

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469557"></a>

## EpicRtcDecodeTargetIndicationArrayInterface::EpicRtcDecodeTargetIndicationArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 401 · prototype

```
EpicRtcDecodeTargetIndicationArrayInterface::EpicRtcDecodeTargetIndicationArrayInterface(const EpicRtcDecodeTargetIndicationArrayInterface &)
```

Явное объявление · строки 401–401

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469558"></a>

## EpicRtcDecodeTargetIndicationArrayInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 402 · prototype

```
EpicRtcDecodeTargetIndicationArrayInterface & EpicRtcDecodeTargetIndicationArrayInterface::operator =(const EpicRtcDecodeTargetIndicationArrayInterface &)
```

Явное объявление · строки 402–402

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469559"></a>

## EpicRtcDecodeTargetIndicationArrayInterface::EpicRtcDecodeTargetIndicationArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 406 · prototype

```
EpicRtcDecodeTargetIndicationArrayInterface::EpicRtcDecodeTargetIndicationArrayInterface()
```

Явное объявление · строки 406–406

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469560"></a>

## EpicRtcDecodeTargetIndicationArrayInterface::~EpicRtcDecodeTargetIndicationArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 407 · prototype

```
EpicRtcDecodeTargetIndicationArrayInterface::~EpicRtcDecodeTargetIndicationArrayInterface()
```

Явное объявление · строки 407–407

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469561"></a>

## EpicRtcCodecBufferUsageArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 420 · prototype

```
const EpicRtcCodecBufferUsage * EpicRtcCodecBufferUsageArrayInterface::Get() const
```

Явное объявление · строки 420–420

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469562"></a>

## EpicRtcCodecBufferUsageArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 426 · prototype

```
EpicRtcCodecBufferUsage * EpicRtcCodecBufferUsageArrayInterface::Get()
```

Явное объявление · строки 426–426

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469563"></a>

## EpicRtcCodecBufferUsageArrayInterface::Size

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 432 · prototype

```
uint64_t EpicRtcCodecBufferUsageArrayInterface::Size() const
```

Явное объявление · строки 432–432

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469564"></a>

## EpicRtcCodecBufferUsageArrayInterface::EpicRtcCodecBufferUsageArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 435 · prototype

```
EpicRtcCodecBufferUsageArrayInterface::EpicRtcCodecBufferUsageArrayInterface(const EpicRtcCodecBufferUsageArrayInterface &)
```

Явное объявление · строки 435–435

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469565"></a>

## EpicRtcCodecBufferUsageArrayInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 436 · prototype

```
EpicRtcCodecBufferUsageArrayInterface & EpicRtcCodecBufferUsageArrayInterface::operator =(const EpicRtcCodecBufferUsageArrayInterface &)
```

Явное объявление · строки 436–436

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469566"></a>

## EpicRtcCodecBufferUsageArrayInterface::EpicRtcCodecBufferUsageArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 440 · prototype

```
EpicRtcCodecBufferUsageArrayInterface::EpicRtcCodecBufferUsageArrayInterface()
```

Явное объявление · строки 440–440

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469567"></a>

## EpicRtcCodecBufferUsageArrayInterface::~EpicRtcCodecBufferUsageArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 441 · prototype

```
EpicRtcCodecBufferUsageArrayInterface::~EpicRtcCodecBufferUsageArrayInterface()
```

Явное объявление · строки 441–441

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469568"></a>

## EpicRtcVideoResolutionArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 454 · prototype

```
const EpicRtcVideoResolution * EpicRtcVideoResolutionArrayInterface::Get() const
```

Явное объявление · строки 454–454

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469569"></a>

## EpicRtcVideoResolutionArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 460 · prototype

```
EpicRtcVideoResolution * EpicRtcVideoResolutionArrayInterface::Get()
```

Явное объявление · строки 460–460

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469570"></a>

## EpicRtcVideoResolutionArrayInterface::Size

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 466 · prototype

```
uint64_t EpicRtcVideoResolutionArrayInterface::Size() const
```

Явное объявление · строки 466–466

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469571"></a>

## EpicRtcVideoResolutionArrayInterface::EpicRtcVideoResolutionArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 469 · prototype

```
EpicRtcVideoResolutionArrayInterface::EpicRtcVideoResolutionArrayInterface(const EpicRtcVideoResolutionArrayInterface &)
```

Явное объявление · строки 469–469

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469572"></a>

## EpicRtcVideoResolutionArrayInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 470 · prototype

```
EpicRtcVideoResolutionArrayInterface & EpicRtcVideoResolutionArrayInterface::operator =(const EpicRtcVideoResolutionArrayInterface &)
```

Явное объявление · строки 470–470

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469573"></a>

## EpicRtcVideoResolutionArrayInterface::EpicRtcVideoResolutionArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 474 · prototype

```
EpicRtcVideoResolutionArrayInterface::EpicRtcVideoResolutionArrayInterface()
```

Явное объявление · строки 474–474

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469574"></a>

## EpicRtcVideoResolutionArrayInterface::~EpicRtcVideoResolutionArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 475 · prototype

```
EpicRtcVideoResolutionArrayInterface::~EpicRtcVideoResolutionArrayInterface()
```

Явное объявление · строки 475–475

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469575"></a>

## EpicRtcGenericFrameInfoArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 488 · prototype

```
EpicRtcGenericFrameInfoInterface * const * EpicRtcGenericFrameInfoArrayInterface::Get() const
```

Явное объявление · строки 488–488

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469576"></a>

## EpicRtcGenericFrameInfoArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 494 · prototype

```
EpicRtcGenericFrameInfoInterface ** EpicRtcGenericFrameInfoArrayInterface::Get()
```

Явное объявление · строки 494–494

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469577"></a>

## EpicRtcGenericFrameInfoArrayInterface::Size

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 499 · prototype

```
uint64_t EpicRtcGenericFrameInfoArrayInterface::Size() const
```

Явное объявление · строки 499–499

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469578"></a>

## EpicRtcGenericFrameInfoArrayInterface::EpicRtcGenericFrameInfoArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 502 · prototype

```
EpicRtcGenericFrameInfoArrayInterface::EpicRtcGenericFrameInfoArrayInterface(const EpicRtcGenericFrameInfoArrayInterface &)
```

Явное объявление · строки 502–502

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469579"></a>

## EpicRtcGenericFrameInfoArrayInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 503 · prototype

```
EpicRtcGenericFrameInfoArrayInterface & EpicRtcGenericFrameInfoArrayInterface::operator =(const EpicRtcGenericFrameInfoArrayInterface &)
```

Явное объявление · строки 503–503

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469580"></a>

## EpicRtcGenericFrameInfoArrayInterface::EpicRtcGenericFrameInfoArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 507 · prototype

```
EpicRtcGenericFrameInfoArrayInterface::EpicRtcGenericFrameInfoArrayInterface()
```

Явное объявление · строки 507–507

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469581"></a>

## EpicRtcGenericFrameInfoArrayInterface::~EpicRtcGenericFrameInfoArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 508 · prototype

```
EpicRtcGenericFrameInfoArrayInterface::~EpicRtcGenericFrameInfoArrayInterface()
```

Явное объявление · строки 508–508

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469582"></a>

## EpicRtcSignallingJoinOptionsArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 521 · prototype

```
const EpicRtcSignallingJoinOptions * EpicRtcSignallingJoinOptionsArrayInterface::Get() const
```

Явное объявление · строки 521–521

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469583"></a>

## EpicRtcSignallingJoinOptionsArrayInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 527 · prototype

```
EpicRtcSignallingJoinOptions * EpicRtcSignallingJoinOptionsArrayInterface::Get()
```

Явное объявление · строки 527–527

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469584"></a>

## EpicRtcSignallingJoinOptionsArrayInterface::Size

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 533 · prototype

```
uint64_t EpicRtcSignallingJoinOptionsArrayInterface::Size() const
```

Явное объявление · строки 533–533

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469585"></a>

## EpicRtcSignallingJoinOptionsArrayInterface::EpicRtcSignallingJoinOptionsArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 536 · prototype

```
EpicRtcSignallingJoinOptionsArrayInterface::EpicRtcSignallingJoinOptionsArrayInterface(const EpicRtcSignallingJoinOptionsArrayInterface &)
```

Явное объявление · строки 536–536

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469586"></a>

## EpicRtcSignallingJoinOptionsArrayInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 537 · prototype

```
EpicRtcSignallingJoinOptionsArrayInterface & EpicRtcSignallingJoinOptionsArrayInterface::operator =(const EpicRtcSignallingJoinOptionsArrayInterface &)
```

Явное объявление · строки 537–537

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469587"></a>

## EpicRtcSignallingJoinOptionsArrayInterface::EpicRtcSignallingJoinOptionsArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 541 · prototype

```
EpicRtcSignallingJoinOptionsArrayInterface::EpicRtcSignallingJoinOptionsArrayInterface()
```

Явное объявление · строки 541–541

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469588"></a>

## EpicRtcSignallingJoinOptionsArrayInterface::~EpicRtcSignallingJoinOptionsArrayInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_array.h, строка 542 · prototype

```
EpicRtcSignallingJoinOptionsArrayInterface::~EpicRtcSignallingJoinOptionsArrayInterface()
```

Явное объявление · строки 542–542

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469589"></a>

## EpicRtcStringInterface::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_string.h, строка 22 · prototype

```
const char * EpicRtcStringInterface::Get() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469590"></a>

## EpicRtcStringInterface::Length

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_string.h, строка 28 · prototype

```
uint64_t EpicRtcStringInterface::Length() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469591"></a>

## EpicRtcStringInterface::EpicRtcStringInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_string.h, строка 31 · prototype

```
EpicRtcStringInterface::EpicRtcStringInterface(const EpicRtcStringInterface &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469592"></a>

## EpicRtcStringInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_string.h, строка 32 · prototype

```
EpicRtcStringInterface & EpicRtcStringInterface::operator =(const EpicRtcStringInterface &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469593"></a>

## EpicRtcStringInterface::EpicRtcStringInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_string.h, строка 36 · prototype

```
EpicRtcStringInterface::EpicRtcStringInterface()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469594"></a>

## EpicRtcStringInterface::~EpicRtcStringInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_string.h, строка 37 · prototype

```
EpicRtcStringInterface::~EpicRtcStringInterface()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469595"></a>

## EpicRtcParameterPairInterface::GetKey

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_string.h, строка 50 · prototype

```
EpicRtcStringInterface * EpicRtcParameterPairInterface::GetKey()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469596"></a>

## EpicRtcParameterPairInterface::GetValue

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_string.h, строка 56 · prototype

```
EpicRtcStringInterface * EpicRtcParameterPairInterface::GetValue()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469597"></a>

## EpicRtcParameterPairInterface::EpicRtcParameterPairInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_string.h, строка 59 · prototype

```
EpicRtcParameterPairInterface::EpicRtcParameterPairInterface(const EpicRtcParameterPairInterface &)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469598"></a>

## EpicRtcParameterPairInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_string.h, строка 60 · prototype

```
EpicRtcParameterPairInterface & EpicRtcParameterPairInterface::operator =(const EpicRtcParameterPairInterface &)
```

Явное объявление · строки 60–60

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469599"></a>

## EpicRtcParameterPairInterface::EpicRtcParameterPairInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_string.h, строка 64 · prototype

```
EpicRtcParameterPairInterface::EpicRtcParameterPairInterface()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469600"></a>

## EpicRtcParameterPairInterface::~EpicRtcParameterPairInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/containers/epic_rtc_string.h, строка 65 · prototype

```
EpicRtcParameterPairInterface::~EpicRtcParameterPairInterface()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469601"></a>

## operator ==

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_codec_info.h, строка 74 · function

```
EpicRtcBool operator ==(const EpicRtcAudioCodecInfo & lhs,const EpicRtcAudioCodecInfo & rhs)
```

AST · строки 74–77

```
76 Возвращает lhs._codec == rhs._codec && lhs._audioFormat == rhs._audioFormat /* && LHS.bAllowComfortNoise == RHS.bAllowComfortNoise && LHS.bSupportsNetworkAdaption == RHS.bSupportsNetworkAdaption */
```

<a id="sym-469602"></a>

## EpicRtcAudioDecoderInterface::GetName

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_decoder.h, строка 23 · prototype

```
EpicRtcStringView EpicRtcAudioDecoderInterface::GetName() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469603"></a>

## EpicRtcAudioDecoderInterface::GetConfig

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_decoder.h, строка 28 · prototype

```
EpicRtcAudioDecoderConfig EpicRtcAudioDecoderInterface::GetConfig() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469604"></a>

## EpicRtcAudioDecoderInterface::SetConfig

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_decoder.h, строка 34 · prototype

```
EpicRtcMediaResult EpicRtcAudioDecoderInterface::SetConfig(const EpicRtcAudioDecoderConfig & inAudioDecoderConfig)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469605"></a>

## EpicRtcAudioDecoderInterface::Decode

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_decoder.h, строка 40 · prototype

```
EpicRtcAudioFrame EpicRtcAudioDecoderInterface::Decode(EpicRtcEncodedAudioFrame & inEncodedAudioFrame)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469606"></a>

## EpicRtcAudioDecoderInterface::Reset

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_decoder.h, строка 45 · prototype

```
void EpicRtcAudioDecoderInterface::Reset()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469607"></a>

## EpicRtcAudioDecoderInterface::IsInbuilt

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_decoder.h, строка 50 · function

```
EpicRtcBool EpicRtcAudioDecoderInterface::IsInbuilt() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-469608"></a>

## EpicRtcAudioDecoderInitializerInterface::CreateDecoder

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_decoder.h, строка 59 · prototype

```
EpicRtcErrorCode EpicRtcAudioDecoderInitializerInterface::CreateDecoder(const EpicRtcAudioCodecInfo & codecInfo,EpicRtcAudioDecoderInterface ** outDecoder)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469609"></a>

## EpicRtcAudioDecoderInitializerInterface::GetSupportedCodecs

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_decoder.h, строка 60 · prototype

```
EpicRtcAudioCodecInfoArrayInterface * EpicRtcAudioDecoderInitializerInterface::GetSupportedCodecs()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469610"></a>

## EpicRtcAudioEncoderInterface::GetName

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_encoder.h, строка 23 · prototype

```
EpicRtcStringView EpicRtcAudioEncoderInterface::GetName() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469611"></a>

## EpicRtcAudioEncoderInterface::GetAudioEncoderConfig

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_encoder.h, строка 28 · prototype

```
const EpicRtcAudioEncoderConfig & EpicRtcAudioEncoderInterface::GetAudioEncoderConfig() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469612"></a>

## EpicRtcAudioEncoderInterface::SetAudioEncoderConfig

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_encoder.h, строка 34 · prototype

```
EpicRtcMediaResult EpicRtcAudioEncoderInterface::SetAudioEncoderConfig(const EpicRtcAudioEncoderConfig & inAudioDecoderConfig)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469613"></a>

## EpicRtcAudioEncoderInterface::Encode

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_encoder.h, строка 40 · prototype

```
EpicRtcEncodedAudioFrame EpicRtcAudioEncoderInterface::Encode(EpicRtcAudioFrame & inAudioFrame)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469614"></a>

## EpicRtcAudioEncoderInterface::Reset

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_encoder.h, строка 45 · prototype

```
void EpicRtcAudioEncoderInterface::Reset()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469615"></a>

## EpicRtcAudioEncoderInitializerInterface::CreateEncoder

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_encoder.h, строка 54 · prototype

```
EpicRtcErrorCode EpicRtcAudioEncoderInitializerInterface::CreateEncoder(const EpicRtcAudioCodecInfo & codecInfo,int32_t payLoad,EpicRtcAudioEncoderInterface ** outEncoder)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469616"></a>

## EpicRtcAudioEncoderInitializerInterface::GetSupportedCodecs

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_encoder.h, строка 55 · prototype

```
EpicRtcAudioCodecInfoArrayInterface * EpicRtcAudioEncoderInitializerInterface::GetSupportedCodecs()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469617"></a>

## EpicRtcAudioEncoderInitializerInterface::QueryAudioEncoder

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_encoder.h, строка 56 · prototype

```
EpicRtcMediaResult EpicRtcAudioEncoderInitializerInterface::QueryAudioEncoder(const EpicRtcAudioCodecInfo & codecInfo,EpicRtcAudioCodecInfo & outCodecInfo)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469618"></a>

## operator ==

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_format.h, строка 34 · function

```
EpicRtcBool operator ==(const EpicRtcAudioFormat & lhs,const EpicRtcAudioFormat & rhs)
```

AST · строки 34–37

```
36 Возвращает lhs._sampleRate == rhs._sampleRate && lhs._numChannels == rhs._numChannels
```

<a id="sym-469619"></a>

## EpicRtcAudioTrackInterface::GetId

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_track.h, строка 24 · prototype

```
EpicRtcStringView EpicRtcAudioTrackInterface::GetId()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469620"></a>

## EpicRtcAudioTrackInterface::Mute

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_track.h, строка 30 · prototype

```
void EpicRtcAudioTrackInterface::Mute(EpicRtcBool inMuted)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469621"></a>

## EpicRtcAudioTrackInterface::Stop

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_track.h, строка 35 · prototype

```
void EpicRtcAudioTrackInterface::Stop()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469622"></a>

## EpicRtcAudioTrackInterface::Subscribe

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_track.h, строка 40 · prototype

```
void EpicRtcAudioTrackInterface::Subscribe()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469623"></a>

## EpicRtcAudioTrackInterface::Unsubscribe

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_track.h, строка 45 · prototype

```
void EpicRtcAudioTrackInterface::Unsubscribe()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469624"></a>

## EpicRtcAudioTrackInterface::PushFrame

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_track.h, строка 52 · prototype

```
EpicRtcBool EpicRtcAudioTrackInterface::PushFrame(const EpicRtcAudioFrame & inFrame)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469625"></a>

## EpicRtcAudioTrackInterface::IsRemote

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_track.h, строка 58 · prototype

```
EpicRtcBool EpicRtcAudioTrackInterface::IsRemote()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469626"></a>

## EpicRtcAudioTrackInterface::GetState

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_track.h, строка 64 · prototype

```
EpicRtcTrackState EpicRtcAudioTrackInterface::GetState()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469627"></a>

## EpicRtcAudioTrackInterface::GetSubscriptionState

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_track.h, строка 70 · prototype

```
EpicRtcTrackSubscriptionState EpicRtcAudioTrackInterface::GetSubscriptionState()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469628"></a>

## EpicRtcAudioTrackInterface::EpicRtcAudioTrackInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_track.h, строка 73 · prototype

```
EpicRtcAudioTrackInterface::EpicRtcAudioTrackInterface(const EpicRtcAudioTrackInterface &)
```

Явное объявление · строки 73–73

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469629"></a>

## EpicRtcAudioTrackInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_track.h, строка 74 · prototype

```
EpicRtcAudioTrackInterface & EpicRtcAudioTrackInterface::operator =(const EpicRtcAudioTrackInterface &)
```

Явное объявление · строки 74–74

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469630"></a>

## EpicRtcAudioTrackInterface::EpicRtcAudioTrackInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_track.h, строка 78 · prototype

```
EpicRtcAudioTrackInterface::EpicRtcAudioTrackInterface()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469631"></a>

## EpicRtcAudioTrackInterface::~EpicRtcAudioTrackInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_track.h, строка 79 · prototype

```
EpicRtcAudioTrackInterface::~EpicRtcAudioTrackInterface()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469632"></a>

## EpicRtcAudioTrackObserverInterface::OnAudioTrackMuted

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_track_observer.h, строка 17 · prototype

```
void EpicRtcAudioTrackObserverInterface::OnAudioTrackMuted(EpicRtcAudioTrackInterface *,EpicRtcBool mute)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469633"></a>

## EpicRtcAudioTrackObserverInterface::OnAudioTrackFrame

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_track_observer.h, строка 18 · prototype

```
void EpicRtcAudioTrackObserverInterface::OnAudioTrackFrame(EpicRtcAudioTrackInterface *,const EpicRtcAudioFrame &)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469634"></a>

## EpicRtcAudioTrackObserverInterface::OnAudioTrackState

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_track_observer.h, строка 19 · prototype

```
void EpicRtcAudioTrackObserverInterface::OnAudioTrackState(EpicRtcAudioTrackInterface *,const EpicRtcTrackState)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469635"></a>

## EpicRtcAudioTrackObserverFactoryInterface::CreateAudioTrackObserver

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/audio/audio_track_observer.h, строка 25 · prototype

```
EpicRtcErrorCode EpicRtcAudioTrackObserverFactoryInterface::CreateAudioTrackObserver(const EpicRtcStringView participantId,const EpicRtcStringView audioTrackId,EpicRtcAudioTrackObserverInterface ** outAudioTrackObserver)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469636"></a>

## operator |

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/callstack_api.h, строка 37 · function

```
EpicRtcScopeFlag operator |(EpicRtcScopeFlag a,EpicRtcScopeFlag b)
```

AST · строки 37–37

```
37 Возвращает static_cast<EpicRtcScopeFlag>(static_cast<int>(a) | static_cast<int>(b))
```

<a id="sym-469637"></a>

## operator ~

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/callstack_api.h, строка 38 · function

```
EpicRtcScopeFlag operator ~(EpicRtcScopeFlag a)
```

AST · строки 38–38

```
38 Возвращает static_cast<EpicRtcScopeFlag>(~static_cast<int>(a))
```

<a id="sym-469638"></a>

## operator |

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/callstack_api.h, строка 39 · function

```
EpicRtcTagFlag operator |(EpicRtcTagFlag a,EpicRtcTagFlag b)
```

AST · строки 39–39

```
39 Возвращает static_cast<EpicRtcTagFlag>(static_cast<int>(a) | static_cast<int>(b))
```

<a id="sym-469639"></a>

## operator ~

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/callstack_api.h, строка 40 · function

```
EpicRtcTagFlag operator ~(EpicRtcTagFlag a)
```

AST · строки 40–40

```
40 Возвращает static_cast<EpicRtcTagFlag>(~static_cast<int>(a))
```

<a id="sym-469640"></a>

## operator |

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/callstack_api.h, строка 41 · function

```
EpicRtcCallstackType operator |(EpicRtcCallstackType a,EpicRtcCallstackType b)
```

AST · строки 41–41

```
41 Возвращает static_cast<EpicRtcCallstackType>(static_cast<int>(a) | static_cast<int>(b))
```

<a id="sym-469641"></a>

## operator &

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/callstack_api.h, строка 42 · function

```
int operator &(EpicRtcScopeFlag a,EpicRtcScopeFlag b)
```

AST · строки 42–42

```
42 Возвращает static_cast<int>(a) & static_cast<int>(b)
```

<a id="sym-469642"></a>

## operator &

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/callstack_api.h, строка 43 · function

```
int operator &(EpicRtcCallstackType a,EpicRtcCallstackType b)
```

AST · строки 43–43

```
43 Возвращает static_cast<int>(a) & static_cast<int>(b)
```

<a id="sym-469643"></a>

## operator &

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/callstack_api.h, строка 44 · function

```
int operator &(EpicRtcTagFlag a,EpicRtcTagFlag b)
```

AST · строки 44–44

```
44 Возвращает static_cast<int>(a) & static_cast<int>(b)
```

<a id="sym-469644"></a>

## EpicRtcCallstackInterface::~EpicRtcCallstackInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/callstack_api.h, строка 62 · prototype

```
EpicRtcCallstackInterface::~EpicRtcCallstackInterface()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469645"></a>

## EpicRtcCallstackInterface::SupportsEntryExit

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/callstack_api.h, строка 65 · prototype

```
EpicRtcCallstackType EpicRtcCallstackInterface::SupportsEntryExit() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469646"></a>

## EpicRtcCallstackInterface::OnEntry

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/callstack_api.h, строка 68 · prototype

```
void EpicRtcCallstackInterface::OnEntry(const char * scopeName,EpicRtcCallstackType type,void * volatile * localStatic,uint8_t localStackStorage[LOCALSTACK_BYTES])
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469647"></a>

## EpicRtcCallstackInterface::OnExit

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/callstack_api.h, строка 71 · prototype

```
void EpicRtcCallstackInterface::OnExit(EpicRtcCallstackType type,uint8_t localStackStorage[LOCALSTACK_BYTES])
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469648"></a>

## EpicRtcCallstack::IsEnabled

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/callstack_api.h, строка 88 · prototype

```
bool EpicRtcCallstack::IsEnabled()
```

Комментарий исходника

```
Return true if callstack macros are enabled within EpicRtc
```

<a id="sym-469649"></a>

## EpicRtcCallstack::SetInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/callstack_api.h, строка 91 · prototype

```
void EpicRtcCallstack::SetInterface(EpicRtcCallstackInterface * callstackInterface)
```

Комментарий исходника

```
Assign the callstack interface to relay callstack entry/exit's
```

<a id="sym-469650"></a>

## EpicRtcCallstack::GetScopeInfo

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/callstack_api.h, строка 94 · prototype

```
void EpicRtcCallstack::GetScopeInfo(ScopeInfo * scopeInfo)
```

Комментарий исходника

```
Get info about current scope for reporting, tagInfo will be non-null if scope has a tag
```

<a id="sym-469651"></a>

## EpicRtcCallstack::GetTag

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/callstack_api.h, строка 97 · prototype

```
const char * EpicRtcCallstack::GetTag(const char * noTagValue=nullptr)
```

Комментарий исходника

```
Get the current tag for memory tracking, returning inNoTagValue if no tag found
```

<a id="sym-469652"></a>

## EpicRtcCallstack::GetTagInfo

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/callstack_api.h, строка 100 · prototype

```
const EpicRtcTagInfo * EpicRtcCallstack::GetTagInfo(const char * tagName)
```

Комментарий исходника

```
Get the taginfo for a given tag name
```

<a id="sym-469653"></a>

## EpicRtcCallstack::GetTagInfoHead

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/callstack_api.h, строка 103 · prototype

```
const EpicRtcTagInfo * EpicRtcCallstack::GetTagInfoHead()
```

Комментарий исходника

```
Get the head of the taginfo list
```

<a id="sym-469654"></a>

## EpicRtcCallstack::GetCpuProfileInfo

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/callstack_api.h, строка 106 · prototype

```
EpicRtcStringInterface * EpicRtcCallstack::GetCpuProfileInfo(int indent=-1)
```

Комментарий исходника

```
Generate a json string of cpuprofiler info, by default no indentation or newlines
```

<a id="sym-469655"></a>

## EpicRtcConferenceInterface::GetId

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/conference.h, строка 25 · prototype

```
EpicRtcStringView EpicRtcConferenceInterface::GetId()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469656"></a>

## EpicRtcConferenceInterface::CreateSession

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/conference.h, строка 32 · prototype

```
EpicRtcErrorCode EpicRtcConferenceInterface::CreateSession(const EpicRtcSessionConfig & inConfig,EpicRtcSessionInterface ** outSession)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469657"></a>

## EpicRtcConferenceInterface::GetSession

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/conference.h, строка 39 · prototype

```
EpicRtcErrorCode EpicRtcConferenceInterface::GetSession(const EpicRtcStringView & inSessionId,EpicRtcSessionInterface ** outSession)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469658"></a>

## EpicRtcConferenceInterface::RemoveSession

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/conference.h, строка 42 · prototype

```
void EpicRtcConferenceInterface::RemoveSession(const EpicRtcStringView & inSessionId)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469659"></a>

## EpicRtcConferenceInterface::Tick

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/conference.h, строка 47 · prototype

```
EpicRtcBool EpicRtcConferenceInterface::Tick()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469660"></a>

## EpicRtcConferenceInterface::NeedsTick

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/conference.h, строка 52 · prototype

```
EpicRtcBool EpicRtcConferenceInterface::NeedsTick()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469661"></a>

## EpicRtcConferenceInterface::PushMixedFrame

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/conference.h, строка 61 · prototype

```
EpicRtcBool EpicRtcConferenceInterface::PushMixedFrame(const EpicRtcAudioFrame & inFrame)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469662"></a>

## EpicRtcConferenceInterface::PopMixedFrame

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/conference.h, строка 68 · prototype

```
EpicRtcBool EpicRtcConferenceInterface::PopMixedFrame(EpicRtcAudioFrame & outFrame)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469663"></a>

## EpicRtcConferenceInterface::EnableStats

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/conference.h, строка 73 · prototype

```
void EpicRtcConferenceInterface::EnableStats()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469664"></a>

## EpicRtcConferenceInterface::DisableStats

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/conference.h, строка 78 · prototype

```
void EpicRtcConferenceInterface::DisableStats()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469665"></a>

## EpicRtcConnectionInterface::AddAudioSource

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/connection.h, строка 28 · prototype

```
EpicRtcErrorCode EpicRtcConnectionInterface::AddAudioSource(const EpicRtcAudioSource & inAudioSource)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469666"></a>

## EpicRtcConnectionInterface::AddVideoSource

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/connection.h, строка 34 · prototype

```
EpicRtcErrorCode EpicRtcConnectionInterface::AddVideoSource(const EpicRtcVideoSource & inVideoSource)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469667"></a>

## EpicRtcConnectionInterface::AddDataSource

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/connection.h, строка 41 · prototype

```
EpicRtcErrorCode EpicRtcConnectionInterface::AddDataSource(const EpicRtcStringView & inParticipantId,const EpicRtcDataSource & inDataSource)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469668"></a>

## EpicRtcConnectionInterface::GetMaxDataMessageSizeBytes

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/connection.h, строка 47 · prototype

```
uint64_t EpicRtcConnectionInterface::GetMaxDataMessageSizeBytes()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469669"></a>

## EpicRtcConnectionInterface::RestartConnection

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/connection.h, строка 54 · prototype

```
EpicRtcErrorCode EpicRtcConnectionInterface::RestartConnection(const EpicRtcStringView & inParticipantId,const EpicRtcConnectionConfig & inConnectionConfig)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469670"></a>

## EpicRtcConnectionInterface::StartNegotiation

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/connection.h, строка 59 · prototype

```
void EpicRtcConnectionInterface::StartNegotiation()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469671"></a>

## EpicRtcConnectionInterface::StartNegotiation

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/connection.h, строка 65 · prototype

```
EpicRtcErrorCode EpicRtcConnectionInterface::StartNegotiation(const EpicRtcStringView & inParticipantId)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469672"></a>

## EpicRtcConnectionInterface::SetConnectionRates

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/connection.h, строка 72 · prototype

```
EpicRtcErrorCode EpicRtcConnectionInterface::SetConnectionRates(const EpicRtcStringView & inParticipantId,const EpicRtcBitrate & inBitrate)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469673"></a>

## EpicRtcConnectionInterface::SetStatsEnabled

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/connection.h, строка 78 · prototype

```
EpicRtcErrorCode EpicRtcConnectionInterface::SetStatsEnabled(const EpicRtcStringView & inParticipantId,EpicRtcBool enabled)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469674"></a>

## EpicRtcConnectionInterface::SetPreferredVideoCodecs

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/connection.h, строка 84 · prototype

```
EpicRtcErrorCode EpicRtcConnectionInterface::SetPreferredVideoCodecs(const EpicRtcStringView & inParticipantId,EpicRtcVideoCodecInfoArrayInterface * inPreferredVideoCodecs)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469675"></a>

## EpicRtcConnectionInterface::EpicRtcConnectionInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/connection.h, строка 87 · prototype

```
EpicRtcConnectionInterface::EpicRtcConnectionInterface(const EpicRtcConnectionInterface &)
```

Явное объявление · строки 87–87

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469676"></a>

## EpicRtcConnectionInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/connection.h, строка 88 · prototype

```
EpicRtcConnectionInterface & EpicRtcConnectionInterface::operator =(const EpicRtcConnectionInterface &)
```

Явное объявление · строки 88–88

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469677"></a>

## EpicRtcConnectionInterface::EpicRtcConnectionInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/connection.h, строка 92 · prototype

```
EpicRtcConnectionInterface::EpicRtcConnectionInterface()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469678"></a>

## EpicRtcConnectionInterface::~EpicRtcConnectionInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/connection.h, строка 93 · prototype

```
EpicRtcConnectionInterface::~EpicRtcConnectionInterface()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469679"></a>

## EpicRtcDataTrackInterface::GetId

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/data_track.h, строка 46 · prototype

```
EpicRtcStringView EpicRtcDataTrackInterface::GetId()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469680"></a>

## EpicRtcDataTrackInterface::GetLabel

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/data_track.h, строка 52 · prototype

```
EpicRtcStringView EpicRtcDataTrackInterface::GetLabel()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469681"></a>

## EpicRtcDataTrackInterface::PushFrame

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/data_track.h, строка 59 · prototype

```
EpicRtcBool EpicRtcDataTrackInterface::PushFrame(const EpicRtcDataFrame & inFrame)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469682"></a>

## EpicRtcDataTrackInterface::IsRemote

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/data_track.h, строка 65 · prototype

```
EpicRtcBool EpicRtcDataTrackInterface::IsRemote()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469683"></a>

## EpicRtcDataTrackInterface::GetState

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/data_track.h, строка 71 · prototype

```
EpicRtcTrackState EpicRtcDataTrackInterface::GetState()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469684"></a>

## EpicRtcDataTrackInterface::EpicRtcDataTrackInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/data_track.h, строка 74 · prototype

```
EpicRtcDataTrackInterface::EpicRtcDataTrackInterface(const EpicRtcDataTrackInterface &)
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469685"></a>

## EpicRtcDataTrackInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/data_track.h, строка 75 · prototype

```
EpicRtcDataTrackInterface & EpicRtcDataTrackInterface::operator =(const EpicRtcDataTrackInterface &)
```

Явное объявление · строки 75–75

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469686"></a>

## EpicRtcDataTrackInterface::EpicRtcDataTrackInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/data_track.h, строка 79 · prototype

```
EpicRtcDataTrackInterface::EpicRtcDataTrackInterface()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469687"></a>

## EpicRtcDataTrackInterface::~EpicRtcDataTrackInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/data_track.h, строка 80 · prototype

```
EpicRtcDataTrackInterface::~EpicRtcDataTrackInterface()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469688"></a>

## EpicRtcDataTrackObserverInterface::OnDataTrackState

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/data_track_observer.h, строка 17 · prototype

```
void EpicRtcDataTrackObserverInterface::OnDataTrackState(EpicRtcDataTrackInterface *,const EpicRtcTrackState)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469689"></a>

## EpicRtcDataTrackObserverInterface::OnDataTrackMessage

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/data_track_observer.h, строка 18 · prototype

```
void EpicRtcDataTrackObserverInterface::OnDataTrackMessage(EpicRtcDataTrackInterface *,const EpicRtcDataFrame &)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469690"></a>

## EpicRtcDataTrackObserverInterface::OnDataTrackError

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/data_track_observer.h, строка 19 · prototype

```
void EpicRtcDataTrackObserverInterface::OnDataTrackError(EpicRtcDataTrackInterface *,const EpicRtcErrorCode)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469691"></a>

## EpicRtcDataTrackObserverFactoryInterface::CreateDataTrackObserver

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/data_track_observer.h, строка 25 · prototype

```
EpicRtcErrorCode EpicRtcDataTrackObserverFactoryInterface::CreateDataTrackObserver(const EpicRtcStringView participantId,const EpicRtcStringView dataTrackId,EpicRtcDataTrackObserverInterface ** outDataTrackObserver)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469692"></a>

## EpicRtcParticipantInterface::GetId

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/participant.h, строка 21 · prototype

```
EpicRtcStringView EpicRtcParticipantInterface::GetId()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469693"></a>

## EpicRtcParticipantInterface::Block

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/participant.h, строка 26 · prototype

```
void EpicRtcParticipantInterface::Block()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469694"></a>

## EpicRtcParticipantInterface::Kick

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/participant.h, строка 31 · prototype

```
void EpicRtcParticipantInterface::Kick()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469695"></a>

## EpicRtcParticipantInterface::MuteAll

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/participant.h, строка 37 · prototype

```
void EpicRtcParticipantInterface::MuteAll(EpicRtcBool isMuted)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469696"></a>

## EpicRtcParticipantInterface::SubscribeAll

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/participant.h, строка 42 · prototype

```
void EpicRtcParticipantInterface::SubscribeAll()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469697"></a>

## EpicRtcParticipantInterface::UnsubscribeAll

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/participant.h, строка 47 · prototype

```
void EpicRtcParticipantInterface::UnsubscribeAll()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469698"></a>

## EpicRtcParticipantInterface::EpicRtcParticipantInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/participant.h, строка 50 · prototype

```
EpicRtcParticipantInterface::EpicRtcParticipantInterface(const EpicRtcParticipantInterface &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469699"></a>

## EpicRtcParticipantInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/participant.h, строка 51 · prototype

```
EpicRtcParticipantInterface & EpicRtcParticipantInterface::operator =(const EpicRtcParticipantInterface &)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469700"></a>

## EpicRtcParticipantInterface::EpicRtcParticipantInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/participant.h, строка 55 · prototype

```
EpicRtcParticipantInterface::EpicRtcParticipantInterface()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469701"></a>

## EpicRtcParticipantInterface::~EpicRtcParticipantInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/participant.h, строка 56 · prototype

```
EpicRtcParticipantInterface::~EpicRtcParticipantInterface()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469702"></a>

## EpicRtcPlatformInterface::EpicRtcPlatformInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/platform.h, строка 19 · prototype

```
EpicRtcPlatformInterface::EpicRtcPlatformInterface(const EpicRtcPlatformInterface &)
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469703"></a>

## EpicRtcPlatformInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/platform.h, строка 20 · prototype

```
EpicRtcPlatformInterface & EpicRtcPlatformInterface::operator =(const EpicRtcPlatformInterface &)
```

Явное объявление · строки 20–20

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469704"></a>

## EpicRtcPlatformInterface::CreateConference

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/platform.h, строка 22 · prototype

```
EpicRtcErrorCode EpicRtcPlatformInterface::CreateConference(EpicRtcStringView inId,const EpicRtcConfig & inConfig,EpicRtcConferenceInterface ** outConference)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469705"></a>

## EpicRtcPlatformInterface::GetConference

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/platform.h, строка 23 · prototype

```
EpicRtcErrorCode EpicRtcPlatformInterface::GetConference(EpicRtcStringView inId,EpicRtcConferenceInterface ** outConference) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469706"></a>

## EpicRtcPlatformInterface::ReleaseConference

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/platform.h, строка 24 · prototype

```
void EpicRtcPlatformInterface::ReleaseConference(EpicRtcStringView inId)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469707"></a>

## EpicRtcPlatformInterface::EpicRtcPlatformInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/platform.h, строка 27 · prototype

```
EpicRtcPlatformInterface::EpicRtcPlatformInterface()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469708"></a>

## EpicRtcPlatformInterface::~EpicRtcPlatformInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/platform.h, строка 28 · prototype

```
EpicRtcPlatformInterface::~EpicRtcPlatformInterface()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469709"></a>

## EpicRtcAndroidPlatformInterface::GetJavaVM

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/platform.h, строка 35 · prototype

```
JavaVM * EpicRtcAndroidPlatformInterface::GetJavaVM()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469710"></a>

## EpicRtcAndroidPlatformInterface::~EpicRtcAndroidPlatformInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/platform.h, строка 36 · prototype

```
EpicRtcAndroidPlatformInterface::~EpicRtcAndroidPlatformInterface()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469711"></a>

## GetOrCreatePlatform

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/platform.h, строка 56 · prototype

```
EpicRtcErrorCode GetOrCreatePlatform(const EpicRtcPlatformConfig & inConfig,EpicRtcPlatformInterface ** outPlatform)
```

Комментарий исходника

```
Global function for accessing EpicRtcPlatformInferface
```

<a id="sym-469712"></a>

## EpicRtcRefCountInterface::AddRef

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/ref_count.h, строка 21 · prototype

```
uint32_t EpicRtcRefCountInterface::AddRef()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469713"></a>

## EpicRtcRefCountInterface::Release

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/ref_count.h, строка 27 · prototype

```
uint32_t EpicRtcRefCountInterface::Release()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469714"></a>

## EpicRtcRefCountInterface::Count

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/ref_count.h, строка 33 · prototype

```
uint32_t EpicRtcRefCountInterface::Count() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469715"></a>

## EpicRtcRefCountInterface::EpicRtcRefCountInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/ref_count.h, строка 36 · prototype

```
EpicRtcRefCountInterface::EpicRtcRefCountInterface(const EpicRtcRefCountInterface &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469716"></a>

## EpicRtcRefCountInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/ref_count.h, строка 37 · prototype

```
EpicRtcRefCountInterface & EpicRtcRefCountInterface::operator =(const EpicRtcRefCountInterface &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469717"></a>

## EpicRtcRefCountInterface::EpicRtcRefCountInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/ref_count.h, строка 41 · prototype

```
EpicRtcRefCountInterface::EpicRtcRefCountInterface()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469718"></a>

## EpicRtcRefCountInterface::~EpicRtcRefCountInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/ref_count.h, строка 42 · prototype

```
EpicRtcRefCountInterface::~EpicRtcRefCountInterface()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469719"></a>

## EpicRtcRoomInterface::GetId

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/room.h, строка 23 · prototype

```
EpicRtcStringView EpicRtcRoomInterface::GetId()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469720"></a>

## EpicRtcRoomInterface::GetMode

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/room.h, строка 29 · prototype

```
EpicRtcRoomMode EpicRtcRoomInterface::GetMode()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469721"></a>

## EpicRtcRoomInterface::Join

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/room.h, строка 34 · prototype

```
void EpicRtcRoomInterface::Join()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469722"></a>

## EpicRtcRoomInterface::Leave

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/room.h, строка 39 · prototype

```
void EpicRtcRoomInterface::Leave()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469723"></a>

## EpicRtcRoomInterface::GetConnection

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/room.h, строка 45 · prototype

```
EpicRtcErrorCode EpicRtcRoomInterface::GetConnection(EpicRtcConnectionInterface ** outConnection)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469724"></a>

## EpicRtcRoomInterface::EpicRtcRoomInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/room.h, строка 48 · prototype

```
EpicRtcRoomInterface::EpicRtcRoomInterface(const EpicRtcRoomInterface &)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469725"></a>

## EpicRtcRoomInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/room.h, строка 49 · prototype

```
EpicRtcRoomInterface & EpicRtcRoomInterface::operator =(const EpicRtcRoomInterface &)
```

Явное объявление · строки 49–49

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469726"></a>

## EpicRtcRoomInterface::EpicRtcRoomInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/room.h, строка 53 · prototype

```
EpicRtcRoomInterface::EpicRtcRoomInterface()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469727"></a>

## EpicRtcRoomInterface::~EpicRtcRoomInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/room.h, строка 54 · prototype

```
EpicRtcRoomInterface::~EpicRtcRoomInterface()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469728"></a>

## EpicRtcRoomObserverInterface::~EpicRtcRoomObserverInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/room_observer.h, строка 19 · prototype

```
EpicRtcRoomObserverInterface::~EpicRtcRoomObserverInterface()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469729"></a>

## EpicRtcRoomObserverInterface::OnRoomStateUpdate

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/room_observer.h, строка 21 · prototype

```
void EpicRtcRoomObserverInterface::OnRoomStateUpdate(const EpicRtcRoomState inState)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469730"></a>

## EpicRtcRoomObserverInterface::OnRoomJoinedUpdate

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/room_observer.h, строка 23 · prototype

```
void EpicRtcRoomObserverInterface::OnRoomJoinedUpdate(EpicRtcParticipantInterface * inParticipant)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469731"></a>

## EpicRtcRoomObserverInterface::OnRoomLeftUpdate

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/room_observer.h, строка 25 · prototype

```
void EpicRtcRoomObserverInterface::OnRoomLeftUpdate(const EpicRtcStringView inParticipantId)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469732"></a>

## EpicRtcRoomObserverInterface::OnAudioTrackUpdate

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/room_observer.h, строка 27 · prototype

```
void EpicRtcRoomObserverInterface::OnAudioTrackUpdate(EpicRtcParticipantInterface * inParticipant,EpicRtcAudioTrackInterface * inAudioTrack)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469733"></a>

## EpicRtcRoomObserverInterface::OnVideoTrackUpdate

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/room_observer.h, строка 29 · prototype

```
void EpicRtcRoomObserverInterface::OnVideoTrackUpdate(EpicRtcParticipantInterface * inParticipant,EpicRtcVideoTrackInterface * inVideoTrack)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469734"></a>

## EpicRtcRoomObserverInterface::OnDataTrackUpdate

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/room_observer.h, строка 31 · prototype

```
void EpicRtcRoomObserverInterface::OnDataTrackUpdate(EpicRtcParticipantInterface * inParticipant,EpicRtcDataTrackInterface * inDataTrack)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469735"></a>

## EpicRtcRoomObserverInterface::OnLocalSdpUpdate

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/room_observer.h, строка 33 · prototype

```
EpicRtcSdpInterface * EpicRtcRoomObserverInterface::OnLocalSdpUpdate(EpicRtcParticipantInterface * inParticipant,EpicRtcSdpInterface * inOutSdp)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469736"></a>

## EpicRtcRoomObserverInterface::OnRemoteSdpUpdate

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/room_observer.h, строка 35 · prototype

```
EpicRtcSdpInterface * EpicRtcRoomObserverInterface::OnRemoteSdpUpdate(EpicRtcParticipantInterface * inParticipant,EpicRtcSdpInterface * inOutSdp)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469737"></a>

## EpicRtcRoomObserverInterface::OnRoomErrorUpdate

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/room_observer.h, строка 37 · prototype

```
void EpicRtcRoomObserverInterface::OnRoomErrorUpdate(const EpicRtcErrorCode inError)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469738"></a>

## EpicRtcSdpInterface::GetType

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/sdp.h, строка 20 · prototype

```
EpicRtcSdpType EpicRtcSdpInterface::GetType() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469739"></a>

## EpicRtcSdpInterface::GetSdp

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/sdp.h, строка 25 · prototype

```
EpicRtcStringView EpicRtcSdpInterface::GetSdp() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469740"></a>

## EpicRtcSdpInterface::EpicRtcSdpInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/sdp.h, строка 28 · prototype

```
EpicRtcSdpInterface::EpicRtcSdpInterface(const EpicRtcSdpInterface &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469741"></a>

## EpicRtcSdpInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/sdp.h, строка 29 · prototype

```
EpicRtcSdpInterface & EpicRtcSdpInterface::operator =(const EpicRtcSdpInterface &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469742"></a>

## EpicRtcSdpInterface::EpicRtcSdpInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/sdp.h, строка 33 · prototype

```
EpicRtcSdpInterface::EpicRtcSdpInterface()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469743"></a>

## EpicRtcSdpInterface::~EpicRtcSdpInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/sdp.h, строка 34 · prototype

```
EpicRtcSdpInterface::~EpicRtcSdpInterface()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469744"></a>

## EpicRtcSessionInterface::GetId

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/session.h, строка 23 · prototype

```
EpicRtcStringView EpicRtcSessionInterface::GetId()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469745"></a>

## EpicRtcSessionInterface::Connect

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/session.h, строка 29 · prototype

```
EpicRtcErrorCode EpicRtcSessionInterface::Connect()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469746"></a>

## EpicRtcSessionInterface::Disconnect

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/session.h, строка 36 · prototype

```
EpicRtcErrorCode EpicRtcSessionInterface::Disconnect(const EpicRtcStringView reason)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469747"></a>

## EpicRtcSessionInterface::CreateRoom

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/session.h, строка 44 · prototype

```
EpicRtcErrorCode EpicRtcSessionInterface::CreateRoom(const EpicRtcRoomConfig & inConfig,EpicRtcRoomInterface ** outRoom)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469748"></a>

## EpicRtcSessionInterface::RemoveRoom

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/session.h, строка 50 · prototype

```
void EpicRtcSessionInterface::RemoveRoom(const EpicRtcStringView & roomId)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469749"></a>

## EpicRtcSessionInterface::EpicRtcSessionInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/session.h, строка 53 · prototype

```
EpicRtcSessionInterface::EpicRtcSessionInterface(const EpicRtcSessionInterface &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469750"></a>

## EpicRtcSessionInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/session.h, строка 54 · prototype

```
EpicRtcSessionInterface & EpicRtcSessionInterface::operator =(const EpicRtcSessionInterface &)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469751"></a>

## EpicRtcSessionInterface::EpicRtcSessionInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/session.h, строка 58 · prototype

```
EpicRtcSessionInterface::EpicRtcSessionInterface()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469752"></a>

## EpicRtcSessionInterface::~EpicRtcSessionInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/session.h, строка 59 · prototype

```
EpicRtcSessionInterface::~EpicRtcSessionInterface()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469753"></a>

## EpicRtcSessionObserverInterface::~EpicRtcSessionObserverInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/session_observer.h, строка 13 · prototype

```
EpicRtcSessionObserverInterface::~EpicRtcSessionObserverInterface()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469754"></a>

## EpicRtcSessionObserverInterface::OnSessionStateUpdate

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/session_observer.h, строка 15 · prototype

```
void EpicRtcSessionObserverInterface::OnSessionStateUpdate(const EpicRtcSessionState inState)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469755"></a>

## EpicRtcSessionObserverInterface::OnSessionErrorUpdate

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/session_observer.h, строка 17 · prototype

```
void EpicRtcSessionObserverInterface::OnSessionErrorUpdate(const EpicRtcErrorCode inErrorCode)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469756"></a>

## EpicRtcSessionObserverInterface::OnSessionRoomsAvailableUpdate

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/session_observer.h, строка 19 · prototype

```
void EpicRtcSessionObserverInterface::OnSessionRoomsAvailableUpdate(EpicRtcStringArrayInterface * roomsList)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469757"></a>

## EpicRtcStatsCollectorCallbackInterface::OnStatsDelivered

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/stats.h, строка 441 · prototype

```
void EpicRtcStatsCollectorCallbackInterface::OnStatsDelivered(const EpicRtcStatsReport & report)
```

Явное объявление · строки 441–441

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469758"></a>

## EpicRtcStatsCollectorCallbackInterface::EpicRtcStatsCollectorCallbackInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/stats.h, строка 444 · prototype

```
EpicRtcStatsCollectorCallbackInterface::EpicRtcStatsCollectorCallbackInterface(const EpicRtcStatsCollectorCallbackInterface &)
```

Явное объявление · строки 444–444

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469759"></a>

## EpicRtcStatsCollectorCallbackInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/stats.h, строка 445 · prototype

```
EpicRtcStatsCollectorCallbackInterface & EpicRtcStatsCollectorCallbackInterface::operator =(const EpicRtcStatsCollectorCallbackInterface &)
```

Явное объявление · строки 445–445

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469760"></a>

## EpicRtcStatsCollectorCallbackInterface::EpicRtcStatsCollectorCallbackInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/stats.h, строка 449 · prototype

```
EpicRtcStatsCollectorCallbackInterface::EpicRtcStatsCollectorCallbackInterface()
```

Явное объявление · строки 449–449

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469761"></a>

## EpicRtcStatsCollectorCallbackInterface::~EpicRtcStatsCollectorCallbackInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/stats.h, строка 450 · prototype

```
EpicRtcStatsCollectorCallbackInterface::~EpicRtcStatsCollectorCallbackInterface()
```

Явное объявление · строки 450–450

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469762"></a>

## EpicRtcVideoBufferInterface::GetData

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_buffer.h, строка 17 · prototype

```
void * EpicRtcVideoBufferInterface::GetData()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469763"></a>

## EpicRtcVideoBufferInterface::GetFormat

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_buffer.h, строка 18 · prototype

```
EpicRtcPixelFormat EpicRtcVideoBufferInterface::GetFormat()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469764"></a>

## EpicRtcVideoBufferInterface::GetWidth

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_buffer.h, строка 19 · prototype

```
int32_t EpicRtcVideoBufferInterface::GetWidth()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469765"></a>

## EpicRtcVideoBufferInterface::GetHeight

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_buffer.h, строка 20 · prototype

```
int32_t EpicRtcVideoBufferInterface::GetHeight()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469766"></a>

## EpicRtcVideoBufferInterface::ToI420

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_buffer.h, строка 21 · prototype

```
EpicRtcVideoBufferInterface * EpicRtcVideoBufferInterface::ToI420()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469767"></a>

## EpicRtcVideoBufferInterface::EpicRtcVideoBufferInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_buffer.h, строка 23 · prototype

```
EpicRtcVideoBufferInterface::EpicRtcVideoBufferInterface(const EpicRtcVideoBufferInterface &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469768"></a>

## EpicRtcVideoBufferInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_buffer.h, строка 24 · prototype

```
EpicRtcVideoBufferInterface & EpicRtcVideoBufferInterface::operator =(const EpicRtcVideoBufferInterface &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469769"></a>

## EpicRtcVideoBufferInterface::EpicRtcVideoBufferInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_buffer.h, строка 27 · prototype

```
EpicRtcVideoBufferInterface::EpicRtcVideoBufferInterface()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469770"></a>

## EpicRtcVideoBufferInterface::~EpicRtcVideoBufferInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_buffer.h, строка 28 · prototype

```
EpicRtcVideoBufferInterface::~EpicRtcVideoBufferInterface()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469771"></a>

## EpicRtcEncodedVideoBufferInterface::GetData

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_buffer.h, строка 34 · prototype

```
const uint8_t * EpicRtcEncodedVideoBufferInterface::GetData() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469772"></a>

## EpicRtcEncodedVideoBufferInterface::GetSize

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_buffer.h, строка 35 · prototype

```
uint64_t EpicRtcEncodedVideoBufferInterface::GetSize() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469773"></a>

## EpicRtcEncodedVideoBufferInterface::EpicRtcEncodedVideoBufferInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_buffer.h, строка 37 · prototype

```
EpicRtcEncodedVideoBufferInterface::EpicRtcEncodedVideoBufferInterface(const EpicRtcEncodedVideoBufferInterface &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469774"></a>

## EpicRtcEncodedVideoBufferInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_buffer.h, строка 38 · prototype

```
EpicRtcEncodedVideoBufferInterface & EpicRtcEncodedVideoBufferInterface::operator =(const EpicRtcEncodedVideoBufferInterface &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469775"></a>

## EpicRtcEncodedVideoBufferInterface::EpicRtcEncodedVideoBufferInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_buffer.h, строка 41 · prototype

```
EpicRtcEncodedVideoBufferInterface::EpicRtcEncodedVideoBufferInterface()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469776"></a>

## EpicRtcEncodedVideoBufferInterface::~EpicRtcEncodedVideoBufferInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_buffer.h, строка 42 · prototype

```
EpicRtcEncodedVideoBufferInterface::~EpicRtcEncodedVideoBufferInterface()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469777"></a>

## EpicRtcVideoCodecInfoInterface::GetCodec

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_codec_info.h, строка 19 · prototype

```
EpicRtcVideoCodec EpicRtcVideoCodecInfoInterface::GetCodec()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469778"></a>

## EpicRtcVideoCodecInfoInterface::GetParameters

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_codec_info.h, строка 25 · prototype

```
EpicRtcParameterPairArrayInterface * EpicRtcVideoCodecInfoInterface::GetParameters()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469779"></a>

## EpicRtcVideoCodecInfoInterface::GetScalabilityModes

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_codec_info.h, строка 30 · prototype

```
EpicRtcVideoScalabilityModeArrayInterface * EpicRtcVideoCodecInfoInterface::GetScalabilityModes()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469780"></a>

## EpicRtcVideoCodecInfoInterface::EpicRtcVideoCodecInfoInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_codec_info.h, строка 32 · prototype

```
EpicRtcVideoCodecInfoInterface::EpicRtcVideoCodecInfoInterface(const EpicRtcVideoCodecInfoInterface &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469781"></a>

## EpicRtcVideoCodecInfoInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_codec_info.h, строка 33 · prototype

```
EpicRtcVideoCodecInfoInterface & EpicRtcVideoCodecInfoInterface::operator =(const EpicRtcVideoCodecInfoInterface &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469782"></a>

## EpicRtcVideoCodecInfoInterface::EpicRtcVideoCodecInfoInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_codec_info.h, строка 36 · prototype

```
EpicRtcVideoCodecInfoInterface::EpicRtcVideoCodecInfoInterface()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469783"></a>

## EpicRtcVideoCodecInfoInterface::~EpicRtcVideoCodecInfoInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_codec_info.h, строка 37 · prototype

```
EpicRtcVideoCodecInfoInterface::~EpicRtcVideoCodecInfoInterface()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469784"></a>

## EpicRtcVideoDecoderInterface::GetName

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_decoder.h, строка 16 · prototype

```
EpicRtcStringView EpicRtcVideoDecoderInterface::GetName() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469785"></a>

## EpicRtcVideoDecoderInterface::GetConfig

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_decoder.h, строка 17 · prototype

```
EpicRtcVideoDecoderConfig EpicRtcVideoDecoderInterface::GetConfig() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469786"></a>

## EpicRtcVideoDecoderInterface::SetConfig

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_decoder.h, строка 18 · prototype

```
EpicRtcMediaResult EpicRtcVideoDecoderInterface::SetConfig(const EpicRtcVideoDecoderConfig & config)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469787"></a>

## EpicRtcVideoDecoderInterface::GetInfo

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_decoder.h, строка 19 · prototype

```
EpicRtcVideoDecoderInfo EpicRtcVideoDecoderInterface::GetInfo()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469788"></a>

## EpicRtcVideoDecoderInterface::Decode

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_decoder.h, строка 20 · prototype

```
EpicRtcMediaResult EpicRtcVideoDecoderInterface::Decode(const EpicRtcEncodedVideoFrame & frame)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469789"></a>

## EpicRtcVideoDecoderInterface::RegisterCallback

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_decoder.h, строка 21 · prototype

```
void EpicRtcVideoDecoderInterface::RegisterCallback(EpicRtcVideoDecoderCallbackInterface * callback)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469790"></a>

## EpicRtcVideoDecoderInterface::Reset

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_decoder.h, строка 22 · prototype

```
void EpicRtcVideoDecoderInterface::Reset()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469791"></a>

## EpicRtcVideoDecoderInterface::EpicRtcVideoDecoderInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_decoder.h, строка 24 · prototype

```
EpicRtcVideoDecoderInterface::EpicRtcVideoDecoderInterface(const EpicRtcVideoDecoderInterface &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469792"></a>

## EpicRtcVideoDecoderInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_decoder.h, строка 25 · prototype

```
EpicRtcVideoDecoderInterface & EpicRtcVideoDecoderInterface::operator =(const EpicRtcVideoDecoderInterface &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469793"></a>

## EpicRtcVideoDecoderInterface::EpicRtcVideoDecoderInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_decoder.h, строка 28 · prototype

```
EpicRtcVideoDecoderInterface::EpicRtcVideoDecoderInterface()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469794"></a>

## EpicRtcVideoDecoderInterface::~EpicRtcVideoDecoderInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_decoder.h, строка 29 · prototype

```
EpicRtcVideoDecoderInterface::~EpicRtcVideoDecoderInterface()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469795"></a>

## EpicRtcVideoDecoderInitializerInterface::CreateDecoder

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_decoder.h, строка 36 · prototype

```
void EpicRtcVideoDecoderInitializerInterface::CreateDecoder(EpicRtcVideoCodecInfoInterface * codecInfo,EpicRtcVideoDecoderInterface ** outDecoder)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469796"></a>

## EpicRtcVideoDecoderInitializerInterface::GetName

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_decoder.h, строка 37 · prototype

```
EpicRtcStringView EpicRtcVideoDecoderInitializerInterface::GetName()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469797"></a>

## EpicRtcVideoDecoderInitializerInterface::GetSupportedCodecs

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_decoder.h, строка 38 · prototype

```
EpicRtcVideoCodecInfoArrayInterface * EpicRtcVideoDecoderInitializerInterface::GetSupportedCodecs()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469798"></a>

## EpicRtcVideoDecoderInitializerInterface::EpicRtcVideoDecoderInitializerInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_decoder.h, строка 40 · prototype

```
EpicRtcVideoDecoderInitializerInterface::EpicRtcVideoDecoderInitializerInterface(const EpicRtcVideoDecoderInitializerInterface &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469799"></a>

## EpicRtcVideoDecoderInitializerInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_decoder.h, строка 41 · prototype

```
EpicRtcVideoDecoderInitializerInterface & EpicRtcVideoDecoderInitializerInterface::operator =(const EpicRtcVideoDecoderInitializerInterface &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469800"></a>

## EpicRtcVideoDecoderInitializerInterface::EpicRtcVideoDecoderInitializerInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_decoder.h, строка 44 · prototype

```
EpicRtcVideoDecoderInitializerInterface::EpicRtcVideoDecoderInitializerInterface()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469801"></a>

## EpicRtcVideoDecoderInitializerInterface::~EpicRtcVideoDecoderInitializerInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_decoder.h, строка 45 · prototype

```
EpicRtcVideoDecoderInitializerInterface::~EpicRtcVideoDecoderInitializerInterface()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469802"></a>

## GetDefaultDecoderInitializer

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_decoder.h, строка 49 · prototype

```
EpicRtcErrorCode GetDefaultDecoderInitializer(const EpicRtcVideoCodec inCodec,EpicRtcVideoDecoderInitializerInterface ** outPlatform)
```

Комментарий исходника

```
Global function for accessing EpicRtcVideoDecoder for SW decoders (VP8, VP9)
```

<a id="sym-469803"></a>

## EpicRtcVideoDecoderCallbackInterface::Decoded

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_decoder_callback.h, строка 16 · prototype

```
void EpicRtcVideoDecoderCallbackInterface::Decoded(const EpicRtcVideoFrame & frame,const uint64_t decodeTimeMs,const uint8_t qp)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469804"></a>

## EpicRtcVideoDecoderCallbackInterface::EpicRtcVideoDecoderCallbackInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_decoder_callback.h, строка 18 · prototype

```
EpicRtcVideoDecoderCallbackInterface::EpicRtcVideoDecoderCallbackInterface(const EpicRtcVideoDecoderCallbackInterface &)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469805"></a>

## EpicRtcVideoDecoderCallbackInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_decoder_callback.h, строка 19 · prototype

```
EpicRtcVideoDecoderCallbackInterface & EpicRtcVideoDecoderCallbackInterface::operator =(const EpicRtcVideoDecoderCallbackInterface &)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469806"></a>

## EpicRtcVideoDecoderCallbackInterface::EpicRtcVideoDecoderCallbackInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_decoder_callback.h, строка 22 · prototype

```
EpicRtcVideoDecoderCallbackInterface::EpicRtcVideoDecoderCallbackInterface()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469807"></a>

## EpicRtcVideoDecoderCallbackInterface::~EpicRtcVideoDecoderCallbackInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_decoder_callback.h, строка 23 · prototype

```
EpicRtcVideoDecoderCallbackInterface::~EpicRtcVideoDecoderCallbackInterface()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469808"></a>

## EpicRtcVideoEncoderInterface::GetName

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_encoder.h, строка 13 · prototype

```
EpicRtcStringView EpicRtcVideoEncoderInterface::GetName() const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469809"></a>

## EpicRtcVideoEncoderInterface::GetConfig

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_encoder.h, строка 14 · prototype

```
EpicRtcVideoEncoderConfig EpicRtcVideoEncoderInterface::GetConfig() const
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469810"></a>

## EpicRtcVideoEncoderInterface::SetConfig

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_encoder.h, строка 15 · prototype

```
EpicRtcMediaResult EpicRtcVideoEncoderInterface::SetConfig(const EpicRtcVideoEncoderConfig & videoEncoderConfig)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469811"></a>

## EpicRtcVideoEncoderInterface::GetInfo

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_encoder.h, строка 16 · prototype

```
EpicRtcVideoEncoderInfo EpicRtcVideoEncoderInterface::GetInfo()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469812"></a>

## EpicRtcVideoEncoderInterface::Encode

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_encoder.h, строка 17 · prototype

```
EpicRtcMediaResult EpicRtcVideoEncoderInterface::Encode(const EpicRtcVideoFrame & videoFrame,EpicRtcVideoFrameTypeArrayInterface * frameTypes)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469813"></a>

## EpicRtcVideoEncoderInterface::RegisterCallback

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_encoder.h, строка 18 · prototype

```
void EpicRtcVideoEncoderInterface::RegisterCallback(EpicRtcVideoEncoderCallbackInterface * callback)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469814"></a>

## EpicRtcVideoEncoderInterface::Reset

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_encoder.h, строка 19 · prototype

```
void EpicRtcVideoEncoderInterface::Reset()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469815"></a>

## EpicRtcVideoEncoderInterface::EpicRtcVideoEncoderInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_encoder.h, строка 21 · prototype

```
EpicRtcVideoEncoderInterface::EpicRtcVideoEncoderInterface(const EpicRtcVideoEncoderInterface &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469816"></a>

## EpicRtcVideoEncoderInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_encoder.h, строка 22 · prototype

```
EpicRtcVideoEncoderInterface & EpicRtcVideoEncoderInterface::operator =(const EpicRtcVideoEncoderInterface &)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469817"></a>

## EpicRtcVideoEncoderInterface::EpicRtcVideoEncoderInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_encoder.h, строка 25 · prototype

```
EpicRtcVideoEncoderInterface::EpicRtcVideoEncoderInterface()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469818"></a>

## EpicRtcVideoEncoderInterface::~EpicRtcVideoEncoderInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_encoder.h, строка 26 · prototype

```
EpicRtcVideoEncoderInterface::~EpicRtcVideoEncoderInterface()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469819"></a>

## EpicRtcVideoEncoderInitializerInterface::CreateEncoder

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_encoder.h, строка 33 · prototype

```
void EpicRtcVideoEncoderInitializerInterface::CreateEncoder(EpicRtcVideoCodecInfoInterface * codecInfo,EpicRtcVideoEncoderInterface ** outEncoder)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469820"></a>

## EpicRtcVideoEncoderInitializerInterface::GetName

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_encoder.h, строка 34 · prototype

```
EpicRtcStringView EpicRtcVideoEncoderInitializerInterface::GetName()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469821"></a>

## EpicRtcVideoEncoderInitializerInterface::GetSupportedCodecs

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_encoder.h, строка 35 · prototype

```
EpicRtcVideoCodecInfoArrayInterface * EpicRtcVideoEncoderInitializerInterface::GetSupportedCodecs()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469822"></a>

## EpicRtcVideoEncoderInitializerInterface::EpicRtcVideoEncoderInitializerInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_encoder.h, строка 37 · prototype

```
EpicRtcVideoEncoderInitializerInterface::EpicRtcVideoEncoderInitializerInterface(const EpicRtcVideoEncoderInitializerInterface &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469823"></a>

## EpicRtcVideoEncoderInitializerInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_encoder.h, строка 38 · prototype

```
EpicRtcVideoEncoderInitializerInterface & EpicRtcVideoEncoderInitializerInterface::operator =(const EpicRtcVideoEncoderInitializerInterface &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469824"></a>

## EpicRtcVideoEncoderInitializerInterface::EpicRtcVideoEncoderInitializerInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_encoder.h, строка 41 · prototype

```
EpicRtcVideoEncoderInitializerInterface::EpicRtcVideoEncoderInitializerInterface()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469825"></a>

## EpicRtcVideoEncoderInitializerInterface::~EpicRtcVideoEncoderInitializerInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_encoder.h, строка 42 · prototype

```
EpicRtcVideoEncoderInitializerInterface::~EpicRtcVideoEncoderInitializerInterface()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469826"></a>

## EpicRtcVideoEncoderCallbackInterface::Encoded

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_encoder_callback.h, строка 13 · prototype

```
EpicRtcVideoEncodedResult EpicRtcVideoEncoderCallbackInterface::Encoded(const EpicRtcEncodedVideoFrame & frame,const EpicRtcCodecSpecificInfo & codecSpecificInfo)
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469827"></a>

## EpicRtcVideoEncoderCallbackInterface::OnDroppedFrame

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_encoder_callback.h, строка 14 · prototype

```
void EpicRtcVideoEncoderCallbackInterface::OnDroppedFrame(EpicRtcVideoFrameDropReason reason)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469828"></a>

## EpicRtcVideoEncoderCallbackInterface::EpicRtcVideoEncoderCallbackInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_encoder_callback.h, строка 16 · prototype

```
EpicRtcVideoEncoderCallbackInterface::EpicRtcVideoEncoderCallbackInterface(const EpicRtcVideoEncoderCallbackInterface &)
```

Явное объявление · строки 16–16

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469829"></a>

## EpicRtcVideoEncoderCallbackInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_encoder_callback.h, строка 17 · prototype

```
EpicRtcVideoEncoderCallbackInterface & EpicRtcVideoEncoderCallbackInterface::operator =(const EpicRtcVideoEncoderCallbackInterface &)
```

Явное объявление · строки 17–17

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469830"></a>

## EpicRtcVideoEncoderCallbackInterface::EpicRtcVideoEncoderCallbackInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_encoder_callback.h, строка 20 · prototype

```
EpicRtcVideoEncoderCallbackInterface::EpicRtcVideoEncoderCallbackInterface()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469831"></a>

## EpicRtcVideoEncoderCallbackInterface::~EpicRtcVideoEncoderCallbackInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_encoder_callback.h, строка 21 · prototype

```
EpicRtcVideoEncoderCallbackInterface::~EpicRtcVideoEncoderCallbackInterface()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469832"></a>

## EpicRtcFrameDependencyStructure::GetStructureId

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_frame_dependency.h, строка 21 · prototype

```
int32_t EpicRtcFrameDependencyStructure::GetStructureId()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469833"></a>

## EpicRtcFrameDependencyStructure::GetNumDecodeTargets

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_frame_dependency.h, строка 27 · prototype

```
int32_t EpicRtcFrameDependencyStructure::GetNumDecodeTargets()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469834"></a>

## EpicRtcFrameDependencyStructure::GetNumChains

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_frame_dependency.h, строка 33 · prototype

```
int32_t EpicRtcFrameDependencyStructure::GetNumChains()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469835"></a>

## EpicRtcFrameDependencyStructure::GetDecodeTargetProtectedByChain

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_frame_dependency.h, строка 39 · prototype

```
EpicRtcInt32ArrayInterface * EpicRtcFrameDependencyStructure::GetDecodeTargetProtectedByChain()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469836"></a>

## EpicRtcFrameDependencyStructure::GetResolutions

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_frame_dependency.h, строка 45 · prototype

```
EpicRtcVideoResolutionArrayInterface * EpicRtcFrameDependencyStructure::GetResolutions()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469837"></a>

## EpicRtcFrameDependencyStructure::GetTemplates

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_frame_dependency.h, строка 51 · prototype

```
EpicRtcGenericFrameInfoArrayInterface * EpicRtcFrameDependencyStructure::GetTemplates()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469838"></a>

## EpicRtcFrameDependencyStructure::EpicRtcFrameDependencyStructure

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_frame_dependency.h, строка 53 · prototype

```
EpicRtcFrameDependencyStructure::EpicRtcFrameDependencyStructure(const EpicRtcFrameDependencyStructure &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469839"></a>

## EpicRtcFrameDependencyStructure::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_frame_dependency.h, строка 54 · prototype

```
EpicRtcFrameDependencyStructure & EpicRtcFrameDependencyStructure::operator =(const EpicRtcFrameDependencyStructure &)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469840"></a>

## EpicRtcFrameDependencyStructure::EpicRtcFrameDependencyStructure

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_frame_dependency.h, строка 57 · prototype

```
EpicRtcFrameDependencyStructure::EpicRtcFrameDependencyStructure()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469841"></a>

## EpicRtcFrameDependencyStructure::~EpicRtcFrameDependencyStructure

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_frame_dependency.h, строка 58 · prototype

```
EpicRtcFrameDependencyStructure::~EpicRtcFrameDependencyStructure()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469842"></a>

## EpicRtcGenericFrameInfoInterface::GetSpatialLayerId

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_frame_info.h, строка 20 · prototype

```
int32_t EpicRtcGenericFrameInfoInterface::GetSpatialLayerId()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469843"></a>

## EpicRtcGenericFrameInfoInterface::GetTemporalLayerId

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_frame_info.h, строка 26 · prototype

```
int32_t EpicRtcGenericFrameInfoInterface::GetTemporalLayerId()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469844"></a>

## EpicRtcGenericFrameInfoInterface::GetDecodeTargetIndications

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_frame_info.h, строка 32 · prototype

```
EpicRtcDecodeTargetIndicationArrayInterface * EpicRtcGenericFrameInfoInterface::GetDecodeTargetIndications()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469845"></a>

## EpicRtcGenericFrameInfoInterface::GetFrameDiffs

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_frame_info.h, строка 38 · prototype

```
EpicRtcInt32ArrayInterface * EpicRtcGenericFrameInfoInterface::GetFrameDiffs()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469846"></a>

## EpicRtcGenericFrameInfoInterface::GetChainDiffs

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_frame_info.h, строка 44 · prototype

```
EpicRtcInt32ArrayInterface * EpicRtcGenericFrameInfoInterface::GetChainDiffs()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469847"></a>

## EpicRtcGenericFrameInfoInterface::GetEncoderBufferUsages

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_frame_info.h, строка 50 · prototype

```
EpicRtcCodecBufferUsageArrayInterface * EpicRtcGenericFrameInfoInterface::GetEncoderBufferUsages()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469848"></a>

## EpicRtcGenericFrameInfoInterface::GetPartOfChain

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_frame_info.h, строка 56 · prototype

```
EpicRtcBoolArrayInterface * EpicRtcGenericFrameInfoInterface::GetPartOfChain()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469849"></a>

## EpicRtcGenericFrameInfoInterface::GetActiveDecodeTargets

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_frame_info.h, строка 62 · prototype

```
EpicRtcBoolArrayInterface * EpicRtcGenericFrameInfoInterface::GetActiveDecodeTargets()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469850"></a>

## EpicRtcGenericFrameInfoInterface::EpicRtcGenericFrameInfoInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_frame_info.h, строка 64 · prototype

```
EpicRtcGenericFrameInfoInterface::EpicRtcGenericFrameInfoInterface(const EpicRtcGenericFrameInfoInterface &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469851"></a>

## EpicRtcGenericFrameInfoInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_frame_info.h, строка 65 · prototype

```
EpicRtcGenericFrameInfoInterface & EpicRtcGenericFrameInfoInterface::operator =(const EpicRtcGenericFrameInfoInterface &)
```

Явное объявление · строки 65–65

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469852"></a>

## EpicRtcGenericFrameInfoInterface::EpicRtcGenericFrameInfoInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_frame_info.h, строка 68 · prototype

```
EpicRtcGenericFrameInfoInterface::EpicRtcGenericFrameInfoInterface()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469853"></a>

## EpicRtcGenericFrameInfoInterface::~EpicRtcGenericFrameInfoInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_frame_info.h, строка 69 · prototype

```
EpicRtcGenericFrameInfoInterface::~EpicRtcGenericFrameInfoInterface()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469854"></a>

## EpicRtcVideoBitrateAllocationInterface::~EpicRtcVideoBitrateAllocationInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_rate_control.h, строка 14 · prototype

```
EpicRtcVideoBitrateAllocationInterface::~EpicRtcVideoBitrateAllocationInterface()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469855"></a>

## EpicRtcVideoBitrateAllocationInterface::HasBitrate

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_rate_control.h, строка 16 · prototype

```
EpicRtcBool EpicRtcVideoBitrateAllocationInterface::HasBitrate(uint64_t spatialIndex,uint64_t temporalIndex) const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469856"></a>

## EpicRtcVideoBitrateAllocationInterface::GetBitrate

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_rate_control.h, строка 18 · prototype

```
uint32_t EpicRtcVideoBitrateAllocationInterface::GetBitrate(uint64_t spatialIndex,uint64_t temporalIndex) const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469857"></a>

## EpicRtcVideoBitrateAllocationInterface::IsSpatialLayerUsed

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_rate_control.h, строка 20 · prototype

```
EpicRtcBool EpicRtcVideoBitrateAllocationInterface::IsSpatialLayerUsed(uint64_t spatialIndex) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469858"></a>

## EpicRtcVideoBitrateAllocationInterface::GetSpatialLayerSum

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_rate_control.h, строка 22 · prototype

```
uint32_t EpicRtcVideoBitrateAllocationInterface::GetSpatialLayerSum(uint64_t spatialIndex) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469859"></a>

## EpicRtcVideoBitrateAllocationInterface::GetTemporalLayerSum

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_rate_control.h, строка 24 · prototype

```
uint32_t EpicRtcVideoBitrateAllocationInterface::GetTemporalLayerSum(uint64_t spatialIndex,uint64_t temporalIndex) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469860"></a>

## EpicRtcVideoBitrateAllocationInterface::GetTemporalLayerAllocation

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_rate_control.h, строка 26 · prototype

```
EpicRtcUint32Span EpicRtcVideoBitrateAllocationInterface::GetTemporalLayerAllocation(uint64_t spatialIndex) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469861"></a>

## EpicRtcVideoBitrateAllocationInterface::GetSumBps

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_rate_control.h, строка 28 · prototype

```
uint32_t EpicRtcVideoBitrateAllocationInterface::GetSumBps() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469862"></a>

## EpicRtcVideoBitrateAllocationInterface::IsBwLimited

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_rate_control.h, строка 30 · prototype

```
EpicRtcBool EpicRtcVideoBitrateAllocationInterface::IsBwLimited() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469863"></a>

## EpicRtcVideoTrackInterface::GetId

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_track.h, строка 22 · prototype

```
EpicRtcStringView EpicRtcVideoTrackInterface::GetId()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469864"></a>

## EpicRtcVideoTrackInterface::Mute

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_track.h, строка 28 · prototype

```
void EpicRtcVideoTrackInterface::Mute(EpicRtcBool muted)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469865"></a>

## EpicRtcVideoTrackInterface::Stop

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_track.h, строка 33 · prototype

```
void EpicRtcVideoTrackInterface::Stop()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469866"></a>

## EpicRtcVideoTrackInterface::Subscribe

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_track.h, строка 38 · prototype

```
void EpicRtcVideoTrackInterface::Subscribe()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469867"></a>

## EpicRtcVideoTrackInterface::Unsubscribe

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_track.h, строка 43 · prototype

```
void EpicRtcVideoTrackInterface::Unsubscribe()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469868"></a>

## EpicRtcVideoTrackInterface::PushFrame

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_track.h, строка 50 · prototype

```
EpicRtcBool EpicRtcVideoTrackInterface::PushFrame(const EpicRtcVideoFrame & frame)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469869"></a>

## EpicRtcVideoTrackInterface::IsRemote

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_track.h, строка 56 · prototype

```
EpicRtcBool EpicRtcVideoTrackInterface::IsRemote()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469870"></a>

## EpicRtcVideoTrackInterface::GetState

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_track.h, строка 62 · prototype

```
EpicRtcTrackState EpicRtcVideoTrackInterface::GetState()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469871"></a>

## EpicRtcVideoTrackInterface::GetSubscriptionState

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_track.h, строка 68 · prototype

```
EpicRtcTrackSubscriptionState EpicRtcVideoTrackInterface::GetSubscriptionState()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469872"></a>

## EpicRtcVideoTrackInterface::GenerateKeyFrame

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_track.h, строка 74 · prototype

```
void EpicRtcVideoTrackInterface::GenerateKeyFrame(const EpicRtcStringViewSpan rids)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469873"></a>

## EpicRtcVideoTrackInterface::EpicRtcVideoTrackInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_track.h, строка 76 · prototype

```
EpicRtcVideoTrackInterface::EpicRtcVideoTrackInterface(const EpicRtcVideoTrackInterface &)
```

Явное объявление · строки 76–76

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469874"></a>

## EpicRtcVideoTrackInterface::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_track.h, строка 77 · prototype

```
EpicRtcVideoTrackInterface & EpicRtcVideoTrackInterface::operator =(const EpicRtcVideoTrackInterface &)
```

Явное объявление · строки 77–77

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-469875"></a>

## EpicRtcVideoTrackInterface::EpicRtcVideoTrackInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_track.h, строка 80 · prototype

```
EpicRtcVideoTrackInterface::EpicRtcVideoTrackInterface()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469876"></a>

## EpicRtcVideoTrackInterface::~EpicRtcVideoTrackInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_track.h, строка 81 · prototype

```
EpicRtcVideoTrackInterface::~EpicRtcVideoTrackInterface()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469877"></a>

## EpicRtcVideoTrackObserverInterface::OnVideoTrackMuted

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_track_observer.h, строка 17 · prototype

```
void EpicRtcVideoTrackObserverInterface::OnVideoTrackMuted(EpicRtcVideoTrackInterface *,EpicRtcBool mute)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469878"></a>

## EpicRtcVideoTrackObserverInterface::OnVideoTrackState

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_track_observer.h, строка 18 · prototype

```
void EpicRtcVideoTrackObserverInterface::OnVideoTrackState(EpicRtcVideoTrackInterface *,const EpicRtcTrackState)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469879"></a>

## EpicRtcVideoTrackObserverInterface::OnVideoTrackFrame

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_track_observer.h, строка 19 · prototype

```
void EpicRtcVideoTrackObserverInterface::OnVideoTrackFrame(EpicRtcVideoTrackInterface *,const EpicRtcVideoFrame &)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469880"></a>

## EpicRtcVideoTrackObserverInterface::OnVideoTrackEncodedFrame

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_track_observer.h, строка 29 · prototype

```
void EpicRtcVideoTrackObserverInterface::OnVideoTrackEncodedFrame(EpicRtcStringView participantId,EpicRtcVideoTrackInterface * track,const EpicRtcEncodedVideoFrame & frame)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469881"></a>

## EpicRtcVideoTrackObserverInterface::Enabled

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_track_observer.h, строка 36 · prototype

```
EpicRtcBool EpicRtcVideoTrackObserverInterface::Enabled() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469882"></a>

## EpicRtcVideoTrackObserverFactoryInterface::CreateVideoTrackObserver

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/core/video/video_track_observer.h, строка 42 · prototype

```
EpicRtcErrorCode EpicRtcVideoTrackObserverFactoryInterface::CreateVideoTrackObserver(const EpicRtcStringView participantId,const EpicRtcStringView videoTrackId,EpicRtcVideoTrackObserverInterface ** outVideoTrackObserver)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469883"></a>

## EpicRtcWebsocketInterface::Connect

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/plugins/signalling/websocket.h, строка 16 · prototype

```
EpicRtcBool EpicRtcWebsocketInterface::Connect(EpicRtcStringView url,EpicRtcWebsocketObserverInterface * observer)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469884"></a>

## EpicRtcWebsocketInterface::Disconnect

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/plugins/signalling/websocket.h, строка 17 · prototype

```
void EpicRtcWebsocketInterface::Disconnect(const EpicRtcStringView reason)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469885"></a>

## EpicRtcWebsocketInterface::Send

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/plugins/signalling/websocket.h, строка 18 · prototype

```
void EpicRtcWebsocketInterface::Send(EpicRtcStringView message)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469886"></a>

## EpicRtcWebsocketFactoryInterface::CreateWebsocket

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/plugins/signalling/websocket_factory.h, строка 15 · prototype

```
EpicRtcErrorCode EpicRtcWebsocketFactoryInterface::CreateWebsocket(EpicRtcWebsocketInterface ** outWebsocket)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469887"></a>

## EpicRtcBaseWebsocketObserverInterface::~EpicRtcBaseWebsocketObserverInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/plugins/signalling/websocket_observer.h, строка 14 · prototype

```
EpicRtcBaseWebsocketObserverInterface::~EpicRtcBaseWebsocketObserverInterface()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469888"></a>

## EpicRtcBaseWebsocketObserverInterface::OnOpen

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/plugins/signalling/websocket_observer.h, строка 15 · prototype

```
void EpicRtcBaseWebsocketObserverInterface::OnOpen()
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469889"></a>

## EpicRtcBaseWebsocketObserverInterface::OnClosed

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/plugins/signalling/websocket_observer.h, строка 16 · prototype

```
void EpicRtcBaseWebsocketObserverInterface::OnClosed()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469890"></a>

## EpicRtcBaseWebsocketObserverInterface::OnConnectionError

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/plugins/signalling/websocket_observer.h, строка 17 · prototype

```
void EpicRtcBaseWebsocketObserverInterface::OnConnectionError(EpicRtcStringView errorMessage)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469891"></a>

## EpicRtcBaseWebsocketObserverInterface::OnMessage

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/plugins/signalling/websocket_observer.h, строка 18 · prototype

```
void EpicRtcBaseWebsocketObserverInterface::OnMessage(EpicRtcStringView message)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-469892"></a>

## EpicRtcWebsocketObserverInterface::~EpicRtcWebsocketObserverInterface

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc/plugins/signalling/websocket_observer.h, строка 24 · prototype

```
EpicRtcWebsocketObserverInterface::~EpicRtcWebsocketObserverInterface()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469893"></a>

## EpicRtc::JoinOptionsArrayImpl::Create

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/containers/join_options_array.h, строка 20 · function

```
EpicRtc::RefCountPtr<JoinOptionsArrayImpl> EpicRtc::JoinOptionsArrayImpl::Create(const std::vector<EpicRtcSignallingJoinOptions> & joinOptions)
```

AST · строки 20–23

```
22 Возвращает EpicRtc::MakeRefCountPtr<JoinOptionsArrayImpl>(joinOptions)
```

<a id="sym-469894"></a>

## EpicRtc::JoinOptionsArrayImpl::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/containers/join_options_array.h, строка 25 · function

```
const EpicRtcSignallingJoinOptions * EpicRtc::JoinOptionsArrayImpl::Get() const
```

Возвращает результат _data.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает _data.data()
```

<a id="sym-469895"></a>

## EpicRtc::JoinOptionsArrayImpl::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/containers/join_options_array.h, строка 29 · function

```
EpicRtcSignallingJoinOptions * EpicRtc::JoinOptionsArrayImpl::Get()
```

Возвращает результат _data.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает _data.data()
```

<a id="sym-469896"></a>

## EpicRtc::JoinOptionsArrayImpl::Size

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/containers/join_options_array.h, строка 33 · function

```
uint64_t EpicRtc::JoinOptionsArrayImpl::Size() const
```

Возвращает результат _data.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает _data.size()
```

<a id="sym-469897"></a>

## EpicRtc::JoinOptionsArrayImpl::JoinOptionsArrayImpl

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/containers/join_options_array.h, строка 39 · function

```
EpicRtc::JoinOptionsArrayImpl::JoinOptionsArrayImpl(const std::vector<EpicRtcSignallingJoinOptions> & joinOptions)
```

AST · строки 39–42

```
40 Инициализирует — : _data(joinOptions)
41 Пустое тело функции.
```

<a id="sym-469898"></a>

## EpicRtc::JoinOptionsArrayImpl::JoinOptionsArrayImpl

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/containers/join_options_array.h, строка 44 · prototype

```
EpicRtc::JoinOptionsArrayImpl::JoinOptionsArrayImpl()
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469899"></a>

## EpicRtc::JoinOptionsArrayImpl::~JoinOptionsArrayImpl

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/containers/join_options_array.h, строка 45 · prototype

```
EpicRtc::JoinOptionsArrayImpl::~JoinOptionsArrayImpl()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469900"></a>

## EpicRtc::ParameterPairImpl::Create

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/containers/parameter_pair.h, строка 22 · function

```
EpicRtc::RefCountPtr<ParameterPairImpl> EpicRtc::ParameterPairImpl::Create(const std::string & key,const std::string & value)
```

AST · строки 22–25

```
24 Возвращает EpicRtc::MakeRefCountPtr<ParameterPairImpl>(key, value)
```

<a id="sym-469901"></a>

## EpicRtc::ParameterPairImpl::GetKey

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/containers/parameter_pair.h, строка 28 · function

```
EpicRtcStringInterface * EpicRtc::ParameterPairImpl::GetKey()
```

AST · строки 28–31

```
30 Возвращает _key
```

<a id="sym-469902"></a>

## EpicRtc::ParameterPairImpl::GetValue

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/containers/parameter_pair.h, строка 33 · function

```
EpicRtcStringInterface * EpicRtc::ParameterPairImpl::GetValue()
```

AST · строки 33–36

```
35 Возвращает _value
```

<a id="sym-469903"></a>

## EpicRtc::ParameterPairImpl::ParameterPairImpl

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/containers/parameter_pair.h, строка 39 · function

```
EpicRtc::ParameterPairImpl::ParameterPairImpl(const std::string & key,const std::string & value)
```

AST · строки 39–43

```
40 Инициализирует — : _key(MakeRefCountPtr<StringImpl>(key).Free()) , _value(MakeRefCountPtr<StringImpl>(value).Free())
42 Пустое тело функции.
```

<a id="sym-469904"></a>

## EpicRtc::ParameterPairImpl::ParameterPairImpl

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/containers/parameter_pair.h, строка 45 · prototype

```
EpicRtc::ParameterPairImpl::ParameterPairImpl()
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469905"></a>

## EpicRtc::ParameterPairImpl::~ParameterPairImpl

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/containers/parameter_pair.h, строка 46 · function

```
EpicRtc::ParameterPairImpl::~ParameterPairImpl()
```

AST · строки 46–59

```
48 Если (_key != nullptr)
50   Вызывает _key->Release()
51   Записывает в _key значение nullptr
54 Если (_value != nullptr)
56   Вызывает _value->Release()
57   Записывает в _value значение nullptr
```

<a id="sym-469906"></a>

## EpicRtc::ParametersArrayImpl::Create

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/containers/parameters_array.h, строка 25 · function

```
EpicRtc::RefCountPtr<ParametersArrayImpl> EpicRtc::ParametersArrayImpl::Create(const std::map<std::string,std::string> & parameters)
```

AST · строки 25–28

```
27 Возвращает EpicRtc::MakeRefCountPtr<ParametersArrayImpl>(parameters)
```

<a id="sym-469907"></a>

## EpicRtc::ParametersArrayImpl::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/containers/parameters_array.h, строка 31 · function

```
EpicRtcParameterPairInterface * const * EpicRtc::ParametersArrayImpl::Get() const
```

Возвращает результат _data.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает _data.data()
```

<a id="sym-469908"></a>

## EpicRtc::ParametersArrayImpl::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/containers/parameters_array.h, строка 35 · function

```
EpicRtcParameterPairInterface ** EpicRtc::ParametersArrayImpl::Get()
```

Возвращает результат _data.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает _data.data()
```

<a id="sym-469909"></a>

## EpicRtc::ParametersArrayImpl::Size

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/containers/parameters_array.h, строка 39 · function

```
uint64_t EpicRtc::ParametersArrayImpl::Size() const
```

Возвращает результат _data.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает _data.size()
```

<a id="sym-469910"></a>

## EpicRtc::ParametersArrayImpl::ParametersArrayImpl

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/containers/parameters_array.h, строка 45 · function

```
EpicRtc::ParametersArrayImpl::ParametersArrayImpl(const std::map<std::string,std::string> & parameters)
```

AST · строки 45–52

```
47 Вызывает _data.reserve(parameters.size())
48 Перебор — for (auto& [key, value] : parameters)
50   Вызывает _data.push_back(MakeRefCountPtr<ParameterPairImpl>(key, value).Free())
```

<a id="sym-469911"></a>

## EpicRtc::ParametersArrayImpl::ParametersArrayImpl

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/containers/parameters_array.h, строка 54 · prototype

```
EpicRtc::ParametersArrayImpl::ParametersArrayImpl()
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-469912"></a>

## EpicRtc::ParametersArrayImpl::~ParametersArrayImpl

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/containers/parameters_array.h, строка 55 · function

```
EpicRtc::ParametersArrayImpl::~ParametersArrayImpl()
```

AST · строки 55–65

```
57 Перебор — for (EpicRtcParameterPairInterface*& pair : _data)
59   Если (pair != nullptr)
61     Вызывает pair->Release()
62     Записывает в pair значение nullptr
```

<a id="sym-469913"></a>

## EpicRtc::StringImpl::Create

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/containers/string.h, строка 19 · function

```
EpicRtc::RefCountPtr<StringImpl> EpicRtc::StringImpl::Create(const std::string & value)
```

AST · строки 19–22

```
21 Возвращает EpicRtc::MakeRefCountPtr<StringImpl>(value)
```

<a id="sym-469914"></a>

## EpicRtc::StringImpl::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/containers/string.h, строка 24 · function

```
const char * EpicRtc::StringImpl::Get() const
```

Возвращает результат _data.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает _data.c_str()
```

<a id="sym-469915"></a>

## EpicRtc::StringImpl::Length

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/containers/string.h, строка 29 · function

```
uint64_t EpicRtc::StringImpl::Length() const
```

Возвращает результат _data.length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает _data.length()
```

<a id="sym-469916"></a>

## EpicRtc::StringImpl::StringImpl

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/containers/string.h, строка 35 · function

```
EpicRtc::StringImpl::StringImpl(const std::string & value)
```

AST · строки 35–38

```
36 Инициализирует — : _data(value)
37 Пустое тело функции.
```

<a id="sym-469917"></a>

## EpicRtc::RefCountedMembersWrapper::RefCountedMembersWrapper

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_member.h, строка 22 · function

```
EpicRtc::RefCountedMembersWrapper::RefCountedMembersWrapper(ElementType inInstance)
```

AST · строки 22–30

```
23 Инициализирует — : _instance(inInstance)
25 Операция — ([&] { if (_instance.*Members) {(_instance.*Members)->AddRef(); } }(), ...)
```

<a id="sym-469918"></a>

## EpicRtc::RefCountedMembersWrapper::RefCountedMembersWrapper::__anon79b2fc090102

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_member.h, строка 26 · function

```
EpicRtc::RefCountedMembersWrapper::RefCountedMembersWrapper::__anon79b2fc090102
```

Лямбда AST · строки 26–28

```
25 Захват лямбды — [&]
27 Если (_instance.*Members)
28   Вызывает (_instance.*Members)->AddRef()
```

<a id="sym-469919"></a>

## EpicRtc::RefCountedMembersWrapper::RefCountedMembersWrapper

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_member.h, строка 32 · function

```
EpicRtc::RefCountedMembersWrapper::RefCountedMembersWrapper(RefCountedMembersWrapper & other)
```

AST · строки 32–40

```
33 Инициализирует — : _instance(other._instance)
35 Операция — ([&] { if (_instance.*Members) {(_instance.*Members)->AddRef(); } }(), ...)
```

<a id="sym-469920"></a>

## EpicRtc::RefCountedMembersWrapper::RefCountedMembersWrapper::__anon79b2fc090202

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_member.h, строка 36 · function

```
EpicRtc::RefCountedMembersWrapper::RefCountedMembersWrapper::__anon79b2fc090202
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [&]
37 Если (_instance.*Members)
38   Вызывает (_instance.*Members)->AddRef()
```

<a id="sym-469921"></a>

## EpicRtc::RefCountedMembersWrapper::RefCountedMembersWrapper

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_member.h, строка 42 · function

```
EpicRtc::RefCountedMembersWrapper::RefCountedMembersWrapper(RefCountedMembersWrapper && other)
```

AST · строки 42–48

```
43 Инициализирует — : _instance(other._instance)
45 Операция — ([&] { other._instance.*Members = nullptr; }(), ...)
```

<a id="sym-469922"></a>

## EpicRtc::RefCountedMembersWrapper::RefCountedMembersWrapper::__anon79b2fc090302

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_member.h, строка 46 · function

```
EpicRtc::RefCountedMembersWrapper::RefCountedMembersWrapper::__anon79b2fc090302
```

Лямбда AST · строки 46–46

```
45 Захват лямбды — [&]
46 Записывает в other._instance.*Members значение nullptr
```

<a id="sym-469923"></a>

## EpicRtc::RefCountedMembersWrapper::~RefCountedMembersWrapper

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_member.h, строка 50 · function

```
EpicRtc::RefCountedMembersWrapper::~RefCountedMembersWrapper()
```

AST · строки 50–57

```
52 Операция — ([&] { if (_instance.*Members) { (_instance.*Members)->Release(); } }(), ...)
```

<a id="sym-469924"></a>

## EpicRtc::RefCountedMembersWrapper::~RefCountedMembersWrapper::__anon79b2fc090402

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_member.h, строка 53 · function

```
EpicRtc::RefCountedMembersWrapper::~RefCountedMembersWrapper::__anon79b2fc090402
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [&]
54 Если (_instance.*Members)
55   Вызывает (_instance.*Members)->Release()
```

<a id="sym-469925"></a>

## EpicRtc::RefCountedMembersWrapper::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_member.h, строка 59 · function

```
const ElementType & EpicRtc::RefCountedMembersWrapper::Get()
```

Границы Ctags · строки 59–62

```
61 Возвращает _instance
```

<a id="sym-469926"></a>

## EpicRtc::RefCountPtr::RefCountPtr

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 26 · prototype

```
EpicRtc::RefCountPtr::RefCountPtr()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-469927"></a>

## EpicRtc::RefCountPtr::RefCountPtr

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 31 · prototype

```
EpicRtc::RefCountPtr::RefCountPtr(std::nullptr_t)
```

[Разбор связанной реализации](symbols-0470.md#sym-469948)

Комментарий исходника

```
Constructor from nullptr.
```

<a id="sym-469928"></a>

## EpicRtc::RefCountPtr::RefCountPtr

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 38 · prototype

```
EpicRtc::RefCountPtr::RefCountPtr(ElementType * in,bool bAddRef=true)
```

[Разбор связанной реализации](symbols-0470.md#sym-469949)

Комментарий исходника

```
Add reference counted object.
@param in Object to handle reference count.
@param bAddRef If initialization of object should add reference (ie COM objects "from thin air" do not or Unreal FRefCountBase do not)
```

<a id="sym-469929"></a>

## EpicRtc::RefCountPtr::RefCountPtr

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 44 · prototype

```
EpicRtc::RefCountPtr::RefCountPtr(const RefCountPtr & in)
```

[Разбор связанной реализации](symbols-0470.md#sym-469950)

Комментарий исходника

```
Copy constructor. Increments the reference automatically.
@param in Object to handle reference count.
```

<a id="sym-469930"></a>

## EpicRtc::RefCountPtr::RefCountPtr

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 51 · prototype

```
EpicRtc::RefCountPtr::RefCountPtr(const RefCountPtr<BaseType> & in)
```

[Разбор связанной реализации](symbols-0470.md#sym-469951)

Комментарий исходника

```
Copy constructor. Constructs a RefCountPtr from another RefCountPtr<BaseType> (whose element can be converted to ours).
@param in Object to handle reference count.
```

<a id="sym-469931"></a>

## EpicRtc::RefCountPtr::RefCountPtr

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 57 · prototype

```
EpicRtc::RefCountPtr::RefCountPtr(RefCountPtr && in)
```

[Разбор связанной реализации](symbols-0470.md#sym-469952)

Комментарий исходника

```
Move constructor. Increments the reference automatically.
@param in Object to handle reference count.
```

<a id="sym-469932"></a>

## EpicRtc::RefCountPtr::RefCountPtr

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 64 · prototype

```
EpicRtc::RefCountPtr::RefCountPtr(RefCountPtr<BaseType> && in)
```

[Разбор связанной реализации](symbols-0470.md#sym-469953)

Комментарий исходника

```
Move constructor. Takes ownership on element from other RefCountPtr<BaseType> (whose element can be converted to ours).
@param in Object to handle reference count.
```

<a id="sym-469933"></a>

## EpicRtc::RefCountPtr::~RefCountPtr

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 69 · prototype

```
EpicRtc::RefCountPtr::~RefCountPtr()
```

[Разбор связанной реализации](symbols-0470.md#sym-469954)

Комментарий исходника

```
Destructor. Calls Release automatically.
```

<a id="sym-469934"></a>

## EpicRtc::RefCountPtr::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 75 · prototype

```
RefCountPtr & EpicRtc::RefCountPtr::operator =(const RefCountPtr & in)
```

Комментарий исходника

```
Copy operator. Releases any object the wrapper contains and Increments the reference automatically on the new object.
@param in Object to handle reference count.
```

<a id="sym-469935"></a>

## EpicRtc::RefCountPtr::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 82 · prototype

```
RefCountPtr & EpicRtc::RefCountPtr::operator =(const RefCountPtr<BaseType> & in)
```

Комментарий исходника

```
Copy operator. Makes a copy from another RefCountPtr<BaseType> (whose element can be converted to ours).
@param in Object to handle reference count.
```

<a id="sym-469936"></a>

## EpicRtc::RefCountPtr::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 88 · prototype

```
RefCountPtr & EpicRtc::RefCountPtr::operator =(RefCountPtr && in)
```

Комментарий исходника

```
Move operator. Increments the reference automatically.
@param in Object to handle reference count.
```

<a id="sym-469937"></a>

## EpicRtc::RefCountPtr::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 95 · prototype

```
RefCountPtr & EpicRtc::RefCountPtr::operator =(RefCountPtr<BaseType> && in)
```

Комментарий исходника

```
Move operator. Takes ownership on element from other RefCountPtr<BaseType> (whose element can be converted to ours).
@param in Object to handle reference count.
```

<a id="sym-469938"></a>

## EpicRtc::RefCountPtr::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 101 · prototype

```
RefCountPtr & EpicRtc::RefCountPtr::operator =(ElementType * in)
```

Комментарий исходника

```
Add reference counted object.  Releases any object the wrapper contains. Assumes object has already had the reference count incremented.
@param in Object to handle reference count.
```

<a id="sym-469939"></a>

## EpicRtc::RefCountPtr::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 107 · prototype

```
ElementType * EpicRtc::RefCountPtr::Get() const
```

[Разбор связанной реализации](symbols-0470.md#sym-469962)

Комментарий исходника

```
Returns pointer to the object without calling AddRef.
@return pointer to the object.
```

<a id="sym-469940"></a>

## EpicRtc::RefCountPtr::GetInitReference

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 113 · prototype

```
ElementType ** EpicRtc::RefCountPtr::GetInitReference()
```

[Разбор связанной реализации](symbols-0470.md#sym-469963)

Комментарий исходника

```
Externally re-directing the internal pointer without modifying the reference
@return pointer to element pointer
```

<a id="sym-469941"></a>

## EpicRtc::RefCountPtr::Free

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 119 · prototype

```
ElementType * EpicRtc::RefCountPtr::Free()
```

[Разбор связанной реализации](symbols-0470.md#sym-469961)

Комментарий исходника

```
Clear the container's reference and returns pointer to the object without calling AddRef.
@return pointer to the object.
```

<a id="sym-469942"></a>

## EpicRtc::RefCountPtr::operator *

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 125 · prototype

```
ElementType & EpicRtc::RefCountPtr::operator *() const
```

[Разбор связанной реализации](symbols-0470.md#sym-469964)

Комментарий исходника

```
Returns reference to the object.
@return reference to the object.
```

<a id="sym-469943"></a>

## EpicRtc::RefCountPtr::operator ->

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 131 · prototype

```
ElementType * EpicRtc::RefCountPtr::operator ->() const
```

[Разбор связанной реализации](symbols-0470.md#sym-469965)

Комментарий исходника

```
Returns pointer to the object. AddRef is not called.
@return pointer to the object.
```

<a id="sym-469944"></a>

## EpicRtc::RefCountPtr::operator bool

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 137 · prototype

```
EpicRtc::RefCountPtr::operator bool() const
```

[Разбор связанной реализации](symbols-0470.md#sym-469966)

Комментарий исходника

```
Returns if the wrapper is empty or not.
@return True if wrapper is not empty.
```

<a id="sym-469945"></a>

## EpicRtc::RefCountPtr::Swap

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 143 · prototype

```
void EpicRtc::RefCountPtr::Swap(RefCountPtr & in)
```

Комментарий исходника

```
Swap the object that each container holds.
@param in The container to swap with.
```

<a id="sym-469946"></a>

## EpicRtc::RefCountPtr::operator ==

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 150 · prototype

```
bool EpicRtc::RefCountPtr::operator ==(const RefCountPtr & in) const
```

[Разбор связанной реализации](symbols-0470.md#sym-469967)

Комментарий исходника

```
Compare if pointers in the objects are the same.
@param in object to compare.
@return True if same object.
```

<a id="sym-469947"></a>

## EpicRtc::RefCountPtr::operator ==

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 157 · prototype

```
bool EpicRtc::RefCountPtr::operator ==(ElementType * in) const
```

[Разбор связанной реализации](symbols-0470.md#sym-469968)

Комментарий исходника

```
Compare if pointers in the objects are the same.
@param in object to compare.
@return True if same object.
```

<a id="sym-469948"></a>

## EpicRtc::RefCountPtr::RefCountPtr

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 164 · function

```
EpicRtc::RefCountPtr::RefCountPtr(std::nullptr_t)
```

AST · строки 164–167

```
165 Инициализирует — : _element(nullptr)
166 Пустое тело функции.
```

<a id="sym-469949"></a>

## EpicRtc::RefCountPtr::RefCountPtr

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 170 · function

```
EpicRtc::RefCountPtr::RefCountPtr(ElementType * in,bool bAddRef)
```

AST · строки 170–177

```
171 Инициализирует — : _element(in)
173 Если (_element && bAddRef)
175   Вызывает _element->AddRef()
```

<a id="sym-469950"></a>

## EpicRtc::RefCountPtr::RefCountPtr

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 180 · function

```
EpicRtc::RefCountPtr::RefCountPtr(const RefCountPtr & in)
```

AST · строки 180–187

```
181 Инициализирует — : _element(in._element)
183 Если (_element)
185   Вызывает _element->AddRef()
```

<a id="sym-469951"></a>

## EpicRtc::RefCountPtr::RefCountPtr

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 191 · function

```
EpicRtc::RefCountPtr::RefCountPtr(const RefCountPtr<BaseType> & in)
```

AST · строки 191–198

```
192 Инициализирует — : _element(in._element)
194 Если (_element)
196   Вызывает _element->AddRef()
```

<a id="sym-469952"></a>

## EpicRtc::RefCountPtr::RefCountPtr

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 201 · function

```
EpicRtc::RefCountPtr::RefCountPtr(RefCountPtr && in)
```

AST · строки 201–205

```
202 Инициализирует — : _element(in._element)
204 Записывает в in._element значение nullptr
```

<a id="sym-469953"></a>

## EpicRtc::RefCountPtr::RefCountPtr

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 209 · function

```
EpicRtc::RefCountPtr::RefCountPtr(RefCountPtr<BaseType> && in)
```

AST · строки 209–213

```
210 Инициализирует — : _element(in._element)
212 Записывает в in._element значение nullptr
```

<a id="sym-469954"></a>

## EpicRtc::RefCountPtr::~RefCountPtr

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 216 · function

```
EpicRtc::RefCountPtr::~RefCountPtr()
```

AST · строки 216–222

```
218 Если (_element)
220   Вызывает _element->Release()
```

<a id="sym-469955"></a>

## EpicRtc::RefCountPtr::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 225 · function

```
RefCountPtr<ElementType> & EpicRtc::RefCountPtr::operator =(const RefCountPtr & in)
```

Границы Ctags · строки 225–246

```
227 Если (this == &in || in._element == _element)
229   Возвращает *this
232 Объявляет — ElementType* oldElement = _element;
233 Записывает в _element значение in._element
235 Если (_element)
237   Вызывает _element->AddRef()
240 Если (oldElement)
242   Вызывает oldElement->Release()
245 Возвращает *this
```

<a id="sym-469956"></a>

## EpicRtc::RefCountPtr::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 250 · function

```
RefCountPtr<ElementType> & EpicRtc::RefCountPtr::operator =(const RefCountPtr<BaseType> & in)
```

Границы Ctags · строки 250–268

```
252 Если (in._element != _element)
254   Объявляет — ElementType* oldElement = _element;
255   Записывает в _element значение in._element
257   Если (_element)
259     Вызывает _element->AddRef()
262   Если (oldElement)
264     Вызывает oldElement->Release()
267 Возвращает *this
```

<a id="sym-469957"></a>

## EpicRtc::RefCountPtr::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 271 · function

```
RefCountPtr<ElementType> & EpicRtc::RefCountPtr::operator =(RefCountPtr && in)
```

Границы Ctags · строки 271–288

```
273 Если (this == &in || in._element == _element)
275   Возвращает *this
278 Объявляет — ElementType* oldElement = _element;
279 Записывает в _element значение in._element
280 Записывает в in._element значение nullptr
282 Если (oldElement)
284   Вызывает oldElement->Release()
287 Возвращает *this
```

<a id="sym-469958"></a>

## EpicRtc::RefCountPtr::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 292 · function

```
RefCountPtr<ElementType> & EpicRtc::RefCountPtr::operator =(RefCountPtr<BaseType> && in)
```

Границы Ctags · строки 292–306

```
294 Если (in._element != _element)
296   Объявляет — ElementType* oldElement = _element;
297   Записывает в _element значение in._element
298   Записывает в in._element значение nullptr
300   Если (oldElement)
302     Вызывает oldElement->Release()
305 Возвращает *this
```

<a id="sym-469959"></a>

## EpicRtc::RefCountPtr::operator =

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 309 · function

```
RefCountPtr<ElementType> & EpicRtc::RefCountPtr::operator =(ElementType * in)
```

Границы Ctags · строки 309–327

```
311 Если (_element != in)
313   Объявляет — ElementType* oldElement = _element;
314   Записывает в _element значение in
316   Если (_element)
318     Вызывает _element->AddRef()
321   Если (oldElement)
323     Вызывает oldElement->Release()
326 Возвращает *this
```

<a id="sym-469960"></a>

## EpicRtc::RefCountPtr::Swap

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 330 · function

```
void EpicRtc::RefCountPtr::Swap(RefCountPtr<ElementType> & in)
```

AST · строки 330–335

```
332 Объявляет — ElementType* oldElement = _element;
333 Записывает в _element значение in._element
334 Записывает в in._element значение oldElement
```

<a id="sym-469961"></a>

## EpicRtc::RefCountPtr::Free

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 338 · function

```
ElementType * EpicRtc::RefCountPtr::Free()
```

AST · строки 338–343

```
340 Объявляет — ElementType* element = _element;
341 Записывает в _element значение nullptr
342 Возвращает element
```

<a id="sym-469962"></a>

## EpicRtc::RefCountPtr::Get

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 346 · function

```
ElementType * EpicRtc::RefCountPtr::Get() const
```

AST · строки 346–349

```
348 Возвращает _element
```

<a id="sym-469963"></a>

## EpicRtc::RefCountPtr::GetInitReference

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 352 · function

```
ElementType ** EpicRtc::RefCountPtr::GetInitReference()
```

AST · строки 352–356

```
354 Записывает в *this значение nullptr
355 Возвращает &_element
```

<a id="sym-469964"></a>

## EpicRtc::RefCountPtr::operator *

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 359 · function

```
ElementType & EpicRtc::RefCountPtr::operator *() const
```

Границы Ctags · строки 359–362

```
361 Возвращает *_element
```

<a id="sym-469965"></a>

## EpicRtc::RefCountPtr::operator ->

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 365 · function

```
ElementType * EpicRtc::RefCountPtr::operator ->() const
```

AST · строки 365–368

```
367 Возвращает _element
```

<a id="sym-469966"></a>

## EpicRtc::RefCountPtr::operator bool

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 371 · function

```
EpicRtc::RefCountPtr::operator bool() const
```

Результат определяет оператор != для левого операнда _element и правого операнда nullptr.

Границы Ctags · строки 371–374

```
373 Возвращает _element != nullptr
```

<a id="sym-469967"></a>

## EpicRtc::RefCountPtr::operator ==

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 377 · function

```
bool EpicRtc::RefCountPtr::operator ==(const RefCountPtr & in) const
```

Результат определяет оператор == для левого операнда _element и правого операнда in._element.

AST · строки 377–380

```
379 Возвращает _element == in._element
```

<a id="sym-469968"></a>

## EpicRtc::RefCountPtr::operator ==

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 383 · function

```
bool EpicRtc::RefCountPtr::operator ==(ElementType * in) const
```

Результат определяет оператор == для левого операнда _element и правого операнда in.

AST · строки 383–386

```
385 Возвращает _element == in
```

<a id="sym-469969"></a>

## EpicRtc::RefCountDeleter::operator ()

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 398 · function

```
void EpicRtc::RefCountDeleter::operator ()(ElementType * ptr) const
```

AST · строки 398–404

```
400 Если (ptr)
402   Вызывает ptr->Release()
```

<a id="sym-469970"></a>

## EpicRtc::MakeRefCountPtr

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 408 · function

```
RefCountPtr<ElementType> EpicRtc::MakeRefCountPtr(Args &&...args)
```

AST · строки 408–411

```
410 Возвращает RefCountPtr<ElementType>(new ElementType(std::forward<Args>(args)...))
```

<a id="sym-469971"></a>

## std::swap

Plugins/Media/PixelStreaming2/Source/ThirdParty/EpicRtc/Include/epic_rtc_helper/memory/ref_count_ptr.h, строка 423 · function

```
void std::swap(EpicRtc::RefCountPtr<ElementType> & lhs,EpicRtc::RefCountPtr<ElementType> & rhs)
```

Передаёт управление lhs.Swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 423–426

```
425 Вызывает lhs.Swap(rhs)
```

<a id="sym-469972"></a>

## FRtspMediaPlayer::FRtspMediaPlayer

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.cpp, строка 21 · function

```
FRtspMediaPlayer::FRtspMediaPlayer(IMediaEventSink & InEventSink)
```

AST · строки 21–26

```
22 Инициализирует — : Super(InEventSink) // We always need a Samples object, even if we replace it later // FRtspMediaPlayer::GetSamples returns a reference to a FMediaSamples instance , Samples(new FMediaSamples(0, 0))
26 Пустое тело функции.
```

<a id="sym-469973"></a>

## FRtspMediaPlayer::~FRtspMediaPlayer

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.cpp, строка 28 · function

```
FRtspMediaPlayer::~FRtspMediaPlayer()
```

Передаёт управление FRtspMediaPlayer::Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает FRtspMediaPlayer::Close()
```

<a id="sym-469974"></a>

## FRtspMediaPlayer::GetPlayerFeatureFlag

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.cpp, строка 34 · function

```
bool FRtspMediaPlayer::GetPlayerFeatureFlag(EFeatureFlag InFlag) const
```

AST · строки 34–44

```
36 Если (InFlag == EFeatureFlag::AlwaysPullNewestVideoFrame || InFlag == EFeatureFlag::AllowShutdownOnClose || InFlag == EFeatureFlag::UsePlaybackTimingV2)
40   Возвращает true
43 Возвращает false
```

<a id="sym-469975"></a>

## FRtspMediaPlayer::GetPlayerPluginGUID

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.cpp, строка 46 · function

```
FGuid FRtspMediaPlayer::GetPlayerPluginGUID() const
```

AST · строки 46–49

```
48 Возвращает RtspMedia::PlayerPluginGUID
```

<a id="sym-469976"></a>

## FRtspMediaPlayer::GetTime

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.cpp, строка 51 · function

```
FTimespan FRtspMediaPlayer::GetTime() const
```

Возвращает результат FTimespan::Zero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–55

```
54 Возвращает FTimespan::Zero()
```

<a id="sym-469977"></a>

## FRtspMediaPlayer::Open

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.cpp, строка 57 · function

```
bool FRtspMediaPlayer::Open(const FString & InUrl,const IMediaOptions * InOptions)
```

AST · строки 57–109

```
59 Если (!ensureMsgf(InOptions != nullptr, TEXT("Media player open was attempted but no options were provided.")))
61   Возвращает false
64 Записывает в CurrentUrl значение InUrl
66 Вызывает UE_LOGF(LogRtspMedia, Verbose, "Reading options")
67 Объявляет — const int64 MaxQueuedVideoSamplesOption = InOptions->GetMediaOption(RtspMedia::Option::MaxQueuedVideoSamples, static_cast<int64>(RtspMedia::Default::MaxQueuedVideoSamples));
68 Записывает в Samples значение MakeUnique<FMediaSamples>(RtspMedia::Default::MaxQueuedAudioSamples, static_cast<int32>(FMath::Clamp(MaxQueuedVideoSamplesOption, 2, 16)))
70 Объявляет — const double RequestTimeoutSecondsOption = InOptions->GetMediaOption(RtspMedia::Option::RequestTimeoutSeconds, RtspMedia::Default::RequestTimeoutSeconds);
71 Объявляет — const int64 SocketBufferSizeKbOption = InOptions->GetMediaOption(RtspMedia::Option::SocketBufferSize, static_cast<int64>(RtspMedia::Default::SocketBufferSizeKb));
72 Объявляет — const int64 TransportProtocolOption = InOptions->GetMediaOption(RtspMedia::Option::TransportProtocol, static_cast<int64>(RtspMedia::Default::TransportProtocol));
73 Объявляет — const int64 JitterBufferDepthMsOption = InOptions->GetMediaOption(RtspMedia::Option::JitterBufferDepthMs, static_cast<int64>(RtspMedia::Default::JitterBufferDepthMs));
74 Объявляет — const bool bJitterBufferAutoAdjustOption = InOptions->GetMediaOption(RtspMedia::Option::JitterBufferAutoAdjust, RtspMedia::Default::bJitterBufferAutoAdjust);
75 Объявляет — const double JitterBufferObservationWindowSecondsOption = InOptions->GetMediaOption(RtspMedia::Option::JitterBufferObservationWindowSeconds, RtspMedia::Default::JitterBufferObservationWindowSeconds);
77 Записывает в RtspClientConfiguration значение MakeUnique<FRtspClientConfiguration>()
78 Записывает в RtspClientConfiguration->Url значение InUrl
79 Записывает в RtspClientConfiguration->RequestTimeoutSeconds значение static_cast<float>(FMath::Clamp(RequestTimeoutSecondsOption, 1.0, 30.0))
80 Записывает в RtspClientConfiguration->SocketBufferSizeBytes значение static_cast<int32>(FMath::Clamp(SocketBufferSizeKbOption, 128, 4096) * 1024)
81 Записывает в RtspClientConfiguration->TransportProtocol значение static_cast<FRtspTransportConfiguration::TransportProtocol>(FMath::Clamp(TransportProtocolOption, 0, 1))
82 Записывает в RtspClientConfiguration->JitterBufferDepthMs значение static_cast<uint32>(FMath::Clamp(JitterBufferDepthMsOption, 0, 5000))
83 Записывает в RtspClientConfiguration->bJitterBufferAutoAdjust значение bJitterBufferAutoAdjustOption
84 Записывает в RtspClientConfiguration->JitterBufferObservationWindowSeconds значение static_cast<float>(FMath::Clamp(JitterBufferObservationWindowSecondsOption, 30.0, 300.0))
86 Вызывает ResetRestartState()
87 Записывает в bAutoRestart значение InOptions->GetMediaOption(RtspMedia::Option::AutoReconnect, RtspMedia::Default::bAutoReconnect)
88 Объявляет — const double MinReconnectDelaySecondsOption = InOptions->GetMediaOption(RtspMedia::Option::MinReconnectDelaySeconds, static_cast<double>(RtspMedia::Default::MinReconnectDelaySeconds));
89 Записывает в MinRestartDelaySeconds значение static_cast<float>(FMath::Clamp(MinReconnectDelaySecondsOption, 1.0, 60.0))
90 Объявляет — const double MaxReconnectDelaySecondsOption = InOptions->GetMediaOption(RtspMedia::Option::MaxReconnectDelaySeconds, static_cast<double>(RtspMedia::Default::MaxReconnectDelaySeconds));
91 Записывает в MaxRestartDelaySeconds значение static_cast<float>(FMath::Clamp(MaxReconnectDelaySecondsOption, 1.0, 300.0))
92 Объявляет — const int64 MaxReconnectAttemptsOption = InOptions->GetMediaOption(RtspMedia::Option::MaxReconnectAttempts, static_cast<int64>(RtspMedia::Default::MaxReconnectAttempts));
93 Записывает в MaxRestartAttempts значение static_cast<int32>(FMath::Clamp(MaxReconnectAttemptsOption, 0, 1000))
96 Записывает в MaxFragmentBufferSizeMbOption значение InOptions->GetMediaOption(RtspMedia::Option::MaxFragmentBufferSize, static_cast<int64>(RtspMedia::Default::MaxFragmentBufferSizeMb))
97 Записывает в DecoderBufferSizeOption значение InOptions->GetMediaOption(RtspMedia::Option::DecoderBufferSize, static_cast<int64>(RtspMedia::Default::DecoderBufferSize))
98 Записывает в DecoderPollIntervalMsOption значение InOptions->GetMediaOption(RtspMedia::Option::DecoderPollIntervalMs, static_cast<int64>(RtspMedia::Default::DecoderPollIntervalMs))
99 Записывает в bProvideCpuBufferOption значение InOptions->GetMediaOption(RtspMedia::Option::ProvideCpuBuffer, RtspMedia::Default::bProvideCpuBuffer)
101 Вызывает ResetClient()
102 Вызывает ResetDecoder()
106 Вызывает InitializeClient()
108 Возвращает true
```

<a id="sym-469978"></a>

## FRtspMediaPlayer::TickInput

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.cpp, строка 111 · function

```
void FRtspMediaPlayer::TickInput(FTimespan InDeltaTime,FTimespan InTimecode)
```

AST · строки 111–129

```
113 Если (bAutoRestart)
115   Если (RestartCountdownSeconds > 0.0f)
117     Обновляет RestartCountdownSeconds операцией -= с static_cast<float>(InDeltaTime.GetTotalSeconds())
119     Если (RestartCountdownSeconds <= 0.0f)
121       Записывает в RestartCountdownSeconds значение 0.0f
122       Вызывает ResetClient()
123       Вызывает InitializeClient()
128 Вызывает FStreamingMediaPlayerBase::TickInput(InDeltaTime, InTimecode)
```

<a id="sym-469979"></a>

## FRtspMediaPlayer::Close

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.cpp, строка 131 · function

```
void FRtspMediaPlayer::Close()
```

AST · строки 131–153

```
133 Если (CurrentState == EMediaState::Closed)
135   Завершает вызов без значения
138 Вызывает UE_LOGF(LogRtspMedia, Log, "Closing media player")
140 Вызывает ResetRestartState()
142 Записывает в CurrentState значение EMediaState::Closed
143 Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaClosed)
145 Если (Samples.IsValid())
148   Вызывает Samples->FlushSamples()
151 Вызывает ResetClient()
152 Вызывает ResetDecoder()
```

<a id="sym-469980"></a>

## FRtspMediaPlayer::GetSamples

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.cpp, строка 155 · function

```
IMediaSamples & FRtspMediaPlayer::GetSamples()
```

Границы Ctags · строки 155–158

```
157 Возвращает *Samples
```

<a id="sym-469981"></a>

## FRtspMediaPlayer::GetVideoTrackFormat

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.cpp, строка 160 · function

```
bool FRtspMediaPlayer::GetVideoTrackFormat(int32 InTrackIndex,int32 InFormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

AST · строки 160–173

```
162 Если (InTrackIndex == 0 && InFormatIndex == 0 && NumVideoTracks > 0)
164   Объявляет — const float FrameRate = RtpDecoder.IsValid() ? static_cast<float>(RtpDecoder->GetFrameRate()) : 30.0f;
165   Записывает в OutFormat.Dim значение FIntPoint(VideoFormatWidth, VideoFormatHeight)
166   Записывает в OutFormat.FrameRate значение FrameRate
167   Записывает в OutFormat.FrameRates значение TRange<float>(FrameRate)
168   Записывает в OutFormat.TypeName значение TEXT("H.264")
169   Возвращает true
172 Возвращает false
```

<a id="sym-469982"></a>

## FRtspMediaPlayer::HandleOnClientStateChanged

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.cpp, строка 175 · function

```
void FRtspMediaPlayer::HandleOnClientStateChanged(ERtspClientState InNewState,ERtspClientState InOldState)
```

AST · строки 175–205

```
177 Выбор ветви — switch (InNewState)
179   Ветка ERtspClientState::Playing
180     Если (!RtpDecoder.IsValid() || !RtpDecoder->Start())
182       Вызывает UE_LOGF(LogRtspMedia, Error, "Failed to start RTP decoder")
183       Вызывает SetState(EMediaState::Error)
184       Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaOpenFailed)
186       Вызывает Close()
188     Иначе
190       Записывает в CurrentStatus значение EMediaStatus::None
191       Записывает в CurrentState значение EMediaState::Playing
192       Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::PlaybackResumed)
193       Вызывает ResetRestartState()
195     Выходит из ближайшего цикла или switch — break;
196   Ветка ERtspClientState::Setup
197     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaOpened)
198     Выходит из ближайшего цикла или switch — break;
199   Ветка ERtspClientState::Error
200     Вызывает HandlePlayerError()
201     Выходит из ближайшего цикла или switch — break;
202   Ветка default
203     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-469983"></a>

## FRtspMediaPlayer::HandleOnRtpPacketReceived

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.cpp, строка 208 · function

```
void FRtspMediaPlayer::HandleOnRtpPacketReceived(FRtpPacket InPacket)
```

AST · строки 208–217

```
210 Если (!RtpDecoder.IsValid())
212   Вызывает UE_LOGF(LogRtspMedia, Verbose, "RTP decoder was not available when packet was received")
213   Завершает вызов без значения
216 Вызывает RtpDecoder->EnqueuePacket(MoveTemp(InPacket))
```

<a id="sym-469984"></a>

## FRtspMediaPlayer::HandleOnSdpSessionReceived

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.cpp, строка 219 · function

```
void FRtspMediaPlayer::HandleOnSdpSessionReceived(const FSdpSession & Session)
```

AST · строки 219–266

```
221 Вызывает UE_LOGF(LogRtspMedia, Verbose, "SDP received")
223 Если (!Session.HasVideo())
225   Вызывает UE_LOGF(LogRtspMedia, Error, "No video track present within SDP session")
226   Вызывает HandlePlayerError()
227   Завершает вызов без значения
231 Записывает в NumVideoTracks значение 1
234 Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::TracksChanged)
239 Вызывает ResetDecoder()
242 Объявляет — const int64 MaxFragmentBufferSize = FMath::Clamp(MaxFragmentBufferSizeMbOption, 2, 64) * 1024 * 1024;
243 Объявляет — const int64 DecoderBufferSize = FMath::Clamp(DecoderBufferSizeOption, 1, 16);
244 Объявляет — const uint32 DecoderPollIntervalMs = static_cast<uint32>(FMath::Clamp(DecoderPollIntervalMsOption, 1, 10));
245 Записывает в RtpDecoder значение MakeUnique<FRtpDecoder>()
246 Если (!RtpDecoder->Initialize( Samples.Get(), Session, MaxFragmentBufferSize, DecoderBufferSize, DecoderPollIntervalMs, bProvideCpuBufferOption))
254   Вызывает UE_LOGF(LogRtspMedia, Error, "Failed to initialise decoder")
255   Вызывает SetState(EMediaState::Error)
256   Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaOpenFailed)
257   Вызывает Close()
259 Иначе
262   Вызывает RtpDecoder->OnVideoDimensions.BindSP(this, &FRtspMediaPlayer::HandleOnVideoDimensions)
263   Вызывает RtpDecoder->OnDecoderError.BindSP(this, &FRtspMediaPlayer::HandleOnDecoderError)
```

<a id="sym-469985"></a>

## FRtspMediaPlayer::HandleOnVideoDimensions

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.cpp, строка 268 · function

```
void FRtspMediaPlayer::HandleOnVideoDimensions(int32 InWidth,int32 InHeight)
```

AST · строки 268–282

```
270 Вызывает UE_LOGF(LogRtspMedia, Verbose, "Player was provided with updated video dimensions. Width: %d Height: %d", InWidth, InHeight)
272 Объявляет — TWeakPtr<FRtspMediaPlayer> WeakSelf = AsWeak();
273 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakSelf, InWidth, InHeight] { const TSharedPtr<FRtspMediaPlayer> Player = WeakSelf.Pin(); if (Player.IsValid()) { Player->VideoFormatWidth = InWidth; Player->VideoFormatHeight = InHeight; } })
```

<a id="sym-469986"></a>

## FRtspMediaPlayer::HandleOnVideoDimensions::__anon910af4c20102

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.cpp, строка 274 · function

```
FRtspMediaPlayer::HandleOnVideoDimensions::__anon910af4c20102
```

Лямбда AST · строки 274–281

```
273 Захват лямбды — [WeakSelf, InWidth, InHeight]
275 Объявляет — const TSharedPtr<FRtspMediaPlayer> Player = WeakSelf.Pin();
276 Если (Player.IsValid())
278   Записывает в Player->VideoFormatWidth значение InWidth
279   Записывает в Player->VideoFormatHeight значение InHeight
```

<a id="sym-469987"></a>

## FRtspMediaPlayer::HandleOnDecoderError

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.cpp, строка 284 · function

```
void FRtspMediaPlayer::HandleOnDecoderError()
```

AST · строки 284–295

```
286 Объявляет — TWeakPtr<FRtspMediaPlayer> WeakSelf = AsWeak();
287 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakSelf] { const TSharedPtr<FRtspMediaPlayer> Player = WeakSelf.Pin(); if (Player.IsValid()) { Player->HandlePlayerError(); } })
```

<a id="sym-469988"></a>

## FRtspMediaPlayer::HandleOnDecoderError::__anon910af4c20202

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.cpp, строка 288 · function

```
FRtspMediaPlayer::HandleOnDecoderError::__anon910af4c20202
```

Лямбда AST · строки 288–294

```
287 Захват лямбды — [WeakSelf]
289 Объявляет — const TSharedPtr<FRtspMediaPlayer> Player = WeakSelf.Pin();
290 Если (Player.IsValid())
292   Вызывает Player->HandlePlayerError()
```

<a id="sym-469989"></a>

## FRtspMediaPlayer::ResetClient

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.cpp, строка 297 · function

```
void FRtspMediaPlayer::ResetClient()
```

AST · строки 297–308

```
299 Если (RtspClient.IsValid())
301   Вызывает RtspClient->OnStateChanged.Unbind()
302   Вызывает RtspClient->OnSdpSessionReceived.Unbind()
303   Вызывает RtspClient->OnRtpPacketReceived.Unbind()
305   Вызывает RtspClient->Disconnect()
306   Вызывает RtspClient.Reset()
```

<a id="sym-469990"></a>

## FRtspMediaPlayer::ResetDecoder

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.cpp, строка 310 · function

```
void FRtspMediaPlayer::ResetDecoder()
```

AST · строки 310–319

```
312 Если (RtpDecoder.IsValid())
314   Вызывает RtpDecoder->OnDecoderError.Unbind()
315   Вызывает RtpDecoder->OnVideoDimensions.Unbind()
316   Вызывает RtpDecoder->Shutdown()
317   Вызывает RtpDecoder.Reset()
```

<a id="sym-469991"></a>

## FRtspMediaPlayer::ResetRestartState

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.cpp, строка 321 · function

```
void FRtspMediaPlayer::ResetRestartState()
```

AST · строки 321–325

```
323 Записывает в RestartAttempts значение 0
324 Записывает в RestartCountdownSeconds значение 0.0f
```

<a id="sym-469992"></a>

## FRtspMediaPlayer::InitializeClient

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.cpp, строка 327 · function

```
void FRtspMediaPlayer::InitializeClient()
```

AST · строки 327–349

```
329 Вызывает UE_LOGF(LogRtspMedia, Verbose, "Initialising RTSP Client")
331 Записывает в RtspClient значение MakeUnique<FRtspClient>()
333 Вызывает RtspClient->OnSdpSessionReceived.BindSP(this, &FRtspMediaPlayer::HandleOnSdpSessionReceived)
334 Вызывает RtspClient->OnStateChanged.BindSP(this, &FRtspMediaPlayer::HandleOnClientStateChanged)
335 Вызывает RtspClient->OnRtpPacketReceived.BindSP(this, &FRtspMediaPlayer::HandleOnRtpPacketReceived)
337 Если (RtspClient->Initialize(*RtspClientConfiguration))
339   Записывает в CurrentStatus значение EMediaStatus::Connecting
340   Записывает в CurrentState значение EMediaState::Preparing
341   Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaConnecting)
343 Иначе
345   Записывает в CurrentStatus значение EMediaStatus::None
346   Записывает в CurrentState значение EMediaState::Error
347   Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaOpenFailed)
```

<a id="sym-469993"></a>

## FRtspMediaPlayer::HandlePlayerError

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.cpp, строка 351 · function

```
void FRtspMediaPlayer::HandlePlayerError()
```

AST · строки 351–374

```
353 Если (CurrentState == EMediaState::Closed)
355   Завершает вызов без значения
358 Вызывает ResetClient()
360 Если (bAutoRestart && (MaxRestartAttempts == 0 || RestartAttempts < MaxRestartAttempts))
362   Вызывает ScheduleRestart()
363   Завершает вызов без значения
366 Если (RestartAttempts >= MaxRestartAttempts)
368   Вызывает UE_LOGF(LogRtspMedia, Warning, "Reached the max number of client restart attempts (%d). Stopping.", MaxRestartAttempts)
371 Записывает в CurrentStatus значение EMediaStatus::None
372 Записывает в CurrentState значение EMediaState::Error
373 Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaOpenFailed)
```

<a id="sym-469994"></a>

## FRtspMediaPlayer::ScheduleRestart

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.cpp, строка 380 · function

```
void FRtspMediaPlayer::ScheduleRestart()
```

AST · строки 380–400

```
385 Объявляет — const float ScaleFactor = MaxRestartAttempts > 0 ? static_cast<float>(MaxRestartAttempts) : 10.0f;
387 Объявляет — const float Progress = FMath::Min(static_cast<float>(RestartAttempts) / ScaleFactor, 1.0f);
389 Объявляет — const float Delay = FMath::InterpEaseIn(MinRestartDelaySeconds, MaxRestartDelaySeconds, Progress, 3.0f);
392 Записывает в RestartCountdownSeconds значение Delay + FMath::FRandRange(0.0f, 1.0f)
393 Операция — RestartAttempts++
395 Вызывает UE_LOGF(LogRtspMedia, Log, "Restarting RTSP client in %.1f seconds. Attempt number %d", RestartCountdownSeconds, RestartAttempts)
397 Записывает в CurrentStatus значение EMediaStatus::Connecting
398 Записывает в CurrentState значение EMediaState::Preparing
399 Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaConnecting)
```

<a id="sym-469995"></a>

## FRtspMediaPlayer::FRtspMediaPlayer

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.h, строка 24 · prototype

```
FRtspMediaPlayer::FRtspMediaPlayer(IMediaEventSink & InEventSink)
```

[Разбор связанной реализации](symbols-0470.md#sym-469972)

<a id="sym-469996"></a>

## FRtspMediaPlayer::Close

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.h, строка 28 · prototype

```
void FRtspMediaPlayer::Close()
```

[Разбор связанной реализации](symbols-0470.md#sym-469979)

Комментарий исходника

```
~ Begin IMediaPlayer
```

<a id="sym-469997"></a>

## FRtspMediaPlayer::GetSamples

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.h, строка 29 · prototype

```
IMediaSamples & FRtspMediaPlayer::GetSamples()
```

[Разбор связанной реализации](symbols-0470.md#sym-469980)

<a id="sym-469998"></a>

## FRtspMediaPlayer::GetPlayerFeatureFlag

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.h, строка 30 · prototype

```
bool FRtspMediaPlayer::GetPlayerFeatureFlag(EFeatureFlag InFlag) const
```

[Разбор связанной реализации](symbols-0470.md#sym-469974)

<a id="sym-469999"></a>

## FRtspMediaPlayer::GetPlayerPluginGUID

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.h, строка 31 · prototype

```
FGuid FRtspMediaPlayer::GetPlayerPluginGUID() const
```

[Разбор связанной реализации](symbols-0470.md#sym-469975)

<a id="sym-470000"></a>

## FRtspMediaPlayer::GetTime

Plugins/Media/RTSPMedia/Source/RTSPMedia/Private/Player/RtspMediaPlayer.h, строка 32 · prototype

```
FTimespan FRtspMediaPlayer::GetTime() const
```

[Разбор связанной реализации](symbols-0470.md#sym-469976)


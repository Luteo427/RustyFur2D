# Записи 468001–469000

[По модулям](README.md) · [Предыдущий том](symbols-0468.md) · [Следующий том](symbols-0470.md)

<a id="sym-468001"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::SetVideoProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 53 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::SetVideoProducer(TSharedPtr<IPixelStreaming2VideoProducer> Input)
```

[Разбор связанной реализации](symbols-0468.md#sym-467888)

<a id="sym-468002"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::GetVideoProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 54 · prototype

```
TWeakPtr<IPixelStreaming2VideoProducer> UE::PixelStreaming2::FEpicRtcStreamer::GetVideoProducer()
```

[Разбор связанной реализации](symbols-0468.md#sym-467889)

<a id="sym-468003"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::AddAudioProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 56 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::AddAudioProducer(TSharedPtr<IPixelStreaming2AudioProducer> AudioProducer)
```

[Разбор связанной реализации](symbols-0468.md#sym-467890)

<a id="sym-468004"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::RemoveAudioProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 57 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::RemoveAudioProducer(TSharedPtr<IPixelStreaming2AudioProducer> AudioProducer)
```

[Разбор связанной реализации](symbols-0468.md#sym-467891)

<a id="sym-468005"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::GetAudioProducers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 58 · prototype

```
TArray<TWeakPtr<IPixelStreaming2AudioProducer>> UE::PixelStreaming2::FEpicRtcStreamer::GetAudioProducers()
```

[Разбор связанной реализации](symbols-0468.md#sym-467892)

<a id="sym-468006"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::SetConnectionURL

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 60 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::SetConnectionURL(const FString & InConnectionURL)
```

[Разбор связанной реализации](symbols-0468.md#sym-467894)

<a id="sym-468007"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::GetConnectionURL

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 61 · prototype

```
FString UE::PixelStreaming2::FEpicRtcStreamer::GetConnectionURL()
```

[Разбор связанной реализации](symbols-0468.md#sym-467895)

<a id="sym-468008"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::GetId

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 63 · function

```
FString UE::PixelStreaming2::FEpicRtcStreamer::GetId()
```

AST · строки 63–63

```
63 Возвращает StreamerId
```

<a id="sym-468009"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::IsConnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 64 · function

```
bool UE::PixelStreaming2::FEpicRtcStreamer::IsConnected()
```

Результат определяет оператор == для левого операнда StreamState и правого операнда EStreamState::Connected.

AST · строки 64–64

```
64 Возвращает StreamState == EStreamState::Connected
```

<a id="sym-468010"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::StartStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 65 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::StartStreaming()
```

[Разбор связанной реализации](symbols-0468.md#sym-467896)

<a id="sym-468011"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::StopStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 66 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::StopStreaming()
```

[Разбор связанной реализации](symbols-0468.md#sym-467897)

<a id="sym-468012"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::IsStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 67 · function

```
bool UE::PixelStreaming2::FEpicRtcStreamer::IsStreaming() const
```

AST · строки 67–67

```
67 Возвращает StreamState == EStreamState::Connected || StreamState == EStreamState::Connecting
```

<a id="sym-468013"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnPreConnection

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 69 · prototype

```
FPreConnectionEvent & UE::PixelStreaming2::FEpicRtcStreamer::OnPreConnection()
```

[Разбор связанной реализации](symbols-0468.md#sym-467904)

<a id="sym-468014"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnStreamingStarted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 70 · prototype

```
FStreamingStartedEvent & UE::PixelStreaming2::FEpicRtcStreamer::OnStreamingStarted()
```

[Разбор связанной реализации](symbols-0468.md#sym-467905)

<a id="sym-468015"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnStreamingStopped

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 71 · prototype

```
FStreamingStoppedEvent & UE::PixelStreaming2::FEpicRtcStreamer::OnStreamingStopped()
```

[Разбор связанной реализации](symbols-0468.md#sym-467906)

<a id="sym-468016"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::ForceKeyFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 73 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::ForceKeyFrame()
```

[Разбор связанной реализации](symbols-0468.md#sym-467907)

<a id="sym-468017"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::FreezeStream

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 75 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::FreezeStream(UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-0468.md#sym-467908)

<a id="sym-468018"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::UnfreezeStream

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 76 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::UnfreezeStream()
```

[Разбор связанной реализации](symbols-0468.md#sym-467909)

<a id="sym-468019"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::SendAllPlayersMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 78 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::SendAllPlayersMessage(FString MessageType,const FString & Descriptor)
```

[Разбор связанной реализации](symbols-0468.md#sym-467910)

<a id="sym-468020"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::SendPlayerMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 79 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::SendPlayerMessage(FString PlayerId,FString MessageType,const FString & Descriptor)
```

[Разбор связанной реализации](symbols-0468.md#sym-467912)

<a id="sym-468021"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::SendFileData

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 80 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::SendFileData(const TArray64<uint8> & ByteData,FString & MimeType,FString & FileExtension)
```

[Разбор связанной реализации](symbols-0468.md#sym-467913)

<a id="sym-468022"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::KickPlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 81 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::KickPlayer(FString PlayerId)
```

[Разбор связанной реализации](symbols-0468.md#sym-467915)

<a id="sym-468023"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::GetConnectedPlayers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 82 · prototype

```
TArray<FString> UE::PixelStreaming2::FEpicRtcStreamer::GetConnectedPlayers()
```

[Разбор связанной реализации](symbols-0468.md#sym-467916)

<a id="sym-468024"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::GetInputHandler

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 84 · function

```
TWeakPtr<IPixelStreaming2InputHandler> UE::PixelStreaming2::FEpicRtcStreamer::GetInputHandler()
```

AST · строки 84–84

```
84 Возвращает InputHandler
```

<a id="sym-468025"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::SetInputHandler

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 85 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::SetInputHandler(TSharedPtr<IPixelStreaming2InputHandler> Handler)
```

[Разбор связанной реализации](symbols-0468.md#sym-467917)

<a id="sym-468026"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::GetPeerAudioSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 87 · prototype

```
TWeakPtr<IPixelStreaming2AudioSink> UE::PixelStreaming2::FEpicRtcStreamer::GetPeerAudioSink(FString PlayerId)
```

[Разбор связанной реализации](symbols-0468.md#sym-467928)

<a id="sym-468027"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::GetUnlistenedAudioSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 88 · prototype

```
TWeakPtr<IPixelStreaming2AudioSink> UE::PixelStreaming2::FEpicRtcStreamer::GetUnlistenedAudioSink()
```

[Разбор связанной реализации](symbols-0468.md#sym-467929)

<a id="sym-468028"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::GetPeerVideoSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 89 · prototype

```
TWeakPtr<IPixelStreaming2VideoSink> UE::PixelStreaming2::FEpicRtcStreamer::GetPeerVideoSink(FString PlayerId)
```

[Разбор связанной реализации](symbols-0468.md#sym-467931)

<a id="sym-468029"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::GetUnwatchedVideoSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 90 · prototype

```
TWeakPtr<IPixelStreaming2VideoSink> UE::PixelStreaming2::FEpicRtcStreamer::GetUnwatchedVideoSink()
```

[Разбор связанной реализации](symbols-0468.md#sym-467932)

<a id="sym-468030"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::SetConfigOption

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 92 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::SetConfigOption(const FName & OptionName,const FString & Value)
```

[Разбор связанной реализации](symbols-0468.md#sym-467934)

<a id="sym-468031"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::GetConfigOption

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 93 · prototype

```
bool UE::PixelStreaming2::FEpicRtcStreamer::GetConfigOption(const FName & OptionName,FString & OutValue)
```

[Разбор связанной реализации](symbols-0468.md#sym-467935)

<a id="sym-468032"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::PlayerRequestsBitrate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 95 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::PlayerRequestsBitrate(FString PlayerId,int MinBitrate,int MaxBitrate)
```

[Разбор связанной реализации](symbols-0468.md#sym-467936)

<a id="sym-468033"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::RefreshStreamBitrate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 97 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::RefreshStreamBitrate()
```

[Разбор связанной реализации](symbols-0468.md#sym-467937)

<a id="sym-468034"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::ForEachPlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 99 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::ForEachPlayer(const TFunction<void (FString,TSharedPtr<FPlayerContext>)> & Func)
```

[Разбор связанной реализации](symbols-0468.md#sym-467938)

<a id="sym-468035"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnProtocolUpdated

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 103 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnProtocolUpdated()
```

[Разбор связанной реализации](symbols-0468.md#sym-467883)

Комментарий исходника

```
own methods
```

<a id="sym-468036"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::ConsumeStats

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 104 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::ConsumeStats(FString PlayerId,FName StatName,float StatValue)
```

[Разбор связанной реализации](symbols-0468.md#sym-467939)

<a id="sym-468037"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::DeletePlayerSession

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 105 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::DeletePlayerSession(FString PlayerId)
```

[Разбор связанной реализации](symbols-0468.md#sym-467940)

<a id="sym-468038"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::DeleteAllPlayerSessions

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 106 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::DeleteAllPlayerSessions()
```

[Разбор связанной реализации](symbols-0468.md#sym-467942)

<a id="sym-468039"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::SendInitialSettings

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 107 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::SendInitialSettings(FString PlayerId) const
```

[Разбор связанной реализации](symbols-0468.md#sym-467955)

<a id="sym-468040"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::SendProtocol

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 108 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::SendProtocol(FString PlayerId) const
```

[Разбор связанной реализации](symbols-0468.md#sym-467956)

<a id="sym-468041"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::SendPeerControllerMessages

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 109 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::SendPeerControllerMessages(FString PlayerId) const
```

[Разбор связанной реализации](symbols-0468.md#sym-467957)

<a id="sym-468042"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::SendLatencyReport

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 110 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::SendLatencyReport(FString PlayerId) const
```

[Разбор связанной реализации](symbols-0468.md#sym-467958)

<a id="sym-468043"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::HandleRelayStatusMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 111 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::HandleRelayStatusMessage(const uint8_t * Data,uint32_t Size,EpicRtcDataTrackInterface * DataTrack)
```

[Разбор связанной реализации](symbols-0468.md#sym-467960)

<a id="sym-468044"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::TriggerMouseLeave

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 112 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::TriggerMouseLeave(FString InStreamerId)
```

[Разбор связанной реализации](symbols-0468.md#sym-467961)

<a id="sym-468045"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::GetAudioStreamID

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 113 · prototype

```
FUtf8String UE::PixelStreaming2::FEpicRtcStreamer::GetAudioStreamID()
```

[Разбор связанной реализации](symbols-0468.md#sym-467970)

<a id="sym-468046"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::GetVideoStreamID

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 114 · prototype

```
FUtf8String UE::PixelStreaming2::FEpicRtcStreamer::GetVideoStreamID()
```

[Разбор связанной реализации](symbols-0468.md#sym-467971)

<a id="sym-468047"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnDataTrackOpen

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 117 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnDataTrackOpen(FString PlayerId)
```

[Разбор связанной реализации](symbols-0468.md#sym-467943)

Комментарий исходника

```
Function called on track events. Handles broadcasting of delegates and any other logic not related to the track itself (ie sending protocol)
```

<a id="sym-468048"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnDataTrackClosed

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 118 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnDataTrackClosed(FString PlayerId)
```

[Разбор связанной реализации](symbols-0468.md#sym-467945)

<a id="sym-468049"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnAudioTrackOpen

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 119 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnAudioTrackOpen(FString PlayerId,bool bIsRemote)
```

[Разбор связанной реализации](symbols-0468.md#sym-467949)

<a id="sym-468050"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnAudioTrackClosed

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 120 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnAudioTrackClosed(FString PlayerId,bool bIsRemote)
```

[Разбор связанной реализации](symbols-0468.md#sym-467950)

<a id="sym-468051"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnVideoTrackOpen

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 121 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnVideoTrackOpen(FString PlayerId,bool bIsRemote)
```

[Разбор связанной реализации](symbols-0468.md#sym-467952)

<a id="sym-468052"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnVideoTrackClosed

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 122 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnVideoTrackClosed(FString PlayerId,bool bIsRemote)
```

[Разбор связанной реализации](symbols-0468.md#sym-467953)

<a id="sym-468053"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::CloseAudioTrack

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 123 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::CloseAudioTrack(const TSharedPtr<FPlayerContext> & Participant,FString PlayerId,bool bIsRemote)
```

[Разбор связанной реализации](symbols-0468.md#sym-467951)

<a id="sym-468054"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::CloseDataTrack

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 124 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::CloseDataTrack(const TSharedPtr<FPlayerContext> & Participant,FString PlayerId)
```

[Разбор связанной реализации](symbols-0468.md#sym-467946)

<a id="sym-468055"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::CloseVideoTrack

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 125 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::CloseVideoTrack(const TSharedPtr<FPlayerContext> & Participant,FString PlayerId,bool bIsRemote)
```

[Разбор связанной реализации](symbols-0468.md#sym-467954)

<a id="sym-468056"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnStatsReady

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 127 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnStatsReady(const FString & PlayerId,const EpicRtcConnectionStats & ConnectionStats)
```

[Разбор связанной реализации](symbols-0468.md#sym-467898)

<a id="sym-468057"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnFrameCapturerCreated

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 128 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnFrameCapturerCreated()
```

[Разбор связанной реализации](symbols-0468.md#sym-467899)

<a id="sym-468058"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnUIInteraction

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 129 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnUIInteraction(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0468.md#sym-467900)

<a id="sym-468059"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnSendMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 130 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnSendMessage(FString MessageName,FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0468.md#sym-467902)

<a id="sym-468060"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::GetBitrates

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 131 · prototype

```
EpicRtcBitrate UE::PixelStreaming2::FEpicRtcStreamer::GetBitrates(bool bIncludeStartBitrate) const
```

[Разбор связанной реализации](symbols-0468.md#sym-467903)

<a id="sym-468061"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::FindPlayerFromTrack

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 134 · function

```
bool UE::PixelStreaming2::FEpicRtcStreamer::FindPlayerFromTrack(T Track,FString & OutPlayerId)
```

AST · строки 134–175

```
136 Записывает в OutPlayerId значение ""
137 Если (std::is_same_v<T, EpicRtcVideoTrackInterface*>)
139   Объявляет — FString* FoundPlayerId = VideoTrackPlayerIdMap.Find(reinterpret_cast<uintptr_t>(Track));
140   Если (FoundPlayerId)
142     Записывает в OutPlayerId значение *FoundPlayerId
145 Иначе
145   Если (std::is_same_v<T, EpicRtcAudioTrackInterface*>)
147     Объявляет — FString* FoundPlayerId = AudioTrackPlayerIdMap.Find(reinterpret_cast<uintptr_t>(Track));
148     Если (FoundPlayerId)
150       Записывает в OutPlayerId значение *FoundPlayerId
153   Иначе
153     Если (std::is_same_v<T, EpicRtcDataTrackInterface*>)
155       Объявляет — FString DataTrackId = ToString(Track->GetId());
156       Вызывает Participants->ApplyUntil([DataTrackId, &OutPlayerId](FString PlayerId, TSharedPtr<FPlayerContext> Participant) { if (Participant->DataTrack) { FString TrackId = ToString(Participant->DataTrack->GetTrackId()); if (TrackId == DataTrackId) { OutPlayerId = PlayerId; return true; } } return false; })
169     Иначе
171       Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "FindPlayerFromTrack using unknown type. Ensure you're using a track interface pointer")
174 Возвращает !OutPlayerId.IsEmpty()
```

<a id="sym-468062"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::FindPlayerFromTrack::__anoneb0be5b50102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 156 · function

```
UE::PixelStreaming2::FEpicRtcStreamer::FindPlayerFromTrack::__anoneb0be5b50102(FString PlayerId, TSharedPtr<FPlayerContext> Participant)
```

Лямбда AST · строки 156–167

```
156 Захват лямбды — [DataTrackId, &OutPlayerId]
157 Если (Participant->DataTrack)
159   Объявляет — FString TrackId = ToString(Participant->DataTrack->GetTrackId());
160   Если (TrackId == DataTrackId)
162     Записывает в OutPlayerId значение PlayerId
163     Возвращает true
166 Возвращает false
```

<a id="sym-468063"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnSessionStateUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 221 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnSessionStateUpdate(const EpicRtcSessionState StateUpdate)
```

[Разбор связанной реализации](symbols-0468.md#sym-467964)

Комментарий исходника

```
Begin IPixelStreaming2SessionObserver
```

<a id="sym-468064"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnSessionErrorUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 222 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnSessionErrorUpdate(const EpicRtcErrorCode ErrorUpdate)
```

[Разбор связанной реализации](symbols-0468.md#sym-467967)

<a id="sym-468065"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnSessionRoomsAvailableUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 223 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnSessionRoomsAvailableUpdate(EpicRtcStringArrayInterface * RoomsList)
```

[Разбор связанной реализации](symbols-0468.md#sym-467968)

<a id="sym-468066"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnRoomStateUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 227 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnRoomStateUpdate(const EpicRtcRoomState State)
```

[Разбор связанной реализации](symbols-0468.md#sym-467969)

Комментарий исходника

```
Begin IPixelStreaming2RoomObserver
```

<a id="sym-468067"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnRoomJoinedUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 228 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnRoomJoinedUpdate(EpicRtcParticipantInterface * Participant)
```

[Разбор связанной реализации](symbols-0468.md#sym-467972)

<a id="sym-468068"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnRoomLeftUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 229 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnRoomLeftUpdate(const EpicRtcStringView ParticipantId)
```

[Разбор связанной реализации](symbols-0468.md#sym-467974)

<a id="sym-468069"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnAudioTrackUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 230 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnAudioTrackUpdate(EpicRtcParticipantInterface * Participant,EpicRtcAudioTrackInterface * AudioTrack)
```

[Разбор связанной реализации](symbols-0468.md#sym-467975)

<a id="sym-468070"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnVideoTrackUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 231 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnVideoTrackUpdate(EpicRtcParticipantInterface * Participant,EpicRtcVideoTrackInterface * VideoTrack)
```

[Разбор связанной реализации](symbols-0468.md#sym-467976)

<a id="sym-468071"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnDataTrackUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 232 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnDataTrackUpdate(EpicRtcParticipantInterface * Participant,EpicRtcDataTrackInterface * DataTrack)
```

[Разбор связанной реализации](symbols-0468.md#sym-467977)

<a id="sym-468072"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnLocalSdpUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 233 · prototype

```
EpicRtcSdpInterface * UE::PixelStreaming2::FEpicRtcStreamer::OnLocalSdpUpdate(EpicRtcParticipantInterface * Participant,EpicRtcSdpInterface * Sdp)
```

[Разбор связанной реализации](symbols-0468.md#sym-467978)

<a id="sym-468073"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnRemoteSdpUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 234 · prototype

```
EpicRtcSdpInterface * UE::PixelStreaming2::FEpicRtcStreamer::OnRemoteSdpUpdate(EpicRtcParticipantInterface * Participant,EpicRtcSdpInterface * Sdp)
```

[Разбор связанной реализации](symbols-0468.md#sym-467979)

<a id="sym-468074"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnRoomErrorUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 235 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnRoomErrorUpdate(const EpicRtcErrorCode Error)
```

[Разбор связанной реализации](symbols-0468.md#sym-467980)

<a id="sym-468075"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnAudioTrackMuted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 239 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnAudioTrackMuted(EpicRtcAudioTrackInterface * AudioTrack,EpicRtcBool bIsMuted)
```

[Разбор связанной реализации](symbols-0468.md#sym-467981)

Комментарий исходника

```
Begin IPixelStreaming2AudioTrackObserver
```

<a id="sym-468076"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnAudioTrackFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 240 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnAudioTrackFrame(EpicRtcAudioTrackInterface * AudioTrack,const EpicRtcAudioFrame & Frame)
```

[Разбор связанной реализации](symbols-0468.md#sym-467982)

<a id="sym-468077"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnAudioTrackState

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 241 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnAudioTrackState(EpicRtcAudioTrackInterface * AudioTrack,const EpicRtcTrackState State)
```

[Разбор связанной реализации](symbols-0468.md#sym-467983)

<a id="sym-468078"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnVideoTrackMuted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 245 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnVideoTrackMuted(EpicRtcVideoTrackInterface * VideoTrack,EpicRtcBool bIsMuted)
```

[Разбор связанной реализации](symbols-0468.md#sym-467984)

Комментарий исходника

```
Begin IPixelStreaming2VideoTrackObserver
```

<a id="sym-468079"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnVideoTrackFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 246 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnVideoTrackFrame(EpicRtcVideoTrackInterface * VideoTrack,const EpicRtcVideoFrame & Frame)
```

[Разбор связанной реализации](symbols-0468.md#sym-467985)

<a id="sym-468080"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnVideoTrackState

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 247 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnVideoTrackState(EpicRtcVideoTrackInterface * VideoTrack,const EpicRtcTrackState State)
```

[Разбор связанной реализации](symbols-0468.md#sym-467986)

<a id="sym-468081"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnVideoTrackEncodedFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 248 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnVideoTrackEncodedFrame(EpicRtcStringView ParticipantId,EpicRtcVideoTrackInterface * VideoTrack,const EpicRtcEncodedVideoFrame & EncodedFrame)
```

[Разбор связанной реализации](symbols-0468.md#sym-467987)

<a id="sym-468082"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::Enabled

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 249 · prototype

```
EpicRtcBool UE::PixelStreaming2::FEpicRtcStreamer::Enabled() const
```

[Разбор связанной реализации](symbols-0468.md#sym-467988)

<a id="sym-468083"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnDataTrackState

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 253 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnDataTrackState(EpicRtcDataTrackInterface * DataTrack,const EpicRtcTrackState State)
```

[Разбор связанной реализации](symbols-0468.md#sym-467989)

Комментарий исходника

```
Begin IPixelStreaming2DataTrackObserver
```

<a id="sym-468084"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnDataTrackMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 254 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnDataTrackMessage(EpicRtcDataTrackInterface * DataTrack,const EpicRtcDataFrame & DataFrame)
```

[Разбор связанной реализации](symbols-0468.md#sym-467990)

<a id="sym-468085"></a>

## UE::PixelStreaming2::FEpicRtcStreamer::OnDataTrackError

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 255 · prototype

```
void UE::PixelStreaming2::FEpicRtcStreamer::OnDataTrackError(EpicRtcDataTrackInterface * DataTrack,const EpicRtcErrorCode Error)
```

[Разбор связанной реализации](symbols-0468.md#sym-467991)

<a id="sym-468086"></a>

## UE::PixelStreaming2::FRTCStreamerFactory::FRTCStreamerFactory

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 277 · prototype

```
UE::PixelStreaming2::FRTCStreamerFactory::FRTCStreamerFactory(TRefCountPtr<EpicRtcConferenceInterface> Conference)
```

[Разбор связанной реализации](symbols-0468.md#sym-467993)

<a id="sym-468087"></a>

## UE::PixelStreaming2::FRTCStreamerFactory::~FRTCStreamerFactory

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 278 · prototype

```
UE::PixelStreaming2::FRTCStreamerFactory::~FRTCStreamerFactory()
```

Явное объявление · строки 278–278

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-468088"></a>

## UE::PixelStreaming2::FRTCStreamerFactory::GetStreamType

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 280 · prototype

```
FString UE::PixelStreaming2::FRTCStreamerFactory::GetStreamType()
```

[Разбор связанной реализации](symbols-0468.md#sym-467992)

<a id="sym-468089"></a>

## UE::PixelStreaming2::FRTCStreamerFactory::CreateNewStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcStreamer.h, строка 281 · prototype

```
TSharedPtr<IPixelStreaming2Streamer> UE::PixelStreaming2::FRTCStreamerFactory::CreateNewStreamer(const FString & StreamerId)
```

[Разбор связанной реализации](symbols-0468.md#sym-467994)

<a id="sym-468090"></a>

## UE_TRACE_CHANNEL_DEFINE

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcTrace.cpp, строка 7 · prototype

```
UE_TRACE_CHANNEL_DEFINE(EpicRtcChannel)
```

[Одноимённые определения макроса](macros.md#macro-1988)

<a id="sym-468091"></a>

## UE::PixelStreaming2::FEpicRtcVideoBuffer::FEpicRtcVideoBuffer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBuffer.h, строка 22 · prototype

```
UE::PixelStreaming2::FEpicRtcVideoBuffer::FEpicRtcVideoBuffer()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-468092"></a>

## UE::PixelStreaming2::FEpicRtcVideoBuffer::~FEpicRtcVideoBuffer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBuffer.h, строка 24 · prototype

```
UE::PixelStreaming2::FEpicRtcVideoBuffer::~FEpicRtcVideoBuffer()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-468093"></a>

## UE::PixelStreaming2::FEpicRtcVideoBuffer::GetBufferFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBuffer.h, строка 27 · function

```
int32 UE::PixelStreaming2::FEpicRtcVideoBuffer::GetBufferFormat()
```

AST · строки 27–30

```
29 Возвращает PixelCaptureBufferFormat::FORMAT_UNKNOWN
```

<a id="sym-468094"></a>

## UE::PixelStreaming2::FEpicRtcVideoBuffer::GetFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBuffer.h, строка 34 · function

```
EpicRtcPixelFormat UE::PixelStreaming2::FEpicRtcVideoBuffer::GetFormat()
```

AST · строки 34–37

```
36 Возвращает EpicRtcPixelFormat::Native
```

<a id="sym-468095"></a>

## UE::PixelStreaming2::FEpicRtcVideoBuffer::ToI420

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBuffer.h, строка 39 · function

```
EpicRtcVideoBufferInterface * UE::PixelStreaming2::FEpicRtcVideoBuffer::ToI420()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 39–42

```
41 Возвращает nullptr
```

<a id="sym-468096"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferI420::FEpicRtcVideoBufferI420

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferI420.h, строка 13 · function

```
UE::PixelStreaming2::FEpicRtcVideoBufferI420::FEpicRtcVideoBufferI420(TSharedPtr<FPixelCaptureBufferI420> Buffer)
```

AST · строки 13–16

```
14 Инициализирует — : Buffer(Buffer)
15 Пустое тело функции.
```

<a id="sym-468097"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferI420::~FEpicRtcVideoBufferI420

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferI420.h, строка 18 · prototype

```
UE::PixelStreaming2::FEpicRtcVideoBufferI420::~FEpicRtcVideoBufferI420()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-468098"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferI420::GetBufferFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferI420.h, строка 22 · function

```
int32 UE::PixelStreaming2::FEpicRtcVideoBufferI420::GetBufferFormat()
```

AST · строки 22–25

```
24 Возвращает PixelCaptureBufferFormat::FORMAT_I420
```

<a id="sym-468099"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferI420::GetFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferI420.h, строка 31 · function

```
EpicRtcPixelFormat UE::PixelStreaming2::FEpicRtcVideoBufferI420::GetFormat()
```

AST · строки 31–34

```
33 Возвращает EpicRtcPixelFormat::I420
```

<a id="sym-468100"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferI420::GetData

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferI420.h, строка 37 · function

```
void * UE::PixelStreaming2::FEpicRtcVideoBufferI420::GetData()
```

Возвращает результат Buffer->GetMutableData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает Buffer->GetMutableData()
```

<a id="sym-468101"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferI420::GetWidth

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferI420.h, строка 42 · function

```
int UE::PixelStreaming2::FEpicRtcVideoBufferI420::GetWidth()
```

Возвращает результат Buffer->GetWidth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает Buffer->GetWidth()
```

<a id="sym-468102"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferI420::GetHeight

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferI420.h, строка 47 · function

```
int UE::PixelStreaming2::FEpicRtcVideoBufferI420::GetHeight()
```

Возвращает результат Buffer->GetHeight без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает Buffer->GetHeight()
```

<a id="sym-468103"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferI420::GetBuffer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferI420.h, строка 53 · function

```
TSharedPtr<FPixelCaptureBufferI420> UE::PixelStreaming2::FEpicRtcVideoBufferI420::GetBuffer()
```

AST · строки 53–56

```
55 Возвращает Buffer
```

<a id="sym-468104"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatBase::FEpicRtcVideoBufferMultiFormatBase

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.cpp, строка 11 · function

```
UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatBase::FEpicRtcVideoBufferMultiFormatBase(TSharedPtr<FPixelCaptureCapturerMultiFormat> InFrameCapturer)
```

AST · строки 11–14

```
12 Инициализирует — : FrameCapturer(InFrameCapturer)
13 Пустое тело функции.
```

<a id="sym-468105"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatLayered::FEpicRtcVideoBufferMultiFormatLayered

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.cpp, строка 16 · function

```
UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatLayered::FEpicRtcVideoBufferMultiFormatLayered(TSharedPtr<FPixelCaptureCapturerMultiFormat> InFrameCapturer,FIntPoint SourceResolution)
```

AST · строки 16–20

```
17 Инициализирует — : FEpicRtcVideoBufferMultiFormatBase(InFrameCapturer) , SourceResolution(SourceResolution)
19 Пустое тело функции.
```

<a id="sym-468106"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatLayered::GetWidth

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.cpp, строка 22 · function

```
int UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatLayered::GetWidth()
```

AST · строки 22–25

```
24 Возвращает SourceResolution.X
```

<a id="sym-468107"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatLayered::GetHeight

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.cpp, строка 27 · function

```
int UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatLayered::GetHeight()
```

AST · строки 27–30

```
29 Возвращает SourceResolution.Y
```

<a id="sym-468108"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatLayered::ToI420

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.cpp, строка 32 · function

```
EpicRtcVideoBufferInterface * UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatLayered::ToI420()
```

AST · строки 32–51

```
34 Объявляет — TRefCountPtr<FEpicRtcVideoBufferMultiFormat> MultiFormatBuffer = GetLayer(SourceResolution);
36 Объявляет — IPixelCaptureOutputFrame* RequestedFrame = MultiFormatBuffer->RequestFormat(PixelCaptureBufferFormat::FORMAT_I420);
37 Если (!RequestedFrame)
39   Возвращает nullptr
42 Объявляет — FPixelCaptureOutputFrameI420& I420Frame = StaticCast<FPixelCaptureOutputFrameI420&>(*RequestedFrame);
43 Если (I420Frame.GetI420Buffer() == nullptr)
45   Возвращает nullptr
48 Операция — I420Frame.Metadata.UseCount++
49 Вызывает FStats::Get()->AddFrameTimingStats(I420Frame.Metadata, { I420Frame.GetWidth(), I420Frame.GetHeight() })
50 Возвращает new FEpicRtcVideoBufferI420(I420Frame.GetI420Buffer())
```

<a id="sym-468109"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatLayered::GetLayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.cpp, строка 53 · function

```
TRefCountPtr<FEpicRtcVideoBufferMultiFormat> UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatLayered::GetLayer(FIntPoint TargetResolution) const
```

AST · строки 53–56

```
55 Возвращает new FEpicRtcVideoBufferMultiFormat(FrameCapturer, TargetResolution)
```

<a id="sym-468110"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormat::FEpicRtcVideoBufferMultiFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.cpp, строка 58 · function

```
UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormat::FEpicRtcVideoBufferMultiFormat(TSharedPtr<FPixelCaptureCapturerMultiFormat> InFrameCapturer,FIntPoint TargetResolution)
```

AST · строки 58–62

```
59 Инициализирует — : FEpicRtcVideoBufferMultiFormatBase(InFrameCapturer) , Resolution(TargetResolution)
61 Пустое тело функции.
```

<a id="sym-468111"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormat::GetWidth

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.cpp, строка 64 · function

```
int UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormat::GetWidth()
```

AST · строки 64–67

```
66 Возвращает Resolution.X
```

<a id="sym-468112"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormat::GetHeight

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.cpp, строка 69 · function

```
int UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormat::GetHeight()
```

AST · строки 69–72

```
71 Возвращает Resolution.Y
```

<a id="sym-468113"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormat::RequestFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.cpp, строка 74 · function

```
IPixelCaptureOutputFrame * UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormat::RequestFormat(int32 Format) const
```

AST · строки 74–94

```
77 Если (TSharedPtr<IPixelCaptureOutputFrame>* CachedFrame = CachedFormat.Find(Format))
79   Возвращает CachedFrame->Get()
82 Если (!FrameCapturer)
84   Возвращает nullptr
86 Объявляет — TSharedPtr<IPixelCaptureOutputFrame> Frame = FrameCapturer->RequestFormat(Format, Resolution);
87 Если (!Frame)
89   Возвращает nullptr
92 Вызывает CachedFormat.Add(Format, Frame)
93 Возвращает Frame.Get()
```

<a id="sym-468114"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatBase::FEpicRtcVideoBufferMultiFormatBase

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.h, строка 21 · prototype

```
UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatBase::FEpicRtcVideoBufferMultiFormatBase(TSharedPtr<FPixelCaptureCapturerMultiFormat> InFrameCapturer)
```

[Разбор связанной реализации](symbols-0469.md#sym-468104)

<a id="sym-468115"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatBase::~FEpicRtcVideoBufferMultiFormatBase

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.h, строка 22 · prototype

```
UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatBase::~FEpicRtcVideoBufferMultiFormatBase()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-468116"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatBase::GetData

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.h, строка 26 · function

```
void * UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatBase::GetData()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 26–29

```
28 Возвращает nullptr
```

<a id="sym-468117"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatBase::ToI420

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.h, строка 31 · function

```
EpicRtcVideoBufferInterface * UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatBase::ToI420()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 31–34

```
33 Возвращает nullptr
```

<a id="sym-468118"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatBase::GetFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.h, строка 36 · function

```
EpicRtcPixelFormat UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatBase::GetFormat()
```

AST · строки 36–39

```
38 Возвращает EpicRtcPixelFormat::Native
```

<a id="sym-468119"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatLayered::FEpicRtcVideoBufferMultiFormatLayered

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.h, строка 57 · prototype

```
UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatLayered::FEpicRtcVideoBufferMultiFormatLayered(TSharedPtr<FPixelCaptureCapturerMultiFormat> InFrameCapturer,FIntPoint SourceResolution)
```

[Разбор связанной реализации](symbols-0469.md#sym-468105)

<a id="sym-468120"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatLayered::~FEpicRtcVideoBufferMultiFormatLayered

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.h, строка 58 · prototype

```
UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatLayered::~FEpicRtcVideoBufferMultiFormatLayered()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-468121"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatLayered::GetWidth

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.h, строка 60 · prototype

```
int UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatLayered::GetWidth()
```

[Разбор связанной реализации](symbols-0469.md#sym-468106)

<a id="sym-468122"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatLayered::GetHeight

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.h, строка 61 · prototype

```
int UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatLayered::GetHeight()
```

[Разбор связанной реализации](symbols-0469.md#sym-468107)

<a id="sym-468123"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatLayered::ToI420

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.h, строка 62 · prototype

```
EpicRtcVideoBufferInterface * UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatLayered::ToI420()
```

[Разбор связанной реализации](symbols-0469.md#sym-468108)

<a id="sym-468124"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatLayered::GetLayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.h, строка 65 · prototype

```
TRefCountPtr<FEpicRtcVideoBufferMultiFormat> UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormatLayered::GetLayer(FIntPoint Resolution) const
```

[Разбор связанной реализации](symbols-0469.md#sym-468109)

<a id="sym-468125"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormat::FEpicRtcVideoBufferMultiFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.h, строка 77 · prototype

```
UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormat::FEpicRtcVideoBufferMultiFormat(TSharedPtr<FPixelCaptureCapturerMultiFormat> InFrameCapturer,FIntPoint InResolution)
```

[Разбор связанной реализации](symbols-0469.md#sym-468110)

<a id="sym-468126"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormat::~FEpicRtcVideoBufferMultiFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.h, строка 78 · prototype

```
UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormat::~FEpicRtcVideoBufferMultiFormat()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-468127"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormat::GetWidth

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.h, строка 80 · prototype

```
int UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormat::GetWidth()
```

[Разбор связанной реализации](symbols-0469.md#sym-468111)

<a id="sym-468128"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormat::GetHeight

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.h, строка 81 · prototype

```
int UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormat::GetHeight()
```

[Разбор связанной реализации](symbols-0469.md#sym-468112)

<a id="sym-468129"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormat::RequestFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferMultiFormat.h, строка 83 · prototype

```
IPixelCaptureOutputFrame * UE::PixelStreaming2::FEpicRtcVideoBufferMultiFormat::RequestFormat(int32 Format) const
```

[Разбор связанной реализации](symbols-0469.md#sym-468113)

<a id="sym-468130"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferRHI::FEpicRtcVideoBufferRHI

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferRHI.h, строка 13 · function

```
UE::PixelStreaming2::FEpicRtcVideoBufferRHI::FEpicRtcVideoBufferRHI(TSharedPtr<FVideoResourceRHI> VideoResourceRHI)
```

AST · строки 13–17

```
14 Инициализирует — : VideoResourceRHI(VideoResourceRHI)
16 Вызывает VideoResourceRHI->SetUsing(true)
```

<a id="sym-468131"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferRHI::~FEpicRtcVideoBufferRHI

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferRHI.h, строка 19 · function

```
UE::PixelStreaming2::FEpicRtcVideoBufferRHI::~FEpicRtcVideoBufferRHI()
```

Передаёт управление VideoResourceRHI->SetUsing с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает VideoResourceRHI->SetUsing(false)
```

<a id="sym-468132"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferRHI::GetBufferFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferRHI.h, строка 26 · function

```
int32 UE::PixelStreaming2::FEpicRtcVideoBufferRHI::GetBufferFormat()
```

AST · строки 26–29

```
28 Возвращает PixelCaptureBufferFormat::FORMAT_RHI
```

<a id="sym-468133"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferRHI::GetData

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferRHI.h, строка 33 · function

```
void * UE::PixelStreaming2::FEpicRtcVideoBufferRHI::GetData()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 33–36

```
35 Возвращает nullptr
```

<a id="sym-468134"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferRHI::GetWidth

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferRHI.h, строка 38 · function

```
int UE::PixelStreaming2::FEpicRtcVideoBufferRHI::GetWidth()
```

AST · строки 38–41

```
40 Возвращает VideoResourceRHI->GetDescriptor().Width
```

<a id="sym-468135"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferRHI::GetHeight

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferRHI.h, строка 43 · function

```
int UE::PixelStreaming2::FEpicRtcVideoBufferRHI::GetHeight()
```

AST · строки 43–46

```
45 Возвращает VideoResourceRHI->GetDescriptor().Height
```

<a id="sym-468136"></a>

## UE::PixelStreaming2::FEpicRtcVideoBufferRHI::GetVideoResource

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoBufferRHI.h, строка 49 · function

```
TSharedPtr<FVideoResourceRHI> UE::PixelStreaming2::FEpicRtcVideoBufferRHI::GetVideoResource()
```

AST · строки 49–52

```
51 Возвращает VideoResourceRHI
```

<a id="sym-468137"></a>

## UE::PixelStreaming2::FEpicRtcVideoCapturer::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoCapturer.cpp, строка 10 · function

```
TSharedPtr<FEpicRtcVideoCapturer> UE::PixelStreaming2::FEpicRtcVideoCapturer::Create(bool bInIsSRGB)
```

AST · строки 10–21

```
12 Объявляет — TSharedPtr<FEpicRtcVideoCapturer> VideoCapturer = TSharedPtr<FEpicRtcVideoCapturer>(new FEpicRtcVideoCapturer(bInIsSRGB));
14 Если (UPixelStreaming2PluginSettings::FDelegates* Delegates = UPixelStreaming2PluginSettings::Delegates())
16   Вызывает Delegates->OnSimulcastEnabledChanged.AddSP(VideoCapturer.ToSharedRef(), &FEpicRtcVideoCapturer::OnSimulcastEnabledChanged)
17   Вызывает Delegates->OnCaptureUseFenceChanged.AddSP(VideoCapturer.ToSharedRef(), &FEpicRtcVideoCapturer::OnCaptureUseFenceChanged)
18   Вызывает Delegates->OnUseMediaCaptureChanged.AddSP(VideoCapturer.ToSharedRef(), &FEpicRtcVideoCapturer::OnUseMediaCaptureChanged)
20 Возвращает VideoCapturer
```

<a id="sym-468138"></a>

## UE::PixelStreaming2::FEpicRtcVideoCapturer::FEpicRtcVideoCapturer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoCapturer.cpp, строка 23 · function

```
UE::PixelStreaming2::FEpicRtcVideoCapturer::FEpicRtcVideoCapturer(bool bIsSRGB)
```

AST · строки 23–27

```
24 Инициализирует — : FVideoCapturer(bIsSRGB)
26 Вызывает CreateFrameCapturer()
```

<a id="sym-468139"></a>

## UE::PixelStreaming2::FEpicRtcVideoCapturer::GetFrameBuffer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoCapturer.cpp, строка 29 · function

```
TRefCountPtr<EpicRtcVideoBufferInterface> UE::PixelStreaming2::FEpicRtcVideoCapturer::GetFrameBuffer()
```

AST · строки 29–32

```
31 Возвращает new FEpicRtcVideoBufferMultiFormatLayered(FrameCapturer, { LastFrameWidth, LastFrameHeight })
```

<a id="sym-468140"></a>

## UE::PixelStreaming2::TEpicRtcVideoDecoder::TEpicRtcVideoDecoder

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoder.cpp, строка 17 · function

```
UE::PixelStreaming2::TEpicRtcVideoDecoder::TEpicRtcVideoDecoder(EpicRtcVideoCodecInfoInterface * CodecInfo)
```

AST · строки 17–21

```
18 Инициализирует — : CodecInfo(CodecInfo) , FrameCount(0)
20 Пустое тело функции.
```

<a id="sym-468141"></a>

## UE::PixelStreaming2::TEpicRtcVideoDecoder::GetName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoder.cpp, строка 24 · function

```
EpicRtcStringView UE::PixelStreaming2::TEpicRtcVideoDecoder::GetName() const
```

AST · строки 24–28

```
26 Объявляет — static FUtf8String Name("PixelStreamingVideoDecoderHardware");
27 Возвращает ToEpicRtcStringView(Name)
```

<a id="sym-468142"></a>

## UE::PixelStreaming2::TEpicRtcVideoDecoder::GetConfig

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoder.cpp, строка 31 · function

```
EpicRtcVideoDecoderConfig UE::PixelStreaming2::TEpicRtcVideoDecoder::GetConfig() const
```

AST · строки 31–34

```
33 Возвращает DecoderConfig
```

<a id="sym-468143"></a>

## UE::PixelStreaming2::TEpicRtcVideoDecoder::SetConfig

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoder.cpp, строка 37 · function

```
EpicRtcMediaResult UE::PixelStreaming2::TEpicRtcVideoDecoder::SetConfig(const EpicRtcVideoDecoderConfig & VideoDecoderConfig)
```

AST · строки 37–75

```
39 Записывает в DecoderConfig значение VideoDecoderConfig
41 Выбор ветви — switch (CodecInfo->GetCodec())
43   Ветка EpicRtcVideoCodec::H264
45     Объявляет — TUniquePtr<FVideoDecoderConfigH264> VideoConfig = MakeUnique<FVideoDecoderConfigH264>();
46     Записывает в InitialVideoConfig значение MoveTemp(VideoConfig)
47     Выходит из ближайшего цикла или switch — break;
49   Ветка EpicRtcVideoCodec::AV1
51     Объявляет — TUniquePtr<FVideoDecoderConfigAV1> VideoConfig = MakeUnique<FVideoDecoderConfigAV1>();
52     Записывает в InitialVideoConfig значение MoveTemp(VideoConfig)
53     Выходит из ближайшего цикла или switch — break;
55   Ветка EpicRtcVideoCodec::VP8
57     Объявляет — TUniquePtr<FVideoDecoderConfigVP8> VideoConfig = MakeUnique<FVideoDecoderConfigVP8>();
58     Записывает в VideoConfig->NumberOfCores значение DecoderConfig._numberOfCores
59     Записывает в InitialVideoConfig значение MoveTemp(VideoConfig)
60     Выходит из ближайшего цикла или switch — break;
62   Ветка EpicRtcVideoCodec::VP9
64     Объявляет — TUniquePtr<FVideoDecoderConfigVP9> VideoConfig = MakeUnique<FVideoDecoderConfigVP9>();
65     Записывает в VideoConfig->NumberOfCores значение DecoderConfig._numberOfCores
66     Записывает в InitialVideoConfig значение MoveTemp(VideoConfig)
67     Выходит из ближайшего цикла или switch — break;
69   Ветка default
71     Вызывает checkNoEntry()
74 Возвращает EpicRtcMediaResult::Ok
```

<a id="sym-468144"></a>

## UE::PixelStreaming2::TEpicRtcVideoDecoder::GetInfo

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoder.cpp, строка 78 · function

```
EpicRtcVideoDecoderInfo UE::PixelStreaming2::TEpicRtcVideoDecoder::GetInfo()
```

AST · строки 78–92

```
80 Объявляет — EpicRtcVideoDecoderInfo VideoDecoderInfo;
82 Если (std::is_same_v<TVideoResource, FVideoResourceRHI>)
84   Записывает в VideoDecoderInfo._isHardwareAccelerated значение true
86 Иначе
86   Если (std::is_same_v<TVideoResource, FVideoResourceCPU>)
88     Записывает в VideoDecoderInfo._isHardwareAccelerated значение false
91 Возвращает VideoDecoderInfo
```

<a id="sym-468145"></a>

## UE::PixelStreaming2::TEpicRtcVideoDecoder::Decode

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoder.cpp, строка 95 · function

```
EpicRtcMediaResult UE::PixelStreaming2::TEpicRtcVideoDecoder::Decode(const EpicRtcEncodedVideoFrame & Frame)
```

AST · строки 95–184

```
98 Объявляет — TRefCountPtr<EpicRtcVideoDecoderCallbackInterface> CallbackDecoded(VideoDecoderCallback);
99 Если (!CallbackDecoded)
101   Возвращает EpicRtcMediaResult::Uninitialized
104 Если (!Decoder && !LateInitDecoder())
106   Возвращает EpicRtcMediaResult::Error
109 Объявляет — const double TimestampDecodeStart = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64());
111 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("PixelStreaming2 Decoding Video", PixelStreaming2Channel)
113 Объявляет — FAVResult Result = Decoder->SendPacket(FVideoPacket( // HACK GetData returns a `const uint8_t*` so requires const cast. If VideoPacket accepted TSharedPtr<cosnt uint8> const&, this would not be needed. MakeShareable<uint8>(const_cast<uint8*>(Frame._buffer->GetData()), TFakeDeleter<uint8>()), Frame._buffer->GetSize(), Frame._timestampRtp, FrameCount++, Frame._qp, Frame._frameType == EpicRtcVideoFrameType::I));
122 Если (Result.IsNotError())
124   Объявляет — EpicRtcVideoFrame DecodedFrame = { ._id = FrameCount, ._timestampUs = Frame._timestampUs, ._timestampRtp = Frame._timestampRtp, ._isBackedByWebRtc = false, ._buffer = nullptr };
132   Объявляет — FAVResult DecodeResult = Decoder->ReceiveFrame(DecoderResource);
133   Если (DecodeResult.IsSuccess())
136     Если (std::is_same_v<TVideoResource, FVideoResourceRHI>)
138       Записывает в DecodedFrame._buffer значение new FEpicRtcVideoBufferRHI(DecoderResource)
140     Иначе
140       Если (std::is_same_v<TVideoResource, FVideoResourceCPU>)
142         Объявляет — const uint32 FrameWidth = DecoderResource->GetWidth();
143         Объявляет — const uint32 FrameHeight = DecoderResource->GetHeight();
145         Объявляет — TSharedPtr<FPixelCaptureBufferI420> I420Buffer = MakeShared<FPixelCaptureBufferI420>(FrameWidth, FrameHeight);
147         Объявляет — const uint32 DataSizeY = FrameWidth * FrameHeight;
148         Объявляет — const uint32 DataSizeUV = ((FrameWidth + 1) / 2) * ((FrameHeight + 1) / 2);
150         Вызывает CopyI420( DecoderResource->GetRaw().Get(), FrameWidth, DecoderResource->GetRaw().Get() + DataSizeY, (FrameWidth + 1) / 2, DecoderResource->GetRaw().Get() + DataSizeY + DataSizeUV, (FrameWidth + 1) / 2, I420Buffer->GetMutableDataY(), I420Buffer->GetStrideY(), I420Buffer->GetMutableDataU(), I420Buffer->GetStrideUV(), I420Buffer->GetMutableDataV(), I420Buffer->GetStrideUV(), FrameWidth, FrameHeight)
159         Записывает в DecodedFrame._buffer значение new FEpicRtcVideoBufferI420(I420Buffer)
161       Иначе
163         Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "VideoResource isn't a compatible type! Expected either a FVideoResourceRHI or FVideoResourceCPU. Received: {0}", UE_STRINGIZE(TVideoResource))
164         Возвращает EpicRtcMediaResult::Error
167     Вызывает check(DecodedFrame._buffer->GetWidth() != 0 && DecodedFrame._buffer->GetHeight() != 0)
169     Вызывает CallbackDecoded->Decoded(DecodedFrame, FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64()) - TimestampDecodeStart, Frame._qp)
171     Возвращает EpicRtcMediaResult::Ok
173   Иначе
175     Вызывает UE_LOGF(LogPixelStreaming2RTC, Warning, "TEpicRtcVideoDecoder::Decode FAILED TO RECEIVE FRAME")
176     Возвращает EpicRtcMediaResult::Error
179 Иначе
181   Вызывает UE_LOGF(LogPixelStreaming2RTC, Warning, "TEpicRtcVideoDecoder::Decode DECODE FAILED")
182   Возвращает EpicRtcMediaResult::OkRequestKeyframe
```

<a id="sym-468146"></a>

## UE::PixelStreaming2::TEpicRtcVideoDecoder::RegisterCallback

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoder.cpp, строка 187 · function

```
void UE::PixelStreaming2::TEpicRtcVideoDecoder::RegisterCallback(EpicRtcVideoDecoderCallbackInterface * Callback)
```

Выполняет присваивание VideoDecoderCallback из Callback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 187–190

```
189 Записывает в VideoDecoderCallback значение Callback
```

<a id="sym-468147"></a>

## UE::PixelStreaming2::TEpicRtcVideoDecoder::Reset

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoder.cpp, строка 193 · function

```
void UE::PixelStreaming2::TEpicRtcVideoDecoder::Reset()
```

Передаёт управление Decoder.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает Decoder.Reset()
```

<a id="sym-468148"></a>

## UE::PixelStreaming2::TEpicRtcVideoDecoder::LateInitDecoder

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoder.cpp, строка 199 · function

```
bool UE::PixelStreaming2::TEpicRtcVideoDecoder::LateInitDecoder()
```

AST · строки 199–254

```
201 Выбор ветви — switch (CodecInfo->GetCodec())
203   Ветка EpicRtcVideoCodec::H264
205     Объявляет — FVideoDecoderConfigH264& VideoConfig = *StaticCast<FVideoDecoderConfigH264*>(InitialVideoConfig.Get());
206     Записывает в Decoder значение FVideoDecoder::CreateChecked<TVideoResource>(FAVDevice::GetHardwareDevice(), VideoConfig)
207     Если (!Decoder)
209       Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "PixelStreamingVideoDecoder: Unable to get or create H264 Decoder")
210       Возвращает false
212     Выходит из ближайшего цикла или switch — break;
214   Ветка EpicRtcVideoCodec::AV1
216     Объявляет — FVideoDecoderConfigAV1& VideoConfig = *StaticCast<FVideoDecoderConfigAV1*>(InitialVideoConfig.Get());
217     Записывает в Decoder значение FVideoDecoder::CreateChecked<TVideoResource>(FAVDevice::GetHardwareDevice(), VideoConfig)
218     Если (!Decoder)
220       Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "PixelStreamingVideoDecoder: Unable to get or create AV1 Decoder")
221       Возвращает false
223     Выходит из ближайшего цикла или switch — break;
225   Ветка EpicRtcVideoCodec::VP8
227     Объявляет — FVideoDecoderConfigVP8& VideoConfig = *StaticCast<FVideoDecoderConfigVP8*>(InitialVideoConfig.Get());
228     Записывает в Decoder значение FVideoDecoder::CreateChecked<TVideoResource>(FAVDevice::GetHardwareDevice(), VideoConfig)
229     Если (!Decoder)
231       Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "PixelStreamingVideoDecoder: Unable to get or create VP8 Decoder")
232       Возвращает false
234     Выходит из ближайшего цикла или switch — break;
236   Ветка EpicRtcVideoCodec::VP9
238     Объявляет — FVideoDecoderConfigVP9& VideoConfig = *StaticCast<FVideoDecoderConfigVP9*>(InitialVideoConfig.Get());
239     Записывает в Decoder значение FVideoDecoder::CreateChecked<TVideoResource>(FAVDevice::GetHardwareDevice(), VideoConfig)
240     Если (!Decoder)
242       Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "PixelStreamingVideoDecoder: Unable to get or create VP9 Decoder")
243       Возвращает false
245     Выходит из ближайшего цикла или switch — break;
247   Ветка default
249     Вызывает checkNoEntry()
250     Возвращает false
253 Возвращает true
```

<a id="sym-468149"></a>

## UE::PixelStreaming2::TEpicRtcVideoDecoder::TEpicRtcVideoDecoder

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoder.h, строка 25 · prototype

```
UE::PixelStreaming2::TEpicRtcVideoDecoder::TEpicRtcVideoDecoder(EpicRtcVideoCodecInfoInterface * CodecInfo)
```

[Разбор связанной реализации](symbols-0469.md#sym-468140)

<a id="sym-468150"></a>

## UE::PixelStreaming2::TEpicRtcVideoDecoder::GetName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoder.h, строка 28 · prototype

```
EpicRtcStringView UE::PixelStreaming2::TEpicRtcVideoDecoder::GetName() const
```

[Разбор связанной реализации](symbols-0469.md#sym-468141)

Комментарий исходника

```
Begin EpicRtcVideoDecoderInterface
```

<a id="sym-468151"></a>

## UE::PixelStreaming2::TEpicRtcVideoDecoder::GetConfig

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoder.h, строка 29 · prototype

```
EpicRtcVideoDecoderConfig UE::PixelStreaming2::TEpicRtcVideoDecoder::GetConfig() const
```

[Разбор связанной реализации](symbols-0469.md#sym-468142)

Комментарий исходника

```
Begin EpicRtcVideoDecoderInterface
```

<a id="sym-468152"></a>

## UE::PixelStreaming2::TEpicRtcVideoDecoder::SetConfig

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoder.h, строка 30 · prototype

```
EpicRtcMediaResult UE::PixelStreaming2::TEpicRtcVideoDecoder::SetConfig(const EpicRtcVideoDecoderConfig & VideoDecoderConfig)
```

[Разбор связанной реализации](symbols-0469.md#sym-468143)

<a id="sym-468153"></a>

## UE::PixelStreaming2::TEpicRtcVideoDecoder::GetInfo

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoder.h, строка 31 · prototype

```
EpicRtcVideoDecoderInfo UE::PixelStreaming2::TEpicRtcVideoDecoder::GetInfo()
```

[Разбор связанной реализации](symbols-0469.md#sym-468144)

<a id="sym-468154"></a>

## UE::PixelStreaming2::TEpicRtcVideoDecoder::Decode

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoder.h, строка 32 · prototype

```
EpicRtcMediaResult UE::PixelStreaming2::TEpicRtcVideoDecoder::Decode(const EpicRtcEncodedVideoFrame & Frame)
```

[Разбор связанной реализации](symbols-0469.md#sym-468145)

<a id="sym-468155"></a>

## UE::PixelStreaming2::TEpicRtcVideoDecoder::RegisterCallback

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoder.h, строка 33 · prototype

```
void UE::PixelStreaming2::TEpicRtcVideoDecoder::RegisterCallback(EpicRtcVideoDecoderCallbackInterface * Callback)
```

[Разбор связанной реализации](symbols-0469.md#sym-468146)

<a id="sym-468156"></a>

## UE::PixelStreaming2::TEpicRtcVideoDecoder::Reset

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoder.h, строка 34 · prototype

```
void UE::PixelStreaming2::TEpicRtcVideoDecoder::Reset()
```

[Разбор связанной реализации](symbols-0469.md#sym-468147)

<a id="sym-468157"></a>

## UE::PixelStreaming2::TEpicRtcVideoDecoder::LateInitDecoder

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoder.h, строка 54 · prototype

```
bool UE::PixelStreaming2::TEpicRtcVideoDecoder::LateInitDecoder()
```

[Разбор связанной реализации](symbols-0469.md#sym-468148)

<a id="sym-468158"></a>

## __anon87bc929e0111::CreateDecoder

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoderInitializer.cpp, строка 18 · function

```
EpicRtcVideoDecoderInterface * __anon87bc929e0111::CreateDecoder(EpicRtcVideoCodecInfoInterface * CodecInfo)
```

AST · строки 18–32

```
20 Объявляет — EpicRtcVideoDecoderInterface* Decoder = nullptr;
22 Если (UE::PixelStreaming2::IsHardwareDecoderSupported<TConfig>())
24   Записывает в Decoder значение new UE::PixelStreaming2::TEpicRtcVideoDecoder<FVideoResourceRHI>(CodecInfo)
26 Иначе
26   Если (UE::PixelStreaming2::IsSoftwareDecoderSupported<TConfig>())
28     Записывает в Decoder значение new UE::PixelStreaming2::TEpicRtcVideoDecoder<FVideoResourceCPU>(CodecInfo)
31 Возвращает Decoder
```

<a id="sym-468159"></a>

## __anon87bc929e0111::CreateDecoder

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoderInitializer.cpp, строка 35 · prototype

```
EpicRtcVideoDecoderInterface * __anon87bc929e0111::CreateDecoder(EpicRtcVideoCodecInfoInterface * CodecInfo)
```

[Разбор связанной реализации](symbols-0469.md#sym-468158)

Комментарий исходника

```
Explicit initialisation. We don't want this util namespace public
```

<a id="sym-468160"></a>

## __anon87bc929e0111::CreateDecoder

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoderInitializer.cpp, строка 36 · prototype

```
EpicRtcVideoDecoderInterface * __anon87bc929e0111::CreateDecoder(EpicRtcVideoCodecInfoInterface * CodecInfo)
```

[Разбор связанной реализации](symbols-0469.md#sym-468158)

<a id="sym-468161"></a>

## __anon87bc929e0111::CreateDecoder

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoderInitializer.cpp, строка 37 · prototype

```
EpicRtcVideoDecoderInterface * __anon87bc929e0111::CreateDecoder(EpicRtcVideoCodecInfoInterface * CodecInfo)
```

[Разбор связанной реализации](symbols-0469.md#sym-468158)

<a id="sym-468162"></a>

## __anon87bc929e0111::CreateDecoder

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoderInitializer.cpp, строка 38 · prototype

```
EpicRtcVideoDecoderInterface * __anon87bc929e0111::CreateDecoder(EpicRtcVideoCodecInfoInterface * CodecInfo)
```

[Разбор связанной реализации](symbols-0469.md#sym-468158)

<a id="sym-468163"></a>

## UE::PixelStreaming2::FEpicRtcVideoDecoderInitializer::CreateDecoder

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoderInitializer.cpp, строка 43 · function

```
void UE::PixelStreaming2::FEpicRtcVideoDecoderInitializer::CreateDecoder(EpicRtcVideoCodecInfoInterface * CodecInfo,EpicRtcVideoDecoderInterface ** OutDecoder)
```

AST · строки 43–75

```
45 Объявляет — EpicRtcVideoDecoderInterface* Decoder = nullptr;
47 Выбор ветви — switch (CodecInfo->GetCodec())
49   Ветка EpicRtcVideoCodec::H264
50     Записывает в Decoder значение ::CreateDecoder<FVideoDecoderConfigH264>(CodecInfo)
51     Выходит из ближайшего цикла или switch — break;
52   Ветка EpicRtcVideoCodec::AV1
53     Записывает в Decoder значение ::CreateDecoder<FVideoDecoderConfigAV1>(CodecInfo)
54     Выходит из ближайшего цикла или switch — break;
55   Ветка EpicRtcVideoCodec::VP8
56     Записывает в Decoder значение ::CreateDecoder<FVideoDecoderConfigVP8>(CodecInfo)
57     Выходит из ближайшего цикла или switch — break;
58   Ветка EpicRtcVideoCodec::VP9
59     Записывает в Decoder значение ::CreateDecoder<FVideoDecoderConfigVP9>(CodecInfo)
60     Выходит из ближайшего цикла или switch — break;
61   Ветка default
63     Вызывает checkNoEntry()
65 Если (!Decoder)
67   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Failed to create decoder!")
68   Завершает вызов без значения
72 Вызывает Decoder->AddRef()
74 Записывает в *OutDecoder значение Decoder
```

<a id="sym-468164"></a>

## UE::PixelStreaming2::FEpicRtcVideoDecoderInitializer::GetName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoderInitializer.cpp, строка 77 · function

```
EpicRtcStringView UE::PixelStreaming2::FEpicRtcVideoDecoderInitializer::GetName()
```

AST · строки 77–81

```
79 Объявляет — static FUtf8String Name("PixelStreamingVideoDecoder");
80 Возвращает UE::PixelStreaming2::ToEpicRtcStringView(Name)
```

<a id="sym-468165"></a>

## UE::PixelStreaming2::FEpicRtcVideoDecoderInitializer::GetSupportedCodecs

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoderInitializer.cpp, строка 87 · function

```
EpicRtcVideoCodecInfoArrayInterface * UE::PixelStreaming2::FEpicRtcVideoDecoderInitializer::GetSupportedCodecs()
```

AST · строки 87–123

```
89 Объявляет — const TMap<EVideoCodec, TArray<TRefCountPtr<EpicRtcVideoCodecInfoInterface>>> SupportedCodecMap = CreateSupportedDecoderMap();
91 Объявляет — const EVideoCodec SelectedCodec = UE::PixelStreaming2::GetEnumFromString<EVideoCodec>(GSelectedCodec);
92 Объявляет — const bool bNegotiateCodecs = UPixelStreaming2PluginSettings::CVarWebRTCNegotiateCodecs.GetValueOnAnyThread();
95 Объявляет — TArray<TRefCountPtr<EpicRtcVideoCodecInfoInterface>> SupportedCodecs;
100 Если (!bNegotiateCodecs)
102   Если (SupportedCodecMap.Contains(SelectedCodec))
104     Вызывает SupportedCodecs.Append(SupportedCodecMap[SelectedCodec])
106   Иначе
108     Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Selected codec was not a supported codec.")
111 Иначе
113   Перебор — for (auto& Codec : UPixelStreaming2PluginSettings::GetCodecPreferences())
115     Если (SupportedCodecMap.Contains(Codec))
117       Вызывает SupportedCodecs.Append(SupportedCodecMap[Codec])
122 Возвращает new FVideoCodecInfoArray(SupportedCodecs)
```

<a id="sym-468166"></a>

## UE::PixelStreaming2::FEpicRtcVideoDecoderInitializer::CreateSupportedDecoderMap

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoDecoderInitializer.cpp, строка 125 · function

```
TMap<EVideoCodec,TArray<TRefCountPtr<EpicRtcVideoCodecInfoInterface>>> UE::PixelStreaming2::FEpicRtcVideoDecoderInitializer::CreateSupportedDecoderMap()
```

AST · строки 125–186

```
127 Объявляет — TMap<EVideoCodec, TArray<TRefCountPtr<EpicRtcVideoCodecInfoInterface>>> Codecs;
128 Перебор — for (auto& Codec : SupportedVideoCodecs)
130   Вызывает Codecs.Add(Codec)
133 Если (UE::PixelStreaming2::IsDecoderSupported<FVideoDecoderConfigVP8>())
135   Вызывает Codecs[EVideoCodec::VP8].Add(TRefCountPtr<EpicRtcVideoCodecInfoInterface>(new FEpicRtcVideoCodecInfo( EpicRtcVideoCodec::VP8, nullptr, new FEpicRtcScalabilityModeArray({ EScalabilityMode::L1T1 }) )))
142 Если (UE::PixelStreaming2::IsDecoderSupported<FVideoDecoderConfigVP9>())
144   Объявляет — using namespace UE::AVCodecCore::VP9;
145   Вызывает Codecs[EVideoCodec::VP9].Add(TRefCountPtr<EpicRtcVideoCodecInfoInterface>(new FEpicRtcVideoCodecInfo( EpicRtcVideoCodec::VP9, UE::PixelStreaming2::CreateVP9Format(EProfile::Profile0), new FEpicRtcScalabilityModeArray(UE::PixelStreaming2::AllScalabilityModes) )))
161 Если (UE::PixelStreaming2::IsDecoderSupported<FVideoDecoderConfigH264>())
163   Объявляет — using namespace UE::AVCodecCore::H264;
164   Вызывает Codecs[EVideoCodec::H264].Add(TRefCountPtr<EpicRtcVideoCodecInfoInterface>(new FEpicRtcVideoCodecInfo( EpicRtcVideoCodec::H264, UE::PixelStreaming2::CreateH264Format(EH264Profile::ConstrainedBaseline, EH264Level::Level_3_1), new FEpicRtcScalabilityModeArray({ EScalabilityMode::L1T1 }) )))
169   Вызывает Codecs[EVideoCodec::H264].Add(TRefCountPtr<EpicRtcVideoCodecInfoInterface>(new FEpicRtcVideoCodecInfo( EpicRtcVideoCodec::H264, UE::PixelStreaming2::CreateH264Format(EH264Profile::Baseline, EH264Level::Level_3_1), new FEpicRtcScalabilityModeArray({ EScalabilityMode::L1T1 }) )))
176 Если (UE::PixelStreaming2::IsDecoderSupported<FVideoDecoderConfigAV1>())
178   Вызывает Codecs[EVideoCodec::AV1].Add(TRefCountPtr<EpicRtcVideoCodecInfoInterface>(new FEpicRtcVideoCodecInfo( EpicRtcVideoCodec::AV1, nullptr, new FEpicRtcScalabilityModeArray({ EScalabilityMode::L1T1 }) )))
185 Возвращает Codecs
```

<a id="sym-468167"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::TEpicRtcVideoEncoder

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.cpp, строка 27 · function

```
UE::PixelStreaming2::TEpicRtcVideoEncoder::TEpicRtcVideoEncoder(EpicRtcVideoCodecInfoInterface * CodecInfo)
```

AST · строки 27–44

```
28 Инициализирует — : CodecInfo(CodecInfo) , PreferredPixelFormats(new FEpicRtcPixelFormatArray({ EpicRtcPixelFormat::Native })) , ResolutionBitrateLimits(new FEpicRtcVideoResolutionBitrateLimitsArray({}))
32 Записывает в EncoderConfig._simulcastStreams значение nullptr
33 Записывает в EncoderConfig._spatialLayers значение nullptr
35 Если (UPixelStreaming2PluginSettings::CVarEncoderDebugDumpFrame.GetValueOnAnyThread())
37   Вызывает CreateDumpFile()
40 Если (UPixelStreaming2PluginSettings::FDelegates* Delegates = UPixelStreaming2PluginSettings::Delegates())
42   Записывает в DelegateHandle значение Delegates->OnEncoderDebugDumpFrameChanged.AddRaw(this, &TEpicRtcVideoEncoder<TVideoResource>::OnEncoderDebugDumpFrameChanged)
```

<a id="sym-468168"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::~TEpicRtcVideoEncoder

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.cpp, строка 47 · function

```
UE::PixelStreaming2::TEpicRtcVideoEncoder::~TEpicRtcVideoEncoder()
```

AST · строки 47–63

```
49 Если (EncoderConfig._simulcastStreams)
51   Вызывает EncoderConfig._simulcastStreams->Release()
54 Если (EncoderConfig._spatialLayers)
56   Вызывает EncoderConfig._spatialLayers->Release()
59 Если (UPixelStreaming2PluginSettings::FDelegates* Delegates = UPixelStreaming2PluginSettings::Delegates())
61   Вызывает Delegates->OnEncoderDebugDumpFrameChanged.Remove(DelegateHandle)
```

<a id="sym-468169"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::GetName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.cpp, строка 66 · function

```
EpicRtcStringView UE::PixelStreaming2::TEpicRtcVideoEncoder::GetName() const
```

AST · строки 66–84

```
68 Объявляет — static FUtf8String Utf8ImplementationString = [this]() { FString EncoderLocation = TEXT("Unknown"); if constexpr (std::is_same_v<TVideoResource, FVideoResourceRHI>) { EncoderLocation = TEXT("GPU"); } else if constexpr (std::is_same_v<TVideoResource, FVideoResourceCPU>) { EncoderLocation = TEXT("CPU"); } FString ImplementationString = FString::Printf(TEXT("PixelStreamingVideoEncoder(%s)(%s)"), *ToString(CodecInfo->GetCodec()), *EncoderLocation); return FUtf8String(ImplementationString); }();
83 Возвращает ToEpicRtcStringView(Utf8ImplementationString)
```

<a id="sym-468170"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::GetName::__anond41369c40102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.cpp, строка 68 · function

```
UE::PixelStreaming2::TEpicRtcVideoEncoder::GetName::__anond41369c40102()
```

Лямбда AST · строки 68–81

```
68 Захват лямбды — [this]
69 Объявляет — FString EncoderLocation = TEXT("Unknown");
70 Если (std::is_same_v<TVideoResource, FVideoResourceRHI>)
72   Записывает в EncoderLocation значение TEXT("GPU")
74 Иначе
74   Если (std::is_same_v<TVideoResource, FVideoResourceCPU>)
76     Записывает в EncoderLocation значение TEXT("CPU")
79 Объявляет — FString ImplementationString = FString::Printf(TEXT("PixelStreamingVideoEncoder(%s)(%s)"), *ToString(CodecInfo->GetCodec()), *EncoderLocation);
80 Возвращает FUtf8String(ImplementationString)
```

<a id="sym-468171"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::GetConfig

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.cpp, строка 87 · function

```
EpicRtcVideoEncoderConfig UE::PixelStreaming2::TEpicRtcVideoEncoder::GetConfig() const
```

AST · строки 87–90

```
89 Возвращает EncoderConfig
```

<a id="sym-468172"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::CreateEncoder

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.cpp, строка 93 · function

```
TSharedPtr<TVideoEncoder<TVideoResource>> UE::PixelStreaming2::TEpicRtcVideoEncoder::CreateEncoder(const EpicRtcVideoEncoderConfig & Config,const EpicRtcVideoCodec Codec)
```

AST · строки 93–166

```
95 Выбор ветви — switch (Codec)
97   Ветка EpicRtcVideoCodec::H264
99     Объявляет — FVideoEncoderConfigH264 VideoConfig;
100     Вызывает SetInitialSettings(Config, VideoConfig)
101     Записывает в VideoConfig.Profile значение GetEnumFromCVar<EH264Profile>(UPixelStreaming2PluginSettings::CVarEncoderH264Profile)
102     Записывает в VideoConfig.RepeatSPSPPS значение true
103     Записывает в VideoConfig.IntraRefreshPeriodFrames значение 0
104     Записывает в VideoConfig.IntraRefreshCountFrames значение 0
105     Записывает в VideoConfig.KeyframeInterval значение UPixelStreaming2PluginSettings::CVarEncoderKeyframeInterval.GetValueOnAnyThread()
108     Записывает в VideoConfig.AdaptiveTransformMode значение EH264AdaptiveTransformMode::Enable
109     Записывает в VideoConfig.EntropyCodingMode значение EH264EntropyCodingMode::CABAC
111     Возвращает FVideoEncoder::Create<TVideoResource>(FAVDevice::GetHardwareDevice(), VideoConfig)
113   Ветка EpicRtcVideoCodec::AV1
115     Объявляет — FVideoEncoderConfigAV1 VideoConfig;
116     Вызывает SetInitialSettings(Config, VideoConfig)
117     Записывает в VideoConfig.RepeatSeqHdr значение true
118     Записывает в VideoConfig.IntraRefreshPeriodFrames значение 0
119     Записывает в VideoConfig.IntraRefreshCountFrames значение 0
120     Записывает в VideoConfig.KeyframeInterval значение UPixelStreaming2PluginSettings::CVarEncoderKeyframeInterval.GetValueOnAnyThread()
122     Возвращает FVideoEncoder::Create<TVideoResource>(FAVDevice::GetHardwareDevice(), VideoConfig)
124   Ветка EpicRtcVideoCodec::VP8
126     Объявляет — FVideoEncoderConfigVP8 VideoConfig;
127     Вызывает SetInitialSettings(Config, VideoConfig)
129     Возвращает FVideoEncoder::Create<TVideoResource>(FAVDevice::GetHardwareDevice(), VideoConfig)
131   Ветка EpicRtcVideoCodec::VP9
133     Объявляет — FVideoEncoderConfigVP9 VideoConfig;
134     Вызывает SetInitialSettings(Config, VideoConfig)
135     Записывает в VideoConfig.ScalabilityMode значение GetEnumFromCVar<EScalabilityMode>(UPixelStreaming2PluginSettings::CVarEncoderScalabilityMode)
136     Записывает в VideoConfig.NumberOfCores значение Config._numberOfCores
137     Записывает в VideoConfig.bDenoisingOn значение static_cast<bool>(Config._isDenoisingOn)
138     Записывает в VideoConfig.bAdaptiveQpMode значение static_cast<bool>(Config._isAdaptiveQpMode)
140     Записывает в VideoConfig.bAutomaticResizeOn значение false
141     Записывает в VideoConfig.bFlexibleMode значение static_cast<bool>(Config._isFlexibleMode)
142     Записывает в VideoConfig.InterLayerPrediction значение static_cast<UE::AVCodecCore::VP9::EInterLayerPrediction>(Config._interLayerPred)
143     Цикл — for (size_t i = 0; i < Config._spatialLayers->Size(); i++)
145       Объявляет — EpicRtcSpatialLayer SpatialLayer = Config._spatialLayers->Get()[i];
146       Записывает в VideoConfig.SpatialLayers[i] значение FSpatialLayer{ .Width = static_cast<uint32>(SpatialLayer._resolution._width), .Height = static_cast<uint32>(SpatialLayer._resolution._height), .Framerate = SpatialLayer._maxFramerate, .NumberOfTemporalLayers = SpatialLayer._numberOfTemporalLayers, .MaxBitrate = static_cast<int32>(SpatialLayer._maxBitrate), .TargetBitrate = static_cast<int32>(SpatialLayer._targetBitrate), .MinBitrate = static_cast<int32>(SpatialLayer._minBitrate), .MaxQP = static_cast<int32>(SpatialLayer._qpMax), .bActive = static_cast<bool>(SpatialLayer._active) }
159     Возвращает FVideoEncoder::Create<TVideoResource>(FAVDevice::GetHardwareDevice(), VideoConfig)
161   Ветка default
163     Вызывает checkNoEntry()
164     Возвращает nullptr
```

<a id="sym-468173"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::SetInitialSettings

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.cpp, строка 169 · function

```
void UE::PixelStreaming2::TEpicRtcVideoEncoder::SetInitialSettings(const EpicRtcVideoEncoderConfig & CodecSettings,FVideoEncoderConfig & VideoConfig)
```

AST · строки 169–184

```
171 Записывает в VideoConfig.Preset значение GetEnumFromCVar<EAVPreset>(UPixelStreaming2PluginSettings::CVarEncoderQualityPreset)
172 Записывает в VideoConfig.LatencyMode значение GetEnumFromCVar<EAVLatencyMode>(UPixelStreaming2PluginSettings::CVarEncoderLatencyMode)
173 Записывает в VideoConfig.Width значение CodecSettings._width
174 Записывает в VideoConfig.Height значение CodecSettings._height
175 Записывает в VideoConfig.TargetFramerate значение CodecSettings._maxFramerate
176 Записывает в VideoConfig.TargetBitrate значение CodecSettings._startBitrate
177 Записывает в VideoConfig.MaxBitrate значение CodecSettings._maxBitrate
178 Записывает в VideoConfig.MinQuality значение UPixelStreaming2PluginSettings::CVarEncoderMinQuality.GetValueOnAnyThread()
179 Записывает в VideoConfig.MaxQuality значение UPixelStreaming2PluginSettings::CVarEncoderMaxQuality.GetValueOnAnyThread()
180 Записывает в VideoConfig.RateControlMode значение ERateControlMode::CBR
181 Записывает в VideoConfig.bFillData значение false
182 Записывает в VideoConfig.KeyframeInterval значение UPixelStreaming2PluginSettings::CVarEncoderKeyframeInterval.GetValueOnAnyThread()
183 Записывает в VideoConfig.MultipassMode значение EMultipassMode::Quarter
```

<a id="sym-468174"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::SetConfig

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.cpp, строка 187 · function

```
EpicRtcMediaResult UE::PixelStreaming2::TEpicRtcVideoEncoder::SetConfig(const EpicRtcVideoEncoderConfig & VideoEncoderConfig)
```

AST · строки 187–258

```
189 Если (VideoEncoderConfig._numberOfSimulcastStreams > 1 && VideoEncoderConfig._codec != EpicRtcVideoCodec::VP9)
191   Возвращает EpicRtcMediaResult::ErrSimulcastParametersNotSupported
195 Объявляет — EpicRtcVideoEncoderConfig ConfigCopy = VideoEncoderConfig;
196 Если (ConfigCopy._simulcastStreams)
198   Вызывает ConfigCopy._simulcastStreams->AddRef()
201 Если (ConfigCopy._spatialLayers)
203   Вызывает ConfigCopy._spatialLayers->AddRef()
207 Если (EncoderConfig._simulcastStreams)
209   Вызывает EncoderConfig._simulcastStreams->Release()
212 Если (EncoderConfig._spatialLayers)
214   Вызывает EncoderConfig._spatialLayers->Release()
217 Объявляет — EpicRtcVideoEncoderConfig OldConfig = EncoderConfig;
218 Записывает в EncoderConfig значение MoveTemp(ConfigCopy)
220 Если (Encoder)
226   Если (OldConfig._width != EncoderConfig._width || OldConfig._height != EncoderConfig._height)
228     Вызывает UpdateConfig()
229     Возвращает EpicRtcMediaResult::Ok
232   Цикл — for (size_t si = 0; si < Video::MaxSpatialLayers; ++si)
234     Цикл — for (size_t ti = 0; ti < Video::MaxTemporalStreams; ++ti)
236       Вызывает EpicRtcTargetBitrates[si][ti].Emplace(VideoEncoderConfig._rateControl._bitrate->GetBitrate(si, ti))
240   Вызывает EpicRtcTargetFramerate.Emplace(VideoEncoderConfig._rateControl._framerateFps)
242   Вызывает UpdateConfig()
243   Возвращает EpicRtcMediaResult::Ok
245 Иначе
248   Записывает в Encoder значение CreateEncoder(VideoEncoderConfig, CodecInfo->GetCodec())
250   Если (!Encoder)
252     Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "TEpicRtcVideoEncoder<{0}>::SetConfig: Unable to create {1} encoder!", UE_STRINGIZE(TVideoResource), ToString(CodecInfo->GetCodec()))
253     Возвращает EpicRtcMediaResult::Error
256   Возвращает EpicRtcMediaResult::Ok
```

<a id="sym-468175"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::GetInfo

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.cpp, строка 261 · function

```
EpicRtcVideoEncoderInfo UE::PixelStreaming2::TEpicRtcVideoEncoder::GetInfo()
```

AST · строки 261–285

```
265 Объявляет — EpicRtcVideoEncoderInfo VideoEncoderInfo = { ._requestedResolutionAlignment = 1, ._applyAlignmentToAllSimulcastLayers = false, ._supportsNativeHandle = true, ._codecInfo = CodecInfo, ._resolutionBitrateLimits = ResolutionBitrateLimits, ._supportsSimulcast = false, ._preferredPixelFormats = PreferredPixelFormats };
275 Если (std::is_same_v<TVideoResource, FVideoResourceRHI>)
277   Записывает в VideoEncoderInfo._isHardwareAccelerated значение true
279 Иначе
279   Если (std::is_same_v<TVideoResource, FVideoResourceCPU>)
281     Записывает в VideoEncoderInfo._isHardwareAccelerated значение false
284 Возвращает VideoEncoderInfo
```

<a id="sym-468176"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::Encode

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.cpp, строка 288 · function

```
EpicRtcMediaResult UE::PixelStreaming2::TEpicRtcVideoEncoder::Encode(const EpicRtcVideoFrame & VideoFrame,EpicRtcVideoFrameTypeArrayInterface * FrameTypes)
```

AST · строки 288–523

```
290 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("TEpicRtcVideoEncoder::Encode", PixelStreaming2Channel)
293 Объявляет — TRefCountPtr<EpicRtcVideoEncoderCallbackInterface> CallbackEncoded(VideoEncoderCallback);
294 Если (!CallbackEncoded)
296   Возвращает EpicRtcMediaResult::Uninitialized
299 Объявляет — TRefCountPtr<EpicRtcVideoBufferInterface> InputBuffer(VideoFrame._buffer);
300 Если (!InputBuffer)
302   Возвращает EpicRtcMediaResult::Error
305 Объявляет — FEpicRtcVideoBufferMultiFormatLayered* VideoBufferLayered = StaticCast<FEpicRtcVideoBufferMultiFormatLayered*>(InputBuffer.GetReference());
307 Объявляет — TRefCountPtr<FEpicRtcVideoBufferMultiFormat> VideoBufferMultiFormat = VideoBufferLayered->GetLayer({ static_cast<int>(EncoderConfig._width), static_cast<int>(EncoderConfig._height) });
309 Если (!VideoBufferMultiFormat)
312   Возвращает EpicRtcMediaResult::Error
316 Объявляет — IPixelCaptureOutputFrame* AdaptedLayer;
317 Если (std::is_same_v<TVideoResource, FVideoResourceRHI>)
319   Записывает в AdaptedLayer значение VideoBufferMultiFormat->RequestFormat(PixelCaptureBufferFormat::FORMAT_RHI)
321 Иначе
321   Если (std::is_same_v<TVideoResource, FVideoResourceCPU>)
323     Записывает в AdaptedLayer значение VideoBufferMultiFormat->RequestFormat(PixelCaptureBufferFormat::FORMAT_I420)
325   Иначе
327     Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "VideoResource isn't a compatible type! Expected either a FVideoResourceRHI or FVideoResourceCPU. Received: {0}", UE_STRINGIZE(TVideoResource))
328     Возвращает EpicRtcMediaResult::Error
331 Если (!AdaptedLayer)
334   Возвращает EpicRtcMediaResult::Ok
337 Объявляет — const int Width = VideoBufferMultiFormat->GetWidth();
338 Объявляет — const int Height = VideoBufferMultiFormat->GetHeight();
342 Вызывает UpdateFrameMetadataPreEncode(*AdaptedLayer)
344 Объявляет — TSharedPtr<TVideoResource> VideoResource;
345 Если (std::is_same_v<TVideoResource, FVideoResourceRHI>)
347   Объявляет — const FPixelCaptureOutputFrameRHI& RHILayer = StaticCast<const FPixelCaptureOutputFrameRHI&>(*AdaptedLayer);
349   Если (RHILayer.GetFrameTexture() == nullptr)
351     Возвращает EpicRtcMediaResult::Ok
354   Записывает в VideoResource значение MakeShared<FVideoResourceRHI>( Encoder->GetDevice().ToSharedRef(), FVideoResourceRHI::FRawData{ RHILayer.GetFrameTexture(), nullptr, 0 })
358 Иначе
358   Если (std::is_same_v<TVideoResource, FVideoResourceCPU>)
360     Объявляет — const FPixelCaptureOutputFrameI420& CPULayer = StaticCast<const FPixelCaptureOutputFrameI420&>(*AdaptedLayer);
362     Если (CPULayer.GetI420Buffer() == nullptr)
364       Возвращает EpicRtcMediaResult::Ok
367     Записывает в VideoResource значение MakeShared<FVideoResourceCPU>( Encoder->GetDevice().ToSharedRef(), MakeShareable<uint8>(CPULayer.GetI420Buffer()->GetMutableData(), TFakeDeleter<uint8>()), FAVLayout(CPULayer.GetI420Buffer()->GetStrideY(), 0, CPULayer.GetI420Buffer()->GetSize()), FVideoDescriptor(EVideoFormat::YUV420, Width, Height))
373   Иначе
375     Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "VideoResource isn't a compatible type! Expected either a FVideoResourceRHI or FVideoResourceCPU. Received: {0}", UE_STRINGIZE(TVideoResource))
376     Возвращает EpicRtcMediaResult::Error
379 Объявляет — const bool bKeyFrame = (FrameTypes && FrameTypes->Size() > 0 && (FrameTypes->Get()[0] == EpicRtcVideoFrameType::I));
383 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("TVideoEncoder::SendFrame", PixelStreaming2Channel)
384 Вызывает Encoder->SendFrame(VideoResource, VideoFrame._timestampUs, bKeyFrame)
387 Вызывает UpdateFrameMetadataPostEncode(*AdaptedLayer)
389 Объявляет — FVideoPacket Packet;
390 Цикл с условием — while (Encoder->ReceivePacket(Packet))
392   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("TVideoEncoder::ReceivePacket", PixelStreaming2Channel)
394   Объявляет — TRefCountPtr<FEpicRtcEncodedVideoBuffer> EncodedBuffer = new FEpicRtcEncodedVideoBuffer(Packet.DataPtr.Get(), Packet.DataSize);
396   Объявляет — EpicRtcEncodedVideoFrame EncodedFrame = { ._width = Width, ._height = Height, ._timestampUs = VideoFrame._timestampUs, ._timestampRtp = VideoFrame._timestampRtp, ._frameType = Packet.bIsKeyframe ? EpicRtcVideoFrameType::I : EpicRtcVideoFrameType::P, ._qp = static_cast<int>(Packet.QP), ._buffer = EncodedBuffer, ._spatialIndex = Packet.SpatialIndex.Get(0), ._hasSpatialIndex = Packet.SpatialIndex.IsSet(), ._temporalIndex = Packet.TemporalIndex.Get(0), ._hasTemporalIndex = Packet.TemporalIndex.IsSet(), };
410   Объявляет — EpicRtcCodecSpecificInfo CodecSpecificInfo = { ._codec = CodecInfo->GetCodec() };
414   Если (CodecInfo->GetCodec() == EpicRtcVideoCodec::H264)
416     Объявляет — constexpr uint8_t kNoTemporalIdx = 0xff;
417     Записывает в CodecSpecificInfo._codecSpecific._h264 значение { ._isSingleNAL = false, ._temporalIdx = kNoTemporalIdx, ._baseLayerSync = false, ._isIDR = static_cast<bool>(Packet.bIsKeyframe) }
424   Иначе
424     Если (CodecInfo->GetCodec() == EpicRtcVideoCodec::VP8)
426       Вызывает memset(&CodecSpecificInfo._codecSpecific._vp8, 0, sizeof(CodecSpecificInfo._codecSpecific._vp8))
428       Объявляет — EpicRtcCodecSpecificInfoVP8& VP8Info = CodecSpecificInfo._codecSpecific._vp8;
430       Записывает в VP8Info._nonReference значение Packet.CodecSpecificInfo.CodecSpecific.VP8.bNonReference
431       Записывает в VP8Info._temporalIdx значение Packet.CodecSpecificInfo.CodecSpecific.VP8.TemporalIdx
432       Записывает в VP8Info._layerSync значение Packet.CodecSpecificInfo.CodecSpecific.VP8.bLayerSync
433       Записывает в VP8Info._keyIdx значение Packet.CodecSpecificInfo.CodecSpecific.VP8.KeyIdx
434       Записывает в VP8Info._useExplicitDependencies значение Packet.CodecSpecificInfo.CodecSpecific.VP8.bUseExplicitDependencies
435       Записывает в VP8Info._referencedBuffersCount значение Packet.CodecSpecificInfo.CodecSpecific.VP8.ReferencedBuffersCount
436       Записывает в VP8Info._updatedBuffersCount значение Packet.CodecSpecificInfo.CodecSpecific.VP8.UpdatedBuffersCount
438       Вызывает FMemory::Memcpy(VP8Info._referencedBuffers, Packet.CodecSpecificInfo.CodecSpecific.VP8.ReferencedBuffers, sizeof(size_t) * Packet.CodecSpecificInfo.CodecSpecific.VP8.BuffersCount)
439       Вызывает FMemory::Memcpy(VP8Info._updatedBuffers, Packet.CodecSpecificInfo.CodecSpecific.VP8.UpdatedBuffers, sizeof(size_t) * Packet.CodecSpecificInfo.CodecSpecific.VP8.BuffersCount)
441     Иначе
441       Если (CodecInfo->GetCodec() == EpicRtcVideoCodec::VP9)
443         Записывает в CodecSpecificInfo._endOfPicture значение Packet.CodecSpecificInfo.bEndOfPicture
444         Если (Packet.CodecSpecificInfo.GenericFrameInfo.IsSet())
446           Записывает в CodecSpecificInfo._genericFrameInfo значение new FEpicRtcGenericFrameInfo(Packet.CodecSpecificInfo.GenericFrameInfo.GetValue())
447           Вызывает CodecSpecificInfo._genericFrameInfo->AddRef()
448           Записывает в CodecSpecificInfo._hasGenericFrameInfo значение true
451         Если (Packet.CodecSpecificInfo.TemplateStructure.IsSet())
453           Записывает в CodecSpecificInfo._templateStructure значение new FEpicRtcFrameDependencyStructure(Packet.CodecSpecificInfo.TemplateStructure.GetValue())
454           Вызывает CodecSpecificInfo._templateStructure->AddRef()
455           Записывает в CodecSpecificInfo._hasTemplateStructure значение true
458         Вызывает memset(&CodecSpecificInfo._codecSpecific._vp9, 0, sizeof(CodecSpecificInfo._codecSpecific._vp9))
460         Объявляет — EpicRtcCodecSpecificInfoVP9& VP9Info = CodecSpecificInfo._codecSpecific._vp9;
462         Записывает в VP9Info._firstFrameInPicture значение Packet.CodecSpecificInfo.CodecSpecific.VP9.bFirstFrameInPicture
463         Записывает в VP9Info._interPicPredicted значение Packet.CodecSpecificInfo.CodecSpecific.VP9.bInterPicPredicted
464         Записывает в VP9Info._flexibleMode значение Packet.CodecSpecificInfo.CodecSpecific.VP9.bFlexibleMode
465         Записывает в VP9Info._ssDataAvailable значение Packet.CodecSpecificInfo.CodecSpecific.VP9.bSSDataAvailable
466         Записывает в VP9Info._nonRefForInterLayerPred значение Packet.CodecSpecificInfo.CodecSpecific.VP9.bNonRefForInterLayerPred
468         Записывает в VP9Info._temporalIdx значение Packet.CodecSpecificInfo.CodecSpecific.VP9.TemporalIdx
469         Записывает в VP9Info._temporalUpSwitch значение Packet.CodecSpecificInfo.CodecSpecific.VP9.bTemporalUpSwitch
470         Записывает в VP9Info._interLayerPredicted значение Packet.CodecSpecificInfo.CodecSpecific.VP9.bInterLayerPredicted
471         Записывает в VP9Info._gofIdx значение Packet.CodecSpecificInfo.CodecSpecific.VP9.GofIdx
473         Записывает в VP9Info._numSpatialLayers значение Packet.CodecSpecificInfo.CodecSpecific.VP9.NumSpatialLayers
474         Записывает в VP9Info._firstActiveLayer значение Packet.CodecSpecificInfo.CodecSpecific.VP9.FirstActiveLayer
475         Записывает в VP9Info._spatialLayerResolutionPresent значение Packet.CodecSpecificInfo.CodecSpecific.VP9.bSpatialLayerResolutionPresent
476         Вызывает FMemory::Memcpy(VP9Info._width, Packet.CodecSpecificInfo.CodecSpecific.VP9.Width, sizeof(uint16) * UE::AVCodecCore::VP9::MaxNumberOfSpatialLayers)
477         Вызывает FMemory::Memcpy(VP9Info._height, Packet.CodecSpecificInfo.CodecSpecific.VP9.Height, sizeof(uint16) * UE::AVCodecCore::VP9::MaxNumberOfSpatialLayers)
479         Записывает в VP9Info._gof._numFramesInGof значение Packet.CodecSpecificInfo.CodecSpecific.VP9.Gof.NumFramesInGof
480         Цикл — for (size_t i = 0; i < VP9Info._gof._numFramesInGof; ++i)
482           Записывает в VP9Info._gof._temporalIdx[i] значение Packet.CodecSpecificInfo.CodecSpecific.VP9.Gof.TemporalIdx[i]
483           Записывает в VP9Info._gof._temporalUpSwitch[i] значение Packet.CodecSpecificInfo.CodecSpecific.VP9.Gof.TemporalUpSwitch[i]
484           Записывает в VP9Info._gof._numRefPics[i] значение Packet.CodecSpecificInfo.CodecSpecific.VP9.Gof.NumRefPics[i]
485           Цикл — for (uint8_t r = 0; r < VP9Info._gof._numRefPics[i]; ++r)
487             Записывает в VP9Info._gof._pidDiff[i][r] значение Packet.CodecSpecificInfo.CodecSpecific.VP9.Gof.PidDiff[i][r]
490         Записывает в VP9Info._numRefPics значение Packet.CodecSpecificInfo.CodecSpecific.VP9.NumRefPics
492         Вызывает FMemory::Memcpy(VP9Info._pDiff, Packet.CodecSpecificInfo.CodecSpecific.VP9.PDiff, sizeof(uint8) * UE::AVCodecCore::VP9::MaxRefPics)
495   Вызывает MaybeDumpFrame(EncodedFrame)
497   Вызывает UpdateFrameMetadataPrePacketization(*AdaptedLayer)
498   Объявляет — EpicRtcVideoEncodedResult Result = VideoEncoderCallback->Encoded(EncodedFrame, CodecSpecificInfo);
499   Вызывает UpdateFrameMetadataPostPacketization(*AdaptedLayer)
504   Если (Result._error)
506     Если (bDidLastEncodedFramePushFail)
508       Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "PixelStreamingVideoEncoder: Failed to push previous and current encoded frame.")
510     Иначе
512       Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Log, "PixelStreamingVideoEncoder: Failed to push encoded frame. This is expected when the stream is shutting down.")
514     Записывает в bDidLastEncodedFramePushFail значение true
516   Иначе
518     Записывает в bDidLastEncodedFramePushFail значение false
522 Возвращает EpicRtcMediaResult::Ok
```

<a id="sym-468177"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::RegisterCallback

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.cpp, строка 526 · function

```
void UE::PixelStreaming2::TEpicRtcVideoEncoder::RegisterCallback(EpicRtcVideoEncoderCallbackInterface * InCallback)
```

Выполняет присваивание VideoEncoderCallback из InCallback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 526–529

```
528 Записывает в VideoEncoderCallback значение InCallback
```

<a id="sym-468178"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::Reset

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.cpp, строка 532 · function

```
void UE::PixelStreaming2::TEpicRtcVideoEncoder::Reset()
```

AST · строки 532–536

```
533 Пустое тело функции.
```

<a id="sym-468179"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::UpdateConfig

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.cpp, строка 539 · function

```
void UE::PixelStreaming2::TEpicRtcVideoEncoder::UpdateConfig()
```

AST · строки 539–673

```
541 Если (!Encoder)
543   Завершает вызов без значения
547 Объявляет — FVideoEncoderConfig VideoConfigMinimal = Encoder->GetMinimalConfig();
548 Объявляет — FVideoEncoderConfig* VideoConfig = &VideoConfigMinimal;
550 Выбор ветви — switch (CodecInfo->GetCodec())
552   Ветка EpicRtcVideoCodec::H264
554     Если (Encoder->GetInstance()->template Has<FVideoEncoderConfigH264>())
556       Объявляет — FVideoEncoderConfigH264& VideoConfigH264 = Encoder->GetInstance()->template Edit<FVideoEncoderConfigH264>();
557       Записывает в VideoConfig значение &VideoConfigH264
559       Записывает в VideoConfigH264.Profile значение GetEnumFromCVar<EH264Profile>(UPixelStreaming2PluginSettings::CVarEncoderH264Profile)
564     Объявляет — uint32_t BitrateSum = SumAndResetBitrates();
566     Если (BitrateSum > 0)
568       Записывает в EpicRtcProposedTargetBitrate значение BitrateSum
570     Выходит из ближайшего цикла или switch — break;
572   Ветка EpicRtcVideoCodec::AV1
574     Если (Encoder->GetInstance()->template Has<FVideoEncoderConfigAV1>())
576       Объявляет — FVideoEncoderConfigAV1& VideoConfigAV1 = Encoder->GetInstance()->template Edit<FVideoEncoderConfigAV1>();
577       Записывает в VideoConfig значение &VideoConfigAV1
582     Объявляет — uint32_t BitrateSum = SumAndResetBitrates();
584     Если (BitrateSum > 0)
586       Записывает в EpicRtcProposedTargetBitrate значение BitrateSum
588     Выходит из ближайшего цикла или switch — break;
590   Ветка EpicRtcVideoCodec::VP8
592     Если (Encoder->GetInstance()->template Has<FVideoEncoderConfigVP8>())
594       Объявляет — FVideoEncoderConfigVP8& VideoConfigVP8 = Encoder->GetInstance()->template Edit<FVideoEncoderConfigVP8>();
595       Записывает в VideoConfig значение &VideoConfigVP8
600     Объявляет — uint32_t BitrateSum = SumAndResetBitrates();
602     Если (BitrateSum > 0)
604       Записывает в EpicRtcProposedTargetBitrate значение BitrateSum
606     Выходит из ближайшего цикла или switch — break;
608   Ветка EpicRtcVideoCodec::VP9
610     Если (Encoder->GetInstance()->template Has<FVideoEncoderConfigVP9>())
612       Объявляет — FVideoEncoderConfigVP9& VideoConfigVP9 = Encoder->GetInstance()->template Edit<FVideoEncoderConfigVP9>();
613       Записывает в VideoConfig значение &VideoConfigVP9
616     Цикл — for (size_t si = 0; si < Video::MaxSpatialLayers; ++si)
618       Цикл — for (size_t ti = 0; ti < Video::MaxTemporalStreams; ++ti)
620         Если (EpicRtcTargetBitrates[si][ti].IsSet())
622           Записывает в VideoConfig->Bitrates[si][ti] значение EpicRtcTargetBitrates[si][ti].GetValue()
624         Вызывает EpicRtcTargetBitrates[si][ti].Reset()
629     Цикл — for (size_t i = 0; i < EncoderConfig._spatialLayers->Size(); i++)
631       Объявляет — EpicRtcSpatialLayer SpatialLayer = EncoderConfig._spatialLayers->Get()[i];
632       Записывает в VideoConfig->SpatialLayers[i] значение FSpatialLayer{ .Width = static_cast<uint32>(SpatialLayer._resolution._width), .Height = static_cast<uint32>(SpatialLayer._resolution._height), .Framerate = SpatialLayer._maxFramerate, .NumberOfTemporalLayers = SpatialLayer._numberOfTemporalLayers, .MaxBitrate = static_cast<int32>(SpatialLayer._maxBitrate), .TargetBitrate = static_cast<int32>(SpatialLayer._targetBitrate), .MinBitrate = static_cast<int32>(SpatialLayer._minBitrate), .MaxQP = static_cast<int32>(SpatialLayer._qpMax), .bActive = static_cast<bool>(SpatialLayer._active) }
644     Выходит из ближайшего цикла или switch — break;
647   Ветка default
649     Вызывает checkNoEntry()
652 Если (EpicRtcTargetFramerate.IsSet())
654   Записывает в VideoConfig->TargetFramerate значение EpicRtcTargetFramerate.GetValue()
655   Вызывает EpicRtcTargetFramerate.Reset()
659 Объявляет — const int32 TargetBitrateCVar = UPixelStreaming2PluginSettings::CVarEncoderTargetBitrate.GetValueOnAnyThread();
661 Записывает в VideoConfig->MinBitrate значение UPixelStreaming2PluginSettings::CVarWebRTCMinBitrate.GetValueOnAnyThread()
662 Записывает в VideoConfig->MaxBitrate значение UPixelStreaming2PluginSettings::CVarWebRTCMaxBitrate.GetValueOnAnyThread()
663 Записывает в VideoConfig->TargetBitrate значение TargetBitrateCVar > -1 ? TargetBitrateCVar : EpicRtcProposedTargetBitrate
664 Записывает в VideoConfig->MinQuality значение UPixelStreaming2PluginSettings::CVarEncoderMinQuality.GetValueOnAnyThread()
665 Записывает в VideoConfig->MaxQuality значение UPixelStreaming2PluginSettings::CVarEncoderMaxQuality.GetValueOnAnyThread()
666 Записывает в VideoConfig->RateControlMode значение ERateControlMode::CBR
667 Записывает в VideoConfig->MultipassMode значение EMultipassMode::Quarter
668 Записывает в VideoConfig->bFillData значение false
669 Записывает в VideoConfig->Width значение EncoderConfig._width
670 Записывает в VideoConfig->Height значение EncoderConfig._height
672 Вызывает Encoder->SetMinimalConfig(*VideoConfig)
```

<a id="sym-468180"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::OnEncoderDebugDumpFrameChanged

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.cpp, строка 676 · function

```
void UE::PixelStreaming2::TEpicRtcVideoEncoder::OnEncoderDebugDumpFrameChanged(IConsoleVariable * Var)
```

AST · строки 676–686

```
678 Если (Var->GetBool())
680   Вызывает CreateDumpFile()
682 Иначе
684   Записывает в FileHandle значение nullptr
```

<a id="sym-468181"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::CreateDumpFile

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.cpp, строка 689 · function

```
void UE::PixelStreaming2::TEpicRtcVideoEncoder::CreateDumpFile()
```

AST · строки 689–694

```
691 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
692 Объявляет — FString TempFilePath = FPaths::CreateTempFilename(*FPaths::ProjectSavedDir(), TEXT("encoded_frame"), TEXT(".raw"));
693 Записывает в FileHandle значение PlatformFile.OpenWrite(*TempFilePath)
```

<a id="sym-468182"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::MaybeDumpFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.cpp, строка 697 · function

```
void UE::PixelStreaming2::TEpicRtcVideoEncoder::MaybeDumpFrame(EpicRtcEncodedVideoFrame const & EncodedImage)
```

AST · строки 697–708

```
700 Если (!FileHandle)
702   Завершает вызов без значения
706 Вызывает FileHandle->Write(EncodedImage._buffer->GetData(), EncodedImage._buffer->GetSize())
707 Вызывает FileHandle->Flush()
```

<a id="sym-468183"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::SumAndResetBitrates

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.cpp, строка 711 · function

```
uint32_t UE::PixelStreaming2::TEpicRtcVideoEncoder::SumAndResetBitrates()
```

AST · строки 711–727

```
713 Объявляет — uint32_t SumBps = 0;
714 Цикл — for (size_t si = 0; si < Video::MaxSpatialLayers; ++si)
716   Цикл — for (size_t ti = 0; ti < Video::MaxTemporalStreams; ++ti)
718     Если (EpicRtcTargetBitrates[si][ti].IsSet())
720       Обновляет SumBps операцией += с EpicRtcTargetBitrates[si][ti].GetValue()
722     Вызывает EpicRtcTargetBitrates[si][ti].Reset()
726 Возвращает SumBps
```

<a id="sym-468184"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::UpdateFrameMetadataPreEncode

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.cpp, строка 730 · function

```
void UE::PixelStreaming2::TEpicRtcVideoEncoder::UpdateFrameMetadataPreEncode(IPixelCaptureOutputFrame & Frame)
```

AST · строки 730–739

```
732 Объявляет — FPixelCaptureFrameMetadata& FrameMetadata = Frame.Metadata;
733 Операция — FrameMetadata.UseCount++
734 Записывает в FrameMetadata.LastEncodeStartTime значение FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64())
735 Если (FrameMetadata.UseCount == 1)
737   Записывает в FrameMetadata.FirstEncodeStartTime значение FrameMetadata.LastEncodeStartTime
```

<a id="sym-468185"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::UpdateFrameMetadataPostEncode

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.cpp, строка 742 · function

```
void UE::PixelStreaming2::TEpicRtcVideoEncoder::UpdateFrameMetadataPostEncode(IPixelCaptureOutputFrame & Frame)
```

AST · строки 742–748

```
744 Объявляет — FPixelCaptureFrameMetadata& FrameMetadata = Frame.Metadata;
745 Записывает в FrameMetadata.LastEncodeEndTime значение FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64())
747 Вызывает FStats::Get()->AddFrameTimingStats(FrameMetadata, { Frame.GetWidth(), Frame.GetHeight() })
```

<a id="sym-468186"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::UpdateFrameMetadataPrePacketization

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.cpp, строка 751 · function

```
void UE::PixelStreaming2::TEpicRtcVideoEncoder::UpdateFrameMetadataPrePacketization(IPixelCaptureOutputFrame & Frame)
```

AST · строки 751–759

```
753 Объявляет — FPixelCaptureFrameMetadata& FrameMetadata = Frame.Metadata;
754 Записывает в FrameMetadata.LastPacketizationStartTime значение FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64())
755 Если (FrameMetadata.UseCount == 1)
757   Записывает в FrameMetadata.FirstPacketizationStartTime значение FrameMetadata.LastPacketizationStartTime
```

<a id="sym-468187"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::UpdateFrameMetadataPostPacketization

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.cpp, строка 762 · function

```
void UE::PixelStreaming2::TEpicRtcVideoEncoder::UpdateFrameMetadataPostPacketization(IPixelCaptureOutputFrame & Frame)
```

AST · строки 762–768

```
764 Объявляет — FPixelCaptureFrameMetadata& FrameMetadata = Frame.Metadata;
765 Записывает в FrameMetadata.LastPacketizationEndTime значение FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64())
767 Вызывает FStats::Get()->AddFrameTimingStats(FrameMetadata, { Frame.GetWidth(), Frame.GetHeight() })
```

<a id="sym-468188"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::TEpicRtcVideoEncoder

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.h, строка 26 · prototype

```
UE::PixelStreaming2::TEpicRtcVideoEncoder::TEpicRtcVideoEncoder(EpicRtcVideoCodecInfoInterface * InCodecInfo)
```

[Разбор связанной реализации](symbols-0469.md#sym-468167)

<a id="sym-468189"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::GetName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.h, строка 30 · prototype

```
EpicRtcStringView UE::PixelStreaming2::TEpicRtcVideoEncoder::GetName() const
```

[Разбор связанной реализации](symbols-0469.md#sym-468169)

Комментарий исходника

```
Begin EpicRtcVideoEncoderInterface
```

<a id="sym-468190"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::GetConfig

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.h, строка 31 · prototype

```
EpicRtcVideoEncoderConfig UE::PixelStreaming2::TEpicRtcVideoEncoder::GetConfig() const
```

[Разбор связанной реализации](symbols-0469.md#sym-468171)

<a id="sym-468191"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::SetConfig

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.h, строка 32 · prototype

```
EpicRtcMediaResult UE::PixelStreaming2::TEpicRtcVideoEncoder::SetConfig(const EpicRtcVideoEncoderConfig & VideoEncoderConfig)
```

[Разбор связанной реализации](symbols-0469.md#sym-468174)

<a id="sym-468192"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::GetInfo

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.h, строка 33 · prototype

```
EpicRtcVideoEncoderInfo UE::PixelStreaming2::TEpicRtcVideoEncoder::GetInfo()
```

[Разбор связанной реализации](symbols-0469.md#sym-468175)

<a id="sym-468193"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::Encode

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.h, строка 34 · prototype

```
EpicRtcMediaResult UE::PixelStreaming2::TEpicRtcVideoEncoder::Encode(const EpicRtcVideoFrame & VideoFrame,EpicRtcVideoFrameTypeArrayInterface * FrameTypes)
```

[Разбор связанной реализации](symbols-0469.md#sym-468176)

<a id="sym-468194"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::RegisterCallback

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.h, строка 35 · prototype

```
void UE::PixelStreaming2::TEpicRtcVideoEncoder::RegisterCallback(EpicRtcVideoEncoderCallbackInterface * InCallback)
```

[Разбор связанной реализации](symbols-0469.md#sym-468177)

<a id="sym-468195"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::Reset

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.h, строка 36 · prototype

```
void UE::PixelStreaming2::TEpicRtcVideoEncoder::Reset()
```

[Разбор связанной реализации](symbols-0469.md#sym-468178)

<a id="sym-468196"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::CreateEncoder

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.h, строка 58 · prototype

```
TSharedPtr<TVideoEncoder<TVideoResource>> UE::PixelStreaming2::TEpicRtcVideoEncoder::CreateEncoder(const EpicRtcVideoEncoderConfig & Config,const EpicRtcVideoCodec Codec)
```

[Разбор связанной реализации](symbols-0469.md#sym-468172)

<a id="sym-468197"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::SetInitialSettings

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.h, строка 59 · prototype

```
void UE::PixelStreaming2::TEpicRtcVideoEncoder::SetInitialSettings(const EpicRtcVideoEncoderConfig & CodecSettings,FVideoEncoderConfig & VideoConfig)
```

[Разбор связанной реализации](symbols-0469.md#sym-468173)

<a id="sym-468198"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::UpdateConfig

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.h, строка 60 · prototype

```
void UE::PixelStreaming2::TEpicRtcVideoEncoder::UpdateConfig()
```

[Разбор связанной реализации](symbols-0469.md#sym-468179)

<a id="sym-468199"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::MaybeDumpFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.h, строка 61 · prototype

```
void UE::PixelStreaming2::TEpicRtcVideoEncoder::MaybeDumpFrame(EpicRtcEncodedVideoFrame const & EncodedImage)
```

[Разбор связанной реализации](symbols-0469.md#sym-468182)

<a id="sym-468200"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::SumAndResetBitrates

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.h, строка 62 · prototype

```
uint32_t UE::PixelStreaming2::TEpicRtcVideoEncoder::SumAndResetBitrates()
```

[Разбор связанной реализации](symbols-0469.md#sym-468183)

<a id="sym-468201"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::UpdateFrameMetadataPreEncode

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.h, строка 64 · prototype

```
void UE::PixelStreaming2::TEpicRtcVideoEncoder::UpdateFrameMetadataPreEncode(IPixelCaptureOutputFrame & Frame)
```

[Разбор связанной реализации](symbols-0469.md#sym-468184)

<a id="sym-468202"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::UpdateFrameMetadataPostEncode

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.h, строка 65 · prototype

```
void UE::PixelStreaming2::TEpicRtcVideoEncoder::UpdateFrameMetadataPostEncode(IPixelCaptureOutputFrame & Frame)
```

[Разбор связанной реализации](symbols-0469.md#sym-468185)

<a id="sym-468203"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::UpdateFrameMetadataPrePacketization

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.h, строка 66 · prototype

```
void UE::PixelStreaming2::TEpicRtcVideoEncoder::UpdateFrameMetadataPrePacketization(IPixelCaptureOutputFrame & Frame)
```

[Разбор связанной реализации](symbols-0469.md#sym-468186)

<a id="sym-468204"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::UpdateFrameMetadataPostPacketization

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.h, строка 67 · prototype

```
void UE::PixelStreaming2::TEpicRtcVideoEncoder::UpdateFrameMetadataPostPacketization(IPixelCaptureOutputFrame & Frame)
```

[Разбор связанной реализации](symbols-0469.md#sym-468187)

<a id="sym-468205"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::OnEncoderDebugDumpFrameChanged

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.h, строка 69 · prototype

```
void UE::PixelStreaming2::TEpicRtcVideoEncoder::OnEncoderDebugDumpFrameChanged(IConsoleVariable * Var)
```

[Разбор связанной реализации](symbols-0469.md#sym-468180)

<a id="sym-468206"></a>

## UE::PixelStreaming2::TEpicRtcVideoEncoder::CreateDumpFile

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoder.h, строка 70 · prototype

```
void UE::PixelStreaming2::TEpicRtcVideoEncoder::CreateDumpFile()
```

[Разбор связанной реализации](symbols-0469.md#sym-468181)

<a id="sym-468207"></a>

## __anond3ddabc80111::CreateEncoder

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoderInitializer.cpp, строка 24 · function

```
EpicRtcVideoEncoderInterface * __anond3ddabc80111::CreateEncoder(EpicRtcVideoCodecInfoInterface * CodecInfo)
```

AST · строки 24–38

```
26 Объявляет — EpicRtcVideoEncoderInterface* Encoder = nullptr;
28 Если (UE::PixelStreaming2::IsHardwareEncoderSupported<TConfig>())
30   Записывает в Encoder значение new UE::PixelStreaming2::TEpicRtcVideoEncoder<FVideoResourceRHI>(CodecInfo)
32 Иначе
32   Если (UE::PixelStreaming2::IsSoftwareEncoderSupported<TConfig>())
34     Записывает в Encoder значение new UE::PixelStreaming2::TEpicRtcVideoEncoder<FVideoResourceCPU>(CodecInfo)
37 Возвращает Encoder
```

<a id="sym-468208"></a>

## __anond3ddabc80111::CreateEncoder

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoderInitializer.cpp, строка 41 · prototype

```
EpicRtcVideoEncoderInterface * __anond3ddabc80111::CreateEncoder(EpicRtcVideoCodecInfoInterface * CodecInfo)
```

[Разбор связанной реализации](symbols-0469.md#sym-468207)

Комментарий исходника

```
Explicit initialisation. We don't want this util namespace public
```

<a id="sym-468209"></a>

## __anond3ddabc80111::CreateEncoder

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoderInitializer.cpp, строка 42 · prototype

```
EpicRtcVideoEncoderInterface * __anond3ddabc80111::CreateEncoder(EpicRtcVideoCodecInfoInterface * CodecInfo)
```

[Разбор связанной реализации](symbols-0469.md#sym-468207)

<a id="sym-468210"></a>

## __anond3ddabc80111::CreateEncoder

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoderInitializer.cpp, строка 43 · prototype

```
EpicRtcVideoEncoderInterface * __anond3ddabc80111::CreateEncoder(EpicRtcVideoCodecInfoInterface * CodecInfo)
```

[Разбор связанной реализации](symbols-0469.md#sym-468207)

<a id="sym-468211"></a>

## __anond3ddabc80111::CreateEncoder

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoderInitializer.cpp, строка 44 · prototype

```
EpicRtcVideoEncoderInterface * __anond3ddabc80111::CreateEncoder(EpicRtcVideoCodecInfoInterface * CodecInfo)
```

[Разбор связанной реализации](symbols-0469.md#sym-468207)

<a id="sym-468212"></a>

## UE::PixelStreaming2::FEpicRtcVideoEncoderInitializer::CreateEncoder

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoderInitializer.cpp, строка 49 · function

```
void UE::PixelStreaming2::FEpicRtcVideoEncoderInitializer::CreateEncoder(EpicRtcVideoCodecInfoInterface * CodecInfo,EpicRtcVideoEncoderInterface ** OutEncoder)
```

AST · строки 49–82

```
51 Объявляет — EpicRtcVideoEncoderInterface* Encoder = nullptr;
53 Выбор ветви — switch (CodecInfo->GetCodec())
55   Ветка EpicRtcVideoCodec::H264
56     Записывает в Encoder значение ::CreateEncoder<FVideoEncoderConfigH264>(CodecInfo)
57     Выходит из ближайшего цикла или switch — break;
58   Ветка EpicRtcVideoCodec::AV1
59     Записывает в Encoder значение ::CreateEncoder<FVideoEncoderConfigAV1>(CodecInfo)
60     Выходит из ближайшего цикла или switch — break;
61   Ветка EpicRtcVideoCodec::VP8
62     Записывает в Encoder значение ::CreateEncoder<FVideoEncoderConfigVP8>(CodecInfo)
63     Выходит из ближайшего цикла или switch — break;
64   Ветка EpicRtcVideoCodec::VP9
65     Записывает в Encoder значение ::CreateEncoder<FVideoEncoderConfigVP9>(CodecInfo)
66     Выходит из ближайшего цикла или switch — break;
67   Ветка default
69     Вызывает checkNoEntry()
72 Если (!Encoder)
74   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Failed to create encoder!")
75   Завершает вызов без значения
79 Вызывает Encoder->AddRef()
81 Записывает в *OutEncoder значение Encoder
```

<a id="sym-468213"></a>

## UE::PixelStreaming2::FEpicRtcVideoEncoderInitializer::GetName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoderInitializer.cpp, строка 84 · function

```
EpicRtcStringView UE::PixelStreaming2::FEpicRtcVideoEncoderInitializer::GetName()
```

AST · строки 84–88

```
86 Объявляет — static FUtf8String Name("PixelStreamingVideoEncoder");
87 Возвращает UE::PixelStreaming2::ToEpicRtcStringView(Name)
```

<a id="sym-468214"></a>

## UE::PixelStreaming2::FEpicRtcVideoEncoderInitializer::GetSupportedCodecs

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoderInitializer.cpp, строка 94 · function

```
EpicRtcVideoCodecInfoArrayInterface * UE::PixelStreaming2::FEpicRtcVideoEncoderInitializer::GetSupportedCodecs()
```

AST · строки 94–183

```
97 Объявляет — static const TMap<EVideoCodec, TArray<TRefCountPtr<EpicRtcVideoCodecInfoInterface>>> SupportedCodecMap = CreateSupportedEncoderMap();
99 Объявляет — EVideoCodec SelectedCodec = UE::PixelStreaming2::GetEnumFromString<EVideoCodec>(GSelectedCodec);
100 Объявляет — const bool bNegotiateCodecs = UPixelStreaming2PluginSettings::CVarWebRTCNegotiateCodecs.GetValueOnAnyThread();
103 Объявляет — TArray<TRefCountPtr<EpicRtcVideoCodecInfoInterface>> SupportedCodecs;
105 Объявляет — TSet<EVideoCodec> DenyListedCodecs;
107 Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_LINUX
108   Если ((SelectedCodec == EVideoCodec::H264 || SelectedCodec == EVideoCodec::AV1 || bNegotiateCodecs) && IsRHIDeviceNVIDIA())
110     Объявляет — int32 NumEncoderSessions = NvmlEncoder::GetEncoderSessionCount(0);
111     Объявляет — int32 MaxCVarAllowedSessions = UPixelStreaming2PluginSettings::CVarEncoderMaxSessions.GetValueOnAnyThread();
112     Объявляет — bool bCanCreateHardwareEncoder = true;
114     Если (MaxCVarAllowedSessions != -1 && NumEncoderSessions != -1)
117       Обновляет bCanCreateHardwareEncoder операцией &= с NumEncoderSessions < MaxCVarAllowedSessions
119     Иначе
119       Если (MaxCVarAllowedSessions == -1)
122         Обновляет bCanCreateHardwareEncoder операцией &= с NvmlEncoder::IsEncoderSessionAvailable(0)
125     Если (!bCanCreateHardwareEncoder)
129       Вызывает UE::PixelStreaming2::DoOnGameThread([]() { UPixelStreaming2PluginSettings::CVarEncoderCodec.AsVariable()->Set(*UE::PixelStreaming2::GetCVarStringFromEnum(EVideoCodec::VP8)); if (UPixelStreaming2Delegates* Delegates = UPixelStreaming2Delegates::Get()) { Delegates->OnFallbackToSoftwareEncoding.Broadcast(); Delegates->OnFallbackToSoftwareEncodingNative.Broadcast(); } })
138       Записывает в GSelectedCodec значение TEXT("VP8")
139       Записывает в SelectedCodec значение EVideoCodec::VP8
140       Вызывает UE_LOGF(LogPixelStreaming2RTC, Warning, "No more HW encoders available. Falling back to software encoding")
141       Вызывает DenyListedCodecs.Add(EVideoCodec::H264)
142       Вызывает DenyListedCodecs.Add(EVideoCodec::AV1)
148 Если (!bNegotiateCodecs)
150   Если (DenyListedCodecs.Contains(SelectedCodec))
152     Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Selected codec was denied - most like due to lack of hw encoder sessions.")
154   Иначе
154     Если (SupportedCodecMap.Contains(SelectedCodec))
156       Вызывает SupportedCodecs.Append(SupportedCodecMap[SelectedCodec])
158     Иначе
160       Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Selected codec was not a supported codec.")
163 Иначе
165   Если (UPixelStreaming2PluginSettings::CVarEncoderEnableSimulcast.GetValueOnAnyThread())
168     Вызывает DenyListedCodecs.Add(EVideoCodec::VP9)
169     Вызывает DenyListedCodecs.Add(EVideoCodec::AV1)
170     Вызывает UE_LOGF(LogPixelStreaming2RTC, Warning, "Removing VP9 and AV1 from negotiable codecs due to simulcast being enabled")
173   Перебор — for (auto& Codec : UPixelStreaming2PluginSettings::GetCodecPreferences())
175     Если (SupportedCodecMap.Contains(Codec) && !DenyListedCodecs.Contains(Codec))
177       Вызывает SupportedCodecs.Append(SupportedCodecMap[Codec])
182 Возвращает new FVideoCodecInfoArray(SupportedCodecs)
```

<a id="sym-468215"></a>

## UE::PixelStreaming2::FEpicRtcVideoEncoderInitializer::GetSupportedCodecs::__anond3ddabc80202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoderInitializer.cpp, строка 129 · function

```
UE::PixelStreaming2::FEpicRtcVideoEncoderInitializer::GetSupportedCodecs::__anond3ddabc80202()
```

Лямбда AST · строки 129–136

```
129 Захват лямбды — []
130 Вызывает UPixelStreaming2PluginSettings::CVarEncoderCodec.AsVariable()->Set(*UE::PixelStreaming2::GetCVarStringFromEnum(EVideoCodec::VP8))
131 Если (UPixelStreaming2Delegates* Delegates = UPixelStreaming2Delegates::Get())
133   Вызывает Delegates->OnFallbackToSoftwareEncoding.Broadcast()
134   Вызывает Delegates->OnFallbackToSoftwareEncodingNative.Broadcast()
```

<a id="sym-468216"></a>

## UE::PixelStreaming2::FEpicRtcVideoEncoderInitializer::CreateSupportedEncoderMap

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoEncoderInitializer.cpp, строка 185 · function

```
TMap<EVideoCodec,TArray<TRefCountPtr<EpicRtcVideoCodecInfoInterface>>> UE::PixelStreaming2::FEpicRtcVideoEncoderInitializer::CreateSupportedEncoderMap()
```

AST · строки 185–247

```
187 Объявляет — TMap<EVideoCodec, TArray<TRefCountPtr<EpicRtcVideoCodecInfoInterface>>> Codecs;
188 Перебор — for (auto& Codec : SupportedVideoCodecs)
190   Вызывает Codecs.Add(Codec)
194 Если (UE::PixelStreaming2::IsEncoderSupported<FVideoEncoderConfigVP8>())
196   Вызывает Codecs[EVideoCodec::VP8].Add(TRefCountPtr<EpicRtcVideoCodecInfoInterface>(new FEpicRtcVideoCodecInfo( EpicRtcVideoCodec::VP8, nullptr, new FEpicRtcScalabilityModeArray({ EScalabilityMode::L1T1 }) )))
203 Если (UE::PixelStreaming2::IsEncoderSupported<FVideoEncoderConfigVP9>())
205   Объявляет — using namespace UE::AVCodecCore::VP9;
206   Вызывает Codecs[EVideoCodec::VP9].Add(TRefCountPtr<EpicRtcVideoCodecInfoInterface>(new FEpicRtcVideoCodecInfo( EpicRtcVideoCodec::VP9, UE::PixelStreaming2::CreateVP9Format(EProfile::Profile0), new FEpicRtcScalabilityModeArray(UE::PixelStreaming2::AllScalabilityModes) )))
222 Если (UE::PixelStreaming2::IsEncoderSupported<FVideoEncoderConfigH264>())
224   Объявляет — using namespace UE::AVCodecCore::H264;
225   Вызывает Codecs[EVideoCodec::H264].Add(TRefCountPtr<EpicRtcVideoCodecInfoInterface>(new FEpicRtcVideoCodecInfo( EpicRtcVideoCodec::H264, UE::PixelStreaming2::CreateH264Format(EH264Profile::ConstrainedBaseline, EH264Level::Level_3_1), new FEpicRtcScalabilityModeArray({ EScalabilityMode::L1T1 }) )))
230   Вызывает Codecs[EVideoCodec::H264].Add(TRefCountPtr<EpicRtcVideoCodecInfoInterface>(new FEpicRtcVideoCodecInfo( EpicRtcVideoCodec::H264, UE::PixelStreaming2::CreateH264Format(EH264Profile::Baseline, EH264Level::Level_3_1), new FEpicRtcScalabilityModeArray({ EScalabilityMode::L1T1 }) )))
237 Если (UE::PixelStreaming2::IsEncoderSupported<FVideoEncoderConfigAV1>())
239   Вызывает Codecs[EVideoCodec::AV1].Add(TRefCountPtr<EpicRtcVideoCodecInfoInterface>(new FEpicRtcVideoCodecInfo( EpicRtcVideoCodec::AV1, nullptr, new FEpicRtcScalabilityModeArray({ EScalabilityMode::L1T1 }) )))
246 Возвращает Codecs
```

<a id="sym-468217"></a>

## UE::PixelStreaming2::FEpicRtcVideoSink::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoSink.cpp, строка 21 · function

```
TSharedPtr<FEpicRtcVideoSink> UE::PixelStreaming2::FEpicRtcVideoSink::Create(TRefCountPtr<EpicRtcVideoTrackInterface> InTrack)
```

AST · строки 21–28

```
23 Объявляет — TSharedPtr<FEpicRtcVideoSink> VideoSink = MakeShareable<FEpicRtcVideoSink>(new FEpicRtcVideoSink(InTrack));
25 Вызывает VideoSink->VideoCapturer->OnFrameCaptured.AddSP(VideoSink.ToSharedRef(), &FEpicRtcVideoSink::OnFrameCaptured)
27 Возвращает VideoSink
```

<a id="sym-468218"></a>

## UE::PixelStreaming2::FEpicRtcVideoSink::FEpicRtcVideoSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoSink.cpp, строка 30 · function

```
UE::PixelStreaming2::FEpicRtcVideoSink::FEpicRtcVideoSink(TRefCountPtr<EpicRtcVideoTrackInterface> InTrack)
```

AST · строки 30–34

```
31 Инициализирует — : TEpicRtcTrack(InTrack) , VideoCapturer(FVideoCapturer::Create(true))
33 Пустое тело функции.
```

<a id="sym-468219"></a>

## UE::PixelStreaming2::FEpicRtcVideoSink::OnEpicRtcFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoSink.cpp, строка 36 · function

```
void UE::PixelStreaming2::FEpicRtcVideoSink::OnEpicRtcFrame(const EpicRtcVideoFrame & Frame)
```

AST · строки 36–117

```
38 Если (!HasVideoConsumers() || bIsMuted || IsEngineExitRequested())
40   Завершает вызов без значения
43 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("FEpicRtcVideoSink::OnEpicRtcFrame", PixelStreaming2Channel)
45 Объявляет — int32_t Width = Frame._buffer->GetWidth();
46 Объявляет — int32_t Height = Frame._buffer->GetHeight();
48 Объявляет — EpicRtcPixelFormat BufferFormat = Frame._buffer->GetFormat();
50 Если (BufferFormat == EpicRtcPixelFormat::I420)
52   Объявляет — TSharedPtr<FPixelCaptureBufferI420> I420Buffer = MakeShared<FPixelCaptureBufferI420>(Width, Height);
53   Вызывает FMemory::Memcpy(I420Buffer->GetMutableDataY(), Frame._buffer->GetData(), I420Buffer->GetSize())
55   Объявляет — TWeakPtr<FEpicRtcVideoSink> WeakSink = AsWeak();
56   Вызывает ENQUEUE_RENDER_COMMAND(CaptureDecodedFrameCommand) ([WeakSink, I420Buffer](FRHICommandList& RHICmdList) { if (TSharedPtr<FEpicRtcVideoSink> PinnedSink = WeakSink.Pin()) { PinnedSink->VideoCapturer->OnFrame(FPixelCaptureInputFrameI420(I420Buffer)); } })
65 Иначе
65   Если (BufferFormat == EpicRtcPixelFormat::Native)
67     Объявляет — FEpicRtcVideoBuffer* const BaseFrameBuffer = static_cast<FEpicRtcVideoBuffer*>(Frame._buffer);
68     Если (!BaseFrameBuffer)
70       Завершает вызов без значения
72     Если (BaseFrameBuffer->GetBufferFormat() == PixelCaptureBufferFormat::FORMAT_RHI)
74       Объявляет — FEpicRtcVideoBufferRHI* const FrameBuffer = static_cast<FEpicRtcVideoBufferRHI*>(Frame._buffer);
75       Если (FrameBuffer == nullptr)
77         Завершает вызов без значения
79       Объявляет — TSharedPtr<FVideoResourceRHI, ESPMode::ThreadSafe> VideoResource = FrameBuffer->GetVideoResource();
80       Объявляет — TWeakPtr<FEpicRtcVideoSink> WeakSink = AsWeak();
81       Вызывает ENQUEUE_RENDER_COMMAND(CaptureDecodedFrameCommand) ([WeakSink, VideoResource, Width, Height](FRHICommandList& RHICmdList) { if (TSharedPtr<FEpicRtcVideoSink> PinnedSink = WeakSink.Pin()) { TSharedPtr<FVideoResourceRHI, ESPMode::ThreadSafe> LocalVideoResource = VideoResource; if (LocalVideoResource->GetFormat() != EVideoFormat::BGRA) { LocalVideoResource = LocalVideoResource->TransformResource(FVideoDescriptor(EVideoFormat::BGRA, Width, Height)); } auto& Raw = LocalVideoResource->GetRaw(); PinnedSink->VideoCapturer->OnFrame(FPixelCaptureInputFrameRHI(Raw.Texture)); } })
95     Иначе
95       Если (BaseFrameBuffer->GetBufferFormat() == PixelCaptureBufferFormat::FORMAT_I420)
97         Объявляет — FEpicRtcVideoBufferI420* const FrameBuffer = static_cast<FEpicRtcVideoBufferI420*>(Frame._buffer);
98         Если (FrameBuffer == nullptr)
100           Завершает вызов без значения
102         Объявляет — TSharedPtr<FPixelCaptureBufferI420> I420Buffer = FrameBuffer->GetBuffer();
103         Объявляет — TWeakPtr<FEpicRtcVideoSink> WeakSink = AsWeak();
104         Вызывает ENQUEUE_RENDER_COMMAND(CaptureDecodedFrameCommand) ([WeakSink, I420Buffer](FRHICommandList& RHICmdList) { if (TSharedPtr<FEpicRtcVideoSink> PinnedSink = WeakSink.Pin()) { PinnedSink->VideoCapturer->OnFrame(FPixelCaptureInputFrameI420(I420Buffer)); } })
113   Иначе
115     Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Received an EpicRtcVideoFrame with an unhandled buffer format. Expected EpicRtcPixelFormat::I420 or EpicRtcPixelFormat::Native! Received: {0}", ToString(BufferFormat))
```

<a id="sym-468220"></a>

## UE::PixelStreaming2::FEpicRtcVideoSink::OnEpicRtcFrame::__anona89bd1d90102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoSink.cpp, строка 57 · function

```
UE::PixelStreaming2::FEpicRtcVideoSink::OnEpicRtcFrame::__anona89bd1d90102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 57–62

```
57 Захват лямбды — [WeakSink, I420Buffer]
58 Если (TSharedPtr<FEpicRtcVideoSink> PinnedSink = WeakSink.Pin())
60   Вызывает PinnedSink->VideoCapturer->OnFrame(FPixelCaptureInputFrameI420(I420Buffer))
```

<a id="sym-468221"></a>

## UE::PixelStreaming2::FEpicRtcVideoSink::OnEpicRtcFrame::__anona89bd1d90202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoSink.cpp, строка 82 · function

```
UE::PixelStreaming2::FEpicRtcVideoSink::OnEpicRtcFrame::__anona89bd1d90202(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 82–93

```
82 Захват лямбды — [WeakSink, VideoResource, Width, Height]
83 Если (TSharedPtr<FEpicRtcVideoSink> PinnedSink = WeakSink.Pin())
85   Объявляет — TSharedPtr<FVideoResourceRHI, ESPMode::ThreadSafe> LocalVideoResource = VideoResource;
86   Если (LocalVideoResource->GetFormat() != EVideoFormat::BGRA)
88     Записывает в LocalVideoResource значение LocalVideoResource->TransformResource(FVideoDescriptor(EVideoFormat::BGRA, Width, Height))
90   Объявляет — auto& Raw = LocalVideoResource->GetRaw();
91   Вызывает PinnedSink->VideoCapturer->OnFrame(FPixelCaptureInputFrameRHI(Raw.Texture))
```

<a id="sym-468222"></a>

## UE::PixelStreaming2::FEpicRtcVideoSink::OnEpicRtcFrame::__anona89bd1d90302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoSink.cpp, строка 105 · function

```
UE::PixelStreaming2::FEpicRtcVideoSink::OnEpicRtcFrame::__anona89bd1d90302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 105–110

```
105 Захват лямбды — [WeakSink, I420Buffer]
106 Если (TSharedPtr<FEpicRtcVideoSink> PinnedSink = WeakSink.Pin())
108   Вызывает PinnedSink->VideoCapturer->OnFrame(FPixelCaptureInputFrameI420(I420Buffer))
```

<a id="sym-468223"></a>

## UE::PixelStreaming2::FEpicRtcVideoSink::OnFrameCaptured

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoSink.cpp, строка 119 · function

```
void UE::PixelStreaming2::FEpicRtcVideoSink::OnFrameCaptured()
```

AST · строки 119–149

```
121 Объявляет — TWeakPtr<FEpicRtcVideoSink> WeakSink = AsWeak();
122 Вызывает ENQUEUE_RENDER_COMMAND(DisplayCapturedFrameCommand) ([WeakSink](FRHICommandList& RHICmdList) { if (TSharedPtr<FEpicRtcVideoSink> PinnedSink = WeakSink.Pin()) { TSharedPtr<IPixelCaptureOutputFrame> OutputFrame = PinnedSink->VideoCapturer->RequestFormat(PixelCaptureBufferFormat::FORMAT_RHI); if (!OutputFrame) { return; } TSharedPtr<FPixelCaptureOutputFrameRHI> RHIFrame = StaticCastSharedPtr<FPixelCaptureOutputFrameRHI>(OutputFrame); if (!RHIFrame->GetFrameTexture()) { return; } OutputFrame->Metadata.UseCount++; if (OutputFrame->Metadata.UseCount == 1) { OutputFrame->Metadata.ProcessName = FString::Printf(TEXT("VideoSink %s"), *(OutputFrame->Metadata.ProcessName)); } FStats::Get()->AddFrameTimingStats(OutputFrame->Metadata, { OutputFrame->GetWidth(), OutputFrame->GetHeight() }); PinnedSink->OnVideoData(RHIFrame->GetFrameTexture()); } })
```

<a id="sym-468224"></a>

## UE::PixelStreaming2::FEpicRtcVideoSink::OnFrameCaptured::__anona89bd1d90402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoSink.cpp, строка 123 · function

```
UE::PixelStreaming2::FEpicRtcVideoSink::OnFrameCaptured::__anona89bd1d90402(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 123–148

```
123 Захват лямбды — [WeakSink]
124 Если (TSharedPtr<FEpicRtcVideoSink> PinnedSink = WeakSink.Pin())
126   Объявляет — TSharedPtr<IPixelCaptureOutputFrame> OutputFrame = PinnedSink->VideoCapturer->RequestFormat(PixelCaptureBufferFormat::FORMAT_RHI);
127   Если (!OutputFrame)
129     Завершает вызов без значения
132   Объявляет — TSharedPtr<FPixelCaptureOutputFrameRHI> RHIFrame = StaticCastSharedPtr<FPixelCaptureOutputFrameRHI>(OutputFrame);
133   Если (!RHIFrame->GetFrameTexture())
135     Завершает вызов без значения
138   Операция — OutputFrame->Metadata.UseCount++
139   Если (OutputFrame->Metadata.UseCount == 1)
141     Записывает в OutputFrame->Metadata.ProcessName значение FString::Printf(TEXT("VideoSink %s"), *(OutputFrame->Metadata.ProcessName))
144   Вызывает FStats::Get()->AddFrameTimingStats(OutputFrame->Metadata, { OutputFrame->GetWidth(), OutputFrame->GetHeight() })
146   Вызывает PinnedSink->OnVideoData(RHIFrame->GetFrameTexture())
```

<a id="sym-468225"></a>

## UE::PixelStreaming2::FEpicRtcVideoSource::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoSource.cpp, строка 11 · function

```
TSharedPtr<FEpicRtcVideoSource> UE::PixelStreaming2::FEpicRtcVideoSource::Create(TRefCountPtr<EpicRtcVideoTrackInterface> InVideoTrack,TSharedPtr<FEpicRtcVideoCapturer> InVideoCapturer,TSharedPtr<FVideoSourceGroup> InVideoSourceGroup)
```

AST · строки 11–18

```
13 Объявляет — TSharedPtr<FEpicRtcVideoSource> VideoSource = TSharedPtr<FEpicRtcVideoSource>(new FEpicRtcVideoSource(InVideoTrack, InVideoCapturer));
15 Вызывает InVideoSourceGroup->AddVideoSource(VideoSource)
17 Возвращает VideoSource
```

<a id="sym-468226"></a>

## UE::PixelStreaming2::FEpicRtcVideoSource::FEpicRtcVideoSource

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoSource.cpp, строка 20 · function

```
UE::PixelStreaming2::FEpicRtcVideoSource::FEpicRtcVideoSource(TRefCountPtr<EpicRtcVideoTrackInterface> InVideoTrack,TSharedPtr<FEpicRtcVideoCapturer> InVideoCapturer)
```

AST · строки 20–24

```
21 Инициализирует — : TEpicRtcTrack(InVideoTrack) , VideoCapturer(InVideoCapturer)
23 Пустое тело функции.
```

<a id="sym-468227"></a>

## UE::PixelStreaming2::FEpicRtcVideoSource::GetVideoTrack

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoSource.cpp, строка 26 · function

```
TRefCountPtr<EpicRtcVideoTrackInterface> UE::PixelStreaming2::FEpicRtcVideoSource::GetVideoTrack()
```

AST · строки 26–29

```
28 Возвращает Track
```

<a id="sym-468228"></a>

## UE::PixelStreaming2::FEpicRtcVideoSource::ForceKeyFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoSource.cpp, строка 31 · function

```
void UE::PixelStreaming2::FEpicRtcVideoSource::ForceKeyFrame()
```

Передаёт управление Track->GenerateKeyFrame с аргументами EpicRtcStringViewSpan{ ._ptr = nullptr, ._size = 0 }. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Track->GenerateKeyFrame(EpicRtcStringViewSpan{ ._ptr = nullptr, ._size = 0 })
```

<a id="sym-468229"></a>

## UE::PixelStreaming2::FEpicRtcVideoSource::PushFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoSource.cpp, строка 36 · function

```
void UE::PixelStreaming2::FEpicRtcVideoSource::PushFrame()
```

AST · строки 36–69

```
38 Если (!VideoCapturer->IsReady() || !Track || bIsMuted)
40   Завершает вызов без значения
43 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("PixelStreaming2 Push Video Frame", PixelStreaming2Channel)
44 Объявляет — static uint16_t FrameId = 1;
46 Объявляет — TRefCountPtr<EpicRtcVideoBufferInterface> FrameBuffer = VideoCapturer->GetFrameBuffer();
47 Ветка препроцессора — #if PLATFORM_ANDROID
49   Объявляет — TRefCountPtr<EpicRtcVideoBufferInterface> OldFrameBuffer = FrameBuffer;
50   Записывает в FrameBuffer значение OldFrameBuffer->ToI420()
51   Если (!FrameBuffer)
53     Завершает вызов без значения
57 Объявляет — EpicRtcVideoFrame Frame = { ._id = FrameId++, ._timestampUs = static_cast<int64>(FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64()) * 1000), ._timestampRtp = static_cast<int64>(0), ._isBackedByWebRtc = false, ._buffer = FrameBuffer };
65 Если (!Track->PushFrame(Frame))
67   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Unable to push Video frame id: %d", Frame._id)
```

<a id="sym-468230"></a>

## UE::PixelStreaming2::FEpicRtcVideoTrackObserver::FEpicRtcVideoTrackObserver

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoTrackObserver.cpp, строка 10 · function

```
UE::PixelStreaming2::FEpicRtcVideoTrackObserver::FEpicRtcVideoTrackObserver(TObserverVariant<IPixelStreaming2VideoTrackObserver> UserObserver)
```

AST · строки 10–13

```
11 Инициализирует — : UserObserver(UserObserver)
12 Пустое тело функции.
```

<a id="sym-468231"></a>

## UE::PixelStreaming2::FEpicRtcVideoTrackObserver::OnVideoTrackMuted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoTrackObserver.cpp, строка 15 · function

```
void UE::PixelStreaming2::FEpicRtcVideoTrackObserver::OnVideoTrackMuted(EpicRtcVideoTrackInterface * VideoTrack,EpicRtcBool bIsMuted)
```

AST · строки 15–21

```
17 Если (UserObserver)
19   Возвращает UserObserver->OnVideoTrackMuted(VideoTrack, bIsMuted)
```

<a id="sym-468232"></a>

## UE::PixelStreaming2::FEpicRtcVideoTrackObserver::OnVideoTrackFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoTrackObserver.cpp, строка 23 · function

```
void UE::PixelStreaming2::FEpicRtcVideoTrackObserver::OnVideoTrackFrame(EpicRtcVideoTrackInterface * VideoTrack,const EpicRtcVideoFrame & Frame)
```

AST · строки 23–29

```
25 Если (UserObserver)
27   Возвращает UserObserver->OnVideoTrackFrame(VideoTrack, Frame)
```

<a id="sym-468233"></a>

## UE::PixelStreaming2::FEpicRtcVideoTrackObserver::OnVideoTrackState

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoTrackObserver.cpp, строка 31 · function

```
void UE::PixelStreaming2::FEpicRtcVideoTrackObserver::OnVideoTrackState(EpicRtcVideoTrackInterface * VideoTrack,const EpicRtcTrackState State)
```

AST · строки 31–37

```
33 Если (UserObserver)
35   Возвращает UserObserver->OnVideoTrackState(VideoTrack, State)
```

<a id="sym-468234"></a>

## UE::PixelStreaming2::FEpicRtcVideoTrackObserver::OnVideoTrackEncodedFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoTrackObserver.cpp, строка 39 · function

```
void UE::PixelStreaming2::FEpicRtcVideoTrackObserver::OnVideoTrackEncodedFrame(EpicRtcStringView ParticipantId,EpicRtcVideoTrackInterface * VideoTrack,const EpicRtcEncodedVideoFrame & EncodedFrame)
```

AST · строки 39–45

```
41 Если (UserObserver)
43   Возвращает UserObserver->OnVideoTrackEncodedFrame(ParticipantId, VideoTrack, EncodedFrame)
```

<a id="sym-468235"></a>

## UE::PixelStreaming2::FEpicRtcVideoTrackObserver::Enabled

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoTrackObserver.cpp, строка 47 · function

```
EpicRtcBool UE::PixelStreaming2::FEpicRtcVideoTrackObserver::Enabled() const
```

AST · строки 47–54

```
49 Если (UserObserver)
51   Возвращает UserObserver->Enabled()
53 Возвращает false
```

<a id="sym-468236"></a>

## UE::PixelStreaming2::FEpicRtcVideoTrackObserverFactory::FEpicRtcVideoTrackObserverFactory

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoTrackObserverFactory.cpp, строка 9 · function

```
UE::PixelStreaming2::FEpicRtcVideoTrackObserverFactory::FEpicRtcVideoTrackObserverFactory(TObserverVariant<IPixelStreaming2VideoTrackObserver> UserObserver)
```

AST · строки 9–12

```
10 Инициализирует — : UserObserver(UserObserver)
11 Пустое тело функции.
```

<a id="sym-468237"></a>

## UE::PixelStreaming2::FEpicRtcVideoTrackObserverFactory::CreateVideoTrackObserver

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcVideoTrackObserverFactory.cpp, строка 14 · function

```
EpicRtcErrorCode UE::PixelStreaming2::FEpicRtcVideoTrackObserverFactory::CreateVideoTrackObserver(const EpicRtcStringView ParticipantId,const EpicRtcStringView VideoTrackId,EpicRtcVideoTrackObserverInterface ** OutVideoTrackObserver)
```

AST · строки 14–22

```
16 Объявляет — EpicRtcVideoTrackObserverInterface* VideoTrackObserver = new FEpicRtcVideoTrackObserver(UserObserver);
18 Вызывает VideoTrackObserver->AddRef()
20 Записывает в *OutVideoTrackObserver значение VideoTrackObserver
21 Возвращает EpicRtcErrorCode::Ok
```

<a id="sym-468238"></a>

## UE::PixelStreaming2::DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcWebsocket.cpp, строка 14 · prototype

```
UE::PixelStreaming2::DECLARE_LOG_CATEGORY_EXTERN(LogEpicRtcWebsocket,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-468239"></a>

## UE::PixelStreaming2::DEFINE_LOG_CATEGORY

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcWebsocket.cpp, строка 15 · prototype

```
UE::PixelStreaming2::DEFINE_LOG_CATEGORY(LogEpicRtcWebsocket)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-468240"></a>

## UE::PixelStreaming2::FEpicRtcWebsocket::FEpicRtcWebsocket

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcWebsocket.cpp, строка 17 · function

```
UE::PixelStreaming2::FEpicRtcWebsocket::FEpicRtcWebsocket(bool bKeepAlive,TSharedPtr<IWebSocket> InWebSocket)
```

AST · строки 17–21

```
18 Инициализирует — : WebSocket(InWebSocket) , bSendKeepAlive(bKeepAlive)
20 Пустое тело функции.
```

<a id="sym-468241"></a>

## UE::PixelStreaming2::FEpicRtcWebsocket::Connect

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcWebsocket.cpp, строка 23 · function

```
EpicRtcBool UE::PixelStreaming2::FEpicRtcWebsocket::Connect(EpicRtcStringView InUrl,EpicRtcWebsocketObserverInterface * InObserver)
```

AST · строки 23–49

```
25 Если (WebSocket && WebSocket->IsConnected())
27   Возвращает false
30 Записывает в Observer значение InObserver
31 Записывает в Url значение UE::PixelStreaming2::ToString(InUrl)
33 Если (!WebSocket)
35   Записывает в WebSocket значение FWebSocketsModule::Get().CreateWebSocket(Url, TEXT(""))
36   Вызывает verifyf(WebSocket, TEXT("FWebSocketsModule failed to create a valid Web Socket."))
39 Записывает в OnConnectedHandle значение WebSocket->OnConnected().AddLambda([this]() { OnConnected(); })
40 Записывает в OnConnectionErrorHandle значение WebSocket->OnConnectionError().AddLambda([this](const FString& Error) { OnConnectionError(Error); })
41 Записывает в OnClosedHandle значение WebSocket->OnClosed().AddLambda([this](int32 StatusCode, const FString& Reason, bool bWasClean) { OnClosed(StatusCode, Reason, bWasClean); })
42 Записывает в OnMessageHandle значение WebSocket->OnMessage().AddLambda([this](const FString& Msg) { OnMessage(Msg); })
43 Записывает в OnBinaryMessageHandle значение WebSocket->OnBinaryMessage().AddLambda([this](const void* Data, int32 Count, bool bIsLastFragment) { OnBinaryMessage((const uint8*)Data, Count, bIsLastFragment); })
46 Вызывает WebSocket->Connect()
48 Возвращает true
```

<a id="sym-468242"></a>

## UE::PixelStreaming2::FEpicRtcWebsocket::Connect::__anonabbe21940102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcWebsocket.cpp, строка 39 · function

```
UE::PixelStreaming2::FEpicRtcWebsocket::Connect::__anonabbe21940102()
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — [this]
39 Вызывает OnConnected()
```

<a id="sym-468243"></a>

## UE::PixelStreaming2::FEpicRtcWebsocket::Connect::__anonabbe21940202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcWebsocket.cpp, строка 40 · function

```
UE::PixelStreaming2::FEpicRtcWebsocket::Connect::__anonabbe21940202(const FString& Error)
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — [this]
40 Вызывает OnConnectionError(Error)
```

<a id="sym-468244"></a>

## UE::PixelStreaming2::FEpicRtcWebsocket::Connect::__anonabbe21940302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcWebsocket.cpp, строка 41 · function

```
UE::PixelStreaming2::FEpicRtcWebsocket::Connect::__anonabbe21940302(int32 StatusCode, const FString& Reason, bool bWasClean)
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — [this]
41 Вызывает OnClosed(StatusCode, Reason, bWasClean)
```

<a id="sym-468245"></a>

## UE::PixelStreaming2::FEpicRtcWebsocket::Connect::__anonabbe21940402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcWebsocket.cpp, строка 42 · function

```
UE::PixelStreaming2::FEpicRtcWebsocket::Connect::__anonabbe21940402(const FString& Msg)
```

Лямбда AST · строки 42–42

```
42 Захват лямбды — [this]
42 Вызывает OnMessage(Msg)
```

<a id="sym-468246"></a>

## UE::PixelStreaming2::FEpicRtcWebsocket::Connect::__anonabbe21940502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcWebsocket.cpp, строка 43 · function

```
UE::PixelStreaming2::FEpicRtcWebsocket::Connect::__anonabbe21940502(const void* Data, int32 Count, bool bIsLastFragment)
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — [this]
43 Вызывает OnBinaryMessage((const uint8*)Data, Count, bIsLastFragment)
```

<a id="sym-468247"></a>

## UE::PixelStreaming2::FEpicRtcWebsocket::Disconnect

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcWebsocket.cpp, строка 51 · function

```
void UE::PixelStreaming2::FEpicRtcWebsocket::Disconnect(const EpicRtcStringView InReason)
```

AST · строки 51–83

```
53 Если (!WebSocket)
55   Завершает вызов без значения
58 Вызывает WebSocket->OnConnected().Remove(OnConnectedHandle)
59 Вызывает WebSocket->OnConnectionError().Remove(OnConnectionErrorHandle)
60 Вызывает WebSocket->OnClosed().Remove(OnClosedHandle)
61 Вызывает WebSocket->OnMessage().Remove(OnMessageHandle)
62 Вызывает WebSocket->OnBinaryMessage().Remove(OnBinaryMessageHandle)
64 Если (WebSocket->IsConnected() && !bCloseRequested)
66   Записывает в bCloseRequested значение true
67   Объявляет — FString Reason;
68   Если (InReason._length)
70     Записывает в Reason значение ToString(InReason)
72   Иначе
74     Записывает в Reason значение IsEngineExitRequested() ? TEXT("Pixel Streaming shutting down") : TEXT("Pixel Streaming closed WS under normal conditions.")
77   Вызывает UE_LOGF(LogEpicRtcWebsocket, Log, "Closing websocket to %ls", *Url)
78   Вызывает WebSocket->Close(1000, Reason)
81   Вызывает OnClosed(1000, Reason, true)
```

<a id="sym-468248"></a>

## UE::PixelStreaming2::FEpicRtcWebsocket::Send

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcWebsocket.cpp, строка 85 · function

```
void UE::PixelStreaming2::FEpicRtcWebsocket::Send(EpicRtcStringView Message)
```

AST · строки 85–115

```
87 Если (!WebSocket || !WebSocket->IsConnected())
89   Завершает вызов без значения
92 Объявляет — FString MessageString = FString{ (int32)Message._length, Message._ptr };
95 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject);
96 Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(MessageString);
97 Если (FJsonSerializer::Deserialize(JsonReader, JsonObject) && JsonObject.IsValid())
99   Объявляет — FString MessageType;
100   Вызывает JsonObject->TryGetStringField(TEXT("type"), MessageType)
102   Если (MessageType == TEXT("offer"))
104     Объявляет — EScalabilityMode ScalabilityMode = UE::PixelStreaming2::GetEnumFromCVar<EScalabilityMode>(UPixelStreaming2PluginSettings::CVarEncoderScalabilityMode);
105     Объявляет — FString ScalabilityModeString = UE::PixelStreaming2::GetCVarStringFromEnum<EScalabilityMode>(ScalabilityMode);
106     Объявляет — TSharedRef<FJsonValueString> JsonValueObject = MakeShareable(new FJsonValueString(ScalabilityModeString));
108     Вызывает JsonObject->SetField(TEXT("scalabilityMode"), JsonValueObject)
109     Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&MessageString);
110     Вызывает FJsonSerializer::Serialize(JsonObject.ToSharedRef(), JsonWriter)
114 Вызывает WebSocket->Send(MessageString)
```

<a id="sym-468249"></a>

## UE::PixelStreaming2::FEpicRtcWebsocket::OnConnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcWebsocket.cpp, строка 117 · function

```
void UE::PixelStreaming2::FEpicRtcWebsocket::OnConnected()
```

AST · строки 117–123

```
119 Вызывает UE_LOGF(LogEpicRtcWebsocket, Log, "Websocket connection made to: %ls", *Url)
120 Записывает в bCloseRequested значение false
121 Записывает в LastKeepAliveCycles значение FPlatformTime::Cycles64()
122 Вызывает Observer->OnOpen()
```

<a id="sym-468250"></a>

## UE::PixelStreaming2::FEpicRtcWebsocket::OnConnectionError

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcWebsocket.cpp, строка 125 · function

```
void UE::PixelStreaming2::FEpicRtcWebsocket::OnConnectionError(const FString & Error)
```

AST · строки 125–130

```
128 Вызывает UE_LOGF(LogEpicRtcWebsocket, Log, "Failed to connect to %ls - signalling server may not be up yet. Message: \"%ls\"", *Url, *Error)
129 Вызывает Observer->OnClosed()
```

<a id="sym-468251"></a>

## UE::PixelStreaming2::FEpicRtcWebsocket::OnClosed

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcWebsocket.cpp, строка 132 · function

```
void UE::PixelStreaming2::FEpicRtcWebsocket::OnClosed(int32 StatusCode,const FString & Reason,bool bWasClean)
```

AST · строки 132–136

```
134 Вызывает UE_LOGF(LogEpicRtcWebsocket, Log, "Closed connection to %ls - \n\tstatus %d\n\treason: %ls\n\twas clean: %ls", *Url, StatusCode, *Reason, bWasClean ? TEXT("true") : TEXT("false"))
135 Вызывает Observer->OnClosed()
```

<a id="sym-468252"></a>

## UE::PixelStreaming2::FEpicRtcWebsocket::OnMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcWebsocket.cpp, строка 138 · function

```
void UE::PixelStreaming2::FEpicRtcWebsocket::OnMessage(const FString & Msg)
```

AST · строки 138–170

```
141 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject);
142 Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(Msg);
143 Если (FJsonSerializer::Deserialize(JsonReader, JsonObject) && JsonObject.IsValid())
145   Объявляет — FString MessageType;
146   Вызывает JsonObject->TryGetStringField(TEXT("type"), MessageType)
148   Если (MessageType == TEXT("answer"))
150     Объявляет — FString PlayerId;
151     Если (JsonObject->TryGetStringField(TEXT("playerId"), PlayerId))
153       Объявляет — int MinBitrate;
154       Объявляет — int MaxBitrate;
155       Объявляет — const bool bGotMinBitrate = JsonObject->TryGetNumberField(TEXT("minBitrateBps"), MinBitrate);
156       Объявляет — const bool bGotMaxBitrate = JsonObject->TryGetNumberField(TEXT("maxBitrateBps"), MaxBitrate);
158       Если (bGotMinBitrate && bGotMaxBitrate && MinBitrate > 0 && MaxBitrate > 0)
160         Вызывает IPixelStreaming2Module::Get().ForEachStreamer([PlayerId, MinBitrate, MaxBitrate](TSharedPtr<IPixelStreaming2Streamer> Streamer) { Streamer->PlayerRequestsBitrate(PlayerId, MinBitrate, MaxBitrate); })
168 Объявляет — FUtf8String Message(Msg);
169 Вызывает Observer->OnMessage(UE::PixelStreaming2::ToEpicRtcStringView(Message))
```

<a id="sym-468253"></a>

## UE::PixelStreaming2::FEpicRtcWebsocket::OnMessage::__anonabbe21940602

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcWebsocket.cpp, строка 160 · function

```
UE::PixelStreaming2::FEpicRtcWebsocket::OnMessage::__anonabbe21940602(TSharedPtr<IPixelStreaming2Streamer> Streamer)
```

Лямбда AST · строки 160–162

```
160 Захват лямбды — [PlayerId, MinBitrate, MaxBitrate]
161 Вызывает Streamer->PlayerRequestsBitrate(PlayerId, MinBitrate, MaxBitrate)
```

<a id="sym-468254"></a>

## UE::PixelStreaming2::FEpicRtcWebsocket::OnBinaryMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcWebsocket.cpp, строка 172 · function

```
void UE::PixelStreaming2::FEpicRtcWebsocket::OnBinaryMessage(const uint8 * Data,int32 Length,bool bIsLastFragment)
```

AST · строки 172–178

```
174 Объявляет — FUtf8String Utf8String = FUtf8String::ConstructFromPtrSize(reinterpret_cast<const char*>(Data), Length);
176 Объявляет — FString Msg = *Utf8String;
177 Вызывает OnMessage(Msg)
```

<a id="sym-468255"></a>

## UE::PixelStreaming2::FEpicRtcWebsocket::Tick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcWebsocket.cpp, строка 180 · function

```
void UE::PixelStreaming2::FEpicRtcWebsocket::Tick(float DeltaTime)
```

AST · строки 180–191

```
182 Если (IsEngineExitRequested())
184   Завершает вызов без значения
187 Если (bSendKeepAlive)
189   Вызывает KeepAlive()
```

<a id="sym-468256"></a>

## UE::PixelStreaming2::FEpicRtcWebsocket::KeepAlive

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcWebsocket.cpp, строка 193 · function

```
void UE::PixelStreaming2::FEpicRtcWebsocket::KeepAlive()
```

AST · строки 193–226

```
195 Если (!WebSocket)
197   Завершает вызов без значения
200 Если (!WebSocket->IsConnected())
202   Завершает вызов без значения
205 Объявляет — float KeepAliveIntervalSeconds = UPixelStreaming2PluginSettings::CVarSignalingKeepAliveInterval.GetValueOnAnyThread();
207 Если (KeepAliveIntervalSeconds <= 0.0f)
209   Завершает вызов без значения
212 Объявляет — uint64 CyclesNow = FPlatformTime::Cycles64();
213 Объявляет — uint64 DeltaCycles = CyclesNow - LastKeepAliveCycles;
214 Объявляет — float DeltaSeconds = FPlatformTime::ToSeconds(DeltaCycles);
217 Если (DeltaSeconds >= KeepAliveIntervalSeconds)
219   Объявляет — TSharedPtr<FJsonObject> Json = MakeShared<FJsonObject>();
220   Объявляет — const double UnixTime = FDateTime::UtcNow().ToUnixTimestamp();
221   Вызывает Json->SetStringField(TEXT("type"), TEXT("ping"))
222   Вызывает Json->SetNumberField(TEXT("time"), UnixTime)
223   Вызывает WebSocket->Send(UE::PixelStreaming2::ToString(Json, false))
224   Записывает в LastKeepAliveCycles значение CyclesNow
```

<a id="sym-468257"></a>

## UE::PixelStreaming2::FEpicRtcWebsocketFactory::CreateWebsocket

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/EpicRtcWebsocketFactory.cpp, строка 8 · function

```
EpicRtcErrorCode UE::PixelStreaming2::FEpicRtcWebsocketFactory::CreateWebsocket(EpicRtcWebsocketInterface ** OutWebsocket)
```

AST · строки 8–16

```
10 Объявляет — EpicRtcWebsocketInterface* Websocket = new FEpicRtcWebsocket(bSendKeepAlive, nullptr);
12 Вызывает Websocket->AddRef()
14 Записывает в *OutWebsocket значение Websocket
15 Возвращает EpicRtcErrorCode::Ok
```

<a id="sym-468258"></a>

## UE::PixelStreaming2::FFreezeFrame::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.cpp, строка 28 · function

```
TSharedPtr<FFreezeFrame> UE::PixelStreaming2::FFreezeFrame::Create(TWeakPtr<TThreadSafeMap<FString,TSharedPtr<FPlayerContext>>> InPlayers,TWeakPtr<FVideoCapturer> InVideoCapturer,TWeakPtr<IPixelStreaming2InputHandler> InInputHandler)
```

AST · строки 28–32

```
30 Объявляет — TSharedPtr<FFreezeFrame> FreezeFrame = TSharedPtr<FFreezeFrame>(new FFreezeFrame(InPlayers, InVideoCapturer, InInputHandler));
31 Возвращает FreezeFrame
```

<a id="sym-468259"></a>

## UE::PixelStreaming2::FFreezeFrame::FFreezeFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.cpp, строка 34 · function

```
UE::PixelStreaming2::FFreezeFrame::FFreezeFrame(TWeakPtr<TThreadSafeMap<FString,TSharedPtr<FPlayerContext>>> WeakPlayers,TWeakPtr<FVideoCapturer> WeakVideoCapturer,TWeakPtr<IPixelStreaming2InputHandler> WeakInputHandler)
```

AST · строки 34–39

```
35 Инициализирует — : WeakPlayers(WeakPlayers) , VideoCapturer(WeakVideoCapturer) , InputHandler(WeakInputHandler)
38 Пустое тело функции.
```

<a id="sym-468260"></a>

## UE::PixelStreaming2::FFreezeFrame::~FFreezeFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.cpp, строка 41 · function

```
UE::PixelStreaming2::FFreezeFrame::~FFreezeFrame()
```

Передаёт управление RemoveFreezeFrameBinding без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает RemoveFreezeFrameBinding()
```

<a id="sym-468261"></a>

## UE::PixelStreaming2::CopyTexture

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.cpp, строка 50 · function

```
void UE::PixelStreaming2::CopyTexture(FRHICommandList & RHICmdList,FTextureRHIRef SourceTexture,FTextureRHIRef DestTexture)
```

AST · строки 50–109

```
52 Если (SourceTexture->GetDesc().Format == DestTexture->GetDesc().Format && SourceTexture->GetDesc().Extent.X == DestTexture->GetDesc().Extent.X && SourceTexture->GetDesc().Extent.Y == DestTexture->GetDesc().Extent.Y)
57   Вызывает RHICmdList.Transition(FRHITransitionInfo(SourceTexture, ERHIAccess::Unknown, ERHIAccess::CopySrc))
58   Вызывает RHICmdList.Transition(FRHITransitionInfo(DestTexture, ERHIAccess::Unknown, ERHIAccess::CopyDest))
61   Вызывает RHICmdList.CopyTexture(SourceTexture, DestTexture, {})
63 Иначе
65   Объявляет — IRendererModule* RendererModule = &FModuleManager::GetModuleChecked<IRendererModule>("Renderer");
67   Вызывает RHICmdList.Transition(FRHITransitionInfo(SourceTexture, ERHIAccess::Unknown, ERHIAccess::SRVMask))
68   Вызывает RHICmdList.Transition(FRHITransitionInfo(DestTexture, ERHIAccess::Unknown, ERHIAccess::RTV))
71   Объявляет — FRHIRenderPassInfo RPInfo(DestTexture, ERenderTargetActions::Load_Store);
72   Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("PixelStreaming2::CopyTexture"))
74   Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
75   Объявляет — TShaderMapRef<FScreenVS> VertexShader(ShaderMap);
76   Объявляет — TShaderMapRef<FScreenPS> PixelShader(ShaderMap);
78   Вызывает RHICmdList.SetViewport(0, 0, 0.0f, DestTexture->GetDesc().Extent.X, DestTexture->GetDesc().Extent.Y, 1.0f)
80   Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
81   Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
82   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
83   Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
84   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
85   Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
86   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
87   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
88   Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
89   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
91   Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, TStaticSamplerState<SF_Point>::GetRHI(), SourceTexture)
93   Объявляет — FIntPoint TargetBufferSize(DestTexture->GetDesc().Extent.X, DestTexture->GetDesc().Extent.Y);
94   Вызывает RendererModule->DrawRectangle(RHICmdList, 0, 0, // Dest X, Y DestTexture->GetDesc().Extent.X, // Dest Width DestTexture->GetDesc().Extent.Y, // Dest Height 0, 0, // Source U, V 1, 1, // Source USize, VSize TargetBufferSize, // Target buffer size FIntPoint(1, 1), // Source texture size VertexShader, EDRF_Default)
104   Вызывает RHICmdList.EndRenderPass()
106   Вызывает RHICmdList.Transition(FRHITransitionInfo(SourceTexture, ERHIAccess::SRVMask, ERHIAccess::CopySrc))
107   Вызывает RHICmdList.Transition(FRHITransitionInfo(DestTexture, ERHIAccess::RTV, ERHIAccess::CopyDest))
```

<a id="sym-468262"></a>

## UE::PixelStreaming2::FFreezeFrame::StartFreeze

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.cpp, строка 111 · function

```
void UE::PixelStreaming2::FFreezeFrame::StartFreeze(UTexture2D * Texture)
```

AST · строки 111–153

```
113 Если (Texture)
115   Вызывает ENQUEUE_RENDER_COMMAND(ReadSurfaceCommand) ([this, Texture](FRHICommandListImmediate& RHICmdList) { // A frame is supplied so immediately read its data and send as a JPEG. FTextureRHIRef TextureRHI = Texture->GetResource() ? Texture->GetResource()->TextureRHI : nullptr; if (!TextureRHI) { UE_LOGF(LogPixelStreaming2RTC, Error, "Attempting freeze frame with texture %ls with no texture RHI", *Texture->GetName()); return; } uint32 Width = TextureRHI->GetDesc().Extent.X; uint32 Height = TextureRHI->GetDesc().Extent.Y; FRHITextureCreateDesc TextureDesc = FRHITextureCreateDesc::Create2D(TEXT("PixelStreaming2BlankTexture"), Width, Height, EPixelFormat::PF_B8G8R8A8) .SetClearValue(FClearValueBinding::None) .SetFlags(ETextureCreateFlags::RenderTargetable) .SetInitialState(ERHIAccess::Present) .DetermineInititialState(); FTextureRHIRef DestTexture = RHICmdList.CreateTexture(TextureDesc); // Copy freeze frame texture to empty texture CopyTexture(RHICmdList, TextureRHI, DestTexture); TArray<FColor> Data; FIntRect Rect(0, 0, Width, Height); // This `ReadSurfaceData` makes a blocking call from CPU -> GPU -> CPU // WHich is how on the very next line we are able to copy the data out and send it. RHICmdList.ReadSurfaceData(DestTexture, Rect, Data, FReadSurfaceDataFlags()); SendFreezeFrame(MoveTemp(Data), Rect); })
147 Иначе
151   Вызывает SetupFreezeFrameCapture()
```

<a id="sym-468263"></a>

## UE::PixelStreaming2::FFreezeFrame::StartFreeze::__anon11164ecf0102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.cpp, строка 116 · function

```
UE::PixelStreaming2::FFreezeFrame::StartFreeze::__anon11164ecf0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 116–145

```
116 Захват лямбды — [this, Texture]
118 Объявляет — FTextureRHIRef TextureRHI = Texture->GetResource() ? Texture->GetResource()->TextureRHI : nullptr;
119 Если (!TextureRHI)
121   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Attempting freeze frame with texture %ls with no texture RHI", *Texture->GetName())
122   Завершает вызов без значения
124 Объявляет — uint32 Width = TextureRHI->GetDesc().Extent.X;
125 Объявляет — uint32 Height = TextureRHI->GetDesc().Extent.Y;
127 Объявляет — FRHITextureCreateDesc TextureDesc = FRHITextureCreateDesc::Create2D(TEXT("PixelStreaming2BlankTexture"), Width, Height, EPixelFormat::PF_B8G8R8A8) .SetClearValue(FClearValueBinding::None) .SetFlags(ETextureCreateFlags::RenderTargetable) .SetInitialState(ERHIAccess::Present) .DetermineInititialState();
134 Объявляет — FTextureRHIRef DestTexture = RHICmdList.CreateTexture(TextureDesc);
137 Вызывает CopyTexture(RHICmdList, TextureRHI, DestTexture)
139 Объявляет — TArray<FColor> Data;
140 Объявляет — FIntRect Rect(0, 0, Width, Height);
143 Вызывает RHICmdList.ReadSurfaceData(DestTexture, Rect, Data, FReadSurfaceDataFlags())
144 Вызывает SendFreezeFrame(MoveTemp(Data), Rect)
```

<a id="sym-468264"></a>

## UE::PixelStreaming2::FFreezeFrame::StopFreeze

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.cpp, строка 155 · function

```
void UE::PixelStreaming2::FFreezeFrame::StopFreeze()
```

AST · строки 155–178

```
157 Объявляет — TSharedPtr<TThreadSafeMap<FString, TSharedPtr<FPlayerContext>>> Players = WeakPlayers.Pin();
159 Если (!Players)
161   Завершает вызов без значения
164 Объявляет — TWeakPtr<IPixelStreaming2InputHandler> WeakHandler = InputHandler;
166 Вызывает Players->Apply([WeakHandler](FString PlayerId, TSharedPtr<FPlayerContext> Participant) { if (!Participant->DataTrack) { return; } if (TSharedPtr<IPixelStreaming2InputHandler> Handler = WeakHandler.Pin()) { Participant->DataTrack->SendMessage(EPixelStreaming2FromStreamerMessage::UnfreezeFrame); } })
177 Вызывает CachedJpegBytes.Empty()
```

<a id="sym-468265"></a>

## UE::PixelStreaming2::FFreezeFrame::StopFreeze::__anon11164ecf0202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.cpp, строка 166 · function

```
UE::PixelStreaming2::FFreezeFrame::StopFreeze::__anon11164ecf0202(FString PlayerId, TSharedPtr<FPlayerContext> Participant)
```

Лямбда AST · строки 166–175

```
166 Захват лямбды — [WeakHandler]
167 Если (!Participant->DataTrack)
169   Завершает вызов без значения
171 Если (TSharedPtr<IPixelStreaming2InputHandler> Handler = WeakHandler.Pin())
173   Вызывает Participant->DataTrack->SendMessage(EPixelStreaming2FromStreamerMessage::UnfreezeFrame)
```

<a id="sym-468266"></a>

## UE::PixelStreaming2::FFreezeFrame::SendCachedFreezeFrameTo

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.cpp, строка 180 · function

```
void UE::PixelStreaming2::FFreezeFrame::SendCachedFreezeFrameTo(FString PlayerId) const
```

AST · строки 180–203

```
182 Объявляет — TSharedPtr<TThreadSafeMap<FString, TSharedPtr<FPlayerContext>>> Players = WeakPlayers.Pin();
184 Если (!Players)
186   Завершает вызов без значения
189 Если (CachedJpegBytes.Num() > 0)
191   Если (TSharedPtr<FPlayerContext> Participant = Players->FindRef(PlayerId); Participant.IsValid())
193     Если (!Participant->DataTrack)
195       Завершает вызов без значения
197     Если (TSharedPtr<IPixelStreaming2InputHandler> Handler = InputHandler.Pin())
199       Вызывает Participant->DataTrack->SendArbitraryData(EPixelStreaming2FromStreamerMessage::FreezeFrame, CachedJpegBytes)
```

<a id="sym-468267"></a>

## UE::PixelStreaming2::FFreezeFrame::SendFreezeFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.cpp, строка 205 · function

```
void UE::PixelStreaming2::FFreezeFrame::SendFreezeFrame(TArray<FColor> RawData,const FIntRect & Rect)
```

AST · строки 205–238

```
207 Объявляет — TSharedPtr<TThreadSafeMap<FString, TSharedPtr<FPlayerContext>>> Players = WeakPlayers.Pin();
209 Если (!Players)
211   Завершает вызов без значения
214 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::GetModuleChecked<IImageWrapperModule>(TEXT("ImageWrapper"));
215 Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(EImageFormat::JPEG);
216 Объявляет — bool bSuccess = ImageWrapper->SetRaw(RawData.GetData(), RawData.Num() * sizeof(FColor), Rect.Width(), Rect.Height(), ERGBFormat::BGRA, 8);
217 Если (bSuccess)
219   Объявляет — TWeakPtr<IPixelStreaming2InputHandler> WeakHandler = InputHandler;
221   Объявляет — const TArray64<uint8>& JpegBytes = ImageWrapper->GetCompressed(100);
222   Вызывает Players->Apply([&JpegBytes, WeakHandler](FString PlayerId, TSharedPtr<FPlayerContext> Participant) { if (!Participant->DataTrack) { return; } if (TSharedPtr<IPixelStreaming2InputHandler> Handler = WeakHandler.Pin()) { Participant->DataTrack->SendArbitraryData(EPixelStreaming2FromStreamerMessage::FreezeFrame, JpegBytes); } })
232   Записывает в CachedJpegBytes значение JpegBytes
234 Иначе
236   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "JPEG image wrapper failed to accept frame data")
```

<a id="sym-468268"></a>

## UE::PixelStreaming2::FFreezeFrame::SendFreezeFrame::__anon11164ecf0302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.cpp, строка 222 · function

```
UE::PixelStreaming2::FFreezeFrame::SendFreezeFrame::__anon11164ecf0302(FString PlayerId, TSharedPtr<FPlayerContext> Participant)
```

Лямбда AST · строки 222–231

```
222 Захват лямбды — [&JpegBytes, WeakHandler]
223 Если (!Participant->DataTrack)
225   Завершает вызов без значения
227 Если (TSharedPtr<IPixelStreaming2InputHandler> Handler = WeakHandler.Pin())
229   Вызывает Participant->DataTrack->SendArbitraryData(EPixelStreaming2FromStreamerMessage::FreezeFrame, JpegBytes)
```

<a id="sym-468269"></a>

## UE::PixelStreaming2::FFreezeFrame::SetupFreezeFrameCapture

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.cpp, строка 240 · function

```
void UE::PixelStreaming2::FFreezeFrame::SetupFreezeFrameCapture()
```

AST · строки 240–249

```
243 Вызывает RemoveFreezeFrameBinding()
245 Если (TSharedPtr<FVideoCapturer> ConcreteVideoCapturer = VideoCapturer.Pin())
247   Записывает в OnFrameCapturedForFreezeFrameHandle значение ConcreteVideoCapturer->OnFrameCaptured.AddSP(this, &FFreezeFrame::FreezeFrameCapture)
```

<a id="sym-468270"></a>

## UE::PixelStreaming2::FFreezeFrame::RemoveFreezeFrameBinding

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.cpp, строка 251 · function

```
void UE::PixelStreaming2::FFreezeFrame::RemoveFreezeFrameBinding()
```

AST · строки 251–263

```
253 Если (!OnFrameCapturedForFreezeFrameHandle)
255   Завершает вызов без значения
258 Если (TSharedPtr<FVideoCapturer> ConcreteVideoCapturer = VideoCapturer.Pin())
260   Вызывает ConcreteVideoCapturer->OnFrameCaptured.Remove(OnFrameCapturedForFreezeFrameHandle.GetValue())
261   Вызывает OnFrameCapturedForFreezeFrameHandle.Reset()
```

<a id="sym-468271"></a>

## UE::PixelStreaming2::FFreezeFrame::FreezeFrameCapture

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.cpp, строка 265 · function

```
void UE::PixelStreaming2::FFreezeFrame::FreezeFrameCapture()
```

AST · строки 265–330

```
267 Объявляет — TSharedPtr<FVideoCapturer> Input = VideoCapturer.Pin();
269 Если (!Input)
271   Завершает вызов без значения
275 Объявляет — EVideoCodec CurrentCodec = GetEnumFromCVar<EVideoCodec>(UPixelStreaming2PluginSettings::CVarEncoderCodec);
276 Если (CurrentCodec == EVideoCodec::VP8 || CurrentCodec == EVideoCodec::VP9)
279   Объявляет — TSharedPtr<IPixelCaptureOutputFrame> OutputFrame = Input->WaitForFormat(PixelCaptureBufferFormat::FORMAT_I420);
280   Если (OutputFrame)
283     Вызывает RemoveFreezeFrameBinding()
285     Объявляет — FPixelCaptureOutputFrameI420* I420Frame = StaticCast<FPixelCaptureOutputFrameI420*>(OutputFrame.Get());
286     Объявляет — TSharedPtr<FPixelCaptureBufferI420> I420Buffer = I420Frame->GetI420Buffer();
288     Объявляет — const size_t NumBytes = CalcBufferSizeArgb(I420Frame->GetWidth(), I420Frame->GetHeight());
289     Объявляет — const uint32_t NumPixels = I420Frame->GetWidth() * I420Frame->GetHeight();
290     Объявляет — uint8_t* ARGBBuffer = new uint8_t[NumBytes];
292     Вызывает ConvertI420ToArgb(I420Buffer->GetDataY(), I420Buffer->GetStrideY(), I420Buffer->GetDataU(), I420Buffer->GetStrideUV(), I420Buffer->GetDataV(), I420Buffer->GetStrideUV(), ARGBBuffer, 0, I420Buffer->GetWidth(), I420Buffer->GetHeight())
299     Объявляет — TArray<FColor> PixelArr((FColor*)ARGBBuffer, NumPixels);
300     Объявляет — FIntRect Rect(0, 0, I420Frame->GetWidth(), I420Frame->GetHeight());
301     Вызывает SendFreezeFrame(MoveTemp(PixelArr), Rect)
304 Иначе
306   Объявляет — TSharedPtr<IPixelCaptureOutputFrame> OutputFrame = Input->WaitForFormat(PixelCaptureBufferFormat::FORMAT_RHI);
307   Если (OutputFrame)
310     Вызывает RemoveFreezeFrameBinding()
312     Объявляет — TWeakPtr<FFreezeFrame> WeakSelf = AsShared();
314     Вызывает ENQUEUE_RENDER_COMMAND(ReadSurfaceCommand) ([WeakSelf, OutputFrame](FRHICommandListImmediate& RHICmdList) { if (auto ThisPtr = WeakSelf.Pin()) { FPixelCaptureOutputFrameRHI* RHISourceFrame = StaticCast<FPixelCaptureOutputFrameRHI*>(OutputFrame.Get()); // Read the data out of the back buffer and send as a JPEG. FIntRect Rect(0, 0, RHISourceFrame->GetWidth(), RHISourceFrame->GetHeight()); TArray<FColor> Data; RHICmdList.ReadSurfaceData(RHISourceFrame->GetFrameTexture(), Rect, Data, FReadSurfaceDataFlags()); ThisPtr->SendFreezeFrame(MoveTemp(Data), Rect); } })
```

<a id="sym-468272"></a>

## UE::PixelStreaming2::FFreezeFrame::FreezeFrameCapture::__anon11164ecf0402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.cpp, строка 315 · function

```
UE::PixelStreaming2::FFreezeFrame::FreezeFrameCapture::__anon11164ecf0402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 315–327

```
315 Захват лямбды — [WeakSelf, OutputFrame]
316 Если (auto ThisPtr = WeakSelf.Pin())
318   Объявляет — FPixelCaptureOutputFrameRHI* RHISourceFrame = StaticCast<FPixelCaptureOutputFrameRHI*>(OutputFrame.Get());
321   Объявляет — FIntRect Rect(0, 0, RHISourceFrame->GetWidth(), RHISourceFrame->GetHeight());
322   Объявляет — TArray<FColor> Data;
324   Вызывает RHICmdList.ReadSurfaceData(RHISourceFrame->GetFrameTexture(), Rect, Data, FReadSurfaceDataFlags())
325   Вызывает ThisPtr->SendFreezeFrame(MoveTemp(Data), Rect)
```

<a id="sym-468273"></a>

## UE::PixelStreaming2::FFreezeFrame::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.h, строка 30 · prototype

```
TSharedPtr<FFreezeFrame> UE::PixelStreaming2::FFreezeFrame::Create(TWeakPtr<TThreadSafeMap<FString,TSharedPtr<FPlayerContext>>> InPlayers,TWeakPtr<FVideoCapturer> InVideoCapturer,TWeakPtr<IPixelStreaming2InputHandler> InInputHandler)
```

[Разбор связанной реализации](symbols-0469.md#sym-468258)

<a id="sym-468274"></a>

## UE::PixelStreaming2::FFreezeFrame::~FFreezeFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.h, строка 31 · prototype

```
UE::PixelStreaming2::FFreezeFrame::~FFreezeFrame()
```

[Разбор связанной реализации](symbols-0469.md#sym-468260)

<a id="sym-468275"></a>

## UE::PixelStreaming2::FFreezeFrame::StartFreeze

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.h, строка 37 · prototype

```
void UE::PixelStreaming2::FFreezeFrame::StartFreeze(UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-0469.md#sym-468262)

Комментарий исходника

```
@brief Start the freeze frame process, either mode 1 or 2 depending on if a texture is passed.
@param Texture - The still image to send as a freeze frame, pass nullptr to use send the backbuffer instead.
```

<a id="sym-468276"></a>

## UE::PixelStreaming2::FFreezeFrame::StopFreeze

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.h, строка 38 · prototype

```
void UE::PixelStreaming2::FFreezeFrame::StopFreeze()
```

[Разбор связанной реализации](symbols-0469.md#sym-468264)

<a id="sym-468277"></a>

## UE::PixelStreaming2::FFreezeFrame::SendCachedFreezeFrameTo

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.h, строка 39 · prototype

```
void UE::PixelStreaming2::FFreezeFrame::SendCachedFreezeFrameTo(FString PlayerId) const
```

[Разбор связанной реализации](symbols-0469.md#sym-468266)

<a id="sym-468278"></a>

## UE::PixelStreaming2::FFreezeFrame::FFreezeFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.h, строка 42 · prototype

```
UE::PixelStreaming2::FFreezeFrame::FFreezeFrame(TWeakPtr<TThreadSafeMap<FString,TSharedPtr<FPlayerContext>>> WeakPlayers,TWeakPtr<FVideoCapturer> VideoCapturer,TWeakPtr<IPixelStreaming2InputHandler> InputHandler)
```

[Разбор связанной реализации](symbols-0469.md#sym-468259)

<a id="sym-468279"></a>

## UE::PixelStreaming2::FFreezeFrame::SendFreezeFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.h, строка 45 · prototype

```
void UE::PixelStreaming2::FFreezeFrame::SendFreezeFrame(TArray<FColor> RawData,const FIntRect & Rect)
```

[Разбор связанной реализации](symbols-0469.md#sym-468267)

<a id="sym-468280"></a>

## UE::PixelStreaming2::FFreezeFrame::SetupFreezeFrameCapture

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.h, строка 46 · prototype

```
void UE::PixelStreaming2::FFreezeFrame::SetupFreezeFrameCapture()
```

[Разбор связанной реализации](symbols-0469.md#sym-468269)

<a id="sym-468281"></a>

## UE::PixelStreaming2::FFreezeFrame::RemoveFreezeFrameBinding

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.h, строка 47 · prototype

```
void UE::PixelStreaming2::FFreezeFrame::RemoveFreezeFrameBinding()
```

[Разбор связанной реализации](symbols-0469.md#sym-468270)

<a id="sym-468282"></a>

## UE::PixelStreaming2::FFreezeFrame::FreezeFrameCapture

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/FreezeFrame.h, строка 48 · prototype

```
void UE::PixelStreaming2::FFreezeFrame::FreezeFrameCapture()
```

[Разбор связанной реализации](symbols-0469.md#sym-468271)

<a id="sym-468283"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Logging.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogPixelStreaming2RTC)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-468284"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Logging.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPixelStreaming2RTC,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-468285"></a>

## UE::PixelStreaming2::ConsumeStat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.cpp, строка 43 · function

```
void UE::PixelStreaming2::ConsumeStat(FString PlayerId,FName StatName,float StatValue)
```

AST · строки 43–46

```
45 Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Log, "[{0}]({1}) = {2}", PlayerId, StatName.ToString(), StatValue)
```

<a id="sym-468286"></a>

## UE::PixelStreaming2::Java_org_webrtc_SoftwareVideoEncoderFactory_nativeCreateFactory

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.cpp, строка 53 · prototype

```
JNIEXPORT jlong JNICALL UE::PixelStreaming2::Java_org_webrtc_SoftwareVideoEncoderFactory_nativeCreateFactory(JNIEnv *,jclass)
```

Комментарий исходника

```
As we use Android WebRTC through a static library as opposed to the aar (.so) typically used, we have to manually "call" these JNI methods
to ensure that the symbols are exported by libUnreal.so and therefore available when libwebrtc.a tries to use them.
```

<a id="sym-468287"></a>

## UE::PixelStreaming2::Java_org_webrtc_SoftwareVideoDecoderFactory_nativeCreateFactory

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.cpp, строка 54 · prototype

```
JNIEXPORT jlong JNICALL UE::PixelStreaming2::Java_org_webrtc_SoftwareVideoDecoderFactory_nativeCreateFactory(JNIEnv *,jclass)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 66](symbols-0469.md#sym-468293)

<a id="sym-468288"></a>

## UE::PixelStreaming2::Java_org_webrtc_VideoEncoderFallback_nativeCreateEncoder

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.cpp, строка 55 · prototype

```
JNIEXPORT jlong JNICALL UE::PixelStreaming2::Java_org_webrtc_VideoEncoderFallback_nativeCreateEncoder(JNIEnv *,jclass,jobject,jobject)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 67](symbols-0469.md#sym-468293)

<a id="sym-468289"></a>

## UE::PixelStreaming2::Java_org_webrtc_VideoDecoderFallback_nativeCreateDecoder

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.cpp, строка 56 · prototype

```
JNIEXPORT jlong JNICALL UE::PixelStreaming2::Java_org_webrtc_VideoDecoderFallback_nativeCreateDecoder(JNIEnv *,jclass,jobject,jobject)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 68](symbols-0469.md#sym-468293)

<a id="sym-468290"></a>

## UE::PixelStreaming2::Java_org_webrtc_JniCommon_nativeAllocateByteBuffer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.cpp, строка 57 · prototype

```
JNIEXPORT jlong JNICALL UE::PixelStreaming2::Java_org_webrtc_JniCommon_nativeAllocateByteBuffer(JNIEnv *,jclass,jint)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 69](symbols-0469.md#sym-468293)

<a id="sym-468291"></a>

## UE::PixelStreaming2::Java_org_webrtc_YuvHelper_nativeCopyPlane

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.cpp, строка 58 · prototype

```
JNIEXPORT jlong JNICALL UE::PixelStreaming2::Java_org_webrtc_YuvHelper_nativeCopyPlane(JNIEnv *,jclass,jobject,jint,jobject,jint,jint,jint)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 70](symbols-0469.md#sym-468293)

<a id="sym-468292"></a>

## UE::PixelStreaming2::Java_org_webrtc_H264Utils_nativeIsSameH264Profile

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.cpp, строка 59 · prototype

```
JNIEXPORT jlong JNICALL UE::PixelStreaming2::Java_org_webrtc_H264Utils_nativeIsSameH264Profile(JNIEnv *,jclass,jobject,jobject)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 71](symbols-0469.md#sym-468293)

<a id="sym-468293"></a>

## UE::PixelStreaming2::ForceWebRtcSymbolLink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.cpp, строка 63 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::PixelStreaming2::ForceWebRtcSymbolLink()
```

AST · строки 63–72

```
65 Вызывает Java_org_webrtc_SoftwareVideoEncoderFactory_nativeCreateFactory(nullptr, nullptr)
66 Вызывает Java_org_webrtc_SoftwareVideoDecoderFactory_nativeCreateFactory(nullptr, nullptr)
67 Вызывает Java_org_webrtc_VideoEncoderFallback_nativeCreateEncoder(nullptr, nullptr, nullptr, nullptr)
68 Вызывает Java_org_webrtc_VideoDecoderFallback_nativeCreateDecoder(nullptr, nullptr, nullptr, nullptr)
69 Вызывает Java_org_webrtc_JniCommon_nativeAllocateByteBuffer(nullptr, nullptr, 0)
70 Вызывает Java_org_webrtc_YuvHelper_nativeCopyPlane(nullptr, nullptr, nullptr, 0, nullptr, 0, 0, 0)
71 Вызывает Java_org_webrtc_H264Utils_nativeIsSameH264Profile(nullptr, nullptr, nullptr, nullptr)
```

<a id="sym-468294"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::StartupModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.cpp, строка 79 · function

```
UE_ENABLE_OPTIMIZATION_SHIP void UE::PixelStreaming2::FPixelStreaming2RTCModule::StartupModule()
```

AST с фрагментами · строки 79–213

```
81 Ветка препроцессора — #if UE_SERVER
83   Завершает вызов без значения
84   Ветка препроцессора — #else
85     Если (!IsStreamingSupported())
87       Завершает вызов без значения
90     Если (!FSlateApplication::IsInitialized())
92       Завершает вызов без значения
95     Объявляет — const ERHIInterfaceType RHIType = GDynamicRHI ? RHIGetInterfaceType() : ERHIInterfaceType::Hidden;
97     Если (!( RHIType == ERHIInterfaceType::D3D11 || RHIType == ERHIInterfaceType::D3D12 || RHIType == ERHIInterfaceType::Vulkan || RHIType == ERHIInterfaceType::Metal #if PLATFORM_ANDROID || RHIType == ERHIInterfaceType::OpenGL #endif ))
107       Ветка препроцессора — #if !WITH_DEV_AUTOMATION_TESTS
108         Вызывает UE_LOGF(LogPixelStreaming2RTC, Warning, "Only D3D11/D3D12/Vulkan/Metal/OpenGL(Android only) Dynamic RHI is supported. Detected %ls", GDynamicRHI != nullptr ? GDynamicRHI->GetName() : TEXT("[null]"))
110       Завершает вызов без значения
113     Объявляет — FString LogFilterString = UPixelStreaming2PluginSettings::CVarEpicRtcLogFilter.GetValueOnAnyThread() + TEXT("//\\bTicking audio (?:too|to) late\\b");
114     Вызывает UPixelStreaming2PluginSettings::CVarEpicRtcLogFilter->Set(*LogFilterString, ECVF_SetByHotfix)
117     Вызывает IPixelStreaming2Module::Get().OnReady().AddLambda([this](IPixelStreaming2Module& CoreModule) { #if !PLATFORM_ANDROID // Android uses the EpicRtc internal coders so no need to check AVCodecs compatibility const EVideoCodec SelectedCodec = UE::PixelStreaming2::GetEnumFromCVar<EVideoCodec>(UPixelStreaming2PluginSettings::CVarEncoderCodec); if ((SelectedCodec == EVideoCodec::H264 && !IsHardwareEncoderSupported<FVideoEncoderConfigH264>()) || (SelectedCodec == EVideoCodec::AV1 && !IsHardwareEncoderSupported<FVideoEncoderConfigAV1>())) { UE_LOGFMT(LogPixelStreaming2RTC, Warning, "Could not setup hardware encoder. This is usually a driver issue or hardware limitation, try reinstalling your drivers."); UE_LOGFMT(LogPixelStreaming2RTC, Warning, "Falling back to VP8 software video encoding."); UPixelStreaming2PluginSettings::CVarEncoderCodec.AsVariable()->SetWithCurrentPriority(*UE::PixelStreaming2::GetCVarStringFromEnum(EVideoCodec::VP8)); if (UPixelStreaming2Delegates* Delegates = UPixelStreaming2Delegates::Get()) { Delegates->OnFallbackToSoftwareEncoding.Broadcast(); Delegates->OnFallbackToSoftwareEncodingNative.Broadcast(); } } #endif // Need to initialize after other modules have initialized such as NVCodec. if (!InitializeEpicRtc()) { return; } if (!ensure(GEngine != nullptr)) { return; } StreamerFactory.Reset(new FRTCStreamerFactory(EpicRtcConference)); // Ensure we have ImageWrapper loaded, used in Freezeframes verify(FModuleManager::Get().LoadModule(FName("ImageWrapper"))); bModuleReady = true; ReadyEvent.Broadcast(*this); })
155     Вызывает FModuleManager::LoadModuleChecked<FWebSocketsModule>("WebSockets")
158     Вызывает FStats::Get()
160     Если (UPixelStreaming2PluginSettings::FDelegates* Delegates = UPixelStreaming2PluginSettings::Delegates())
162       Вызывает Delegates->OnLogStatsChanged.AddLambda([this](IConsoleVariable* Var) { bool bLogStats = Var->GetBool(); UPixelStreaming2Delegates* Delegates = UPixelStreaming2Delegates::Get(); if (!Delegates) { return; } if (bLogStats) { LogStatsHandle = Delegates->OnStatChangedNative.AddStatic(&ConsumeStat); } else { Delegates->OnStatChangedNative.Remove(LogStatsHandle); } })
179       Вызывает Delegates->OnWebRTCFpsChanged.AddLambda([](IConsoleVariable*) { IPixelStreaming2Module::Get().ForEachStreamer([](TSharedPtr<IPixelStreaming2Streamer> Streamer) { Streamer->RefreshStreamBitrate(); }); })
185       Вызывает Delegates->OnWebRTCBitrateChanged.AddLambda([](IConsoleVariable*) { IPixelStreaming2Module::Get().ForEachStreamer([](TSharedPtr<IPixelStreaming2Streamer> Streamer) { Streamer->RefreshStreamBitrate(); }); })
190       Вызывает Delegates->OnWebRTCDisableStatsChanged.AddLambda([this](IConsoleVariable* Var) { TRefCountPtr<EpicRtcConferenceInterface> Conference(EpicRtcConference); if (Conference) { if (Var->GetBool()) { Conference->DisableStats(); } else { Conference->EnableStats(); } } })
206     Если (IMediaModule* MediaModulePtr = FModuleManager::LoadModulePtr<IMediaModule>("Media"); MediaModulePtr != nullptr)
208       Вызывает MediaModulePtr->RegisterPlayerFactory(*this)
211     Записывает в bStartupCompleted значение true
```

<a id="sym-468295"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::ShutdownModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.cpp, строка 215 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCModule::ShutdownModule()
```

AST · строки 215–245

```
217 Если (!IsStreamingSupported())
219   Завершает вызов без значения
222 Если (!bStartupCompleted)
224   Завершает вызов без значения
227 Если (IMediaModule* MediaModulePtr = FModuleManager::LoadModulePtr<IMediaModule>("Media"); MediaModulePtr != nullptr)
229   Вызывает MediaModulePtr->UnregisterPlayerFactory(*this)
232 Вызывает TickableTasks.Reset()
233 Вызывает StreamerFactory.Reset()
235 Если (!EpicRtcPlatform)
237   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "EpicRtcPlatform does not exist during shutdown when it is expected to exist")
239 Иначе
241   Вызывает EpicRtcPlatform->ReleaseConference(ToEpicRtcStringView(EpicRtcConferenceName))
244 Записывает в bStartupCompleted значение false
```

<a id="sym-468296"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::GetModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.cpp, строка 251 · function

```
FPixelStreaming2RTCModule * UE::PixelStreaming2::FPixelStreaming2RTCModule::GetModule()
```

AST · строки 251–259

```
253 Если (!PixelStreaming2Module)
255   Записывает в PixelStreaming2Module значение FModuleManager::Get().LoadModulePtr<FPixelStreaming2RTCModule>("PixelStreaming2RTC")
258 Возвращает PixelStreaming2Module
```

<a id="sym-468297"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::OnReady

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.cpp, строка 264 · function

```
IPixelStreaming2RTCModule::FReadyEvent & UE::PixelStreaming2::FPixelStreaming2RTCModule::OnReady()
```

Границы Ctags · строки 264–267

```
266 Возвращает ReadyEvent
```

<a id="sym-468298"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::IsReady

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.cpp, строка 269 · function

```
bool UE::PixelStreaming2::FPixelStreaming2RTCModule::IsReady()
```

AST · строки 269–272

```
271 Возвращает bModuleReady
```

<a id="sym-468299"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::CreatePlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.cpp, строка 280 · function

```
TSharedPtr<IMediaPlayer> UE::PixelStreaming2::FPixelStreaming2RTCModule::CreatePlayer(IMediaEventSink & EventSink)
```

AST · строки 280–283

```
282 Возвращает MakeShared<FPixelStreaming2RTCStreamPlayer>()
```

<a id="sym-468300"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::GetPlayerName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.cpp, строка 285 · function

```
FName UE::PixelStreaming2::FPixelStreaming2RTCModule::GetPlayerName() const
```

AST · строки 285–288

```
287 Возвращает "PixelStreaming2RTC"
```

<a id="sym-468301"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::GetDisplayName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.cpp, строка 290 · function

```
FText UE::PixelStreaming2::FPixelStreaming2RTCModule::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "PixelStreaming2", "MediaPlayerFactory", "PixelStreaming2 RTC Stream Player". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает NSLOCTEXT("PixelStreaming2", "MediaPlayerFactory", "PixelStreaming2 RTC Stream Player")
```

<a id="sym-468302"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::CanPlayUrl

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.cpp, строка 295 · function

```
bool UE::PixelStreaming2::FPixelStreaming2RTCModule::CanPlayUrl(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 295–298

```
297 Возвращает Url.StartsWith(TEXT("ws://")) || Url.StartsWith(TEXT("wss://"))
```

<a id="sym-468303"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::SupportsFeature

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.cpp, строка 300 · function

```
bool UE::PixelStreaming2::FPixelStreaming2RTCModule::SupportsFeature(EMediaFeature Feature) const
```

AST · строки 300–303

```
302 Возвращает Feature == EMediaFeature::VideoSamples || Feature == EMediaFeature::AudioSamples
```

<a id="sym-468304"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::GetPlayerPluginGUID

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.cpp, строка 305 · function

```
FGuid UE::PixelStreaming2::FPixelStreaming2RTCModule::GetPlayerPluginGUID() const
```

AST · строки 305–309

```
307 Объявляет — static FGuid PlayerPluginGUID = FGuid::NewGuid();
308 Возвращает PlayerPluginGUID
```

<a id="sym-468305"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::GetSupportedPlatforms

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.cpp, строка 311 · function

```
const TArray<FString> & UE::PixelStreaming2::FPixelStreaming2RTCModule::GetSupportedPlatforms() const
```

Границы Ctags · строки 311–315

```
313 Объявляет — static TArray<FString> SupportedPlatforms = { TEXT("Windows"), TEXT("Linux"), TEXT("Mac") };
314 Возвращает SupportedPlatforms
```

<a id="sym-468306"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::GetSharedTickableTasks

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.cpp, строка 320 · function

```
TSharedPtr<FSharedTickableTasks> UE::PixelStreaming2::FPixelStreaming2RTCModule::GetSharedTickableTasks()
```

AST · строки 320–329

```
322 Объявляет — TSharedPtr<FSharedTickableTasks> PinnedTickableTasks = TickableTasks.Pin();
323 Если (!PinnedTickableTasks)
325   Записывает в PinnedTickableTasks значение MakeShared<FSharedTickableTasks>(FPixelStreamingTickableTask::Create<FEpicRtcTickConferenceTask>(EpicRtcConference, TEXT("PixelStreaming2Module TickConferenceTask")))
326   Записывает в TickableTasks значение PinnedTickableTasks
328 Возвращает PinnedTickableTasks
```

<a id="sym-468307"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::GetFieldTrials

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.cpp, строка 331 · function

```
FString UE::PixelStreaming2::FPixelStreaming2RTCModule::GetFieldTrials()
```

AST · строки 331–371

```
333 Объявляет — FString FieldTrials = UPixelStreaming2PluginSettings::CVarWebRTCFieldTrials.GetValueOnAnyThread();
336 Если (UPixelStreaming2PluginSettings::CVarWebRTCDisableFrameDropper.GetValueOnAnyThread())
338   Обновляет FieldTrials операцией += с TEXT("WebRTC-FrameDropper/Disabled/")
341 Если (UPixelStreaming2PluginSettings::CVarWebRTCEnableFlexFec.GetValueOnAnyThread())
343   Обновляет FieldTrials операцией += с TEXT("WebRTC-FlexFEC-03-Advertised/Enabled/WebRTC-FlexFEC-03/Enabled/")
348 Объявляет — float PacingFactor = UPixelStreaming2PluginSettings::CVarWebRTCVideoPacingFactor.GetValueOnAnyThread();
349 Объявляет — float PacingMaxDelayMs = UPixelStreaming2PluginSettings::CVarWebRTCVideoPacingMaxDelay.GetValueOnAnyThread();
351 Если (PacingFactor >= 0.0f || PacingMaxDelayMs >= 0.0f)
353   Объявляет — FString VideoPacingFieldTrialStr = TEXT("WebRTC-Video-Pacing/");
354   Объявляет — bool bHasPacingFactor = PacingFactor >= 0.0f;
355   Если (bHasPacingFactor)
357     Обновляет VideoPacingFieldTrialStr операцией += с FString::Printf(TEXT("factor:%.1f"), PacingFactor)
359   Объявляет — bool bHasMaxDelay = PacingMaxDelayMs >= 0.0f;
360   Если (bHasMaxDelay)
362     Обновляет VideoPacingFieldTrialStr операцией += с bHasPacingFactor ? TEXT(",") : TEXT("")
363     Обновляет VideoPacingFieldTrialStr операцией += с FString::Printf(TEXT("max_delay:%.0f"), PacingMaxDelayMs)
365   Обновляет VideoPacingFieldTrialStr операцией += с TEXT("/")
366   Обновляет FieldTrials операцией += с VideoPacingFieldTrialStr
370 Возвращает FieldTrials
```

<a id="sym-468308"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::InitializeEpicRtc

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.cpp, строка 373 · function

```
bool UE::PixelStreaming2::FPixelStreaming2RTCModule::InitializeEpicRtc()
```

AST с фрагментами · строки 373–465

```
375 Записывает в EpicRtcVideoEncoderInitializers значение { new FEpicRtcVideoEncoderInitializer() }
376 Записывает в EpicRtcVideoDecoderInitializers значение { new FEpicRtcVideoDecoderInitializer() }
378 Объявляет — EpicRtcPlatformConfig PlatformConfig{ ._memory = new FEpicRtcAllocator() };
381 Ветка препроцессора — #if ENABLE_EPICRTC_TRACING
382   Записывает в PlatformConfig._callstack значение new FEpicRtcCallstack()
384 Ветка препроцессора — #if PLATFORM_ANDROID
385   Записывает в PlatformConfig._android значение new FEpicRtcAndroidPlatform()
388 Объявляет — EpicRtcErrorCode Result = GetOrCreatePlatform(PlatformConfig, EpicRtcPlatform.GetInitReference());
389 Если (Result != EpicRtcErrorCode::Ok && Result != EpicRtcErrorCode::FoundExistingPlatform)
391   Вызывает UE_LOGF(LogPixelStreaming2RTC, Warning, "Unable to create EpicRtc Platform. GetOrCreatePlatform returned %ls", *ToString(Result))
392   Возвращает false
395 Объявляет — FUtf8String EpicRtcFieldTrials(GetFieldTrials());
397 Записывает в WebsocketFactory значение MakeRefCount<FEpicRtcWebsocketFactory>()
399 Записывает в StatsCollector значение MakeRefCount<FEpicRtcStatsCollector>()
402 Объявляет — EpicRtcConfig ConferenceConfig = { ._websocketFactory = WebsocketFactory.GetReference(), ._signallingType = EpicRtcSignallingType::PixelStreaming, ._signingPlugin = nullptr, ._migrationPlugin = nullptr, ._audioDevicePlugin = nullptr, ._audioConfig = { ._tickAdm = true, ._audioEncoderInitializers = {}, // Not needed because we use the inbuilt audio codecs ._audioDecoderInitializers = {}, // Not needed because we use the inbuilt audio codecs ._enableBuiltInAudioCodecs = true, }, ._videoConfig = { #if PLATFORM_ANDROID // Android uses the inbuilt video codecs as AVCodecs doesn't support hardware acceleration on Android ._videoEncoderInitializers = { ._ptr = nullptr, ._size = 0 }, ._videoDecoderInitializers = { ._ptr = nullptr, ._size = 0 }, ._enableBuiltInVideoCodecs = true #else ._videoEncoderInitializers = { ._ptr = const_cast<const EpicRtcVideoEncoderInitializerInterface**>(EpicRtcVideoEncoderInitializers.GetData()), ._size = static_cast<uint64_t>(EpicRtcVideoEncoderInitializers.Num()) }, ._videoDecoderInitializers = { ._ptr = const_cast<const EpicRtcVideoDecoderInitializerInterface**>(EpicRtcVideoDecoderInitializers.GetData()), ._size = static_cast<uint64_t>(EpicRtcVideoDecoderInitializers.Num()) }, ._enableBuiltInVideoCodecs = false #endif }, ._fieldTrials = { ._fieldTrials = ToEpicRtcStringView(EpicRtcFieldTrials), ._isGlobal = 0 }, ._logging = { ._logger = new FEpicRtcLogsRedirector(MakeShared<FEpicRtcLogFilter>()), #if !NO_LOGGING // When building WITH_SHIPPING by default .GetVerbosity() does not exist ._level = UnrealLogToEpicRtcCategoryMap[LogPixelStreaming2EpicRtc.GetVerbosity()], ._levelWebRtc = UnrealLogToEpicRtcCategoryMap[LogPixelStreaming2WebRtc.GetVerbosity()] #endif }, ._stats = { ._statsCollectorCallback = StatsCollector.GetReference(), ._statsCollectorInterval = 1000, ._jsonFormatOnly = false } };
457 Записывает в Result значение EpicRtcPlatform->CreateConference(ToEpicRtcStringView(EpicRtcConferenceName), ConferenceConfig, EpicRtcConference.GetInitReference())
458 Если (Result != EpicRtcErrorCode::Ok)
460   Вызывает UE_LOGF(LogPixelStreaming2RTC, Warning, "Unable to create EpicRtc Conference: CreateConference returned %ls", *ToString(Result))
461   Возвращает false
464 Возвращает true
```

<a id="sym-468309"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::GetModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.h, строка 24 · prototype

```
FPixelStreaming2RTCModule * UE::PixelStreaming2::FPixelStreaming2RTCModule::GetModule()
```

[Разбор связанной реализации](symbols-0469.md#sym-468296)

<a id="sym-468310"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::~FPixelStreaming2RTCModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.h, строка 26 · prototype

```
UE::PixelStreaming2::FPixelStreaming2RTCModule::~FPixelStreaming2RTCModule()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-468311"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::OnReady

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.h, строка 29 · prototype

```
FReadyEvent & UE::PixelStreaming2::FPixelStreaming2RTCModule::OnReady()
```

[Разбор связанной реализации](symbols-0469.md#sym-468297)

Комментарий исходника

```
Begin IPixelStreaming2RTCModule
```

<a id="sym-468312"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::IsReady

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.h, строка 30 · prototype

```
bool UE::PixelStreaming2::FPixelStreaming2RTCModule::IsReady()
```

[Разбор связанной реализации](symbols-0469.md#sym-468298)

<a id="sym-468313"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::CreatePlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.h, строка 34 · prototype

```
TSharedPtr<IMediaPlayer> UE::PixelStreaming2::FPixelStreaming2RTCModule::CreatePlayer(IMediaEventSink & EventSink)
```

[Разбор связанной реализации](symbols-0469.md#sym-468299)

Комментарий исходника

```
Begin IMediaPlayerFactory
```

<a id="sym-468314"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::GetPlayerName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.h, строка 35 · prototype

```
FName UE::PixelStreaming2::FPixelStreaming2RTCModule::GetPlayerName() const
```

[Разбор связанной реализации](symbols-0469.md#sym-468300)

<a id="sym-468315"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::GetDisplayName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.h, строка 36 · prototype

```
FText UE::PixelStreaming2::FPixelStreaming2RTCModule::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0469.md#sym-468301)

<a id="sym-468316"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::CanPlayUrl

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.h, строка 37 · prototype

```
bool UE::PixelStreaming2::FPixelStreaming2RTCModule::CanPlayUrl(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

[Разбор связанной реализации](symbols-0469.md#sym-468302)

<a id="sym-468317"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::SupportsFeature

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.h, строка 38 · prototype

```
bool UE::PixelStreaming2::FPixelStreaming2RTCModule::SupportsFeature(EMediaFeature Feature) const
```

[Разбор связанной реализации](symbols-0469.md#sym-468303)

<a id="sym-468318"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::GetPlayerPluginGUID

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.h, строка 39 · prototype

```
FGuid UE::PixelStreaming2::FPixelStreaming2RTCModule::GetPlayerPluginGUID() const
```

[Разбор связанной реализации](symbols-0469.md#sym-468304)

<a id="sym-468319"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::GetSupportedPlatforms

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.h, строка 40 · prototype

```
const TArray<FString> & UE::PixelStreaming2::FPixelStreaming2RTCModule::GetSupportedPlatforms() const
```

[Разбор связанной реализации](symbols-0469.md#sym-468305)

<a id="sym-468320"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::GetSharedTickableTasks

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.h, строка 43 · prototype

```
TSharedPtr<FSharedTickableTasks> UE::PixelStreaming2::FPixelStreaming2RTCModule::GetSharedTickableTasks()
```

[Разбор связанной реализации](symbols-0469.md#sym-468306)

<a id="sym-468321"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::GetEpicRtcConference

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.h, строка 44 · function

```
TRefCountPtr<EpicRtcConferenceInterface> & UE::PixelStreaming2::FPixelStreaming2RTCModule::GetEpicRtcConference()
```

Границы Ctags · строки 44–44

```
44 Возвращает EpicRtcConference
```

<a id="sym-468322"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::GetStatsCollector

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.h, строка 45 · function

```
TRefCountPtr<FEpicRtcStatsCollector> & UE::PixelStreaming2::FPixelStreaming2RTCModule::GetStatsCollector()
```

Границы Ctags · строки 45–45

```
45 Возвращает StatsCollector
```

<a id="sym-468323"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::StartupModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.h, строка 49 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCModule::StartupModule()
```

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-468324"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::ShutdownModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.h, строка 50 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0469.md#sym-468295)

<a id="sym-468325"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::GetFieldTrials

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.h, строка 53 · prototype

```
FString UE::PixelStreaming2::FPixelStreaming2RTCModule::GetFieldTrials()
```

[Разбор связанной реализации](symbols-0469.md#sym-468307)

<a id="sym-468326"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCModule::InitializeEpicRtc

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCModule.h, строка 54 · prototype

```
bool UE::PixelStreaming2::FPixelStreaming2RTCModule::InitializeEpicRtc()
```

[Разбор связанной реализации](symbols-0469.md#sym-468308)

<a id="sym-468327"></a>

## UE::PixelStreaming2::FPixelStreaming2TextureSample::FPixelStreaming2TextureSample

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 19 · function

```
UE::PixelStreaming2::FPixelStreaming2TextureSample::FPixelStreaming2TextureSample()
```

AST · строки 19–22

```
20 Инициализирует — : Time(FTimespan::Zero())
21 Пустое тело функции.
```

<a id="sym-468328"></a>

## UE::PixelStreaming2::FPixelStreaming2TextureSample::Initialize

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 24 · function

```
void UE::PixelStreaming2::FPixelStreaming2TextureSample::Initialize(TRefCountPtr<FRHITexture> InTexture,FIntPoint InDisplaySize,FIntPoint InTotalSize,FTimespan InTime,FTimespan InDuration)
```

AST · строки 24–31

```
26 Записывает в Texture значение InTexture
27 Записывает в Time значение InTime
28 Записывает в DisplaySize значение InDisplaySize
29 Записывает в TotalSize значение InTotalSize
30 Записывает в Duration значение InDuration
```

<a id="sym-468329"></a>

## UE::PixelStreaming2::FPixelStreaming2TextureSample::GetBuffer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 34 · function

```
const void * UE::PixelStreaming2::FPixelStreaming2TextureSample::GetBuffer()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 34–37

```
36 Возвращает nullptr
```

<a id="sym-468330"></a>

## UE::PixelStreaming2::FPixelStreaming2TextureSample::GetDim

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 39 · function

```
FIntPoint UE::PixelStreaming2::FPixelStreaming2TextureSample::GetDim() const
```

AST · строки 39–42

```
41 Возвращает TotalSize
```

<a id="sym-468331"></a>

## UE::PixelStreaming2::FPixelStreaming2TextureSample::GetDuration

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 44 · function

```
FTimespan UE::PixelStreaming2::FPixelStreaming2TextureSample::GetDuration() const
```

AST · строки 44–47

```
46 Возвращает Duration
```

<a id="sym-468332"></a>

## UE::PixelStreaming2::FPixelStreaming2TextureSample::GetFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 49 · function

```
EMediaTextureSampleFormat UE::PixelStreaming2::FPixelStreaming2TextureSample::GetFormat() const
```

AST · строки 49–52

```
51 Возвращает EMediaTextureSampleFormat::CharBGRA
```

<a id="sym-468333"></a>

## UE::PixelStreaming2::FPixelStreaming2TextureSample::GetOutputDim

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 54 · function

```
FIntPoint UE::PixelStreaming2::FPixelStreaming2TextureSample::GetOutputDim() const
```

AST · строки 54–57

```
56 Возвращает DisplaySize
```

<a id="sym-468334"></a>

## UE::PixelStreaming2::FPixelStreaming2TextureSample::GetStride

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 59 · function

```
uint32 UE::PixelStreaming2::FPixelStreaming2TextureSample::GetStride() const
```

AST · строки 59–66

```
61 Если (!Texture.IsValid())
63   Возвращает 0
65 Возвращает Texture->GetSizeX()
```

<a id="sym-468335"></a>

## UE::PixelStreaming2::FPixelStreaming2TextureSample::GetTexture

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 68 · function

```
FRHITexture * UE::PixelStreaming2::FPixelStreaming2TextureSample::GetTexture() const
```

Возвращает результат Texture.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает Texture.GetReference()
```

<a id="sym-468336"></a>

## UE::PixelStreaming2::FPixelStreaming2TextureSample::GetTime

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 73 · function

```
FMediaTimeStamp UE::PixelStreaming2::FPixelStreaming2TextureSample::GetTime() const
```

Возвращает результат FMediaTimeStamp с аргументами Time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает FMediaTimeStamp(Time)
```

<a id="sym-468337"></a>

## UE::PixelStreaming2::FPixelStreaming2TextureSample::IsCacheable

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 78 · function

```
bool UE::PixelStreaming2::FPixelStreaming2TextureSample::IsCacheable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–81

```
80 Возвращает true
```

<a id="sym-468338"></a>

## UE::PixelStreaming2::FPixelStreaming2TextureSample::IsOutputSrgb

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 83 · function

```
bool UE::PixelStreaming2::FPixelStreaming2TextureSample::IsOutputSrgb() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 83–86

```
85 Возвращает true
```

<a id="sym-468339"></a>

## UE::PixelStreaming2::FPixelStreaming2TextureSample::ShutdownPoolable

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 90 · function

```
void UE::PixelStreaming2::FPixelStreaming2TextureSample::ShutdownPoolable()
```

AST · строки 90–95

```
93 Записывает в Texture значение nullptr
94 Записывает в Time значение FTimespan::Zero()
```

<a id="sym-468340"></a>

## UE::PixelStreaming2::FPixelStreaming2AudioSample::FPixelStreaming2AudioSample

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 112 · function

```
UE::PixelStreaming2::FPixelStreaming2AudioSample::FPixelStreaming2AudioSample()
```

AST · строки 112–118

```
113 Инициализирует — : Channels(0) , Duration(FTimespan::Zero()) , SampleRate(0) , Time(FTimespan::Zero())
117 Пустое тело функции.
```

<a id="sym-468341"></a>

## UE::PixelStreaming2::FPixelStreaming2AudioSample::~FPixelStreaming2AudioSample

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 119 · prototype

```
UE::PixelStreaming2::FPixelStreaming2AudioSample::~FPixelStreaming2AudioSample()
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-468342"></a>

## UE::PixelStreaming2::FPixelStreaming2AudioSample::Initialize

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 121 · function

```
void UE::PixelStreaming2::FPixelStreaming2AudioSample::Initialize(const uint8 * InBuffer,uint32 InSize,uint32 InChannels,uint32 InSampleRate,FTimespan InTime,FTimespan InDuration)
```

AST · строки 121–138

```
129 Вызывает check(InBuffer && InSize > 0)
131 Вызывает Buffer.Reset(InSize)
132 Вызывает Buffer.Append(InBuffer, InSize)
134 Записывает в Channels значение InChannels
135 Записывает в Duration значение InDuration
136 Записывает в SampleRate значение InSampleRate
137 Записывает в Time значение InTime
```

<a id="sym-468343"></a>

## UE::PixelStreaming2::FPixelStreaming2AudioSample::GetBuffer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 141 · function

```
const void * UE::PixelStreaming2::FPixelStreaming2AudioSample::GetBuffer()
```

Возвращает результат Buffer.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает Buffer.GetData()
```

<a id="sym-468344"></a>

## UE::PixelStreaming2::FPixelStreaming2AudioSample::GetChannels

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 146 · function

```
uint32 UE::PixelStreaming2::FPixelStreaming2AudioSample::GetChannels() const
```

AST · строки 146–149

```
148 Возвращает Channels
```

<a id="sym-468345"></a>

## UE::PixelStreaming2::FPixelStreaming2AudioSample::GetDuration

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 151 · function

```
FTimespan UE::PixelStreaming2::FPixelStreaming2AudioSample::GetDuration() const
```

AST · строки 151–154

```
153 Возвращает Duration
```

<a id="sym-468346"></a>

## UE::PixelStreaming2::FPixelStreaming2AudioSample::GetFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 156 · function

```
EMediaAudioSampleFormat UE::PixelStreaming2::FPixelStreaming2AudioSample::GetFormat() const
```

AST · строки 156–159

```
158 Возвращает EMediaAudioSampleFormat::Int16
```

<a id="sym-468347"></a>

## UE::PixelStreaming2::FPixelStreaming2AudioSample::GetFrames

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 161 · function

```
uint32 UE::PixelStreaming2::FPixelStreaming2AudioSample::GetFrames() const
```

AST · строки 161–164

```
163 Возвращает Buffer.Num() / (Channels * sizeof(int16))
```

<a id="sym-468348"></a>

## UE::PixelStreaming2::FPixelStreaming2AudioSample::GetSampleRate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 166 · function

```
uint32 UE::PixelStreaming2::FPixelStreaming2AudioSample::GetSampleRate() const
```

AST · строки 166–169

```
168 Возвращает SampleRate
```

<a id="sym-468349"></a>

## UE::PixelStreaming2::FPixelStreaming2AudioSample::GetTime

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 171 · function

```
FMediaTimeStamp UE::PixelStreaming2::FPixelStreaming2AudioSample::GetTime() const
```

Возвращает результат FMediaTimeStamp с аргументами Time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает FMediaTimeStamp(Time)
```

<a id="sym-468350"></a>

## UE::PixelStreaming2::FPixelStreaming2AudioSample::GetDataBuffer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 176 · function

```
const TArray<uint8> & UE::PixelStreaming2::FPixelStreaming2AudioSample::GetDataBuffer() const
```

Границы Ctags · строки 176–179

```
178 Возвращает Buffer
```

<a id="sym-468351"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::FPixelStreaming2RTCStreamPlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 205 · function

```
UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::FPixelStreaming2RTCStreamPlayer()
```

AST · строки 205–214

```
206 Инициализирует — : SelectedAudioTrack(INDEX_NONE) , SelectedVideoTrack(INDEX_NONE) , Samples(MakeShared<FMediaSamples, ESPMode::ThreadSafe>()) , AudioSamplePool(new FPixelStreaming2AudioSamplePool) , VideoSamplePool(new FPixelStreaming2TextureSamplePool)
212 Записывает в PlayerName значение FString::Printf(TEXT("FPixelStreaming2RTCStreamPlayer%d"), PlayerId++)
213 Записывает в OnStatsReadyHandle значение FPixelStreaming2RTCModule::GetModule()->GetStatsCollector()->OnStatsReady.AddRaw(this, &FPixelStreaming2RTCStreamPlayer::OnStatsReady)
```

<a id="sym-468352"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::~FPixelStreaming2RTCStreamPlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 216 · function

```
UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::~FPixelStreaming2RTCStreamPlayer()
```

AST · строки 216–219

```
218 Вызывает FPixelStreaming2RTCModule::GetModule()->GetStatsCollector()->OnStatsReady.Remove(OnStatsReadyHandle)
```

<a id="sym-468353"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::Open

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 221 · function

```
bool UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::Open(const FString & Url,const IMediaOptions * Options)
```

AST · строки 221–292

```
223 Записывает в StreamURL значение Url
225 Объявляет — TOptional<FString> UrlStreamerId = FGenericPlatformHttp::GetUrlParameter(Url, TEXT("StreamerId"));
226 Если (UrlStreamerId.IsSet())
228   Записывает в TargetStreamerId значение *UrlStreamerId
231 Объявляет — TSharedPtr<FPixelStreaming2RTCStreamPlayer> Player = AsShared();
232 Если (!SessionObserver)
234   Записывает в SessionObserver значение MakeRefCount<FEpicRtcSessionObserver>(TObserver<IPixelStreaming2SessionObserver>(Player))
237 Если (!RoomObserver)
239   Записывает в RoomObserver значение MakeRefCount<FEpicRtcRoomObserver>(TObserver<IPixelStreaming2RoomObserver>(Player))
242 Если (!AudioTrackObserverFactory)
244   Записывает в AudioTrackObserverFactory значение MakeRefCount<FEpicRtcAudioTrackObserverFactory>(TObserver<IPixelStreaming2AudioTrackObserver>(Player))
247 Если (!VideoTrackObserverFactory)
249   Записывает в VideoTrackObserverFactory значение MakeRefCount<FEpicRtcVideoTrackObserverFactory>(TObserver<IPixelStreaming2VideoTrackObserver>(Player))
252 Если (!DataTrackObserverFactory)
254   Записывает в DataTrackObserverFactory значение MakeRefCount<FEpicRtcDataTrackObserverFactory>(TObserver<IPixelStreaming2DataTrackObserver>(Player))
257 Если (!EpicRtcConference)
259   Записывает в EpicRtcConference значение FPixelStreaming2RTCModule::GetModule()->GetEpicRtcConference()
262 Объявляет — FUtf8String Utf8PlayerName = *PlayerName;
263 Объявляет — FUtf8String Utf8Url = *StreamURL;
264 Объявляет — FUtf8String Utf8ConnectionUrl = Utf8Url + (Utf8Url.Contains(TEXT("?")) ? TEXT("&") : TEXT("?")) + TEXT("isStreamer=false");
266 Объявляет — EpicRtcSessionConfig SessionConfig = { ._id = { ._ptr = reinterpret_cast<const char*>(*Utf8PlayerName), ._length = static_cast<uint64_t>(Utf8PlayerName.Len()) }, ._url = { ._ptr = reinterpret_cast<const char*>(*Utf8ConnectionUrl), ._length = static_cast<uint64_t>(Utf8ConnectionUrl.Len()) }, ._observer = SessionObserver.GetReference() };
272 Если (TRefCountPtr<EpicRtcConferenceInterface> SafeConference = EpicRtcConference; SafeConference)
274   Если (const EpicRtcErrorCode Result = SafeConference->CreateSession(SessionConfig, EpicRtcSession.GetInitReference()); Result != EpicRtcErrorCode::Ok)
276     Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Failed to create EpicRtc session, CreateSession returned: {0}", ToString(Result))
277     Возвращает false
280   Если (const EpicRtcErrorCode Result = EpicRtcSession->Connect(); Result != EpicRtcErrorCode::Ok)
282     Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Failed to connect EpicRtcSession. Connect returned: {0}", ToString(Result))
283     Возвращает false
286 Иначе
288   Возвращает false
291 Возвращает true
```

<a id="sym-468354"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::Open

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 294 · function

```
bool UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::Open(const TSharedRef<FArchive,ESPMode::ThreadSafe> & Archive,const FString & OriginalUrl,const IMediaOptions * Options)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 294–298

```
297 Возвращает false
```

<a id="sym-468355"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::Close

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 300 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::Close()
```

AST · строки 300–355

```
302 Объявляет — TRefCountPtr<EpicRtcSessionInterface> SafeSession = EpicRtcSession;
303 Если (!SafeSession)
305   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Failed to close. EpicRtcSession does not exist!")
306   Завершает вызов без значения
312 Если (VideoSink)
314   Если (TSharedPtr<FEpicRtcVideoSink> SafeVideoSink = VideoSink; SafeVideoSink)
316     Вызывает SafeVideoSink->RemoveVideoConsumer(TWeakPtrVariant<IPixelStreaming2VideoConsumer>(this))
319   Записывает в VideoSink значение nullptr
320   Записывает в RemoteVideoTrack значение 0
323 Если (AudioSink)
325   Если (TSharedPtr<FEpicRtcAudioSink> SafeAudioSink = AudioSink; SafeAudioSink)
327     Вызывает SafeAudioSink->RemoveAudioConsumer(TWeakPtrVariant<IPixelStreaming2AudioConsumer>(this))
330   Записывает в AudioSink значение nullptr
331   Записывает в RemoteAudioTrack значение 0
334 Если (TRefCountPtr<EpicRtcRoomInterface> SafeRoom = EpicRtcRoom; SafeRoom)
336   Объявляет — FUtf8String Utf8TargetStreamerId = *TargetStreamerId;
338   Вызывает SafeRoom->Leave()
340   Вызывает SafeSession->RemoveRoom({ ._ptr = reinterpret_cast<const char*>(*Utf8TargetStreamerId), ._length = static_cast<uint64_t>(Utf8TargetStreamerId.Len()) })
343 Объявляет — FUtf8String Reason = TEXT("FPixelStreaming2RTCStreamPlayer::Close");
344 Если (const EpicRtcErrorCode Result = SafeSession->Disconnect(ToEpicRtcStringView(Reason)); Result != EpicRtcErrorCode::Ok)
346   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Failed to disconnect EpicRtcSession. Disconnect returned {0}", ToString(Result))
347   Завершает вызов без значения
350 Если (TRefCountPtr<EpicRtcConferenceInterface> SafeConference = EpicRtcConference; SafeConference)
352   Объявляет — FUtf8String Utf8PlayerName = *PlayerName;
353   Вызывает EpicRtcConference->RemoveSession({ ._ptr = reinterpret_cast<const char*>(*Utf8PlayerName), ._length = static_cast<uint64_t>(Utf8PlayerName.Len()) })
```

<a id="sym-468356"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetUrl

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 357 · function

```
FString UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetUrl() const
```

AST · строки 357–360

```
359 Возвращает StreamURL
```

<a id="sym-468357"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetSamples

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 362 · function

```
IMediaSamples & UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetSamples()
```

Границы Ctags · строки 362–365

```
364 Возвращает *Samples.Get()
```

<a id="sym-468358"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetTracks

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 367 · function

```
IMediaTracks & UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetTracks()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 367–370

```
369 Возвращает *this
```

<a id="sym-468359"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetCache

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 372 · function

```
IMediaCache & UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetCache()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 372–375

```
374 Возвращает *this
```

<a id="sym-468360"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetControls

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 377 · function

```
IMediaControls & UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetControls()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 377–380

```
379 Возвращает *this
```

<a id="sym-468361"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetInfo

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 382 · function

```
FString UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetInfo() const
```

Возвращает результат TEXT с аргументами "FPixelStreaming2RTCStreamPlayer information not implemented yet". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает TEXT("FPixelStreaming2RTCStreamPlayer information not implemented yet")
```

<a id="sym-468362"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetPlayerPluginGUID

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 387 · function

```
FGuid UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetPlayerPluginGUID() const
```

AST · строки 387–393

```
389 Объявляет — FPixelStreaming2RTCModule* ModulePtr = FPixelStreaming2RTCModule::GetModule();
390 Вызывает check(ModulePtr)
392 Возвращает ModulePtr->GetPlayerPluginGUID()
```

<a id="sym-468363"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetStats

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 395 · function

```
FString UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetStats() const
```

Возвращает результат TEXT с аргументами "FPixelStreaming2RTCStreamPlayer stats information not implemented yet". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–398

```
397 Возвращает TEXT("FPixelStreaming2RTCStreamPlayer stats information not implemented yet")
```

<a id="sym-468364"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetView

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 400 · function

```
IMediaView & UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetView()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 400–403

```
402 Возвращает *this
```

<a id="sym-468365"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::TickFetch

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 405 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::TickFetch(FTimespan DeltaTime,FTimespan Timecode)
```

AST · строки 405–407

```
406 Пустое тело функции.
```

<a id="sym-468366"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnSessionStateUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 409 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnSessionStateUpdate(const EpicRtcSessionState StateUpdate)
```

AST · строки 409–425

```
411 Выбор ветви — switch (StateUpdate)
413   Ветка EpicRtcSessionState::New
414   Ветка EpicRtcSessionState::Pending
415   Ветка EpicRtcSessionState::Connected
416   Ветка EpicRtcSessionState::Disconnected
417   Ветка EpicRtcSessionState::Failed
418   Ветка EpicRtcSessionState::Exiting
419     Записывает в SessionState значение StateUpdate
420     Выходит из ближайшего цикла или switch — break;
421   Ветка default
422     Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Warning, "OnSessionStateUpdate received unknown EpicRtcSessionState: {0}", static_cast<int>(StateUpdate))
423     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-468367"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnSessionErrorUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 427 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnSessionErrorUpdate(const EpicRtcErrorCode ErrorUpdate)
```

AST · строки 427–429

```
428 Пустое тело функции.
```

<a id="sym-468368"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnSessionRoomsAvailableUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 431 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnSessionRoomsAvailableUpdate(EpicRtcStringArrayInterface * RoomsList)
```

AST · строки 431–499

```
433 Объявляет — TArray<FString> Streamers;
434 Цикл — for (uint64_t i = 0; i < RoomsList->Size(); i++)
436   Объявляет — EpicRtcStringInterface* RoomName = RoomsList->Get()[i];
437   Вызывает Streamers.Add(FString{ RoomName->Get(), static_cast<int32>(RoomName->Length()) })
440 Если (Streamers.IsEmpty())
442   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Warning, "Streamer list empty!")
443   Завершает вызов без значения
447 Если (TargetStreamerId.IsEmpty())
449   Записывает в TargetStreamerId значение Streamers[0]
451 Иначе
453   Если (!Streamers.Contains(TargetStreamerId))
455     Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Warning, "Streamer list [{0}] doesn't contain target streamer [{1}]!", FString::Join(Streamers, TEXT(",")), TargetStreamerId)
456     Завершает вызов без значения
460 Если (SessionState != EpicRtcSessionState::Connected)
462   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Failed to create subscribe to streamer. EpicRtc session isn't connected")
463   Завершает вызов без значения
466 Объявляет — EpicRtcConnectionConfig ConnectionConfig = { // TODO (Migration): RTCP-7032 This info usually comes from the OnConfig signalling message ._iceServers = EpicRtcIceServerSpan{ ._ptr = nullptr, ._size = 0 }, ._iceConnectionPolicy = EpicRtcIcePolicy::All, ._disableTcpCandidates = false };
473 Объявляет — FUtf8String Utf8TargetStreamerId = *TargetStreamerId;
474 Объявляет — EpicRtcRoomConfig RoomConfig = { ._id = EpicRtcStringView{ ._ptr = reinterpret_cast<const char*>(*Utf8TargetStreamerId), ._length = static_cast<uint64_t>(Utf8TargetStreamerId.Len()) }, ._connectionConfig = ConnectionConfig, ._ticket = EpicRtcStringView{ ._ptr = nullptr, ._length = 0 }, ._joinParameters = EpicRtcSignallingJoinParameters{ ._options = nullptr, ._reservedAudioStreamsMaxPoolSize = 0, ._audioOnly = false }, ._observer = RoomObserver, ._audioTrackObserverFactory = AudioTrackObserverFactory, ._dataTrackObserverFactory = DataTrackObserverFactory, ._videoTrackObserverFactory = VideoTrackObserverFactory };
489 Если (const EpicRtcErrorCode Result = EpicRtcSession->CreateRoom(RoomConfig, EpicRtcRoom.GetInitReference()); Result != EpicRtcErrorCode::Ok)
491   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Failed to create EpicRtc room. CreateRoom returned: {0}", ToString(Result))
492   Завершает вызов без значения
495 Вызывает EpicRtcRoom->Join()
498 Записывает в StatsCollector значение FRTCStatsCollector::Create(*Utf8TargetStreamerId)
```

<a id="sym-468369"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnRoomStateUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 500 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnRoomStateUpdate(const EpicRtcRoomState State)
```

AST · строки 500–502

```
501 Пустое тело функции.
```

<a id="sym-468370"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnRoomJoinedUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 504 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnRoomJoinedUpdate(EpicRtcParticipantInterface * Participant)
```

AST · строки 504–508

```
506 Объявляет — FString ParticipantId = ToString(Participant->GetId());
507 Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Log, "Player ({0}) joined", ParticipantId)
```

<a id="sym-468371"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnRoomLeftUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 510 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnRoomLeftUpdate(const EpicRtcStringView ParticipantId)
```

AST · строки 510–512

```
511 Пустое тело функции.
```

<a id="sym-468372"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnAudioTrackUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 514 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnAudioTrackUpdate(EpicRtcParticipantInterface * Participant,EpicRtcAudioTrackInterface * InAudioTrack)
```

AST · строки 514–533

```
516 Объявляет — FString ParticipantId = ToString(Participant->GetId());
517 Объявляет — FString AudioTrackId = ToString(InAudioTrack->GetId());
519 Вызывает UE_LOGFMT(LogPixelStreaming2RTC, VeryVerbose, "FPixelStreaming2RTCStreamPlayer::OnAudioTrackUpdate(Participant [{0}], AudioTrack [{1}])", ParticipantId, AudioTrackId)
520 Если (InAudioTrack->IsRemote())
525   Записывает в AudioSink значение FEpicRtcAudioSink::Create(nullptr)
526   Записывает в RemoteAudioTrack значение reinterpret_cast<uintptr_t>(InAudioTrack)
528   Если (TSharedPtr<FEpicRtcAudioSink> SafeAudioSink = AudioSink; SafeAudioSink)
530     Вызывает SafeAudioSink->AddAudioConsumer(TWeakPtrVariant<IPixelStreaming2AudioConsumer>(this))
```

<a id="sym-468373"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoTrackUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 535 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoTrackUpdate(EpicRtcParticipantInterface * Participant,EpicRtcVideoTrackInterface * InVideoTrack)
```

AST · строки 535–561

```
538 Объявляет — FString ParticipantId = ToString(Participant->GetId());
539 Объявляет — FString VideoTrackId = ToString(InVideoTrack->GetId());
541 Если (VideoTrackId == TEXT("probator"))
544   Завершает вызов без значения
547 Вызывает UE_LOGFMT(LogPixelStreaming2RTC, VeryVerbose, "FPixelStreaming2RTCStreamPlayer::OnVideoTrackUpdate(Participant [{0}], VideoTrack [{1}])", ParticipantId, VideoTrackId)
548 Если (InVideoTrack->IsRemote())
553   Записывает в VideoSink значение FEpicRtcVideoSink::Create(nullptr)
554   Записывает в RemoteVideoTrack значение reinterpret_cast<uintptr_t>(InVideoTrack)
556   Если (TSharedPtr<FEpicRtcVideoSink> SafeVideoSink = VideoSink; SafeVideoSink)
558     Вызывает SafeVideoSink->AddVideoConsumer(TWeakPtrVariant<IPixelStreaming2VideoConsumer>(this))
```

<a id="sym-468374"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnDataTrackUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 563 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnDataTrackUpdate(EpicRtcParticipantInterface * Participant,EpicRtcDataTrackInterface * DataTrack)
```

AST · строки 563–565

```
564 Пустое тело функции.
```

<a id="sym-468375"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnLocalSdpUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 567 · function

```
EpicRtcSdpInterface * UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnLocalSdpUpdate(EpicRtcParticipantInterface * Participant,EpicRtcSdpInterface * Sdp)
```

AST · строки 567–570

```
569 Возвращает Sdp
```

<a id="sym-468376"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnRemoteSdpUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 572 · function

```
EpicRtcSdpInterface * UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnRemoteSdpUpdate(EpicRtcParticipantInterface * Participant,EpicRtcSdpInterface * Sdp)
```

AST · строки 572–575

```
574 Возвращает Sdp
```

<a id="sym-468377"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnRoomErrorUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 577 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnRoomErrorUpdate(const EpicRtcErrorCode Error)
```

AST · строки 577–579

```
578 Пустое тело функции.
```

<a id="sym-468378"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnAudioTrackMuted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 581 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnAudioTrackMuted(EpicRtcAudioTrackInterface * InAudioTrack,EpicRtcBool bIsMuted)
```

AST · строки 581–592

```
583 Если (!AudioSink || RemoteAudioTrack != reinterpret_cast<uintptr_t>(InAudioTrack))
585   Завершает вызов без значения
588 Если (TSharedPtr<FEpicRtcAudioSink> SafeAudioSink = AudioSink; SafeAudioSink)
590   Вызывает SafeAudioSink->SetMuted(static_cast<bool>(bIsMuted))
```

<a id="sym-468379"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnAudioTrackFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 594 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnAudioTrackFrame(EpicRtcAudioTrackInterface * InAudioTrack,const EpicRtcAudioFrame & Frame)
```

AST · строки 594–605

```
596 Если (!AudioSink || RemoteAudioTrack != reinterpret_cast<uintptr_t>(InAudioTrack))
598   Завершает вызов без значения
601 Если (TSharedPtr<FEpicRtcAudioSink> SafeAudioSink = AudioSink; SafeAudioSink)
603   Вызывает SafeAudioSink->OnAudioData(Frame._data, Frame._length, Frame._format._numChannels, Frame._format._sampleRate)
```

<a id="sym-468380"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnAudioTrackState

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 607 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnAudioTrackState(EpicRtcAudioTrackInterface * InAudioTrack,const EpicRtcTrackState State)
```

AST · строки 607–609

```
608 Пустое тело функции.
```

<a id="sym-468381"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoTrackMuted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 611 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoTrackMuted(EpicRtcVideoTrackInterface * InVideoTrack,EpicRtcBool bIsMuted)
```

AST · строки 611–622

```
613 Если (!VideoSink || RemoteVideoTrack != reinterpret_cast<uintptr_t>(InVideoTrack))
615   Завершает вызов без значения
618 Если (TSharedPtr<FEpicRtcVideoSink> SafeVideoSink = VideoSink; SafeVideoSink)
620   Вызывает SafeVideoSink->SetMuted(static_cast<bool>(bIsMuted))
```

<a id="sym-468382"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoTrackFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 624 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoTrackFrame(EpicRtcVideoTrackInterface * InVideoTrack,const EpicRtcVideoFrame & Frame)
```

AST · строки 624–635

```
626 Если (!VideoSink || RemoteVideoTrack != reinterpret_cast<uintptr_t>(InVideoTrack))
628   Завершает вызов без значения
631 Если (TSharedPtr<FEpicRtcVideoSink> SafeVideoSink = VideoSink; SafeVideoSink)
633   Вызывает SafeVideoSink->OnEpicRtcFrame(Frame)
```

<a id="sym-468383"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoTrackState

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 637 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoTrackState(EpicRtcVideoTrackInterface * InVideoTrack,const EpicRtcTrackState State)
```

AST · строки 637–639

```
638 Пустое тело функции.
```

<a id="sym-468384"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoTrackEncodedFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 641 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoTrackEncodedFrame(EpicRtcStringView InParticipantId,EpicRtcVideoTrackInterface * InVideoTrack,const EpicRtcEncodedVideoFrame & EncodedFrame)
```

AST · строки 641–643

```
642 Пустое тело функции.
```

<a id="sym-468385"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::Enabled

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 645 · function

```
EpicRtcBool UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::Enabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 645–648

```
647 Возвращает true
```

<a id="sym-468386"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnDataTrackState

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 650 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnDataTrackState(EpicRtcDataTrackInterface * DataTrack,const EpicRtcTrackState State)
```

AST · строки 650–652

```
651 Пустое тело функции.
```

<a id="sym-468387"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnDataTrackMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 654 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnDataTrackMessage(EpicRtcDataTrackInterface * DataTrack,const EpicRtcDataFrame & DataFrame)
```

AST · строки 654–656

```
655 Пустое тело функции.
```

<a id="sym-468388"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnDataTrackError

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 658 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnDataTrackError(EpicRtcDataTrackInterface * DataTrack,const EpicRtcErrorCode Error)
```

AST · строки 658–660

```
659 Пустое тело функции.
```

<a id="sym-468389"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::ConsumeFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 662 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::ConsumeFrame(FTextureRHIRef Frame)
```

AST · строки 662–669

```
664 Объявляет — TSharedRef<FPixelStreaming2TextureSample, ESPMode::ThreadSafe> VideoSample = VideoSamplePool->AcquireShared();
666 Вызывает VideoSample->Initialize(Frame, Frame->GetSizeXY(), Frame->GetSizeXY(), FTimespan::Zero(), FTimespan(1))
668 Вызывает Samples->AddVideo(VideoSample)
```

<a id="sym-468390"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoConsumerAdded

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 671 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoConsumerAdded()
```

AST · строки 671–673

```
672 Пустое тело функции.
```

<a id="sym-468391"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoConsumerRemoved

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 675 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoConsumerRemoved()
```

AST · строки 675–677

```
676 Пустое тело функции.
```

<a id="sym-468392"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::ConsumeRawPCM

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 679 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::ConsumeRawPCM(const int16_t * AudioData,int SampleRate,size_t NumChannels,size_t NumFrames)
```

AST · строки 679–700

```
681 Если (AudioData == nullptr || SampleRate <= 0 || NumChannels == 0 || NumFrames == 0)
683   Завершает вызов без значения
686 Объявляет — TSharedRef<FPixelStreaming2AudioSample, ESPMode::ThreadSafe> AudioSample = AudioSamplePool->AcquireShared();
688 Объявляет — TArray<uint8> AudioBuffer;
690 Объявляет — size_t NumSamples = NumFrames * NumChannels;
691 Объявляет — size_t DataSize = NumSamples * sizeof(int16);
692 Вызывает AudioBuffer.SetNumUninitialized(DataSize)
694 Вызывает FMemory::Memcpy(AudioBuffer.GetData(), AudioData, DataSize)
696 Объявляет — FTimespan Duration = (NumSamples * ETimespan::TicksPerSecond) / SampleRate;
697 Вызывает AudioSample->Initialize(AudioBuffer.GetData(), DataSize, NumChannels, SampleRate, FTimespan::Zero(), Duration)
699 Вызывает Samples->AddAudio(AudioSample)
```

<a id="sym-468393"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnAudioConsumerAdded

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 702 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnAudioConsumerAdded()
```

AST · строки 702–704

```
703 Пустое тело функции.
```

<a id="sym-468394"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnAudioConsumerRemoved

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 706 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnAudioConsumerRemoved()
```

AST · строки 706–708

```
707 Пустое тело функции.
```

<a id="sym-468395"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetAudioTrackFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 710 · function

```
bool UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetAudioTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaAudioTrackFormat & OutFormat) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 710–713

```
712 Возвращает false
```

<a id="sym-468396"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetNumTracks

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 715 · function

```
int32 UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetNumTracks(EMediaTrackType TrackType) const
```

AST · строки 715–719

```
718 Возвращает (TrackType == EMediaTrackType::Audio || TrackType == EMediaTrackType::Video) ? 1 : 0
```

<a id="sym-468397"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetNumTrackFormats

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 721 · function

```
int32 UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetNumTrackFormats(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 721–724

```
723 Возвращает 1
```

<a id="sym-468398"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetSelectedTrack

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 726 · function

```
int32 UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetSelectedTrack(EMediaTrackType TrackType) const
```

AST · строки 726–740

```
728 Если (TrackType == EMediaTrackType::Audio)
730   Возвращает SelectedAudioTrack
732 Иначе
732   Если (TrackType == EMediaTrackType::Video)
734     Возвращает SelectedVideoTrack
736   Иначе
738     Возвращает INDEX_NONE
```

<a id="sym-468399"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetTrackDisplayName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 742 · function

```
FText UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetTrackDisplayName(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 742–756

```
744 Если (TrackType == EMediaTrackType::Audio)
746   Возвращает FText::FromString(TEXT("PixelStreaming2Audio"))
748 Иначе
748   Если (TrackType == EMediaTrackType::Video)
750     Возвращает FText::FromString(TEXT("PixelStreaming2Video"))
752   Иначе
754     Возвращает FText::FromString(TEXT("Unknown"))
```

<a id="sym-468400"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetTrackFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 758 · function

```
int32 UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 758–761

```
760 Возвращает 0
```

<a id="sym-468401"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetTrackLanguage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 763 · function

```
FString UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetTrackLanguage(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 763–767

```
765 Объявляет — static FString Language(TEXT("Default"));
766 Возвращает Language
```

<a id="sym-468402"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetTrackName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 769 · function

```
FString UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetTrackName(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 769–783

```
771 Если (TrackType == EMediaTrackType::Audio)
773   Возвращает TEXT("PixelStreaming2Audio")
775 Иначе
775   Если (TrackType == EMediaTrackType::Video)
777     Возвращает TEXT("PixelStreaming2Video")
779   Иначе
781     Возвращает TEXT("Unknown")
```

<a id="sym-468403"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetVideoTrackFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 785 · function

```
bool UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetVideoTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 785–788

```
787 Возвращает false
```

<a id="sym-468404"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::SelectTrack

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 790 · function

```
bool UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::SelectTrack(EMediaTrackType TrackType,int32 TrackIndex)
```

AST · строки 790–806

```
792 Объявляет — bool bHasChanged = false;
794 Если (TrackType == EMediaTrackType::Audio)
796   Записывает в bHasChanged значение SelectedAudioTrack != TrackIndex
797   Записывает в SelectedAudioTrack значение TrackIndex
799 Иначе
799   Если (TrackType == EMediaTrackType::Video)
801     Записывает в bHasChanged значение SelectedVideoTrack != TrackIndex
802     Записывает в SelectedVideoTrack значение TrackIndex
805 Возвращает true
```

<a id="sym-468405"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::SetTrackFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 808 · function

```
bool UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::SetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex,int32 FormatIndex)
```

AST · строки 808–819

```
810 Если (FormatIndex == 0)
812   Возвращает true
814 Иначе
817   Возвращает false
```

<a id="sym-468406"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::CanControl

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 821 · function

```
bool UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::CanControl(EMediaControl Control) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 821–825

```
824 Возвращает false
```

<a id="sym-468407"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetDuration

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 827 · function

```
FTimespan UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetDuration() const
```

Возвращает результат FTimespan::Zero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 827–830

```
829 Возвращает FTimespan::Zero()
```

<a id="sym-468408"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetRate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 832 · function

```
float UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetRate() const
```

AST · строки 832–836

```
835 Возвращает 1.f
```

<a id="sym-468409"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetState

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 838 · function

```
EMediaState UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetState() const
```

AST · строки 838–842

```
841 Возвращает EMediaState::Playing
```

<a id="sym-468410"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetStatus

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 844 · function

```
EMediaStatus UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetStatus() const
```

AST · строки 844–847

```
846 Возвращает EMediaStatus::None
```

<a id="sym-468411"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetSupportedRates

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 849 · function

```
TRangeSet<float> UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetSupportedRates(EMediaRateThinning Thinning) const
```

AST · строки 849–855

```
851 Объявляет — TRangeSet<float> Result;
853 Вызывает Result.Add(TRange<float>(1.0f))
854 Возвращает Result
```

<a id="sym-468412"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetTime

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 857 · function

```
FTimespan UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetTime() const
```

AST · строки 857–860

```
859 Возвращает FTimespan(FPlatformTime::Cycles64())
```

<a id="sym-468413"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::IsLooping

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 862 · function

```
bool UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::IsLooping() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 862–865

```
864 Возвращает false
```

<a id="sym-468414"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::Seek

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 867 · function

```
bool UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::Seek(const FTimespan & Time)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 867–871

```
870 Возвращает false
```

<a id="sym-468415"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::SetLooping

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 873 · function

```
bool UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::SetLooping(bool Looping)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 873–876

```
875 Возвращает false
```

<a id="sym-468416"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::SetRate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 878 · function

```
bool UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::SetRate(float Rate)
```

AST · строки 878–882

```
881 Возвращает Rate == 1.f
```

<a id="sym-468417"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnStatsReady

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.cpp, строка 884 · function

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnStatsReady(const FString & PeerId,const EpicRtcConnectionStats & ConnectionStats)
```

AST · строки 884–897

```
886 Если (!StatsCollector)
888   Завершает вызов без значения
891 Если (PeerId != TargetStreamerId)
893   Завершает вызов без значения
896 Вызывает StatsCollector->Process(ConnectionStats)
```

<a id="sym-468418"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::FPixelStreaming2RTCStreamPlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 51 · prototype

```
UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::FPixelStreaming2RTCStreamPlayer()
```

[Разбор связанной реализации](symbols-0469.md#sym-468351)

<a id="sym-468419"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::~FPixelStreaming2RTCStreamPlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 52 · prototype

```
UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::~FPixelStreaming2RTCStreamPlayer()
```

[Разбор связанной реализации](symbols-0469.md#sym-468352)

<a id="sym-468420"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::Open

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 55 · prototype

```
bool UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::Open(const FString & Url,const IMediaOptions * Options)
```

[Разбор связанной реализации](symbols-0469.md#sym-468353)

Комментарий исходника

```
Begin IMediaPlayer
```

<a id="sym-468421"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::Open

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 56 · prototype

```
bool UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::Open(const TSharedRef<FArchive,ESPMode::ThreadSafe> & Archive,const FString & OriginalUrl,const IMediaOptions * Options)
```

[Разбор связанной реализации](symbols-0469.md#sym-468354)

<a id="sym-468422"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::Close

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 57 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::Close()
```

[Разбор связанной реализации](symbols-0469.md#sym-468355)

<a id="sym-468423"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetUrl

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 58 · prototype

```
FString UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetUrl() const
```

[Разбор связанной реализации](symbols-0469.md#sym-468356)

<a id="sym-468424"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetSamples

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 59 · prototype

```
IMediaSamples & UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetSamples()
```

[Разбор связанной реализации](symbols-0469.md#sym-468357)

<a id="sym-468425"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetTracks

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 60 · prototype

```
IMediaTracks & UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetTracks()
```

[Разбор связанной реализации](symbols-0469.md#sym-468358)

<a id="sym-468426"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetCache

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 61 · prototype

```
IMediaCache & UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetCache()
```

[Разбор связанной реализации](symbols-0469.md#sym-468359)

<a id="sym-468427"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetControls

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 62 · prototype

```
IMediaControls & UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetControls()
```

[Разбор связанной реализации](symbols-0469.md#sym-468360)

<a id="sym-468428"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetInfo

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 63 · prototype

```
FString UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetInfo() const
```

[Разбор связанной реализации](symbols-0469.md#sym-468361)

<a id="sym-468429"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetPlayerPluginGUID

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 64 · prototype

```
FGuid UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetPlayerPluginGUID() const
```

[Разбор связанной реализации](symbols-0469.md#sym-468362)

<a id="sym-468430"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetStats

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 65 · prototype

```
FString UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetStats() const
```

[Разбор связанной реализации](symbols-0469.md#sym-468363)

<a id="sym-468431"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetView

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 66 · prototype

```
IMediaView & UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetView()
```

[Разбор связанной реализации](symbols-0469.md#sym-468364)

<a id="sym-468432"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::TickFetch

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 67 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::TickFetch(FTimespan DeltaTime,FTimespan Timecode)
```

[Разбор связанной реализации](symbols-0469.md#sym-468365)

<a id="sym-468433"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetAudioTrackFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 71 · prototype

```
bool UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetAudioTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaAudioTrackFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-0469.md#sym-468395)

Комментарий исходника

```
Begin IMediaTracks
```

<a id="sym-468434"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetNumTracks

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 72 · prototype

```
int32 UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetNumTracks(EMediaTrackType TrackType) const
```

[Разбор связанной реализации](symbols-0469.md#sym-468396)

<a id="sym-468435"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetNumTrackFormats

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 73 · prototype

```
int32 UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetNumTrackFormats(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0469.md#sym-468397)

<a id="sym-468436"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetSelectedTrack

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 74 · prototype

```
int32 UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetSelectedTrack(EMediaTrackType TrackType) const
```

[Разбор связанной реализации](symbols-0469.md#sym-468398)

<a id="sym-468437"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetTrackDisplayName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 75 · prototype

```
FText UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetTrackDisplayName(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0469.md#sym-468399)

<a id="sym-468438"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetTrackFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 76 · prototype

```
int32 UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0469.md#sym-468400)

<a id="sym-468439"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetTrackLanguage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 77 · prototype

```
FString UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetTrackLanguage(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0469.md#sym-468401)

<a id="sym-468440"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetTrackName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 78 · prototype

```
FString UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetTrackName(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0469.md#sym-468402)

<a id="sym-468441"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetVideoTrackFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 79 · prototype

```
bool UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetVideoTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-0469.md#sym-468403)

<a id="sym-468442"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::SelectTrack

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 80 · prototype

```
bool UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::SelectTrack(EMediaTrackType TrackType,int32 TrackIndex)
```

[Разбор связанной реализации](symbols-0469.md#sym-468404)

<a id="sym-468443"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::SetTrackFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 81 · prototype

```
bool UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::SetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex,int32 FormatIndex)
```

[Разбор связанной реализации](symbols-0469.md#sym-468405)

<a id="sym-468444"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::CanControl

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 85 · prototype

```
bool UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::CanControl(EMediaControl Control) const
```

[Разбор связанной реализации](symbols-0469.md#sym-468406)

Комментарий исходника

```
Begin IMediaControls
```

<a id="sym-468445"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetDuration

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 86 · prototype

```
FTimespan UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetDuration() const
```

[Разбор связанной реализации](symbols-0469.md#sym-468407)

<a id="sym-468446"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetRate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 87 · prototype

```
float UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetRate() const
```

[Разбор связанной реализации](symbols-0469.md#sym-468408)

<a id="sym-468447"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetState

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 88 · prototype

```
EMediaState UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetState() const
```

[Разбор связанной реализации](symbols-0469.md#sym-468409)

<a id="sym-468448"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetStatus

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 89 · prototype

```
EMediaStatus UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetStatus() const
```

[Разбор связанной реализации](symbols-0469.md#sym-468410)

<a id="sym-468449"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetSupportedRates

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 90 · prototype

```
TRangeSet<float> UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetSupportedRates(EMediaRateThinning Thinning) const
```

[Разбор связанной реализации](symbols-0469.md#sym-468411)

<a id="sym-468450"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetTime

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 91 · prototype

```
FTimespan UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::GetTime() const
```

[Разбор связанной реализации](symbols-0469.md#sym-468412)

<a id="sym-468451"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::IsLooping

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 92 · prototype

```
bool UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::IsLooping() const
```

[Разбор связанной реализации](symbols-0469.md#sym-468413)

<a id="sym-468452"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::Seek

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 93 · prototype

```
bool UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::Seek(const FTimespan & Time)
```

[Разбор связанной реализации](symbols-0469.md#sym-468414)

<a id="sym-468453"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::SetLooping

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 94 · prototype

```
bool UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::SetLooping(bool Looping)
```

[Разбор связанной реализации](symbols-0469.md#sym-468415)

<a id="sym-468454"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::SetRate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 95 · prototype

```
bool UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::SetRate(float Rate)
```

[Разбор связанной реализации](symbols-0469.md#sym-468416)

<a id="sym-468455"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnSessionStateUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 132 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnSessionStateUpdate(const EpicRtcSessionState StateUpdate)
```

[Разбор связанной реализации](symbols-0469.md#sym-468366)

Комментарий исходника

```
Begin IPixelStreaming2SessionObserver
```

<a id="sym-468456"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnSessionErrorUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 133 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnSessionErrorUpdate(const EpicRtcErrorCode ErrorUpdate)
```

[Разбор связанной реализации](symbols-0469.md#sym-468367)

<a id="sym-468457"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnSessionRoomsAvailableUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 134 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnSessionRoomsAvailableUpdate(EpicRtcStringArrayInterface * RoomsList)
```

[Разбор связанной реализации](symbols-0469.md#sym-468368)

<a id="sym-468458"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnRoomStateUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 138 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnRoomStateUpdate(const EpicRtcRoomState State)
```

[Разбор связанной реализации](symbols-0469.md#sym-468369)

Комментарий исходника

```
Begin IPixelStreaming2RoomObserver
```

<a id="sym-468459"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnRoomJoinedUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 139 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnRoomJoinedUpdate(EpicRtcParticipantInterface * Participant)
```

[Разбор связанной реализации](symbols-0469.md#sym-468370)

<a id="sym-468460"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnRoomLeftUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 140 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnRoomLeftUpdate(const EpicRtcStringView ParticipantId)
```

[Разбор связанной реализации](symbols-0469.md#sym-468371)

<a id="sym-468461"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnAudioTrackUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 141 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnAudioTrackUpdate(EpicRtcParticipantInterface * Participant,EpicRtcAudioTrackInterface * AudioTrack)
```

[Разбор связанной реализации](symbols-0469.md#sym-468372)

<a id="sym-468462"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoTrackUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 142 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoTrackUpdate(EpicRtcParticipantInterface * Participant,EpicRtcVideoTrackInterface * VideoTrack)
```

[Разбор связанной реализации](symbols-0469.md#sym-468373)

<a id="sym-468463"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnDataTrackUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 143 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnDataTrackUpdate(EpicRtcParticipantInterface * Participant,EpicRtcDataTrackInterface * DataTrack)
```

[Разбор связанной реализации](symbols-0469.md#sym-468374)

<a id="sym-468464"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnLocalSdpUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 144 · prototype

```
EpicRtcSdpInterface * UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnLocalSdpUpdate(EpicRtcParticipantInterface * Participant,EpicRtcSdpInterface * Sdp)
```

[Разбор связанной реализации](symbols-0469.md#sym-468375)

<a id="sym-468465"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnRemoteSdpUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 145 · prototype

```
EpicRtcSdpInterface * UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnRemoteSdpUpdate(EpicRtcParticipantInterface * Participant,EpicRtcSdpInterface * Sdp)
```

[Разбор связанной реализации](symbols-0469.md#sym-468376)

<a id="sym-468466"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnRoomErrorUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 146 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnRoomErrorUpdate(const EpicRtcErrorCode Error)
```

[Разбор связанной реализации](symbols-0469.md#sym-468377)

<a id="sym-468467"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnAudioTrackMuted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 150 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnAudioTrackMuted(EpicRtcAudioTrackInterface * AudioTrack,EpicRtcBool bIsMuted)
```

[Разбор связанной реализации](symbols-0469.md#sym-468378)

Комментарий исходника

```
Begin IPixelStreaming2AudioTrackObserver
```

<a id="sym-468468"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnAudioTrackFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 151 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnAudioTrackFrame(EpicRtcAudioTrackInterface * AudioTrack,const EpicRtcAudioFrame & Frame)
```

[Разбор связанной реализации](symbols-0469.md#sym-468379)

<a id="sym-468469"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnAudioTrackState

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 152 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnAudioTrackState(EpicRtcAudioTrackInterface * AudioTrack,const EpicRtcTrackState State)
```

[Разбор связанной реализации](symbols-0469.md#sym-468380)

<a id="sym-468470"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoTrackMuted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 156 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoTrackMuted(EpicRtcVideoTrackInterface * VideoTrack,EpicRtcBool bIsMuted)
```

[Разбор связанной реализации](symbols-0469.md#sym-468381)

Комментарий исходника

```
Begin IPixelStreaming2VideoTrackObserver
```

<a id="sym-468471"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoTrackFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 157 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoTrackFrame(EpicRtcVideoTrackInterface * VideoTrack,const EpicRtcVideoFrame & Frame)
```

[Разбор связанной реализации](symbols-0469.md#sym-468382)

<a id="sym-468472"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoTrackState

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 158 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoTrackState(EpicRtcVideoTrackInterface * VideoTrack,const EpicRtcTrackState State)
```

[Разбор связанной реализации](symbols-0469.md#sym-468383)

<a id="sym-468473"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoTrackEncodedFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 159 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoTrackEncodedFrame(EpicRtcStringView ParticipantId,EpicRtcVideoTrackInterface * VideoTrack,const EpicRtcEncodedVideoFrame & EncodedFrame)
```

[Разбор связанной реализации](symbols-0469.md#sym-468384)

<a id="sym-468474"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::Enabled

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 160 · prototype

```
EpicRtcBool UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::Enabled() const
```

[Разбор связанной реализации](symbols-0469.md#sym-468385)

<a id="sym-468475"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnDataTrackState

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 164 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnDataTrackState(EpicRtcDataTrackInterface * DataTrack,const EpicRtcTrackState State)
```

[Разбор связанной реализации](symbols-0469.md#sym-468386)

Комментарий исходника

```
Begin IPixelStreaming2DataTrackObserver
```

<a id="sym-468476"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnDataTrackMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 165 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnDataTrackMessage(EpicRtcDataTrackInterface * DataTrack,const EpicRtcDataFrame & DataFrame)
```

[Разбор связанной реализации](symbols-0469.md#sym-468387)

<a id="sym-468477"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnDataTrackError

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 166 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnDataTrackError(EpicRtcDataTrackInterface * DataTrack,const EpicRtcErrorCode Error)
```

[Разбор связанной реализации](symbols-0469.md#sym-468388)

<a id="sym-468478"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::ConsumeFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 170 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::ConsumeFrame(FTextureRHIRef Frame)
```

[Разбор связанной реализации](symbols-0469.md#sym-468389)

Комментарий исходника

```
Begin IPixelStreaming2VideoConsumer
```

<a id="sym-468479"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoConsumerAdded

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 171 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoConsumerAdded()
```

[Разбор связанной реализации](symbols-0469.md#sym-468390)

<a id="sym-468480"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoConsumerRemoved

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 172 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnVideoConsumerRemoved()
```

[Разбор связанной реализации](symbols-0469.md#sym-468391)

<a id="sym-468481"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::ConsumeRawPCM

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 176 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::ConsumeRawPCM(const int16_t * AudioData,int SampleRate,size_t NumChannels,size_t NumFrames)
```

[Разбор связанной реализации](symbols-0469.md#sym-468392)

Комментарий исходника

```
Begin IPixelStreaming2AudioConsumer
```

<a id="sym-468482"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnAudioConsumerAdded

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 177 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnAudioConsumerAdded()
```

[Разбор связанной реализации](symbols-0469.md#sym-468393)

<a id="sym-468483"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnAudioConsumerRemoved

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 178 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnAudioConsumerRemoved()
```

[Разбор связанной реализации](symbols-0469.md#sym-468394)

<a id="sym-468484"></a>

## UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnStatsReady

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/PixelStreaming2RTCPlayer.h, строка 181 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2RTCStreamPlayer::OnStatsReady(const FString & PeerId,const EpicRtcConnectionStats & ConnectionStats)
```

[Разбор связанной реализации](symbols-0469.md#sym-468417)

<a id="sym-468485"></a>

## UE::PixelStreaming2::FRTCInputHandler::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 24 · function

```
TSharedPtr<FRTCInputHandler> UE::PixelStreaming2::FRTCInputHandler::Create()
```

AST · строки 24–27

```
26 Возвращает MakeShareable<FRTCInputHandler>(new FRTCInputHandler())
```

<a id="sym-468486"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 29 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler()
```

AST · строки 29–186

```
32 Записывает в ToStreamerProtocol значение UE::PixelStreaming2Input::GetDefaultToStreamerProtocol()
33 Записывает в FromStreamerProtocol значение UE::PixelStreaming2Input::GetDefaultFromStreamerProtocol()
35 Вызывает RegisterMessageHandler("TouchStart", [this](FString SourceId, FMemoryReader Ar) { HandleOnTouchStarted(Ar); })
36 Вызывает RegisterMessageHandler("TouchMove", [this](FString SourceId, FMemoryReader Ar) { HandleOnTouchMoved(Ar); })
37 Вызывает RegisterMessageHandler("TouchEnd", [this](FString SourceId, FMemoryReader Ar) { HandleOnTouchEnded(Ar); })
39 Вызывает RegisterMessageHandler("KeyPress", [this](FString SourceId, FMemoryReader Ar) { HandleOnKeyChar(Ar); })
40 Вызывает RegisterMessageHandler("KeyUp", [this](FString SourceId, FMemoryReader Ar) { HandleOnKeyUp(Ar); })
41 Вызывает RegisterMessageHandler("KeyDown", [this](FString SourceId, FMemoryReader Ar) { HandleOnKeyDown(Ar); })
43 Вызывает RegisterMessageHandler("MouseEnter", [this](FString SourceId, FMemoryReader Ar) { HandleOnMouseEnter(Ar); })
44 Вызывает RegisterMessageHandler("MouseLeave", [this](FString SourceId, FMemoryReader Ar) { HandleOnMouseLeave(Ar); })
45 Вызывает RegisterMessageHandler("MouseUp", [this](FString SourceId, FMemoryReader Ar) { HandleOnMouseUp(Ar); })
46 Вызывает RegisterMessageHandler("MouseDown", [this](FString SourceId, FMemoryReader Ar) { HandleOnMouseDown(Ar); })
47 Вызывает RegisterMessageHandler("MouseMove", [this](FString SourceId, FMemoryReader Ar) { HandleOnMouseMove(Ar); })
48 Вызывает RegisterMessageHandler("MouseWheel", [this](FString SourceId, FMemoryReader Ar) { HandleOnMouseWheel(Ar); })
49 Вызывает RegisterMessageHandler("MouseDouble", [this](FString SourceId, FMemoryReader Ar) { HandleOnMouseDoubleClick(Ar); })
51 Вызывает RegisterMessageHandler("GamepadConnected", [this](FString SourceId, FMemoryReader Ar) { HandleOnControllerConnected(Ar); })
52 Вызывает RegisterMessageHandler("GamepadAnalog", [this](FString SourceId, FMemoryReader Ar) { HandleOnControllerAnalog(Ar); })
53 Вызывает RegisterMessageHandler("GamepadButtonPressed", [this](FString SourceId, FMemoryReader Ar) { HandleOnControllerButtonPressed(Ar); })
54 Вызывает RegisterMessageHandler("GamepadButtonReleased", [this](FString SourceId, FMemoryReader Ar) { HandleOnControllerButtonReleased(Ar); })
55 Вызывает RegisterMessageHandler("GamepadDisconnected", [this](FString SourceId, FMemoryReader Ar) { HandleOnControllerDisconnected(Ar); })
57 Вызывает RegisterMessageHandler("XREyeViews", [this](FString SourceId, FMemoryReader Ar) { HandleOnXREyeViews(Ar); })
58 Вызывает RegisterMessageHandler("XRHMDTransform", [this](FString SourceId, FMemoryReader Ar) { HandleOnXRHMDTransform(Ar); })
59 Вызывает RegisterMessageHandler("XRControllerTransform", [this](FString SourceId, FMemoryReader Ar) { HandleOnXRControllerTransform(Ar); })
60 Вызывает RegisterMessageHandler("XRButtonPressed", [this](FString SourceId, FMemoryReader Ar) { HandleOnXRButtonPressed(Ar); })
61 Вызывает RegisterMessageHandler("XRButtonTouched", [this](FString SourceId, FMemoryReader Ar) { HandleOnXRButtonTouched(Ar); })
62 Вызывает RegisterMessageHandler("XRButtonTouchReleased", [this](FString SourceId, FMemoryReader Ar) { HandleOnXRButtonTouchReleased(Ar); })
63 Вызывает RegisterMessageHandler("XRButtonReleased", [this](FString SourceId, FMemoryReader Ar) { HandleOnXRButtonReleased(Ar); })
64 Вызывает RegisterMessageHandler("XRAnalog", [this](FString SourceId, FMemoryReader Ar) { HandleOnXRAnalog(Ar); })
65 Вызывает RegisterMessageHandler("XRSystem", [this](FString SourceId, FMemoryReader Ar) { HandleOnXRSystem(Ar); })
67 Вызывает RegisterMessageHandler("Command", [this](FString SourceId, FMemoryReader Ar) { HandleOnCommand(SourceId, Ar); })
68 Вызывает RegisterMessageHandler("UIInteraction", [this](FString SourceId, FMemoryReader Ar) { HandleUIInteraction(Ar); })
69 Вызывает RegisterMessageHandler("TextboxEntry", [this](FString SourceId, FMemoryReader Ar) { HandleOnTextboxEntry(Ar); })
72 Вызывает RegisterMessageHandler("RequestQualityControl", [this](FString SourceId, FMemoryReader Ar) { /* Do nothing */ })
78 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::HTCVive, EControllerHand::Left, 0, EPixelStreaming2InputAction::Click), EKeys::Vive_Left_Trigger_Click)
79 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::HTCVive, EControllerHand::Left, 0, EPixelStreaming2InputAction::Axis), EKeys::Vive_Left_Trigger_Axis)
80 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::HTCVive, EControllerHand::Left, 1, EPixelStreaming2InputAction::Click), EKeys::Vive_Left_Grip_Click)
81 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::HTCVive, EControllerHand::Left, 2, EPixelStreaming2InputAction::Click), EKeys::Vive_Left_Trackpad_Click)
82 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::HTCVive, EControllerHand::Left, 2, EPixelStreaming2InputAction::Touch), EKeys::Vive_Left_Trackpad_Touch)
84 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::HTCVive, EControllerHand::Left, 0, EPixelStreaming2InputAction::X), EKeys::Vive_Left_Trackpad_X)
85 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::HTCVive, EControllerHand::Left, 1, EPixelStreaming2InputAction::Y), EKeys::Vive_Left_Trackpad_Y)
88 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::HTCVive, EControllerHand::Right, 0, EPixelStreaming2InputAction::Click), EKeys::Vive_Right_Trigger_Click)
89 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::HTCVive, EControllerHand::Right, 0, EPixelStreaming2InputAction::Axis), EKeys::Vive_Right_Trigger_Axis)
90 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::HTCVive, EControllerHand::Right, 1, EPixelStreaming2InputAction::Click), EKeys::Vive_Right_Grip_Click)
91 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::HTCVive, EControllerHand::Right, 2, EPixelStreaming2InputAction::Click), EKeys::Vive_Right_Trackpad_Click)
92 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::HTCVive, EControllerHand::Right, 2, EPixelStreaming2InputAction::Touch), EKeys::Vive_Right_Trackpad_Touch)
94 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::HTCVive, EControllerHand::Right, 0, EPixelStreaming2InputAction::X), EKeys::Vive_Right_Trackpad_X)
95 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::HTCVive, EControllerHand::Right, 1, EPixelStreaming2InputAction::Y), EKeys::Vive_Right_Trackpad_Y)
99 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Left, 0, EPixelStreaming2InputAction::Click), EKeys::OculusTouch_Left_Trigger_Click)
100 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Left, 0, EPixelStreaming2InputAction::Axis), EKeys::OculusTouch_Left_Trigger_Axis)
101 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Left, 0, EPixelStreaming2InputAction::Touch), EKeys::OculusTouch_Left_Trigger_Touch)
102 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Left, 1, EPixelStreaming2InputAction::Click), EKeys::OculusTouch_Left_Grip_Click)
103 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Left, 1, EPixelStreaming2InputAction::Axis), EKeys::OculusTouch_Left_Grip_Axis)
106 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Left, 3, EPixelStreaming2InputAction::Click), EKeys::OculusTouch_Left_Thumbstick_Click)
107 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Left, 3, EPixelStreaming2InputAction::Touch), EKeys::OculusTouch_Left_Thumbstick_Touch)
108 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Left, 4, EPixelStreaming2InputAction::Click), EKeys::OculusTouch_Left_X_Click)
109 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Left, 4, EPixelStreaming2InputAction::Touch), EKeys::OculusTouch_Left_X_Touch)
110 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Left, 5, EPixelStreaming2InputAction::Click), EKeys::OculusTouch_Left_Y_Click)
111 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Left, 5, EPixelStreaming2InputAction::Touch), EKeys::OculusTouch_Left_Y_Touch)
116 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Left, 2, EPixelStreaming2InputAction::X), EKeys::OculusTouch_Left_Thumbstick_X)
117 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Left, 3, EPixelStreaming2InputAction::Y), EKeys::OculusTouch_Left_Thumbstick_Y)
121 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Right, 0, EPixelStreaming2InputAction::Click), EKeys::OculusTouch_Right_Trigger_Click)
122 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Right, 0, EPixelStreaming2InputAction::Axis), EKeys::OculusTouch_Right_Trigger_Axis)
123 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Right, 0, EPixelStreaming2InputAction::Touch), EKeys::OculusTouch_Right_Trigger_Touch)
124 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Right, 1, EPixelStreaming2InputAction::Click), EKeys::OculusTouch_Right_Grip_Click)
125 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Right, 1, EPixelStreaming2InputAction::Axis), EKeys::OculusTouch_Right_Grip_Axis)
128 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Right, 3, EPixelStreaming2InputAction::Click), EKeys::OculusTouch_Right_Thumbstick_Click)
129 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Right, 3, EPixelStreaming2InputAction::Touch), EKeys::OculusTouch_Right_Thumbstick_Touch)
130 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Right, 4, EPixelStreaming2InputAction::Click), EKeys::OculusTouch_Right_A_Click)
131 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Right, 4, EPixelStreaming2InputAction::Touch), EKeys::OculusTouch_Right_A_Touch)
132 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Right, 5, EPixelStreaming2InputAction::Click), EKeys::OculusTouch_Right_B_Click)
133 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Right, 5, EPixelStreaming2InputAction::Touch), EKeys::OculusTouch_Right_B_Touch)
138 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Right, 2, EPixelStreaming2InputAction::X), EKeys::OculusTouch_Right_Thumbstick_X)
139 Вызывает XRInputToFKey.Add(MakeTuple(EPixelStreaming2XRSystem::Quest, EControllerHand::Right, 3, EPixelStreaming2InputAction::Y), EKeys::OculusTouch_Right_Thumbstick_Y)
142 Вызывает GamepadInputToFKey.Add(MakeTuple(1, EPixelStreaming2InputAction::Axis), EKeys::Gamepad_LeftX)
143 Вызывает GamepadInputToFKey.Add(MakeTuple(2, EPixelStreaming2InputAction::Axis), EKeys::Gamepad_LeftY)
144 Вызывает GamepadInputToFKey.Add(MakeTuple(3, EPixelStreaming2InputAction::Axis), EKeys::Gamepad_RightX)
145 Вызывает GamepadInputToFKey.Add(MakeTuple(4, EPixelStreaming2InputAction::Axis), EKeys::Gamepad_RightY)
146 Вызывает GamepadInputToFKey.Add(MakeTuple(5, EPixelStreaming2InputAction::Axis), EKeys::Gamepad_LeftTriggerAxis)
147 Вызывает GamepadInputToFKey.Add(MakeTuple(6, EPixelStreaming2InputAction::Axis), EKeys::Gamepad_RightTriggerAxis)
149 Вызывает GamepadInputToFKey.Add(MakeTuple(0, EPixelStreaming2InputAction::Click), EKeys::Gamepad_FaceButton_Bottom)
150 Вызывает GamepadInputToFKey.Add(MakeTuple(1, EPixelStreaming2InputAction::Click), EKeys::Gamepad_FaceButton_Right)
151 Вызывает GamepadInputToFKey.Add(MakeTuple(2, EPixelStreaming2InputAction::Click), EKeys::Gamepad_FaceButton_Left)
152 Вызывает GamepadInputToFKey.Add(MakeTuple(3, EPixelStreaming2InputAction::Click), EKeys::Gamepad_FaceButton_Top)
153 Вызывает GamepadInputToFKey.Add(MakeTuple(4, EPixelStreaming2InputAction::Click), EKeys::Gamepad_LeftShoulder)
154 Вызывает GamepadInputToFKey.Add(MakeTuple(5, EPixelStreaming2InputAction::Click), EKeys::Gamepad_RightShoulder)
155 Вызывает GamepadInputToFKey.Add(MakeTuple(6, EPixelStreaming2InputAction::Click), EKeys::Gamepad_LeftTrigger)
156 Вызывает GamepadInputToFKey.Add(MakeTuple(7, EPixelStreaming2InputAction::Click), EKeys::Gamepad_RightTrigger)
157 Вызывает GamepadInputToFKey.Add(MakeTuple(8, EPixelStreaming2InputAction::Click), EKeys::Gamepad_Special_Left)
158 Вызывает GamepadInputToFKey.Add(MakeTuple(9, EPixelStreaming2InputAction::Click), EKeys::Gamepad_Special_Right)
159 Вызывает GamepadInputToFKey.Add(MakeTuple(10, EPixelStreaming2InputAction::Click), EKeys::Gamepad_LeftThumbstick)
160 Вызывает GamepadInputToFKey.Add(MakeTuple(11, EPixelStreaming2InputAction::Click), EKeys::Gamepad_RightThumbstick)
161 Вызывает GamepadInputToFKey.Add(MakeTuple(12, EPixelStreaming2InputAction::Click), EKeys::Gamepad_DPad_Up)
162 Вызывает GamepadInputToFKey.Add(MakeTuple(13, EPixelStreaming2InputAction::Click), EKeys::Gamepad_DPad_Down)
163 Вызывает GamepadInputToFKey.Add(MakeTuple(14, EPixelStreaming2InputAction::Click), EKeys::Gamepad_DPad_Left)
164 Вызывает GamepadInputToFKey.Add(MakeTuple(15, EPixelStreaming2InputAction::Click), EKeys::Gamepad_DPad_Right)
166 Вызывает PopulateDefaultCommandHandlers()
169 Если (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine); GameEngine != nullptr)
171   Записывает в TargetWindow значение GameEngine->GameViewport ? GameEngine->GameViewport->GetWindow() : nullptr
172   Если (!TargetWindow.IsValid())
174     Записывает в TargetWindow значение GameEngine->GameViewportWindow
177   Если (!TargetWindow.IsValid())
179     Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Cannot set target window - target window is not valid.")
182 Иначе
184   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Cannot set target window - GEngine is not valid.")
```

<a id="sym-468487"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 35 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0102(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 35–35

```
35 Захват лямбды — [this]
35 Вызывает HandleOnTouchStarted(Ar)
```

<a id="sym-468488"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 36 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0202(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — [this]
36 Вызывает HandleOnTouchMoved(Ar)
```

<a id="sym-468489"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 37 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0302(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — [this]
37 Вызывает HandleOnTouchEnded(Ar)
```

<a id="sym-468490"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 39 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0402(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — [this]
39 Вызывает HandleOnKeyChar(Ar)
```

<a id="sym-468491"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 40 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0502(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — [this]
40 Вызывает HandleOnKeyUp(Ar)
```

<a id="sym-468492"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0602

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 41 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0602(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — [this]
41 Вызывает HandleOnKeyDown(Ar)
```

<a id="sym-468493"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0702

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 43 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0702(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — [this]
43 Вызывает HandleOnMouseEnter(Ar)
```

<a id="sym-468494"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0802

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 44 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0802(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — [this]
44 Вызывает HandleOnMouseLeave(Ar)
```

<a id="sym-468495"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0902

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 45 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0902(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — [this]
45 Вызывает HandleOnMouseUp(Ar)
```

<a id="sym-468496"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0a02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 46 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0a02(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — [this]
46 Вызывает HandleOnMouseDown(Ar)
```

<a id="sym-468497"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0b02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 47 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0b02(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — [this]
47 Вызывает HandleOnMouseMove(Ar)
```

<a id="sym-468498"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0c02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 48 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0c02(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — [this]
48 Вызывает HandleOnMouseWheel(Ar)
```

<a id="sym-468499"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0d02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 49 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0d02(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 49–49

```
49 Захват лямбды — [this]
49 Вызывает HandleOnMouseDoubleClick(Ar)
```

<a id="sym-468500"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0e02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 51 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0e02(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — [this]
51 Вызывает HandleOnControllerConnected(Ar)
```

<a id="sym-468501"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0f02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 52 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa0f02(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 52–52

```
52 Захват лямбды — [this]
52 Вызывает HandleOnControllerAnalog(Ar)
```

<a id="sym-468502"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1002

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 53 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1002(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — [this]
53 Вызывает HandleOnControllerButtonPressed(Ar)
```

<a id="sym-468503"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 54 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1102(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — [this]
54 Вызывает HandleOnControllerButtonReleased(Ar)
```

<a id="sym-468504"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 55 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1202(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — [this]
55 Вызывает HandleOnControllerDisconnected(Ar)
```

<a id="sym-468505"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 57 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1302(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — [this]
57 Вызывает HandleOnXREyeViews(Ar)
```

<a id="sym-468506"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 58 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1402(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — [this]
58 Вызывает HandleOnXRHMDTransform(Ar)
```

<a id="sym-468507"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 59 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1502(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — [this]
59 Вызывает HandleOnXRControllerTransform(Ar)
```

<a id="sym-468508"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1602

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 60 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1602(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [this]
60 Вызывает HandleOnXRButtonPressed(Ar)
```

<a id="sym-468509"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1702

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 61 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1702(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [this]
61 Вызывает HandleOnXRButtonTouched(Ar)
```

<a id="sym-468510"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1802

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 62 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1802(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — [this]
62 Вызывает HandleOnXRButtonTouchReleased(Ar)
```

<a id="sym-468511"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1902

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 63 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1902(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — [this]
63 Вызывает HandleOnXRButtonReleased(Ar)
```

<a id="sym-468512"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1a02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 64 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1a02(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 64–64

```
64 Захват лямбды — [this]
64 Вызывает HandleOnXRAnalog(Ar)
```

<a id="sym-468513"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1b02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 65 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1b02(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — [this]
65 Вызывает HandleOnXRSystem(Ar)
```

<a id="sym-468514"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1c02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 67 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1c02(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [this]
67 Вызывает HandleOnCommand(SourceId, Ar)
```

<a id="sym-468515"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1d02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 68 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1d02(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — [this]
68 Вызывает HandleUIInteraction(Ar)
```

<a id="sym-468516"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1e02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 69 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1e02(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 69–69

```
69 Захват лямбды — [this]
69 Вызывает HandleOnTextboxEntry(Ar)
```

<a id="sym-468517"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1f02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 72 · function

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler::__anonf6ef70fa1f02(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 72–72

```
72 Захват лямбды — [this]
72 Пустое тело функции.
```

<a id="sym-468518"></a>

## UE::PixelStreaming2::FRTCInputHandler::~FRTCInputHandler

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 188 · function

```
UE::PixelStreaming2::FRTCInputHandler::~FRTCInputHandler()
```

AST · строки 188–190

```
189 Пустое тело функции.
```

<a id="sym-468519"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnKeyChar

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 192 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnKeyChar(FMemoryReader Ar)
```

AST · строки 192–196

```
194 Объявляет — TPayload<TCHAR> Payload(Ar);
195 Вызывает OnKeyChar(Payload.Get<0>())
```

<a id="sym-468520"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnKeyDown

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 198 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnKeyDown(FMemoryReader Ar)
```

AST · строки 198–208

```
200 Объявляет — TPayload<uint8, uint8> Payload(Ar);
202 Объявляет — bool bIsRepeat = Payload.Get<1>() != 0;
203 Объявляет — const FKey* AgnosticKey = UE::PixelStreaming2Input::JavaScriptKeyCodeToFKey[Payload.Get<0>()];
204 Если (FilterKey(*AgnosticKey))
206   Вызывает OnKeyDown(*AgnosticKey, bIsRepeat)
```

<a id="sym-468521"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnKeyUp

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 210 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnKeyUp(FMemoryReader Ar)
```

AST · строки 210–218

```
212 Объявляет — TPayload<uint8> Payload(Ar);
213 Объявляет — const FKey* AgnosticKey = UE::PixelStreaming2Input::JavaScriptKeyCodeToFKey[Payload.Get<0>()];
214 Если (FilterKey(*AgnosticKey))
216   Вызывает OnKeyUp(*AgnosticKey)
```

<a id="sym-468522"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseEnter

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 220 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseEnter(FMemoryReader Ar)
```

Передаёт управление OnMouseEnter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает OnMouseEnter()
```

<a id="sym-468523"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseLeave

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 225 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseLeave(FMemoryReader Ar)
```

Передаёт управление OnMouseLeave без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает OnMouseLeave()
```

<a id="sym-468524"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseDown

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 230 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseDown(FMemoryReader Ar)
```

AST · строки 230–239

```
232 Объявляет — TPayload<uint8, uint16, uint16> Payload(Ar);
234 Объявляет — EMouseButtons::Type Button = static_cast<EMouseButtons::Type>(Payload.Get<0>());
236 Объявляет — FIntPoint ScreenLocation = ConvertFromNormalizedScreenLocation(FVector2D(Payload.Get<1>() / uint16_MAX, Payload.Get<2>() / uint16_MAX));
238 Вызывает OnMouseDown(Button, ScreenLocation)
```

<a id="sym-468525"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseUp

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 241 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseUp(FMemoryReader Ar)
```

AST · строки 241–247

```
243 Объявляет — TPayload<uint8, uint16, uint16> Payload(Ar);
245 Объявляет — EMouseButtons::Type Button = static_cast<EMouseButtons::Type>(Payload.Get<0>());
246 Вызывает OnMouseUp(Button)
```

<a id="sym-468526"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseMove

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 249 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseMove(FMemoryReader Ar)
```

AST · строки 249–259

```
251 Объявляет — TPayload<uint16, uint16, int16, int16> Payload(Ar);
254 Объявляет — FIntPoint ScreenLocation = ConvertFromNormalizedScreenLocation(FVector2D(Payload.Get<0>() / uint16_MAX, Payload.Get<1>() / uint16_MAX));
256 Объявляет — FIntPoint Delta = ConvertFromNormalizedScreenLocation(FVector2D(Payload.Get<2>() / int16_MAX, Payload.Get<3>() / int16_MAX), false);
258 Вызывает OnMouseMove(ScreenLocation, Delta)
```

<a id="sym-468527"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseWheel

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 261 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseWheel(FMemoryReader Ar)
```

AST · строки 261–269

```
263 Объявляет — TPayload<int16, uint16, uint16> Payload(Ar);
265 Объявляет — FIntPoint ScreenLocation = ConvertFromNormalizedScreenLocation(FVector2D(Payload.Get<1>() / uint16_MAX, Payload.Get<2>() / uint16_MAX));
266 Объявляет — const float SpinFactor = 1 / 120.0f;
268 Вызывает OnMouseWheel(ScreenLocation, Payload.Get<0>() * SpinFactor)
```

<a id="sym-468528"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseDoubleClick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 271 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseDoubleClick(FMemoryReader Ar)
```

AST · строки 271–280

```
273 Объявляет — TPayload<uint8, uint16, uint16> Payload(Ar);
274 Объявляет — EMouseButtons::Type Button = static_cast<EMouseButtons::Type>(Payload.Get<0>());
277 Объявляет — FIntPoint ScreenLocation = ConvertFromNormalizedScreenLocation(FVector2D(Payload.Get<1>() / uint16_MAX, Payload.Get<2>() / uint16_MAX));
279 Вызывает OnMouseDoubleClick(Button, ScreenLocation)
```

<a id="sym-468529"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnTouchStarted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 282 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnTouchStarted(FMemoryReader Ar)
```

AST · строки 282–302

```
284 Объявляет — TPayload<uint8> Payload(Ar);
286 Объявляет — uint8 NumTouches = Payload.Get<0>();
287 Цикл — for (uint8 TouchIdx = 0; TouchIdx < NumTouches; TouchIdx++)
290   Объявляет — TPayload<uint16, uint16, uint8, uint8, uint8> Touch(Ar);
292   Если (Touch.Get<4>() != 0)
295     Объявляет — FIntPoint TouchLocation = ConvertFromNormalizedScreenLocation(FVector2D(Touch.Get<0>() / uint16_MAX, Touch.Get<1>() / uint16_MAX));
296     Объявляет — const int32 TouchIndex = Touch.Get<2>();
297     Объявляет — const float TouchForce = Touch.Get<3>() / 255.0f;
299     Вызывает OnTouchStarted(TouchLocation, TouchIndex, TouchForce)
```

<a id="sym-468530"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnTouchMoved

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 304 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnTouchMoved(FMemoryReader Ar)
```

AST · строки 304–324

```
306 Объявляет — TPayload<uint8> Payload(Ar);
308 Объявляет — uint8 NumTouches = Payload.Get<0>();
309 Цикл — for (uint8 TouchIdx = 0; TouchIdx < NumTouches; TouchIdx++)
312   Объявляет — TPayload<uint16, uint16, uint8, uint8, uint8> Touch(Ar);
314   Если (Touch.Get<4>() != 0)
317     Объявляет — FIntPoint TouchLocation = ConvertFromNormalizedScreenLocation(FVector2D(Touch.Get<0>() / uint16_MAX, Touch.Get<1>() / uint16_MAX));
318     Объявляет — const int32 TouchIndex = Touch.Get<2>();
319     Объявляет — const float TouchForce = Touch.Get<3>() / 255.0f;
321     Вызывает OnTouchMoved(TouchLocation, TouchIndex, TouchForce)
```

<a id="sym-468531"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnTouchEnded

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 326 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnTouchEnded(FMemoryReader Ar)
```

AST · строки 326–346

```
328 Объявляет — TPayload<uint8> Payload(Ar);
330 Объявляет — uint8 NumTouches = Payload.Get<0>();
331 Цикл — for (uint8 TouchIdx = 0; TouchIdx < NumTouches; TouchIdx++)
334   Объявляет — TPayload<uint16, uint16, uint8, uint8, uint8> Touch(Ar);
340   Объявляет — FIntPoint TouchLocation = ConvertFromNormalizedScreenLocation(FVector2D(Touch.Get<0>() / uint16_MAX, Touch.Get<1>() / uint16_MAX));
341   Объявляет — const int32 TouchIndex = Touch.Get<2>();
343   Вызывает OnTouchEnded(TouchLocation, TouchIndex)
```

<a id="sym-468532"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnControllerConnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 348 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnControllerConnected(FMemoryReader Ar)
```

Передаёт управление OnControllerConnected без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 348–351

```
350 Вызывает OnControllerConnected()
```

<a id="sym-468533"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnControllerAnalog

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 353 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnControllerAnalog(FMemoryReader Ar)
```

AST · строки 353–368

```
355 Объявляет — TPayload<uint8, uint8, double> Payload(Ar);
357 Объявляет — uint8 ControllerIndex = Payload.Get<0>();
358 Объявляет — uint8 KeyId = Payload.Get<1>();
359 Объявляет — double AxisValue = Payload.Get<2>();
361 Объявляет — FKey* KeyPtr = GamepadInputToFKey.Find(MakeTuple(KeyId, EPixelStreaming2InputAction::Axis));
362 Если (!KeyPtr)
364   Завершает вызов без значения
367 Вызывает OnControllerAnalog(ControllerIndex, *KeyPtr, AxisValue)
```

<a id="sym-468534"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnControllerButtonPressed

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 370 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnControllerButtonPressed(FMemoryReader Ar)
```

AST · строки 370–385

```
372 Объявляет — TPayload<uint8, uint8, uint8> Payload(Ar);
374 Объявляет — uint8 ControllerIndex = Payload.Get<0>();
375 Объявляет — uint8 KeyId = Payload.Get<1>();
376 Объявляет — bool bIsRepeat = Payload.Get<2>() != 0;
378 Объявляет — FKey* KeyPtr = GamepadInputToFKey.Find(MakeTuple(KeyId, EPixelStreaming2InputAction::Click));
379 Если (KeyPtr == nullptr)
381   Завершает вызов без значения
384 Вызывает OnControllerButtonPressed(ControllerIndex, *KeyPtr, bIsRepeat)
```

<a id="sym-468535"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnControllerButtonReleased

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 387 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnControllerButtonReleased(FMemoryReader Ar)
```

AST · строки 387–401

```
389 Объявляет — TPayload<uint8, uint8> Payload(Ar);
391 Объявляет — uint8 ControllerIndex = Payload.Get<0>();
392 Объявляет — uint8 KeyId = Payload.Get<1>();
394 Объявляет — FKey* KeyPtr = GamepadInputToFKey.Find(MakeTuple(KeyId, EPixelStreaming2InputAction::Click));
395 Если (KeyPtr == nullptr)
397   Завершает вызов без значения
400 Вызывает OnControllerButtonReleased(ControllerIndex, *KeyPtr)
```

<a id="sym-468536"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnControllerDisconnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 403 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnControllerDisconnected(FMemoryReader Ar)
```

AST · строки 403–408

```
405 Объявляет — TPayload<uint8> Payload(Ar);
407 Вызывает OnControllerDisconnected(Payload.Get<0>())
```

<a id="sym-468537"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnXREyeViews

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 410 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnXREyeViews(FMemoryReader Ar)
```

AST · строки 410–425

```
413 Объявляет — FTransform LeftEyeTransform = WebXRMatrixToUETransform(ExtractWebXRMatrix(Ar));
415 Объявляет — FMatrix LeftEyeProjectionMatrix = ExtractWebXRMatrix(Ar);
417 Объявляет — FTransform RightEyeTransform = WebXRMatrixToUETransform(ExtractWebXRMatrix(Ar));
419 Объявляет — FMatrix RightEyeProjectionMatrix = ExtractWebXRMatrix(Ar);
422 Объявляет — FTransform HMDTransform = WebXRMatrixToUETransform(ExtractWebXRMatrix(Ar));
424 Вызывает OnXREyeViews(LeftEyeTransform, LeftEyeProjectionMatrix, RightEyeTransform, RightEyeProjectionMatrix, HMDTransform)
```

<a id="sym-468538"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnXRHMDTransform

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 427 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnXRHMDTransform(FMemoryReader Ar)
```

AST · строки 427–433

```
430 Объявляет — FTransform HMDTransform = WebXRMatrixToUETransform(ExtractWebXRMatrix(Ar));
432 Вызывает OnXRHMDTransform(HMDTransform)
```

<a id="sym-468539"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnXRControllerTransform

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 435 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnXRControllerTransform(FMemoryReader Ar)
```

AST · строки 435–445

```
438 Объявляет — FTransform ControllerTransform = WebXRMatrixToUETransform(ExtractWebXRMatrix(Ar));
441 Объявляет — EControllerHand Handedness = EControllerHand::Left;
442 Операция — Ar << Handedness
444 Вызывает OnXRControllerTransform(ControllerTransform, Handedness)
```

<a id="sym-468540"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnXRButtonTouched

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 447 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnXRButtonTouched(FMemoryReader Ar)
```

AST · строки 447–464

```
449 Объявляет — TPayload<uint8, uint8, uint8> Payload(Ar);
451 Объявляет — EControllerHand Handedness = static_cast<EControllerHand>(Payload.Get<0>());
452 Объявляет — uint8 ButtonIdx = Payload.Get<1>();
453 Объявляет — bool bIsRepeat = Payload.Get<2>() != 0;
455 Объявляет — EPixelStreaming2XRSystem System = IPixelStreaming2HMDModule::Get().GetActiveXRSystem();
457 Объявляет — FKey* KeyPtr = XRInputToFKey.Find(MakeTuple(System, Handedness, ButtonIdx, EPixelStreaming2InputAction::Touch));
458 Если (KeyPtr == nullptr)
460   Завершает вызов без значения
463 Вызывает OnXRButtonTouched(Handedness, *KeyPtr, bIsRepeat)
```

<a id="sym-468541"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnXRButtonTouchReleased

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 466 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnXRButtonTouchReleased(FMemoryReader Ar)
```

AST · строки 466–482

```
468 Объявляет — TPayload<uint8, uint8, uint8> Payload(Ar);
470 Объявляет — EControllerHand Handedness = static_cast<EControllerHand>(Payload.Get<0>());
471 Объявляет — uint8 ButtonIdx = Payload.Get<1>();
473 Объявляет — EPixelStreaming2XRSystem System = IPixelStreaming2HMDModule::Get().GetActiveXRSystem();
475 Объявляет — FKey* KeyPtr = XRInputToFKey.Find(MakeTuple(System, Handedness, ButtonIdx, EPixelStreaming2InputAction::Touch));
476 Если (KeyPtr == nullptr)
478   Завершает вызов без значения
481 Вызывает OnXRButtonTouchReleased(Handedness, *KeyPtr)
```

<a id="sym-468542"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnXRButtonPressed

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 484 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnXRButtonPressed(FMemoryReader Ar)
```

AST · строки 484–508

```
486 Объявляет — TPayload<uint8, uint8, uint8, double> Payload(Ar);
488 Объявляет — EControllerHand Handedness = static_cast<EControllerHand>(Payload.Get<0>());
489 Объявляет — uint8 ButtonIdx = Payload.Get<1>();
490 Объявляет — bool bIsRepeat = Payload.Get<2>() != 0;
491 Объявляет — double AnalogValue = Payload.Get<3>();
493 Объявляет — EPixelStreaming2XRSystem System = IPixelStreaming2HMDModule::Get().GetActiveXRSystem();
495 Объявляет — FKey* ButtonPtr = XRInputToFKey.Find(MakeTuple(System, Handedness, ButtonIdx, EPixelStreaming2InputAction::Click));
496 Если (ButtonPtr)
498   Вызывает OnXRButtonPressed(Handedness, *ButtonPtr, bIsRepeat)
502 Объявляет — FKey* AxisPtr = XRInputToFKey.Find(MakeTuple(System, Handedness, ButtonIdx, EPixelStreaming2InputAction::Axis));
504 Если (AxisPtr)
506   Вызывает OnXRAnalog(Handedness, *AxisPtr, AnalogValue)
```

<a id="sym-468543"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnXRButtonReleased

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 510 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnXRButtonReleased(FMemoryReader Ar)
```

AST · строки 510–533

```
512 Объявляет — TPayload<uint8, uint8, uint8> Payload(Ar);
514 Объявляет — EControllerHand Handedness = static_cast<EControllerHand>(Payload.Get<0>());
515 Объявляет — uint8 ButtonIdx = Payload.Get<1>();
517 Объявляет — EPixelStreaming2XRSystem System = IPixelStreaming2HMDModule::Get().GetActiveXRSystem();
520 Объявляет — FKey* AxisPtr = XRInputToFKey.Find(MakeTuple(System, Handedness, ButtonIdx, EPixelStreaming2InputAction::Axis));
522 Если (AxisPtr)
524   Вызывает OnXRAnalog(Handedness, *AxisPtr, 0.0f)
528 Объявляет — FKey* ButtonPtr = XRInputToFKey.Find(MakeTuple(System, Handedness, ButtonIdx, EPixelStreaming2InputAction::Click));
529 Если (ButtonPtr)
531   Вызывает OnXRButtonReleased(Handedness, *ButtonPtr)
```

<a id="sym-468544"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnXRAnalog

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 535 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnXRAnalog(FMemoryReader Ar)
```

AST · строки 535–553

```
537 Объявляет — TPayload<uint8, uint8, double> Payload(Ar);
539 Объявляет — EControllerHand Handedness = static_cast<EControllerHand>(Payload.Get<0>());
540 Объявляет — uint8 AxisIndex = Payload.Get<1>();
541 Объявляет — double AnalogValue = Payload.Get<2>();
543 Объявляет — EPixelStreaming2XRSystem System = IPixelStreaming2HMDModule::Get().GetActiveXRSystem();
544 Объявляет — EPixelStreaming2InputAction InputAction = static_cast<EPixelStreaming2InputAction>(AxisIndex % 2);
546 Объявляет — FKey* KeyPtr = XRInputToFKey.Find(MakeTuple(System, Handedness, AxisIndex, InputAction));
547 Если (KeyPtr == nullptr)
549   Завершает вызов без значения
552 Вызывает OnXRAnalog(Handedness, *KeyPtr, AnalogValue)
```

<a id="sym-468545"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnXRSystem

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 555 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnXRSystem(FMemoryReader Ar)
```

AST · строки 555–562

```
557 Объявляет — TPayload<uint8> Payload(Ar);
559 Объявляет — EPixelStreaming2XRSystem System = static_cast<EPixelStreaming2XRSystem>(Payload.Get<0>());
561 Вызывает OnXRSystem(System)
```

<a id="sym-468546"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnCommand

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 567 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnCommand(FString SourceId,FMemoryReader Ar)
```

AST · строки 567–606

```
569 Если (Ar.TotalSize() < 2)
571   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Warning, "FRTCInputHandler::HandleOnTextboxEntry: Malformed message. Expected to contain at least 2 bytes representing the descriptor length in characters")
572   Завершает вызов без значения
575 Объявляет — uint16 StringLength = 0;
576 Операция — Ar << StringLength
578 Если (Ar.TotalSize() < static_cast<int64>(2 + StringLength * sizeof(TCHAR)))
580   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Warning, "FRTCInputHandler::HandleOnTextboxEntry: Malformed message. Descriptor length of {0} characters exceeds remaining message size", StringLength)
581   Завершает вызов без значения
584 Объявляет — FString Descriptor;
585 Вызывает Descriptor.GetCharArray().SetNumUninitialized(StringLength + 1 /* +1 for null terminator */)
587 Вызывает Ar.Serialize(Descriptor.GetCharArray().GetData(), StringLength * sizeof(TCHAR))
589 Записывает в Descriptor.GetCharArray()[StringLength] значение TEXT('\0')
591 Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Verbose, "Command: {0}", Descriptor)
594 Перебор — for (auto& CommandHandlersPair : CommandHandlers)
596   Объявляет — FString CommandValue;
597   Объявляет — bool bSuccess = false;
598   Вызывает ExtractJsonFromDescriptor(Descriptor, CommandHandlersPair.Key, CommandValue, bSuccess)
599   Если (bSuccess)
602     Вызывает CommandHandlersPair.Value(SourceId, Descriptor, CommandValue)
603     Завершает вызов без значения
```

<a id="sym-468547"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleUIInteraction

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 611 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleUIInteraction(FMemoryReader Ar)
```

AST · строки 611–614

```
612 Пустое тело функции.
```

<a id="sym-468548"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnTextboxEntry

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 619 · function

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnTextboxEntry(FMemoryReader Ar)
```

AST · строки 619–681

```
621 Если (Ar.TotalSize() < 2)
623   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Warning, "FRTCInputHandler::HandleOnTextboxEntry: Malformed message. Expected to contain at least 2 bytes representing the descriptor length in characters")
624   Завершает вызов без значения
627 Объявляет — uint16 StringLength = 0;
628 Операция — Ar << StringLength
630 Если (Ar.TotalSize() < static_cast<int64>(2 + StringLength * sizeof(TCHAR)))
632   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Warning, "FRTCInputHandler::HandleOnTextboxEntry: Malformed message. Descriptor length of {0} characters exceeds remaining message size", StringLength)
633   Завершает вызов без значения
636 Объявляет — FString Text;
637 Вызывает Text.GetCharArray().SetNumUninitialized(StringLength + 1 /* +1 for null terminator */)
639 Вызывает Ar.Serialize(Text.GetCharArray().GetData(), StringLength * sizeof(TCHAR))
641 Записывает в Text.GetCharArray()[StringLength] значение TEXT('\0')
643 Вызывает FSlateApplication::Get().ForEachUser([this, Text](FSlateUser& User) { TSharedPtr<SWidget> FocusedWidget = User.GetFocusedWidget(); if (!FocusedWidget) { UE_LOGFMT(LogPixelStreaming2RTC, Verbose, "FRTCInputHandler::HandleOnTextboxEntry: Focused widget is invalid"); return; } bool bIsEditableTextType = FocusedWidget->GetType() == TEXT("SEditableText"); bool bIsMultiLineEditableTextType = FocusedWidget->GetType() == TEXT("SMultiLineEditableText"); bool bEditable = FocusedWidget && (bIsEditableTextType || bIsMultiLineEditableTextType); if (bEditable) { if (bIsEditableTextType) { SEditableText* TextBox = static_cast<SEditableText*>(FocusedWidget.Get()); TextBox->SetText(FText::FromString(Text)); } else if (bIsMultiLineEditableTextType) { SMultiLineEditableText* TextBox = static_cast<SMultiLineEditableText*>(FocusedWidget.Get()); TextBox->SetText(FText::FromString(Text)); } // We need to manually trigger an Enter key press so that the OnTextCommitted delegate gets fired const uint32* KeyPtr = nullptr; const uint32* CharacterPtr = nullptr; FInputKeyManager::Get().GetCodesFromKey(EKeys::Enter, KeyPtr, CharacterPtr); uint32 Key = KeyPtr ? *KeyPtr : 0; uint32 Character = CharacterPtr ? *CharacterPtr : 0; if (Key != 0 || Character != 0) { MessageHandler->OnKeyDown((int32)Key, (int32)Character, false); MessageHandler->OnKeyUp((int32)Key, (int32)Character, false); } } })
```

<a id="sym-468549"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnTextboxEntry::__anonf6ef70fa2002

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 643 · function

```
UE::PixelStreaming2::FRTCInputHandler::HandleOnTextboxEntry::__anonf6ef70fa2002(FSlateUser& User)
```

Лямбда AST · строки 643–680

```
643 Захват лямбды — [this, Text]
644 Объявляет — TSharedPtr<SWidget> FocusedWidget = User.GetFocusedWidget();
645 Если (!FocusedWidget)
647   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Verbose, "FRTCInputHandler::HandleOnTextboxEntry: Focused widget is invalid")
648   Завершает вызов без значения
651 Объявляет — bool bIsEditableTextType = FocusedWidget->GetType() == TEXT("SEditableText");
652 Объявляет — bool bIsMultiLineEditableTextType = FocusedWidget->GetType() == TEXT("SMultiLineEditableText");
653 Объявляет — bool bEditable = FocusedWidget && (bIsEditableTextType || bIsMultiLineEditableTextType);
655 Если (bEditable)
657   Если (bIsEditableTextType)
659     Объявляет — SEditableText* TextBox = static_cast<SEditableText*>(FocusedWidget.Get());
660     Вызывает TextBox->SetText(FText::FromString(Text))
662   Иначе
662     Если (bIsMultiLineEditableTextType)
664       Объявляет — SMultiLineEditableText* TextBox = static_cast<SMultiLineEditableText*>(FocusedWidget.Get());
665       Вызывает TextBox->SetText(FText::FromString(Text))
669   Объявляет — const uint32* KeyPtr = nullptr;
670   Объявляет — const uint32* CharacterPtr = nullptr;
671   Вызывает FInputKeyManager::Get().GetCodesFromKey(EKeys::Enter, KeyPtr, CharacterPtr)
672   Объявляет — uint32 Key = KeyPtr ? *KeyPtr : 0;
673   Объявляет — uint32 Character = CharacterPtr ? *CharacterPtr : 0;
674   Если (Key != 0 || Character != 0)
676     Вызывает MessageHandler->OnKeyDown((int32)Key, (int32)Character, false)
677     Вызывает MessageHandler->OnKeyUp((int32)Key, (int32)Character, false)
```

<a id="sym-468550"></a>

## UE::PixelStreaming2::FRTCInputHandler::PopulateDefaultCommandHandlers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 683 · function

```
void UE::PixelStreaming2::FRTCInputHandler::PopulateDefaultCommandHandlers()
```

AST · строки 683–719

```
686 Вызывает CommandHandlers.Add(TEXT("ConsoleCommand"), [this](FString SourceId, FString Descriptor, FString ConsoleCommand) { if (!UPixelStreaming2PluginSettings::CVarInputAllowConsoleCommands.GetValueOnAnyThread() || !IsElevated(SourceId)) { return; } GEngine->Exec(GEngine->GetWorld(), *ConsoleCommand); })
696 Вызывает CommandHandlers.Add(TEXT("Resolution.Width"), [this](FString SourceId, FString Descriptor, FString WidthString) { bool bSuccess = false; FString HeightString; ExtractJsonFromDescriptor(Descriptor, TEXT("Resolution.Height"), HeightString, bSuccess); if (bSuccess && IsElevated(SourceId)) { int Width = FCString::Atoi(*WidthString); int Height = FCString::Atoi(*HeightString); if (Width < 1 || Height < 1) { return; } FString ChangeResCommand = FString::Printf(TEXT("r.SetRes %dx%d"), Width, Height); GEngine->Exec(GEngine->GetWorld(), *ChangeResCommand); } })
715 Вызывает CommandHandlers.Add(TEXT("Stat.FPS"), [](FString SourceId, FString Descriptor, FString FPSCommand) { FString StatFPSCommand = FString::Printf(TEXT("stat fps")); GEngine->Exec(GEngine->GetWorld(), *StatFPSCommand); })
```

<a id="sym-468551"></a>

## UE::PixelStreaming2::FRTCInputHandler::PopulateDefaultCommandHandlers::__anonf6ef70fa2102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 686 · function

```
UE::PixelStreaming2::FRTCInputHandler::PopulateDefaultCommandHandlers::__anonf6ef70fa2102(FString SourceId, FString Descriptor, FString ConsoleCommand)
```

Лямбда AST · строки 686–693

```
686 Захват лямбды — [this]
687 Если (!UPixelStreaming2PluginSettings::CVarInputAllowConsoleCommands.GetValueOnAnyThread() || !IsElevated(SourceId))
690   Завершает вызов без значения
692 Вызывает GEngine->Exec(GEngine->GetWorld(), *ConsoleCommand)
```

<a id="sym-468552"></a>

## UE::PixelStreaming2::FRTCInputHandler::PopulateDefaultCommandHandlers::__anonf6ef70fa2202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 696 · function

```
UE::PixelStreaming2::FRTCInputHandler::PopulateDefaultCommandHandlers::__anonf6ef70fa2202(FString SourceId, FString Descriptor, FString WidthString)
```

Лямбда AST · строки 696–712

```
696 Захват лямбды — [this]
697 Объявляет — bool bSuccess = false;
698 Объявляет — FString HeightString;
699 Вызывает ExtractJsonFromDescriptor(Descriptor, TEXT("Resolution.Height"), HeightString, bSuccess)
700 Если (bSuccess && IsElevated(SourceId))
702   Объявляет — int Width = FCString::Atoi(*WidthString);
703   Объявляет — int Height = FCString::Atoi(*HeightString);
704   Если (Width < 1 || Height < 1)
706     Завершает вызов без значения
709   Объявляет — FString ChangeResCommand = FString::Printf(TEXT("r.SetRes %dx%d"), Width, Height);
710   Вызывает GEngine->Exec(GEngine->GetWorld(), *ChangeResCommand)
```

<a id="sym-468553"></a>

## UE::PixelStreaming2::FRTCInputHandler::PopulateDefaultCommandHandlers::__anonf6ef70fa2302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 715 · function

```
UE::PixelStreaming2::FRTCInputHandler::PopulateDefaultCommandHandlers::__anonf6ef70fa2302(FString SourceId, FString Descriptor, FString FPSCommand)
```

Лямбда AST · строки 715–718

```
715 Захват лямбды — []
716 Объявляет — FString StatFPSCommand = FString::Printf(TEXT("stat fps"));
717 Вызывает GEngine->Exec(GEngine->GetWorld(), *StatFPSCommand)
```

<a id="sym-468554"></a>

## UE::PixelStreaming2::FRTCInputHandler::ExtractWebXRMatrix

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 721 · function

```
FMatrix UE::PixelStreaming2::FRTCInputHandler::ExtractWebXRMatrix(FMemoryReader & Ar)
```

AST · строки 721–736

```
723 Объявляет — FMatrix OutMat;
724 Цикл — for (int32 Row = 0; Row < 4; ++Row)
727   Объявляет — float Col0 = 0.0f, Col1 = 0.0f, Col2 = 0.0f, Col3 = 0.0f;
728   Операция — Ar << Col0 << Col1 << Col2 << Col3
729   Записывает в OutMat.M[Row][0] значение Col0
730   Записывает в OutMat.M[Row][1] значение Col1
731   Записывает в OutMat.M[Row][2] значение Col2
732   Записывает в OutMat.M[Row][3] значение Col3
734 Вызывает OutMat.DiagnosticCheckNaN()
735 Возвращает OutMat
```

<a id="sym-468555"></a>

## UE::PixelStreaming2::FRTCInputHandler::WebXRMatrixToUETransform

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.cpp, строка 738 · function

```
FTransform UE::PixelStreaming2::FRTCInputHandler::WebXRMatrixToUETransform(FMatrix Mat)
```

AST · строки 738–762

```
741 Объявляет — FMatrix UEMatrix = FMatrix( FPlane(Mat.M[0][0], Mat.M[1][0], Mat.M[2][0], Mat.M[3][0]), FPlane(Mat.M[0][1], Mat.M[1][1], Mat.M[2][1], Mat.M[3][1]), FPlane(Mat.M[0][2], Mat.M[1][2], Mat.M[2][2], Mat.M[3][2]), FPlane(Mat.M[0][3], Mat.M[1][3], Mat.M[2][3], Mat.M[3][3]));
748 Объявляет — FVector ScaleVectorRaw = UEMatrix.GetScaleVector();
750 Объявляет — FVector ScaleVector = FVector(ScaleVectorRaw.Z, ScaleVectorRaw.X, ScaleVectorRaw.Y);
753 Вызывает UEMatrix.RemoveScaling()
756 Объявляет — FVector Translation = FVector(-UEMatrix.M[3][2], UEMatrix.M[3][0], UEMatrix.M[3][1]) * 100.0f;
759 Объявляет — FQuat RawRotation(UEMatrix);
760 Объявляет — FQuat Rotation(-RawRotation.Z, RawRotation.X, RawRotation.Y, -RawRotation.W);
761 Возвращает FTransform(Rotation, Translation, ScaleVector)
```

<a id="sym-468556"></a>

## UE::PixelStreaming2::FRTCInputHandler::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 12 · prototype

```
TSharedPtr<FRTCInputHandler> UE::PixelStreaming2::FRTCInputHandler::Create()
```

[Разбор связанной реализации](symbols-0469.md#sym-468485)

<a id="sym-468557"></a>

## UE::PixelStreaming2::FRTCInputHandler::~FRTCInputHandler

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 14 · prototype

```
UE::PixelStreaming2::FRTCInputHandler::~FRTCInputHandler()
```

[Разбор связанной реализации](symbols-0469.md#sym-468518)

<a id="sym-468558"></a>

## UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 17 · prototype

```
UE::PixelStreaming2::FRTCInputHandler::FRTCInputHandler()
```

[Разбор связанной реализации](symbols-0469.md#sym-468486)

<a id="sym-468559"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnTouchStarted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 21 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnTouchStarted(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468529)

Комментарий исходника

```
Touch handling
```

<a id="sym-468560"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnTouchMoved

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 22 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnTouchMoved(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468530)

<a id="sym-468561"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnTouchEnded

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 23 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnTouchEnded(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468531)

<a id="sym-468562"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnKeyChar

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 27 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnKeyChar(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468519)

Комментарий исходника

```
Key press handling
```

<a id="sym-468563"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnKeyDown

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 28 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnKeyDown(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468520)

<a id="sym-468564"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnKeyUp

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 29 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnKeyUp(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468521)

<a id="sym-468565"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseEnter

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 33 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseEnter(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468522)

Комментарий исходника

```
Mouse handling
```

<a id="sym-468566"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseLeave

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 34 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseLeave(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468523)

<a id="sym-468567"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseDown

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 35 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseDown(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468524)

<a id="sym-468568"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseUp

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 36 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseUp(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468525)

<a id="sym-468569"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseMove

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 37 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseMove(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468526)

<a id="sym-468570"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseWheel

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 38 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseWheel(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468527)

<a id="sym-468571"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseDoubleClick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 39 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnMouseDoubleClick(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468528)

<a id="sym-468572"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnControllerConnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 43 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnControllerConnected(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468532)

Комментарий исходника

```
Controller handling
```

<a id="sym-468573"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnControllerAnalog

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 44 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnControllerAnalog(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468533)

<a id="sym-468574"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnControllerButtonPressed

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 45 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnControllerButtonPressed(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468534)

<a id="sym-468575"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnControllerButtonReleased

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 46 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnControllerButtonReleased(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468535)

<a id="sym-468576"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnControllerDisconnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 47 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnControllerDisconnected(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468536)

<a id="sym-468577"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnXREyeViews

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 51 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnXREyeViews(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468537)

Комментарий исходника

```
XR handling
```

<a id="sym-468578"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnXRHMDTransform

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 52 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnXRHMDTransform(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468538)

<a id="sym-468579"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnXRControllerTransform

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 53 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnXRControllerTransform(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468539)

<a id="sym-468580"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnXRButtonTouched

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 54 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnXRButtonTouched(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468540)

<a id="sym-468581"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnXRButtonTouchReleased

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 55 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnXRButtonTouchReleased(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468541)

<a id="sym-468582"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnXRButtonPressed

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 56 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnXRButtonPressed(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468542)

<a id="sym-468583"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnXRButtonReleased

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 57 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnXRButtonReleased(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468543)

<a id="sym-468584"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnXRAnalog

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 58 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnXRAnalog(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468544)

<a id="sym-468585"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnXRSystem

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 59 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnXRSystem(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468545)

<a id="sym-468586"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnCommand

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 63 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnCommand(FString SourceId,FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468546)

Комментарий исходника

```
Command handling
```

<a id="sym-468587"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleUIInteraction

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 67 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleUIInteraction(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468547)

Комментарий исходника

```
UI Interaction handling
```

<a id="sym-468588"></a>

## UE::PixelStreaming2::FRTCInputHandler::HandleOnTextboxEntry

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 71 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::HandleOnTextboxEntry(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468548)

Комментарий исходника

```
Textbox Entry handling
```

<a id="sym-468589"></a>

## UE::PixelStreaming2::FRTCInputHandler::PopulateDefaultCommandHandlers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 77 · prototype

```
void UE::PixelStreaming2::FRTCInputHandler::PopulateDefaultCommandHandlers()
```

[Разбор связанной реализации](symbols-0469.md#sym-468550)

Комментарий исходника

```
Populate default command handlers for data channel messages sent with "{ type: "Command" }".
```

<a id="sym-468590"></a>

## UE::PixelStreaming2::FRTCInputHandler::ExtractWebXRMatrix

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 82 · prototype

```
FMatrix UE::PixelStreaming2::FRTCInputHandler::ExtractWebXRMatrix(FMemoryReader & Ar)
```

[Разбор связанной реализации](symbols-0469.md#sym-468554)

Комментарий исходника

```
Extract 4x4 WebXR ordered matrix and convert to FMatrix.
```

<a id="sym-468591"></a>

## UE::PixelStreaming2::FRTCInputHandler::WebXRMatrixToUETransform

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCInputHandler.h, строка 90 · prototype

```
FTransform UE::PixelStreaming2::FRTCInputHandler::WebXRMatrixToUETransform(FMatrix Mat)
```

[Разбор связанной реализации](symbols-0469.md#sym-468555)

Комментарий исходника

```
Converts the 'Y up' 'right handed' WebXR coordinate system transform to Unreal's 'Z up'
'left handed' coordinate system. Note: Ignores scale.
Assumes WebXR conforms to the following: (https://developer.mozilla.org/en-US/docs/Web/API/WebXR_Device_API/Geometry)
@return A 4x4 z-up transform matrix for use with UE.
```

<a id="sym-468592"></a>

## UE::PixelStreaming2::FStat::FStat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 18 · function

```
UE::PixelStreaming2::FStat::FStat(FStatConfig Config,double InitialValue,int NDecimalPlacesToPrint,bool bSmooth)
```

AST · строки 18–26

```
19 Инициализирует — : Name(Config.Name) , DisplayFlags(Config.DisplayFlags) , Alias(Config.Alias) , NDecimalPlacesToPrint(NDecimalPlacesToPrint) , bSmooth(bSmooth) , StatVariant(TInPlaceType<double>(), InitialValue)
25 Пустое тело функции.
```

<a id="sym-468593"></a>

## UE::PixelStreaming2::FStat::FStat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 28 · function

```
UE::PixelStreaming2::FStat::FStat(FStatConfig Config,FString InitialValue)
```

AST · строки 28–35

```
29 Инициализирует — : Name(Config.Name) , DisplayFlags(Config.DisplayFlags) , Alias(Config.Alias) , StatVariant(TInPlaceType<FString>(), InitialValue)
34 Вызывает checkf(!(Config.DisplayFlags & EDisplayFlags::GRAPH), TEXT("Text based stats cannot be graphed"))
```

<a id="sym-468594"></a>

## UE::PixelStreaming2::FStat::FStat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 37 · function

```
UE::PixelStreaming2::FStat::FStat(FStatConfig Config,bool bInitialValue)
```

AST · строки 37–44

```
38 Инициализирует — : Name(Config.Name) , DisplayFlags(Config.DisplayFlags) , Alias(Config.Alias) , StatVariant(TInPlaceType<bool>(), bInitialValue)
43 Вызывает checkf(!(Config.DisplayFlags & EDisplayFlags::GRAPH), TEXT("Boolean based stats cannot be graphed"))
```

<a id="sym-468595"></a>

## UE::PixelStreaming2::FStat::FStat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 46 · function

```
UE::PixelStreaming2::FStat::FStat(const FStat & Other)
```

AST · строки 46–54

```
47 Инициализирует — : Name(Other.Name) , DisplayFlags(Other.DisplayFlags) , Alias(Other.Alias) , NDecimalPlacesToPrint(Other.NDecimalPlacesToPrint) , bSmooth(Other.bSmooth) , StatVariant(Other.StatVariant)
53 Пустое тело функции.
```

<a id="sym-468596"></a>

## UE::PixelStreaming2::FStat::IsNumeric

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 56 · function

```
bool UE::PixelStreaming2::FStat::IsNumeric() const
```

AST · строки 56–59

```
58 Возвращает StatVariant.GetIndex() == FStatVariant::IndexOfType<double>()
```

<a id="sym-468597"></a>

## UE::PixelStreaming2::FStat::IsTextual

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 61 · function

```
bool UE::PixelStreaming2::FStat::IsTextual() const
```

AST · строки 61–64

```
63 Возвращает StatVariant.GetIndex() == FStatVariant::IndexOfType<FString>()
```

<a id="sym-468598"></a>

## UE::PixelStreaming2::FStat::IsBoolean

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 66 · function

```
bool UE::PixelStreaming2::FStat::IsBoolean() const
```

AST · строки 66–69

```
68 Возвращает StatVariant.GetIndex() == FStatVariant::IndexOfType<bool>()
```

<a id="sym-468599"></a>

## UE::PixelStreaming2::FStat::ToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 71 · function

```
FString UE::PixelStreaming2::FStat::ToString()
```

AST · строки 71–91

```
73 Выбор ветви — switch (StatVariant.GetIndex())
75   Ветка FStatVariant::IndexOfType<FString>()
77     Возвращает StatVariant.Get<FString>()
79   Ветка FStatVariant::IndexOfType<double>()
81     Возвращает FString::Printf(TEXT("%.*f"), NDecimalPlacesToPrint, StatVariant.Get<double>())
83   Ветка FStatVariant::IndexOfType<bool>()
85     Возвращает FString::Printf(TEXT("%s"), StatVariant.Get<bool>() ? TEXT("true") : TEXT("false"))
87   Ветка default
88     Вызывает checkNoEntry()
89     Возвращает TEXT("")
```

<a id="sym-468600"></a>

## UE::PixelStreaming2::FStat::SetValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 93 · function

```
bool UE::PixelStreaming2::FStat::SetValue(FStatVariant ValueVariant)
```

AST · строки 93–203

```
95 Если (ValueVariant.GetIndex() == FStatVariant::IndexOfType<TYPE_OF_NULLPTR>())
97   Возвращает false
100 Если (ValueVariant.GetIndex() != StatVariant.GetIndex())
102   Объявляет — FString ValueVariantType = TEXT("TYPE_OF_NULLPTR");
103   Выбор ветви — switch (ValueVariant.GetIndex())
105     Ветка FStatVariant::IndexOfType<FString>()
107       Записывает в ValueVariantType значение TEXT("FString")
108       Выходит из ближайшего цикла или switch — break;
110     Ветка FStatVariant::IndexOfType<double>()
112       Записывает в ValueVariantType значение TEXT("double")
113       Выходит из ближайшего цикла или switch — break;
115     Ветка FStatVariant::IndexOfType<bool>()
117       Записывает в ValueVariantType значение TEXT("bool")
118       Выходит из ближайшего цикла или switch — break;
120     Ветка default
121       Вызывает checkNoEntry()
122       Выходит из ближайшего цикла или switch — break;
125   Объявляет — FString StatVariantType = TEXT("TYPE_OF_NULLPTR");
126   Выбор ветви — switch (StatVariant.GetIndex())
128     Ветка FStatVariant::IndexOfType<FString>()
130       Записывает в StatVariantType значение TEXT("FString")
131       Выходит из ближайшего цикла или switch — break;
133     Ветка FStatVariant::IndexOfType<double>()
135       Записывает в StatVariantType значение TEXT("double")
136       Выходит из ближайшего цикла или switch — break;
138     Ветка FStatVariant::IndexOfType<bool>()
140       Записывает в StatVariantType значение TEXT("bool")
141       Выходит из ближайшего цикла или switch — break;
143     Ветка default
144       Вызывает checkNoEntry()
145       Выходит из ближайшего цикла или switch — break;
148   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Warning, "Attempted to assign a {0} to a {1} stat!. The operation wasn't successful!", ValueVariantType, StatVariantType)
149   Возвращает false
152 Записывает в PrevStatVariant значение StatVariant
154 Выбор ветви — switch (ValueVariant.GetIndex())
156   Ветка FStatVariant::IndexOfType<FString>()
158     Объявляет — FString PrevValue = StatVariant.Get<FString>();
159     Объявляет — FString NewValue = ValueVariant.Get<FString>();
161     Вызывает StatVariant.Set<FString>(NewValue)
163     Возвращает PrevValue != NewValue
165   Ветка FStatVariant::IndexOfType<double>()
167     Объявляет — double PrevValue = StatVariant.Get<double>();
168     Объявляет — double NewValue = ValueVariant.Get<double>();
170     Если (bSmooth)
172       Объявляет — const int MaxSamples = 60;
173       Объявляет — const int NumSamplesToUse = FGenericPlatformMath::Min(MaxSamples, NumSamples + 1);
175       Если (NumSamplesToUse < MaxSamples)
177         Записывает в NewValue значение CalcMA(PrevValue, NumSamples - 1, NewValue)
179       Иначе
181         Записывает в NewValue значение CalcEMA(PrevValue, NumSamples - 1, NewValue)
183       Операция — NumSamples++
186     Вызывает StatVariant.Set<double>(NewValue)
188     Возвращает PrevValue != NewValue
190   Ветка FStatVariant::IndexOfType<bool>()
192     Объявляет — bool PrevValue = StatVariant.Get<bool>();
193     Объявляет — bool NewValue = ValueVariant.Get<bool>();
195     Вызывает StatVariant.Set<bool>(NewValue)
197     Возвращает PrevValue != NewValue
199   Ветка default
200     Вызывает checkNoEntry()
201     Возвращает false
```

<a id="sym-468601"></a>

## UE::PixelStreaming2::FStat::GetValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 206 · function

```
FString UE::PixelStreaming2::FStat::GetValue()
```

AST · строки 206–215

```
208 Если (!IsTextual())
210   Вызывает checkf(false, TEXT("Tried to get a string value from a non-string stat!"))
211   Возвращает TEXT("")
214 Возвращает StatVariant.Get<FString>()
```

<a id="sym-468602"></a>

## UE::PixelStreaming2::FStat::GetValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 218 · function

```
double UE::PixelStreaming2::FStat::GetValue()
```

AST · строки 218–227

```
220 Если (!IsNumeric())
222   Вызывает checkf(false, TEXT("Tried to get a numeric value from a non-numeric stat!"))
223   Возвращает -1.f
226 Возвращает StatVariant.Get<double>()
```

<a id="sym-468603"></a>

## UE::PixelStreaming2::FStat::GetValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 230 · function

```
bool UE::PixelStreaming2::FStat::GetValue()
```

AST · строки 230–239

```
232 Если (!IsBoolean())
234   Вызывает checkf(false, TEXT("Tried to get a boolean value from a non-boolean stat!"))
235   Возвращает false
238 Возвращает StatVariant.Get<bool>()
```

<a id="sym-468604"></a>

## UE::PixelStreaming2::FStat::GetPrevValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 242 · function

```
FString UE::PixelStreaming2::FStat::GetPrevValue()
```

AST · строки 242–251

```
244 Если (PrevStatVariant.GetIndex() != FStatVariant::IndexOfType<FString>())
246   Вызывает checkf(false, TEXT("Tried to get a string value from a non-string stat!"))
247   Возвращает TEXT("")
250 Возвращает PrevStatVariant.Get<FString>()
```

<a id="sym-468605"></a>

## UE::PixelStreaming2::FStat::GetPrevValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 254 · function

```
double UE::PixelStreaming2::FStat::GetPrevValue()
```

AST · строки 254–263

```
256 Если (!IsNumeric())
258   Вызывает checkf(false, TEXT("Tried to get a numeric value from a non-numeric stat!"))
259   Возвращает -1.f
262 Возвращает PrevStatVariant.Get<double>()
```

<a id="sym-468606"></a>

## UE::PixelStreaming2::FStat::GetPrevValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 266 · function

```
bool UE::PixelStreaming2::FStat::GetPrevValue()
```

AST · строки 266–275

```
268 Если (!IsBoolean())
270   Вызывает checkf(false, TEXT("Tried to get a boolean value from a non-boolean stat!"))
271   Возвращает false
274 Возвращает PrevStatVariant.Get<bool>()
```

<a id="sym-468607"></a>

## UE::PixelStreaming2::FStat::operator ==

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 277 · function

```
bool UE::PixelStreaming2::FStat::operator ==(const FStat & Other) const
```

Результат определяет оператор == для левого операнда Name и правого операнда Other.Name.

AST · строки 277–280

```
279 Возвращает Name == Other.Name
```

<a id="sym-468608"></a>

## UE::PixelStreaming2::FStat::IsHidden

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 282 · function

```
bool UE::PixelStreaming2::FStat::IsHidden()
```

Результат определяет оператор == для левого операнда DisplayFlags и правого операнда EDisplayFlags::HIDDEN.

AST · строки 282–285

```
284 Возвращает DisplayFlags == EDisplayFlags::HIDDEN
```

<a id="sym-468609"></a>

## UE::PixelStreaming2::FStat::ShouldGraph

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 287 · function

```
bool UE::PixelStreaming2::FStat::ShouldGraph()
```

AST · строки 287–290

```
289 Возвращает DisplayFlags & EDisplayFlags::GRAPH
```

<a id="sym-468610"></a>

## UE::PixelStreaming2::FStat::ShouldDisplayText

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 292 · function

```
bool UE::PixelStreaming2::FStat::ShouldDisplayText()
```

AST · строки 292–295

```
294 Возвращает DisplayFlags & EDisplayFlags::TEXT
```

<a id="sym-468611"></a>

## UE::PixelStreaming2::FStat::GetName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 297 · function

```
FName UE::PixelStreaming2::FStat::GetName() const
```

AST · строки 297–300

```
299 Возвращает Name
```

<a id="sym-468612"></a>

## UE::PixelStreaming2::FStat::GetDisplayName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 302 · function

```
FName UE::PixelStreaming2::FStat::GetDisplayName() const
```

Возвращает результат Alias.Get с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает Alias.Get(Name)
```

<a id="sym-468613"></a>

## UE::PixelStreaming2::FStat::CalcMA

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 307 · function

```
double UE::PixelStreaming2::FStat::CalcMA(double InPrevAvg,int InNumSamples,double InValue)
```

AST · строки 307–311

```
309 Объявляет — const double Result = InNumSamples * InPrevAvg + InValue;
310 Возвращает Result / (InPrevAvg + 1.0)
```

<a id="sym-468614"></a>

## UE::PixelStreaming2::FStat::CalcEMA

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 313 · function

```
double UE::PixelStreaming2::FStat::CalcEMA(double InPrevAvg,int InNumSamples,double InValue)
```

AST · строки 313–318

```
315 Объявляет — const double Mult = 2.0 / (InNumSamples + 1.0);
316 Объявляет — const double Result = (InValue - InPrevAvg) * Mult + InPrevAvg;
317 Возвращает Result
```

<a id="sym-468615"></a>

## UE::PixelStreaming2::FRTCStatsCollector::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 320 · function

```
TSharedPtr<FRTCStatsCollector> UE::PixelStreaming2::FRTCStatsCollector::Create(const FString & PlayerId)
```

AST · строки 320–330

```
322 Объявляет — TSharedPtr<FRTCStatsCollector> StatsCollector = TSharedPtr<FRTCStatsCollector>(new FRTCStatsCollector(PlayerId));
324 Если (UPixelStreaming2PluginSettings::FDelegates* Delegates = UPixelStreaming2PluginSettings::Delegates())
326   Вызывает Delegates->OnWebRTCDisableStatsChanged.AddSP(StatsCollector.ToSharedRef(), &FRTCStatsCollector::OnWebRTCDisableStatsChanged)
329 Возвращает StatsCollector
```

<a id="sym-468616"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTCStatsCollector

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 332 · function

```
UE::PixelStreaming2::FRTCStatsCollector::FRTCStatsCollector()
```

AST · строки 332–335

```
333 Инициализирует — : FRTCStatsCollector(INVALID_PLAYER_ID)
334 Пустое тело функции.
```

<a id="sym-468617"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTCStatsCollector

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 337 · function

```
UE::PixelStreaming2::FRTCStatsCollector::FRTCStatsCollector(const FString & PlayerId)
```

AST · строки 337–343

```
338 Инициализирует — : AssociatedPlayerId(PlayerId) , LastCalculationCycles(FPlatformTime::Cycles64()) , bIsEnabled(!UPixelStreaming2PluginSettings::CVarWebRTCDisableStats.GetValueOnAnyThread()) , CandidatePairStatsSink(MakeUnique<FCandidatePairStatsSink>(FName(*RTCStatCategories::CandidatePair)))
342 Пустое тело функции.
```

<a id="sym-468618"></a>

## UE::PixelStreaming2::FRTCStatsCollector::OnWebRTCDisableStatsChanged

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 345 · function

```
void UE::PixelStreaming2::FRTCStatsCollector::OnWebRTCDisableStatsChanged(IConsoleVariable * Var)
```

AST · строки 345–348

```
347 Записывает в bIsEnabled значение !Var->GetBool()
```

<a id="sym-468619"></a>

## UE::PixelStreaming2::FRTCStatsCollector::Process

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 350 · function

```
void UE::PixelStreaming2::FRTCStatsCollector::Process(const EpicRtcConnectionStats & InStats)
```

AST · строки 350–524

```
352 Объявляет — FStats* PSStats = FStats::Get();
353 Если (!bIsEnabled || !PSStats || IsEngineExitRequested())
355   Завершает вызов без значения
358 Объявляет — uint64 CyclesNow = FPlatformTime::Cycles64();
359 Объявляет — double SecondsDelta = FGenericPlatformTime::ToSeconds64(CyclesNow - LastCalculationCycles);
362 Цикл — for (uint64 i = 0; i < InStats._localVideoTracks._size; i++)
364   Объявляет — const EpicRtcLocalVideoTrackStats& LocalVideoTrackStats = InStats._localVideoTracks._ptr[i];
367   Если (!VideoSourceSinks.Contains(i))
369     Объявляет — FName SinkName = FName(*FString::Printf(TEXT("%s [%llu]"), *RTCStatCategories::VideoSource, i));
370     Вызывает VideoSourceSinks.Add(i, MakeUnique<FVideoSourceStatsSink>(SinkName))
373   Вызывает VideoSourceSinks[i]->Process(LocalVideoTrackStats._source, AssociatedPlayerId, SecondsDelta)
376   Если (!VideoCodecSinks.Contains(i))
378     Объявляет — FName SinkName = FName(*FString::Printf(TEXT("%s [%llu]"), *RTCStatCategories::VideoCodec, i));
379     Вызывает VideoCodecSinks.Add(i, MakeUnique<FVideoCodecStatsSink>(SinkName))
382   Вызывает VideoCodecSinks[i]->Process(LocalVideoTrackStats._codec, AssociatedPlayerId, SecondsDelta)
385   Если (!LocalVideoTrackSinks.Contains(i))
387     Вызывает LocalVideoTrackSinks.Add(i, {})
390   Объявляет — TMap<uint32, TUniquePtr<FRTPLocalVideoTrackStatsSink>>& SsrcSinks = LocalVideoTrackSinks[i];
391   Цикл — for (int j = 0; j < LocalVideoTrackStats._rtp._size; j++)
393     Объявляет — const EpicRtcLocalTrackRtpStats& RtpStats = LocalVideoTrackStats._rtp._ptr[j];
395     Если (!SsrcSinks.Contains(RtpStats._local._ssrc))
397       Объявляет — FName SinkName = FName(*FString::Printf(TEXT("%s [%llu] (%s)"), *RTCStatCategories::LocalVideoTrack, i, *ToString(RtpStats._local._rid)));
398       Вызывает SsrcSinks.Add(RtpStats._local._ssrc, MakeUnique<FRTPLocalVideoTrackStatsSink>(SinkName))
401     Вызывает SsrcSinks[RtpStats._local._ssrc]->Process(RtpStats, AssociatedPlayerId, SecondsDelta)
406 Цикл — for (uint64 i = 0; i < InStats._localAudioTracks._size; i++)
408   Объявляет — const EpicRtcLocalAudioTrackStats& LocalAudioTrackStats = InStats._localAudioTracks._ptr[i];
411   Если (!AudioSourceSinks.Contains(i))
413     Объявляет — FName SinkName = FName(*FString::Printf(TEXT("%s [%llu]"), *RTCStatCategories::AudioSource, i));
414     Вызывает AudioSourceSinks.Add(i, MakeUnique<FAudioSourceStatsSink>(SinkName))
417   Вызывает AudioSourceSinks[i]->Process(LocalAudioTrackStats._source, AssociatedPlayerId, SecondsDelta)
420   Если (!AudioCodecSinks.Contains(i))
422     Объявляет — FName SinkName = FName(*FString::Printf(TEXT("%s [%llu]"), *RTCStatCategories::AudioCodec, i));
423     Вызывает AudioCodecSinks.Add(i, MakeUnique<FAudioCodecStatsSink>(SinkName))
426   Вызывает AudioCodecSinks[i]->Process(LocalAudioTrackStats._codec, AssociatedPlayerId, SecondsDelta)
429   Если (!LocalAudioTrackSinks.Contains(i))
431     Вызывает LocalAudioTrackSinks.Add(i, {})
434   Объявляет — TMap<uint32, TUniquePtr<FRTPLocalAudioTrackStatsSink>>& SsrcSinks = LocalAudioTrackSinks[i];
435   Объявляет — const EpicRtcLocalTrackRtpStats& RtpStats = LocalAudioTrackStats._rtp;
437   Если (!SsrcSinks.Contains(RtpStats._local._ssrc))
439     Объявляет — FName SinkName = FName(*FString::Printf(TEXT("%s [%llu] (%s)"), *RTCStatCategories::LocalAudioTrack, i, *ToString(RtpStats._local._rid)));
440     Вызывает SsrcSinks.Add(RtpStats._local._ssrc, MakeUnique<FRTPLocalAudioTrackStatsSink>(SinkName))
443   Вызывает SsrcSinks[RtpStats._local._ssrc]->Process(RtpStats, AssociatedPlayerId, SecondsDelta)
447 Цикл — for (uint64 i = 0; i < InStats._remoteVideoTracks._size; i++)
449   Объявляет — const EpicRtcRemoteTrackStats& RemoteVideoTrackStats = InStats._remoteVideoTracks._ptr[i];
452   Если (!RemoteVideoTrackSinks.Contains(i))
454     Вызывает RemoteVideoTrackSinks.Add(i, {})
457   Объявляет — TMap<uint32, TUniquePtr<FRTPRemoteTrackStatsSink>>& SsrcSinks = RemoteVideoTrackSinks[i];
458   Объявляет — const EpicRtcRemoteTrackRtpStats& RtpStats = RemoteVideoTrackStats._rtp;
460   Если (!SsrcSinks.Contains(RtpStats._local._ssrc))
462     Объявляет — FName SinkName = FName(*FString::Printf(TEXT("%s [%llu] (%u)"), *RTCStatCategories::RemoteVideoTrack, i, RtpStats._local._ssrc));
463     Вызывает SsrcSinks.Add(RtpStats._local._ssrc, MakeUnique<FRTPRemoteTrackStatsSink>(SinkName))
466   Вызывает SsrcSinks[RtpStats._local._ssrc]->Process(RtpStats, AssociatedPlayerId, SecondsDelta)
470 Цикл — for (uint64 i = 0; i < InStats._remoteAudioTracks._size; i++)
472   Объявляет — const EpicRtcRemoteTrackStats& RemoteAudioTrackStats = InStats._remoteAudioTracks._ptr[i];
475   Если (!RemoteAudioTrackSinks.Contains(i))
477     Вызывает RemoteAudioTrackSinks.Add(i, {})
480   Объявляет — TMap<uint32, TUniquePtr<FRTPRemoteTrackStatsSink>>& SsrcSinks = RemoteAudioTrackSinks[i];
481   Объявляет — const EpicRtcRemoteTrackRtpStats& RtpStats = RemoteAudioTrackStats._rtp;
483   Если (!SsrcSinks.Contains(RtpStats._local._ssrc))
485     Объявляет — FName SinkName = FName(*FString::Printf(TEXT("%s [%llu] (%u)"), *RTCStatCategories::RemoteAudioTrack, i, RtpStats._local._ssrc));
486     Вызывает SsrcSinks.Add(RtpStats._local._ssrc, MakeUnique<FRTPRemoteTrackStatsSink>(SinkName))
489   Вызывает SsrcSinks[RtpStats._local._ssrc]->Process(RtpStats, AssociatedPlayerId, SecondsDelta)
493 Цикл — for (uint64 i = 0; i < InStats._dataTracks._size; i++)
495   Объявляет — const EpicRtcDataTrackStats& DataTrackStats = InStats._dataTracks._ptr[i];
498   Если (!DataTrackSinks.Contains(i))
500     Объявляет — FName SinkName = FName(*FString::Printf(TEXT("%s [%llu]"), *RTCStatCategories::DataChannel, i));
501     Вызывает DataTrackSinks.Add(i, MakeUnique<FDataTrackStatsSink>(SinkName))
504   Вызывает DataTrackSinks[i]->Process(DataTrackStats, AssociatedPlayerId, SecondsDelta)
508 Если (InStats._transports._size > 0)
511   Объявляет — const EpicRtcTransportStats& Transport = InStats._transports._ptr[0];
512   Объявляет — FString SelectedPairId = ToString(Transport._selectedCandidatePairId);
513   Цикл — for (int i = 0; i < Transport._candidatePairs._size; i++)
515     Объявляет — FString PairId = ToString(Transport._candidatePairs._ptr[i]._id);
516     Если (SelectedPairId == PairId)
518       Вызывает CandidatePairStatsSink->Process(Transport._candidatePairs._ptr[i], AssociatedPlayerId, SecondsDelta)
523 Записывает в LastCalculationCycles значение CyclesNow
```

<a id="sym-468620"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 528 · function

```
UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink(FName InCategory)
```

Границы Ctags · строки 528–714

```
532 Вызывает Stats.Add(PixelStreaming2StatNames::FirCount, FStat({ .Name = PixelStreaming2StatNames::FirCount }, 0.f))
533 Вызывает Stats.Add(PixelStreaming2StatNames::PliCount, FStat({ .Name = PixelStreaming2StatNames::PliCount }, 0.f))
534 Вызывает Stats.Add(PixelStreaming2StatNames::NackCount, FStat({ .Name = PixelStreaming2StatNames::NackCount }, 0.f))
535 Вызывает Stats.Add(PixelStreaming2StatNames::RetransmittedBytesSent, FStat({ .Name = PixelStreaming2StatNames::RetransmittedBytesSent }, 0.f))
536 Вызывает Stats.Add(PixelStreaming2StatNames::TotalEncodeBytesTarget, FStat({ .Name = PixelStreaming2StatNames::TotalEncodeBytesTarget }, 0.f))
537 Вызывает Stats.Add(PixelStreaming2StatNames::KeyFramesEncoded, FStat({ .Name = PixelStreaming2StatNames::KeyFramesEncoded }, 0.f))
538 Вызывает Stats.Add(PixelStreaming2StatNames::FrameWidth, FStat({ .Name = PixelStreaming2StatNames::FrameWidth }, 0.f))
539 Вызывает Stats.Add(PixelStreaming2StatNames::FrameHeight, FStat({ .Name = PixelStreaming2StatNames::FrameHeight }, 0.f))
540 Вызывает Stats.Add(PixelStreaming2StatNames::HugeFramesSent, FStat({ .Name = PixelStreaming2StatNames::HugeFramesSent }, 0.f))
541 Вызывает Stats.Add(PixelStreaming2StatNames::PacketsLost, FStat({ .Name = PixelStreaming2StatNames::PacketsLost }, 0.f))
542 Вызывает Stats.Add(PixelStreaming2StatNames::Jitter, FStat({ .Name = PixelStreaming2StatNames::Jitter }, 0.f))
543 Вызывает Stats.Add(PixelStreaming2StatNames::RoundTripTime, FStat({ .Name = PixelStreaming2StatNames::RoundTripTime }, 0.f))
544 Вызывает Stats.Add(PixelStreaming2StatNames::EncoderImplementation, FStat({ .Name = PixelStreaming2StatNames::EncoderImplementation }, FString(TEXT(""))))
545 Вызывает Stats.Add(PixelStreaming2StatNames::QualityLimitationReason, FStat({ .Name = PixelStreaming2StatNames::QualityLimitationReason }, FString(TEXT(""))))
546 Вызывает Stats.Add(PixelStreaming2StatNames::Rid, FStat({ .Name = PixelStreaming2StatNames::Rid }, FString(TEXT(""))))
549 Вызывает Stats.Add(PixelStreaming2StatNames::TargetBitrate, FStat({ .Name = PixelStreaming2StatNames::TargetBitrate, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
550 Вызывает Stats.Add(PixelStreaming2StatNames::FramesSent, FStat({ .Name = PixelStreaming2StatNames::FramesSent, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
551 Вызывает Stats.Add(PixelStreaming2StatNames::FramesReceived, FStat({ .Name = PixelStreaming2StatNames::FramesReceived, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
552 Вызывает Stats.Add(PixelStreaming2StatNames::BytesSent, FStat({ .Name = PixelStreaming2StatNames::BytesSent, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
553 Вызывает Stats.Add(PixelStreaming2StatNames::BytesReceived, FStat({ .Name = PixelStreaming2StatNames::BytesReceived, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
554 Вызывает Stats.Add(PixelStreaming2StatNames::QPSum, FStat({ .Name = PixelStreaming2StatNames::QPSum, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
555 Вызывает Stats.Add(PixelStreaming2StatNames::TotalEncodeTime, FStat({ .Name = PixelStreaming2StatNames::TotalEncodeTime, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
556 Вызывает Stats.Add(PixelStreaming2StatNames::FramesEncoded, FStat({ .Name = PixelStreaming2StatNames::FramesEncoded, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
557 Вызывает Stats.Add(PixelStreaming2StatNames::FramesDecoded, FStat({ .Name = PixelStreaming2StatNames::FramesDecoded, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
558 Вызывает Stats.Add(PixelStreaming2StatNames::TotalPacketSendDelay, FStat({ .Name = PixelStreaming2StatNames::TotalPacketSendDelay, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
559 Вызывает Stats.Add(PixelStreaming2StatNames::PacketsSent, FStat({ .Name = PixelStreaming2StatNames::PacketsSent, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
563 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* FramesSentStat = StatSource.Get(PixelStreaming2StatNames::FramesSent); if (FramesSentStat && FramesSentStat->GetValue<double>() > 0) { const double FramesSentPerSecond = (FramesSentStat->GetValue<double>() - FramesSentStat->GetPrevValue<double>()) * Period; return FStat({ .Name = PixelStreaming2StatNames::FramesSentPerSecond, .DisplayFlags = static_cast<EDisplayFlags>(EDisplayFlags::TEXT | EDisplayFlags::GRAPH) }, FramesSentPerSecond); } return {}; })
574 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* FramesReceivedStat = StatSource.Get(PixelStreaming2StatNames::FramesReceived); if (FramesReceivedStat && FramesReceivedStat->GetValue<double>() > 0) { const double FramesReceivedPerSecond = (FramesReceivedStat->GetValue<double>() - FramesReceivedStat->GetPrevValue<double>()) * Period; return FStat({ .Name = PixelStreaming2StatNames::FramesReceivedPerSecond, }, FramesReceivedPerSecond); } return {}; })
588 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* BytesSentStat = StatSource.Get(PixelStreaming2StatNames::BytesSent); if (BytesSentStat && BytesSentStat->GetValue<double>() > 0) { const double BytesSentPerSecond = (BytesSentStat->GetValue<double>() - BytesSentStat->GetPrevValue<double>()) * Period; const double MegabitsPerSecond = BytesSentPerSecond / 1'000'000.0 * 8.0; return FStat({ .Name = PixelStreaming2StatNames::BitrateMegabits, }, MegabitsPerSecond, 2); } return {}; })
603 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* BytesSentStat = StatSource.Get(PixelStreaming2StatNames::BytesSent); if (BytesSentStat && BytesSentStat->GetValue<double>() > 0) { const double BytesSentPerSecond = (BytesSentStat->GetValue<double>() - BytesSentStat->GetPrevValue<double>()) * Period; const double BitsPerSecond = BytesSentPerSecond * 8.0; return FStat({ .Name = PixelStreaming2StatNames::Bitrate, .DisplayFlags = EDisplayFlags::HIDDEN }, BitsPerSecond); } return {}; })
615 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* TargetBpsStats = StatSource.Get(PixelStreaming2StatNames::TargetBitrate); if (TargetBpsStats && TargetBpsStats->GetValue<double>() > 0) { const double TargetBps = (TargetBpsStats->GetValue<double>() + TargetBpsStats->GetPrevValue<double>()) * 0.5f; const double MegabitsPerSecond = TargetBps / 1'000'000.0; return FStat({ .Name = PixelStreaming2StatNames::TargetBitrateMegabits }, MegabitsPerSecond, 2); } return {}; })
627 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* BytesReceivedStat = StatSource.Get(PixelStreaming2StatNames::BytesReceived); if (BytesReceivedStat && BytesReceivedStat->GetValue<double>() > 0) { const double BytesReceivedPerSecond = (BytesReceivedStat->GetValue<double>() - BytesReceivedStat->GetPrevValue<double>()) * Period; const double MegabitsPerSecond = BytesReceivedPerSecond / 1000.0 * 8.0; return FStat({ .Name = PixelStreaming2StatNames::Bitrate }, MegabitsPerSecond, 2); } return {}; })
639 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* EncodedFramesStat = StatSource.Get(PixelStreaming2StatNames::FramesEncoded); if (EncodedFramesStat && EncodedFramesStat->GetValue<double>() > 0) { const double EncodedFramesPerSecond = (EncodedFramesStat->GetValue<double>() - EncodedFramesStat->GetPrevValue<double>()) * Period; return FStat({ .Name = PixelStreaming2StatNames::EncodedFramesPerSecond }, EncodedFramesPerSecond); } return {}; })
650 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* DecodedFramesStat = StatSource.Get(PixelStreaming2StatNames::FramesDecoded); if (DecodedFramesStat && DecodedFramesStat->GetValue<double>() > 0) { const double DecodedFramesPerSecond = (DecodedFramesStat->GetValue<double>() - DecodedFramesStat->GetPrevValue<double>()) * Period; return FStat({ .Name = PixelStreaming2StatNames::DecodedFramesPerSecond }, DecodedFramesPerSecond); } return {}; })
661 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* QPSumStat = StatSource.Get(PixelStreaming2StatNames::QPSum); FStat* EncodedFramesPerSecond = StatSource.Get(PixelStreaming2StatNames::EncodedFramesPerSecond); if (QPSumStat && QPSumStat->GetValue<double>() > 0 && EncodedFramesPerSecond && EncodedFramesPerSecond->GetValue<double>() > 0.0) { const double QPSumDeltaPerSecond = (QPSumStat->GetValue<double>() - QPSumStat->GetPrevValue<double>()) * Period; const double MeanQPPerFrame = QPSumDeltaPerSecond / EncodedFramesPerSecond->GetValue<double>(); return FStat({ .Name = PixelStreaming2StatNames::MeanQPPerSecond }, MeanQPPerFrame); } return {}; })
675 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* TotalEncodeTimeStat = StatSource.Get(PixelStreaming2StatNames::TotalEncodeTime); FStat* EncodedFramesPerSecond = StatSource.Get(PixelStreaming2StatNames::EncodedFramesPerSecond); if (TotalEncodeTimeStat && TotalEncodeTimeStat->GetValue<double>() > 0 && EncodedFramesPerSecond && EncodedFramesPerSecond->GetValue<double>() > 0.0) { const double TotalEncodeTimePerSecond = (TotalEncodeTimeStat->GetValue<double>() - TotalEncodeTimeStat->GetPrevValue<double>()) * Period; const double MeanEncodeTimePerFrameMs = TotalEncodeTimePerSecond / EncodedFramesPerSecond->GetValue<double>() * 1000.0; return FStat({ .Name = PixelStreaming2StatNames::MeanEncodeTime }, MeanEncodeTimePerFrameMs, 2); } return {}; })
689 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* TotalSendDelayStat = StatSource.Get(PixelStreaming2StatNames::TotalPacketSendDelay); FStat* TotalPacketsSent = StatSource.Get(PixelStreaming2StatNames::PacketsSent); if (TotalSendDelayStat && TotalSendDelayStat->GetValue<double>() > 0.0 && TotalPacketsSent && TotalPacketsSent->GetValue<double>() > 0.0) { const double MeanSendDelayPerFrameMs = (TotalSendDelayStat->GetValue<double>() / TotalPacketsSent->GetValue<double>()) * 1000.0; return FStat({ .Name = PixelStreaming2StatNames::MeanSendDelay }, MeanSendDelayPerFrameMs, 2); } return {}; })
702 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* JitterBufferDelayStat = StatSource.Get(PixelStreaming2StatNames::JitterBufferDelay); FStat* FramesReceivedPerSecond = StatSource.Get(PixelStreaming2StatNames::FramesReceivedPerSecond); if (JitterBufferDelayStat && JitterBufferDelayStat->GetValue<double>() > 0 && FramesReceivedPerSecond && FramesReceivedPerSecond->GetValue<double>() > 0.0) { const double TotalJitterBufferDelayPerSecond = (JitterBufferDelayStat->GetValue<double>() - JitterBufferDelayStat->GetPrevValue<double>()) * Period; const double MeanJitterBufferDelayMs = TotalJitterBufferDelayPerSecond / FramesReceivedPerSecond->GetValue<double>() * 1000.0; return FStat({ .Name = PixelStreaming2StatNames::JitterBufferDelay }, MeanJitterBufferDelayMs, 2); } return {}; })
```

<a id="sym-468621"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink::__anonf98683420102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 563 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink::__anonf98683420102(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 563–571

```
563 Захват лямбды — []
564 Объявляет — FStat* FramesSentStat = StatSource.Get(PixelStreaming2StatNames::FramesSent);
565 Если (FramesSentStat && FramesSentStat->GetValue<double>() > 0)
567   Объявляет — const double FramesSentPerSecond = (FramesSentStat->GetValue<double>() - FramesSentStat->GetPrevValue<double>()) * Period;
568   Возвращает FStat({ .Name = PixelStreaming2StatNames::FramesSentPerSecond, .DisplayFlags = static_cast<EDisplayFlags>(EDisplayFlags::TEXT | EDisplayFlags::GRAPH) }, FramesSentPerSecond)
570 Возвращает {}
```

<a id="sym-468622"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink::__anonf98683420202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 574 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink::__anonf98683420202(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 574–585

```
574 Захват лямбды — []
575 Объявляет — FStat* FramesReceivedStat = StatSource.Get(PixelStreaming2StatNames::FramesReceived);
576 Если (FramesReceivedStat && FramesReceivedStat->GetValue<double>() > 0)
578   Объявляет — const double FramesReceivedPerSecond = (FramesReceivedStat->GetValue<double>() - FramesReceivedStat->GetPrevValue<double>()) * Period;
579   Возвращает FStat({ .Name = PixelStreaming2StatNames::FramesReceivedPerSecond, }, FramesReceivedPerSecond)
584 Возвращает {}
```

<a id="sym-468623"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink::__anonf98683420302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 588 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink::__anonf98683420302(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 588–600

```
588 Захват лямбды — []
589 Объявляет — FStat* BytesSentStat = StatSource.Get(PixelStreaming2StatNames::BytesSent);
590 Если (BytesSentStat && BytesSentStat->GetValue<double>() > 0)
592   Объявляет — const double BytesSentPerSecond = (BytesSentStat->GetValue<double>() - BytesSentStat->GetPrevValue<double>()) * Period;
593   Объявляет — const double MegabitsPerSecond = BytesSentPerSecond / 1'000'000.0 * 8.0;
594   Возвращает FStat({ .Name = PixelStreaming2StatNames::BitrateMegabits, }, MegabitsPerSecond, 2)
599 Возвращает {}
```

<a id="sym-468624"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink::__anonf98683420402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 603 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink::__anonf98683420402(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 603–612

```
603 Захват лямбды — []
604 Объявляет — FStat* BytesSentStat = StatSource.Get(PixelStreaming2StatNames::BytesSent);
605 Если (BytesSentStat && BytesSentStat->GetValue<double>() > 0)
607   Объявляет — const double BytesSentPerSecond = (BytesSentStat->GetValue<double>() - BytesSentStat->GetPrevValue<double>()) * Period;
608   Объявляет — const double BitsPerSecond = BytesSentPerSecond * 8.0;
609   Возвращает FStat({ .Name = PixelStreaming2StatNames::Bitrate, .DisplayFlags = EDisplayFlags::HIDDEN }, BitsPerSecond)
611 Возвращает {}
```

<a id="sym-468625"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink::__anonf98683420502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 615 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink::__anonf98683420502(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 615–624

```
615 Захват лямбды — []
616 Объявляет — FStat* TargetBpsStats = StatSource.Get(PixelStreaming2StatNames::TargetBitrate);
617 Если (TargetBpsStats && TargetBpsStats->GetValue<double>() > 0)
619   Объявляет — const double TargetBps = (TargetBpsStats->GetValue<double>() + TargetBpsStats->GetPrevValue<double>()) * 0.5f;
620   Объявляет — const double MegabitsPerSecond = TargetBps / 1'000'000.0;
621   Возвращает FStat({ .Name = PixelStreaming2StatNames::TargetBitrateMegabits }, MegabitsPerSecond, 2)
623 Возвращает {}
```

<a id="sym-468626"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink::__anonf98683420602

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 627 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink::__anonf98683420602(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 627–636

```
627 Захват лямбды — []
628 Объявляет — FStat* BytesReceivedStat = StatSource.Get(PixelStreaming2StatNames::BytesReceived);
629 Если (BytesReceivedStat && BytesReceivedStat->GetValue<double>() > 0)
631   Объявляет — const double BytesReceivedPerSecond = (BytesReceivedStat->GetValue<double>() - BytesReceivedStat->GetPrevValue<double>()) * Period;
632   Объявляет — const double MegabitsPerSecond = BytesReceivedPerSecond / 1000.0 * 8.0;
633   Возвращает FStat({ .Name = PixelStreaming2StatNames::Bitrate }, MegabitsPerSecond, 2)
635 Возвращает {}
```

<a id="sym-468627"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink::__anonf98683420702

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 639 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink::__anonf98683420702(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 639–647

```
639 Захват лямбды — []
640 Объявляет — FStat* EncodedFramesStat = StatSource.Get(PixelStreaming2StatNames::FramesEncoded);
641 Если (EncodedFramesStat && EncodedFramesStat->GetValue<double>() > 0)
643   Объявляет — const double EncodedFramesPerSecond = (EncodedFramesStat->GetValue<double>() - EncodedFramesStat->GetPrevValue<double>()) * Period;
644   Возвращает FStat({ .Name = PixelStreaming2StatNames::EncodedFramesPerSecond }, EncodedFramesPerSecond)
646 Возвращает {}
```

<a id="sym-468628"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink::__anonf98683420802

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 650 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink::__anonf98683420802(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 650–658

```
650 Захват лямбды — []
651 Объявляет — FStat* DecodedFramesStat = StatSource.Get(PixelStreaming2StatNames::FramesDecoded);
652 Если (DecodedFramesStat && DecodedFramesStat->GetValue<double>() > 0)
654   Объявляет — const double DecodedFramesPerSecond = (DecodedFramesStat->GetValue<double>() - DecodedFramesStat->GetPrevValue<double>()) * Period;
655   Возвращает FStat({ .Name = PixelStreaming2StatNames::DecodedFramesPerSecond }, DecodedFramesPerSecond)
657 Возвращает {}
```

<a id="sym-468629"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink::__anonf98683420902

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 661 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink::__anonf98683420902(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 661–672

```
661 Захват лямбды — []
662 Объявляет — FStat* QPSumStat = StatSource.Get(PixelStreaming2StatNames::QPSum);
663 Объявляет — FStat* EncodedFramesPerSecond = StatSource.Get(PixelStreaming2StatNames::EncodedFramesPerSecond);
664 Если (QPSumStat && QPSumStat->GetValue<double>() > 0 && EncodedFramesPerSecond && EncodedFramesPerSecond->GetValue<double>() > 0.0)
667   Объявляет — const double QPSumDeltaPerSecond = (QPSumStat->GetValue<double>() - QPSumStat->GetPrevValue<double>()) * Period;
668   Объявляет — const double MeanQPPerFrame = QPSumDeltaPerSecond / EncodedFramesPerSecond->GetValue<double>();
669   Возвращает FStat({ .Name = PixelStreaming2StatNames::MeanQPPerSecond }, MeanQPPerFrame)
671 Возвращает {}
```

<a id="sym-468630"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink::__anonf98683420a02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 675 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink::__anonf98683420a02(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 675–686

```
675 Захват лямбды — []
676 Объявляет — FStat* TotalEncodeTimeStat = StatSource.Get(PixelStreaming2StatNames::TotalEncodeTime);
677 Объявляет — FStat* EncodedFramesPerSecond = StatSource.Get(PixelStreaming2StatNames::EncodedFramesPerSecond);
678 Если (TotalEncodeTimeStat && TotalEncodeTimeStat->GetValue<double>() > 0 && EncodedFramesPerSecond && EncodedFramesPerSecond->GetValue<double>() > 0.0)
681   Объявляет — const double TotalEncodeTimePerSecond = (TotalEncodeTimeStat->GetValue<double>() - TotalEncodeTimeStat->GetPrevValue<double>()) * Period;
682   Объявляет — const double MeanEncodeTimePerFrameMs = TotalEncodeTimePerSecond / EncodedFramesPerSecond->GetValue<double>() * 1000.0;
683   Возвращает FStat({ .Name = PixelStreaming2StatNames::MeanEncodeTime }, MeanEncodeTimePerFrameMs, 2)
685 Возвращает {}
```

<a id="sym-468631"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink::__anonf98683420b02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 689 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink::__anonf98683420b02(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 689–699

```
689 Захват лямбды — []
690 Объявляет — FStat* TotalSendDelayStat = StatSource.Get(PixelStreaming2StatNames::TotalPacketSendDelay);
691 Объявляет — FStat* TotalPacketsSent = StatSource.Get(PixelStreaming2StatNames::PacketsSent);
692 Если (TotalSendDelayStat && TotalSendDelayStat->GetValue<double>() > 0.0 && TotalPacketsSent && TotalPacketsSent->GetValue<double>() > 0.0)
695   Объявляет — const double MeanSendDelayPerFrameMs = (TotalSendDelayStat->GetValue<double>() / TotalPacketsSent->GetValue<double>()) * 1000.0;
696   Возвращает FStat({ .Name = PixelStreaming2StatNames::MeanSendDelay }, MeanSendDelayPerFrameMs, 2)
698 Возвращает {}
```

<a id="sym-468632"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink::__anonf98683420c02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 702 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::FRTPLocalVideoTrackStatsSink::__anonf98683420c02(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 702–713

```
702 Захват лямбды — []
703 Объявляет — FStat* JitterBufferDelayStat = StatSource.Get(PixelStreaming2StatNames::JitterBufferDelay);
704 Объявляет — FStat* FramesReceivedPerSecond = StatSource.Get(PixelStreaming2StatNames::FramesReceivedPerSecond);
705 Если (JitterBufferDelayStat && JitterBufferDelayStat->GetValue<double>() > 0 && FramesReceivedPerSecond && FramesReceivedPerSecond->GetValue<double>() > 0.0)
708   Объявляет — const double TotalJitterBufferDelayPerSecond = (JitterBufferDelayStat->GetValue<double>() - JitterBufferDelayStat->GetPrevValue<double>()) * Period;
709   Объявляет — const double MeanJitterBufferDelayMs = TotalJitterBufferDelayPerSecond / FramesReceivedPerSecond->GetValue<double>() * 1000.0;
710   Возвращает FStat({ .Name = PixelStreaming2StatNames::JitterBufferDelay }, MeanJitterBufferDelayMs, 2)
712 Возвращает {}
```

<a id="sym-468633"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::Process

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 716 · function

```
void UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalVideoTrackStatsSink::Process(const EpicRtcLocalTrackRtpStats & InStats,const FString & PeerId,double SecondsDelta)
```

Границы Ctags · строки 716–844

```
718 Объявляет — FStats* PSStats = FStats::Get();
719 Если (!PSStats)
721   Завершает вызов без значения
724 Перебор — for (TPair<FName, FStat>& Tuple : Stats)
726   Объявляет — FStatVariant NewValue;
727   Если (Tuple.Key == PixelStreaming2StatNames::FirCount)
729     Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._firCount)
731   Иначе
731     Если (Tuple.Key == PixelStreaming2StatNames::PliCount)
733       Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._pliCount)
735     Иначе
735       Если (Tuple.Key == PixelStreaming2StatNames::NackCount)
737         Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._nackCount)
739       Иначе
739         Если (Tuple.Key == PixelStreaming2StatNames::RetransmittedBytesSent)
741           Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._retransmittedBytesSent)
743         Иначе
743           Если (Tuple.Key == PixelStreaming2StatNames::TotalEncodeBytesTarget)
745             Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._totalEncodedBytesTarget)
747           Иначе
747             Если (Tuple.Key == PixelStreaming2StatNames::KeyFramesEncoded)
749               Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._keyFramesEncoded)
751             Иначе
751               Если (Tuple.Key == PixelStreaming2StatNames::FrameWidth)
753                 Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._frameWidth)
755               Иначе
755                 Если (Tuple.Key == PixelStreaming2StatNames::FrameHeight)
757                   Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._frameHeight)
759                 Иначе
759                   Если (Tuple.Key == PixelStreaming2StatNames::HugeFramesSent)
761                     Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._hugeFramesSent)
763                   Иначе
763                     Если (Tuple.Key == PixelStreaming2StatNames::TotalPacketSendDelay)
765                       Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._totalPacketSendDelay)
767                     Иначе
767                       Если (Tuple.Key == PixelStreaming2StatNames::TargetBitrate)
769                         Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._targetBitrate)
771                       Иначе
771                         Если (Tuple.Key == PixelStreaming2StatNames::FramesSent)
773                           Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._framesSent)
775                         Иначе
775                           Если (Tuple.Key == PixelStreaming2StatNames::FramesReceived)
779                           Иначе
779                             Если (Tuple.Key == PixelStreaming2StatNames::BytesSent)
781                               Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._bytesSent)
783                             Иначе
783                               Если (Tuple.Key == PixelStreaming2StatNames::BytesReceived)
787                               Иначе
787                                 Если (Tuple.Key == PixelStreaming2StatNames::QPSum)
789                                   Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._qpSum)
791                                 Иначе
791                                   Если (Tuple.Key == PixelStreaming2StatNames::TotalEncodeTime)
793                                     Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._totalEncodeTime)
795                                   Иначе
795                                     Если (Tuple.Key == PixelStreaming2StatNames::FramesEncoded)
797                                       Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._framesEncoded)
799                                     Иначе
799                                       Если (Tuple.Key == PixelStreaming2StatNames::FramesDecoded)
803                                       Иначе
803                                         Если (Tuple.Key == PixelStreaming2StatNames::EncoderImplementation)
805                                           Записывает в NewValue значение FStatVariant(TInPlaceType<FString>(), ToString(InStats._local._encoderImplementation))
807                                         Иначе
807                                           Если (Tuple.Key == PixelStreaming2StatNames::PacketsSent)
809                                             Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._packetsSent)
811                                           Иначе
811                                             Если (Tuple.Key == PixelStreaming2StatNames::PacketsLost)
813                                               Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._remote._packetsLost)
815                                             Иначе
815                                               Если (Tuple.Key == PixelStreaming2StatNames::Jitter)
817                                                 Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._remote._jitter)
819                                               Иначе
819                                                 Если (Tuple.Key == PixelStreaming2StatNames::RoundTripTime)
821                                                   Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._remote._roundTripTime)
823                                                 Иначе
823                                                   Если (Tuple.Key == PixelStreaming2StatNames::QualityLimitationReason)
825                                                     Записывает в NewValue значение FStatVariant(TInPlaceType<FString>(), ToString(InStats._local._qualityLimitationReason))
827                                                   Иначе
827                                                     Если (Tuple.Key == PixelStreaming2StatNames::Rid)
829                                                       Записывает в NewValue значение FStatVariant(TInPlaceType<FString>(), ToString(InStats._local._rid))
832   Если (NewValue.GetIndex() == FStatVariant::IndexOfType<TYPE_OF_NULLPTR>())
834     Переходит к следующей итерации — continue;
837   Если (Tuple.Value.SetValue(NewValue))
839     Вызывает PSStats->StorePeerStat(PeerId, Category, Tuple.Value)
843 Вызывает PostProcess(PSStats, PeerId, SecondsDelta)
```

<a id="sym-468634"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 849 · function

```
UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink(FName InCategory)
```

Границы Ctags · строки 849–1025

```
853 Вызывает Stats.Add(PixelStreaming2StatNames::FirCount, FStat({ .Name = PixelStreaming2StatNames::FirCount }, 0.f))
854 Вызывает Stats.Add(PixelStreaming2StatNames::PliCount, FStat({ .Name = PixelStreaming2StatNames::PliCount }, 0.f))
855 Вызывает Stats.Add(PixelStreaming2StatNames::NackCount, FStat({ .Name = PixelStreaming2StatNames::NackCount }, 0.f))
856 Вызывает Stats.Add(PixelStreaming2StatNames::RetransmittedBytesSent, FStat({ .Name = PixelStreaming2StatNames::RetransmittedBytesSent }, 0.f))
857 Вызывает Stats.Add(PixelStreaming2StatNames::TotalEncodeBytesTarget, FStat({ .Name = PixelStreaming2StatNames::TotalEncodeBytesTarget }, 0.f))
858 Вызывает Stats.Add(PixelStreaming2StatNames::KeyFramesEncoded, FStat({ .Name = PixelStreaming2StatNames::KeyFramesEncoded }, 0.f))
859 Вызывает Stats.Add(PixelStreaming2StatNames::FrameWidth, FStat({ .Name = PixelStreaming2StatNames::FrameWidth }, 0.f))
860 Вызывает Stats.Add(PixelStreaming2StatNames::FrameHeight, FStat({ .Name = PixelStreaming2StatNames::FrameHeight }, 0.f))
861 Вызывает Stats.Add(PixelStreaming2StatNames::HugeFramesSent, FStat({ .Name = PixelStreaming2StatNames::HugeFramesSent }, 0.f))
862 Вызывает Stats.Add(PixelStreaming2StatNames::PacketsLost, FStat({ .Name = PixelStreaming2StatNames::PacketsLost }, 0.f))
863 Вызывает Stats.Add(PixelStreaming2StatNames::Jitter, FStat({ .Name = PixelStreaming2StatNames::Jitter }, 0.f))
864 Вызывает Stats.Add(PixelStreaming2StatNames::RoundTripTime, FStat({ .Name = PixelStreaming2StatNames::RoundTripTime }, 0.f))
867 Вызывает Stats.Add(PixelStreaming2StatNames::TargetBitrate, FStat({ .Name = PixelStreaming2StatNames::TargetBitrate, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
868 Вызывает Stats.Add(PixelStreaming2StatNames::FramesSent, FStat({ .Name = PixelStreaming2StatNames::FramesSent, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
869 Вызывает Stats.Add(PixelStreaming2StatNames::FramesReceived, FStat({ .Name = PixelStreaming2StatNames::FramesReceived, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
870 Вызывает Stats.Add(PixelStreaming2StatNames::BytesSent, FStat({ .Name = PixelStreaming2StatNames::BytesSent, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
871 Вызывает Stats.Add(PixelStreaming2StatNames::BytesReceived, FStat({ .Name = PixelStreaming2StatNames::BytesReceived, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
872 Вызывает Stats.Add(PixelStreaming2StatNames::QPSum, FStat({ .Name = PixelStreaming2StatNames::QPSum, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
873 Вызывает Stats.Add(PixelStreaming2StatNames::TotalEncodeTime, FStat({ .Name = PixelStreaming2StatNames::TotalEncodeTime, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
874 Вызывает Stats.Add(PixelStreaming2StatNames::FramesEncoded, FStat({ .Name = PixelStreaming2StatNames::FramesEncoded, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
875 Вызывает Stats.Add(PixelStreaming2StatNames::FramesDecoded, FStat({ .Name = PixelStreaming2StatNames::FramesDecoded, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
876 Вызывает Stats.Add(PixelStreaming2StatNames::TotalPacketSendDelay, FStat({ .Name = PixelStreaming2StatNames::TotalPacketSendDelay, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
880 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* FramesSentStat = StatSource.Get(PixelStreaming2StatNames::FramesSent); if (FramesSentStat && FramesSentStat->GetValue<double>() > 0) { const double FramesSentPerSecond = (FramesSentStat->GetValue<double>() - FramesSentStat->GetPrevValue<double>()) * Period; return FStat({ .Name = PixelStreaming2StatNames::FramesSentPerSecond, .DisplayFlags = static_cast<EDisplayFlags>(EDisplayFlags::TEXT | EDisplayFlags::GRAPH) }, FramesSentPerSecond); } return {}; })
891 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* FramesReceivedStat = StatSource.Get(PixelStreaming2StatNames::FramesReceived); if (FramesReceivedStat && FramesReceivedStat->GetValue<double>() > 0) { const double FramesReceivedPerSecond = (FramesReceivedStat->GetValue<double>() - FramesReceivedStat->GetPrevValue<double>()) * Period; return FStat({ .Name = PixelStreaming2StatNames::FramesReceivedPerSecond }, FramesReceivedPerSecond); } return {}; })
902 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* BytesSentStat = StatSource.Get(PixelStreaming2StatNames::BytesSent); if (BytesSentStat && BytesSentStat->GetValue<double>() > 0) { const double BytesSentPerSecond = (BytesSentStat->GetValue<double>() - BytesSentStat->GetPrevValue<double>()) * Period; const double MegabitsPerSecond = BytesSentPerSecond / 1'000'000.0 * 8.0; return FStat({ .Name = PixelStreaming2StatNames::BitrateMegabits }, MegabitsPerSecond, 2); } return {}; })
914 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* BytesSentStat = StatSource.Get(PixelStreaming2StatNames::BytesSent); if (BytesSentStat && BytesSentStat->GetValue<double>() > 0) { const double BytesSentPerSecond = (BytesSentStat->GetValue<double>() - BytesSentStat->GetPrevValue<double>()) * Period; const double BitsPerSecond = BytesSentPerSecond * 8.0; return FStat({ .Name = PixelStreaming2StatNames::Bitrate, .DisplayFlags = EDisplayFlags::HIDDEN }, BitsPerSecond); } return {}; })
926 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* TargetBpsStats = StatSource.Get(PixelStreaming2StatNames::TargetBitrate); if (TargetBpsStats && TargetBpsStats->GetValue<double>() > 0) { const double TargetBps = (TargetBpsStats->GetValue<double>() + TargetBpsStats->GetPrevValue<double>()) * 0.5f; const double MegabitsPerSecond = TargetBps / 1'000'000.0; return FStat({ .Name = PixelStreaming2StatNames::TargetBitrateMegabits }, MegabitsPerSecond, 2); } return {}; })
938 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* BytesReceivedStat = StatSource.Get(PixelStreaming2StatNames::BytesReceived); if (BytesReceivedStat && BytesReceivedStat->GetValue<double>() > 0) { const double BytesReceivedPerSecond = (BytesReceivedStat->GetValue<double>() - BytesReceivedStat->GetPrevValue<double>()) * Period; const double MegabitsPerSecond = BytesReceivedPerSecond / 1000.0 * 8.0; return FStat({ .Name = PixelStreaming2StatNames::Bitrate }, MegabitsPerSecond, 2); } return {}; })
950 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* EncodedFramesStat = StatSource.Get(PixelStreaming2StatNames::FramesEncoded); if (EncodedFramesStat && EncodedFramesStat->GetValue<double>() > 0) { const double EncodedFramesPerSecond = (EncodedFramesStat->GetValue<double>() - EncodedFramesStat->GetPrevValue<double>()) * Period; return FStat({ .Name = PixelStreaming2StatNames::EncodedFramesPerSecond }, EncodedFramesPerSecond); } return {}; })
961 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* DecodedFramesStat = StatSource.Get(PixelStreaming2StatNames::FramesDecoded); if (DecodedFramesStat && DecodedFramesStat->GetValue<double>() > 0) { const double DecodedFramesPerSecond = (DecodedFramesStat->GetValue<double>() - DecodedFramesStat->GetPrevValue<double>()) * Period; return FStat({ .Name = PixelStreaming2StatNames::DecodedFramesPerSecond }, DecodedFramesPerSecond); } return {}; })
972 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* QPSumStat = StatSource.Get(PixelStreaming2StatNames::QPSum); FStat* EncodedFramesPerSecond = StatSource.Get(PixelStreaming2StatNames::EncodedFramesPerSecond); if (QPSumStat && QPSumStat->GetValue<double>() > 0 && EncodedFramesPerSecond && EncodedFramesPerSecond->GetValue<double>() > 0.0) { const double QPSumDeltaPerSecond = (QPSumStat->GetValue<double>() - QPSumStat->GetPrevValue<double>()) * Period; const double MeanQPPerFrame = QPSumDeltaPerSecond / EncodedFramesPerSecond->GetValue<double>(); return FStat({ .Name = PixelStreaming2StatNames::MeanQPPerSecond }, MeanQPPerFrame); } return {}; })
986 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* TotalEncodeTimeStat = StatSource.Get(PixelStreaming2StatNames::TotalEncodeTime); FStat* EncodedFramesPerSecond = StatSource.Get(PixelStreaming2StatNames::EncodedFramesPerSecond); if (TotalEncodeTimeStat && TotalEncodeTimeStat->GetValue<double>() > 0 && EncodedFramesPerSecond && EncodedFramesPerSecond->GetValue<double>() > 0.0) { const double TotalEncodeTimePerSecond = (TotalEncodeTimeStat->GetValue<double>() - TotalEncodeTimeStat->GetPrevValue<double>()) * Period; const double MeanEncodeTimePerFrameMs = TotalEncodeTimePerSecond / EncodedFramesPerSecond->GetValue<double>() * 1000.0; return FStat({ .Name = PixelStreaming2StatNames::MeanEncodeTime }, MeanEncodeTimePerFrameMs, 2); } return {}; })
1000 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* TotalSendDelayStat = StatSource.Get(PixelStreaming2StatNames::TotalPacketSendDelay); FStat* TotalPacketsSent = StatSource.Get(PixelStreaming2StatNames::PacketsSent); if (TotalSendDelayStat && TotalSendDelayStat->GetValue<double>() > 0.0 && TotalPacketsSent && TotalPacketsSent->GetValue<double>() > 0.0) { const double MeanSendDelayPerFrameMs = (TotalSendDelayStat->GetValue<double>() / TotalPacketsSent->GetValue<double>()) * 1000.0; return FStat({ .Name = PixelStreaming2StatNames::MeanSendDelay }, MeanSendDelayPerFrameMs, 2); } return {}; })
1013 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* JitterBufferDelayStat = StatSource.Get(PixelStreaming2StatNames::JitterBufferDelay); FStat* FramesReceivedPerSecond = StatSource.Get(PixelStreaming2StatNames::FramesReceivedPerSecond); if (JitterBufferDelayStat && JitterBufferDelayStat->GetValue<double>() > 0 && FramesReceivedPerSecond && FramesReceivedPerSecond->GetValue<double>() > 0.0) { const double TotalJitterBufferDelayPerSecond = (JitterBufferDelayStat->GetValue<double>() - JitterBufferDelayStat->GetPrevValue<double>()) * Period; const double MeanJitterBufferDelayMs = TotalJitterBufferDelayPerSecond / FramesReceivedPerSecond->GetValue<double>() * 1000.0; return FStat({ .Name = PixelStreaming2StatNames::JitterBufferDelay }, MeanJitterBufferDelayMs, 2); } return {}; })
```

<a id="sym-468635"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink::__anonf98683420d02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 880 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink::__anonf98683420d02(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 880–888

```
880 Захват лямбды — []
881 Объявляет — FStat* FramesSentStat = StatSource.Get(PixelStreaming2StatNames::FramesSent);
882 Если (FramesSentStat && FramesSentStat->GetValue<double>() > 0)
884   Объявляет — const double FramesSentPerSecond = (FramesSentStat->GetValue<double>() - FramesSentStat->GetPrevValue<double>()) * Period;
885   Возвращает FStat({ .Name = PixelStreaming2StatNames::FramesSentPerSecond, .DisplayFlags = static_cast<EDisplayFlags>(EDisplayFlags::TEXT | EDisplayFlags::GRAPH) }, FramesSentPerSecond)
887 Возвращает {}
```

<a id="sym-468636"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink::__anonf98683420e02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 891 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink::__anonf98683420e02(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 891–899

```
891 Захват лямбды — []
892 Объявляет — FStat* FramesReceivedStat = StatSource.Get(PixelStreaming2StatNames::FramesReceived);
893 Если (FramesReceivedStat && FramesReceivedStat->GetValue<double>() > 0)
895   Объявляет — const double FramesReceivedPerSecond = (FramesReceivedStat->GetValue<double>() - FramesReceivedStat->GetPrevValue<double>()) * Period;
896   Возвращает FStat({ .Name = PixelStreaming2StatNames::FramesReceivedPerSecond }, FramesReceivedPerSecond)
898 Возвращает {}
```

<a id="sym-468637"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink::__anonf98683420f02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 902 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink::__anonf98683420f02(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 902–911

```
902 Захват лямбды — []
903 Объявляет — FStat* BytesSentStat = StatSource.Get(PixelStreaming2StatNames::BytesSent);
904 Если (BytesSentStat && BytesSentStat->GetValue<double>() > 0)
906   Объявляет — const double BytesSentPerSecond = (BytesSentStat->GetValue<double>() - BytesSentStat->GetPrevValue<double>()) * Period;
907   Объявляет — const double MegabitsPerSecond = BytesSentPerSecond / 1'000'000.0 * 8.0;
908   Возвращает FStat({ .Name = PixelStreaming2StatNames::BitrateMegabits }, MegabitsPerSecond, 2)
910 Возвращает {}
```

<a id="sym-468638"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink::__anonf98683421002

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 914 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink::__anonf98683421002(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 914–923

```
914 Захват лямбды — []
915 Объявляет — FStat* BytesSentStat = StatSource.Get(PixelStreaming2StatNames::BytesSent);
916 Если (BytesSentStat && BytesSentStat->GetValue<double>() > 0)
918   Объявляет — const double BytesSentPerSecond = (BytesSentStat->GetValue<double>() - BytesSentStat->GetPrevValue<double>()) * Period;
919   Объявляет — const double BitsPerSecond = BytesSentPerSecond * 8.0;
920   Возвращает FStat({ .Name = PixelStreaming2StatNames::Bitrate, .DisplayFlags = EDisplayFlags::HIDDEN }, BitsPerSecond)
922 Возвращает {}
```

<a id="sym-468639"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink::__anonf98683421102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 926 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink::__anonf98683421102(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 926–935

```
926 Захват лямбды — []
927 Объявляет — FStat* TargetBpsStats = StatSource.Get(PixelStreaming2StatNames::TargetBitrate);
928 Если (TargetBpsStats && TargetBpsStats->GetValue<double>() > 0)
930   Объявляет — const double TargetBps = (TargetBpsStats->GetValue<double>() + TargetBpsStats->GetPrevValue<double>()) * 0.5f;
931   Объявляет — const double MegabitsPerSecond = TargetBps / 1'000'000.0;
932   Возвращает FStat({ .Name = PixelStreaming2StatNames::TargetBitrateMegabits }, MegabitsPerSecond, 2)
934 Возвращает {}
```

<a id="sym-468640"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink::__anonf98683421202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 938 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink::__anonf98683421202(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 938–947

```
938 Захват лямбды — []
939 Объявляет — FStat* BytesReceivedStat = StatSource.Get(PixelStreaming2StatNames::BytesReceived);
940 Если (BytesReceivedStat && BytesReceivedStat->GetValue<double>() > 0)
942   Объявляет — const double BytesReceivedPerSecond = (BytesReceivedStat->GetValue<double>() - BytesReceivedStat->GetPrevValue<double>()) * Period;
943   Объявляет — const double MegabitsPerSecond = BytesReceivedPerSecond / 1000.0 * 8.0;
944   Возвращает FStat({ .Name = PixelStreaming2StatNames::Bitrate }, MegabitsPerSecond, 2)
946 Возвращает {}
```

<a id="sym-468641"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink::__anonf98683421302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 950 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink::__anonf98683421302(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 950–958

```
950 Захват лямбды — []
951 Объявляет — FStat* EncodedFramesStat = StatSource.Get(PixelStreaming2StatNames::FramesEncoded);
952 Если (EncodedFramesStat && EncodedFramesStat->GetValue<double>() > 0)
954   Объявляет — const double EncodedFramesPerSecond = (EncodedFramesStat->GetValue<double>() - EncodedFramesStat->GetPrevValue<double>()) * Period;
955   Возвращает FStat({ .Name = PixelStreaming2StatNames::EncodedFramesPerSecond }, EncodedFramesPerSecond)
957 Возвращает {}
```

<a id="sym-468642"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink::__anonf98683421402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 961 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink::__anonf98683421402(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 961–969

```
961 Захват лямбды — []
962 Объявляет — FStat* DecodedFramesStat = StatSource.Get(PixelStreaming2StatNames::FramesDecoded);
963 Если (DecodedFramesStat && DecodedFramesStat->GetValue<double>() > 0)
965   Объявляет — const double DecodedFramesPerSecond = (DecodedFramesStat->GetValue<double>() - DecodedFramesStat->GetPrevValue<double>()) * Period;
966   Возвращает FStat({ .Name = PixelStreaming2StatNames::DecodedFramesPerSecond }, DecodedFramesPerSecond)
968 Возвращает {}
```

<a id="sym-468643"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink::__anonf98683421502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 972 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink::__anonf98683421502(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 972–983

```
972 Захват лямбды — []
973 Объявляет — FStat* QPSumStat = StatSource.Get(PixelStreaming2StatNames::QPSum);
974 Объявляет — FStat* EncodedFramesPerSecond = StatSource.Get(PixelStreaming2StatNames::EncodedFramesPerSecond);
975 Если (QPSumStat && QPSumStat->GetValue<double>() > 0 && EncodedFramesPerSecond && EncodedFramesPerSecond->GetValue<double>() > 0.0)
978   Объявляет — const double QPSumDeltaPerSecond = (QPSumStat->GetValue<double>() - QPSumStat->GetPrevValue<double>()) * Period;
979   Объявляет — const double MeanQPPerFrame = QPSumDeltaPerSecond / EncodedFramesPerSecond->GetValue<double>();
980   Возвращает FStat({ .Name = PixelStreaming2StatNames::MeanQPPerSecond }, MeanQPPerFrame)
982 Возвращает {}
```

<a id="sym-468644"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink::__anonf98683421602

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 986 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink::__anonf98683421602(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 986–997

```
986 Захват лямбды — []
987 Объявляет — FStat* TotalEncodeTimeStat = StatSource.Get(PixelStreaming2StatNames::TotalEncodeTime);
988 Объявляет — FStat* EncodedFramesPerSecond = StatSource.Get(PixelStreaming2StatNames::EncodedFramesPerSecond);
989 Если (TotalEncodeTimeStat && TotalEncodeTimeStat->GetValue<double>() > 0 && EncodedFramesPerSecond && EncodedFramesPerSecond->GetValue<double>() > 0.0)
992   Объявляет — const double TotalEncodeTimePerSecond = (TotalEncodeTimeStat->GetValue<double>() - TotalEncodeTimeStat->GetPrevValue<double>()) * Period;
993   Объявляет — const double MeanEncodeTimePerFrameMs = TotalEncodeTimePerSecond / EncodedFramesPerSecond->GetValue<double>() * 1000.0;
994   Возвращает FStat({ .Name = PixelStreaming2StatNames::MeanEncodeTime }, MeanEncodeTimePerFrameMs, 2)
996 Возвращает {}
```

<a id="sym-468645"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink::__anonf98683421702

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1000 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink::__anonf98683421702(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 1000–1010

```
1000 Захват лямбды — []
1001 Объявляет — FStat* TotalSendDelayStat = StatSource.Get(PixelStreaming2StatNames::TotalPacketSendDelay);
1002 Объявляет — FStat* TotalPacketsSent = StatSource.Get(PixelStreaming2StatNames::PacketsSent);
1003 Если (TotalSendDelayStat && TotalSendDelayStat->GetValue<double>() > 0.0 && TotalPacketsSent && TotalPacketsSent->GetValue<double>() > 0.0)
1006   Объявляет — const double MeanSendDelayPerFrameMs = (TotalSendDelayStat->GetValue<double>() / TotalPacketsSent->GetValue<double>()) * 1000.0;
1007   Возвращает FStat({ .Name = PixelStreaming2StatNames::MeanSendDelay }, MeanSendDelayPerFrameMs, 2)
1009 Возвращает {}
```

<a id="sym-468646"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink::__anonf98683421802

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1013 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::FRTPLocalAudioTrackStatsSink::__anonf98683421802(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 1013–1024

```
1013 Захват лямбды — []
1014 Объявляет — FStat* JitterBufferDelayStat = StatSource.Get(PixelStreaming2StatNames::JitterBufferDelay);
1015 Объявляет — FStat* FramesReceivedPerSecond = StatSource.Get(PixelStreaming2StatNames::FramesReceivedPerSecond);
1016 Если (JitterBufferDelayStat && JitterBufferDelayStat->GetValue<double>() > 0 && FramesReceivedPerSecond && FramesReceivedPerSecond->GetValue<double>() > 0.0)
1019   Объявляет — const double TotalJitterBufferDelayPerSecond = (JitterBufferDelayStat->GetValue<double>() - JitterBufferDelayStat->GetPrevValue<double>()) * Period;
1020   Объявляет — const double MeanJitterBufferDelayMs = TotalJitterBufferDelayPerSecond / FramesReceivedPerSecond->GetValue<double>() * 1000.0;
1021   Возвращает FStat({ .Name = PixelStreaming2StatNames::JitterBufferDelay }, MeanJitterBufferDelayMs, 2)
1023 Возвращает {}
```

<a id="sym-468647"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::Process

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1027 · function

```
void UE::PixelStreaming2::FRTCStatsCollector::FRTPLocalAudioTrackStatsSink::Process(const EpicRtcLocalTrackRtpStats & InStats,const FString & PeerId,double SecondsDelta)
```

Границы Ctags · строки 1027–1075

```
1029 Объявляет — FStats* PSStats = FStats::Get();
1030 Если (!PSStats)
1032   Завершает вызов без значения
1035 Перебор — for (TPair<FName, FStat>& Tuple : Stats)
1037   Объявляет — FStatVariant NewValue;
1038   Если (Tuple.Key == PixelStreaming2StatNames::TotalPacketSendDelay)
1040     Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._totalPacketSendDelay)
1042   Иначе
1042     Если (Tuple.Key == PixelStreaming2StatNames::TargetBitrate)
1044       Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._targetBitrate)
1046     Иначе
1046       Если (Tuple.Key == PixelStreaming2StatNames::BytesSent)
1048         Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._bytesSent)
1050       Иначе
1050         Если (Tuple.Key == PixelStreaming2StatNames::PacketsLost)
1052           Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._remote._packetsLost)
1054         Иначе
1054           Если (Tuple.Key == PixelStreaming2StatNames::Jitter)
1056             Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._remote._jitter)
1058           Иначе
1058             Если (Tuple.Key == PixelStreaming2StatNames::RoundTripTime)
1060               Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._remote._roundTripTime)
1063   Если (NewValue.GetIndex() == FStatVariant::IndexOfType<TYPE_OF_NULLPTR>())
1065     Переходит к следующей итерации — continue;
1068   Если (Tuple.Value.SetValue(NewValue))
1070     Вызывает PSStats->StorePeerStat(PeerId, Category, Tuple.Value)
1074 Вызывает PostProcess(PSStats, PeerId, SecondsDelta)
```

<a id="sym-468648"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1080 · function

```
UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink(FName InCategory)
```

Границы Ctags · строки 1080–1258

```
1084 Вызывает Stats.Add(PixelStreaming2StatNames::FirCount, FStat({ .Name = PixelStreaming2StatNames::FirCount }, 0.f))
1085 Вызывает Stats.Add(PixelStreaming2StatNames::PliCount, FStat({ .Name = PixelStreaming2StatNames::PliCount }, 0.f))
1086 Вызывает Stats.Add(PixelStreaming2StatNames::NackCount, FStat({ .Name = PixelStreaming2StatNames::NackCount }, 0.f))
1087 Вызывает Stats.Add(PixelStreaming2StatNames::RetransmittedBytesReceived, FStat({ .Name = PixelStreaming2StatNames::RetransmittedBytesReceived }, 0.f))
1088 Вызывает Stats.Add(PixelStreaming2StatNames::RetransmittedPacketsReceived, FStat({ .Name = PixelStreaming2StatNames::RetransmittedPacketsReceived }, 0.f))
1089 Вызывает Stats.Add(PixelStreaming2StatNames::TotalEncodeBytesTarget, FStat({ .Name = PixelStreaming2StatNames::TotalEncodeBytesTarget }, 0.f))
1090 Вызывает Stats.Add(PixelStreaming2StatNames::KeyFramesDecoded, FStat({ .Name = PixelStreaming2StatNames::KeyFramesDecoded }, 0.f))
1091 Вызывает Stats.Add(PixelStreaming2StatNames::FrameWidth, FStat({ .Name = PixelStreaming2StatNames::FrameWidth }, 0.f))
1092 Вызывает Stats.Add(PixelStreaming2StatNames::FrameHeight, FStat({ .Name = PixelStreaming2StatNames::FrameHeight }, 0.f))
1093 Вызывает Stats.Add(PixelStreaming2StatNames::HugeFramesSent, FStat({ .Name = PixelStreaming2StatNames::HugeFramesSent }, 0.f))
1094 Вызывает Stats.Add(PixelStreaming2StatNames::PacketsLost, FStat({ .Name = PixelStreaming2StatNames::PacketsLost }, 0.f))
1095 Вызывает Stats.Add(PixelStreaming2StatNames::Jitter, FStat({ .Name = PixelStreaming2StatNames::Jitter }, 0.f))
1096 Вызывает Stats.Add(PixelStreaming2StatNames::RoundTripTime, FStat({ .Name = PixelStreaming2StatNames::RoundTripTime }, 0.f))
1097 Вызывает Stats.Add(PixelStreaming2StatNames::DecoderImplementation, FStat({ .Name = PixelStreaming2StatNames::DecoderImplementation }, FString(TEXT(""))))
1100 Вызывает Stats.Add(PixelStreaming2StatNames::TargetBitrate, FStat({ .Name = PixelStreaming2StatNames::TargetBitrate, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
1101 Вызывает Stats.Add(PixelStreaming2StatNames::FramesSent, FStat({ .Name = PixelStreaming2StatNames::FramesSent, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
1102 Вызывает Stats.Add(PixelStreaming2StatNames::FramesReceived, FStat({ .Name = PixelStreaming2StatNames::FramesReceived, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
1103 Вызывает Stats.Add(PixelStreaming2StatNames::BytesSent, FStat({ .Name = PixelStreaming2StatNames::BytesSent, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
1104 Вызывает Stats.Add(PixelStreaming2StatNames::BytesReceived, FStat({ .Name = PixelStreaming2StatNames::BytesReceived, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
1105 Вызывает Stats.Add(PixelStreaming2StatNames::QPSum, FStat({ .Name = PixelStreaming2StatNames::QPSum, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
1106 Вызывает Stats.Add(PixelStreaming2StatNames::TotalEncodeTime, FStat({ .Name = PixelStreaming2StatNames::TotalEncodeTime, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
1107 Вызывает Stats.Add(PixelStreaming2StatNames::FramesEncoded, FStat({ .Name = PixelStreaming2StatNames::FramesEncoded, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
1108 Вызывает Stats.Add(PixelStreaming2StatNames::FramesDecoded, FStat({ .Name = PixelStreaming2StatNames::FramesDecoded, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
1109 Вызывает Stats.Add(PixelStreaming2StatNames::TotalPacketSendDelay, FStat({ .Name = PixelStreaming2StatNames::TotalPacketSendDelay, .DisplayFlags = EDisplayFlags::HIDDEN }, 0.f))
1113 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* FramesSentStat = StatSource.Get(PixelStreaming2StatNames::FramesSent); if (FramesSentStat && FramesSentStat->GetValue<double>() > 0) { const double FramesSentPerSecond = (FramesSentStat->GetValue<double>() - FramesSentStat->GetPrevValue<double>()) * Period; return FStat({ .Name = PixelStreaming2StatNames::FramesSentPerSecond, .DisplayFlags = static_cast<EDisplayFlags>(EDisplayFlags::TEXT | EDisplayFlags::GRAPH) }, FramesSentPerSecond); } return {}; })
1124 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* FramesReceivedStat = StatSource.Get(PixelStreaming2StatNames::FramesReceived); if (FramesReceivedStat && FramesReceivedStat->GetValue<double>() > 0) { const double FramesReceivedPerSecond = (FramesReceivedStat->GetValue<double>() - FramesReceivedStat->GetPrevValue<double>()) * Period; return FStat({ .Name = PixelStreaming2StatNames::FramesReceivedPerSecond }, FramesReceivedPerSecond); } return {}; })
1135 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* BytesSentStat = StatSource.Get(PixelStreaming2StatNames::BytesSent); if (BytesSentStat && BytesSentStat->GetValue<double>() > 0) { const double BytesSentPerSecond = (BytesSentStat->GetValue<double>() - BytesSentStat->GetPrevValue<double>()) * Period; const double MegabitsPerSecond = BytesSentPerSecond / 1'000'000.0 * 8.0; return FStat({ .Name = PixelStreaming2StatNames::BitrateMegabits }, MegabitsPerSecond, 2); } return {}; })
1147 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* BytesSentStat = StatSource.Get(PixelStreaming2StatNames::BytesSent); if (BytesSentStat && BytesSentStat->GetValue<double>() > 0) { const double BytesSentPerSecond = (BytesSentStat->GetValue<double>() - BytesSentStat->GetPrevValue<double>()) * Period; const double BitsPerSecond = BytesSentPerSecond * 8.0; return FStat({ .Name = PixelStreaming2StatNames::Bitrate, .DisplayFlags = EDisplayFlags::HIDDEN }, BitsPerSecond); } return {}; })
1159 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* TargetBpsStats = StatSource.Get(PixelStreaming2StatNames::TargetBitrate); if (TargetBpsStats && TargetBpsStats->GetValue<double>() > 0) { const double TargetBps = (TargetBpsStats->GetValue<double>() + TargetBpsStats->GetPrevValue<double>()) * 0.5f; const double MegabitsPerSecond = TargetBps / 1'000'000.0; return FStat({ .Name = PixelStreaming2StatNames::TargetBitrateMegabits }, MegabitsPerSecond, 2); } return {}; })
1171 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* BytesReceivedStat = StatSource.Get(PixelStreaming2StatNames::BytesReceived); if (BytesReceivedStat && BytesReceivedStat->GetValue<double>() > 0) { const double BytesReceivedPerSecond = (BytesReceivedStat->GetValue<double>() - BytesReceivedStat->GetPrevValue<double>()) * Period; const double MegabitsPerSecond = BytesReceivedPerSecond / 1000.0 * 8.0; return FStat({ .Name = PixelStreaming2StatNames::Bitrate }, MegabitsPerSecond, 2); } return {}; })
1183 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* EncodedFramesStat = StatSource.Get(PixelStreaming2StatNames::FramesEncoded); if (EncodedFramesStat && EncodedFramesStat->GetValue<double>() > 0) { const double EncodedFramesPerSecond = (EncodedFramesStat->GetValue<double>() - EncodedFramesStat->GetPrevValue<double>()) * Period; return FStat({ .Name = PixelStreaming2StatNames::EncodedFramesPerSecond }, EncodedFramesPerSecond); } return {}; })
1194 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* DecodedFramesStat = StatSource.Get(PixelStreaming2StatNames::FramesDecoded); if (DecodedFramesStat && DecodedFramesStat->GetValue<double>() > 0) { const double DecodedFramesPerSecond = (DecodedFramesStat->GetValue<double>() - DecodedFramesStat->GetPrevValue<double>()) * Period; return FStat({ .Name = PixelStreaming2StatNames::DecodedFramesPerSecond }, DecodedFramesPerSecond); } return {}; })
1205 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* QPSumStat = StatSource.Get(PixelStreaming2StatNames::QPSum); FStat* EncodedFramesPerSecond = StatSource.Get(PixelStreaming2StatNames::EncodedFramesPerSecond); if (QPSumStat && QPSumStat->GetValue<double>() > 0 && EncodedFramesPerSecond && EncodedFramesPerSecond->GetValue<double>() > 0.0) { const double QPSumDeltaPerSecond = (QPSumStat->GetValue<double>() - QPSumStat->GetPrevValue<double>()) * Period; const double MeanQPPerFrame = QPSumDeltaPerSecond / EncodedFramesPerSecond->GetValue<double>(); return FStat({ .Name = PixelStreaming2StatNames::MeanQPPerSecond }, MeanQPPerFrame); } return {}; })
1219 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* TotalEncodeTimeStat = StatSource.Get(PixelStreaming2StatNames::TotalEncodeTime); FStat* EncodedFramesPerSecond = StatSource.Get(PixelStreaming2StatNames::EncodedFramesPerSecond); if (TotalEncodeTimeStat && TotalEncodeTimeStat->GetValue<double>() > 0 && EncodedFramesPerSecond && EncodedFramesPerSecond->GetValue<double>() > 0.0) { const double TotalEncodeTimePerSecond = (TotalEncodeTimeStat->GetValue<double>() - TotalEncodeTimeStat->GetPrevValue<double>()) * Period; const double MeanEncodeTimePerFrameMs = TotalEncodeTimePerSecond / EncodedFramesPerSecond->GetValue<double>() * 1000.0; return FStat({ .Name = PixelStreaming2StatNames::MeanEncodeTime }, MeanEncodeTimePerFrameMs, 2); } return {}; })
1233 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* TotalSendDelayStat = StatSource.Get(PixelStreaming2StatNames::TotalPacketSendDelay); FStat* TotalPacketsSent = StatSource.Get(PixelStreaming2StatNames::PacketsSent); if (TotalSendDelayStat && TotalSendDelayStat->GetValue<double>() > 0.0 && TotalPacketsSent && TotalPacketsSent->GetValue<double>() > 0.0) { const double MeanSendDelayPerFrameMs = (TotalSendDelayStat->GetValue<double>() / TotalPacketsSent->GetValue<double>()) * 1000.0; return FStat({ .Name = PixelStreaming2StatNames::MeanSendDelay }, MeanSendDelayPerFrameMs, 2); } return {}; })
1246 Вызывает Calculators.Add([](FStatsSink& StatSource, double Period) -> TOptional<FStat> { FStat* JitterBufferDelayStat = StatSource.Get(PixelStreaming2StatNames::JitterBufferDelay); FStat* FramesReceivedPerSecond = StatSource.Get(PixelStreaming2StatNames::FramesReceivedPerSecond); if (JitterBufferDelayStat && JitterBufferDelayStat->GetValue<double>() > 0 && FramesReceivedPerSecond && FramesReceivedPerSecond->GetValue<double>() > 0.0) { const double TotalJitterBufferDelayPerSecond = (JitterBufferDelayStat->GetValue<double>() - JitterBufferDelayStat->GetPrevValue<double>()) * Period; const double MeanJitterBufferDelayMs = TotalJitterBufferDelayPerSecond / FramesReceivedPerSecond->GetValue<double>() * 1000.0; return FStat({ .Name = PixelStreaming2StatNames::JitterBufferDelay }, MeanJitterBufferDelayMs, 2); } return {}; })
```

<a id="sym-468649"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink::__anonf98683421902

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1113 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink::__anonf98683421902(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 1113–1121

```
1113 Захват лямбды — []
1114 Объявляет — FStat* FramesSentStat = StatSource.Get(PixelStreaming2StatNames::FramesSent);
1115 Если (FramesSentStat && FramesSentStat->GetValue<double>() > 0)
1117   Объявляет — const double FramesSentPerSecond = (FramesSentStat->GetValue<double>() - FramesSentStat->GetPrevValue<double>()) * Period;
1118   Возвращает FStat({ .Name = PixelStreaming2StatNames::FramesSentPerSecond, .DisplayFlags = static_cast<EDisplayFlags>(EDisplayFlags::TEXT | EDisplayFlags::GRAPH) }, FramesSentPerSecond)
1120 Возвращает {}
```

<a id="sym-468650"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink::__anonf98683421a02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1124 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink::__anonf98683421a02(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 1124–1132

```
1124 Захват лямбды — []
1125 Объявляет — FStat* FramesReceivedStat = StatSource.Get(PixelStreaming2StatNames::FramesReceived);
1126 Если (FramesReceivedStat && FramesReceivedStat->GetValue<double>() > 0)
1128   Объявляет — const double FramesReceivedPerSecond = (FramesReceivedStat->GetValue<double>() - FramesReceivedStat->GetPrevValue<double>()) * Period;
1129   Возвращает FStat({ .Name = PixelStreaming2StatNames::FramesReceivedPerSecond }, FramesReceivedPerSecond)
1131 Возвращает {}
```

<a id="sym-468651"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink::__anonf98683421b02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1135 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink::__anonf98683421b02(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 1135–1144

```
1135 Захват лямбды — []
1136 Объявляет — FStat* BytesSentStat = StatSource.Get(PixelStreaming2StatNames::BytesSent);
1137 Если (BytesSentStat && BytesSentStat->GetValue<double>() > 0)
1139   Объявляет — const double BytesSentPerSecond = (BytesSentStat->GetValue<double>() - BytesSentStat->GetPrevValue<double>()) * Period;
1140   Объявляет — const double MegabitsPerSecond = BytesSentPerSecond / 1'000'000.0 * 8.0;
1141   Возвращает FStat({ .Name = PixelStreaming2StatNames::BitrateMegabits }, MegabitsPerSecond, 2)
1143 Возвращает {}
```

<a id="sym-468652"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink::__anonf98683421c02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1147 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink::__anonf98683421c02(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 1147–1156

```
1147 Захват лямбды — []
1148 Объявляет — FStat* BytesSentStat = StatSource.Get(PixelStreaming2StatNames::BytesSent);
1149 Если (BytesSentStat && BytesSentStat->GetValue<double>() > 0)
1151   Объявляет — const double BytesSentPerSecond = (BytesSentStat->GetValue<double>() - BytesSentStat->GetPrevValue<double>()) * Period;
1152   Объявляет — const double BitsPerSecond = BytesSentPerSecond * 8.0;
1153   Возвращает FStat({ .Name = PixelStreaming2StatNames::Bitrate, .DisplayFlags = EDisplayFlags::HIDDEN }, BitsPerSecond)
1155 Возвращает {}
```

<a id="sym-468653"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink::__anonf98683421d02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1159 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink::__anonf98683421d02(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 1159–1168

```
1159 Захват лямбды — []
1160 Объявляет — FStat* TargetBpsStats = StatSource.Get(PixelStreaming2StatNames::TargetBitrate);
1161 Если (TargetBpsStats && TargetBpsStats->GetValue<double>() > 0)
1163   Объявляет — const double TargetBps = (TargetBpsStats->GetValue<double>() + TargetBpsStats->GetPrevValue<double>()) * 0.5f;
1164   Объявляет — const double MegabitsPerSecond = TargetBps / 1'000'000.0;
1165   Возвращает FStat({ .Name = PixelStreaming2StatNames::TargetBitrateMegabits }, MegabitsPerSecond, 2)
1167 Возвращает {}
```

<a id="sym-468654"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink::__anonf98683421e02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1171 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink::__anonf98683421e02(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 1171–1180

```
1171 Захват лямбды — []
1172 Объявляет — FStat* BytesReceivedStat = StatSource.Get(PixelStreaming2StatNames::BytesReceived);
1173 Если (BytesReceivedStat && BytesReceivedStat->GetValue<double>() > 0)
1175   Объявляет — const double BytesReceivedPerSecond = (BytesReceivedStat->GetValue<double>() - BytesReceivedStat->GetPrevValue<double>()) * Period;
1176   Объявляет — const double MegabitsPerSecond = BytesReceivedPerSecond / 1000.0 * 8.0;
1177   Возвращает FStat({ .Name = PixelStreaming2StatNames::Bitrate }, MegabitsPerSecond, 2)
1179 Возвращает {}
```

<a id="sym-468655"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink::__anonf98683421f02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1183 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink::__anonf98683421f02(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 1183–1191

```
1183 Захват лямбды — []
1184 Объявляет — FStat* EncodedFramesStat = StatSource.Get(PixelStreaming2StatNames::FramesEncoded);
1185 Если (EncodedFramesStat && EncodedFramesStat->GetValue<double>() > 0)
1187   Объявляет — const double EncodedFramesPerSecond = (EncodedFramesStat->GetValue<double>() - EncodedFramesStat->GetPrevValue<double>()) * Period;
1188   Возвращает FStat({ .Name = PixelStreaming2StatNames::EncodedFramesPerSecond }, EncodedFramesPerSecond)
1190 Возвращает {}
```

<a id="sym-468656"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink::__anonf98683422002

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1194 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink::__anonf98683422002(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 1194–1202

```
1194 Захват лямбды — []
1195 Объявляет — FStat* DecodedFramesStat = StatSource.Get(PixelStreaming2StatNames::FramesDecoded);
1196 Если (DecodedFramesStat && DecodedFramesStat->GetValue<double>() > 0)
1198   Объявляет — const double DecodedFramesPerSecond = (DecodedFramesStat->GetValue<double>() - DecodedFramesStat->GetPrevValue<double>()) * Period;
1199   Возвращает FStat({ .Name = PixelStreaming2StatNames::DecodedFramesPerSecond }, DecodedFramesPerSecond)
1201 Возвращает {}
```

<a id="sym-468657"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink::__anonf98683422102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1205 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink::__anonf98683422102(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 1205–1216

```
1205 Захват лямбды — []
1206 Объявляет — FStat* QPSumStat = StatSource.Get(PixelStreaming2StatNames::QPSum);
1207 Объявляет — FStat* EncodedFramesPerSecond = StatSource.Get(PixelStreaming2StatNames::EncodedFramesPerSecond);
1208 Если (QPSumStat && QPSumStat->GetValue<double>() > 0 && EncodedFramesPerSecond && EncodedFramesPerSecond->GetValue<double>() > 0.0)
1211   Объявляет — const double QPSumDeltaPerSecond = (QPSumStat->GetValue<double>() - QPSumStat->GetPrevValue<double>()) * Period;
1212   Объявляет — const double MeanQPPerFrame = QPSumDeltaPerSecond / EncodedFramesPerSecond->GetValue<double>();
1213   Возвращает FStat({ .Name = PixelStreaming2StatNames::MeanQPPerSecond }, MeanQPPerFrame)
1215 Возвращает {}
```

<a id="sym-468658"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink::__anonf98683422202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1219 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink::__anonf98683422202(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 1219–1230

```
1219 Захват лямбды — []
1220 Объявляет — FStat* TotalEncodeTimeStat = StatSource.Get(PixelStreaming2StatNames::TotalEncodeTime);
1221 Объявляет — FStat* EncodedFramesPerSecond = StatSource.Get(PixelStreaming2StatNames::EncodedFramesPerSecond);
1222 Если (TotalEncodeTimeStat && TotalEncodeTimeStat->GetValue<double>() > 0 && EncodedFramesPerSecond && EncodedFramesPerSecond->GetValue<double>() > 0.0)
1225   Объявляет — const double TotalEncodeTimePerSecond = (TotalEncodeTimeStat->GetValue<double>() - TotalEncodeTimeStat->GetPrevValue<double>()) * Period;
1226   Объявляет — const double MeanEncodeTimePerFrameMs = TotalEncodeTimePerSecond / EncodedFramesPerSecond->GetValue<double>() * 1000.0;
1227   Возвращает FStat({ .Name = PixelStreaming2StatNames::MeanEncodeTime }, MeanEncodeTimePerFrameMs, 2)
1229 Возвращает {}
```

<a id="sym-468659"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink::__anonf98683422302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1233 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink::__anonf98683422302(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 1233–1243

```
1233 Захват лямбды — []
1234 Объявляет — FStat* TotalSendDelayStat = StatSource.Get(PixelStreaming2StatNames::TotalPacketSendDelay);
1235 Объявляет — FStat* TotalPacketsSent = StatSource.Get(PixelStreaming2StatNames::PacketsSent);
1236 Если (TotalSendDelayStat && TotalSendDelayStat->GetValue<double>() > 0.0 && TotalPacketsSent && TotalPacketsSent->GetValue<double>() > 0.0)
1239   Объявляет — const double MeanSendDelayPerFrameMs = (TotalSendDelayStat->GetValue<double>() / TotalPacketsSent->GetValue<double>()) * 1000.0;
1240   Возвращает FStat({ .Name = PixelStreaming2StatNames::MeanSendDelay }, MeanSendDelayPerFrameMs, 2)
1242 Возвращает {}
```

<a id="sym-468660"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink::__anonf98683422402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1246 · function

```
TOptional<FStat> UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::FRTPRemoteTrackStatsSink::__anonf98683422402(FStatsSink& StatSource, double Period)
```

Лямбда AST · строки 1246–1257

```
1246 Захват лямбды — []
1247 Объявляет — FStat* JitterBufferDelayStat = StatSource.Get(PixelStreaming2StatNames::JitterBufferDelay);
1248 Объявляет — FStat* FramesReceivedPerSecond = StatSource.Get(PixelStreaming2StatNames::FramesReceivedPerSecond);
1249 Если (JitterBufferDelayStat && JitterBufferDelayStat->GetValue<double>() > 0 && FramesReceivedPerSecond && FramesReceivedPerSecond->GetValue<double>() > 0.0)
1252   Объявляет — const double TotalJitterBufferDelayPerSecond = (JitterBufferDelayStat->GetValue<double>() - JitterBufferDelayStat->GetPrevValue<double>()) * Period;
1253   Объявляет — const double MeanJitterBufferDelayMs = TotalJitterBufferDelayPerSecond / FramesReceivedPerSecond->GetValue<double>() * 1000.0;
1254   Возвращает FStat({ .Name = PixelStreaming2StatNames::JitterBufferDelay }, MeanJitterBufferDelayMs, 2)
1256 Возвращает {}
```

<a id="sym-468661"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::Process

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1260 · function

```
void UE::PixelStreaming2::FRTCStatsCollector::FRTPRemoteTrackStatsSink::Process(const EpicRtcRemoteTrackRtpStats & InStats,const FString & PeerId,double SecondsDelta)
```

Границы Ctags · строки 1260–1348

```
1262 Объявляет — FStats* PSStats = FStats::Get();
1263 Если (!PSStats)
1265   Завершает вызов без значения
1268 Перебор — for (TPair<FName, FStat>& Tuple : Stats)
1270   Объявляет — FStatVariant NewValue;
1271   Если (Tuple.Key == PixelStreaming2StatNames::FirCount)
1273     Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._firCount)
1275   Иначе
1275     Если (Tuple.Key == PixelStreaming2StatNames::PliCount)
1277       Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._pliCount)
1279     Иначе
1279       Если (Tuple.Key == PixelStreaming2StatNames::NackCount)
1281         Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._nackCount)
1283       Иначе
1283         Если (Tuple.Key == PixelStreaming2StatNames::RetransmittedBytesReceived)
1285           Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._retransmittedBytesReceived)
1287         Иначе
1287           Если (Tuple.Key == PixelStreaming2StatNames::RetransmittedPacketsReceived)
1289             Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._retransmittedPacketsReceived)
1291           Иначе
1291             Если (Tuple.Key == PixelStreaming2StatNames::KeyFramesDecoded)
1293               Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._keyFramesDecoded)
1295             Иначе
1295               Если (Tuple.Key == PixelStreaming2StatNames::FrameWidth)
1297                 Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._frameWidth)
1299               Иначе
1299                 Если (Tuple.Key == PixelStreaming2StatNames::FrameHeight)
1301                   Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._frameHeight)
1303                 Иначе
1303                   Если (Tuple.Key == PixelStreaming2StatNames::FramesReceived)
1305                     Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._framesReceived)
1307                   Иначе
1307                     Если (Tuple.Key == PixelStreaming2StatNames::BytesReceived)
1309                       Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._bytesReceived)
1311                     Иначе
1311                       Если (Tuple.Key == PixelStreaming2StatNames::QPSum)
1313                         Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._qpSum)
1315                       Иначе
1315                         Если (Tuple.Key == PixelStreaming2StatNames::FramesDecoded)
1317                           Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._framesDecoded)
1319                         Иначе
1319                           Если (Tuple.Key == PixelStreaming2StatNames::PacketsLost)
1321                             Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._packetsLost)
1323                           Иначе
1323                             Если (Tuple.Key == PixelStreaming2StatNames::Jitter)
1325                               Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._local._jitter)
1327                             Иначе
1327                               Если (Tuple.Key == PixelStreaming2StatNames::DecoderImplementation)
1329                                 Записывает в NewValue значение FStatVariant(TInPlaceType<FString>(), ToString(InStats._local._decoderImplementation))
1331                               Иначе
1331                                 Если (Tuple.Key == PixelStreaming2StatNames::RoundTripTime)
1333                                   Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._remote._roundTripTime)
1336   Если (NewValue.GetIndex() == FStatVariant::IndexOfType<TYPE_OF_NULLPTR>())
1338     Переходит к следующей итерации — continue;
1341   Если (Tuple.Value.SetValue(NewValue))
1343     Вызывает PSStats->StorePeerStat(PeerId, Category, Tuple.Value)
1347 Вызывает PostProcess(PSStats, PeerId, SecondsDelta)
```

<a id="sym-468662"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FVideoSourceStatsSink::FVideoSourceStatsSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1353 · function

```
UE::PixelStreaming2::FRTCStatsCollector::FVideoSourceStatsSink::FVideoSourceStatsSink(FName InCategory)
```

Границы Ctags · строки 1353–1358

```
1357 Вызывает Stats.Add(PixelStreaming2StatNames::SourceFps, FStat({ .Name = PixelStreaming2StatNames::SourceFps }, 0.f))
```

<a id="sym-468663"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FVideoSourceStatsSink::Process

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1360 · function

```
void UE::PixelStreaming2::FRTCStatsCollector::FVideoSourceStatsSink::Process(const EpicRtcVideoSourceStats & InStats,const FString & PeerId,double SecondsDelta)
```

Границы Ctags · строки 1360–1388

```
1362 Объявляет — FStats* PSStats = FStats::Get();
1363 Если (!PSStats)
1365   Завершает вызов без значения
1368 Перебор — for (TPair<FName, FStat>& Tuple : Stats)
1370   Объявляет — FStatVariant NewValue;
1371   Если (Tuple.Key == PixelStreaming2StatNames::SourceFps)
1373     Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._framesPerSecond)
1376   Если (NewValue.GetIndex() == FStatVariant::IndexOfType<TYPE_OF_NULLPTR>())
1378     Переходит к следующей итерации — continue;
1381   Если (Tuple.Value.SetValue(NewValue))
1383     Вызывает PSStats->StorePeerStat(PeerId, Category, Tuple.Value)
1387 Вызывает PostProcess(PSStats, PeerId, SecondsDelta)
```

<a id="sym-468664"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FVideoCodecStatsSink::FVideoCodecStatsSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1393 · function

```
UE::PixelStreaming2::FRTCStatsCollector::FVideoCodecStatsSink::FVideoCodecStatsSink(FName InCategory)
```

Границы Ctags · строки 1393–1398

```
1397 Вызывает Stats.Add(PixelStreaming2StatNames::MimeType, FStat({ .Name = PixelStreaming2StatNames::MimeType }, FString(TEXT(""))))
```

<a id="sym-468665"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FVideoCodecStatsSink::Process

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1400 · function

```
void UE::PixelStreaming2::FRTCStatsCollector::FVideoCodecStatsSink::Process(const EpicRtcCodecStats & InStats,const FString & PeerId,double SecondsDelta)
```

Границы Ctags · строки 1400–1428

```
1402 Объявляет — FStats* PSStats = FStats::Get();
1403 Если (!PSStats)
1405   Завершает вызов без значения
1408 Перебор — for (TPair<FName, FStat>& Tuple : Stats)
1410   Объявляет — FStatVariant NewValue;
1411   Если (Tuple.Key == PixelStreaming2StatNames::MimeType)
1413     Записывает в NewValue значение FStatVariant(TInPlaceType<FString>(), ToString(InStats._mimeType))
1416   Если (NewValue.GetIndex() == FStatVariant::IndexOfType<TYPE_OF_NULLPTR>())
1418     Переходит к следующей итерации — continue;
1421   Если (Tuple.Value.SetValue(NewValue))
1423     Вызывает PSStats->StorePeerStat(PeerId, Category, Tuple.Value)
1427 Вызывает PostProcess(PSStats, PeerId, SecondsDelta)
```

<a id="sym-468666"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FAudioSourceStatsSink::FAudioSourceStatsSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1433 · function

```
UE::PixelStreaming2::FRTCStatsCollector::FAudioSourceStatsSink::FAudioSourceStatsSink(FName InCategory)
```

Границы Ctags · строки 1433–1438

```
1436 Вызывает Stats.Add(PixelStreaming2StatNames::AudioLevel, FStat({ .Name = PixelStreaming2StatNames::AudioLevel }, 0.f, 2))
1437 Вызывает Stats.Add(PixelStreaming2StatNames::TotalSamplesDuration, FStat({ .Name = PixelStreaming2StatNames::TotalSamplesDuration }, 0.f))
```

<a id="sym-468667"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FAudioSourceStatsSink::Process

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1440 · function

```
void UE::PixelStreaming2::FRTCStatsCollector::FAudioSourceStatsSink::Process(const EpicRtcAudioSourceStats & InStats,const FString & PeerId,double SecondsDelta)
```

Границы Ctags · строки 1440–1472

```
1442 Объявляет — FStats* PSStats = FStats::Get();
1443 Если (!PSStats)
1445   Завершает вызов без значения
1448 Перебор — for (TPair<FName, FStat>& Tuple : Stats)
1450   Объявляет — FStatVariant NewValue;
1451   Если (Tuple.Key == PixelStreaming2StatNames::AudioLevel)
1453     Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._audioLevel)
1455   Иначе
1455     Если (Tuple.Key == PixelStreaming2StatNames::TotalSamplesDuration)
1457       Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._totalSamplesDuration)
1460   Если (NewValue.GetIndex() == FStatVariant::IndexOfType<TYPE_OF_NULLPTR>())
1462     Переходит к следующей итерации — continue;
1465   Если (Tuple.Value.SetValue(NewValue))
1467     Вызывает PSStats->StorePeerStat(PeerId, Category, Tuple.Value)
1471 Вызывает PostProcess(PSStats, PeerId, SecondsDelta)
```

<a id="sym-468668"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FAudioCodecStatsSink::FAudioCodecStatsSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1477 · function

```
UE::PixelStreaming2::FRTCStatsCollector::FAudioCodecStatsSink::FAudioCodecStatsSink(FName InCategory)
```

Границы Ctags · строки 1477–1484

```
1481 Вызывает Stats.Add(PixelStreaming2StatNames::MimeType, FStat({ .Name = PixelStreaming2StatNames::MimeType }, FString(TEXT(""))))
1482 Вызывает Stats.Add(PixelStreaming2StatNames::Channels, FStat({ .Name = PixelStreaming2StatNames::Channels }, 0.f))
1483 Вызывает Stats.Add(PixelStreaming2StatNames::ClockRate, FStat({ .Name = PixelStreaming2StatNames::ClockRate }, 0.f))
```

<a id="sym-468669"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FAudioCodecStatsSink::Process

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1486 · function

```
void UE::PixelStreaming2::FRTCStatsCollector::FAudioCodecStatsSink::Process(const EpicRtcCodecStats & InStats,const FString & PeerId,double SecondsDelta)
```

Границы Ctags · строки 1486–1522

```
1488 Объявляет — FStats* PSStats = FStats::Get();
1489 Если (!PSStats)
1491   Завершает вызов без значения
1494 Перебор — for (TPair<FName, FStat>& Tuple : Stats)
1496   Объявляет — FStatVariant NewValue;
1497   Если (Tuple.Key == PixelStreaming2StatNames::MimeType)
1499     Записывает в NewValue значение FStatVariant(TInPlaceType<FString>(), ToString(InStats._mimeType))
1501   Иначе
1501     Если (Tuple.Key == PixelStreaming2StatNames::Channels)
1503       Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._channels)
1505     Иначе
1505       Если (Tuple.Key == PixelStreaming2StatNames::ClockRate)
1507         Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._clockRate)
1510   Если (NewValue.GetIndex() == FStatVariant::IndexOfType<TYPE_OF_NULLPTR>())
1512     Переходит к следующей итерации — continue;
1515   Если (Tuple.Value.SetValue(NewValue))
1517     Вызывает PSStats->StorePeerStat(PeerId, Category, Tuple.Value)
1521 Вызывает PostProcess(PSStats, PeerId, SecondsDelta)
```

<a id="sym-468670"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FDataTrackStatsSink::FDataTrackStatsSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1527 · function

```
UE::PixelStreaming2::FRTCStatsCollector::FDataTrackStatsSink::FDataTrackStatsSink(FName InCategory)
```

Границы Ctags · строки 1527–1536

```
1532 Вызывает Stats.Add(PixelStreaming2StatNames::MessagesSent, FStat({ .Name = PixelStreaming2StatNames::MessagesSent, .Alias = PixelStreaming2StatNames::DataChannelMessagesSent, .DisplayFlags = static_cast<EDisplayFlags>(EDisplayFlags::TEXT | EDisplayFlags::GRAPH) }, 0.f))
1533 Вызывает Stats.Add(PixelStreaming2StatNames::MessagesReceived, FStat({ .Name = PixelStreaming2StatNames::MessagesReceived, .Alias = PixelStreaming2StatNames::DataChannelBytesReceived, .DisplayFlags = static_cast<EDisplayFlags>(EDisplayFlags::TEXT | EDisplayFlags::GRAPH) }, 0.f))
1534 Вызывает Stats.Add(PixelStreaming2StatNames::BytesSent, FStat({ .Name = PixelStreaming2StatNames::BytesSent, .Alias = PixelStreaming2StatNames::DataChannelBytesSent, .DisplayFlags = static_cast<EDisplayFlags>(EDisplayFlags::TEXT | EDisplayFlags::GRAPH) }, 0.f))
1535 Вызывает Stats.Add(PixelStreaming2StatNames::BytesReceived, FStat({ .Name = PixelStreaming2StatNames::BytesReceived, .Alias = PixelStreaming2StatNames::DataChannelMessagesReceived, .DisplayFlags = static_cast<EDisplayFlags>(EDisplayFlags::TEXT | EDisplayFlags::GRAPH) }, 0.f))
```

<a id="sym-468671"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FDataTrackStatsSink::Process

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1538 · function

```
void UE::PixelStreaming2::FRTCStatsCollector::FDataTrackStatsSink::Process(const EpicRtcDataTrackStats & InStats,const FString & PeerId,double SecondsDelta)
```

Границы Ctags · строки 1538–1578

```
1540 Объявляет — FStats* PSStats = FStats::Get();
1541 Если (!PSStats)
1543   Завершает вызов без значения
1546 Перебор — for (TPair<FName, FStat>& Tuple : Stats)
1548   Объявляет — FStatVariant NewValue;
1549   Если (Tuple.Key == PixelStreaming2StatNames::MessagesSent)
1551     Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._messagesSent)
1553   Иначе
1553     Если (Tuple.Key == PixelStreaming2StatNames::MessagesReceived)
1555       Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._messagesReceived)
1557     Иначе
1557       Если (Tuple.Key == PixelStreaming2StatNames::BytesSent)
1559         Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._bytesSent)
1561       Иначе
1561         Если (Tuple.Key == PixelStreaming2StatNames::BytesReceived)
1563           Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._bytesReceived)
1566   Если (NewValue.GetIndex() == FStatVariant::IndexOfType<TYPE_OF_NULLPTR>())
1568     Переходит к следующей итерации — continue;
1571   Если (Tuple.Value.SetValue(NewValue))
1573     Вызывает PSStats->StorePeerStat(PeerId, Category, Tuple.Value)
1577 Вызывает PostProcess(PSStats, PeerId, SecondsDelta)
```

<a id="sym-468672"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FCandidatePairStatsSink::FCandidatePairStatsSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1583 · function

```
UE::PixelStreaming2::FRTCStatsCollector::FCandidatePairStatsSink::FCandidatePairStatsSink(FName InCategory)
```

Границы Ctags · строки 1583–1588

```
1586 Вызывает Stats.Add(PixelStreaming2StatNames::AvailableOutgoingBitrate, FStat({ .Name = PixelStreaming2StatNames::AvailableOutgoingBitrate }, 0.f))
1587 Вызывает Stats.Add(PixelStreaming2StatNames::AvailableIncomingBitrate, FStat({ .Name = PixelStreaming2StatNames::AvailableIncomingBitrate }, 0.f))
```

<a id="sym-468673"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FCandidatePairStatsSink::Process

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1590 · function

```
void UE::PixelStreaming2::FRTCStatsCollector::FCandidatePairStatsSink::Process(const EpicRtcIceCandidatePairStats & InStats,const FString & PeerId,double SecondsDelta)
```

Границы Ctags · строки 1590–1622

```
1592 Объявляет — FStats* PSStats = FStats::Get();
1593 Если (!PSStats)
1595   Завершает вызов без значения
1598 Перебор — for (TPair<FName, FStat>& Tuple : Stats)
1600   Объявляет — FStatVariant NewValue;
1601   Если (Tuple.Key == PixelStreaming2StatNames::AvailableOutgoingBitrate)
1603     Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._availableOutgoingBitrate)
1605   Иначе
1605     Если (Tuple.Key == PixelStreaming2StatNames::AvailableIncomingBitrate)
1607       Записывает в NewValue значение FStatVariant(TInPlaceType<double>(), InStats._availableIncomingBitrate)
1610   Если (NewValue.GetIndex() == FStatVariant::IndexOfType<TYPE_OF_NULLPTR>())
1612     Переходит к следующей итерации — continue;
1615   Если (Tuple.Value.SetValue(NewValue))
1617     Вызывает PSStats->StorePeerStat(PeerId, Category, Tuple.Value)
1621 Вызывает PostProcess(PSStats, PeerId, SecondsDelta)
```

<a id="sym-468674"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FStatsSink::FStatsSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1627 · function

```
UE::PixelStreaming2::FRTCStatsCollector::FStatsSink::FStatsSink(FName InCategory)
```

Границы Ctags · строки 1627–1630

```
1629 Пустое тело функции.
```

<a id="sym-468675"></a>

## UE::PixelStreaming2::FRTCStatsCollector::FStatsSink::PostProcess

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/RTCStatsCollector.cpp, строка 1632 · function

```
void UE::PixelStreaming2::FRTCStatsCollector::FStatsSink::PostProcess(FStats * PSStats,const FString & PeerId,double SecondsDelta)
```

Границы Ctags · строки 1632–1644

```
1634 Перебор — for (auto& Calculator : Calculators)
1636   Объявляет — TOptional<FStat> OptStatData = Calculator(*this, SecondsDelta);
1637   Если (OptStatData.IsSet())
1639     Объявляет — FStat& StatData = *OptStatData;
1640     Вызывает Stats.Add(StatData.GetName(), StatData)
1641     Вызывает PSStats->StorePeerStat(PeerId, Category, StatData)
```

<a id="sym-468676"></a>

## IPixelStreaming2Stats::Get

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 16 · function

```
IPixelStreaming2Stats & IPixelStreaming2Stats::Get()
```

Границы Ctags · строки 16–20

```
18 Объявляет — IPixelStreaming2Stats* Stats = UE::PixelStreaming2::FStats::Get();
19 Возвращает *Stats
```

<a id="sym-468677"></a>

## CreateText

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 23 · function

```
FCanvasTextItem CreateText(const FString & String,double X,double Y)
```

AST · строки 23–29

```
25 Объявляет — FText TextToDisplay = FText::FromString(String);
26 Объявляет — FCanvasTextItem Text(FVector2D(X, Y), TextToDisplay, FSlateFontInfo(FSlateFontInfo(UEngine::GetSmallFont(), 10)), FLinearColor(0, 1, 0));
27 Вызывает Text.EnableShadow(FLinearColor::Black)
28 Возвращает Text
```

<a id="sym-468678"></a>

## UE::PixelStreaming2::FStats::Get

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 35 · function

```
FStats * UE::PixelStreaming2::FStats::Get()
```

AST · строки 35–42

```
37 Если (Instance == nullptr)
39   Записывает в Instance значение new FStats()
41 Возвращает Instance
```

<a id="sym-468679"></a>

## UE::PixelStreaming2::FStats::FStats

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 44 · function

```
UE::PixelStreaming2::FStats::FStats()
```

AST · строки 44–49

```
46 Вызывает checkf(Instance == nullptr, TEXT("There should only ever been one PixelStreaming2 stats object."))
48 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FStats::RegisterEngineHooks)
```

<a id="sym-468680"></a>

## UE::PixelStreaming2::FStats::StorePeerStat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 51 · function

```
void UE::PixelStreaming2::FStats::StorePeerStat(const FString & PlayerId,FName StatCategory,FStat Stat)
```

AST · строки 51–83

```
53 Объявляет — FName StatName = Stat.GetDisplayName();
55 Объявляет — bool Updated = false;
57 Объявляет — FScopeLock Lock(&PeerStatsCS);
59 Если (!PeerStats.Contains(PlayerId))
61   Вызывает PeerStats.Add(PlayerId, FPeerStats(PlayerId))
62   Записывает в Updated значение true
64 Иначе
66   Записывает в Updated значение PeerStats[PlayerId].StoreStat(StatCategory, Stat)
70 Если (Updated)
72   Если (Stat.ShouldGraph())
74     Вызывает GraphValue(StatName, Stat.GetValue<double>(), 60, 0, Stat.GetValue<double>() * 10.0f, 0)
77   Если (Stat.IsNumeric())
80     Вызывает FireStatChanged(PlayerId, StatName, Stat.GetValue<double>())
```

<a id="sym-468681"></a>

## UE::PixelStreaming2::FStats::QueryPeerStat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 85 · function

```
bool UE::PixelStreaming2::FStats::QueryPeerStat(const FString & PlayerId,FName InStatCategory,FName StatToQuery,double & OutValue)
```

AST · строки 85–117

```
87 Объявляет — FScopeLock Lock(&PeerStatsCS);
89 Если (FPeerStats* SinglePeerStats = PeerStats.Find(PlayerId))
91   Объявляет — TMap<FName, FStatGroup>& StatGroups = SinglePeerStats->GetStatGroups();
92   Объявляет — TArray<FName> StatCategories;
93   Вызывает StatGroups.GetKeys(StatCategories)
97   Объявляет — TArray<FName> MatchedStatCategories;
98   Перебор — for (FName& StatCategory : StatCategories)
100     Если (StatCategory.ToString().Contains(InStatCategory.ToString()))
102       Вызывает MatchedStatCategories.Add(StatCategory)
106   Если (MatchedStatCategories.Num() == 0)
108     Возвращает false
113   Возвращает SinglePeerStats->GetStat(MatchedStatCategories[0], StatToQuery, OutValue)
116 Возвращает false
```

<a id="sym-468682"></a>

## UE::PixelStreaming2::FStats::RemovePeerStats

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 119 · function

```
void UE::PixelStreaming2::FStats::RemovePeerStats(const FString & PlayerId)
```

AST · строки 119–143

```
121 Объявляет — FScopeLock Lock(&PeerStatsCS);
123 Вызывает PeerStats.Remove(PlayerId)
125 Если (IsSFU(PlayerId))
127   Объявляет — TArray<FString> ToRemove;
129   Перебор — for (auto& Entry : PeerStats)
131     Объявляет — FString PeerId = Entry.Key;
132     Если (PeerId.Contains(TEXT("Simulcast"), ESearchCase::IgnoreCase, ESearchDir::FromStart))
134       Вызывает ToRemove.Add(PeerId)
138   Перебор — for (FString SimulcastLayerId : ToRemove)
140     Вызывает PeerStats.Remove(SimulcastLayerId)
```

<a id="sym-468683"></a>

## UE::PixelStreaming2::FStats::StoreApplicationStat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 145 · function

```
void UE::PixelStreaming2::FStats::StoreApplicationStat(FStat Stat)
```

AST · строки 145–187

```
148 Объявляет — FName StatName = Stat.GetDisplayName();
150 Если (Stat.ShouldGraph())
152   Вызывает GraphValue(StatName, Stat.GetValue<double>(), 60, 0, Stat.GetValue<double>(), 0)
156 Объявляет — FScopeLock Lock(&ApplicationStatsCS);
158 Если (ApplicationStats.Contains(StatName))
160   Объявляет — FRenderableStat* StoredStat = ApplicationStats.Find(StatName);
162   Если (StoredStat->Renderable.IsSet())
164     Объявляет — FText TextToDisplay = FText::FromString(FString::Printf(TEXT("%s: %s"), *StatName.ToString(), *Stat.ToString()));
165     Записывает в StoredStat->Renderable.GetValue().Text значение TextToDisplay
168 Иначе
170   Объявляет — FRenderableStat StoredStat(Stat);
172   Если (Stat.ShouldDisplayText())
174     Объявляет — FString StringToDisplay = FString::Printf(TEXT("%s: %s"), *StatName.ToString(), *Stat.ToString());
175     Объявляет — FCanvasTextItem Text = CreateText(StringToDisplay, 0, 0);
176     Записывает в StoredStat.Renderable значение Text
179   Вызывает ApplicationStats.Add(StatName, StoredStat)
183 Если (Stat.IsNumeric())
185   Вызывает FireStatChanged(FString(TEXT("Application")), StatName, Stat.GetValue<double>())
```

<a id="sym-468684"></a>

## UE::PixelStreaming2::FStats::RemoveAllApplicationStats

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 189 · function

```
void UE::PixelStreaming2::FStats::RemoveAllApplicationStats()
```

AST · строки 189–193

```
191 Объявляет — FScopeLock Lock(&ApplicationStatsCS);
192 Вызывает ApplicationStats.Empty()
```

<a id="sym-468685"></a>

## UE::PixelStreaming2::FStats::FireStatChanged

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 195 · function

```
void UE::PixelStreaming2::FStats::FireStatChanged(const FString & PlayerId,FName StatName,float StatValue)
```

AST · строки 195–206

```
199 Вызывает AsyncTask(ENamedThreads::GameThread, [PlayerId, StatName, StatValue]() { if (UPixelStreaming2Delegates* Delegates = UPixelStreaming2Delegates::Get()) { Delegates->OnStatChangedNative.Broadcast(PlayerId, StatName, StatValue); Delegates->OnStatChanged.Broadcast(PlayerId, StatName, StatValue); } })
```

<a id="sym-468686"></a>

## UE::PixelStreaming2::FStats::FireStatChanged::__anon0044e4f20102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 199 · function

```
UE::PixelStreaming2::FStats::FireStatChanged::__anon0044e4f20102()
```

Лямбда AST · строки 199–205

```
199 Захват лямбды — [PlayerId, StatName, StatValue]
200 Если (UPixelStreaming2Delegates* Delegates = UPixelStreaming2Delegates::Get())
202   Вызывает Delegates->OnStatChangedNative.Broadcast(PlayerId, StatName, StatValue)
203   Вызывает Delegates->OnStatChanged.Broadcast(PlayerId, StatName, StatValue)
```

<a id="sym-468687"></a>

## UE::PixelStreaming2::FStats::UpdateConsoleAutoComplete

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 208 · function

```
void UE::PixelStreaming2::FStats::UpdateConsoleAutoComplete(TArray<FAutoCompleteCommand> & AutoCompleteList)
```

AST · строки 208–225

```
212 Объявляет — const UConsoleSettings* ConsoleSettings = GetDefault<UConsoleSettings>();
214 Вызывает AutoCompleteList.AddDefaulted()
215 Объявляет — FAutoCompleteCommand& AutoCompleteCommand = AutoCompleteList.Last();
216 Записывает в AutoCompleteCommand.Command значение TEXT("Stat PixelStreaming2")
217 Записывает в AutoCompleteCommand.Desc значение TEXT("Displays stats about Pixel Streaming on screen.")
218 Записывает в AutoCompleteCommand.Color значение ConsoleSettings->AutoCompleteCommandColor
220 Вызывает AutoCompleteList.AddDefaulted()
221 Объявляет — FAutoCompleteCommand& AutoCompleteGraphCommand = AutoCompleteList.Last();
222 Записывает в AutoCompleteGraphCommand.Command значение TEXT("Stat PixelStreaming2Graphs")
223 Записывает в AutoCompleteGraphCommand.Desc значение TEXT("Displays graphs about Pixel Streaming on screen.")
224 Записывает в AutoCompleteGraphCommand.Color значение ConsoleSettings->AutoCompleteCommandColor
```

<a id="sym-468688"></a>

## UE::PixelStreaming2::FStats::OnRenderStats

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 227 · function

```
int32 UE::PixelStreaming2::FStats::OnRenderStats(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 227–324

```
229 Если (GAreScreenMessagesEnabled)
231   Обновляет Y операцией += с 50
234   Объявляет — FString StringToDisplay = FString::Printf(TEXT("GPU: %s"), *GRHIAdapterName);
235   Объявляет — FCanvasTextItem Text = CreateText(StringToDisplay, X, Y);
236   Вызывает Canvas->DrawItem(Text)
237   Обновляет Y операцией += с Text.DrawnSize.Y
241   Объявляет — int32 YStart = Y;
246   Объявляет — FScopeLock Lock(&ApplicationStatsCS);
248   Перебор — for (auto& ApplicationStatEntry : ApplicationStats)
250     Объявляет — FRenderableStat& StatToDraw = ApplicationStatEntry.Value;
251     Если (!StatToDraw.Renderable.IsSet())
253       Переходит к следующей итерации — continue;
255     Объявляет — FCanvasTextItem& Text = StatToDraw.Renderable.GetValue();
256     Записывает в Text.Position.X значение X
257     Записывает в Text.Position.Y значение Y
258     Вызывает Canvas->DrawItem(Text)
259     Обновляет Y операцией += с Text.DrawnSize.Y
266   Обновляет X операцией += с 435
269   Объявляет — FScopeLock Lock(&PeerStatsCS);
272   Перебор — for (auto& EachPeerEntry : PeerStats)
274     Объявляет — FPeerStats& SinglePeerStats = EachPeerEntry.Value;
275     Если (SinglePeerStats.GetStatGroups().Num() == 0)
277       Переходит к следующей итерации — continue;
281     Записывает в Y значение YStart
283     Записывает в SinglePeerStats.PlayerIdCanvasItem.Position.X значение X
284     Записывает в SinglePeerStats.PlayerIdCanvasItem.Position.Y значение Y
285     Вызывает Canvas->DrawItem(SinglePeerStats.PlayerIdCanvasItem)
286     Обновляет Y операцией += с SinglePeerStats.PlayerIdCanvasItem.DrawnSize.Y
289     Перебор — for (auto& StatGroupEntry : SinglePeerStats.GetStatGroups())
291       Объявляет — FStatGroup& StatGroup = StatGroupEntry.Value;
295       Объявляет — FCanvasTextItem& Text = StatGroup.CategoryCanvasItem;
296       Записывает в Text.Position.X значение X
297       Записывает в Text.Position.Y значение Y
298       Вызывает Canvas->DrawItem(Text)
299       Обновляет Y операцией += с Text.DrawnSize.Y
303       Перебор — for (auto& StatEntry : StatGroup.GetStoredStats())
305         Объявляет — FRenderableStat& Stat = StatEntry.Value;
306         Если (!Stat.Renderable.IsSet())
308           Переходит к следующей итерации — continue;
310         Объявляет — FCanvasTextItem& Text = Stat.Renderable.GetValue();
311         Записывает в Text.Position.X значение X
312         Записывает в Text.Position.Y значение Y
313         Вызывает Canvas->DrawItem(Text)
314         Обновляет Y операцией += с Text.DrawnSize.Y
319     Обновляет X операцией += с 250
323 Возвращает Y
```

<a id="sym-468689"></a>

## UE::PixelStreaming2::FStats::OnToggleStats

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 326 · function

```
bool UE::PixelStreaming2::FStats::OnToggleStats(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 326–329

```
328 Возвращает true
```

<a id="sym-468690"></a>

## UE::PixelStreaming2::FStats::OnToggleGraphs

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 331 · function

```
bool UE::PixelStreaming2::FStats::OnToggleGraphs(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 331–334

```
333 Возвращает true
```

<a id="sym-468691"></a>

## UE::PixelStreaming2::FStats::OnRenderGraphs

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 336 · function

```
int32 UE::PixelStreaming2::FStats::OnRenderGraphs(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 336–372

```
338 Вызывает checkf(IsInGameThread(), TEXT("FStats::OnRenderGraphs must be called from the gamethread."))
340 Объявляет — static const int XOffset = 50;
341 Объявляет — static const int YOffset = 50;
342 Объявляет — FVector2D GraphPos{ XOffset, YOffset };
343 Объявляет — FVector2D GraphSize{ 200, 200 };
344 Объявляет — float GraphSpacing = 5;
346 Перебор — for (auto& [GraphName, Graph] : Graphs)
348   Вызывает Graph.Draw(Canvas, GraphPos, GraphSize)
349   Обновляет GraphPos.X операцией += с GraphSize.X + GraphSpacing
350   Если ((GraphPos.X + GraphSize.X) > Canvas->GetRenderTarget()->GetSizeXY().X)
352     Обновляет GraphPos.Y операцией += с GraphSize.Y + GraphSpacing
353     Записывает в GraphPos.X значение XOffset
357 Перебор — for (auto& [TileName, Tile] : Tiles)
359   Записывает в Tile.Position.X значение GraphPos.X
360   Записывает в Tile.Position.Y значение GraphPos.Y
361   Записывает в Tile.Size значение GraphSize
362   Вызывает Tile.Draw(Canvas)
363   Обновляет GraphPos.X операцией += с GraphSize.X + GraphSpacing
364   Если ((GraphPos.X + GraphSize.X) > Canvas->GetRenderTarget()->GetSizeXY().X)
366     Обновляет GraphPos.Y операцией += с GraphSize.Y + GraphSpacing
367     Записывает в GraphPos.X значение XOffset
371 Возвращает Y
```

<a id="sym-468692"></a>

## UE::PixelStreaming2::FStats::PollPixelStreaming2Settings

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 374 · function

```
void UE::PixelStreaming2::FStats::PollPixelStreaming2Settings()
```

AST · строки 374–389

```
376 Объявляет — double DeltaSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - LastTimeSettingsPolledCycles);
377 Если (DeltaSeconds > 1)
379   Вызывает StoreApplicationStat(FStat({ .Name = FName(TEXT("PixelStreaming2.Encoder.MinQuality")) }, UPixelStreaming2PluginSettings::CVarEncoderMinQuality.GetValueOnAnyThread(), 0))
380   Вызывает StoreApplicationStat(FStat({ .Name = FName(TEXT("PixelStreaming2.Encoder.MaxQuality")) }, UPixelStreaming2PluginSettings::CVarEncoderMaxQuality.GetValueOnAnyThread(), 0))
381   Вызывает StoreApplicationStat(FStat({ .Name = FName(TEXT("PixelStreaming2.Encoder.KeyframeInterval (frames)")) }, UPixelStreaming2PluginSettings::CVarEncoderKeyframeInterval.GetValueOnAnyThread(), 0))
382   Вызывает StoreApplicationStat(FStat({ .Name = FName(TEXT("PixelStreaming2.WebRTC.Fps")) }, UPixelStreaming2PluginSettings::CVarWebRTCFps.GetValueOnAnyThread(), 0))
383   Вызывает StoreApplicationStat(FStat({ .Name = FName(TEXT("PixelStreaming2.WebRTC.StartBitrate")) }, UPixelStreaming2PluginSettings::CVarWebRTCStartBitrate.GetValueOnAnyThread(), 0))
384   Вызывает StoreApplicationStat(FStat({ .Name = FName(TEXT("PixelStreaming2.WebRTC.MinBitrate")) }, UPixelStreaming2PluginSettings::CVarWebRTCMinBitrate.GetValueOnAnyThread(), 0))
385   Вызывает StoreApplicationStat(FStat({ .Name = FName(TEXT("PixelStreaming2.WebRTC.MaxBitrate")) }, UPixelStreaming2PluginSettings::CVarWebRTCMaxBitrate.GetValueOnAnyThread(), 0))
387   Записывает в LastTimeSettingsPolledCycles значение FPlatformTime::Cycles64()
```

<a id="sym-468693"></a>

## UE::PixelStreaming2::FStats::Tick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 391 · function

```
void UE::PixelStreaming2::FStats::Tick(float DeltaTime)
```

Передаёт управление PollPixelStreaming2Settings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 391–394

```
393 Вызывает PollPixelStreaming2Settings()
```

<a id="sym-468694"></a>

## UE::PixelStreaming2::FStats::RemoveAllPeerStats

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 396 · function

```
void UE::PixelStreaming2::FStats::RemoveAllPeerStats()
```

AST · строки 396–400

```
398 Объявляет — FScopeLock LockPeers(&PeerStatsCS);
399 Вызывает PeerStats.Empty()
```

<a id="sym-468695"></a>

## UE::PixelStreaming2::FStats::RegisterEngineHooks

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 402 · function

```
void UE::PixelStreaming2::FStats::RegisterEngineHooks()
```

AST · строки 402–457

```
404 Записывает в GAreScreenMessagesEnabled значение true
406 Объявляет — const FName StatName("STAT_PixelStreaming2");
407 Объявляет — const FName StatCategory("STATCAT_PixelStreaming2");
408 Объявляет — const FText StatDescription(FText::FromString("Stats for the Pixel Streaming plugin and its peers."));
409 Объявляет — UEngine::FEngineStatRender RenderStatFunc = UEngine::FEngineStatRender::CreateRaw(this, &FStats::OnRenderStats);
410 Объявляет — UEngine::FEngineStatToggle ToggleStatFunc = UEngine::FEngineStatToggle::CreateRaw(this, &FStats::OnToggleStats);
411 Вызывает GEngine->AddEngineStat(StatName, StatCategory, StatDescription, RenderStatFunc, ToggleStatFunc, false)
413 Объявляет — const FName GraphName("STAT_PixelStreaming2Graphs");
414 Объявляет — const FText GraphDescription(FText::FromString("Draws stats graphs for the Pixel Streaming plugin."));
415 Объявляет — UEngine::FEngineStatRender RenderGraphFunc = UEngine::FEngineStatRender::CreateRaw(this, &FStats::OnRenderGraphs);
416 Объявляет — UEngine::FEngineStatToggle ToggleGraphFunc = UEngine::FEngineStatToggle::CreateRaw(this, &FStats::OnToggleGraphs);
417 Вызывает GEngine->AddEngineStat(GraphName, StatCategory, GraphDescription, RenderGraphFunc, ToggleGraphFunc, false)
419 Вызывает UConsole::RegisterConsoleAutoCompleteEntries.AddRaw(this, &FStats::UpdateConsoleAutoComplete)
422 Объявляет — TFunction<bool(const TCHAR*)> CheckLaunchArgFunc = [](const TCHAR* Match) -> bool { FString ValueMatch(Match); ValueMatch.Append(TEXT("=")); FString Value; if (FParse::Value(FCommandLine::Get(), *ValueMatch, Value)) { if (Value.Equals(FString(TEXT("true")), ESearchCase::IgnoreCase)) { return true; } else if (Value.Equals(FString(TEXT("false")), ESearchCase::IgnoreCase)) { return false; } } else if (FParse::Param(FCommandLine::Get(), Match)) { return true; } return false; };
445 Объявляет — bool bHudStats = CheckLaunchArgFunc(TEXT("PixelStreamingHudStats"));
446 Объявляет — bool bOnScreenStats = CheckLaunchArgFunc(TEXT("PixelStreamingOnScreenStats"));
448 Если (bHudStats || bOnScreenStats)
450   Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
452     Объявляет — UWorld* World = WorldContext.World();
453     Объявляет — UGameViewportClient* ViewportClient = World->GetGameViewport();
454     Вызывает GEngine->SetEngineStat(World, ViewportClient, TEXT("PixelStreaming2"), true)
```

<a id="sym-468696"></a>

## UE::PixelStreaming2::FStats::RegisterEngineHooks::__anon0044e4f20202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 422 · function

```
bool UE::PixelStreaming2::FStats::RegisterEngineHooks::__anon0044e4f20202(const TCHAR* Match)
```

Лямбда AST · строки 422–443

```
422 Захват лямбды — []
423 Объявляет — FString ValueMatch(Match);
424 Вызывает ValueMatch.Append(TEXT("="))
425 Объявляет — FString Value;
426 Если (FParse::Value(FCommandLine::Get(), *ValueMatch, Value))
428   Если (Value.Equals(FString(TEXT("true")), ESearchCase::IgnoreCase))
430     Возвращает true
432   Иначе
432     Если (Value.Equals(FString(TEXT("false")), ESearchCase::IgnoreCase))
434       Возвращает false
437 Иначе
437   Если (FParse::Param(FCommandLine::Get(), Match))
439     Возвращает true
442 Возвращает false
```

<a id="sym-468697"></a>

## UE::PixelStreaming2::FStatGroup::StoreStat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 463 · function

```
bool UE::PixelStreaming2::FStatGroup::StoreStat(FStat & StatToStore)
```

AST · строки 463–506

```
466 Объявляет — FName StatName = StatToStore.GetDisplayName();
468 Если (!StoredStats.Contains(StatName))
470   Объявляет — FRenderableStat NewStat(StatToStore);
473   Если (StatToStore.ShouldDisplayText())
475     Объявляет — FString StringToDisplay = FString::Printf(TEXT("%s: %s"), *StatName.ToString(), *StatToStore.ToString());
476     Объявляет — FCanvasTextItem Text = CreateText(StringToDisplay, 0, 0);
477     Записывает в NewStat.Renderable значение Text
481   Вызывает StoredStats.Add(StatName, NewStat)
484   Вызывает StoredStats.KeySort([](const FName& A, const FName& B) { return A.FastLess(B); })
488   Возвращает true
490 Иначе
493   Объявляет — FRenderableStat* StoredStat = StoredStats.Find(StatName);
494   Если (!StoredStat)
496     Возвращает false
499   Если (StoredStat->ShouldDisplayText() && StoredStat->Renderable.IsSet())
501     Объявляет — FText TextToDisplay = FText::FromString(FString::Printf(TEXT("%s: %s"), *StatName.ToString(), *StatToStore.ToString()));
502     Записывает в StoredStat->Renderable.GetValue().Text значение TextToDisplay
504   Возвращает true
```

<a id="sym-468698"></a>

## UE::PixelStreaming2::FStatGroup::StoreStat::__anon0044e4f20302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 484 · function

```
UE::PixelStreaming2::FStatGroup::StoreStat::__anon0044e4f20302(const FName& A, const FName& B)
```

Лямбда AST · строки 484–486

```
484 Захват лямбды — []
485 Возвращает A.FastLess(B)
```

<a id="sym-468699"></a>

## UE::PixelStreaming2::FPeerStats::StoreStat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 513 · function

```
bool UE::PixelStreaming2::FPeerStats::StoreStat(FName StatCategory,FStat & StatToStore)
```

AST · строки 513–523

```
515 Если (!StatGroups.Contains(StatCategory))
517   Вызывает StatGroups.Add(StatCategory, FStatGroup(StatCategory))
518   Вызывает StatGroups.KeySort([](FName A, FName B) { return A.ToString().Compare(B.ToString(), ESearchCase::IgnoreCase) < 0; })
522 Возвращает StatGroups[StatCategory].StoreStat(StatToStore)
```

<a id="sym-468700"></a>

## UE::PixelStreaming2::FPeerStats::StoreStat::__anon0044e4f20402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 518 · function

```
UE::PixelStreaming2::FPeerStats::StoreStat::__anon0044e4f20402(FName A, FName B)
```

Лямбда AST · строки 518–520

```
518 Захват лямбды — []
519 Возвращает A.ToString().Compare(B.ToString(), ESearchCase::IgnoreCase) < 0
```

<a id="sym-468701"></a>

## UE::PixelStreaming2::UE::PixelStreaming2::FPeerStats::GetStat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 525 · function

```
bool UE::PixelStreaming2::UE::PixelStreaming2::FPeerStats::GetStat(FName StatCategory,FName StatToQuery,double & OutValue)
```

Границы Ctags · строки 525–541

```
527 Объявляет — FStatGroup* Group = StatGroups.Find(StatCategory);
528 Если (!Group)
530   Возвращает false
533 Объявляет — FRenderableStat* StoredStat = Group->GetStoredStats().Find(StatToQuery);
534 Если (!StoredStat)
536   Возвращает false
539 Записывает в OutValue значение StoredStat->GetValue<double>()
540 Возвращает true
```

<a id="sym-468702"></a>

## UE::PixelStreaming2::FStats::GraphValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 543 · function

```
void UE::PixelStreaming2::FStats::GraphValue(FName InName,float Value,int InSamples,float InMinRange,float InMaxRange,float InRefValue)
```

AST · строки 543–555

```
545 Если (IsInGameThread())
547   Вызывает GraphValue_GameThread(InName, Value, InSamples, InMinRange, InMaxRange, InRefValue)
549 Иначе
551   Вызывает AsyncTask(ENamedThreads::Type::GameThread, [this, InName, Value, InSamples, InMinRange, InMaxRange, InRefValue]() { GraphValue_GameThread(InName, Value, InSamples, InMinRange, InMaxRange, InRefValue); })
```

<a id="sym-468703"></a>

## UE::PixelStreaming2::FStats::GraphValue::__anon0044e4f20502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 551 · function

```
UE::PixelStreaming2::FStats::GraphValue::__anon0044e4f20502()
```

Лямбда AST · строки 551–553

```
551 Захват лямбды — [this, InName, Value, InSamples, InMinRange, InMaxRange, InRefValue]
552 Вызывает GraphValue_GameThread(InName, Value, InSamples, InMinRange, InMaxRange, InRefValue)
```

<a id="sym-468704"></a>

## UE::PixelStreaming2::FStats::GraphValue_GameThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 557 · function

```
void UE::PixelStreaming2::FStats::GraphValue_GameThread(FName InName,float Value,int InSamples,float InMinRange,float InMaxRange,float InRefValue)
```

AST · строки 557–570

```
559 Вызывает checkf(IsInGameThread(), TEXT("FStats::GraphValue_GameThread must be called from the gamethread."))
561 Если (!Graphs.Contains(InName))
563   Объявляет — auto& Graph = Graphs.Add(InName, FDebugGraph(InName, InSamples, InMinRange, InMaxRange, InRefValue));
564   Вызывает Graph.AddValue(Value)
566 Иначе
568   Вызывает Graphs[InName].AddValue(Value)
```

<a id="sym-468705"></a>

## UE::PixelStreaming2::FStats::AddTimeStat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 572 · function

```
double UE::PixelStreaming2::FStats::AddTimeStat(double Millis,const FString & Label)
```

AST · строки 572–578

```
574 Объявляет — const double DeltaMs = Millis;
575 Объявляет — const FStat TimeData({ .Name = FName(*Label) }, DeltaMs, 2, true);
576 Вызывает StoreApplicationStat(TimeData)
577 Возвращает DeltaMs
```

<a id="sym-468706"></a>

## UE::PixelStreaming2::FStats::AddTimeDeltaStat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 580 · function

```
double UE::PixelStreaming2::FStats::AddTimeDeltaStat(uint64 Millis1,uint64 Millis2,const FString & Label)
```

AST · строки 580–588

```
582 Объявляет — const uint64 MaxMillis = FGenericPlatformMath::Max(Millis1, Millis2);
583 Объявляет — const uint64 MinMillis = FGenericPlatformMath::Min(Millis1, Millis2);
584 Объявляет — const double DeltaMs = (MaxMillis - MinMillis) * ((Millis1 > Millis2) ? 1.0 : -1.0);
585 Объявляет — const FStat TimeData({ .Name = FName(*Label) }, DeltaMs, 2, true);
586 Вызывает StoreApplicationStat(TimeData)
587 Возвращает DeltaMs
```

<a id="sym-468707"></a>

## UE::PixelStreaming2::FStats::AddFrameTimingStats

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 590 · function

```
void UE::PixelStreaming2::FStats::AddFrameTimingStats(const FPixelCaptureFrameMetadata & FrameMetadata,FIntPoint Resolution)
```

AST · строки 590–616

```
592 Объявляет — const int Samples = 100;
594 Объявляет — TSharedPtr<FVideoProducerUserData> UserData = StaticCastSharedPtr<FVideoProducerUserData>(FrameMetadata.UserData);
595 Если (UserData)
597   Объявляет — const double TimeProduce = AddTimeStat(FPlatformTime::ToMilliseconds64(UserData->ProductionEndCycles - UserData->ProductionBeginCycles), FString::Printf(TEXT("%s Frame Production Time"), *(UserData->ProducerName)));
598   Вызывает GraphValue(*FString::Printf(TEXT("%s Produce Time"), *(UserData->ProducerName)), StaticCast<float>(TimeProduce), Samples, 0.0f, 30.0f)
601 Объявляет — const double TimeCapture = AddTimeStat(FPlatformTime::ToMilliseconds64(FrameMetadata.CaptureEndCyles - FrameMetadata.CaptureStartCyles), FString::Printf(TEXT("%s (%dx%d) Frame Capture Time"), *FrameMetadata.ProcessName, Resolution.X, Resolution.Y));
602 Объявляет — const double TimeCPU = AddTimeStat(FPlatformTime::ToMilliseconds64(FrameMetadata.CaptureProcessCPUEndCycles - FrameMetadata.CaptureProcessCPUStartCycles), FString::Printf(TEXT("%s (%dx%d) Frame Capture CPU Time"), *FrameMetadata.ProcessName, Resolution.X, Resolution.Y));
603 Объявляет — const double TimeGPUDelay = AddTimeStat(FPlatformTime::ToMilliseconds64(FrameMetadata.CaptureProcessGPUEnqueueEndCycles - FrameMetadata.CaptureProcessGPUEnqueueStartCycles), FString::Printf(TEXT("%s (%dx%d) Frame Capture GPU Delay Time"), *FrameMetadata.ProcessName, Resolution.X, Resolution.Y));
604 Объявляет — const double TimeGPU = AddTimeStat(FPlatformTime::ToMilliseconds64(FrameMetadata.CaptureProcessGPUEndCycles - FrameMetadata.CaptureProcessGPUStartCycles), FString::Printf(TEXT("%s (%dx%d) Frame Capture GPU Time"), *FrameMetadata.ProcessName, Resolution.X, Resolution.Y));
605 Объявляет — const double TimePostGPU = AddTimeStat(FPlatformTime::ToMilliseconds64(FrameMetadata.CaptureProcessPostGPUEndCycles - FrameMetadata.CaptureProcessPostGPUStartCycles), FString::Printf(TEXT("%s (%dx%d) Frame Capture Post GPU Time"), *FrameMetadata.ProcessName, Resolution.X, Resolution.Y));
607 Объявляет — const FStat UseData({ .Name = FName(*FString::Printf(TEXT("%s (%dx%d) Frame Uses"), *FrameMetadata.ProcessName, Resolution.X, Resolution.Y)) }, static_cast<double>(FrameMetadata.UseCount));
608 Вызывает StoreApplicationStat(UseData)
610 Вызывает GraphValue(*FString::Printf(TEXT("(%dx%d) Capture Time"), Resolution.X, Resolution.Y), StaticCast<float>(TimeCapture), Samples, 0.0f, 30.0f)
611 Вызывает GraphValue(*FString::Printf(TEXT("(%dx%d) CPU Time"), Resolution.X, Resolution.Y), StaticCast<float>(TimeCPU), Samples, 0.0f, 30.0f)
612 Вызывает GraphValue(*FString::Printf(TEXT("(%dx%d) GPU Delay Time"), Resolution.X, Resolution.Y), StaticCast<float>(TimeGPUDelay), Samples, 0.0f, 30.0f)
613 Вызывает GraphValue(*FString::Printf(TEXT("(%dx%d) GPU Time"), Resolution.X, Resolution.Y), StaticCast<float>(TimeGPU), Samples, 0.0f, 30.0f)
614 Вызывает GraphValue(*FString::Printf(TEXT("(%dx%d) Post GPU Time"), Resolution.X, Resolution.Y), StaticCast<float>(TimePostGPU), Samples, 0.0f, 30.0f)
615 Вызывает GraphValue(*FString::Printf(TEXT("(%dx%d) Frame Uses"), Resolution.X, Resolution.Y), StaticCast<float>(FrameMetadata.UseCount), Samples, 0.0f, 10.0f)
```

<a id="sym-468708"></a>

## UE::PixelStreaming2::FStats::AddCanvasTile

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 618 · function

```
void UE::PixelStreaming2::FStats::AddCanvasTile(FName Name,const FCanvasTileItem & Tile)
```

AST · строки 618–630

```
620 Если (IsInGameThread())
622   Вызывает AddCanvasTile_GameThread(Name, Tile)
624 Иначе
626   Вызывает AsyncTask(ENamedThreads::GameThread, [this, Name, Tile]() { AddCanvasTile_GameThread(Name, Tile); })
```

<a id="sym-468709"></a>

## UE::PixelStreaming2::FStats::AddCanvasTile::__anon0044e4f20602

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 626 · function

```
UE::PixelStreaming2::FStats::AddCanvasTile::__anon0044e4f20602()
```

Лямбда AST · строки 626–628

```
626 Захват лямбды — [this, Name, Tile]
627 Вызывает AddCanvasTile_GameThread(Name, Tile)
```

<a id="sym-468710"></a>

## UE::PixelStreaming2::FStats::AddCanvasTile_GameThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.cpp, строка 632 · function

```
void UE::PixelStreaming2::FStats::AddCanvasTile_GameThread(FName Name,const FCanvasTileItem & Tile)
```

AST · строки 632–636

```
634 Вызывает checkf(IsInGameThread(), TEXT("FStats::AddCanvasTile_GameThread must be called from the gamethread."))
635 Вызывает Tiles.FindOrAdd(Name, Tile)
```

<a id="sym-468711"></a>

## UE::PixelStreaming2::FRenderableStat::FRenderableStat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 19 · function

```
UE::PixelStreaming2::FRenderableStat::FRenderableStat(FStat & Stat)
```

AST · строки 19–22

```
20 Инициализирует — : FStat(Stat)
21 Пустое тело функции.
```

<a id="sym-468712"></a>

## UE::PixelStreaming2::FStatGroup::FStatGroup

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 31 · function

```
UE::PixelStreaming2::FStatGroup::FStatGroup(FName CategoryName)
```

AST · строки 31–36

```
32 Инициализирует — : GroupName(CategoryName) , CategoryCanvasItem(FVector2D(0, 0), FText::FromString(FString::Printf(TEXT("---%s---"), *CategoryName.ToString())), FSlateFontInfo(FSlateFontInfo(UEngine::GetSmallFont(), 12)), FLinearColor(0, 0.9f, 0.1f))
35 Вызывает CategoryCanvasItem.EnableShadow(FLinearColor::Black)
```

<a id="sym-468713"></a>

## UE::PixelStreaming2::FStatGroup::~FStatGroup

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 38 · prototype

```
UE::PixelStreaming2::FStatGroup::~FStatGroup()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-468714"></a>

## UE::PixelStreaming2::FStatGroup::StoreStat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 39 · prototype

```
bool UE::PixelStreaming2::FStatGroup::StoreStat(FStat & StatToStore)
```

[Разбор связанной реализации](symbols-0469.md#sym-468697)

<a id="sym-468715"></a>

## UE::PixelStreaming2::FStatGroup::GetStoredStats

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 40 · function

```
TMap<FName,FRenderableStat> & UE::PixelStreaming2::FStatGroup::GetStoredStats()
```

Границы Ctags · строки 40–40

```
40 Возвращает StoredStats
```

<a id="sym-468716"></a>

## UE::PixelStreaming2::FPeerStats::FPeerStats

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 55 · function

```
UE::PixelStreaming2::FPeerStats::FPeerStats(const FString & InAssociatedPlayer)
```

AST · строки 55–60

```
56 Инициализирует — : AssociatedPlayer(InAssociatedPlayer) , PlayerIdCanvasItem(FVector2D(0, 0), FText::FromString(FString::Printf(TEXT("[Peer Stats(%s)]"), *AssociatedPlayer)), FSlateFontInfo(FSlateFontInfo(UEngine::GetSmallFont(), 15)), FLinearColor(0, 1, 0))
59 Вызывает PlayerIdCanvasItem.EnableShadow(FLinearColor::Black)
```

<a id="sym-468717"></a>

## UE::PixelStreaming2::FPeerStats::StoreStat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 62 · prototype

```
bool UE::PixelStreaming2::FPeerStats::StoreStat(FName StatCategory,FStat & StatToStore)
```

[Разбор связанной реализации](symbols-0469.md#sym-468699)

<a id="sym-468718"></a>

## UE::PixelStreaming2::FPeerStats::GetStat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 63 · prototype

```
bool UE::PixelStreaming2::FPeerStats::GetStat(FName StatCategory,FName StatToQuery,double & OutValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-468719"></a>

## UE::PixelStreaming2::FPeerStats::GetStatGroups

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 64 · function

```
TMap<FName,FStatGroup> & UE::PixelStreaming2::FPeerStats::GetStatGroups()
```

Границы Ctags · строки 64–64

```
64 Возвращает StatGroups
```

<a id="sym-468720"></a>

## UE::PixelStreaming2::FStats::IsTickableInEditor

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 82 · function

```
bool UE::PixelStreaming2::FStats::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–82

```
82 Возвращает true
```

<a id="sym-468721"></a>

## UE::PixelStreaming2::FStats::Get

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 86 · prototype

```
FStats * UE::PixelStreaming2::FStats::Get()
```

[Разбор связанной реализации](symbols-0469.md#sym-468678)

<a id="sym-468722"></a>

## UE::PixelStreaming2::FStats::FStats

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 88 · prototype

```
UE::PixelStreaming2::FStats::FStats(const FStats &)
```

Явное объявление · строки 88–88

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-468723"></a>

## UE::PixelStreaming2::FStats::QueryPeerStat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 89 · prototype

```
bool UE::PixelStreaming2::FStats::QueryPeerStat(const FString & PlayerId,FName StatCategory,FName StatToQuery,double & OutValue)
```

[Разбор связанной реализации](symbols-0469.md#sym-468681)

<a id="sym-468724"></a>

## UE::PixelStreaming2::FStats::RemovePeerStats

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 90 · prototype

```
void UE::PixelStreaming2::FStats::RemovePeerStats(const FString & PlayerId)
```

[Разбор связанной реализации](symbols-0469.md#sym-468682)

<a id="sym-468725"></a>

## UE::PixelStreaming2::FStats::RemoveAllPeerStats

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 91 · prototype

```
void UE::PixelStreaming2::FStats::RemoveAllPeerStats()
```

[Разбор связанной реализации](symbols-0469.md#sym-468694)

<a id="sym-468726"></a>

## UE::PixelStreaming2::FStats::StorePeerStat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 92 · prototype

```
void UE::PixelStreaming2::FStats::StorePeerStat(const FString & PlayerId,FName StatCategory,FStat Stat)
```

[Разбор связанной реализации](symbols-0469.md#sym-468680)

<a id="sym-468727"></a>

## UE::PixelStreaming2::FStats::StoreApplicationStat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 93 · prototype

```
void UE::PixelStreaming2::FStats::StoreApplicationStat(FStat PeerStat)
```

[Разбор связанной реализации](symbols-0469.md#sym-468683)

<a id="sym-468728"></a>

## UE::PixelStreaming2::FStats::RemoveAllApplicationStats

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 94 · prototype

```
void UE::PixelStreaming2::FStats::RemoveAllApplicationStats()
```

[Разбор связанной реализации](symbols-0469.md#sym-468684)

<a id="sym-468729"></a>

## UE::PixelStreaming2::FStats::Tick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 95 · prototype

```
void UE::PixelStreaming2::FStats::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0469.md#sym-468693)

<a id="sym-468730"></a>

## UE::PixelStreaming2::FStats::OnToggleStats

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 97 · prototype

```
bool UE::PixelStreaming2::FStats::OnToggleStats(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

[Разбор связанной реализации](symbols-0469.md#sym-468689)

<a id="sym-468731"></a>

## UE::PixelStreaming2::FStats::OnRenderStats

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 98 · prototype

```
int32 UE::PixelStreaming2::FStats::OnRenderStats(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

[Разбор связанной реализации](symbols-0469.md#sym-468688)

<a id="sym-468732"></a>

## UE::PixelStreaming2::FStats::OnToggleGraphs

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 100 · prototype

```
bool UE::PixelStreaming2::FStats::OnToggleGraphs(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

[Разбор связанной реализации](symbols-0469.md#sym-468690)

<a id="sym-468733"></a>

## UE::PixelStreaming2::FStats::OnRenderGraphs

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 101 · prototype

```
int32 UE::PixelStreaming2::FStats::OnRenderGraphs(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

[Разбор связанной реализации](symbols-0469.md#sym-468691)

<a id="sym-468734"></a>

## UE::PixelStreaming2::FStats::GetStatId

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 103 · function

```
TStatId UE::PixelStreaming2::FStats::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами PixelStreaming2Stats, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 103–103

```
103 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(PixelStreaming2Stats, STATGROUP_Tickables)
```

<a id="sym-468735"></a>

## UE::PixelStreaming2::FStats::AddTimeStat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 105 · prototype

```
double UE::PixelStreaming2::FStats::AddTimeStat(double Millis,const FString & Label)
```

[Разбор связанной реализации](symbols-0469.md#sym-468705)

<a id="sym-468736"></a>

## UE::PixelStreaming2::FStats::AddTimeDeltaStat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 106 · prototype

```
double UE::PixelStreaming2::FStats::AddTimeDeltaStat(uint64 Millis1,uint64 Millis2,const FString & Label)
```

[Разбор связанной реализации](symbols-0469.md#sym-468706)

<a id="sym-468737"></a>

## UE::PixelStreaming2::FStats::AddFrameTimingStats

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 107 · prototype

```
void UE::PixelStreaming2::FStats::AddFrameTimingStats(const FPixelCaptureFrameMetadata & FrameMetadata,FIntPoint Resolution)
```

[Разбор связанной реализации](symbols-0469.md#sym-468707)

<a id="sym-468738"></a>

## UE::PixelStreaming2::FStats::AddCanvasTile

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 108 · prototype

```
void UE::PixelStreaming2::FStats::AddCanvasTile(FName Name,const FCanvasTileItem & Tile)
```

[Разбор связанной реализации](symbols-0469.md#sym-468708)

<a id="sym-468739"></a>

## UE::PixelStreaming2::FStats::GraphValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 112 · prototype

```
void UE::PixelStreaming2::FStats::GraphValue(FName InName,float Value,int InSamples,float InMinRange,float InMaxRange,float InRefValue=0.0f)
```

[Разбор связанной реализации](symbols-0469.md#sym-468702)

<a id="sym-468740"></a>

## UE::PixelStreaming2::FStats::FStats

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 116 · prototype

```
UE::PixelStreaming2::FStats::FStats()
```

[Разбор связанной реализации](symbols-0469.md#sym-468679)

<a id="sym-468741"></a>

## UE::PixelStreaming2::FStats::RegisterEngineHooks

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 118 · prototype

```
void UE::PixelStreaming2::FStats::RegisterEngineHooks()
```

[Разбор связанной реализации](symbols-0469.md#sym-468695)

<a id="sym-468742"></a>

## UE::PixelStreaming2::FStats::UpdateConsoleAutoComplete

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 119 · prototype

```
void UE::PixelStreaming2::FStats::UpdateConsoleAutoComplete(TArray<FAutoCompleteCommand> & AutoCompleteList)
```

[Разбор связанной реализации](symbols-0469.md#sym-468687)

<a id="sym-468743"></a>

## UE::PixelStreaming2::FStats::PollPixelStreaming2Settings

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 121 · prototype

```
void UE::PixelStreaming2::FStats::PollPixelStreaming2Settings()
```

[Разбор связанной реализации](symbols-0469.md#sym-468692)

<a id="sym-468744"></a>

## UE::PixelStreaming2::FStats::FireStatChanged

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 122 · prototype

```
void UE::PixelStreaming2::FStats::FireStatChanged(const FString & PlayerId,FName StatName,float StatValue)
```

[Разбор связанной реализации](symbols-0469.md#sym-468685)

<a id="sym-468745"></a>

## UE::PixelStreaming2::FStats::GraphValue_GameThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 123 · prototype

```
void UE::PixelStreaming2::FStats::GraphValue_GameThread(FName InName,float Value,int InSamples,float InMinRange,float InMaxRange,float InRefValue)
```

[Разбор связанной реализации](symbols-0469.md#sym-468704)

<a id="sym-468746"></a>

## UE::PixelStreaming2::FStats::AddCanvasTile_GameThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Stats.h, строка 124 · prototype

```
void UE::PixelStreaming2::FStats::AddCanvasTile_GameThread(FName Name,const FCanvasTileItem & Tile)
```

[Разбор связанной реализации](symbols-0469.md#sym-468710)

<a id="sym-468747"></a>

## UE::PixelStreaming2::DoFrameReceiveTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/CodecUtils.cpp, строка 13 · function

```
void UE::PixelStreaming2::DoFrameReceiveTest()
```

AST с фрагментами · строки 13–49

```
15 Объявляет — int32 StreamerPort = TestUtils::NextStreamerPort();
16 Объявляет — int32 PlayerPort = TestUtils::NextPlayerPort();
18 Объявляет — FMockVideoFrameConfig FrameConfig = { 128 /*Width*/, 128 /*Height*/, 255 /*Y*/, 137 /*U*/, 216 /*V*/ };
20 Объявляет — TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = CreateSignallingServer(StreamerPort, PlayerPort);
22 Объявляет — FString StreamerName(FString::Printf(TEXT("MockStreamer%d"), StreamerPort));
23 Объявляет — TSharedPtr<IPixelStreaming2Streamer> Streamer = CreateStreamer(StreamerName, StreamerPort);
24 Объявляет — TSharedPtr<FVideoProducerBase> VideoProducer = FVideoProducerBase::Create();
25 Вызывает Streamer->SetVideoProducer(VideoProducer)
27 Объявляет — TSharedPtr<FMockPlayer> Player = CreatePlayer();
28 Объявляет — TSharedPtr<FMockVideoSink> VideoSink = Player->GetVideoSink();
30 Объявляет — TSharedPtr<bool> bStreamingStarted = MakeShared<bool>(false);
31 Вызывает Streamer->OnStreamingStarted().AddLambda([bStreamingStarted](IPixelStreaming2Streamer*) { *(bStreamingStarted.Get()) = true; })
35 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([Streamer]() { Streamer->StartStreaming(); }))
36 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckLambdaOrTimeout(TEXT("check streaming started"), [bStreamingStarted]() { return *bStreamingStarted.Get(); }, 5.0))
37 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([Player, PlayerPort, StreamerName]() { Player->Connect(PlayerPort, StreamerName); }))
38 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckLambdaOrTimeout(TEXT("check player connected"), [Player]() { return Player->IsConnected(); }, 5.0))
41 Цикл — for (int i = 0; i < 30; i++)
43   Объявляет — ADD_LATENT_AUTOMATION_COMMAND(FSendSolidColorFrame(VideoProducer, FrameConfig))
44   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitSeconds(0.033))
47 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForFrameReceived(5.0, VideoSink, FrameConfig))
48 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCleanupAllPlayers(SignallingServer, Streamer, { Player }))
```

<a id="sym-468748"></a>

## UE::PixelStreaming2::DoFrameReceiveTest::__anon1ffaac540102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/CodecUtils.cpp, строка 31 · function

```
UE::PixelStreaming2::DoFrameReceiveTest::__anon1ffaac540102(IPixelStreaming2Streamer*)
```

Лямбда AST · строки 31–33

```
31 Захват лямбды — [bStreamingStarted]
32 Записывает в *(bStreamingStarted.Get()) значение true
```

<a id="sym-468749"></a>

## UE::PixelStreaming2::DoFrameReceiveTest::__anon1ffaac540202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/CodecUtils.cpp, строка 35 · function

```
UE::PixelStreaming2::DoFrameReceiveTest::__anon1ffaac540202()
```

Лямбда AST · строки 35–35

```
35 Захват лямбды — [Streamer]
35 Вызывает Streamer->StartStreaming()
```

<a id="sym-468750"></a>

## UE::PixelStreaming2::DoFrameReceiveTest::__anon1ffaac540302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/CodecUtils.cpp, строка 36 · function

```
UE::PixelStreaming2::DoFrameReceiveTest::__anon1ffaac540302()
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — [bStreamingStarted]
36 Возвращает *bStreamingStarted.Get()
```

<a id="sym-468751"></a>

## UE::PixelStreaming2::DoFrameReceiveTest::__anon1ffaac540402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/CodecUtils.cpp, строка 37 · function

```
UE::PixelStreaming2::DoFrameReceiveTest::__anon1ffaac540402()
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — [Player, PlayerPort, StreamerName]
37 Вызывает Player->Connect(PlayerPort, StreamerName)
```

<a id="sym-468752"></a>

## UE::PixelStreaming2::DoFrameReceiveTest::__anon1ffaac540502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/CodecUtils.cpp, строка 38 · function

```
UE::PixelStreaming2::DoFrameReceiveTest::__anon1ffaac540502()
```

Лямбда AST · строки 38–38

```
38 Захват лямбды — [Player]
38 Возвращает Player->IsConnected()
```

<a id="sym-468753"></a>

## UE::PixelStreaming2::DoFrameResizeMultipleTimesTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/CodecUtils.cpp, строка 51 · function

```
void UE::PixelStreaming2::DoFrameResizeMultipleTimesTest()
```

AST с фрагментами · строки 51–94

```
53 Объявляет — int32 StreamerPort = TestUtils::NextStreamerPort();
54 Объявляет — int32 PlayerPort = TestUtils::NextPlayerPort();
56 Объявляет — TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = CreateSignallingServer(StreamerPort, PlayerPort);
58 Объявляет — FString StreamerName(FString::Printf(TEXT("MockStreamer%d"), StreamerPort));
59 Объявляет — TSharedPtr<IPixelStreaming2Streamer> Streamer = CreateStreamer(StreamerName, StreamerPort);
60 Объявляет — TSharedPtr<FVideoProducerBase> VideoProducer = FVideoProducerBase::Create();
61 Вызывает Streamer->SetVideoProducer(VideoProducer)
63 Объявляет — TSharedPtr<FMockPlayer> Player = CreatePlayer();
64 Объявляет — TSharedPtr<FMockVideoSink> VideoSink = Player->GetVideoSink();
67 Вызывает Streamer->SetCoupleFramerate(true)
69 Объявляет — TSharedPtr<bool> bStreamingStarted = MakeShared<bool>(false);
70 Вызывает Streamer->OnStreamingStarted().AddLambda([bStreamingStarted](IPixelStreaming2Streamer*) { *(bStreamingStarted.Get()) = true; })
74 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([Streamer]() { Streamer->StartStreaming(); }))
75 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckLambdaOrTimeout(TEXT("check streaming started"), [bStreamingStarted]() { return *bStreamingStarted.Get(); }, 5.0))
76 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([Player, PlayerPort, StreamerName]() { Player->Connect(PlayerPort, StreamerName); }))
77 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckLambdaOrTimeout(TEXT("check player connected"), [Player]() { return Player->IsConnected(); }, 5.0))
79 Цикл — for (int Res = 2; Res < 512; Res *= 2)
81   Объявляет — FMockVideoFrameConfig FrameConfig = { Res /*Width*/, Res /*Height*/, 255 /*Y*/, 0 /*U*/, 255 /*V*/ };
84   Цикл — for (int i = 0; i < 30; i++)
86     Объявляет — ADD_LATENT_AUTOMATION_COMMAND(FSendSolidColorFrame(VideoProducer, FrameConfig))
87     Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitSeconds(0.033))
90   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForFrameReceived(5.0, VideoSink, FrameConfig))
93 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCleanupAllPlayers(SignallingServer, Streamer, { Player }))
```

<a id="sym-468754"></a>

## UE::PixelStreaming2::DoFrameResizeMultipleTimesTest::__anon1ffaac540602

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/CodecUtils.cpp, строка 70 · function

```
UE::PixelStreaming2::DoFrameResizeMultipleTimesTest::__anon1ffaac540602(IPixelStreaming2Streamer*)
```

Лямбда AST · строки 70–72

```
70 Захват лямбды — [bStreamingStarted]
71 Записывает в *(bStreamingStarted.Get()) значение true
```

<a id="sym-468755"></a>

## UE::PixelStreaming2::DoFrameResizeMultipleTimesTest::__anon1ffaac540702

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/CodecUtils.cpp, строка 74 · function

```
UE::PixelStreaming2::DoFrameResizeMultipleTimesTest::__anon1ffaac540702()
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — [Streamer]
74 Вызывает Streamer->StartStreaming()
```

<a id="sym-468756"></a>

## UE::PixelStreaming2::DoFrameResizeMultipleTimesTest::__anon1ffaac540802

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/CodecUtils.cpp, строка 75 · function

```
UE::PixelStreaming2::DoFrameResizeMultipleTimesTest::__anon1ffaac540802()
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — [bStreamingStarted]
75 Возвращает *bStreamingStarted.Get()
```

<a id="sym-468757"></a>

## UE::PixelStreaming2::DoFrameResizeMultipleTimesTest::__anon1ffaac540902

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/CodecUtils.cpp, строка 76 · function

```
UE::PixelStreaming2::DoFrameResizeMultipleTimesTest::__anon1ffaac540902()
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — [Player, PlayerPort, StreamerName]
76 Вызывает Player->Connect(PlayerPort, StreamerName)
```

<a id="sym-468758"></a>

## UE::PixelStreaming2::DoFrameResizeMultipleTimesTest::__anon1ffaac540a02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/CodecUtils.cpp, строка 77 · function

```
UE::PixelStreaming2::DoFrameResizeMultipleTimesTest::__anon1ffaac540a02()
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — [Player]
77 Возвращает Player->IsConnected()
```

<a id="sym-468759"></a>

## UE::PixelStreaming2::DoFrameReceiveTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/CodecUtils.h, строка 11 · prototype

```
void UE::PixelStreaming2::DoFrameReceiveTest()
```

[Разбор связанной реализации](symbols-0469.md#sym-468747)

<a id="sym-468760"></a>

## UE::PixelStreaming2::DoFrameResizeMultipleTimesTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/CodecUtils.h, строка 12 · prototype

```
void UE::PixelStreaming2::DoFrameResizeMultipleTimesTest()
```

[Разбор связанной реализации](symbols-0469.md#sym-468753)

<a id="sym-468761"></a>

## UE::PixelStreaming2::FPS2DataChannelEchoTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DataChannelTest.cpp, строка 16 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2DataChannelEchoTest,"System.Plugins.PixelStreaming2.FPS2DataChannelEchoTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2DataChannelEchoTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 16–68

```
19 Вызывает SetCodec(EVideoCodec::VP8)
21 Объявляет — int32 StreamerPort = TestUtils::NextStreamerPort();
22 Объявляет — int32 PlayerPort = TestUtils::NextPlayerPort();
24 Объявляет — TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = CreateSignallingServer(StreamerPort, PlayerPort);
26 Объявляет — FString StreamerName(FString::Printf(TEXT("MockStreamer%d"), StreamerPort));
27 Объявляет — TSharedPtr<IPixelStreaming2Streamer> Streamer = CreateStreamer(StreamerName, StreamerPort);
29 Объявляет — TSharedPtr<FMockPlayer> Player = CreatePlayer();
30 Объявляет — TSharedPtr<FMockVideoSink> VideoSink = Player->GetVideoSink();
32 Объявляет — TSharedPtr<IPixelStreaming2InputHandler> InputHandler = Streamer->GetInputHandler().Pin();
34 Объявляет — uint8 FromStreamerEchoId = InputHandler->GetFromStreamerProtocol()->Find(EPixelStreaming2FromStreamerMessage::TestEcho)->GetID();
35 Объявляет — FString EchoFromStreamerContent = TEXT("StreamWillEchoThis");
37 Объявляет — TSharedPtr<bool> bStreamingStarted = MakeShared<bool>(false);
38 Вызывает Streamer->OnStreamingStarted().AddLambda([bStreamingStarted](IPixelStreaming2Streamer*) { *(bStreamingStarted.Get()) = true; })
43 Объявляет — TSharedPtr<bool> bGotMessageFromStreamer = MakeShared<bool>(false);
44 Объявляет — TFunction<void(const TArray<uint8>&)> Callback = [this, bGotMessageFromStreamer, FromStreamerEchoId, EchoFromStreamerContent](const TArray<uint8>& RawBuffer) { const uint8 Type = RawBuffer[0]; if (Type == FromStreamerEchoId && RawBuffer.Num() > 1) { *bGotMessageFromStreamer.Get() = true; const size_t DescriptorSize = (RawBuffer.Num() - 1) / sizeof(TCHAR); const TCHAR* DescPtr = reinterpret_cast<const TCHAR*>(RawBuffer.GetData() + 1); const FString Message(DescriptorSize, DescPtr); TestTrue(FString::Printf(TEXT("Got message from streamer (%s), expected (%s)."), *Message, *EchoFromStreamerContent), Message == EchoFromStreamerContent); } };
56 Вызывает Player->OnMessageReceived.AddLambda(Callback)
59 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([Streamer]() { Streamer->StartStreaming(); }))
60 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckLambdaOrTimeout(TEXT("check streaming started"), [bStreamingStarted]() { return *bStreamingStarted.Get(); }, 5.0))
61 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([Player, PlayerPort, StreamerName]() { Player->Connect(PlayerPort, StreamerName); }))
62 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckLambdaOrTimeout(TEXT("check player connected"), [Player]() { return Player->IsConnected(); }, 5.0))
63 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForDataChannelOrTimeout(5.0, Player))
64 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FSendDataChannelMessageToStreamer(Player, EPixelStreaming2ToStreamerMessage::TestEcho, EchoFromStreamerContent))
65 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForDataChannelMessageOrTimeout(15.0, Player, Callback, bGotMessageFromStreamer))
66 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCleanupAllPlayers(SignallingServer, Streamer, { Player }))
67 Возвращает true
```

<a id="sym-468762"></a>

## UE::PixelStreaming2::FPS2DataChannelEchoTest::RunTest::__anonce6984380102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DataChannelTest.cpp, строка 38 · function

```
UE::PixelStreaming2::FPS2DataChannelEchoTest::RunTest::__anonce6984380102(IPixelStreaming2Streamer*)
```

Лямбда AST · строки 38–40

```
38 Захват лямбды — [bStreamingStarted]
39 Записывает в *(bStreamingStarted.Get()) значение true
```

<a id="sym-468763"></a>

## UE::PixelStreaming2::FPS2DataChannelEchoTest::RunTest::__anonce6984380202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DataChannelTest.cpp, строка 44 · function

```
UE::PixelStreaming2::FPS2DataChannelEchoTest::RunTest::__anonce6984380202(const TArray<uint8>& RawBuffer)
```

Лямбда AST · строки 44–55

```
44 Захват лямбды — [this, bGotMessageFromStreamer, FromStreamerEchoId, EchoFromStreamerContent]
45 Объявляет — const uint8 Type = RawBuffer[0];
47 Если (Type == FromStreamerEchoId && RawBuffer.Num() > 1)
49   Записывает в *bGotMessageFromStreamer.Get() значение true
50   Объявляет — const size_t DescriptorSize = (RawBuffer.Num() - 1) / sizeof(TCHAR);
51   Объявляет — const TCHAR* DescPtr = reinterpret_cast<const TCHAR*>(RawBuffer.GetData() + 1);
52   Объявляет — const FString Message(DescriptorSize, DescPtr);
53   Вызывает TestTrue(FString::Printf(TEXT("Got message from streamer (%s), expected (%s)."), *Message, *EchoFromStreamerContent), Message == EchoFromStreamerContent)
```

<a id="sym-468764"></a>

## UE::PixelStreaming2::FPS2DataChannelEchoTest::RunTest::__anonce6984380302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DataChannelTest.cpp, строка 59 · function

```
UE::PixelStreaming2::FPS2DataChannelEchoTest::RunTest::__anonce6984380302()
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — [Streamer]
59 Вызывает Streamer->StartStreaming()
```

<a id="sym-468765"></a>

## UE::PixelStreaming2::FPS2DataChannelEchoTest::RunTest::__anonce6984380402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DataChannelTest.cpp, строка 60 · function

```
UE::PixelStreaming2::FPS2DataChannelEchoTest::RunTest::__anonce6984380402()
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [bStreamingStarted]
60 Возвращает *bStreamingStarted.Get()
```

<a id="sym-468766"></a>

## UE::PixelStreaming2::FPS2DataChannelEchoTest::RunTest::__anonce6984380502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DataChannelTest.cpp, строка 61 · function

```
UE::PixelStreaming2::FPS2DataChannelEchoTest::RunTest::__anonce6984380502()
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [Player, PlayerPort, StreamerName]
61 Вызывает Player->Connect(PlayerPort, StreamerName)
```

<a id="sym-468767"></a>

## UE::PixelStreaming2::FPS2DataChannelEchoTest::RunTest::__anonce6984380602

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DataChannelTest.cpp, строка 62 · function

```
UE::PixelStreaming2::FPS2DataChannelEchoTest::RunTest::__anonce6984380602()
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — [Player]
62 Возвращает Player->IsConnected()
```

<a id="sym-468768"></a>

## UPixelStreaming2DynamicDelegateTest::OnConnectedToSignallingServer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 17 · function

```
void UPixelStreaming2DynamicDelegateTest::OnConnectedToSignallingServer(FString StreamerId)
```

AST · строки 17–20

```
19 Вызывает DynamicDelegateCalled(TEXT("OnConnectedToSignallingServer"), StreamerId)
```

<a id="sym-468769"></a>

## UPixelStreaming2DynamicDelegateTest::OnDisconnectedFromSignallingServer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 22 · function

```
void UPixelStreaming2DynamicDelegateTest::OnDisconnectedFromSignallingServer(FString StreamerId)
```

AST · строки 22–25

```
24 Вызывает DynamicDelegateCalled(TEXT("OnDisconnectedFromSignallingServer"), StreamerId)
```

<a id="sym-468770"></a>

## UPixelStreaming2DynamicDelegateTest::OnNewConnection

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 27 · function

```
void UPixelStreaming2DynamicDelegateTest::OnNewConnection(FString StreamerId,FString PlayerId)
```

AST · строки 27–30

```
29 Вызывает DynamicDelegateCalled(TEXT("OnNewConnection"), StreamerId, PlayerId)
```

<a id="sym-468771"></a>

## UPixelStreaming2DynamicDelegateTest::OnClosedConnection

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 32 · function

```
void UPixelStreaming2DynamicDelegateTest::OnClosedConnection(FString StreamerId,FString PlayerId)
```

AST · строки 32–35

```
34 Вызывает DynamicDelegateCalled(TEXT("OnClosedConnection"), StreamerId, PlayerId)
```

<a id="sym-468772"></a>

## UPixelStreaming2DynamicDelegateTest::OnAllConnectionsClosed

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 37 · function

```
void UPixelStreaming2DynamicDelegateTest::OnAllConnectionsClosed(FString StreamerId)
```

AST · строки 37–40

```
39 Вызывает DynamicDelegateCalled(TEXT("OnAllConnectionsClosed"), StreamerId)
```

<a id="sym-468773"></a>

## UPixelStreaming2DynamicDelegateTest::OnDataTrackOpen

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 42 · function

```
void UPixelStreaming2DynamicDelegateTest::OnDataTrackOpen(FString StreamerId,FString PlayerId)
```

AST · строки 42–45

```
44 Вызывает DynamicDelegateCalled(TEXT("OnDataTrackOpen"), StreamerId, PlayerId)
```

<a id="sym-468774"></a>

## UPixelStreaming2DynamicDelegateTest::OnDataTrackClosed

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 47 · function

```
void UPixelStreaming2DynamicDelegateTest::OnDataTrackClosed(FString StreamerId,FString PlayerId)
```

AST · строки 47–50

```
49 Вызывает DynamicDelegateCalled(TEXT("OnDataTrackClosed"), StreamerId, PlayerId)
```

<a id="sym-468775"></a>

## UPixelStreaming2DynamicDelegateTest::OnStatChanged

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 52 · function

```
void UPixelStreaming2DynamicDelegateTest::OnStatChanged(FString PlayerId,FName StatName,float StatValue)
```

AST · строки 52–55

```
54 Вызывает DynamicDelegateCalled(TEXT("OnStatChanged"), PlayerId, StatName, StatValue)
```

<a id="sym-468776"></a>

## UPixelStreaming2DynamicDelegateTest::OnFallbackToSoftwareEncoding

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 57 · function

```
void UPixelStreaming2DynamicDelegateTest::OnFallbackToSoftwareEncoding()
```

AST · строки 57–60

```
59 Вызывает DynamicDelegateCalled(TEXT("OnFallbackToSoftwareEncoding"))
```

<a id="sym-468777"></a>

## UPixelStreaming2DynamicDelegateTest::Init

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 68 · function

```
bool UPixelStreaming2DynamicDelegateTest::Init(UE::PixelStreaming2::DelegateTestConfig Config,FString StreamerName)
```

AST · строки 68–91

```
70 Объявляет — UPixelStreaming2Delegates* Delegates = UPixelStreaming2Delegates::Get();
71 Если (!Delegates)
73   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Delegates are null.")
74   Возвращает false
76 Иначе
78   Объявляет — const bool bIsRemote = false;
80   Вызывает BIND_DELEGATE(Delegates->OnConnectedToSignallingServer, &UPixelStreaming2DynamicDelegateTest::OnConnectedToSignallingServer, TEXT("OnConnectedToSignallingServer"), FString)->Times(UE::PixelStreaming2::Exactly(1)).With(StreamerName)
81   Вызывает BIND_DELEGATE(Delegates->OnDisconnectedFromSignallingServer, &UPixelStreaming2DynamicDelegateTest::OnDisconnectedFromSignallingServer, TEXT("OnDisconnectedFromSignallingServer"), FString)->Times(UE::PixelStreaming2::Exactly(1)).With(StreamerName)
82   Вызывает BIND_DELEGATE(Delegates->OnNewConnection, &UPixelStreaming2DynamicDelegateTest::OnNewConnection, TEXT("OnNewConnection"), FString, TOptional<FString>)->Times(UE::PixelStreaming2::Exactly(Config.NumPlayers)).With(StreamerName, UE::PixelStreaming2::Any<FString>())
83   Вызывает BIND_DELEGATE(Delegates->OnClosedConnection, &UPixelStreaming2DynamicDelegateTest::OnClosedConnection, TEXT("OnClosedConnection"), FString, TOptional<FString>)->Times(UE::PixelStreaming2::Exactly(Config.NumPlayers)).With(StreamerName, UE::PixelStreaming2::Any<FString>())
84   Вызывает BIND_DELEGATE(Delegates->OnAllConnectionsClosed, &UPixelStreaming2DynamicDelegateTest::OnAllConnectionsClosed, TEXT("OnAllConnectionsClosed"), FString)->Times(UE::PixelStreaming2::Exactly(1)).With(StreamerName)
85   Вызывает BIND_DELEGATE(Delegates->OnDataTrackOpen, &UPixelStreaming2DynamicDelegateTest::OnDataTrackOpen, TEXT("OnDataTrackOpen"), FString, TOptional<FString>)->Times(UE::PixelStreaming2::Exactly(Config.NumPlayers)).With(StreamerName, UE::PixelStreaming2::Any<FString>())
86   Вызывает BIND_DELEGATE(Delegates->OnDataTrackClosed, &UPixelStreaming2DynamicDelegateTest::OnDataTrackClosed, TEXT("OnDataTrackClosed"), FString, TOptional<FString>)->Times(UE::PixelStreaming2::Exactly(Config.NumPlayers)).With(StreamerName, UE::PixelStreaming2::Any<FString>())
87   Вызывает BIND_DELEGATE(Delegates->OnStatChanged, &UPixelStreaming2DynamicDelegateTest::OnStatChanged, TEXT("OnStatChanged"), TOptional<FString>, TOptional<FName>, TOptional<float>)->Times(UE::PixelStreaming2::AtLeast(1)).With(UE::PixelStreaming2::Any<FString>(), UE::PixelStreaming2::Any<FName>(), UE::PixelStreaming2::Any<float>())
88   Вызывает BIND_DELEGATE(Delegates->OnFallbackToSoftwareEncoding, &UPixelStreaming2DynamicDelegateTest::OnFallbackToSoftwareEncoding, TEXT("OnFallbackToSoftwareEncoding"))->Times(UE::PixelStreaming2::Exactly(Config.SoftwareEncodingCount))
90 Возвращает true
```

<a id="sym-468778"></a>

## UPixelStreaming2DynamicDelegateTest::Destroy

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 93 · function

```
void UPixelStreaming2DynamicDelegateTest::Destroy()
```

AST · строки 93–121

```
95 Объявляет — UPixelStreaming2Delegates* Delegates = UPixelStreaming2Delegates::Get();
96 Если (!Delegates)
98   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Delegates are null.")
100 Иначе
102   Перебор — for (const auto& DelegateTest : DelegatesMap)
104     Если (const auto& Value = DelegateTest.Value; !Value->bWasCalledExpectedTimes(true))
106       Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "{0} was called {1} times.", Value->Name, Value->CallCount)
110   Вызывает Delegates->OnConnectedToSignallingServer.RemoveAll(this)
111   Вызывает Delegates->OnDisconnectedFromSignallingServer.RemoveAll(this)
112   Вызывает Delegates->OnNewConnection.RemoveAll(this)
113   Вызывает Delegates->OnClosedConnection.RemoveAll(this)
114   Вызывает Delegates->OnAllConnectionsClosed.RemoveAll(this)
115   Вызывает Delegates->OnDataTrackOpen.RemoveAll(this)
116   Вызывает Delegates->OnDataTrackClosed.RemoveAll(this)
117   Вызывает Delegates->OnStatChanged.RemoveAll(this)
118   Вызывает Delegates->OnFallbackToSoftwareEncoding.RemoveAll(this)
120 Вызывает DelegatesMap.Empty()
```

<a id="sym-468779"></a>

## UE::PixelStreaming2::AnyNumber

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 125 · function

```
FCardinality UE::PixelStreaming2::AnyNumber()
```

Возвращает результат FCardinality без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает FCardinality()
```

<a id="sym-468780"></a>

## UE::PixelStreaming2::AtLeast

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 130 · function

```
FCardinality UE::PixelStreaming2::AtLeast(int Min)
```

AST · строки 130–133

```
132 Возвращает FCardinality(Min, std::numeric_limits<int>::max())
```

<a id="sym-468781"></a>

## UE::PixelStreaming2::AtMost

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 135 · function

```
FCardinality UE::PixelStreaming2::AtMost(int Max)
```

AST · строки 135–138

```
137 Возвращает FCardinality(std::numeric_limits<int>::min(), Max)
```

<a id="sym-468782"></a>

## UE::PixelStreaming2::Between

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 140 · function

```
FCardinality UE::PixelStreaming2::Between(int Min,int Max)
```

Возвращает результат FCardinality с аргументами Min, Max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает FCardinality(Min, Max)
```

<a id="sym-468783"></a>

## UE::PixelStreaming2::Exactly

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 145 · function

```
FCardinality UE::PixelStreaming2::Exactly(int ExactValue)
```

Возвращает результат FCardinality с аргументами ExactValue, ExactValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает FCardinality(ExactValue, ExactValue)
```

<a id="sym-468784"></a>

## UE::PixelStreaming2::FDelegateTestBase::CheckCalled

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 150 · function

```
bool UE::PixelStreaming2::FDelegateTestBase::CheckCalled(bool bPrintErrors) const
```

AST · строки 150–161

```
152 Перебор — for (const auto& DelegateTest : DelegatesMap)
154   Если (!DelegateTest.Value->bWasCalledExpectedTimes(bPrintErrors))
156     Возвращает false
160 Возвращает true
```

<a id="sym-468785"></a>

## UE::PixelStreaming2::FDynamicDelegateLifetime::FDynamicDelegateLifetime

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 166 · prototype

```
UE::PixelStreaming2::FDynamicDelegateLifetime::FDynamicDelegateLifetime()
```

Явное объявление · строки 166–166

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-468786"></a>

## UE::PixelStreaming2::FDynamicDelegateLifetime::~FDynamicDelegateLifetime

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 167 · function

```
UE::PixelStreaming2::FDynamicDelegateLifetime::~FDynamicDelegateLifetime()
```

Передаёт управление DelegateTest->Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 167–170

```
169 Вызывает DelegateTest->Destroy()
```

<a id="sym-468787"></a>

## UE::PixelStreaming2::FDynamicDelegateLifetime::Init

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 172 · function

```
bool UE::PixelStreaming2::FDynamicDelegateLifetime::Init(DelegateTestConfig Config,FString StreamerName)
```

AST · строки 172–181

```
174 Записывает в DelegateTest значение TStrongObjectPtr<UPixelStreaming2DynamicDelegateTest>(NewObject<UPixelStreaming2DynamicDelegateTest>())
175 Если (!DelegateTest->Init(Config, StreamerName))
177   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Unable to create FDelegatesTest")
178   Возвращает false
180 Возвращает true
```

<a id="sym-468788"></a>

## UE::PixelStreaming2::CreateSingleDelegateTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 187 · function

```
TSharedPtr<FSingleDelegateTest<StripOptionalType<Args>...>> UE::PixelStreaming2::CreateSingleDelegateTest(TMap<FString,TSharedPtr<UE::PixelStreaming2::FSingleDelegateTestBase>> & Map,DelegateType & InDelegate,FString InName)
```

AST · строки 187–193

```
189 Объявляет — TSharedPtr<FSingleDelegateTest<StripOptionalType<Args>...>> DelegateTest = MakeShared<FSingleDelegateTest<StripOptionalType<Args>...>>(InName);
190 Вызывает DelegateTest->BindDelegate(InDelegate)
191 Вызывает Map.Add(InName, DelegateTest)
192 Возвращает DelegateTest
```

<a id="sym-468789"></a>

## UE::PixelStreaming2::FDelegateNativeTest::~FDelegateNativeTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 198 · function

```
UE::PixelStreaming2::FDelegateNativeTest::~FDelegateNativeTest()
```

AST · строки 198–207

```
200 Перебор — for (auto& DelegateTest : DelegatesMap)
202   Если (const auto& Value = DelegateTest.Value; !Value->bWasCalledExpectedTimes(true))
204     Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "{0} was called {1} times.", Value->Name, Value->CallCount)
```

<a id="sym-468790"></a>

## UE::PixelStreaming2::FDelegateNativeTest::Init

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 209 · function

```
bool UE::PixelStreaming2::FDelegateNativeTest::Init(DelegateTestConfig Config,FString StreamerName)
```

AST · строки 209–247

```
211 Объявляет — UPixelStreaming2Delegates* Delegates = UPixelStreaming2Delegates::Get();
212 Если (!Delegates)
214   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Delegates are null.")
215   Возвращает false
218 Объявляет — const bool bIsRemote = false;
220 Вызывает CreateSingleDelegateTest<decltype(Delegates->OnConnectedToSignallingServerNative), FString>(DelegatesMap, Delegates->OnConnectedToSignallingServerNative, TEXT("OnConnectedToSignallingServerNative"))->Times(Exactly(1)).With(StreamerName)
221 Вызывает CreateSingleDelegateTest<decltype(Delegates->OnDisconnectedFromSignallingServerNative), FString>(DelegatesMap, Delegates->OnDisconnectedFromSignallingServerNative, TEXT("OnDisconnectedFromSignallingServerNative"))->Times(Exactly(1)).With(StreamerName)
222 Вызывает CreateSingleDelegateTest<decltype(Delegates->OnNewConnectionNative), FString, TOptional<FString>>(DelegatesMap, Delegates->OnNewConnectionNative, TEXT("OnNewConnectionNative"))->Times(Exactly(Config.NumPlayers)).With(StreamerName, Any<FString>())
223 Вызывает CreateSingleDelegateTest<decltype(Delegates->OnClosedConnectionNative), FString, TOptional<FString>>(DelegatesMap, Delegates->OnClosedConnectionNative, TEXT("OnClosedConnectionNative"))->Times(Exactly(Config.NumPlayers)).With(StreamerName, Any<FString>())
224 Вызывает CreateSingleDelegateTest<decltype(Delegates->OnAllConnectionsClosedNative), FString>(DelegatesMap, Delegates->OnAllConnectionsClosedNative, TEXT("OnAllConnectionsClosedNative"))->Times(Exactly(1)).With(StreamerName)
225 Вызывает CreateSingleDelegateTest<decltype(Delegates->OnDataTrackOpenNative), FString, TOptional<FString>>(DelegatesMap, Delegates->OnDataTrackOpenNative, TEXT("OnDataTrackOpenNative"))->Times(Exactly(Config.NumPlayers)).With(StreamerName, Any<FString>())
226 Вызывает CreateSingleDelegateTest<decltype(Delegates->OnDataTrackClosedNative), FString, TOptional<FString>>(DelegatesMap, Delegates->OnDataTrackClosedNative, TEXT("OnDataTrackClosedNative"))->Times(Exactly(Config.NumPlayers)).With(StreamerName, Any<FString>())
228 Объявляет — const int NumCalls = Config.bIsBidirectional ? Config.NumPlayers * 2: Config.NumPlayers;
230 Объявляет — auto& OnVideoTrackOpenNativeDelegate = CreateSingleDelegateTest<decltype(Delegates->OnVideoTrackOpenNative), FString, TOptional<FString>, bool>(DelegatesMap, Delegates->OnVideoTrackOpenNative, TEXT("OnVideoTrackOpenNative"))->Times(Exactly(NumCalls)).With(StreamerName, Any<FString>(), bIsRemote);
231 Объявляет — auto& OnVideoTrackClosedNativeDelegate = CreateSingleDelegateTest<decltype(Delegates->OnVideoTrackClosedNative), FString, TOptional<FString>, bool>(DelegatesMap, Delegates->OnVideoTrackClosedNative, TEXT("OnVideoTrackClosedNative"))->Times(Exactly(NumCalls)).With(StreamerName, Any<FString>(), bIsRemote);
232 Объявляет — auto& OnAudioTrackOpenNativeDelegate = CreateSingleDelegateTest<decltype(Delegates->OnAudioTrackOpenNative), FString, TOptional<FString>, bool>(DelegatesMap, Delegates->OnAudioTrackOpenNative, TEXT("OnAudioTrackOpenNative"))->Times(Exactly(NumCalls)).With( StreamerName, Any<FString>(), bIsRemote);
233 Объявляет — auto& OnAudioTrackClosedNativeDelegate = CreateSingleDelegateTest<decltype(Delegates->OnAudioTrackClosedNative), FString, TOptional<FString>, bool>(DelegatesMap, Delegates->OnAudioTrackClosedNative, TEXT("OnAudioTrackClosedNative"))->Times(Exactly(NumCalls)).With(StreamerName, Any<FString>(), bIsRemote);
235 Если (Config.bIsBidirectional)
237   Вызывает OnVideoTrackOpenNativeDelegate.With(StreamerName, Any<FString>(), !bIsRemote)
238   Вызывает OnVideoTrackClosedNativeDelegate.With(StreamerName, Any<FString>(), !bIsRemote)
239   Вызывает OnAudioTrackOpenNativeDelegate.With(StreamerName, Any<FString>(), !bIsRemote)
240   Вызывает OnAudioTrackClosedNativeDelegate.With(StreamerName, Any<FString>(), !bIsRemote)
243 Вызывает CreateSingleDelegateTest<decltype(Delegates->OnStatChangedNative), TOptional<FString>, TOptional<FName>, TOptional<float>>(DelegatesMap, Delegates->OnStatChangedNative, TEXT("OnStatChangedNative"))->Times(AtLeast(1)).With(Any<FString>(), Any<FName>(), Any<float>())
244 Вызывает CreateSingleDelegateTest<decltype(Delegates->OnFallbackToSoftwareEncodingNative)>(DelegatesMap, Delegates->OnFallbackToSoftwareEncodingNative, TEXT("OnFallbackToSoftwareEncodingNative"))->Times(Exactly(Config.SoftwareEncodingCount))
246 Возвращает true
```

<a id="sym-468791"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 250 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER(FCleanupDelegatesNative,TSharedPtr<FDelegateNativeTest>,DelegatesTest,float,TimeoutSeconds)
```

[Одноимённые определения макроса](macros.md#macro-420)

<a id="sym-468792"></a>

## UE::PixelStreaming2::FCleanupDelegatesNative::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 252 · function

```
bool UE::PixelStreaming2::FCleanupDelegatesNative::Update()
```

AST · строки 252–273

```
254 Объявляет — const double DeltaTime = FPlatformTime::Seconds() - StartTime;
255 Если (DeltaTime > TimeoutSeconds)
257   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Timed out waiting for delegates.")
258   Возвращает true
261 Если (DelegatesTest && DelegatesTest->CheckCalled(false))
263   Вызывает DelegatesTest.Reset()
264   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Log, "Cleaning up DelegatesTest.")
265   Возвращает true
267 Иначе
267   Если (!DelegatesTest)
269     Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "DelegatesTest is null.")
270     Возвращает true
272 Возвращает false
```

<a id="sym-468793"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 275 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER(FCleanupDelegates,TSharedPtr<FDynamicDelegateLifetime>,DelegateTestScope,float,TimeoutSeconds)
```

[Одноимённые определения макроса](macros.md#macro-420)

<a id="sym-468794"></a>

## UE::PixelStreaming2::FCleanupDelegates::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 277 · function

```
bool UE::PixelStreaming2::FCleanupDelegates::Update()
```

AST · строки 277–293

```
279 Объявляет — const double DeltaTime = FPlatformTime::Seconds() - StartTime;
280 Если (DeltaTime > TimeoutSeconds)
282   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Timed out waiting for delegates.")
283   Возвращает true
286 Если (DelegateTestScope->DelegateTest && DelegateTestScope->DelegateTest->CheckCalled(false))
288   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Log, "Cleaning up DelegatesTest.")
289   Возвращает true
292 Возвращает false
```

<a id="sym-468795"></a>

## UE::PixelStreaming2::RunDelegateTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 296 · function

```
void UE::PixelStreaming2::RunDelegateTest(DelegateTestConfig Config)
```

AST с фрагментами · строки 296–385

```
298 Объявляет — const int32 StreamerPort = TestUtils::NextStreamerPort();
299 Объявляет — const int32 PlayerPort = TestUtils::NextPlayerPort();
300 Объявляет — const FString StreamerName(FString::Printf(TEXT("MockStreamer%d"), StreamerPort));
302 Объявляет — UPixelStreaming2Delegates* Delegates = UPixelStreaming2Delegates::Get();
303 Если (!Delegates)
305   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Delegates are null.")
306   Завершает вызов без значения
309 Объявляет — const TSharedPtr<T> DelegatesTest = MakeShared<T>();
310 Если (!DelegatesTest->Init(Config, StreamerName))
312   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Unable to create FDelegatesTest")
313   Завершает вызов без значения
316 Объявляет — const TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = CreateSignallingServer(StreamerPort, PlayerPort);
318 Объявляет — const TSharedPtr<IPixelStreaming2Streamer> Streamer = CreateStreamer(StreamerName, StreamerPort);
319 Объявляет — const TSharedPtr<FVideoProducerBase> VideoProducer = FVideoProducerBase::Create();
320 Вызывает Streamer->SetVideoProducer(VideoProducer)
322 Объявляет — TArray<TSharedPtr<FMockPlayer>> Players;
323 Вызывает Players.SetNum(Config.NumPlayers)
324 Перебор — for (TSharedPtr<FMockPlayer>& Player : Players)
326   Объявляет — FMockPlayerConfig PlayerConfig = {};
327   Если (Config.bIsBidirectional)
329     Записывает в PlayerConfig.AudioDirection значение EMediaDirection::Bidirectional
330     Записывает в PlayerConfig.VideoDirection значение EMediaDirection::Bidirectional
332   Записывает в Player значение CreatePlayer(PlayerConfig)
334 Объявляет — TArray<TSharedPtr<FMockVideoSink>> VideoSinks;
335 Вызывает VideoSinks.SetNum(Config.NumPlayers)
336 Цикл — for (int i = 0; i < VideoSinks.Num(); ++i)
338   Записывает в VideoSinks[i] значение Players[i]->GetVideoSink()
341 Объявляет — const TSharedPtr<bool> bStreamingStarted = MakeShared<bool>(false);
342 Вызывает Streamer->OnStreamingStarted().AddLambda([bStreamingStarted](IPixelStreaming2Streamer*) { *(bStreamingStarted.Get()) = true; })
346 Объявляет — const TSharedPtr<bool> bStreamingDisconnected = MakeShared<bool>(false);
347 Вызывает Delegates->OnDisconnectedFromSignallingServerNative.AddLambda([bStreamingDisconnected](FString) { *(bStreamingDisconnected.Get()) = true; })
351 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([Streamer]() { Streamer->StartStreaming(); }))
352 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForBoolOrTimeout(TEXT("Check streaming started"), 5.0, Streamer, bStreamingStarted, true))
354 Перебор — for (TSharedPtr<FMockPlayer>& Player : Players)
356   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([Player, PlayerPort, StreamerName]() { Player->Connect(PlayerPort, StreamerName); }))
357   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckLambdaOrTimeout(TEXT("check player connected"), [Player]() { return Player->IsConnected(); }, 5.0))
360 Перебор — for (TSharedPtr<FMockPlayer>& Player : Players)
362   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForDataChannelOrTimeout(5.0, Player))
365 Перебор — for (TSharedPtr<FMockPlayer>& Player : Players)
367   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([Player]() { Player->Disconnect(TEXT("Disconnecting after tests")); }))
371 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitSeconds(1.0))
372 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([Streamer]() { Streamer->StopStreaming(); }))
373 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForBoolOrTimeout(TEXT("Check disconnected"), 5.0, Streamer, bStreamingDisconnected, true))
375 Объявляет — ADD_LATENT_AUTOMATION_COMMAND(FCleanupAllPlayers(SignallingServer, Streamer, Players))
377 Если (std::is_same_v<T, FDelegateNativeTest>)
379   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCleanupDelegatesNative(DelegatesTest, 5.0))
381 Иначе
381   Если (std::is_same_v<T, FDynamicDelegateLifetime>)
383     Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCleanupDelegates(DelegatesTest, 5.0))
```

<a id="sym-468796"></a>

## UE::PixelStreaming2::RunDelegateTest::__anon071fde200102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 342 · function

```
UE::PixelStreaming2::RunDelegateTest::__anon071fde200102(IPixelStreaming2Streamer*)
```

Лямбда AST · строки 342–344

```
342 Захват лямбды — [bStreamingStarted]
343 Записывает в *(bStreamingStarted.Get()) значение true
```

<a id="sym-468797"></a>

## UE::PixelStreaming2::RunDelegateTest::__anon071fde200202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 347 · function

```
UE::PixelStreaming2::RunDelegateTest::__anon071fde200202(FString)
```

Лямбда AST · строки 347–349

```
347 Захват лямбды — [bStreamingDisconnected]
348 Записывает в *(bStreamingDisconnected.Get()) значение true
```

<a id="sym-468798"></a>

## UE::PixelStreaming2::RunDelegateTest::__anon071fde200302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 351 · function

```
UE::PixelStreaming2::RunDelegateTest::__anon071fde200302()
```

Лямбда AST · строки 351–351

```
351 Захват лямбды — [Streamer]
351 Вызывает Streamer->StartStreaming()
```

<a id="sym-468799"></a>

## UE::PixelStreaming2::RunDelegateTest::__anon071fde200402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 356 · function

```
UE::PixelStreaming2::RunDelegateTest::__anon071fde200402()
```

Лямбда AST · строки 356–356

```
356 Захват лямбды — [Player, PlayerPort, StreamerName]
356 Вызывает Player->Connect(PlayerPort, StreamerName)
```

<a id="sym-468800"></a>

## UE::PixelStreaming2::RunDelegateTest::__anon071fde200502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 357 · function

```
UE::PixelStreaming2::RunDelegateTest::__anon071fde200502()
```

Лямбда AST · строки 357–357

```
357 Захват лямбды — [Player]
357 Возвращает Player->IsConnected()
```

<a id="sym-468801"></a>

## UE::PixelStreaming2::RunDelegateTest::__anon071fde200602

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 367 · function

```
UE::PixelStreaming2::RunDelegateTest::__anon071fde200602()
```

Лямбда AST · строки 367–367

```
367 Захват лямбды — [Player]
367 Вызывает Player->Disconnect(TEXT("Disconnecting after tests"))
```

<a id="sym-468802"></a>

## UE::PixelStreaming2::RunDelegateTest::__anon071fde200702

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 372 · function

```
UE::PixelStreaming2::RunDelegateTest::__anon071fde200702()
```

Лямбда AST · строки 372–372

```
372 Захват лямбды — [Streamer]
372 Вызывает Streamer->StopStreaming()
```

<a id="sym-468803"></a>

## UE::PixelStreaming2::FPS2DelegateSoftwareFallbackTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 388 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2DelegateSoftwareFallbackTest,"System.Plugins.PixelStreaming2.FPS2DelegateSoftwareFallbackTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2DelegateSoftwareFallbackTest::RunTest(const FString &)
```

AST с фрагментами · строки 388–412

```
390 Объявляет — bool Result = true;
391 Если (IsRHIDeviceNVIDIA())
393   Вызывает AddExpectedError(TEXT("No more HW encoders available. Falling back to software encoding"), EAutomationExpectedMessageFlags::MatchType::Exact, 1, false)
394   Объявляет — const int PrevPixelStreamingEncoderMaxSessions = UPixelStreaming2PluginSettings::CVarEncoderMaxSessions.GetValueOnAnyThread();
395   Объявляет — const EVideoCodec PrevCodec = UE::PixelStreaming2::GetEnumFromCVar<EVideoCodec>(UPixelStreaming2PluginSettings::CVarEncoderCodec);
396   Вызывает UPixelStreaming2PluginSettings::CVarEncoderMaxSessions.AsVariable()->Set(0)
397   Вызывает UPixelStreaming2PluginSettings::CVarEncoderCodec.AsVariable()->Set(*UE::PixelStreaming2::GetCVarStringFromEnum(EVideoCodec::H264))
398   Вызывает RunDelegateTest<FDelegateNativeTest>({ 1, 1, false })
401   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([PrevPixelStreamingEncoderMaxSessions, PrevCodec]() { UPixelStreaming2PluginSettings::CVarEncoderMaxSessions.AsVariable()->Set(PrevPixelStreamingEncoderMaxSessions); UPixelStreaming2PluginSettings::CVarEncoderCodec.AsVariable()->Set(*UE::PixelStreaming2::GetCVarStringFromEnum(PrevCodec)); }))
406 Иначе
408   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Log, "FPS2DelegateSoftwareFallbackTest requires Nvidia GPU to test Software fallback")
411 Возвращает true
```

<a id="sym-468804"></a>

## UE::PixelStreaming2::FPS2DelegateSoftwareFallbackTest::RunTest::__anon071fde200802

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 401 · function

```
UE::PixelStreaming2::FPS2DelegateSoftwareFallbackTest::RunTest::__anon071fde200802()
```

Лямбда AST · строки 401–404

```
401 Захват лямбды — [PrevPixelStreamingEncoderMaxSessions, PrevCodec]
402 Вызывает UPixelStreaming2PluginSettings::CVarEncoderMaxSessions.AsVariable()->Set(PrevPixelStreamingEncoderMaxSessions)
403 Вызывает UPixelStreaming2PluginSettings::CVarEncoderCodec.AsVariable()->Set(*UE::PixelStreaming2::GetCVarStringFromEnum(PrevCodec))
```

<a id="sym-468805"></a>

## UE::PixelStreaming2::FPS2DelegateNativeSingleTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 415 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2DelegateNativeSingleTest,"System.Plugins.PixelStreaming2.FPS2DelegateNativeSingleTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2DelegateNativeSingleTest::RunTest(const FString &)
```

AST · строки 415–419

```
417 Вызывает RunDelegateTest<FDelegateNativeTest>({0, 1, false})
418 Возвращает true
```

<a id="sym-468806"></a>

## UE::PixelStreaming2::FPS2DelegateDynamicSingleTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 422 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2DelegateDynamicSingleTest,"System.Plugins.PixelStreaming2.FPS2DelegateDynamicSingleTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2DelegateDynamicSingleTest::RunTest(const FString &)
```

AST · строки 422–426

```
424 Вызывает RunDelegateTest<FDynamicDelegateLifetime>({0, 1, false})
425 Возвращает true
```

<a id="sym-468807"></a>

## UE::PixelStreaming2::FPS2DelegateNativeMultipleTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 429 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2DelegateNativeMultipleTest,"System.Plugins.PixelStreaming2.FPS2DelegateNativeMultipleTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2DelegateNativeMultipleTest::RunTest(const FString &)
```

AST · строки 429–433

```
431 Вызывает RunDelegateTest<FDelegateNativeTest>({0, 3, false})
432 Возвращает true
```

<a id="sym-468808"></a>

## UE::PixelStreaming2::FPS2DelegateDynamicMultipleTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 436 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2DelegateDynamicMultipleTest,"System.Plugins.PixelStreaming2.FPS2DelegateDynamicMultipleTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2DelegateDynamicMultipleTest::RunTest(const FString &)
```

AST · строки 436–440

```
438 Вызывает RunDelegateTest<FDynamicDelegateLifetime>({0, 3, false})
439 Возвращает true
```

<a id="sym-468809"></a>

## UE::PixelStreaming2::FPS2DelegateNativeSingleBidirectionalTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 443 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2DelegateNativeSingleBidirectionalTest,"System.Plugins.PixelStreaming2.FPS2DelegateNativeSingleBidirectionalTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2DelegateNativeSingleBidirectionalTest::RunTest(const FString &)
```

AST · строки 443–447

```
445 Вызывает RunDelegateTest<FDelegateNativeTest>({0, 1, true})
446 Возвращает true
```

<a id="sym-468810"></a>

## UE::PixelStreaming2::FPS2DelegateDynamicSingleBidirectionalTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 450 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2DelegateDynamicSingleBidirectionalTest,"System.Plugins.PixelStreaming2.FPS2DelegateDynamicSingleBidirectionalTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2DelegateDynamicSingleBidirectionalTest::RunTest(const FString &)
```

AST · строки 450–454

```
452 Вызывает RunDelegateTest<FDynamicDelegateLifetime>({0, 1, true})
453 Возвращает true
```

<a id="sym-468811"></a>

## UE::PixelStreaming2::FPS2DelegateNativeMultipleBidirectionalTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 457 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2DelegateNativeMultipleBidirectionalTest,"System.Plugins.PixelStreaming2.FPS2DelegateNativeMultipleBidirectionalTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2DelegateNativeMultipleBidirectionalTest::RunTest(const FString &)
```

AST · строки 457–461

```
459 Вызывает RunDelegateTest<FDelegateNativeTest>({0, 3, true})
460 Возвращает true
```

<a id="sym-468812"></a>

## UE::PixelStreaming2::FPS2DelegateDynamicMultipleBidirectionalTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.cpp, строка 464 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2DelegateDynamicMultipleBidirectionalTest,"System.Plugins.PixelStreaming2.FPS2DelegateDynamicMultipleBidirectionalTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2DelegateDynamicMultipleBidirectionalTest::RunTest(const FString &)
```

AST · строки 464–468

```
466 Вызывает RunDelegateTest<FDynamicDelegateLifetime>({0, 3, true})
467 Возвращает true
```

<a id="sym-468813"></a>

## UE::PixelStreaming2::Any

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 15 · function

```
TOptional<T> UE::PixelStreaming2::Any()
```

AST · строки 15–19

```
17 Объявляет — TOptional<T> Temp;
18 Возвращает Temp
```

<a id="sym-468814"></a>

## UE::PixelStreaming2::ToOptional

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 37 · function

```
auto UE::PixelStreaming2::ToOptional(T && a)
```

AST · строки 37–47

```
39 Если (IsOptional<std::decay_t<T>>::value)
41   Возвращает Forward<T>(a)
43 Иначе
45   Возвращает TOptional<std::decay_t<T>>(Forward<T>(a))
```

<a id="sym-468815"></a>

## UE::PixelStreaming2::FCardinality::FCardinality

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 52 · function

```
UE::PixelStreaming2::FCardinality::FCardinality()
```

AST · строки 52–56

```
53 Инициализирует — : Min(std::numeric_limits<int>::min()) , Max(std::numeric_limits<int>::max())
55 Пустое тело функции.
```

<a id="sym-468816"></a>

## UE::PixelStreaming2::FCardinality::FCardinality

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 58 · function

```
UE::PixelStreaming2::FCardinality::FCardinality(int Min,int Max)
```

AST · строки 58–62

```
59 Инициализирует — : Min(Min) , Max(Max)
61 Пустое тело функции.
```

<a id="sym-468817"></a>

## UE::PixelStreaming2::AnyNumber

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 68 · prototype

```
FCardinality UE::PixelStreaming2::AnyNumber()
```

[Разбор связанной реализации](symbols-0469.md#sym-468779)

<a id="sym-468818"></a>

## UE::PixelStreaming2::AtLeast

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 69 · prototype

```
FCardinality UE::PixelStreaming2::AtLeast(int Min)
```

[Разбор связанной реализации](symbols-0469.md#sym-468780)

<a id="sym-468819"></a>

## UE::PixelStreaming2::AtMost

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 70 · prototype

```
FCardinality UE::PixelStreaming2::AtMost(int Max)
```

[Разбор связанной реализации](symbols-0469.md#sym-468781)

<a id="sym-468820"></a>

## UE::PixelStreaming2::Between

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 71 · prototype

```
FCardinality UE::PixelStreaming2::Between(int Min,int Max)
```

[Разбор связанной реализации](symbols-0469.md#sym-468782)

<a id="sym-468821"></a>

## UE::PixelStreaming2::Exactly

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 72 · prototype

```
FCardinality UE::PixelStreaming2::Exactly(int ExactValue)
```

[Разбор связанной реализации](symbols-0469.md#sym-468783)

<a id="sym-468822"></a>

## UE::PixelStreaming2::FSingleDelegateTestBase::FSingleDelegateTestBase

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 85 · function

```
UE::PixelStreaming2::FSingleDelegateTestBase::FSingleDelegateTestBase(FString InName)
```

AST · строки 85–87

```
85 Инициализирует — : Name(MoveTemp(InName))
87 Пустое тело функции.
```

<a id="sym-468823"></a>

## UE::PixelStreaming2::FSingleDelegateTestBase::~FSingleDelegateTestBase

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 89 · prototype

```
UE::PixelStreaming2::FSingleDelegateTestBase::~FSingleDelegateTestBase()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-468824"></a>

## UE::PixelStreaming2::FSingleDelegateTestBase::bWasCalledExpectedTimes

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 91 · function

```
bool UE::PixelStreaming2::FSingleDelegateTestBase::bWasCalledExpectedTimes(bool bPrintErrors) const
```

AST · строки 91–112

```
93 Объявляет — const bool bGreaterThanMin = CallCount >= ExpectedCallCount.Min;
94 Объявляет — const bool bLessThanMax = CallCount <= ExpectedCallCount.Max;
96 Если (bPrintErrors && (!bGreaterThanMin || !bLessThanMax))
98   Если (!bGreaterThanMin)
100     Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "{0} Expected Value {1} not greater than {2}", Name, ExpectedCallCount.Min, CallCount)
103   Если (!bLessThanMax)
105     Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "{0} Expected Value {1} not less than {2}", Name, ExpectedCallCount.Max, CallCount)
109 Возвращает CallCount >= ExpectedCallCount.Min && CallCount <= ExpectedCallCount.Max && bCallbackMatchesExpectedValues
```

<a id="sym-468825"></a>

## UE::PixelStreaming2::FSingleDelegateArgsTest::FSingleDelegateArgsTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 124 · function

```
UE::PixelStreaming2::FSingleDelegateArgsTest::FSingleDelegateArgsTest(FString InName)
```

AST · строки 124–126

```
125 Инициализирует — : FSingleDelegateTestBase(MoveTemp(InName))
126 Пустое тело функции.
```

<a id="sym-468826"></a>

## UE::PixelStreaming2::FSingleDelegateArgsTest::OnCalled

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 128 · function

```
void UE::PixelStreaming2::FSingleDelegateArgsTest::OnCalled(Args...InActualValues)
```

AST · строки 128–171

```
130 Операция — ++CallCount
132 Объявляет — auto ActualValues = MakeTuple(InActualValues...);
134 Объявляет — const int NumExpectedValues = ExpectedValuesArray.Num();
137 Объявляет — bool bCheckSuccess = NumExpectedValues == 0;
138 Цикл — for (int i = (NumExpectedValues - 1); i >= 0; i--)
140   Объявляет — TArray<FString> CheckStrings;
142   Объявляет — auto& ExpectedValueSet = ExpectedValuesArray[i];
143   Объявляет — bool bThisCheckSuccess = true;
145   Вызывает VisitTupleElements([&bThisCheckSuccess, &CheckStrings, Name = Name](auto& ExpectedValue, auto& ActualValue) { if (!ExpectedValue.IsSet()) { bThisCheckSuccess &= true; } else { bThisCheckSuccess &= ExpectedValue == ActualValue; } }, ExpectedValueSet, ActualValues)
158   Если (bThisCheckSuccess)
160     Записывает в bCheckSuccess значение true
161     Выходит из ближайшего цикла или switch — break;
165 Если (!bCheckSuccess)
167   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "{0} expected Value do not match actual values", Name)
170 Обновляет bCallbackMatchesExpectedValues операцией &= с bCheckSuccess
```

<a id="sym-468827"></a>

## UE::PixelStreaming2::FSingleDelegateArgsTest::OnCalled::__anone262ff450102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 145 · function

```
UE::PixelStreaming2::FSingleDelegateArgsTest::OnCalled::__anone262ff450102(auto& ExpectedValue, auto& ActualValue)
```

Лямбда AST · строки 145–155

```
145 Захват лямбды — [&bThisCheckSuccess, &CheckStrings, Name = Name]
147 Если (!ExpectedValue.IsSet())
149   Обновляет bThisCheckSuccess операцией &= с true
151 Иначе
153   Обновляет bThisCheckSuccess операцией &= с ExpectedValue == ActualValue
```

<a id="sym-468828"></a>

## UE::PixelStreaming2::FSingleDelegateArgsTest::Times

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 173 · function

```
FSingleDelegateArgsTest<Args...> & UE::PixelStreaming2::FSingleDelegateArgsTest::Times(const FCardinality & InExpectedCallCount)
```

Границы Ctags · строки 173–177

```
175 Записывает в ExpectedCallCount значение InExpectedCallCount
176 Возвращает *this
```

<a id="sym-468829"></a>

## UE::PixelStreaming2::FSingleDelegateArgsTest::With

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 181 · function

```
FSingleDelegateArgsTest<Args...> & UE::PixelStreaming2::FSingleDelegateArgsTest::With(Params...Values)
```

Границы Ctags · строки 181–190

```
183 Операция — static_assert(sizeof...(Params) == sizeof...(Args));
188 Вызывает ExpectedValuesArray.Add(MakeTuple(ToOptional(Forward<Params>(Values))...))
189 Возвращает *this
```

<a id="sym-468830"></a>

## UE::PixelStreaming2::FSingleDynamicDelegateTest::FSingleDynamicDelegateTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 199 · function

```
UE::PixelStreaming2::FSingleDynamicDelegateTest::FSingleDynamicDelegateTest(FString InName)
```

AST · строки 199–201

```
200 Инициализирует — : FSingleDelegateArgsTest<Args...>(InName)
201 Пустое тело функции.
```

<a id="sym-468831"></a>

## UE::PixelStreaming2::FSingleDelegateTest::FSingleDelegateTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 208 · function

```
UE::PixelStreaming2::FSingleDelegateTest::FSingleDelegateTest(FString InName)
```

AST · строки 208–210

```
209 Инициализирует — : FSingleDelegateArgsTest<Args...>(MoveTemp(InName))
210 Пустое тело функции.
```

<a id="sym-468832"></a>

## UE::PixelStreaming2::FSingleDelegateTest::~FSingleDelegateTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 212 · function

```
UE::PixelStreaming2::FSingleDelegateTest::~FSingleDelegateTest()
```

AST · строки 212–218

```
214 Если (UnbindDelegateFunc)
216   Вызывает UnbindDelegateFunc()
```

<a id="sym-468833"></a>

## UE::PixelStreaming2::FSingleDelegateTest::BindDelegate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 221 · function

```
void UE::PixelStreaming2::FSingleDelegateTest::BindDelegate(DelegateType & InDelegate)
```

AST · строки 221–236

```
223 Записывает в DelegateHandle значение InDelegate.AddLambda([WeakThis = this->AsWeak()](auto... InActualValues) { if (const TSharedPtr<FSingleDelegateTest> SharedThis = WeakThis.Pin()) { auto ActualValues = MakeTuple(InActualValues...); SharedThis->OnCalled(InActualValues...); } })
232 Записывает в UnbindDelegateFunc значение [&InDelegate, Handle = DelegateHandle]() { InDelegate.Remove(Handle); }
```

<a id="sym-468834"></a>

## UE::PixelStreaming2::FSingleDelegateTest::BindDelegate::__anone262ff450202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 224 · function

```
UE::PixelStreaming2::FSingleDelegateTest::BindDelegate::__anone262ff450202(auto... InActualValues)
```

Лямбда AST · строки 224–230

```
223 Захват лямбды — [WeakThis = this->AsWeak()]
225 Если (const TSharedPtr<FSingleDelegateTest> SharedThis = WeakThis.Pin())
227   Объявляет — auto ActualValues = MakeTuple(InActualValues...);
228   Вызывает SharedThis->OnCalled(InActualValues...)
```

<a id="sym-468835"></a>

## UE::PixelStreaming2::FSingleDelegateTest::BindDelegate::__anone262ff450302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 233 · function

```
UE::PixelStreaming2::FSingleDelegateTest::BindDelegate::__anone262ff450302()
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — [&InDelegate, Handle = DelegateHandle]
234 Вызывает InDelegate.Remove(Handle)
```

<a id="sym-468836"></a>

## UE::PixelStreaming2::FDelegateTestBase::CheckCalled

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 245 · prototype

```
bool UE::PixelStreaming2::FDelegateTestBase::CheckCalled(bool bPrintErrors) const
```

[Разбор связанной реализации](symbols-0469.md#sym-468784)

<a id="sym-468837"></a>

## UPixelStreaming2DynamicDelegateTest::OnConnectedToSignallingServer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 258 · prototype

```
void UPixelStreaming2DynamicDelegateTest::OnConnectedToSignallingServer(FString StreamerId)
```

[Разбор связанной реализации](symbols-0469.md#sym-468768)

<a id="sym-468838"></a>

## UPixelStreaming2DynamicDelegateTest::OnDisconnectedFromSignallingServer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 261 · prototype

```
void UPixelStreaming2DynamicDelegateTest::OnDisconnectedFromSignallingServer(FString StreamerId)
```

[Разбор связанной реализации](symbols-0469.md#sym-468769)

<a id="sym-468839"></a>

## UPixelStreaming2DynamicDelegateTest::OnNewConnection

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 264 · prototype

```
void UPixelStreaming2DynamicDelegateTest::OnNewConnection(FString StreamerId,FString PlayerId)
```

[Разбор связанной реализации](symbols-0469.md#sym-468770)

<a id="sym-468840"></a>

## UPixelStreaming2DynamicDelegateTest::OnClosedConnection

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 267 · prototype

```
void UPixelStreaming2DynamicDelegateTest::OnClosedConnection(FString StreamerId,FString PlayerId)
```

[Разбор связанной реализации](symbols-0469.md#sym-468771)

<a id="sym-468841"></a>

## UPixelStreaming2DynamicDelegateTest::OnAllConnectionsClosed

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 270 · prototype

```
void UPixelStreaming2DynamicDelegateTest::OnAllConnectionsClosed(FString StreamerId)
```

[Разбор связанной реализации](symbols-0469.md#sym-468772)

<a id="sym-468842"></a>

## UPixelStreaming2DynamicDelegateTest::OnDataTrackOpen

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 273 · prototype

```
void UPixelStreaming2DynamicDelegateTest::OnDataTrackOpen(FString StreamerId,FString PlayerId)
```

[Разбор связанной реализации](symbols-0469.md#sym-468773)

<a id="sym-468843"></a>

## UPixelStreaming2DynamicDelegateTest::OnDataTrackClosed

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 276 · prototype

```
void UPixelStreaming2DynamicDelegateTest::OnDataTrackClosed(FString StreamerId,FString PlayerId)
```

[Разбор связанной реализации](symbols-0469.md#sym-468774)

<a id="sym-468844"></a>

## UPixelStreaming2DynamicDelegateTest::OnStatChanged

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 279 · prototype

```
void UPixelStreaming2DynamicDelegateTest::OnStatChanged(FString PlayerId,FName StatName,float StatValue)
```

[Разбор связанной реализации](symbols-0469.md#sym-468775)

<a id="sym-468845"></a>

## UPixelStreaming2DynamicDelegateTest::OnFallbackToSoftwareEncoding

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 282 · prototype

```
void UPixelStreaming2DynamicDelegateTest::OnFallbackToSoftwareEncoding()
```

[Разбор связанной реализации](symbols-0469.md#sym-468776)

<a id="sym-468846"></a>

## UPixelStreaming2DynamicDelegateTest::Init

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 284 · prototype

```
bool UPixelStreaming2DynamicDelegateTest::Init(UE::PixelStreaming2::DelegateTestConfig Config,FString StreamerName)
```

[Разбор связанной реализации](symbols-0469.md#sym-468777)

<a id="sym-468847"></a>

## UPixelStreaming2DynamicDelegateTest::Destroy

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 285 · prototype

```
void UPixelStreaming2DynamicDelegateTest::Destroy()
```

[Разбор связанной реализации](symbols-0469.md#sym-468778)

<a id="sym-468848"></a>

## UPixelStreaming2DynamicDelegateTest::BindDelegate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 288 · function

```
TSharedPtr<UE::PixelStreaming2::FSingleDelegateArgsTest<UE::PixelStreaming2::StripOptionalType<Args>...>> UPixelStreaming2DynamicDelegateTest::BindDelegate(FString InName)
```

AST · строки 288–302

```
290 Объявляет — UPixelStreaming2Delegates* Delegates = UPixelStreaming2Delegates::Get();
291 Если (!Delegates)
293   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Delegates are null.")
294   Возвращает nullptr
296 Иначе
298   Объявляет — TSharedPtr<UE::PixelStreaming2::FSingleDelegateArgsTest<UE::PixelStreaming2::StripOptionalType<Args>...>> Ptr = MakeShared<UE::PixelStreaming2::FSingleDynamicDelegateTest<UE::PixelStreaming2::StripOptionalType<Args>...>>(InName);
299   Вызывает DelegatesMap.Add(InName, Ptr)
300   Возвращает Ptr
```

<a id="sym-468849"></a>

## UPixelStreaming2DynamicDelegateTest::DynamicDelegateCalled

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/DelegateTest.h, строка 307 · function

```
void UPixelStreaming2DynamicDelegateTest::DynamicDelegateCalled(FString InName,Args...InActualValues)
```

AST · строки 307–325

```
309 Вызывает UE_LOGFMT(LogPixelStreaming2RTC, VeryVerbose, "{0} was called", InName)
310 Если (!IsInGameThread())
312   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "{0} was not called on the game thread", InName)
315 Объявляет — TSharedPtr<UE::PixelStreaming2::FSingleDelegateTestBase>* DelegateTest = DelegatesMap.Find(InName);
316 Если (DelegateTest)
318   Объявляет — TSharedPtr<UE::PixelStreaming2::FSingleDynamicDelegateTest<Args...>> DynamicTest = StaticCastSharedPtr<UE::PixelStreaming2::FSingleDynamicDelegateTest<Args...>>(*DelegateTest);
319   Вызывает DynamicTest->OnCalled(InActualValues...)
321 Иначе
323   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "unknown Delegate Test {0}", InName)
```

<a id="sym-468850"></a>

## UE::PixelStreaming2::FPS2EpicRtcConferenceLifetimeTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcConferenceTest.cpp, строка 17 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2EpicRtcConferenceLifetimeTest,"System.Plugins.PixelStreaming2.FPS2EpicRtcConferenceLifetimeTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2EpicRtcConferenceLifetimeTest::RunTest(const FString & Parameters)
```

AST · строки 17–83

```
19 Объявляет — EpicRtcErrorCode Result;
21 Объявляет — TRefCountPtr<FMockWebSocketFactory> WebsocketFactory = MakeRefCount<FMockWebSocketFactory>();
24 Объявляет — TRefCountPtr<EpicRtcPlatformInterface> Platform;
25 Записывает в Result значение GetOrCreatePlatform({}, Platform.GetInitReference())
26 Если (!ValidatePlatform(Platform, Result, { EpicRtcErrorCode::Ok, EpicRtcErrorCode::FoundExistingPlatform }, 1))
28   Возвращает false
31 Объявляет — FUtf8String ConferenceId = "test_conference";
33 Объявляет — TRefCountPtr<EpicRtcConferenceInterface> Conference;
34 Записывает в Result значение Platform->CreateConference(ToEpicRtcStringView(ConferenceId), { ._websocketFactory = WebsocketFactory.GetReference(), ._signallingType = EpicRtcSignallingType::PixelStreaming, }, Conference.GetInitReference())
41 Если (!ValidateResultRefCount(Conference, "Conference", Result, { EpicRtcErrorCode::Ok }, 2))
43   Возвращает false
46 Если (!ValidateRefCount(WebsocketFactory, "WebsocketFactory", 2))
48   Возвращает false
52 Вызывает Platform->ReleaseConference(ToEpicRtcStringView(ConferenceId))
55 Если (!ValidateRefCount(Conference, "Conference", 1))
57   Возвращает false
61 Объявляет — TRefCountPtr<EpicRtcConferenceInterface> NullConference;
62 Записывает в Result значение Platform->GetConference(ToEpicRtcStringView(ConferenceId), NullConference.GetInitReference())
63 Если (Result != EpicRtcErrorCode::ConferenceDoesNotExists)
65   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Failed to validate conference. Unexpected result. Expected (%ls), Actual (%ls)", *ToString(EpicRtcErrorCode::ConferenceDoesNotExists), *ToString(Result))
66   Возвращает false
69 Если (NullConference.GetReference() != nullptr)
71   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Failed to validate conference. Expected NullConference to reference a nullptr")
72   Возвращает false
77 Если (!ValidateRefCount(WebsocketFactory, "WebsocketFactory", 1))
79   Возвращает false
82 Возвращает true
```

<a id="sym-468851"></a>

## UE::PixelStreaming2::FPS2EpicRtcConferenceCreateTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcConferenceTest.cpp, строка 87 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2EpicRtcConferenceCreateTest,"System.Plugins.PixelStreaming2.FPS2EpicRtcConferenceCreateTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2EpicRtcConferenceCreateTest::RunTest(const FString & Parameters)
```

AST · строки 87–135

```
89 Объявляет — EpicRtcErrorCode Result;
91 Объявляет — TRefCountPtr<EpicRtcPlatformInterface> Platform;
92 Записывает в Result значение GetOrCreatePlatform({}, Platform.GetInitReference())
93 Если (!ValidatePlatform(Platform, Result, { EpicRtcErrorCode::Ok, EpicRtcErrorCode::FoundExistingPlatform }, 1))
95   Возвращает false
98 Объявляет — FUtf8String ConferenceId = "test_conference";
100 Объявляет — TRefCountPtr<EpicRtcConferenceInterface> Conference;
101 Записывает в Result значение Platform->CreateConference(ToEpicRtcStringView(ConferenceId), { ._signallingType = EpicRtcSignallingType::PixelStreaming, }, Conference.GetInitReference())
107 Если (!ValidateResultRefCount(Conference, "Conference", Result, { EpicRtcErrorCode::Ok }, 2))
109   Возвращает false
113 Объявляет — TRefCountPtr<EpicRtcConferenceInterface> BadConference;
114 Записывает в Result значение Platform->CreateConference(ToEpicRtcStringView(ConferenceId), { ._signallingType = EpicRtcSignallingType::PixelStreaming, }, BadConference.GetInitReference())
119 Если (Result != EpicRtcErrorCode::ConferenceAlreadyExists)
121   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Failed to validate conference. Unexpected result. Expected (%ls), Actual (%ls)", *ToString(EpicRtcErrorCode::ConferenceAlreadyExists), *ToString(Result))
122   Возвращает false
126 Вызывает Platform->ReleaseConference(ToEpicRtcStringView(ConferenceId))
129 Если (!ValidateRefCount(Conference, "Conference", 1))
131   Возвращает false
134 Возвращает true
```

<a id="sym-468852"></a>

## UE::PixelStreaming2::FPS2EpicRtcConferenceGetTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcConferenceTest.cpp, строка 139 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2EpicRtcConferenceGetTest,"System.Plugins.PixelStreaming2.FPS2EpicRtcConferenceGetTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2EpicRtcConferenceGetTest::RunTest(const FString & Parameters)
```

AST · строки 139–199

```
141 Объявляет — EpicRtcErrorCode Result;
143 Объявляет — TRefCountPtr<EpicRtcPlatformInterface> Platform;
144 Записывает в Result значение GetOrCreatePlatform({}, Platform.GetInitReference())
145 Если (!ValidatePlatform(Platform, Result, { EpicRtcErrorCode::Ok, EpicRtcErrorCode::FoundExistingPlatform }, 1))
147   Возвращает false
150 Объявляет — FUtf8String ConferenceId = "test_conference";
152 Объявляет — TRefCountPtr<EpicRtcConferenceInterface> Conference;
153 Записывает в Result значение Platform->CreateConference(ToEpicRtcStringView(ConferenceId), { ._signallingType = EpicRtcSignallingType::PixelStreaming, }, Conference.GetInitReference())
159 Если (!ValidateResultRefCount(Conference, "Conference", Result, { EpicRtcErrorCode::Ok }, 2))
161   Возвращает false
166 Объявляет — TRefCountPtr<EpicRtcConferenceInterface> SameConference;
167 Записывает в Result значение Platform->GetConference(ToEpicRtcStringView(ConferenceId), SameConference.GetInitReference())
169 Если (!ValidateResultRefCount(SameConference, "Conference", Result, { EpicRtcErrorCode::Ok }, 3))
171   Возвращает false
174 Если (Conference.GetReference() != SameConference.GetReference())
176   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Expected Conference and SameConference to reference the same pointer")
177   Возвращает false
181 Записывает в Result значение Platform->GetConference(ToEpicRtcStringView(ConferenceId), SameConference.GetInitReference())
183 Если (!ValidateResultRefCount(SameConference, "Conference", Result, { EpicRtcErrorCode::Ok }, 3))
185   Возвращает false
190 Вызывает Platform->ReleaseConference(ToEpicRtcStringView(ConferenceId))
193 Если (!ValidateRefCount(Conference, "Conference", 1))
195   Возвращает false
198 Возвращает true
```

<a id="sym-468853"></a>

## UE::PixelStreaming2::FPS2EpicRtcPlatformCreateTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcPlatformTest.cpp, строка 15 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2EpicRtcPlatformCreateTest,"System.Plugins.PixelStreaming2.FPS2EpicRtcPlatformCreateTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2EpicRtcPlatformCreateTest::RunTest(const FString & Parameters)
```

AST · строки 15–27

```
17 Объявляет — EpicRtcErrorCode Result;
19 Объявляет — TRefCountPtr<EpicRtcPlatformInterface> Platform;
20 Записывает в Result значение GetOrCreatePlatform({}, Platform.GetInitReference())
21 Если (!ValidatePlatform(Platform, Result, { EpicRtcErrorCode::Ok, EpicRtcErrorCode::FoundExistingPlatform }, 1))
23   Возвращает false
26 Возвращает true
```

<a id="sym-468854"></a>

## UE::PixelStreaming2::FPS2EpicRtcPlatformLifetimeTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcPlatformTest.cpp, строка 30 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2EpicRtcPlatformLifetimeTest,"System.Plugins.PixelStreaming2.FPS2EpicRtcPlatformLifetimeTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2EpicRtcPlatformLifetimeTest::RunTest(const FString & Parameters)
```

AST · строки 30–57

```
32 Объявляет — EpicRtcPlatformInterface* PlatformPtr;
33 Объявляет — uint32 CreationCount;
35 Объявляет — TRefCountPtr<EpicRtcPlatformInterface> Platform;
37 Объявляет — EpicRtcErrorCode Result = GetOrCreatePlatform({}, Platform.GetInitReference());
38 Если (!ValidatePlatform(Platform, Result, { EpicRtcErrorCode::Ok, EpicRtcErrorCode::FoundExistingPlatform }, 1))
40   Возвращает false
42 Записывает в CreationCount значение Platform->Count()
44 Записывает в PlatformPtr значение Platform.GetReference()
45 Вызывает PlatformPtr->AddRef()
50 Если (uint32 Count = PlatformPtr->Release(); Count != CreationCount-1 && Count != 0)
52   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Failed to validate platform. Platform has invalid reference count. Expected (%d), Actual (%d)", CreationCount-1, Count)
53   Возвращает false
56 Возвращает true
```

<a id="sym-468855"></a>

## UE::PixelStreaming2::FPS2EpicRtcPlatformGetTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcPlatformTest.cpp, строка 60 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2EpicRtcPlatformGetTest,"System.Plugins.PixelStreaming2.FPS2EpicRtcPlatformGetTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2EpicRtcPlatformGetTest::RunTest(const FString & Parameters)
```

AST · строки 60–86

```
62 Объявляет — EpicRtcErrorCode Result;
64 Объявляет — TRefCountPtr<EpicRtcPlatformInterface> Platform;
65 Записывает в Result значение GetOrCreatePlatform({}, Platform.GetInitReference())
66 Если (!ValidatePlatform(Platform, Result, { EpicRtcErrorCode::Ok, EpicRtcErrorCode::FoundExistingPlatform }, 1))
68   Возвращает false
71 Объявляет — TRefCountPtr<EpicRtcPlatformInterface> OtherPlatform;
73 Записывает в Result значение GetOrCreatePlatform({}, OtherPlatform.GetInitReference())
74 Если (!ValidatePlatform(OtherPlatform, Result, { EpicRtcErrorCode::FoundExistingPlatform }, 2))
76   Возвращает false
79 Если (Platform.GetReference() != OtherPlatform.GetReference())
81   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Expected Platform and OtherPlatform to reference the same pointer")
82   Возвращает false
85 Возвращает true
```

<a id="sym-468856"></a>

## UE::PixelStreaming2::FPS2EpicRtcRoomLifetimeTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcRoomTest.cpp, строка 16 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2EpicRtcRoomLifetimeTest,"System.Plugins.PixelStreaming2.FPS2EpicRtcRoomLifetimeTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2EpicRtcRoomLifetimeTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 16–152

```
18 Объявляет — EpicRtcErrorCode Result;
20 Объявляет — FUtf8String ConferenceId = "test_conference";
21 Объявляет — FUtf8String RoomId = "test_room";
22 Объявляет — FUtf8String SessionId = "test_session";
23 Объявляет — FUtf8String SessionUrl = "test_url";
26 Объявляет — TRefCountPtr<EpicRtcPlatformInterface> Platform;
27 Записывает в Result значение GetOrCreatePlatform({}, Platform.GetInitReference())
28 Если (!ValidatePlatform(Platform, Result, { EpicRtcErrorCode::Ok, EpicRtcErrorCode::FoundExistingPlatform }, 1))
30   Возвращает false
33 Объявляет — TRefCountPtr<FMockWebSocketFactory> WebsocketFactory = MakeRefCount<FMockWebSocketFactory>();
34 Объявляет — TSharedPtr<FMockWebSocket> MockWebsocketConnection;
35 Объявляет — TRefCountPtr<EpicRtcWebsocketInterface> Websocket = WebsocketFactory->Get(MockWebsocketConnection);
38 Объявляет — TSharedPtr<FMockManager> Manager = MakeShared<FMockManager>();
39 Записывает в Result значение Platform->CreateConference(ToEpicRtcStringView(ConferenceId), { ._websocketFactory = WebsocketFactory.GetReference(), ._signallingType = EpicRtcSignallingType::PixelStreaming, }, Manager->GetEpicRtcConference().GetInitReference())
46 Если (!ValidateResultRefCount(Manager->GetEpicRtcConference(), "Conference", Result, { EpicRtcErrorCode::Ok }, 2))
48   Возвращает false
52 Вызывает MockWebsocketConnection->OnConnected().AddLambda([MockWebsocketConnection]() { // simulate the signalling server sending an identify message on connection MockWebsocketConnection->OnMessage().Broadcast(R"({"type" : "identify"})"); })
57 Записывает в Manager->GetSessionObserver() значение MakeRefCount<FEpicRtcSessionObserver>(TObserver<IPixelStreaming2SessionObserver>(Manager))
58 Записывает в Manager->GetRoomObserver() значение MakeRefCount<FEpicRtcRoomObserver>(TObserver<IPixelStreaming2RoomObserver>(Manager))
59 Записывает в Manager->GetAudioTrackObserverFactory() значение MakeRefCount<FEpicRtcAudioTrackObserverFactory>(TObserver<IPixelStreaming2AudioTrackObserver>(Manager))
60 Записывает в Manager->GetDataTrackObserverFactory() значение MakeRefCount<FEpicRtcDataTrackObserverFactory>(TObserver<IPixelStreaming2DataTrackObserver>(Manager))
61 Записывает в Manager->GetVideoTrackObserverFactory() значение MakeRefCount<FEpicRtcVideoTrackObserverFactory>(TObserver<IPixelStreaming2VideoTrackObserver>(Manager))
63 Объявляет — EpicRtcSessionState SessionState = EpicRtcSessionState::Disconnected;
64 Объявляет — EpicRtcRoomState RoomState = EpicRtcRoomState::Failed;
66 Вызывает Manager->OnSessionStateUpdateNative.AddLambda([this, RoomId, Manager, &SessionState](const EpicRtcSessionState State) { switch (State) { case EpicRtcSessionState::Connected: { // Create and validate room EpicRtcConnectionConfig ConnectionConfig = { ._iceServers = { ._ptr = nullptr, ._size = 0 }, ._iceConnectionPolicy = EpicRtcIcePolicy::All, ._disableTcpCandidates = false }; EpicRtcRoomConfig RoomConfig = { ._id = ToEpicRtcStringView(RoomId), ._connectionConfig = ConnectionConfig, ._ticket = { ._ptr = nullptr, ._length = 0 }, ._joinParameters = EpicRtcSignallingJoinParameters{ ._options = nullptr, ._reservedAudioStreamsMaxPoolSize = 0, ._audioOnly = false }, ._observer = Manager->GetRoomObserver(), ._audioTrackObserverFactory = Manager->GetAudioTrackObserverFactory(), ._dataTrackObserverFactory = Manager->GetDataTrackObserverFactory(), ._videoTrackObserverFactory = Manager->GetVideoTrackObserverFactory() }; EpicRtcErrorCode Result = Manager->GetEpicRtcSession()->CreateRoom(RoomConfig, Manager->GetEpicRtcRoom().GetInitReference()); ValidateResultRefCount(Manager->GetEpicRtcRoom(), "Room", Result, { EpicRtcErrorCode::Ok }, 2); break; } case EpicRtcSessionState::Disconnected: case EpicRtcSessionState::New: case EpicRtcSessionState::Pending: case EpicRtcSessionState::Failed: case EpicRtcSessionState::Exiting: default: break; } SessionState = State; })
108 Вызывает Manager->OnSessionErrorUpdateNative.AddLambda([](EpicRtcErrorCode Error) { UE_LOGF(LogPixelStreaming2RTC, Error, "Manager->OnSessionErrorUpdate() {%d}", EnumToUnderlyingType(Error)); })
112 Вызывает Manager->OnRoomStateUpdateNative.AddLambda([this, &RoomState](const EpicRtcRoomState State) { UE_LOGF(LogPixelStreaming2RTC, Log, "Manager->OnRoomStateUpdate() Old State (%ls), New State (%ls)", *ToString(RoomState), *ToString(State)); RoomState = State; })
118 Объявляет — EpicRtcSessionConfig SessionConfig = { ._id = ToEpicRtcStringView(SessionId), ._url = ToEpicRtcStringView(SessionUrl), ._observer = Manager->GetSessionObserver() };
124 Записывает в Result значение Manager->GetEpicRtcConference()->CreateSession(SessionConfig, Manager->GetEpicRtcSession().GetInitReference())
126 Если (!ValidateResultRefCount(Manager->GetEpicRtcSession(), "Session", Result, { EpicRtcErrorCode::Ok }, 2))
128   Возвращает false
131 Записывает в Result значение Manager->GetEpicRtcSession()->Connect()
132 Если (!ValidateResultRefCount(Manager->GetEpicRtcSession(), "Session", Result, { EpicRtcErrorCode::Ok }, 2))
134   Возвращает false
137 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FTickAndWaitOrTimeout(Manager, 5.0, [&SessionState]() { return SessionState == EpicRtcSessionState::Connected; }))
139 Объявляет — ADD_LATENT_AUTOMATION_COMMAND(FDisconnectRoom(Manager))
140 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FTickAndWaitOrTimeout(Manager, 5.0, [&RoomState]() { return RoomState == EpicRtcRoomState::Left; }))
141 Объявляет — ADD_LATENT_AUTOMATION_COMMAND(FCleanupRoom(Manager, RoomId))
143 Объявляет — ADD_LATENT_AUTOMATION_COMMAND(FDisconnectSession(Manager))
144 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FTickAndWaitOrTimeout(Manager, 5.0, [&SessionState]() { return SessionState == EpicRtcSessionState::Disconnected; }))
145 Объявляет — ADD_LATENT_AUTOMATION_COMMAND(FCleanupSession(Manager, SessionId))
147 Объявляет — ADD_LATENT_AUTOMATION_COMMAND(FCleanupConference(Platform, ConferenceId))
149 Объявляет — ADD_LATENT_AUTOMATION_COMMAND(FCleanupManager(Manager))
151 Возвращает true
```

<a id="sym-468857"></a>

## UE::PixelStreaming2::FPS2EpicRtcRoomLifetimeTest::RunTest::__anonfa324fec0102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcRoomTest.cpp, строка 52 · function

```
UE::PixelStreaming2::FPS2EpicRtcRoomLifetimeTest::RunTest::__anonfa324fec0102()
```

Лямбда AST · строки 52–55

```
52 Захват лямбды — [MockWebsocketConnection]
54 Вызывает MockWebsocketConnection->OnMessage().Broadcast(R"({"type" : "identify"})")
```

<a id="sym-468858"></a>

## UE::PixelStreaming2::FPS2EpicRtcRoomLifetimeTest::RunTest::__anonfa324fec0202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcRoomTest.cpp, строка 66 · function

```
UE::PixelStreaming2::FPS2EpicRtcRoomLifetimeTest::RunTest::__anonfa324fec0202(const EpicRtcSessionState State)
```

Лямбда AST · строки 66–106

```
66 Захват лямбды — [this, RoomId, Manager, &SessionState]
67 Выбор ветви — switch (State)
69   Ветка EpicRtcSessionState::Connected
72     Объявляет — EpicRtcConnectionConfig ConnectionConfig = { ._iceServers = { ._ptr = nullptr, ._size = 0 }, ._iceConnectionPolicy = EpicRtcIcePolicy::All, ._disableTcpCandidates = false };
78     Объявляет — EpicRtcRoomConfig RoomConfig = { ._id = ToEpicRtcStringView(RoomId), ._connectionConfig = ConnectionConfig, ._ticket = { ._ptr = nullptr, ._length = 0 }, ._joinParameters = EpicRtcSignallingJoinParameters{ ._options = nullptr, ._reservedAudioStreamsMaxPoolSize = 0, ._audioOnly = false }, ._observer = Manager->GetRoomObserver(), ._audioTrackObserverFactory = Manager->GetAudioTrackObserverFactory(), ._dataTrackObserverFactory = Manager->GetDataTrackObserverFactory(), ._videoTrackObserverFactory = Manager->GetVideoTrackObserverFactory() };
93     Объявляет — EpicRtcErrorCode Result = Manager->GetEpicRtcSession()->CreateRoom(RoomConfig, Manager->GetEpicRtcRoom().GetInitReference());
94     Вызывает ValidateResultRefCount(Manager->GetEpicRtcRoom(), "Room", Result, { EpicRtcErrorCode::Ok }, 2)
95     Выходит из ближайшего цикла или switch — break;
97   Ветка EpicRtcSessionState::Disconnected
98   Ветка EpicRtcSessionState::New
99   Ветка EpicRtcSessionState::Pending
100   Ветка EpicRtcSessionState::Failed
101   Ветка EpicRtcSessionState::Exiting
102   Ветка default
103     Выходит из ближайшего цикла или switch — break;
105 Записывает в SessionState значение State
```

<a id="sym-468859"></a>

## UE::PixelStreaming2::FPS2EpicRtcRoomLifetimeTest::RunTest::__anonfa324fec0302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcRoomTest.cpp, строка 108 · function

```
UE::PixelStreaming2::FPS2EpicRtcRoomLifetimeTest::RunTest::__anonfa324fec0302(EpicRtcErrorCode Error)
```

Лямбда AST · строки 108–110

```
108 Захват лямбды — []
109 Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Manager->OnSessionErrorUpdate() {%d}", EnumToUnderlyingType(Error))
```

<a id="sym-468860"></a>

## UE::PixelStreaming2::FPS2EpicRtcRoomLifetimeTest::RunTest::__anonfa324fec0402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcRoomTest.cpp, строка 112 · function

```
UE::PixelStreaming2::FPS2EpicRtcRoomLifetimeTest::RunTest::__anonfa324fec0402(const EpicRtcRoomState State)
```

Лямбда AST · строки 112–115

```
112 Захват лямбды — [this, &RoomState]
113 Вызывает UE_LOGF(LogPixelStreaming2RTC, Log, "Manager->OnRoomStateUpdate() Old State (%ls), New State (%ls)", *ToString(RoomState), *ToString(State))
114 Записывает в RoomState значение State
```

<a id="sym-468861"></a>

## UE::PixelStreaming2::FPS2EpicRtcRoomLifetimeTest::RunTest::__anonfa324fec0502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcRoomTest.cpp, строка 137 · function

```
UE::PixelStreaming2::FPS2EpicRtcRoomLifetimeTest::RunTest::__anonfa324fec0502()
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — [&SessionState]
137 Возвращает SessionState == EpicRtcSessionState::Connected
```

<a id="sym-468862"></a>

## UE::PixelStreaming2::FPS2EpicRtcRoomLifetimeTest::RunTest::__anonfa324fec0602

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcRoomTest.cpp, строка 140 · function

```
UE::PixelStreaming2::FPS2EpicRtcRoomLifetimeTest::RunTest::__anonfa324fec0602()
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — [&RoomState]
140 Возвращает RoomState == EpicRtcRoomState::Left
```

<a id="sym-468863"></a>

## UE::PixelStreaming2::FPS2EpicRtcRoomLifetimeTest::RunTest::__anonfa324fec0702

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcRoomTest.cpp, строка 144 · function

```
UE::PixelStreaming2::FPS2EpicRtcRoomLifetimeTest::RunTest::__anonfa324fec0702()
```

Лямбда AST · строки 144–144

```
144 Захват лямбды — [&SessionState]
144 Возвращает SessionState == EpicRtcSessionState::Disconnected
```

<a id="sym-468864"></a>

## UE::PixelStreaming2::FPS2EpicRtcSessionLifetimeTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcSessionTest.cpp, строка 18 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2EpicRtcSessionLifetimeTest,"System.Plugins.PixelStreaming2.FPS2EpicRtcSessionLifetimeTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2EpicRtcSessionLifetimeTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 18–72

```
20 Объявляет — EpicRtcErrorCode Result;
22 Объявляет — FUtf8String ConferenceId = "test_conference";
23 Объявляет — FUtf8String SessionId = "test_session";
24 Объявляет — FUtf8String SessionUrl = "test_url";
27 Объявляет — TRefCountPtr<EpicRtcPlatformInterface> Platform;
28 Записывает в Result значение GetOrCreatePlatform({}, Platform.GetInitReference())
29 Если (!ValidatePlatform(Platform, Result, { EpicRtcErrorCode::Ok, EpicRtcErrorCode::FoundExistingPlatform }, 1))
31   Возвращает false
34 Объявляет — TRefCountPtr<FMockWebSocketFactory> WebsocketFactory = MakeRefCount<FMockWebSocketFactory>();
37 Объявляет — TSharedPtr<FMockManager> Manager = MakeShared<FMockManager>();
38 Записывает в Result значение Platform->CreateConference(ToEpicRtcStringView(ConferenceId), { ._websocketFactory = WebsocketFactory.GetReference(), ._signallingType = EpicRtcSignallingType::PixelStreaming, }, Manager->GetEpicRtcConference().GetInitReference())
45 Если (!ValidateResultRefCount(Manager->GetEpicRtcConference(), "Conference", Result, { EpicRtcErrorCode::Ok }, 2))
47   Возвращает false
51 Записывает в Manager->GetSessionObserver() значение MakeRefCount<FEpicRtcSessionObserver>(TObserver<IPixelStreaming2SessionObserver>(Manager))
54 Объявляет — EpicRtcSessionConfig SessionConfig = { ._id = ToEpicRtcStringView(SessionId), ._url = ToEpicRtcStringView(SessionUrl), ._observer = Manager->GetSessionObserver() };
60 Записывает в Result значение Manager->GetEpicRtcConference()->CreateSession(SessionConfig, Manager->GetEpicRtcSession().GetInitReference())
62 Если (!ValidateResultRefCount(Manager->GetEpicRtcSession(), "Session", Result, { EpicRtcErrorCode::Ok }, 2))
64   Возвращает false
67 Объявляет — ADD_LATENT_AUTOMATION_COMMAND(FCleanupSession(Manager, SessionId))
68 Объявляет — ADD_LATENT_AUTOMATION_COMMAND(FCleanupConference(Platform, ConferenceId))
69 Объявляет — ADD_LATENT_AUTOMATION_COMMAND(FCleanupManager(Manager))
71 Возвращает true
```

<a id="sym-468865"></a>

## UE::PixelStreaming2::FPS2EpicRtcStreamerDelegateTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcStreamerTest.cpp, строка 18 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2EpicRtcStreamerDelegateTest,"System.Plugins.PixelStreaming2.FPS2EpicRtcStreamerDelegateTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2EpicRtcStreamerDelegateTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 18–75

```
20 Объявляет — int32 StreamerPort = TestUtils::NextStreamerPort();
21 Объявляет — int32 PlayerPort = TestUtils::NextPlayerPort();
23 Объявляет — TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = CreateSignallingServer(StreamerPort, PlayerPort);
25 Объявляет — FString StreamerName(FString::Printf(TEXT("MockStreamer%d"), StreamerPort));
26 Объявляет — TSharedPtr<IPixelStreaming2Streamer> Streamer = CreateStreamer(StreamerName, StreamerPort);
28 Объявляет — UPixelStreaming2Delegates* Delegates = UPixelStreaming2Delegates::Get();
29 Если (!Delegates)
31   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Failed to obtain delegates pointer. FPS2EpicRtcStreamerDelegateTest will not continue!")
32   Возвращает true
35 Объявляет — TSharedPtr<bool> bConnectedToSignallingServerNative = MakeShared<bool>(false);
36 Вызывает Delegates->OnConnectedToSignallingServerNative.AddLambda([StreamerName, bConnectedToSignallingServerNative](FString ConnectedStreamer) { if (ConnectedStreamer == StreamerName) { *(bConnectedToSignallingServerNative.Get()) = true; } })
43 Объявляет — TSharedPtr<bool> bDisconnectedFromSignallingServerNative = MakeShared<bool>(false);
44 Вызывает Delegates->OnDisconnectedFromSignallingServerNative.AddLambda([StreamerName, bDisconnectedFromSignallingServerNative](FString ConnectedStreamer) { if (ConnectedStreamer == StreamerName) { *(bDisconnectedFromSignallingServerNative.Get()) = true; } })
51 Объявляет — TSharedPtr<bool> bStreamingStarted = MakeShared<bool>(false);
52 Вызывает Streamer->OnStreamingStarted().AddLambda([bStreamingStarted](IPixelStreaming2Streamer*) { *(bStreamingStarted.Get()) = true; })
56 Объявляет — TSharedPtr<bool> bStreamingStopped = MakeShared<bool>(false);
57 Вызывает Streamer->OnStreamingStopped().AddLambda([bStreamingStopped](IPixelStreaming2Streamer*) { *(bStreamingStopped.Get()) = true; })
62 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([Streamer]() { Streamer->StartStreaming(); }))
63 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForBoolOrTimeout(TEXT("Check streaming started"), 5.0, Streamer, bStreamingStarted, true))
64 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForBoolOrTimeout(TEXT("Check connected to signalling server"), 5.0, Streamer, bConnectedToSignallingServerNative, true))
66 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitSeconds(1.0))
68 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([Streamer]() { Streamer->StopStreaming(); }))
69 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForBoolOrTimeout(TEXT("Check streaming stopped"), 5.0, Streamer, bStreamingStopped, true))
70 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForBoolOrTimeout(TEXT("Check disconnected from signalling server"), 5.0, Streamer, bDisconnectedFromSignallingServerNative, true))
72 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCleanupAllPlayers(SignallingServer, Streamer, { }))
74 Возвращает true
```

<a id="sym-468866"></a>

## UE::PixelStreaming2::FPS2EpicRtcStreamerDelegateTest::RunTest::__anon15a483d20102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcStreamerTest.cpp, строка 36 · function

```
UE::PixelStreaming2::FPS2EpicRtcStreamerDelegateTest::RunTest::__anon15a483d20102(FString ConnectedStreamer)
```

Лямбда AST · строки 36–41

```
36 Захват лямбды — [StreamerName, bConnectedToSignallingServerNative]
37 Если (ConnectedStreamer == StreamerName)
39   Записывает в *(bConnectedToSignallingServerNative.Get()) значение true
```

<a id="sym-468867"></a>

## UE::PixelStreaming2::FPS2EpicRtcStreamerDelegateTest::RunTest::__anon15a483d20202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcStreamerTest.cpp, строка 44 · function

```
UE::PixelStreaming2::FPS2EpicRtcStreamerDelegateTest::RunTest::__anon15a483d20202(FString ConnectedStreamer)
```

Лямбда AST · строки 44–49

```
44 Захват лямбды — [StreamerName, bDisconnectedFromSignallingServerNative]
45 Если (ConnectedStreamer == StreamerName)
47   Записывает в *(bDisconnectedFromSignallingServerNative.Get()) значение true
```

<a id="sym-468868"></a>

## UE::PixelStreaming2::FPS2EpicRtcStreamerDelegateTest::RunTest::__anon15a483d20302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcStreamerTest.cpp, строка 52 · function

```
UE::PixelStreaming2::FPS2EpicRtcStreamerDelegateTest::RunTest::__anon15a483d20302(IPixelStreaming2Streamer*)
```

Лямбда AST · строки 52–54

```
52 Захват лямбды — [bStreamingStarted]
53 Записывает в *(bStreamingStarted.Get()) значение true
```

<a id="sym-468869"></a>

## UE::PixelStreaming2::FPS2EpicRtcStreamerDelegateTest::RunTest::__anon15a483d20402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcStreamerTest.cpp, строка 57 · function

```
UE::PixelStreaming2::FPS2EpicRtcStreamerDelegateTest::RunTest::__anon15a483d20402(IPixelStreaming2Streamer*)
```

Лямбда AST · строки 57–59

```
57 Захват лямбды — [bStreamingStopped]
58 Записывает в *(bStreamingStopped.Get()) значение true
```

<a id="sym-468870"></a>

## UE::PixelStreaming2::FPS2EpicRtcStreamerDelegateTest::RunTest::__anon15a483d20502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcStreamerTest.cpp, строка 62 · function

```
UE::PixelStreaming2::FPS2EpicRtcStreamerDelegateTest::RunTest::__anon15a483d20502()
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — [Streamer]
62 Вызывает Streamer->StartStreaming()
```

<a id="sym-468871"></a>

## UE::PixelStreaming2::FPS2EpicRtcStreamerDelegateTest::RunTest::__anon15a483d20602

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcStreamerTest.cpp, строка 68 · function

```
UE::PixelStreaming2::FPS2EpicRtcStreamerDelegateTest::RunTest::__anon15a483d20602()
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — [Streamer]
68 Вызывает Streamer->StopStreaming()
```

<a id="sym-468872"></a>

## UE::PixelStreaming2::FPS2EpicRtcStreamerReconnectTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcStreamerTest.cpp, строка 78 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2EpicRtcStreamerReconnectTest,"System.Plugins.PixelStreaming2.FPS2EpicRtcStreamerReconnectTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2EpicRtcStreamerReconnectTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 78–163

```
80 Объявляет — int32 StreamerPort = TestUtils::NextStreamerPort();
81 Объявляет — int32 PlayerPort = TestUtils::NextPlayerPort();
83 Объявляет — TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = CreateSignallingServer(StreamerPort, PlayerPort);
85 Объявляет — FString StreamerName(FString::Printf(TEXT("MockStreamer%d"), StreamerPort));
86 Объявляет — TSharedPtr<IPixelStreaming2Streamer> Streamer = CreateStreamer(StreamerName, StreamerPort);
88 Объявляет — UPixelStreaming2Delegates* Delegates = UPixelStreaming2Delegates::Get();
89 Если (!Delegates)
91   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Failed to obtain delegates pointer. FPS2EpicRtcStreamerReconnectTest will not continue!")
92   Возвращает true
95 Объявляет — TSharedPtr<bool> bConnectedToSignallingServerNative = MakeShared<bool>(false);
96 Вызывает Delegates->OnConnectedToSignallingServerNative.AddLambda([StreamerName, bConnectedToSignallingServerNative](FString ConnectedStreamer) { if (ConnectedStreamer == StreamerName) { *(bConnectedToSignallingServerNative.Get()) = true; } })
103 Объявляет — TSharedPtr<bool> bDisconnectedFromSignallingServerNative = MakeShared<bool>(false);
104 Вызывает Delegates->OnDisconnectedFromSignallingServerNative.AddLambda([StreamerName, bDisconnectedFromSignallingServerNative](FString ConnectedStreamer) { if (ConnectedStreamer == StreamerName) { *(bDisconnectedFromSignallingServerNative.Get()) = true; } })
111 Объявляет — TSharedPtr<bool> bStreamingStarted = MakeShared<bool>(false);
112 Вызывает Streamer->OnStreamingStarted().AddLambda([bStreamingStarted](IPixelStreaming2Streamer*) { *(bStreamingStarted.Get()) = true; })
116 Объявляет — TSharedPtr<bool> bStreamingStopped = MakeShared<bool>(false);
117 Вызывает Streamer->OnStreamingStopped().AddLambda([bStreamingStopped](IPixelStreaming2Streamer*) { *(bStreamingStopped.Get()) = true; })
122 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([Streamer]() { Streamer->StartStreaming(); }))
123 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForBoolOrTimeout(TEXT("Check streaming started"), 5.0, Streamer, bStreamingStarted, true))
124 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForBoolOrTimeout(TEXT("Check connected to signalling server"), 5.0, Streamer, bConnectedToSignallingServerNative, true))
126 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitSeconds(1.0))
128 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([SignallingServer]() { SignallingServer->Stop(); }))
129 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForBoolOrTimeout(TEXT("Check streaming stopped from SS going away"), 5.0, Streamer, bStreamingStopped, true))
130 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForBoolOrTimeout(TEXT("Check disconnected from signalling server from SS going away"), 5.0, Streamer, bDisconnectedFromSignallingServerNative, true))
132 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([bStreamingStarted, bConnectedToSignallingServerNative, bStreamingStopped, bDisconnectedFromSignallingServerNative]() { *(bStreamingStarted.Get()) = false; *(bConnectedToSignallingServerNative.Get()) = false; *(bStreamingStopped.Get()) = false; *(bDisconnectedFromSignallingServerNative.Get()) = false; }))
139 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([SignallingServer, StreamerPort, PlayerPort]() { UE::PixelStreaming2Servers::FLaunchArgs LaunchArgs; LaunchArgs.ProcessArgs = FString::Printf(TEXT("--StreamerPort=%d --HttpPort=%d"), StreamerPort, PlayerPort); bool bLaunchedSignallingServer = SignallingServer->Launch(LaunchArgs); if (!bLaunchedSignallingServer) { UE_LOGF(LogPixelStreaming2RTC, Error, "Failed to relaunch signalling server."); } }))
149 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitSeconds(2 * UPixelStreaming2PluginSettings::CVarSignalingReconnectInterval.GetValueOnAnyThread()))
150 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForBoolOrTimeout(TEXT("Check streaming restarted"), 5.0, Streamer, bStreamingStarted, true))
151 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForBoolOrTimeout(TEXT("Check reconnected to signalling server"), 5.0, Streamer, bConnectedToSignallingServerNative, true))
153 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitSeconds(1.0))
155 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([Streamer]() { Streamer->StopStreaming(); }))
156 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForBoolOrTimeout(TEXT("Check streaming stopped"), 5.0, Streamer, bStreamingStopped, true))
157 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForBoolOrTimeout(TEXT("Check disconnected from signalling server"), 5.0, Streamer, bDisconnectedFromSignallingServerNative, true))
160 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCleanupAllPlayers(SignallingServer, Streamer, { }))
162 Возвращает true
```

<a id="sym-468873"></a>

## UE::PixelStreaming2::FPS2EpicRtcStreamerReconnectTest::RunTest::__anon15a483d20702

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcStreamerTest.cpp, строка 96 · function

```
UE::PixelStreaming2::FPS2EpicRtcStreamerReconnectTest::RunTest::__anon15a483d20702(FString ConnectedStreamer)
```

Лямбда AST · строки 96–101

```
96 Захват лямбды — [StreamerName, bConnectedToSignallingServerNative]
97 Если (ConnectedStreamer == StreamerName)
99   Записывает в *(bConnectedToSignallingServerNative.Get()) значение true
```

<a id="sym-468874"></a>

## UE::PixelStreaming2::FPS2EpicRtcStreamerReconnectTest::RunTest::__anon15a483d20802

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcStreamerTest.cpp, строка 104 · function

```
UE::PixelStreaming2::FPS2EpicRtcStreamerReconnectTest::RunTest::__anon15a483d20802(FString ConnectedStreamer)
```

Лямбда AST · строки 104–109

```
104 Захват лямбды — [StreamerName, bDisconnectedFromSignallingServerNative]
105 Если (ConnectedStreamer == StreamerName)
107   Записывает в *(bDisconnectedFromSignallingServerNative.Get()) значение true
```

<a id="sym-468875"></a>

## UE::PixelStreaming2::FPS2EpicRtcStreamerReconnectTest::RunTest::__anon15a483d20902

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcStreamerTest.cpp, строка 112 · function

```
UE::PixelStreaming2::FPS2EpicRtcStreamerReconnectTest::RunTest::__anon15a483d20902(IPixelStreaming2Streamer*)
```

Лямбда AST · строки 112–114

```
112 Захват лямбды — [bStreamingStarted]
113 Записывает в *(bStreamingStarted.Get()) значение true
```

<a id="sym-468876"></a>

## UE::PixelStreaming2::FPS2EpicRtcStreamerReconnectTest::RunTest::__anon15a483d20a02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcStreamerTest.cpp, строка 117 · function

```
UE::PixelStreaming2::FPS2EpicRtcStreamerReconnectTest::RunTest::__anon15a483d20a02(IPixelStreaming2Streamer*)
```

Лямбда AST · строки 117–119

```
117 Захват лямбды — [bStreamingStopped]
118 Записывает в *(bStreamingStopped.Get()) значение true
```

<a id="sym-468877"></a>

## UE::PixelStreaming2::FPS2EpicRtcStreamerReconnectTest::RunTest::__anon15a483d20b02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcStreamerTest.cpp, строка 122 · function

```
UE::PixelStreaming2::FPS2EpicRtcStreamerReconnectTest::RunTest::__anon15a483d20b02()
```

Лямбда AST · строки 122–122

```
122 Захват лямбды — [Streamer]
122 Вызывает Streamer->StartStreaming()
```

<a id="sym-468878"></a>

## UE::PixelStreaming2::FPS2EpicRtcStreamerReconnectTest::RunTest::__anon15a483d20c02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcStreamerTest.cpp, строка 128 · function

```
UE::PixelStreaming2::FPS2EpicRtcStreamerReconnectTest::RunTest::__anon15a483d20c02()
```

Лямбда AST · строки 128–128

```
128 Захват лямбды — [SignallingServer]
128 Вызывает SignallingServer->Stop()
```

<a id="sym-468879"></a>

## UE::PixelStreaming2::FPS2EpicRtcStreamerReconnectTest::RunTest::__anon15a483d20d02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcStreamerTest.cpp, строка 132 · function

```
UE::PixelStreaming2::FPS2EpicRtcStreamerReconnectTest::RunTest::__anon15a483d20d02()
```

Лямбда AST · строки 132–137

```
132 Захват лямбды — [bStreamingStarted, bConnectedToSignallingServerNative, bStreamingStopped, bDisconnectedFromSignallingServerNative]
133 Записывает в *(bStreamingStarted.Get()) значение false
134 Записывает в *(bConnectedToSignallingServerNative.Get()) значение false
135 Записывает в *(bStreamingStopped.Get()) значение false
136 Записывает в *(bDisconnectedFromSignallingServerNative.Get()) значение false
```

<a id="sym-468880"></a>

## UE::PixelStreaming2::FPS2EpicRtcStreamerReconnectTest::RunTest::__anon15a483d20e02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcStreamerTest.cpp, строка 139 · function

```
UE::PixelStreaming2::FPS2EpicRtcStreamerReconnectTest::RunTest::__anon15a483d20e02()
```

Лямбда AST · строки 139–147

```
139 Захват лямбды — [SignallingServer, StreamerPort, PlayerPort]
140 Объявляет — UE::PixelStreaming2Servers::FLaunchArgs LaunchArgs;
141 Записывает в LaunchArgs.ProcessArgs значение FString::Printf(TEXT("--StreamerPort=%d --HttpPort=%d"), StreamerPort, PlayerPort)
142 Объявляет — bool bLaunchedSignallingServer = SignallingServer->Launch(LaunchArgs);
143 Если (!bLaunchedSignallingServer)
145   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Failed to relaunch signalling server.")
```

<a id="sym-468881"></a>

## UE::PixelStreaming2::FPS2EpicRtcStreamerReconnectTest::RunTest::__anon15a483d20f02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcStreamerTest.cpp, строка 155 · function

```
UE::PixelStreaming2::FPS2EpicRtcStreamerReconnectTest::RunTest::__anon15a483d20f02()
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — [Streamer]
155 Вызывает Streamer->StopStreaming()
```

<a id="sym-468882"></a>

## UE::PixelStreaming2::FTickAndWaitOrTimeout::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.cpp, строка 7 · function

```
bool UE::PixelStreaming2::FTickAndWaitOrTimeout::Update()
```

AST · строки 7–29

```
9 Если (Manager->GetEpicRtcConference())
11   Цикл с условием — while (Manager->GetEpicRtcConference()->NeedsTick())
13     Вызывает Manager->GetEpicRtcConference()->Tick()
17 Если (CheckFunc())
19   Возвращает true
22 Объявляет — double DeltaTime = FPlatformTime::Seconds() - StartTime;
23 Если (DeltaTime > TimeoutSeconds)
25   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Timed out")
26   Возвращает true
28 Возвращает false
```

<a id="sym-468883"></a>

## UE::PixelStreaming2::FDisconnectRoom::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.cpp, строка 31 · function

```
bool UE::PixelStreaming2::FDisconnectRoom::Update()
```

AST · строки 31–44

```
33 Объявляет — TRefCountPtr<EpicRtcRoomInterface>& Room = Manager->GetEpicRtcRoom();
35 Если (!Room)
37   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Unable to disconnect room, Room does not exist")
38   Возвращает true
41 Вызывает Room->Leave()
43 Возвращает true
```

<a id="sym-468884"></a>

## UE::PixelStreaming2::FCleanupRoom::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.cpp, строка 46 · function

```
bool UE::PixelStreaming2::FCleanupRoom::Update()
```

AST · строки 46–95

```
48 Объявляет — TRefCountPtr<EpicRtcRoomInterface>& Room = Manager->GetEpicRtcRoom();
49 Если (!Room)
51   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Unable to update room, Room does not exist")
52   Возвращает true
55 Вызывает Manager->GetEpicRtcSession()->RemoveRoom(ToEpicRtcStringView(RoomId))
58 Если (Manager->GetEpicRtcRoom()->Count() != 1)
60   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Room has invalid reference count. Expected 1, Actual (%d)", Manager->GetEpicRtcRoom()->Count())
61   Возвращает true
67 Объявляет — EpicRtcRoomInterface* RoomPtr = Room.GetReference();
68 Вызывает RoomPtr->AddRef()
69 Записывает в Room значение nullptr
70 Если (uint32 Count = RoomPtr->Release(); Count != 0)
72   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Room has invalid reference count. Expected 0, Actual (%d)", Count)
76 Если (Manager->GetAudioTrackObserverFactory()->Count() != 1)
78   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "AudioTrackObserverFactory has invalid reference count. Expected 1, Actual (%d)", Manager->GetAudioTrackObserverFactory()->Count())
79   Возвращает true
82 Если (Manager->GetVideoTrackObserverFactory()->Count() != 1)
84   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "VideoTrackObserverFactory has invalid reference count. Expected 1, Actual (%d)", Manager->GetVideoTrackObserverFactory()->Count())
85   Возвращает true
88 Если (Manager->GetDataTrackObserverFactory()->Count() != 1)
90   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "DataTrackObserverFactory has invalid reference count. Expected 1, Actual (%d)", Manager->GetDataTrackObserverFactory()->Count())
91   Возвращает true
94 Возвращает true
```

<a id="sym-468885"></a>

## UE::PixelStreaming2::FDisconnectSession::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.cpp, строка 97 · function

```
bool UE::PixelStreaming2::FDisconnectSession::Update()
```

AST · строки 97–102

```
99 Вызывает Manager->GetEpicRtcSession()->Disconnect(EpicRtcStringView{})
101 Возвращает true
```

<a id="sym-468886"></a>

## UE::PixelStreaming2::FCleanupSession::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.cpp, строка 104 · function

```
bool UE::PixelStreaming2::FCleanupSession::Update()
```

AST · строки 104–126

```
106 Вызывает Manager->GetEpicRtcConference()->RemoveSession(ToEpicRtcStringView(SessionId))
109 Если (Manager->GetEpicRtcSession()->Count() != 1)
111   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Session has invalid reference count. Expected 1, Actual (%d)", Manager->GetEpicRtcSession()->Count())
112   Возвращает true
116 Записывает в Manager->GetEpicRtcSession() значение nullptr
119 Если (Manager->GetSessionObserver()->Count() != 1)
121   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "SessionObserver has invalid reference count. Expected 1, Actual (%d)", Manager->GetSessionObserver()->Count())
122   Возвращает true
125 Возвращает true
```

<a id="sym-468887"></a>

## UE::PixelStreaming2::FCleanupConference::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.cpp, строка 128 · function

```
bool UE::PixelStreaming2::FCleanupConference::Update()
```

AST · строки 128–133

```
130 Вызывает Platform->ReleaseConference(ToEpicRtcStringView(ConferenceId))
132 Возвращает true
```

<a id="sym-468888"></a>

## UE::PixelStreaming2::FValidateRefCount::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.cpp, строка 135 · function

```
bool UE::PixelStreaming2::FValidateRefCount::Update()
```

AST · строки 135–144

```
137 Если (RefCountInterface->Count() != 1)
139   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Object has invalid reference count. Expected (%d), Actual (%d)", 1, RefCountInterface->Count())
140   Возвращает true
143 Возвращает true
```

<a id="sym-468889"></a>

## UE::PixelStreaming2::FCleanupManager::Update

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.cpp, строка 146 · function

```
bool UE::PixelStreaming2::FCleanupManager::Update()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 146–149

```
148 Возвращает true
```

<a id="sym-468890"></a>

## UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 39 · prototype

```
UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnSessionStateUpdate,const EpicRtcSessionState)
```

[Одноимённые определения макроса](macros.md#macro-377)

Комментарий исходника

```
Begin IPixelStreaming2SessionObserver
```

<a id="sym-468891"></a>

## UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 42 · prototype

```
UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnSessionErrorUpdate,const EpicRtcErrorCode)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-468892"></a>

## UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 45 · prototype

```
UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnSessionRoomsAvailableUpdate,EpicRtcStringArrayInterface *)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-468893"></a>

## UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 50 · prototype

```
UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnRoomStateUpdate,const EpicRtcRoomState)
```

[Одноимённые определения макроса](macros.md#macro-377)

Комментарий исходника

```
Begin IPixelStreaming2RoomObserver
```

<a id="sym-468894"></a>

## UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 53 · prototype

```
UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnRoomJoinedUpdate,EpicRtcParticipantInterface *)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-468895"></a>

## UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 56 · prototype

```
UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnRoomLeftUpdate,const EpicRtcStringView)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-468896"></a>

## UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 59 · prototype

```
UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnAudioTrackUpdate,EpicRtcParticipantInterface *,EpicRtcAudioTrackInterface *)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-468897"></a>

## UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 62 · prototype

```
UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnVideoTrackUpdate,EpicRtcParticipantInterface *,EpicRtcVideoTrackInterface *)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-468898"></a>

## UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 65 · prototype

```
UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnDataTrackUpdate,EpicRtcParticipantInterface *,EpicRtcDataTrackInterface *)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-468899"></a>

## UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 68 · prototype

```
UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnLocalSdpUpdate,EpicRtcParticipantInterface *,EpicRtcSdpInterface *)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-468900"></a>

## UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 71 · prototype

```
UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnRemoteSdpUpdate,EpicRtcParticipantInterface *,EpicRtcSdpInterface *)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-468901"></a>

## UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 74 · prototype

```
UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnRoomErrorUpdate,const EpicRtcErrorCode)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-468902"></a>

## UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 79 · prototype

```
UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnAudioTrackMuted,EpicRtcAudioTrackInterface *,EpicRtcBool)
```

[Одноимённые определения макроса](macros.md#macro-379)

Комментарий исходника

```
Begin IPixelStreaming2AudioTrackObserver
```

<a id="sym-468903"></a>

## UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 82 · prototype

```
UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnAudioTrackFrame,EpicRtcAudioTrackInterface *,const EpicRtcAudioFrame &)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-468904"></a>

## UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 85 · prototype

```
UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnAudioTrackState,EpicRtcAudioTrackInterface *,const EpicRtcTrackState)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-468905"></a>

## UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 90 · prototype

```
UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnVideoTrackMuted,EpicRtcVideoTrackInterface *,EpicRtcBool)
```

[Одноимённые определения макроса](macros.md#macro-379)

Комментарий исходника

```
Begin IPixelStreaming2VideoTrackObserver
```

<a id="sym-468906"></a>

## UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 93 · prototype

```
UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnVideoTrackFrame,EpicRtcVideoTrackInterface *,const EpicRtcVideoFrame &)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-468907"></a>

## UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 96 · prototype

```
UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnVideoTrackState,EpicRtcVideoTrackInterface *,const EpicRtcTrackState)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-468908"></a>

## UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 101 · prototype

```
UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnDataTrackState,EpicRtcDataTrackInterface *,const EpicRtcTrackState)
```

[Одноимённые определения макроса](macros.md#macro-379)

Комментарий исходника

```
Begin IPixelStreaming2DataTrackObserver
```

<a id="sym-468909"></a>

## UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 104 · prototype

```
UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnDataTrackMessage,EpicRtcDataTrackInterface *,const EpicRtcDataFrame &)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-468910"></a>

## UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 107 · prototype

```
UE::PixelStreaming2::FMockManager::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnDataTrackError,EpicRtcDataTrackInterface *,const EpicRtcErrorCode)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-468911"></a>

## UE::PixelStreaming2::FMockManager::OnSessionStateUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 113 · function

```
void UE::PixelStreaming2::FMockManager::OnSessionStateUpdate(const EpicRtcSessionState StateUpdate)
```

Передаёт управление OnSessionStateUpdateNative.Broadcast с аргументами StateUpdate. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает OnSessionStateUpdateNative.Broadcast(StateUpdate)
```

<a id="sym-468912"></a>

## UE::PixelStreaming2::FMockManager::OnSessionErrorUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 117 · function

```
void UE::PixelStreaming2::FMockManager::OnSessionErrorUpdate(const EpicRtcErrorCode ErrorUpdate)
```

Передаёт управление OnSessionErrorUpdateNative.Broadcast с аргументами ErrorUpdate. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает OnSessionErrorUpdateNative.Broadcast(ErrorUpdate)
```

<a id="sym-468913"></a>

## UE::PixelStreaming2::FMockManager::OnSessionRoomsAvailableUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 121 · function

```
void UE::PixelStreaming2::FMockManager::OnSessionRoomsAvailableUpdate(EpicRtcStringArrayInterface * RoomsList)
```

Передаёт управление OnSessionRoomsAvailableUpdateNative.Broadcast с аргументами RoomsList. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает OnSessionRoomsAvailableUpdateNative.Broadcast(RoomsList)
```

<a id="sym-468914"></a>

## UE::PixelStreaming2::FMockManager::OnRoomStateUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 128 · function

```
void UE::PixelStreaming2::FMockManager::OnRoomStateUpdate(const EpicRtcRoomState State)
```

Передаёт управление OnRoomStateUpdateNative.Broadcast с аргументами State. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает OnRoomStateUpdateNative.Broadcast(State)
```

<a id="sym-468915"></a>

## UE::PixelStreaming2::FMockManager::OnRoomJoinedUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 132 · function

```
void UE::PixelStreaming2::FMockManager::OnRoomJoinedUpdate(EpicRtcParticipantInterface * Participant)
```

Передаёт управление OnRoomJoinedUpdateNative.Broadcast с аргументами Participant. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает OnRoomJoinedUpdateNative.Broadcast(Participant)
```

<a id="sym-468916"></a>

## UE::PixelStreaming2::FMockManager::OnRoomLeftUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 136 · function

```
void UE::PixelStreaming2::FMockManager::OnRoomLeftUpdate(const EpicRtcStringView ParticipantId)
```

Передаёт управление OnRoomLeftUpdateNative.Broadcast с аргументами ParticipantId. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает OnRoomLeftUpdateNative.Broadcast(ParticipantId)
```

<a id="sym-468917"></a>

## UE::PixelStreaming2::FMockManager::OnAudioTrackUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 140 · function

```
void UE::PixelStreaming2::FMockManager::OnAudioTrackUpdate(EpicRtcParticipantInterface * Participant,EpicRtcAudioTrackInterface * AudioTrack)
```

Передаёт управление OnAudioTrackUpdateNative.Broadcast с аргументами Participant, AudioTrack. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает OnAudioTrackUpdateNative.Broadcast(Participant, AudioTrack)
```

<a id="sym-468918"></a>

## UE::PixelStreaming2::FMockManager::OnVideoTrackUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 144 · function

```
void UE::PixelStreaming2::FMockManager::OnVideoTrackUpdate(EpicRtcParticipantInterface * Participant,EpicRtcVideoTrackInterface * VideoTrack)
```

Передаёт управление OnVideoTrackUpdateNative.Broadcast с аргументами Participant, VideoTrack. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает OnVideoTrackUpdateNative.Broadcast(Participant, VideoTrack)
```

<a id="sym-468919"></a>

## UE::PixelStreaming2::FMockManager::OnDataTrackUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 148 · function

```
void UE::PixelStreaming2::FMockManager::OnDataTrackUpdate(EpicRtcParticipantInterface * Participant,EpicRtcDataTrackInterface * DataTrack)
```

Передаёт управление OnDataTrackUpdateNative.Broadcast с аргументами Participant, DataTrack. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает OnDataTrackUpdateNative.Broadcast(Participant, DataTrack)
```

<a id="sym-468920"></a>

## UE::PixelStreaming2::FMockManager::OnLocalSdpUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 152 · function

```
EpicRtcSdpInterface * UE::PixelStreaming2::FMockManager::OnLocalSdpUpdate(EpicRtcParticipantInterface * Participant,EpicRtcSdpInterface * Sdp)
```

AST · строки 152–156

```
154 Вызывает OnLocalSdpUpdateNative.Broadcast(Participant, Sdp)
155 Возвращает nullptr
```

<a id="sym-468921"></a>

## UE::PixelStreaming2::FMockManager::OnRemoteSdpUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 157 · function

```
EpicRtcSdpInterface * UE::PixelStreaming2::FMockManager::OnRemoteSdpUpdate(EpicRtcParticipantInterface * Participant,EpicRtcSdpInterface * Sdp)
```

AST · строки 157–161

```
159 Вызывает OnRemoteSdpUpdateNative.Broadcast(Participant, Sdp)
160 Возвращает nullptr
```

<a id="sym-468922"></a>

## UE::PixelStreaming2::FMockManager::OnRoomErrorUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 162 · function

```
void UE::PixelStreaming2::FMockManager::OnRoomErrorUpdate(const EpicRtcErrorCode Error)
```

Передаёт управление OnRoomErrorUpdateNative.Broadcast с аргументами Error. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает OnRoomErrorUpdateNative.Broadcast(Error)
```

<a id="sym-468923"></a>

## UE::PixelStreaming2::FMockManager::OnAudioTrackMuted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 169 · function

```
void UE::PixelStreaming2::FMockManager::OnAudioTrackMuted(EpicRtcAudioTrackInterface * AudioTrack,EpicRtcBool bIsMuted)
```

Передаёт управление OnAudioTrackMutedNative.Broadcast с аргументами AudioTrack, bIsMuted. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает OnAudioTrackMutedNative.Broadcast(AudioTrack, bIsMuted)
```

<a id="sym-468924"></a>

## UE::PixelStreaming2::FMockManager::OnAudioTrackFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 173 · function

```
void UE::PixelStreaming2::FMockManager::OnAudioTrackFrame(EpicRtcAudioTrackInterface * AudioTrack,const EpicRtcAudioFrame & Frame)
```

Передаёт управление OnAudioTrackFrameNative.Broadcast с аргументами AudioTrack, Frame. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает OnAudioTrackFrameNative.Broadcast(AudioTrack, Frame)
```

<a id="sym-468925"></a>

## UE::PixelStreaming2::FMockManager::OnAudioTrackState

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 177 · function

```
void UE::PixelStreaming2::FMockManager::OnAudioTrackState(EpicRtcAudioTrackInterface * AudioTrack,const EpicRtcTrackState State)
```

Передаёт управление OnAudioTrackStateNative.Broadcast с аргументами AudioTrack, State. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает OnAudioTrackStateNative.Broadcast(AudioTrack, State)
```

<a id="sym-468926"></a>

## UE::PixelStreaming2::FMockManager::OnVideoTrackMuted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 184 · function

```
void UE::PixelStreaming2::FMockManager::OnVideoTrackMuted(EpicRtcVideoTrackInterface * VideoTrack,EpicRtcBool bIsMuted)
```

Передаёт управление OnVideoTrackMutedNative.Broadcast с аргументами VideoTrack, bIsMuted. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает OnVideoTrackMutedNative.Broadcast(VideoTrack, bIsMuted)
```

<a id="sym-468927"></a>

## UE::PixelStreaming2::FMockManager::OnVideoTrackFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 188 · function

```
void UE::PixelStreaming2::FMockManager::OnVideoTrackFrame(EpicRtcVideoTrackInterface * VideoTrack,const EpicRtcVideoFrame & Frame)
```

Передаёт управление OnVideoTrackFrameNative.Broadcast с аргументами VideoTrack, Frame. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает OnVideoTrackFrameNative.Broadcast(VideoTrack, Frame)
```

<a id="sym-468928"></a>

## UE::PixelStreaming2::FMockManager::OnVideoTrackState

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 192 · function

```
void UE::PixelStreaming2::FMockManager::OnVideoTrackState(EpicRtcVideoTrackInterface * VideoTrack,const EpicRtcTrackState State)
```

Передаёт управление OnVideoTrackStateNative.Broadcast с аргументами VideoTrack, State. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает OnVideoTrackStateNative.Broadcast(VideoTrack, State)
```

<a id="sym-468929"></a>

## UE::PixelStreaming2::FMockManager::OnVideoTrackEncodedFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 196 · function

```
void UE::PixelStreaming2::FMockManager::OnVideoTrackEncodedFrame(EpicRtcStringView ParticipantId,EpicRtcVideoTrackInterface * VideoTrack,const EpicRtcEncodedVideoFrame & EncodedFrame)
```

AST · строки 196–198

```
197 Пустое тело функции.
```

<a id="sym-468930"></a>

## UE::PixelStreaming2::FMockManager::Enabled

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 200 · function

```
EpicRtcBool UE::PixelStreaming2::FMockManager::Enabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 200–203

```
202 Возвращает true
```

<a id="sym-468931"></a>

## UE::PixelStreaming2::FMockManager::OnDataTrackState

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 207 · function

```
void UE::PixelStreaming2::FMockManager::OnDataTrackState(EpicRtcDataTrackInterface * DataTrack,const EpicRtcTrackState State)
```

Передаёт управление OnDataTrackStateNative.Broadcast с аргументами DataTrack, State. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает OnDataTrackStateNative.Broadcast(DataTrack, State)
```

<a id="sym-468932"></a>

## UE::PixelStreaming2::FMockManager::OnDataTrackMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 211 · function

```
void UE::PixelStreaming2::FMockManager::OnDataTrackMessage(EpicRtcDataTrackInterface * DataTrack,const EpicRtcDataFrame & DataFrame)
```

Передаёт управление OnDataTrackMessageNative.Broadcast с аргументами DataTrack, DataFrame. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает OnDataTrackMessageNative.Broadcast(DataTrack, DataFrame)
```

<a id="sym-468933"></a>

## UE::PixelStreaming2::FMockManager::OnDataTrackError

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 215 · function

```
void UE::PixelStreaming2::FMockManager::OnDataTrackError(EpicRtcDataTrackInterface * DataTrack,const EpicRtcErrorCode Error)
```

Передаёт управление OnDataTrackErrorNative.Broadcast с аргументами DataTrack, Error. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает OnDataTrackErrorNative.Broadcast(DataTrack, Error)
```

<a id="sym-468934"></a>

## UE::PixelStreaming2::FMockManager::GetEpicRtcConference

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 237 · function

```
TRefCountPtr<EpicRtcConferenceInterface> & UE::PixelStreaming2::FMockManager::GetEpicRtcConference()
```

Границы Ctags · строки 237–240

```
239 Возвращает EpicRtcConference
```

<a id="sym-468935"></a>

## UE::PixelStreaming2::FMockManager::GetEpicRtcSession

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 242 · function

```
TRefCountPtr<EpicRtcSessionInterface> & UE::PixelStreaming2::FMockManager::GetEpicRtcSession()
```

Границы Ctags · строки 242–245

```
244 Возвращает EpicRtcSession
```

<a id="sym-468936"></a>

## UE::PixelStreaming2::FMockManager::GetEpicRtcRoom

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 247 · function

```
TRefCountPtr<EpicRtcRoomInterface> & UE::PixelStreaming2::FMockManager::GetEpicRtcRoom()
```

Границы Ctags · строки 247–250

```
249 Возвращает EpicRtcRoom
```

<a id="sym-468937"></a>

## UE::PixelStreaming2::FMockManager::GetSessionObserver

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 252 · function

```
TRefCountPtr<FEpicRtcSessionObserver> & UE::PixelStreaming2::FMockManager::GetSessionObserver()
```

Границы Ctags · строки 252–255

```
254 Возвращает SessionObserver
```

<a id="sym-468938"></a>

## UE::PixelStreaming2::FMockManager::GetRoomObserver

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 257 · function

```
TRefCountPtr<FEpicRtcRoomObserver> & UE::PixelStreaming2::FMockManager::GetRoomObserver()
```

Границы Ctags · строки 257–260

```
259 Возвращает RoomObserver
```

<a id="sym-468939"></a>

## UE::PixelStreaming2::FMockManager::GetAudioTrackObserverFactory

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 262 · function

```
TRefCountPtr<FEpicRtcAudioTrackObserverFactory> & UE::PixelStreaming2::FMockManager::GetAudioTrackObserverFactory()
```

Границы Ctags · строки 262–265

```
264 Возвращает AudioTrackObserverFactory
```

<a id="sym-468940"></a>

## UE::PixelStreaming2::FMockManager::GetVideoTrackObserverFactory

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 267 · function

```
TRefCountPtr<FEpicRtcVideoTrackObserverFactory> & UE::PixelStreaming2::FMockManager::GetVideoTrackObserverFactory()
```

Границы Ctags · строки 267–270

```
269 Возвращает VideoTrackObserverFactory
```

<a id="sym-468941"></a>

## UE::PixelStreaming2::FMockManager::GetDataTrackObserverFactory

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 272 · function

```
TRefCountPtr<FEpicRtcDataTrackObserverFactory> & UE::PixelStreaming2::FMockManager::GetDataTrackObserverFactory()
```

Границы Ctags · строки 272–275

```
274 Возвращает DataTrackObserverFactory
```

<a id="sym-468942"></a>

## UE::PixelStreaming2::FMockWebSocket::FMockWebSocket

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 282 · prototype

```
UE::PixelStreaming2::FMockWebSocket::FMockWebSocket()
```

Явное объявление · строки 282–282

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-468943"></a>

## UE::PixelStreaming2::FMockWebSocket::~FMockWebSocket

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 283 · prototype

```
UE::PixelStreaming2::FMockWebSocket::~FMockWebSocket()
```

Явное объявление · строки 283–283

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-468944"></a>

## UE::PixelStreaming2::FMockWebSocket::Connect

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 284 · function

```
void UE::PixelStreaming2::FMockWebSocket::Connect()
```

AST · строки 284–288

```
286 Записывает в bConnected значение true
287 Вызывает OnConnectedEvent.Broadcast()
```

<a id="sym-468945"></a>

## UE::PixelStreaming2::FMockWebSocket::Close

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 289 · function

```
void UE::PixelStreaming2::FMockWebSocket::Close(int32 Code=1000,const FString & Reason=FString ())
```

Выполняет присваивание bConnected из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 289–289

```
289 Записывает в bConnected значение false
```

<a id="sym-468946"></a>

## UE::PixelStreaming2::FMockWebSocket::IsConnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 290 · function

```
bool UE::PixelStreaming2::FMockWebSocket::IsConnected()
```

AST · строки 290–290

```
290 Возвращает bConnected
```

<a id="sym-468947"></a>

## UE::PixelStreaming2::FMockWebSocket::Send

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 291 · function

```
void UE::PixelStreaming2::FMockWebSocket::Send(const FString & Data)
```

Передаёт управление OnMessageSentEvent.Broadcast с аргументами Data. Сам вызов записан как отдельная инструкция.

AST · строки 291–291

```
291 Вызывает OnMessageSentEvent.Broadcast(Data)
```

<a id="sym-468948"></a>

## UE::PixelStreaming2::FMockWebSocket::Send

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 292 · function

```
void UE::PixelStreaming2::FMockWebSocket::Send(const void * Data,SIZE_T Size,bool bIsBinary=false)
```

AST · строки 292–292

```
292 Пустое тело функции.
```

<a id="sym-468949"></a>

## UE::PixelStreaming2::FMockWebSocket::SetTextMessageMemoryLimit

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 293 · function

```
void UE::PixelStreaming2::FMockWebSocket::SetTextMessageMemoryLimit(uint64 TextMessageMemoryLimit)
```

AST · строки 293–293

```
293 Пустое тело функции.
```

<a id="sym-468950"></a>

## UE::PixelStreaming2::FMockWebSocket::OnConnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 294 · function

```
FWebSocketConnectedEvent & UE::PixelStreaming2::FMockWebSocket::OnConnected()
```

Границы Ctags · строки 294–294

```
294 Возвращает OnConnectedEvent
```

<a id="sym-468951"></a>

## UE::PixelStreaming2::FMockWebSocket::OnConnectionError

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 295 · function

```
FWebSocketConnectionErrorEvent & UE::PixelStreaming2::FMockWebSocket::OnConnectionError()
```

Границы Ctags · строки 295–295

```
295 Возвращает OnErrorEvent
```

<a id="sym-468952"></a>

## UE::PixelStreaming2::FMockWebSocket::OnClosed

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 296 · function

```
FWebSocketClosedEvent & UE::PixelStreaming2::FMockWebSocket::OnClosed()
```

Границы Ctags · строки 296–296

```
296 Возвращает OnClosedEvent
```

<a id="sym-468953"></a>

## UE::PixelStreaming2::FMockWebSocket::OnMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 297 · function

```
FWebSocketMessageEvent & UE::PixelStreaming2::FMockWebSocket::OnMessage()
```

Границы Ctags · строки 297–297

```
297 Возвращает OnMessageEvent
```

<a id="sym-468954"></a>

## UE::PixelStreaming2::FMockWebSocket::OnBinaryMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 298 · function

```
FWebSocketBinaryMessageEvent & UE::PixelStreaming2::FMockWebSocket::OnBinaryMessage()
```

Границы Ctags · строки 298–298

```
298 Возвращает OnBinaryMessageEvent
```

<a id="sym-468955"></a>

## UE::PixelStreaming2::FMockWebSocket::OnRawMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 299 · function

```
FWebSocketRawMessageEvent & UE::PixelStreaming2::FMockWebSocket::OnRawMessage()
```

Границы Ctags · строки 299–299

```
299 Возвращает OnRawMessageEvent
```

<a id="sym-468956"></a>

## UE::PixelStreaming2::FMockWebSocket::OnMessageSent

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 300 · function

```
FWebSocketMessageSentEvent & UE::PixelStreaming2::FMockWebSocket::OnMessageSent()
```

Границы Ctags · строки 300–300

```
300 Возвращает OnMessageSentEvent
```

<a id="sym-468957"></a>

## UE::PixelStreaming2::FMockWebSocketFactory::~FMockWebSocketFactory

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 317 · function

```
UE::PixelStreaming2::FMockWebSocketFactory::~FMockWebSocketFactory()
```

Передаёт управление UE_LOGF с аргументами LogPixelStreaming2RTC, Log, "FMockWebSocketFactory". Сам вызов записан как отдельная инструкция.

AST · строки 317–320

```
319 Вызывает UE_LOGF(LogPixelStreaming2RTC, Log, "FMockWebSocketFactory")
```

<a id="sym-468958"></a>

## UE::PixelStreaming2::FMockWebSocketFactory::CreateWebsocket

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 322 · function

```
EpicRtcErrorCode UE::PixelStreaming2::FMockWebSocketFactory::CreateWebsocket(EpicRtcWebsocketInterface ** outWebsocket)
```

AST · строки 322–334

```
324 Если (!Websocket)
326   Объявляет — TSharedPtr<FMockWebSocket> MockWebsocketConnection = MakeShared<FMockWebSocket>();
327   Записывает в Websocket значение MakeRefCount<FEpicRtcWebsocket>(true, MockWebsocketConnection)
330 Вызывает Websocket->AddRef()
332 Записывает в *outWebsocket значение Websocket.GetReference()
333 Возвращает EpicRtcErrorCode::Ok
```

<a id="sym-468959"></a>

## UE::PixelStreaming2::FMockWebSocketFactory::Get

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 336 · function

```
TRefCountPtr<EpicRtcWebsocketInterface> UE::PixelStreaming2::FMockWebSocketFactory::Get(TSharedPtr<FMockWebSocket> & MockWebsocketConnection)
```

AST · строки 336–344

```
338 Если (!Websocket)
340   Записывает в MockWebsocketConnection значение MakeShared<FMockWebSocket>()
341   Записывает в Websocket значение MakeRefCount<FEpicRtcWebsocket>(true, MockWebsocketConnection)
343 Возвращает Websocket
```

<a id="sym-468960"></a>

## UE::PixelStreaming2::FMockWebSocketFactory::Get

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 346 · function

```
TRefCountPtr<EpicRtcWebsocketInterface> UE::PixelStreaming2::FMockWebSocketFactory::Get()
```

AST · строки 346–350

```
348 Объявляет — TSharedPtr<FMockWebSocket> MockWebsocketConnection;
349 Возвращает Get(MockWebsocketConnection)
```

<a id="sym-468961"></a>

## UE::PixelStreaming2::ToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 361 · function

```
FString UE::PixelStreaming2::ToString(TArray<EpicRtcErrorCode> Errors)
```

AST · строки 361–374

```
363 Объявляет — FString Ret = TEXT("");
364 Цикл — for (size_t i = 0; i < Errors.Num(); i++)
366   Обновляет Ret операцией += с ToString(Errors[i])
367   Если (i < Errors.Num() - 1)
369     Обновляет Ret операцией += с TEXT(", ")
373 Возвращает Ret
```

<a id="sym-468962"></a>

## UE::PixelStreaming2::ValidateRefCount

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 377 · function

```
bool UE::PixelStreaming2::ValidateRefCount(TRefCountPtr<RefCountClass> & Class,FString Name,uint32_t ExpectedCount)
```

AST · строки 377–392

```
379 Если (Class.GetReference() == nullptr)
381   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Failed to validate %ls. GetReference() = nullptr", *Name)
382   Возвращает false
385 Если (Class->Count() != ExpectedCount)
387   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Failed to validate %ls. Has invalid reference count. Expected (%d), Actual (%d)", *Name, ExpectedCount, Class->Count())
388   Возвращает false
391 Возвращает true
```

<a id="sym-468963"></a>

## UE::PixelStreaming2::ValidateResultRefCount

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 395 · function

```
bool UE::PixelStreaming2::ValidateResultRefCount(TRefCountPtr<RefCountClass> & Class,FString Name,EpicRtcErrorCode Result,TArray<EpicRtcErrorCode> ExpectedResult,uint32_t ExpectedCount)
```

AST · строки 395–404

```
397 Если (!ExpectedResult.Contains(Result))
399   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Failed to validate %ls. Unexpected result. Expected one of ([%ls]), Actual (%ls)", *Name, *ToString(ExpectedResult), *ToString(Result))
400   Возвращает false
403 Возвращает ValidateRefCount<RefCountClass>(Class, Name, ExpectedCount)
```

<a id="sym-468964"></a>

## UE::PixelStreaming2::ValidatePlatform

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 407 · function

```
bool UE::PixelStreaming2::ValidatePlatform(TRefCountPtr<EpicRtcPlatformInterface> & Platform,EpicRtcErrorCode Result,TArray<EpicRtcErrorCode> ExpectedResult,uint8_t ExpectedCount)
```

AST · строки 407–430

```
410 Если (!ExpectedResult.Contains(Result))
412   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Failed to validate platform. Unexpected result. Expected one of ([%ls]), Actual (%ls)", *ToString(ExpectedResult), *ToString(Result))
413   Возвращает false
416 Если (Platform.GetReference() == nullptr)
418   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Failed to validate platform. Platform.GetReference() = nullptr")
419   Возвращает false
423 Если (Platform->Count() < ExpectedCount)
425   Вызывает UE_LOGF(LogPixelStreaming2RTC, Error, "Failed to validate platform. Platform has invalid reference count. Expected (%d), Actual (%d)", ExpectedCount, Platform->Count())
426   Возвращает false
429 Возвращает true
```

<a id="sym-468965"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 432 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FTickAndWaitOrTimeout,TSharedPtr<FMockManager>,Manager,double,TimeoutSeconds,TFunction<bool ()>,CheckFunc)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-468966"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 433 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FDisconnectRoom,TSharedPtr<FMockManager>,Manager)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-468967"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 434 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER(FCleanupRoom,TSharedPtr<FMockManager>,Manager,FUtf8String,RoomId)
```

[Одноимённые определения макроса](macros.md#macro-420)

<a id="sym-468968"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 435 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FDisconnectSession,TSharedPtr<FMockManager>,Manager)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-468969"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 436 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER(FCleanupSession,TSharedPtr<FMockManager>,Manager,FUtf8String,SessionId)
```

[Одноимённые определения макроса](macros.md#macro-420)

<a id="sym-468970"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 437 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER(FCleanupConference,TRefCountPtr<EpicRtcPlatformInterface>,Platform,FUtf8String,ConferenceId)
```

[Одноимённые определения макроса](macros.md#macro-420)

<a id="sym-468971"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 439 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FCleanupManager,TSharedPtr<FMockManager>,Manager)
```

[Одноимённые определения макроса](macros.md#macro-418)

Комментарий исходника

```
NOTE: This is required to be the last command for any test that uses observers. It's required to keep the manager object alive
```

<a id="sym-468972"></a>

## UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/EpicRtcUtils.h, строка 440 · prototype

```
UE::PixelStreaming2::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER(FValidateRefCount,TRefCountPtr<EpicRtcRefCountInterface>,RefCountInterface,uint8_t,ExpectedCount)
```

[Одноимённые определения макроса](macros.md#macro-420)

<a id="sym-468973"></a>

## UE::PixelStreaming2::DoMediaDirectionTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MediaDirectionTest.cpp, строка 17 · function

```
void UE::PixelStreaming2::DoMediaDirectionTest(EMediaType Media,EMediaDirection Direction)
```

AST с фрагментами · строки 17–146

```
19 Объявляет — int32 StreamerPort = TestUtils::NextStreamerPort();
20 Объявляет — int32 PlayerPort = TestUtils::NextPlayerPort();
22 Объявляет — TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = CreateSignallingServer(StreamerPort, PlayerPort);
24 Объявляет — FString StreamerName(FString::Printf(TEXT("MockStreamer%d"), StreamerPort));
25 Объявляет — TSharedPtr<IPixelStreaming2Streamer> Streamer = CreateStreamer(StreamerName, StreamerPort);
26 Объявляет — TSharedPtr<FVideoProducerBase> VideoProducer = FVideoProducerBase::Create();
27 Вызывает Streamer->SetVideoProducer(VideoProducer)
29 Объявляет — EMediaDirection PlayerMediaDirection = EMediaDirection::Bidirectional;
30 Если (Direction == EMediaDirection::SendOnly)
33   Записывает в PlayerMediaDirection значение EMediaDirection::RecvOnly
35 Иначе
35   Если (Direction == EMediaDirection::RecvOnly)
38     Записывает в PlayerMediaDirection значение EMediaDirection::SendOnly
40   Иначе
40     Если (Direction == EMediaDirection::Disabled)
43       Записывает в PlayerMediaDirection значение EMediaDirection::Disabled
46 Объявляет — FMockPlayerConfig PlayerConfig = { .AudioDirection = EMediaDirection::Disabled, .VideoDirection = EMediaDirection::Disabled };
47 Если (Media == EMediaType::Audio)
49   Записывает в PlayerConfig.AudioDirection значение PlayerMediaDirection
51 Иначе
51   Если (Media == EMediaType::Video)
53     Записывает в PlayerConfig.VideoDirection значение PlayerMediaDirection
56 Объявляет — TSharedPtr<FMockPlayer> Player = CreatePlayer(PlayerConfig);
58 Объявляет — TSharedPtr<bool> bStreamingStarted = MakeShared<bool>(false);
59 Вызывает Streamer->OnStreamingStarted().AddLambda([bStreamingStarted](IPixelStreaming2Streamer*) { *(bStreamingStarted.Get()) = true; })
63 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([Streamer]() { Streamer->StartStreaming(); }))
64 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForBoolOrTimeout(TEXT("Check streaming started"), 5.0, Streamer, bStreamingStarted, true))
65 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([Player, PlayerPort, StreamerName]() { Player->Connect(PlayerPort, StreamerName); }))
66 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckLambdaOrTimeout(TEXT("check player connected"), [Player]() { return Player->IsConnected(); }, 5.0))
68 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitSeconds(1.f))
70 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteLambda([Player, Media, Direction]() { uint8 Tracks = 0; if (Media == EMediaType::Audio) { Tracks |= Player->GetHasLocalAudioTrack() ? LOCAL_TRACK : NO_TRACK; Tracks |= Player->GetHasRemoteAudioTrack() ? REMOTE_TRACK : NO_TRACK; } else if (Media == EMediaType::Video) { Tracks |= Player->GetHasLocalVideoTrack() ? LOCAL_TRACK : NO_TRACK; Tracks |= Player->GetHasRemoteVideoTrack() ? REMOTE_TRACK : NO_TRACK; } else { UE_LOGFMT(LogPixelStreaming2RTC, Error, "DoMediaDirectionTest called with invalid media type: {0}", static_cast<uint8>(Media)); return; } switch (Direction) { case EMediaDirection::SendOnly: { if (Tracks & LOCAL_TRACK) { UE_LOGFMT(LogPixelStreaming2RTC, Error, "DoMediaDirectionTest(SendOnly) expected player to have no local track!"); } if (!(Tracks & REMOTE_TRACK)) { UE_LOGFMT(LogPixelStreaming2RTC, Error, "DoMediaDirectionTest(SendOnly) expected player to have a remote track!"); } break; } case EMediaDirection::RecvOnly: { if (!(Tracks & LOCAL_TRACK)) { UE_LOGFMT(LogPixelStreaming2RTC, Error, "DoMediaDirectionTest(RecvOnly) expected player to have a local track!"); } if (Tracks & REMOTE_TRACK) { UE_LOGFMT(LogPixelStreaming2RTC, Error, "DoMediaDirectionTest(RecvOnly) expected player to have no remote track!"); } break; } case EMediaDirection::Bidirectional: { if (!(Tracks & LOCAL_TRACK)) { UE_LOGFMT(LogPixelStreaming2RTC, Error, "DoMediaDirectionTest(Bidirectional) expected player to have a local track!"); } if (!(Tracks & REMOTE_TRACK)) { UE_LOGFMT(LogPixelStreaming2RTC, Error, "DoMediaDirectionTest(Bidirectional) expected player to have a remote track!"); } break; } case EMediaDirection::Disabled: { if (Tracks & LOCAL_TRACK) { UE_LOGFMT(LogPixelStreaming2RTC, Error, "DoMediaDirectionTest(Disabled) expected player to have no local track!"); } if (Tracks & REMOTE_TRACK) { UE_LOGFMT(LogPixelStreaming2RTC, Error, "DoMediaDirectionTest(Disabled) expected player to have no remote track!"); } break; } default: UE_LOGFMT(LogPixelStreaming2RTC, Error, "DoMediaDirectionTest called with invalid media direction: {0}", static_cast<uint8>(Direction)); checkNoEntry(); break; } }))
145 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCleanupAllPlayers(SignallingServer, Streamer, { Player }))
```

<a id="sym-468974"></a>

## UE::PixelStreaming2::DoMediaDirectionTest::__anonf6d9b3060102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MediaDirectionTest.cpp, строка 59 · function

```
UE::PixelStreaming2::DoMediaDirectionTest::__anonf6d9b3060102(IPixelStreaming2Streamer*)
```

Лямбда AST · строки 59–61

```
59 Захват лямбды — [bStreamingStarted]
60 Записывает в *(bStreamingStarted.Get()) значение true
```

<a id="sym-468975"></a>

## UE::PixelStreaming2::DoMediaDirectionTest::__anonf6d9b3060202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MediaDirectionTest.cpp, строка 63 · function

```
UE::PixelStreaming2::DoMediaDirectionTest::__anonf6d9b3060202()
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — [Streamer]
63 Вызывает Streamer->StartStreaming()
```

<a id="sym-468976"></a>

## UE::PixelStreaming2::DoMediaDirectionTest::__anonf6d9b3060302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MediaDirectionTest.cpp, строка 65 · function

```
UE::PixelStreaming2::DoMediaDirectionTest::__anonf6d9b3060302()
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — [Player, PlayerPort, StreamerName]
65 Вызывает Player->Connect(PlayerPort, StreamerName)
```

<a id="sym-468977"></a>

## UE::PixelStreaming2::DoMediaDirectionTest::__anonf6d9b3060402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MediaDirectionTest.cpp, строка 66 · function

```
UE::PixelStreaming2::DoMediaDirectionTest::__anonf6d9b3060402()
```

Лямбда AST · строки 66–66

```
66 Захват лямбды — [Player]
66 Возвращает Player->IsConnected()
```

<a id="sym-468978"></a>

## UE::PixelStreaming2::DoMediaDirectionTest::__anonf6d9b3060502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MediaDirectionTest.cpp, строка 70 · function

```
UE::PixelStreaming2::DoMediaDirectionTest::__anonf6d9b3060502()
```

Лямбда AST · строки 70–143

```
70 Захват лямбды — [Player, Media, Direction]
71 Объявляет — uint8 Tracks = 0;
72 Если (Media == EMediaType::Audio)
74   Обновляет Tracks операцией |= с Player->GetHasLocalAudioTrack() ? LOCAL_TRACK : NO_TRACK
75   Обновляет Tracks операцией |= с Player->GetHasRemoteAudioTrack() ? REMOTE_TRACK : NO_TRACK
77 Иначе
77   Если (Media == EMediaType::Video)
79     Обновляет Tracks операцией |= с Player->GetHasLocalVideoTrack() ? LOCAL_TRACK : NO_TRACK
80     Обновляет Tracks операцией |= с Player->GetHasRemoteVideoTrack() ? REMOTE_TRACK : NO_TRACK
82   Иначе
84     Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "DoMediaDirectionTest called with invalid media type: {0}", static_cast<uint8>(Media))
85     Завершает вызов без значения
88 Выбор ветви — switch (Direction)
90   Ветка EMediaDirection::SendOnly
92     Если (Tracks & LOCAL_TRACK)
94       Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "DoMediaDirectionTest(SendOnly) expected player to have no local track!")
96     Если (!(Tracks & REMOTE_TRACK))
98       Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "DoMediaDirectionTest(SendOnly) expected player to have a remote track!")
100     Выходит из ближайшего цикла или switch — break;
102   Ветка EMediaDirection::RecvOnly
104     Если (!(Tracks & LOCAL_TRACK))
106       Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "DoMediaDirectionTest(RecvOnly) expected player to have a local track!")
108     Если (Tracks & REMOTE_TRACK)
110       Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "DoMediaDirectionTest(RecvOnly) expected player to have no remote track!")
112     Выходит из ближайшего цикла или switch — break;
114   Ветка EMediaDirection::Bidirectional
116     Если (!(Tracks & LOCAL_TRACK))
118       Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "DoMediaDirectionTest(Bidirectional) expected player to have a local track!")
120     Если (!(Tracks & REMOTE_TRACK))
122       Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "DoMediaDirectionTest(Bidirectional) expected player to have a remote track!")
124     Выходит из ближайшего цикла или switch — break;
126   Ветка EMediaDirection::Disabled
128     Если (Tracks & LOCAL_TRACK)
130       Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "DoMediaDirectionTest(Disabled) expected player to have no local track!")
132     Если (Tracks & REMOTE_TRACK)
134       Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "DoMediaDirectionTest(Disabled) expected player to have no remote track!")
136     Выходит из ближайшего цикла или switch — break;
138   Ветка default
139     Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "DoMediaDirectionTest called with invalid media direction: {0}", static_cast<uint8>(Direction))
140     Вызывает checkNoEntry()
141     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-468979"></a>

## UE::PixelStreaming2::FPS2AudioSendOnlyTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MediaDirectionTest.cpp, строка 149 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2AudioSendOnlyTest,"System.Plugins.PixelStreaming2.FPS2AudioSendOnlyTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2AudioSendOnlyTest::RunTest(const FString & Parameters)
```

AST · строки 149–155

```
151 Вызывает SetMediaDirection(EMediaType::Audio, EMediaDirection::SendOnly)
152 Вызывает DoMediaDirectionTest(EMediaType::Audio, EMediaDirection::SendOnly)
154 Возвращает true
```

<a id="sym-468980"></a>

## UE::PixelStreaming2::FPS2AudioRecvOnlyTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MediaDirectionTest.cpp, строка 158 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2AudioRecvOnlyTest,"System.Plugins.PixelStreaming2.FPS2AudioRecvOnlyTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2AudioRecvOnlyTest::RunTest(const FString & Parameters)
```

AST · строки 158–164

```
160 Вызывает SetMediaDirection(EMediaType::Audio, EMediaDirection::RecvOnly)
161 Вызывает DoMediaDirectionTest(EMediaType::Audio, EMediaDirection::RecvOnly)
163 Возвращает true
```

<a id="sym-468981"></a>

## UE::PixelStreaming2::FPS2AudioDisabledTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MediaDirectionTest.cpp, строка 167 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2AudioDisabledTest,"System.Plugins.PixelStreaming2.FPS2AudioDisabledTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2AudioDisabledTest::RunTest(const FString & Parameters)
```

AST · строки 167–173

```
169 Вызывает SetMediaDirection(EMediaType::Audio, EMediaDirection::Disabled)
170 Вызывает DoMediaDirectionTest(EMediaType::Audio, EMediaDirection::Disabled)
172 Возвращает true
```

<a id="sym-468982"></a>

## UE::PixelStreaming2::FPS2AudioBidirectionalTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MediaDirectionTest.cpp, строка 176 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2AudioBidirectionalTest,"System.Plugins.PixelStreaming2.FPS2AudioBidirectionalTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2AudioBidirectionalTest::RunTest(const FString & Parameters)
```

AST · строки 176–182

```
178 Вызывает SetMediaDirection(EMediaType::Audio, EMediaDirection::Bidirectional)
179 Вызывает DoMediaDirectionTest(EMediaType::Audio, EMediaDirection::Bidirectional)
181 Возвращает true
```

<a id="sym-468983"></a>

## UE::PixelStreaming2::FPS2VideoSendOnlyTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MediaDirectionTest.cpp, строка 185 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2VideoSendOnlyTest,"System.Plugins.PixelStreaming2.FPS2VideoSendOnlyTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2VideoSendOnlyTest::RunTest(const FString & Parameters)
```

AST · строки 185–191

```
187 Вызывает SetMediaDirection(EMediaType::Video, EMediaDirection::SendOnly)
188 Вызывает DoMediaDirectionTest(EMediaType::Video, EMediaDirection::SendOnly)
190 Возвращает true
```

<a id="sym-468984"></a>

## UE::PixelStreaming2::FPS2VideoRecvOnlyTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MediaDirectionTest.cpp, строка 194 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2VideoRecvOnlyTest,"System.Plugins.PixelStreaming2.FPS2VideoRecvOnlyTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2VideoRecvOnlyTest::RunTest(const FString & Parameters)
```

AST · строки 194–200

```
196 Вызывает SetMediaDirection(EMediaType::Video, EMediaDirection::RecvOnly)
197 Вызывает DoMediaDirectionTest(EMediaType::Video, EMediaDirection::RecvOnly)
199 Возвращает true
```

<a id="sym-468985"></a>

## UE::PixelStreaming2::FPS2VideoDisabledTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MediaDirectionTest.cpp, строка 203 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2VideoDisabledTest,"System.Plugins.PixelStreaming2.FPS2VideoDisabledTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2VideoDisabledTest::RunTest(const FString & Parameters)
```

AST · строки 203–209

```
205 Вызывает SetMediaDirection(EMediaType::Video, EMediaDirection::Disabled)
206 Вызывает DoMediaDirectionTest(EMediaType::Video, EMediaDirection::Disabled)
208 Возвращает true
```

<a id="sym-468986"></a>

## UE::PixelStreaming2::FPS2VideoBidirectionalTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MediaDirectionTest.cpp, строка 212 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2VideoBidirectionalTest,"System.Plugins.PixelStreaming2.FPS2VideoBidirectionalTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2VideoBidirectionalTest::RunTest(const FString & Parameters)
```

AST · строки 212–218

```
214 Вызывает SetMediaDirection(EMediaType::Video, EMediaDirection::Bidirectional)
215 Вызывает DoMediaDirectionTest(EMediaType::Video, EMediaDirection::Bidirectional)
217 Возвращает true
```

<a id="sym-468987"></a>

## UE::PixelStreaming2::FMockVideoSink::OnFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 21 · function

```
void UE::PixelStreaming2::FMockVideoSink::OnFrame(const EpicRtcVideoFrame & Frame)
```

AST · строки 21–25

```
23 Записывает в VideoBuffer значение Frame._buffer
24 Записывает в bReceivedFrame значение true
```

<a id="sym-468988"></a>

## UE::PixelStreaming2::FMockVideoSink::ResetReceivedFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 27 · function

```
void UE::PixelStreaming2::FMockVideoSink::ResetReceivedFrame()
```

AST · строки 27–31

```
29 Записывает в bReceivedFrame значение false
30 Вызывает VideoBuffer.SafeRelease()
```

<a id="sym-468989"></a>

## UE::PixelStreaming2::FMockPlayer::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 33 · function

```
TSharedPtr<FMockPlayer> UE::PixelStreaming2::FMockPlayer::Create(FMockPlayerConfig Config)
```

AST · строки 33–84

```
35 Объявляет — TSharedPtr<FMockPlayer> Player = MakeShareable(new FMockPlayer(Config));
37 Объявляет — TWeakPtr<FMockPlayer> WeakPlayer = Player;
39 Записывает в Player->SessionObserver значение MakeRefCount<FEpicRtcSessionObserver>(TObserver<IPixelStreaming2SessionObserver>(WeakPlayer))
40 Записывает в Player->RoomObserver значение MakeRefCount<FEpicRtcRoomObserver>(TObserver<IPixelStreaming2RoomObserver>(WeakPlayer))
42 Записывает в Player->AudioTrackObserverFactory значение MakeRefCount<FEpicRtcAudioTrackObserverFactory>(TObserver<IPixelStreaming2AudioTrackObserver>(WeakPlayer))
43 Записывает в Player->VideoTrackObserverFactory значение MakeRefCount<FEpicRtcVideoTrackObserverFactory>(TObserver<IPixelStreaming2VideoTrackObserver>(WeakPlayer))
44 Записывает в Player->DataTrackObserverFactory значение MakeRefCount<FEpicRtcDataTrackObserverFactory>(TObserver<IPixelStreaming2DataTrackObserver>(WeakPlayer))
46 Записывает в Player->EpicRtcVideoEncoderInitializers значение { new FEpicRtcVideoEncoderInitializer() }
47 Записывает в Player->EpicRtcVideoDecoderInitializers значение { new FEpicRtcVideoDecoderInitializer() }
49 Объявляет — FUtf8String ConferenceId = FUtf8String::Printf("test_conference_%d", PlayerId);
51 Если (const EpicRtcErrorCode Result = GetOrCreatePlatform({}, Player->Platform.GetInitReference()); Result != EpicRtcErrorCode::Ok && Result != EpicRtcErrorCode::FoundExistingPlatform)
53   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "FMockPlayer failed to get or create EpicRtc platform, GetOrCreatePlatform returned: {0}", ToString(Result))
54   Возвращает nullptr
57 Объявляет — TRefCountPtr<FEpicRtcWebsocketFactory> WebsocketFactory = MakeRefCount<FEpicRtcWebsocketFactory>(false);
59 Объявляет — EpicRtcConfig ConferenceConfig = { ._websocketFactory = WebsocketFactory.GetReference(), ._signallingType = EpicRtcSignallingType::PixelStreaming, ._signingPlugin = nullptr, ._migrationPlugin = nullptr, ._audioDevicePlugin = nullptr, ._audioConfig = { ._tickAdm = true, ._audioEncoderInitializers = {}, ._audioDecoderInitializers = {}, ._enableBuiltInAudioCodecs = true, }, ._videoConfig = { ._videoEncoderInitializers = { ._ptr = const_cast<const EpicRtcVideoEncoderInitializerInterface**>(Player->EpicRtcVideoEncoderInitializers.GetData()), ._size = (uint64_t)Player->EpicRtcVideoEncoderInitializers.Num() }, ._videoDecoderInitializers = { ._ptr = const_cast<const EpicRtcVideoDecoderInitializerInterface**>(Player->EpicRtcVideoDecoderInitializers.GetData()), ._size = (uint64_t)Player->EpicRtcVideoDecoderInitializers.Num() }, ._enableBuiltInVideoCodecs = false }, ._fieldTrials = { ._fieldTrials = EpicRtcStringView{ ._ptr = nullptr, ._length = 0 }, ._isGlobal = 0 } };
75 Если (const EpicRtcErrorCode Result = Player->Platform->CreateConference(ToEpicRtcStringView(ConferenceId), ConferenceConfig, Player->EpicRtcConference.GetInitReference()); Result != EpicRtcErrorCode::Ok)
77   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "FMockPlayer failed to create EpicRtc conference, CreateConference returned: {0}", ToString(Result))
78   Возвращает nullptr
81 Записывает в Player->TickConferenceTask значение FPixelStreamingTickableTask::Create<FEpicRtcTickConferenceTask>(Player->EpicRtcConference, TEXT("FMockPlayer TickConferenceTask"))
83 Возвращает Player
```

<a id="sym-468990"></a>

## UE::PixelStreaming2::FMockPlayer::FMockPlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 86 · function

```
UE::PixelStreaming2::FMockPlayer::FMockPlayer(FMockPlayerConfig Config)
```

AST · строки 86–93

```
87 Инициализирует — : VideoSink(MakeShared<FMockVideoSink>()) , ToStreamerProtocol(UE::PixelStreaming2Input::GetDefaultToStreamerProtocol()) , PlayerName(FUtf8String::Printf("MockPlayer%d", PlayerId++)) , AudioDirection(Config.AudioDirection) , VideoDirection(Config.VideoDirection)
92 Пустое тело функции.
```

<a id="sym-468991"></a>

## UE::PixelStreaming2::FMockPlayer::~FMockPlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 95 · function

```
UE::PixelStreaming2::FMockPlayer::~FMockPlayer()
```

AST · строки 95–103

```
97 Вызывает Disconnect(TEXT("Mock player being destroyed"))
99 Если (EpicRtcConference)
101   Вызывает Platform->ReleaseConference(EpicRtcConference->GetId())
```

<a id="sym-468992"></a>

## UE::PixelStreaming2::FMockPlayer::Connect

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 105 · function

```
void UE::PixelStreaming2::FMockPlayer::Connect(int StreamerPort,const FString & StreamerId)
```

AST · строки 105–134

```
107 Записывает в TargetStreamer значение *StreamerId
109 Объявляет — FUtf8String Url(FString::Printf(TEXT("ws://127.0.0.1:%d/"), StreamerPort));
110 Объявляет — FUtf8String ConnectionUrl = Url + +(Url.Contains(TEXT("?")) ? TEXT("&") : TEXT("?")) + TEXT("isStreamer=false");
112 Объявляет — EpicRtcSessionConfig SessionConfig = { ._id = ToEpicRtcStringView(PlayerName), ._url = ToEpicRtcStringView(ConnectionUrl), ._observer = SessionObserver.GetReference() };
118 Объявляет — TRefCountPtr<EpicRtcConferenceInterface> SafeConference = EpicRtcConference;
119 Если (!SafeConference)
121   Завершает вызов без значения
124 Если (const EpicRtcErrorCode Result = EpicRtcConference->CreateSession(SessionConfig, EpicRtcSession.GetInitReference()); Result != EpicRtcErrorCode::Ok)
126   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "FMockPlayer failed to create EpicRtc session, CreateSession returned: {0}", ToString(Result))
127   Завершает вызов без значения
130 Если (const EpicRtcErrorCode Result = EpicRtcSession->Connect(); Result != EpicRtcErrorCode::Ok)
132   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "FMockPlayer failed to connect EpicRtcSession, Connect returned: {0}", ToString(Result))
```

<a id="sym-468993"></a>

## UE::PixelStreaming2::FMockPlayer::OnVideoTrackUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 136 · function

```
void UE::PixelStreaming2::FMockPlayer::OnVideoTrackUpdate(EpicRtcParticipantInterface * Participant,EpicRtcVideoTrackInterface * VideoTrack)
```

AST · строки 136–150

```
138 Объявляет — FString ParticipantId{ (int32)Participant->GetId()._length, Participant->GetId()._ptr };
139 Объявляет — FString VideoTrackId{ (int32)VideoTrack->GetId()._length, VideoTrack->GetId()._ptr };
140 Вызывает UE_LOGFMT(LogPixelStreaming2RTC, VeryVerbose, "FMockPlayer::OnVideoTrackUpdate(Participant [{0}], VideoTrack [{1}], Remote [{2}])", ParticipantId, VideoTrackId, static_cast<bool>(VideoTrack->IsRemote()))
142 Если (VideoTrack->IsRemote())
144   Записывает в bHasRemoteVideoTrack значение true
146 Иначе
148   Записывает в bHasLocalVideoTrack значение true
```

<a id="sym-468994"></a>

## UE::PixelStreaming2::FMockPlayer::OnVideoTrackFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 152 · function

```
void UE::PixelStreaming2::FMockPlayer::OnVideoTrackFrame(EpicRtcVideoTrackInterface * VideoTrack,const EpicRtcVideoFrame & Frame)
```

AST · строки 152–157

```
154 Вызывает UE_LOGF(LogPixelStreaming2RTC, VeryVerbose, "FMockPlayer::OnVideoTrackFrame received a video frame.")
156 Вызывает VideoSink->OnFrame(Frame)
```

<a id="sym-468995"></a>

## UE::PixelStreaming2::FMockPlayer::OnVideoTrackMuted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 159 · function

```
void UE::PixelStreaming2::FMockPlayer::OnVideoTrackMuted(EpicRtcVideoTrackInterface * VideoTrack,EpicRtcBool bIsMuted)
```

AST · строки 159–161

```
160 Пустое тело функции.
```

<a id="sym-468996"></a>

## UE::PixelStreaming2::FMockPlayer::OnVideoTrackState

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 163 · function

```
void UE::PixelStreaming2::FMockPlayer::OnVideoTrackState(EpicRtcVideoTrackInterface * VideoTrack,const EpicRtcTrackState State)
```

AST · строки 163–165

```
164 Пустое тело функции.
```

<a id="sym-468997"></a>

## UE::PixelStreaming2::FMockPlayer::OnVideoTrackEncodedFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 167 · function

```
void UE::PixelStreaming2::FMockPlayer::OnVideoTrackEncodedFrame(EpicRtcStringView ParticipantId,EpicRtcVideoTrackInterface * VideoTrack,const EpicRtcEncodedVideoFrame & EncodedFrame)
```

AST · строки 167–169

```
168 Пустое тело функции.
```

<a id="sym-468998"></a>

## UE::PixelStreaming2::FMockPlayer::Enabled

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 171 · function

```
EpicRtcBool UE::PixelStreaming2::FMockPlayer::Enabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 171–174

```
173 Возвращает true
```

<a id="sym-468999"></a>

## UE::PixelStreaming2::FMockPlayer::OnSessionRoomsAvailableUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 176 · function

```
void UE::PixelStreaming2::FMockPlayer::OnSessionRoomsAvailableUpdate(EpicRtcStringArrayInterface * RoomsList)
```

AST · строки 176–296

```
178 Объявляет — TArray<FString> Rooms;
179 Цикл — for (uint64_t i = 0; i < RoomsList->Size(); i++)
181   Объявляет — EpicRtcStringInterface* RoomName = RoomsList->Get()[i];
182   Вызывает Rooms.Add(FString{ RoomName->Get(), static_cast<int32>(RoomName->Length()) })
185 Если (Rooms.IsEmpty())
187   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Room list empty!")
188   Завершает вызов без значения
191 Если (!Rooms.Contains(FString(*TargetStreamer)))
193   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Warning, "Room list [{0}] doesn't contain target room [{1}]!", FString::Join(Rooms, TEXT(",")), TargetStreamer)
194   Завершает вызов без значения
197 Если (SessionState != EpicRtcSessionState::Connected)
199   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Failed to create subscribe to streamer. EpicRtc session isn't connected")
200   Завершает вызов без значения
203 Объявляет — EpicRtcConnectionConfig ConnectionConfig = { ._iceServers = EpicRtcIceServerSpan{ ._ptr = nullptr, ._size = 0 }, ._iceConnectionPolicy = EpicRtcIcePolicy::All, ._disableTcpCandidates = false };
209 Объявляет — EpicRtcRoomConfig RoomConfig = { ._id = ToEpicRtcStringView(TargetStreamer), ._connectionConfig = ConnectionConfig, ._ticket = EpicRtcStringView{ ._ptr = nullptr, ._length = 0 }, ._joinParameters = EpicRtcSignallingJoinParameters{ ._options = nullptr, ._reservedAudioStreamsMaxPoolSize = 0, ._audioOnly = false }, ._observer = RoomObserver, ._audioTrackObserverFactory = AudioTrackObserverFactory, ._dataTrackObserverFactory = DataTrackObserverFactory, ._videoTrackObserverFactory = VideoTrackObserverFactory };
224 Объявляет — TRefCountPtr<EpicRtcSessionInterface> SafeSession = EpicRtcSession;
225 Если (!SafeSession)
227   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "FMockPlayer failed to obtain EpicRtcSessionInterface")
228   Завершает вызов без значения
231 Если (const EpicRtcErrorCode Result = SafeSession->CreateRoom(RoomConfig, EpicRtcRoom.GetInitReference()); Result != EpicRtcErrorCode::Ok)
233   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "FMockPlayer failed to create EpicRtc room. CreateRoom returned: {0}", ToString(Result))
234   Завершает вызов без значения
237 Объявляет — TRefCountPtr<EpicRtcRoomInterface> SafeRoom = EpicRtcRoom;
238 Если (!SafeRoom)
240   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "FMockPlayer failed to obtain EpicRtcRoomInterface")
241   Завершает вызов без значения
244 Объявляет — TRefCountPtr<EpicRtcConnectionInterface> ConnectionInterface;
245 Если (const EpicRtcErrorCode Result = SafeRoom->GetConnection(ConnectionInterface.GetInitReference()); Result != EpicRtcErrorCode::Ok)
247   Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Error, "Failed to get connection interface. GetConnection returned {0}", *ToString(Result))
248   Завершает вызов без значения
251 Объявляет — const bool bSyncVideoAndAudio = !UPixelStreaming2PluginSettings::CVarWebRTCDisableAudioSync.GetValueOnAnyThread();
253 Если (VideoDirection == EMediaDirection::SendOnly || VideoDirection == EMediaDirection::Bidirectional)
255   Объявляет — TArray<EpicRtcVideoEncodingConfig> VideoEncodingConfigs;
257   Вызывает VideoEncodingConfigs.Add({ ._rid = EpicRtcStringView{ ._ptr = nullptr, ._length = 0 }, ._scaleResolutionDownBy = 1.0, ._scalabilityMode = EpicRtcVideoScalabilityMode::L1T1, ._minBitrate = 1'000'000, ._maxBitrate = 10'000'000, ._maxFrameRate = 60 // })
266   Объявляет — EpicRtcVideoEncodingConfigSpan VideoEncodingConfigSpan = { ._ptr = VideoEncodingConfigs.GetData(), ._size = (uint64_t)VideoEncodingConfigs.Num() };
271   Объявляет — FUtf8String VideoStreamID = bSyncVideoAndAudio ? "pixelstreaming_av_stream_id" : "pixelstreaming_video_stream_id";
272   Объявляет — EpicRtcVideoSource VideoSource = { ._streamId = ToEpicRtcStringView(VideoStreamID), ._encodings = VideoEncodingConfigSpan, ._direction = EpicRtcMediaSourceDirection::SendRecv };
278   Вызывает ConnectionInterface->AddVideoSource(VideoSource)
281 Если (AudioDirection == EMediaDirection::SendOnly || AudioDirection == EMediaDirection::Bidirectional)
284   Объявляет — FUtf8String AudioStreamID = bSyncVideoAndAudio ? "pixelstreaming_av_stream_id" : "pixelstreaming_audio_stream_id";
285   Объявляет — EpicRtcAudioSource AudioSource = { ._streamId = ToEpicRtcStringView(AudioStreamID), ._bitrate = 510000, ._channels = 2, ._direction = EpicRtcMediaSourceDirection::SendRecv };
292   Вызывает ConnectionInterface->AddAudioSource(AudioSource)
295 Вызывает SafeRoom->Join()
```

<a id="sym-469000"></a>

## UE::PixelStreaming2::FMockPlayer::OnSessionErrorUpdate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2RTC/Private/Tests/MockPlayer.cpp, строка 298 · function

```
void UE::PixelStreaming2::FMockPlayer::OnSessionErrorUpdate(const EpicRtcErrorCode ErrorUpdate)
```

AST · строки 298–301

```
300 Вызывает UE_LOGFMT(LogPixelStreaming2RTC, Log, "FMockPlayer::OnSessionErrorUpdate({0})", ToString(ErrorUpdate))
```


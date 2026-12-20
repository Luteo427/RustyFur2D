# Записи 446001–447000

[По модулям](README.md) · [Предыдущий том](symbols-0446.md) · [Следующий том](symbols-0448.md)

<a id="sym-446001"></a>

## Electra::FMediaPlaylistAndStateHLS::GetPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 415 · function

```
TSharedPtr<FMediaPlaylistHLS,ESPMode::ThreadSafe> Electra::FMediaPlaylistAndStateHLS::GetPlaylist()
```

AST · строки 415–420

```
417 Объявляет — FScopeLock lock(&PlaylistLock);
418 Объявляет — TSharedPtr<FMediaPlaylistHLS, ESPMode::ThreadSafe> pl(Playlist);
419 Возвращает pl
```

<a id="sym-446002"></a>

## Electra::FMediaPlaylistAndStateHLS::SetPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 421 · prototype

```
void Electra::FMediaPlaylistAndStateHLS::SetPlaylist(IPlayerSessionServices * InPlayerSessionServices,TSharedPtr<FMediaPlaylistHLS,ESPMode::ThreadSafe> InPlaylist,FTimeValue InNow)
```

[Разбор связанной реализации](symbols-0446.md#sym-445980)

<a id="sym-446003"></a>

## Electra::FMediaPlaylistAndStateHLS::ClearPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 422 · function

```
void Electra::FMediaPlaylistAndStateHLS::ClearPlaylist()
```

AST · строки 422–430

```
424 Вызывает TimeAtWhichToReload.SetToInvalid()
425 Вызывает PlaylistLock.Lock()
426 Объявляет — TSharedPtr<FMediaPlaylistHLS, ESPMode::ThreadSafe> pl;
427 Вызывает Swap(Playlist, pl)
428 Вызывает PlaylistLock.Unlock()
429 Вызывает pl.Reset()
```

<a id="sym-446004"></a>

## Electra::FMediaPlaylistAndStateHLS::LoadFailed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 431 · function

```
void Electra::FMediaPlaylistAndStateHLS::LoadFailed()
```

AST · строки 431–440

```
433 Вызывает PlaylistLock.Lock()
434 Объявляет — TSharedPtr<FMediaPlaylistHLS, ESPMode::ThreadSafe> pl;
435 Вызывает Swap(Playlist, pl)
436 Вызывает TimeAtWhichToReload.SetToInvalid()
437 Записывает в PlaylistState значение EPlaylistState::NotLoaded
438 Вызывает PlaylistLock.Unlock()
439 Вызывает pl.Reset()
```

<a id="sym-446005"></a>

## Electra::FMediaPlaylistAndStateHLS::GetTimeWhenLoaded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 441 · function

```
FTimeValue Electra::FMediaPlaylistAndStateHLS::GetTimeWhenLoaded() const
```

AST · строки 441–444

```
443 Возвращает TimeWhenLoaded
```

<a id="sym-446006"></a>

## Electra::FLoadRequestHLSPlaylist::~FLoadRequestHLSPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 460 · function

```
Electra::FLoadRequestHLSPlaylist::~FLoadRequestHLSPlaylist()
```

AST · строки 460–467

```
462 Если (ResourceRequest.IsValid())
464   Вызывает ResourceRequest->Cancel()
465   Вызывает ResourceRequest.Reset()
```

<a id="sym-446007"></a>

## Electra::FDRMClientCacheHLS::FDRMClientCacheHLS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 500 · function

```
Electra::FDRMClientCacheHLS::FDRMClientCacheHLS()
```

AST · строки 500–502

```
501 Инициализирует — : Cache(32)
502 Пустое тело функции.
```

<a id="sym-446008"></a>

## Electra::FDRMClientCacheHLS::GetClient

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 512 · prototype

```
FErrorDetail Electra::FDRMClientCacheHLS::GetClient(FEntry & OutDrmClient,const TSharedPtr<FMediaEncryptionHLS,ESPMode::ThreadSafe> & InEncryption,IPlayerSessionServices * InPlayerSessionServices,const FURL_RFC3986 & InPlaylistURL)
```

[Разбор связанной реализации](symbols-0446.md#sym-445982)

<a id="sym-446009"></a>

## Electra::FActiveHLSPlaylist::FActiveHLSPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 523 · prototype

```
Electra::FActiveHLSPlaylist::FActiveHLSPlaylist()
```

[Разбор связанной реализации](symbols-0446.md#sym-445871)

<a id="sym-446010"></a>

## Electra::FActiveHLSPlaylist::~FActiveHLSPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 524 · prototype

```
Electra::FActiveHLSPlaylist::~FActiveHLSPlaylist()
```

[Разбор связанной реализации](symbols-0446.md#sym-445872)

<a id="sym-446011"></a>

## Electra::FActiveHLSPlaylist::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 525 · prototype

```
FErrorDetail Electra::FActiveHLSPlaylist::Create(TArray<TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe>> & OutPlaylistLoadRequests,IPlayerSessionServices * InPlayerSessionServices,TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InFromMultiVariantPlaylist)
```

[Разбор связанной реализации](symbols-0446.md#sym-445878)

<a id="sym-446012"></a>

## Electra::FActiveHLSPlaylist::UpdateWithMediaPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 526 · prototype

```
void Electra::FActiveHLSPlaylist::UpdateWithMediaPlaylist(TSharedPtr<FMediaPlaylistAndStateHLS,ESPMode::ThreadSafe> InMediaPlaylist,bool bIsPrimary,bool bIsUpdate)
```

[Разбор связанной реализации](symbols-0446.md#sym-445887)

<a id="sym-446013"></a>

## Electra::FActiveHLSPlaylist::GetNewMediaPlaylistLoadRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 527 · prototype

```
void Electra::FActiveHLSPlaylist::GetNewMediaPlaylistLoadRequests(TArray<TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe>> & OutPlaylistLoadRequests)
```

[Разбор связанной реализации](symbols-0446.md#sym-445888)

<a id="sym-446014"></a>

## Electra::FActiveHLSPlaylist::GetActiveMediaPlaylists

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 528 · prototype

```
void Electra::FActiveHLSPlaylist::GetActiveMediaPlaylists(TArray<TSharedPtr<FMediaPlaylistAndStateHLS,ESPMode::ThreadSafe>> & OutActivePlaylists,const FTimeValue & InNow)
```

[Разбор связанной реализации](symbols-0446.md#sym-445889)

<a id="sym-446015"></a>

## Electra::FActiveHLSPlaylist::GetAllMediaPlaylistLoadRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 529 · prototype

```
void Electra::FActiveHLSPlaylist::GetAllMediaPlaylistLoadRequests(TArray<TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe>> & OutPlaylistLoadRequests,EStreamType InForType)
```

[Разбор связанной реализации](symbols-0446.md#sym-445885)

<a id="sym-446016"></a>

## Electra::FActiveHLSPlaylist::CheckForPathwaySwitch

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 530 · prototype

```
void Electra::FActiveHLSPlaylist::CheckForPathwaySwitch()
```

[Разбор связанной реализации](symbols-0446.md#sym-445880)

<a id="sym-446017"></a>

## Electra::FActiveHLSPlaylist::GetMediaFormatType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 532 · prototype

```
EMediaFormatType Electra::FActiveHLSPlaylist::GetMediaFormatType() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445923)

<a id="sym-446018"></a>

## Electra::FActiveHLSPlaylist::ReloadsPlaylistPeriodically

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 533 · prototype

```
bool Electra::FActiveHLSPlaylist::ReloadsPlaylistPeriodically() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445924)

<a id="sym-446019"></a>

## Electra::FActiveHLSPlaylist::SupportsMultipleTracksPerKind

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 534 · prototype

```
bool Electra::FActiveHLSPlaylist::SupportsMultipleTracksPerKind() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445925)

<a id="sym-446020"></a>

## Electra::FActiveHLSPlaylist::OrderOfTracksCanChangeDynamically

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 535 · prototype

```
bool Electra::FActiveHLSPlaylist::OrderOfTracksCanChangeDynamically() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445926)

<a id="sym-446021"></a>

## Electra::FActiveHLSPlaylist::GetPresentationType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 536 · prototype

```
EType Electra::FActiveHLSPlaylist::GetPresentationType() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445927)

<a id="sym-446022"></a>

## Electra::FActiveHLSPlaylist::GetReplayType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 537 · prototype

```
EReplayEventType Electra::FActiveHLSPlaylist::GetReplayType() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445928)

<a id="sym-446023"></a>

## Electra::FActiveHLSPlaylist::GetLowLatencyDescriptor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 538 · prototype

```
TSharedPtrTS<const FLowLatencyDescriptor> Electra::FActiveHLSPlaylist::GetLowLatencyDescriptor() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445929)

<a id="sym-446024"></a>

## Electra::FActiveHLSPlaylist::CalculateCurrentLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 539 · prototype

```
FTimeValue Electra::FActiveHLSPlaylist::CalculateCurrentLiveLatency(const FTimeValue & InCurrentPlaybackPosition,const FTimeValue & InEncoderLatency,bool bViaLatencyElement) const
```

[Разбор связанной реализации](symbols-0446.md#sym-445930)

<a id="sym-446025"></a>

## Electra::FActiveHLSPlaylist::GetAnchorTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 540 · prototype

```
FTimeValue Electra::FActiveHLSPlaylist::GetAnchorTime() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445931)

<a id="sym-446026"></a>

## Electra::FActiveHLSPlaylist::GetTotalTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 541 · prototype

```
FTimeRange Electra::FActiveHLSPlaylist::GetTotalTimeRange() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445932)

<a id="sym-446027"></a>

## Electra::FActiveHLSPlaylist::GetSeekableTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 542 · prototype

```
FTimeRange Electra::FActiveHLSPlaylist::GetSeekableTimeRange() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445933)

<a id="sym-446028"></a>

## Electra::FActiveHLSPlaylist::GetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 543 · prototype

```
FTimeRange Electra::FActiveHLSPlaylist::GetPlaybackRange(EPlaybackRangeType InRangeType) const
```

[Разбор связанной реализации](symbols-0446.md#sym-445890)

<a id="sym-446029"></a>

## Electra::FActiveHLSPlaylist::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 544 · prototype

```
FTimeValue Electra::FActiveHLSPlaylist::GetDuration() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445934)

<a id="sym-446030"></a>

## Electra::FActiveHLSPlaylist::GetDefaultStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 545 · prototype

```
FTimeValue Electra::FActiveHLSPlaylist::GetDefaultStartTime() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445935)

<a id="sym-446031"></a>

## Electra::FActiveHLSPlaylist::ClearDefaultStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 546 · prototype

```
void Electra::FActiveHLSPlaylist::ClearDefaultStartTime()
```

[Разбор связанной реализации](symbols-0446.md#sym-445936)

<a id="sym-446032"></a>

## Electra::FActiveHLSPlaylist::GetDefaultEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 547 · prototype

```
FTimeValue Electra::FActiveHLSPlaylist::GetDefaultEndTime() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445937)

<a id="sym-446033"></a>

## Electra::FActiveHLSPlaylist::ClearDefaultEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 548 · prototype

```
void Electra::FActiveHLSPlaylist::ClearDefaultEndTime()
```

[Разбор связанной реализации](symbols-0446.md#sym-445938)

<a id="sym-446034"></a>

## Electra::FActiveHLSPlaylist::GetMinBufferTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 549 · prototype

```
FTimeValue Electra::FActiveHLSPlaylist::GetMinBufferTime() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445939)

<a id="sym-446035"></a>

## Electra::FActiveHLSPlaylist::GetDesiredLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 550 · prototype

```
FTimeValue Electra::FActiveHLSPlaylist::GetDesiredLiveLatency() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445940)

<a id="sym-446036"></a>

## Electra::FActiveHLSPlaylist::GetLiveEdgePlayMode

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 551 · prototype

```
ELiveEdgePlayMode Electra::FActiveHLSPlaylist::GetLiveEdgePlayMode() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445941)

<a id="sym-446037"></a>

## Electra::FActiveHLSPlaylist::GetPossiblePlaybackRates

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 552 · prototype

```
TRangeSet<double> Electra::FActiveHLSPlaylist::GetPossiblePlaybackRates(EPlayRateType InForType) const
```

[Разбор связанной реализации](symbols-0446.md#sym-445942)

<a id="sym-446038"></a>

## Electra::FActiveHLSPlaylist::GetProducerReferenceTimeInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 553 · prototype

```
TSharedPtrTS<IProducerReferenceTimeInfo> Electra::FActiveHLSPlaylist::GetProducerReferenceTimeInfo(int64 InID) const
```

[Разбор связанной реализации](symbols-0446.md#sym-445943)

<a id="sym-446039"></a>

## Electra::FActiveHLSPlaylist::GetTrackMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 554 · prototype

```
void Electra::FActiveHLSPlaylist::GetTrackMetadata(TArray<FTrackMetadata> & OutMetadata,EStreamType InStreamType) const
```

[Разбор связанной реализации](symbols-0446.md#sym-445944)

<a id="sym-446040"></a>

## Electra::FActiveHLSPlaylist::UpdateRunningMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 555 · prototype

```
void Electra::FActiveHLSPlaylist::UpdateRunningMetaData(TSharedPtrTS<FMetadataParser> InUpdatedMetaData)
```

[Разбор связанной реализации](symbols-0446.md#sym-445945)

<a id="sym-446041"></a>

## Electra::FActiveHLSPlaylist::UpdateDynamicRefetchCounter

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 556 · prototype

```
void Electra::FActiveHLSPlaylist::UpdateDynamicRefetchCounter()
```

[Разбор связанной реализации](symbols-0446.md#sym-445946)

<a id="sym-446042"></a>

## Electra::FActiveHLSPlaylist::PrepareForLooping

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 557 · prototype

```
void Electra::FActiveHLSPlaylist::PrepareForLooping(int32 InNumLoopsToAdd)
```

[Разбор связанной реализации](symbols-0446.md#sym-445947)

<a id="sym-446043"></a>

## Electra::FActiveHLSPlaylist::TriggerClockSync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 558 · prototype

```
void Electra::FActiveHLSPlaylist::TriggerClockSync(EClockSyncType InClockSyncType)
```

[Разбор связанной реализации](symbols-0446.md#sym-445948)

<a id="sym-446044"></a>

## Electra::FActiveHLSPlaylist::TriggerPlaylistRefresh

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 559 · prototype

```
void Electra::FActiveHLSPlaylist::TriggerPlaylistRefresh()
```

[Разбор связанной реализации](symbols-0446.md#sym-445949)

<a id="sym-446045"></a>

## Electra::FActiveHLSPlaylist::ReachedStableBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 560 · prototype

```
void Electra::FActiveHLSPlaylist::ReachedStableBuffer()
```

[Разбор связанной реализации](symbols-0446.md#sym-445950)

<a id="sym-446046"></a>

## Electra::FActiveHLSPlaylist::CreateStreamReaderHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 561 · prototype

```
IStreamReader * Electra::FActiveHLSPlaylist::CreateStreamReaderHandler()
```

[Разбор связанной реализации](symbols-0446.md#sym-445951)

<a id="sym-446047"></a>

## Electra::FActiveHLSPlaylist::FindPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 562 · prototype

```
FResult Electra::FActiveHLSPlaylist::FindPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

[Разбор связанной реализации](symbols-0446.md#sym-445952)

<a id="sym-446048"></a>

## Electra::FActiveHLSPlaylist::FindNextPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 563 · prototype

```
FResult Electra::FActiveHLSPlaylist::FindNextPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,TSharedPtrTS<const IStreamSegment> CurrentSegment)
```

[Разбор связанной реализации](symbols-0446.md#sym-445953)

<a id="sym-446049"></a>

## Electra::FActiveHLSPlaylist::DeterminePathwayToUse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 565 · prototype

```
FErrorDetail Electra::FActiveHLSPlaylist::DeterminePathwayToUse(IPlayerSessionServices * InPlayerSessionServices,FString & OutPathway,const FString & InCurrentPathway,const TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> & InFromMultiVariantPlaylist)
```

[Разбор связанной реализации](symbols-0446.md#sym-445879)

<a id="sym-446050"></a>

## Electra::FActiveHLSPlaylist::PreparePathway

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 566 · prototype

```
FErrorDetail Electra::FActiveHLSPlaylist::PreparePathway(TSharedPtrTS<FMultiVariantPlaylistHLS::FPathwayStreamInfs> & InOutPathway,TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InFromMultiVariantPlaylist)
```

[Разбор связанной реализации](symbols-0446.md#sym-445873)

<a id="sym-446051"></a>

## Electra::FActiveHLSPlaylist::ELECTRA_IMPL_DEFAULT_ERROR_METHODS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 568 · prototype

```
Electra::FActiveHLSPlaylist::ELECTRA_IMPL_DEFAULT_ERROR_METHODS(HLSPlaylistBuilder)
```

[Одноимённые определения макроса](macros.md#macro-502)

<a id="sym-446052"></a>

## Electra::FActiveHLSPlaylist::CreateTrackMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 573 · prototype

```
FErrorDetail Electra::FActiveHLSPlaylist::CreateTrackMetadata(IPlayerSessionServices * InPlayerSessionServices,TSharedPtrTS<FMultiVariantPlaylistHLS::FPathwayStreamInfs> & InPathway,TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InFromMultiVariantPlaylist,const FInternalBuilder * InBuilder)
```

[Разбор связанной реализации](symbols-0446.md#sym-445881)

<a id="sym-446053"></a>

## Electra::FActiveHLSPlaylist::GetInitialVariantPlaylistLoadRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 574 · prototype

```
FErrorDetail Electra::FActiveHLSPlaylist::GetInitialVariantPlaylistLoadRequests(TArray<TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe>> & OutPlaylistLoadRequests,IPlayerSessionServices * InPlayerSessionServices)
```

[Разбор связанной реализации](symbols-0446.md#sym-445886)

<a id="sym-446054"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::~FTimelineMediaAsset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 579 · prototype

```
Electra::FActiveHLSPlaylist::FTimelineMediaAsset::~FTimelineMediaAsset()
```

[Разбор связанной реализации](symbols-0446.md#sym-445909)

<a id="sym-446055"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 580 · prototype

```
FTimeRange Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetTimeRange() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445914)

<a id="sym-446056"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 581 · prototype

```
FTimeValue Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetDuration() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445916)

<a id="sym-446057"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetAssetIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 582 · prototype

```
FString Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetAssetIdentifier() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445917)

<a id="sym-446058"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 583 · prototype

```
FString Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetUniqueIdentifier() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445918)

<a id="sym-446059"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetNumberOfAdaptationSets

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 584 · prototype

```
int32 Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetNumberOfAdaptationSets(EStreamType InStreamType) const
```

[Разбор связанной реализации](symbols-0446.md#sym-445919)

<a id="sym-446060"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetAdaptationSetByTypeAndIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 585 · prototype

```
TSharedPtrTS<IPlaybackAssetAdaptationSet> Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetAdaptationSetByTypeAndIndex(EStreamType InStreamType,int32 InAdaptationSetIndex) const
```

[Разбор связанной реализации](symbols-0446.md#sym-445920)

<a id="sym-446061"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 586 · prototype

```
void Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetMetaData(TArray<FTrackMetadata> & OutMetadata,EStreamType InStreamType) const
```

[Разбор связанной реализации](symbols-0446.md#sym-445921)

<a id="sym-446062"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::UpdateRunningMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 587 · prototype

```
void Electra::FActiveHLSPlaylist::FTimelineMediaAsset::UpdateRunningMetaData(const FString & InKindOfValue,const FVariant & InNewValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445922)

<a id="sym-446063"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetVariantPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 589 · prototype

```
FErrorDetail Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetVariantPlaylist(TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe> & OutPlaylistLoadRequest,IPlayerSessionServices * InPlayerSessionServices,EStreamType InStreamType,const TSharedPtrTS<FMultiVariantPlaylistHLS::FPathwayStreamInfs> & InPathway,int32 InTrackIndex,int32 InStreamIndex,int32 InMainTrackIndex,int32 InMainStreamIndex)
```

[Разбор связанной реализации](symbols-0446.md#sym-445904)

<a id="sym-446064"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::UpdateWithMediaPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 590 · prototype

```
void Electra::FActiveHLSPlaylist::FTimelineMediaAsset::UpdateWithMediaPlaylist(TSharedPtr<FMediaPlaylistAndStateHLS,ESPMode::ThreadSafe> InMediaPlaylist,bool bIsPrimary,bool bIsUpdate)
```

[Разбор связанной реализации](symbols-0446.md#sym-445896)

<a id="sym-446065"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetNewMediaPlaylistLoadRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 591 · prototype

```
void Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetNewMediaPlaylistLoadRequests(TArray<TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe>> & OutPlaylistLoadRequests)
```

[Разбор связанной реализации](symbols-0446.md#sym-445899)

<a id="sym-446066"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::AddNewMediaPlaylistLoadRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 592 · prototype

```
void Electra::FActiveHLSPlaylist::FTimelineMediaAsset::AddNewMediaPlaylistLoadRequests(const TArray<TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe>> & InNewPlaylistLoadRequests)
```

[Разбор связанной реализации](symbols-0446.md#sym-445900)

<a id="sym-446067"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::UpdateActiveMediaPlaylists

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 593 · prototype

```
void Electra::FActiveHLSPlaylist::FTimelineMediaAsset::UpdateActiveMediaPlaylists(const TArray<TSharedPtr<FMediaPlaylistAndStateHLS,ESPMode::ThreadSafe>> & InActiveMediaPlaylist,const FTimeValue & InNow)
```

[Разбор связанной реализации](symbols-0446.md#sym-445901)

<a id="sym-446068"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetExistingMediaPlaylistFromLoadRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 595 · prototype

```
TSharedPtr<FMediaPlaylistAndStateHLS,ESPMode::ThreadSafe> Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetExistingMediaPlaylistFromLoadRequest(TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe> InPlaylistLoadRequest)
```

[Разбор связанной реализации](symbols-0446.md#sym-445902)

<a id="sym-446069"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetPlaybackRangeFromURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 596 · prototype

```
FTimeRange Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetPlaybackRangeFromURL(EPlaybackRangeType InRangeType) const
```

[Разбор связанной реализации](symbols-0446.md#sym-445898)

<a id="sym-446070"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::CalculatePlaylistTimeOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 597 · prototype

```
FTimeValue Electra::FActiveHLSPlaylist::FTimelineMediaAsset::CalculatePlaylistTimeOffset(const TSharedPtr<FMediaPlaylistHLS,ESPMode::ThreadSafe> & InPlaylist)
```

[Разбор связанной реализации](symbols-0446.md#sym-445894)

<a id="sym-446071"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::CalculateStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 598 · prototype

```
FTimeValue Electra::FActiveHLSPlaylist::FTimelineMediaAsset::CalculateStartTime(const TSharedPtr<FMediaPlaylistHLS,ESPMode::ThreadSafe> & InPlaylist)
```

[Разбор связанной реализации](symbols-0446.md#sym-445895)

<a id="sym-446072"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetDesiredLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 599 · prototype

```
FTimeValue Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetDesiredLiveLatency() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445892)

<a id="sym-446073"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetSeekableTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 600 · prototype

```
FTimeRange Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetSeekableTimeRange() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445891)

<a id="sym-446074"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::CalculateCurrentLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 601 · prototype

```
FTimeValue Electra::FActiveHLSPlaylist::FTimelineMediaAsset::CalculateCurrentLiveLatency(const FTimeValue & InCurrentPlaybackPosition,const FTimeValue & InEncoderLatency)
```

[Разбор связанной реализации](symbols-0446.md#sym-445893)

<a id="sym-446075"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::UpdateTimelineFromMediaSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 602 · prototype

```
void Electra::FActiveHLSPlaylist::FTimelineMediaAsset::UpdateTimelineFromMediaSegment(TSharedPtrTS<FStreamSegmentRequestCommon> InSegment)
```

[Разбор связанной реализации](symbols-0446.md#sym-445910)

<a id="sym-446076"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::ResetInternalTimeline

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 603 · prototype

```
void Electra::FActiveHLSPlaylist::FTimelineMediaAsset::ResetInternalTimeline()
```

[Разбор связанной реализации](symbols-0446.md#sym-445911)

<a id="sym-446077"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::TransformIntoReplayEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 604 · prototype

```
void Electra::FActiveHLSPlaylist::FTimelineMediaAsset::TransformIntoReplayEvent()
```

[Разбор связанной реализации](symbols-0446.md#sym-445912)

<a id="sym-446078"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::PrepareReplayEventForLooping

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 605 · prototype

```
void Electra::FActiveHLSPlaylist::FTimelineMediaAsset::PrepareReplayEventForLooping(int32 InNumLoopsToAdd)
```

[Разбор связанной реализации](symbols-0446.md#sym-445913)

<a id="sym-446079"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetCurrentPathway

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 607 · function

```
TSharedPtrTS<FMultiVariantPlaylistHLS::FPathwayStreamInfs> Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetCurrentPathway() const
```

AST · строки 607–610

```
609 Возвращает CurrentPathway
```

<a id="sym-446080"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::SetCurrentPathway

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 611 · function

```
void Electra::FActiveHLSPlaylist::FTimelineMediaAsset::SetCurrentPathway(const TSharedPtrTS<FMultiVariantPlaylistHLS::FPathwayStreamInfs> & InNewPathway)
```

Выполняет присваивание CurrentPathway из InNewPathway. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 611–614

```
613 Записывает в CurrentPathway значение InNewPathway
```

<a id="sym-446081"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::FindSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 638 · prototype

```
ESegSearchResult Electra::FActiveHLSPlaylist::FTimelineMediaAsset::FindSegment(TSharedPtrTS<FStreamSegmentRequestCommon> & OutSegment,FTimeValue & OutTryLater,IPlayerSessionServices * InPlayerSessionServices,const TSharedPtr<FMediaPlaylistAndStateHLS,ESPMode::ThreadSafe> & InPlaylist,const FSegSearchParam & InParam)
```

[Разбор связанной реализации](symbols-0446.md#sym-445906)

<a id="sym-446082"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetLastError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 640 · function

```
FErrorDetail Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetLastError() const
```

AST · строки 640–641

```
641 Возвращает LastError
```

<a id="sym-446083"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetInternalTrackMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 643 · prototype

```
const FMultiVariantPlaylistHLS::FInternalTrackMetadata * Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetInternalTrackMetadata(const FString & InForID) const
```

[Разбор связанной реализации](symbols-0446.md#sym-445907)

<a id="sym-446084"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetAdaptationSet

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 644 · prototype

```
TSharedPtrTS<FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet> Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetAdaptationSet(const FString & InForID) const
```

[Разбор связанной реализации](symbols-0446.md#sym-445908)

<a id="sym-446085"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetInitialMediaPlaylistHadEndOfList

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 649 · function

```
bool Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetInitialMediaPlaylistHadEndOfList() const
```

AST · строки 649–650

```
650 Возвращает bInitialHasEndList
```

<a id="sym-446086"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::FInternalMediaTimeline::ResyncNeeded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 682 · function

```
void Electra::FActiveHLSPlaylist::FTimelineMediaAsset::FInternalMediaTimeline::ResyncNeeded()
```

AST · строки 682–690

```
684 Записывает в bNeedResync значение true
685 Записывает в bLockInitial значение true
686 Вызывает InitialMediaSegmentBaseTime.SetToInvalid()
687 Вызывает InitialAvailableDurationUntilEnd.SetToInvalid()
688 Вызывает InitialTimeWhenLoaded.SetToInvalid()
689 Вызывает InitialOffsetFromNow.SetToInvalid()
```

<a id="sym-446087"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::FReplayEvent::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 724 · function

```
void Electra::FActiveHLSPlaylist::FTimelineMediaAsset::FReplayEvent::Reset()
```

AST · строки 724–731

```
726 Вызывает BaseStartTime.SetToInvalid()
727 Вызывает OriginalBaseTimeOffset.SetToInvalid()
728 Вызывает SuggestedPresentationDelay.SetToInvalid()
729 Записывает в bIsReplay значение false
730 Записывает в bIsStaticEvent значение false
```

<a id="sym-446088"></a>

## Electra::FPlaylistHandlerHLS::FPlaylistHandlerHLS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 25 · prototype

```
Electra::FPlaylistHandlerHLS::FPlaylistHandlerHLS(IPlayerSessionServices * InPlayerSessionServices)
```

[Разбор связанной реализации](symbols-0447.md#sym-446128)

<a id="sym-446089"></a>

## Electra::FPlaylistHandlerHLS::~FPlaylistHandlerHLS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 26 · prototype

```
Electra::FPlaylistHandlerHLS::~FPlaylistHandlerHLS()
```

[Разбор связанной реализации](symbols-0447.md#sym-446129)

<a id="sym-446090"></a>

## Electra::FPlaylistHandlerHLS::GetMediaFormatType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 28 · function

```
EMediaFormatType Electra::FPlaylistHandlerHLS::GetMediaFormatType() const
```

AST · строки 28–29

```
29 Возвращает EMediaFormatType::HLS
```

<a id="sym-446091"></a>

## Electra::FPlaylistHandlerHLS::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 30 · prototype

```
void Electra::FPlaylistHandlerHLS::Close()
```

[Разбор связанной реализации](symbols-0447.md#sym-446130)

<a id="sym-446092"></a>

## Electra::FPlaylistHandlerHLS::HandleOnce

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 31 · prototype

```
void Electra::FPlaylistHandlerHLS::HandleOnce()
```

[Разбор связанной реализации](symbols-0447.md#sym-446132)

<a id="sym-446093"></a>

## Electra::FPlaylistHandlerHLS::GetPlaylistType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 32 · function

```
const FString & Electra::FPlaylistHandlerHLS::GetPlaylistType() const
```

Границы Ctags · строки 32–36

```
34 Объявляет — static const FString PlaylistType(TEXT("hls"));
35 Возвращает PlaylistType
```

<a id="sym-446094"></a>

## Electra::FPlaylistHandlerHLS::LoadAndParse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 37 · prototype

```
void Electra::FPlaylistHandlerHLS::LoadAndParse(const FString & InURL,const Playlist::FReplayEventParams & InReplayEventParams)
```

[Разбор связанной реализации](symbols-0447.md#sym-446137)

<a id="sym-446095"></a>

## Electra::FPlaylistHandlerHLS::GetURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 38 · prototype

```
FString Electra::FPlaylistHandlerHLS::GetURL() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446142)

<a id="sym-446096"></a>

## Electra::FPlaylistHandlerHLS::GetManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 39 · prototype

```
TSharedPtrTS<IManifest> Electra::FPlaylistHandlerHLS::GetManifest()
```

[Разбор связанной реализации](symbols-0447.md#sym-446143)

<a id="sym-446097"></a>

## Electra::FPlaylistHandlerHLS::ELECTRA_CLASS_DEFAULT_ERROR_METHODS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 42 · prototype

```
Electra::FPlaylistHandlerHLS::ELECTRA_CLASS_DEFAULT_ERROR_METHODS(PlayerSessionServices,HLSPlaylistHandler)
```

[Одноимённые определения макроса](macros.md#macro-501)

<a id="sym-446098"></a>

## Electra::FPlaylistHandlerHLS::VariableSubstitutionPattern

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 44 · function

```
const FRegexPattern Electra::FPlaylistHandlerHLS::VariableSubstitutionPattern()
```

AST · строки 44–48

```
46 Объявляет — static const FRegexPattern vsp(TEXT("(\\{\\$.+?\\})"));
47 Возвращает vsp
```

<a id="sym-446099"></a>

## Electra::FPlaylistHandlerHLS::ValidateNumbersOnly

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 50 · function

```
bool Electra::FPlaylistHandlerHLS::ValidateNumbersOnly(const FString & In)
```

AST · строки 50–60

```
52 Цикл — for(StringHelpers::FStringIterator It(In); It; ++It)
54   Если (!(*It >= TCHAR('0') && *It <= TCHAR('9')))
56     Возвращает false
59 Возвращает true
```

<a id="sym-446100"></a>

## Electra::FPlaylistHandlerHLS::ValidatePositiveFloatOnly

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 61 · function

```
bool Electra::FPlaylistHandlerHLS::ValidatePositiveFloatOnly(const FString & In)
```

AST · строки 61–71

```
63 Цикл — for(StringHelpers::FStringIterator It(In); It; ++It)
65   Если (!((*It >= TCHAR('0') && *It <= TCHAR('9')) || *It == TCHAR('.')))
67     Возвращает false
70 Возвращает true
```

<a id="sym-446101"></a>

## Electra::FPlaylistHandlerHLS::LoadMainPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 73 · prototype

```
void Electra::FPlaylistHandlerHLS::LoadMainPlaylist(const FString & InUrl)
```

[Разбор связанной реализации](symbols-0447.md#sym-446138)

<a id="sym-446102"></a>

## Electra::FPlaylistHandlerHLS::CreateMediaPlaylistLoadRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 74 · prototype

```
TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe> Electra::FPlaylistHandlerHLS::CreateMediaPlaylistLoadRequest(const TSharedPtr<FMediaPlaylistAndStateHLS,ESPMode::ThreadSafe> & InPlaylist)
```

[Разбор связанной реализации](symbols-0447.md#sym-446139)

<a id="sym-446103"></a>

## Electra::FPlaylistHandlerHLS::RepeatPlaylistLoad

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 75 · prototype

```
void Electra::FPlaylistHandlerHLS::RepeatPlaylistLoad(TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe> InRequestToRepeat,const FTimeValue & InAtUTC)
```

[Разбор связанной реализации](symbols-0447.md#sym-446140)

<a id="sym-446104"></a>

## Electra::FPlaylistHandlerHLS::RetryInitialPlaylistWith

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 76 · prototype

```
void Electra::FPlaylistHandlerHLS::RetryInitialPlaylistWith(TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe> InRequestToRepeat,bool bIsPrimary)
```

[Разбор связанной реализации](symbols-0447.md#sym-446141)

<a id="sym-446105"></a>

## Electra::FPlaylistHandlerHLS::SetupActivePlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 77 · prototype

```
void Electra::FPlaylistHandlerHLS::SetupActivePlaylist()
```

[Разбор связанной реализации](symbols-0447.md#sym-446131)

<a id="sym-446106"></a>

## Electra::FPlaylistHandlerHLS::PerformContentSteeringCloning

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 78 · prototype

```
void Electra::FPlaylistHandlerHLS::PerformContentSteeringCloning(bool bIsPreStartFetch)
```

[Разбор связанной реализации](symbols-0447.md#sym-446135)

<a id="sym-446107"></a>

## Electra::FPlaylistHandlerHLS::GetTimeoutValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 80 · prototype

```
FTimeValue Electra::FPlaylistHandlerHLS::GetTimeoutValue(const FName & InOptionName,int32 InDefaultValueMillisec)
```

[Разбор связанной реализации](symbols-0447.md#sym-446144)

<a id="sym-446108"></a>

## Electra::FPlaylistHandlerHLS::HandleMainPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 81 · prototype

```
TSharedPtr<FPlaylistParserHLS,ESPMode::ThreadSafe> Electra::FPlaylistHandlerHLS::HandleMainPlaylist(const FTimeValue & Now,TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe> InRequest)
```

[Разбор связанной реализации](symbols-0447.md#sym-446145)

<a id="sym-446109"></a>

## Electra::FPlaylistHandlerHLS::HandleVariantPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 82 · prototype

```
TSharedPtr<FPlaylistParserHLS,ESPMode::ThreadSafe> Electra::FPlaylistHandlerHLS::HandleVariantPlaylist(const FTimeValue & Now,TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe> InRequest)
```

[Разбор связанной реализации](symbols-0447.md#sym-446146)

<a id="sym-446110"></a>

## Electra::FPlaylistHandlerHLS::ParseStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 84 · prototype

```
bool Electra::FPlaylistHandlerHLS::ParseStartTime(FStartTimeHLS & InOutStartTime,const TUniquePtr<FPlaylistParserHLS::FElement> & InElement)
```

[Разбор связанной реализации](symbols-0447.md#sym-446154)

<a id="sym-446111"></a>

## Electra::FPlaylistHandlerHLS::ParseServerControl

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 85 · prototype

```
bool Electra::FPlaylistHandlerHLS::ParseServerControl(FServerControlHLS & InOutServerControl,const TUniquePtr<FPlaylistParserHLS::FElement> & InElement)
```

[Разбор связанной реализации](symbols-0447.md#sym-446155)

<a id="sym-446112"></a>

## Electra::FPlaylistHandlerHLS::PrepareSubstitutionVariables

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 86 · prototype

```
bool Electra::FPlaylistHandlerHLS::PrepareSubstitutionVariables(TArray<FPlaylistParserHLS::FVariableSubstitution> & OutVariableSubstitutions,TSharedPtr<FPlaylistParserHLS,ESPMode::ThreadSafe> InPlaylist,const TArray<FPlaylistParserHLS::FVariableSubstitution> & InParentSubstitutions)
```

[Разбор связанной реализации](symbols-0447.md#sym-446151)

<a id="sym-446113"></a>

## Electra::FPlaylistHandlerHLS::BuildPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 87 · prototype

```
bool Electra::FPlaylistHandlerHLS::BuildPlaylist(TSharedPtr<FPlaylistParserHLS,ESPMode::ThreadSafe> InPlaylist,bool bIsMainPlaylist)
```

[Разбор связанной реализации](symbols-0447.md#sym-446150)

<a id="sym-446114"></a>

## Electra::FPlaylistHandlerHLS::BuildMultiVariantPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 88 · prototype

```
bool Electra::FPlaylistHandlerHLS::BuildMultiVariantPlaylist(TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> & OutMultiVariantPlaylist,TSharedPtr<FPlaylistParserHLS,ESPMode::ThreadSafe> InPlaylist)
```

[Разбор связанной реализации](symbols-0447.md#sym-446159)

<a id="sym-446115"></a>

## Electra::FPlaylistHandlerHLS::BuildMediaPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 89 · prototype

```
bool Electra::FPlaylistHandlerHLS::BuildMediaPlaylist(TSharedPtr<FMediaPlaylistHLS,ESPMode::ThreadSafe> & OutMediaPlaylist,TSharedPtr<FPlaylistParserHLS,ESPMode::ThreadSafe> InPlaylist,TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InMultiVariantPlaylist)
```

[Разбор связанной реализации](symbols-0447.md#sym-446156)

<a id="sym-446116"></a>

## Electra::FPlaylistHandlerHLS::GroupVariantStreamsByPathways

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 90 · prototype

```
void Electra::FPlaylistHandlerHLS::GroupVariantStreamsByPathways(TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InMultiVariantPlaylist)
```

[Разбор связанной реализации](symbols-0447.md#sym-446161)

<a id="sym-446117"></a>

## Electra::FPlaylistHandlerHLS::AssignInternalVariantStreamIDs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 91 · prototype

```
void Electra::FPlaylistHandlerHLS::AssignInternalVariantStreamIDs(TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InMultiVariantPlaylist)
```

[Разбор связанной реализации](symbols-0447.md#sym-446163)

<a id="sym-446118"></a>

## Electra::FPlaylistHandlerHLS::GroupVariantStreamsByVideoProperties

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 92 · prototype

```
void Electra::FPlaylistHandlerHLS::GroupVariantStreamsByVideoProperties(TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InMultiVariantPlaylist)
```

[Разбор связанной реализации](symbols-0447.md#sym-446164)

<a id="sym-446119"></a>

## Electra::FPlaylistHandlerHLS::GroupAudioOnlyVariantStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 93 · prototype

```
void Electra::FPlaylistHandlerHLS::GroupAudioOnlyVariantStreams(TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InMultiVariantPlaylist)
```

[Разбор связанной реализации](symbols-0447.md#sym-446168)

<a id="sym-446120"></a>

## Electra::FPlaylistHandlerHLS::FillInMissingInformation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 104 · prototype

```
void Electra::FPlaylistHandlerHLS::FillInMissingInformation(TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InMultiVariantPlaylist,EFillInOptions InFillInOpts)
```

[Разбор связанной реализации](symbols-0447.md#sym-446171)

<a id="sym-446121"></a>

## Electra::FPlaylistHandlerHLS::CheckForScore

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 105 · prototype

```
void Electra::FPlaylistHandlerHLS::CheckForScore(TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InMultiVariantPlaylist)
```

[Разбор связанной реализации](symbols-0447.md#sym-446179)

<a id="sym-446122"></a>

## Electra::FPlaylistHandlerHLS::CheckForFallbackStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 106 · prototype

```
void Electra::FPlaylistHandlerHLS::CheckForFallbackStreams(TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InMultiVariantPlaylist)
```

[Разбор связанной реализации](symbols-0447.md#sym-446180)

<a id="sym-446123"></a>

## Electra::FPlaylistHandlerHLS::CheckForMissingCodecs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 107 · prototype

```
void Electra::FPlaylistHandlerHLS::CheckForMissingCodecs(TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InMultiVariantPlaylist)
```

[Разбор связанной реализации](symbols-0447.md#sym-446175)

<a id="sym-446124"></a>

## Electra::FPlaylistHandlerHLS::CheckForMissingResolution

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 108 · prototype

```
void Electra::FPlaylistHandlerHLS::CheckForMissingResolution(TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InMultiVariantPlaylist)
```

[Разбор связанной реализации](symbols-0447.md#sym-446176)

<a id="sym-446125"></a>

## Electra::FPlaylistHandlerHLS::AssignResolutionAndFrameRateToCodecs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 109 · prototype

```
void Electra::FPlaylistHandlerHLS::AssignResolutionAndFrameRateToCodecs(TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InMultiVariantPlaylist)
```

[Разбор связанной реализации](symbols-0447.md#sym-446172)

<a id="sym-446126"></a>

## Electra::FPlaylistHandlerHLS::AssignCodecsToRenditions

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 110 · prototype

```
void Electra::FPlaylistHandlerHLS::AssignCodecsToRenditions(TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InMultiVariantPlaylist)
```

[Разбор связанной реализации](symbols-0447.md#sym-446173)

<a id="sym-446127"></a>

## Electra::IPlaylistHandlerHLS::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 139 · function

```
TSharedPtrTS<IPlaylistReader> Electra::IPlaylistHandlerHLS::Create(IPlayerSessionServices * PlayerSessionServices)
```

AST · строки 139–142

```
141 Возвращает MakeShared<FPlaylistHandlerHLS, ESPMode::ThreadSafe>(PlayerSessionServices)
```

<a id="sym-446128"></a>

## Electra::FPlaylistHandlerHLS::FPlaylistHandlerHLS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 145 · function

```
Electra::FPlaylistHandlerHLS::FPlaylistHandlerHLS(IPlayerSessionServices * InPlayerSessionServices)
```

AST · строки 145–149

```
147 Вызывает check(InPlayerSessionServices)
148 Записывает в PlayerSessionServices значение InPlayerSessionServices
```

<a id="sym-446129"></a>

## Electra::FPlaylistHandlerHLS::~FPlaylistHandlerHLS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 151 · function

```
Electra::FPlaylistHandlerHLS::~FPlaylistHandlerHLS()
```

AST · строки 151–153

```
152 Пустое тело функции.
```

<a id="sym-446130"></a>

## Electra::FPlaylistHandlerHLS::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 156 · function

```
void Electra::FPlaylistHandlerHLS::Close()
```

AST · строки 156–169

```
158 Цикл — for(int32 i=0; i<PendingLoadRequests.Num(); ++i)
160   Вызывает PendingLoadRequests[i]->ResourceRequest.Reset()
161   Вызывает PendingLoadRequests[i].Reset()
163 Цикл — for(int32 i=0; i<RunningLoadRequests.Num(); ++i)
165   Вызывает RunningLoadRequests[i]->ResourceRequest->Cancel()
166   Вызывает RunningLoadRequests[i]->ResourceRequest.Reset()
167   Вызывает RunningLoadRequests[i].Reset()
```

<a id="sym-446131"></a>

## Electra::FPlaylistHandlerHLS::SetupActivePlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 171 · function

```
void Electra::FPlaylistHandlerHLS::SetupActivePlaylist()
```

AST · строки 171–190

```
173 Объявляет — TArray<TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe>> PlaylistLoadRequests;
174 Записывает в ActivePlaylist значение MakeShared<FActiveHLSPlaylist, ESPMode::ThreadSafe>()
175 Записывает в LastError значение ActivePlaylist->Create(PlaylistLoadRequests, PlayerSessionServices, MultiVariantPlaylist)
176 Если (LastError.IsOK())
178   Цикл — for(int32 nr=0; nr<PlaylistLoadRequests.Num(); ++nr)
180     Записывает в PlaylistLoadRequests[nr]->LoadType значение FLoadRequestHLSPlaylist::ELoadType::InitialVariant
181     Вызывает PendingLoadRequests.Emplace(MoveTemp(PlaylistLoadRequests[nr]))
182     Операция — ++NumPendingInitialVariantRequest
185 Иначе
187   Вызывает PostError(LastError)
188   Вызывает ActivePlaylist.Reset()
```

<a id="sym-446132"></a>

## Electra::FPlaylistHandlerHLS::HandleOnce

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 192 · function

```
void Electra::FPlaylistHandlerHLS::HandleOnce()
```

AST · строки 192–579

```
194 Объявляет — FTimeValue Now = PlayerSessionServices->GetSynchronizedUTCTime()->GetTime();
195 Объявляет — bool bIsPreStartSteering = false;
198 Если (ActivePlaylist.IsValid())
200   Объявляет — TArray<TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe>> NewPlaylistLoadRequests;
201   Вызывает ActivePlaylist->GetNewMediaPlaylistLoadRequests(NewPlaylistLoadRequests)
202   Цикл — for(int32 nr=0; nr<NewPlaylistLoadRequests.Num(); ++nr)
204     Вызывает PendingLoadRequests.Emplace(MoveTemp(NewPlaylistLoadRequests[nr]))
208   Объявляет — TArray<TSharedPtr<FMediaPlaylistAndStateHLS, ESPMode::ThreadSafe>> ActiveMediaPlaylist;
209   Вызывает ActivePlaylist->GetActiveMediaPlaylists(ActiveMediaPlaylist, Now)
210   Цикл — for(int32 i=0; i<ActiveMediaPlaylist.Num(); ++i)
214     Если (ActiveMediaPlaylist[i]->LiveUpdateState == FMediaPlaylistAndStateHLS::ELiveUpdateState::ReachedEnd)
217       Записывает в ActiveMediaPlaylist[i]->LiveUpdateState значение FMediaPlaylistAndStateHLS::ELiveUpdateState::Stopped
219       Объявляет — TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe> lr = CreateMediaPlaylistLoadRequest(ActiveMediaPlaylist[i]);
220       Записывает в lr->UpdateRequestFor значение ActiveMediaPlaylist[i]
221       Записывает в lr->bIsPrimaryPlaylist значение ActiveMediaPlaylist[i]->bIsPrimaryPlaylist
222       Вызывает NewlyFailedPlaylistRequests.Emplace(MoveTemp(lr))
223       Переходит к следующей итерации — continue;
227     Если (!ActiveMediaPlaylist[i]->TimeAtWhichToReload.IsValid() || ActiveMediaPlaylist[i]->TimeAtWhichToReload > Now)
229       Переходит к следующей итерации — continue;
233     Вызывает ActiveMediaPlaylist[i]->TimeAtWhichToReload.SetToPositiveInfinity()
234     Объявляет — TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe> lr = CreateMediaPlaylistLoadRequest(ActiveMediaPlaylist[i]);
235     Записывает в lr->UpdateRequestFor значение ActiveMediaPlaylist[i]
236     Записывает в lr->bIsPrimaryPlaylist значение ActiveMediaPlaylist[i]->bIsPrimaryPlaylist
237     Вызывает PendingLoadRequests.Emplace(MoveTemp(lr))
242 Цикл — for(int32 i=0; i<PendingLoadRequests.Num(); ++i)
244   Если (!PendingLoadRequests[i]->ExecuteAtUTC.IsValid() || PendingLoadRequests[i]->ExecuteAtUTC <= Now)
246     Операция — IElectraHttpManager::FParams& Params(PendingLoadRequests[i]->ResourceRequest->GetRequest()->Parameters)
247     Объявляет — FCMCDHandler::FRequestObjectInfo ri;
248     Объявляет — FString RequestedURL(Params.URL);
249     Объявляет — FString PathwayID(PendingLoadRequests[i]->PlaylistInfo.PathwayID);
250     Выбор ветви — switch(PendingLoadRequests[i]->LoadType)
252       Ветка FLoadRequestHLSPlaylist::ELoadType::Main
254         Вызывает PlayerSessionServices->GetCMCDHandler()->SetupRequestObject(FCMCDHandler::ERequestType::FirstPlaylist, FCMCDHandler::EObjectType::ManifestOrPlaylist, Params.URL, Params.RequestHeaders, PathwayID, ri)
255         Выходит из ближайшего цикла или switch — break;
257       Ветка FLoadRequestHLSPlaylist::ELoadType::InitialVariant
259         Вызывает PlayerSessionServices->GetCMCDHandler()->SetupRequestObject(FCMCDHandler::ERequestType::Playlist, FCMCDHandler::EObjectType::ManifestOrPlaylist, Params.URL, Params.RequestHeaders, PathwayID, ri)
260         Выходит из ближайшего цикла или switch — break;
262       Ветка FLoadRequestHLSPlaylist::ELoadType::Variant
264         Вызывает PlayerSessionServices->GetCMCDHandler()->SetupRequestObject(FCMCDHandler::ERequestType::PlaylistUpdate, FCMCDHandler::EObjectType::ManifestOrPlaylist, Params.URL, Params.RequestHeaders, PathwayID, ri)
265         Выходит из ближайшего цикла или switch — break;
267       Ветка FLoadRequestHLSPlaylist::ELoadType::Steering
269         Вызывает PlayerSessionServices->GetCMCDHandler()->SetupRequestObject(FCMCDHandler::ERequestType::Steering, FCMCDHandler::EObjectType::Other, Params.URL, Params.RequestHeaders, PathwayID, ri)
270         Выходит из ближайшего цикла или switch — break;
273     Записывает в PendingLoadRequests[i]->bAddedCMCDParameters значение !RequestedURL.Equals(Params.URL)
274     Вызывает PendingLoadRequests[i]->ResourceRequest->StartGet(PlayerSessionServices)
275     Вызывает RunningLoadRequests.Add(PendingLoadRequests[i])
276     Вызывает PendingLoadRequests.RemoveAt(i)
277     Операция — --i
281 Объявляет — TArray<TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe>> FinishedLoadRequests;
282 Цикл — for(int32 i=0; i<RunningLoadRequests.Num(); ++i)
284   Если (RunningLoadRequests[i]->ResourceRequest->GetHasFinished())
286     Вызывает FinishedLoadRequests.Add(RunningLoadRequests[i])
287     Вызывает RunningLoadRequests.RemoveAt(i)
288     Операция — --i
293 Цикл — for(int32 i=0; i<FinishedLoadRequests.Num(); ++i)
295   Если (FinishedLoadRequests[i]->ResourceRequest->GetWasCanceled())
297     Переходит к следующей итерации — continue;
300   Если (FinishedLoadRequests[i]->bAddedCMCDParameters)
302     Если (FinishedLoadRequests[i]->ResourceRequest->GetRequest())
304       Операция — IElectraHttpManager::FParams& Params(FinishedLoadRequests[i]->ResourceRequest->GetRequest()->Parameters)
305       Записывает в Params.URL значение PlayerSessionServices->GetCMCDHandler()->RemoveParamsFromURL(Params.URL)
307     Записывает в const_cast<HTTP::FConnectionInfo*>(FinishedLoadRequests[i]->ResourceRequest->GetConnectionInfo())->EffectiveURL значение PlayerSessionServices->GetCMCDHandler()->RemoveParamsFromURL(FinishedLoadRequests[i]->ResourceRequest->GetConnectionInfo()->EffectiveURL)
310   Объявляет — auto MakeVariantMediaPlaylist = [&](const TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe>& FinishedReq, bool bGotUpdate) -> void { TSharedPtr<FMediaPlaylistAndStateHLS, ESPMode::ThreadSafe> MediaPlaylist = FinishedReq->UpdateRequestFor; if (!MediaPlaylist.IsValid()) { MediaPlaylist = MakeShared<FMediaPlaylistAndStateHLS, ESPMode::ThreadSafe>(); MediaPlaylist->URL = FinishedReq->ResourceRequest->GetURL(); MediaPlaylist->MultiVariantURLFragmentComponents = MultiVariantURLFragmentComponents; MediaPlaylist->ReplayEventParams = ReplayEventParams; MediaPlaylist->PlaylistState = FMediaPlaylistAndStateHLS::EPlaylistState::Invalid; MediaPlaylist->ResponseDateHeaderTime = FinishedReq->ResponseDateHeaderTime; MediaPlaylist->bIsPrimaryPlaylist = FinishedReq->bIsPrimaryPlaylist; MediaPlaylist->PlaylistInfo = FinishedReq->PlaylistInfo; } TSharedPtr<FPlaylistParserHLS, ESPMode::ThreadSafe> vp = HandleVariantPlaylist(Now, FinishedReq); if (vp.IsValid()) { TSharedPtr<FMediaPlaylistHLS, ESPMode::ThreadSafe> NewMediaPlaylist; if (BuildMediaPlaylist(NewMediaPlaylist, vp, MultiVariantPlaylist)) { MediaPlaylist->SetPlaylist(PlayerSessionServices, NewMediaPlaylist, Now); if (bGotUpdate) { PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistLoadedMessage::Create(LastError, FinishedReq->ResourceRequest->GetConnectionInfo(), Playlist::EListType::Variant, Playlist::ELoadType::Update, FinishedReq->Attempt)); } ActivePlaylist->UpdateWithMediaPlaylist(MediaPlaylist, FinishedReq->bIsPrimaryPlaylist, bGotUpdate); } } };
343   Объявляет — FTimeValue ResponseDateHeaderTime;
344   Если (const HTTP::FConnectionInfo* ci = FinishedLoadRequests[i]->ResourceRequest->GetConnectionInfo())
346     Перебор — for(auto &hdr : ci->ResponseHeaders)
348       Если (hdr.Header.Equals(TEXT("Date"), ESearchCase::IgnoreCase))
350         Если (RFC7231::ParseDateTime(ResponseDateHeaderTime, hdr.Value) && ResponseDateHeaderTime.IsValid())
352           Записывает в FinishedLoadRequests[i]->ResponseDateHeaderTime значение ResponseDateHeaderTime
354         Выходит из ближайшего цикла или switch — break;
359   Выбор ветви — switch(FinishedLoadRequests[i]->LoadType)
361     Ветка FLoadRequestHLSPlaylist::ELoadType::Main
364       Если (ResponseDateHeaderTime.IsValid())
366         Вызывает PlayerSessionServices->GetSynchronizedUTCTime()->SetTime(ResponseDateHeaderTime)
369       Объявляет — TSharedPtr<FPlaylistParserHLS, ESPMode::ThreadSafe> MainPlaylist = HandleMainPlaylist(Now, FinishedLoadRequests[i]);
370       Если (LastError.IsSet())
372         Вызывает PostError(LastError)
375       Иначе
375         Если (MainPlaylist.IsValid())
377           Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistLoadedMessage::Create(LastError, FinishedLoadRequests[i]->ResourceRequest->GetConnectionInfo(), Playlist::EListType::Main, Playlist::ELoadType::Initial, FinishedLoadRequests[i]->Attempt))
379           Если (BuildPlaylist(MainPlaylist, true))
383             Объявляет — FContentSteeringHandler::FInitialParams csp;
384             Если (MultiVariantPlaylist->ContentSteeringParams.bHaveContentSteering)
386               Записывает в csp.RootDocumentURL значение MultiVariantPlaylist->URL
387               Записывает в csp.FirstSteeringURL значение MultiVariantPlaylist->ContentSteeringParams.SteeringURI
388               Записывает в csp.InitialDefaultCDN значение MultiVariantPlaylist->ContentSteeringParams.PrimaryPathwayId
389               Записывает в csp.bQueryBeforeStart значение MultiVariantPlaylist->ContentSteeringParams.bQueryBeforeStart
390               Записывает в csp.CustomFirstCDNPrioritization значение MultiVariantPlaylist->ContentSteeringParams.CustomInitialSelectionPriority
392               Записывает в csp.bHasContentSteering значение !csp.FirstSteeringURL.IsEmpty()
398             Если (csp.InitialDefaultCDN.IsEmpty())
400               Записывает в csp.bAllowAnyPathwayNames значение true
401               Цикл — for(int32 pwIdx=0; pwIdx<MultiVariantPlaylist->PathwayStreamInfs.Num(); ++pwIdx)
403                 Если (pwIdx)
405                   Вызывает csp.InitialDefaultCDN.Append(TEXT(" "))
407                 Вызывает csp.InitialDefaultCDN.Append(MultiVariantPlaylist->PathwayStreamInfs[pwIdx]->PathwayID)
410             Объявляет — bool bNeedFirstSteering = PlayerSessionServices->GetContentSteeringHandler()->InitialSetup(FContentSteeringHandler::EStreamingProtocol::HLS, csp) && PlayerSessionServices->GetContentSteeringHandler()->NeedToObtainNewSteeringManifestNow();
412             Если (!bNeedFirstSteering)
414               Вызывает SetupActivePlaylist()
416             Иначе
420               Объявляет — FString CurrentPathway = MultiVariantPlaylist->PathwayStreamInfs.Num() ? MultiVariantPlaylist->PathwayStreamInfs[0]->PathwayID : FString(TEXT("."));
421               Объявляет — FString NewPathwayId;
422               Вызывает FActiveHLSPlaylist::DeterminePathwayToUse(PlayerSessionServices, NewPathwayId, CurrentPathway, MultiVariantPlaylist)
423               Вызывает PlayerSessionServices->GetContentSteeringHandler()->SetCurrentlyActivePathway(NewPathwayId)
424               Записывает в bIsPreStartSteering значение true
428       Выходит из ближайшего цикла или switch — break;
430     Ветка FLoadRequestHLSPlaylist::ELoadType::Steering
432       Если (MultiVariantPlaylist.IsValid())
435         Объявляет — HTTP::FConnectionInfo ci;
436         Если (const HTTP::FConnectionInfo* pci = FinishedLoadRequests[i]->ResourceRequest->GetConnectionInfo())
438           Записывает в ci значение *pci
440         Объявляет — FString SteeringJSON;
441         Объявляет — TSharedPtrTS<FWaitableBuffer> ResponseBuffer = FinishedLoadRequests[i]->ResourceRequest->GetResponseBuffer();
442         Если (ResponseBuffer.IsValid() && !StringHelpers::ArrayToString(SteeringJSON, MakeConstArrayView<const uint8>(ResponseBuffer->GetLinearReadData(), ResponseBuffer->GetLinearReadSize())))
444           Вызывает SteeringJSON.Empty()
446         Вызывает PlayerSessionServices->GetContentSteeringHandler()->UpdateWithSteeringServerResponse(SteeringJSON, ci.StatusInfo.HTTPStatus, ci.ResponseHeaders)
447         Вызывает PerformContentSteeringCloning(FinishedLoadRequests[i]->bIsPreStartSteering)
450         Если (FinishedLoadRequests[i]->bIsPreStartSteering)
452           Вызывает SetupActivePlaylist()
454         Иначе
454           Если (ActivePlaylist.IsValid())
456             Вызывает ActivePlaylist->CheckForPathwaySwitch()
459       Выходит из ближайшего цикла или switch — break;
461     Ветка FLoadRequestHLSPlaylist::ELoadType::InitialVariant
463       Операция — --NumPendingInitialVariantRequest
464       Вызывает MakeVariantMediaPlaylist(FinishedLoadRequests[i], false)
466       Если (NumPendingInitialVariantRequest == 0)
469         Объявляет — TSharedPtrTS<IAdaptiveStreamSelector> ABR = PlayerSessionServices->GetStreamSelector();
470         Вызывает check(ABR.IsValid())
471         Если (ABR.IsValid())
473           Перебор — for(auto& It : CurrentlyFailedPlaylistRequests)
475             Объявляет — IAdaptiveStreamSelector::FDenylistedStream ds;
476             Записывает в ds.AssetUniqueID значение It->PlaylistInfo.AssetID
477             Записывает в ds.AdaptationSetUniqueID значение It->PlaylistInfo.AdaptationSetID
478             Записывает в ds.RepresentationUniqueID значение It->PlaylistInfo.RepresentationID
479             Записывает в ds.CDN значение It->PlaylistInfo.PathwayID
480             Вызывает ABR->MarkStreamAsUnavailable(ds)
483         Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistLoadedMessage::Create(LastError, FinishedLoadRequests[i]->ResourceRequest->GetConnectionInfo(), Playlist::EListType::Variant, Playlist::ELoadType::Initial, FinishedLoadRequests[i]->Attempt))
485       Если (!LastError.IsOK())
487         Вызывает PostError(LastError)
489       Выходит из ближайшего цикла или switch — break;
491     Ветка FLoadRequestHLSPlaylist::ELoadType::Variant
493       Вызывает MakeVariantMediaPlaylist(FinishedLoadRequests[i], true)
494       Если (!LastError.IsOK())
496         Вызывает PostError(LastError)
499       Выходит из ближайшего цикла или switch — break;
501     Ветка default
503       Выходит из ближайшего цикла или switch — break;
510 Если (NewlyFailedPlaylistRequests.Num())
512   Цикл — for(int32 i=0; i<NewlyFailedPlaylistRequests.Num(); ++i)
514     Если (TSharedPtrTS<IAdaptiveStreamSelector> ABR = PlayerSessionServices->GetStreamSelector())
516       Объявляет — IAdaptiveStreamSelector::FDenylistedStream ds;
517       Записывает в ds.AssetUniqueID значение NewlyFailedPlaylistRequests[i]->PlaylistInfo.AssetID
518       Записывает в ds.AdaptationSetUniqueID значение NewlyFailedPlaylistRequests[i]->PlaylistInfo.AdaptationSetID
519       Записывает в ds.RepresentationUniqueID значение NewlyFailedPlaylistRequests[i]->PlaylistInfo.RepresentationID
520       Записывает в ds.CDN значение NewlyFailedPlaylistRequests[i]->PlaylistInfo.PathwayID
521       Вызывает ABR->MarkStreamAsUnavailable(ds)
523     Вызывает CurrentlyFailedPlaylistRequests.Emplace(MoveTemp(NewlyFailedPlaylistRequests[i]))
525   Вызывает NewlyFailedPlaylistRequests.Empty()
528 Цикл — for(int32 i=0; i<CurrentlyFailedPlaylistRequests.Num(); ++i)
530   Если (CurrentlyFailedPlaylistRequests[i]->ExecuteAtUTC.IsValid() && Now > CurrentlyFailedPlaylistRequests[i]->ExecuteAtUTC)
533     Объявляет — FFailedPlaylist* FailedBefore = RepeatedlyFailedPlaylistRequests.FindByPredicate([InFailed=CurrentlyFailedPlaylistRequests[i]](const FFailedPlaylist& InElem) { return InElem.Info.Equals(InFailed->PlaylistInfo); });
537     Объявляет — bool bDeadForGood = false;
538     Если (FailedBefore)
540       Операция — ++FailedBefore->NumFailures
541       Записывает в bDeadForGood значение FailedBefore->NumFailures >= 3
543     Иначе
545       Записывает в RepeatedlyFailedPlaylistRequests.Emplace_GetRef().Info значение CurrentlyFailedPlaylistRequests[i]->PlaylistInfo
547     Если (!bDeadForGood)
549       Если (TSharedPtrTS<IAdaptiveStreamSelector> ABR = PlayerSessionServices->GetStreamSelector())
551         Объявляет — IAdaptiveStreamSelector::FDenylistedStream ds;
552         Записывает в ds.AssetUniqueID значение CurrentlyFailedPlaylistRequests[i]->PlaylistInfo.AssetID
553         Записывает в ds.AdaptationSetUniqueID значение CurrentlyFailedPlaylistRequests[i]->PlaylistInfo.AdaptationSetID
554         Записывает в ds.RepresentationUniqueID значение CurrentlyFailedPlaylistRequests[i]->PlaylistInfo.RepresentationID
555         Записывает в ds.CDN значение CurrentlyFailedPlaylistRequests[i]->PlaylistInfo.PathwayID
556         Вызывает ABR->MarkStreamAsAvailable(ds)
559     Вызывает CurrentlyFailedPlaylistRequests.RemoveAt(i)
560     Операция — --i
565 Если (PlayerSessionServices->GetContentSteeringHandler()->NeedToObtainNewSteeringManifestNow())
567   Объявляет — FString SteeringURL = PlayerSessionServices->GetContentSteeringHandler()->GetFinalSteeringServerRequestURL(PlayerSessionServices->GetContentSteeringHandler()->GetBaseSteeringServerRequestURL());
568   Вызывает PlayerSessionServices->GetContentSteeringHandler()->SetSteeringServerRequestIsPending()
569   Объявляет — TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe> lr = MakeShared<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe>();
570   Записывает в lr->LoadType значение FLoadRequestHLSPlaylist::ELoadType::Steering
571   Записывает в lr->bIsPreStartSteering значение bIsPreStartSteering
572   Записывает в lr->ResourceRequest значение MakeShared<FHTTPResourceRequest, ESPMode::ThreadSafe>()
573   Вызывает lr->ResourceRequest->Verb(TEXT("GET")).URL(SteeringURL) .ConnectionTimeout(GetTimeoutValue(HLS::OptionKeyPlaylistLoadConnectTimeout, 5000)) .NoDataTimeout(GetTimeoutValue(HLS::OptionKeyPlaylistLoadNoDataTimeout, 2000))
577   Вызывает PendingLoadRequests.Emplace(MoveTemp(lr))
```

<a id="sym-446133"></a>

## Electra::FPlaylistHandlerHLS::HandleOnce::__anon340cffb80102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 311 · function

```
void Electra::FPlaylistHandlerHLS::HandleOnce::__anon340cffb80102(const TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe>& FinishedReq, bool bGotUpdate)
```

Лямбда AST · строки 311–339

```
310 Захват лямбды — [&]
312 Объявляет — TSharedPtr<FMediaPlaylistAndStateHLS, ESPMode::ThreadSafe> MediaPlaylist = FinishedReq->UpdateRequestFor;
313 Если (!MediaPlaylist.IsValid())
315   Записывает в MediaPlaylist значение MakeShared<FMediaPlaylistAndStateHLS, ESPMode::ThreadSafe>()
316   Записывает в MediaPlaylist->URL значение FinishedReq->ResourceRequest->GetURL()
317   Записывает в MediaPlaylist->MultiVariantURLFragmentComponents значение MultiVariantURLFragmentComponents
318   Записывает в MediaPlaylist->ReplayEventParams значение ReplayEventParams
319   Записывает в MediaPlaylist->PlaylistState значение FMediaPlaylistAndStateHLS::EPlaylistState::Invalid
320   Записывает в MediaPlaylist->ResponseDateHeaderTime значение FinishedReq->ResponseDateHeaderTime
321   Записывает в MediaPlaylist->bIsPrimaryPlaylist значение FinishedReq->bIsPrimaryPlaylist
322   Записывает в MediaPlaylist->PlaylistInfo значение FinishedReq->PlaylistInfo
325 Объявляет — TSharedPtr<FPlaylistParserHLS, ESPMode::ThreadSafe> vp = HandleVariantPlaylist(Now, FinishedReq);
326 Если (vp.IsValid())
328   Объявляет — TSharedPtr<FMediaPlaylistHLS, ESPMode::ThreadSafe> NewMediaPlaylist;
329   Если (BuildMediaPlaylist(NewMediaPlaylist, vp, MultiVariantPlaylist))
331     Вызывает MediaPlaylist->SetPlaylist(PlayerSessionServices, NewMediaPlaylist, Now)
332     Если (bGotUpdate)
334       Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistLoadedMessage::Create(LastError, FinishedReq->ResourceRequest->GetConnectionInfo(), Playlist::EListType::Variant, Playlist::ELoadType::Update, FinishedReq->Attempt))
336     Вызывает ActivePlaylist->UpdateWithMediaPlaylist(MediaPlaylist, FinishedReq->bIsPrimaryPlaylist, bGotUpdate)
```

<a id="sym-446134"></a>

## Electra::FPlaylistHandlerHLS::HandleOnce::__anon340cffb80202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 534 · function

```
Electra::FPlaylistHandlerHLS::HandleOnce::__anon340cffb80202(const FFailedPlaylist& InElem)
```

Лямбда AST · строки 534–536

```
533 Захват лямбды — [InFailed=CurrentlyFailedPlaylistRequests[i]]
535 Возвращает InElem.Info.Equals(InFailed->PlaylistInfo)
```

<a id="sym-446135"></a>

## Electra::FPlaylistHandlerHLS::PerformContentSteeringCloning

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 581 · function

```
void Electra::FPlaylistHandlerHLS::PerformContentSteeringCloning(bool bIsPreStartFetch)
```

AST · строки 581–743

```
584 Объявляет — TArray<FContentSteeringHandler::FPathwayCloneEntry> NewClones(PlayerSessionServices->GetContentSteeringHandler()->GetCurrentCloneEntries());
585 Если (NewClones.Num())
587   Объявляет — auto UpdateURL = [&](const FString& InURL, const FContentSteeringHandler::FPathwayCloneEntry& InCloneParam) -> FString { FURL_RFC3986 updatedURL; updatedURL.Parse(InURL); if (InCloneParam.Host.Len()) { updatedURL.SetHost(InCloneParam.Host); } updatedURL.AddOrUpdateQueryParams(InCloneParam.Params); FString NewURL = updatedURL.Get(); // Perform variable substitution on the new URL, just like it would be done // on a URL that was originally appeared in the playlist. // It does not state in the RFC that this should be done though. FRegexMatcher Matcher(VariableSubstitutionPattern(), NewURL); TArray<FString> Substitutions; while(Matcher.FindNext()) { Substitutions.Emplace(Matcher.GetCaptureGroup(1)); } for(auto& subs : Substitutions) { for(auto& rpl : MultiVariantPlaylist->VariableSubstitutions) { if (subs.Equals(rpl.Name)) { NewURL.ReplaceInline(*subs, *rpl.Value, ESearchCase::CaseSensitive); } } } return NewURL; };
620   Цикл — for(int32 cloneIdx=0; cloneIdx<NewClones.Num(); ++cloneIdx)
622     Цикл — for(int32 pwIdx=0; pwIdx<MultiVariantPlaylist->PathwayStreamInfs.Num(); ++pwIdx)
624       Объявляет — auto src = MultiVariantPlaylist->PathwayStreamInfs[pwIdx];
625       Если (src->PathwayID.Equals(NewClones[cloneIdx].BaseId))
627         Объявляет — TSharedPtrTS<FMultiVariantPlaylistHLS::FPathwayStreamInfs> cln = MakeSharedTS<FMultiVariantPlaylistHLS::FPathwayStreamInfs>();
628         Записывает в cln->PathwayID значение NewClones[cloneIdx].Id
629         Записывает в cln->StreamInfs значение src->StreamInfs
630         Записывает в cln->VideoVariantGroups значение src->VideoVariantGroups
631         Записывает в cln->AudioOnlyVariantGroups значение src->AudioOnlyVariantGroups
633         Объявляет — TArray<FString> GroupsToClone[4];
634         Объявляет — FString CloneSuffix(TEXT("@clone"));
636         Цикл — for(int32 nSInf=0; nSInf<cln->StreamInfs.Num(); ++nSInf)
638           Записывает в cln->StreamInfs[nSInf].PathwayId значение cln->PathwayID
639           Если (cln->StreamInfs[nSInf].VideoGroup.Len())
641             Вызывает GroupsToClone[0].AddUnique(cln->StreamInfs[nSInf].VideoGroup)
642             Вызывает cln->StreamInfs[nSInf].VideoGroup.Append(CloneSuffix)
644           Если (cln->StreamInfs[nSInf].AudioGroup.Len())
646             Вызывает GroupsToClone[1].AddUnique(cln->StreamInfs[nSInf].AudioGroup)
647             Вызывает cln->StreamInfs[nSInf].AudioGroup.Append(CloneSuffix)
649           Если (cln->StreamInfs[nSInf].SubtitleGroup.Len())
651             Вызывает GroupsToClone[2].AddUnique(cln->StreamInfs[nSInf].SubtitleGroup)
652             Вызывает cln->StreamInfs[nSInf].SubtitleGroup.Append(CloneSuffix)
654           Если (cln->StreamInfs[nSInf].ClosedCaptionGroup.Len())
656             Вызывает GroupsToClone[3].AddUnique(cln->StreamInfs[nSInf].ClosedCaptionGroup)
657             Вызывает cln->StreamInfs[nSInf].ClosedCaptionGroup.Append(CloneSuffix)
661         Если (NewClones[cloneIdx].Host.Len() || NewClones[cloneIdx].Params.Num())
663           Цикл — for(int32 nSInf=0; nSInf<cln->StreamInfs.Num(); ++nSInf)
665             Записывает в cln->StreamInfs[nSInf].URI значение UpdateURL(cln->StreamInfs[nSInf].URI, NewClones[cloneIdx])
669         Цикл — for(int32 nSInf=0; nSInf<cln->StreamInfs.Num(); ++nSInf)
671           Если (cln->StreamInfs[nSInf].StableVariantId.Len())
673             Перебор — for(auto& variantURI : NewClones[cloneIdx].PerVariantURIs)
675               Если (variantURI.Key.Equals(cln->StreamInfs[nSInf].StableVariantId))
677                 Записывает в cln->StreamInfs[nSInf].URI значение variantURI.Value
684         Цикл — for(int32 nCloneGrpIdx=0; nCloneGrpIdx<UE_ARRAY_COUNT(GroupsToClone); ++nCloneGrpIdx)
686           Перебор — for(auto& OrgGrpName : GroupsToClone[nCloneGrpIdx])
689             Цикл — for(int32 nOrgGrpIdx=0; nOrgGrpIdx<MultiVariantPlaylist->RenditionGroupsOfType[nCloneGrpIdx].Num(); ++nOrgGrpIdx)
691               Если (MultiVariantPlaylist->RenditionGroupsOfType[nCloneGrpIdx][nOrgGrpIdx].GroupID.Equals(OrgGrpName))
694                 Объявляет — FMultiVariantPlaylistHLS::FRenditionGroup ClonedGroup(MultiVariantPlaylist->RenditionGroupsOfType[nCloneGrpIdx][nOrgGrpIdx]);
695                 Вызывает ClonedGroup.GroupID.Append(CloneSuffix)
697                 Перебор — for(auto& ClonedRendition : ClonedGroup.Renditions)
699                   Если (ClonedRendition.URI.Len())
701                     Записывает в ClonedRendition.URI значение UpdateURL(ClonedRendition.URI, NewClones[cloneIdx])
704                   Если (ClonedRendition.StableRenditionId.Len())
706                     Перебор — for(auto& renditionURI : NewClones[cloneIdx].PerRenditionURIs)
708                       Если (renditionURI.Key.Equals(ClonedRendition.StableRenditionId))
710                         Записывает в ClonedRendition.URI значение renditionURI.Value
716                 Вызывает MultiVariantPlaylist->RenditionGroupsOfType[nCloneGrpIdx].Emplace(MoveTemp(ClonedGroup))
717                 Выходит из ближайшего цикла или switch — break;
727         Если (!bIsPreStartFetch && ActivePlaylist.IsValid())
729           Объявляет — FErrorDetail pwErr = ActivePlaylist->PreparePathway(cln, MultiVariantPlaylist);
730           Вызывает check(pwErr.IsOK())
730           Операция — (void)pwErr
734         Вызывает PlayerSessionServices->GetContentSteeringHandler()->CreatedClone(cln->PathwayID)
737         Вызывает MultiVariantPlaylist->PathwayStreamInfs.Emplace(MoveTemp(cln))
738         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-446136"></a>

## Electra::FPlaylistHandlerHLS::PerformContentSteeringCloning::__anon340cffb80302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 588 · function

```
FString Electra::FPlaylistHandlerHLS::PerformContentSteeringCloning::__anon340cffb80302(const FString& InURL, const FContentSteeringHandler::FPathwayCloneEntry& InCloneParam)
```

Лямбда AST · строки 588–618

```
587 Захват лямбды — [&]
589 Объявляет — FURL_RFC3986 updatedURL;
590 Вызывает updatedURL.Parse(InURL)
591 Если (InCloneParam.Host.Len())
593   Вызывает updatedURL.SetHost(InCloneParam.Host)
595 Вызывает updatedURL.AddOrUpdateQueryParams(InCloneParam.Params)
596 Объявляет — FString NewURL = updatedURL.Get();
601 Объявляет — FRegexMatcher Matcher(VariableSubstitutionPattern(), NewURL);
602 Объявляет — TArray<FString> Substitutions;
603 Цикл с условием — while(Matcher.FindNext())
605   Вызывает Substitutions.Emplace(Matcher.GetCaptureGroup(1))
607 Перебор — for(auto& subs : Substitutions)
609   Перебор — for(auto& rpl : MultiVariantPlaylist->VariableSubstitutions)
611     Если (subs.Equals(rpl.Name))
613       Вызывает NewURL.ReplaceInline(*subs, *rpl.Value, ESearchCase::CaseSensitive)
617 Возвращает NewURL
```

<a id="sym-446137"></a>

## Electra::FPlaylistHandlerHLS::LoadAndParse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 746 · function

```
void Electra::FPlaylistHandlerHLS::LoadAndParse(const FString & InURL,const Playlist::FReplayEventParams & InReplayEventParams)
```

AST · строки 746–754

```
748 Объявляет — FURL_RFC3986 UrlParser;
749 Вызывает UrlParser.Parse(InURL)
750 Записывает в MultiVariantPlaylistEffectiveURL значение UrlParser.Get(true, false)
751 Записывает в ReplayEventParams значение InReplayEventParams
752 Вызывает FURL_RFC3986::GetQueryParams(MultiVariantURLFragmentComponents, UrlParser.GetFragment(), false)
753 Вызывает LoadMainPlaylist(MultiVariantPlaylistEffectiveURL)
```

<a id="sym-446138"></a>

## Electra::FPlaylistHandlerHLS::LoadMainPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 756 · function

```
void Electra::FPlaylistHandlerHLS::LoadMainPlaylist(const FString & InUrl)
```

AST · строки 756–766

```
758 Объявляет — TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe> lr = MakeShared<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe>();
759 Записывает в lr->LoadType значение FLoadRequestHLSPlaylist::ELoadType::Main
760 Записывает в lr->ResourceRequest значение MakeShared<FHTTPResourceRequest, ESPMode::ThreadSafe>()
761 Вызывает lr->ResourceRequest->Verb(TEXT("GET")).URL(InUrl) .ConnectionTimeout(GetTimeoutValue(HLS::OptionKeyPlaylistLoadConnectTimeout, 5000)) .NoDataTimeout(GetTimeoutValue(HLS::OptionKeyPlaylistLoadNoDataTimeout, 2000)) .AllowStaticQuery(IAdaptiveStreamingPlayerResourceRequest::EPlaybackResourceType::Playlist)
765 Вызывает PendingLoadRequests.Emplace(MoveTemp(lr))
```

<a id="sym-446139"></a>

## Electra::FPlaylistHandlerHLS::CreateMediaPlaylistLoadRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 768 · function

```
TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe> Electra::FPlaylistHandlerHLS::CreateMediaPlaylistLoadRequest(const TSharedPtr<FMediaPlaylistAndStateHLS,ESPMode::ThreadSafe> & InPlaylist)
```

AST · строки 768–787

```
770 Объявляет — FString URL(InPlaylist->URL);
772 Если (auto mp = InPlaylist->GetPlaylist())
774   Записывает в URL значение mp->URL
777 Объявляет — TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe> lr = MakeShared<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe>();
778 Записывает в lr->LoadType значение FLoadRequestHLSPlaylist::ELoadType::Variant
779 Записывает в lr->bIsPrimaryPlaylist значение InPlaylist->bIsPrimaryPlaylist
780 Записывает в lr->PlaylistInfo значение InPlaylist->PlaylistInfo
781 Записывает в lr->ResourceRequest значение MakeShared<FHTTPResourceRequest, ESPMode::ThreadSafe>()
782 Вызывает lr->ResourceRequest->Verb(TEXT("GET")).URL(URL) .ConnectionTimeout(GetTimeoutValue(HLS::OptionKeyPlaylistLoadConnectTimeout, 5000)) .NoDataTimeout(GetTimeoutValue(HLS::OptionKeyPlaylistLoadNoDataTimeout, 2000)) .AllowStaticQuery(IAdaptiveStreamingPlayerResourceRequest::EPlaybackResourceType::Playlist)
786 Возвращает lr
```

<a id="sym-446140"></a>

## Electra::FPlaylistHandlerHLS::RepeatPlaylistLoad

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 789 · function

```
void Electra::FPlaylistHandlerHLS::RepeatPlaylistLoad(TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe> InRequestToRepeat,const FTimeValue & InAtUTC)
```

AST · строки 789–803

```
791 Объявляет — TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe> lr = MakeShared<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe>();
792 Записывает в lr->LoadType значение InRequestToRepeat->LoadType
793 Записывает в lr->bIsPrimaryPlaylist значение InRequestToRepeat->bIsPrimaryPlaylist
794 Записывает в lr->PlaylistInfo значение InRequestToRepeat->PlaylistInfo
795 Записывает в lr->ResourceRequest значение MakeShared<FHTTPResourceRequest, ESPMode::ThreadSafe>()
796 Вызывает lr->ResourceRequest->Verb(TEXT("GET")).URL(InRequestToRepeat->ResourceRequest->GetURL()) .ConnectionTimeout(InRequestToRepeat->ResourceRequest->GetConnectionTimeout()) .NoDataTimeout(InRequestToRepeat->ResourceRequest->GetNoDataTimeout()) .AllowStaticQuery(InRequestToRepeat->ResourceRequest->GetStaticQuery())
800 Записывает в lr->ExecuteAtUTC значение InAtUTC
801 Записывает в lr->Attempt значение InRequestToRepeat->Attempt + 1
802 Вызывает PendingLoadRequests.Emplace(MoveTemp(lr))
```

<a id="sym-446141"></a>

## Electra::FPlaylistHandlerHLS::RetryInitialPlaylistWith

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 805 · function

```
void Electra::FPlaylistHandlerHLS::RetryInitialPlaylistWith(TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe> InRequestToRepeat,bool bIsPrimary)
```

AST · строки 805–817

```
807 Объявляет — TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe> lr = MakeShared<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe>();
808 Записывает в lr->LoadType значение FLoadRequestHLSPlaylist::ELoadType::InitialVariant
809 Записывает в lr->bIsPrimaryPlaylist значение bIsPrimary
810 Записывает в lr->PlaylistInfo значение InRequestToRepeat->PlaylistInfo
811 Записывает в lr->ResourceRequest значение MakeShared<FHTTPResourceRequest, ESPMode::ThreadSafe>()
812 Вызывает lr->ResourceRequest->Verb(TEXT("GET")).URL(InRequestToRepeat->ResourceRequest->GetURL()) .ConnectionTimeout(InRequestToRepeat->ResourceRequest->GetConnectionTimeout()) .NoDataTimeout(InRequestToRepeat->ResourceRequest->GetNoDataTimeout()) .AllowStaticQuery(InRequestToRepeat->ResourceRequest->GetStaticQuery())
816 Вызывает PendingLoadRequests.Emplace(MoveTemp(lr))
```

<a id="sym-446142"></a>

## Electra::FPlaylistHandlerHLS::GetURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 820 · function

```
FString Electra::FPlaylistHandlerHLS::GetURL() const
```

AST · строки 820–823

```
822 Возвращает MultiVariantPlaylistEffectiveURL
```

<a id="sym-446143"></a>

## Electra::FPlaylistHandlerHLS::GetManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 825 · function

```
TSharedPtrTS<IManifest> Electra::FPlaylistHandlerHLS::GetManifest()
```

AST · строки 825–828

```
827 Возвращает ActivePlaylist
```

<a id="sym-446144"></a>

## Electra::FPlaylistHandlerHLS::GetTimeoutValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 831 · function

```
FTimeValue Electra::FPlaylistHandlerHLS::GetTimeoutValue(const FName & InOptionName,int32 InDefaultValueMillisec)
```

AST · строки 831–834

```
833 Возвращает PlayerSessionServices->GetOptionValue(InOptionName).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(InDefaultValueMillisec))
```

<a id="sym-446145"></a>

## Electra::FPlaylistHandlerHLS::HandleMainPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 836 · function

```
TSharedPtr<FPlaylistParserHLS,ESPMode::ThreadSafe> Electra::FPlaylistHandlerHLS::HandleMainPlaylist(const FTimeValue & Now,TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe> InRequest)
```

AST · строки 836–894

```
839 Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistDownloadMessage::Create(InRequest->ResourceRequest->GetConnectionInfo(), Playlist::EListType::Main, Playlist::ELoadType::Initial, InRequest->Attempt))
841 Объявляет — FString PlaylistURL = InRequest->ResourceRequest->GetURL();
843 Объявляет — int32 ErrorCode = InRequest->ResourceRequest->GetError();
844 Если (ErrorCode)
846   Объявляет — int32 RetryDelayMS = -1;
848   Если (ErrorCode < 100 && InRequest->Attempt < 3)
850     Записывает в RetryDelayMS значение 500 * (1 << InRequest->Attempt)
852   Иначе
852     Если (ErrorCode >= 502 && ErrorCode <= 504 && InRequest->Attempt < 2)
854       Записывает в RetryDelayMS значение 1000 * (1 << InRequest->Attempt)
856   Если (RetryDelayMS < 0)
858     Записывает в LastError значение PostError(FString::Printf(TEXT("Failed to download playlist \"%s\" (%s)"), *PlaylistURL, *InRequest->ResourceRequest->GetErrorString()), HLS::ERRCODE_MAIN_PLAYLIST_DOWNLOAD_FAILED)
859     Возвращает nullptr
861   Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("Failed to download playlist \"%s\" (%s), retrying..."), *PlaylistURL, *InRequest->ResourceRequest->GetErrorString()))
862   Вызывает RepeatPlaylistLoad(InRequest, Now + FTimeValue().SetFromMilliseconds(RetryDelayMS))
863   Возвращает nullptr
865 Объявляет — TSharedPtrTS<FWaitableBuffer> ResponseBuffer = InRequest->ResourceRequest->GetResponseBuffer();
866 Вызывает check(ResponseBuffer.IsValid())
867 Если (!ResponseBuffer.IsValid())
869   Записывает в LastError значение PostError(FString::Printf(TEXT("Failed to download playlist \"%s\""), *PlaylistURL), HLS::ERRCODE_MAIN_PLAYLIST_DOWNLOAD_FAILED)
870   Возвращает nullptr
872 Объявляет — FString M3U8;
873 Если (!StringHelpers::ArrayToString(M3U8, MakeConstArrayView<const uint8>(ResponseBuffer->GetLinearReadData(), ResponseBuffer->GetLinearReadSize())))
875   Записывает в LastError значение PostError(FString::Printf(TEXT("Failed to parse playlist \"%s\""), *PlaylistURL), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
876   Возвращает nullptr
880 Записывает в MultiVariantPlaylistEffectiveURL значение InRequest->ResourceRequest->GetConnectionInfo()->EffectiveURL
881 Объявляет — TArray<FElectraHTTPStreamHeader> Headers;
882 Перебор — for(auto &hdr : InRequest->ResourceRequest->GetConnectionInfo()->ResponseHeaders)
884   Вызывает Headers.Add(hdr)
887 Объявляет — TSharedPtr<FPlaylistParserHLS, ESPMode::ThreadSafe> MainPlaylist = MakeShared<FPlaylistParserHLS, ESPMode::ThreadSafe>();
888 Записывает в LastError значение MainPlaylist->Parse(M3U8, MultiVariantPlaylistEffectiveURL, Headers)
889 Если (LastError.IsError())
891   Вызывает MainPlaylist.Reset()
893 Возвращает MainPlaylist
```

<a id="sym-446146"></a>

## Electra::FPlaylistHandlerHLS::HandleVariantPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 896 · function

```
TSharedPtr<FPlaylistParserHLS,ESPMode::ThreadSafe> Electra::FPlaylistHandlerHLS::HandleVariantPlaylist(const FTimeValue & Now,TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe> InRequest)
```

AST · строки 896–1047

```
899 Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistDownloadMessage::Create(InRequest->ResourceRequest->GetConnectionInfo(), Playlist::EListType::Variant, InRequest->UpdateRequestFor.IsValid() ? Playlist::ELoadType::Update : Playlist::ELoadType::Initial, InRequest->Attempt))
901 Объявляет — FString PlaylistURL = InRequest->ResourceRequest->GetURL();
903 Объявляет — int32 ErrorCode = InRequest->ResourceRequest->GetError();
904 Если (ErrorCode)
907   Объявляет — TArray<TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe>> AllLoadRequests;
908   Если (ActivePlaylist.IsValid())
910     Вызывает ActivePlaylist->GetAllMediaPlaylistLoadRequests(AllLoadRequests, InRequest->PlaylistInfo.StreamType)
913   Вызывает AllLoadRequests.RemoveAll([&](const TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe>& InElement) { return InElement->PlaylistInfo.RepresentationID.Equals(InRequest->PlaylistInfo.RepresentationID) && InElement->PlaylistInfo.PathwayID.Equals(InRequest->PlaylistInfo.PathwayID); })
918   Вызывает AllLoadRequests.RemoveAll([&](const TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe>& InElement) { for(auto& It : CurrentlyFailedPlaylistRequests) { if (InElement->PlaylistInfo.RepresentationID.Equals(It->PlaylistInfo.RepresentationID) && InElement->PlaylistInfo.PathwayID.Equals(It->PlaylistInfo.PathwayID)) { return true; } } return false; })
930   Вызывает AllLoadRequests.Sort([](const TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe>& a, const TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe>& b) { return a->PlaylistInfo.RepresentationBandwidth > b->PlaylistInfo.RepresentationBandwidth; })
935   Объявляет — int32 Idx=-1;
936   Цикл — for(int32 i=0; i<AllLoadRequests.Num(); ++i)
938     Если (AllLoadRequests[i]->PlaylistInfo.RepresentationBandwidth < InRequest->PlaylistInfo.RepresentationBandwidth)
940       Записывает в Idx значение i
941       Выходит из ближайшего цикла или switch — break;
945   Цикл — for(int32 i=AllLoadRequests.Num()-1; Idx<0 && i>=0; --i)
947     Если (AllLoadRequests[i]->PlaylistInfo.RepresentationBandwidth > InRequest->PlaylistInfo.RepresentationBandwidth)
949       Записывает в Idx значение i
950       Выходит из ближайшего цикла или switch — break;
955   Если (InRequest->LoadType == FLoadRequestHLSPlaylist::ELoadType::InitialVariant && Idx >= 0)
958     Записывает в InRequest->ExecuteAtUTC значение Now + FTimeValue().SetFromSeconds(10.0)
960     Вызывает CurrentlyFailedPlaylistRequests.Emplace(InRequest)
961     Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("Failed to download playlist \"%s\" (%s), switching to \"%s\""), *PlaylistURL, *InRequest->ResourceRequest->GetErrorString(), *AllLoadRequests[Idx]->ResourceRequest->GetURL()))
962     Вызывает RetryInitialPlaylistWith(AllLoadRequests[Idx], InRequest->bIsPrimaryPlaylist)
963     Операция — ++NumPendingInitialVariantRequest
964     Возвращает nullptr
968   Объявляет — int32 RetryDelayMS = -1;
969   Объявляет — double BlockForSeconds = -1.0;
971   Если (InRequest->UpdateRequestFor.IsValid())
973     Вызывает InRequest->UpdateRequestFor->LoadFailed()
976     Объявляет — bool bMaybeRetry = ErrorCode < 100 || (ErrorCode >= 502 && ErrorCode <= 504);
977     Если (bMaybeRetry)
979       Записывает в BlockForSeconds значение 20.0
982   Иначе
985     Если (ErrorCode < 100 && InRequest->Attempt < 3)
987       Записывает в RetryDelayMS значение 500 * (1 << InRequest->Attempt)
989     Иначе
989       Если (ErrorCode >= 502 && ErrorCode <= 504 && InRequest->Attempt < 2)
991         Записывает в RetryDelayMS значение 1000 * (1 << InRequest->Attempt)
993     Записывает в BlockForSeconds значение 60.0
995   Если (RetryDelayMS < 0)
998     Если (BlockForSeconds > 0.0)
1000       Записывает в InRequest->ExecuteAtUTC значение Now + FTimeValue().SetFromSeconds(BlockForSeconds)
1002     Иначе
1004       Вызывает InRequest->ExecuteAtUTC.SetToInvalid()
1006     Вызывает NewlyFailedPlaylistRequests.Emplace(InRequest)
1008     Если (Idx < 0)
1010       Записывает в LastError значение PostError(FString::Printf(TEXT("Failed to download playlist \"%s\" (%s)"), *PlaylistURL, *InRequest->ResourceRequest->GetErrorString()), HLS::ERRCODE_MAIN_PLAYLIST_DOWNLOAD_FAILED)
1012     Возвращает nullptr
1014   Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("Failed to download playlist \"%s\" (%s), retrying..."), *PlaylistURL, *InRequest->ResourceRequest->GetErrorString()))
1015   Вызывает RepeatPlaylistLoad(InRequest, Now + FTimeValue().SetFromMilliseconds(RetryDelayMS))
1016   Обновляет NumPendingInitialVariantRequest операцией += с InRequest->LoadType == FLoadRequestHLSPlaylist::ELoadType::InitialVariant ? 1 : 0
1017   Возвращает nullptr
1019 Объявляет — TSharedPtrTS<FWaitableBuffer> ResponseBuffer = InRequest->ResourceRequest->GetResponseBuffer();
1020 Вызывает check(ResponseBuffer.IsValid())
1021 Если (!ResponseBuffer.IsValid())
1023   Записывает в LastError значение PostError(FString::Printf(TEXT("Failed to download playlist \"%s\""), *PlaylistURL), HLS::ERRCODE_MAIN_PLAYLIST_DOWNLOAD_FAILED)
1024   Возвращает nullptr
1026 Объявляет — FString M3U8;
1027 Если (!StringHelpers::ArrayToString(M3U8, MakeConstArrayView<const uint8>(ResponseBuffer->GetLinearReadData(), ResponseBuffer->GetLinearReadSize())))
1029   Записывает в LastError значение PostError(FString::Printf(TEXT("Failed to parse playlist \"%s\""), *PlaylistURL), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1030   Возвращает nullptr
1034 Объявляет — TSharedPtr<FPlaylistParserHLS, ESPMode::ThreadSafe> VariantPlaylist;
1035 Записывает в VariantPlaylist значение MakeShared<FPlaylistParserHLS, ESPMode::ThreadSafe>()
1036 Объявляет — TArray<FElectraHTTPStreamHeader> Headers;
1037 Перебор — for(auto &hdr : InRequest->ResourceRequest->GetConnectionInfo()->ResponseHeaders)
1039   Вызывает Headers.Add(hdr)
1041 Записывает в LastError значение VariantPlaylist->Parse(M3U8, InRequest->ResourceRequest->GetConnectionInfo()->EffectiveURL, Headers)
1042 Если (LastError.IsError())
1044   Вызывает VariantPlaylist.Reset()
1046 Возвращает VariantPlaylist
```

<a id="sym-446147"></a>

## Electra::FPlaylistHandlerHLS::HandleVariantPlaylist::__anon340cffb80402

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 914 · function

```
Electra::FPlaylistHandlerHLS::HandleVariantPlaylist::__anon340cffb80402(const TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe>& InElement)
```

Лямбда AST · строки 914–916

```
913 Захват лямбды — [&]
915 Возвращает InElement->PlaylistInfo.RepresentationID.Equals(InRequest->PlaylistInfo.RepresentationID) && InElement->PlaylistInfo.PathwayID.Equals(InRequest->PlaylistInfo.PathwayID)
```

<a id="sym-446148"></a>

## Electra::FPlaylistHandlerHLS::HandleVariantPlaylist::__anon340cffb80502

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 919 · function

```
Electra::FPlaylistHandlerHLS::HandleVariantPlaylist::__anon340cffb80502(const TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe>& InElement)
```

Лямбда AST · строки 919–928

```
918 Захват лямбды — [&]
920 Перебор — for(auto& It : CurrentlyFailedPlaylistRequests)
922   Если (InElement->PlaylistInfo.RepresentationID.Equals(It->PlaylistInfo.RepresentationID) && InElement->PlaylistInfo.PathwayID.Equals(It->PlaylistInfo.PathwayID))
924     Возвращает true
927 Возвращает false
```

<a id="sym-446149"></a>

## Electra::FPlaylistHandlerHLS::HandleVariantPlaylist::__anon340cffb80602

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 931 · function

```
Electra::FPlaylistHandlerHLS::HandleVariantPlaylist::__anon340cffb80602(const TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe>& a, const TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe>& b)
```

Лямбда AST · строки 931–933

```
930 Захват лямбды — []
932 Возвращает a->PlaylistInfo.RepresentationBandwidth > b->PlaylistInfo.RepresentationBandwidth
```

<a id="sym-446150"></a>

## Electra::FPlaylistHandlerHLS::BuildPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 1049 · function

```
bool Electra::FPlaylistHandlerHLS::BuildPlaylist(TSharedPtr<FPlaylistParserHLS,ESPMode::ThreadSafe> InPlaylist,bool bIsMainPlaylist)
```

AST · строки 1049–1096

```
1052 Если (InPlaylist->IsMultiVariantPlaylist() && InPlaylist->IsVariantPlaylist())
1054   Записывает в LastError значение PostError(FString::Printf(TEXT("Playlist contains both variant and multivariant tags!")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1055   Возвращает false
1057 Если (InPlaylist->IsMultiVariantPlaylist())
1059   Если (!bIsMainPlaylist)
1061     Записывает в LastError значение PostError(FString::Printf(TEXT("Only the first loaded playlist is expected to be a multivariant playlist!")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1062     Возвращает false
1064   Если (BuildMultiVariantPlaylist(MultiVariantPlaylist, InPlaylist))
1066     Вызывает FillInMissingInformation(MultiVariantPlaylist, EFillInOptions::All)
1067     Вызывает GroupVariantStreamsByPathways(MultiVariantPlaylist)
1068     Вызывает AssignInternalVariantStreamIDs(MultiVariantPlaylist)
1069     Вызывает GroupVariantStreamsByVideoProperties(MultiVariantPlaylist)
1070     Вызывает GroupAudioOnlyVariantStreams(MultiVariantPlaylist)
1071     Возвращает true
1074 Иначе
1074   Если (bIsMainPlaylist)
1079     Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("The playlist \"%s\" is not a multivariant playlist. Vital information is missing and playback is not guaranteed to work!"), *InPlaylist->GetURL()))
1081     Объявляет — TSharedPtr<FMultiVariantPlaylistHLS, ESPMode::ThreadSafe> NewVariantPlaylist = MakeShared<FMultiVariantPlaylistHLS, ESPMode::ThreadSafe>();
1082     Записывает в NewVariantPlaylist->URL значение InPlaylist->GetURL()
1083     Объявляет — FMultiVariantPlaylistHLS::FStreamInf& si = NewVariantPlaylist->InitialStreamInfs.Emplace_GetRef();
1084     Записывает в si.URI значение InPlaylist->GetURL()
1085     Записывает в si.Bandwidth значение 500000
1087     Записывает в MultiVariantPlaylist значение MoveTemp(NewVariantPlaylist)
1088     Вызывает FillInMissingInformation(MultiVariantPlaylist, EFillInOptions::All)
1089     Вызывает GroupVariantStreamsByPathways(MultiVariantPlaylist)
1090     Вызывает AssignInternalVariantStreamIDs(MultiVariantPlaylist)
1091     Вызывает GroupVariantStreamsByVideoProperties(MultiVariantPlaylist)
1092     Вызывает GroupAudioOnlyVariantStreams(MultiVariantPlaylist)
1093     Возвращает true
1095 Возвращает false
```

<a id="sym-446151"></a>

## Electra::FPlaylistHandlerHLS::PrepareSubstitutionVariables

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 1098 · function

```
bool Electra::FPlaylistHandlerHLS::PrepareSubstitutionVariables(TArray<FPlaylistParserHLS::FVariableSubstitution> & OutVariableSubstitutions,TSharedPtr<FPlaylistParserHLS,ESPMode::ThreadSafe> InPlaylist,const TArray<FPlaylistParserHLS::FVariableSubstitution> & InParentSubstitutions)
```

AST · строки 1098–1171

```
1102 Объявляет — auto AsBracketedSubstitution = [](const FString& InString) -> FString { return FString::Printf(TEXT("{$%s}"), *InString); };
1106 Объявляет — const TArray<TUniquePtr<FPlaylistParserHLS::FElement>>& Elements = InPlaylist->GetElements();
1107 Цикл — for(int32 i=0; i<Elements.Num(); ++i)
1109   Если (Elements[i]->Tag == FPlaylistParserHLS::EExtTag::EXT_X_DEFINE)
1112     Если (!InPlaylist->Validate_EXT_X_DEFINE(LastError, Elements[i]))
1114       Возвращает false
1118     Если (const FPlaylistParserHLS::FAttribute* NameAttr = Elements[i]->GetAttribute(TEXT("NAME")))
1121       Объявляет — FString foo(AsBracketedSubstitution(NameAttr->Value));
1122       Если (OutVariableSubstitutions.ContainsByPredicate([&foo](const FPlaylistParserHLS::FVariableSubstitution& e){return e.Name.Equals(foo);}))
1124         Записывает в LastError значение PostError(FString::Printf(TEXT("Encountered EXT-X-DEFINE for same variable")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1125         Возвращает false
1127       Если (const FPlaylistParserHLS::FAttribute* Value = Elements[i]->GetAttribute(TEXT("VALUE")))
1129         Объявляет — FPlaylistParserHLS::FVariableSubstitution vs {AsBracketedSubstitution(NameAttr->Value), Value->Value};
1130         Вызывает OutVariableSubstitutions.Emplace(MoveTemp(vs))
1132       Иначе
1134         Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-DEFINE has no VALUE")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1135         Возвращает false
1139     Иначе
1139       Если (const FPlaylistParserHLS::FAttribute* ImportAttr = Elements[i]->GetAttribute(TEXT("IMPORT")))
1141         Объявляет — const FPlaylistParserHLS::FVariableSubstitution* ParentVariable = InParentSubstitutions.FindByKey(AsBracketedSubstitution(ImportAttr->Value));
1142         Если (ParentVariable)
1144           Объявляет — FPlaylistParserHLS::FVariableSubstitution vs {AsBracketedSubstitution(ImportAttr->Value), ParentVariable->Value};
1145           Вызывает OutVariableSubstitutions.Emplace(MoveTemp(vs))
1147         Иначе
1149           Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-DEFINE references non-existing IMPORT parameter")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1150           Возвращает false
1154       Иначе
1154         Если (const FPlaylistParserHLS::FAttribute* QueryParamAttr = Elements[i]->GetAttribute(TEXT("QUERYPARAM")))
1156           Объявляет — FString qp;
1157           Если (InPlaylist->GetQueryParam(qp, QueryParamAttr->Value) && !qp.IsEmpty())
1159             Объявляет — FPlaylistParserHLS::FVariableSubstitution vs {AsBracketedSubstitution(QueryParamAttr->Value), MoveTemp(qp)};
1160             Вызывает OutVariableSubstitutions.Emplace(MoveTemp(vs))
1162           Иначе
1164             Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-DEFINE references non-existing query parameter")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1165             Возвращает false
1170 Возвращает true
```

<a id="sym-446152"></a>

## Electra::FPlaylistHandlerHLS::PrepareSubstitutionVariables::__anon340cffb80702

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 1103 · function

```
FString Electra::FPlaylistHandlerHLS::PrepareSubstitutionVariables::__anon340cffb80702(const FString& InString)
```

Лямбда AST · строки 1103–1105

```
1102 Захват лямбды — []
1104 Возвращает FString::Printf(TEXT("{$%s}"), *InString)
```

<a id="sym-446153"></a>

## Electra::FPlaylistHandlerHLS::PrepareSubstitutionVariables::__anon340cffb80802

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 1122 · function

```
Electra::FPlaylistHandlerHLS::PrepareSubstitutionVariables::__anon340cffb80802(const FPlaylistParserHLS::FVariableSubstitution& e)
```

Лямбда AST · строки 1122–1122

```
1122 Захват лямбды — [&foo]
1122 Возвращает e.Name.Equals(foo)
```

<a id="sym-446154"></a>

## Electra::FPlaylistHandlerHLS::ParseStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 1173 · function

```
bool Electra::FPlaylistHandlerHLS::ParseStartTime(FStartTimeHLS & InOutStartTime,const TUniquePtr<FPlaylistParserHLS::FElement> & InElement)
```

AST с фрагментами · строки 1173–1198

```
1175 Объявляет — const TArray<FPlaylistParserHLS::FAttribute>& Attributes = InElement->AttributeList;
1176 Объявляет — bool bGotOffset = false;
1177 Цикл — for(int32 i=0,iMax=Attributes.Num(); i<iMax; ++i)
1179   Объявляет — const FString& AttrName(Attributes[i].Name);
1181   Если (AttrName.Equals(TEXT("TIME-OFFSET")))
1183     Записывает в bGotOffset значение true
1184     Вызывает InOutStartTime.Offset.SetFromTimeFraction(FTimeFraction().SetFromFloatString(Attributes[i].GetValue()))
1187   Иначе
1187     Если (AttrName.Equals(TEXT("PRECISE")))
1189       Записывает в InOutStartTime.bPrecise значение Attributes[i].GetValue().Equals(TEXT("YES"))
1192 Если (!bGotOffset)
1194   Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-START is missing required TIME-OFFSET attribute")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1195   Возвращает false
1197 Возвращает true
```

<a id="sym-446155"></a>

## Electra::FPlaylistHandlerHLS::ParseServerControl

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 1200 · function

```
bool Electra::FPlaylistHandlerHLS::ParseServerControl(FServerControlHLS & InOutServerControl,const TUniquePtr<FPlaylistParserHLS::FElement> & InElement)
```

AST с фрагментами · строки 1200–1233

```
1202 Объявляет — const TArray<FPlaylistParserHLS::FAttribute>& Attributes = InElement->AttributeList;
1203 Цикл — for(int32 i=0,iMax=Attributes.Num(); i<iMax; ++i)
1205   Объявляет — const FString& AttrName(Attributes[i].Name);
1207   Если (AttrName.Equals(TEXT("CAN-SKIP-UNTIL")))
1209     Вызывает InOutServerControl.CanSkipUntil.SetFromTimeFraction(FTimeFraction().SetFromFloatString(Attributes[i].GetValue()))
1212   Иначе
1212     Если (AttrName.Equals(TEXT("CAN-SKIP-DATERANGES")))
1214       Записывает в InOutServerControl.bCanSkipDateRanges значение Attributes[i].GetValue().Equals(TEXT("YES"))
1217     Иначе
1217       Если (AttrName.Equals(TEXT("HOLD-BACK")))
1219         Вызывает InOutServerControl.HoldBack.SetFromTimeFraction(FTimeFraction().SetFromFloatString(Attributes[i].GetValue()))
1222       Иначе
1222         Если (AttrName.Equals(TEXT("PART-HOLD-BACK")))
1224           Вызывает InOutServerControl.PartHoldBack.SetFromTimeFraction(FTimeFraction().SetFromFloatString(Attributes[i].GetValue()))
1227         Иначе
1227           Если (AttrName.Equals(TEXT("CAN-BLOCK-RELOAD")))
1229             Записывает в InOutServerControl.bCanBlockReload значение Attributes[i].GetValue().Equals(TEXT("YES"))
1232 Возвращает true
```

<a id="sym-446156"></a>

## Electra::FPlaylistHandlerHLS::BuildMediaPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 1235 · function

```
bool Electra::FPlaylistHandlerHLS::BuildMediaPlaylist(TSharedPtr<FMediaPlaylistHLS,ESPMode::ThreadSafe> & OutMediaPlaylist,TSharedPtr<FPlaylistParserHLS,ESPMode::ThreadSafe> InPlaylist,TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InMultiVariantPlaylist)
```

AST с фрагментами · строки 1235–1665

```
1237 Объявляет — TSharedPtr<FMediaPlaylistHLS, ESPMode::ThreadSafe> NewMediaPlaylist = MakeShared<FMediaPlaylistHLS, ESPMode::ThreadSafe>();
1238 Записывает в NewMediaPlaylist->URL значение InPlaylist->GetURL()
1239 Вызывает NewMediaPlaylist->ParsedURL.Parse(InPlaylist->GetURL())
1241 Записывает в NewMediaPlaylist->ServerControl значение InMultiVariantPlaylist->ServerControl
1243 Записывает в NewMediaPlaylist->StartTime значение InMultiVariantPlaylist->StartTime
1246 Объявляет — TArray<FPlaylistParserHLS::FVariableSubstitution> EmptySubstitutions;
1247 Если (!PrepareSubstitutionVariables(NewMediaPlaylist->VariableSubstitutions, InPlaylist, InMultiVariantPlaylist->VariableSubstitutions))
1249   Возвращает false
1252 Вызывает NewMediaPlaylist->Duration.SetToZero()
1253 Записывает в NewMediaPlaylist->bHasEndList значение InPlaylist->HasEndList()
1254 Записывает в NewMediaPlaylist->bHasProgramDateTime значение InPlaylist->HasProgramDateTime()
1255 Объявляет — bool bHasValidDateTime = false;
1257 Объявляет — TSharedPtr<FMediaEncryptionHLS, ESPMode::ThreadSafe> CurrentKeys, ActiveKeys, ActivatedKeysFrom;
1258 Объявляет — TSharedPtr<FMediaInitSegment, ESPMode::ThreadSafe> CurrentInitSegment, ActiveInitSegment;
1259 Объявляет — TOptional<FMediaByteRangeHLS> CurrentByteRange;
1260 Объявляет — TOptional<FTimeValue> CurrentProgramDateTime;
1261 Объявляет — FTimeValue LastKnownProgramDateTime;
1263 Объявляет — bool bNextIsDiscontinuity = false;
1264 Объявляет — bool bNextIsGap = false;
1266 Объявляет — auto ParseByteRange = [](const FString& InRange) -> FMediaByteRangeHLS { FMediaByteRangeHLS br; int32 AtIndex; // Offset given? if (InRange.FindChar(TCHAR('@'), AtIndex)) { LexFromString(br.NumBytes, *(InRange.Mid(0, AtIndex))); LexFromString(br.Offset, *(InRange.Mid(AtIndex + 1))); } else { // No offset. LexFromString(br.NumBytes, *InRange); } return br; };
1284 Объявляет — auto ActivateCurrentKeys = [&]() -> void { if (CurrentKeys.IsValid() && CurrentKeys != ActivatedKeysFrom) { ActivatedKeysFrom = CurrentKeys; ActiveKeys = MakeShared<FMediaEncryptionHLS, ESPMode::ThreadSafe>(); *ActiveKeys = *CurrentKeys; CurrentKeys.Reset(); } };
1295 Объявляет — FTimeValue LongestMediaSegmentDuration;
1296 Вызывает LongestMediaSegmentDuration.SetToZero()
1298 Объявляет — const TArray<TUniquePtr<FPlaylistParserHLS::FElement>>& Elements = InPlaylist->GetElements();
1299 Цикл — for(int32 nElem=0; nElem<Elements.Num(); ++nElem)
1302   Если (Elements[nElem]->Tag == FPlaylistParserHLS::EExtTag::EXTINF)
1304     Объявляет — FMediaSegmentHLS& Segment = NewMediaPlaylist->MediaSegments.Emplace_GetRef();
1306     Вызывает ActivateCurrentKeys()
1307     Записывает в Segment.InitSegment значение ActiveInitSegment
1308     Записывает в Segment.Encryption значение ActiveKeys
1309     Если (!Elements[nElem]->URI.GetValue(Segment.URL, NewMediaPlaylist->VariableSubstitutions))
1311       Записывает в LastError значение PostError(FString::Printf(TEXT("EXTINF has a bad URI")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1312       Возвращает false
1314     Если (CurrentByteRange.IsSet())
1322       Если (CurrentByteRange.GetValue().Offset < 0)
1324         Цикл — for(int32 prvIdx=NewMediaPlaylist->MediaSegments.Num()-2; prvIdx>=0; --prvIdx)
1326           Если (NewMediaPlaylist->MediaSegments[prvIdx].URL.Equals(Segment.URL))
1328             Если (NewMediaPlaylist->MediaSegments[prvIdx].ByteRange.NumBytes >= 0 && NewMediaPlaylist->MediaSegments[prvIdx].ByteRange.Offset >= 0)
1330               Записывает в CurrentByteRange.GetValue().Offset значение NewMediaPlaylist->MediaSegments[prvIdx].ByteRange.Offset + NewMediaPlaylist->MediaSegments[prvIdx].ByteRange.NumBytes
1332             Выходит из ближайшего цикла или switch — break;
1336         Если (NewMediaPlaylist->MediaSegments.Num() > 1)
1338           Если (CurrentByteRange.GetValue().Offset < 0)
1340             Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-BYTERANGE has a bad BYTERANGE value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1341             Возвращает false
1344         Иначе
1346           Записывает в CurrentByteRange.GetValue().Offset значение 0
1349       Записывает в Segment.ByteRange значение CurrentByteRange.GetValue()
1351     Вызывает Segment.Duration.SetFromTimeFraction(FTimeFraction().SetFromFloatString(Elements[nElem]->ElementValue.GetValue()))
1354     Если (Segment.Duration > LongestMediaSegmentDuration)
1356       Записывает в LongestMediaSegmentDuration значение Segment.Duration
1359     Если (NewMediaPlaylist->bHasProgramDateTime)
1371       Если (CurrentProgramDateTime.IsSet())
1373         Записывает в Segment.ProgramDateTime значение CurrentProgramDateTime.GetValue()
1375         Цикл — for(int32 prvIdx=NewMediaPlaylist->MediaSegments.Num()-2; prvIdx>=0; --prvIdx)
1377           Если (NewMediaPlaylist->MediaSegments[prvIdx].ProgramDateTime.IsValid())
1379             Объявляет — FTimeValue NextExpectedFromPrevious = NewMediaPlaylist->MediaSegments[prvIdx].ProgramDateTime + NewMediaPlaylist->MediaSegments[prvIdx].Duration;
1380             Объявляет — FTimeValue Diff = Segment.ProgramDateTime - NextExpectedFromPrevious;
1383             Если (LastKnownProgramDateTime.IsValid() && Segment.ProgramDateTime == LastKnownProgramDateTime)
1386               Записывает в Segment.ProgramDateTime значение NewMediaPlaylist->MediaSegments[NewMediaPlaylist->MediaSegments.Num()-2].ProgramDateTime + NewMediaPlaylist->MediaSegments[NewMediaPlaylist->MediaSegments.Num()-2].Duration
1388             Иначе
1388               Если (Diff.Abs() > HLS::kProgramDateTimeGapThreshold)
1390                 Если (!bNextIsDiscontinuity)
1392                   Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("%s detected on timeline. %#.3f seconds between segments\n"), Diff<FTimeValue::GetZero()?TEXT("Overlap"):TEXT("Gap"), Diff.GetAsSeconds()))
1395             Выходит из ближайшего цикла или switch — break;
1397           Иначе
1400             Записывает в NewMediaPlaylist->MediaSegments[prvIdx].ProgramDateTime значение NewMediaPlaylist->MediaSegments[prvIdx+1].ProgramDateTime - NewMediaPlaylist->MediaSegments[prvIdx].Duration
1403         Записывает в LastKnownProgramDateTime значение CurrentProgramDateTime.GetValue()
1405       Иначе
1405         Если (NewMediaPlaylist->MediaSegments.Num() > 1)
1408           Если (!NewMediaPlaylist->MediaSegments[NewMediaPlaylist->MediaSegments.Num()-2].ProgramDateTime.IsValid() && NewMediaPlaylist->MediaSegments.Num() == 2)
1411             Вызывает NewMediaPlaylist->MediaSegments[NewMediaPlaylist->MediaSegments.Num()-2].ProgramDateTime.SetToZero()
1414           Если (NewMediaPlaylist->MediaSegments[NewMediaPlaylist->MediaSegments.Num()-2].ProgramDateTime.IsValid())
1416             Записывает в Segment.ProgramDateTime значение NewMediaPlaylist->MediaSegments[NewMediaPlaylist->MediaSegments.Num()-2].ProgramDateTime + NewMediaPlaylist->MediaSegments[NewMediaPlaylist->MediaSegments.Num()-2].Duration
1420     Иначе
1423       Записывает в Segment.ProgramDateTime значение NewMediaPlaylist->Duration
1425     Записывает в Segment.MediaSequence значение NewMediaPlaylist->NextMediaSequence
1426     Записывает в Segment.DiscontinuitySequence значение NewMediaPlaylist->NextDiscontinuitySequence
1427     Записывает в Segment.bDiscontinuity значение bNextIsDiscontinuity ? 1 : 0
1428     Записывает в Segment.bGap значение bNextIsGap ? 1 : 0
1429     Если (bNextIsDiscontinuity)
1431       Операция — ++NewMediaPlaylist->NextDiscontinuitySequence
1432       Вызывает LastKnownProgramDateTime.SetToInvalid()
1434     Операция — ++NewMediaPlaylist->NextMediaSequence
1435     Обновляет NewMediaPlaylist->Duration операцией += с Segment.Duration
1436     Вызывает CurrentByteRange.Reset()
1437     Вызывает CurrentProgramDateTime.Reset()
1438     Записывает в bNextIsDiscontinuity значение false
1439     Записывает в bNextIsGap значение false
1442   Иначе
1442     Если (Elements[nElem]->Tag == FPlaylistParserHLS::EExtTag::EXT_X_START)
1444       Если (!ParseStartTime(NewMediaPlaylist->StartTime, Elements[nElem]))
1446         Возвращает false
1450     Иначе
1450       Если (Elements[nElem]->Tag == FPlaylistParserHLS::EExtTag::EXT_X_PLAYLIST_TYPE)
1452         Записывает в NewMediaPlaylist->PlaylistType значение InPlaylist->GetPlaylistType()
1455       Иначе
1455         Если (Elements[nElem]->Tag == FPlaylistParserHLS::EExtTag::EXT_X_TARGETDURATION)
1457           Объявляет — double Value = 0.0;
1458           Вызывает LexFromString(Value, *Elements[nElem]->ElementValue.GetValue())
1459           Вызывает NewMediaPlaylist->TargetDuration.SetFromSeconds(Value)
1462         Иначе
1462           Если (Elements[nElem]->Tag == FPlaylistParserHLS::EExtTag::EXT_X_MEDIA_SEQUENCE)
1464             Записывает в NewMediaPlaylist->NextMediaSequence значение 0
1465             Вызывает LexFromString(NewMediaPlaylist->NextMediaSequence, *Elements[nElem]->ElementValue.GetValue())
1468           Иначе
1468             Если (Elements[nElem]->Tag == FPlaylistParserHLS::EExtTag::EXT_X_DISCONTINUITY_SEQUENCE)
1470               Записывает в NewMediaPlaylist->NextDiscontinuitySequence значение 0
1471               Вызывает LexFromString(NewMediaPlaylist->NextDiscontinuitySequence, *Elements[nElem]->ElementValue.GetValue())
1474             Иначе
1474               Если (Elements[nElem]->Tag == FPlaylistParserHLS::EExtTag::EXT_X_MAP)
1476                 Если (!CurrentInitSegment.IsValid())
1478                   Записывает в CurrentInitSegment значение MakeShared<FMediaInitSegment, ESPMode::ThreadSafe>()
1480                 Вызывает ActivateCurrentKeys()
1481                 Записывает в CurrentInitSegment->Encryption значение ActiveKeys
1483                 Объявляет — const TArray<FPlaylistParserHLS::FAttribute>& Attributes = Elements[nElem]->AttributeList;
1484                 Цикл — for(int32 i=0,iMax=Attributes.Num(); i<iMax; ++i)
1486                   Объявляет — const FString& AttrName(Attributes[i].Name);
1487                   Если (AttrName.Equals(TEXT("URI")))
1489                     Если (!Attributes[i].GetValue(CurrentInitSegment->URL, NewMediaPlaylist->VariableSubstitutions))
1491                       Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MAP has a bad URI value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1492                       Возвращает false
1495                   Иначе
1495                     Если (AttrName.Equals(TEXT("BYTERANGE")))
1497                       Объявляет — FString ByteRange;
1498                       Если (!Attributes[i].GetValue(ByteRange, NewMediaPlaylist->VariableSubstitutions))
1500                         Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MAP has a bad BYTERANGE value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1501                         Возвращает false
1504                       Объявляет — FMediaByteRangeHLS br = ParseByteRange(ByteRange);
1505                       Если (br.Offset < 0)
1507                         Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MAP has a bad BYTERANGE value (offset is required)")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1508                         Возвращает false
1510                       Записывает в CurrentInitSegment->ByteRange значение MoveTemp(br)
1513                 Если (CurrentInitSegment->URL.IsEmpty())
1515                   Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MAP is missing required URI attribute")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1516                   Возвращает false
1519                 Записывает в ActiveInitSegment значение CurrentInitSegment
1520                 Вызывает CurrentInitSegment.Reset()
1523               Иначе
1523                 Если (Elements[nElem]->Tag == FPlaylistParserHLS::EExtTag::EXT_X_PROGRAM_DATE_TIME)
1525                   Объявляет — FTimeValue DateTime;
1526                   Если (ISO8601::ParseDateTime(DateTime, Elements[nElem]->ElementValue.GetValue()))
1528                     Записывает в CurrentProgramDateTime значение DateTime
1529                     Записывает в bHasValidDateTime значение true
1542                 Иначе
1542                   Если (Elements[nElem]->Tag == FPlaylistParserHLS::EExtTag::EXT_X_DISCONTINUITY)
1544                     Записывает в bNextIsDiscontinuity значение true
1547                   Иначе
1547                     Если (Elements[nElem]->Tag == FPlaylistParserHLS::EExtTag::EXT_X_BYTERANGE)
1549                       Объявляет — FMediaByteRangeHLS br = ParseByteRange(Elements[nElem]->ElementValue.GetValue());
1550                       Если (br.NumBytes < 0)
1552                         Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MAP has a bad BYTERANGE value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1553                         Возвращает false
1555                       Записывает в CurrentByteRange значение br
1558                     Иначе
1558                       Если (Elements[nElem]->Tag == FPlaylistParserHLS::EExtTag::EXT_X_KEY)
1560                         Если (!CurrentKeys.IsValid())
1562                           Записывает в CurrentKeys значение MakeShared<FMediaEncryptionHLS, ESPMode::ThreadSafe>()
1564                         Объявляет — FMediaEncryptionHLS::FKeyInfo& KeyInfo = CurrentKeys->KeyInfos.Emplace_GetRef();
1566                         Объявляет — const TArray<FPlaylistParserHLS::FAttribute>& Attributes = Elements[nElem]->AttributeList;
1567                         Цикл — for(int32 i=0,iMax=Attributes.Num(); i<iMax; ++i)
1569                           Объявляет — const FString& AttrName(Attributes[i].Name);
1571                           Если (AttrName.Equals(TEXT("METHOD")))
1573                             Записывает в KeyInfo.Method значение Attributes[i].GetValue()
1576                           Иначе
1576                             Если (AttrName.Equals(TEXT("URI")))
1578                               Если (!Attributes[i].GetValue(KeyInfo.URI, NewMediaPlaylist->VariableSubstitutions))
1580                                 Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-KEY has a bad URI value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1581                                 Возвращает false
1585                             Иначе
1585                               Если (AttrName.Equals(TEXT("IV")))
1587                                 Если (!Attributes[i].GetValue(KeyInfo.IV, NewMediaPlaylist->VariableSubstitutions))
1589                                   Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-KEY has a bad IV value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1590                                   Возвращает false
1594                               Иначе
1594                                 Если (AttrName.Equals(TEXT("KEYFORMAT")))
1596                                   Если (!Attributes[i].GetValue(KeyInfo.KeyFormat, NewMediaPlaylist->VariableSubstitutions))
1598                                     Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-KEY has a bad KEYFORMAT value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1599                                     Возвращает false
1603                                 Иначе
1603                                   Если (AttrName.Equals(TEXT("KEYFORMATVERSIONS")))
1605                                     Если (!Attributes[i].GetValue(KeyInfo.KeyFormatVersions, NewMediaPlaylist->VariableSubstitutions))
1607                                       Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-KEY has a bad KEYFORMATVERSIONS value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1608                                       Возвращает false
1612                         Если (KeyInfo.Method.IsEmpty())
1614                           Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-KEY is missing required METHOD attribute")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1615                           Возвращает false
1617                         Если (KeyInfo.Method.Equals(TEXT("NONE")))
1619                           Вызывает CurrentKeys.Reset()
1620                           Вызывает ActiveKeys.Reset()
1621                           Вызывает ActivatedKeysFrom.Reset()
1623                         Иначе
1623                           Если (KeyInfo.URI.IsEmpty())
1625                             Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-KEY is missing required URI attribute")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1626                             Возвращает false
1630                       Иначе
1630                         Если (Elements[nElem]->Tag == FPlaylistParserHLS::EExtTag::EXT_X_GAP)
1632                           Записывает в bNextIsGap значение true
1635                         Иначе
1635                           Если (Elements[nElem]->Tag == FPlaylistParserHLS::EExtTag::EXT_X_SERVER_CONTROL)
1640                             Вызывает ParseServerControl(NewMediaPlaylist->ServerControl, Elements[nElem])
1645 Объявляет — int64 MaxSegDurationInt = FMath::RoundToInt(LongestMediaSegmentDuration.GetAsSeconds());
1646 Объявляет — int64 TargetDuration = FMath::CeilToInt(NewMediaPlaylist->TargetDuration.GetAsSeconds());
1647 Если (MaxSegDurationInt > TargetDuration)
1649   Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("HLS (RFC-8216) violation: Longest playlist #EXTINF segment duration of %.4f is longer than the specified #EXT-TARGET-DURATION of %i, adjusting."), LongestMediaSegmentDuration.GetAsSeconds(), (int32)TargetDuration))
1650   Записывает в NewMediaPlaylist->TargetDuration значение LongestMediaSegmentDuration
1654 Если (NewMediaPlaylist->bHasProgramDateTime && !bHasValidDateTime)
1656   Записывает в NewMediaPlaylist->bHasProgramDateTime значение false
1659 Если (NewMediaPlaylist->bHasProgramDateTime && NewMediaPlaylist->MediaSegments.Num())
1661   Записывает в NewMediaPlaylist->FirstProgramDateTime значение NewMediaPlaylist->MediaSegments[0].ProgramDateTime
1663 Записывает в OutMediaPlaylist значение MoveTemp(NewMediaPlaylist)
1664 Возвращает true
```

<a id="sym-446157"></a>

## Electra::FPlaylistHandlerHLS::BuildMediaPlaylist::__anon340cffb80902

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 1267 · function

```
FMediaByteRangeHLS Electra::FPlaylistHandlerHLS::BuildMediaPlaylist::__anon340cffb80902(const FString& InRange)
```

Лямбда AST · строки 1267–1282

```
1266 Захват лямбды — []
1268 Объявляет — FMediaByteRangeHLS br;
1269 Объявляет — int32 AtIndex;
1271 Если (InRange.FindChar(TCHAR('@'), AtIndex))
1273   Вызывает LexFromString(br.NumBytes, *(InRange.Mid(0, AtIndex)))
1274   Вызывает LexFromString(br.Offset, *(InRange.Mid(AtIndex + 1)))
1276 Иначе
1279   Вызывает LexFromString(br.NumBytes, *InRange)
1281 Возвращает br
```

<a id="sym-446158"></a>

## Electra::FPlaylistHandlerHLS::BuildMediaPlaylist::__anon340cffb80a02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 1285 · function

```
void Electra::FPlaylistHandlerHLS::BuildMediaPlaylist::__anon340cffb80a02()
```

Лямбда AST · строки 1285–1293

```
1284 Захват лямбды — [&]
1286 Если (CurrentKeys.IsValid() && CurrentKeys != ActivatedKeysFrom)
1288   Записывает в ActivatedKeysFrom значение CurrentKeys
1289   Записывает в ActiveKeys значение MakeShared<FMediaEncryptionHLS, ESPMode::ThreadSafe>()
1290   Записывает в *ActiveKeys значение *CurrentKeys
1291   Вызывает CurrentKeys.Reset()
```

<a id="sym-446159"></a>

## Electra::FPlaylistHandlerHLS::BuildMultiVariantPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 1667 · function

```
bool Electra::FPlaylistHandlerHLS::BuildMultiVariantPlaylist(TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> & OutMultiVariantPlaylist,TSharedPtr<FPlaylistParserHLS,ESPMode::ThreadSafe> InPlaylist)
```

AST с фрагментами · строки 1667–2382

```
1669 Объявляет — TSharedPtr<FMultiVariantPlaylistHLS, ESPMode::ThreadSafe> NewVariantPlaylist = MakeShared<FMultiVariantPlaylistHLS, ESPMode::ThreadSafe>();
1670 Записывает в NewVariantPlaylist->URL значение InPlaylist->GetURL()
1671 Вызывает NewVariantPlaylist->ParsedURL.Parse(InPlaylist->GetURL())
1672 Записывает в NewVariantPlaylist->ContentSteeringParams.bHaveContentSteering значение InPlaylist->UsesContentSteering()
1675 Объявляет — TArray<FPlaylistParserHLS::FVariableSubstitution> EmptySubstitutions;
1676 Если (!PrepareSubstitutionVariables(NewVariantPlaylist->VariableSubstitutions, InPlaylist, EmptySubstitutions))
1678   Возвращает false
1682 Объявляет — const TArray<TUniquePtr<FPlaylistParserHLS::FElement>>& Elements = InPlaylist->GetElements();
1683 Цикл — for(int32 nElem=0; nElem<Elements.Num(); ++nElem)
1685   Если (Elements[nElem]->Tag == FPlaylistParserHLS::EExtTag::EXT_X_MEDIA)
1687     Если (const FPlaylistParserHLS::FAttribute* Type = Elements[nElem]->GetAttribute(TEXT("TYPE")))
1689       Объявляет — FString TypeValue = Type->GetValue();
1690       Объявляет — FMultiVariantPlaylistHLS::ERenditionGroupType TypeIndex = FMultiVariantPlaylistHLS::ERenditionGroupType::Invalid;
1691       Если (TypeValue.Equals(TEXT("VIDEO")))
1691         Записывает в TypeIndex значение FMultiVariantPlaylistHLS::ERenditionGroupType::Video
1692       Иначе
1692         Если (TypeValue.Equals(TEXT("AUDIO")))
1692           Записывает в TypeIndex значение FMultiVariantPlaylistHLS::ERenditionGroupType::Audio
1693         Иначе
1693           Если (TypeValue.Equals(TEXT("SUBTITLES")))
1693             Записывает в TypeIndex значение FMultiVariantPlaylistHLS::ERenditionGroupType::Subtitles
1694           Иначе
1694             Если (TypeValue.Equals(TEXT("CLOSED-CAPTIONS")))
1694               Записывает в TypeIndex значение FMultiVariantPlaylistHLS::ERenditionGroupType::ClosedCaptions
1696       Если (TypeIndex != FMultiVariantPlaylistHLS::ERenditionGroupType::Invalid)
1698         Если (const FPlaylistParserHLS::FAttribute* GroupId = Elements[nElem]->GetAttribute(TEXT("GROUP-ID")))
1700           Объявляет — FString GroupIdValue;
1701           Если (!GroupId->GetValue(GroupIdValue, NewVariantPlaylist->VariableSubstitutions))
1703             Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MEDIA has a bad GROUP-ID value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1704             Возвращает false
1707           Операция — TArray<FMultiVariantPlaylistHLS::FRenditionGroup>& Group(NewVariantPlaylist->RenditionGroupsOfType[(int32)TypeIndex])
1708           Если (!Group.Contains(GroupIdValue))
1710             Объявляет — FMultiVariantPlaylistHLS::FRenditionGroup& NewGroup = Group.Emplace_GetRef();
1711             Записывает в NewGroup.GroupID значение GroupIdValue
1714           Объявляет — FMultiVariantPlaylistHLS::FRenditionGroup* rg = Group.FindByKey(GroupIdValue);
1715           Вызывает check(rg)
1717           Объявляет — FMultiVariantPlaylistHLS::FRendition NewRendition;
1718           Объявляет — const TArray<FPlaylistParserHLS::FAttribute>& Attributes = Elements[nElem]->AttributeList;
1719           Объявляет — bool bGotName = false;
1720           Цикл — for(int32 i=0,iMax=Attributes.Num(); i<iMax; ++i)
1722             Объявляет — const FString& AttrName(Attributes[i].Name);
1724             Если (AttrName.Equals(TEXT("URI")))
1726               Если (TypeIndex != FMultiVariantPlaylistHLS::ERenditionGroupType::ClosedCaptions)
1728                 Если (!Attributes[i].GetValue(NewRendition.URI, NewVariantPlaylist->VariableSubstitutions))
1730                   Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MEDIA has a bad URI value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1731                   Возвращает false
1735               Объявляет — FURL_RFC3986 UrlParser(NewVariantPlaylist->ParsedURL);
1736               Вызывает UrlParser.ResolveWith(NewRendition.URI)
1737               Записывает в NewRendition.URI значение UrlParser.Get(true, true)
1740             Иначе
1740               Если (AttrName.Equals(TEXT("LANGUAGE")))
1742                 Объявляет — FString Lang5646;
1743                 Если (!Attributes[i].GetValue(Lang5646, NewVariantPlaylist->VariableSubstitutions))
1745                   Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MEDIA has a bad LANGUAGE value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1746                   Возвращает false
1748                 Если (!BCP47::ParseRFC5646Tag(NewRendition.LanguageRFC5646, Lang5646))
1750                   Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("LANGUAGE \"%s\" is not a valid BCP-47 tag!"), *Lang5646))
1754               Иначе
1754                 Если (AttrName.Equals(TEXT("ASSOC-LANGUAGE")))
1756                   Объявляет — FString Lang5646;
1757                   Если (!Attributes[i].GetValue(Lang5646, NewVariantPlaylist->VariableSubstitutions))
1759                     Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MEDIA has a bad ASSOC-LANGUAGE value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1760                     Возвращает false
1762                   Если (!BCP47::ParseRFC5646Tag(NewRendition.AssocLanguageRFC5646, Lang5646))
1764                     Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("ASSOC-LANGUAGE \"%s\" is not a valid BCP-47 tag!"), *Lang5646))
1768                 Иначе
1768                   Если (AttrName.Equals(TEXT("NAME")))
1770                     Записывает в bGotName значение true
1771                     Если (!Attributes[i].GetValue(NewRendition.Name, NewVariantPlaylist->VariableSubstitutions))
1773                       Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MEDIA has a bad NAME value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1774                       Возвращает false
1777                     Перебор — for(auto& It : rg->Renditions)
1779                       Если (It.Name.Equals(NewRendition.Name))
1781                         Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MEDIA has same NAME value as another element")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1782                         Возвращает false
1787                   Иначе
1787                     Если (AttrName.Equals(TEXT("STABLE-RENDITION-ID")))
1789                       Если (!Attributes[i].GetValue(NewRendition.StableRenditionId, NewVariantPlaylist->VariableSubstitutions))
1791                         Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MEDIA has a bad STABLE-RENDITION-ID value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1792                         Возвращает false
1795                       Цикл — for(StringHelpers::FStringIterator It(NewRendition.StableRenditionId); It; ++It)
1797                         Если (!((*It >= TCHAR('a') && *It <= TCHAR('z')) || (*It >= TCHAR('A') && *It <= TCHAR('Z')) || (*It >= TCHAR('0') && *It <= TCHAR('9')) || *It == TCHAR('+') || *It == TCHAR('/') || *It == TCHAR('=') || *It == TCHAR('.') || *It == TCHAR('-') || *It == TCHAR('_')))
1800                           Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MEDIA has invalid characters in STABLE-RENDITION-ID value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1801                           Возвращает false
1806                     Иначе
1806                       Если (AttrName.Equals(TEXT("DEFAULT")))
1808                         Объявляет — FString Temp;
1809                         Если (!Attributes[i].GetValue(Temp, NewVariantPlaylist->VariableSubstitutions) && !(Temp.Equals(TEXT("YES")) || Temp.Equals(TEXT("NO"))))
1811                           Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MEDIA has a bad DEFAULT value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1812                           Возвращает false
1814                         Записывает в NewRendition.bDefault значение Temp.Equals(TEXT("YES"))
1817                       Иначе
1817                         Если (AttrName.Equals(TEXT("AUTOSELECT")))
1819                           Объявляет — FString Temp;
1820                           Если (!Attributes[i].GetValue(Temp, NewVariantPlaylist->VariableSubstitutions) && !(Temp.Equals(TEXT("YES")) || Temp.Equals(TEXT("NO"))))
1822                             Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MEDIA has a bad AUTOSELECT value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1823                             Возвращает false
1825                           Записывает в NewRendition.bAutoSelect значение Temp.Equals(TEXT("YES"))
1828                         Иначе
1828                           Если (AttrName.Equals(TEXT("FORCED")))
1830                             Объявляет — FString Temp;
1831                             Если (!Attributes[i].GetValue(Temp, NewVariantPlaylist->VariableSubstitutions) && !(Temp.Equals(TEXT("YES")) || Temp.Equals(TEXT("NO"))))
1833                               Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MEDIA has a bad FORCED value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1834                               Возвращает false
1836                             Записывает в NewRendition.bForced значение Temp.Equals(TEXT("YES"))
1839                           Иначе
1839                             Если (AttrName.Equals(TEXT("INSTREAM-ID")))
1841                               Если (!Attributes[i].GetValue(NewRendition.InstreamId, NewVariantPlaylist->VariableSubstitutions))
1843                                 Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MEDIA has a bad INSTREAM-ID value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1844                                 Возвращает false
1847                               Если (NewRendition.InstreamId.StartsWith(TEXT("CC"), ESearchCase::CaseSensitive))
1849                                 Если (NewRendition.InstreamId.Len() != 3 || !(NewRendition.InstreamId[2] == TCHAR('1') || NewRendition.InstreamId[2] == TCHAR('2') || NewRendition.InstreamId[2] == TCHAR('3') || NewRendition.InstreamId[2] == TCHAR('4')))
1852                                   Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MEDIA has a bad INSTREAM-ID value (not CC1 through CC4)")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1853                                   Возвращает false
1856                               Иначе
1856                                 Если (NewRendition.InstreamId.StartsWith(TEXT("SERVICE"), ESearchCase::CaseSensitive))
1858                                   Объявляет — bool bOk = NewRendition.InstreamId.Len() <= 9;
1859                                   Если (bOk)
1861                                     Записывает в bOk значение FChar::IsDigit(NewRendition.InstreamId[7]) && NewRendition.InstreamId.Len() == 9 ? FChar::IsDigit(NewRendition.InstreamId[8]) : true
1862                                     Если (bOk)
1864                                       Объявляет — int32 ServiceNum = 0;
1865                                       Вызывает LexFromString(ServiceNum, *NewRendition.InstreamId + 7)
1866                                       Записывает в bOk значение ServiceNum >= 1 && ServiceNum <= 63
1869                                   Если (!bOk)
1871                                     Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MEDIA has a bad INSTREAM-ID value (not SERVICE1 through SERVICE63)")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1872                                     Возвращает false
1875                                 Иначе
1877                                   Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MEDIA has a bad INSTREAM-ID value (not CCx or SERVICExx)")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1878                                   Возвращает false
1882                             Иначе
1882                               Если (AttrName.Equals(TEXT("BIT-DEPTH")))
1884                                 Если (TypeIndex == FMultiVariantPlaylistHLS::ERenditionGroupType::Audio)
1886                                   Объявляет — FString Temp = Attributes[i].GetValue();
1888                                   Цикл — for(StringHelpers::FStringIterator It(Temp); It; ++It)
1890                                     Если (!(*It >= TCHAR('0') && *It <= TCHAR('9')))
1892                                       Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MEDIA has invalid characters in BIT-DEPTH value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1893                                       Возвращает false
1896                                   Вызывает LexFromString(NewRendition.BitDepth, *Temp)
1900                               Иначе
1900                                 Если (AttrName.Equals(TEXT("SAMPLE-RATE")))
1902                                   Если (TypeIndex == FMultiVariantPlaylistHLS::ERenditionGroupType::Audio)
1904                                     Объявляет — FString Temp = Attributes[i].GetValue();
1906                                     Цикл — for(StringHelpers::FStringIterator It(Temp); It; ++It)
1908                                       Если (!(*It >= TCHAR('0') && *It <= TCHAR('9')))
1910                                         Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MEDIA has invalid characters in SAMPLE-RATE value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1911                                         Возвращает false
1914                                     Вызывает LexFromString(NewRendition.SampleRate, *Temp)
1918                                 Иначе
1918                                   Если (AttrName.Equals(TEXT("CHANNELS")))
1920                                     Если (TypeIndex == FMultiVariantPlaylistHLS::ERenditionGroupType::Audio)
1922                                       Объявляет — FString Temp;
1923                                       Если (!Attributes[i].GetValue(Temp, NewVariantPlaylist->VariableSubstitutions))
1925                                         Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MEDIA has a bad CHANNELS value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1926                                         Возвращает false
1930                                       Вызывает LexFromString(NewRendition.Channels, *Temp)
1931                                       Если (NewRendition.Channels <= 0 || NewRendition.Channels > 32)
1933                                         Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MEDIA has a bad CHANNELS value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1934                                         Возвращает false
1939                                   Иначе
1939                                     Если (AttrName.Equals(TEXT("CHARACTERISTICS")))
1941                                       Если (!Attributes[i].GetValue(NewRendition.Characteristics, NewVariantPlaylist->VariableSubstitutions))
1943                                         Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MEDIA has a bad CHARACTERISTICS value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1944                                         Возвращает false
1950           Если (!bGotName)
1952             Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MEDIA is missing required NAME attribute")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1953             Возвращает false
1956           Если (TypeIndex == FMultiVariantPlaylistHLS::ERenditionGroupType::ClosedCaptions && NewRendition.InstreamId.IsEmpty())
1958             Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MEDIA is missing required INSTREAM-ID attribute for CLOSED-CAPTIONS")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1959             Возвращает false
1963           Вызывает rg->Renditions.Emplace(MoveTemp(NewRendition))
1965         Иначе
1967           Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MEDIA is missing required GROUP-ID attribute")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1968           Возвращает false
1972     Иначе
1974       Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-MEDIA is missing required TYPE attribute")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1975       Возвращает false
1978   Иначе
1978     Если (Elements[nElem]->Tag == FPlaylistParserHLS::EExtTag::EXT_X_CONTENT_STEERING)
1980       Если (const FPlaylistParserHLS::FAttribute* ServerURI = Elements[nElem]->GetAttribute(TEXT("SERVER-URI")))
1982         Если (!ServerURI->GetValue(NewVariantPlaylist->ContentSteeringParams.SteeringURI, NewVariantPlaylist->VariableSubstitutions))
1984           Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-CONTENT-STEERING has a bad SERVER-URI value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1985           Возвращает false
1988         Если (const FPlaylistParserHLS::FAttribute* PathwayId = Elements[nElem]->GetAttribute(TEXT("PATHWAY-ID")))
1990           Если (!PathwayId->GetValue(NewVariantPlaylist->ContentSteeringParams.PrimaryPathwayId, NewVariantPlaylist->VariableSubstitutions))
1992             Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-CONTENT-STEERING has a bad PATHWAY-ID value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
1993             Возвращает false
1998         Если (const FPlaylistParserHLS::FAttribute* QueryBeforeStart = Elements[nElem]->GetAttribute(TEXT("EPIC-QUERY-BEFORE-START")))
2001           Объявляет — FString qbsValue;
2003           Если (!QueryBeforeStart->GetValue(qbsValue, NewVariantPlaylist->VariableSubstitutions))
2005             Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-CONTENT-STEERING has a bad EPIC-QUERY-BEFORE-START value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2006             Возвращает false
2008           Объявляет — TArray<FString> qbfTrueValues { TEXT("true"), TEXT("yes"), TEXT("1") };
2009           Записывает в NewVariantPlaylist->ContentSteeringParams.bQueryBeforeStart значение qbfTrueValues.ContainsByPredicate([&](const FString& InMaybe){ return InMaybe.Equals(qbsValue, ESearchCase::IgnoreCase); })
2011         Если (const FPlaylistParserHLS::FAttribute* InitialSelectionPriority = Elements[nElem]->GetAttribute(TEXT("EPIC-INITIAL-SELECTION-PRIORITY")))
2013           Если (!InitialSelectionPriority->GetValue(NewVariantPlaylist->ContentSteeringParams.CustomInitialSelectionPriority, NewVariantPlaylist->VariableSubstitutions))
2015             Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-CONTENT-STEERING has a bad EPIC-INITIAL-SELECTION-PRIORITY value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2016             Возвращает false
2020       Иначе
2022         Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-CONTENT-STEERING is missing required SERVER-URI attribute")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2023         Возвращает false
2026     Иначе
2026       Если (Elements[nElem]->Tag == FPlaylistParserHLS::EExtTag::EXT_X_SERVER_CONTROL)
2031         Вызывает ParseServerControl(NewVariantPlaylist->ServerControl, Elements[nElem])
2033       Иначе
2033         Если (Elements[nElem]->Tag == FPlaylistParserHLS::EExtTag::EXT_X_START)
2035           Вызывает ParseStartTime(NewVariantPlaylist->StartTime, Elements[nElem])
2037         Иначе
2037           Если (Elements[nElem]->Tag == FPlaylistParserHLS::EExtTag::EXT_X_SESSION_DATA)
2039             Если (const FPlaylistParserHLS::FAttribute* DataID = Elements[nElem]->GetAttribute(TEXT("DATA-ID")))
2041               Объявляет — const FPlaylistParserHLS::FAttribute* SessDataValue = Elements[nElem]->GetAttribute(TEXT("VALUE"));
2042               Объявляет — const FPlaylistParserHLS::FAttribute* SessDataURI = Elements[nElem]->GetAttribute(TEXT("URI"));
2043               Если (!SessDataValue && !SessDataURI)
2045                 Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-SESSION-DATA has neither VALUE nor URI attribute")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2046                 Возвращает false
2048               Если (SessDataValue && SessDataURI)
2050                 Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-SESSION-DATA has both VALUE or URI attributes")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2051                 Возвращает false
2054               Если (SessDataValue)
2056                 Объявляет — IPlayerSessionServices::FPlaylistProperty Prop;
2057                 Если (!DataID->GetValue(Prop.Tag, NewVariantPlaylist->VariableSubstitutions))
2059                   Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-SESSION-DATA has a bad DATA-ID value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2060                   Возвращает false
2062                 Если (!SessDataValue->GetValue(Prop.Value, NewVariantPlaylist->VariableSubstitutions))
2064                   Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-SESSION-DATA has a bad VALUE value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2065                   Возвращает false
2069                 Если (PlayerSessionServices->GetCMCDHandler()->UseParametersFromPlaylist() && PlayerSessionServices->GetCMCDHandler()->UsePlaylistParametersFromKey().Equals(Prop.Tag))
2071                   Объявляет — FString CMCDConfig;
2072                   Если (FBase64::Decode(Prop.Value, CMCDConfig))
2074                     Вызывает PlayerSessionServices->GetCMCDHandler()->UpdateParameters(CMCDConfig)
2077                 Иначе
2080                   Объявляет — IPlayerSessionServices::ECustomPropertyResult Result = PlayerSessionServices->ValidateMainPlaylistCustomProperty(TEXT("hls"), InPlaylist->GetURL(), InPlaylist->GetResponseHeaders(), Prop);
2081                   Если (Result == IPlayerSessionServices::ECustomPropertyResult::Reject)
2083                     Записывает в LastError значение PostError(FString::Printf(TEXT("Playlist has been rejected by application due to bad EXT-X-SESSION-DATA")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2084                     Возвращает false
2089             Иначе
2091               Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-SESSION-DATA is missing required DATA-ID attribute")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2092               Возвращает false
2098 Цикл — for(int32 nElem=0; nElem<Elements.Num(); ++nElem)
2100   Если (Elements[nElem]->Tag == FPlaylistParserHLS::EExtTag::EXT_X_STREAM_INF)
2108     Если (Elements[nElem]->bHaveDuplicateAttribute)
2110       Записывает в LastError значение PostError(FString::Printf(TEXT("EXT_X_STREAM_INF gives same attribute more than once")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2111       Возвращает false
2114     Объявляет — FMultiVariantPlaylistHLS::FStreamInf NewStreamInf;
2116     Объявляет — const TArray<FPlaylistParserHLS::FAttribute>& Attributes = Elements[nElem]->AttributeList;
2117     Цикл — for(int32 i=0,iMax=Attributes.Num(); i<iMax; ++i)
2119       Объявляет — const FString& AttrName(Attributes[i].Name);
2121       Если (AttrName.Equals(TEXT("BANDWIDTH")))
2123         Объявляет — FString Temp = Attributes[i].GetValue();
2125         Если (!ValidateNumbersOnly(Temp))
2127           Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-STREAM-INF has invalid characters in BANDWIDTH value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2128           Возвращает false
2130         Вызывает LexFromString(NewStreamInf.Bandwidth, *Temp)
2131         Если (NewStreamInf.Bandwidth <= 0)
2133           Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-STREAM-INF has bad BANDWIDTH value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2134           Возвращает false
2138       Иначе
2138         Если (AttrName.Equals(TEXT("CODECS")))
2140           Объявляет — FString CodecLine;
2141           Если (!Attributes[i].GetValue(CodecLine, NewVariantPlaylist->VariableSubstitutions))
2143             Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-STREAM-INF has a bad CODECS value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2144             Возвращает false
2147           Объявляет — const TCHAR* const CommaDelimiter = TEXT(",");
2148           Вызывает CodecLine.ParseIntoArray(NewStreamInf.Codecs, CommaDelimiter, true)
2150           Цикл — for(int32 nc=0; nc<NewStreamInf.Codecs.Num(); ++nc)
2152             Вызывает NewStreamInf.Codecs[nc].TrimStartAndEndInline()
2154             Вызывает NewStreamInf.ParsedCodecs.Emplace_GetRef().ParseFromRFC6381(NewStreamInf.Codecs[nc])
2155             Обновляет NewStreamInf.NumVideoCodec операцией += с NewStreamInf.ParsedCodecs[nc].IsVideoCodec() ? 1 : 0
2156             Обновляет NewStreamInf.NumAudioCodec операцией += с NewStreamInf.ParsedCodecs[nc].IsAudioCodec() ? 1 : 0
2157             Обновляет NewStreamInf.NumSubtitleCodec операцией += с NewStreamInf.ParsedCodecs[nc].IsSubtitleCodec() ? 1 : 0
2161         Иначе
2161           Если (AttrName.Equals(TEXT("SUPPLEMENTAL-CODECS")))
2163             Объявляет — FString CodecLine;
2164             Если (!Attributes[i].GetValue(CodecLine, NewVariantPlaylist->VariableSubstitutions))
2166               Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-STREAM-INF has a bad SUPPLEMENTAL-CODECS value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2167               Возвращает false
2170             Объявляет — const TCHAR* const SlashDelimiter = TEXT("/");
2171             Вызывает CodecLine.ParseIntoArray(NewStreamInf.SupplementalCodecs, SlashDelimiter, true)
2173             Цикл — for(int32 nc=0; nc<NewStreamInf.SupplementalCodecs.Num(); ++nc)
2175               Вызывает NewStreamInf.SupplementalCodecs[nc].TrimStartAndEndInline()
2179           Иначе
2179             Если (AttrName.Equals(TEXT("VIDEO-RANGE")))
2181               Записывает в NewStreamInf.VideoRange значение Attributes[i].GetValue()
2184             Иначе
2184               Если (AttrName.Equals(TEXT("RESOLUTION")))
2186                 Объявляет — FString Temp(Attributes[i].GetValue());
2187                 Объявляет — TArray<FString> Resolution;
2188                 Объявляет — const TCHAR* const ByDelimiter = TEXT("x");
2189                 Вызывает Temp.ParseIntoArray(Resolution, ByDelimiter, true)
2190                 Если (Resolution.Num() != 2)
2192                   Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-STREAM-INF has bad RESOLUTION value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2193                   Возвращает false
2196                 Перебор — for(auto& It : Resolution)
2198                   Вызывает It.TrimStartAndEndInline()
2200                 Если (!ValidateNumbersOnly(Resolution[0]) || !ValidateNumbersOnly(Resolution[1]))
2202                   Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-STREAM-INF has bad RESOLUTION value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2203                   Возвращает false
2205                 Вызывает LexFromString(NewStreamInf.ResolutionW, *Resolution[0])
2206                 Вызывает LexFromString(NewStreamInf.ResolutionH, *Resolution[1])
2209               Иначе
2209                 Если (AttrName.Equals(TEXT("FRAME-RATE")))
2211                   Объявляет — FString Temp(Attributes[i].GetValue());
2212                   Если (!ValidatePositiveFloatOnly(Temp))
2214                     Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-STREAM-INF has bad FRAME-RATE value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2215                     Возвращает false
2217                   Вызывает NewStreamInf.FrameRate.SetFromFloatString(Temp)
2220                 Иначе
2220                   Если (AttrName.Equals(TEXT("STABLE-VARIANT-ID")))
2222                     Если (!Attributes[i].GetValue(NewStreamInf.StableVariantId, NewVariantPlaylist->VariableSubstitutions))
2224                       Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-STREAM-INF has a bad STABLE-VARIANT-ID value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2225                       Возвращает false
2228                     Цикл — for(StringHelpers::FStringIterator It(NewStreamInf.StableVariantId); It; ++It)
2230                       Если (!((*It >= TCHAR('a') && *It <= TCHAR('z')) || (*It >= TCHAR('A') && *It <= TCHAR('Z')) || (*It >= TCHAR('0') && *It <= TCHAR('9')) || *It == TCHAR('+') || *It == TCHAR('/') || *It == TCHAR('=') || *It == TCHAR('.') || *It == TCHAR('-') || *It == TCHAR('_')))
2233                         Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-STREAM-INF has invalid characters in STABLE-VARIANT-ID value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2234                         Возвращает false
2239                   Иначе
2239                     Если (AttrName.Equals(TEXT("AUDIO")))
2241                       Если (!Attributes[i].GetValue(NewStreamInf.AudioGroup, NewVariantPlaylist->VariableSubstitutions))
2243                         Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-STREAM-INF has a bad value for the AUDIO attribute")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2244                         Возвращает false
2247                       Объявляет — FMultiVariantPlaylistHLS::FRenditionGroup* rg = NewVariantPlaylist->RenditionGroupsOfType[static_cast<int32>(FMultiVariantPlaylistHLS::ERenditionGroupType::Audio)].FindByKey(NewStreamInf.AudioGroup);
2248                       Если (!rg)
2250                         Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-STREAM-INF references AUDIO group \"%s\" that has not been declared"), *NewStreamInf.AudioGroup), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2251                         Возвращает false
2253                       Записывает в rg->bIsReferenced значение true
2256                     Иначе
2256                       Если (AttrName.Equals(TEXT("VIDEO")))
2258                         Если (!Attributes[i].GetValue(NewStreamInf.VideoGroup, NewVariantPlaylist->VariableSubstitutions))
2260                           Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-STREAM-INF has a bad value for the VIDEO attribute")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2261                           Возвращает false
2264                         Объявляет — FMultiVariantPlaylistHLS::FRenditionGroup* rg = NewVariantPlaylist->RenditionGroupsOfType[static_cast<int32>(FMultiVariantPlaylistHLS::ERenditionGroupType::Video)].FindByKey(NewStreamInf.VideoGroup);
2265                         Если (!rg)
2267                           Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-STREAM-INF references VIDEO group \"%s\" that has not been declared"), *NewStreamInf.VideoGroup), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2268                           Возвращает false
2270                         Записывает в rg->bIsReferenced значение true
2273                       Иначе
2273                         Если (AttrName.Equals(TEXT("SUBTITLES")))
2275                           Если (!Attributes[i].GetValue(NewStreamInf.SubtitleGroup, NewVariantPlaylist->VariableSubstitutions))
2277                             Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-STREAM-INF has a bad value for the SUBTITLES attribute")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2278                             Возвращает false
2281                           Объявляет — FMultiVariantPlaylistHLS::FRenditionGroup* rg = NewVariantPlaylist->RenditionGroupsOfType[static_cast<int32>(FMultiVariantPlaylistHLS::ERenditionGroupType::Subtitles)].FindByKey(NewStreamInf.SubtitleGroup);
2282                           Если (!rg)
2284                             Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-STREAM-INF references SUBTITLES group \"%s\" that has not been declared"), *NewStreamInf.SubtitleGroup), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2285                             Возвращает false
2287                           Записывает в rg->bIsReferenced значение true
2290                         Иначе
2290                           Если (AttrName.Equals(TEXT("CLOSED-CAPTIONS")))
2294                             Если (Attributes[i].bWasQuoted)
2296                               Если (!Attributes[i].GetValue(NewStreamInf.ClosedCaptionGroup, NewVariantPlaylist->VariableSubstitutions))
2298                                 Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-STREAM-INF has a bad value for the CLOSED-CAPTIONS attribute")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2299                                 Возвращает false
2302                               Объявляет — FMultiVariantPlaylistHLS::FRenditionGroup* rg = NewVariantPlaylist->RenditionGroupsOfType[static_cast<int32>(FMultiVariantPlaylistHLS::ERenditionGroupType::ClosedCaptions)].FindByKey(NewStreamInf.ClosedCaptionGroup);
2303                               Если (!rg)
2305                                 Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-STREAM-INF references CLOSED-CAPTIONS group \"%s\" that has not been declared"), *NewStreamInf.ClosedCaptionGroup), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2306                                 Возвращает false
2308                               Записывает в rg->bIsReferenced значение true
2312                           Иначе
2312                             Если (AttrName.Equals(TEXT("PATHWAY-ID")))
2314                               Если (!Attributes[i].GetValue(NewStreamInf.PathwayId, NewVariantPlaylist->VariableSubstitutions))
2316                                 Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-STREAM-INF has a bad PATHWAY-ID value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2317                                 Возвращает false
2320                               Цикл — for(StringHelpers::FStringIterator It(NewStreamInf.PathwayId); It; ++It)
2322                                 Если (!((*It >= TCHAR('a') && *It <= TCHAR('z')) || (*It >= TCHAR('A') && *It <= TCHAR('Z')) || (*It >= TCHAR('0') && *It <= TCHAR('9')) || *It == TCHAR('.') || *It == TCHAR('-') || *It == TCHAR('_')))
2325                                   Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-STREAM-INF has invalid characters in PATHWAY-ID value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2326                                   Возвращает false
2331                             Иначе
2331                               Если (AttrName.Equals(TEXT("SCORE")))
2333                                 Объявляет — FString Temp(Attributes[i].GetValue());
2334                                 Если (!ValidatePositiveFloatOnly(Temp))
2336                                   Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-STREAM-INF has bad SCORE value")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2337                                   Возвращает false
2339                                 Вызывает LexFromString(NewStreamInf.Score, *Temp)
2351     Если (NewStreamInf.Bandwidth <= 0)
2353       Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-STREAM-INF is missing required BANDWIDTH attribute")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2354       Возвращает false
2357     Если (!Elements[nElem]->URI.GetValue(NewStreamInf.URI, NewVariantPlaylist->VariableSubstitutions))
2359       Записывает в LastError значение PostError(FString::Printf(TEXT("EXT-X-STREAM-INF has a bad URI")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2360       Возвращает false
2364     Объявляет — FURL_RFC3986 UrlParser(NewVariantPlaylist->ParsedURL);
2365     Вызывает UrlParser.ResolveWith(NewStreamInf.URI)
2366     Записывает в NewStreamInf.URI значение UrlParser.Get(true, true)
2369     Вызывает NewVariantPlaylist->InitialStreamInfs.Emplace(MoveTemp(NewStreamInf))
2374 Если (PlayerSessionServices->ValidateMainPlaylistCustomProperty(TEXT("hls"), InPlaylist->GetURL(), InPlaylist->GetResponseHeaders(), IPlayerSessionServices::FPlaylistProperty()) == IPlayerSessionServices::ECustomPropertyResult::Reject)
2376   Записывает в LastError значение PostError(FString::Printf(TEXT("Playlist has been rejected by application")), HLS::ERRCODE_PLAYLIST_PARSING_FAILED)
2377   Возвращает false
2380 Записывает в OutMultiVariantPlaylist значение MoveTemp(NewVariantPlaylist)
2381 Возвращает true
```

<a id="sym-446160"></a>

## Electra::FPlaylistHandlerHLS::BuildMultiVariantPlaylist::__anon340cffb80b02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 2009 · function

```
Electra::FPlaylistHandlerHLS::BuildMultiVariantPlaylist::__anon340cffb80b02(const FString& InMaybe)
```

Лямбда AST · строки 2009–2009

```
2009 Захват лямбды — [&]
2009 Возвращает InMaybe.Equals(qbsValue, ESearchCase::IgnoreCase)
```

<a id="sym-446161"></a>

## Electra::FPlaylistHandlerHLS::GroupVariantStreamsByPathways

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 2384 · function

```
void Electra::FPlaylistHandlerHLS::GroupVariantStreamsByPathways(TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InMultiVariantPlaylist)
```

AST · строки 2384–2407

```
2386 Цикл — for(int32 ns=0; ns<InMultiVariantPlaylist->InitialStreamInfs.Num(); ++ns)
2389   Если (InMultiVariantPlaylist->InitialStreamInfs[ns].PathwayId.IsEmpty())
2391     Записывает в InMultiVariantPlaylist->InitialStreamInfs[ns].PathwayId значение TEXT(".")
2394   Объявляет — TSharedPtrTS<FMultiVariantPlaylistHLS::FPathwayStreamInfs>* pwEntry = InMultiVariantPlaylist->PathwayStreamInfs.FindByPredicate([pwId=InMultiVariantPlaylist->InitialStreamInfs[ns].PathwayId](const TSharedPtrTS<FMultiVariantPlaylistHLS::FPathwayStreamInfs>& e){return e->PathwayID.Equals(pwId);});
2395   Если (!pwEntry)
2397     Объявляет — TSharedPtrTS<FMultiVariantPlaylistHLS::FPathwayStreamInfs> newPw(MakeSharedTS<FMultiVariantPlaylistHLS::FPathwayStreamInfs>());
2398     Вызывает InMultiVariantPlaylist->PathwayStreamInfs.Emplace(newPw)
2399     Записывает в newPw->PathwayID значение InMultiVariantPlaylist->InitialStreamInfs[ns].PathwayId
2400     Записывает в pwEntry значение &InMultiVariantPlaylist->PathwayStreamInfs.Last()
2402   Вызывает (*pwEntry)->StreamInfs.Emplace(InMultiVariantPlaylist->InitialStreamInfs[ns])
2403   Записывает в (*pwEntry)->StreamInfs.Last().IndexOfSelfInArray значение (*pwEntry)->StreamInfs.Num() - 1
2406 Вызывает InMultiVariantPlaylist->InitialStreamInfs.Empty()
```

<a id="sym-446162"></a>

## Electra::FPlaylistHandlerHLS::GroupVariantStreamsByPathways::__anon340cffb80c02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 2394 · function

```
Electra::FPlaylistHandlerHLS::GroupVariantStreamsByPathways::__anon340cffb80c02(const TSharedPtrTS<FMultiVariantPlaylistHLS::FPathwayStreamInfs>& e)
```

Лямбда AST · строки 2394–2394

```
2394 Захват лямбды — [pwId=InMultiVariantPlaylist->InitialStreamInfs[ns].PathwayId]
2394 Возвращает e->PathwayID.Equals(pwId)
```

<a id="sym-446163"></a>

## Electra::FPlaylistHandlerHLS::AssignInternalVariantStreamIDs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 2409 · function

```
void Electra::FPlaylistHandlerHLS::AssignInternalVariantStreamIDs(TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InMultiVariantPlaylist)
```

AST · строки 2409–2418

```
2411 Перебор — for(auto& pwIt : InMultiVariantPlaylist->PathwayStreamInfs)
2413   Цикл — for(int32 i=0,iMax=pwIt->StreamInfs.Num(); i<iMax; ++i)
2415     Записывает в pwIt->StreamInfs[i].ID значение FString::Printf(TEXT("%d"), i)
```

<a id="sym-446164"></a>

## Electra::FPlaylistHandlerHLS::GroupVariantStreamsByVideoProperties

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 2421 · function

```
void Electra::FPlaylistHandlerHLS::GroupVariantStreamsByVideoProperties(TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InMultiVariantPlaylist)
```

AST · строки 2421–2568

```
2423 Объявляет — auto UpdateHashStr = [](FSHA1& InOutHash, const FString& InString) { if (InString.Len()) InOutHash.UpdateWithString(*InString, InString.Len()); };
2424 Объявляет — auto GetBaseCodec = [](const FString& InCodec) -> FString { int32 DotPos; if (InCodec.FindChar(TCHAR('.'), DotPos)) { return InCodec.Left(DotPos); } return InCodec; };
2434 Цикл — for(int32 pwIdx=0; pwIdx<InMultiVariantPlaylist->PathwayStreamInfs.Num(); ++pwIdx)
2436   Объявляет — TSharedPtrTS<FMultiVariantPlaylistHLS::FPathwayStreamInfs> pwSinf(InMultiVariantPlaylist->PathwayStreamInfs[pwIdx]);
2437   Операция — TArray<FMultiVariantPlaylistHLS::FStreamInf>& sInfs(pwSinf->StreamInfs)
2439   Объявляет — TMultiMap<FString, int32> SamePropertyMap;
2440   Цикл — for(int32 ns=0,nsMax=sInfs.Num(); ns<nsMax; ++ns)
2442     Объявляет — FMultiVariantPlaylistHLS::FStreamInf& si = sInfs[ns];
2444     Если (si.NumVideoCodec > 1)
2446       Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("Variant stream gives more than one video codec, ignoring this variant.")))
2447       Переходит к следующей итерации — continue;
2451     Объявляет — FSHA1 Hash;
2453     Объявляет — TArray<FString> BaseCodecs;
2454     Объявляет — FString SupplementalCodec;
2455     Объявляет — bool bHasVideo = false;
2457     Цикл — for(int32 i=0; i<si.ParsedCodecs.Num(); ++i)
2459       Если (si.ParsedCodecs[i].IsVideoCodec())
2461         Записывает в bHasVideo значение true
2463       Вызывает BaseCodecs.AddUnique(GetBaseCodec(si.Codecs[i]))
2466     Если (!bHasVideo)
2468       Переходит к следующей итерации — continue;
2470     Если (si.SupplementalCodecs.Num())
2472       Записывает в SupplementalCodec значение GetBaseCodec(si.SupplementalCodecs[0])
2474     Вызывает BaseCodecs.Sort()
2475     Перебор — for(auto& Codec : BaseCodecs)
2477       Вызывает UpdateHashStr(Hash, Codec)
2479     Вызывает UpdateHashStr(Hash, SupplementalCodec)
2480     Вызывает UpdateHashStr(Hash, si.VideoRange)
2498     Объявляет — FString HashValue = Hash.Finalize().ToString();
2499     Вызывает SamePropertyMap.Emplace(MoveTemp(HashValue), ns)
2503   Объявляет — TMap<FString, int32> SameGroupURLHashMap;
2504   Объявляет — TArray<FString> KeyArray;
2505   Вызывает SamePropertyMap.GetKeys(KeyArray)
2506   Перебор — for(auto& kIt : KeyArray)
2508     Объявляет — FMultiVariantPlaylistHLS::FVideoVariantGroup& vg = pwSinf->VideoVariantGroups.Emplace_GetRef();
2512     Цикл — for(auto it=SamePropertyMap.CreateConstKeyIterator(kIt); it; ++it)
2514       Вызывает vg.StreamInfIndices.Add((*it).Value)
2516     Вызывает vg.StreamInfIndices.Sort()
2519     Объявляет — TArray<int64> SortedBandwidths;
2520     Цикл — for(int32 j=0; j<vg.StreamInfIndices.Num(); ++j)
2522       Вызывает SortedBandwidths.AddUnique(sInfs[vg.StreamInfIndices[j]].Bandwidth)
2524     Вызывает SortedBandwidths.Sort()
2530     Объявляет — FSHA1 GroupURLHash;
2531     Объявляет — TArray<FMultiVariantPlaylistHLS::FStreamInf> SortedStreamInfs;
2532     Цикл — for(int32 j=0; j<vg.StreamInfIndices.Num(); ++j)
2534       Вызывает SortedStreamInfs.Emplace(sInfs[vg.StreamInfIndices[j]])
2536     Вызывает SortedStreamInfs.StableSort([](const FMultiVariantPlaylistHLS::FStreamInf& a, const FMultiVariantPlaylistHLS::FStreamInf& b){return a.Bandwidth < b.Bandwidth;})
2537     Цикл — for(int32 j=0; j<SortedStreamInfs.Num(); ++j)
2539       Вызывает UpdateHashStr(GroupURLHash, SortedStreamInfs[j].URI)
2541     Объявляет — FString HashValue = GroupURLHash.Finalize().ToString();
2542     Если (SameGroupURLHashMap.Contains(HashValue))
2544       Вызывает vg.SameAsVideoVariantGroupIndex.Emplace(SameGroupURLHashMap[HashValue])
2546     Иначе
2548       Вызывает SameGroupURLHashMap.Emplace(HashValue, pwSinf->VideoVariantGroups.Num()-1)
2551     Цикл — for(int32 j=0; j<vg.StreamInfIndices.Num(); ++j)
2553       Объявляет — FMultiVariantPlaylistHLS::FStreamInf& si = sInfs[vg.StreamInfIndices[j]];
2554       Записывает в si.QualityIndex значение SortedBandwidths.Find(si.Bandwidth)
2555       Цикл — for(int32 i=0; i<si.ParsedCodecs.Num(); ++i)
2557         Если (si.ParsedCodecs[i].IsVideoCodec())
2559           Вызывает vg.ParsedCodecs.Emplace(si.ParsedCodecs[i])
2560           Вызывает vg.BaseSupplementalCodecs.Append(si.SupplementalCodecs)
2563       Вызывает check(vg.VideoRange.IsEmpty() || vg.VideoRange.Equals(si.VideoRange))
2564       Записывает в vg.VideoRange значение si.VideoRange
```

<a id="sym-446165"></a>

## Electra::FPlaylistHandlerHLS::GroupVariantStreamsByVideoProperties::__anon340cffb80d02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 2423 · function

```
Electra::FPlaylistHandlerHLS::GroupVariantStreamsByVideoProperties::__anon340cffb80d02(FSHA1& InOutHash, const FString& InString)
```

Лямбда AST · строки 2423–2423

```
2423 Захват лямбды — []
2423 Если (InString.Len())
2423   Вызывает InOutHash.UpdateWithString(*InString, InString.Len())
```

<a id="sym-446166"></a>

## Electra::FPlaylistHandlerHLS::GroupVariantStreamsByVideoProperties::__anon340cffb80e02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 2425 · function

```
FString Electra::FPlaylistHandlerHLS::GroupVariantStreamsByVideoProperties::__anon340cffb80e02(const FString& InCodec)
```

Лямбда AST · строки 2425–2432

```
2424 Захват лямбды — []
2426 Объявляет — int32 DotPos;
2427 Если (InCodec.FindChar(TCHAR('.'), DotPos))
2429   Возвращает InCodec.Left(DotPos)
2431 Возвращает InCodec
```

<a id="sym-446167"></a>

## Electra::FPlaylistHandlerHLS::GroupVariantStreamsByVideoProperties::__anon340cffb80f02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 2536 · function

```
Electra::FPlaylistHandlerHLS::GroupVariantStreamsByVideoProperties::__anon340cffb80f02(const FMultiVariantPlaylistHLS::FStreamInf& a, const FMultiVariantPlaylistHLS::FStreamInf& b)
```

Лямбда AST · строки 2536–2536

```
2536 Захват лямбды — []
2536 Возвращает a.Bandwidth < b.Bandwidth
```

<a id="sym-446168"></a>

## Electra::FPlaylistHandlerHLS::GroupAudioOnlyVariantStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 2570 · function

```
void Electra::FPlaylistHandlerHLS::GroupAudioOnlyVariantStreams(TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InMultiVariantPlaylist)
```

AST · строки 2570–2659

```
2572 Объявляет — auto UpdateHashStr = [](FSHA1& InOutHash, const FString& InString) { if (InString.Len()) InOutHash.UpdateWithString(*InString, InString.Len()); };
2573 Объявляет — auto GetBaseCodec = [](const FString& InCodec) -> FString { int32 DotPos; if (InCodec.FindChar(TCHAR('.'), DotPos)) { return InCodec.Left(DotPos); } return InCodec; };
2584 Цикл — for(int32 pwIdx=0; pwIdx<InMultiVariantPlaylist->PathwayStreamInfs.Num(); ++pwIdx)
2586   Объявляет — TSharedPtrTS<FMultiVariantPlaylistHLS::FPathwayStreamInfs> pwSinf(InMultiVariantPlaylist->PathwayStreamInfs[pwIdx]);
2587   Операция — TArray<FMultiVariantPlaylistHLS::FStreamInf>& sInfs(pwSinf->StreamInfs)
2589   Объявляет — TMultiMap<FString, int32> SamePropertyMap;
2590   Объявляет — bool bHasAnyVariantMissingAudioCodec = false;
2591   Цикл — for(int32 ns=0,nsMax=sInfs.Num(); ns<nsMax; ++ns)
2593     Объявляет — FMultiVariantPlaylistHLS::FStreamInf& si = sInfs[ns];
2594     Обновляет bHasAnyVariantMissingAudioCodec операцией |= с si.bReferencesAudioRenditionWithoutCodec
2597     Объявляет — FSHA1 Hash;
2599     Объявляет — bool bHasVideo = false;
2600     Цикл — for(int32 i=0; i<si.ParsedCodecs.Num(); ++i)
2604       Если (si.ParsedCodecs[i].IsVideoCodec())
2606         Записывает в bHasVideo значение true
2607         Выходит из ближайшего цикла или switch — break;
2609       Иначе
2609         Если (si.ParsedCodecs[i].IsAudioCodec())
2611           Вызывает UpdateHashStr(Hash, GetBaseCodec(si.Codecs[i]))
2614     Если (!bHasVideo)
2618       Вызывает UpdateHashStr(Hash, si.SubtitleGroup)
2619       Объявляет — FString HashValue = Hash.Finalize().ToString();
2620       Вызывает SamePropertyMap.Emplace(MoveTemp(HashValue), ns)
2625   Объявляет — TArray<FString> KeyArray;
2626   Вызывает SamePropertyMap.GetKeys(KeyArray)
2627   Перебор — for(auto& kIt : KeyArray)
2629     Объявляет — FMultiVariantPlaylistHLS::FAudioVariantGroup& ag = pwSinf->AudioOnlyVariantGroups.Emplace_GetRef();
2633     Цикл — for(auto it=SamePropertyMap.CreateConstKeyIterator(kIt); it; ++it)
2635       Вызывает ag.StreamInfIndices.Add((*it).Value)
2637     Вызывает ag.StreamInfIndices.Sort()
2639     Объявляет — const FMultiVariantPlaylistHLS::FStreamInf& si = sInfs[ag.StreamInfIndices[0]];
2640     Вызывает ag.ParsedCodecs.Append(si.ParsedCodecs)
2644     Если (bHasAnyVariantMissingAudioCodec && si.AudioGroup.Len())
2646       Цикл — for(int32 k=0,nsMax=sInfs.Num(); k<nsMax; ++k)
2648         Объявляет — FMultiVariantPlaylistHLS::FStreamInf& si2 = sInfs[k];
2649         Если (si.IndexOfSelfInArray != si2.IndexOfSelfInArray && si2.bReferencesAudioRenditionWithoutCodec && si2.AudioGroup.Equals(si2.AudioGroup))
2651           Вызывает si2.Codecs.Append(si.Codecs)
2652           Вызывает si2.ParsedCodecs.Append(si.ParsedCodecs)
2653           Обновляет si2.NumAudioCodec операцией += с si.ParsedCodecs.Num()
```

<a id="sym-446169"></a>

## Electra::FPlaylistHandlerHLS::GroupAudioOnlyVariantStreams::__anon340cffb81002

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 2572 · function

```
Electra::FPlaylistHandlerHLS::GroupAudioOnlyVariantStreams::__anon340cffb81002(FSHA1& InOutHash, const FString& InString)
```

Лямбда AST · строки 2572–2572

```
2572 Захват лямбды — []
2572 Если (InString.Len())
2572   Вызывает InOutHash.UpdateWithString(*InString, InString.Len())
```

<a id="sym-446170"></a>

## Electra::FPlaylistHandlerHLS::GroupAudioOnlyVariantStreams::__anon340cffb81102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 2574 · function

```
FString Electra::FPlaylistHandlerHLS::GroupAudioOnlyVariantStreams::__anon340cffb81102(const FString& InCodec)
```

Лямбда AST · строки 2574–2581

```
2573 Захват лямбды — []
2575 Объявляет — int32 DotPos;
2576 Если (InCodec.FindChar(TCHAR('.'), DotPos))
2578   Возвращает InCodec.Left(DotPos)
2580 Возвращает InCodec
```

<a id="sym-446171"></a>

## Electra::FPlaylistHandlerHLS::FillInMissingInformation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 2661 · function

```
void Electra::FPlaylistHandlerHLS::FillInMissingInformation(TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InMultiVariantPlaylist,EFillInOptions InFillInOpts)
```

AST · строки 2661–2728

```
2694 Если ((InFillInOpts & EFillInOptions::FallbackCDNs) != EFillInOptions::None)
2696   Вызывает CheckForFallbackStreams(InMultiVariantPlaylist)
2700 Если ((InFillInOpts & EFillInOptions::Codecs) != EFillInOptions::None)
2702   Вызывает CheckForMissingCodecs(InMultiVariantPlaylist)
2709 Если ((InFillInOpts & EFillInOptions::Resolution) != EFillInOptions::None)
2711   Вызывает CheckForMissingResolution(InMultiVariantPlaylist)
2715 Вызывает AssignResolutionAndFrameRateToCodecs(InMultiVariantPlaylist)
2718 Если ((InFillInOpts & EFillInOptions::RenditionCodecs) != EFillInOptions::None)
2720   Вызывает AssignCodecsToRenditions(InMultiVariantPlaylist)
2724 Если ((InFillInOpts & EFillInOptions::Scores) != EFillInOptions::None)
2726   Вызывает CheckForScore(InMultiVariantPlaylist)
```

<a id="sym-446172"></a>

## Electra::FPlaylistHandlerHLS::AssignResolutionAndFrameRateToCodecs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 2730 · function

```
void Electra::FPlaylistHandlerHLS::AssignResolutionAndFrameRateToCodecs(TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InMultiVariantPlaylist)
```

AST · строки 2730–2747

```
2732 Цикл — for(int32 ns=0,nsMax=InMultiVariantPlaylist->InitialStreamInfs.Num(); ns<nsMax; ++ns)
2734   Объявляет — FMultiVariantPlaylistHLS::FStreamInf& si = InMultiVariantPlaylist->InitialStreamInfs[ns];
2735   Если (si.NumVideoCodec)
2737     Цикл — for(int32 j=0; j<si.ParsedCodecs.Num(); ++j)
2739       Если (si.ParsedCodecs[j].IsVideoCodec())
2741         Вызывает si.ParsedCodecs[j].SetResolution(FStreamCodecInformation::FResolution(si.ResolutionW, si.ResolutionH))
2742         Вызывает si.ParsedCodecs[j].SetFrameRate(si.FrameRate)
```

<a id="sym-446173"></a>

## Electra::FPlaylistHandlerHLS::AssignCodecsToRenditions

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 2749 · function

```
void Electra::FPlaylistHandlerHLS::AssignCodecsToRenditions(TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InMultiVariantPlaylist)
```

AST · строки 2749–2860

```
2751 Объявляет — auto FindGroup = [mvp=InMultiVariantPlaylist](FMultiVariantPlaylistHLS::ERenditionGroupType InType, const FString& InName) -> FMultiVariantPlaylistHLS::FRenditionGroup* { TArray<FMultiVariantPlaylistHLS::FRenditionGroup>& RenditionGroups(mvp->RenditionGroupsOfType[static_cast<int32>(InType)]); for(int32 i=0; i<RenditionGroups.Num(); ++i) { if (RenditionGroups[i].GroupID.Equals(InName)) { return &RenditionGroups[i]; } } return nullptr; };
2765 Цикл — for(int32 ns=0,nsMax=InMultiVariantPlaylist->InitialStreamInfs.Num(); ns<nsMax; ++ns)
2767   Объявляет — FMultiVariantPlaylistHLS::FStreamInf& si = InMultiVariantPlaylist->InitialStreamInfs[ns];
2768   Цикл — for(int32 ng=0; ng<3; ++ng)
2770     Объявляет — FMultiVariantPlaylistHLS::FRenditionGroup* rg = nullptr;
2772     Если (ng == 0)
2774       Записывает в rg значение FindGroup(FMultiVariantPlaylistHLS::ERenditionGroupType::Video, si.VideoGroup)
2777     Иначе
2777       Если (ng == 1)
2779         Записывает в rg значение FindGroup(FMultiVariantPlaylistHLS::ERenditionGroupType::Audio, si.AudioGroup)
2782       Иначе
2784         Записывает в rg значение FindGroup(FMultiVariantPlaylistHLS::ERenditionGroupType::Subtitles, si.SubtitleGroup)
2786     Если (!rg)
2788       Переходит к следующей итерации — continue;
2790     Объявляет — TArray<FStreamCodecInformation> TypeCodecs;
2791     Объявляет — TArray<FString> TypeCodecNames;
2792     Цикл — for(int32 i=0; i<si.ParsedCodecs.Num(); ++i)
2794       Если ((ng==0 && si.ParsedCodecs[i].IsVideoCodec()) || (ng==1 && si.ParsedCodecs[i].IsAudioCodec()) || (ng==2 && si.ParsedCodecs[i].IsSubtitleCodec()))
2798         Вызывает TypeCodecs.Emplace(si.ParsedCodecs[i])
2799         Вызывает TypeCodecNames.Emplace(si.Codecs[i])
2806     Если (ng==1 && TypeCodecNames.IsEmpty())
2808       Записывает в si.bReferencesAudioRenditionWithoutCodec значение true
2813     Если (ng==2 && TypeCodecNames.IsEmpty())
2815       Вызывает TypeCodecNames.Emplace(FString(TEXT("wvtt")))
2816       Вызывает TypeCodecs.Emplace_GetRef().ParseFromRFC6381(TypeCodecNames.Last())
2817       Записывает в si.NumSubtitleCodec значение 1
2818       Вызывает si.ParsedCodecs.Append(TypeCodecs)
2819       Вызывает si.Codecs.Append(TypeCodecNames)
2822     Если (rg->CodecNamesFromStreamInf.Num())
2825       Если (TypeCodecNames != rg->CodecNamesFromStreamInf)
2827         Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("Variant stream references a rendition group with a different list of codecs than a preceeding variant stream did. Playback may not work correctly.")))
2830     Иначе
2832       Записывает в rg->ParsedCodecsFromStreamInf значение MoveTemp(TypeCodecs)
2833       Записывает в rg->CodecNamesFromStreamInf значение MoveTemp(TypeCodecNames)
2837     Если (rg->Renditions.Num() > rg->CodecNamesFromStreamInf.Num() && rg->CodecNamesFromStreamInf.Num() > 1)
2839       Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("Rendition group contains more entries than the variant gives codecs for. Playback may not work correctly.")))
2841     Цикл — for(int32 i=0; i<rg->Renditions.Num(); ++i)
2843       Объявляет — const int32 j = i<rg->CodecNamesFromStreamInf.Num() ? i : rg->CodecNamesFromStreamInf.Num()-1;
2844       Если (j < 0)
2846         Вызывает LogMessage(IInfoLog::ELevel::Verbose, FString::Printf(TEXT("Variant gives no codecs for rendition group. Playback may not work correctly.")))
2847         Выходит из ближайшего цикла или switch — break;
2849       Записывает в rg->Renditions[i].ParsedCodecFromStreamInf значение rg->ParsedCodecsFromStreamInf[j]
2850       Записывает в rg->Renditions[i].CodecNameFromStreamInf значение rg->CodecNamesFromStreamInf[j]
2852       Если (ng == 1)
2854         Вызывает rg->Renditions[i].ParsedCodecFromStreamInf.SetNumberOfChannels(rg->Renditions[i].Channels)
2855         Вызывает rg->Renditions[i].ParsedCodecFromStreamInf.SetSamplingRate(rg->Renditions[i].SampleRate)
```

<a id="sym-446174"></a>

## Electra::FPlaylistHandlerHLS::AssignCodecsToRenditions::__anon340cffb81202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 2752 · function

```
FMultiVariantPlaylistHLS::FRenditionGroup * Electra::FPlaylistHandlerHLS::AssignCodecsToRenditions::__anon340cffb81202(FMultiVariantPlaylistHLS::ERenditionGroupType InType, const FString& InName)
```

Лямбда AST · строки 2752–2762

```
2751 Захват лямбды — [mvp=InMultiVariantPlaylist]
2753 Операция — TArray<FMultiVariantPlaylistHLS::FRenditionGroup>& RenditionGroups(mvp->RenditionGroupsOfType[static_cast<int32>(InType)])
2754 Цикл — for(int32 i=0; i<RenditionGroups.Num(); ++i)
2756   Если (RenditionGroups[i].GroupID.Equals(InName))
2758     Возвращает &RenditionGroups[i]
2761 Возвращает nullptr
```

<a id="sym-446175"></a>

## Electra::FPlaylistHandlerHLS::CheckForMissingCodecs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 2862 · function

```
void Electra::FPlaylistHandlerHLS::CheckForMissingCodecs(TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InMultiVariantPlaylist)
```

AST · строки 2862–2879

```
2864 Цикл — for(int32 ns=0,nsMax=InMultiVariantPlaylist->InitialStreamInfs.Num(); ns<nsMax; ++ns)
2866   Объявляет — FMultiVariantPlaylistHLS::FStreamInf& si = InMultiVariantPlaylist->InitialStreamInfs[ns];
2867   Если (si.Codecs.IsEmpty())
2869     Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("Variant stream is missing the CODECS attribute. We pretend it to be \"avc1.640028,mp4a.40.2\". Playback may not work correctly.")))
2871     Вызывает si.Codecs.Emplace(TEXT("avc1.640028"))
2872     Вызывает si.ParsedCodecs.Emplace_GetRef().ParseFromRFC6381(si.Codecs.Last())
2873     Вызывает si.Codecs.Emplace(TEXT("mp4a.40.2"))
2874     Вызывает si.ParsedCodecs.Emplace_GetRef().ParseFromRFC6381(si.Codecs.Last())
2875     Записывает в si.NumVideoCodec значение 1
2876     Записывает в si.NumAudioCodec значение 1
```

<a id="sym-446176"></a>

## Electra::FPlaylistHandlerHLS::CheckForMissingResolution

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 2881 · function

```
void Electra::FPlaylistHandlerHLS::CheckForMissingResolution(TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InMultiVariantPlaylist)
```

AST · строки 2881–2925

```
2884 Объявляет — bool bHasMissingResolution = false;
2885 Цикл — for(int32 ns=0,nsMax=InMultiVariantPlaylist->InitialStreamInfs.Num(); ns<nsMax && !bHasMissingResolution; ++ns)
2887   Объявляет — FMultiVariantPlaylistHLS::FStreamInf& si = InMultiVariantPlaylist->InitialStreamInfs[ns];
2888   Обновляет bHasMissingResolution операцией |= с si.NumVideoCodec && si.ResolutionH <= 0
2890 Если (bHasMissingResolution)
2894   Объявляет — TArray<FMultiVariantPlaylistHLS::FStreamInf> VideoVariantStreams;
2895   Цикл — for(int32 ns=0,nsMax=InMultiVariantPlaylist->InitialStreamInfs.Num(); ns<nsMax; ++ns)
2897     Объявляет — FMultiVariantPlaylistHLS::FStreamInf& si = InMultiVariantPlaylist->InitialStreamInfs[ns];
2898     Если (si.NumVideoCodec && !VideoVariantStreams.ContainsByPredicate([bw=si.Bandwidth](const FMultiVariantPlaylistHLS::FStreamInf& e){return e.Bandwidth == bw;}))
2900       Вызывает VideoVariantStreams.Emplace(si)
2904   Вызывает VideoVariantStreams.Sort([](const FMultiVariantPlaylistHLS::FStreamInf& a, const FMultiVariantPlaylistHLS::FStreamInf& b) { return a.Bandwidth > b.Bandwidth; })
2905   Объявляет — static const int32 kCommonHeights[] = { 1080, 960, 720, 648, 540, 480, 360, 270 };
2911   Цикл — for(int32 vsi=0; vsi<VideoVariantStreams.Num(); ++vsi)
2913     Объявляет — const int32 Height = vsi < UE_ARRAY_COUNT(kCommonHeights) ? kCommonHeights[vsi] : kCommonHeights[UE_ARRAY_COUNT(kCommonHeights)-1];
2914     Цикл — for(int32 ns=0,nsMax=InMultiVariantPlaylist->InitialStreamInfs.Num(); ns<nsMax; ++ns)
2916       Объявляет — FMultiVariantPlaylistHLS::FStreamInf& si = InMultiVariantPlaylist->InitialStreamInfs[ns];
2917       Если (si.NumVideoCodec && si.Bandwidth == VideoVariantStreams[vsi].Bandwidth && si.ResolutionH <= 0)
2919         Записывает в si.ResolutionH значение Height
2920         Записывает в si.ResolutionW значение Align(Height * 16 / 9, 2)
```

<a id="sym-446177"></a>

## Electra::FPlaylistHandlerHLS::CheckForMissingResolution::__anon340cffb81302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 2898 · function

```
Electra::FPlaylistHandlerHLS::CheckForMissingResolution::__anon340cffb81302(const FMultiVariantPlaylistHLS::FStreamInf& e)
```

Лямбда AST · строки 2898–2898

```
2898 Захват лямбды — [bw=si.Bandwidth]
2898 Возвращает e.Bandwidth == bw
```

<a id="sym-446178"></a>

## Electra::FPlaylistHandlerHLS::CheckForMissingResolution::__anon340cffb81402

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 2904 · function

```
Electra::FPlaylistHandlerHLS::CheckForMissingResolution::__anon340cffb81402(const FMultiVariantPlaylistHLS::FStreamInf& a, const FMultiVariantPlaylistHLS::FStreamInf& b)
```

Лямбда AST · строки 2904–2904

```
2904 Захват лямбды — []
2904 Возвращает a.Bandwidth > b.Bandwidth
```

<a id="sym-446179"></a>

## Electra::FPlaylistHandlerHLS::CheckForScore

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 2927 · function

```
void Electra::FPlaylistHandlerHLS::CheckForScore(TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InMultiVariantPlaylist)
```

AST · строки 2927–2955

```
2941 Объявляет — int32 NumScores = 0;
2942 Цикл — for(int32 ns=0,nsMax=InMultiVariantPlaylist->InitialStreamInfs.Num(); ns<nsMax; ++ns)
2944   Обновляет NumScores операцией += с InMultiVariantPlaylist->InitialStreamInfs[ns].Score >= 0.0f ? 1 : 0
2947 Если (NumScores && NumScores != InMultiVariantPlaylist->InitialStreamInfs.Num())
2949   Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("Not all variant streams have a defined SCORE attribute. Ignoring the SCORE on all of them")))
2950   Цикл — for(int32 ns=0,nsMax=InMultiVariantPlaylist->InitialStreamInfs.Num(); ns<nsMax; ++ns)
2952     Записывает в InMultiVariantPlaylist->InitialStreamInfs[ns].Score значение -1.0f
```

<a id="sym-446180"></a>

## Electra::FPlaylistHandlerHLS::CheckForFallbackStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 2957 · function

```
void Electra::FPlaylistHandlerHLS::CheckForFallbackStreams(TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InMultiVariantPlaylist)
```

AST · строки 2957–3075

```
2959 Объявляет — auto UpdateHashStr = [](FSHA1& InOutHash, const FString& InString) { if (InString.Len()) InOutHash.UpdateWithString(*InString, InString.Len()); };
2960 Объявляет — auto UpdateHashI64 = [](FSHA1& InOutHash, const int64 InValue) { InOutHash.Update(reinterpret_cast<const uint8*>(&InValue), sizeof(InValue)); };
2961 Объявляет — TMultiMap<FString, int32> IdenticalAttributeMap;
2962 Цикл — for(int32 ns=0,nsMax=InMultiVariantPlaylist->InitialStreamInfs.Num(); ns<nsMax; ++ns)
2964   Объявляет — const FMultiVariantPlaylistHLS::FStreamInf& si = InMultiVariantPlaylist->InitialStreamInfs[ns];
2967   Объявляет — FSHA1 Hash;
2968   Объявляет — TArray<FString> SortedCodecsList(si.Codecs);
2969   Вызывает SortedCodecsList.Sort()
2970   Перебор — for(auto& It : SortedCodecsList)
2972     Вызывает UpdateHashStr(Hash, It)
2981   Вызывает UpdateHashStr(Hash, si.PathwayId)
2982   Вызывает UpdateHashI64(Hash, si.FrameRate.GetNumerator())
2983   Вызывает UpdateHashI64(Hash, (int64)si.FrameRate.GetDenominator())
2984   Вызывает UpdateHashI64(Hash, (int64)si.Bandwidth)
2985   Вызывает UpdateHashI64(Hash, (int64)si.ResolutionW)
2986   Вызывает UpdateHashI64(Hash, (int64)si.ResolutionH)
2987   Объявляет — FString HashValue = Hash.Finalize().ToString();
2988   Вызывает IdenticalAttributeMap.Emplace(MoveTemp(HashValue), ns)
2991 Объявляет — TArray<FString> KeyArray;
2992 Вызывает IdenticalAttributeMap.GetKeys(KeyArray)
2994 Если (KeyArray.Num() == IdenticalAttributeMap.Num())
2996   Завершает вызов без значения
2998 Объявляет — TMap<FString, int32> CountPerHash;
2999 Перебор — for(auto& kIt : KeyArray)
3001   Вызывает CountPerHash.Emplace(kIt, IdenticalAttributeMap.Num(kIt))
3003 Объявляет — TArray<int32> DifferentCounts;
3004 Перебор — for(auto& kIt : CountPerHash)
3006   Вызывает DifferentCounts.AddUnique(kIt.Value)
3009 Если (DifferentCounts.Num() > 1)
3012   Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("Some variant streams appear to have CDN fallbacks, but not all of them.")))
3018 Если (InMultiVariantPlaylist->ContentSteeringParams.bHaveContentSteering)
3020   Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("Assigning generated PATHWAY-ID to like variants in a playlist that uses content steering. This may have undesirable effects.")))
3023 Объявляет — TArray<int32> VariantIndicesToRemove;
3024 Цикл — for(int32 j=0; j<KeyArray.Num(); ++j)
3027   Объявляет — TArray<int32> VariantIndices;
3028   Цикл — for(auto it=IdenticalAttributeMap.CreateConstKeyIterator(KeyArray[j]); it; ++it)
3030     Вызывает VariantIndices.Add((*it).Value)
3033   Вызывает VariantIndices.Sort()
3037   Объявляет — TArray<int32> DuplicatesToRemove;
3038   Цикл — for(int32 i=1; i<VariantIndices.Num(); ++i)
3040     Объявляет — const FMultiVariantPlaylistHLS::FStreamInf& si0 = InMultiVariantPlaylist->InitialStreamInfs[VariantIndices[i-1]];
3041     Объявляет — const FMultiVariantPlaylistHLS::FStreamInf& si1 = InMultiVariantPlaylist->InitialStreamInfs[VariantIndices[i]];
3042     Если (si1.URI.Equals(si0.URI))
3045       Если (si1.VideoGroup.Equals(si0.VideoGroup) && si1.AudioGroup.Equals(si0.AudioGroup) && si1.SubtitleGroup.Equals(si0.SubtitleGroup))
3047         Вызывает DuplicatesToRemove.AddUnique(i)
3048         Вызывает VariantIndicesToRemove.AddUnique(VariantIndices[i])
3054   Объявляет — int32 CDN=0;
3055   Цикл — for(int32 i=0; i<VariantIndices.Num(); ++i)
3057     Если (DuplicatesToRemove.Contains(i))
3059       Переходит к следующей итерации — continue;
3061     Объявляет — FMultiVariantPlaylistHLS::FStreamInf& si = InMultiVariantPlaylist->InitialStreamInfs[VariantIndices[i]];
3064     Операция — ++CDN
3065     Записывает в si.PathwayId значение FString::Printf(TEXT("[CDN-%02d]"), CDN)
3069 Вызывает VariantIndicesToRemove.Sort()
3070 Цикл — for(int32 i=VariantIndicesToRemove.Num()-1; i>=0; --i)
3072   Вызывает InMultiVariantPlaylist->InitialStreamInfs.RemoveAt(VariantIndicesToRemove[i])
```

<a id="sym-446181"></a>

## Electra::FPlaylistHandlerHLS::CheckForFallbackStreams::__anon340cffb81502

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 2959 · function

```
Electra::FPlaylistHandlerHLS::CheckForFallbackStreams::__anon340cffb81502(FSHA1& InOutHash, const FString& InString)
```

Лямбда AST · строки 2959–2959

```
2959 Захват лямбды — []
2959 Если (InString.Len())
2959   Вызывает InOutHash.UpdateWithString(*InString, InString.Len())
```

<a id="sym-446182"></a>

## Electra::FPlaylistHandlerHLS::CheckForFallbackStreams::__anon340cffb81602

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.cpp, строка 2960 · function

```
Electra::FPlaylistHandlerHLS::CheckForFallbackStreams::__anon340cffb81602(FSHA1& InOutHash, const int64 InValue)
```

Лямбда AST · строки 2960–2960

```
2960 Захват лямбды — []
2960 Вызывает InOutHash.Update(reinterpret_cast<const uint8*>(&InValue), sizeof(InValue))
```

<a id="sym-446183"></a>

## Electra::IPlaylistHandlerHLS::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.h, строка 16 · prototype

```
TSharedPtrTS<IPlaylistReader> Electra::IPlaylistHandlerHLS::Create(IPlayerSessionServices * PlayerSessionServices)
```

[Разбор связанной реализации](symbols-0447.md#sym-446127)

<a id="sym-446184"></a>

## Electra::IPlaylistHandlerHLS::~IPlaylistHandlerHLS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHandlerHLS.h, строка 18 · prototype

```
Electra::IPlaylistHandlerHLS::~IPlaylistHandlerHLS()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446185"></a>

## Electra::FPlaylistParserHLS::Parse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 8 · function

```
FErrorDetail Electra::FPlaylistParserHLS::Parse(const FString & InM3U8,const FString & InEffectiveURL,const TArray<FElectraHTTPStreamHeader> & InResponseHeaders)
```

AST · строки 8–142

```
10 Записывает в PlaylistURL значение InEffectiveURL
11 Записывает в ResponseHeaders значение InResponseHeaders
12 Объявляет — FURL_RFC3986 UrlParser;
13 Вызывает UrlParser.Parse(InEffectiveURL)
14 Вызывает UrlParser.GetQueryParams(QueryParameters, true)
16 Объявляет — FErrorDetail Error;
17 Объявляет — StringHelpers::FStringIterator It(InM3U8);
18 Объявляет — EParseState State = EParseState::Begin;
19 Цикл с условием — while(SkipWhitespaceAndEOL(It))
21   Объявляет — const TCHAR* const Remainder = It.GetRemainder();
22   Выбор ветви — switch(State)
25     Ветка EParseState::Begin
27       Если (It.GetRemainingLength() > 7)
29         Если (FCString::Strncmp(Remainder, TEXT("#EXTM3U"), 7) != 0)
31           Вызывает Error.SetFacility(Facility::EFacility::HLSParser).SetCode(1).SetMessage(FString::Printf(TEXT("HLS playlist does not start with #EXTM3U")))
32           Возвращает Error
34         Иначе
36           Записывает в State значение EParseState::SearchEXT
37           Вызывает SkipUntilEOL(It)
40       Выходит из ближайшего цикла или switch — break;
43     Ветка EParseState::SearchEXT
46       Если (*Remainder == TCHAR('#'))
48         Если (It.GetRemainingLength() >= 4 && FCString::Strncmp(Remainder, TEXT("#EXT"), 4) != 0)
51           Вызывает SkipUntilEOL(It)
53         Иначе
55           Объявляет — EParseState NextState = ParseEXT(Error, It);
56           Если (NextState == EParseState::Failed)
58             Возвращает Error
60           Записывает в State значение NextState
63       Иначе
68         Объявляет — bool bExpecingURI = false;
69         Если (Elements.Num())
71           Объявляет — const int32 LastIdx = Elements.Num() - 1;
72           Цикл — for(int32 ne=LastIdx; ne>=0; --ne)
74             Если (Elements[ne]->Tag == EExtTag::EXTINF || Elements[ne]->Tag == EExtTag::EXT_X_STREAM_INF)
76               Если (Elements[ne]->URI.Value.IsEmpty())
78                 Записывает в bExpecingURI значение true
79                 Если (ne != LastIdx)
81                   Объявляет — auto URIElement(MoveTemp(Elements[ne]));
82                   Вызывает Elements.RemoveAt(ne)
83                   Вызывает Elements.Emplace(MoveTemp(URIElement))
86               Выходит из ближайшего цикла или switch — break;
90         Если (bExpecingURI)
92           Объявляет — int32 RemainingNow = It.GetRemainingLength();
95           Объявляет — const TCHAR* URIStr = It.GetRemainder();
96           Объявляет — int32 VarSubstDepth = 0;
97           Объявляет — const TCHAR* SubstStart = nullptr;
98           Объявляет — TArray<FString> Substitutions;
99           Цикл с условием — while(It && !IsNewline(It))
102             Если (*URIStr == TCHAR('{') && It.GetRemainingLength() && URIStr[1] == TCHAR('$'))
104               Если (VarSubstDepth)
106                 Вызывает Error.SetFacility(Facility::EFacility::HLSParser).SetCode(1).SetMessage(FString::Printf(TEXT("Found nested variable substitution in URI")))
107                 Возвращает Error
109               Операция — ++VarSubstDepth
110               Записывает в SubstStart значение URIStr
112             Иначе
112               Если (VarSubstDepth && *URIStr == TCHAR('}'))
114                 Вызывает Substitutions.Emplace(FString::ConstructFromPtrSize(SubstStart, URIStr+1 - SubstStart))
115                 Операция — --VarSubstDepth
116                 Записывает в SubstStart значение nullptr
118             Операция — ++URIStr
119             Операция — ++It
121           Объявляет — FString URL = FString::ConstructFromPtrSize(Remainder, RemainingNow - It.GetRemainingLength());
122           Если (URL.IsEmpty())
124             Вызывает Error.SetFacility(Facility::EFacility::HLSParser).SetCode(1).SetMessage(FString::Printf(TEXT("Empty URI line")))
125             Возвращает Error
127           Записывает в Elements.Last()->URI.Value значение MoveTemp(URL)
128           Записывает в Elements.Last()->URI.VariableSubstitutions значение MoveTemp(Substitutions)
130         Иначе
132           Вызывает Error.SetFacility(Facility::EFacility::HLSParser).SetCode(1).SetMessage(FString::Printf(TEXT("Found URI line where it was not expected")))
133           Возвращает Error
136       Выходит из ближайшего цикла или switch — break;
141 Возвращает Error
```

<a id="sym-446186"></a>

## Electra::FPlaylistParserHLS::ParseEXT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 144 · function

```
FPlaylistParserHLS::EParseState Electra::FPlaylistParserHLS::ParseEXT(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

AST · строки 144–197

```
146 Объявляет — auto IsTag = [](StringHelpers::FStringIterator& InOutIt, const TCHAR* InTag, int32 InTagLen) -> bool { bool bMatches = InOutIt.GetRemainingLength() >= InTagLen && FCString::Strncmp(InOutIt.GetRemainder() + 4, InTag + 4, InTagLen - 4) == 0; if (bMatches) { InOutIt += InTagLen; } return bMatches; };
158 Операция — #define TAGC(Tag) TEXT(Tag":"), sizeof(Tag)
159 Операция — #define TAGN(Tag) TEXT(Tag), sizeof(Tag)-1
160 Если (IsTag(InOutIt, TAGC("#EXTINF")))
160   Возвращает ParseEXTINF(OutErr, InOutIt)
161 Иначе
161   Если (IsTag(InOutIt, TAGC("#EXT-X-PLAYLIST-TYPE")))
161     Возвращает ParseEXT_X_PLAYLIST_TYPE(OutErr, InOutIt)
162   Иначе
162     Если (IsTag(InOutIt, TAGN("#EXT-X-ENDLIST")))
162       Возвращает ParseEXT_X_ENDLIST(OutErr, InOutIt)
163     Иначе
163       Если (IsTag(InOutIt, TAGC("#EXT-X-MEDIA")))
163         Возвращает ParseEXT_X_MEDIA(OutErr, InOutIt)
164       Иначе
164         Если (IsTag(InOutIt, TAGC("#EXT-X-TARGETDURATION")))
164           Возвращает ParseEXT_X_TARGETDURATION(OutErr, InOutIt)
165         Иначе
165           Если (IsTag(InOutIt, TAGC("#EXT-X-MEDIA-SEQUENCE")))
165             Возвращает ParseEXT_X_MEDIA_SEQUENCE(OutErr, InOutIt)
166           Иначе
166             Если (IsTag(InOutIt, TAGC("#EXT-X-DISCONTINUITY-SEQUENCE")))
166               Возвращает ParseEXT_X_DISCONTINUITY_SEQUENCE(OutErr, InOutIt)
167             Иначе
167               Если (IsTag(InOutIt, TAGC("#EXT-X-MAP")))
167                 Возвращает ParseEXT_X_MAP(OutErr, InOutIt)
168               Иначе
168                 Если (IsTag(InOutIt, TAGC("#EXT-X-PROGRAM-DATE-TIME")))
168                   Возвращает ParseEXT_X_PROGRAM_DATE_TIME(OutErr, InOutIt)
169                 Иначе
169                   Если (IsTag(InOutIt, TAGC("#EXT-X-STREAM-INF")))
169                     Возвращает ParseEXT_X_STREAM_INF(OutErr, InOutIt)
170                   Иначе
170                     Если (IsTag(InOutIt, TAGN("#EXT-X-DISCONTINUITY")))
170                       Возвращает ParseEXT_X_DISCONTINUITY(OutErr, InOutIt)
171                     Иначе
171                       Если (IsTag(InOutIt, TAGC("#EXT-X-BYTERANGE")))
171                         Возвращает ParseEXT_X_BYTERANGE(OutErr, InOutIt)
172                       Иначе
172                         Если (IsTag(InOutIt, TAGC("#EXT-X-KEY")))
172                           Возвращает ParseEXT_X_KEY(OutErr, InOutIt)
173                         Иначе
173                           Если (IsTag(InOutIt, TAGC("#EXT-X-START")))
173                             Возвращает ParseEXT_X_START(OutErr, InOutIt)
174                           Иначе
174                             Если (IsTag(InOutIt, TAGC("#EXT-X-DEFINE")))
174                               Возвращает ParseEXT_X_DEFINE(OutErr, InOutIt)
175                             Иначе
175                               Если (IsTag(InOutIt, TAGN("#EXT-X-GAP")))
175                                 Возвращает ParseEXT_X_GAP(OutErr, InOutIt)
176                               Иначе
176                                 Если (IsTag(InOutIt, TAGC("#EXT-X-SESSION-KEY")))
176                                   Возвращает ParseEXT_X_SESSION_KEY(OutErr, InOutIt)
177                                 Иначе
177                                   Если (IsTag(InOutIt, TAGC("#EXT-X-CONTENT-STEERING")))
177                                     Возвращает ParseEXT_X_CONTENT_STEERING(OutErr, InOutIt)
178                                   Иначе
178                                     Если (IsTag(InOutIt, TAGC("#EXT-X-SERVER-CONTROL")))
178                                       Возвращает ParseEXT_X_SERVER_CONTROL(OutErr, InOutIt)
179                                     Иначе
179                                       Если (IsTag(InOutIt, TAGC("#EXT-X-SESSION-DATA")))
179                                         Возвращает ParseEXT_X_SESSION_DATA(OutErr, InOutIt)
194                                       Иначе
194                                         Возвращает ParseEXTOther(OutErr, InOutIt)
195 Операция — #undef TAGN
196 Операция — #undef TAGC
```

<a id="sym-446187"></a>

## Electra::FPlaylistParserHLS::ParseEXT::__anond0f280270102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 147 · function

```
bool Electra::FPlaylistParserHLS::ParseEXT::__anond0f280270102(StringHelpers::FStringIterator& InOutIt, const TCHAR* InTag, int32 InTagLen)
```

Лямбда AST · строки 147–154

```
146 Захват лямбды — []
148 Объявляет — bool bMatches = InOutIt.GetRemainingLength() >= InTagLen && FCString::Strncmp(InOutIt.GetRemainder() + 4, InTag + 4, InTagLen - 4) == 0;
149 Если (bMatches)
151   Обновляет InOutIt операцией += с InTagLen
153 Возвращает bMatches
```

<a id="sym-446188"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_Common

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 199 · function

```
FPlaylistParserHLS::EParseState Electra::FPlaylistParserHLS::ParseEXT_X_Common(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt,EAttrType AttributeType,EExtTag InTag,EPlaylistTagType InTagType)
```

AST · строки 199–220

```
201 Объявляет — TUniquePtr<FElement> Element = MakeUnique<FElement>(InTag);
202 Обновляет bHaveMultiVariantTag операцией |= с InTagType == EPlaylistTagType::MultiVariantOnly
203 Обновляет bHaveVariantTag операцией |= с InTagType == EPlaylistTagType::VariantOnly
204 Если (AttributeType == EAttrType::List)
206   Если (!ParseAttributes(OutErr, Element, InOutIt))
208     Возвращает EParseState::Failed
211 Иначе
211   Если (AttributeType == EAttrType::Element)
213     Если (!ParseElementValue(OutErr, Element, InOutIt))
215       Возвращает EParseState::Failed
218 Вызывает Elements.Emplace(MoveTemp(Element))
219 Возвращает EParseState::SearchEXT
```

<a id="sym-446189"></a>

## Electra::FPlaylistParserHLS::ParseEXTOther

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 222 · function

```
FPlaylistParserHLS::EParseState Electra::FPlaylistParserHLS::ParseEXTOther(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

AST · строки 222–226

```
224 Вызывает SkipUntilEOL(InOutIt)
225 Возвращает EParseState::SearchEXT
```

<a id="sym-446190"></a>

## Electra::FPlaylistParserHLS::ParseEXTINF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 228 · function

```
FPlaylistParserHLS::EParseState Electra::FPlaylistParserHLS::ParseEXTINF(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

AST · строки 228–249

```
230 Объявляет — FAttribute Duration, Title;
231 Если (!ParseOneAttribute(OutErr, Duration.Value, Duration.bWasQuoted, nullptr, InOutIt))
233   Возвращает EParseState::Failed
235 Объявляет — const TCHAR* Remainder = InOutIt.GetRemainder();
236 Объявляет — int32 RemainingLength = InOutIt.GetRemainingLength();
237 Вызывает SkipUntilEOL(InOutIt)
238 Записывает в Title.Value значение FString::ConstructFromPtrSize(Remainder, RemainingLength - InOutIt.GetRemainingLength())
240 Объявляет — TUniquePtr<FElement> Element = MakeUnique<FElement>(EExtTag::EXTINF);
241 Записывает в bHaveVariantTag значение true
242 Записывает в Element->ElementValue значение MoveTemp(Duration)
243 Если (!Title.Value.IsEmpty())
245   Вызывает Element->AttributeList.Emplace(MoveTemp(Title))
247 Вызывает Elements.Emplace(MoveTemp(Element))
248 Возвращает EParseState::SearchEXT
```

<a id="sym-446191"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_PLAYLIST_TYPE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 251 · function

```
FPlaylistParserHLS::EParseState Electra::FPlaylistParserHLS::ParseEXT_X_PLAYLIST_TYPE(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

AST · строки 251–270

```
253 Объявляет — EParseState State = ParseEXT_X_Common(OutErr, InOutIt, EAttrType::Element, EExtTag::EXT_X_PLAYLIST_TYPE, EPlaylistTagType::VariantOnly);
254 Если (State != EParseState::Failed)
256   Если (Elements.Last()->ElementValue.GetValue().Equals(TEXT("VOD")))
258     Записывает в PlaylistType значение EPlaylistType::VOD
260   Иначе
260     Если (Elements.Last()->ElementValue.GetValue().Equals(TEXT("EVENT")))
262       Записывает в PlaylistType значение EPlaylistType::Event
264     Иначе
266       Записывает в PlaylistType значение EPlaylistType::Live
269 Возвращает State
```

<a id="sym-446192"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_ENDLIST

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 272 · function

```
FPlaylistParserHLS::EParseState Electra::FPlaylistParserHLS::ParseEXT_X_ENDLIST(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

AST · строки 272–276

```
274 Записывает в bHaveEndList значение true
275 Возвращает ParseEXT_X_Common(OutErr, InOutIt, EAttrType::None, EExtTag::EXT_X_ENDLIST, EPlaylistTagType::VariantOnly)
```

<a id="sym-446193"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_MEDIA

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 278 · function

```
FPlaylistParserHLS::EParseState Electra::FPlaylistParserHLS::ParseEXT_X_MEDIA(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

Возвращает результат ParseEXT_X_Common с аргументами OutErr, InOutIt, EAttrType::List, EExtTag::EXT_X_MEDIA, EPlaylistTagType::MultiVariantOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает ParseEXT_X_Common(OutErr, InOutIt, EAttrType::List, EExtTag::EXT_X_MEDIA, EPlaylistTagType::MultiVariantOnly)
```

<a id="sym-446194"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_TARGETDURATION

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 283 · function

```
FPlaylistParserHLS::EParseState Electra::FPlaylistParserHLS::ParseEXT_X_TARGETDURATION(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

Возвращает результат ParseEXT_X_Common с аргументами OutErr, InOutIt, EAttrType::Element, EExtTag::EXT_X_TARGETDURATION, EPlaylistTagType::VariantOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает ParseEXT_X_Common(OutErr, InOutIt, EAttrType::Element, EExtTag::EXT_X_TARGETDURATION, EPlaylistTagType::VariantOnly)
```

<a id="sym-446195"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_MEDIA_SEQUENCE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 288 · function

```
FPlaylistParserHLS::EParseState Electra::FPlaylistParserHLS::ParseEXT_X_MEDIA_SEQUENCE(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

Возвращает результат ParseEXT_X_Common с аргументами OutErr, InOutIt, EAttrType::Element, EExtTag::EXT_X_MEDIA_SEQUENCE, EPlaylistTagType::VariantOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–291

```
290 Возвращает ParseEXT_X_Common(OutErr, InOutIt, EAttrType::Element, EExtTag::EXT_X_MEDIA_SEQUENCE, EPlaylistTagType::VariantOnly)
```

<a id="sym-446196"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_DISCONTINUITY_SEQUENCE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 293 · function

```
FPlaylistParserHLS::EParseState Electra::FPlaylistParserHLS::ParseEXT_X_DISCONTINUITY_SEQUENCE(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

Возвращает результат ParseEXT_X_Common с аргументами OutErr, InOutIt, EAttrType::Element, EExtTag::EXT_X_DISCONTINUITY_SEQUENCE, EPlaylistTagType::VariantOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает ParseEXT_X_Common(OutErr, InOutIt, EAttrType::Element, EExtTag::EXT_X_DISCONTINUITY_SEQUENCE, EPlaylistTagType::VariantOnly)
```

<a id="sym-446197"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_MAP

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 298 · function

```
FPlaylistParserHLS::EParseState Electra::FPlaylistParserHLS::ParseEXT_X_MAP(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

Возвращает результат ParseEXT_X_Common с аргументами OutErr, InOutIt, EAttrType::List, EExtTag::EXT_X_MAP, EPlaylistTagType::VariantOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает ParseEXT_X_Common(OutErr, InOutIt, EAttrType::List, EExtTag::EXT_X_MAP, EPlaylistTagType::VariantOnly)
```

<a id="sym-446198"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_PROGRAM_DATE_TIME

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 303 · function

```
FPlaylistParserHLS::EParseState Electra::FPlaylistParserHLS::ParseEXT_X_PROGRAM_DATE_TIME(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

AST · строки 303–307

```
305 Записывает в bHaveProgramDateTime значение true
306 Возвращает ParseEXT_X_Common(OutErr, InOutIt, EAttrType::Element, EExtTag::EXT_X_PROGRAM_DATE_TIME, EPlaylistTagType::VariantOnly)
```

<a id="sym-446199"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_STREAM_INF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 309 · function

```
FPlaylistParserHLS::EParseState Electra::FPlaylistParserHLS::ParseEXT_X_STREAM_INF(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

AST · строки 309–321

```
311 Объявляет — const TCHAR * const LineStart = InOutIt.GetRemainder();
312 Объявляет — EParseState State = ParseEXT_X_Common(OutErr, InOutIt, EAttrType::List, EExtTag::EXT_X_STREAM_INF, EPlaylistTagType::MultiVariantOnly);
313 Если (State != EParseState::Failed)
317   Объявляет — const TCHAR * const LineEnd = InOutIt.GetRemainder();
318   Записывает в Elements.Last()->FullLineAfterTag значение FString::ConstructFromPtrSize(LineStart, LineEnd-LineStart)
320 Возвращает State
```

<a id="sym-446200"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_DISCONTINUITY

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 323 · function

```
FPlaylistParserHLS::EParseState Electra::FPlaylistParserHLS::ParseEXT_X_DISCONTINUITY(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

Возвращает результат ParseEXT_X_Common с аргументами OutErr, InOutIt, EAttrType::None, EExtTag::EXT_X_DISCONTINUITY, EPlaylistTagType::VariantOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–326

```
325 Возвращает ParseEXT_X_Common(OutErr, InOutIt, EAttrType::None, EExtTag::EXT_X_DISCONTINUITY, EPlaylistTagType::VariantOnly)
```

<a id="sym-446201"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_BYTERANGE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 328 · function

```
FPlaylistParserHLS::EParseState Electra::FPlaylistParserHLS::ParseEXT_X_BYTERANGE(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

Возвращает результат ParseEXT_X_Common с аргументами OutErr, InOutIt, EAttrType::Element, EExtTag::EXT_X_BYTERANGE, EPlaylistTagType::VariantOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
330 Возвращает ParseEXT_X_Common(OutErr, InOutIt, EAttrType::Element, EExtTag::EXT_X_BYTERANGE, EPlaylistTagType::VariantOnly)
```

<a id="sym-446202"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_KEY

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 333 · function

```
FPlaylistParserHLS::EParseState Electra::FPlaylistParserHLS::ParseEXT_X_KEY(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

Возвращает результат ParseEXT_X_Common с аргументами OutErr, InOutIt, EAttrType::List, EExtTag::EXT_X_KEY, EPlaylistTagType::VariantOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает ParseEXT_X_Common(OutErr, InOutIt, EAttrType::List, EExtTag::EXT_X_KEY, EPlaylistTagType::VariantOnly)
```

<a id="sym-446203"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_I_FRAME_STREAM_INF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 338 · function

```
FPlaylistParserHLS::EParseState Electra::FPlaylistParserHLS::ParseEXT_X_I_FRAME_STREAM_INF(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

Возвращает результат ParseEXT_X_Common с аргументами OutErr, InOutIt, EAttrType::List, EExtTag::EXT_X_I_FRAME_STREAM_INF, EPlaylistTagType::MultiVariantOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает ParseEXT_X_Common(OutErr, InOutIt, EAttrType::List, EExtTag::EXT_X_I_FRAME_STREAM_INF, EPlaylistTagType::MultiVariantOnly)
```

<a id="sym-446204"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_START

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 343 · function

```
FPlaylistParserHLS::EParseState Electra::FPlaylistParserHLS::ParseEXT_X_START(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

Возвращает результат ParseEXT_X_Common с аргументами OutErr, InOutIt, EAttrType::List, EExtTag::EXT_X_START, EPlaylistTagType::Either. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–346

```
345 Возвращает ParseEXT_X_Common(OutErr, InOutIt, EAttrType::List, EExtTag::EXT_X_START, EPlaylistTagType::Either)
```

<a id="sym-446205"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_DEFINE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 348 · function

```
FPlaylistParserHLS::EParseState Electra::FPlaylistParserHLS::ParseEXT_X_DEFINE(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

AST · строки 348–352

```
350 Записывает в bHaveDefine значение true
351 Возвращает ParseEXT_X_Common(OutErr, InOutIt, EAttrType::List, EExtTag::EXT_X_DEFINE, EPlaylistTagType::Either)
```

<a id="sym-446206"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_GAP

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 354 · function

```
FPlaylistParserHLS::EParseState Electra::FPlaylistParserHLS::ParseEXT_X_GAP(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

Возвращает результат ParseEXT_X_Common с аргументами OutErr, InOutIt, EAttrType::None, EExtTag::EXT_X_GAP, EPlaylistTagType::VariantOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–357

```
356 Возвращает ParseEXT_X_Common(OutErr, InOutIt, EAttrType::None, EExtTag::EXT_X_GAP, EPlaylistTagType::VariantOnly)
```

<a id="sym-446207"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_SESSION_KEY

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 359 · function

```
FPlaylistParserHLS::EParseState Electra::FPlaylistParserHLS::ParseEXT_X_SESSION_KEY(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

Возвращает результат ParseEXT_X_Common с аргументами OutErr, InOutIt, EAttrType::List, EExtTag::EXT_X_SESSION_KEY, EPlaylistTagType::MultiVariantOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–362

```
361 Возвращает ParseEXT_X_Common(OutErr, InOutIt, EAttrType::List, EExtTag::EXT_X_SESSION_KEY, EPlaylistTagType::MultiVariantOnly)
```

<a id="sym-446208"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_CONTENT_STEERING

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 364 · function

```
FPlaylistParserHLS::EParseState Electra::FPlaylistParserHLS::ParseEXT_X_CONTENT_STEERING(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

AST · строки 364–368

```
366 Записывает в bHaveContentSteering значение true
367 Возвращает ParseEXT_X_Common(OutErr, InOutIt, EAttrType::List, EExtTag::EXT_X_CONTENT_STEERING, EPlaylistTagType::MultiVariantOnly)
```

<a id="sym-446209"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_SERVER_CONTROL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 370 · function

```
FPlaylistParserHLS::EParseState Electra::FPlaylistParserHLS::ParseEXT_X_SERVER_CONTROL(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

Возвращает результат ParseEXT_X_Common с аргументами OutErr, InOutIt, EAttrType::List, EExtTag::EXT_X_SERVER_CONTROL, EPlaylistTagType::Either. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает ParseEXT_X_Common(OutErr, InOutIt, EAttrType::List, EExtTag::EXT_X_SERVER_CONTROL, EPlaylistTagType::Either)
```

<a id="sym-446210"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_SESSION_DATA

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 375 · function

```
FPlaylistParserHLS::EParseState Electra::FPlaylistParserHLS::ParseEXT_X_SESSION_DATA(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

Возвращает результат ParseEXT_X_Common с аргументами OutErr, InOutIt, EAttrType::List, EExtTag::EXT_X_SESSION_DATA, EPlaylistTagType::MultiVariantOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–378

```
377 Возвращает ParseEXT_X_Common(OutErr, InOutIt, EAttrType::List, EExtTag::EXT_X_SESSION_DATA, EPlaylistTagType::MultiVariantOnly)
```

<a id="sym-446211"></a>

## Electra::FPlaylistParserHLS::ParseOneAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 381 · function

```
bool Electra::FPlaylistParserHLS::ParseOneAttribute(FErrorDetail & OutErr,FString & OutValue,bool & bOutWasQuoted,TArray<FString> * OutSubstitutions,StringHelpers::FStringIterator & InOutIt)
```

AST · строки 381–488

```
383 Если (InOutIt)
385   Объявляет — const TCHAR* Remainder = InOutIt.GetRemainder();
386   Объявляет — int32 RemainingLength = InOutIt.GetRemainingLength();
387   Если (*Remainder != TCHAR('"'))
389     Записывает в bOutWasQuoted значение false
390     Объявляет — bool bIsHexValue = RemainingLength > 2 && Remainder[0] == TCHAR('0') && (Remainder[1] == TCHAR('x') || Remainder[1] == TCHAR('X'));
391     Объявляет — const TCHAR* Str = InOutIt.GetRemainder();
392     Объявляет — int32 VarSubstDepth = 0;
393     Объявляет — const TCHAR* SubstStart = nullptr;
394     Цикл с условием — while(InOutIt && !FChar::IsWhitespace(*InOutIt) && *InOutIt != TCHAR(','))
397       Если (bIsHexValue && *Str == TCHAR('{') && InOutIt.GetRemainingLength() && Str[1] == TCHAR('$'))
399         Если (VarSubstDepth)
401           Вызывает OutErr.SetFacility(Facility::EFacility::HLSParser).SetCode(1).SetMessage(FString::Printf(TEXT("Found nested variable substitution in hex value")))
402           Возвращает false
404         Операция — ++VarSubstDepth
405         Записывает в SubstStart значение Str
407       Иначе
407         Если (VarSubstDepth && *Str == TCHAR('}'))
409           Объявляет — FString SubstName = FString::ConstructFromPtrSize(SubstStart, Str+1 - SubstStart);
410           Операция — --VarSubstDepth
411           Записывает в SubstStart значение nullptr
412           Если (OutSubstitutions)
414             Вызывает OutSubstitutions->Emplace(MoveTemp(SubstName))
417       Операция — ++Str
419       Операция — ++InOutIt
421     Если (InOutIt && !IsNewline(InOutIt) && *InOutIt != TCHAR(','))
423       Вызывает OutErr.SetFacility(Facility::EFacility::HLSParser).SetCode(1).SetMessage(FString::Printf(TEXT("Failed to parse unquoted attribute value")))
424       Возвращает false
426     Записывает в OutValue значение FString::ConstructFromPtrSize(Remainder, RemainingLength - InOutIt.GetRemainingLength())
427     Если (*InOutIt == TCHAR(','))
429       Операция — ++InOutIt
432   Иначе
434     Записывает в bOutWasQuoted значение true
435     Операция — --RemainingLength
436     Операция — ++Remainder
437     Операция — ++InOutIt
438     Объявляет — const TCHAR* Str = InOutIt.GetRemainder();
439     Объявляет — int32 VarSubstDepth = 0;
440     Объявляет — const TCHAR* SubstStart = nullptr;
441     Цикл с условием — while(InOutIt && !IsNewline(InOutIt) && *InOutIt != TCHAR('"'))
444       Если (*Str == TCHAR('{') && InOutIt.GetRemainingLength() && Str[1] == TCHAR('$'))
446         Если (VarSubstDepth)
448           Вызывает OutErr.SetFacility(Facility::EFacility::HLSParser).SetCode(1).SetMessage(FString::Printf(TEXT("Found nested variable substitution in quoted string")))
449           Возвращает false
451         Операция — ++VarSubstDepth
452         Записывает в SubstStart значение Str
454       Иначе
454         Если (VarSubstDepth && *Str == TCHAR('}'))
456           Объявляет — FString SubstName = FString::ConstructFromPtrSize(SubstStart, Str+1 - SubstStart);
457           Операция — --VarSubstDepth
458           Записывает в SubstStart значение nullptr
459           Если (OutSubstitutions)
461             Вызывает OutSubstitutions->Emplace(MoveTemp(SubstName))
464       Операция — ++Str
466       Операция — ++InOutIt
469     Если (InOutIt && *InOutIt != TCHAR('"'))
471       Вызывает OutErr.SetFacility(Facility::EFacility::HLSParser).SetCode(1).SetMessage(FString::Printf(TEXT("Failed to parse quoted attribute value")))
472       Возвращает false
474     Записывает в OutValue значение FString::ConstructFromPtrSize(Remainder, RemainingLength - InOutIt.GetRemainingLength())
475     Если (*InOutIt == TCHAR('"'))
477       Операция — ++InOutIt
479     Вызывает SkipWhitespace(InOutIt)
480     Если (*InOutIt == TCHAR(','))
482       Операция — ++InOutIt
485   Вызывает SkipWhitespace(InOutIt)
487 Возвращает true
```

<a id="sym-446212"></a>

## Electra::FPlaylistParserHLS::ParseElementValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 491 · function

```
bool Electra::FPlaylistParserHLS::ParseElementValue(FErrorDetail & OutErr,TUniquePtr<FElement> & InOutElement,StringHelpers::FStringIterator & InOutIt)
```

AST · строки 491–505

```
493 Если (InOutIt)
495   Объявляет — FString Value;
496   Объявляет — bool bQuoted = false;
497   Если (!ParseOneAttribute(OutErr, Value, bQuoted, nullptr, InOutIt))
499     Возвращает false
501   Записывает в InOutElement->ElementValue.Value значение MoveTemp(Value)
502   Записывает в InOutElement->ElementValue.bWasQuoted значение bQuoted
504 Возвращает true
```

<a id="sym-446213"></a>

## Electra::FPlaylistParserHLS::ParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 507 · function

```
bool Electra::FPlaylistParserHLS::ParseAttributes(FErrorDetail & OutErr,TUniquePtr<FElement> & InOutElement,StringHelpers::FStringIterator & InOutIt)
```

AST · строки 507–559

```
509 Операция — enum class EWhat { Name, Value }
514 Объявляет — EWhat What = EWhat::Name;
515 Объявляет — FAttribute Attribute;
516 Цикл с условием — while(InOutIt)
518   Объявляет — const TCHAR* const Remainder = InOutIt.GetRemainder();
519   Объявляет — int32 RemainingLength = InOutIt.GetRemainingLength();
520   Если (What == EWhat::Name)
522     Если (IsNewline(InOutIt))
524       Возвращает true
526     Цикл с условием — while(InOutIt && ((*InOutIt >= TCHAR('A') && *InOutIt <= TCHAR('Z')) || (*InOutIt >= TCHAR('0') && *InOutIt <= TCHAR('9')) || *InOutIt == TCHAR('-')))
528       Операция — ++InOutIt
530     Записывает в Attribute.Name значение FString::ConstructFromPtrSize(Remainder, RemainingLength - InOutIt.GetRemainingLength())
531     Вызывает SkipWhitespace(InOutIt)
532     Если (*InOutIt != TCHAR('='))
534       Вызывает OutErr.SetFacility(Facility::EFacility::HLSParser).SetCode(1).SetMessage(FString::Printf(TEXT("Failed to parse attribute name")))
535       Возвращает false
537     Операция — ++InOutIt
538     Вызывает SkipWhitespace(InOutIt)
539     Если (!InOutIt || (InOutIt && IsNewline(InOutIt)))
541       Вызывает OutErr.SetFacility(Facility::EFacility::HLSParser).SetCode(1).SetMessage(FString::Printf(TEXT("Unexpected line end after attribute name")))
542       Возвращает false
544     Записывает в What значение EWhat::Value
546   Иначе
548     Если (!ParseOneAttribute(OutErr, Attribute.Value, Attribute.bWasQuoted, &Attribute.VariableSubstitutions, InOutIt))
550       Возвращает false
552     Обновляет InOutElement->bHaveDuplicateAttribute операцией |= с InOutElement->AttributeList.ContainsByPredicate([AttrName=Attribute.Name](const FAttribute& e){ return e.Name.Equals(AttrName); })
553     Вызывает InOutElement->AttributeList.Emplace(MoveTemp(Attribute))
554     Записывает в Attribute.bWasQuoted значение false
555     Записывает в What значение EWhat::Name
558 Возвращает true
```

<a id="sym-446214"></a>

## Electra::FPlaylistParserHLS::ParseAttributes::__anond0f280270202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 552 · function

```
Electra::FPlaylistParserHLS::ParseAttributes::__anond0f280270202(const FAttribute& e)
```

Лямбда AST · строки 552–552

```
552 Захват лямбды — [AttrName=Attribute.Name]
552 Возвращает e.Name.Equals(AttrName)
```

<a id="sym-446215"></a>

## Electra::FPlaylistParserHLS::Validate_EXT_X_DEFINE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 562 · function

```
bool Electra::FPlaylistParserHLS::Validate_EXT_X_DEFINE(FErrorDetail & OutError,const TUniquePtr<FElement> & InElement)
```

AST · строки 562–640

```
564 Объявляет — auto CheckValidName = [](const FString& InString) -> bool { for(StringHelpers::FStringIterator It(InString); It; ++It) { if (!((*It >= TCHAR('a') && *It <= TCHAR('z')) || (*It >= TCHAR('A') && *It <= TCHAR('Z')) || (*It >= TCHAR('0') && *It <= TCHAR('9')) || *It == TCHAR('-') || *It == TCHAR('_'))) { return false; } } return true; };
580 Объявляет — int32 NumName=0, NumImport=0, NumQueryParam=0, NumValue=0;
581 Объявляет — const TArray<FAttribute>& Attributes = InElement->AttributeList;
582 Цикл — for(int32 i=0; i<Attributes.Num(); ++i)
584   Если (Attributes[i].Name.Equals(TEXT("NAME")))
586     Операция — ++NumName
587     Если (!CheckValidName(Attributes[i].Value))
590       Записывает в NumName значение 100
591       Выходит из ближайшего цикла или switch — break;
594   Иначе
594     Если (Attributes[i].Name.Equals(TEXT("VALUE")))
596       Операция — ++NumValue
598     Иначе
598       Если (Attributes[i].Name.Equals(TEXT("IMPORT")))
600         Операция — ++NumImport
601         Если (!CheckValidName(Attributes[i].Value))
604           Записывает в NumImport значение 100
605           Выходит из ближайшего цикла или switch — break;
608       Иначе
608         Если (Attributes[i].Name.Equals(TEXT("QUERYPARAM")))
610           Операция — ++NumQueryParam
611           Если (!CheckValidName(Attributes[i].Value))
614             Записывает в NumQueryParam значение 100
615             Выходит из ближайшего цикла или switch — break;
618   Если (Attributes[i].VariableSubstitutions.Num())
620     Вызывает OutError.SetFacility(Facility::EFacility::HLSParser).SetCode(1).SetMessage(FString::Printf(TEXT("An EXT-X-DEFINE tag cannot use a variable substitution itself")))
621     Возвращает false
624 Если (NumName + NumImport + NumQueryParam != 1)
626   Вызывает OutError.SetFacility(Facility::EFacility::HLSParser).SetCode(1).SetMessage(FString::Printf(TEXT("Invalid EXT-X-DEFINE tag")))
627   Возвращает false
629 Если (NumImport && bHaveMultiVariantTag)
631   Вызывает OutError.SetFacility(Facility::EFacility::HLSParser).SetCode(1).SetMessage(FString::Printf(TEXT("Invalid EXT-X-DEFINE tag, IMPORT cannot appear in multi variant playlist")))
632   Возвращает false
634 Если (NumName && !NumValue)
636   Вызывает OutError.SetFacility(Facility::EFacility::HLSParser).SetCode(1).SetMessage(FString::Printf(TEXT("Invalid EXT-X-DEFINE tag, NAME also requires VALUE")))
637   Возвращает false
639 Возвращает true
```

<a id="sym-446216"></a>

## Electra::FPlaylistParserHLS::Validate_EXT_X_DEFINE::__anond0f280270302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.cpp, строка 565 · function

```
bool Electra::FPlaylistParserHLS::Validate_EXT_X_DEFINE::__anond0f280270302(const FString& InString)
```

Лямбда AST · строки 565–578

```
564 Захват лямбды — []
566 Цикл — for(StringHelpers::FStringIterator It(InString); It; ++It)
568   Если (!((*It >= TCHAR('a') && *It <= TCHAR('z')) || (*It >= TCHAR('A') && *It <= TCHAR('Z')) || (*It >= TCHAR('0') && *It <= TCHAR('9')) || *It == TCHAR('-') || *It == TCHAR('_')))
574     Возвращает false
577 Возвращает true
```

<a id="sym-446217"></a>

## Electra::FPlaylistParserHLS::FPlaylistParserHLS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 17 · prototype

```
Electra::FPlaylistParserHLS::FPlaylistParserHLS()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446218"></a>

## Electra::FPlaylistParserHLS::Parse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 18 · prototype

```
FErrorDetail Electra::FPlaylistParserHLS::Parse(const FString & InM3U8,const FString & InEffectiveURL,const TArray<FElectraHTTPStreamHeader> & InResponseHeaders)
```

[Разбор связанной реализации](symbols-0447.md#sym-446185)

<a id="sym-446219"></a>

## Electra::FPlaylistParserHLS::GetURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 27 · function

```
const FString & Electra::FPlaylistParserHLS::GetURL() const
```

Границы Ctags · строки 27–28

```
28 Возвращает PlaylistURL
```

<a id="sym-446220"></a>

## Electra::FPlaylistParserHLS::GetResponseHeaders

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 30 · function

```
const TArray<FElectraHTTPStreamHeader> & Electra::FPlaylistParserHLS::GetResponseHeaders() const
```

Границы Ctags · строки 30–31

```
31 Возвращает ResponseHeaders
```

<a id="sym-446221"></a>

## Electra::FPlaylistParserHLS::IsMultiVariantPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 33 · function

```
bool Electra::FPlaylistParserHLS::IsMultiVariantPlaylist() const
```

AST · строки 33–34

```
34 Возвращает bHaveMultiVariantTag
```

<a id="sym-446222"></a>

## Electra::FPlaylistParserHLS::IsVariantPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 36 · function

```
bool Electra::FPlaylistParserHLS::IsVariantPlaylist() const
```

AST · строки 36–37

```
37 Возвращает bHaveVariantTag
```

<a id="sym-446223"></a>

## Electra::FPlaylistParserHLS::GetPlaylistType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 39 · function

```
EPlaylistType Electra::FPlaylistParserHLS::GetPlaylistType() const
```

AST · строки 39–40

```
40 Возвращает PlaylistType
```

<a id="sym-446224"></a>

## Electra::FPlaylistParserHLS::HasEndList

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 42 · function

```
bool Electra::FPlaylistParserHLS::HasEndList() const
```

AST · строки 42–43

```
43 Возвращает bHaveEndList
```

<a id="sym-446225"></a>

## Electra::FPlaylistParserHLS::HasProgramDateTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 45 · function

```
bool Electra::FPlaylistParserHLS::HasProgramDateTime() const
```

AST · строки 45–46

```
46 Возвращает bHaveProgramDateTime
```

<a id="sym-446226"></a>

## Electra::FPlaylistParserHLS::UsesContentSteering

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 48 · function

```
bool Electra::FPlaylistParserHLS::UsesContentSteering() const
```

AST · строки 48–49

```
49 Возвращает bHaveContentSteering
```

<a id="sym-446227"></a>

## Electra::FPlaylistParserHLS::FVariableSubstitution::operator ==

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 89 · function

```
bool Electra::FPlaylistParserHLS::FVariableSubstitution::operator ==(const FString & InName) const
```

Возвращает результат Name.Equals с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–90

```
90 Возвращает Name.Equals(InName)
```

<a id="sym-446228"></a>

## Electra::FPlaylistParserHLS::FAttribute::GetValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 100 · function

```
const FString & Electra::FPlaylistParserHLS::FAttribute::GetValue() const
```

Границы Ctags · строки 100–103

```
102 Возвращает Value
```

<a id="sym-446229"></a>

## Electra::FPlaylistParserHLS::FAttribute::GetValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 104 · function

```
bool Electra::FPlaylistParserHLS::FAttribute::GetValue(FString & OutValue,const TArray<FPlaylistParserHLS::FVariableSubstitution> & InVariableValues) const
```

AST · строки 104–126

```
106 Если (VariableSubstitutions.IsEmpty())
108   Записывает в OutValue значение Value
109   Возвращает true
111 Иначе
113   Объявляет — FString v(Value);
114   Перебор — for(auto& It : VariableSubstitutions)
116     Объявляет — const FPlaylistParserHLS::FVariableSubstitution* SourceValue = InVariableValues.FindByKey(It);
117     Если (!SourceValue)
119       Возвращает false
121     Вызывает v.ReplaceInline(*It, *SourceValue->Value, ESearchCase::CaseSensitive)
123   Записывает в OutValue значение MoveTemp(v)
124   Возвращает true
```

<a id="sym-446230"></a>

## Electra::FPlaylistParserHLS::FElement::FElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 131 · function

```
Electra::FPlaylistParserHLS::FElement::FElement(EExtTag InTag)
```

AST · строки 131–131

```
131 Инициализирует — : Tag(InTag)
131 Пустое тело функции.
```

<a id="sym-446231"></a>

## Electra::FPlaylistParserHLS::FElement::GetAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 138 · function

```
const FAttribute * Electra::FPlaylistParserHLS::FElement::GetAttribute(const TCHAR * const InAttributeName)
```

AST · строки 138–148

```
140 Цикл — for(int32 i=0,iMax=AttributeList.Num(); i<iMax; ++i)
142   Если (AttributeList[i].Name.Equals(InAttributeName))
144     Возвращает &AttributeList[i]
147 Возвращает nullptr
```

<a id="sym-446232"></a>

## Electra::FPlaylistParserHLS::GetElements

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 151 · function

```
const TArray<TUniquePtr<FElement>> & Electra::FPlaylistParserHLS::GetElements() const
```

Границы Ctags · строки 151–152

```
152 Возвращает Elements
```

<a id="sym-446233"></a>

## Electra::FPlaylistParserHLS::GetQueryParam

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 154 · function

```
bool Electra::FPlaylistParserHLS::GetQueryParam(FString & OutValue,const FString & InParam) const
```

AST · строки 154–165

```
156 Перебор — for(auto &It : QueryParameters)
158   Если (It.Name.Equals(InParam))
160     Записывает в OutValue значение It.Value
161     Возвращает true
164 Возвращает false
```

<a id="sym-446234"></a>

## Electra::FPlaylistParserHLS::Validate_EXT_X_DEFINE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 168 · prototype

```
bool Electra::FPlaylistParserHLS::Validate_EXT_X_DEFINE(FErrorDetail & OutError,const TUniquePtr<FElement> & InElement)
```

[Разбор связанной реализации](symbols-0447.md#sym-446215)

Комментарий исходника

```
Validation methods
```

<a id="sym-446235"></a>

## Electra::FPlaylistParserHLS::IsNewline

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 171 · function

```
bool Electra::FPlaylistParserHLS::IsNewline(const StringHelpers::FStringIterator & InOutIt)
```

AST · строки 171–174

```
173 Возвращает *InOutIt == TCHAR('\n') || *InOutIt == TCHAR('\r')
```

<a id="sym-446236"></a>

## Electra::FPlaylistParserHLS::SkipWhitespace

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 175 · function

```
bool Electra::FPlaylistParserHLS::SkipWhitespace(StringHelpers::FStringIterator & InOutIt)
```

AST · строки 175–182

```
177 Цикл с условием — while(InOutIt && FChar::IsWhitespace(*InOutIt) && !IsNewline(InOutIt))
179   Операция — ++InOutIt
181 Возвращает !!InOutIt
```

<a id="sym-446237"></a>

## Electra::FPlaylistParserHLS::SkipWhitespaceAndEOL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 183 · function

```
bool Electra::FPlaylistParserHLS::SkipWhitespaceAndEOL(StringHelpers::FStringIterator & InOutIt)
```

AST · строки 183–190

```
185 Цикл с условием — while(InOutIt && FChar::IsWhitespace(*InOutIt))
187   Операция — ++InOutIt
189 Возвращает !!InOutIt
```

<a id="sym-446238"></a>

## Electra::FPlaylistParserHLS::SkipUntilEOL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 191 · function

```
bool Electra::FPlaylistParserHLS::SkipUntilEOL(StringHelpers::FStringIterator & InOutIt)
```

AST · строки 191–198

```
193 Цикл с условием — while(InOutIt && !IsNewline(InOutIt))
195   Операция — ++InOutIt
197 Возвращает !!InOutIt
```

<a id="sym-446239"></a>

## Electra::FPlaylistParserHLS::ParseEXT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 214 · prototype

```
EParseState Electra::FPlaylistParserHLS::ParseEXT(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446186)

<a id="sym-446240"></a>

## Electra::FPlaylistParserHLS::ParseEXTINF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 215 · prototype

```
EParseState Electra::FPlaylistParserHLS::ParseEXTINF(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446190)

<a id="sym-446241"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_PLAYLIST_TYPE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 216 · prototype

```
EParseState Electra::FPlaylistParserHLS::ParseEXT_X_PLAYLIST_TYPE(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446191)

<a id="sym-446242"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_ENDLIST

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 217 · prototype

```
EParseState Electra::FPlaylistParserHLS::ParseEXT_X_ENDLIST(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446192)

<a id="sym-446243"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_MEDIA

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 218 · prototype

```
EParseState Electra::FPlaylistParserHLS::ParseEXT_X_MEDIA(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446193)

<a id="sym-446244"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_TARGETDURATION

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 219 · prototype

```
EParseState Electra::FPlaylistParserHLS::ParseEXT_X_TARGETDURATION(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446194)

<a id="sym-446245"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_MEDIA_SEQUENCE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 220 · prototype

```
EParseState Electra::FPlaylistParserHLS::ParseEXT_X_MEDIA_SEQUENCE(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446195)

<a id="sym-446246"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_DISCONTINUITY_SEQUENCE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 221 · prototype

```
EParseState Electra::FPlaylistParserHLS::ParseEXT_X_DISCONTINUITY_SEQUENCE(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446196)

<a id="sym-446247"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_MAP

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 222 · prototype

```
EParseState Electra::FPlaylistParserHLS::ParseEXT_X_MAP(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446197)

<a id="sym-446248"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_PROGRAM_DATE_TIME

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 223 · prototype

```
EParseState Electra::FPlaylistParserHLS::ParseEXT_X_PROGRAM_DATE_TIME(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446198)

<a id="sym-446249"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_STREAM_INF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 224 · prototype

```
EParseState Electra::FPlaylistParserHLS::ParseEXT_X_STREAM_INF(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446199)

<a id="sym-446250"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_DISCONTINUITY

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 225 · prototype

```
EParseState Electra::FPlaylistParserHLS::ParseEXT_X_DISCONTINUITY(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446200)

<a id="sym-446251"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_BYTERANGE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 226 · prototype

```
EParseState Electra::FPlaylistParserHLS::ParseEXT_X_BYTERANGE(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446201)

<a id="sym-446252"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_KEY

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 227 · prototype

```
EParseState Electra::FPlaylistParserHLS::ParseEXT_X_KEY(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446202)

<a id="sym-446253"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_I_FRAME_STREAM_INF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 228 · prototype

```
EParseState Electra::FPlaylistParserHLS::ParseEXT_X_I_FRAME_STREAM_INF(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446203)

<a id="sym-446254"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_START

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 229 · prototype

```
EParseState Electra::FPlaylistParserHLS::ParseEXT_X_START(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446204)

<a id="sym-446255"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_DEFINE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 230 · prototype

```
EParseState Electra::FPlaylistParserHLS::ParseEXT_X_DEFINE(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446205)

<a id="sym-446256"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_GAP

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 231 · prototype

```
EParseState Electra::FPlaylistParserHLS::ParseEXT_X_GAP(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446206)

<a id="sym-446257"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_SESSION_KEY

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 232 · prototype

```
EParseState Electra::FPlaylistParserHLS::ParseEXT_X_SESSION_KEY(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446207)

<a id="sym-446258"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_CONTENT_STEERING

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 233 · prototype

```
EParseState Electra::FPlaylistParserHLS::ParseEXT_X_CONTENT_STEERING(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446208)

<a id="sym-446259"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_SERVER_CONTROL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 234 · prototype

```
EParseState Electra::FPlaylistParserHLS::ParseEXT_X_SERVER_CONTROL(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446209)

<a id="sym-446260"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_SESSION_DATA

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 235 · prototype

```
EParseState Electra::FPlaylistParserHLS::ParseEXT_X_SESSION_DATA(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446210)

<a id="sym-446261"></a>

## Electra::FPlaylistParserHLS::ParseEXTOther

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 236 · prototype

```
EParseState Electra::FPlaylistParserHLS::ParseEXTOther(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446189)

<a id="sym-446262"></a>

## Electra::FPlaylistParserHLS::ParseEXT_X_Common

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 243 · prototype

```
EParseState Electra::FPlaylistParserHLS::ParseEXT_X_Common(FErrorDetail & OutErr,StringHelpers::FStringIterator & InOutIt,EAttrType AttributeType,EExtTag InTag,EPlaylistTagType InTagType)
```

[Разбор связанной реализации](symbols-0447.md#sym-446188)

<a id="sym-446263"></a>

## Electra::FPlaylistParserHLS::ParseOneAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 245 · prototype

```
bool Electra::FPlaylistParserHLS::ParseOneAttribute(FErrorDetail & OutErr,FString & OutValue,bool & bOutWasQuoted,TArray<FString> * OutSubstitutions,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446211)

<a id="sym-446264"></a>

## Electra::FPlaylistParserHLS::ParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 246 · prototype

```
bool Electra::FPlaylistParserHLS::ParseAttributes(FErrorDetail & OutErr,TUniquePtr<FElement> & InOutElement,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446213)

<a id="sym-446265"></a>

## Electra::FPlaylistParserHLS::ParseElementValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistParserHLS.h, строка 247 · prototype

```
bool Electra::FPlaylistParserHLS::ParseElementValue(FErrorDetail & OutErr,TUniquePtr<FElement> & InOutElement,StringHelpers::FStringIterator & InOutIt)
```

[Разбор связанной реализации](symbols-0447.md#sym-446212)

<a id="sym-446266"></a>

## Electra::FPlayStartOptions::FPlayStartOptions

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 33 · function

```
Electra::FPlayStartOptions::FPlayStartOptions()
```

AST · строки 33–37

```
35 Записывает в PlaybackRange.Start значение FTimeValue::GetZero()
36 Записывает в PlaybackRange.End значение FTimeValue::GetPositiveInfinity()
```

<a id="sym-446267"></a>

## Electra::FLowLatencyDescriptor::GetLatencyMin

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 65 · function

```
FTimeValue Electra::FLowLatencyDescriptor::GetLatencyMin() const
```

AST · строки 65–66

```
66 Возвращает Latency.Min
```

<a id="sym-446268"></a>

## Electra::FLowLatencyDescriptor::GetLatencyMax

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 67 · function

```
FTimeValue Electra::FLowLatencyDescriptor::GetLatencyMax() const
```

AST · строки 67–68

```
68 Возвращает Latency.Max
```

<a id="sym-446269"></a>

## Electra::FLowLatencyDescriptor::GetLatencyTarget

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 69 · function

```
FTimeValue Electra::FLowLatencyDescriptor::GetLatencyTarget() const
```

AST · строки 69–70

```
70 Возвращает Latency.Target
```

<a id="sym-446270"></a>

## Electra::FLowLatencyDescriptor::GetPlayrateMin

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 71 · function

```
FTimeValue Electra::FLowLatencyDescriptor::GetPlayrateMin() const
```

AST · строки 71–72

```
72 Возвращает PlayRate.Min
```

<a id="sym-446271"></a>

## Electra::FLowLatencyDescriptor::GetPlayrateMax

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 73 · function

```
FTimeValue Electra::FLowLatencyDescriptor::GetPlayrateMax() const
```

AST · строки 73–74

```
74 Возвращает PlayRate.Max
```

<a id="sym-446272"></a>

## Electra::IProducerReferenceTimeInfo::GetWallclockTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 84 · prototype

```
FTimeValue Electra::IProducerReferenceTimeInfo::GetWallclockTime() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446273"></a>

## Electra::IProducerReferenceTimeInfo::GetPresentationTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 85 · prototype

```
uint64 Electra::IProducerReferenceTimeInfo::GetPresentationTime() const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446274"></a>

## Electra::IProducerReferenceTimeInfo::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 86 · prototype

```
uint32 Electra::IProducerReferenceTimeInfo::GetID() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446275"></a>

## Electra::IProducerReferenceTimeInfo::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 87 · prototype

```
EType Electra::IProducerReferenceTimeInfo::GetType() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446276"></a>

## Electra::IProducerReferenceTimeInfo::GetIsInband

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 88 · prototype

```
bool Electra::IProducerReferenceTimeInfo::GetIsInband() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446277"></a>

## Electra::IStreamSegment::~IStreamSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 96 · prototype

```
Electra::IStreamSegment::~IStreamSegment()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446278"></a>

## Electra::IStreamSegment::SetPlaybackSequenceID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 102 · prototype

```
void Electra::IStreamSegment::SetPlaybackSequenceID(uint32 PlaybackSequenceID)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446279"></a>

## Electra::IStreamSegment::GetPlaybackSequenceID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 106 · prototype

```
uint32 Electra::IStreamSegment::GetPlaybackSequenceID() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446280"></a>

## Electra::IStreamSegment::SetExecutionDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 108 · prototype

```
void Electra::IStreamSegment::SetExecutionDelay(const FTimeValue & UTCNow,const FTimeValue & ExecutionDelay)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446281"></a>

## Electra::IStreamSegment::GetExecuteAtUTCTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 110 · prototype

```
FTimeValue Electra::IStreamSegment::GetExecuteAtUTCTime() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446282"></a>

## Electra::IStreamSegment::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 112 · prototype

```
EStreamType Electra::IStreamSegment::GetType() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446283"></a>

## Electra::IStreamSegment::GetDependentStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 117 · prototype

```
void Electra::IStreamSegment::GetDependentStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutDependentStreams) const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446284"></a>

## Electra::IStreamSegment::GetRequestedStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 123 · prototype

```
void Electra::IStreamSegment::GetRequestedStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutRequestedStreams)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446285"></a>

## Electra::IStreamSegment::GetEndedStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 128 · prototype

```
void Electra::IStreamSegment::GetEndedStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutAlreadyEndedStreams)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446286"></a>

## Electra::IStreamSegment::GetFirstPTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 133 · prototype

```
FTimeValue Electra::IStreamSegment::GetFirstPTS() const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446287"></a>

## Electra::IStreamSegment::GetTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 138 · prototype

```
FTimeRange Electra::IStreamSegment::GetTimeRange() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446288"></a>

## Electra::IStreamSegment::GetQualityIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 140 · prototype

```
int32 Electra::IStreamSegment::GetQualityIndex() const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446289"></a>

## Electra::IStreamSegment::GetBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 141 · prototype

```
int32 Electra::IStreamSegment::GetBitrate() const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446290"></a>

## Electra::IStreamSegment::GetDownloadStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 143 · prototype

```
void Electra::IStreamSegment::GetDownloadStats(Metrics::FSegmentDownloadStats & OutStats) const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446291"></a>

## Electra::IStreamSegment::GetStartupDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 145 · prototype

```
bool Electra::IStreamSegment::GetStartupDelay(FTimeValue & OutStartTime,FTimeValue & OutTimeIntoSegment,FTimeValue & OutSegmentDuration) const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446292"></a>

## Electra::IManifest::FResult::FResult

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 188 · function

```
Electra::IManifest::FResult::FResult(EType InType=EType::NotFound)
```

AST · строки 188–191

```
189 Инициализирует — : Type(InType)
190 Пустое тело функции.
```

<a id="sym-446293"></a>

## Electra::IManifest::FResult::RetryAfterMilliseconds

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 192 · function

```
FResult & Electra::IManifest::FResult::RetryAfterMilliseconds(int32 Milliseconds)
```

Границы Ctags · строки 192–197

```
194 Записывает в Type значение EType::TryAgainLater
195 Записывает в RetryAgainAtTime значение MEDIAutcTime::Current() + FTimeValue().SetFromMilliseconds(Milliseconds)
196 Возвращает *this
```

<a id="sym-446294"></a>

## Electra::IManifest::FResult::RetryAfter

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 198 · function

```
FResult & Electra::IManifest::FResult::RetryAfter(const FTimeValue & InAfter)
```

Границы Ctags · строки 198–206

```
200 Если (InAfter.IsValid())
202   Записывает в Type значение EType::TryAgainLater
203   Записывает в RetryAgainAtTime значение MEDIAutcTime::Current() + InAfter
205 Возвращает *this
```

<a id="sym-446295"></a>

## Electra::IManifest::FResult::SetErrorDetail

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 207 · function

```
FResult & Electra::IManifest::FResult::SetErrorDetail(const FErrorDetail & InErrorDetail)
```

Границы Ctags · строки 207–211

```
209 Записывает в ErrorDetail значение InErrorDetail
210 Возвращает *this
```

<a id="sym-446296"></a>

## Electra::IManifest::FResult::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 212 · function

```
EType Electra::IManifest::FResult::GetType() const
```

AST · строки 212–215

```
214 Возвращает Type
```

<a id="sym-446297"></a>

## Electra::IManifest::FResult::IsSuccess

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 216 · function

```
bool Electra::IManifest::FResult::IsSuccess() const
```

AST · строки 216–219

```
218 Возвращает GetType() == EType::Found
```

<a id="sym-446298"></a>

## Electra::IManifest::FResult::GetRetryAgainAtTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 220 · function

```
const FTimeValue & Electra::IManifest::FResult::GetRetryAgainAtTime() const
```

Границы Ctags · строки 220–223

```
222 Возвращает RetryAgainAtTime
```

<a id="sym-446299"></a>

## Electra::IManifest::FResult::GetErrorDetail

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 224 · function

```
const FErrorDetail & Electra::IManifest::FResult::GetErrorDetail() const
```

Границы Ctags · строки 224–227

```
226 Возвращает ErrorDetail
```

<a id="sym-446300"></a>

## Electra::IManifest::FResult::GetTypeName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 228 · function

```
const TCHAR * Electra::IManifest::FResult::GetTypeName(EType s)
```

AST · строки 228–265

```
230 Выбор ветви — switch(s)
232   Ветка EType::Found
234     Возвращает TEXT("Found")
236   Ветка EType::NotFound
238     Возвращает TEXT("Not found")
240   Ветка EType::PastEOS
242     Возвращает TEXT("Behind EOF")
244   Ветка EType::BeforeStart
246     Возвращает TEXT("Before start")
248   Ветка EType::TryAgainLater
250     Возвращает TEXT("Try again later")
252   Ветка EType::NotLoaded
254     Возвращает TEXT("Not loaded")
256   Ветка EType::Error
258     Возвращает TEXT("Error")
260   Ветка default
262     Возвращает TEXT("undefined")
```

<a id="sym-446301"></a>

## Electra::IManifest::~IManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 274 · prototype

```
Electra::IManifest::~IManifest()
```

Явное объявление · строки 274–274

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446302"></a>

## Electra::IManifest::GetMediaFormatType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 281 · prototype

```
EMediaFormatType Electra::IManifest::GetMediaFormatType() const
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446303"></a>

## Electra::IManifest::ReloadsPlaylistPeriodically

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 283 · prototype

```
bool Electra::IManifest::ReloadsPlaylistPeriodically() const
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446304"></a>

## Electra::IManifest::SupportsMultipleTracksPerKind

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 285 · prototype

```
bool Electra::IManifest::SupportsMultipleTracksPerKind() const
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446305"></a>

## Electra::IManifest::OrderOfTracksCanChangeDynamically

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 287 · prototype

```
bool Electra::IManifest::OrderOfTracksCanChangeDynamically() const
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446306"></a>

## Electra::IManifest::GetPresentationType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 290 · prototype

```
EType Electra::IManifest::GetPresentationType() const
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446307"></a>

## Electra::IManifest::GetReplayType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 293 · prototype

```
EReplayEventType Electra::IManifest::GetReplayType() const
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446308"></a>

## Electra::IManifest::GetLowLatencyDescriptor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 296 · prototype

```
TSharedPtrTS<const FLowLatencyDescriptor> Electra::IManifest::GetLowLatencyDescriptor() const
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446309"></a>

## Electra::IManifest::CalculateCurrentLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 299 · prototype

```
FTimeValue Electra::IManifest::CalculateCurrentLiveLatency(const FTimeValue & InCurrentPlaybackPosition,const FTimeValue & InEncoderLatency,bool bViaLatencyElement) const
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446310"></a>

## Electra::IManifest::GetAnchorTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 314 · prototype

```
FTimeValue Electra::IManifest::GetAnchorTime() const
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446311"></a>

## Electra::IManifest::GetTotalTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 322 · prototype

```
FTimeRange Electra::IManifest::GetTotalTimeRange() const
```

Явное объявление · строки 322–322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446312"></a>

## Electra::IManifest::GetSeekableTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 331 · prototype

```
FTimeRange Electra::IManifest::GetSeekableTimeRange() const
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446313"></a>

## Electra::IManifest::GetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 355 · prototype

```
FTimeRange Electra::IManifest::GetPlaybackRange(EPlaybackRangeType InRangeType) const
```

Явное объявление · строки 355–355

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446314"></a>

## Electra::IManifest::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 364 · prototype

```
FTimeValue Electra::IManifest::GetDuration() const
```

Явное объявление · строки 364–364

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446315"></a>

## Electra::IManifest::GetDefaultStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 370 · prototype

```
FTimeValue Electra::IManifest::GetDefaultStartTime() const
```

Явное объявление · строки 370–370

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446316"></a>

## Electra::IManifest::ClearDefaultStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 375 · prototype

```
void Electra::IManifest::ClearDefaultStartTime()
```

Явное объявление · строки 375–375

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446317"></a>

## Electra::IManifest::GetDefaultEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 381 · prototype

```
FTimeValue Electra::IManifest::GetDefaultEndTime() const
```

Явное объявление · строки 381–381

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446318"></a>

## Electra::IManifest::ClearDefaultEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 386 · prototype

```
void Electra::IManifest::ClearDefaultEndTime()
```

Явное объявление · строки 386–386

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446319"></a>

## Electra::IManifest::GetTrackMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 389 · prototype

```
void Electra::IManifest::GetTrackMetadata(TArray<FTrackMetadata> & OutMetadata,EStreamType StreamType) const
```

Явное объявление · строки 389–389

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446320"></a>

## Electra::IManifest::UpdateRunningMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 392 · prototype

```
void Electra::IManifest::UpdateRunningMetaData(TSharedPtrTS<FMetadataParser> InUpdatedMetaData)
```

Явное объявление · строки 392–392

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446321"></a>

## Electra::IManifest::GetMinBufferTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 395 · prototype

```
FTimeValue Electra::IManifest::GetMinBufferTime() const
```

Явное объявление · строки 395–395

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446322"></a>

## Electra::IManifest::GetProducerReferenceTimeInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 398 · prototype

```
TSharedPtrTS<IProducerReferenceTimeInfo> Electra::IManifest::GetProducerReferenceTimeInfo(int64 ID) const
```

Явное объявление · строки 398–398

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446323"></a>

## Electra::IManifest::GetDesiredLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 400 · prototype

```
FTimeValue Electra::IManifest::GetDesiredLiveLatency() const
```

Явное объявление · строки 400–400

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446324"></a>

## Electra::IManifest::GetLiveEdgePlayMode

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 411 · prototype

```
ELiveEdgePlayMode Electra::IManifest::GetLiveEdgePlayMode() const
```

Явное объявление · строки 411–411

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446325"></a>

## Electra::IManifest::GetPossiblePlaybackRates

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 419 · prototype

```
TRangeSet<double> Electra::IManifest::GetPossiblePlaybackRates(EPlayRateType InForType) const
```

Явное объявление · строки 419–419

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446326"></a>

## Electra::IManifest::UpdateDynamicRefetchCounter

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 424 · prototype

```
void Electra::IManifest::UpdateDynamicRefetchCounter()
```

Явное объявление · строки 424–424

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446327"></a>

## Electra::IManifest::PrepareForLooping

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 431 · prototype

```
void Electra::IManifest::PrepareForLooping(int32 InNumLoopsToAdd)
```

Явное объявление · строки 431–431

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446328"></a>

## Electra::IManifest::TriggerClockSync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 438 · prototype

```
void Electra::IManifest::TriggerClockSync(EClockSyncType InClockSyncType)
```

Явное объявление · строки 438–438

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446329"></a>

## Electra::IManifest::TriggerPlaylistRefresh

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 440 · prototype

```
void Electra::IManifest::TriggerPlaylistRefresh()
```

Явное объявление · строки 440–440

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446330"></a>

## Electra::IManifest::ReachedStableBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 442 · prototype

```
void Electra::IManifest::ReachedStableBuffer()
```

Явное объявление · строки 442–442

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446331"></a>

## Electra::IManifest::CreateStreamReaderHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 448 · prototype

```
IStreamReader * Electra::IManifest::CreateStreamReaderHandler()
```

Явное объявление · строки 448–448

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446332"></a>

## Electra::IManifest::IPlayPeriod::~IPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 458 · prototype

```
Electra::IManifest::IPlayPeriod::~IPlayPeriod()
```

Явное объявление · строки 458–458

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446333"></a>

## Electra::IManifest::IPlayPeriod::SetStreamPreferences

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 460 · prototype

```
void Electra::IManifest::IPlayPeriod::SetStreamPreferences(EStreamType ForStreamType,const FStreamSelectionAttributes & StreamAttributes)
```

Явное объявление · строки 460–460

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446334"></a>

## Electra::IManifest::IPlayPeriod::GetReadyState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 470 · prototype

```
EReadyState Electra::IManifest::IPlayPeriod::GetReadyState()
```

Явное объявление · строки 470–470

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446335"></a>

## Electra::IManifest::IPlayPeriod::Load

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 471 · prototype

```
void Electra::IManifest::IPlayPeriod::Load()
```

Явное объявление · строки 471–471

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446336"></a>

## Electra::IManifest::IPlayPeriod::PrepareForPlay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 472 · prototype

```
void Electra::IManifest::IPlayPeriod::PrepareForPlay()
```

Явное объявление · строки 472–472

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446337"></a>

## Electra::IManifest::IPlayPeriod::GetDefaultStartingBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 475 · prototype

```
int64 Electra::IManifest::IPlayPeriod::GetDefaultStartingBitrate() const
```

Явное объявление · строки 475–475

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446338"></a>

## Electra::IManifest::IPlayPeriod::GetSelectedStreamBufferSourceInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 483 · prototype

```
TSharedPtrTS<FBufferSourceInfo> Electra::IManifest::IPlayPeriod::GetSelectedStreamBufferSourceInfo(EStreamType StreamType)
```

Явное объявление · строки 483–483

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446339"></a>

## Electra::IManifest::IPlayPeriod::GetSelectedAdaptationSetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 485 · prototype

```
FString Electra::IManifest::IPlayPeriod::GetSelectedAdaptationSetID(EStreamType StreamType)
```

Явное объявление · строки 485–485

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446340"></a>

## Electra::IManifest::IPlayPeriod::ChangeTrackStreamPreference

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 503 · prototype

```
ETrackChangeResult Electra::IManifest::IPlayPeriod::ChangeTrackStreamPreference(EStreamType ForStreamType,const FStreamSelectionAttributes & StreamAttributes)
```

Явное объявление · строки 503–503

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446341"></a>

## Electra::IManifest::IPlayPeriod::GetMediaAsset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 510 · prototype

```
TSharedPtrTS<ITimelineMediaAsset> Electra::IManifest::IPlayPeriod::GetMediaAsset() const
```

Явное объявление · строки 510–510

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446342"></a>

## Electra::IManifest::IPlayPeriod::SelectStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 518 · prototype

```
void Electra::IManifest::IPlayPeriod::SelectStream(const FString & AdaptationSetID,const FString & RepresentationID,int32 QualityIndex,int32 MaxQualityIndex)
```

Явное объявление · строки 518–518

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446343"></a>

## Electra::IManifest::IPlayPeriod::TriggerInitSegmentPreload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 530 · prototype

```
void Electra::IManifest::IPlayPeriod::TriggerInitSegmentPreload(const TArray<FInitSegmentPreload> & InitSegmentsToPreload)
```

Явное объявление · строки 530–530

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446344"></a>

## Electra::IManifest::IPlayPeriod::GetStartingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 543 · prototype

```
FResult Electra::IManifest::IPlayPeriod::GetStartingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

Явное объявление · строки 543–543

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446345"></a>

## Electra::IManifest::IPlayPeriod::GetContinuationSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 550 · prototype

```
FResult Electra::IManifest::IPlayPeriod::GetContinuationSegment(TSharedPtrTS<IStreamSegment> & OutSegment,EStreamType StreamType,const FPlayerSequenceState & SequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

Явное объявление · строки 550–550

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446346"></a>

## Electra::IManifest::IPlayPeriod::GetLoopingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 563 · prototype

```
FResult Electra::IManifest::IPlayPeriod::GetLoopingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

Явное объявление · строки 563–563

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446347"></a>

## Electra::IManifest::IPlayPeriod::GetNextSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 574 · prototype

```
FResult Electra::IManifest::IPlayPeriod::GetNextSegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options)
```

Явное объявление · строки 574–574

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446348"></a>

## Electra::IManifest::IPlayPeriod::GetRetrySegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 586 · prototype

```
FResult Electra::IManifest::IPlayPeriod::GetRetrySegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options,bool bReplaceWithFillerData)
```

Явное объявление · строки 586–586

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446349"></a>

## Electra::IManifest::IPlayPeriod::IncreaseSegmentFetchDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 594 · prototype

```
void Electra::IManifest::IPlayPeriod::IncreaseSegmentFetchDelay(const FTimeValue & IncreaseAmount)
```

Явное объявление · строки 594–594

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446350"></a>

## Electra::IManifest::IPlayPeriod::GetAverageSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 599 · prototype

```
void Electra::IManifest::IPlayPeriod::GetAverageSegmentDuration(FTimeValue & OutAverageSegmentDuration,const FString & AdaptationSetID,const FString & RepresentationID)
```

Явное объявление · строки 599–599

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446351"></a>

## Electra::IManifest::FindPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 603 · prototype

```
FResult Electra::IManifest::FindPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

Явное объявление · строки 603–603

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446352"></a>

## Electra::IManifest::FindNextPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 606 · prototype

```
FResult Electra::IManifest::FindNextPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,TSharedPtrTS<const IStreamSegment> CurrentSegment)
```

Явное объявление · строки 606–606

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446353"></a>

## Electra::FPlaylistMetadataUpdateMessage::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 616 · function

```
TSharedPtrTS<IPlayerMessage> Electra::FPlaylistMetadataUpdateMessage::Create(FTimeValue InValidFrom,TSharedPtrTS<FMetadataParser> InMetadata,bool bInTriggerInternalRefresh)
```

AST · строки 616–620

```
618 Объявляет — TSharedPtrTS<FPlaylistMetadataUpdateMessage> p(new FPlaylistMetadataUpdateMessage(InValidFrom, InMetadata, bInTriggerInternalRefresh));
619 Возвращает p
```

<a id="sym-446354"></a>

## Electra::FPlaylistMetadataUpdateMessage::Type

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 622 · function

```
const FString & Electra::FPlaylistMetadataUpdateMessage::Type()
```

Границы Ctags · строки 622–626

```
624 Объявляет — static FString TypeName("PlaylistMetadataUpdate");
625 Возвращает TypeName
```

<a id="sym-446355"></a>

## Electra::FPlaylistMetadataUpdateMessage::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 628 · function

```
const FString & Electra::FPlaylistMetadataUpdateMessage::GetType() const
```

Возвращает результат Type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 628–631

```
630 Возвращает Type()
```

<a id="sym-446356"></a>

## Electra::FPlaylistMetadataUpdateMessage::GetValidFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 633 · function

```
FTimeValue Electra::FPlaylistMetadataUpdateMessage::GetValidFrom() const
```

AST · строки 633–636

```
635 Возвращает ValidFrom
```

<a id="sym-446357"></a>

## Electra::FPlaylistMetadataUpdateMessage::GetMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 638 · function

```
TSharedPtrTS<FMetadataParser> Electra::FPlaylistMetadataUpdateMessage::GetMetadata() const
```

AST · строки 638–641

```
640 Возвращает Metadata
```

<a id="sym-446358"></a>

## Electra::FPlaylistMetadataUpdateMessage::GetTriggerInternalRefresh

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 643 · function

```
bool Electra::FPlaylistMetadataUpdateMessage::GetTriggerInternalRefresh() const
```

AST · строки 643–646

```
645 Возвращает bTriggerInternalRefresh
```

<a id="sym-446359"></a>

## Electra::FPlaylistMetadataUpdateMessage::FPlaylistMetadataUpdateMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Manifest.h, строка 649 · function

```
Electra::FPlaylistMetadataUpdateMessage::FPlaylistMetadataUpdateMessage(FTimeValue InValidFrom,TSharedPtrTS<FMetadataParser> InMetadata,bool bInTriggerInternalRefresh)
```

AST · строки 649–653

```
650 Инициализирует — : ValidFrom(InValidFrom) , Metadata(MoveTemp(InMetadata)) , bTriggerInternalRefresh(bInTriggerInternalRefresh)
653 Пустое тело функции.
```

<a id="sym-446360"></a>

## Electra::IPlaybackAssetRepresentation::~IPlaybackAssetRepresentation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaybackTimeline.h, строка 14 · prototype

```
Electra::IPlaybackAssetRepresentation::~IPlaybackAssetRepresentation()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446361"></a>

## Electra::IPlaybackAssetRepresentation::GetUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaybackTimeline.h, строка 16 · prototype

```
FString Electra::IPlaybackAssetRepresentation::GetUniqueIdentifier() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446362"></a>

## Electra::IPlaybackAssetRepresentation::GetCodecInformation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaybackTimeline.h, строка 18 · prototype

```
const FStreamCodecInformation & Electra::IPlaybackAssetRepresentation::GetCodecInformation() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446363"></a>

## Electra::IPlaybackAssetRepresentation::GetBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaybackTimeline.h, строка 20 · prototype

```
int32 Electra::IPlaybackAssetRepresentation::GetBitrate() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446364"></a>

## Electra::IPlaybackAssetRepresentation::GetQualityIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaybackTimeline.h, строка 22 · prototype

```
int32 Electra::IPlaybackAssetRepresentation::GetQualityIndex() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446365"></a>

## Electra::IPlaybackAssetRepresentation::CanBePlayed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaybackTimeline.h, строка 24 · prototype

```
bool Electra::IPlaybackAssetRepresentation::CanBePlayed() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446366"></a>

## Electra::IPlaybackAssetAdaptationSet::~IPlaybackAssetAdaptationSet

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaybackTimeline.h, строка 30 · prototype

```
Electra::IPlaybackAssetAdaptationSet::~IPlaybackAssetAdaptationSet()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446367"></a>

## Electra::IPlaybackAssetAdaptationSet::GetUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaybackTimeline.h, строка 39 · prototype

```
FString Electra::IPlaybackAssetAdaptationSet::GetUniqueIdentifier() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446368"></a>

## Electra::IPlaybackAssetAdaptationSet::GetListOfCodecs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaybackTimeline.h, строка 41 · prototype

```
FString Electra::IPlaybackAssetAdaptationSet::GetListOfCodecs() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446369"></a>

## Electra::IPlaybackAssetAdaptationSet::GetLanguageTag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaybackTimeline.h, строка 43 · prototype

```
const BCP47::FLanguageTag & Electra::IPlaybackAssetAdaptationSet::GetLanguageTag() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446370"></a>

## Electra::IPlaybackAssetAdaptationSet::GetNumberOfRepresentations

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaybackTimeline.h, строка 45 · prototype

```
int32 Electra::IPlaybackAssetAdaptationSet::GetNumberOfRepresentations() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446371"></a>

## Electra::IPlaybackAssetAdaptationSet::IsLowLatencyEnabled

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaybackTimeline.h, строка 47 · prototype

```
bool Electra::IPlaybackAssetAdaptationSet::IsLowLatencyEnabled() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446372"></a>

## Electra::IPlaybackAssetAdaptationSet::GetRepresentationByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaybackTimeline.h, строка 49 · prototype

```
TSharedPtrTS<IPlaybackAssetRepresentation> Electra::IPlaybackAssetAdaptationSet::GetRepresentationByIndex(int32 RepresentationIndex) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446373"></a>

## Electra::IPlaybackAssetAdaptationSet::GetRepresentationByUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaybackTimeline.h, строка 51 · prototype

```
TSharedPtrTS<IPlaybackAssetRepresentation> Electra::IPlaybackAssetAdaptationSet::GetRepresentationByUniqueIdentifier(const FString & UniqueIdentifier) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446374"></a>

## Electra::ITimelineMediaAsset::~ITimelineMediaAsset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaybackTimeline.h, строка 58 · prototype

```
Electra::ITimelineMediaAsset::~ITimelineMediaAsset()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446375"></a>

## Electra::ITimelineMediaAsset::GetTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaybackTimeline.h, строка 66 · prototype

```
FTimeRange Electra::ITimelineMediaAsset::GetTimeRange() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446376"></a>

## Electra::ITimelineMediaAsset::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaybackTimeline.h, строка 75 · prototype

```
FTimeValue Electra::ITimelineMediaAsset::GetDuration() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446377"></a>

## Electra::ITimelineMediaAsset::GetAssetIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaybackTimeline.h, строка 82 · prototype

```
FString Electra::ITimelineMediaAsset::GetAssetIdentifier() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446378"></a>

## Electra::ITimelineMediaAsset::GetUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaybackTimeline.h, строка 91 · prototype

```
FString Electra::ITimelineMediaAsset::GetUniqueIdentifier() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446379"></a>

## Electra::ITimelineMediaAsset::GetNumberOfAdaptationSets

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaybackTimeline.h, строка 106 · prototype

```
int32 Electra::ITimelineMediaAsset::GetNumberOfAdaptationSets(EStreamType OfStreamType) const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446380"></a>

## Electra::ITimelineMediaAsset::GetAdaptationSetByTypeAndIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaybackTimeline.h, строка 118 · prototype

```
TSharedPtrTS<IPlaybackAssetAdaptationSet> Electra::ITimelineMediaAsset::GetAdaptationSetByTypeAndIndex(EStreamType OfStreamType,int32 AdaptationSetIndex) const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446381"></a>

## Electra::ITimelineMediaAsset::GetMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaybackTimeline.h, строка 125 · prototype

```
void Electra::ITimelineMediaAsset::GetMetaData(TArray<FTrackMetadata> & OutMetadata,EStreamType OfStreamType) const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446382"></a>

## Electra::ITimelineMediaAsset::UpdateRunningMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaybackTimeline.h, строка 130 · prototype

```
void Electra::ITimelineMediaAsset::UpdateRunningMetaData(const FString & InKindOfValue,const FVariant & InNewValue)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446383"></a>

## Electra::FPlayerEntityCache::FPlayerEntityCache

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.cpp, строка 13 · prototype

```
Electra::FPlayerEntityCache::FPlayerEntityCache(IPlayerSessionServices * SessionServices)
```

[Разбор связанной реализации](symbols-0447.md#sym-446391)

<a id="sym-446384"></a>

## Electra::FPlayerEntityCache::~FPlayerEntityCache

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.cpp, строка 14 · prototype

```
Electra::FPlayerEntityCache::~FPlayerEntityCache()
```

[Разбор связанной реализации](symbols-0447.md#sym-446392)

<a id="sym-446385"></a>

## Electra::FPlayerEntityCache::HandleEntityExpiration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.cpp, строка 16 · prototype

```
void Electra::FPlayerEntityCache::HandleEntityExpiration()
```

[Разбор связанной реализации](symbols-0447.md#sym-446393)

<a id="sym-446386"></a>

## Electra::FPlayerEntityCache::SetRecentResponseHeaders

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.cpp, строка 17 · prototype

```
void Electra::FPlayerEntityCache::SetRecentResponseHeaders(EEntityType InForEntity,const FString & InURL,const TArray<HTTP::FHTTPHeader> & InResponseHeaders)
```

[Разбор связанной реализации](symbols-0447.md#sym-446394)

<a id="sym-446387"></a>

## Electra::FPlayerEntityCache::GetRecentResponseHeaders

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.cpp, строка 18 · prototype

```
void Electra::FPlayerEntityCache::GetRecentResponseHeaders(FString & OutURL,TArray<HTTP::FHTTPHeader> & OutResponseHeaders,EEntityType InForEntity) const
```

[Разбор связанной реализации](symbols-0447.md#sym-446395)

<a id="sym-446388"></a>

## Electra::FPlayerEntityCache::CacheEntity

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.cpp, строка 19 · prototype

```
void Electra::FPlayerEntityCache::CacheEntity(const FCacheItem & EntityToAdd)
```

[Разбор связанной реализации](symbols-0447.md#sym-446396)

<a id="sym-446389"></a>

## Electra::FPlayerEntityCache::GetCachedEntity

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.cpp, строка 20 · prototype

```
bool Electra::FPlayerEntityCache::GetCachedEntity(FCacheItem & OutCachedEntity,const FString & URL,const FString & Range)
```

[Разбор связанной реализации](symbols-0447.md#sym-446397)

<a id="sym-446390"></a>

## Electra::IPlayerEntityCache::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.cpp, строка 42 · function

```
TSharedPtrTS<IPlayerEntityCache> Electra::IPlayerEntityCache::Create(IPlayerSessionServices * SessionServices)
```

AST · строки 42–45

```
44 Возвращает MakeSharedTS<FPlayerEntityCache>(SessionServices)
```

<a id="sym-446391"></a>

## Electra::FPlayerEntityCache::FPlayerEntityCache

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.cpp, строка 51 · function

```
Electra::FPlayerEntityCache::FPlayerEntityCache(IPlayerSessionServices * InSessionServices)
```

AST · строки 51–55

```
52 Инициализирует — : SessionServices(InSessionServices) , Cache(kMaxCacheEntries)
54 Пустое тело функции.
```

<a id="sym-446392"></a>

## Electra::FPlayerEntityCache::~FPlayerEntityCache

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.cpp, строка 57 · function

```
Electra::FPlayerEntityCache::~FPlayerEntityCache()
```

AST · строки 57–62

```
59 Объявляет — FScopeLock ScopeLock(&Lock);
60 Вызывает Cache.Empty()
61 Вызывает RecentResponseHeaders.Empty()
```

<a id="sym-446393"></a>

## Electra::FPlayerEntityCache::HandleEntityExpiration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.cpp, строка 65 · function

```
void Electra::FPlayerEntityCache::HandleEntityExpiration()
```

AST · строки 65–67

```
66 Пустое тело функции.
```

<a id="sym-446394"></a>

## Electra::FPlayerEntityCache::SetRecentResponseHeaders

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.cpp, строка 69 · function

```
void Electra::FPlayerEntityCache::SetRecentResponseHeaders(EEntityType InForEntity,const FString & InURL,const TArray<HTTP::FHTTPHeader> & InResponseHeaders)
```

AST · строки 69–73

```
71 Объявляет — FScopeLock ScopeLock(&Lock);
72 Вызывает RecentResponseHeaders.Emplace(InForEntity, FEntityResponse({InURL, InResponseHeaders}))
```

<a id="sym-446395"></a>

## Electra::FPlayerEntityCache::GetRecentResponseHeaders

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.cpp, строка 75 · function

```
void Electra::FPlayerEntityCache::GetRecentResponseHeaders(FString & OutURL,TArray<HTTP::FHTTPHeader> & OutResponseHeaders,EEntityType InForEntity) const
```

AST · строки 75–88

```
77 Объявляет — FScopeLock ScopeLock(&Lock);
78 Если (RecentResponseHeaders.Contains(InForEntity))
80   Записывает в OutURL значение RecentResponseHeaders[InForEntity].URL
81   Записывает в OutResponseHeaders значение RecentResponseHeaders[InForEntity].Headers
83 Иначе
85   Вызывает OutURL.Empty()
86   Вызывает OutResponseHeaders.Empty()
```

<a id="sym-446396"></a>

## Electra::FPlayerEntityCache::CacheEntity

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.cpp, строка 90 · function

```
void Electra::FPlayerEntityCache::CacheEntity(const FCacheItem & EntityToAdd)
```

AST · строки 90–96

```
92 Объявляет — FString CachedURL = EntityToAdd.Range + EntityToAdd.URL;
93 Объявляет — FScopeLock ScopeLock(&Lock);
94 Вызывает Cache.Remove(CachedURL)
95 Вызывает Cache.Add(CachedURL, EntityToAdd)
```

<a id="sym-446397"></a>

## Electra::FPlayerEntityCache::GetCachedEntity

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.cpp, строка 98 · function

```
bool Electra::FPlayerEntityCache::GetCachedEntity(FCacheItem & OutCachedEntity,const FString & URL,const FString & Range)
```

AST · строки 98–109

```
100 Объявляет — FString CachedURL = Range + URL;
101 Объявляет — FScopeLock ScopeLock(&Lock);
102 Объявляет — const FCacheItem* Item = Cache.FindAndTouch(CachedURL);
103 Если (Item)
105   Записывает в OutCachedEntity значение *Item
106   Возвращает true
108 Возвращает false
```

<a id="sym-446398"></a>

## Electra::IPlayerEntityCache::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.h, строка 44 · prototype

```
TSharedPtrTS<IPlayerEntityCache> Electra::IPlayerEntityCache::Create(IPlayerSessionServices * SessionServices)
```

[Разбор связанной реализации](symbols-0447.md#sym-446390)

<a id="sym-446399"></a>

## Electra::IPlayerEntityCache::~IPlayerEntityCache

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.h, строка 46 · prototype

```
Electra::IPlayerEntityCache::~IPlayerEntityCache()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446400"></a>

## Electra::IPlayerEntityCache::HandleEntityExpiration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.h, строка 51 · prototype

```
void Electra::IPlayerEntityCache::HandleEntityExpiration()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446401"></a>

## Electra::IPlayerEntityCache::SetRecentResponseHeaders

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.h, строка 56 · prototype

```
void Electra::IPlayerEntityCache::SetRecentResponseHeaders(EEntityType InForEntity,const FString & InURL,const TArray<HTTP::FHTTPHeader> & InResponseHeaders)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446402"></a>

## Electra::IPlayerEntityCache::GetRecentResponseHeaders

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.h, строка 61 · prototype

```
void Electra::IPlayerEntityCache::GetRecentResponseHeaders(FString & OutURL,TArray<HTTP::FHTTPHeader> & OutResponseHeaders,EEntityType InForEntity) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446403"></a>

## Electra::IPlayerEntityCache::CacheEntity

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.h, строка 66 · prototype

```
void Electra::IPlayerEntityCache::CacheEntity(const FCacheItem & EntityToAdd)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446404"></a>

## Electra::IPlayerEntityCache::GetCachedEntity

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.h, строка 71 · prototype

```
bool Electra::IPlayerEntityCache::GetCachedEntity(FCacheItem & OutCachedEntity,const FString & URL,const FString & Range)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446405"></a>

## Electra::IPlayerEntityCache::IPlayerEntityCache

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.h, строка 74 · prototype

```
Electra::IPlayerEntityCache::IPlayerEntityCache()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446406"></a>

## Electra::IPlayerEntityCache::IPlayerEntityCache

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.h, строка 75 · prototype

```
Electra::IPlayerEntityCache::IPlayerEntityCache(const IPlayerEntityCache & other)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-446407"></a>

## Electra::IPlayerEntityCache::operator =

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerEntityCache.h, строка 76 · prototype

```
IPlayerEntityCache & Electra::IPlayerEntityCache::operator =(const IPlayerEntityCache & other)
```

Явное объявление · строки 76–76

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-446408"></a>

## Electra::FLicenseKeyMessage::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerLicenseKey.h, строка 23 · function

```
TSharedPtrTS<IPlayerMessage> Electra::FLicenseKeyMessage::Create(EReason Reason,const FErrorDetail & PlayerResult,const HTTP::FConnectionInfo * ConnectionInfo)
```

AST · строки 23–27

```
25 Объявляет — TSharedPtrTS<FLicenseKeyMessage> p(new FLicenseKeyMessage(Reason, PlayerResult, ConnectionInfo));
26 Возвращает p
```

<a id="sym-446409"></a>

## Electra::FLicenseKeyMessage::Type

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerLicenseKey.h, строка 29 · function

```
const FString & Electra::FLicenseKeyMessage::Type()
```

Границы Ctags · строки 29–33

```
31 Объявляет — static FString TypeName("LicenseKey");
32 Возвращает TypeName
```

<a id="sym-446410"></a>

## Electra::FLicenseKeyMessage::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerLicenseKey.h, строка 35 · function

```
const FString & Electra::FLicenseKeyMessage::GetType() const
```

Возвращает результат Type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 35–38

```
37 Возвращает Type()
```

<a id="sym-446411"></a>

## Electra::FLicenseKeyMessage::GetReason

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerLicenseKey.h, строка 40 · function

```
EReason Electra::FLicenseKeyMessage::GetReason() const
```

AST · строки 40–43

```
42 Возвращает Reason
```

<a id="sym-446412"></a>

## Electra::FLicenseKeyMessage::GetResult

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerLicenseKey.h, строка 45 · function

```
const FErrorDetail & Electra::FLicenseKeyMessage::GetResult() const
```

Границы Ctags · строки 45–48

```
47 Возвращает Result
```

<a id="sym-446413"></a>

## Electra::FLicenseKeyMessage::GetConnectionInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerLicenseKey.h, строка 50 · function

```
const HTTP::FConnectionInfo & Electra::FLicenseKeyMessage::GetConnectionInfo() const
```

Границы Ctags · строки 50–53

```
52 Возвращает ConnectionInfo
```

<a id="sym-446414"></a>

## Electra::FLicenseKeyMessage::FLicenseKeyMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerLicenseKey.h, строка 56 · function

```
Electra::FLicenseKeyMessage::FLicenseKeyMessage(EReason InReason,const FErrorDetail & PlayerResult,const HTTP::FConnectionInfo * InConnectionInfo)
```

AST · строки 56–65

```
57 Инициализирует — : Result(PlayerResult) , Reason(InReason)
60 Если (InConnectionInfo)
63   Записывает в ConnectionInfo значение *InConnectionInfo
```

<a id="sym-446415"></a>

## Electra::IPlayerMessage::~IPlayerMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 33 · prototype

```
Electra::IPlayerMessage::~IPlayerMessage()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446416"></a>

## Electra::IPlayerMessage::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 34 · prototype

```
const FString & Electra::IPlayerMessage::GetType() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446417"></a>

## Electra::IPlayerSessionServices::~IPlayerSessionServices

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 41 · prototype

```
Electra::IPlayerSessionServices::~IPlayerSessionServices()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446418"></a>

## Electra::IPlayerSessionServices::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 48 · prototype

```
void Electra::IPlayerSessionServices::PostError(const FErrorDetail & Error)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446419"></a>

## Electra::IPlayerSessionServices::PostLog

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 58 · prototype

```
void Electra::IPlayerSessionServices::PostLog(Facility::EFacility FromFacility,IInfoLog::ELevel LogLevel,const FString & Message)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446420"></a>

## Electra::IPlayerSessionServices::SendMessageToPlayer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 66 · prototype

```
void Electra::IPlayerSessionServices::SendMessageToPlayer(TSharedPtrTS<IPlayerMessage> PlayerMessage)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446421"></a>

## Electra::IPlayerSessionServices::GetExternalGuid

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 71 · prototype

```
void Electra::IPlayerSessionServices::GetExternalGuid(FGuid & OutExternalGuid)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446422"></a>

## Electra::IPlayerSessionServices::GetSynchronizedUTCTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 78 · prototype

```
ISynchronizedUTCTime * Electra::IPlayerSessionServices::GetSynchronizedUTCTime()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446423"></a>

## Electra::IPlayerSessionServices::GetStaticResourceProvider

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 85 · prototype

```
TSharedPtr<IAdaptiveStreamingPlayerResourceProvider,ESPMode::ThreadSafe> Electra::IPlayerSessionServices::GetStaticResourceProvider()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446424"></a>

## Electra::IPlayerSessionServices::GetHTTPManager

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 92 · prototype

```
TSharedPtrTS<IElectraHttpManager> Electra::IPlayerSessionServices::GetHTTPManager()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446425"></a>

## Electra::IPlayerSessionServices::GetStreamSelector

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 99 · prototype

```
TSharedPtrTS<IAdaptiveStreamSelector> Electra::IPlayerSessionServices::GetStreamSelector()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446426"></a>

## Electra::IPlayerSessionServices::GetPlayerARBControl

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 104 · prototype

```
IPlayerABRLiveControl * Electra::IPlayerSessionServices::GetPlayerARBControl()
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446427"></a>

## Electra::IPlayerSessionServices::GetStreamFilter

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 110 · prototype

```
IPlayerStreamFilter * Electra::IPlayerSessionServices::GetStreamFilter()
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446428"></a>

## Electra::IPlayerSessionServices::GetCodecSelectionPriorities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 115 · prototype

```
const FCodecSelectionPriorities & Electra::IPlayerSessionServices::GetCodecSelectionPriorities(EStreamType ForStream)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446429"></a>

## Electra::IPlayerSessionServices::GetEntityCache

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 120 · prototype

```
TSharedPtrTS<IPlayerEntityCache> Electra::IPlayerSessionServices::GetEntityCache()
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446430"></a>

## Electra::IPlayerSessionServices::GetHTTPResponseCache

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 125 · prototype

```
TSharedPtrTS<IHTTPResponseCache> Electra::IPlayerSessionServices::GetHTTPResponseCache()
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446431"></a>

## Electra::IPlayerSessionServices::GetManifestReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 131 · prototype

```
TSharedPtrTS<IPlaylistReader> Electra::IPlayerSessionServices::GetManifestReader()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446432"></a>

## Electra::IPlayerSessionServices::GetContentSteeringHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 136 · prototype

```
TSharedPtrTS<FContentSteeringHandler> Electra::IPlayerSessionServices::GetContentSteeringHandler()
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446433"></a>

## Electra::IPlayerSessionServices::GetCMCDHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 141 · prototype

```
TSharedPtrTS<FCMCDHandler> Electra::IPlayerSessionServices::GetCMCDHandler()
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446434"></a>

## Electra::IPlayerSessionServices::GetAEMSEventHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 146 · prototype

```
IAdaptiveStreamingPlayerAEMSHandler * Electra::IPlayerSessionServices::GetAEMSEventHandler()
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446435"></a>

## Electra::IPlayerSessionServices::GetMediaInfoDictionary

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 152 · prototype

```
FParamDictTS & Electra::IPlayerSessionServices::GetMediaInfoDictionary()
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446436"></a>

## Electra::IPlayerSessionServices::GetMutableOptions

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 158 · prototype

```
FParamDictTS & Electra::IPlayerSessionServices::GetMutableOptions()
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446437"></a>

## Electra::IPlayerSessionServices::HaveOptionValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 163 · prototype

```
bool Electra::IPlayerSessionServices::HaveOptionValue(const FName & InOption)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446438"></a>

## Electra::IPlayerSessionServices::GetOptionValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 168 · prototype

```
const FVariantValue Electra::IPlayerSessionServices::GetOptionValue(const FName & InOption)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446439"></a>

## Electra::IPlayerSessionServices::GetDRMManager

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 173 · prototype

```
TSharedPtrTS<FDRMManager> Electra::IPlayerSessionServices::GetDRMManager()
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446440"></a>

## Electra::IPlayerSessionServices::IPlayEndReason::~IPlayEndReason

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 184 · prototype

```
Electra::IPlayerSessionServices::IPlayEndReason::~IPlayEndReason()
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446441"></a>

## Electra::IPlayerSessionServices::SetPlaybackEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 186 · prototype

```
void Electra::IPlayerSessionServices::SetPlaybackEnd(const FTimeValue & InEndAtTime,EPlayEndReason InEndingReason,TSharedPtrTS<IPlayEndReason> InCustomManifestObject)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446442"></a>

## Electra::IPlayerSessionServices::ValidateMainPlaylistCustomProperty

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerSessionServices.h, строка 211 · prototype

```
ECustomPropertyResult Electra::IPlayerSessionServices::ValidateMainPlaylistCustomProperty(const FString & InProtocol,const FString & InPlaylistURL,const TArray<FElectraHTTPStreamHeader> & InPlaylistFetchResponseHeaders,const FPlaylistProperty & InProperty)
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446443"></a>

## Electra::IPlayerStreamFilter::~IPlayerStreamFilter

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerStreamFilter.h, строка 15 · prototype

```
Electra::IPlayerStreamFilter::~IPlayerStreamFilter()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446444"></a>

## Electra::IPlayerStreamFilter::CanDecodeStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerStreamFilter.h, строка 17 · prototype

```
bool Electra::IPlayerStreamFilter::CanDecodeStream(const FStreamCodecInformation & InStreamCodecInfo) const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446445"></a>

## Electra::IPlayerStreamFilter::CanDecodeSubtitle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerStreamFilter.h, строка 19 · prototype

```
bool Electra::IPlayerStreamFilter::CanDecodeSubtitle(const FString & MimeType,const FString & Codec) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446446"></a>

## Electra::IStreamReader::~IStreamReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerStreamReader.h, строка 25 · prototype

```
Electra::IStreamReader::~IStreamReader()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446447"></a>

## Electra::IStreamReader::StreamReaderEventListener::~StreamReaderEventListener

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerStreamReader.h, строка 30 · prototype

```
Electra::IStreamReader::StreamReaderEventListener::~StreamReaderEventListener()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446448"></a>

## Electra::IStreamReader::StreamReaderEventListener::OnFragmentAccessUnitReceived

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerStreamReader.h, строка 31 · prototype

```
bool Electra::IStreamReader::StreamReaderEventListener::OnFragmentAccessUnitReceived(FAccessUnit * pAccessUnit)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446449"></a>

## Electra::IStreamReader::StreamReaderEventListener::OnFragmentReachedEOS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerStreamReader.h, строка 32 · prototype

```
void Electra::IStreamReader::StreamReaderEventListener::OnFragmentReachedEOS(EStreamType InStreamType,TSharedPtr<const FBufferSourceInfo,ESPMode::ThreadSafe> InStreamSourceInfo)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446450"></a>

## Electra::IStreamReader::StreamReaderEventListener::OnFragmentOpen

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerStreamReader.h, строка 33 · prototype

```
void Electra::IStreamReader::StreamReaderEventListener::OnFragmentOpen(TSharedPtrTS<IStreamSegment> pRequest)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446451"></a>

## Electra::IStreamReader::StreamReaderEventListener::OnFragmentClose

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerStreamReader.h, строка 34 · prototype

```
void Electra::IStreamReader::StreamReaderEventListener::OnFragmentClose(TSharedPtrTS<IStreamSegment> pRequest)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446452"></a>

## Electra::IStreamReader::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerStreamReader.h, строка 44 · prototype

```
UEMediaError Electra::IStreamReader::Create(IPlayerSessionServices * PlayerSessionService,const CreateParam & createParam)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446453"></a>

## Electra::IStreamReader::LoadsMultiplexedTracksSequentially

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerStreamReader.h, строка 47 · prototype

```
bool Electra::IStreamReader::LoadsMultiplexedTracksSequentially()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446454"></a>

## Electra::IStreamReader::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerStreamReader.h, строка 50 · prototype

```
void Electra::IStreamReader::Close()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446455"></a>

## Electra::IStreamReader::AddRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerStreamReader.h, строка 59 · prototype

```
EAddResult Electra::IStreamReader::AddRequest(uint32 CurrentPlaybackSequenceID,TSharedPtrTS<IStreamSegment> Request)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446456"></a>

## Electra::IStreamReader::CancelRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerStreamReader.h, строка 62 · prototype

```
void Electra::IStreamReader::CancelRequest(EStreamType StreamType,bool bSilent)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446457"></a>

## Electra::IStreamReader::CancelRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlayerStreamReader.h, строка 65 · prototype

```
void Electra::IStreamReader::CancelRequests()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446458"></a>

## Electra::Playlist::FReplayEventParams::SetLoopingAtStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Playlist.h, строка 17 · function

```
void Electra::Playlist::FReplayEventParams::SetLoopingAtStart(bool bInIsLoopEnabledAtStart)
```

Выполняет присваивание bIsLoopEnabledAtStart из bInIsLoopEnabledAtStart. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–18

```
18 Записывает в bIsLoopEnabledAtStart значение bInIsLoopEnabledAtStart
```

<a id="sym-446459"></a>

## Electra::Playlist::FReplayEventParams::IsLoopingAtStartEnabled

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Playlist.h, строка 19 · function

```
bool Electra::Playlist::FReplayEventParams::IsLoopingAtStartEnabled() const
```

AST · строки 19–20

```
20 Возвращает bIsLoopEnabledAtStart
```

<a id="sym-446460"></a>

## Electra::Playlist::FReplayEventParams::HaveReplayParams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Playlist.h, строка 22 · function

```
bool Electra::Playlist::FReplayEventParams::HaveReplayParams() const
```

AST · строки 22–23

```
23 Возвращает !UrlFragmentParams.IsEmpty()
```

<a id="sym-446461"></a>

## Electra::Playlist::FReplayEventParams::ParseFromURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Playlist.h, строка 26 · function

```
bool Electra::Playlist::FReplayEventParams::ParseFromURL(const FString & InURL)
```

AST · строки 26–71

```
28 Объявляет — static const TArray<FString> FragmentParamsToParse { CustomOptions::Custom_EpicStaticStart, CustomOptions::Custom_EpicDynamicStart, CustomOptions::Custom_EpicUTCUrl, CustomOptions::Custom_EpicUTCNow };
29 Записывает в SourceURL значение CleanedURL = InURL
30 Объявляет — FURL_RFC3986 UrlParser;
31 Если (UrlParser.Parse(SourceURL))
33   Объявляет — FString NewFragment;
34   Объявляет — FString URLFragment = UrlParser.GetFragment();
35   Объявляет — TArray<FURL_RFC3986::FQueryParam> UrlFragments;
36   Вызывает FURL_RFC3986::GetQueryParams(UrlFragments, URLFragment, false)
37   Если (UrlFragments.Num())
39     Цикл — for(int32 i=0; i<UrlFragments.Num(); ++i)
41       Если (FragmentParamsToParse.Contains(UrlFragments[i].Name))
43         Вызывает UrlFragmentParams.Emplace(UrlFragments[i])
44         Вызывает UrlFragments.RemoveAt(i)
45         Операция — --i
47       Иначе
49         Если (!NewFragment.IsEmpty())
51           Вызывает NewFragment.Append(TEXT("&"))
53         Вызывает NewFragment.Append(UrlFragments[i].Name)
54         Если (!UrlFragments[i].Value.IsEmpty())
56           Вызывает NewFragment.Append(TEXT("="))
57           Вызывает NewFragment.Append(UrlFragments[i].Value)
61     Записывает в CleanedURL значение UrlParser.Get(true, false)
62     Если (NewFragment.Len())
64       Вызывает CleanedURL.Append(TEXT("#"))
65       Вызывает CleanedURL.Append(NewFragment)
67     Возвращает true
70 Возвращает false
```

<a id="sym-446462"></a>

## Electra::Playlist::FReplayEventParams::GetSourceURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Playlist.h, строка 72 · function

```
FString Electra::Playlist::FReplayEventParams::GetSourceURL() const
```

AST · строки 72–73

```
73 Возвращает SourceURL
```

<a id="sym-446463"></a>

## Electra::Playlist::FReplayEventParams::GetCleanedURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Playlist.h, строка 74 · function

```
FString Electra::Playlist::FReplayEventParams::GetCleanedURL() const
```

AST · строки 74–75

```
75 Возвращает CleanedURL
```

<a id="sym-446464"></a>

## Electra::Playlist::FReplayEventParams::GetUrlFragmentParams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Playlist.h, строка 76 · function

```
const TArray<FURL_RFC3986::FQueryParam> & Electra::Playlist::FReplayEventParams::GetUrlFragmentParams() const
```

Границы Ctags · строки 76–77

```
77 Возвращает UrlFragmentParams
```

<a id="sym-446465"></a>

## Electra::Playlist::GetPlaylistTypeString

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Playlist.h, строка 92 · function

```
const TCHAR * const Electra::Playlist::GetPlaylistTypeString(EListType InListType)
```

AST · строки 92–106

```
94 Выбор ветви — switch(InListType)
96   Ветка EListType::Main
98     Возвращает TEXT("Main")
100   Ветка EListType::Variant
102     Возвращает TEXT("Variant")
105 Возвращает TEXT("n/a")
```

<a id="sym-446466"></a>

## Electra::Playlist::GetPlaylistLoadTypeString

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/Playlist.h, строка 115 · function

```
const TCHAR * const Electra::Playlist::GetPlaylistLoadTypeString(ELoadType InLoadType)
```

AST · строки 115–129

```
117 Выбор ветви — switch (InLoadType)
119   Ветка ELoadType::Initial
121     Возвращает TEXT("Initial")
123   Ветка ELoadType::Update
125     Возвращает TEXT("Update")
128 Возвращает TEXT("n/a")
```

<a id="sym-446467"></a>

## Electra::IPlaylistReader::~IPlaylistReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 23 · prototype

```
Electra::IPlaylistReader::~IPlaylistReader()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446468"></a>

## Electra::IPlaylistReader::GetMediaFormatType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 28 · prototype

```
EMediaFormatType Electra::IPlaylistReader::GetMediaFormatType() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446469"></a>

## Electra::IPlaylistReader::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 34 · prototype

```
void Electra::IPlaylistReader::Close()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446470"></a>

## Electra::IPlaylistReader::HandleOnce

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 39 · prototype

```
void Electra::IPlaylistReader::HandleOnce()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446471"></a>

## Electra::IPlaylistReader::GetPlaylistType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 44 · prototype

```
const FString & Electra::IPlaylistReader::GetPlaylistType() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446472"></a>

## Electra::IPlaylistReader::LoadAndParse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 52 · prototype

```
void Electra::IPlaylistReader::LoadAndParse(const FString & InURL,const Playlist::FReplayEventParams & InReplayEventParams)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446473"></a>

## Electra::IPlaylistReader::GetURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 59 · prototype

```
FString Electra::IPlaylistReader::GetURL() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446474"></a>

## Electra::IPlaylistReader::GetManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 67 · prototype

```
TSharedPtrTS<IManifest> Electra::IPlaylistReader::GetManifest()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-446475"></a>

## Electra::IPlaylistReader::PlaylistDownloadMessage::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 73 · function

```
TSharedPtrTS<IPlayerMessage> Electra::IPlaylistReader::PlaylistDownloadMessage::Create(const HTTP::FConnectionInfo * ConnectionInfo,Playlist::EListType InListType,Playlist::ELoadType InLoadType,int32 InAttempts)
```

AST · строки 73–77

```
75 Объявляет — TSharedPtrTS<PlaylistDownloadMessage> p(new PlaylistDownloadMessage(ConnectionInfo, InListType, InLoadType, InAttempts));
76 Возвращает p
```

<a id="sym-446476"></a>

## Electra::IPlaylistReader::PlaylistDownloadMessage::Type

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 79 · function

```
const FString & Electra::IPlaylistReader::PlaylistDownloadMessage::Type()
```

Границы Ctags · строки 79–83

```
81 Объявляет — static FString TypeName(TEXT("PlaylistDownload"));
82 Возвращает TypeName
```

<a id="sym-446477"></a>

## Electra::IPlaylistReader::PlaylistDownloadMessage::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 85 · function

```
const FString & Electra::IPlaylistReader::PlaylistDownloadMessage::GetType() const
```

Возвращает результат Type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85–86

```
86 Возвращает Type()
```

<a id="sym-446478"></a>

## Electra::IPlaylistReader::PlaylistDownloadMessage::GetListType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 88 · function

```
Playlist::EListType Electra::IPlaylistReader::PlaylistDownloadMessage::GetListType() const
```

AST · строки 88–89

```
89 Возвращает ListType
```

<a id="sym-446479"></a>

## Electra::IPlaylistReader::PlaylistDownloadMessage::GetLoadType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 91 · function

```
Playlist::ELoadType Electra::IPlaylistReader::PlaylistDownloadMessage::GetLoadType() const
```

AST · строки 91–92

```
92 Возвращает LoadType
```

<a id="sym-446480"></a>

## Electra::IPlaylistReader::PlaylistDownloadMessage::GetAttempts

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 94 · function

```
int32 Electra::IPlaylistReader::PlaylistDownloadMessage::GetAttempts() const
```

AST · строки 94–95

```
95 Возвращает Attempts
```

<a id="sym-446481"></a>

## Electra::IPlaylistReader::PlaylistDownloadMessage::GetConnectionInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 97 · function

```
const HTTP::FConnectionInfo & Electra::IPlaylistReader::PlaylistDownloadMessage::GetConnectionInfo() const
```

Границы Ctags · строки 97–98

```
98 Возвращает ConnectionInfo
```

<a id="sym-446482"></a>

## Electra::IPlaylistReader::PlaylistDownloadMessage::PlaylistDownloadMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 101 · function

```
Electra::IPlaylistReader::PlaylistDownloadMessage::PlaylistDownloadMessage(const HTTP::FConnectionInfo * InConnectionInfo,Playlist::EListType InListType,Playlist::ELoadType InLoadType,int32 InAttempts)
```

AST · строки 101–110

```
102 Инициализирует — : ListType(InListType) , LoadType(InLoadType) , Attempts(InAttempts)
106 Если (InConnectionInfo)
108   Записывает в ConnectionInfo значение *InConnectionInfo
```

<a id="sym-446483"></a>

## Electra::IPlaylistReader::PlaylistLoadedMessage::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 121 · function

```
TSharedPtrTS<IPlayerMessage> Electra::IPlaylistReader::PlaylistLoadedMessage::Create(const FErrorDetail & PlayerResult,const HTTP::FConnectionInfo * ConnectionInfo,Playlist::EListType InListType,Playlist::ELoadType InLoadType,int32 InAttempts)
```

AST · строки 121–125

```
123 Объявляет — TSharedPtrTS<PlaylistLoadedMessage> p(new PlaylistLoadedMessage(PlayerResult, ConnectionInfo, InListType, InLoadType, InAttempts));
124 Возвращает p
```

<a id="sym-446484"></a>

## Electra::IPlaylistReader::PlaylistLoadedMessage::Type

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 127 · function

```
const FString & Electra::IPlaylistReader::PlaylistLoadedMessage::Type()
```

Границы Ctags · строки 127–131

```
129 Объявляет — static FString TypeName(TEXT("PlaylistLoaded"));
130 Возвращает TypeName
```

<a id="sym-446485"></a>

## Electra::IPlaylistReader::PlaylistLoadedMessage::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 133 · function

```
const FString & Electra::IPlaylistReader::PlaylistLoadedMessage::GetType() const
```

Возвращает результат Type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 133–134

```
134 Возвращает Type()
```

<a id="sym-446486"></a>

## Electra::IPlaylistReader::PlaylistLoadedMessage::GetResult

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 136 · function

```
const FErrorDetail & Electra::IPlaylistReader::PlaylistLoadedMessage::GetResult() const
```

Границы Ctags · строки 136–137

```
137 Возвращает Result
```

<a id="sym-446487"></a>

## Electra::IPlaylistReader::PlaylistLoadedMessage::GetListType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 139 · function

```
Playlist::EListType Electra::IPlaylistReader::PlaylistLoadedMessage::GetListType() const
```

AST · строки 139–140

```
140 Возвращает ListType
```

<a id="sym-446488"></a>

## Electra::IPlaylistReader::PlaylistLoadedMessage::GetLoadType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 142 · function

```
Playlist::ELoadType Electra::IPlaylistReader::PlaylistLoadedMessage::GetLoadType() const
```

AST · строки 142–143

```
143 Возвращает LoadType
```

<a id="sym-446489"></a>

## Electra::IPlaylistReader::PlaylistLoadedMessage::GetAttempts

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 145 · function

```
int32 Electra::IPlaylistReader::PlaylistLoadedMessage::GetAttempts() const
```

AST · строки 145–146

```
146 Возвращает Attempts
```

<a id="sym-446490"></a>

## Electra::IPlaylistReader::PlaylistLoadedMessage::GetConnectionInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 148 · function

```
const HTTP::FConnectionInfo & Electra::IPlaylistReader::PlaylistLoadedMessage::GetConnectionInfo() const
```

Границы Ctags · строки 148–149

```
149 Возвращает ConnectionInfo
```

<a id="sym-446491"></a>

## Electra::IPlaylistReader::PlaylistLoadedMessage::PlaylistLoadedMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/PlaylistReader.h, строка 152 · function

```
Electra::IPlaylistReader::PlaylistLoadedMessage::PlaylistLoadedMessage(const FErrorDetail & PlayerResult,const HTTP::FConnectionInfo * InConnectionInfo,Playlist::EListType InListType,Playlist::ELoadType InLoadType,int32 InAttempts)
```

AST · строки 152–162

```
153 Инициализирует — : Result(PlayerResult) , ListType(InListType) , LoadType(InLoadType) , Attempts(InAttempts)
158 Если (InConnectionInfo)
160   Записывает в ConnectionInfo значение *InConnectionInfo
```

<a id="sym-446492"></a>

## Electra::__anoned4040660111::FGenericDataReader::FGenericDataReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 78 · prototype

```
Electra::__anoned4040660111::FGenericDataReader::FGenericDataReader()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446493"></a>

## Electra::__anoned4040660111::FGenericDataReader::~FGenericDataReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 79 · prototype

```
Electra::__anoned4040660111::FGenericDataReader::~FGenericDataReader()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446494"></a>

## Electra::__anoned4040660111::FGenericDataReader::ReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 80 · prototype

```
int64 Electra::__anoned4040660111::FGenericDataReader::ReadData(void * InDestinationBuffer,int64 InNumBytesToRead,int64 InFromOffset)
```

[Разбор связанной реализации](symbols-0447.md#sym-446516)

<a id="sym-446495"></a>

## Electra::__anoned4040660111::FGenericDataReader::GetCurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 81 · prototype

```
int64 Electra::__anoned4040660111::FGenericDataReader::GetCurrentOffset() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446517)

<a id="sym-446496"></a>

## Electra::__anoned4040660111::FGenericDataReader::GetTotalSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 82 · prototype

```
int64 Electra::__anoned4040660111::FGenericDataReader::GetTotalSize() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446518)

<a id="sym-446497"></a>

## Electra::__anoned4040660111::FGenericDataReader::HasReadBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 83 · prototype

```
bool Electra::__anoned4040660111::FGenericDataReader::HasReadBeenAborted() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446519)

<a id="sym-446498"></a>

## Electra::__anoned4040660111::FGenericDataReader::HasReachedEOF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 84 · prototype

```
bool Electra::__anoned4040660111::FGenericDataReader::HasReachedEOF() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446520)

<a id="sym-446499"></a>

## Electra::__anoned4040660111::FGenericDataReader::SetSourceBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 86 · prototype

```
void Electra::__anoned4040660111::FGenericDataReader::SetSourceBuffer(TSharedPtrTS<FWaitableBuffer> InDataBuffer)
```

[Разбор связанной реализации](symbols-0447.md#sym-446508)

<a id="sym-446500"></a>

## Electra::__anoned4040660111::FGenericDataReader::SetSourceBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 87 · prototype

```
void Electra::__anoned4040660111::FGenericDataReader::SetSourceBuffer(TArray<uint8> && InData)
```

[Разбор связанной реализации](symbols-0447.md#sym-446509)

<a id="sym-446501"></a>

## Electra::__anoned4040660111::FGenericDataReader::HaveSourceBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 88 · prototype

```
bool Electra::__anoned4040660111::FGenericDataReader::HaveSourceBuffer() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446510)

<a id="sym-446502"></a>

## Electra::__anoned4040660111::FGenericDataReader::Abort

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 89 · prototype

```
void Electra::__anoned4040660111::FGenericDataReader::Abort()
```

[Разбор связанной реализации](symbols-0447.md#sym-446511)

<a id="sym-446503"></a>

## Electra::__anoned4040660111::FGenericDataReader::HasErrored

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 90 · prototype

```
bool Electra::__anoned4040660111::FGenericDataReader::HasErrored() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446512)

<a id="sym-446504"></a>

## Electra::__anoned4040660111::FGenericDataReader::IsEndOfData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 91 · prototype

```
bool Electra::__anoned4040660111::FGenericDataReader::IsEndOfData() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446513)

<a id="sym-446505"></a>

## Electra::__anoned4040660111::FGenericDataReader::GetEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 92 · prototype

```
bool Electra::__anoned4040660111::FGenericDataReader::GetEOD() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446514)

<a id="sym-446506"></a>

## Electra::__anoned4040660111::FGenericDataReader::GetBufferBaseAddress

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 93 · prototype

```
const uint8 * Electra::__anoned4040660111::FGenericDataReader::GetBufferBaseAddress() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446515)

<a id="sym-446507"></a>

## Electra::__anoned4040660111::FGenericDataReader::GetConstArrayView

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 95 · function

```
TConstArrayView<uint8> Electra::__anoned4040660111::FGenericDataReader::GetConstArrayView() const
```

AST · строки 95–96

```
96 Возвращает DataBuffer ? MakeConstArrayView<uint8>(DataBuffer->GetLinearReadData(), DataBuffer->GetLinearReadSize()) : Data
```

<a id="sym-446508"></a>

## Electra::__anoned4040660111::FGenericDataReader::SetSourceBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 104 · function

```
void Electra::__anoned4040660111::FGenericDataReader::SetSourceBuffer(TSharedPtrTS<FWaitableBuffer> InDataBuffer)
```

AST · строки 104–109

```
106 Записывает в DataBuffer значение MoveTemp(InDataBuffer)
107 Записывает в CurrentPos значение 0
108 Записывает в bAborted значение false
```

<a id="sym-446509"></a>

## Electra::__anoned4040660111::FGenericDataReader::SetSourceBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 111 · function

```
void Electra::__anoned4040660111::FGenericDataReader::SetSourceBuffer(TArray<uint8> && InData)
```

AST · строки 111–117

```
113 Вызывает DataBuffer.Reset()
114 Записывает в Data значение MoveTemp(InData)
115 Записывает в CurrentPos значение 0
116 Записывает в bAborted значение false
```

<a id="sym-446510"></a>

## Electra::__anoned4040660111::FGenericDataReader::HaveSourceBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 119 · function

```
bool Electra::__anoned4040660111::FGenericDataReader::HaveSourceBuffer() const
```

Возвращает результат DataBuffer.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает DataBuffer.IsValid()
```

<a id="sym-446511"></a>

## Electra::__anoned4040660111::FGenericDataReader::Abort

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 124 · function

```
void Electra::__anoned4040660111::FGenericDataReader::Abort()
```

Выполняет присваивание bAborted из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–127

```
126 Записывает в bAborted значение true
```

<a id="sym-446512"></a>

## Electra::__anoned4040660111::FGenericDataReader::HasErrored

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 129 · function

```
bool Electra::__anoned4040660111::FGenericDataReader::HasErrored() const
```

Возвращает результат DataBuffer->HasErrored без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает DataBuffer->HasErrored()
```

<a id="sym-446513"></a>

## Electra::__anoned4040660111::FGenericDataReader::IsEndOfData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 134 · function

```
bool Electra::__anoned4040660111::FGenericDataReader::IsEndOfData() const
```

Возвращает результат DataBuffer->IsEndOfData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает DataBuffer->IsEndOfData()
```

<a id="sym-446514"></a>

## Electra::__anoned4040660111::FGenericDataReader::GetEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 139 · function

```
bool Electra::__anoned4040660111::FGenericDataReader::GetEOD() const
```

Возвращает результат DataBuffer->GetEOD без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает DataBuffer->GetEOD()
```

<a id="sym-446515"></a>

## Electra::__anoned4040660111::FGenericDataReader::GetBufferBaseAddress

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 144 · function

```
const uint8 * Electra::__anoned4040660111::FGenericDataReader::GetBufferBaseAddress() const
```

Возвращает результат DataBuffer->GetLinearReadData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает DataBuffer->GetLinearReadData()
```

<a id="sym-446516"></a>

## Electra::__anoned4040660111::FGenericDataReader::ReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 149 · function

```
int64 Electra::__anoned4040660111::FGenericDataReader::ReadData(void * InDestinationBuffer,int64 InNumBytesToRead,int64 InFromOffset)
```

AST · строки 149–181

```
151 Вызывает check(InFromOffset == -1 || InFromOffset == CurrentPos)
152 Записывает в InFromOffset значение CurrentPos
153 Цикл с условием — while(1)
155   Если (DataBuffer->WaitUntilSizeAvailable(InFromOffset + InNumBytesToRead, 1000*20))
157     Объявляет — int64 NumAvail = DataBuffer->Num() - InFromOffset;
158     Объявляет — int64 NumToCopy = Utils::Max((int64)0, Utils::Min(InNumBytesToRead, NumAvail));
159     Если (NumToCopy > 0)
161       Если (InDestinationBuffer)
163         Объявляет — FScopeLock lock(DataBuffer->GetLock());
164         Вызывает FMemory::Memcpy(InDestinationBuffer, DataBuffer->GetLinearReadData() + InFromOffset, InNumBytesToRead)
166       Обновляет CurrentPos операцией += с NumToCopy
167       Возвращает NumToCopy
169     Иначе
172       Возвращает DataBuffer->HasErrored() ? -1 : 0
175   Иначе
175     Если (bAborted)
177       Выходит из ближайшего цикла или switch — break;
180 Возвращает 0
```

<a id="sym-446517"></a>

## Electra::__anoned4040660111::FGenericDataReader::GetCurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 183 · function

```
int64 Electra::__anoned4040660111::FGenericDataReader::GetCurrentOffset() const
```

AST · строки 183–186

```
185 Возвращает CurrentPos
```

<a id="sym-446518"></a>

## Electra::__anoned4040660111::FGenericDataReader::GetTotalSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 188 · function

```
int64 Electra::__anoned4040660111::FGenericDataReader::GetTotalSize() const
```

Возвращает результат DataBuffer->GetLinearReadSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает DataBuffer->GetLinearReadSize()
```

<a id="sym-446519"></a>

## Electra::__anoned4040660111::FGenericDataReader::HasReadBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 193 · function

```
bool Electra::__anoned4040660111::FGenericDataReader::HasReadBeenAborted() const
```

AST · строки 193–196

```
195 Возвращает bAborted
```

<a id="sym-446520"></a>

## Electra::__anoned4040660111::FGenericDataReader::HasReachedEOF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 198 · function

```
bool Electra::__anoned4040660111::FGenericDataReader::HasReachedEOF() const
```

AST · строки 198–202

```
200 Объявляет — bool bEOF = !HasErrored() && GetEOD() && GetCurrentOffset() >= GetTotalSize();
201 Возвращает bEOF
```

<a id="sym-446521"></a>

## Electra::FStreamSegmentRequestCommon::FStreamSegmentRequestCommon

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 209 · function

```
Electra::FStreamSegmentRequestCommon::FStreamSegmentRequestCommon()
```

AST · строки 209–211

```
210 Пустое тело функции.
```

<a id="sym-446522"></a>

## Electra::FStreamSegmentRequestCommon::~FStreamSegmentRequestCommon

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 213 · function

```
Electra::FStreamSegmentRequestCommon::~FStreamSegmentRequestCommon()
```

AST · строки 213–215

```
214 Пустое тело функции.
```

<a id="sym-446523"></a>

## Electra::FStreamSegmentRequestCommon::SetPlaybackSequenceID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 217 · function

```
void Electra::FStreamSegmentRequestCommon::SetPlaybackSequenceID(uint32 PlaybackSequenceID)
```

Выполняет присваивание CurrentPlaybackSequenceID из PlaybackSequenceID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 217–220

```
219 Записывает в CurrentPlaybackSequenceID значение PlaybackSequenceID
```

<a id="sym-446524"></a>

## Electra::FStreamSegmentRequestCommon::GetPlaybackSequenceID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 222 · function

```
uint32 Electra::FStreamSegmentRequestCommon::GetPlaybackSequenceID() const
```

AST · строки 222–225

```
224 Возвращает CurrentPlaybackSequenceID
```

<a id="sym-446525"></a>

## Electra::FStreamSegmentRequestCommon::SetExecutionDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 227 · function

```
void Electra::FStreamSegmentRequestCommon::SetExecutionDelay(const FTimeValue & UTCNow,const FTimeValue & ExecutionDelay)
```

AST · строки 227–241

```
233 Если (UTCNow.IsValid() && ExecutionDelay > FTimeValue::GetZero())
235   Если (!ASAST.IsValid() || UTCNow > ASAST)
237     Записывает в ASAST значение UTCNow
240 Записывает в DownloadDelayTime значение ExecutionDelay
```

<a id="sym-446526"></a>

## Electra::FStreamSegmentRequestCommon::GetExecuteAtUTCTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 243 · function

```
FTimeValue Electra::FStreamSegmentRequestCommon::GetExecuteAtUTCTime() const
```

AST · строки 243–251

```
245 Объявляет — FTimeValue When = ASAST;
246 Если (DownloadDelayTime.IsValid())
248   Обновляет When операцией += с DownloadDelayTime
250 Возвращает When
```

<a id="sym-446527"></a>

## Electra::FStreamSegmentRequestCommon::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 253 · function

```
EStreamType Electra::FStreamSegmentRequestCommon::GetType() const
```

AST · строки 253–256

```
255 Возвращает StreamType
```

<a id="sym-446528"></a>

## Electra::FStreamSegmentRequestCommon::GetDependentStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 258 · function

```
void Electra::FStreamSegmentRequestCommon::GetDependentStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutDependentStreams) const
```

AST · строки 258–293

```
260 Вызывает OutDependentStreams.Empty()
261 Если (DependentStreams.Num())
263   Перебор — for(auto& Stream : DependentStreams)
265     Вызывает OutDependentStreams.Emplace(Stream)
268 Иначе
268   Если (bIsMultiplex)
270     Объявляет — TArray<EStreamType> DepTypes;
271     Если (!bIgnoreVideo)
273       Вызывает DepTypes.Emplace(EStreamType::Video)
275     Если (!bIgnoreAudio)
277       Вызывает DepTypes.Emplace(EStreamType::Audio)
279     Если (!bIgnoreSubtitles)
281       Вызывает DepTypes.Emplace(EStreamType::Subtitle)
283     Перебор — for(auto& dpTyp : DepTypes)
285       Если (dpTyp != StreamType)
287         Объявляет — TSharedPtrTS<FStreamSegmentRequestCommon> Dep = MakeSharedTS<FStreamSegmentRequestCommon>();
288         Записывает в Dep->StreamType значение dpTyp
289         Вызывает OutDependentStreams.Emplace(Dep)
```

<a id="sym-446529"></a>

## Electra::FStreamSegmentRequestCommon::GetRequestedStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 295 · function

```
void Electra::FStreamSegmentRequestCommon::GetRequestedStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutRequestedStreams)
```

AST · строки 295–302

```
297 Вызывает OutRequestedStreams.Empty()
298 Перебор — for(auto& Stream : DependentStreams)
300   Вызывает OutRequestedStreams.Emplace(Stream)
```

<a id="sym-446530"></a>

## Electra::FStreamSegmentRequestCommon::GetEndedStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 304 · function

```
void Electra::FStreamSegmentRequestCommon::GetEndedStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutAlreadyEndedStreams)
```

AST · строки 304–318

```
306 Вызывает OutAlreadyEndedStreams.Empty()
307 Если (bIsEOSSegment)
309   Вызывает OutAlreadyEndedStreams.Push(SharedThis(this))
311 Цикл — for(int32 i=0; i<DependentStreams.Num(); ++i)
313   Если (DependentStreams[i]->bIsEOSSegment)
315     Вызывает OutAlreadyEndedStreams.Push(DependentStreams[i])
```

<a id="sym-446531"></a>

## Electra::FStreamSegmentRequestCommon::GetFirstPTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 320 · function

```
FTimeValue Electra::FStreamSegmentRequestCommon::GetFirstPTS() const
```

AST · строки 320–325

```
322 Объявляет — FTimeValue First = AST + AdditionalAdjustmentTime + PeriodStart + FTimeValue((Segment.bFrameAccuracyRequired ? Segment.MediaLocalFirstPTS : Segment.Time) - Segment.PTO, Segment.Timescale);
323 Вызывает First.SetSequenceIndex(TimestampSequenceIndex)
324 Возвращает First
```

<a id="sym-446532"></a>

## Electra::FStreamSegmentRequestCommon::GetTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 327 · function

```
FTimeRange Electra::FStreamSegmentRequestCommon::GetTimeRange() const
```

AST · строки 327–335

```
329 Объявляет — FTimeRange tr;
330 Записывает в tr.Start значение AST + AdditionalAdjustmentTime + PeriodStart + FTimeValue(Segment.Time - Segment.PTO, Segment.Timescale)
331 Записывает в tr.End значение AST + AdditionalAdjustmentTime + PeriodStart + FTimeValue(Segment.Time + Segment.Duration - Segment.PTO, Segment.Timescale)
332 Вызывает tr.Start.SetSequenceIndex(TimestampSequenceIndex)
333 Вызывает tr.End.SetSequenceIndex(TimestampSequenceIndex)
334 Возвращает tr
```

<a id="sym-446533"></a>

## Electra::FStreamSegmentRequestCommon::GetQualityIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 337 · function

```
int32 Electra::FStreamSegmentRequestCommon::GetQualityIndex() const
```

Возвращает результат Representation->GetQualityIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает Representation->GetQualityIndex()
```

<a id="sym-446534"></a>

## Electra::FStreamSegmentRequestCommon::GetBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 342 · function

```
int32 Electra::FStreamSegmentRequestCommon::GetBitrate() const
```

Возвращает результат Representation->GetBitrate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает Representation->GetBitrate()
```

<a id="sym-446535"></a>

## Electra::FStreamSegmentRequestCommon::GetDownloadStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 347 · function

```
void Electra::FStreamSegmentRequestCommon::GetDownloadStats(Metrics::FSegmentDownloadStats & OutStats) const
```

Выполняет присваивание OutStats из DownloadStats. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 347–350

```
349 Записывает в OutStats значение DownloadStats
```

<a id="sym-446536"></a>

## Electra::FStreamSegmentRequestCommon::GetStartupDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 352 · function

```
bool Electra::FStreamSegmentRequestCommon::GetStartupDelay(FTimeValue & OutStartTime,FTimeValue & OutTimeIntoSegment,FTimeValue & OutSegmentDuration) const
```

AST · строки 352–363

```
354 Вызывает check(DependentStreams.Num())
355 Если (DependentStreams.Num())
357   Вызывает OutTimeIntoSegment.SetFromND(DependentStreams[0]->Segment.MediaLocalFirstAUTime - DependentStreams[0]->Segment.Time, DependentStreams[0]->Segment.Timescale, 0)
358   Вызывает OutSegmentDuration.SetFromND(DependentStreams[0]->Segment.Duration, DependentStreams[0]->Segment.Timescale, 0)
359   Записывает в OutStartTime значение DependentStreams[0]->GetFirstPTS()
360   Возвращает true
362 Возвращает false
```

<a id="sym-446537"></a>

## Electra::__anoned4040660211::FMediaSegmentBoxCallback::OnFoundBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 376 · function

```
IParserISO14496_12::IBoxCallback::EParseContinuation Electra::__anoned4040660211::FMediaSegmentBoxCallback::OnFoundBox(IParserISO14496_12::FBoxType Box,int64 BoxSizeInBytes,int64 FileDataOffset,int64 BoxDataOffset)
```

AST · строки 376–394

```
378 Если (Box == IParserISO14496_12::BoxType_moof)
380   Объявляет — FMoofInfo& moof = Moofs.Emplace_GetRef();
381   Записывает в moof.MoofPos значение FileDataOffset
382   Записывает в moof.MoofSize значение BoxSizeInBytes
384 Иначе
384   Если (Box == IParserISO14496_12::BoxType_mdat)
386     Если (Moofs.Num())
388       Объявляет — FMoofInfo& moof = Moofs.Last();
389       Записывает в moof.MdatPos значение FileDataOffset
390       Записывает в moof.MdatSize значение BoxSizeInBytes
393 Возвращает Box == IParserISO14496_12::BoxType_mdat ? IParserISO14496_12::IBoxCallback::EParseContinuation::Stop : IParserISO14496_12::IBoxCallback::EParseContinuation::Continue
```

<a id="sym-446538"></a>

## Electra::__anoned4040660211::FMediaSegmentBoxCallback::OnEndOfBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 395 · function

```
IParserISO14496_12::IBoxCallback::EParseContinuation Electra::__anoned4040660211::FMediaSegmentBoxCallback::OnEndOfBox(IParserISO14496_12::FBoxType Box,int64 BoxSizeInBytes,int64 FileDataOffset,int64 BoxDataOffset)
```

AST · строки 395–396

```
396 Возвращает IParserISO14496_12::IBoxCallback::EParseContinuation::Continue
```

<a id="sym-446539"></a>

## Electra::FStreamSegmentReaderCommon::FStreamSegmentReaderCommon

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 412 · function

```
Electra::FStreamSegmentReaderCommon::FStreamSegmentReaderCommon()
```

AST · строки 412–414

```
413 Пустое тело функции.
```

<a id="sym-446540"></a>

## Electra::FStreamSegmentReaderCommon::~FStreamSegmentReaderCommon

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 416 · function

```
Electra::FStreamSegmentReaderCommon::~FStreamSegmentReaderCommon()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 416–419

```
418 Вызывает Close()
```

<a id="sym-446541"></a>

## Electra::FStreamSegmentReaderCommon::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 421 · function

```
UEMediaError Electra::FStreamSegmentReaderCommon::Create(IPlayerSessionServices * InPlayerSessionService,const IStreamReader::CreateParam & InCreateParam)
```

AST · строки 421–447

```
423 Вызывает check(InPlayerSessionService)
424 Записывает в PlayerSessionService значение InPlayerSessionService
426 Если (!InCreateParam.MemoryProvider || !InCreateParam.EventListener)
428   Возвращает UEMEDIA_ERROR_BAD_ARGUMENTS
431 Записывает в bIsStarted значение true
432 Цикл — for(int32 i=0; i<FMEDIA_STATIC_ARRAY_COUNT(StreamHandlers); ++i)
434   Записывает в StreamHandlers[i].PlayerSessionService значение PlayerSessionService
435   Записывает в StreamHandlers[i].Parameters значение InCreateParam
436   Записывает в StreamHandlers[i].bTerminate значение false
437   Записывает в StreamHandlers[i].bWasStarted значение false
438   Записывает в StreamHandlers[i].bRequestCanceled значение false
439   Записывает в StreamHandlers[i].bSilentCancellation значение false
440   Записывает в StreamHandlers[i].bHasErrored значение false
441   Вызывает StreamHandlers[i].IsIdleSignal.Signal()
442   Вызывает StreamHandlers[i].ThreadSetName(i==0 ? "Electra video segment loader" : i==1 ? "Electra audio segment loader" : "Electra subtitle segment loader")
446 Возвращает UEMEDIA_ERROR_OK
```

<a id="sym-446542"></a>

## Electra::FStreamSegmentReaderCommon::LoadsMultiplexedTracksSequentially

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 449 · function

```
bool Electra::FStreamSegmentReaderCommon::LoadsMultiplexedTracksSequentially()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 449–452

```
451 Возвращает false
```

<a id="sym-446543"></a>

## Electra::FStreamSegmentReaderCommon::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 454 · function

```
void Electra::FStreamSegmentReaderCommon::Close()
```

AST · строки 454–476

```
456 Если (bIsStarted)
458   Записывает в bIsStarted значение false
460   Цикл — for(int32 i=0; i<FMEDIA_STATIC_ARRAY_COUNT(StreamHandlers); ++i)
462     Записывает в StreamHandlers[i].bTerminate значение true
463     Вызывает StreamHandlers[i].Cancel(true)
464     Вызывает StreamHandlers[i].SignalWork()
467   Цикл — for(int32 i=0; i<FMEDIA_STATIC_ARRAY_COUNT(StreamHandlers); ++i)
469     Если (StreamHandlers[i].bWasStarted)
471       Вызывает StreamHandlers[i].ThreadWaitDone()
472       Вызывает StreamHandlers[i].ThreadReset()
```

<a id="sym-446544"></a>

## Electra::FStreamSegmentReaderCommon::AddRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 478 · function

```
IStreamReader::EAddResult Electra::FStreamSegmentReaderCommon::AddRequest(uint32 CurrentPlaybackSequenceID,TSharedPtrTS<IStreamSegment> InRequest)
```

AST · строки 478–531

```
480 Объявляет — TSharedPtrTS<FStreamSegmentRequestCommon> Request = StaticCastSharedPtr<FStreamSegmentRequestCommon>(InRequest);
482 Если (Request->bIsInitialStartRequest)
484   Вызывает PostError(PlayerSessionService, TEXT("Initial start request segments cannot be enqueued!"), 0)
485   Возвращает IStreamReader::EAddResult::Error
487 Иначе
490   Объявляет — FStreamHandler* Handler = nullptr;
491   Выбор ветви — switch(Request->GetType())
493     Ветка EStreamType::Video
494       Записывает в Handler значение &StreamHandlers[0]
495       Выходит из ближайшего цикла или switch — break;
496     Ветка EStreamType::Audio
497       Записывает в Handler значение &StreamHandlers[1]
498       Выходит из ближайшего цикла или switch — break;
499     Ветка EStreamType::Subtitle
500       Записывает в Handler значение &StreamHandlers[2]
501       Выходит из ближайшего цикла или switch — break;
502     Ветка default
503       Выходит из ближайшего цикла или switch — break;
505   Если (!Handler)
507     Вызывает ErrorDetail.SetMessage(FString::Printf(TEXT("No handler for stream type")))
508     Возвращает IStreamReader::EAddResult::Error
511   Объявляет — bool bIsIdle = Handler->IsIdleSignal.WaitTimeout(1000 * 1000);
512   Если (!bIsIdle)
514     Вызывает ErrorDetail.SetMessage(FString::Printf(TEXT("The handler for this stream type is busy!?")))
515     Возвращает IStreamReader::EAddResult::Error
518   Вызывает Request->SetPlaybackSequenceID(CurrentPlaybackSequenceID)
519   Если (!Handler->bWasStarted)
521     Вызывает Handler->ThreadStart(FMediaRunnable::FStartDelegate::CreateRaw(Handler, &FStreamHandler::WorkerThread))
522     Записывает в Handler->bWasStarted значение true
525   Записывает в Handler->bRequestCanceled значение false
526   Записывает в Handler->bSilentCancellation значение false
527   Записывает в Handler->CurrentRequest значение Request
528   Вызывает Handler->SignalWork()
530 Возвращает IStreamReader::EAddResult::Added
```

<a id="sym-446545"></a>

## Electra::FStreamSegmentReaderCommon::CancelRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 533 · function

```
void Electra::FStreamSegmentReaderCommon::CancelRequest(EStreamType StreamType,bool bSilent)
```

AST · строки 533–547

```
535 Если (StreamType == EStreamType::Video)
537   Вызывает StreamHandlers[0].Cancel(bSilent)
539 Иначе
539   Если (StreamType == EStreamType::Audio)
541     Вызывает StreamHandlers[1].Cancel(bSilent)
543   Иначе
543     Если (StreamType == EStreamType::Subtitle)
545       Вызывает StreamHandlers[2].Cancel(bSilent)
```

<a id="sym-446546"></a>

## Electra::FStreamSegmentReaderCommon::CancelRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 549 · function

```
void Electra::FStreamSegmentReaderCommon::CancelRequests()
```

AST · строки 549–555

```
551 Цикл — for(int32 i=0; i<FMEDIA_STATIC_ARRAY_COUNT(StreamHandlers); ++i)
553   Вызывает StreamHandlers[i].Cancel(false)
```

<a id="sym-446547"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FStreamHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 561 · function

```
Electra::FStreamSegmentReaderCommon::FStreamHandler::FStreamHandler()
```

Границы Ctags · строки 561–562

```
562 Пустое тело функции.
```

<a id="sym-446548"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::~FStreamHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 564 · function

```
Electra::FStreamSegmentReaderCommon::FStreamHandler::~FStreamHandler()
```

Границы Ctags · строки 564–568

```
565 Пустое тело функции.
```

<a id="sym-446549"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::Cancel

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 570 · function

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::Cancel(bool bSilent)
```

Границы Ctags · строки 570–574

```
572 Записывает в bSilentCancellation значение bSilent
573 Записывает в bRequestCanceled значение true
```

<a id="sym-446550"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::SignalWork

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 576 · function

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::SignalWork()
```

Передаёт управление WorkSignal.Release без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 576–579

```
578 Вызывает WorkSignal.Release()
```

<a id="sym-446551"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::WorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 581 · function

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::WorkerThread()
```

Границы Ctags · строки 581–612

```
583 Вызывает LLM_SCOPE(ELLMTag::ElectraPlayer)
585 Записывает в StreamSelector значение PlayerSessionService->GetStreamSelector()
586 Если (StreamSelector.IsValid())
588   Цикл с условием — while(!bTerminate)
590     Вызывает WorkSignal.Obtain()
591     Если (!bTerminate)
593       Если (CurrentRequest.IsValid())
595         Вызывает IsIdleSignal.Reset()
596         Если (!bRequestCanceled)
598           Вызывает HandleRequest()
600         Иначе
602           Вызывает CurrentRequest.Reset()
604         Вызывает IsIdleSignal.Signal()
606       Записывает в bRequestCanceled значение false
607       Записывает в bSilentCancellation значение false
611 Вызывает StreamSelector.Reset()
```

<a id="sym-446552"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::SetError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 614 · function

```
FStreamSegmentReaderCommon::FStreamHandler::EHandleResult Electra::FStreamSegmentReaderCommon::FStreamHandler::SetError(const FString & InMessage,uint16 InCode)
```

Границы Ctags · строки 614–622

```
616 Вызывает SegmentError.SetError(UEMEDIA_ERROR_FORMAT_ERROR)
617 Вызывает SegmentError.SetFacility(Facility::EFacility::CommonSegmentReader)
618 Вызывает SegmentError.SetCode(InCode)
619 Вызывает SegmentError.SetMessage(InMessage)
620 Записывает в bHasErrored значение true
621 Возвращает EHandleResult::Failed
```

<a id="sym-446553"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HasErrored

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 624 · function

```
bool Electra::FStreamSegmentReaderCommon::FStreamHandler::HasErrored() const
```

Границы Ctags · строки 624–627

```
626 Возвращает bHasErrored
```

<a id="sym-446554"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 629 · function

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

Передаёт управление PlayerSessionService->PostLog с аргументами Facility::EFacility::DASHStreamReader, Level, Message. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 629–632

```
631 Вызывает PlayerSessionService->PostLog(Facility::EFacility::DASHStreamReader, Level, Message)
```

<a id="sym-446555"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HTTPProgressCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 634 · function

```
int32 Electra::FStreamSegmentReaderCommon::FStreamHandler::HTTPProgressCallback(const IElectraHttpManager::FRequest * InHTTPRequest)
```

Границы Ctags · строки 634–641

```
636 Вызывает HTTPUpdateStats(MEDIAutcTime::Current(), InHTTPRequest)
637 Операция — ++ProgressReportCount
640 Возвращает HasReadBeenAborted() ? 1 : 0
```

<a id="sym-446556"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HTTPCompletionCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 643 · function

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::HTTPCompletionCallback(const IElectraHttpManager::FRequest * InHTTPRequest)
```

Границы Ctags · строки 643–647

```
645 Вызывает HTTPUpdateStats(FTimeValue::GetInvalid(), InHTTPRequest)
646 Записывает в bHasErrored значение CurrentConnectionInfo.StatusInfo.ErrorDetail.IsError()
```

<a id="sym-446557"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HTTPUpdateStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 649 · function

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::HTTPUpdateStats(const FTimeValue & CurrentTime,const IElectraHttpManager::FRequest * InHTTPRequest)
```

Границы Ctags · строки 649–663

```
652 Объявляет — FScopeLock lock(&MetricUpdateLock);
653 Записывает в CurrentConnectionInfo значение InHTTPRequest->ConnectionInfo
654 Если (CurrentConnectionInfo.EffectiveURL.Len())
656   Записывает в DownloadStats.URL.URL значение CurrentConnectionInfo.EffectiveURL
658 Записывает в DownloadStats.HTTPStatusCode значение CurrentConnectionInfo.StatusInfo.HTTPStatus
659 Записывает в DownloadStats.TimeToFirstByte значение CurrentConnectionInfo.TimeUntilFirstByte
660 Записывает в DownloadStats.TimeToDownload значение ((CurrentTime.IsValid() ? CurrentTime : CurrentConnectionInfo.RequestEndTime) - CurrentConnectionInfo.RequestStartTime).GetAsSeconds()
661 Записывает в DownloadStats.ByteSize значение CurrentConnectionInfo.ContentLength
662 Записывает в DownloadStats.NumBytesDownloaded значение CurrentConnectionInfo.BytesReadSoFar
```

<a id="sym-446558"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 665 · function

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleRequest()
```

Границы Ctags · строки 665–891

```
667 Объявляет — TSharedPtrTS<FStreamSegmentRequestCommon> Request = CurrentRequest;
668 Вызывает check(Request.IsValid())
669 Если (!Request.IsValid())
671   Завершает вызов без значения
674 Вызывает check(Request->StreamingProtocol != FStreamSegmentRequestCommon::EStreamingProtocol::Undefined)
677 Вызывает DownloadStats.ResetOutput()
678 Записывает в DownloadStats.StreamType значение Request->GetType()
679 Записывает в DownloadStats.MediaAssetID значение Request->Period.IsValid() ? Request->Period->GetUniqueIdentifier() : ""
680 Записывает в DownloadStats.AdaptationSetID значение Request->AdaptationSet.IsValid() ? Request->AdaptationSet->GetUniqueIdentifier() : ""
681 Записывает в DownloadStats.RepresentationID значение Request->Representation.IsValid() ? Request->Representation->GetUniqueIdentifier() : ""
682 Записывает в DownloadStats.PresentationTime значение Request->GetFirstPTS().GetAsSeconds()
683 Объявляет — FTimeValue SegmentDuration(Request->Segment.Duration, Request->Segment.Timescale, 0);
684 Записывает в DownloadStats.Duration значение SegmentDuration.GetAsSeconds()
685 Записывает в DownloadStats.Bitrate значение Request->GetBitrate()
686 Записывает в DownloadStats.QualityIndex значение Request->QualityIndex
687 Записывает в DownloadStats.HighestQualityIndex значение Request->MaxQualityIndex
688 Записывает в DownloadStats.RetryNumber значение Request->NumOverallRetries
691 Записывает в bHasErrored значение false
692 Записывает в bAbortedByABR значение false
693 Записывает в bAllowEarlyEmitting значение false
694 Записывает в bFillRemainingDuration значение false
695 Вызывает ABRAbortReason.Empty()
696 Записывает в ProgressReportCount значение 0
697 Вызывает SegmentError.Clear()
698 Записывает в CurrentConnectionInfo значение HTTP::FConnectionInfo()
701 Вызывает FetchInitSegment(Request)
704 Если (!SegmentError.IsOK())
706   Записывает в bHasErrored значение true
707   Если (DownloadStats.FailureReason.IsEmpty())
709     Записывает в DownloadStats.FailureReason значение SegmentError.GetMessage()
711   Записывает в Request->ConnectionInfo значение CurrentConnectionInfo
712   Записывает в Request->DownloadStats значение DownloadStats
713   Вызывает CurrentRequest.Reset()
714   Если (!bSilentCancellation)
716     Вызывает StreamSelector->ReportDownloadEnd(DownloadStats)
717     Вызывает Parameters.EventListener->OnFragmentClose(Request)
719   Завершает вызов без значения
723 Объявляет — bool bContinue = true;
726 Вызывает HandleCommonMediaBegin(Request)
729 Объявляет — EHandleResult SegmentHandleResult = EHandleResult::Failed;
730 Объявляет — EMediaSegmentTriggerResult DownloadTriggerResult = TriggerMediaSegmentDownload(Request);
731 Если (DownloadTriggerResult == EMediaSegmentTriggerResult::DontHandle)
733   Записывает в SegmentHandleResult значение EHandleResult::Finished
735 Иначе
735   Если (DownloadTriggerResult == EMediaSegmentTriggerResult::IsFiller)
737     Записывает в bFillRemainingDuration значение true
738     Если (Request->StreamingProtocol == FStreamSegmentRequestCommon::EStreamingProtocol::DASH)
740       Если (Request->ExpectedContainerFormat == FStreamSegmentRequestCommon::EContainerFormat::ISO_14496_12)
742         Записывает в SegmentHandleResult значение Stream::CVarElectraStreamUseLegacyMP4.GetValueOnAnyThread() ? HandleMP4MediaLegacy(Request) : HandleMP4Media(Request)
744       Иначе
744         Если (Request->ExpectedContainerFormat == FStreamSegmentRequestCommon::EContainerFormat::Matroska_WebM)
746           Записывает в SegmentHandleResult значение HandleMKVMedia(Request)
748         Иначе
750           Вызывает unimplemented()
753     Иначе
755       Записывает в SegmentHandleResult значение HandleFillerDataSetup(Request)
758   Иначе
758     Если (DownloadTriggerResult == EMediaSegmentTriggerResult::IsSideloaded)
760       Записывает в SegmentHandleResult значение HandleSideloadedMedia(Request)
762     Иначе
766       Если (Request->StreamingProtocol == FStreamSegmentRequestCommon::EStreamingProtocol::HLS && Request->DrmMedia.DrmClient.IsValid())
770         Если (Request->DrmMedia.DrmClient->CreateDecrypter(Decrypter, Request->DrmMedia.DrmMimeType) != ElectraCDM::ECDMError::Success)
772           Вызывает SetError(FString::Printf(TEXT("Failed to create segment decrypter: \"%s\""), *Request->DrmMedia.DrmClient->GetLastErrorMessage()), INTERNAL_SEG_ERROR_FAILED_TO_DECRYPT)
773           Записывает в bHasErrored значение true
774           Записывает в bContinue значение false
776         Иначе
776           Если (Decrypter->IsBlockStreamDecrypter())
778             Записывает в ReadBuffer.BlockDecrypter значение MoveTemp(Decrypter)
779             Записывает в ReadBuffer.BlockDecrypterIV значение Request->DrmMedia.DrmIV
780             Записывает в ReadBuffer.BlockDecrypterKID значение Request->DrmMedia.DrmKID
781             Записывает в ReadBuffer.bIsEncrypted значение true
782             Записывает в ReadBuffer.bDecrypterReady значение false
784         Вызывает Decrypter.Reset()
789       Объявляет — const int32 kNumProbeBytesNeeded = 16;
790       Объявляет — uint8 ProbeBytes[kNumProbeBytesNeeded] {};
791       Если (bContinue)
793         Цикл с условием — while(!ReadBuffer.WaitUntilSizeAvailable(kNumProbeBytesNeeded, 1000*20))
795           Если (HasErrored() || HasReadBeenAborted())
797             Записывает в bContinue значение false
798             Выходит из ближайшего цикла или switch — break;
801         Если (bContinue)
803           Объявляет — FScopeLock ProbeBufferLock(ReadBuffer.GetLock());
804           Объявляет — const uint8* MediaDataPtr = ReadBuffer.GetLinearReadData();
805           Объявляет — int32 NumProbeBytes = Utils::Min((int32) ReadBuffer.GetLinearReadSize(), (int32)kNumProbeBytesNeeded);
806           Вызывает FMemory::Memcpy(ProbeBytes, ReadBuffer.GetLinearReadData(), NumProbeBytes)
811       Если (bContinue)
813         Объявляет — int32 ID3HeaderSize = 0;
815         Объявляет — FStreamSegmentRequestCommon::EContainerFormat ContainerFormat = Request->ExpectedContainerFormat;
816         Объявляет — auto GetUINT32BE = [](const uint8* InData) -> uint32 { return (static_cast<uint32>(InData[0]) << 24) | (static_cast<uint32>(InData[1]) << 16) | (static_cast<uint32>(InData[2]) << 8) | static_cast<uint32>(InData[3]); };
821         Объявляет — const uint32 boxName = GetUINT32BE(ProbeBytes + 4);
822         Если (boxName == MP4Utilities::MakeBoxAtom('s','t','y','p') || boxName == MP4Utilities::MakeBoxAtom('m','o','o','f') || boxName == MP4Utilities::MakeBoxAtom('s','i','d','x') || boxName == MP4Utilities::MakeBoxAtom('f','t','y','p') || boxName == MP4Utilities::MakeBoxAtom('m','o','o','v') || boxName == MP4Utilities::MakeBoxAtom('e','m','s','g') || boxName == MP4Utilities::MakeBoxAtom('f','r','e','e') || boxName == MP4Utilities::MakeBoxAtom('s','k','i','p') || boxName == MP4Utilities::MakeBoxAtom('s','s','i','x') || boxName == MP4Utilities::MakeBoxAtom('p','r','f','t') || boxName == MP4Utilities::MakeBoxAtom('u','d','t','a'))
827           Записывает в ContainerFormat значение FStreamSegmentRequestCommon::EContainerFormat::ISO_14496_12
830         Иначе
830           Если (GetUINT32BE(ProbeBytes) == 0x1a45dfa3 || GetUINT32BE(ProbeBytes) == 0x1f43b675)
832             Записывает в ContainerFormat значение FStreamSegmentRequestCommon::EContainerFormat::Matroska_WebM
835           Иначе
835             Если (ProbeBytes[0] == 'I' && ProbeBytes[1] == 'D' && ProbeBytes[2] == '3' && ProbeBytes[3] != 0xff && ProbeBytes[4] != 0xff && ProbeBytes[6] < 0x80 && ProbeBytes[7] < 0x80 && ProbeBytes[8] < 0x80 && ProbeBytes[9] < 0x80)
838               Записывает в ID3HeaderSize значение (int32) (10U + (ProbeBytes[6] << 21U) + (ProbeBytes[7] << 14U) + (ProbeBytes[8] << 7U) + ProbeBytes[9])
839               Записывает в ContainerFormat значение FStreamSegmentRequestCommon::EContainerFormat::ID3_Raw
843             Иначе
843               Если (IsWebVTTHeader(ProbeBytes, 9) || (InitSegmentData.IsType<TSharedPtrTS<const TArray<uint8>>>() && IsWebVTTHeader(InitSegmentData.Get<TSharedPtrTS<const TArray<uint8>>>()->GetData(), InitSegmentData.Get<TSharedPtrTS<const TArray<uint8>>>()->Num())))
846                 Записывает в ContainerFormat значение FStreamSegmentRequestCommon::EContainerFormat::WebVTT_Raw
849               Иначе
849                 Если (ProbeBytes[0] == 0x47)
851                   Записывает в ContainerFormat значение FStreamSegmentRequestCommon::EContainerFormat::ISO_13818_1
854         Если (ContainerFormat == FStreamSegmentRequestCommon::EContainerFormat::ISO_14496_12)
856           Записывает в SegmentHandleResult значение Stream::CVarElectraStreamUseLegacyMP4.GetValueOnAnyThread() ? HandleMP4MediaLegacy(Request) : HandleMP4Media(Request)
858         Иначе
858           Если (ContainerFormat == FStreamSegmentRequestCommon::EContainerFormat::Matroska_WebM)
860             Записывает в SegmentHandleResult значение HandleMKVMedia(Request)
862           Иначе
862             Если (ContainerFormat == FStreamSegmentRequestCommon::EContainerFormat::ISO_13818_1)
864               Записывает в SegmentHandleResult значение HandleTSMedia(Request)
866             Иначе
866               Если (ContainerFormat == FStreamSegmentRequestCommon::EContainerFormat::ID3_Raw)
868                 Записывает в SegmentHandleResult значение HandleID3RawMedia(Request, ID3HeaderSize)
870               Иначе
870                 Если (ContainerFormat == FStreamSegmentRequestCommon::EContainerFormat::WebVTT_Raw)
872                   Записывает в SegmentHandleResult значение HandleRawSubtitleMedia(Request)
874                 Иначе
876                   Если (ReadBuffer.DidDecryptionFail())
878                     Вызывает SetError(FString::Printf(TEXT("Failed to decrypt media segment")), INTERNAL_SEG_ERROR_FAILED_TO_DECRYPT)
880                   Иначе
882                     Вызывает SetError(FString::Printf(TEXT("Failed to determine format of media segment")), INTERNAL_SEG_ERROR_BAD_SEGMENT_TYPE)
884                   Записывает в bHasErrored значение true
890 Вызывает HandleCommonMediaEnd(SegmentHandleResult, Request)
```

<a id="sym-446559"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleRequest::__anoned4040660302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 817 · function

```
uint32 Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleRequest::__anoned4040660302(const uint8* InData)
```

Лямбда AST · строки 817–819

```
816 Захват лямбды — []
818 Возвращает (static_cast<uint32>(InData[0]) << 24) | (static_cast<uint32>(InData[1]) << 16) | (static_cast<uint32>(InData[2]) << 8) | static_cast<uint32>(InData[3])
```

<a id="sym-446560"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::SetupSegmentDownloadStatsFromConnectionInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 893 · function

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::SetupSegmentDownloadStatsFromConnectionInfo(const HTTP::FConnectionInfo & ci)
```

Границы Ctags · строки 893–904

```
895 Записывает в DownloadStats.HTTPStatusCode значение ci.StatusInfo.HTTPStatus
896 Записывает в DownloadStats.TimeToFirstByte значение ci.TimeUntilFirstByte
897 Записывает в DownloadStats.TimeToDownload значение (ci.RequestEndTime - ci.RequestStartTime).GetAsSeconds()
898 Записывает в DownloadStats.ByteSize значение ci.ContentLength
899 Записывает в DownloadStats.NumBytesDownloaded значение ci.BytesReadSoFar
900 Если (DownloadStats.FailureReason.IsEmpty())
902   Записывает в DownloadStats.FailureReason значение ci.StatusInfo.ErrorDetail.GetMessage()
```

<a id="sym-446561"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FetchInitSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 911 · function

```
bool Electra::FStreamSegmentReaderCommon::FStreamHandler::FetchInitSegment(TSharedPtrTS<FStreamSegmentRequestCommon> InRequest)
```

Границы Ctags · строки 911–1463

```
913 Вызывает check(InRequest.IsValid())
915 Объявляет — const FSegmentInformationCommon& segInfo = InRequest->Segment;
916 Объявляет — FSegmentInformationCommon::FURL InitURLToUse(segInfo.InitializationURL);
917 Объявляет — bool bFetchFromSelfInitializing = false;
920 Если (segInfo.bIsSideload)
922   Возвращает true
926 Записывает в DownloadStats.StatsID значение FMediaInterlockedIncrement(UniqueDownloadID)
927 Записывает в DownloadStats.SegmentType значение Metrics::ESegmentType::Init
928 Записывает в DownloadStats.URL значение InitURLToUse.Url
929 Записывает в DownloadStats.Range значение InitURLToUse.Range
930 Записывает в DownloadStats.SteeringID значение InitURLToUse.SteeringID
933 Если (InRequest->StreamingProtocol == FStreamSegmentRequestCommon::EStreamingProtocol::DASH)
937   Если (InRequest->ExpectedContainerFormat == FStreamSegmentRequestCommon::EContainerFormat::ISO_14496_12)
939     Если (InitURLToUse.Url.URL.IsEmpty() || (InitURLToUse.Range.IsEmpty() && InitURLToUse.Url.URL.Equals(segInfo.MediaURL.Url.URL)))
941       Объявляет — FString InitRange(InitURLToUse.Range);
942       Если (InitURLToUse.Url.URL.IsEmpty())
944         Записывает в InitURLToUse значение segInfo.MediaURL
946       Записывает в InitURLToUse.Range значение MoveTemp(InitRange)
947       Если (InitURLToUse.Range.IsEmpty())
949         Записывает в bFetchFromSelfInitializing значение true
950         Записывает в DownloadStats.URL значение InitURLToUse.Url
951         Записывает в DownloadStats.Range значение InitURLToUse.Range
956 Иначе
956   Если (InRequest->StreamingProtocol == FStreamSegmentRequestCommon::EStreamingProtocol::HLS)
962   Иначе
964     Вызывает SetError(FString::Printf(TEXT("Unimplemented streaming protocol")), INTERNAL_SEG_ERROR_UNSUPPORTED_PROTOCOL)
965     Возвращает false
969 Если (InitURLToUse.Url.URL.IsEmpty())
971   Возвращает true
975 Объявляет — TSharedPtrTS<IPlayerEntityCache> EntityCache = PlayerSessionService ? PlayerSessionService->GetEntityCache() : nullptr;
976 Если (EntityCache.IsValid())
978   Объявляет — IPlayerEntityCache::FCacheItem CachedItem;
979   Если (EntityCache->GetCachedEntity(CachedItem, InitURLToUse.Url.URL, InitURLToUse.Range))
981     Если (CachedItem.ParsedMOOV.IsValid())
983       Вызывает InitSegmentData.Emplace<TSharedPtrTS<FParsedMOOVCommon>>(CachedItem.ParsedMOOV)
984       Записывает в DownloadStats.bWasSuccessful значение true
986     Иначе
986       Если (CachedItem.Parsed14496_12Data.IsValid())
988         Вызывает InitSegmentData.Emplace<TSharedPtrTS<const IParserISO14496_12>>(CachedItem.Parsed14496_12Data)
989         Записывает в DownloadStats.bWasSuccessful значение true
991       Иначе
991         Если (CachedItem.ParsedMatroskaData.IsValid())
993           Вызывает InitSegmentData.Emplace<TSharedPtrTS<const IParserMKV>>(CachedItem.ParsedMatroskaData)
994           Записывает в DownloadStats.bWasSuccessful значение true
996         Иначе
996           Если (CachedItem.RawPayloadData.IsValid())
998             Вызывает InitSegmentData.Emplace<TSharedPtrTS<const TArray<uint8>>>(CachedItem.RawPayloadData)
999             Записывает в DownloadStats.bWasSuccessful значение true
1001     Возвращает true
1005 Объявляет — FStreamSegmentRequestCommon::EContainerFormat ContainerFormat = InRequest->ExpectedContainerFormat;
1007 Записывает в CurrentConnectionInfo значение HTTP::FConnectionInfo()
1008 Объявляет — FGenericDataReader StaticSegmentDataReader;
1009 Объявляет — TArray<HTTP::FHTTPHeader> ReqHeaders;
1010 Если (InitURLToUse.CustomHeader.Len() && InRequest->StreamingProtocol == FStreamSegmentRequestCommon::EStreamingProtocol::DASH)
1012   Вызывает ReqHeaders.Emplace(HTTP::FHTTPHeader({DASH::HTTPHeaderOptionName, InitURLToUse.CustomHeader}))
1015 Если (!bFetchFromSelfInitializing)
1017   Объявляет — TSharedPtrTS<FHTTPResourceRequest> rr = MakeSharedTS<FHTTPResourceRequest>();
1018   Объявляет — TSharedPtr<FHTTPResourceRequestCompletionSignal, ESPMode::ThreadSafe> rrsig = FHTTPResourceRequestCompletionSignal::Create();
1020   Объявляет — FString InitSegmentUrl(InitURLToUse.Url.URL);
1022   Объявляет — FCMCDHandler::FRequestObjectInfo ri;
1023   Записывает в ri.MediaStreamType значение InRequest->StreamType
1024   Записывает в ri.EncodedBitrate значение InRequest->GetBitrate()
1025   Вызывает PlayerSessionService->GetCMCDHandler()->SetupRequestObject(FCMCDHandler::ERequestType::InitSegment, FCMCDHandler::EObjectType::InitSegment, InitSegmentUrl, ReqHeaders, InitURLToUse.Url.CDN, ri)
1027   Вызывает rr->Verb(TEXT("GET")).URL(InitSegmentUrl).Range(InitURLToUse.Range).Headers(ReqHeaders).AcceptEncoding(TEXT("identity")) .ConnectionTimeout(FTimeValue().SetFromMilliseconds(5000)).NoDataTimeout(FTimeValue().SetFromMilliseconds(2000)) .StreamTypeAndQuality(InRequest->StreamType, InRequest->QualityIndex, InRequest->MaxQualityIndex) .CompletionSignal(rrsig) .StartGet(PlayerSessionService)
1032   Цикл с условием — while(!rrsig->WaitTimeout(1000 * 10))
1034     Если (HasReadBeenAborted())
1036       Вызывает rr->Cancel()
1037       Выходит из ближайшего цикла или switch — break;
1040   Если (HasReadBeenAborted())
1042     Возвращает true
1044   Записывает в CurrentConnectionInfo значение *rr->GetConnectionInfo()
1046   Если (!InitSegmentUrl.Equals(InitURLToUse.Url.URL))
1050     Записывает в CurrentConnectionInfo.EffectiveURL значение PlayerSessionService->GetCMCDHandler()->RemoveParamsFromURL(CurrentConnectionInfo.EffectiveURL)
1053   Объявляет — TSharedPtrTS<FWaitableBuffer> ResponseBuffer = rr->GetResponseBuffer();
1055   Объявляет — bool bSuccessful = !rr->GetError() && ResponseBuffer.IsValid();
1056   Вызывает SetupSegmentDownloadStatsFromConnectionInfo(CurrentConnectionInfo)
1059   Если (!bSuccessful)
1062     Вызывает SetError(FString::Printf(TEXT("Init segment download error: %s"), *CurrentConnectionInfo.StatusInfo.ErrorDetail.GetMessage()), INTERNAL_SEG_ERROR_INIT_SEGMENT_DOWNLOAD_ERROR)
1063     Возвращает false
1066   Если (ResponseBuffer->Num() < 6)
1069     Вызывает SetError(FString::Printf(TEXT("Init segment too small to contain relevant data")), INTERNAL_SEG_ERROR_INIT_SEGMENT_TOO_SHORT)
1070     Возвращает false
1074   Если (InRequest->StreamingProtocol == FStreamSegmentRequestCommon::EStreamingProtocol::HLS && InRequest->DrmInit.DrmClient.IsValid())
1079     Если (InRequest->DrmInit.DrmClient->CreateDecrypter(Decrypter, InRequest->DrmInit.DrmMimeType) != ElectraCDM::ECDMError::Success)
1081       Вызывает SetError(FString::Printf(TEXT("Failed to create segment decrypter: \"%s\""), *InRequest->DrmInit.DrmClient->GetLastErrorMessage()), INTERNAL_SEG_ERROR_FAILED_TO_DECRYPT)
1082       Возвращает false
1084     Иначе
1084       Если (Decrypter->IsBlockStreamDecrypter())
1087         Цикл с условием — while(!HasReadBeenAborted())
1089           Если (Decrypter->GetState() == ElectraCDM::ECDMState::WaitingForKey || Decrypter->GetState() == ElectraCDM::ECDMState::Idle)
1091             Вызывает FMediaRunnable::SleepMilliseconds(100)
1093           Иначе
1095             Выходит из ближайшего цикла или switch — break;
1098         Если (HasReadBeenAborted())
1100           Вызывает Decrypter.Reset()
1101           Возвращает true
1103         Если (Decrypter->GetState() != ElectraCDM::ECDMState::Ready)
1105           Вызывает SetError(FString::Printf(TEXT("Failed to create segment decrypter: \"%s\""), *InRequest->DrmInit.DrmClient->GetLastErrorMessage()), INTERNAL_SEG_ERROR_FAILED_TO_DECRYPT)
1106           Вызывает Decrypter.Reset()
1107           Записывает в DownloadStats.bParseFailure значение true
1108           Возвращает false
1111         Объявляет — ElectraCDM::FMediaCDMSampleInfo si;
1112         Записывает в si.IV значение InRequest->DrmInit.DrmIV
1113         Записывает в si.DefaultKID значение InRequest->DrmInit.DrmKID
1114         Объявляет — ElectraCDM::IMediaCDMDecrypter::IStreamDecryptHandle* BlockDecrypterHandle = nullptr;
1115         Объявляет — ElectraCDM::ECDMError err = Decrypter->BlockStreamDecryptStart(BlockDecrypterHandle, si);
1116         Объявляет — int32 NumDecrypted = 0;
1117         Если (err == ElectraCDM::ECDMError::Success)
1119           Записывает в err значение Decrypter->BlockStreamDecryptInPlace(BlockDecrypterHandle, NumDecrypted, ResponseBuffer->GetLinearReadData(), (int32) ResponseBuffer->GetLinearReadSize(), true)
1120           Вызывает Decrypter->BlockStreamDecryptEnd(BlockDecrypterHandle)
1121           Записывает в BlockDecrypterHandle значение nullptr
1123         Если (err != ElectraCDM::ECDMError::Success)
1125           Вызывает SetError(FString::Printf(TEXT("Failed to decrypt init segment: \"%s\""), *InRequest->DrmInit.DrmClient->GetLastErrorMessage()), INTERNAL_SEG_ERROR_FAILED_TO_DECRYPT)
1126           Вызывает Decrypter.Reset()
1127           Записывает в DownloadStats.bParseFailure значение true
1128           Возвращает false
1130         Вызывает ResponseBuffer->SetLinearReadSize(NumDecrypted)
1132     Вызывает Decrypter.Reset()
1136   Объявляет — const uint8* InitDataPtr = ResponseBuffer->GetLinearReadData();
1137   Объявляет — int64 InitDataSize = ResponseBuffer->GetLinearReadSize();
1138   Объявляет — auto GetUINT32BE = [](const uint8* InData) -> uint32 { return (static_cast<uint32>(InData[0]) << 24) | (static_cast<uint32>(InData[1]) << 16) | (static_cast<uint32>(InData[2]) << 8) | static_cast<uint32>(InData[3]); };
1143   Объявляет — const uint32 boxName = InitDataSize >= 8 ? GetUINT32BE(InitDataPtr + 4) : 0;
1144   Если (boxName == MP4Utilities::MakeBoxAtom('f','t','y','p') || boxName == MP4Utilities::MakeBoxAtom('f','r','e','e') || boxName == MP4Utilities::MakeBoxAtom('s','k','i','p') || boxName == MP4Utilities::MakeBoxAtom('p','d','i','n') || boxName == MP4Utilities::MakeBoxAtom('u','d','t','a'))
1147     Вызывает StaticSegmentDataReader.SetSourceBuffer(ResponseBuffer)
1148     Записывает в ContainerFormat значение FStreamSegmentRequestCommon::EContainerFormat::ISO_14496_12
1151   Иначе
1151     Если (GetUINT32BE(InitDataPtr) == 0x1a45dfa3)
1153       Вызывает StaticSegmentDataReader.SetSourceBuffer(ResponseBuffer)
1154       Записывает в ContainerFormat значение FStreamSegmentRequestCommon::EContainerFormat::Matroska_WebM
1157     Иначе
1157       Если (*InitDataPtr == 0x47)
1159         Вызывает check((ResponseBuffer->GetLinearReadSize() % 188) == 0)
1160         Вызывает StaticSegmentDataReader.SetSourceBuffer(ResponseBuffer)
1161         Записывает в ContainerFormat значение FStreamSegmentRequestCommon::EContainerFormat::ISO_13818_1
1164       Иначе
1164         Если (IsWebVTTHeader(InitDataPtr, InitDataSize))
1166           Вызывает StaticSegmentDataReader.SetSourceBuffer(ResponseBuffer)
1167           Записывает в ContainerFormat значение FStreamSegmentRequestCommon::EContainerFormat::WebVTT_Raw
1169         Иначе
1171           Записывает в DownloadStats.bParseFailure значение true
1172           Вызывает SetError(FString::Printf(TEXT("Init segment data does not seem to be any supported format")), INTERNAL_SEG_ERROR_INIT_SEGMENT_FORMAT_PROBE_ERROR)
1173           Возвращает false
1176 Иначе
1179   Объявляет — FString InitSegmentUrl(InitURLToUse.Url.URL);
1181   Объявляет — FCMCDHandler::FRequestObjectInfo ri;
1182   Записывает в ri.MediaStreamType значение InRequest->StreamType
1183   Записывает в ri.EncodedBitrate значение InRequest->GetBitrate()
1184   Вызывает PlayerSessionService->GetCMCDHandler()->SetupRequestObject(FCMCDHandler::ERequestType::InitSegment, FCMCDHandler::EObjectType::InitSegment, InitSegmentUrl, ReqHeaders, InitURLToUse.Url.CDN, ri)
1186   Если (!Stream::CVarElectraStreamUseLegacyMP4.GetValueOnAnyThread())
1188     Объявляет — TSharedPtr<FMP4DataLoader, ESPMode::ThreadSafe> DataLoader = FMP4DataLoader::Create();
1189     Объявляет — FMP4DataLoader::FHttpParams HttpParams;
1190     Записывает в HttpParams.HTTPManager значение PlayerSessionService->GetHTTPManager()
1191     Записывает в HttpParams.HTTPResponseCache значение IHTTPResponseCache::Create(1024*1024, 32, nullptr)
1192     Записывает в HttpParams.RequestHeaders значение ReqHeaders
1193     Записывает в HttpParams.ConnectTimeoutMillis значение 5000
1194     Записывает в HttpParams.NoDataTimeoutMillis значение 2000
1195     Вызывает DataLoader->Open(InitSegmentUrl, HttpParams)
1197     Объявляет — MP4Utilities::FMP4BoxLocator BoxLocator;
1198     Объявляет — TArray<TSharedPtr<MP4Utilities::FMP4BoxData, ESPMode::ThreadSafe>> RootBoxes;
1199     Объявляет — const TArray<uint32> StopAfterBoxes { MP4Utilities::MakeBoxAtom('m','o','o','v') };
1200     Объявляет — bool bGotBoxes = BoxLocator.LocateAndReadRootBoxes(RootBoxes, DataLoader, TArray<uint32>(), StopAfterBoxes, false, TArray<uint32>(), FMP4DataLoader::FCancellationCheckDelegate::CreateLambda([&](){return HasReadBeenAborted();}));
1201     Если (HasReadBeenAborted())
1203       Возвращает true
1205     Записывает в CurrentConnectionInfo значение DataLoader->GetConnectionInfo()
1207     Если (!InitSegmentUrl.Equals(InitURLToUse.Url.URL))
1211       Записывает в CurrentConnectionInfo.EffectiveURL значение PlayerSessionService->GetCMCDHandler()->RemoveParamsFromURL(CurrentConnectionInfo.EffectiveURL)
1213     Вызывает SetupSegmentDownloadStatsFromConnectionInfo(CurrentConnectionInfo)
1214     Если (!bGotBoxes)
1216       Объявляет — FString ErrMsg = BoxLocator.GetLastError();
1217       Если (ErrMsg.IsEmpty())
1219         Записывает в ErrMsg значение CurrentConnectionInfo.StatusInfo.ErrorDetail.GetMessage()
1221       Вызывает SetError(FString::Printf(TEXT("Self-initializing media `moov` scan error: %s"), *ErrMsg), INTERNAL_SEG_ERROR_INIT_SEGMENT_DOWNLOAD_ERROR)
1222       Возвращает false
1224     Объявляет — bool bHaveMoov = false;
1225     Цикл — for(int32 i=0; i<RootBoxes.Num(); ++i)
1227       Если (RootBoxes[i]->Type == MP4Utilities::MakeBoxAtom('m','o','o','v'))
1229         Вызывает StaticSegmentDataReader.SetSourceBuffer(RootBoxes[i]->GetBoxDataRAW())
1230         Записывает в ContainerFormat значение FStreamSegmentRequestCommon::EContainerFormat::ISO_14496_12
1231         Записывает в bHaveMoov значение true
1232         Выходит из ближайшего цикла или switch — break;
1235     Если (!bHaveMoov)
1237       Вызывает SetError(FString::Printf(TEXT("Self-initializing media does not have a 'moov' box")), INTERNAL_SEG_ERROR_INIT_SEGMENT_NOTFOUND_ERROR)
1238       Возвращает false
1241   Иначе
1243     Объявляет — UtilsMP4::FMP4RootBoxLocator BoxLocator;
1244     Объявляет — TArray<UtilsMP4::FMP4RootBoxLocator::FBoxInfo> Boxes;
1245     Объявляет — const TArray<uint32> FirstBox { MP4Utilities::MakeBoxAtom('f','t','y','p') };
1246     Объявляет — const TArray<uint32> MoovBox { MP4Utilities::MakeBoxAtom('m','o','o','v') };
1247     Объявляет — bool bSuccess = BoxLocator.LocateRootBoxes(Boxes, PlayerSessionService->GetHTTPManager(), InitSegmentUrl, ReqHeaders, FirstBox, MoovBox, MoovBox, UtilsMP4::FMP4RootBoxLocator::FCancellationCheckDelegate::CreateLambda([&]() { return HasReadBeenAborted(); }));
1251     Если (HasReadBeenAborted())
1253       Возвращает true
1255     Записывает в CurrentConnectionInfo значение BoxLocator.GetConnectionInfo()
1257     Если (!InitSegmentUrl.Equals(InitURLToUse.Url.URL))
1261       Записывает в CurrentConnectionInfo.EffectiveURL значение PlayerSessionService->GetCMCDHandler()->RemoveParamsFromURL(CurrentConnectionInfo.EffectiveURL)
1263     Вызывает SetupSegmentDownloadStatsFromConnectionInfo(CurrentConnectionInfo)
1264     Если (!bSuccess)
1266       Объявляет — FString ErrMsg = BoxLocator.GetErrorMessage();
1267       Если (ErrMsg.IsEmpty())
1269         Записывает в ErrMsg значение CurrentConnectionInfo.StatusInfo.ErrorDetail.GetMessage()
1271       Вызывает SetError(FString::Printf(TEXT("Self-initializing media 'moov' scan error: %s"), *ErrMsg), INTERNAL_SEG_ERROR_INIT_SEGMENT_DOWNLOAD_ERROR)
1272       Возвращает false
1274     Объявляет — const UtilsMP4::FMP4RootBoxLocator::FBoxInfo* Moov = Boxes.FindByPredicate([InType=MP4Utilities::MakeBoxAtom('m','o','o','v')](const UtilsMP4::FMP4RootBoxLocator::FBoxInfo& InBox){return InBox.Type == InType;});
1275     Если (Moov)
1277       Вызывает StaticSegmentDataReader.SetSourceBuffer(Moov->DataBuffer)
1278       Записывает в ContainerFormat значение FStreamSegmentRequestCommon::EContainerFormat::ISO_14496_12
1280     Иначе
1282       Вызывает SetError(FString::Printf(TEXT("Self-initializing media does not have a 'moov' box")), INTERNAL_SEG_ERROR_INIT_SEGMENT_NOTFOUND_ERROR)
1283       Возвращает false
1289 Если (EntityCache.IsValid())
1291   Вызывает EntityCache->SetRecentResponseHeaders(IPlayerEntityCache::EEntityType::Segment, InitURLToUse.Url.URL, CurrentConnectionInfo.ResponseHeaders)
1295 Объявляет — UEMediaError parseError = UEMEDIA_ERROR_FORMAT_ERROR;
1296 Выбор ветви — switch(ContainerFormat)
1298   Ветка FStreamSegmentRequestCommon::EContainerFormat::ISO_14496_12
1300     Если (!Stream::CVarElectraStreamUseLegacyMP4.GetValueOnAnyThread())
1302       Объявляет — TSharedPtr<FParsedMOOVCommon, ESPMode::ThreadSafe> ParsedMOOV = MakeShared<FParsedMOOVCommon, ESPMode::ThreadSafe>();
1303       Если (ParsedMOOV->Parse(StaticSegmentDataReader.GetConstArrayView()))
1305         Вызывает InitSegmentData.Emplace<TSharedPtrTS<FParsedMOOVCommon>>(ParsedMOOV)
1307         Если (EntityCache.IsValid())
1309           Объявляет — IPlayerEntityCache::FCacheItem CacheItem;
1310           Записывает в CacheItem.URL значение InitURLToUse.Url.URL
1311           Записывает в CacheItem.Range значение InitURLToUse.Range
1312           Записывает в CacheItem.ParsedMOOV значение MoveTemp(ParsedMOOV)
1313           Вызывает EntityCache->CacheEntity(CacheItem)
1315         Записывает в DownloadStats.bWasSuccessful значение true
1316         Вызывает StreamSelector->ReportDownloadEnd(DownloadStats)
1317         Возвращает true
1319       Иначе
1321         Записывает в DownloadStats.bParseFailure значение true
1322         Вызывает StreamSelector->ReportDownloadEnd(DownloadStats)
1323         Вызывает SetError(FString::Printf(TEXT("Parse error of init segment \"%s\""), *InitURLToUse.Url.URL), INTERNAL_SEG_ERROR_INIT_SEGMENT_PARSE_ERROR)
1324         Возвращает false
1327     Иначе
1329       Объявляет — TSharedPtrTS<IParserISO14496_12> MP4InitSeg = IParserISO14496_12::CreateParser();
1330       Объявляет — FMediaSegmentBoxCallback ParseBoxCallback;
1331       Записывает в parseError значение MP4InitSeg->ParseHeader(&StaticSegmentDataReader, &ParseBoxCallback, PlayerSessionService, nullptr)
1332       Если (parseError == UEMEDIA_ERROR_OK || parseError == UEMEDIA_ERROR_END_OF_STREAM)
1335         Записывает в parseError значение MP4InitSeg->PrepareTracks(PlayerSessionService, TSharedPtrTS<const IParserISO14496_12>())
1336         Если (parseError == UEMEDIA_ERROR_OK)
1338           Вызывает InitSegmentData.Emplace<TSharedPtrTS<const IParserISO14496_12>>(MP4InitSeg)
1340           Если (EntityCache.IsValid())
1342             Объявляет — IPlayerEntityCache::FCacheItem CacheItem;
1343             Записывает в CacheItem.URL значение InitURLToUse.Url.URL
1344             Записывает в CacheItem.Range значение InitURLToUse.Range
1345             Записывает в CacheItem.Parsed14496_12Data значение MP4InitSeg
1346             Вызывает EntityCache->CacheEntity(CacheItem)
1348           Записывает в DownloadStats.bWasSuccessful значение true
1349           Вызывает StreamSelector->ReportDownloadEnd(DownloadStats)
1350           Возвращает true
1352         Иначе
1354           Записывает в DownloadStats.bParseFailure значение true
1355           Вызывает StreamSelector->ReportDownloadEnd(DownloadStats)
1356           Вызывает SetError(FString::Printf(TEXT("Track preparation of init segment \"%s\" failed"), *InitURLToUse.Url.URL), INTERNAL_SEG_ERROR_INIT_SEGMENT_PARSE_ERROR)
1357           Возвращает false
1360       Иначе
1362         Записывает в DownloadStats.bParseFailure значение true
1363         Вызывает StreamSelector->ReportDownloadEnd(DownloadStats)
1364         Вызывает SetError(FString::Printf(TEXT("Parse error of init segment \"%s\""), *InitURLToUse.Url.URL), INTERNAL_SEG_ERROR_INIT_SEGMENT_PARSE_ERROR)
1365         Возвращает false
1369   Ветка FStreamSegmentRequestCommon::EContainerFormat::Matroska_WebM
1371     Объявляет — TSharedPtrTS<IParserMKV> MKVInitSeg = IParserMKV::CreateParser(nullptr);
1372     Объявляет — FErrorDetail MKVParseError = MKVInitSeg->ParseHeader(&StaticSegmentDataReader, static_cast<Electra::IParserMKV::EParserFlags>(IParserMKV::EParserFlags::ParseFlag_OnlyTracks));
1373     Если (MKVParseError.IsOK())
1375       Записывает в MKVParseError значение MKVInitSeg->PrepareTracks()
1376       Если (MKVParseError.IsOK())
1378         Вызывает InitSegmentData.Emplace<TSharedPtrTS<const IParserMKV>>(MKVInitSeg)
1380         Если (EntityCache.IsValid())
1382           Объявляет — IPlayerEntityCache::FCacheItem CacheItem;
1383           Записывает в CacheItem.URL значение InitURLToUse.Url.URL
1384           Записывает в CacheItem.Range значение InitURLToUse.Range
1385           Записывает в CacheItem.ParsedMatroskaData значение MKVInitSeg
1386           Вызывает EntityCache->CacheEntity(CacheItem)
1388         Записывает в DownloadStats.bWasSuccessful значение true
1389         Вызывает StreamSelector->ReportDownloadEnd(DownloadStats)
1390         Возвращает true
1392       Иначе
1394         Записывает в DownloadStats.bParseFailure значение true
1395         Вызывает StreamSelector->ReportDownloadEnd(DownloadStats)
1396         Вызывает SetError(FString::Printf(TEXT("Track preparation of init segment \"%s\" failed"), *InitURLToUse.Url.URL), INTERNAL_SEG_ERROR_INIT_SEGMENT_PARSE_ERROR)
1397         Возвращает false
1400     Иначе
1402       Записывает в DownloadStats.bParseFailure значение true
1403       Вызывает StreamSelector->ReportDownloadEnd(DownloadStats)
1404       Вызывает SetError(FString::Printf(TEXT("Parse error of init segment \"%s\""), *InitURLToUse.Url.URL), INTERNAL_SEG_ERROR_INIT_SEGMENT_PARSE_ERROR)
1405       Возвращает false
1408   Ветка FStreamSegmentRequestCommon::EContainerFormat::ISO_13818_1
1410     Объявляет — TSharedPtrTS<IParserISO13818_1> TSParser = IParserISO13818_1::CreateParser();
1411     Объявляет — IParserISO13818_1::FSourceInfo TSSourceInfo;
1412     Объявляет — IParserISO13818_1::EParseState TSParseState = TSParser->BeginParsing(PlayerSessionService, &StaticSegmentDataReader, IParserISO13818_1::EParserFlags::ParseFlag_Default, TSSourceInfo);
1413     Цикл с условием — while(TSParseState != IParserISO13818_1::EParseState::Failed && TSParseState != IParserISO13818_1::EParseState::EOS)
1415       Записывает в TSParseState значение TSParser->Parse(PlayerSessionService, &StaticSegmentDataReader)
1416       Если (TSParseState == IParserISO13818_1::EParseState::NewProgram)
1419         Объявляет — TSharedPtrTS<TArray<uint8>> TSPacketBlob = MakeSharedTS<TArray<uint8>>(StaticSegmentDataReader.GetBufferBaseAddress(), StaticSegmentDataReader.GetCurrentOffset());
1420         Вызывает InitSegmentData.Emplace<TSharedPtrTS<const TArray<uint8>>>(TSPacketBlob)
1422         Если (EntityCache.IsValid())
1424           Объявляет — IPlayerEntityCache::FCacheItem CacheItem;
1425           Записывает в CacheItem.URL значение InitURLToUse.Url.URL
1426           Записывает в CacheItem.Range значение InitURLToUse.Range
1427           Записывает в CacheItem.RawPayloadData значение TSPacketBlob
1428           Вызывает EntityCache->CacheEntity(CacheItem)
1430         Записывает в DownloadStats.bWasSuccessful значение true
1431         Вызывает StreamSelector->ReportDownloadEnd(DownloadStats)
1432         Возвращает true
1435     Записывает в DownloadStats.bParseFailure значение true
1436     Вызывает StreamSelector->ReportDownloadEnd(DownloadStats)
1437     Вызывает SetError(FString::Printf(TEXT("Track preparation of init segment \"%s\" failed"), *InitURLToUse.Url.URL), INTERNAL_SEG_ERROR_INIT_SEGMENT_PARSE_ERROR)
1438     Возвращает false
1440   Ветка FStreamSegmentRequestCommon::EContainerFormat::WebVTT_Raw
1442     Объявляет — TSharedPtrTS<TArray<uint8>> RawPacketBlob = MakeSharedTS<TArray<uint8>>(StaticSegmentDataReader.GetBufferBaseAddress(), StaticSegmentDataReader.GetTotalSize());
1443     Вызывает InitSegmentData.Emplace<TSharedPtrTS<const TArray<uint8>>>(RawPacketBlob)
1445     Если (EntityCache.IsValid())
1447       Объявляет — IPlayerEntityCache::FCacheItem CacheItem;
1448       Записывает в CacheItem.URL значение InitURLToUse.Url.URL
1449       Записывает в CacheItem.Range значение InitURLToUse.Range
1450       Записывает в CacheItem.RawPayloadData значение RawPacketBlob
1451       Вызывает EntityCache->CacheEntity(CacheItem)
1453     Записывает в DownloadStats.bWasSuccessful значение true
1454     Вызывает StreamSelector->ReportDownloadEnd(DownloadStats)
1455     Возвращает true
1457   Ветка default
1459     Выходит из ближайшего цикла или switch — break;
1462 Возвращает true
```

<a id="sym-446562"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FetchInitSegment::__anoned4040660402

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 1139 · function

```
uint32 Electra::FStreamSegmentReaderCommon::FStreamHandler::FetchInitSegment::__anoned4040660402(const uint8* InData)
```

Лямбда AST · строки 1139–1141

```
1138 Захват лямбды — []
1140 Возвращает (static_cast<uint32>(InData[0]) << 24) | (static_cast<uint32>(InData[1]) << 16) | (static_cast<uint32>(InData[2]) << 8) | static_cast<uint32>(InData[3])
```

<a id="sym-446563"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FetchInitSegment::__anoned4040660502

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 1200 · function

```
Electra::FStreamSegmentReaderCommon::FStreamHandler::FetchInitSegment::__anoned4040660502()
```

Лямбда AST · строки 1200–1200

```
1200 Захват лямбды — [&]
1200 Возвращает HasReadBeenAborted()
```

<a id="sym-446564"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FetchInitSegment::__anoned4040660602

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 1248 · function

```
Electra::FStreamSegmentReaderCommon::FStreamHandler::FetchInitSegment::__anoned4040660602()
```

Лямбда AST · строки 1248–1250

```
1247 Захват лямбды — [&]
1249 Возвращает HasReadBeenAborted()
```

<a id="sym-446565"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FetchInitSegment::__anoned4040660702

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 1274 · function

```
Electra::FStreamSegmentReaderCommon::FStreamHandler::FetchInitSegment::__anoned4040660702(const UtilsMP4::FMP4RootBoxLocator::FBoxInfo& InBox)
```

Лямбда AST · строки 1274–1274

```
1274 Захват лямбды — [InType=MP4Utilities::MakeBoxAtom('m','o','o','v')]
1274 Возвращает InBox.Type == InType
```

<a id="sym-446566"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::TriggerMediaSegmentDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 1465 · function

```
FStreamSegmentReaderCommon::FStreamHandler::EMediaSegmentTriggerResult Electra::FStreamSegmentReaderCommon::FStreamHandler::TriggerMediaSegmentDownload(TSharedPtrTS<FStreamSegmentRequestCommon> InRequest)
```

Границы Ctags · строки 1465–1547

```
1467 Вызывает SegmentError.Clear()
1469 Вызывает DownloadStats.ResetOutput()
1470 Записывает в DownloadStats.StatsID значение FMediaInterlockedIncrement(UniqueDownloadID)
1471 Записывает в DownloadStats.SegmentType значение Metrics::ESegmentType::Media
1472 Записывает в DownloadStats.URL значение InRequest->Segment.MediaURL.Url
1473 Записывает в DownloadStats.Range значение InRequest->Segment.MediaURL.Range
1474 Записывает в DownloadStats.SteeringID значение InRequest->Segment.MediaURL.SteeringID
1476 Вызывает Parameters.EventListener->OnFragmentOpen(InRequest)
1479 Если (InRequest->bIsEOSSegment)
1481   Возвращает EMediaSegmentTriggerResult::DontHandle
1484 Иначе
1484   Если (InRequest->bIsFalloffSegment)
1486     Возвращает EMediaSegmentTriggerResult::DontHandle
1489   Иначе
1489     Если (InRequest->bInsertFillerData || InRequest->bIsGapSegment)
1491       Возвращает EMediaSegmentTriggerResult::IsFiller
1494     Иначе
1494       Если (InRequest->Segment.bIsSideload)
1496         Возвращает EMediaSegmentTriggerResult::IsSideloaded
1499 Вызывает ReadBuffer.Reset()
1500 Записывает в ReadBuffer.ReceiveBuffer значение MakeSharedTS<FWaitableBuffer>()
1502 Записывает в ProgressListener значение MakeSharedTS<IElectraHttpManager::FProgressListener>()
1503 Записывает в ProgressListener->ProgressDelegate значение IElectraHttpManager::FProgressListener::FProgressDelegate::CreateRaw(this, &FStreamHandler::HTTPProgressCallback)
1504 Записывает в ProgressListener->CompletionDelegate значение IElectraHttpManager::FProgressListener::FCompletionDelegate::CreateRaw(this, &FStreamHandler::HTTPCompletionCallback)
1505 Записывает в HTTPRequest значение MakeSharedTS<IElectraHttpManager::FRequest>()
1506 Записывает в HTTPRequest->ReceiveBuffer значение ReadBuffer.ReceiveBuffer
1507 Записывает в HTTPRequest->ProgressListener значение ProgressListener
1508 Записывает в HTTPRequest->ResponseCache значение PlayerSessionService->GetHTTPResponseCache()
1509 Записывает в HTTPRequest->Parameters.URL значение InRequest->Segment.MediaURL.Url.URL
1510 Вызывает HTTPRequest->Parameters.Range.Set(InRequest->Segment.MediaURL.Range)
1511 Записывает в HTTPRequest->Parameters.StreamType значение InRequest->StreamType
1512 Записывает в HTTPRequest->Parameters.QualityIndex значение InRequest->QualityIndex
1513 Записывает в HTTPRequest->Parameters.MaxQualityIndex значение InRequest->MaxQualityIndex
1514 Вызывает HTTPRequest->Parameters.AcceptEncoding.Set(TEXT("identity"))
1515 Если (InRequest->Segment.MediaURL.CustomHeader.Len())
1517   Вызывает HTTPRequest->Parameters.RequestHeaders.Emplace(HTTP::FHTTPHeader({DASH::HTTPHeaderOptionName, InRequest->Segment.MediaURL.CustomHeader}))
1519 Записывает в HTTPRequest->Parameters.bCollectTimingTraces значение InRequest->Segment.bLowLatencyChunkedEncodingExpected
1521 Записывает в HTTPRequest->Parameters.ConnectTimeout значение PlayerSessionService->GetOptionValue(DASH::OptionKeyMediaSegmentConnectTimeout).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(1000 * 4))
1522 Записывает в HTTPRequest->Parameters.NoDataTimeout значение PlayerSessionService->GetOptionValue(DASH::OptionKeyMediaSegmentNoDataTimeout).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(1000 * 4))
1525 Объявляет — FTimeValue SegmentDuration(InRequest->Segment.Duration, InRequest->Segment.Timescale, 0);
1526 Объявляет — FCMCDHandler::FRequestObjectInfo ri;
1527 Записывает в ri.MediaStreamType значение InRequest->StreamType
1528 Записывает в ri.EncodedBitrate значение InRequest->GetBitrate()
1529 Записывает в ri.ObjectDuration значение (int32) SegmentDuration.GetAsMilliseconds()
1530 Перебор — for(auto& NextMediaUrl : InRequest->Segment.NextMediaURLS)
1532   Объявляет — auto& nxt = ri.NextObjectRequest.Emplace_GetRef();
1533   Записывает в nxt.URL значение NextMediaUrl.Url.URL
1534   Записывает в nxt.Range значение NextMediaUrl.Range
1536 Объявляет — FCMCDHandler::EObjectType CMCDot = InRequest->bIsMultiplex && !InRequest->bIgnoreVideo && !InRequest->bIgnoreAudio ? FCMCDHandler::EObjectType::MuxedAudioAndVideo : InRequest->StreamType == EStreamType::Video ? FCMCDHandler::EObjectType::VideoOnly : InRequest->StreamType == EStreamType::Audio ? FCMCDHandler::EObjectType::AudioOnly : FCMCDHandler::EObjectType::CaptionOrSubtitle;
1540 Вызывает PlayerSessionService->GetCMCDHandler()->SetupRequestObject(FCMCDHandler::ERequestType::Segment, CMCDot, HTTPRequest->Parameters.URL, HTTPRequest->Parameters.RequestHeaders, InRequest->Segment.MediaURL.Url.CDN, ri)
1541 Записывает в bAddedCMCDQueryToMediaURL значение !HTTPRequest->Parameters.URL.Equals(InRequest->Segment.MediaURL.Url.URL)
1543 Записывает в ProgressReportCount значение 0
1544 Вызывает PlayerSessionService->GetHTTPManager()->AddRequest(HTTPRequest, false)
1546 Возвращает EMediaSegmentTriggerResult::Started
```

<a id="sym-446567"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleCommonMediaBegin

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 1549 · function

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleCommonMediaBegin(TSharedPtrTS<FStreamSegmentRequestCommon> InRequest)
```

Границы Ctags · строки 1549–1557

```
1551 Если (InRequest->StreamingProtocol == FStreamSegmentRequestCommon::EStreamingProtocol::DASH)
1554   Вызывает SegmentEventsFound.Empty()
1555   Вызывает CheckForInbandDASHEvents(InRequest)
```

<a id="sym-446568"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleCommonMediaEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 1559 · function

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleCommonMediaEnd(EHandleResult InSegmentResult,TSharedPtrTS<FStreamSegmentRequestCommon> InRequest)
```

Границы Ctags · строки 1559–1734

```
1561 Вызывает Decrypter.Reset()
1563 Вызывает ProgressListener.Reset()
1564 Если (HTTPRequest.IsValid())
1566   Вызывает PlayerSessionService->GetHTTPManager()->RemoveRequest(HTTPRequest, false)
1567   Записывает в CurrentConnectionInfo значение HTTPRequest->ConnectionInfo
1568   Если (bAddedCMCDQueryToMediaURL)
1570     Записывает в CurrentConnectionInfo.EffectiveURL значение PlayerSessionService->GetCMCDHandler()->RemoveParamsFromURL(CurrentConnectionInfo.EffectiveURL)
1572   Вызывает HTTPRequest.Reset()
1575 Если (InSegmentResult == EHandleResult::Failed && !HasReadBeenAborted())
1577   Записывает в bHasErrored значение true
1583 Если (InSegmentResult == EHandleResult::Skipped)
1585   Вызывает TrackDataMap.Empty()
1589 Если (bFillRemainingDuration)
1591   Перебор — for(auto& ItActiveTrackData : TrackDataMap)
1593     Вызывает InsertFillerData(ItActiveTrackData.Value, InRequest)
1601 Объявляет — FTimeValue DurationDownloaded(FTimeValue::GetZero());
1602 Объявляет — FTimeValue DurationDelivered(FTimeValue::GetZero());
1603 Если (bAbortedByABR && !bAllowEarlyEmitting)
1609 Иначе
1611   Цикл с условием — while(1)
1613     Объявляет — bool bSentSomething = false;
1614     Перебор — for(auto& ItActiveTrackData : TrackDataMap)
1616       Записывает в CurrentlyActiveTrackData значение ItActiveTrackData.Value
1617       Записывает в CurrentlyActiveTrackData->bGotAllSamples значение true
1618       Объявляет — EEmitResult er = EmitSamples(EEmitType::UntilBlocked);
1619       Если (CurrentlyActiveTrackData->DurationSuccessfullyRead > DurationDownloaded)
1621         Записывает в DurationDownloaded значение CurrentlyActiveTrackData->DurationSuccessfullyRead
1623       Если (CurrentlyActiveTrackData->DurationSuccessfullyDelivered > DurationDelivered)
1625         Записывает в DurationDelivered значение CurrentlyActiveTrackData->DurationSuccessfullyDelivered
1627       Обновляет bSentSomething операцией |= с er != EEmitResult::SentEverything
1629     Если (!bSentSomething)
1631       Выходит из ближайшего цикла или switch — break;
1633     Вызывает FMediaRunnable::SleepMilliseconds(100)
1638 Вызывает TrackDataMap.Empty()
1639 Вызывает CurrentlyActiveTrackData.Reset()
1640 Вызывает PrimaryTrackData.Reset()
1642 Если (DownloadStats.FailureReason.IsEmpty())
1644   Записывает в DownloadStats.FailureReason значение SegmentError.GetMessage()
1647 Если (bAbortedByABR)
1649   Записывает в DownloadStats.FailureReason значение ABRAbortReason
1652 Записывает в DownloadStats.bWasAborted значение bAbortedByABR
1653 Записывает в DownloadStats.bWasSuccessful значение !bHasErrored && !bAbortedByABR
1654 Записывает в DownloadStats.bDidTimeout значение CurrentConnectionInfo.StatusInfo.ErrorCode == HTTP::EStatusErrorCode::ERRCODE_HTTP_CONNECTION_TIMEOUT
1655 Записывает в DownloadStats.URL.URL значение CurrentConnectionInfo.EffectiveURL
1656 Записывает в DownloadStats.HTTPStatusCode значение CurrentConnectionInfo.StatusInfo.HTTPStatus
1657 Записывает в DownloadStats.DurationDownloaded значение DurationDownloaded.GetAsSeconds()
1658 Записывает в DownloadStats.DurationDelivered значение DurationDelivered.GetAsSeconds()
1659 Записывает в DownloadStats.TimeToFirstByte значение CurrentConnectionInfo.TimeUntilFirstByte
1660 Записывает в DownloadStats.TimeToDownload значение (CurrentConnectionInfo.RequestEndTime - CurrentConnectionInfo.RequestStartTime).GetAsSeconds()
1661 Записывает в DownloadStats.ByteSize значение CurrentConnectionInfo.ContentLength
1662 Записывает в DownloadStats.NumBytesDownloaded значение CurrentConnectionInfo.BytesReadSoFar
1663 Записывает в DownloadStats.bIsCachedResponse значение CurrentConnectionInfo.bIsCachedResponse
1664 Записывает в DownloadStats.bWasSkipped значение InSegmentResult == EHandleResult::Skipped
1665 Записывает в DownloadStats.bWasFalloffSegment значение InRequest->bIsFalloffSegment
1666 Вызывает CurrentConnectionInfo.GetTimingTraces(DownloadStats.TimingTraces)
1669 Если (InRequest->Segment.bMayBeMissing && (DownloadStats.HTTPStatusCode == 404 || DownloadStats.HTTPStatusCode == 416))
1672   Записывает в DownloadStats.bWasSuccessful значение true
1673   Записывает в DownloadStats.HTTPStatusCode значение 200
1674   Записывает в DownloadStats.bIsMissingSegment значение true
1675   Вызывает DownloadStats.FailureReason.Empty()
1676   Вызывает CurrentConnectionInfo.StatusInfo.Empty()
1679   Записывает в InRequest->Segment.bIsMissing значение true
1683 Если (InRequest->StreamingProtocol == FStreamSegmentRequestCommon::EStreamingProtocol::DASH)
1687   Если (InRequest->ASAST.IsValid() && (DownloadStats.HTTPStatusCode == 404 || DownloadStats.HTTPStatusCode == 416))
1689     Объявляет — FTimeValue Now = PlayerSessionService->GetSynchronizedUTCTime()->GetTime();
1690     Если ((DownloadStats.AvailibilityDelay = (InRequest->ASAST - Now).GetAsSeconds()) == 0.0)
1693       Записывает в DownloadStats.AvailibilityDelay значение -0.01
1700   Если (!DownloadStats.bWasSuccessful && InRequest->Segment.InbandEventStreams.FindByPredicate([](const FSegmentInformationCommon::FInbandEventStream& This){ return This.SchemeIdUri.Equals(DASH::Schemes::ManifestEvents::Scheme_urn_mpeg_dash_event_2012); }))
1702     Если (SegmentEventsFound.IndexOfByPredicate([](const TSharedPtrTS<DASH::FPlayerEvent>& This){return This->GetSchemeIdUri().Equals(DASH::Schemes::ManifestEvents::Scheme_urn_mpeg_dash_event_2012);}) == INDEX_NONE)
1704       Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_Common_StreamReader)
1705       Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, Common_StreamReader)
1706       Объявляет — TSharedPtrTS<DASH::FPlayerEvent> NewEvent = MakeSharedTS<DASH::FPlayerEvent>();
1707       Вызывает NewEvent->SetOrigin(IAdaptiveStreamingPlayerAEMSEvent::EOrigin::InbandEventStream)
1708       Вызывает NewEvent->SetSchemeIdUri(DASH::Schemes::ManifestEvents::Scheme_urn_mpeg_dash_event_2012)
1709       Вызывает NewEvent->SetValue(TEXT("1"))
1710       Вызывает NewEvent->SetID("$missed$")
1711       Объявляет — FTimeValue EPT((int64)InRequest->Segment.Time, InRequest->Segment.Timescale);
1712       Объявляет — FTimeValue PTO(InRequest->Segment.PTO, InRequest->Segment.Timescale);
1713       Объявляет — FTimeValue TimeOffset = InRequest->PeriodStart + InRequest->AST + InRequest->AdditionalAdjustmentTime;
1714       Вызывает NewEvent->SetPresentationTime(TimeOffset - PTO + EPT)
1715       Вызывает NewEvent->SetPeriodID(InRequest->Period->GetUniqueIdentifier())
1716       Вызывает PlayerSessionService->GetAEMSEventHandler()->AddEvent(NewEvent, InRequest->Period->GetUniqueIdentifier(), IAdaptiveStreamingPlayerAEMSHandler::EEventAddMode::AddIfNotExists)
1721 Записывает в InRequest->ConnectionInfo значение CurrentConnectionInfo
1722 Записывает в InRequest->DownloadStats значение DownloadStats
1725 Вызывает CurrentRequest.Reset()
1726 Вызывает ReadBuffer.Reset()
1727 Вызывает SegmentEventsFound.Empty()
1729 Если (!bSilentCancellation)
1731   Вызывает StreamSelector->ReportDownloadEnd(DownloadStats)
1732   Вызывает Parameters.EventListener->OnFragmentClose(InRequest)
```

<a id="sym-446569"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleCommonMediaEnd::__anoned4040660802

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 1700 · function

```
Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleCommonMediaEnd::__anoned4040660802(const FSegmentInformationCommon::FInbandEventStream& This)
```

Лямбда AST · строки 1700–1700

```
1700 Захват лямбды — []
1700 Возвращает This.SchemeIdUri.Equals(DASH::Schemes::ManifestEvents::Scheme_urn_mpeg_dash_event_2012)
```

<a id="sym-446570"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleCommonMediaEnd::__anoned4040660902

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 1702 · function

```
Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleCommonMediaEnd::__anoned4040660902(const TSharedPtrTS<DASH::FPlayerEvent>& This)
```

Лямбда AST · строки 1702–1702

```
1702 Захват лямбды — []
1702 Возвращает This->GetSchemeIdUri().Equals(DASH::Schemes::ManifestEvents::Scheme_urn_mpeg_dash_event_2012)
```

<a id="sym-446571"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::SelectPrimaryTrackData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 1736 · function

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::SelectPrimaryTrackData(const TSharedPtrTS<FStreamSegmentRequestCommon> & InRequest)
```

Границы Ctags · строки 1736–1756

```
1738 Перебор — for(auto& It : TrackDataMap)
1740   Если (It.Value->StreamType == EStreamType::Video && !InRequest->bIgnoreVideo)
1742     Записывает в PrimaryTrackData значение It.Value
1743     Завершает вызов без значения
1745   Иначе
1745     Если (It.Value->StreamType == EStreamType::Audio && !InRequest->bIgnoreAudio)
1747       Записывает в PrimaryTrackData значение It.Value
1748       Завершает вызов без значения
1750     Иначе
1750       Если (It.Value->StreamType == EStreamType::Subtitle && !InRequest->bIgnoreSubtitles)
1752         Записывает в PrimaryTrackData значение It.Value
1753         Завершает вызов без значения
```

<a id="sym-446572"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleFillerDataSetup

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 1759 · function

```
FStreamSegmentReaderCommon::FStreamHandler::EHandleResult Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleFillerDataSetup(TSharedPtrTS<FStreamSegmentRequestCommon> InRequest)
```

Границы Ctags · строки 1759–1790

```
1763 Объявляет — TSortedMap<uint64, TSharedPtrTS<FActiveTrackData>> NewTrackDataMap;
1764 Объявляет — auto AddTrack = [&](EStreamType InStreamType) -> void { int32 Idx = StreamTypeToArrayIndex(InStreamType); TSharedPtrTS<FActiveTrackData> td = MakeSharedTS<FActiveTrackData>(); td->StreamType = InStreamType; td->BufferSourceInfo = MakeSharedTS<FBufferSourceInfo>(*(InRequest->SourceBufferInfo[Idx])); td->BufferSourceInfo->PlaybackSequenceID = InRequest->GetPlaybackSequenceID(); NewTrackDataMap.Emplace(Idx, MoveTemp(td)); };
1773 Цикл — for(int32 stIdx=0; stIdx<3; ++stIdx)
1775   Если (stIdx == 0 && InRequest->SourceBufferInfo[stIdx].IsValid() && !InRequest->bIgnoreVideo)
1777     Вызывает AddTrack(EStreamType::Video)
1779   Иначе
1779     Если (stIdx == 1 && InRequest->SourceBufferInfo[stIdx].IsValid() && !InRequest->bIgnoreAudio)
1781       Вызывает AddTrack(EStreamType::Audio)
1783     Иначе
1783       Если (stIdx == 2 && InRequest->SourceBufferInfo[stIdx].IsValid() && !InRequest->bIgnoreSubtitles)
1785         Вызывает AddTrack(EStreamType::Subtitle)
1788 Записывает в TrackDataMap значение MoveTemp(NewTrackDataMap)
1789 Возвращает TrackDataMap.Num() ? EHandleResult::Finished : EHandleResult::Failed
```

<a id="sym-446573"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleFillerDataSetup::__anoned4040660a02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 1765 · function

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleFillerDataSetup::__anoned4040660a02(EStreamType InStreamType)
```

Лямбда AST · строки 1765–1772

```
1764 Захват лямбды — [&]
1766 Объявляет — int32 Idx = StreamTypeToArrayIndex(InStreamType);
1767 Объявляет — TSharedPtrTS<FActiveTrackData> td = MakeSharedTS<FActiveTrackData>();
1768 Записывает в td->StreamType значение InStreamType
1769 Записывает в td->BufferSourceInfo значение MakeSharedTS<FBufferSourceInfo>(*(InRequest->SourceBufferInfo[Idx]))
1770 Записывает в td->BufferSourceInfo->PlaybackSequenceID значение InRequest->GetPlaybackSequenceID()
1771 Вызывает NewTrackDataMap.Emplace(Idx, MoveTemp(td))
```

<a id="sym-446574"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4Media

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 1793 · function

```
FStreamSegmentReaderCommon::FStreamHandler::EHandleResult Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4Media(TSharedPtrTS<FStreamSegmentRequestCommon> InRequest)
```

Границы Ctags с фрагментами · строки 1793–2521

```
1796 Если (!InitSegmentData.IsType<TSharedPtrTS<FParsedMOOVCommon>>())
1798   Возвращает SetError(FString::Printf(TEXT("Wrong init segment type for fmp4 media segment")), INTERNAL_SEG_ERROR_BAD_SEGMENT_TYPE)
1800 Объявляет — TSharedPtrTS<FParsedMOOVCommon> InitSegment = InitSegmentData.Get<TSharedPtrTS<FParsedMOOVCommon>>();
1801 Если (!InitSegment.IsValid())
1803   Возвращает SetError(FString::Printf(TEXT("No init segment for fmp4 media segment")), INTERNAL_SEG_ERROR_BAD_SEGMENT_TYPE)
1805 Если (InitSegment->GetTrackMap().IsEmpty())
1807   Возвращает SetError(FString::Printf(TEXT("Init segment contains no tracks")), INTERNAL_SEG_ERROR_BAD_SEGMENT_TYPE)
1809 Объявляет — TSortedMap<uint64, TSharedPtrTS<FActiveTrackData>> NewTrackDataTypeMap[4];
1810 Перебор — for(auto &tkmIt : InitSegment->GetTrackMap())
1812   Объявляет — const FParsedMOOVCommon::FTrackInfo& tkInf(tkmIt.Value);
1813   Если (tkInf.CodecFormat.Type == FCodecTypeFormat::EType::Video && InRequest->bIgnoreVideo)
1815     Переходит к следующей итерации — continue;
1817   Иначе
1817     Если (tkInf.CodecFormat.Type == FCodecTypeFormat::EType::Audio && InRequest->bIgnoreAudio)
1819       Переходит к следующей итерации — continue;
1821     Иначе
1821       Если (tkInf.CodecFormat.Type == FCodecTypeFormat::EType::Subtitle && InRequest->bIgnoreSubtitles)
1823         Переходит к следующей итерации — continue;
1826   Объявляет — TSharedPtrTS<FActiveTrackData> td = MakeSharedTS<FActiveTrackData>();
1827   Записывает в td->StreamType значение tkInf.CodecFormat.Type == FCodecTypeFormat::EType::Video ? EStreamType::Video : tkInf.CodecFormat.Type == FCodecTypeFormat::EType::Audio ? EStreamType::Audio : EStreamType::Subtitle
1829   Объявляет — const int32 stIdx = StreamTypeToArrayIndex(td->StreamType);
1831   Вызывает check(InRequest->SourceBufferInfo[stIdx].IsValid())
1832   Если (!InRequest->SourceBufferInfo[stIdx].IsValid())
1834     Переходит к следующей итерации — continue;
1836   Записывает в td->BufferSourceInfo значение MakeSharedTS<FBufferSourceInfo>(*(InRequest->SourceBufferInfo[stIdx]))
1837   Записывает в td->BufferSourceInfo->PlaybackSequenceID значение InRequest->GetPlaybackSequenceID()
1839   Записывает в td->CSD значение MakeSharedTS<FAccessUnit::CodecData>()
1840   Записывает в td->CSD->CodecSpecificData значение tkInf.CodecFormat.CSD
1841   Записывает в td->CSD->RawCSD значение tkInf.CodecFormat.DCR
1842   Записывает в td->CSD->ParsedInfo значение FStreamCodecInformation(tkInf.CodecFormat)
1844   Вызывает td->CSD->ParsedInfo.SetBitrate(InRequest->CodecInfo[stIdx].GetBitrate())
1845   Вызывает NewTrackDataTypeMap[stIdx].Emplace(tkInf.TrackID, MoveTemp(td))
1849 Цикл — for(int32 nt=0; nt<3; ++nt)
1851   Если (NewTrackDataTypeMap[nt].Num())
1853     Объявляет — auto it(NewTrackDataTypeMap[nt].CreateConstIterator());
1854     Вызывает TrackDataMap.Add(it.Key(), it.Value())
1857 Если (TrackDataMap.Num() == 0 || (InRequest->bIsMultiplex && NewTrackDataTypeMap[StreamTypeToArrayIndex(InRequest->GetType())].Num() == 0))
1859   Вызывает SetError(FString::Printf(TEXT("Init segment contains no usable tracks")), INTERNAL_SEG_ERROR_BAD_SEGMENT_TYPE)
1860   Возвращает EHandleResult::Failed
1863 Вызывает SelectPrimaryTrackData(InRequest)
1867 Если (InRequest->bInsertFillerData)
1869   Возвращает EHandleResult::Finished
1874 Если (!ReadBuffer.bIsEncrypted && InRequest->DrmMedia.DrmClient.IsValid())
1876   Вызывает check(!Decrypter.IsValid())
1877   Если (InRequest->DrmMedia.DrmClient->CreateDecrypter(Decrypter, InRequest->DrmMedia.DrmMimeType) != ElectraCDM::ECDMError::Success)
1879     Вызывает SetError(FString::Printf(TEXT("Failed to create decrypter for segment, \"%s\""), *InRequest->DrmMedia.DrmClient->GetLastErrorMessage()), INTERNAL_SEG_ERROR_FAILED_TO_DECRYPT)
1880     Возвращает EHandleResult::Failed
1885 Объявляет — TSharedPtr<FBoxDataLoader, ESPMode::ThreadSafe> BoxLoader = MakeShared<FBoxDataLoader, ESPMode::ThreadSafe>(this);
1888 Объявляет — bool bDone = false;
1889 Объявляет — FTimeValue SegmentDuration(InRequest->Segment.Duration, InRequest->Segment.Timescale, 0);
1890 Объявляет — FTimeValue TimeOffset = InRequest->PeriodStart + InRequest->AST + InRequest->AdditionalAdjustmentTime;
1891 Объявляет — bool bDoNotTruncateAtPresentationEnd = PlayerSessionService->GetOptionValue(OptionKeyDoNotTruncateAtPresentationEnd).SafeGetBool(false);
1892 Объявляет — bool bIsLastSegment = InRequest->Segment.bIsLastInPeriod;
1893 Объявляет — const FString& RequestURL(InRequest->Segment.MediaURL.Url.URL);
1894 Объявляет — bool bSkippedBecauseOfTimestampCheck = false;
1895 Объявляет — int32 StreamTypeAUCount[4] { 0,0,0,0 };
1896 Объявляет — int64 LastByteOffsetOfMDAT = -1;
1897 Объявляет — bool bTimeCheckPassed = InRequest->TimestampVars.Next.bCheck == false;
1898 Объявляет — bool bSendMetaData = !!InitSegment->GetMETABox();
1899 Объявляет — bool bSendEventData = true;
1900 Объявляет — int32 NumMoofs = 0;
1901 Цикл с условием — while(!bDone && !HasErrored() && !HasReadBeenAborted())
1903   Если (HasReachedEOF())
1905     Записывает в bDone значение true
1906     Выходит из ближайшего цикла или switch — break;
1908   Объявляет — Metrics::FSegmentDownloadStats::FMovieChunkInfo MoofInfo;
1909   Записывает в MoofInfo.HeaderOffset значение GetCurrentOffset()
1910   Записывает в LastByteOffsetOfMDAT значение -1
1913   Объявляет — MP4Utilities::FMP4BoxLocator BoxLocator;
1914   Объявляет — const TArray<uint32> UnspecBoxes;
1915   Объявляет — TArray<TSharedPtr<MP4Utilities::FMP4BoxData, ESPMode::ThreadSafe>> RootBoxes;
1916   Объявляет — bool bGotBoxes = BoxLocator.LocateAndReadRootBoxes(RootBoxes, BoxLoader, UnspecBoxes, UnspecBoxes, true, UnspecBoxes, FMP4DataLoader::FCancellationCheckDelegate());
1919   Если (!bGotBoxes)
1921     Записывает в bDone значение true
1922     Если (HasReachedEOF())
1924       Выходит из ближайшего цикла или switch — break;
1926     Иначе
1926       Если (!HasErrored() && !HasReadBeenAborted())
1928         Вызывает SetError(FString::Printf(TEXT("Failed to find movie boxes in segment \"%s\""), *RequestURL), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
1930     Выходит из ближайшего цикла или switch — break;
1932   Если (HasErrored() || HasReadBeenAborted())
1934     Выходит из ближайшего цикла или switch — break;
1937   Объявляет — TArray<TSharedPtr<MP4Boxes::FMP4BoxBase, ESPMode::ThreadSafe>> ParsedRootBoxes;
1938   Вызывает ParsedRootBoxes.SetNum(RootBoxes.Num())
1939   Объявляет — TSharedPtr<MP4Boxes::FMP4BoxMETA, ESPMode::ThreadSafe> MetaBox;
1940   Объявляет — TSharedPtr<MP4Boxes::FMP4BoxSIDX, ESPMode::ThreadSafe> SidxBox;
1941   Объявляет — TArray<TSharedPtr<MP4Boxes::FMP4BoxMETA, ESPMode::ThreadSafe>> MoofMetaBoxes;
1942   Объявляет — TArray<TSharedPtr<MP4Boxes::FMP4BoxPRFT, ESPMode::ThreadSafe>> ProducerReferenceTimeBoxes;
1943   Объявляет — TArray<TSharedPtr<MP4Boxes::FMP4BoxEMSG, ESPMode::ThreadSafe>> EventMessageBoxes;
1944   Объявляет — TArray<TSharedPtr<MP4Boxes::FMP4BoxPSSH, ESPMode::ThreadSafe>> ProtectionSystemBoxes;
1945   Цикл — for(int32 i=0; i<RootBoxes.Num(); ++i)
1947     Объявляет — MP4Boxes::FMP4BoxTreeParser tp;
1948     Если (tp.ParseBoxTree(RootBoxes[i]))
1950       Записывает в ParsedRootBoxes[i] значение tp.GetBoxTree()
1951       Выбор ветви — switch(ParsedRootBoxes[i]->GetType())
1953         Ветка MP4Utilities::MakeBoxAtom('m','o','o','f')
1955           Операция — ++NumMoofs
1958           Объявляет — auto UdtaBox = StaticCastSharedPtr<MP4Boxes::FMP4BoxMOOF>(ParsedRootBoxes[i])->FindBoxRecursive<MP4Boxes::FMP4BoxUDTA>(MP4Utilities::MakeBoxAtom('u','d','t','a'), 0);
1959           Если (UdtaBox)
1961             Объявляет — auto UdtaMetaBox = UdtaBox->FindBoxRecursive<MP4Boxes::FMP4BoxMETA>(MP4Utilities::MakeBoxAtom('m','e','t','a'), 0);
1962             Если (UdtaMetaBox)
1964               Вызывает MoofMetaBoxes.Emplace(MoveTemp(UdtaMetaBox))
1965               Записывает в bSendMetaData значение true
1968           Выходит из ближайшего цикла или switch — break;
1970         Ветка MP4Utilities::MakeBoxAtom('m','d','a','t')
1972           Записывает в LastByteOffsetOfMDAT значение ParsedRootBoxes[i]->GetBoxFileOffset() + ParsedRootBoxes[i]->GetBoxSize()
1973           Выходит из ближайшего цикла или switch — break;
1975         Ветка MP4Utilities::MakeBoxAtom('s','t','y','p')
1976         Ветка MP4Utilities::MakeBoxAtom('f','t','y','p')
1978           Объявляет — auto XtypBox = StaticCastSharedPtr<MP4Boxes::FMP4BoxFTYP>(ParsedRootBoxes[i]);
1979           Если (XtypBox->GetAllBrands().Contains(MP4Utilities::MakeBoxAtom('l','m','s','g')))
1981             Записывает в InRequest->Segment.bSawLMSG значение true
1983           Выходит из ближайшего цикла или switch — break;
1985         Ветка MP4Utilities::MakeBoxAtom('u','d','t','a')
1987           Записывает в MetaBox значение StaticCastSharedPtr<MP4Boxes::FMP4BoxUDTA>(ParsedRootBoxes[i])->FindBoxRecursive<MP4Boxes::FMP4BoxMETA>(MP4Utilities::MakeBoxAtom('m','e','t','a'), 0)
1988           Записывает в bSendMetaData значение true
1989           Выходит из ближайшего цикла или switch — break;
1991         Ветка MP4Utilities::MakeBoxAtom('s','i','d','x')
1993           Записывает в SidxBox значение StaticCastSharedPtr<MP4Boxes::FMP4BoxSIDX>(ParsedRootBoxes[i])
1994           Выходит из ближайшего цикла или switch — break;
1996         Ветка MP4Utilities::MakeBoxAtom('p','r','f','t')
1998           Вызывает ProducerReferenceTimeBoxes.Add(StaticCastSharedPtr<MP4Boxes::FMP4BoxPRFT>(ParsedRootBoxes[i]))
1999           Выходит из ближайшего цикла или switch — break;
2001         Ветка MP4Utilities::MakeBoxAtom('e','m','s','g')
2003           Вызывает EventMessageBoxes.Add(StaticCastSharedPtr<MP4Boxes::FMP4BoxEMSG>(ParsedRootBoxes[i]))
2004           Выходит из ближайшего цикла или switch — break;
2006         Ветка MP4Utilities::MakeBoxAtom('p','s','s','h')
2008           Вызывает ProtectionSystemBoxes.Add(StaticCastSharedPtr<MP4Boxes::FMP4BoxPSSH>(ParsedRootBoxes[i]))
2009           Выходит из ближайшего цикла или switch — break;
2011         Ветка default
2013           Выходит из ближайшего цикла или switch — break;
2017     Иначе
2019       Возвращает SetError(FString::Printf(TEXT("Failed to parse movie boxes in segment \"%s\""), *RequestURL), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
2022   Если (LastByteOffsetOfMDAT < 0)
2024     Если (NumMoofs == 0)
2026       Возвращает SetError(FString::Printf(TEXT("`mdat` box not found in segment \"%s\""), *RequestURL), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
2028     Иначе
2031       Записывает в bDone значение true
2032       Выходит из ближайшего цикла или switch — break;
2036   Операция — struct FSelectedTrackParams { FDRMTypeFormat DrmFormat; ElectraCDM::FMediaCDMSampleInfo SampleEncryptionInfo; TSharedPtr<MP4Boxes::FMP4Track, ESPMode::ThreadSafe> Track; TSharedPtr<MP4Boxes::FMP4Track::FFragmentInfo, ESPMode::ThreadSafe> FragmentInfo; TSharedPtr<MP4Boxes::FMP4Track::FIterator, ESPMode::ThreadSafe> Iterator; TArray<TSharedPtr<MP4Boxes::FMP4BoxPRFT, ESPMode::ThreadSafe>> PRFTBoxes; uint32 Timescale = 0; bool bIsEncrypted = false; bool SetupBaseEncryption() { bIsEncrypted = DrmFormat.EncryptionInfo.IsType<FDRMTypeFormat::FISOEncryptionInfo>(); if (bIsEncrypted) { const FDRMTypeFormat::FISOEncryptionInfo& encInf(DrmFormat.EncryptionInfo.Get<FDRMTypeFormat::FISOEncryptionInfo>()); SampleEncryptionInfo.DefaultKID = encInf.DefaultKID; SampleEncryptionInfo.IV = encInf.DefaultIV; SampleEncryptionInfo.Scheme4CC = encInf.Scheme; if (encInf.BlockPattern.IsSet()) { SampleEncryptionInfo.Pattern.PatternType = 1; SampleEncryptionInfo.Pattern.CryptByteBlock = encInf.BlockPattern.GetValue().CryptByteBlock; SampleEncryptionInfo.Pattern.SkipByteBlock = encInf.BlockPattern.GetValue().SkipByteBlock; } return true; } return false; } bool SetupSampleEncryption() { if (bIsEncrypted) { const MP4Boxes::FMP4BoxSENC::FEntry& enc = Iterator->GetEncryptionInfo(); SampleEncryptionInfo.SubSamples.Empty(); SampleEncryptionInfo.IV = enc.IV; for(auto &sub : enc.SubSamples) { SampleEncryptionInfo.SubSamples.Add({.NumClearBytes = sub.NumClearBytes, .NumEncryptedBytes = sub.NumEncryptedBytes}); } return true; } return false; } }
2081   Объявляет — TMap<uint32, FSelectedTrackParams> SelectedTrackParamMap;
2084   Перебор — for(auto &tkmIt : InitSegment->GetTrackMap())
2086     Объявляет — const FParsedMOOVCommon::FTrackInfo& tkInf(tkmIt.Value);
2087     Объявляет — FSelectedTrackParams SelectedTrackParam;
2088     Записывает в SelectedTrackParam.Timescale значение tkInf.TrackTimescale
2089     Записывает в SelectedTrackParam.DrmFormat значение tkInf.DrmFormat
2090     Вызывает SelectedTrackParam.SetupBaseEncryption()
2091     Записывает в SelectedTrackParam.FragmentInfo значение MakeShared<MP4Boxes::FMP4Track::FFragmentInfo, ESPMode::ThreadSafe>()
2092     Если (!SelectedTrackParam.FragmentInfo->Prepare(tkInf.TrakBox, InitSegment->GetMVEXBox(), ParsedRootBoxes))
2094       Возвращает SetError(FString::Printf(TEXT("Failed to prepare fragment information in segment \"%s\""), *RequestURL), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
2096     Записывает в SelectedTrackParam.Track значение MP4Boxes::FMP4Track::Create(tkInf.TrakBox, SelectedTrackParam.FragmentInfo)
2097     Объявляет — MP4Utilities::FFractionalTime Inf;
2098     Если (!SelectedTrackParam.Track->Prepare(Inf, Inf))
2100       Возвращает SetError(FString::Printf(TEXT("Failed to prepare track in segment \"%s\""), *RequestURL), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
2102     Записывает в SelectedTrackParam.Iterator значение SelectedTrackParam.Track->CreateIterator()
2103     Если (!SelectedTrackParam.Iterator)
2105       Возвращает SetError(FString::Printf(TEXT("Failed to prepare track iterator in segment \"%s\""), *RequestURL), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
2108     Перебор — for(auto &prft : ProducerReferenceTimeBoxes)
2110       Если (prft->GetReferenceTrackID() == tkInf.TrackID)
2112         Вызывает SelectedTrackParam.PRFTBoxes.Add(prft)
2115     Вызывает SelectedTrackParamMap.Add(tkInf.TrackID, SelectedTrackParam)
2120   Если (bSendMetaData)
2126     Если (MoofMetaBoxes.Num())
2128       Записывает в MetaBox значение MoofMetaBoxes[0]
2130     Вызывает HandleMP4Metadata(InRequest, InitSegment->GetMETABox(), MetaBox)
2131     Записывает в bSendMetaData значение false
2135   Если (bSendEventData && EventMessageBoxes.Num())
2137     Вызывает HandleMP4EventMessages(InRequest, SidxBox, EventMessageBoxes)
2138     Записывает в bSendEventData значение false
2142   Объявляет — auto GetNextTrackIndexToIterate = [&]() -> int64 { int64 NextIteratorFileDataOffset = TNumericLimits<int64>::Max(); int64 ItIdx = -1; for(auto &stpIt : SelectedTrackParamMap) { if (stpIt.Value.Iterator && stpIt.Value.Iterator->GetSampleFileOffset() < NextIteratorFileDataOffset) { NextIteratorFileDataOffset = stpIt.Value.Iterator->GetSampleFileOffset(); ItIdx = stpIt.Key; } } return ItIdx; };
2159   Объявляет — int64 NextTrackIndex = -1;
2160   Цикл с условием — while(!bDone && !HasErrored() && !HasReadBeenAborted())
2162     Если (NextTrackIndex < 0)
2164       Записывает в NextTrackIndex значение GetNextTrackIndexToIterate()
2166       Если (NextTrackIndex < 0)
2168         Выходит из ближайшего цикла или switch — break;
2172     Объявляет — FSelectedTrackParams& stp(SelectedTrackParamMap[(uint32)NextTrackIndex]);
2174     Объявляет — MP4Boxes::FMP4Track::FIterator::FChunkInfo SampleChunkInfo;
2175     Если (!stp.Iterator->GetCurrentChunkRemainingSampleInfo(SampleChunkInfo))
2177       Возвращает SetError(FString::Printf(TEXT("Failed to get sample chunk information in segment \"%s\""), *RequestURL), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
2181     Записывает в CurrentlyActiveTrackData значение TrackDataMap[NextTrackIndex]
2182     Объявляет — const int32 stIdx = StreamTypeToArrayIndex(CurrentlyActiveTrackData->StreamType);
2183     Объявляет — const uint32 TrackTimescale = stp.Timescale;
2189     Если (StreamTypeAUCount[stIdx] == 0)
2191       Записывает в CurrentlyActiveTrackData->MediaLocalFirstAUTime значение InRequest->Segment.MediaLocalFirstAUTime
2192       Записывает в CurrentlyActiveTrackData->MediaLocalLastAUTime значение bDoNotTruncateAtPresentationEnd ? TNumericLimits<int64>::Max() : InRequest->Segment.MediaLocalLastAUTime
2193       Записывает в CurrentlyActiveTrackData->PTO значение InRequest->Segment.PTO
2195       Если (TrackTimescale != InRequest->Segment.Timescale)
2198         Записывает в CurrentlyActiveTrackData->MediaLocalFirstAUTime значение FTimeFraction(InRequest->Segment.MediaLocalFirstAUTime, InRequest->Segment.Timescale).GetAsTimebase(TrackTimescale)
2199         Записывает в CurrentlyActiveTrackData->MediaLocalLastAUTime значение CurrentlyActiveTrackData->MediaLocalLastAUTime == TNumericLimits<int64>::Max() ? CurrentlyActiveTrackData->MediaLocalLastAUTime : FTimeFraction(InRequest->Segment.MediaLocalLastAUTime, InRequest->Segment.Timescale).GetAsTimebase(TrackTimescale)
2200         Записывает в CurrentlyActiveTrackData->PTO значение FTimeFraction(InRequest->Segment.PTO, InRequest->Segment.Timescale).GetAsTimebase(TrackTimescale)
2213       Вызывает CurrentlyActiveTrackData->CSD->ParsedInfo.GetExtras().Set(StreamCodecInformationOptions::PresentationTimeOffset, FVariantValue(FTimeValue(CurrentlyActiveTrackData->PTO, TrackTimescale)))
2216       Если (InRequest->Segment.MeasureLatencyViaReferenceTimeInfoID >= 0 && InRequest->Segment.ProducerReferenceTimeInfos.Num())
2220         Перебор — for(auto &MPDPrtf : InRequest->Segment.ProducerReferenceTimeInfos)
2222           Если (MPDPrtf.GetID() == (uint32)InRequest->Segment.MeasureLatencyViaReferenceTimeInfoID)
2225             Если (MPDPrtf.bInband)
2227               Объявляет — bool bFound = false;
2228               Перебор — for(auto &MP4Prtf : stp.PRFTBoxes)
2230                 Если ((MPDPrtf.Type == FProducerReferenceTimeInfo::EType::Encoder && MP4Prtf->GetReferenceType() == MP4Boxes::FMP4BoxPRFT::EReferenceType::Encoder) || (MPDPrtf.Type == FProducerReferenceTimeInfo::EType::Captured && MP4Prtf->GetReferenceType() == MP4Boxes::FMP4BoxPRFT::EReferenceType::Captured))
2233                   Вызывает RFC5905::ParseNTPTime(CurrentlyActiveTrackData->ProducerTime.Base, MP4Prtf->GetNTPTimestamp())
2234                   Записывает в CurrentlyActiveTrackData->ProducerTime.Media значение MP4Prtf->GetMediaTime()
2235                   Записывает в bFound значение true
2236                   Выходит из ближайшего цикла или switch — break;
2241               Если (!bFound)
2244                 Записывает в CurrentlyActiveTrackData->ProducerTime.Base значение MPDPrtf.WallclockTime
2245                 Записывает в CurrentlyActiveTrackData->ProducerTime.Media значение MPDPrtf.PresentationTime
2248             Иначе
2251               Записывает в CurrentlyActiveTrackData->ProducerTime.Base значение MPDPrtf.WallclockTime
2252               Записывает в CurrentlyActiveTrackData->ProducerTime.Media значение MPDPrtf.PresentationTime
2254             Выходит из ближайшего цикла или switch — break;
2261     Если (!CurrentlyActiveTrackData->TimeMappingOffset.IsValid())
2263       Если (InRequest->StreamingProtocol == FStreamSegmentRequestCommon::EStreamingProtocol::HLS && InRequest->HLS.bNoPDTMapping == false)
2265         Объявляет — const int64 bmdt = stp.Iterator->GetBaseMediaDecodeTime().Get(MP4Utilities::FFractionalTime(0,1)).GetNumerator();
2266         Объявляет — FTimeValue BaseMediaDecodeTime(bmdt, TrackTimescale, 0);
2267         Записывает в CurrentlyActiveTrackData->TimeMappingOffset значение FTimeValue().SetFromHNS(InRequest->Segment.Time) - BaseMediaDecodeTime
2269       Иначе
2271         Вызывает CurrentlyActiveTrackData->TimeMappingOffset.SetToZero()
2277     Цикл с условием — while(NextTrackIndex >= 0 && !bDone && !HasErrored() && !HasReadBeenAborted())
2280       Объявляет — MP4Utilities::FFractionalTime AUDTS = stp.Iterator->GetEffectiveDTS();
2281       Объявляет — MP4Utilities::FFractionalTime AUPTS = stp.Iterator->GetEffectivePTS();
2282       Объявляет — MP4Utilities::FFractionalTime AUDuration = stp.Iterator->GetDuration();
2285       Объявляет — FAccessUnit *AccessUnit = FAccessUnit::Create(Parameters.MemoryProvider);
2286       Записывает в AccessUnit->ESType значение CurrentlyActiveTrackData->StreamType
2287       Записывает в AccessUnit->AUSize значение (uint32) stp.Iterator->GetSampleSize()
2288       Записывает в AccessUnit->AUData значение AccessUnit->AllocatePayloadBuffer(AccessUnit->AUSize)
2289       Записывает в AccessUnit->bIsFirstInSequence значение CurrentlyActiveTrackData->bIsFirstInSequence
2290       Записывает в AccessUnit->bIsSyncSample значение stp.Iterator->IsSyncOrRAPSample()
2291       Записывает в AccessUnit->bIsDummyData значение false
2292       Записывает в AccessUnit->AUCodecData значение CurrentlyActiveTrackData->CSD
2293       Записывает в AccessUnit->BufferSourceInfo значение CurrentlyActiveTrackData->BufferSourceInfo
2295       Объявляет — FTimeValue Duration(AUDuration.GetNumerator(), AUDuration.GetDenominator(), 0);
2296       Записывает в AccessUnit->Duration значение Duration
2299       Вызывает AccessUnit->DTS.SetFromND(AUDTS.GetNumerator() - CurrentlyActiveTrackData->PTO, TrackTimescale)
2300       Обновляет AccessUnit->DTS операцией += с TimeOffset + CurrentlyActiveTrackData->TimeMappingOffset
2301       Вызывает AccessUnit->PTS.SetFromND(AUPTS.GetNumerator() - CurrentlyActiveTrackData->PTO, TrackTimescale)
2302       Обновляет AccessUnit->PTS операцией += с TimeOffset + CurrentlyActiveTrackData->TimeMappingOffset
2305       Если (!InRequest->TimestampVars.Local.First[stIdx].IsValid())
2307         Записывает в InRequest->TimestampVars.Local.First[stIdx] значение AccessUnit->DTS
2309       Если (CurrentlyActiveTrackData == PrimaryTrackData)
2311         Если (StreamTypeAUCount[stIdx] == 0)
2315           Если (InRequest->TimestampVars.Next.bCheck)
2317             Если (InRequest->TimestampVars.Next.ExpectedLargerThan[stIdx].IsValid() && InRequest->TimestampVars.Local.First[stIdx] <= InRequest->TimestampVars.Next.ExpectedLargerThan[stIdx])
2319               Вызывает FAccessUnit::Release(AccessUnit)
2320               Записывает в AccessUnit значение nullptr
2321               Записывает в bDone значение true
2322               Записывает в InRequest->TimestampVars.Next.bFailed значение true
2323               Записывает в bSkippedBecauseOfTimestampCheck значение true
2324               Выходит из ближайшего цикла или switch — break;
2327           Записывает в bTimeCheckPassed значение true
2329           Вызывает InRequest->FirstTimestampReceivedDelegate.ExecuteIfBound(InRequest)
2335         Если (Decrypter.IsValid() && ProtectionSystemBoxes.Num())
2337           Объявляет — TArray<TArray<uint8>> PSSHBoxes;
2338           Перебор — for(auto &psb : ProtectionSystemBoxes)
2340             Вызывает PSSHBoxes.Emplace(psb->GetBoxDataRAW())
2342           Вызывает Decrypter->UpdateInitDataFromMultiplePSSH(PSSHBoxes)
2347       Записывает в AccessUnit->SequenceIndex значение InRequest->TimestampSequenceIndex
2348       Вызывает AccessUnit->DTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
2349       Вызывает AccessUnit->PTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
2351       Вызывает AccessUnit->EarliestPTS.SetFromND(CurrentlyActiveTrackData->MediaLocalFirstAUTime - CurrentlyActiveTrackData->PTO, TrackTimescale)
2352       Обновляет AccessUnit->EarliestPTS операцией += с TimeOffset
2353       Если (InRequest->Segment.bFrameAccuracyRequired && InRequest->FrameAccurateStartTime.IsValid())
2355         Записывает в AccessUnit->EarliestPTS значение InRequest->FrameAccurateStartTime
2357       Вызывает AccessUnit->EarliestPTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
2358       Если (CurrentlyActiveTrackData->MediaLocalLastAUTime != TNumericLimits<int64>::Max())
2360         Вызывает AccessUnit->LatestPTS.SetFromND(CurrentlyActiveTrackData->MediaLocalLastAUTime - CurrentlyActiveTrackData->PTO, TrackTimescale)
2361         Обновляет AccessUnit->LatestPTS операцией += с TimeOffset
2363       Иначе
2365         Вызывает AccessUnit->LatestPTS.SetToPositiveInfinity()
2367       Вызывает AccessUnit->LatestPTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
2369       Записывает в AccessUnit->ProducerReferenceTime значение CurrentlyActiveTrackData->ProducerTime.Base + FTimeValue(AUDTS.GetNumerator() - CurrentlyActiveTrackData->ProducerTime.Media, TrackTimescale)
2372       Объявляет — bool bIsSampleEncrypted = stp.SetupSampleEncryption();
2373       Если (bIsSampleEncrypted)
2378         Если (InRequest->StreamingProtocol == FStreamSegmentRequestCommon::EStreamingProtocol::HLS)
2380           Записывает в stp.SampleEncryptionInfo.DefaultKID значение InRequest->DrmMedia.DrmKID
2384       Объявляет — const int64 AUFileOffset = stp.Iterator->GetSampleFileOffset();
2385       Объявляет — const int64 NumBytesToSkip = AUFileOffset - GetCurrentOffset();
2386       Если (NumBytesToSkip < 0)
2389         Вызывает FAccessUnit::Release(AccessUnit)
2390         Записывает в AccessUnit значение nullptr
2391         Вызывает SetError(FString::Printf(TEXT("Read position already at %lld but data starts at %lld in segment \"%s\""), (long long int)GetCurrentOffset(), (long long int)AUFileOffset, *RequestURL), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
2392         Выходит из ближайшего цикла или switch — break;
2394       Иначе
2394         Если (NumBytesToSkip > 0)
2396           Объявляет — int64 NumSkipped = ReadData(nullptr, NumBytesToSkip, -1);
2397           Если (NumSkipped != NumBytesToSkip)
2399             Вызывает FAccessUnit::Release(AccessUnit)
2400             Записывает в AccessUnit значение nullptr
2401             Если (!HasReadBeenAborted())
2403               Вызывает SetError(FString::Printf(TEXT("Failed to skip over %lld bytes in segment \"%s\""), (long long int)NumBytesToSkip, *RequestURL), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
2405             Выходит из ближайшего цикла или switch — break;
2408       Если (MoofInfo.PayloadStartOffset == 0)
2410         Записывает в MoofInfo.PayloadStartOffset значение GetCurrentOffset()
2413       Объявляет — int64 NumRead = ReadData(AccessUnit->AUData, AccessUnit->AUSize, -1);
2414       Если (NumRead == AccessUnit->AUSize)
2416         Обновляет MoofInfo.NumKeyframeBytes операцией += с AccessUnit->bIsSyncSample ? AccessUnit->AUSize : 0
2418         Если (InRequest->GetType() == CurrentlyActiveTrackData->StreamType)
2420           Обновляет MoofInfo.ContentDuration операцией += с Duration
2422         Обновляет CurrentlyActiveTrackData->DurationSuccessfullyRead операцией += с Duration
2425         Если (bIsSampleEncrypted && Decrypter.IsValid())
2427           Цикл с условием — while(!bTerminate && !HasReadBeenAborted() && (Decrypter->GetState() == ElectraCDM::ECDMState::WaitingForKey || Decrypter->GetState() == ElectraCDM::ECDMState::Idle))
2430             Вызывает FMediaRunnable::SleepMilliseconds(100)
2432           Объявляет — ElectraCDM::ECDMError DecryptResult = ElectraCDM::ECDMError::Failure;
2433           Если (Decrypter->GetState() == ElectraCDM::ECDMState::Ready)
2435             Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_Common_StreamReader)
2436             Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, Common_StreamReader)
2437             Записывает в DecryptResult значение Decrypter->DecryptInPlace((uint8*) AccessUnit->AUData, (int32) AccessUnit->AUSize, stp.SampleEncryptionInfo)
2439           Если (DecryptResult != ElectraCDM::ECDMError::Success)
2441             Вызывает FAccessUnit::Release(AccessUnit)
2442             Записывает в AccessUnit значение nullptr
2443             Вызывает SetError(FString::Printf(TEXT("Failed to decrypt segment \"%s\" with error %d (%s)"), *RequestURL, (int32)DecryptResult, *Decrypter->GetLastErrorMessage()), INTERNAL_SEG_ERROR_FAILED_TO_DECRYPT)
2444             Выходит из ближайшего цикла или switch — break;
2448       Иначе
2451         Вызывает FAccessUnit::Release(AccessUnit)
2452         Записывает в AccessUnit значение nullptr
2453         Записывает в bHasErrored значение true
2454         Выходит из ближайшего цикла или switch — break;
2461       Если (AccessUnit)
2464         Если (!CurrentlyActiveTrackData->bReadPastLastPTS)
2466           Вызывает CurrentlyActiveTrackData->AddAccessUnit(AccessUnit)
2468         Вызывает FAccessUnit::Release(AccessUnit)
2469         Записывает в AccessUnit значение nullptr
2473       Если (bAllowEarlyEmitting && bTimeCheckPassed)
2475         Вызывает EmitSamples(EEmitType::UntilBlocked)
2478       Записывает в CurrentlyActiveTrackData->bIsFirstInSequence значение false
2479       Операция — ++StreamTypeAUCount[stIdx]
2481       Объявляет — bool bHaveNextSample = stp.Iterator->Next();
2482       Если (!bHaveNextSample)
2484         Записывает в NextTrackIndex значение -1
2485         Вызывает stp.Iterator.Reset()
2487       Иначе
2487         Если (--SampleChunkInfo.NumSamples == 0)
2489           Записывает в NextTrackIndex значение -1
2496   Объявляет — int64 NumExcessMdatBytes = LastByteOffsetOfMDAT - GetCurrentOffset();
2497   Вызывает check(NumExcessMdatBytes >= 0)
2498   Если (NumExcessMdatBytes > 0 && !bDone && !HasErrored() && !HasReadBeenAborted())
2500     Объявляет — int64 NumSkipped = ReadData(nullptr, NumExcessMdatBytes, -1);
2501     Если (NumSkipped != NumExcessMdatBytes)
2503       Если (!HasReadBeenAborted())
2505         Вызывает SetError(FString::Printf(TEXT("Failed to skip over %lld bytes in segment \"%s\" to reach next moof"), (long long int)NumExcessMdatBytes, *RequestURL), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
2507       Выходит из ближайшего цикла или switch — break;
2510   Записывает в MoofInfo.PayloadEndOffset значение GetCurrentOffset()
2511   Если (InRequest->Segment.bLowLatencyChunkedEncodingExpected)
2513     Вызывает DownloadStats.MovieChunkInfos.Emplace(MoveTemp(MoofInfo))
2516 Вызывает BoxLoader.Reset()
2517 Возвращает HasReadBeenAborted() ? EHandleResult::Aborted : HasErrored() ? EHandleResult::Failed : bSkippedBecauseOfTimestampCheck ? EHandleResult::Skipped : EHandleResult::Finished
```

<a id="sym-446575"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4Media::FSelectedTrackParams::SetupBaseEncryption

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 2046 · function

```
bool Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4Media::FSelectedTrackParams::SetupBaseEncryption()
```

AST с фрагментами · строки 2046–2064

```
2048 Записывает в bIsEncrypted значение DrmFormat.EncryptionInfo.IsType<FDRMTypeFormat::FISOEncryptionInfo>()
2049 Если (bIsEncrypted)
2051   Объявляет — const FDRMTypeFormat::FISOEncryptionInfo& encInf(DrmFormat.EncryptionInfo.Get<FDRMTypeFormat::FISOEncryptionInfo>());
2052   Записывает в SampleEncryptionInfo.DefaultKID значение encInf.DefaultKID
2053   Записывает в SampleEncryptionInfo.IV значение encInf.DefaultIV
2054   Записывает в SampleEncryptionInfo.Scheme4CC значение encInf.Scheme
2055   Если (encInf.BlockPattern.IsSet())
2057     Записывает в SampleEncryptionInfo.Pattern.PatternType значение 1
2058     Записывает в SampleEncryptionInfo.Pattern.CryptByteBlock значение encInf.BlockPattern.GetValue().CryptByteBlock
2059     Записывает в SampleEncryptionInfo.Pattern.SkipByteBlock значение encInf.BlockPattern.GetValue().SkipByteBlock
2061   Возвращает true
2063 Возвращает false
```

<a id="sym-446576"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4Media::FSelectedTrackParams::SetupSampleEncryption

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 2065 · function

```
bool Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4Media::FSelectedTrackParams::SetupSampleEncryption()
```

AST · строки 2065–2079

```
2067 Если (bIsEncrypted)
2069   Объявляет — const MP4Boxes::FMP4BoxSENC::FEntry& enc = Iterator->GetEncryptionInfo();
2070   Вызывает SampleEncryptionInfo.SubSamples.Empty()
2071   Записывает в SampleEncryptionInfo.IV значение enc.IV
2072   Перебор — for(auto &sub : enc.SubSamples)
2074     Вызывает SampleEncryptionInfo.SubSamples.Add({.NumClearBytes = sub.NumClearBytes, .NumEncryptedBytes = sub.NumEncryptedBytes})
2076   Возвращает true
2078 Возвращает false
```

<a id="sym-446577"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4Media::__anoned4040660b02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 2143 · function

```
int64 Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4Media::__anoned4040660b02()
```

Лямбда AST · строки 2143–2155

```
2142 Захват лямбды — [&]
2144 Объявляет — int64 NextIteratorFileDataOffset = TNumericLimits<int64>::Max();
2145 Объявляет — int64 ItIdx = -1;
2146 Перебор — for(auto &stpIt : SelectedTrackParamMap)
2148   Если (stpIt.Value.Iterator && stpIt.Value.Iterator->GetSampleFileOffset() < NextIteratorFileDataOffset)
2150     Записывает в NextIteratorFileDataOffset значение stpIt.Value.Iterator->GetSampleFileOffset()
2151     Записывает в ItIdx значение stpIt.Key
2154 Возвращает ItIdx
```

<a id="sym-446578"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4MediaLegacy

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 2523 · function

```
FStreamSegmentReaderCommon::FStreamHandler::EHandleResult Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4MediaLegacy(TSharedPtrTS<FStreamSegmentRequestCommon> InRequest)
```

Границы Ctags с фрагментами · строки 2523–3061

```
2526 Если (!InitSegmentData.IsType<TSharedPtrTS<const IParserISO14496_12>>())
2528   Вызывает SetError(FString::Printf(TEXT("Wrong init segment type for fmp4 media segment")), INTERNAL_SEG_ERROR_BAD_SEGMENT_TYPE)
2529   Возвращает EHandleResult::Failed
2531 Объявляет — TSharedPtrTS<const IParserISO14496_12> InitSegment = InitSegmentData.Get<TSharedPtrTS<const IParserISO14496_12>>();
2532 Если (!InitSegment.IsValid())
2534   Вызывает SetError(FString::Printf(TEXT("No init segment for fmp4 media segment")), INTERNAL_SEG_ERROR_BAD_SEGMENT_TYPE)
2535   Возвращает EHandleResult::Failed
2538 Если (InitSegment->GetNumberOfTracks() <= 0)
2540   Вызывает SetError(FString::Printf(TEXT("Init segment contains no tracks")), INTERNAL_SEG_ERROR_BAD_SEGMENT_TYPE)
2541   Возвращает EHandleResult::Failed
2543 Объявляет — TSortedMap<uint64, TSharedPtrTS<FActiveTrackData>> NewTrackDataTypeMap[4];
2544 Цикл — for(int32 nt=0,ntmax=InitSegment->GetNumberOfTracks(); nt<ntmax; ++nt)
2546   Объявляет — const IParserISO14496_12::ITrack* Track = InitSegment->GetTrackByIndex(nt);
2547   Если (!Track)
2549     Переходит к следующей итерации — continue;
2551   Объявляет — FStreamCodecInformation ci = Track->GetCodecInformation();
2552   Если (ci.GetStreamType() == EStreamType::Video && InRequest->bIgnoreVideo)
2554     Переходит к следующей итерации — continue;
2556   Иначе
2556     Если (ci.GetStreamType() == EStreamType::Audio && InRequest->bIgnoreAudio)
2558       Переходит к следующей итерации — continue;
2560     Иначе
2560       Если (ci.GetStreamType() == EStreamType::Subtitle && InRequest->bIgnoreSubtitles)
2562         Переходит к следующей итерации — continue;
2565   Объявляет — TSharedPtrTS<FActiveTrackData> td = MakeSharedTS<FActiveTrackData>();
2566   Записывает в td->StreamType значение ci.GetStreamType()
2567   Объявляет — const int32 stIdx = StreamTypeToArrayIndex(ci.GetStreamType());
2569   Вызывает check(InRequest->SourceBufferInfo[stIdx].IsValid())
2570   Если (!InRequest->SourceBufferInfo[stIdx].IsValid())
2572     Переходит к следующей итерации — continue;
2574   Записывает в td->BufferSourceInfo значение MakeSharedTS<FBufferSourceInfo>(*(InRequest->SourceBufferInfo[stIdx]))
2575   Записывает в td->BufferSourceInfo->PlaybackSequenceID значение InRequest->GetPlaybackSequenceID()
2577   Записывает в td->CSD значение MakeSharedTS<FAccessUnit::CodecData>()
2578   Записывает в td->CSD->CodecSpecificData значение Track->GetCodecSpecificData()
2579   Записывает в td->CSD->RawCSD значение Track->GetCodecSpecificDataRAW()
2580   Записывает в td->CSD->ParsedInfo значение MoveTemp(ci)
2582   Вызывает td->CSD->ParsedInfo.SetBitrate(InRequest->CodecInfo[stIdx].GetBitrate())
2583   Вызывает NewTrackDataTypeMap[stIdx].Emplace(Track->GetID(), MoveTemp(td))
2587 Цикл — for(int32 nt=0; nt<3; ++nt)
2589   Если (NewTrackDataTypeMap[nt].Num())
2591     Объявляет — auto it(NewTrackDataTypeMap[nt].CreateConstIterator());
2592     Вызывает TrackDataMap.Add(it.Key(), it.Value())
2595 Если (TrackDataMap.Num() == 0 || (InRequest->bIsMultiplex && NewTrackDataTypeMap[StreamTypeToArrayIndex(InRequest->GetType())].Num() == 0))
2597   Вызывает SetError(FString::Printf(TEXT("Init segment contains no usable tracks")), INTERNAL_SEG_ERROR_BAD_SEGMENT_TYPE)
2598   Возвращает EHandleResult::Failed
2600 Вызывает SelectPrimaryTrackData(InRequest)
2604 Если (InRequest->bInsertFillerData)
2606   Возвращает EHandleResult::Finished
2611 Если (!ReadBuffer.bIsEncrypted && InRequest->DrmMedia.DrmClient.IsValid())
2613   Вызывает check(!Decrypter.IsValid())
2614   Если (InRequest->DrmMedia.DrmClient->CreateDecrypter(Decrypter, InRequest->DrmMedia.DrmMimeType) != ElectraCDM::ECDMError::Success)
2616     Вызывает SetError(FString::Printf(TEXT("Failed to create decrypter for segment, \"%s\""), *InRequest->DrmMedia.DrmClient->GetLastErrorMessage()), INTERNAL_SEG_ERROR_FAILED_TO_DECRYPT)
2617     Возвращает EHandleResult::Failed
2622 Объявляет — TSharedPtrTS<IParserISO14496_12> MP4Parser = IParserISO14496_12::CreateParser();
2625 Объявляет — bool bDone = false;
2626 Объявляет — FMediaSegmentBoxCallback ParseBoxCallback;
2627 Объявляет — FTimeValue SegmentDuration(InRequest->Segment.Duration, InRequest->Segment.Timescale, 0);
2628 Объявляет — FTimeValue TimeOffset = InRequest->PeriodStart + InRequest->AST + InRequest->AdditionalAdjustmentTime;
2629 Объявляет — bool bDoNotTruncateAtPresentationEnd = PlayerSessionService->GetOptionValue(OptionKeyDoNotTruncateAtPresentationEnd).SafeGetBool(false);
2630 Объявляет — bool bIsLastSegment = InRequest->Segment.bIsLastInPeriod;
2631 Объявляет — const FString& RequestURL(InRequest->Segment.MediaURL.Url.URL);
2632 Объявляет — int64 LastSuccessfulFilePos = 0;
2633 Объявляет — bool bSkippedBecauseOfTimestampCheck = false;
2634 Объявляет — int32 StreamTypeAUCount[4] { 0,0,0,0 };
2635 Объявляет — int32 MoofIdx = 0;
2636 Объявляет — bool bTimeCheckPassed = InRequest->TimestampVars.Next.bCheck == false;
2637 Цикл с условием — while(!bDone && !HasErrored() && !HasReadBeenAborted())
2639   Объявляет — Metrics::FSegmentDownloadStats::FMovieChunkInfo MoofInfo;
2640   Записывает в MoofInfo.HeaderOffset значение GetCurrentOffset()
2641   Объявляет — UEMediaError parseError = MP4Parser->ParseHeader(this, &ParseBoxCallback, PlayerSessionService, InitSegment.Get());
2642   Если (parseError == UEMEDIA_ERROR_OK)
2645     Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_Common_StreamReader)
2646     Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, Common_StreamReader)
2647     Записывает в InRequest->Segment.bSawLMSG значение MP4Parser->HasBrand(IParserISO14496_12::BrandType_lmsg)
2648     Записывает в parseError значение MP4Parser->PrepareTracks(PlayerSessionService, InitSegment)
2650     Если (parseError == UEMEDIA_ERROR_OK)
2653       Объявляет — TArray<uint32> SelectedTrackIDList;
2654       Перебор — for(auto& trkIt : TrackDataMap)
2656         Вызывает SelectedTrackIDList.Emplace(trkIt.Key)
2657         Объявляет — const int32 TrackID = (int32) trkIt.Key;
2658         Объявляет — const IParserISO14496_12::ITrack* Track = MP4Parser->GetTrackByTrackID(TrackID);
2659         Если (!Track)
2661           Вызывает SetError(FString::Printf(TEXT("Track with ID %d as listed in the init segment was not found in the media segment"), TrackID), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
2662           Возвращает EHandleResult::Failed
2667       Объявляет — TSharedPtrTS<IParserISO14496_12::IAllTrackIterator> AllTrackIterator;
2668       Записывает в AllTrackIterator значение MP4Parser->CreateAllTrackIteratorForTrackIDs(SelectedTrackIDList)
2671       Цикл — for(bool bMultiTrackEnd=false; !bMultiTrackEnd && !bDone && !HasErrored() && !HasReadBeenAborted(); bMultiTrackEnd=!AllTrackIterator->Next())
2674         Объявляет — const IParserISO14496_12::ITrackIterator* TrackIterator = AllTrackIterator->Current();
2675         Вызывает check(TrackIterator)
2676         Если (!TrackIterator)
2678           Переходит к следующей итерации — continue;
2681         Объявляет — const IParserISO14496_12::ITrack* Track = TrackIterator->GetTrack();
2682         Вызывает check(Track)
2685         Записывает в CurrentlyActiveTrackData значение TrackDataMap[Track->GetID()]
2687         Объявляет — const int32 stIdx = StreamTypeToArrayIndex(CurrentlyActiveTrackData->StreamType);
2689         Объявляет — const uint32 TrackTimescale = TrackIterator->GetTimescale();
2695         Если (StreamTypeAUCount[stIdx] == 0)
2697           Записывает в CurrentlyActiveTrackData->MediaLocalFirstAUTime значение InRequest->Segment.MediaLocalFirstAUTime
2698           Записывает в CurrentlyActiveTrackData->MediaLocalLastAUTime значение bDoNotTruncateAtPresentationEnd ? TNumericLimits<int64>::Max() : InRequest->Segment.MediaLocalLastAUTime
2699           Записывает в CurrentlyActiveTrackData->PTO значение InRequest->Segment.PTO
2701           Если (TrackTimescale != InRequest->Segment.Timescale)
2704             Записывает в CurrentlyActiveTrackData->MediaLocalFirstAUTime значение FTimeFraction(InRequest->Segment.MediaLocalFirstAUTime, InRequest->Segment.Timescale).GetAsTimebase(TrackTimescale)
2705             Записывает в CurrentlyActiveTrackData->MediaLocalLastAUTime значение CurrentlyActiveTrackData->MediaLocalLastAUTime == TNumericLimits<int64>::Max() ? CurrentlyActiveTrackData->MediaLocalLastAUTime : FTimeFraction(InRequest->Segment.MediaLocalLastAUTime, InRequest->Segment.Timescale).GetAsTimebase(TrackTimescale)
2706             Записывает в CurrentlyActiveTrackData->PTO значение FTimeFraction(InRequest->Segment.PTO, InRequest->Segment.Timescale).GetAsTimebase(TrackTimescale)
2708             Если (InRequest->StreamingProtocol == FStreamSegmentRequestCommon::EStreamingProtocol::DASH && !InRequest->bWarnedAboutTimescale)
2710               Записывает в InRequest->bWarnedAboutTimescale значение true
2711               Вызывает LogMessage(IInfoLog::ELevel::Verbose, FString::Printf(TEXT("Track timescale %u differs from timescale of %u in MPD or segment index. This may cause playback problems!"), TrackTimescale, InRequest->Segment.Timescale))
2716           Вызывает CurrentlyActiveTrackData->CSD->ParsedInfo.GetExtras().Set(StreamCodecInformationOptions::PresentationTimeOffset, FVariantValue(FTimeValue(CurrentlyActiveTrackData->PTO, TrackTimescale)))
2719           Если (InRequest->Segment.MeasureLatencyViaReferenceTimeInfoID >= 0 && InRequest->Segment.ProducerReferenceTimeInfos.Num())
2723             Перебор — for(auto &MPDPrtf : InRequest->Segment.ProducerReferenceTimeInfos)
2725               Если (MPDPrtf.GetID() == (uint32)InRequest->Segment.MeasureLatencyViaReferenceTimeInfoID)
2728                 Если (MPDPrtf.bInband)
2730                   Объявляет — TArray<IParserISO14496_12::ITrack::FProducerReferenceTime> PRFTBoxes;
2731                   Вызывает Track->GetPRFTBoxes(PRFTBoxes)
2732                   Объявляет — bool bFound = false;
2733                   Перебор — for(auto &MP4Prtf : PRFTBoxes)
2735                     Если ((MPDPrtf.Type == FProducerReferenceTimeInfo::EType::Encoder && MP4Prtf.Reference == IParserISO14496_12::ITrack::FProducerReferenceTime::EReferenceType::Encoder) || (MPDPrtf.Type == FProducerReferenceTimeInfo::EType::Captured && MP4Prtf.Reference == IParserISO14496_12::ITrack::FProducerReferenceTime::EReferenceType::Captured))
2738                       Вызывает RFC5905::ParseNTPTime(CurrentlyActiveTrackData->ProducerTime.Base, MP4Prtf.NtpTimestamp)
2739                       Записывает в CurrentlyActiveTrackData->ProducerTime.Media значение MP4Prtf.MediaTime
2740                       Записывает в bFound значение true
2741                       Выходит из ближайшего цикла или switch — break;
2746                   Если (!bFound)
2749                     Записывает в CurrentlyActiveTrackData->ProducerTime.Base значение MPDPrtf.WallclockTime
2750                     Записывает в CurrentlyActiveTrackData->ProducerTime.Media значение MPDPrtf.PresentationTime
2753                 Иначе
2756                   Записывает в CurrentlyActiveTrackData->ProducerTime.Base значение MPDPrtf.WallclockTime
2757                   Записывает в CurrentlyActiveTrackData->ProducerTime.Media значение MPDPrtf.PresentationTime
2759                 Выходит из ближайшего цикла или switch — break;
2766         Если (!CurrentlyActiveTrackData->TimeMappingOffset.IsValid())
2768           Если (InRequest->StreamingProtocol == FStreamSegmentRequestCommon::EStreamingProtocol::HLS && InRequest->HLS.bNoPDTMapping == false)
2770             Объявляет — FTimeValue BaseMediaDecodeTime(TrackIterator->GetBaseMediaDecodeTime(), TrackTimescale, 0);
2771             Записывает в CurrentlyActiveTrackData->TimeMappingOffset значение FTimeValue().SetFromHNS(InRequest->Segment.Time) - BaseMediaDecodeTime
2773           Иначе
2775             Вызывает CurrentlyActiveTrackData->TimeMappingOffset.SetToZero()
2780         Объявляет — const int64 AUDTS = TrackIterator->GetDTS();
2781         Объявляет — const int64 AUPTS = TrackIterator->GetPTS();
2782         Объявляет — const int64 AUDuration = TrackIterator->GetDuration();
2785         Объявляет — FAccessUnit *AccessUnit = FAccessUnit::Create(Parameters.MemoryProvider);
2786         Записывает в AccessUnit->ESType значение CurrentlyActiveTrackData->StreamType
2787         Записывает в AccessUnit->AUSize значение (uint32) TrackIterator->GetSampleSize()
2788         Записывает в AccessUnit->AUData значение AccessUnit->AllocatePayloadBuffer(AccessUnit->AUSize)
2789         Записывает в AccessUnit->bIsFirstInSequence значение CurrentlyActiveTrackData->bIsFirstInSequence
2790         Записывает в AccessUnit->bIsSyncSample значение TrackIterator->IsSyncSample()
2791         Записывает в AccessUnit->bIsDummyData значение false
2792         Записывает в AccessUnit->AUCodecData значение CurrentlyActiveTrackData->CSD
2793         Записывает в AccessUnit->BufferSourceInfo значение CurrentlyActiveTrackData->BufferSourceInfo
2795         Объявляет — FTimeValue Duration(AUDuration, TrackTimescale);
2796         Записывает в AccessUnit->Duration значение Duration
2799         Вызывает AccessUnit->DTS.SetFromND(AUDTS - CurrentlyActiveTrackData->PTO, TrackTimescale)
2800         Обновляет AccessUnit->DTS операцией += с TimeOffset + CurrentlyActiveTrackData->TimeMappingOffset
2801         Вызывает AccessUnit->PTS.SetFromND(AUPTS - CurrentlyActiveTrackData->PTO, TrackTimescale)
2802         Обновляет AccessUnit->PTS операцией += с TimeOffset + CurrentlyActiveTrackData->TimeMappingOffset
2805         Если (!InRequest->TimestampVars.Local.First[stIdx].IsValid())
2807           Записывает в InRequest->TimestampVars.Local.First[stIdx] значение AccessUnit->DTS
2809         Если (CurrentlyActiveTrackData == PrimaryTrackData)
2811           Если (StreamTypeAUCount[stIdx] == 0)
2815             Если (InRequest->TimestampVars.Next.bCheck)
2817               Если (InRequest->TimestampVars.Next.ExpectedLargerThan[stIdx].IsValid() && InRequest->TimestampVars.Local.First[stIdx] <= InRequest->TimestampVars.Next.ExpectedLargerThan[stIdx])
2819                 Вызывает FAccessUnit::Release(AccessUnit)
2820                 Записывает в AccessUnit значение nullptr
2821                 Записывает в bDone значение true
2822                 Записывает в InRequest->TimestampVars.Next.bFailed значение true
2823                 Записывает в bSkippedBecauseOfTimestampCheck значение true
2824                 Выходит из ближайшего цикла или switch — break;
2827             Записывает в bTimeCheckPassed значение true
2829             Вызывает InRequest->FirstTimestampReceivedDelegate.ExecuteIfBound(InRequest)
2832           Вызывает HandleMP4MetadataLegacy(InRequest, MP4Parser, InitSegment, TimeOffset)
2833           Вызывает HandleMP4EventMessagesLegacy(InRequest, MP4Parser)
2837           Если (Decrypter.IsValid())
2839             Объявляет — TArray<TArray<uint8>> PSSHBoxes;
2840             Вызывает Track->GetPSSHBoxes(PSSHBoxes, true, true)
2841             Вызывает Decrypter->UpdateInitDataFromMultiplePSSH(PSSHBoxes)
2846         Записывает в AccessUnit->SequenceIndex значение InRequest->TimestampSequenceIndex
2847         Вызывает AccessUnit->DTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
2848         Вызывает AccessUnit->PTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
2850         Вызывает AccessUnit->EarliestPTS.SetFromND(CurrentlyActiveTrackData->MediaLocalFirstAUTime - CurrentlyActiveTrackData->PTO, TrackTimescale)
2851         Обновляет AccessUnit->EarliestPTS операцией += с TimeOffset
2852         Если (InRequest->Segment.bFrameAccuracyRequired && InRequest->FrameAccurateStartTime.IsValid())
2854           Записывает в AccessUnit->EarliestPTS значение InRequest->FrameAccurateStartTime
2856         Вызывает AccessUnit->EarliestPTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
2857         Если (CurrentlyActiveTrackData->MediaLocalLastAUTime != TNumericLimits<int64>::Max())
2859           Вызывает AccessUnit->LatestPTS.SetFromND(CurrentlyActiveTrackData->MediaLocalLastAUTime - CurrentlyActiveTrackData->PTO, TrackTimescale)
2860           Обновляет AccessUnit->LatestPTS операцией += с TimeOffset
2862         Иначе
2864           Вызывает AccessUnit->LatestPTS.SetToPositiveInfinity()
2866         Вызывает AccessUnit->LatestPTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
2868         Записывает в AccessUnit->ProducerReferenceTime значение CurrentlyActiveTrackData->ProducerTime.Base + FTimeValue(AUDTS - CurrentlyActiveTrackData->ProducerTime.Media, TrackTimescale)
2870         Объявляет — ElectraCDM::FMediaCDMSampleInfo SampleEncryptionInfo;
2871         Объявляет — bool bIsSampleEncrypted = TrackIterator->GetEncryptionInfo(SampleEncryptionInfo);
2873         Если (bIsSampleEncrypted && InRequest->StreamingProtocol == FStreamSegmentRequestCommon::EStreamingProtocol::HLS)
2877           Записывает в SampleEncryptionInfo.DefaultKID значение InRequest->DrmMedia.DrmKID
2881         Объявляет — int64 NumBytesToSkip = TrackIterator->GetSampleFileOffset() - GetCurrentOffset();
2882         Если (NumBytesToSkip < 0)
2885           Вызывает FAccessUnit::Release(AccessUnit)
2886           Записывает в AccessUnit значение nullptr
2887           Вызывает SetError(FString::Printf(TEXT("Read position already at %lld but data starts at %lld in segment \"%s\""), (long long int)GetCurrentOffset(), (long long int)TrackIterator->GetSampleFileOffset(), *RequestURL), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
2888           Вызывает LogMessage(IInfoLog::ELevel::Error, SegmentError.GetMessage())
2889           Записывает в bHasErrored значение true
2890           Записывает в bDone значение true
2891           Выходит из ближайшего цикла или switch — break;
2893         Иначе
2893           Если (NumBytesToSkip > 0)
2895             Объявляет — int64 NumSkipped = ReadData(nullptr, NumBytesToSkip, -1);
2896             Если (NumSkipped != NumBytesToSkip)
2898               Вызывает FAccessUnit::Release(AccessUnit)
2899               Записывает в AccessUnit значение nullptr
2900               Вызывает SetError(FString::Printf(TEXT("Failed to skip over %lld bytes in segment \"%s\""), (long long int)NumBytesToSkip, *RequestURL), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
2901               Вызывает LogMessage(IInfoLog::ELevel::Error, SegmentError.GetMessage())
2902               Записывает в bHasErrored значение true
2903               Записывает в bDone значение true
2904               Выходит из ближайшего цикла или switch — break;
2908         Если (MoofInfo.PayloadStartOffset == 0)
2910           Записывает в MoofInfo.PayloadStartOffset значение GetCurrentOffset()
2913         Объявляет — int64 NumRead = ReadData(AccessUnit->AUData, AccessUnit->AUSize, -1);
2914         Если (NumRead == AccessUnit->AUSize)
2916           Обновляет MoofInfo.NumKeyframeBytes операцией += с AccessUnit->bIsSyncSample ? AccessUnit->AUSize : 0
2918           Если (InRequest->GetType() == CurrentlyActiveTrackData->StreamType)
2920             Обновляет MoofInfo.ContentDuration операцией += с Duration
2922           Обновляет CurrentlyActiveTrackData->DurationSuccessfullyRead операцией += с Duration
2923           Записывает в LastSuccessfulFilePos значение GetCurrentOffset()
2926           Если (bIsSampleEncrypted && Decrypter.IsValid())
2928             Цикл с условием — while(!bTerminate && !HasReadBeenAborted() && (Decrypter->GetState() == ElectraCDM::ECDMState::WaitingForKey || Decrypter->GetState() == ElectraCDM::ECDMState::Idle))
2931               Вызывает FMediaRunnable::SleepMilliseconds(100)
2933             Объявляет — ElectraCDM::ECDMError DecryptResult = ElectraCDM::ECDMError::Failure;
2934             Если (Decrypter->GetState() == ElectraCDM::ECDMState::Ready)
2936               Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_Common_StreamReader)
2937               Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, Common_StreamReader)
2938               Записывает в DecryptResult значение Decrypter->DecryptInPlace((uint8*) AccessUnit->AUData, (int32) AccessUnit->AUSize, SampleEncryptionInfo)
2940             Если (DecryptResult != ElectraCDM::ECDMError::Success)
2942               Вызывает FAccessUnit::Release(AccessUnit)
2943               Записывает в AccessUnit значение nullptr
2944               Вызывает SetError(FString::Printf(TEXT("Failed to decrypt segment \"%s\" with error %d (%s)"), *RequestURL, (int32)DecryptResult, *Decrypter->GetLastErrorMessage()), INTERNAL_SEG_ERROR_FAILED_TO_DECRYPT)
2945               Вызывает LogMessage(IInfoLog::ELevel::Error, SegmentError.GetMessage())
2946               Записывает в bHasErrored значение true
2947               Записывает в bDone значение true
2948               Выходит из ближайшего цикла или switch — break;
2952         Иначе
2955           Вызывает FAccessUnit::Release(AccessUnit)
2956           Записывает в AccessUnit значение nullptr
2957           Записывает в bDone значение true
2958           Выходит из ближайшего цикла или switch — break;
2965         Если (AccessUnit)
2968           Если (CurrentlyActiveTrackData->bReadPastLastPTS)
2971             Вызывает FAccessUnit::Release(AccessUnit)
2972             Записывает в AccessUnit значение nullptr
2985         Если (AccessUnit)
2987           Вызывает CurrentlyActiveTrackData->AddAccessUnit(AccessUnit)
2988           Вызывает FAccessUnit::Release(AccessUnit)
2989           Записывает в AccessUnit значение nullptr
2993         Если (bAllowEarlyEmitting && bTimeCheckPassed)
2995           Вызывает EmitSamples(EEmitType::UntilBlocked)
2998         Записывает в CurrentlyActiveTrackData->bIsFirstInSequence значение false
2999         Операция — ++StreamTypeAUCount[stIdx]
3002       Записывает в MoofInfo.PayloadEndOffset значение LastSuccessfulFilePos
3003       Если (InRequest->Segment.bLowLatencyChunkedEncodingExpected)
3005         Вызывает DownloadStats.MovieChunkInfos.Emplace(MoveTemp(MoofInfo))
3008       Если (HasReadBeenAborted() || HasReachedEOF())
3010         Записывает в bDone значение true
3012       Иначе
3015         Если (ParseBoxCallback.Moofs[MoofIdx].MdatSize > 0)
3017           Объявляет — int64 NumExcessMdatBytes = ParseBoxCallback.Moofs[MoofIdx].MdatPos + ParseBoxCallback.Moofs[MoofIdx].MdatSize - GetCurrentOffset();
3018           Вызывает check(NumExcessMdatBytes >= 0)
3019           Если (NumExcessMdatBytes > 0)
3021             Объявляет — int64 NumSkipped = ReadData(nullptr, NumExcessMdatBytes, -1);
3022             Если (NumSkipped != NumExcessMdatBytes)
3024               Вызывает SetError(FString::Printf(TEXT("Failed to skip over %lld bytes in segment \"%s\" to reach next moof"), (long long int)NumExcessMdatBytes, *RequestURL), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
3025               Вызывает LogMessage(IInfoLog::ELevel::Error, SegmentError.GetMessage())
3026               Записывает в bHasErrored значение true
3027               Записывает в bDone значение true
3028               Выходит из ближайшего цикла или switch — break;
3033       Операция — ++MoofIdx
3035     Иначе
3038       Вызывает SetError(FString::Printf(TEXT("Failed to prepare segment \"%s\" for iterating"), *RequestURL), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
3039       Вызывает LogMessage(IInfoLog::ELevel::Error, SegmentError.GetMessage())
3040       Записывает в bHasErrored значение true
3043   Иначе
3043     Если (parseError == UEMEDIA_ERROR_END_OF_STREAM)
3045       Записывает в bDone значение true
3047     Иначе
3050       Если (!HasReadBeenAborted() && !HasErrored())
3052         Вызывает SetError(FString::Printf(TEXT("Failed to parse segment \"%s\""), *RequestURL), INTERNAL_SEG_ERROR_BAD_SEGMENT_TYPE)
3053         Вызывает LogMessage(IInfoLog::ELevel::Error, SegmentError.GetMessage())
3054         Записывает в bHasErrored значение true
3058 Возвращает HasReadBeenAborted() ? EHandleResult::Aborted : HasErrored() ? EHandleResult::Failed : bSkippedBecauseOfTimestampCheck ? EHandleResult::Skipped : EHandleResult::Finished
```

<a id="sym-446579"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMKVMedia

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 3063 · function

```
FStreamSegmentReaderCommon::FStreamHandler::EHandleResult Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMKVMedia(TSharedPtrTS<FStreamSegmentRequestCommon> InRequest)
```

Границы Ctags с фрагментами · строки 3063–3380

```
3066 Если (!InitSegmentData.IsType<TSharedPtrTS<const IParserMKV>>())
3068   Вызывает SetError(FString::Printf(TEXT("Wrong init segment type for webm/mkv media segment")), INTERNAL_SEG_ERROR_BAD_SEGMENT_TYPE)
3069   Возвращает EHandleResult::Failed
3071 Объявляет — TSharedPtrTS<const IParserMKV> InitSegment = InitSegmentData.Get<TSharedPtrTS<const IParserMKV>>();
3072 Если (!InitSegment.IsValid())
3074   Вызывает SetError(FString::Printf(TEXT("No init segment for webm/mkv media segment")), INTERNAL_SEG_ERROR_BAD_SEGMENT_TYPE)
3075   Возвращает EHandleResult::Failed
3078 Если (InitSegment->GetNumberOfTracks() <= 0)
3080   Вызывает SetError(FString::Printf(TEXT("Init segment contains no tracks")), INTERNAL_SEG_ERROR_BAD_SEGMENT_TYPE)
3081   Возвращает EHandleResult::Failed
3083 Объявляет — TSortedMap<uint64, TSharedPtrTS<FActiveTrackData>> NewTrackDataMap;
3084 Цикл — for(int32 nt=0,ntmax=InitSegment->GetNumberOfTracks(); nt<ntmax; ++nt)
3086   Объявляет — const IParserMKV::ITrack* Track = InitSegment->GetTrackByIndex(nt);
3087   Если (!Track)
3089     Переходит к следующей итерации — continue;
3091   Объявляет — FStreamCodecInformation ci = Track->GetCodecInformation();
3092   Если (ci.GetStreamType() != InRequest->GetType())
3094     Переходит к следующей итерации — continue;
3097   Объявляет — TSharedPtrTS<FActiveTrackData> td = MakeSharedTS<FActiveTrackData>();
3098   Записывает в td->StreamType значение InRequest->GetType()
3099   Записывает в td->bNeedToRecalculateDurations значение InRequest->GetType() == EStreamType::Video
3102   Вызывает check(InRequest->SourceBufferInfo[StreamTypeToArrayIndex(InRequest->GetType())].IsValid())
3103   Записывает в td->BufferSourceInfo значение MakeSharedTS<FBufferSourceInfo>(*(InRequest->SourceBufferInfo[StreamTypeToArrayIndex(InRequest->GetType())]))
3104   Записывает в td->BufferSourceInfo->PlaybackSequenceID значение InRequest->GetPlaybackSequenceID()
3106   Записывает в td->CSD значение MakeSharedTS<FAccessUnit::CodecData>()
3107   Записывает в td->CSD->ParsedInfo значение MoveTemp(ci)
3108   Записывает в td->CSD->CodecSpecificData значение Track->GetCodecSpecificData()
3109   Объявляет — FVariantValue dcr = td->CSD->ParsedInfo.GetExtras().GetValue(StreamCodecInformationOptions::DecoderConfigurationRecord);
3110   Если (dcr.IsValid() && dcr.IsType(FVariantValue::EDataType::TypeU8Array))
3112     Записывает в td->CSD->RawCSD значение dcr.GetArray()
3115   Вызывает td->CSD->ParsedInfo.SetBitrate(InRequest->CodecInfo[StreamTypeToArrayIndex(InRequest->GetType())].GetBitrate())
3116   Вызывает NewTrackDataMap.Emplace(Track->GetID(), MoveTemp(td))
3118 Если (NewTrackDataMap.Num() == 0)
3120   Вызывает SetError(FString::Printf(TEXT("Init segment contains no usable tracks")), INTERNAL_SEG_ERROR_BAD_SEGMENT_TYPE)
3121   Возвращает EHandleResult::Failed
3125 Если (NewTrackDataMap.Num() > 1)
3127   Объявляет — auto it(NewTrackDataMap.CreateConstIterator());
3128   Вызывает TrackDataMap.Add(it.Key(), it.Value())
3130 Иначе
3132   Записывает в TrackDataMap значение MoveTemp(NewTrackDataMap)
3134 Вызывает SelectPrimaryTrackData(InRequest)
3138 Если (!ReadBuffer.bIsEncrypted && InRequest->DrmMedia.DrmClient.IsValid())
3140   Вызывает check(!Decrypter.IsValid())
3141   Если (InRequest->DrmMedia.DrmClient->CreateDecrypter(Decrypter, InRequest->DrmMedia.DrmMimeType) != ElectraCDM::ECDMError::Success)
3143     Вызывает SetError(FString::Printf(TEXT("Failed to create decrypter for segment, \"%s\""), *InRequest->DrmMedia.DrmClient->GetLastErrorMessage()), INTERNAL_SEG_ERROR_FAILED_TO_DECRYPT)
3144     Возвращает EHandleResult::Failed
3150 Объявляет — TArray<uint64> TrackIDsToParse;
3151 Вызывает TrackIDsToParse.Emplace(TrackDataMap.CreateConstIterator()->Key)
3154 Объявляет — TSharedPtrTS<IParserMKV::IClusterParser> MKVParser = InitSegment->CreateClusterParser(this, TrackIDsToParse, IParserMKV::EClusterParseFlags::ClusterParseFlag_AllowFullDocument);
3157 Объявляет — bool bDone = false;
3158 Объявляет — FTimeValue TimeOffset = InRequest->PeriodStart + InRequest->AST + InRequest->AdditionalAdjustmentTime;
3159 Объявляет — bool bDoNotTruncateAtPresentationEnd = PlayerSessionService->GetOptionValue(OptionKeyDoNotTruncateAtPresentationEnd).SafeGetBool(false);
3160 Объявляет — const FString& RequestURL(InRequest->Segment.MediaURL.Url.URL);
3161 Объявляет — FTimeValue PTO(InRequest->Segment.PTO, InRequest->Segment.Timescale);
3162 Объявляет — FTimeValue EarliestPTS(InRequest->Segment.MediaLocalFirstAUTime, InRequest->Segment.Timescale, InRequest->TimestampSequenceIndex);
3163 Обновляет EarliestPTS операцией += с TimeOffset - PTO
3164 Если (InRequest->Segment.bFrameAccuracyRequired && InRequest->FrameAccurateStartTime.IsValid())
3166   Записывает в EarliestPTS значение InRequest->FrameAccurateStartTime
3168 Вызывает EarliestPTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
3169 Объявляет — FTimeValue LastPTS;
3170 Если (!bDoNotTruncateAtPresentationEnd && InRequest->Segment.MediaLocalLastAUTime != TNumericLimits<int64>::Max())
3172   Вызывает LastPTS.SetFromND(InRequest->Segment.MediaLocalLastAUTime, InRequest->Segment.Timescale, InRequest->TimestampSequenceIndex)
3173   Обновляет LastPTS операцией += с TimeOffset - PTO
3175 Иначе
3177   Вызывает LastPTS.SetToPositiveInfinity()
3179 Вызывает LastPTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
3180 Объявляет — bool bIsFirstFrame = true;
3181 Объявляет — FAccessUnit *AccessUnit = nullptr;
3182 Объявляет — auto PrepareAccessUnit = [this, &AccessUnit](int64 NumToRead) -> void* { if (!AccessUnit) { AccessUnit = FAccessUnit::Create(Parameters.MemoryProvider); AccessUnit->AUSize = NumToRead; AccessUnit->AUData = AccessUnit->AllocatePayloadBuffer(AccessUnit->AUSize); return AccessUnit->AUData; } else { void* NewBuffer = AccessUnit->AllocatePayloadBuffer(AccessUnit->AUSize + NumToRead); FMemory::Memcpy(NewBuffer, AccessUnit->AUData, AccessUnit->AUSize); void* ReadTo = AdvancePointer(NewBuffer, AccessUnit->AUSize); AccessUnit->AdoptNewPayloadBuffer(NewBuffer, AccessUnit->AUSize + NumToRead); return ReadTo; } };
3200 Цикл с условием — while(!bDone && !HasErrored() && !HasReadBeenAborted())
3202   Объявляет — IParserMKV::IClusterParser::EParseAction ParseAction = MKVParser->NextParseAction();
3203   Объявляет — const IParserMKV::IClusterParser::IAction* NextAction = MKVParser->GetAction();
3204   Если (NextAction)
3209     Объявляет — uint64 TrackID = NextAction->GetTrackID();
3210     Вызывает check(TrackDataMap.Contains(TrackID))
3212     Записывает в CurrentlyActiveTrackData значение TrackDataMap[TrackID]
3213     Вызывает check(CurrentlyActiveTrackData.IsValid())
3216   Выбор ветви — switch(ParseAction)
3218     Ветка IParserMKV::IClusterParser::EParseAction::ReadFrameData
3220       Объявляет — const IParserMKV::IClusterParser::IActionReadFrameData* Action = static_cast<const IParserMKV::IClusterParser::IActionReadFrameData*>(NextAction);
3221       Вызывает check(Action)
3222       Объявляет — int64 NumToRead = Action->GetNumBytesToRead();
3223       Объявляет — void* ReadTo = PrepareAccessUnit(NumToRead);
3224       Объявляет — int64 nr = ReadData(ReadTo, NumToRead, -1);
3225       Если (nr != NumToRead)
3227         Записывает в bHasErrored значение true
3229       Выходит из ближайшего цикла или switch — break;
3231     Ветка IParserMKV::IClusterParser::EParseAction::FrameDone
3233       Объявляет — const IParserMKV::IClusterParser::IActionFrameDone* Action = static_cast<const IParserMKV::IClusterParser::IActionFrameDone*>(NextAction);
3234       Вызывает check(Action)
3235       Если (AccessUnit)
3239         Если (bIsFirstFrame && InRequest->StreamingProtocol == FStreamSegmentRequestCommon::EStreamingProtocol::DASH)
3241           Объявляет — FTimeValue st(InRequest->Segment.Time, InRequest->Segment.Timescale, (int64)0);
3242           Если (Action->GetPTS().IsZero() && !st.IsZero())
3245             Если (Utils::AbsoluteValue(st.GetAsSeconds() - Action->GetPTS().GetAsSeconds()) >= 0.5 && !InRequest->bWarnedAboutTimescale)
3247               Записывает в InRequest->bWarnedAboutTimescale значение true
3248               Вызывает LogMessage(IInfoLog::ELevel::Verbose, FString::Printf(TEXT("Cluster timestamp is zero while MPD time says it should be %#7.4f. Using MPD time as start value, but this may cause playback problems!"), st.GetAsSeconds()))
3250             Обновляет TimeOffset операцией += с st
3253         Записывает в bIsFirstFrame значение false
3255         Записывает в AccessUnit->ESType значение InRequest->GetType()
3256         Записывает в AccessUnit->PTS значение Action->GetPTS()
3257         Обновляет AccessUnit->PTS операцией += с TimeOffset
3258         Вызывает AccessUnit->PTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
3259         Записывает в AccessUnit->DTS значение Action->GetDTS()
3260         Обновляет AccessUnit->DTS операцией += с TimeOffset
3261         Вызывает AccessUnit->DTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
3262         Записывает в AccessUnit->Duration значение Action->GetDuration()
3263         Записывает в AccessUnit->EarliestPTS значение EarliestPTS
3264         Записывает в AccessUnit->LatestPTS значение LastPTS
3266         Записывает в AccessUnit->bIsFirstInSequence значение CurrentlyActiveTrackData->bIsFirstInSequence
3267         Записывает в AccessUnit->bIsSyncSample значение Action->IsKeyFrame()
3268         Записывает в AccessUnit->bIsDummyData значение false
3269         Записывает в AccessUnit->AUCodecData значение CurrentlyActiveTrackData->CSD
3270         Записывает в AccessUnit->BufferSourceInfo значение CurrentlyActiveTrackData->BufferSourceInfo
3271         Записывает в AccessUnit->SequenceIndex значение InRequest->TimestampSequenceIndex
3274         Если (CurrentlyActiveTrackData->CSD->ParsedInfo.GetCodec4CC() == Utils::Make4CC('v','p','0','9'))
3277           Объявляет — ElectraDecodersUtil::VPxVideo::FVP9UncompressedHeader Header;
3278           Если (ElectraDecodersUtil::VPxVideo::ParseVP9UncompressedHeader(Header, AccessUnit->AUData, AccessUnit->AUSize))
3280             Записывает в AccessUnit->bIsSyncSample значение Header.IsKeyframe()
3284           Объявляет — const TMap<uint64, TArray<uint8>>& BlockAdditionalData = Action->GetBlockAdditionalData();
3285           Перебор — for(auto& badIt : BlockAdditionalData)
3287             Объявляет — auto AddDynamicBlockData = [&](const FName& InName, const TArray<uint8>& InData) -> void { if (!AccessUnit->DynamicSidebandData.IsValid()) { AccessUnit->DynamicSidebandData = MakeUnique<TMap<FName, TArray<uint8>>>(); } AccessUnit->DynamicSidebandData->Emplace(InName, InData); };
3297             Если (BlockAdditionalData.Contains(1))
3299               Вызывает AddDynamicBlockData(DynamicSidebandData::VPxAlpha, BlockAdditionalData[1])
3301             Иначе
3301               Если (BlockAdditionalData.Contains(4))
3303                 Вызывает AddDynamicBlockData(DynamicSidebandData::ITU_T_35, BlockAdditionalData[4])
3308         Иначе
3308           Если (CurrentlyActiveTrackData->CSD->ParsedInfo.GetCodec4CC() == Utils::Make4CC('v','p','0','8'))
3310             Объявляет — ElectraDecodersUtil::VPxVideo::FVP8UncompressedHeader Header;
3311             Если (ElectraDecodersUtil::VPxVideo::ParseVP8UncompressedHeader(Header, AccessUnit->AUData, AccessUnit->AUSize))
3313               Записывает в AccessUnit->bIsSyncSample значение Header.IsKeyframe()
3317         Записывает в CurrentlyActiveTrackData->bIsFirstInSequence значение false
3320         Если (!CurrentlyActiveTrackData->bReadPastLastPTS)
3322           Вызывает CurrentlyActiveTrackData->AddAccessUnit(AccessUnit)
3324         Записывает в CurrentlyActiveTrackData->DurationSuccessfullyRead значение CurrentlyActiveTrackData->LargestPTS - CurrentlyActiveTrackData->SmallestPTS + CurrentlyActiveTrackData->AverageDuration
3326       Вызывает FAccessUnit::Release(AccessUnit)
3327       Записывает в AccessUnit значение nullptr
3328       Выходит из ближайшего цикла или switch — break;
3330     Ветка IParserMKV::IClusterParser::EParseAction::SkipOver
3332       Объявляет — const IParserMKV::IClusterParser::IActionSkipOver* Action = static_cast<const IParserMKV::IClusterParser::IActionSkipOver*>(NextAction);
3333       Вызывает check(Action)
3334       Объявляет — int64 NumBytesToSkip = Action->GetNumBytesToSkip();
3335       Объявляет — int64 nr = ReadData(nullptr, NumBytesToSkip, -1);
3336       Если (nr != NumBytesToSkip)
3338         Вызывает FAccessUnit::Release(AccessUnit)
3339         Записывает в AccessUnit значение nullptr
3340         Вызывает SetError(FString::Printf(TEXT("Failed to skip over %lld bytes in segment \"%s\""), (long long int)NumBytesToSkip, *RequestURL), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
3341         Вызывает LogMessage(IInfoLog::ELevel::Error, SegmentError.GetMessage())
3342         Записывает в bHasErrored значение true
3344       Выходит из ближайшего цикла или switch — break;
3346     Ветка IParserMKV::IClusterParser::EParseAction::PrependData
3348       Объявляет — const IParserMKV::IClusterParser::IActionPrependData* Action = static_cast<const IParserMKV::IClusterParser::IActionPrependData*>(NextAction);
3349       Вызывает check(Action)
3350       Объявляет — int64 NumToRead = Action->GetPrependData().Num();
3351       Объявляет — void* ReadTo = PrepareAccessUnit(NumToRead);
3352       Вызывает FMemory::Memcpy(ReadTo, Action->GetPrependData().GetData(), Action->GetPrependData().Num())
3353       Выходит из ближайшего цикла или switch — break;
3355     Ветка IParserMKV::IClusterParser::EParseAction::DecryptData
3357       Выходит из ближайшего цикла или switch — break;
3359     Ветка IParserMKV::IClusterParser::EParseAction::EndOfData
3361       Записывает в bDone значение true
3362       Выходит из ближайшего цикла или switch — break;
3364     Ветка default
3365     Ветка IParserMKV::IClusterParser::EParseAction::Failure
3367       Записывает в bDone значение true
3368       Выходит из ближайшего цикла или switch — break;
3373   Если (bAllowEarlyEmitting)
3375     Вызывает EmitSamples(EEmitType::UntilBlocked)
3379 Возвращает HasReadBeenAborted() ? EHandleResult::Aborted : HasErrored() ? EHandleResult::Failed : EHandleResult::Finished
```

<a id="sym-446580"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMKVMedia::__anoned4040660c02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 3183 · function

```
void * Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMKVMedia::__anoned4040660c02(int64 NumToRead)
```

Лямбда AST · строки 3183–3199

```
3182 Захват лямбды — [this, &AccessUnit]
3184 Если (!AccessUnit)
3186   Записывает в AccessUnit значение FAccessUnit::Create(Parameters.MemoryProvider)
3187   Записывает в AccessUnit->AUSize значение NumToRead
3188   Записывает в AccessUnit->AUData значение AccessUnit->AllocatePayloadBuffer(AccessUnit->AUSize)
3189   Возвращает AccessUnit->AUData
3191 Иначе
3193   Объявляет — void* NewBuffer = AccessUnit->AllocatePayloadBuffer(AccessUnit->AUSize + NumToRead);
3194   Вызывает FMemory::Memcpy(NewBuffer, AccessUnit->AUData, AccessUnit->AUSize)
3195   Объявляет — void* ReadTo = AdvancePointer(NewBuffer, AccessUnit->AUSize);
3196   Вызывает AccessUnit->AdoptNewPayloadBuffer(NewBuffer, AccessUnit->AUSize + NumToRead)
3197   Возвращает ReadTo
```

<a id="sym-446581"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMKVMedia::__anoned4040660d02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 3288 · function

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMKVMedia::__anoned4040660d02(const FName& InName, const TArray<uint8>& InData)
```

Лямбда AST · строки 3288–3294

```
3287 Захват лямбды — [&]
3289 Если (!AccessUnit->DynamicSidebandData.IsValid())
3291   Записывает в AccessUnit->DynamicSidebandData значение MakeUnique<TMap<FName, TArray<uint8>>>()
3293 Вызывает AccessUnit->DynamicSidebandData->Emplace(InName, InData)
```

<a id="sym-446582"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleTSMedia

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 3382 · function

```
FStreamSegmentReaderCommon::FStreamHandler::EHandleResult Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleTSMedia(TSharedPtrTS<FStreamSegmentRequestCommon> InRequest)
```

Границы Ctags · строки 3382–3862

```
3385 Если (!InitSegmentData.IsType<FNoInitSegmentData>() && !InitSegmentData.IsType<TSharedPtrTS<const TArray<uint8>>>())
3387   Вызывает SetError(FString::Printf(TEXT("Wrong init segment type for TS media segment")), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
3388   Возвращает EHandleResult::Failed
3392 Объявляет — IParserISO13818_1::FSourceInfo SegSrcInfo;
3393 Если (InitSegmentData.IsType<TSharedPtrTS<const TArray<uint8>>>())
3395   Объявляет — TSharedPtrTS<const TArray<uint8>> InitData = InitSegmentData.Get<TSharedPtrTS<const TArray<uint8>>>();
3396   Если (InitData.IsValid() && InitData->Num())
3398     Записывает в SegSrcInfo.InitSegmentData значение InitData
3403 Объявляет — TSharedPtrTS<IParserISO13818_1> TSParser = IParserISO13818_1::CreateParser();
3404 Объявляет — IParserISO13818_1::EParserFlags ParserFlags = IParserISO13818_1::EParserFlags::ParseFlag_Default;
3405 Если (SegSrcInfo.InitSegmentData.IsValid())
3422   Обновляет ParserFlags операцией |= с IParserISO13818_1::EParserFlags::ParseFlag_IgnoreProgramStream
3424 Объявляет — IParserISO13818_1::EParseState TSParserState = TSParser->BeginParsing(PlayerSessionService, this, ParserFlags, SegSrcInfo);
3425 Если (TSParserState != IParserISO13818_1::EParseState::Continue)
3427   Вызывает SetError(FString::Printf(TEXT("Failed to initialize MPEG TS parser")), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
3428   Возвращает EHandleResult::Failed
3433 Объявляет — bool bDone = false;
3434 Объявляет — bool bHaveProgram = false;
3435 Объявляет — bool bIsFirstTimestamp = true;
3436 Объявляет — int32 StreamTypeAUCount[4] { 0,0,0,0 };
3437 Объявляет — FStreamSegmentRequestCommon::FTimestampVars::FInternal::FRollover Rollover[4];
3438 Записывает в Rollover[0] значение InRequest->TimestampVars.Internal.Rollover[0]
3439 Записывает в Rollover[1] значение InRequest->TimestampVars.Internal.Rollover[1]
3440 Записывает в Rollover[2] значение InRequest->TimestampVars.Internal.Rollover[2]
3441 Записывает в Rollover[3] значение InRequest->TimestampVars.Internal.Rollover[3]
3443 Объявляет — FTimeValue TimeOffset = InRequest->PeriodStart + InRequest->AST + InRequest->AdditionalAdjustmentTime;
3444 Объявляет — uint64 RawAdjustmentValue = InRequest->TimestampVars.Internal.RawAdjustmentValue.Get((uint64)0);
3445 Объявляет — FTimeValue TimeMappingOffset = InRequest->TimestampVars.Internal.SegmentBaseTime;
3446 Вызывает check(TimeMappingOffset.IsValid())
3448 Объявляет — bool bSkippedBecauseOfTimestampCheck = false;
3450 Объявляет — const EStreamType PrimaryStreamType = !InRequest->bIgnoreVideo ? EStreamType::Video : !InRequest->bIgnoreAudio ? EStreamType::Audio : !InRequest->bIgnoreSubtitles ? EStreamType::Subtitle : EStreamType::Unsupported;
3453 Объявляет — const int32 PrimaryStreamTypeIndex = StreamTypeToArrayIndex(PrimaryStreamType);
3455 Объявляет — bool bTimeCheckPassed = InRequest->TimestampVars.Next.bCheck == false;
3457 Объявляет — FTimeValue EarliestPTS;
3458 Вызывает EarliestPTS.SetFromHNS(InRequest->Segment.MediaLocalFirstAUTime)
3459 Если (InRequest->Segment.bFrameAccuracyRequired && InRequest->FrameAccurateStartTime.IsValid())
3461   Записывает в EarliestPTS значение InRequest->FrameAccurateStartTime
3463 Вызывает EarliestPTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
3464 Объявляет — FTimeValue LatestPTS;
3465 Если (InRequest->Segment.MediaLocalLastAUTime != TNumericLimits<int64>::Max())
3467   Вызывает LatestPTS.SetFromHNS(InRequest->Segment.MediaLocalLastAUTime)
3469 Иначе
3471   Вызывает LatestPTS.SetToPositiveInfinity()
3473 Вызывает LatestPTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
3475 Цикл с условием — while(!bDone && !HasErrored() && !HasReadBeenAborted())
3477   Записывает в TSParserState значение TSParser->Parse(PlayerSessionService, this)
3478   Если (TSParserState == IParserISO13818_1::EParseState::Continue)
3482   Иначе
3482     Если (TSParserState == IParserISO13818_1::EParseState::NewProgram)
3486       Если (bHaveProgram)
3488         Вызывает SetError(FString::Printf(TEXT("Found an unsupported mid-segment program change.")), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
3489         Возвращает EHandleResult::Failed
3491       Записывает в bHaveProgram значение true
3493       Объявляет — TSharedPtrTS<const IParserISO13818_1::FProgramTable> PrgTbl = TSParser->GetCurrentProgramTable();
3494       Если (!PrgTbl.IsValid())
3496         Вызывает SetError(FString::Printf(TEXT("Internal MPEG TS parser error. Supposed new program is empty.")), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
3497         Возвращает EHandleResult::Failed
3500       Если (PrgTbl->ProgramTable.Num() != 1)
3502         Вызывает SetError(FString::Printf(TEXT("The MPEG TS segment must carry a single program only, not %d."), PrgTbl->ProgramTable.Num()), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
3503         Возвращает EHandleResult::Failed
3506       Объявляет — int32 ProgramId = PrgTbl->ProgramTable.CreateConstIterator()->Key;
3507       Объявляет — const IParserISO13818_1::FProgramStream& ProgramStream = PrgTbl->ProgramTable[ProgramId];
3508       Объявляет — TArray<int32> SelectedPIDs;
3509       Объявляет — TSortedMap<uint64, TSharedPtrTS<FActiveTrackData>> NewTrackDataMap;
3512       Объявляет — bool bHaveVideo = false;
3513       Объявляет — bool bHaveAudio = false;
3514       Перебор — for(auto& StreamIterator : ProgramStream.StreamTable)
3516         Выбор ветви — switch(StreamIterator.Value.StreamType)
3519           Ветка 0x03
3520           Ветка 0x0f
3522             Если (!InRequest->bIgnoreAudio && !bHaveAudio)
3524               Вызывает SelectedPIDs.Add(StreamIterator.Key)
3526               Объявляет — TSharedPtrTS<FActiveTrackData> td = MakeSharedTS<FActiveTrackData>();
3527               Записывает в td->StreamType значение EStreamType::Audio
3528               Записывает в td->bNeedToRecalculateDurations значение true
3529               Вызывает check(InRequest->SourceBufferInfo[StreamTypeToArrayIndex(EStreamType::Audio)].IsValid())
3530               Записывает в td->BufferSourceInfo значение MakeSharedTS<FBufferSourceInfo>(*(InRequest->SourceBufferInfo[StreamTypeToArrayIndex(EStreamType::Audio)]))
3531               Записывает в td->BufferSourceInfo->PlaybackSequenceID значение InRequest->GetPlaybackSequenceID()
3532               Вызывает NewTrackDataMap.Emplace(StreamIterator.Key, MoveTemp(td))
3534               Записывает в bHaveAudio значение true
3536             Выходит из ближайшего цикла или switch — break;
3539           Ветка 0x1b
3540           Ветка 0x24
3542             Если (!InRequest->bIgnoreVideo && !bHaveVideo)
3544               Вызывает SelectedPIDs.Add(StreamIterator.Key)
3546               Объявляет — TSharedPtrTS<FActiveTrackData> td = MakeSharedTS<FActiveTrackData>();
3547               Записывает в td->StreamType значение EStreamType::Video
3548               Записывает в td->bNeedToRecalculateDurations значение true
3549               Вызывает check(InRequest->SourceBufferInfo[StreamTypeToArrayIndex(EStreamType::Video)].IsValid())
3550               Записывает в td->BufferSourceInfo значение MakeSharedTS<FBufferSourceInfo>(*(InRequest->SourceBufferInfo[StreamTypeToArrayIndex(EStreamType::Video)]))
3551               Записывает в td->BufferSourceInfo->PlaybackSequenceID значение InRequest->GetPlaybackSequenceID()
3552               Вызывает NewTrackDataMap.Emplace(StreamIterator.Key, MoveTemp(td))
3554               Записывает в bHaveVideo значение true
3556             Выходит из ближайшего цикла или switch — break;
3558           Ветка default
3560             Выходит из ближайшего цикла или switch — break;
3565       Вызывает TSParser->SelectProgramStreams(ProgramId, SelectedPIDs)
3566       Записывает в TrackDataMap значение MoveTemp(NewTrackDataMap)
3567       Вызывает SelectPrimaryTrackData(InRequest)
3569     Иначе
3569       Если (TSParserState == IParserISO13818_1::EParseState::HavePESPacket)
3571         Объявляет — TArray<IParserISO13818_1::FESPacket> PESPackets;
3572         Объявляет — TSharedPtrTS<IParserISO13818_1::FPESData> PESPacket = TSParser->GetPESPacket();
3573         Если (!PESPacket.IsValid())
3575           Вызывает SetError(FString::Printf(TEXT("Internal MPEG TS parser error. Supposed PES packet is empty.")), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
3576           Возвращает EHandleResult::Failed
3578         Объявляет — const int32 PESPID = PESPacket->PID;
3579         Если (!TrackDataMap.Contains(PESPID))
3581           Вызывает SetError(FString::Printf(TEXT("Internal MPEG TS parser error. Got PES packet for PID %d that is not selected."), PESPID), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
3582           Возвращает EHandleResult::Failed
3586         Записывает в CurrentlyActiveTrackData значение TrackDataMap[PESPID]
3587         Объявляет — const int32 stIdx = StreamTypeToArrayIndex(CurrentlyActiveTrackData->StreamType);
3590         Если (TSParser->ParsePESPacket(PESPackets, PESPacket) != IParserISO13818_1::EPESPacketResult::Ok)
3592           Вызывает SetError(FString::Printf(TEXT("PES packet error in PID %d"), PESPacket->PID), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
3593           Возвращает EHandleResult::Failed
3597         Объявляет — FTimeValue PTS;
3598         Объявляет — FTimeValue DTS;
3599         Цикл — for(int32 nPkt=0; nPkt<PESPackets.Num(); ++nPkt)
3601           Объявляет — const IParserISO13818_1::FESPacket& pp(PESPackets[nPkt]);
3602           Если (nPkt == 0)
3604             Объявляет — const uint64 MaxTimestamp = 1ULL << 33U;
3605             Объявляет — const uint64 HalfMaxTimestamp = 1ULL << 32U;
3606             Вызывает check(pp.PTS.IsSet())
3607             Объявляет — uint64 PTS90k = pp.PTS.GetValue();
3608             Объявляет — uint64 DTS90k = pp.DTS.Get(PTS90k);
3611             Обновляет PTS90k операцией += с Rollover[stIdx].RawPTSOffset
3612             Обновляет DTS90k операцией += с Rollover[stIdx].RawDTSOffset
3614             Объявляет — int64 EffectivePTS90k = (int64) PTS90k;
3615             Объявляет — int64 EffectiveDTS90k = (int64) DTS90k;
3618             Если (EffectiveDTS90k > EffectivePTS90k && Utils::AbsoluteValue(EffectiveDTS90k - EffectivePTS90k) > (int64)HalfMaxTimestamp)
3622               Обновляет EffectiveDTS90k операцией -= с (int64)MaxTimestamp
3626             Если (Utils::AbsoluteValue(EffectiveDTS90k - EffectivePTS90k) > 90000)
3628               Вызывает UE_LOGF(LogElectraPlayer, Verbose, "Large DTS to PTS discrepancy of %.4f seconds detected", (EffectiveDTS90k - EffectivePTS90k)/90000.0)
3632             Если (StreamTypeAUCount[stIdx] == 0)
3634               Записывает в CurrentlyActiveTrackData->PrevPTS90k значение EffectivePTS90k
3635               Записывает в CurrentlyActiveTrackData->PrevDTS90k значение EffectiveDTS90k
3638             Если (EffectiveDTS90k + (int64)HalfMaxTimestamp < (int64)CurrentlyActiveTrackData->PrevDTS90k)
3640               Вызывает UE_LOGF(LogElectraPlayer, Log, "DTS rollover detected: %lld -> %lld", (long long int) EffectiveDTS90k-(int64)Rollover[stIdx].RawDTSOffset, (long long int) CurrentlyActiveTrackData->PrevDTS90k-(int64)Rollover[stIdx].RawDTSOffset)
3641               Обновляет Rollover[stIdx].RawDTSOffset операцией += с MaxTimestamp
3642               Обновляет EffectiveDTS90k операцией += с (int64) MaxTimestamp
3644             Если (EffectivePTS90k + (int64)HalfMaxTimestamp < (int64)CurrentlyActiveTrackData->PrevPTS90k)
3646               Вызывает UE_LOGF(LogElectraPlayer, Log, "PTS rollover detected: %lld -> %lld", (long long int) EffectivePTS90k-(int64)Rollover[stIdx].RawPTSOffset, (long long int) CurrentlyActiveTrackData->PrevPTS90k-(int64)Rollover[stIdx].RawPTSOffset)
3647               Обновляет Rollover[stIdx].RawPTSOffset операцией += с MaxTimestamp
3648               Обновляет EffectivePTS90k операцией += с (int64) MaxTimestamp
3650             Записывает в CurrentlyActiveTrackData->PrevPTS90k значение EffectivePTS90k
3651             Записывает в CurrentlyActiveTrackData->PrevDTS90k значение EffectiveDTS90k
3654             Если (bIsFirstTimestamp)
3656               Если (InRequest->TimestampVars.bGetAndAdjustByFirstTimestamp)
3658                 Вызывает InRequest->TimestampVars.Internal.SegmentBaseTime.SetFromHNS(InRequest->Segment.Time)
3659                 Записывает в TimeMappingOffset значение InRequest->TimestampVars.Internal.SegmentBaseTime
3661                 Вызывает check(EffectivePTS90k >= 0)
3662                 Записывает в InRequest->TimestampVars.Internal.RawAdjustmentValue значение EffectivePTS90k
3663                 Записывает в RawAdjustmentValue значение EffectivePTS90k
3665               Записывает в bIsFirstTimestamp значение false
3668             Обновляет EffectivePTS90k операцией -= с RawAdjustmentValue
3669             Обновляет EffectiveDTS90k операцией -= с RawAdjustmentValue
3671             Вызывает PTS.SetFrom90kHz(EffectivePTS90k)
3672             Вызывает DTS.SetFrom90kHz(EffectiveDTS90k)
3675             Если (!InRequest->TimestampVars.Local.First[stIdx].IsValid())
3677               Записывает в InRequest->TimestampVars.Local.First[stIdx] значение DTS
3679             Если (stIdx == PrimaryStreamTypeIndex)
3681               Если (StreamTypeAUCount[stIdx] == 0)
3685                 Если (InRequest->TimestampVars.Next.bCheck)
3687                   Если (InRequest->TimestampVars.Next.ExpectedLargerThan[stIdx].IsValid() && InRequest->TimestampVars.Local.First[stIdx] <= InRequest->TimestampVars.Next.ExpectedLargerThan[stIdx])
3689                     Записывает в bDone значение true
3690                     Записывает в InRequest->TimestampVars.Next.bFailed значение true
3691                     Записывает в bSkippedBecauseOfTimestampCheck значение true
3692                     Выходит из ближайшего цикла или switch — break;
3695                 Записывает в bTimeCheckPassed значение true
3697                 Вызывает InRequest->FirstTimestampReceivedDelegate.ExecuteIfBound(InRequest)
3701             Обновляет PTS операцией += с TimeMappingOffset
3702             Обновляет DTS операцией += с TimeMappingOffset
3706           Если (!CurrentlyActiveTrackData->CSD.IsValid())
3710             Если (!pp.CSD.IsValid() || pp.CSD->IsEmpty())
3713               Переходит к следующей итерации — continue;
3715             Записывает в CurrentlyActiveTrackData->CSD значение MakeSharedTS<FAccessUnit::CodecData>()
3716             Если (!TSParser->ParseCSD(CurrentlyActiveTrackData->CSD->ParsedInfo, pp))
3718               Вызывает SetError(FString::Printf(TEXT("Failed to parse the CSD for PES packet stream type %d in PID %d"), PESPacket->StreamType, PESPacket->PID), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
3719               Возвращает EHandleResult::Failed
3721             Записывает в CurrentlyActiveTrackData->CSD->CodecSpecificData значение CurrentlyActiveTrackData->CSD->ParsedInfo.GetCodecSpecificData()
3722             Вызывает CurrentlyActiveTrackData->CSD->ParsedInfo.SetBitrate(InRequest->CodecInfo[StreamTypeToArrayIndex(CurrentlyActiveTrackData->StreamType)].GetBitrate())
3725             Если (CurrentlyActiveTrackData->CSD->ParsedInfo.IsAudioCodec())
3727               Объявляет — int32 ns = (int32) CurrentlyActiveTrackData->CSD->ParsedInfo.GetExtras().GetValue(StreamCodecInformationOptions::SamplesPerBlock).SafeGetInt64(0);
3728               Объявляет — uint32 sr = (uint32) CurrentlyActiveTrackData->CSD->ParsedInfo.GetSamplingRate();
3729               Если (ns && sr)
3731                 Вызывает CurrentlyActiveTrackData->DefaultDurationFromCSD.SetFromND(ns, sr)
3733               Иначе
3735                 Вызывает CurrentlyActiveTrackData->DefaultDurationFromCSD.SetFromND(1024, 48000)
3738             Иначе
3738               Если (CurrentlyActiveTrackData->CSD->ParsedInfo.IsVideoCodec())
3740                 Объявляет — FTimeFraction fr(CurrentlyActiveTrackData->CSD->ParsedInfo.GetFrameRate());
3741                 Если (fr.IsValid() && fr.GetNumerator())
3743                   Вызывает CurrentlyActiveTrackData->DefaultDurationFromCSD.SetFromND((int64)fr.GetDenominator(), (uint32)fr.GetNumerator())
3745                 Иначе
3747                   Вызывает CurrentlyActiveTrackData->DefaultDurationFromCSD.SetFromND(1, 30)
3750                 Если (CurrentlyActiveTrackData->CSD->ParsedInfo.GetCodec() == FStreamCodecInformation::ECodec::H264 && CurrentlyActiveTrackData->CSD->RawCSD.IsEmpty())
3753                   Объявляет — ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord dcr;
3754                   Если (dcr.CreateFromCodecSpecificData(CurrentlyActiveTrackData->CSD->CodecSpecificData))
3756                     Записывает в CurrentlyActiveTrackData->CSD->RawCSD значение dcr.GetRawData()
3758                   Иначе
3760                     Вызывает SetError(FString::Printf(TEXT("Failed to create the H.264 decoder configuration record from the inband CSD")), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
3761                     Возвращает EHandleResult::Failed
3764                 Иначе
3764                   Если (CurrentlyActiveTrackData->CSD->ParsedInfo.GetCodec() == FStreamCodecInformation::ECodec::H265 && CurrentlyActiveTrackData->CSD->RawCSD.IsEmpty())
3767                     Объявляет — ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord dcr;
3768                     Если (dcr.CreateFromCodecSpecificData(CurrentlyActiveTrackData->CSD->CodecSpecificData))
3770                       Записывает в CurrentlyActiveTrackData->CSD->RawCSD значение dcr.GetRawData()
3772                     Иначе
3774                       Вызывает SetError(FString::Printf(TEXT("Failed to create the H.265 decoder configuration record from the inband CSD")), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
3775                       Возвращает EHandleResult::Failed
3779               Иначе
3781                 Вызывает CurrentlyActiveTrackData->DefaultDurationFromCSD.SetFromND(1, 60)
3786           Объявляет — FAccessUnit *AccessUnit = FAccessUnit::Create(Parameters.MemoryProvider);
3787           Записывает в AccessUnit->AUSize значение pp.Data->Num()
3788           Записывает в AccessUnit->AUData значение AccessUnit->AllocatePayloadBuffer(AccessUnit->AUSize)
3789           Вызывает FMemory::Memcpy(AccessUnit->AUData, pp.Data->GetData(), pp.Data->Num())
3790           Записывает в AccessUnit->ESType значение CurrentlyActiveTrackData->StreamType
3791           Записывает в AccessUnit->PTS значение PTS
3792           Обновляет AccessUnit->PTS операцией += с TimeOffset
3793           Вызывает AccessUnit->PTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
3794           Записывает в AccessUnit->DTS значение DTS
3795           Обновляет AccessUnit->DTS операцией += с TimeOffset
3796           Вызывает AccessUnit->DTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
3797           Записывает в AccessUnit->Duration значение CurrentlyActiveTrackData->DefaultDurationFromCSD
3798           Записывает в AccessUnit->EarliestPTS значение EarliestPTS
3799           Записывает в AccessUnit->LatestPTS значение LatestPTS
3800           Записывает в AccessUnit->bIsFirstInSequence значение CurrentlyActiveTrackData->bIsFirstInSequence
3801           Записывает в AccessUnit->bIsSyncSample значение pp.bIsSyncFrame
3802           Записывает в AccessUnit->bIsDummyData значение false
3803           Записывает в AccessUnit->AUCodecData значение CurrentlyActiveTrackData->CSD
3804           Записывает в AccessUnit->BufferSourceInfo значение CurrentlyActiveTrackData->BufferSourceInfo
3805           Записывает в AccessUnit->SequenceIndex значение InRequest->TimestampSequenceIndex
3807           Обновляет PTS операцией += с AccessUnit->Duration
3808           Обновляет DTS операцией += с AccessUnit->Duration
3809           Записывает в CurrentlyActiveTrackData->bIsFirstInSequence значение false
3812           Если (!CurrentlyActiveTrackData->bReadPastLastPTS)
3814             Вызывает CurrentlyActiveTrackData->AddAccessUnit(AccessUnit)
3816           Записывает в CurrentlyActiveTrackData->DurationSuccessfullyRead значение CurrentlyActiveTrackData->LargestPTS - CurrentlyActiveTrackData->SmallestPTS + CurrentlyActiveTrackData->AverageDuration
3818           Вызывает FAccessUnit::Release(AccessUnit)
3819           Записывает в AccessUnit значение nullptr
3821           Операция — ++StreamTypeAUCount[stIdx]
3824       Иначе
3824         Если (TSParserState == IParserISO13818_1::EParseState::EOS)
3826           Записывает в bDone значение true
3828         Иначе
3828           Если (TSParserState == IParserISO13818_1::EParseState::ReadError)
3832             Записывает в bDone значение true
3834           Иначе
3834             Если (TSParserState == IParserISO13818_1::EParseState::Failed)
3836               Записывает в SegmentError значение TSParser->GetLastError()
3837               Записывает в bHasErrored значение true
3838               Возвращает EHandleResult::Failed
3840             Иначе
3842               Вызывает unimplemented()
3843               Вызывает SetError(FString::Printf(TEXT("Internal MPEG TS parser error %d"), (int32)TSParserState), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
3844               Возвращает EHandleResult::Failed
3848   Если (bAllowEarlyEmitting && bTimeCheckPassed)
3850     Вызывает EmitSamples(EEmitType::UntilBlocked)
3854 Записывает в InRequest->TimestampVars.Internal.Rollover[0] значение Rollover[0]
3855 Записывает в InRequest->TimestampVars.Internal.Rollover[1] значение Rollover[1]
3856 Записывает в InRequest->TimestampVars.Internal.Rollover[2] значение Rollover[2]
3857 Записывает в InRequest->TimestampVars.Internal.Rollover[3] значение Rollover[3]
3859 Возвращает HasReadBeenAborted() ? EHandleResult::Aborted : HasErrored() ? EHandleResult::Failed : bSkippedBecauseOfTimestampCheck ? EHandleResult::Skipped : EHandleResult::Finished
```

<a id="sym-446583"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleID3RawMedia

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 3864 · function

```
FStreamSegmentReaderCommon::FStreamHandler::EHandleResult Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleID3RawMedia(TSharedPtrTS<FStreamSegmentRequestCommon> InRequest,int32 InID3HeaderSize)
```

Границы Ctags с фрагментами · строки 3864–4276

```
3867 Если (InRequest->GetType() != EStreamType::Audio)
3869   Вызывает SetError(FString::Printf(TEXT("Raw ID3 streams are expected to be used for audio only")), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
3870   Записывает в bHasErrored значение true
3871   Возвращает EHandleResult::Failed
3874 Объявляет — bool bSkippedBecauseOfTimestampCheck = false;
3876 Объявляет — TArray<uint8> ID3HeaderData;
3877 Вызывает ID3HeaderData.SetNumUninitialized(InID3HeaderSize)
3878 Объявляет — int64 NumRead = ReadData(ID3HeaderData.GetData(), InID3HeaderSize, -1);
3879 Объявляет — TSharedPtrTS<MPEG::FID3V2Metadata> ID3Header = MakeSharedTS<MPEG::FID3V2Metadata>();
3880 Если (NumRead == InID3HeaderSize)
3882   Если (!ID3Header->Parse(ID3HeaderData.GetData(), InID3HeaderSize))
3884     Вызывает SetError(FString::Printf(TEXT("Failed to parse ID3 header")), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
3885     Записывает в bHasErrored значение true
3886     Возвращает EHandleResult::Failed
3889   Объявляет — uint64 FirstPTS90k = 0;
3891   Если (InRequest->StreamingProtocol != FStreamSegmentRequestCommon::EStreamingProtocol::HLS)
3893     Вызывает SetError(FString::Printf(TEXT("Packed audio is currently only permitted with HLS")), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
3894     Записывает в bHasErrored значение true
3895     Возвращает EHandleResult::Failed
3897   Иначе
3899     Объявляет — const MPEG::FID3V2Metadata::FItem* ApplePrivate = ID3Header->GetPrivateItems().FindByPredicate([](const MPEG::FID3V2Metadata::FItem& Item) { return Item.MimeType.Equals(TEXT("com.apple.streaming.transportStreamTimestamp")); });
3900     Если (!ApplePrivate)
3902       Вызывает SetError(FString::Printf(TEXT("HLS packed audio requires ID3 'PRIV' tag")), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
3903       Записывает в bHasErrored значение true
3904       Возвращает EHandleResult::Failed
3906     Если (ApplePrivate->Value.GetType() != EVariantTypes::ByteArray || ApplePrivate->Value.GetValue<TArray<uint8>>().Num() != 8)
3908       Вызывает SetError(FString::Printf(TEXT("Bad HLS packed audio ID3 'PRIV' tag content")), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
3909       Записывает в bHasErrored значение true
3910       Возвращает EHandleResult::Failed
3912     Объявляет — const TArray<uint8>& PTSData(ApplePrivate->Value.GetValue<TArray<uint8>>());
3913     Перебор — for(auto& ptsIt : PTSData)
3915       Обновляет FirstPTS90k операцией <<= с 8U
3916       Обновляет FirstPTS90k операцией |= с ptsIt
3921   Объявляет — FString ContentType = HTTPRequest->ConnectionInfo.ContentType;
3922   Операция — enum class EPackedAudioFormat { Unknown, Mpeg123, AAC }
3928   Объявляет — EPackedAudioFormat PackedAudioFormat = EPackedAudioFormat::Unknown;
3929   Если (ContentType.Equals(TEXT("audio/mpeg"), ESearchCase::IgnoreCase))
3931     Записывает в PackedAudioFormat значение EPackedAudioFormat::Mpeg123
3933   Иначе
3933     Если (ContentType.Equals(TEXT("audio/aac"), ESearchCase::IgnoreCase) || ContentType.Equals(TEXT("audio/x-aac"), ESearchCase::IgnoreCase))
3936       Записывает в PackedAudioFormat значение EPackedAudioFormat::AAC
3943   Если (PackedAudioFormat == EPackedAudioFormat::Unknown)
3945     Вызывает SetError(FString::Printf(TEXT("Unsupported packed audio type or unsupported MIME type returned by server ('%s')"), *ContentType), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
3946     Записывает в bHasErrored значение true
3947     Возвращает EHandleResult::Failed
3951   Объявляет — TSortedMap<uint64, TSharedPtrTS<FActiveTrackData>> NewTrackDataMap;
3952   Объявляет — TSharedPtrTS<FActiveTrackData> td = MakeSharedTS<FActiveTrackData>();
3953   Записывает в td->StreamType значение EStreamType::Audio
3954   Записывает в td->bNeedToRecalculateDurations значение false
3955   Вызывает check(InRequest->SourceBufferInfo[StreamTypeToArrayIndex(EStreamType::Audio)].IsValid())
3956   Записывает в td->BufferSourceInfo значение MakeSharedTS<FBufferSourceInfo>(*(InRequest->SourceBufferInfo[StreamTypeToArrayIndex(EStreamType::Audio)]))
3957   Записывает в td->BufferSourceInfo->PlaybackSequenceID значение InRequest->GetPlaybackSequenceID()
3958   Вызывает NewTrackDataMap.Emplace(0, MoveTemp(td))
3959   Записывает в TrackDataMap значение MoveTemp(NewTrackDataMap)
3960   Записывает в CurrentlyActiveTrackData значение TrackDataMap[0]
3961   Вызывает SelectPrimaryTrackData(InRequest)
3964   Объявляет — auto GetUINT32BE = [](const uint8* InData) -> uint32 { return (static_cast<uint32>(InData[0]) << 24) | (static_cast<uint32>(InData[1]) << 16) | (static_cast<uint32>(InData[2]) << 8) | static_cast<uint32>(InData[3]); };
3968   Объявляет — FTimeValue TimeOffset = InRequest->PeriodStart + InRequest->AST + InRequest->AdditionalAdjustmentTime;
3969   Объявляет — const int32 kNumProbeBytesNeeded = 16;
3970   Объявляет — uint8 ProbeBytes[kNumProbeBytesNeeded];
3971   Объявляет — bool bDone = false;
3972   Объявляет — int32 nPkt = 0;
3973   Объявляет — FTimeValue PTS;
3974   Объявляет — uint64 RawAdjustmentValue = InRequest->TimestampVars.Internal.RawAdjustmentValue.Get((uint64)0);
3975   Объявляет — FTimeValue TimeMappingOffset = InRequest->TimestampVars.Internal.SegmentBaseTime;
3976   Вызывает check(TimeMappingOffset.IsValid())
3977   Объявляет — const int32 stIdx = StreamTypeToArrayIndex(CurrentlyActiveTrackData->StreamType);
3978   Объявляет — bool bTimeCheckPassed = InRequest->TimestampVars.Next.bCheck == false;
3980   Объявляет — FTimeValue EarliestPTS;
3981   Вызывает EarliestPTS.SetFromHNS(InRequest->Segment.MediaLocalFirstAUTime)
3982   Если (InRequest->Segment.bFrameAccuracyRequired && InRequest->FrameAccurateStartTime.IsValid())
3984     Записывает в EarliestPTS значение InRequest->FrameAccurateStartTime
3986   Вызывает EarliestPTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
3987   Объявляет — FTimeValue LatestPTS;
3988   Если (InRequest->Segment.MediaLocalLastAUTime != TNumericLimits<int64>::Max())
3990     Вызывает LatestPTS.SetFromHNS(InRequest->Segment.MediaLocalLastAUTime)
3992   Иначе
3994     Вызывает LatestPTS.SetToPositiveInfinity()
3996   Вызывает LatestPTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
3998   Цикл с условием — while(!bDone && !HasErrored() && !HasReadBeenAborted())
4002     Объявляет — bool bContinue = true;
4003     Цикл с условием — while(!ReadBuffer.WaitUntilSizeAvailable(ReadBuffer.ParsePos + kNumProbeBytesNeeded, 1000*20))
4005       Если (HasErrored() || HasReadBeenAborted())
4007         Записывает в bContinue значение false
4008         Записывает в bDone значение true
4009         Выходит из ближайшего цикла или switch — break;
4012     Если (bContinue)
4014       Объявляет — FScopeLock ProbeBufferLock(ReadBuffer.GetLock());
4015       Объявляет — const uint8* MediaDataPtr = ReadBuffer.GetLinearReadData();
4016       Если (ReadBuffer.GetLinearReadSize() >= ReadBuffer.ParsePos + kNumProbeBytesNeeded)
4018         Вызывает FMemory::Memcpy(ProbeBytes, ReadBuffer.GetLinearReadData() + ReadBuffer.ParsePos, kNumProbeBytesNeeded)
4020       Иначе
4023         Записывает в bContinue значение false
4024         Записывает в bDone значение true
4027     Если (bContinue)
4029       Объявляет — int32 PayloadPacketSize = 0;
4030       Объявляет — int32 PayloadSkipSize = 0;
4031       Если (PackedAudioFormat == EPackedAudioFormat::Mpeg123)
4033         Объявляет — const uint32 HeaderValue = GetUINT32BE(ProbeBytes);
4034         Если (!ElectraDecodersUtil::MPEG::UtilsMPEG123::HasValidSync(HeaderValue))
4036           Вызывает SetError(FString::Printf(TEXT("Packed MPEG audio data does not have expected sync word")), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
4037           Записывает в bHasErrored значение true
4038           Возвращает EHandleResult::Failed
4040         Записывает в PayloadPacketSize значение ElectraDecodersUtil::MPEG::UtilsMPEG123::GetFrameSize(HeaderValue)
4043         Если (!CurrentlyActiveTrackData->CSD.IsValid())
4045           Записывает в CurrentlyActiveTrackData->CSD значение MakeSharedTS<FAccessUnit::CodecData>()
4046           Объявляет — FStreamCodecInformation& ci = CurrentlyActiveTrackData->CSD->ParsedInfo;
4048           Объявляет — const int32 FrameSize = ElectraDecodersUtil::MPEG::UtilsMPEG123::GetSamplesPerFrame(HeaderValue);
4049           Объявляет — const int32 SampleRate = ElectraDecodersUtil::MPEG::UtilsMPEG123::GetSamplingRate(HeaderValue);
4050           Вызывает ci.SetStreamType(EStreamType::Audio)
4051           Вызывает ci.SetMimeType(TEXT("audio/mpeg"))
4052           Вызывает ci.SetCodec(FStreamCodecInformation::ECodec::Audio4CC)
4053           Вызывает ci.SetCodec4CC(Utils::Make4CC('m','p','g','a'))
4054           Вызывает ci.SetProfile(ElectraDecodersUtil::MPEG::UtilsMPEG123::GetVersion(HeaderValue))
4055           Вызывает ci.SetProfileLevel(ElectraDecodersUtil::MPEG::UtilsMPEG123::GetLayer(HeaderValue))
4056           Вызывает ci.SetCodecSpecifierRFC6381(TEXT("mp4a.6b"))
4057           Вызывает ci.SetSamplingRate(SampleRate)
4058           Вызывает ci.SetNumberOfChannels(ElectraDecodersUtil::MPEG::UtilsMPEG123::GetChannelCount(HeaderValue))
4059           Вызывает ci.GetExtras().Set(StreamCodecInformationOptions::SamplesPerBlock, FVariantValue((int64)FrameSize))
4060           Вызывает ci.SetBitrate(InRequest->CodecInfo[stIdx].GetBitrate())
4061           Вызывает CurrentlyActiveTrackData->DefaultDurationFromCSD.SetFromND(FrameSize, SampleRate)
4064       Иначе
4064         Если (PackedAudioFormat == EPackedAudioFormat::AAC)
4066           Если (!(ProbeBytes[0] == 0xff && (ProbeBytes[1] & 0xf0) == 0xf0))
4068             Вызывает SetError(FString::Printf(TEXT("Packed MPEG audio data does not have expected sync word")), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
4069             Записывает в bHasErrored значение true
4070             Возвращает EHandleResult::Failed
4073           Объявляет — FBitstreamReader br(ProbeBytes, kNumProbeBytesNeeded);
4074           Вызывает br.SkipBits(12)
4075           Объявляет — const uint32 mpeg_version = br.GetBits(1);
4076           Объявляет — const uint32 layer = br.GetBits(2);
4077           Объявляет — const uint32 prot_absent = br.GetBits(1);
4078           Объявляет — const uint32 profile = br.GetBits(2);
4079           Объявляет — const uint32 sampling_frequency_index = br.GetBits(4);
4080           Объявляет — const uint32 private_bit = br.GetBits(1);
4081           Объявляет — const uint32 channel_configuration = br.GetBits(3);
4082           Объявляет — const uint32 originalty = br.GetBits(1);
4083           Объявляет — const uint32 home = br.GetBits(1);
4084           Объявляет — const uint32 copyright_id = br.GetBits(1);
4085           Объявляет — const uint32 copyright_id_start = br.GetBits(1);
4086           Объявляет — const uint32 frame_length = br.GetBits(13);
4087           Объявляет — const uint32 buffer_fullness = br.GetBits(11);
4088           Объявляет — const uint32 num_frames = br.GetBits(2);
4089           Объявляет — const uint32 crc = prot_absent ? 0 : br.GetBits(16);
4090           Объявляет — const int32 FrameSize = frame_length - (prot_absent ? 7 : 9);
4091           Если (num_frames > 0)
4093             Вызывает SetError(FString::Printf(TEXT("Multiple RDBs in ADTS frame is not supported!")), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
4094             Записывает в bHasErrored значение true
4095             Возвращает EHandleResult::Failed
4097           Если (channel_configuration == 0)
4099             Вызывает SetError(FString::Printf(TEXT("Channel configuration 0 is not supported!")), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
4100             Записывает в bHasErrored значение true
4101             Возвращает EHandleResult::Failed
4104           Записывает в PayloadPacketSize значение FrameSize
4105           Записывает в PayloadSkipSize значение frame_length - FrameSize
4108           Если (!CurrentlyActiveTrackData->CSD.IsValid())
4110             Записывает в CurrentlyActiveTrackData->CSD значение MakeSharedTS<FAccessUnit::CodecData>()
4111             Объявляет — FStreamCodecInformation& ci = CurrentlyActiveTrackData->CSD->ParsedInfo;
4113             Вызывает CurrentlyActiveTrackData->CSD->CodecSpecificData.SetNumUninitialized(2)
4114             Объявляет — uint32 csd = (profile + 1) << 11;
4115             Обновляет csd операцией |= с sampling_frequency_index << 7
4116             Обновляет csd операцией |= с channel_configuration << 3
4117             Записывает в CurrentlyActiveTrackData->CSD->CodecSpecificData[0] значение (uint8)(csd >> 8)
4118             Записывает в CurrentlyActiveTrackData->CSD->CodecSpecificData[1] значение (uint8)(csd & 255)
4120             Объявляет — ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord AudioSpecificConfig;
4121             Вызывает AudioSpecificConfig.ParseFrom(CurrentlyActiveTrackData->CSD->CodecSpecificData.GetData(), CurrentlyActiveTrackData->CSD->CodecSpecificData.Num())
4122             Вызывает ci.SetStreamType(EStreamType::Audio)
4123             Вызывает ci.SetMimeType(TEXT("audio/mp4"))
4124             Вызывает ci.SetCodec(FStreamCodecInformation::ECodec::AAC)
4125             Вызывает ci.SetCodecSpecificData(AudioSpecificConfig.GetCodecSpecificData())
4126             Вызывает ci.SetCodecSpecifierRFC6381(FString::Printf(TEXT("mp4a.40.%d"), AudioSpecificConfig.ExtAOT ? AudioSpecificConfig.ExtAOT : AudioSpecificConfig.AOT))
4127             Вызывает ci.SetSamplingRate(AudioSpecificConfig.ExtSamplingFrequency ? AudioSpecificConfig.ExtSamplingFrequency : AudioSpecificConfig.SamplingRate)
4128             Вызывает ci.SetChannelConfiguration(AudioSpecificConfig.ChannelConfiguration)
4129             Вызывает ci.SetNumberOfChannels(ElectraDecodersUtil::MPEG::AACUtils::GetNumberOfChannelsFromChannelConfiguration(AudioSpecificConfig.ChannelConfiguration))
4132             Если (AudioSpecificConfig.ChannelConfiguration == 1 && AudioSpecificConfig.PSSignal > 0)
4134               Вызывает ci.SetNumberOfChannels(2)
4136             Объявляет — const int32 NumDecodedSamplesPerBlock = AudioSpecificConfig.SBRSignal > 0 ? 2048 : 1024;
4137             Вызывает ci.GetExtras().Set(StreamCodecInformationOptions::SamplesPerBlock, FVariantValue((int64)NumDecodedSamplesPerBlock))
4139             Вызывает ci.SetBitrate(InRequest->CodecInfo[stIdx].GetBitrate())
4140             Вызывает CurrentlyActiveTrackData->DefaultDurationFromCSD.SetFromND(NumDecodedSamplesPerBlock, ci.GetSamplingRate())
4144       Если (nPkt == 0)
4146         Объявляет — const uint64 MaxTimestamp = 1ULL << 33U;
4147         Объявляет — const uint64 HalfMaxTimestamp = 1ULL << 32U;
4150         Если (InRequest->TimestampVars.Internal.PrevRawID3StartPTS.IsSet())
4152           Объявляет — uint64 PrevPTS = InRequest->TimestampVars.Internal.PrevRawID3StartPTS.GetValue();
4153           Если (FirstPTS90k < PrevPTS)
4155             Вызывает UE_LOGF(LogElectraPlayer, Log, "PTS rollover detected: %lld -> %lld", (long long int) PrevPTS, (long long int) FirstPTS90k)
4156             Обновляет InRequest->TimestampVars.Internal.Rollover[stIdx].RawPTSOffset операцией += с MaxTimestamp
4159         Записывает в InRequest->TimestampVars.Internal.PrevRawID3StartPTS значение FirstPTS90k
4162         Объявляет — uint64 PTS90k = FirstPTS90k + InRequest->TimestampVars.Internal.Rollover[stIdx].RawPTSOffset;
4164         Объявляет — int64 EffectivePTS90k = (int64) PTS90k;
4165         Записывает в CurrentlyActiveTrackData->PrevPTS90k значение EffectivePTS90k
4168         Если (InRequest->TimestampVars.bGetAndAdjustByFirstTimestamp)
4170           Вызывает InRequest->TimestampVars.Internal.SegmentBaseTime.SetFromHNS(InRequest->Segment.Time)
4171           Записывает в TimeMappingOffset значение InRequest->TimestampVars.Internal.SegmentBaseTime
4172           Записывает в InRequest->TimestampVars.Internal.RawAdjustmentValue значение EffectivePTS90k
4173           Записывает в RawAdjustmentValue значение EffectivePTS90k
4175         Обновляет EffectivePTS90k операцией -= с RawAdjustmentValue
4177         Вызывает PTS.SetFrom90kHz(EffectivePTS90k)
4180         Если (!InRequest->TimestampVars.Local.First[stIdx].IsValid())
4182           Записывает в InRequest->TimestampVars.Local.First[stIdx] значение PTS
4187         Если (InRequest->TimestampVars.Next.bCheck)
4189           Если (InRequest->TimestampVars.Next.ExpectedLargerThan[stIdx].IsValid() && InRequest->TimestampVars.Local.First[stIdx] <= InRequest->TimestampVars.Next.ExpectedLargerThan[stIdx])
4191             Записывает в bDone значение true
4192             Записывает в InRequest->TimestampVars.Next.bFailed значение true
4193             Записывает в bSkippedBecauseOfTimestampCheck значение true
4194             Выходит из ближайшего цикла или switch — break;
4197         Записывает в bTimeCheckPassed значение true
4199         Вызывает InRequest->FirstTimestampReceivedDelegate.ExecuteIfBound(InRequest)
4201         Обновляет PTS операцией += с TimeMappingOffset
4205       Объявляет — FAccessUnit *AccessUnit = FAccessUnit::Create(Parameters.MemoryProvider);
4206       Записывает в AccessUnit->AUSize значение PayloadPacketSize
4207       Записывает в AccessUnit->AUData значение AccessUnit->AllocatePayloadBuffer(AccessUnit->AUSize)
4208       Если (PayloadSkipSize)
4210         Записывает в NumRead значение ReadData(nullptr, PayloadSkipSize, -1)
4211         Если (NumRead != PayloadSkipSize)
4213           Вызывает FAccessUnit::Release(AccessUnit)
4214           Записывает в AccessUnit значение nullptr
4215           Записывает в bDone значение true
4216           Выходит из ближайшего цикла или switch — break;
4220       Записывает в NumRead значение ReadData(AccessUnit->AUData, AccessUnit->AUSize, -1)
4221       Если (NumRead != AccessUnit->AUSize)
4224         Вызывает FAccessUnit::Release(AccessUnit)
4225         Записывает в AccessUnit значение nullptr
4226         Записывает в bDone значение true
4227         Выходит из ближайшего цикла или switch — break;
4230       Записывает в AccessUnit->ESType значение CurrentlyActiveTrackData->StreamType
4231       Записывает в AccessUnit->PTS значение PTS + TimeOffset
4232       Вызывает AccessUnit->PTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
4233       Записывает в AccessUnit->DTS значение AccessUnit->PTS
4234       Записывает в AccessUnit->Duration значение CurrentlyActiveTrackData->DefaultDurationFromCSD
4235       Записывает в AccessUnit->EarliestPTS значение EarliestPTS
4236       Записывает в AccessUnit->LatestPTS значение LatestPTS
4237       Записывает в AccessUnit->bIsFirstInSequence значение CurrentlyActiveTrackData->bIsFirstInSequence
4238       Записывает в AccessUnit->bIsSyncSample значение true
4239       Записывает в AccessUnit->bIsDummyData значение false
4240       Записывает в AccessUnit->AUCodecData значение CurrentlyActiveTrackData->CSD
4241       Записывает в AccessUnit->BufferSourceInfo значение CurrentlyActiveTrackData->BufferSourceInfo
4242       Записывает в AccessUnit->SequenceIndex значение InRequest->TimestampSequenceIndex
4244       Обновляет PTS операцией += с AccessUnit->Duration
4245       Записывает в CurrentlyActiveTrackData->bIsFirstInSequence значение false
4248       Если (!CurrentlyActiveTrackData->bReadPastLastPTS)
4250         Вызывает CurrentlyActiveTrackData->AddAccessUnit(AccessUnit)
4252       Записывает в CurrentlyActiveTrackData->DurationSuccessfullyRead значение CurrentlyActiveTrackData->LargestPTS - CurrentlyActiveTrackData->SmallestPTS + CurrentlyActiveTrackData->AverageDuration
4254       Вызывает FAccessUnit::Release(AccessUnit)
4255       Записывает в AccessUnit значение nullptr
4257       Операция — ++nPkt
4260       Если (bAllowEarlyEmitting && bTimeCheckPassed)
4262         Вызывает EmitSamples(EEmitType::UntilBlocked)
4267 Иначе
4267   Если (!HasReadBeenAborted())
4269     Вызывает SetError(FString::Printf(TEXT("Failed to read ID3 header")), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
4270     Записывает в bHasErrored значение true
4271     Возвращает EHandleResult::Failed
4273 Возвращает HasReadBeenAborted() ? EHandleResult::Aborted : HasErrored() ? EHandleResult::Failed : bSkippedBecauseOfTimestampCheck ? EHandleResult::Skipped : EHandleResult::Finished
```

<a id="sym-446584"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleID3RawMedia::__anoned4040660e02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 3899 · function

```
Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleID3RawMedia::__anoned4040660e02(const MPEG::FID3V2Metadata::FItem& Item)
```

Лямбда AST · строки 3899–3899

```
3899 Захват лямбды — []
3899 Возвращает Item.MimeType.Equals(TEXT("com.apple.streaming.transportStreamTimestamp"))
```

<a id="sym-446585"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleID3RawMedia::__anoned4040660f02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 3965 · function

```
uint32 Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleID3RawMedia::__anoned4040660f02(const uint8* InData)
```

Лямбда AST · строки 3965–3967

```
3964 Захват лямбды — []
3966 Возвращает (static_cast<uint32>(InData[0]) << 24) | (static_cast<uint32>(InData[1]) << 16) | (static_cast<uint32>(InData[2]) << 8) | static_cast<uint32>(InData[3])
```

<a id="sym-446586"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleSideloadedMedia

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 4278 · function

```
FStreamSegmentReaderCommon::FStreamHandler::EHandleResult Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleSideloadedMedia(TSharedPtrTS<FStreamSegmentRequestCommon> InRequest)
```

Границы Ctags · строки 4278–4443

```
4280 Вызывает SegmentError.Clear()
4282 Вызывает DownloadStats.ResetOutput()
4283 Записывает в DownloadStats.StatsID значение FMediaInterlockedIncrement(UniqueDownloadID)
4284 Записывает в DownloadStats.SegmentType значение Metrics::ESegmentType::Media
4285 Записывает в DownloadStats.URL значение InRequest->Segment.MediaURL.Url
4286 Записывает в DownloadStats.Range значение InRequest->Segment.MediaURL.Range
4287 Записывает в DownloadStats.SteeringID значение InRequest->Segment.MediaURL.SteeringID
4290 Объявляет — TSharedPtrTS<IPlayerEntityCache> EntityCache = PlayerSessionService ? PlayerSessionService->GetEntityCache() : nullptr;
4291 Объявляет — TSharedPtrTS<const TArray<uint8>> SideloadedData;
4292 Если (EntityCache.IsValid())
4294   Объявляет — IPlayerEntityCache::FCacheItem CachedItem;
4295   Если (EntityCache->GetCachedEntity(CachedItem, InRequest->Segment.MediaURL.Url.URL, InRequest->Segment.MediaURL.Range))
4297     Если (CachedItem.RawPayloadData.IsValid())
4299       Записывает в SideloadedData значение CachedItem.RawPayloadData
4300       Записывает в DownloadStats.bWasSuccessful значение true
4304 Если (!SideloadedData.IsValid())
4307   Записывает в CurrentConnectionInfo значение HTTP::FConnectionInfo()
4309   Объявляет — TArray<HTTP::FHTTPHeader> ReqHeaders;
4310   Если (InRequest->Segment.MediaURL.CustomHeader.Len() && InRequest->StreamingProtocol == FStreamSegmentRequestCommon::EStreamingProtocol::DASH)
4312     Вызывает ReqHeaders.Emplace(HTTP::FHTTPHeader({DASH::HTTPHeaderOptionName, InRequest->Segment.MediaURL.CustomHeader}))
4315   Объявляет — TSharedPtrTS<FHTTPResourceRequest> rr = MakeSharedTS<FHTTPResourceRequest>();
4316   Объявляет — TSharedPtr<FHTTPResourceRequestCompletionSignal, ESPMode::ThreadSafe> rrsig = FHTTPResourceRequestCompletionSignal::Create();
4318   Вызывает rr->Verb(TEXT("GET")).URL(InRequest->Segment.MediaURL.Url.URL).Range(InRequest->Segment.MediaURL.Range).Headers(ReqHeaders) .ConnectionTimeout(FTimeValue().SetFromMilliseconds(5000)).NoDataTimeout(FTimeValue().SetFromMilliseconds(2000)) .StreamTypeAndQuality(InRequest->StreamType, InRequest->QualityIndex, InRequest->MaxQualityIndex) .CompletionSignal(rrsig) .StartGet(PlayerSessionService)
4323   Цикл с условием — while(!rrsig->WaitTimeout(1000 * 10))
4325     Если (HasReadBeenAborted())
4327       Вызывает rr->Cancel()
4328       Выходит из ближайшего цикла или switch — break;
4331   Если (HasReadBeenAborted())
4333     Возвращает EHandleResult::Aborted
4335   Записывает в CurrentConnectionInfo значение *rr->GetConnectionInfo()
4336   Объявляет — TSharedPtrTS<FWaitableBuffer> ResponseBuffer = rr->GetResponseBuffer();
4338   Объявляет — bool bSuccessful = !rr->GetError() && ResponseBuffer.IsValid();
4339   Вызывает SetupSegmentDownloadStatsFromConnectionInfo(CurrentConnectionInfo)
4342   Если (!bSuccessful)
4345     Вызывает SetError(FString::Printf(TEXT("Sideloaded segment download error: %s"), *CurrentConnectionInfo.StatusInfo.ErrorDetail.GetMessage()), INTERNAL_SEG_ERROR_SIDELOAD_DOWNLOAD_ERROR)
4346     Записывает в bHasErrored значение true
4347     Возвращает EHandleResult::Failed
4350   Записывает в SideloadedData значение MakeSharedTS<TArray<uint8>>(ResponseBuffer->GetLinearReadData(), ResponseBuffer->GetLinearReadSize())
4352   Если (EntityCache.IsValid())
4355     Вызывает EntityCache->SetRecentResponseHeaders(IPlayerEntityCache::EEntityType::Segment, InRequest->Segment.MediaURL.Url.URL, CurrentConnectionInfo.ResponseHeaders)
4358     Объявляет — IPlayerEntityCache::FCacheItem CacheItem;
4359     Записывает в CacheItem.URL значение InRequest->Segment.MediaURL.Url.URL
4360     Записывает в CacheItem.Range значение InRequest->Segment.MediaURL.Range
4361     Записывает в CacheItem.RawPayloadData значение SideloadedData
4362     Вызывает EntityCache->CacheEntity(CacheItem)
4364   Вызывает StreamSelector->ReportDownloadEnd(DownloadStats)
4367 Если (SideloadedData.IsValid())
4369   Объявляет — TSortedMap<uint64, TSharedPtrTS<FActiveTrackData>> NewTrackDataMap;
4370   Объявляет — TSharedPtrTS<FActiveTrackData> td = MakeSharedTS<FActiveTrackData>();
4371   Записывает в td->StreamType значение InRequest->GetType()
4373   Вызывает check(InRequest->SourceBufferInfo[StreamTypeToArrayIndex(InRequest->GetType())].IsValid())
4374   Записывает в td->BufferSourceInfo значение MakeSharedTS<FBufferSourceInfo>(*(InRequest->SourceBufferInfo[StreamTypeToArrayIndex(InRequest->GetType())]))
4375   Записывает в td->BufferSourceInfo->PlaybackSequenceID значение InRequest->GetPlaybackSequenceID()
4377   Записывает в td->CSD значение MakeSharedTS<FAccessUnit::CodecData>()
4378   Записывает в td->CSD->ParsedInfo значение InRequest->CodecInfo[StreamTypeToArrayIndex(InRequest->GetType())]
4379   Вызывает NewTrackDataMap.Emplace(1, td)
4380   Записывает в TrackDataMap значение MoveTemp(NewTrackDataMap)
4381   Записывает в CurrentlyActiveTrackData значение MoveTemp(td)
4383   Объявляет — uint32 TrackTimescale = InRequest->Segment.Timescale;
4385   Объявляет — FTimeValue TimeOffset = InRequest->PeriodStart + InRequest->AST + InRequest->AdditionalAdjustmentTime;
4386   Объявляет — const bool bDoNotTruncateAtPresentationEnd = PlayerSessionService->GetOptionValue(OptionKeyDoNotTruncateAtPresentationEnd).SafeGetBool(false);
4387   Объявляет — FTimeValue PTO(InRequest->Segment.PTO, InRequest->Segment.Timescale);
4388   Объявляет — FTimeValue EarliestPTS(InRequest->Segment.MediaLocalFirstAUTime, InRequest->Segment.Timescale, InRequest->TimestampSequenceIndex);
4389   Обновляет EarliestPTS операцией += с TimeOffset - PTO
4390   Если (InRequest->Segment.bFrameAccuracyRequired && InRequest->FrameAccurateStartTime.IsValid())
4392     Записывает в EarliestPTS значение InRequest->FrameAccurateStartTime
4394   Вызывает EarliestPTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
4395   Объявляет — FTimeValue LatestPTS;
4396   Если (!bDoNotTruncateAtPresentationEnd && InRequest->Segment.MediaLocalLastAUTime != TNumericLimits<int64>::Max())
4398     Вызывает LatestPTS.SetFromND(InRequest->Segment.MediaLocalLastAUTime, InRequest->Segment.Timescale, InRequest->TimestampSequenceIndex)
4399     Обновляет LatestPTS операцией += с TimeOffset - PTO
4401   Иначе
4403     Вызывает LatestPTS.SetToPositiveInfinity()
4405   Вызывает LatestPTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
4409   Вызывает CurrentlyActiveTrackData->CSD->ParsedInfo.GetExtras().Set(StreamCodecInformationOptions::PresentationTimeOffset, FVariantValue(PTO))
4412   Объявляет — FAccessUnit *AccessUnit = FAccessUnit::Create(Parameters.MemoryProvider);
4413   Записывает в AccessUnit->ESType значение InRequest->GetType()
4414   Записывает в AccessUnit->AUSize значение (uint32) SideloadedData->Num()
4415   Записывает в AccessUnit->AUData значение AccessUnit->AllocatePayloadBuffer(AccessUnit->AUSize)
4416   Вызывает FMemory::Memcpy(AccessUnit->AUData, SideloadedData->GetData(), SideloadedData->Num())
4417   Записывает в AccessUnit->AUCodecData значение CurrentlyActiveTrackData->CSD
4418   Записывает в AccessUnit->bIsFirstInSequence значение true
4419   Записывает в AccessUnit->bIsSyncSample значение true
4420   Записывает в AccessUnit->bIsDummyData значение false
4421   Записывает в AccessUnit->bIsSideloaded значение true
4422   Записывает в AccessUnit->BufferSourceInfo значение CurrentlyActiveTrackData->BufferSourceInfo
4423   Записывает в AccessUnit->SequenceIndex значение InRequest->TimestampSequenceIndex
4426   Записывает в AccessUnit->DTS значение TimeOffset
4427   Записывает в AccessUnit->PTS значение TimeOffset
4428   Вызывает AccessUnit->DTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
4429   Вызывает AccessUnit->PTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
4430   Записывает в AccessUnit->EarliestPTS значение EarliestPTS
4431   Записывает в AccessUnit->LatestPTS значение LatestPTS
4433   Объявляет — FTimeValue Duration(InRequest->Segment.Duration, TrackTimescale);
4434   Записывает в AccessUnit->Duration значение Duration
4436   Обновляет CurrentlyActiveTrackData->DurationSuccessfullyRead операцией += с Duration
4437   Вызывает CurrentlyActiveTrackData->AddAccessUnit(AccessUnit)
4438   Вызывает FAccessUnit::Release(AccessUnit)
4439   Записывает в AccessUnit значение nullptr
4442 Возвращает EHandleResult::Finished
```

<a id="sym-446587"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleRawSubtitleMedia

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 4445 · function

```
FStreamSegmentReaderCommon::FStreamHandler::EHandleResult Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleRawSubtitleMedia(TSharedPtrTS<FStreamSegmentRequestCommon> InRequest)
```

Границы Ctags · строки 4445–4564

```
4448 Если (InRequest->GetType() != EStreamType::Subtitle)
4450   Вызывает SetError(FString::Printf(TEXT("Raw subtitle streams are expected to be used for subtitles only")), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
4451   Записывает в bHasErrored значение true
4452   Возвращает EHandleResult::Failed
4455 Если (!InRequest->CodecInfo[StreamTypeToArrayIndex(EStreamType::Subtitle)].GetCodecName().Equals(TEXT("wvtt"), ESearchCase::IgnoreCase))
4457   Вызывает SetError(FString::Printf(TEXT("Raw subtitle streams are currently supported fro WebVTT only")), INTERNAL_SEG_ERROR_BAD_MEDIA_SEGMENT)
4458   Записывает в bHasErrored значение true
4459   Возвращает EHandleResult::Failed
4463 Объявляет — TSortedMap<uint64, TSharedPtrTS<FActiveTrackData>> NewTrackDataMap;
4464 Объявляет — TSharedPtrTS<FActiveTrackData> td = MakeSharedTS<FActiveTrackData>();
4465 Записывает в td->StreamType значение EStreamType::Subtitle
4466 Записывает в td->bNeedToRecalculateDurations значение false
4467 Вызывает check(InRequest->SourceBufferInfo[StreamTypeToArrayIndex(EStreamType::Subtitle)].IsValid())
4468 Записывает в td->BufferSourceInfo значение MakeSharedTS<FBufferSourceInfo>(*(InRequest->SourceBufferInfo[StreamTypeToArrayIndex(EStreamType::Subtitle)]))
4469 Записывает в td->BufferSourceInfo->PlaybackSequenceID значение InRequest->GetPlaybackSequenceID()
4470 Вызывает NewTrackDataMap.Emplace(0, MoveTemp(td))
4471 Записывает в TrackDataMap значение MoveTemp(NewTrackDataMap)
4472 Записывает в CurrentlyActiveTrackData значение TrackDataMap[0]
4473 Вызывает SelectPrimaryTrackData(InRequest)
4476 Объявляет — const int64 kMaxReadSize = 2 << 20;
4477 Объявляет — bool bContinue = true;
4478 Цикл с условием — while(!ReadBuffer.WaitUntilSizeAvailable(kMaxReadSize, 1000*20))
4480   Если (HasErrored() || HasReadBeenAborted())
4482     Записывает в bContinue значение false
4483     Выходит из ближайшего цикла или switch — break;
4486 Если (bContinue)
4489   Если (!CurrentlyActiveTrackData->CSD.IsValid())
4491     Записывает в CurrentlyActiveTrackData->CSD значение MakeSharedTS<FAccessUnit::CodecData>()
4492     Объявляет — FStreamCodecInformation& ci = CurrentlyActiveTrackData->CSD->ParsedInfo;
4493     Вызывает ci.SetStreamType(EStreamType::Subtitle)
4494     Вызывает ci.SetMimeType(TEXT("text/vtt"))
4495     Вызывает ci.SetCodec(FStreamCodecInformation::ECodec::WebVTT)
4496     Вызывает ci.SetCodecSpecifierRFC6381(TEXT("wvtt"))
4499   Объявляет — FTimeValue PTS, EarliestPTS;
4500   Вызывает EarliestPTS.SetFromHNS(InRequest->Segment.MediaLocalFirstAUTime)
4501   Вызывает PTS.SetFromHNS(InRequest->Segment.Time)
4502   Если (InRequest->Segment.bFrameAccuracyRequired && InRequest->FrameAccurateStartTime.IsValid())
4504     Записывает в EarliestPTS значение InRequest->FrameAccurateStartTime
4506   Вызывает EarliestPTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
4507   Объявляет — FTimeValue LatestPTS;
4508   Если (InRequest->Segment.MediaLocalLastAUTime != TNumericLimits<int64>::Max())
4510     Вызывает LatestPTS.SetFromHNS(InRequest->Segment.MediaLocalLastAUTime)
4512   Иначе
4514     Вызывает LatestPTS.SetToPositiveInfinity()
4516   Вызывает LatestPTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
4518   Вызывает CurrentlyActiveTrackData->DefaultDurationFromCSD.SetFromND(InRequest->Segment.Duration, InRequest->Segment.Timescale)
4521   Объявляет — TArray<uint8> PrependData;
4522   Если (InitSegmentData.IsType<TSharedPtrTS<const TArray<uint8>>>())
4524     Объявляет — TSharedPtrTS<const TArray<uint8>> InitData = InitSegmentData.Get<TSharedPtrTS<const TArray<uint8>>>();
4525     Если (InitData.IsValid() && InitData->Num())
4527       Записывает в PrependData значение *InitData
4532   Объявляет — FAccessUnit *AccessUnit = FAccessUnit::Create(Parameters.MemoryProvider);
4533   Записывает в AccessUnit->AUSize значение ReadBuffer.GetLinearReadSize() + PrependData.Num()
4534   Записывает в AccessUnit->AUData значение AccessUnit->AllocatePayloadBuffer(AccessUnit->AUSize)
4535   Если (PrependData.Num())
4537     Вызывает FMemory::Memcpy(AccessUnit->AUData, PrependData.GetData(), PrependData.Num())
4539   Вызывает FMemory::Memcpy(AdvancePointer(AccessUnit->AUData, PrependData.Num()), ReadBuffer.GetLinearReadData(), AccessUnit->AUSize - PrependData.Num())
4540   Записывает в AccessUnit->ESType значение CurrentlyActiveTrackData->StreamType
4541   Записывает в AccessUnit->PTS значение PTS
4542   Вызывает AccessUnit->PTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
4543   Записывает в AccessUnit->DTS значение AccessUnit->PTS
4544   Записывает в AccessUnit->Duration значение CurrentlyActiveTrackData->DefaultDurationFromCSD
4545   Записывает в AccessUnit->EarliestPTS значение EarliestPTS
4546   Записывает в AccessUnit->LatestPTS значение LatestPTS
4547   Записывает в AccessUnit->bIsFirstInSequence значение CurrentlyActiveTrackData->bIsFirstInSequence
4548   Записывает в AccessUnit->bIsSyncSample значение true
4549   Записывает в AccessUnit->bIsDummyData значение false
4550   Записывает в AccessUnit->AUCodecData значение CurrentlyActiveTrackData->CSD
4551   Записывает в AccessUnit->BufferSourceInfo значение CurrentlyActiveTrackData->BufferSourceInfo
4552   Записывает в AccessUnit->SequenceIndex значение InRequest->TimestampSequenceIndex
4554   Записывает в CurrentlyActiveTrackData->bIsFirstInSequence значение false
4555   Вызывает CurrentlyActiveTrackData->AddAccessUnit(AccessUnit)
4557   Записывает в CurrentlyActiveTrackData->DurationSuccessfullyRead значение CurrentlyActiveTrackData->DefaultDurationFromCSD
4559   Вызывает FAccessUnit::Release(AccessUnit)
4560   Записывает в AccessUnit значение nullptr
4562 Возвращает HasReadBeenAborted() ? EHandleResult::Aborted : HasErrored() ? EHandleResult::Failed : EHandleResult::Finished
```

<a id="sym-446588"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::InsertFillerData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 4566 · function

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::InsertFillerData(TSharedPtrTS<FActiveTrackData> InActiveTrackData,TSharedPtrTS<FStreamSegmentRequestCommon> InRequest)
```

Границы Ctags · строки 4566–4690

```
4568 Если (!InActiveTrackData.IsValid() || !InRequest.IsValid())
4570   Завершает вызов без значения
4573 Объявляет — FTimeValue TimeOffset = InRequest->PeriodStart + InRequest->AST + InRequest->AdditionalAdjustmentTime;
4574 Объявляет — FTimeValue SegmentDurationToGo(InRequest->Segment.Duration, InRequest->Segment.Timescale, 0);
4575 Объявляет — FTimeValue DefaultDuration;
4576 Объявляет — FTimeValue NextExpectedDTS;
4577 Если (InActiveTrackData->NumAddedTotal)
4579   Обновляет SegmentDurationToGo операцией -= с InActiveTrackData->DurationSuccessfullyRead
4580   Записывает в DefaultDuration значение InActiveTrackData->DurationSuccessfullyRead / InActiveTrackData->NumAddedTotal
4581   Записывает в NextExpectedDTS значение InActiveTrackData->LargestDTS + DefaultDuration
4583 Иначе
4585   Вызывает NextExpectedDTS.SetFromND(InRequest->Segment.Time - InRequest->Segment.PTO, InRequest->Segment.Timescale)
4586   Обновляет NextExpectedDTS операцией += с TimeOffset
4588 Вызывает NextExpectedDTS.SetSequenceIndex(InRequest->TimestampSequenceIndex)
4589 Если (!DefaultDuration.IsValid())
4591   Выбор ветви — switch(InActiveTrackData->StreamType)
4593     Ветка EStreamType::Video
4595       Вызывает DefaultDuration.SetFromND(1, 30)
4596       Выходит из ближайшего цикла или switch — break;
4598     Ветка EStreamType::Audio
4600       Вызывает DefaultDuration.SetFromND(1, 20)
4601       Выходит из ближайшего цикла или switch — break;
4603     Ветка default
4605       Вызывает DefaultDuration.SetFromND(1, 10)
4606       Выходит из ближайшего цикла или switch — break;
4612 Если (SegmentDurationToGo < DefaultDuration)
4614   Завершает вызов без значения
4616 Объявляет — FTimeValue PTO(InRequest->Segment.PTO, InRequest->Segment.Timescale, 0);
4617 Объявляет — FTimeValue Earliest;
4618 Вызывает Earliest.SetFromND(InRequest->Segment.MediaLocalFirstAUTime - InRequest->Segment.PTO, InRequest->Segment.Timescale)
4619 Обновляет Earliest операцией += с TimeOffset
4620 Если (InRequest->Segment.bFrameAccuracyRequired)
4622   Если (InRequest->FrameAccurateStartTime.IsValid())
4624     Записывает в Earliest значение InRequest->FrameAccurateStartTime
4627 Вызывает Earliest.SetSequenceIndex(InRequest->TimestampSequenceIndex)
4629 Объявляет — bool bDoNotTruncateAtPresentationEnd = PlayerSessionService->GetOptionValue(OptionKeyDoNotTruncateAtPresentationEnd).SafeGetBool(false);
4630 Объявляет — FTimeValue Latest;
4631 Если (bDoNotTruncateAtPresentationEnd)
4633   Вызывает Latest.SetToPositiveInfinity()
4635 Иначе
4637   Вызывает Latest.SetFromND(InRequest->Segment.MediaLocalLastAUTime - InRequest->Segment.PTO, InRequest->Segment.Timescale)
4638   Обновляет Latest операцией += с TimeOffset
4640 Вызывает Latest.SetSequenceIndex(InRequest->TimestampSequenceIndex)
4642 Записывает в DownloadStats.bInsertedFillerData значение SegmentDurationToGo > FTimeValue::GetZero()
4643 Цикл с условием — while(SegmentDurationToGo > FTimeValue::GetZero())
4645   Объявляет — FAccessUnit *AccessUnit = FAccessUnit::Create(Parameters.MemoryProvider);
4646   Если (!AccessUnit)
4648     Выходит из ближайшего цикла или switch — break;
4650   Если (DefaultDuration > SegmentDurationToGo)
4652     Записывает в DefaultDuration значение SegmentDurationToGo
4655   Записывает в AccessUnit->ESType значение InActiveTrackData->StreamType
4656   Записывает в AccessUnit->BufferSourceInfo значение InActiveTrackData->BufferSourceInfo
4657   Записывает в AccessUnit->Duration значение DefaultDuration
4658   Записывает в AccessUnit->AUSize значение 0
4659   Записывает в AccessUnit->AUData значение nullptr
4660   Записывает в AccessUnit->bIsDummyData значение true
4661   Если (InActiveTrackData->CSD.IsValid() && InActiveTrackData->CSD->CodecSpecificData.Num())
4663     Записывает в AccessUnit->AUCodecData значение InActiveTrackData->CSD
4667   Записывает в AccessUnit->SequenceIndex значение InRequest->TimestampSequenceIndex
4668   Записывает в AccessUnit->DTS значение NextExpectedDTS
4669   Записывает в AccessUnit->PTS значение NextExpectedDTS
4670   Записывает в AccessUnit->EarliestPTS значение Earliest
4671   Записывает в AccessUnit->LatestPTS значение Latest
4673   Объявляет — bool bIsLast = false;
4674   Если (NextExpectedDTS > Latest)
4676     Записывает в bIsLast значение AccessUnit->bIsLastInPeriod = true
4679   Обновляет NextExpectedDTS операцией += с DefaultDuration
4680   Обновляет SegmentDurationToGo операцией -= с DefaultDuration
4681   Вызывает InActiveTrackData->AddAccessUnit(AccessUnit)
4682   Вызывает FAccessUnit::Release(AccessUnit)
4683   Записывает в AccessUnit значение nullptr
4685   Если (bIsLast)
4687     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-446589"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::CheckForInbandDASHEvents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 4692 · function

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::CheckForInbandDASHEvents(const TSharedPtrTS<FStreamSegmentRequestCommon> & InRequest)
```

Границы Ctags · строки 4692–4715

```
4694 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_Common_StreamReader)
4695 Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, Common_StreamReader)
4696 Объявляет — bool bHasInbandEvent = false;
4697 Если (!InRequest->bIsEOSSegment)
4699   Цикл — for(int32 i=0; i<InRequest->Segment.InbandEventStreams.Num(); ++i)
4701     Объявляет — const FSegmentInformationCommon::FInbandEventStream& ibs = InRequest->Segment.InbandEventStreams[i];
4702     Если (ibs.SchemeIdUri.Equals(DASH::Schemes::ManifestEvents::Scheme_urn_mpeg_dash_event_2012))
4704       Записывает в bHasInbandEvent значение true
4705       Выходит из ближайшего цикла или switch — break;
4709 Объявляет — TSharedPtrTS<IPlaylistReader> ManifestReader = PlayerSessionService->GetManifestReader();
4710 Объявляет — IPlaylistReaderDASH* Reader = static_cast<IPlaylistReaderDASH*>(ManifestReader.Get());
4711 Если (Reader)
4713   Вызывает Reader->SetStreamInbandEventUsage(InRequest->GetType(), bHasInbandEvent)
```

<a id="sym-446590"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4EventMessagesLegacy

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 4717 · function

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4EventMessagesLegacy(const TSharedPtrTS<FStreamSegmentRequestCommon> & InRequest,const TSharedPtrTS<IParserISO14496_12> & InMP4Parser)
```

Границы Ctags · строки 4717–4806

```
4719 Если (InRequest->StreamingProtocol != FStreamSegmentRequestCommon::EStreamingProtocol::DASH)
4721   Завершает вызов без значения
4724 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_Common_StreamReader)
4725 Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, Common_StreamReader)
4727 Если (InMP4Parser->GetNumberOfEventMessages())
4729   Объявляет — FTimeValue AbsPeriodStart = InRequest->PeriodStart + InRequest->AST + InRequest->AdditionalAdjustmentTime;
4731   Объявляет — const IParserISO14496_12::ISegmentIndex* Sidx = InMP4Parser->GetSegmentIndexByIndex(0);
4732   Цикл — for(int32 nEmsg=0, nEmsgs=InMP4Parser->GetNumberOfEventMessages(); nEmsg<nEmsgs; ++nEmsg)
4734     Объявляет — const IParserISO14496_12::IEventMessage* Emsg = InMP4Parser->GetEventMessageByIndex(nEmsg);
4736     Цикл — for(int32 i=0; i<InRequest->Segment.InbandEventStreams.Num(); ++i)
4738       Объявляет — const FSegmentInformationCommon::FInbandEventStream& ibs = InRequest->Segment.InbandEventStreams[i];
4739       Если (ibs.SchemeIdUri.Equals(Emsg->GetSchemeIdUri()) && (ibs.Value.IsEmpty() || ibs.Value.Equals(Emsg->GetValue())))
4742         Объявляет — TSharedPtrTS<DASH::FPlayerEvent> NewEvent = MakeSharedTS<DASH::FPlayerEvent>();
4743         Вызывает NewEvent->SetOrigin(IAdaptiveStreamingPlayerAEMSEvent::EOrigin::InbandEventStream)
4744         Вызывает NewEvent->SetSchemeIdUri(Emsg->GetSchemeIdUri())
4745         Вызывает NewEvent->SetValue(Emsg->GetValue())
4746         Вызывает NewEvent->SetID(LexToString(Emsg->GetID()))
4747         Объявляет — uint32 Timescale = Emsg->GetTimescale();
4748         Объявляет — uint32 Duration = Emsg->GetEventDuration();
4749         Объявляет — FTimeValue PTS;
4750         Если (Emsg->GetVersion() == 0)
4754           Объявляет — FTimeValue PTD((int64)Emsg->GetPresentationTimeDelta(), Timescale);
4755           Объявляет — FTimeValue EPT;
4756           Если (Sidx)
4758             Вызывает EPT.SetFromND((int64)Sidx->GetEarliestPresentationTime(), Sidx->GetTimescale())
4760           Иначе
4762             Вызывает EPT.SetFromND((int64)InRequest->Segment.Time, InRequest->Segment.Timescale)
4764           Объявляет — FTimeValue PTO(InRequest->Segment.PTO, InRequest->Segment.Timescale);
4765           Записывает в PTS значение AbsPeriodStart - PTO + EPT + PTD
4767         Иначе
4767           Если (Emsg->GetVersion() == 1)
4769             Объявляет — FTimeValue EventTime(Emsg->GetPresentationTime(), Timescale);
4770             Объявляет — FTimeValue PTO(FTimeValue::GetZero());
4771             Записывает в PTS значение AbsPeriodStart - PTO + EventTime
4773         Вызывает NewEvent->SetPresentationTime(PTS)
4774         Если (Duration != 0xffffffff)
4776           Вызывает NewEvent->SetDuration(FTimeValue((int64)Duration, Timescale))
4778         Вызывает NewEvent->SetMessageData(Emsg->GetMessageData())
4779         Вызывает NewEvent->SetPeriodID(InRequest->Period->GetUniqueIdentifier())
4781         Если (PTS.IsValid())
4790           Объявляет — int32 EventIdx = SegmentEventsFound.IndexOfByPredicate([&NewEvent](const TSharedPtrTS<DASH::FPlayerEvent>& This) { return NewEvent->GetSchemeIdUri().Equals(This->GetSchemeIdUri()) && NewEvent->GetID().Equals(This->GetID()) && (NewEvent->GetValue().IsEmpty() || NewEvent->GetValue().Equals(This->GetValue())); });
4795           Если (EventIdx == INDEX_NONE)
4797             Вызывает PlayerSessionService->GetAEMSEventHandler()->AddEvent(NewEvent, InRequest->Period->GetUniqueIdentifier(), IAdaptiveStreamingPlayerAEMSHandler::EEventAddMode::AddIfNotExists)
4798             Вызывает SegmentEventsFound.Emplace(MoveTemp(NewEvent))
4801         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-446591"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4EventMessagesLegacy::__anoned4040661002

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 4790 · function

```
Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4EventMessagesLegacy::__anoned4040661002(const TSharedPtrTS<DASH::FPlayerEvent>& This)
```

Лямбда AST · строки 4790–4794

```
4790 Захват лямбды — [&NewEvent]
4791 Возвращает NewEvent->GetSchemeIdUri().Equals(This->GetSchemeIdUri()) && NewEvent->GetID().Equals(This->GetID()) && (NewEvent->GetValue().IsEmpty() || NewEvent->GetValue().Equals(This->GetValue()))
```

<a id="sym-446592"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4MetadataLegacy

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 4808 · function

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4MetadataLegacy(const TSharedPtrTS<FStreamSegmentRequestCommon> & InRequest,const TSharedPtrTS<IParserISO14496_12> & InMP4Parser,const TSharedPtrTS<const IParserISO14496_12> & InMP4InitSegment,const FTimeValue & InBaseTime)
```

Границы Ctags · строки 4808–4831

```
4811 Объявляет — const IParserISO14496_12::IMetadata* MoofMetadata = InMP4Parser->GetMetadata(IParserISO14496_12::EBaseBoxType::Moof);
4812 Объявляет — const IParserISO14496_12::IMetadata* MoovMetadata = !MoofMetadata ? InMP4InitSegment.IsValid() ? InMP4InitSegment->GetMetadata(IParserISO14496_12::EBaseBoxType::Moov) : nullptr : nullptr;
4813 Если (MoofMetadata || MoovMetadata)
4815   Объявляет — const IParserISO14496_12::IMetadata* md = MoofMetadata ? MoofMetadata : MoovMetadata;
4816   Объявляет — uint32 hdlr = md->GetHandler();
4817   Объявляет — uint32 res0 = md->GetReserved(0);
4818   Объявляет — TArray<MP4Utilities::FMP4BoxInfo> Boxes;
4819   Цикл — for(int32 i=0, iMax=md->GetNumChildBoxes(); i<iMax; ++i)
4821     Вызывает Boxes.Emplace(MP4Utilities::FMP4BoxInfo({.Data = MakeConstArrayView<uint8>(reinterpret_cast<const uint8*>(md->GetChildBoxData(i)), md->GetChildBoxDataSize(i)), .Type=md->GetChildBoxType(i)}))
4823   Объявляет — TSharedPtr<MP4Utilities::FMP4MetadataParser, ESPMode::ThreadSafe> MediaMetadata = MakeShared<MP4Utilities::FMP4MetadataParser, ESPMode::ThreadSafe>();
4824   Если (MediaMetadata->Parse(hdlr, res0, Boxes) == FMetadataParser::EResult::Success)
4826     Объявляет — FTimeValue StartTime = md == MoofMetadata ? InRequest->GetFirstPTS() : InBaseTime;
4827     Вызывает StartTime.SetSequenceIndex(InRequest->TimestampSequenceIndex)
4828     Вызывает PlayerSessionService->SendMessageToPlayer(FPlaylistMetadataUpdateMessage::Create(StartTime, MediaMetadata, false))
```

<a id="sym-446593"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4Metadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 4833 · function

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4Metadata(const TSharedPtrTS<FStreamSegmentRequestCommon> & InRequest,const TSharedPtr<MP4Boxes::FMP4BoxMETA,ESPMode::ThreadSafe> & InMoovMetaBox,const TSharedPtr<MP4Boxes::FMP4BoxMETA,ESPMode::ThreadSafe> & InMoofMetaBox)
```

Границы Ctags · строки 4833–4858

```
4835 Если (!InMoovMetaBox && !InMoofMetaBox)
4837   Завершает вызов без значения
4839 Объявляет — const TSharedPtr<MP4Boxes::FMP4BoxMETA, ESPMode::ThreadSafe>& MetaBox = InMoofMetaBox ? InMoofMetaBox : InMoovMetaBox;
4840 Если (auto HdlrBox = MetaBox->GetHandler())
4842   Объявляет — uint32 hdlr = HdlrBox->GetHandlerType();
4843   Объявляет — uint32 res0 = HdlrBox->GetReservedValue(0);
4845   Объявляет — TArray<MP4Utilities::FMP4BoxInfo> Boxes;
4846   Перебор — for(auto &ch : MetaBox->GetChildren())
4848     Вызывает Boxes.Emplace(ch->GetBoxInfo())
4850   Объявляет — TSharedPtr<MP4Utilities::FMP4MetadataParser, ESPMode::ThreadSafe> MediaMetadata = MakeShared<MP4Utilities::FMP4MetadataParser, ESPMode::ThreadSafe>();
4851   Если (MediaMetadata->Parse(hdlr, res0, Boxes) == FMetadataParser::EResult::Success)
4853     Объявляет — FTimeValue StartTime = InRequest->GetFirstPTS();
4854     Вызывает StartTime.SetSequenceIndex(InRequest->TimestampSequenceIndex)
4855     Вызывает PlayerSessionService->SendMessageToPlayer(FPlaylistMetadataUpdateMessage::Create(StartTime, MediaMetadata, false))
```

<a id="sym-446594"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4EventMessages

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 4860 · function

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4EventMessages(const TSharedPtrTS<FStreamSegmentRequestCommon> & InRequest,const TSharedPtr<MP4Boxes::FMP4BoxSIDX,ESPMode::ThreadSafe> & InSidxBox,const TArray<TSharedPtr<MP4Boxes::FMP4BoxEMSG,ESPMode::ThreadSafe>> & InEventMessageBoxes)
```

Границы Ctags · строки 4860–4945

```
4862 Если (InRequest->StreamingProtocol != FStreamSegmentRequestCommon::EStreamingProtocol::DASH || InEventMessageBoxes.IsEmpty())
4864   Завершает вызов без значения
4867 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_Common_StreamReader)
4868 Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, Common_StreamReader)
4870 Объявляет — FTimeValue AbsPeriodStart = InRequest->PeriodStart + InRequest->AST + InRequest->AdditionalAdjustmentTime;
4872 Цикл — for(int32 nEmsg=0, nEmsgs=InEventMessageBoxes.Num(); nEmsg<nEmsgs; ++nEmsg)
4874   Объявляет — const TSharedPtr<MP4Boxes::FMP4BoxEMSG, ESPMode::ThreadSafe>& Emsg = InEventMessageBoxes[nEmsg];
4876   Цикл — for(int32 i=0; i<InRequest->Segment.InbandEventStreams.Num(); ++i)
4878     Объявляет — const FSegmentInformationCommon::FInbandEventStream& ibs = InRequest->Segment.InbandEventStreams[i];
4879     Если (ibs.SchemeIdUri.Equals(Emsg->GetSchemeIdUri()) && (ibs.Value.IsEmpty() || ibs.Value.Equals(Emsg->GetValue())))
4882       Объявляет — TSharedPtrTS<DASH::FPlayerEvent> NewEvent = MakeSharedTS<DASH::FPlayerEvent>();
4883       Вызывает NewEvent->SetOrigin(IAdaptiveStreamingPlayerAEMSEvent::EOrigin::InbandEventStream)
4884       Вызывает NewEvent->SetSchemeIdUri(Emsg->GetSchemeIdUri())
4885       Вызывает NewEvent->SetValue(Emsg->GetValue())
4886       Вызывает NewEvent->SetID(LexToString(Emsg->GetID()))
4887       Объявляет — uint32 Timescale = Emsg->GetTimescale();
4888       Объявляет — uint32 Duration = Emsg->GetEventDuration();
4889       Объявляет — FTimeValue PTS;
4890       Если (Emsg->GetVersion() == 0)
4894         Объявляет — FTimeValue PTD((int64)Emsg->GetPresentationTimeDelta(), Timescale);
4895         Объявляет — FTimeValue EPT;
4896         Если (InSidxBox)
4898           Вызывает EPT.SetFromND((int64)InSidxBox->GetEarliestPresentationTime(), InSidxBox->GetTimescale())
4900         Иначе
4902           Вызывает EPT.SetFromND((int64)InRequest->Segment.Time, InRequest->Segment.Timescale)
4904         Объявляет — FTimeValue PTO(InRequest->Segment.PTO, InRequest->Segment.Timescale);
4905         Записывает в PTS значение AbsPeriodStart - PTO + EPT + PTD
4907       Иначе
4907         Если (Emsg->GetVersion() == 1)
4909           Объявляет — FTimeValue EventTime(Emsg->GetPresentationTime(), Timescale);
4910           Объявляет — FTimeValue PTO(FTimeValue::GetZero());
4911           Записывает в PTS значение AbsPeriodStart - PTO + EventTime
4913       Вызывает NewEvent->SetPresentationTime(PTS)
4914       Если (Duration != 0xffffffff)
4916         Вызывает NewEvent->SetDuration(FTimeValue((int64)Duration, Timescale))
4918       Вызывает NewEvent->SetMessageData(Emsg->GetMessageData())
4919       Вызывает NewEvent->SetPeriodID(InRequest->Period->GetUniqueIdentifier())
4921       Если (PTS.IsValid())
4930         Объявляет — int32 EventIdx = SegmentEventsFound.IndexOfByPredicate([&NewEvent](const TSharedPtrTS<DASH::FPlayerEvent>& This) { return NewEvent->GetSchemeIdUri().Equals(This->GetSchemeIdUri()) && NewEvent->GetID().Equals(This->GetID()) && (NewEvent->GetValue().IsEmpty() || NewEvent->GetValue().Equals(This->GetValue())); });
4935         Если (EventIdx == INDEX_NONE)
4937           Вызывает PlayerSessionService->GetAEMSEventHandler()->AddEvent(NewEvent, InRequest->Period->GetUniqueIdentifier(), IAdaptiveStreamingPlayerAEMSHandler::EEventAddMode::AddIfNotExists)
4938           Вызывает SegmentEventsFound.Emplace(MoveTemp(NewEvent))
4941       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-446595"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4EventMessages::__anoned4040661102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 4930 · function

```
Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4EventMessages::__anoned4040661102(const TSharedPtrTS<DASH::FPlayerEvent>& This)
```

Лямбда AST · строки 4930–4934

```
4930 Захват лямбды — [&NewEvent]
4931 Возвращает NewEvent->GetSchemeIdUri().Equals(This->GetSchemeIdUri()) && NewEvent->GetID().Equals(This->GetID()) && (NewEvent->GetValue().IsEmpty() || NewEvent->GetValue().Equals(This->GetValue()))
```

<a id="sym-446596"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::EmitSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 4950 · function

```
FStreamSegmentReaderCommon::FStreamHandler::EEmitResult Electra::FStreamSegmentReaderCommon::FStreamHandler::EmitSamples(EEmitType InEmitType)
```

Границы Ctags · строки 4950–5084

```
4952 Объявляет — EEmitResult Result = EEmitResult::SentEverything;
4953 Если (!CurrentlyActiveTrackData.IsValid())
4955   Возвращает Result
4960 Объявляет — auto HasBeenCanceled = [&]() -> bool { return bTerminate || bRequestCanceled; };
4965 Цикл с условием — while(CurrentlyActiveTrackData->AccessUnitFIFO.Num() && !HasBeenCanceled())
4967   Если (CurrentlyActiveTrackData->bNeedToRecalculateDurations)
4972     Объявляет — int32 NumToCheck = !CurrentlyActiveTrackData->bGotAllSamples ? 10 : CurrentlyActiveTrackData->AccessUnitFIFO.Num();
4973     Если (CurrentlyActiveTrackData->AccessUnitFIFO.Num() < NumToCheck)
4975       Выходит из ближайшего цикла или switch — break;
4978     Цикл — for(int32 i=0; i<CurrentlyActiveTrackData->SortedAccessUnitFIFO.Num(); ++i)
4980       Если (CurrentlyActiveTrackData->SortedAccessUnitFIFO[i].PTS == CurrentlyActiveTrackData->AccessUnitFIFO[0].PTS)
4982         Если (i < CurrentlyActiveTrackData->SortedAccessUnitFIFO.Num()-1)
4984           Записывает в CurrentlyActiveTrackData->AccessUnitFIFO[0].AU->Duration значение CurrentlyActiveTrackData->SortedAccessUnitFIFO[i+1].PTS - CurrentlyActiveTrackData->SortedAccessUnitFIFO[i].PTS
4985           Если (!CurrentlyActiveTrackData->AverageDuration.IsValid() || CurrentlyActiveTrackData->AverageDuration.IsZero())
4987             Записывает в CurrentlyActiveTrackData->AverageDuration значение CurrentlyActiveTrackData->AccessUnitFIFO[0].AU->Duration
4990         Вызывает CurrentlyActiveTrackData->SortedAccessUnitFIFO[i].Release()
4991         Выходит из ближайшего цикла или switch — break;
4995     Цикл — for(int32 i=0; i<CurrentlyActiveTrackData->SortedAccessUnitFIFO.Num(); ++i)
4997       Если (CurrentlyActiveTrackData->SortedAccessUnitFIFO[i].AU)
4999         Если (i)
5001           Вызывает CurrentlyActiveTrackData->SortedAccessUnitFIFO.RemoveAt(0, i)
5003         Выходит из ближайшего цикла или switch — break;
5008   Объявляет — FAccessUnit* pNext = CurrentlyActiveTrackData->AccessUnitFIFO[0].AU;
5010   Если (!CurrentlyActiveTrackData->bTaggedLastSample && pNext->PTS >= pNext->LatestPTS)
5027     Объявляет — const FTimeValue NextPTS(pNext->PTS);
5029     Вызывает CurrentlyActiveTrackData->AccessUnitFIFO.Sort([](const FActiveTrackData::FSample& a, const FActiveTrackData::FSample& b){return a.PTS < b.PTS;})
5031     Цикл — for(int32 i=CurrentlyActiveTrackData->AccessUnitFIFO.Num()-1; i>0; --i)
5033       Если (CurrentlyActiveTrackData->AccessUnitFIFO[i].PTS > NextPTS)
5035         Цикл — for(int32 j=0; j<CurrentlyActiveTrackData->SortedAccessUnitFIFO.Num(); ++j)
5037           Если (CurrentlyActiveTrackData->SortedAccessUnitFIFO[j].PTS == CurrentlyActiveTrackData->AccessUnitFIFO[i].PTS)
5039             Вызывает CurrentlyActiveTrackData->SortedAccessUnitFIFO.RemoveAt(j)
5040             Выходит из ближайшего цикла или switch — break;
5043         Вызывает CurrentlyActiveTrackData->AccessUnitFIFO.RemoveAt(i)
5045       Иначе
5047         Выходит из ближайшего цикла или switch — break;
5051     Вызывает CurrentlyActiveTrackData->AccessUnitFIFO.Sort([](const FActiveTrackData::FSample& a, const FActiveTrackData::FSample& b){return a.SequentialIndex < b.SequentialIndex;})
5053     Записывает в CurrentlyActiveTrackData->AccessUnitFIFO.Last().AU->bIsLastInPeriod значение true
5054     Записывает в CurrentlyActiveTrackData->bReadPastLastPTS значение true
5055     Записывает в CurrentlyActiveTrackData->bTaggedLastSample значение true
5057     Вызывает check(pNext == CurrentlyActiveTrackData->AccessUnitFIFO[0].AU)
5058     Записывает в pNext значение CurrentlyActiveTrackData->AccessUnitFIFO[0].AU
5061   Цикл с условием — while(!HasBeenCanceled())
5063     Если (Parameters.EventListener->OnFragmentAccessUnitReceived(pNext))
5065       Обновляет CurrentlyActiveTrackData->DurationSuccessfullyDelivered операцией += с pNext->Duration
5066       Записывает в CurrentlyActiveTrackData->AccessUnitFIFO[0].AU значение nullptr
5067       Вызывает CurrentlyActiveTrackData->AccessUnitFIFO.RemoveAt(0)
5068       Выходит из ближайшего цикла или switch — break;
5071     Иначе
5071       Если (InEmitType == EEmitType::UntilBlocked)
5074         Записывает в Result значение EEmitResult::HaveRemaining
5075         Возвращает Result
5077       Иначе
5079         Вызывает FMediaRunnable::SleepMilliseconds(100)
5083 Возвращает Result
```

<a id="sym-446597"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::EmitSamples::__anoned4040661202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 4961 · function

```
bool Electra::FStreamSegmentReaderCommon::FStreamHandler::EmitSamples::__anoned4040661202()
```

Лямбда AST · строки 4961–4963

```
4960 Захват лямбды — [&]
4962 Возвращает bTerminate || bRequestCanceled
```

<a id="sym-446598"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::EmitSamples::__anoned4040661302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 5029 · function

```
Electra::FStreamSegmentReaderCommon::FStreamHandler::EmitSamples::__anoned4040661302(const FActiveTrackData::FSample& a, const FActiveTrackData::FSample& b)
```

Лямбда AST · строки 5029–5029

```
5029 Захват лямбды — []
5029 Возвращает a.PTS < b.PTS
```

<a id="sym-446599"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::EmitSamples::__anoned4040661402

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 5051 · function

```
Electra::FStreamSegmentReaderCommon::FStreamHandler::EmitSamples::__anoned4040661402(const FActiveTrackData::FSample& a, const FActiveTrackData::FSample& b)
```

Лямбда AST · строки 5051–5051

```
5051 Захват лямбды — []
5051 Возвращает a.SequentialIndex < b.SequentialIndex
```

<a id="sym-446600"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::ReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 5098 · function

```
int64 Electra::FStreamSegmentReaderCommon::FStreamHandler::ReadData(void * IntoBuffer,int64 NumBytesToRead,int64 InFromOffset)
```

Границы Ctags · строки 5098–5172

```
5101 Цикл с условием — while(1)
5104   Если (ProgressReportCount && PrimaryTrackData.IsValid())
5106     Записывает в ProgressReportCount значение 0
5107     Вызывает MetricUpdateLock.Lock()
5108     Объявляет — Metrics::FSegmentDownloadStats currentDownloadStats = DownloadStats;
5109     Вызывает MetricUpdateLock.Unlock()
5110     Записывает в currentDownloadStats.DurationDelivered значение PrimaryTrackData->DurationSuccessfullyDelivered.GetAsSeconds()
5111     Записывает в currentDownloadStats.DurationDownloaded значение PrimaryTrackData->DurationSuccessfullyRead.GetAsSeconds()
5112     Записывает в currentDownloadStats.TimeToDownload значение (MEDIAutcTime::Current() - CurrentConnectionInfo.RequestStartTime).GetAsSeconds()
5113     Объявляет — FABRDownloadProgressDecision StreamSelectorDecision = StreamSelector->ReportDownloadProgress(currentDownloadStats);
5115     Если ((StreamSelectorDecision.Flags & FABRDownloadProgressDecision::EDecisionFlags::eABR_EmitPartialData) != 0)
5117       Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_Common_StreamReader)
5118       Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, Common_StreamReader)
5119       Записывает в bAllowEarlyEmitting значение true
5122       Вызывает EmitSamples(EEmitType::UntilBlocked)
5124     Если ((StreamSelectorDecision.Flags & FABRDownloadProgressDecision::EDecisionFlags::eABR_InsertFillerData) != 0)
5126       Записывает в bFillRemainingDuration значение true
5128     Если ((StreamSelectorDecision.Flags & FABRDownloadProgressDecision::EDecisionFlags::eABR_AbortDownload) != 0)
5132       Если (PrimaryTrackData->DurationSuccessfullyDelivered > FTimeValue::GetZero())
5134         Записывает в bFillRemainingDuration значение true
5136       Записывает в ABRAbortReason значение StreamSelectorDecision.Reason
5137       Записывает в bAbortedByABR значение true
5138       Возвращает -1
5142   Если (!ReadBuffer.WaitUntilSizeAvailable(ReadBuffer.ParsePos + NumBytesToRead, 1000 * 100))
5144     Если (HasErrored() || HasReadBeenAborted() || ReadBuffer.WasAborted())
5146       Возвращает -1
5149   Иначе
5151     Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_Common_StreamReader)
5152     Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, Common_StreamReader)
5153     Объявляет — FScopeLock lock(ReadBuffer.GetLock());
5154     Если (ReadBuffer.GetLinearReadSize() >= ReadBuffer.ParsePos + NumBytesToRead)
5156       Если (IntoBuffer)
5158         Вызывает FMemory::Memcpy(IntoBuffer, ReadBuffer.GetLinearReadData() + ReadBuffer.ParsePos, NumBytesToRead)
5160       Вызывает lock.Unlock()
5161       Обновляет ReadBuffer.ParsePos операцией += с NumBytesToRead
5162       Возвращает NumBytesToRead
5164     Иначе
5167       Вызывает lock.Unlock()
5168       Возвращает HasErrored() ? -1 : 0
```

<a id="sym-446601"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HasReachedEOF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 5179 · function

```
bool Electra::FStreamSegmentReaderCommon::FStreamHandler::HasReachedEOF() const
```

Границы Ctags · строки 5179–5182

```
5181 Возвращает !HasErrored() && ReadBuffer.GetEOD() && ReadBuffer.ParsePos >= ReadBuffer.GetLinearReadSize()
```

<a id="sym-446602"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HasReadBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 5189 · function

```
bool Electra::FStreamSegmentReaderCommon::FStreamHandler::HasReadBeenAborted() const
```

Границы Ctags · строки 5189–5192

```
5191 Возвращает bTerminate || bRequestCanceled || bAbortedByABR
```

<a id="sym-446603"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::GetCurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 5201 · function

```
int64 Electra::FStreamSegmentReaderCommon::FStreamHandler::GetCurrentOffset() const
```

Границы Ctags · строки 5201–5204

```
5203 Возвращает ReadBuffer.ParsePos
```

<a id="sym-446604"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::GetTotalSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 5206 · function

```
int64 Electra::FStreamSegmentReaderCommon::FStreamHandler::GetTotalSize() const
```

Границы Ctags · строки 5206–5209

```
5208 Возвращает HTTPRequest.IsValid() && HTTPRequest->ConnectionInfo.ContentLength > 0 ? HTTPRequest->ConnectionInfo.ContentLength : TNumericLimits<int64>::Max()
```

<a id="sym-446605"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::WaitUntilSizeAvailable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 5211 · function

```
bool Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::WaitUntilSizeAvailable(int64 SizeNeeded,int32 TimeoutMicroseconds)
```

Границы Ctags · строки 5211–5311

```
5213 Если (!bIsEncrypted || SizeNeeded <= 0)
5215   Возвращает ReceiveBuffer->WaitUntilSizeAvailable(SizeNeeded, TimeoutMicroseconds)
5217 Иначе
5219   Если (!bDecrypterReady)
5221     Если (BlockDecrypter->GetState() == ElectraCDM::ECDMState::WaitingForKey || BlockDecrypter->GetState() == ElectraCDM::ECDMState::Idle)
5223       Возвращает false
5225     Записывает в bIsDecrypterGood значение BlockDecrypter->GetState() == ElectraCDM::ECDMState::Ready
5226     Если (bIsDecrypterGood && !BlockDecrypterHandle)
5228       Объявляет — ElectraCDM::FMediaCDMSampleInfo si;
5229       Записывает в si.IV значение BlockDecrypterIV
5230       Записывает в si.DefaultKID значение BlockDecrypterKID
5231       Объявляет — ElectraCDM::ECDMError err = BlockDecrypter->BlockStreamDecryptStart(BlockDecrypterHandle, si);
5232       Если (err != ElectraCDM::ECDMError::Success)
5234         Записывает в bIsDecrypterGood значение false
5236       Записывает в BlockDecrypterBlockSize значение BlockDecrypterHandle ? BlockDecrypterHandle->BlockSize : 0
5237       Если (BlockDecrypterBlockSize <= 0)
5239         Записывает в bIsDecrypterGood значение false
5242     Записывает в bDecrypterReady значение true
5244   Если (!bIsDecrypterGood)
5246     Вызывает DecryptedDataBuffer.Abort()
5247     Вызывает DecryptedDataBuffer.SetHasErrored()
5248     Возвращает true
5252   Объявляет — int64 Needed = Align(SizeNeeded, BlockDecrypterBlockSize);
5253   Если (!ReceiveBuffer->WaitUntilSizeAvailable(Needed, TimeoutMicroseconds))
5255     Возвращает false
5258   Если (ReceiveBuffer->HasErrored())
5260     Вызывает DecryptedDataBuffer.SetHasErrored()
5261     Возвращает true
5263   Если (ReceiveBuffer->WasAborted())
5265     Вызывает DecryptedDataBuffer.Abort()
5266     Возвращает true
5269   Если (DecryptedDataBuffer.GetEOD() && !BlockDecrypterHandle)
5271     Возвращает true
5275   Объявляет — FScopeLock lock(ReceiveBuffer->GetLock());
5276   Объявляет — int64 SourceSizeAvail = ReceiveBuffer->GetLinearReadSize();
5277   Объявляет — bool bIsSourceAtEOS = ReceiveBuffer->GetEOD();
5278   Если (SourceSizeAvail >= Needed)
5280     Объявляет — int64 DecryptedSizeAvail = DecryptedDataBuffer.GetLinearReadSize();
5281     Объявляет — int64 NumNew = Needed - DecryptedSizeAvail;
5282     Вызывает DecryptedDataBuffer.EnlargeTo(SourceSizeAvail)
5283     Если (NumNew > 0 && BlockDecrypterHandle)
5285       Объявляет — uint8* NewDataToDecryptPtr = DecryptedDataBuffer.GetLinearWriteData(NumNew);
5286       Вызывает FMemory::Memcpy(NewDataToDecryptPtr, ReceiveBuffer->GetLinearReadData() + DecryptedSizeAvail, NumNew)
5287       Вызывает lock.Unlock()
5288       Объявляет — bool bIsLastBlock = bIsSourceAtEOS && Needed >= SourceSizeAvail;
5289       Объявляет — int32 NumDecrypted = 0;
5290       Объявляет — ElectraCDM::ECDMError Result = BlockDecrypter->BlockStreamDecryptInPlace(BlockDecrypterHandle, NumDecrypted, NewDataToDecryptPtr, (int32)NumNew, bIsLastBlock);
5291       Вызывает DecryptedDataBuffer.AppendedNewData(NumDecrypted)
5292       Вызывает check(Result == ElectraCDM::ECDMError::Success)
5293       Вызывает check(bIsLastBlock || NumDecrypted == NumNew)
5294       Если (bIsLastBlock)
5296         Вызывает DecryptedDataBuffer.SetEOD()
5297         Записывает в Result значение BlockDecrypter->BlockStreamDecryptEnd(BlockDecrypterHandle)
5298         Записывает в BlockDecrypterHandle значение nullptr
5302   Иначе
5305     Вызывает DecryptedDataBuffer.SetEOD()
5306     Вызывает BlockDecrypter->BlockStreamDecryptEnd(BlockDecrypterHandle)
5307     Записывает в BlockDecrypterHandle значение nullptr
5309   Возвращает true
```

<a id="sym-446606"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::GetLock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 5313 · function

```
FCriticalSection * Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::GetLock()
```

Границы Ctags · строки 5313–5317

```
5315 Вызывает check(ReceiveBuffer.IsValid())
5316 Возвращает !bIsEncrypted ? ReceiveBuffer->GetLock() : DecryptedDataBuffer.GetLock()
```

<a id="sym-446607"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::GetLinearReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 5319 · function

```
const uint8 * Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::GetLinearReadData() const
```

Границы Ctags · строки 5319–5323

```
5321 Вызывает check(ReceiveBuffer.IsValid())
5322 Возвращает !bIsEncrypted ? ReceiveBuffer->GetLinearReadData() : DecryptedDataBuffer.GetLinearReadData()
```

<a id="sym-446608"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::GetLinearReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 5325 · function

```
uint8 * Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::GetLinearReadData()
```

Границы Ctags · строки 5325–5329

```
5327 Вызывает check(ReceiveBuffer.IsValid())
5328 Возвращает !bIsEncrypted ? ReceiveBuffer->GetLinearReadData() : DecryptedDataBuffer.GetLinearReadData()
```

<a id="sym-446609"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::GetLinearReadSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 5331 · function

```
int64 Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::GetLinearReadSize() const
```

Границы Ctags · строки 5331–5335

```
5333 Вызывает check(ReceiveBuffer.IsValid())
5334 Возвращает !bIsEncrypted ? ReceiveBuffer->GetLinearReadSize() : DecryptedDataBuffer.GetLinearReadSize()
```

<a id="sym-446610"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::GetEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 5337 · function

```
bool Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::GetEOD() const
```

Границы Ctags · строки 5337–5341

```
5339 Вызывает check(ReceiveBuffer.IsValid())
5340 Возвращает !bIsEncrypted ? ReceiveBuffer->GetEOD() : DecryptedDataBuffer.GetEOD()
```

<a id="sym-446611"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::WasAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.cpp, строка 5343 · function

```
bool Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::WasAborted() const
```

Границы Ctags · строки 5343–5347

```
5345 Вызывает check(ReceiveBuffer.IsValid())
5346 Возвращает !bIsEncrypted ? ReceiveBuffer->WasAborted() : DecryptedDataBuffer.WasAborted()
```

<a id="sym-446612"></a>

## Electra::FParsedMOOVCommon::~FParsedMOOVCommon

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 33 · prototype

```
Electra::FParsedMOOVCommon::~FParsedMOOVCommon()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446613"></a>

## Electra::FParsedMOOVCommon::Parse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 45 · function

```
bool Electra::FParsedMOOVCommon::Parse(TConstArrayView<uint8> InInitSegmentData)
```

AST · строки 45–76

```
47 Объявляет — TSharedPtr<MP4Boxes::FMP4BoxMOOV, ESPMode::ThreadSafe> MOOV;
48 Объявляет — TArray<TSharedPtr<MP4Utilities::FMP4BoxData, ESPMode::ThreadSafe>> RootBoxes;
49 Если (MP4Utilities::FMP4BoxLocator::LocateAndReadRootBoxesFromBuffer(RootBoxes, InInitSegmentData))
51   Объявляет — TArray<TSharedPtr<MP4Boxes::FMP4BoxBase, ESPMode::ThreadSafe>> ParsedRootBoxes;
52   Вызывает ParsedRootBoxes.SetNum(RootBoxes.Num())
53   Цикл — for(int32 i=0; i<RootBoxes.Num(); ++i)
55     Объявляет — MP4Boxes::FMP4BoxTreeParser tp;
56     Если (tp.ParseBoxTree(RootBoxes[i]))
58       Записывает в ParsedRootBoxes[i] значение tp.GetBoxTree()
59       Если (ParsedRootBoxes[i]->GetType() == MP4Utilities::MakeBoxAtom('m','o','o','v'))
61         Записывает в MOOV значение StaticCastSharedPtr<MP4Boxes::FMP4BoxMOOV>(ParsedRootBoxes[i])
62         Выходит из ближайшего цикла или switch — break;
65     Иначе
67       Возвращает false
70   Если (MOOV)
72     Возвращает Parse(MOOV)
75 Возвращает false
```

<a id="sym-446614"></a>

## Electra::FParsedMOOVCommon::Parse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 78 · function

```
bool Electra::FParsedMOOVCommon::Parse(TSharedPtr<MP4Boxes::FMP4BoxMOOV,ESPMode::ThreadSafe> InMOOV)
```

AST · строки 78–124

```
80 Если (!InMOOV)
82   Возвращает false
84 Записывает в MoovBox значение InMOOV
85 Записывает в MvexBox значение MoovBox->FindBoxRecursive<MP4Boxes::FMP4BoxMVEX>(MP4Utilities::MakeBoxAtom('m','v','e','x'), 0)
86 Если (!MvexBox)
88   Возвращает false
90 Объявляет — auto Udta = MoovBox->FindBoxRecursive<MP4Boxes::FMP4BoxUDTA>(MP4Utilities::MakeBoxAtom('u','d','t','a'), 0);
91 Записывает в MetaBox значение Udta ? Udta->FindBoxRecursive<MP4Boxes::FMP4BoxMETA>(MP4Utilities::MakeBoxAtom('m','e','t','a'), 0) : nullptr
92 Объявляет — TArray<TSharedPtr<MP4Boxes::FMP4BoxTRAK, ESPMode::ThreadSafe>> AllTracks;
93 Вызывает MoovBox->GetAllBoxInstances(AllTracks, MP4Utilities::MakeBoxAtom('t','r','a','k'))
94 Цикл — for(int32 nTk=0; nTk<AllTracks.Num(); ++nTk)
96   Объявляет — auto Tkhd = AllTracks[nTk]->FindBoxRecursive<MP4Boxes::FMP4BoxTKHD>(MP4Utilities::MakeBoxAtom('t','k','h','d'), 0);
97   Объявляет — auto Mdhd = AllTracks[nTk]->FindBoxRecursive<MP4Boxes::FMP4BoxMDHD>(MP4Utilities::MakeBoxAtom('m','d','h','d'), 1);
98   Если (!Tkhd || !Mdhd)
100     Переходит к следующей итерации — continue;
102   Объявляет — FTrackInfo ti;
103   Записывает в ti.TrakBox значение AllTracks[nTk]
104   Записывает в ti.TrackID значение Tkhd->GetTrackID()
105   Записывает в ti.TrackTimescale значение Mdhd->GetTimescale()
107   Объявляет — FString Msg;
108   Если (!ElectraDecodersUtil::MP4::GetTrackFormatInfo(Msg, ti.CodecFormat, ti.DrmFormat, ti.DecoderInformation, AllTracks[nTk], ti.TrackID, true))
110     Переходит к следующей итерации — continue;
112   Если (!ti.DecoderInformation.bIsDecodable)
114     Переходит к следующей итерации — continue;
116   Если (ti.CodecFormat.Type != FCodecTypeFormat::EType::Video && ti.CodecFormat.Type != FCodecTypeFormat::EType::Audio && ti.CodecFormat.Type != FCodecTypeFormat::EType::Subtitle)
118     Переходит к следующей итерации — continue;
120   Вызывает TrackMap.Add(ti.TrackID, ti)
122 Вызывает MoovBox->GetAllBoxInstances(PsshBoxes, MP4Utilities::MakeBoxAtom('p','s','s','h'))
123 Возвращает true
```

<a id="sym-446615"></a>

## Electra::FParsedMOOVCommon::GetTrackMap

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 126 · function

```
const TMap<uint32,FTrackInfo> & Electra::FParsedMOOVCommon::GetTrackMap() const
```

Границы Ctags · строки 126–127

```
127 Возвращает TrackMap
```

<a id="sym-446616"></a>

## Electra::FParsedMOOVCommon::GetMVEXBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 129 · function

```
TSharedPtr<MP4Boxes::FMP4BoxMVEX,ESPMode::ThreadSafe> Electra::FParsedMOOVCommon::GetMVEXBox() const
```

AST · строки 129–130

```
130 Возвращает MvexBox
```

<a id="sym-446617"></a>

## Electra::FParsedMOOVCommon::GetMETABox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 132 · function

```
TSharedPtr<MP4Boxes::FMP4BoxMETA,ESPMode::ThreadSafe> Electra::FParsedMOOVCommon::GetMETABox() const
```

AST · строки 132–133

```
133 Возвращает MetaBox
```

<a id="sym-446618"></a>

## Electra::FParsedMOOVCommon::GetPSSHBoxes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 134 · function

```
const TArray<TSharedPtr<MP4Boxes::FMP4BoxPSSH,ESPMode::ThreadSafe>> & Electra::FParsedMOOVCommon::GetPSSHBoxes() const
```

Границы Ctags · строки 134–135

```
135 Возвращает PsshBoxes
```

<a id="sym-446619"></a>

## Electra::FProducerReferenceTimeInfo::GetWallclockTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 153 · function

```
FTimeValue Electra::FProducerReferenceTimeInfo::GetWallclockTime() const
```

AST · строки 153–154

```
154 Возвращает WallclockTime
```

<a id="sym-446620"></a>

## Electra::FProducerReferenceTimeInfo::GetPresentationTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 155 · function

```
uint64 Electra::FProducerReferenceTimeInfo::GetPresentationTime() const
```

AST · строки 155–156

```
156 Возвращает PresentationTime
```

<a id="sym-446621"></a>

## Electra::FProducerReferenceTimeInfo::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 157 · function

```
uint32 Electra::FProducerReferenceTimeInfo::GetID() const
```

AST · строки 157–158

```
158 Возвращает ID
```

<a id="sym-446622"></a>

## Electra::FProducerReferenceTimeInfo::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 159 · function

```
EType Electra::FProducerReferenceTimeInfo::GetType() const
```

AST · строки 159–160

```
160 Возвращает Type
```

<a id="sym-446623"></a>

## Electra::FProducerReferenceTimeInfo::GetIsInband

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 161 · function

```
bool Electra::FProducerReferenceTimeInfo::GetIsInband() const
```

AST · строки 161–162

```
162 Возвращает bInband
```

<a id="sym-446624"></a>

## Electra::FSegmentInformationCommon::CalculateASAST

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 225 · function

```
FTimeValue Electra::FSegmentInformationCommon::CalculateASAST(const FTimeValue & AST,const FTimeValue & PeriodStart,bool bIsStatic)
```

AST · строки 225–240

```
227 Если (bIsStatic)
229   Возвращает AST
231 Иначе
233   Если (ATO < FTimeValue::GetPositiveInfinity())
235     Возвращает AST + PeriodStart + FTimeValue(Time - PTO - EPTdelta + Duration, Timescale) - ATO
238   Возвращает FTimeValue::GetZero()
```

<a id="sym-446625"></a>

## Electra::FSegmentInformationCommon::CalculateSAET

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 241 · function

```
FTimeValue Electra::FSegmentInformationCommon::CalculateSAET(const FTimeValue & AST,const FTimeValue & PeriodStart,const FTimeValue & MPDAET,const FTimeValue & TSB,bool bIsStatic)
```

AST · строки 241–261

```
243 Если (bIsStatic)
246   Если (MPDAET.IsValid())
248     Возвращает MPDAET
250   Возвращает FTimeValue::GetPositiveInfinity()
252 Иначе
255   Если (MPDAET.IsValid())
257     Возвращает MPDAET
259   Возвращает AST + PeriodStart + FTimeValue(Time - PTO - EPTdelta + Duration * 2, Timescale) + (TSB.IsValid() ? TSB : FTimeValue::GetPositiveInfinity())
```

<a id="sym-446626"></a>

## Electra::FStreamSegmentRequestCommon::FStreamSegmentRequestCommon

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 268 · prototype

```
Electra::FStreamSegmentRequestCommon::FStreamSegmentRequestCommon()
```

[Разбор связанной реализации](symbols-0447.md#sym-446521)

<a id="sym-446627"></a>

## Electra::FStreamSegmentRequestCommon::~FStreamSegmentRequestCommon

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 269 · prototype

```
Electra::FStreamSegmentRequestCommon::~FStreamSegmentRequestCommon()
```

[Разбор связанной реализации](symbols-0447.md#sym-446522)

<a id="sym-446628"></a>

## Electra::FStreamSegmentRequestCommon::SetPlaybackSequenceID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 271 · prototype

```
void Electra::FStreamSegmentRequestCommon::SetPlaybackSequenceID(uint32 PlaybackSequenceID)
```

[Разбор связанной реализации](symbols-0447.md#sym-446523)

<a id="sym-446629"></a>

## Electra::FStreamSegmentRequestCommon::GetPlaybackSequenceID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 272 · prototype

```
uint32 Electra::FStreamSegmentRequestCommon::GetPlaybackSequenceID() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446524)

<a id="sym-446630"></a>

## Electra::FStreamSegmentRequestCommon::SetExecutionDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 274 · prototype

```
void Electra::FStreamSegmentRequestCommon::SetExecutionDelay(const FTimeValue & UTCNow,const FTimeValue & ExecutionDelay)
```

[Разбор связанной реализации](symbols-0447.md#sym-446525)

<a id="sym-446631"></a>

## Electra::FStreamSegmentRequestCommon::GetExecuteAtUTCTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 275 · prototype

```
FTimeValue Electra::FStreamSegmentRequestCommon::GetExecuteAtUTCTime() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446526)

<a id="sym-446632"></a>

## Electra::FStreamSegmentRequestCommon::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 277 · prototype

```
EStreamType Electra::FStreamSegmentRequestCommon::GetType() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446527)

<a id="sym-446633"></a>

## Electra::FStreamSegmentRequestCommon::GetDependentStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 279 · prototype

```
void Electra::FStreamSegmentRequestCommon::GetDependentStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutDependentStreams) const
```

[Разбор связанной реализации](symbols-0447.md#sym-446528)

<a id="sym-446634"></a>

## Electra::FStreamSegmentRequestCommon::GetRequestedStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 280 · prototype

```
void Electra::FStreamSegmentRequestCommon::GetRequestedStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutRequestedStreams)
```

[Разбор связанной реализации](symbols-0447.md#sym-446529)

<a id="sym-446635"></a>

## Electra::FStreamSegmentRequestCommon::GetEndedStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 281 · prototype

```
void Electra::FStreamSegmentRequestCommon::GetEndedStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutAlreadyEndedStreams)
```

[Разбор связанной реализации](symbols-0447.md#sym-446530)

<a id="sym-446636"></a>

## Electra::FStreamSegmentRequestCommon::GetFirstPTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 283 · prototype

```
FTimeValue Electra::FStreamSegmentRequestCommon::GetFirstPTS() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446531)

<a id="sym-446637"></a>

## Electra::FStreamSegmentRequestCommon::GetTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 284 · prototype

```
FTimeRange Electra::FStreamSegmentRequestCommon::GetTimeRange() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446532)

<a id="sym-446638"></a>

## Electra::FStreamSegmentRequestCommon::GetQualityIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 286 · prototype

```
int32 Electra::FStreamSegmentRequestCommon::GetQualityIndex() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446533)

<a id="sym-446639"></a>

## Electra::FStreamSegmentRequestCommon::GetBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 287 · prototype

```
int32 Electra::FStreamSegmentRequestCommon::GetBitrate() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446534)

<a id="sym-446640"></a>

## Electra::FStreamSegmentRequestCommon::GetDownloadStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 289 · prototype

```
void Electra::FStreamSegmentRequestCommon::GetDownloadStats(Metrics::FSegmentDownloadStats & OutStats) const
```

[Разбор связанной реализации](symbols-0447.md#sym-446535)

<a id="sym-446641"></a>

## Electra::FStreamSegmentRequestCommon::GetStartupDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 290 · prototype

```
bool Electra::FStreamSegmentRequestCommon::GetStartupDelay(FTimeValue & OutStartTime,FTimeValue & OutTimeIntoSegment,FTimeValue & OutSegmentDuration) const
```

[Разбор связанной реализации](symbols-0447.md#sym-446536)

<a id="sym-446642"></a>

## Electra::FStreamSegmentRequestCommon::FTimestampVars::FSegmentTimes::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 353 · function

```
void Electra::FStreamSegmentRequestCommon::FTimestampVars::FSegmentTimes::Reset()
```

AST · строки 353–359

```
355 Цикл — for(int32 i=0; i<4; ++i)
357   Вызывает First[i].SetToInvalid()
```

<a id="sym-446643"></a>

## Electra::FStreamSegmentRequestCommon::DECLARE_DELEGATE_OneParam

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 386 · prototype

```
Electra::FStreamSegmentRequestCommon::DECLARE_DELEGATE_OneParam(FFirstTimestampReceivedDelegate,TSharedPtrTS<FStreamSegmentRequestCommon>)
```

Явное объявление · строки 386–386

```
Объявляет одноадресный делегат. Аргументы объявления — (FFirstTimestampReceivedDelegate,TSharedPtrTS<FStreamSegmentRequestCommon>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-446644"></a>

## Electra::FStreamSegmentReaderCommon::FStreamSegmentReaderCommon

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 450 · prototype

```
Electra::FStreamSegmentReaderCommon::FStreamSegmentReaderCommon()
```

[Разбор связанной реализации](symbols-0447.md#sym-446539)

<a id="sym-446645"></a>

## Electra::FStreamSegmentReaderCommon::~FStreamSegmentReaderCommon

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 451 · prototype

```
Electra::FStreamSegmentReaderCommon::~FStreamSegmentReaderCommon()
```

[Разбор связанной реализации](symbols-0447.md#sym-446540)

<a id="sym-446646"></a>

## Electra::FStreamSegmentReaderCommon::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 453 · prototype

```
UEMediaError Electra::FStreamSegmentReaderCommon::Create(IPlayerSessionServices * PlayerSessionService,const CreateParam & InCreateParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-446647"></a>

## Electra::FStreamSegmentReaderCommon::LoadsMultiplexedTracksSequentially

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 454 · prototype

```
bool Electra::FStreamSegmentReaderCommon::LoadsMultiplexedTracksSequentially()
```

[Разбор связанной реализации](symbols-0447.md#sym-446542)

<a id="sym-446648"></a>

## Electra::FStreamSegmentReaderCommon::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 455 · prototype

```
void Electra::FStreamSegmentReaderCommon::Close()
```

[Разбор связанной реализации](symbols-0447.md#sym-446543)

<a id="sym-446649"></a>

## Electra::FStreamSegmentReaderCommon::AddRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 458 · prototype

```
EAddResult Electra::FStreamSegmentReaderCommon::AddRequest(uint32 CurrentPlaybackSequenceID,TSharedPtrTS<IStreamSegment> Request)
```

[Разбор связанной реализации](symbols-0447.md#sym-446544)

Комментарий исходника

```
! Adds a request to read from a stream
```

<a id="sym-446650"></a>

## Electra::FStreamSegmentReaderCommon::CancelRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 461 · prototype

```
void Electra::FStreamSegmentReaderCommon::CancelRequest(EStreamType StreamType,bool bSilent)
```

[Разбор связанной реализации](symbols-0447.md#sym-446545)

Комментарий исходника

```
! Cancels any ongoing requests of the given stream type. Silent cancellation will not notify OnFragmentClose() or OnFragmentReachedEOS().
```

<a id="sym-446651"></a>

## Electra::FStreamSegmentReaderCommon::CancelRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 464 · prototype

```
void Electra::FStreamSegmentReaderCommon::CancelRequests()
```

[Разбор связанной реализации](symbols-0447.md#sym-446546)

Комментарий исходника

```
! Cancels all pending requests.
```

<a id="sym-446652"></a>

## Electra::FStreamSegmentReaderCommon::ELECTRA_IMPL_DEFAULT_ERROR_METHODS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 467 · prototype

```
Electra::FStreamSegmentReaderCommon::ELECTRA_IMPL_DEFAULT_ERROR_METHODS(CommonSegmentReader)
```

[Одноимённые определения макроса](macros.md#macro-502)

<a id="sym-446653"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::FReadBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 501 · function

```
Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::FReadBuffer()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 501–502

```
502 Вызывает Reset()
```

<a id="sym-446654"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::~FReadBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 503 · function

```
Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::~FReadBuffer()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 503–504

```
504 Вызывает Reset()
```

<a id="sym-446655"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 506 · function

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::Reset()
```

AST · строки 506–522

```
508 Вызывает ReceiveBuffer.Reset()
509 Записывает в ParsePos значение 0
510 Записывает в bIsEncrypted значение false
511 Записывает в bDecrypterReady значение false
512 Записывает в bIsDecrypterGood значение false
513 Если (BlockDecrypter.IsValid() && BlockDecrypterHandle)
515   Вызывает BlockDecrypter->BlockStreamDecryptEnd(BlockDecrypterHandle)
517 Вызывает BlockDecrypter.Reset()
518 Вызывает BlockDecrypterIV.Empty()
519 Вызывает BlockDecrypterKID.Empty()
520 Записывает в BlockDecrypterHandle значение nullptr
521 Вызывает DecryptedDataBuffer.Reset()
```

<a id="sym-446656"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::DidDecryptionFail

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 524 · function

```
bool Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::DidDecryptionFail() const
```

AST · строки 524–525

```
525 Возвращает bIsEncrypted && bDecrypterReady && !bIsDecrypterGood
```

<a id="sym-446657"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::WaitUntilSizeAvailable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 526 · prototype

```
bool Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::WaitUntilSizeAvailable(int64 SizeNeeded,int32 TimeoutMicroseconds)
```

[Разбор связанной реализации](symbols-0447.md#sym-446605)

<a id="sym-446658"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::GetLock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 527 · prototype

```
FCriticalSection * Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::GetLock()
```

[Разбор связанной реализации](symbols-0447.md#sym-446606)

<a id="sym-446659"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::GetLinearReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 528 · prototype

```
const uint8 * Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::GetLinearReadData() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446607)

<a id="sym-446660"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::GetLinearReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 529 · prototype

```
uint8 * Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::GetLinearReadData()
```

[Разбор связанной реализации](symbols-0447.md#sym-446608)

<a id="sym-446661"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::GetLinearReadSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 530 · prototype

```
int64 Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::GetLinearReadSize() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446609)

<a id="sym-446662"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::GetEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 531 · prototype

```
bool Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::GetEOD() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446610)

<a id="sym-446663"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::WasAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 532 · prototype

```
bool Electra::FStreamSegmentReaderCommon::FStreamHandler::FReadBuffer::WasAborted() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446611)

<a id="sym-446664"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FActiveTrackData::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 556 · function

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::FActiveTrackData::Reset()
```

AST · строки 556–582

```
558 Вызывает BufferSourceInfo.Reset()
559 Вызывает DurationSuccessfullyRead.SetToZero()
560 Вызывает DurationSuccessfullyDelivered.SetToZero()
561 Вызывает AverageDuration.SetToZero()
562 Вызывает LargestDTS.SetToInvalid()
563 Вызывает SmallestPTS.SetToInvalid()
564 Вызывает LargestPTS.SetToInvalid()
565 Записывает в NumAddedTotal значение 0
566 Записывает в bIsFirstInSequence значение true
567 Записывает в bReadPastLastPTS значение false
568 Записывает в bTaggedLastSample значение false
569 Записывает в bGotAllSamples значение false
571 Вызывает AccessUnitFIFO.Empty()
572 Вызывает SortedAccessUnitFIFO.Empty()
573 Вызывает CSD.Reset()
574 Записывает в StreamType значение EStreamType::Unsupported
575 Записывает в Bitrate значение 0
576 Записывает в bNeedToRecalculateDurations значение false
578 Вызывает DefaultDurationFromCSD.SetToInvalid()
580 Записывает в PrevPTS90k значение 0
581 Записывает в PrevDTS90k значение 0
```

<a id="sym-446665"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FActiveTrackData::FSample::FSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 589 · function

```
Electra::FStreamSegmentReaderCommon::FStreamHandler::FActiveTrackData::FSample::FSample(FAccessUnit * InAU,uint32 InSequentialIndex)
```

AST · строки 589–589

```
589 Инициализирует — : PTS(InAU->PTS), AU(InAU), SequentialIndex(InSequentialIndex)
589 Вызывает InAU->AddRef()
```

<a id="sym-446666"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FActiveTrackData::FSample::FSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 590 · function

```
Electra::FStreamSegmentReaderCommon::FStreamHandler::FActiveTrackData::FSample::FSample(const FSample & rhs)
```

AST · строки 590–598

```
592 Записывает в PTS значение rhs.PTS
593 Записывает в SequentialIndex значение rhs.SequentialIndex
594 Если ((AU = rhs.AU) != nullptr)
596   Вызывает AU->AddRef()
```

<a id="sym-446667"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FActiveTrackData::FSample::Release

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 599 · function

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::FActiveTrackData::FSample::Release()
```

AST · строки 599–603

```
601 Вызывает FAccessUnit::Release(AU)
602 Записывает в AU значение nullptr
```

<a id="sym-446668"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FActiveTrackData::FSample::~FSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 604 · function

```
Electra::FStreamSegmentReaderCommon::FStreamHandler::FActiveTrackData::FSample::~FSample()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 604–607

```
606 Вызывает Release()
```

<a id="sym-446669"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FActiveTrackData::AddAccessUnit

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 610 · function

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::FActiveTrackData::AddAccessUnit(FAccessUnit * InAU)
```

AST · строки 610–639

```
612 Если (InAU)
614   Вызывает AccessUnitFIFO.Emplace(FActiveTrackData::FSample(InAU, NumAddedTotal))
615   Если (bNeedToRecalculateDurations)
617     Вызывает SortedAccessUnitFIFO.Emplace(FActiveTrackData::FSample(InAU, NumAddedTotal))
618     Вызывает SortedAccessUnitFIFO.Sort([](const FActiveTrackData::FSample& a, const FActiveTrackData::FSample& b){return a.PTS < b.PTS;})
621   Если ((!AverageDuration.IsValid() || AverageDuration.IsZero()) && InAU->Duration.IsValid() && InAU->Duration > FTimeValue::GetZero())
623     Записывает в AverageDuration значение InAU->Duration
625   Если (!LargestDTS.IsValid() || InAU->DTS > LargestDTS)
627     Записывает в LargestDTS значение InAU->DTS
629   Если (!SmallestPTS.IsValid() || InAU->PTS < SmallestPTS)
631     Записывает в SmallestPTS значение InAU->PTS
633   Если (!LargestPTS.IsValid() || AccessUnitFIFO.Last().AU->PTS > LargestPTS)
635     Записывает в LargestPTS значение AccessUnitFIFO.Last().AU->PTS
637   Операция — ++NumAddedTotal
```

<a id="sym-446670"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FActiveTrackData::AddAccessUnit::__anonee5a180b0102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 618 · function

```
Electra::FStreamSegmentReaderCommon::FStreamHandler::FActiveTrackData::AddAccessUnit::__anonee5a180b0102(const FActiveTrackData::FSample& a, const FActiveTrackData::FSample& b)
```

Лямбда AST · строки 618–618

```
618 Захват лямбды — []
618 Возвращает a.PTS < b.PTS
```

<a id="sym-446671"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FBoxDataLoader::FBoxDataLoader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 675 · function

```
Electra::FStreamSegmentReaderCommon::FStreamHandler::FBoxDataLoader::FBoxDataLoader(IGenericDataReader * InGenericReader)
```

AST · строки 675–677

```
676 Инициализирует — : GenericReader(InGenericReader)
677 Пустое тело функции.
```

<a id="sym-446672"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FBoxDataLoader::~FBoxDataLoader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 678 · prototype

```
Electra::FStreamSegmentReaderCommon::FStreamHandler::FBoxDataLoader::~FBoxDataLoader()
```

Явное объявление · строки 678–678

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446673"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FBoxDataLoader::ReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 679 · function

```
int64 Electra::FStreamSegmentReaderCommon::FStreamHandler::FBoxDataLoader::ReadData(void * InOutBuffer,int64 InNumBytes,int64 InFromOffset,FCancellationCheckDelegate InCheckCancellationDelegate)
```

AST · строки 679–684

```
681 Вызывает check(InFromOffset == GetCurrentFileOffset())
682 Объявляет — int64 nr = GenericReader->ReadData(InOutBuffer, InNumBytes, InFromOffset);
683 Возвращает nr == InNumBytes ? nr : GenericReader->HasReadBeenAborted() ? EResult::Canceled : EResult::ReadError
```

<a id="sym-446674"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FBoxDataLoader::GetTotalFileSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 685 · function

```
int64 Electra::FStreamSegmentReaderCommon::FStreamHandler::FBoxDataLoader::GetTotalFileSize()
```

Возвращает результат GenericReader->GetTotalSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 685–686

```
686 Возвращает GenericReader->GetTotalSize()
```

<a id="sym-446675"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FBoxDataLoader::GetCurrentFileOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 687 · function

```
int64 Electra::FStreamSegmentReaderCommon::FStreamHandler::FBoxDataLoader::GetCurrentFileOffset()
```

Возвращает результат GenericReader->GetCurrentOffset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 687–688

```
688 Возвращает GenericReader->GetCurrentOffset()
```

<a id="sym-446676"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FBoxDataLoader::HasReachedEOF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 689 · function

```
bool Electra::FStreamSegmentReaderCommon::FStreamHandler::FBoxDataLoader::HasReachedEOF()
```

Возвращает результат GenericReader->HasReachedEOF без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 689–690

```
690 Возвращает GenericReader->HasReachedEOF()
```

<a id="sym-446677"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FBoxDataLoader::GetLastError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 691 · function

```
FString Electra::FStreamSegmentReaderCommon::FStreamHandler::FBoxDataLoader::GetLastError()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 691–692

```
692 Возвращает FString()
```

<a id="sym-446678"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FStreamHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 697 · prototype

```
Electra::FStreamSegmentReaderCommon::FStreamHandler::FStreamHandler()
```

[Разбор связанной реализации](symbols-0447.md#sym-446547)

<a id="sym-446679"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::~FStreamHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 698 · prototype

```
Electra::FStreamSegmentReaderCommon::FStreamHandler::~FStreamHandler()
```

[Разбор связанной реализации](symbols-0447.md#sym-446548)

<a id="sym-446680"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::Cancel

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 699 · prototype

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::Cancel(bool bSilent)
```

[Разбор связанной реализации](symbols-0447.md#sym-446549)

<a id="sym-446681"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::SignalWork

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 700 · prototype

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::SignalWork()
```

[Разбор связанной реализации](symbols-0447.md#sym-446550)

<a id="sym-446682"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::WorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 701 · prototype

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::WorkerThread()
```

[Разбор связанной реализации](symbols-0447.md#sym-446551)

<a id="sym-446683"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::SetError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 702 · prototype

```
EHandleResult Electra::FStreamSegmentReaderCommon::FStreamHandler::SetError(const FString & InMessage,uint16 InCode)
```

[Разбор связанной реализации](symbols-0447.md#sym-446552)

<a id="sym-446684"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HasErrored

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 703 · prototype

```
bool Electra::FStreamSegmentReaderCommon::FStreamHandler::HasErrored() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446553)

<a id="sym-446685"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 704 · prototype

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

[Разбор связанной реализации](symbols-0447.md#sym-446554)

<a id="sym-446686"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HTTPProgressCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 705 · prototype

```
int32 Electra::FStreamSegmentReaderCommon::FStreamHandler::HTTPProgressCallback(const IElectraHttpManager::FRequest * Request)
```

[Разбор связанной реализации](symbols-0447.md#sym-446555)

<a id="sym-446687"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HTTPCompletionCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 706 · prototype

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::HTTPCompletionCallback(const IElectraHttpManager::FRequest * Request)
```

[Разбор связанной реализации](symbols-0447.md#sym-446556)

<a id="sym-446688"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HTTPUpdateStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 707 · prototype

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::HTTPUpdateStats(const FTimeValue & CurrentTime,const IElectraHttpManager::FRequest * Request)
```

[Разбор связанной реализации](symbols-0447.md#sym-446557)

<a id="sym-446689"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 709 · prototype

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleRequest()
```

[Разбор связанной реализации](symbols-0447.md#sym-446558)

<a id="sym-446690"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::SetupSegmentDownloadStatsFromConnectionInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 710 · prototype

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::SetupSegmentDownloadStatsFromConnectionInfo(const HTTP::FConnectionInfo & ci)
```

[Разбор связанной реализации](symbols-0447.md#sym-446560)

<a id="sym-446691"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::FetchInitSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 711 · prototype

```
bool Electra::FStreamSegmentReaderCommon::FStreamHandler::FetchInitSegment(TSharedPtrTS<FStreamSegmentRequestCommon> InRequest)
```

[Разбор связанной реализации](symbols-0447.md#sym-446561)

<a id="sym-446692"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::TriggerMediaSegmentDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 712 · prototype

```
EMediaSegmentTriggerResult Electra::FStreamSegmentReaderCommon::FStreamHandler::TriggerMediaSegmentDownload(TSharedPtrTS<FStreamSegmentRequestCommon> InRequest)
```

[Разбор связанной реализации](symbols-0447.md#sym-446566)

<a id="sym-446693"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleCommonMediaBegin

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 713 · prototype

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleCommonMediaBegin(TSharedPtrTS<FStreamSegmentRequestCommon> InRequest)
```

[Разбор связанной реализации](symbols-0447.md#sym-446567)

<a id="sym-446694"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleCommonMediaEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 714 · prototype

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleCommonMediaEnd(EHandleResult InSegmentResult,TSharedPtrTS<FStreamSegmentRequestCommon> InRequest)
```

[Разбор связанной реализации](symbols-0447.md#sym-446568)

<a id="sym-446695"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4Media

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 715 · prototype

```
EHandleResult Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4Media(TSharedPtrTS<FStreamSegmentRequestCommon> InRequest)
```

[Разбор связанной реализации](symbols-0447.md#sym-446574)

<a id="sym-446696"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4MediaLegacy

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 716 · prototype

```
EHandleResult Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4MediaLegacy(TSharedPtrTS<FStreamSegmentRequestCommon> InRequest)
```

[Разбор связанной реализации](symbols-0447.md#sym-446578)

<a id="sym-446697"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMKVMedia

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 717 · prototype

```
EHandleResult Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMKVMedia(TSharedPtrTS<FStreamSegmentRequestCommon> InRequest)
```

[Разбор связанной реализации](symbols-0447.md#sym-446579)

<a id="sym-446698"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleTSMedia

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 718 · prototype

```
EHandleResult Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleTSMedia(TSharedPtrTS<FStreamSegmentRequestCommon> InRequest)
```

[Разбор связанной реализации](symbols-0447.md#sym-446582)

<a id="sym-446699"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleID3RawMedia

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 719 · prototype

```
EHandleResult Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleID3RawMedia(TSharedPtrTS<FStreamSegmentRequestCommon> InRequest,int32 InID3HeaderSize)
```

[Разбор связанной реализации](symbols-0447.md#sym-446583)

<a id="sym-446700"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleSideloadedMedia

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 720 · prototype

```
EHandleResult Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleSideloadedMedia(TSharedPtrTS<FStreamSegmentRequestCommon> InRequest)
```

[Разбор связанной реализации](symbols-0447.md#sym-446586)

<a id="sym-446701"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleRawSubtitleMedia

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 721 · prototype

```
EHandleResult Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleRawSubtitleMedia(TSharedPtrTS<FStreamSegmentRequestCommon> InRequest)
```

[Разбор связанной реализации](symbols-0447.md#sym-446587)

<a id="sym-446702"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleFillerDataSetup

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 722 · prototype

```
EHandleResult Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleFillerDataSetup(TSharedPtrTS<FStreamSegmentRequestCommon> InRequest)
```

[Разбор связанной реализации](symbols-0447.md#sym-446572)

<a id="sym-446703"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::InsertFillerData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 723 · prototype

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::InsertFillerData(TSharedPtrTS<FActiveTrackData> InActiveTrackData,TSharedPtrTS<FStreamSegmentRequestCommon> InRequest)
```

[Разбор связанной реализации](symbols-0447.md#sym-446588)

<a id="sym-446704"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::CheckForInbandDASHEvents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 724 · prototype

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::CheckForInbandDASHEvents(const TSharedPtrTS<FStreamSegmentRequestCommon> & InRequest)
```

[Разбор связанной реализации](symbols-0447.md#sym-446589)

<a id="sym-446705"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4Metadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 725 · prototype

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4Metadata(const TSharedPtrTS<FStreamSegmentRequestCommon> & InRequest,const TSharedPtr<MP4Boxes::FMP4BoxMETA,ESPMode::ThreadSafe> & InMoovMetaBox,const TSharedPtr<MP4Boxes::FMP4BoxMETA,ESPMode::ThreadSafe> & InMoofMetaBox)
```

[Разбор связанной реализации](symbols-0447.md#sym-446593)

<a id="sym-446706"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4EventMessages

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 726 · prototype

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4EventMessages(const TSharedPtrTS<FStreamSegmentRequestCommon> & InRequest,const TSharedPtr<MP4Boxes::FMP4BoxSIDX,ESPMode::ThreadSafe> & InSidxBox,const TArray<TSharedPtr<MP4Boxes::FMP4BoxEMSG,ESPMode::ThreadSafe>> & InEventMessageBoxes)
```

[Разбор связанной реализации](symbols-0447.md#sym-446594)

<a id="sym-446707"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4MetadataLegacy

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 727 · prototype

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4MetadataLegacy(const TSharedPtrTS<FStreamSegmentRequestCommon> & InRequest,const TSharedPtrTS<IParserISO14496_12> & InMP4Parser,const TSharedPtrTS<const IParserISO14496_12> & InMP4InitSegment,const FTimeValue & InBaseTime)
```

[Разбор связанной реализации](symbols-0447.md#sym-446592)

<a id="sym-446708"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4EventMessagesLegacy

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 728 · prototype

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::HandleMP4EventMessagesLegacy(const TSharedPtrTS<FStreamSegmentRequestCommon> & InRequest,const TSharedPtrTS<IParserISO14496_12> & InMP4Parser)
```

[Разбор связанной реализации](symbols-0447.md#sym-446590)

<a id="sym-446709"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::SelectPrimaryTrackData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 730 · prototype

```
void Electra::FStreamSegmentReaderCommon::FStreamHandler::SelectPrimaryTrackData(const TSharedPtrTS<FStreamSegmentRequestCommon> & InRequest)
```

[Разбор связанной реализации](symbols-0447.md#sym-446571)

<a id="sym-446710"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::EmitSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 731 · prototype

```
EEmitResult Electra::FStreamSegmentReaderCommon::FStreamHandler::EmitSamples(EEmitType InEmitType)
```

[Разбор связанной реализации](symbols-0447.md#sym-446596)

<a id="sym-446711"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::ReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 734 · prototype

```
int64 Electra::FStreamSegmentReaderCommon::FStreamHandler::ReadData(void * IntoBuffer,int64 NumBytesToRead,int64 InFromOffset)
```

[Разбор связанной реализации](symbols-0447.md#sym-446600)

Комментарий исходника

```
Methods from IGenericDataReader
```

<a id="sym-446712"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HasReachedEOF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 735 · prototype

```
bool Electra::FStreamSegmentReaderCommon::FStreamHandler::HasReachedEOF() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446601)

<a id="sym-446713"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::HasReadBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 736 · prototype

```
bool Electra::FStreamSegmentReaderCommon::FStreamHandler::HasReadBeenAborted() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446602)

<a id="sym-446714"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::GetCurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 737 · prototype

```
int64 Electra::FStreamSegmentReaderCommon::FStreamHandler::GetCurrentOffset() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446603)

<a id="sym-446715"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::GetTotalSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 738 · prototype

```
int64 Electra::FStreamSegmentReaderCommon::FStreamHandler::GetTotalSize() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446604)

<a id="sym-446716"></a>

## Electra::FStreamSegmentReaderCommon::FStreamHandler::IsWebVTTHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/StreamSegmentReaderCommon.h, строка 740 · function

```
bool Electra::FStreamSegmentReaderCommon::FStreamHandler::IsWebVTTHeader(const uint8 * InData,int32 InSize)
```

AST · строки 740–744

```
742 Возвращает (InSize >= 6 && (InData[0] == 0x57 && InData[1] == 0x45 && InData[2] == 0x42 && InData[3] == 0x56 && InData[4] == 0x54 && InData[5] == 0x54)) || (InSize >= 9 && (InData[0] == 0xef && InData[1] == 0xbb && InData[2] == 0xbf && InData[3] == 0x57 && InData[4] == 0x45 && InData[5] == 0x42 && InData[6] == 0x56 && InData[7] == 0x54 && InData[8] == 0x54))
```

<a id="sym-446717"></a>

## Electra::FManifestISOBMFFInternal::FManifestISOBMFFInternal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 53 · function

```
Electra::FManifestISOBMFFInternal::FManifestISOBMFFInternal(IPlayerSessionServices * InPlayerSessionServices)
```

AST · строки 53–56

```
54 Инициализирует — : PlayerSessionServices(InPlayerSessionServices)
55 Пустое тело функции.
```

<a id="sym-446718"></a>

## Electra::FManifestISOBMFFInternal::~FManifestISOBMFFInternal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 63 · function

```
Electra::FManifestISOBMFFInternal::~FManifestISOBMFFInternal()
```

AST · строки 63–65

```
64 Пустое тело функции.
```

<a id="sym-446719"></a>

## Electra::FManifestISOBMFFInternal::Build

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 72 · function

```
FErrorDetail Electra::FManifestISOBMFFInternal::Build(TArray<TSharedPtr<MP4Boxes::FMP4BoxBase>> && InParsedRootBoxes,const FString & InURL,TSharedPtr<FMP4DataLoader,ESPMode::ThreadSafe> InDataLoader,FMP4DataLoader::FCancellationCheckDelegate InCancelCheck)
```

AST · строки 72–81

```
75 Записывает в MediaAsset значение MakeSharedTS<FTimelineAssetISOBMFF>()
76 Объявляет — FErrorDetail Result = MediaAsset->Build(PlayerSessionServices, MoveTemp(InParsedRootBoxes), InURL, InDataLoader, InCancelCheck);
77 Объявляет — FTimeRange PlaybackRange = GetPlaybackRange(IManifest::EPlaybackRangeType::TemporaryPlaystartRange);
78 Записывает в DefaultStartTime значение PlaybackRange.Start
79 Записывает в DefaultEndTime значение PlaybackRange.End
80 Возвращает Result
```

<a id="sym-446720"></a>

## Electra::FManifestISOBMFFInternal::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 88 · function

```
void Electra::FManifestISOBMFFInternal::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

AST · строки 88–94

```
90 Если (PlayerSessionServices)
92   Вызывает PlayerSessionServices->PostLog(Facility::EFacility::ISOBMFFPlaylist, Level, Message)
```

<a id="sym-446721"></a>

## Electra::FManifestISOBMFFInternal::GetTrackMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 102 · function

```
void Electra::FManifestISOBMFFInternal::GetTrackMetadata(TArray<FTrackMetadata> & OutMetadata,EStreamType StreamType) const
```

AST · строки 102–108

```
104 Если (MediaAsset.IsValid())
106   Вызывает MediaAsset->GetMetaData(OutMetadata, StreamType)
```

<a id="sym-446722"></a>

## Electra::FManifestISOBMFFInternal::GetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 119 · function

```
FTimeRange Electra::FManifestISOBMFFInternal::GetPlaybackRange(EPlaybackRangeType InRangeType) const
```

AST · строки 119–158

```
121 Объявляет — FTimeRange FromTo;
124 Объявляет — FString Time;
125 Перебор — for(auto& Fragment : URLFragmentComponents)
127   Если ((InRangeType == IManifest::EPlaybackRangeType::TemporaryPlaystartRange && Fragment.Name.Equals(TEXT("t"))) || (InRangeType == IManifest::EPlaybackRangeType::LockedPlaybackRange && Fragment.Name.Equals(TEXT("r"))))
130     Записывает в Time значение Fragment.Value
133 Если (!Time.IsEmpty())
135   Объявляет — FTimeRange TotalRange = GetTotalTimeRange();
136   Объявляет — TArray<FString> TimeRange;
137   Объявляет — const TCHAR* const TimeDelimiter = TEXT(",");
138   Вызывает Time.ParseIntoArray(TimeRange, TimeDelimiter, false)
139   Если (TimeRange.Num() && !TimeRange[0].IsEmpty())
141     Вызывает RFC2326::ParseNPTTime(FromTo.Start, TimeRange[0])
143   Если (TimeRange.Num() > 1 && !TimeRange[1].IsEmpty())
145     Вызывает RFC2326::ParseNPTTime(FromTo.End, TimeRange[1])
148   Если (FromTo.Start.IsValid() && TotalRange.Start.IsValid() && FromTo.Start < TotalRange.Start)
150     Записывает в FromTo.Start значение TotalRange.Start
152   Если (FromTo.End.IsValid() && TotalRange.End.IsValid() && FromTo.End > TotalRange.End)
154     Записывает в FromTo.End значение TotalRange.End
157 Возвращает FromTo
```

<a id="sym-446723"></a>

## Electra::FManifestISOBMFFInternal::GetMinBufferTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 166 · function

```
FTimeValue Electra::FManifestISOBMFFInternal::GetMinBufferTime() const
```

AST · строки 166–170

```
169 Возвращает FTimeValue().SetFromSeconds(1.0)
```

<a id="sym-446724"></a>

## Electra::FManifestISOBMFFInternal::GetProducerReferenceTimeInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 172 · function

```
TSharedPtrTS<IProducerReferenceTimeInfo> Electra::FManifestISOBMFFInternal::GetProducerReferenceTimeInfo(int64 ID) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 172–175

```
174 Возвращает nullptr
```

<a id="sym-446725"></a>

## Electra::FManifestISOBMFFInternal::GetPossiblePlaybackRates

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 177 · function

```
TRangeSet<double> Electra::FManifestISOBMFFInternal::GetPossiblePlaybackRates(EPlayRateType InForType) const
```

AST · строки 177–184

```
179 Объявляет — TRangeSet<double> Ranges;
181 Вызывает Ranges.Add(TRange<double>::Inclusive(0.5, 4.0))
182 Вызывает Ranges.Add(TRange<double>{0.0})
183 Возвращает Ranges
```

<a id="sym-446726"></a>

## Electra::FManifestISOBMFFInternal::CreateStreamReaderHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 191 · function

```
IStreamReader * Electra::FManifestISOBMFFInternal::CreateStreamReaderHandler()
```

AST · строки 191–217

```
193 Объявляет — FStreamReaderISOBMFF* Reader = new FStreamReaderISOBMFF;
194 Если (MediaAsset)
196   Выбор ветви — switch(MediaAsset->GetLoaderType())
198     Ветка default
199     Ветка FTimelineAssetISOBMFF::ELoaderType::Chunks
201       Вызывает Reader->SetLoaderType(FStreamSegmentRequestISOBMFF::ELoaderType::Chunks)
202       Выходит из ближайшего цикла или switch — break;
204     Ветка FTimelineAssetISOBMFF::ELoaderType::Muxed
206       Вызывает Reader->SetLoaderType(FStreamSegmentRequestISOBMFF::ELoaderType::Muxed)
207       Выходит из ближайшего цикла или switch — break;
209     Ветка FTimelineAssetISOBMFF::ELoaderType::Fragmented
211       Вызывает Reader->SetLoaderType(FStreamSegmentRequestISOBMFF::ELoaderType::Fragmented)
212       Выходит из ближайшего цикла или switch — break;
216 Возвращает Reader
```

<a id="sym-446727"></a>

## Electra::FManifestISOBMFFInternal::FindPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 224 · function

```
IManifest::FResult Electra::FManifestISOBMFFInternal::FindPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

AST · строки 224–235

```
226 Если (MediaAsset.IsValid() && StartPosition.Time.IsValid() && StartPosition.Time < MediaAsset->GetDuration())
228   Записывает в OutPlayPeriod значение MakeSharedTS<FPlayPeriodISOBMFF>(MediaAsset)
229   Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
231 Иначе
233   Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
```

<a id="sym-446728"></a>

## Electra::FManifestISOBMFFInternal::FindNextPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 237 · function

```
IManifest::FResult Electra::FManifestISOBMFFInternal::FindNextPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,TSharedPtrTS<const IStreamSegment> CurrentSegment)
```

Возвращает результат IManifest::FResult с аргументами IManifest::FResult::EType::PastEOS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–241

```
240 Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
```

<a id="sym-446729"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::FPlayPeriodISOBMFF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 251 · function

```
Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::FPlayPeriodISOBMFF(TSharedPtrTS<FManifestISOBMFFInternal::FTimelineAssetISOBMFF> InMediaAsset)
```

Границы Ctags · строки 251–258

```
256 Записывает в AggregateMinChunkDuration значение FTimespan::FromSeconds(1.0)
257 Записывает в MuxedSegmentDuration значение FTimespan::FromSeconds(2.0)
```

<a id="sym-446730"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::~FPlayPeriodISOBMFF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 265 · function

```
Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::~FPlayPeriodISOBMFF()
```

Границы Ctags · строки 265–267

```
266 Пустое тело функции.
```

<a id="sym-446731"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::SetStreamPreferences

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 274 · function

```
void Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::SetStreamPreferences(EStreamType ForStreamType,const FStreamSelectionAttributes & StreamAttributes)
```

Границы Ctags · строки 274–288

```
276 Если (ForStreamType == EStreamType::Video)
278   Записывает в VideoPreferences значение StreamAttributes
280 Иначе
280   Если (ForStreamType == EStreamType::Audio)
282     Записывает в AudioPreferences значение StreamAttributes
284   Иначе
284     Если (ForStreamType == EStreamType::Subtitle)
286       Записывает в SubtitlePreferences значение StreamAttributes
```

<a id="sym-446732"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetDefaultStartingBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 299 · function

```
int64 Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetDefaultStartingBitrate() const
```

Границы Ctags · строки 299–302

```
301 Возвращает 2000000
```

<a id="sym-446733"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetReadyState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 308 · function

```
IManifest::IPlayPeriod::EReadyState Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetReadyState()
```

Границы Ctags · строки 308–311

```
310 Возвращает CurrentReadyState
```

<a id="sym-446734"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::Load

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 314 · function

```
void Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::Load()
```

Выполняет присваивание CurrentReadyState из IManifest::IPlayPeriod::EReadyState::Loaded. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 314–317

```
316 Записывает в CurrentReadyState значение IManifest::IPlayPeriod::EReadyState::Loaded
```

<a id="sym-446735"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::PrepareForPlay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 325 · function

```
void Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::PrepareForPlay()
```

Границы Ctags · строки 325–337

```
327 Вызывает SelectedVideoMetadata.Reset()
328 Вызывает SelectedAudioMetadata.Reset()
329 Вызывает SelectedSubtitleMetadata.Reset()
330 Вызывает VideoBufferSourceInfo.Reset()
331 Вызывает AudioBufferSourceInfo.Reset()
332 Вызывает SubtitleBufferSourceInfo.Reset()
333 Вызывает SelectInitialStream(EStreamType::Video)
334 Вызывает SelectInitialStream(EStreamType::Audio)
335 Вызывает SelectInitialStream(EStreamType::Subtitle)
336 Записывает в CurrentReadyState значение IManifest::IPlayPeriod::EReadyState::IsReady
```

<a id="sym-446736"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetSelectedStreamBufferSourceInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 340 · function

```
TSharedPtrTS<FBufferSourceInfo> Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetSelectedStreamBufferSourceInfo(EStreamType StreamType)
```

Границы Ctags · строки 340–345

```
342 Возвращает StreamType == EStreamType::Video ? VideoBufferSourceInfo : StreamType == EStreamType::Audio ? AudioBufferSourceInfo : StreamType == EStreamType::Subtitle ? SubtitleBufferSourceInfo : nullptr
```

<a id="sym-446737"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetSelectedAdaptationSetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 347 · function

```
FString Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetSelectedAdaptationSetID(EStreamType StreamType)
```

Границы Ctags · строки 347–368

```
349 Выбор ветви — switch(StreamType)
351   Ветка EStreamType::Video
353     Возвращает SelectedVideoMetadata.IsValid() ? SelectedVideoMetadata->ID : FString()
355   Ветка EStreamType::Audio
357     Возвращает SelectedAudioMetadata.IsValid() ? SelectedAudioMetadata->ID : FString()
359   Ветка EStreamType::Subtitle
361     Возвращает SelectedSubtitleMetadata.IsValid() ? SelectedSubtitleMetadata->ID : FString()
363   Ветка default
365     Возвращает FString()
```

<a id="sym-446738"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::ChangeTrackStreamPreference

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 371 · function

```
IManifest::IPlayPeriod::ETrackChangeResult Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::ChangeTrackStreamPreference(EStreamType StreamType,const FStreamSelectionAttributes & StreamAttributes)
```

Границы Ctags · строки 371–417

```
373 Если (LoaderType == FTimelineAssetISOBMFF::ELoaderType::Chunks || LoaderType == FTimelineAssetISOBMFF::ELoaderType::Fragmented)
375   Возвращает IManifest::IPlayPeriod::ETrackChangeResult::NewPeriodNeeded
377 Иначе
377   Если (LoaderType == FTimelineAssetISOBMFF::ELoaderType::Muxed)
379     Объявляет — TSharedPtrTS<FTrackMetadata> Metadata = SelectMetadataForAttributes(StreamType, StreamAttributes);
380     Если (Metadata.IsValid())
382       Если (StreamType == EStreamType::Video)
384         Если (!(SelectedVideoMetadata.IsValid() && Metadata->Equals(*SelectedVideoMetadata)))
386           Записывает в SelectedVideoMetadata значение Metadata
387           Вызывает MakeBufferSourceInfoFromMetadata(StreamType, VideoBufferSourceInfo, SelectedVideoMetadata)
388           Возвращает IManifest::IPlayPeriod::ETrackChangeResult::Changed
391       Иначе
391         Если (StreamType == EStreamType::Audio)
393           Если (!(SelectedAudioMetadata.IsValid() && Metadata->Equals(*SelectedAudioMetadata)))
395             Записывает в SelectedAudioMetadata значение Metadata
396             Вызывает MakeBufferSourceInfoFromMetadata(StreamType, AudioBufferSourceInfo, SelectedAudioMetadata)
397             Возвращает IManifest::IPlayPeriod::ETrackChangeResult::Changed
400         Иначе
400           Если (StreamType == EStreamType::Subtitle)
402             Если (!(SelectedSubtitleMetadata.IsValid() && Metadata->Equals(*SelectedSubtitleMetadata)))
404               Записывает в SelectedSubtitleMetadata значение Metadata
405               Вызывает MakeBufferSourceInfoFromMetadata(StreamType, SubtitleBufferSourceInfo, SelectedSubtitleMetadata)
406               Возвращает IManifest::IPlayPeriod::ETrackChangeResult::Changed
410     Возвращает IManifest::IPlayPeriod::ETrackChangeResult::NotChanged
412   Иначе
414     Вызывает unimplemented()
415     Возвращает IManifest::IPlayPeriod::ETrackChangeResult::StartOver
```

<a id="sym-446739"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::SelectInitialStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 419 · function

```
void Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::SelectInitialStream(EStreamType StreamType)
```

Границы Ctags · строки 419–436

```
421 Если (StreamType == EStreamType::Video)
423   Записывает в SelectedVideoMetadata значение SelectMetadataForAttributes(StreamType, VideoPreferences)
424   Вызывает MakeBufferSourceInfoFromMetadata(StreamType, VideoBufferSourceInfo, SelectedVideoMetadata)
426 Иначе
426   Если (StreamType == EStreamType::Audio)
428     Записывает в SelectedAudioMetadata значение SelectMetadataForAttributes(StreamType, AudioPreferences)
429     Вызывает MakeBufferSourceInfoFromMetadata(StreamType, AudioBufferSourceInfo, SelectedAudioMetadata)
431   Иначе
431     Если (StreamType == EStreamType::Subtitle)
433       Записывает в SelectedSubtitleMetadata значение SelectMetadataForAttributes(StreamType, SubtitlePreferences)
434       Вызывает MakeBufferSourceInfoFromMetadata(StreamType, SubtitleBufferSourceInfo, SelectedSubtitleMetadata)
```

<a id="sym-446740"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::SelectMetadataForAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 438 · function

```
TSharedPtrTS<FTrackMetadata> Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::SelectMetadataForAttributes(EStreamType StreamType,const FStreamSelectionAttributes & InAttributes)
```

Границы Ctags · строки 438–474

```
440 Объявляет — TSharedPtrTS<FTimelineAssetISOBMFF> Asset = MediaAsset.Pin();
441 Если (Asset.IsValid())
443   Объявляет — TArray<FTrackMetadata> Metadata;
444   Вызывает Asset->GetMetaData(Metadata, StreamType)
446   Если (InAttributes.OverrideIndex.IsSet() && InAttributes.OverrideIndex.GetValue() >= 0 && InAttributes.OverrideIndex.GetValue() < Metadata.Num())
449     Возвращает MakeSharedTS<FTrackMetadata>(Metadata[InAttributes.OverrideIndex.GetValue()])
451   Если (Metadata.Num())
455     Если (InAttributes.Language_RFC4647.IsSet())
457       Объявляет — TArray<int32> CandidateIndices;
458       Объявляет — TArray<BCP47::FLanguageTag> CandList;
459       Перебор — for(auto &Meta : Metadata)
461         Вызывает CandList.Emplace(Meta.LanguageTagRFC5646)
463       Записывает в CandidateIndices значение BCP47::FindExtendedFilteringMatch(CandList, InAttributes.Language_RFC4647.GetValue())
464       Возвращает MakeSharedTS<FTrackMetadata>(CandidateIndices.Num() ? Metadata[CandidateIndices[0]] : Metadata[0])
467     Если (StreamType != EStreamType::Subtitle)
469       Возвращает MakeSharedTS<FTrackMetadata>(Metadata[0])
473 Возвращает nullptr
```

<a id="sym-446741"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::MakeBufferSourceInfoFromMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 476 · function

```
void Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::MakeBufferSourceInfoFromMetadata(EStreamType StreamType,TSharedPtrTS<FBufferSourceInfo> & OutBufferSourceInfo,TSharedPtrTS<FTrackMetadata> InMetadata)
```

Границы Ctags · строки 476–498

```
478 Если (InMetadata.IsValid())
480   Записывает в OutBufferSourceInfo значение MakeSharedTS<FBufferSourceInfo>()
481   Записывает в OutBufferSourceInfo->Kind значение InMetadata->Kind
482   Записывает в OutBufferSourceInfo->LanguageTag значение InMetadata->LanguageTagRFC5646
483   Записывает в OutBufferSourceInfo->Codec значение InMetadata->HighestBandwidthCodec.GetCodecName()
484   Объявляет — TSharedPtrTS<FTimelineAssetISOBMFF> Asset = MediaAsset.Pin();
485   Записывает в OutBufferSourceInfo->PeriodID значение Asset->GetUniqueIdentifier()
486   Записывает в OutBufferSourceInfo->PeriodAdaptationSetID значение Asset->GetUniqueIdentifier() + TEXT(".") + InMetadata->ID
487   Объявляет — TArray<FTrackMetadata> Metadata;
488   Вызывает Asset->GetMetaData(Metadata, StreamType)
489   Цикл — for(int32 i=0; i<Metadata.Num(); ++i)
491     Если (Metadata[i].Equals(*InMetadata))
493       Записывает в OutBufferSourceInfo->HardIndex значение i
494       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-446742"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetMediaAsset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 507 · function

```
TSharedPtrTS<ITimelineMediaAsset> Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetMediaAsset() const
```

Возвращает результат MediaAsset.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 507–510

```
509 Возвращает MediaAsset.Pin()
```

<a id="sym-446743"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::SelectStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 517 · function

```
void Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::SelectStream(const FString & AdaptationSetID,const FString & RepresentationID,int32 QualityIndex,int32 MaxQualityIndex)
```

Границы Ctags · строки 517–520

```
518 Пустое тело функции.
```

<a id="sym-446744"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::TriggerInitSegmentPreload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 522 · function

```
void Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::TriggerInitSegmentPreload(const TArray<FInitSegmentPreload> & InitSegmentsToPreload)
```

Границы Ctags · строки 522–525

```
523 Пустое тело функции.
```

<a id="sym-446745"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::AggregateChunkSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 527 · function

```
void Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::AggregateChunkSamples(TSharedPtr<IStreamSegment,ESPMode::ThreadSafe> InOutRequest,const FTimespan & InMinDuration)
```

Границы Ctags · строки 527–534

```
528 Пустое тело функции.
```

<a id="sym-446746"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::AdjustMuxedDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 536 · function

```
void Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::AdjustMuxedDownload(TSharedPtr<IStreamSegment,ESPMode::ThreadSafe> InOutRequest,const FTimespan & InMinDuration,EAdjustMuxType InType)
```

Границы Ctags с фрагментами · строки 536–710

```
538 Объявляет — FStreamSegmentRequestISOBMFF* Request = static_cast<FStreamSegmentRequestISOBMFF*>(InOutRequest.Get());
540 Объявляет — auto GetFirstSelectedIterator = [&]() -> TSharedPtr<MP4Boxes::FMP4Track::FIterator, ESPMode::ThreadSafe> { for(int32 i=0,iMax=Request->DependentStreams.Num(); i<iMax; ++i) { if (Request->DependentStreams[i]->bWasSelectedAtStart && Request->DependentStreams[i]->Track.TrackIterator) { Request->ReportingIndexInMux = i; return Request->DependentStreams[i]->Track.TrackIterator->Clone(); } } return nullptr; };
553 Объявляет — auto GetNextActiveIterator = [&]() -> TSharedPtr<MP4Boxes::FMP4Track::FIterator, ESPMode::ThreadSafe> { for(int32 i=0,iMax=Request->DependentStreams.Num(); i<iMax; ++i) { if (Request->DependentStreams[i]->Track.TrackIterator) { Request->ReportingIndexInMux = i; return Request->DependentStreams[i]->Track.TrackIterator->Clone(); } } return nullptr; };
566 Если (InType == EAdjustMuxType::FirstStart)
568   Объявляет — auto PrimaryIterator = GetFirstSelectedIterator();
570   Если (!PrimaryIterator)
572     Записывает в Request->bIsLastSegment значение true
573     Завершает вызов без значения
576   Объявляет — int64 FirstSampleFileOffset = PrimaryIterator->GetSampleFileOffset();
577   Объявляет — FTimespan AccumulatedPrimaryDuration(0);
578   Объявляет — bool bReachedEnd = false;
579   Цикл с условием — while(AccumulatedPrimaryDuration < InMinDuration)
581     Обновляет AccumulatedPrimaryDuration операцией += с PrimaryIterator->GetDurationAsTimespan()
582     Если (!PrimaryIterator->Next())
584       Записывает в bReachedEnd значение true
585       Выходит из ближайшего цикла или switch — break;
588   Записывает в Request->Bitrate значение 0
589   Вызывает Request->SegmentDuration.SetFromTimespan(AccumulatedPrimaryDuration)
590   Записывает в Request->PrimarySampleFileOffsetStart значение FirstSampleFileOffset
591   Записывает в Request->PrimarySampleFileOffsetEnd значение bReachedEnd ? -1 : PrimaryIterator->GetSampleFileOffset() + PrimaryIterator->GetSampleSize()
593   Цикл — for(int32 nTrk=0,nTrkMax=Request->DependentStreams.Num(); nTrk<nTrkMax; ++nTrk)
596     Обновляет Request->Bitrate операцией += с Request->DependentStreams[nTrk]->Bitrate
598     Объявляет — const TSharedPtrTS<FStreamSegmentRequestISOBMFF>& DepStr(Request->DependentStreams[nTrk]);
600     Если (!DepStr->Track.TrackIterator)
602       Переходит к следующей итерации — continue;
607     Операция — TSharedPtr<MP4Boxes::FMP4Track::FIterator, ESPMode::ThreadSafe>& TkIt(DepStr->Track.TrackIterator)
608     Если (!DepStr->bWasSelectedAtStart || DepStr->StreamType == EStreamType::Subtitle)
610       Цикл с условием — while(TkIt->GetSampleFileOffset() < FirstSampleFileOffset)
613         Если (!TkIt->Next())
615           Вызывает DepStr->Track.TrackIterator.Reset()
616           Записывает в DepStr->bIsLastSegment значение true
617           Выходит из ближайшего цикла или switch — break;
621     Иначе
625       Объявляет — int64 SmpPos = TkIt->GetSampleFileOffset();
626       Если (SmpPos < Request->PrimarySampleFileOffsetStart)
628         Записывает в Request->PrimarySampleFileOffsetStart значение SmpPos
631     Если (TkIt)
633       Вызывает TkIt->GetCurrentChunkRemainingSampleInfo(DepStr->Track.TrackChunkSampleInfo)
634       Вызывает DepStr->SegmentDuration.SetFromND(DepStr->Track.TrackChunkSampleInfo.Duration, TkIt->GetTimescale())
635       Объявляет — auto DTS = TkIt->GetEffectiveDTS();
636       Вызывает DepStr->FirstDTS.SetFromND(DTS.GetNumerator(), DTS.GetDenominator())
637       Записывает в DepStr->bIsLastSegment значение DepStr->Track.TrackChunkSampleInfo.bIsLastChunk
641 Иначе
641   Если (InType == EAdjustMuxType::Continuation)
643     Записывает в Request->bIsLastSegment значение true
646     Записывает в Request->PrimarySampleFileOffsetStart значение TNumericLimits<int64>::Max()
647     Перебор — for(auto &tkit : Request->DependentStreams)
649       Если (tkit->Track.TrackIterator)
651         Записывает в Request->bIsLastSegment значение false
652         Объявляет — const int64 TkSmpOff = tkit->Track.TrackIterator->GetSampleFileOffset();
653         Если (TkSmpOff < Request->PrimarySampleFileOffsetStart)
655           Записывает в Request->PrimarySampleFileOffsetStart значение TkSmpOff
657         Вызывает tkit->Track.TrackIterator->GetCurrentChunkRemainingSampleInfo(tkit->Track.TrackChunkSampleInfo)
658         Вызывает tkit->SegmentDuration.SetFromND(tkit->Track.TrackChunkSampleInfo.Duration, tkit->Track.TrackIterator->GetTimescale())
659         Объявляет — auto DTS = tkit->Track.TrackIterator->GetEffectiveDTS();
660         Вызывает tkit->FirstDTS.SetFromND(DTS.GetNumerator(), DTS.GetDenominator())
661         Записывает в tkit->bIsLastSegment значение tkit->Track.TrackChunkSampleInfo.bIsLastChunk
664     Объявляет — auto PrimaryIterator = GetNextActiveIterator();
665     Если (!PrimaryIterator)
667       Записывает в Request->PrimarySampleFileOffsetStart значение -1
668       Записывает в Request->PrimarySampleFileOffsetEnd значение -1
669       Записывает в Request->bIsLastSegment значение true
670       Завершает вызов без значения
672     Объявляет — FTimespan AccumulatedPrimaryDuration(0);
673     Объявляет — bool bReachedEnd = false;
674     Цикл с условием — while(AccumulatedPrimaryDuration < InMinDuration)
676       Обновляет AccumulatedPrimaryDuration операцией += с PrimaryIterator->GetDurationAsTimespan()
677       Если (!PrimaryIterator->Next())
679         Записывает в bReachedEnd значение true
680         Выходит из ближайшего цикла или switch — break;
683     Вызывает Request->SegmentDuration.SetFromTimespan(AccumulatedPrimaryDuration)
684     Записывает в Request->PrimarySampleFileOffsetEnd значение bReachedEnd ? -1 : PrimaryIterator->GetSampleFileOffset() + PrimaryIterator->GetSampleSize()
686   Иначе
688     Записывает в Request->bIsLastSegment значение true
691     Записывает в Request->PrimarySampleFileOffsetStart значение TNumericLimits<int64>::Max()
692     Перебор — for(auto &tkit : Request->DependentStreams)
694       Если (tkit->Track.TrackIterator)
696         Записывает в Request->bIsLastSegment значение false
697         Объявляет — const int64 TkSmpOff = tkit->Track.TrackIterator->GetSampleFileOffset();
698         Если (TkSmpOff < Request->PrimarySampleFileOffsetStart)
700           Записывает в Request->PrimarySampleFileOffsetStart значение TkSmpOff
702         Вызывает tkit->Track.TrackIterator->GetCurrentChunkRemainingSampleInfo(tkit->Track.TrackChunkSampleInfo)
703         Вызывает tkit->SegmentDuration.SetFromND(tkit->Track.TrackChunkSampleInfo.Duration, tkit->Track.TrackIterator->GetTimescale())
704         Объявляет — auto DTS = tkit->Track.TrackIterator->GetEffectiveDTS();
705         Вызывает tkit->FirstDTS.SetFromND(DTS.GetNumerator(), DTS.GetDenominator())
706         Записывает в tkit->bIsLastSegment значение tkit->Track.TrackChunkSampleInfo.bIsLastChunk
```

<a id="sym-446747"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::AdjustMuxedDownload::__anonff2cd3180102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 541 · function

```
TSharedPtr<MP4Boxes::FMP4Track::FIterator,ESPMode::ThreadSafe> Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::AdjustMuxedDownload::__anonff2cd3180102()
```

Лямбда AST · строки 541–551

```
540 Захват лямбды — [&]
542 Цикл — for(int32 i=0,iMax=Request->DependentStreams.Num(); i<iMax; ++i)
544   Если (Request->DependentStreams[i]->bWasSelectedAtStart && Request->DependentStreams[i]->Track.TrackIterator)
546     Записывает в Request->ReportingIndexInMux значение i
547     Возвращает Request->DependentStreams[i]->Track.TrackIterator->Clone()
550 Возвращает nullptr
```

<a id="sym-446748"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::AdjustMuxedDownload::__anonff2cd3180202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 554 · function

```
TSharedPtr<MP4Boxes::FMP4Track::FIterator,ESPMode::ThreadSafe> Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::AdjustMuxedDownload::__anonff2cd3180202()
```

Лямбда AST · строки 554–564

```
553 Захват лямбды — [&]
555 Цикл — for(int32 i=0,iMax=Request->DependentStreams.Num(); i<iMax; ++i)
557   Если (Request->DependentStreams[i]->Track.TrackIterator)
559     Записывает в Request->ReportingIndexInMux значение i
560     Возвращает Request->DependentStreams[i]->Track.TrackIterator->Clone()
563 Возвращает nullptr
```

<a id="sym-446749"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetStartingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 716 · function

```
IManifest::FResult Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetStartingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

Границы Ctags · строки 716–948

```
718 Объявляет — TSharedPtrTS<FTimelineAssetISOBMFF> ma = MediaAsset.Pin();
719 Если (!ma)
721   Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound)
723 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_ISOBMFF_FindSegment)
724 Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, ISOBMFF_FindSegment)
727 Объявляет — const bool bFrameAccurateSearch = StartPosition.Options.bFrameAccuracy;
728 Объявляет — FTimeValue PlayRangeEnd = StartPosition.Options.PlaybackRange.End;
729 Вызывает check(PlayRangeEnd.IsValid())
730 Если (PlayRangeEnd > ma->GetDuration())
732   Записывает в PlayRangeEnd значение ma->GetDuration()
735 Объявляет — FTimespan SearchTime = StartPosition.Time.GetAsTimespan();
738 Объявляет — auto SetError = [&]() -> IManifest::FResult { IManifest::FResult res(IManifest::FResult::EType::NotFound); res.SetErrorDetail(FErrorDetail().SetError(UEMEDIA_ERROR_DETAIL) .SetFacility(Facility::EFacility::ISOBMFFPlaylist) .SetCode(ERRCODE_MANIFEST_ISOBMFF_STARTSEGMENT_NOT_FOUND) .SetMessage(FString::Printf(TEXT("Could not find start segment for time %lld"), (long long int)StartPosition.Time.GetAsHNS()))); return res; };
748 Объявляет — auto SetupTrackRequest = [&](TSharedPtrTS<FAdaptationSetISOBMFF> InAdapt, EStreamType InStreamType) -> TSharedPtr<FStreamSegmentRequestISOBMFF, ESPMode::ThreadSafe> { if (!InAdapt) { return nullptr; } auto Representation = InAdapt->GetRepresentation(); auto TrkInf = Representation->GetTrackInfo(); auto TrkIt = TrkInf->MP4Track->CreateIteratorAtKeyframe(SearchTime, FTimespan::Zero()); auto Req = MakeShared<FStreamSegmentRequestISOBMFF, ESPMode::ThreadSafe>(); Req->StreamType = InStreamType; Req->bWasSelectedAtStart = true; Req->Bitrate = Representation->GetBitrate(); Req->AdaptationSetID = InAdapt->GetUniqueIdentifier(); Req->AdaptationSetTrackIndex = InAdapt->GetInternalTrackIndex(); Req->RepresentationID = Representation->GetUniqueIdentifier(); Req->LanguageTag = InAdapt->GetLanguageTag(); Req->KindOfTrack = InAdapt->GetTrackKind(); Req->Track.TrackInfo = TrkInf; if (TrkIt) { TrkIt->GetCurrentChunkRemainingSampleInfo(Req->Track.TrackChunkSampleInfo); Req->Track.TrackIterator = TrkIt; Req->SegmentDuration.SetFromND(Req->Track.TrackChunkSampleInfo.Duration, TrkIt->GetTimescale()); auto DTS = TrkIt->GetEffectiveDTS(); Req->FirstDTS.SetFromND(DTS.GetNumerator(), DTS.GetDenominator()); Req->bIsLastSegment = Req->Track.TrackChunkSampleInfo.bIsLastChunk; } else { Req->bIsLastSegment = true; } return Req; };
784 Если (LoaderType == FTimelineAssetISOBMFF::ELoaderType::Chunks || LoaderType == FTimelineAssetISOBMFF::ELoaderType::Fragmented)
786   Объявляет — TSharedPtr<FStreamSegmentRequestISOBMFF, ESPMode::ThreadSafe> Requests[3];
789   Если (SelectedVideoMetadata && !SelectedVideoMetadata->ID.IsEmpty())
791     Записывает в Requests[0] значение SetupTrackRequest(ma->GetAdaptationSetByTypeAndID(EStreamType::Video, SelectedVideoMetadata->ID), EStreamType::Video)
792     Если (!Requests[0] || !Requests[0]->Track.TrackIterator)
794       Возвращает SetError()
798     Если (!bFrameAccurateSearch)
800       Записывает в SearchTime значение Requests[0]->Track.TrackIterator->GetEffectivePTS().GetAsTimespan()
804   Если (SelectedAudioMetadata && !SelectedAudioMetadata->ID.IsEmpty())
806     Записывает в Requests[1] значение SetupTrackRequest(ma->GetAdaptationSetByTypeAndID(EStreamType::Audio, SelectedAudioMetadata->ID), EStreamType::Audio)
807     Если (!Requests[1] || !Requests[1]->Track.TrackIterator)
809       Возвращает SetError()
813   Если (SelectedSubtitleMetadata && !SelectedSubtitleMetadata->ID.IsEmpty())
816     Записывает в Requests[2] значение SetupTrackRequest(ma->GetAdaptationSetByTypeAndID(EStreamType::Subtitle, SelectedSubtitleMetadata->ID), EStreamType::Subtitle)
817     Если (!Requests[2] || !Requests[2]->Track.TrackIterator)
819       Вызывает Requests[2].Reset()
823   Объявляет — TSharedPtr<FStreamSegmentRequestISOBMFF, ESPMode::ThreadSafe> StartRequest = MakeShared<FStreamSegmentRequestISOBMFF, ESPMode::ThreadSafe>();
824   Записывает в StartRequest->MediaAsset значение ma
825   Записывает в StartRequest->LoaderType значение LoaderType == FTimelineAssetISOBMFF::ELoaderType::Chunks ? FStreamSegmentRequestISOBMFF::ELoaderType::Chunks : FStreamSegmentRequestISOBMFF::ELoaderType::Fragmented
826   Записывает в StartRequest->MediaURL значение ma->GetMediaURL()
827   Записывает в StartRequest->AssetID значение ma->GetUniqueIdentifier()
828   Записывает в StartRequest->EarliestPTS значение bFrameAccurateSearch ? StartPosition.Time : FTimeValue().SetFromTimespan(SearchTime)
829   Записывает в StartRequest->LastPTS значение PlayRangeEnd
830   Записывает в StartRequest->TimestampSequenceIndex значение InSequenceState.GetSequenceIndex()
831   Цикл — for(int32 i=0; i<3; ++i)
833     Если (!Requests[i])
835       Переходит к следующей итерации — continue;
837     Записывает в Requests[i]->MediaAsset значение StartRequest->MediaAsset
838     Записывает в Requests[i]->LoaderType значение StartRequest->LoaderType
839     Записывает в Requests[i]->AssetID значение StartRequest->AssetID
840     Записывает в Requests[i]->MediaURL значение StartRequest->MediaURL
841     Записывает в Requests[i]->EarliestPTS значение StartRequest->EarliestPTS
842     Записывает в Requests[i]->LastPTS значение StartRequest->LastPTS
843     Записывает в Requests[i]->TimestampSequenceIndex значение StartRequest->TimestampSequenceIndex
844     Записывает в Requests[i]->DrmClient значение Requests[i]->Track.TrackInfo->DrmFormat.IsEncrypted() ? ma->GetDrmClient() : nullptr
846     Если (LoaderType == FTimelineAssetISOBMFF::ELoaderType::Chunks)
849       Вызывает AggregateChunkSamples(Requests[i], AggregateMinChunkDuration)
854     Если (!Requests[i]->bIsLastSegment)
856       Объявляет — FTimeValue LastDTS = Requests[i]->FirstDTS + Requests[i]->SegmentDuration;
857       Если (LastDTS > PlayRangeEnd)
859         Записывает в Requests[i]->bIsLastSegment значение true
864     Если (StartRequest->StreamType == EStreamType::Unsupported)
866       Записывает в StartRequest->StreamType значение Requests[i]->StreamType
868     Обновляет StartRequest->Bitrate операцией += с Requests[i]->Bitrate
869     Если (!StartRequest->SegmentDuration.IsValid() || StartRequest->SegmentDuration < Requests[i]->SegmentDuration)
871       Записывает в StartRequest->SegmentDuration значение Requests[i]->SegmentDuration
873     Вызывает StartRequest->DependentStreams.Emplace(MoveTemp(Requests[i]))
875   Записывает в OutSegment значение StartRequest
876   Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
878 Иначе
878   Если (LoaderType == FTimelineAssetISOBMFF::ELoaderType::Muxed)
880     Объявляет — TSharedPtr<FStreamSegmentRequestISOBMFF, ESPMode::ThreadSafe> PrimaryReq;
882     Если (SelectedVideoMetadata && !SelectedVideoMetadata->ID.IsEmpty())
884       Записывает в PrimaryReq значение SetupTrackRequest(ma->GetAdaptationSetByTypeAndID(EStreamType::Video, SelectedVideoMetadata->ID), EStreamType::Video)
886     Иначе
886       Если (SelectedAudioMetadata && !SelectedAudioMetadata->ID.IsEmpty())
888         Записывает в PrimaryReq значение SetupTrackRequest(ma->GetAdaptationSetByTypeAndID(EStreamType::Audio, SelectedAudioMetadata->ID), EStreamType::Audio)
890     Если (!PrimaryReq || !PrimaryReq->Track.TrackIterator)
892       Возвращает SetError()
894     Если (!bFrameAccurateSearch)
896       Записывает в SearchTime значение PrimaryReq->Track.TrackIterator->GetEffectivePTS().GetAsTimespan()
899     Объявляет — TSharedPtr<FStreamSegmentRequestISOBMFF, ESPMode::ThreadSafe> StartRequest = MakeShared<FStreamSegmentRequestISOBMFF, ESPMode::ThreadSafe>();
900     Записывает в StartRequest->MediaAsset значение ma
901     Записывает в StartRequest->LoaderType значение FStreamSegmentRequestISOBMFF::ELoaderType::Muxed
902     Записывает в StartRequest->MediaURL значение ma->GetMediaURL()
903     Записывает в StartRequest->AssetID значение ma->GetUniqueIdentifier()
904     Записывает в StartRequest->EarliestPTS значение bFrameAccurateSearch ? StartPosition.Time : FTimeValue().SetFromTimespan(SearchTime)
905     Записывает в StartRequest->LastPTS значение PlayRangeEnd
906     Записывает в StartRequest->TimestampSequenceIndex значение InSequenceState.GetSequenceIndex()
907     Записывает в StartRequest->StreamType значение PrimaryReq->StreamType
908     Записывает в StartRequest->AdaptationSetID значение PrimaryReq->AdaptationSetID
909     Записывает в StartRequest->RepresentationID значение PrimaryReq->RepresentationID
910     Записывает в StartRequest->AdaptationSetTrackIndex значение PrimaryReq->AdaptationSetTrackIndex
912     Объявляет — EStreamType AllStreamTypes[] { EStreamType::Video, EStreamType::Audio, EStreamType::Subtitle };
913     Объявляет — FString SelectedStreamTypeIDs[3];
914     Записывает в SelectedStreamTypeIDs[0] значение SelectedVideoMetadata && !SelectedVideoMetadata->ID.IsEmpty() ? SelectedVideoMetadata->ID : FString()
915     Записывает в SelectedStreamTypeIDs[1] значение SelectedAudioMetadata && !SelectedAudioMetadata->ID.IsEmpty() ? SelectedAudioMetadata->ID : FString()
916     Записывает в SelectedStreamTypeIDs[2] значение SelectedSubtitleMetadata && !SelectedSubtitleMetadata->ID.IsEmpty() ? SelectedSubtitleMetadata->ID : FString()
917     Цикл — for(int32 stIdx=0; stIdx<UE_ARRAY_COUNT(AllStreamTypes); ++stIdx)
919       Цикл — for(int32 i=0,iMax=ma->GetNumberOfAdaptationSets(AllStreamTypes[stIdx]); i<iMax; ++i)
921         Объявляет — TSharedPtrTS<FAdaptationSetISOBMFF> AS = StaticCastSharedPtr<FAdaptationSetISOBMFF>(ma->GetAdaptationSetByTypeAndIndex(AllStreamTypes[stIdx], i));
922         Объявляет — auto TrkReq = SetupTrackRequest(AS, AllStreamTypes[stIdx]);
923         Если (TrkReq)
925           Записывает в TrkReq->MediaAsset значение StartRequest->MediaAsset
926           Записывает в TrkReq->LoaderType значение StartRequest->LoaderType
927           Записывает в TrkReq->AssetID значение StartRequest->AssetID
928           Записывает в TrkReq->MediaURL значение StartRequest->MediaURL
929           Записывает в TrkReq->EarliestPTS значение StartRequest->EarliestPTS
930           Записывает в TrkReq->LastPTS значение StartRequest->LastPTS
931           Записывает в TrkReq->TimestampSequenceIndex значение StartRequest->TimestampSequenceIndex
932           Записывает в TrkReq->DrmClient значение TrkReq->Track.TrackInfo->DrmFormat.IsEncrypted() ? ma->GetDrmClient() : nullptr
933           Записывает в TrkReq->bWasSelectedAtStart значение AS->GetUniqueIdentifier().Equals(SelectedStreamTypeIDs[stIdx])
936           Вызывает StartRequest->DependentStreams.Emplace(MoveTemp(TrkReq))
940     Вызывает AdjustMuxedDownload(StartRequest, MuxedSegmentDuration, EAdjustMuxType::FirstStart)
941     Записывает в OutSegment значение StartRequest
942     Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
944   Иначе
946     Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound)
```

<a id="sym-446750"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetStartingSegment::__anonff2cd3180302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 739 · function

```
IManifest::FResult Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetStartingSegment::__anonff2cd3180302()
```

Лямбда AST · строки 739–746

```
738 Захват лямбды — [&]
740 Объявляет — IManifest::FResult res(IManifest::FResult::EType::NotFound);
741 Вызывает res.SetErrorDetail(FErrorDetail().SetError(UEMEDIA_ERROR_DETAIL) .SetFacility(Facility::EFacility::ISOBMFFPlaylist) .SetCode(ERRCODE_MANIFEST_ISOBMFF_STARTSEGMENT_NOT_FOUND) .SetMessage(FString::Printf(TEXT("Could not find start segment for time %lld"), (long long int)StartPosition.Time.GetAsHNS())))
745 Возвращает res
```

<a id="sym-446751"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetStartingSegment::__anonff2cd3180402

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 749 · function

```
TSharedPtr<FStreamSegmentRequestISOBMFF,ESPMode::ThreadSafe> Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetStartingSegment::__anonff2cd3180402(TSharedPtrTS<FAdaptationSetISOBMFF> InAdapt, EStreamType InStreamType)
```

Лямбда AST · строки 749–781

```
748 Захват лямбды — [&]
750 Если (!InAdapt)
752   Возвращает nullptr
754 Объявляет — auto Representation = InAdapt->GetRepresentation();
755 Объявляет — auto TrkInf = Representation->GetTrackInfo();
756 Объявляет — auto TrkIt = TrkInf->MP4Track->CreateIteratorAtKeyframe(SearchTime, FTimespan::Zero());
757 Объявляет — auto Req = MakeShared<FStreamSegmentRequestISOBMFF, ESPMode::ThreadSafe>();
758 Записывает в Req->StreamType значение InStreamType
759 Записывает в Req->bWasSelectedAtStart значение true
760 Записывает в Req->Bitrate значение Representation->GetBitrate()
761 Записывает в Req->AdaptationSetID значение InAdapt->GetUniqueIdentifier()
762 Записывает в Req->AdaptationSetTrackIndex значение InAdapt->GetInternalTrackIndex()
763 Записывает в Req->RepresentationID значение Representation->GetUniqueIdentifier()
764 Записывает в Req->LanguageTag значение InAdapt->GetLanguageTag()
765 Записывает в Req->KindOfTrack значение InAdapt->GetTrackKind()
766 Записывает в Req->Track.TrackInfo значение TrkInf
767 Если (TrkIt)
769   Вызывает TrkIt->GetCurrentChunkRemainingSampleInfo(Req->Track.TrackChunkSampleInfo)
770   Записывает в Req->Track.TrackIterator значение TrkIt
771   Вызывает Req->SegmentDuration.SetFromND(Req->Track.TrackChunkSampleInfo.Duration, TrkIt->GetTimescale())
772   Объявляет — auto DTS = TrkIt->GetEffectiveDTS();
773   Вызывает Req->FirstDTS.SetFromND(DTS.GetNumerator(), DTS.GetDenominator())
774   Записывает в Req->bIsLastSegment значение Req->Track.TrackChunkSampleInfo.bIsLastChunk
776 Иначе
778   Записывает в Req->bIsLastSegment значение true
780 Возвращает Req
```

<a id="sym-446752"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetNextSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 954 · function

```
IManifest::FResult Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetNextSegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options)
```

Границы Ctags · строки 954–1026

```
956 Объявляет — const FStreamSegmentRequestISOBMFF* Request = static_cast<const FStreamSegmentRequestISOBMFF*>(CurrentSegment.Get());
957 Если (Request)
959   Объявляет — TSharedPtrTS<FTimelineAssetISOBMFF> ma = MediaAsset.Pin();
960   Если (!ma)
962     Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound)
965   Если (!Request->bIsLastSegment)
967     Если (LoaderType == FTimelineAssetISOBMFF::ELoaderType::Chunks || LoaderType == FTimelineAssetISOBMFF::ELoaderType::Fragmented)
969       Объявляет — TSharedPtr<FStreamSegmentRequestISOBMFF, ESPMode::ThreadSafe> NextRequest = MakeShared<FStreamSegmentRequestISOBMFF, ESPMode::ThreadSafe>();
970       Записывает в *NextRequest значение *Request
971       Записывает в NextRequest->DownloadStats значение {}
972       Записывает в NextRequest->ConnectionInfo значение {}
974       Если (NextRequest->Track.TrackIterator)
976         Вызывает NextRequest->Track.TrackIterator->GetCurrentChunkRemainingSampleInfo(NextRequest->Track.TrackChunkSampleInfo)
977         Вызывает NextRequest->SegmentDuration.SetFromND(NextRequest->Track.TrackChunkSampleInfo.Duration, NextRequest->Track.TrackIterator->GetTimescale())
978         Объявляет — auto DTS = NextRequest->Track.TrackIterator->GetEffectiveDTS();
979         Объявляет — auto PTS = NextRequest->Track.TrackIterator->GetEffectivePTS();
980         Вызывает NextRequest->FirstDTS.SetFromND(DTS.GetNumerator(), DTS.GetDenominator())
981         Записывает в NextRequest->bIsLastSegment значение NextRequest->Track.TrackChunkSampleInfo.bIsLastChunk
983       Иначе
985         Записывает в NextRequest->bIsLastSegment значение true
989       Объявляет — FTimeValue PlayRangeEnd = Options.PlaybackRange.End;
990       Если (PlayRangeEnd > ma->GetDuration())
992         Записывает в PlayRangeEnd значение ma->GetDuration()
994       Записывает в NextRequest->LastPTS значение PlayRangeEnd
995       Если (NextRequest->FirstDTS > PlayRangeEnd)
997         Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
1000       Записывает в OutSegment значение MoveTemp(NextRequest)
1001       Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
1003     Иначе
1003       Если (LoaderType == FTimelineAssetISOBMFF::ELoaderType::Muxed)
1006         Объявляет — TSharedPtr<FStreamSegmentRequestISOBMFF, ESPMode::ThreadSafe> NextRequest = MakeShared<FStreamSegmentRequestISOBMFF, ESPMode::ThreadSafe>();
1007         Записывает в *NextRequest значение *Request
1008         Записывает в NextRequest->DownloadStats значение {}
1009         Записывает в NextRequest->ConnectionInfo значение {}
1010         Вызывает AdjustMuxedDownload(NextRequest, MuxedSegmentDuration, EAdjustMuxType::Continuation)
1011         Если (NextRequest->bIsLastSegment)
1013           Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
1015         Записывает в OutSegment значение MoveTemp(NextRequest)
1016         Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
1018       Иначе
1020         Вызывает unimplemented()
1021         Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound)
1025 Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
```

<a id="sym-446753"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetLoopingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 1034 · function

```
IManifest::FResult Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetLoopingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & SequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

Возвращает результат GetStartingSegment с аргументами OutSegment, SequenceState, StartPosition, SearchType. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1034–1037

```
1036 Возвращает GetStartingSegment(OutSegment, SequenceState, StartPosition, SearchType)
```

<a id="sym-446754"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetContinuationSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 1045 · function

```
IManifest::FResult Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetContinuationSegment(TSharedPtrTS<IStreamSegment> & OutSegment,EStreamType InStreamType,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & InStartPosition,ESearchType InSearchType)
```

Границы Ctags · строки 1045–1066

```
1047 Если (LoaderType == FTimelineAssetISOBMFF::ELoaderType::Chunks || LoaderType == FTimelineAssetISOBMFF::ELoaderType::Fragmented)
1049   Объявляет — TSharedPtrTS<IStreamSegment> NewReq;
1050   Объявляет — FResult Result = GetStartingSegment(NewReq, InSequenceState, InStartPosition, InSearchType);
1051   Если (Result.IsSuccess())
1054     Объявляет — const FStreamSegmentRequestISOBMFF* Request = static_cast<const FStreamSegmentRequestISOBMFF*>(NewReq.Get());
1055     Цикл — for(int32 i=0; i<Request->DependentStreams.Num(); ++i)
1057       Если (Request->DependentStreams[i]->StreamType == InStreamType)
1059         Записывает в OutSegment значение Request->DependentStreams[i]
1060         Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
1065 Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound)
```

<a id="sym-446755"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetRetrySegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 1073 · function

```
IManifest::FResult Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetRetrySegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options,bool bReplaceWithFillerData)
```

Границы Ctags · строки 1073–1123

```
1075 Объявляет — const FStreamSegmentRequestISOBMFF* Request = static_cast<const FStreamSegmentRequestISOBMFF*>(CurrentSegment.Get());
1076 Если (Request)
1078   Если (LoaderType == FTimelineAssetISOBMFF::ELoaderType::Chunks || LoaderType == FTimelineAssetISOBMFF::ELoaderType::Fragmented)
1082     Объявляет — TSharedPtr<FStreamSegmentRequestISOBMFF, ESPMode::ThreadSafe> NextRequest = MakeShared<FStreamSegmentRequestISOBMFF, ESPMode::ThreadSafe>();
1083     Записывает в *NextRequest значение *Request
1084     Записывает в NextRequest->DownloadStats значение {}
1085     Записывает в NextRequest->ConnectionInfo значение {}
1086     Операция — ++NextRequest->NumOverallRetries
1087     Если (NextRequest->Track.TrackIterator)
1089       Вызывает NextRequest->Track.TrackIterator->GetCurrentChunkRemainingSampleInfo(NextRequest->Track.TrackChunkSampleInfo)
1090       Вызывает NextRequest->SegmentDuration.SetFromND(NextRequest->Track.TrackChunkSampleInfo.Duration, NextRequest->Track.TrackIterator->GetTimescale())
1091       Объявляет — auto DTS = NextRequest->Track.TrackIterator->GetEffectiveDTS();
1092       Объявляет — auto PTS = NextRequest->Track.TrackIterator->GetEffectivePTS();
1093       Вызывает NextRequest->FirstDTS.SetFromND(DTS.GetNumerator(), DTS.GetDenominator())
1094       Записывает в NextRequest->bIsLastSegment значение NextRequest->Track.TrackChunkSampleInfo.bIsLastChunk
1096     Иначе
1099       Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound)
1102     Записывает в OutSegment значение MoveTemp(NextRequest)
1103     Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
1105   Иначе
1105     Если (LoaderType == FTimelineAssetISOBMFF::ELoaderType::Muxed)
1108       Объявляет — TSharedPtr<FStreamSegmentRequestISOBMFF, ESPMode::ThreadSafe> NextRequest = MakeShared<FStreamSegmentRequestISOBMFF, ESPMode::ThreadSafe>();
1109       Записывает в *NextRequest значение *Request
1110       Записывает в NextRequest->DownloadStats значение {}
1111       Записывает в NextRequest->ConnectionInfo значение {}
1112       Операция — ++NextRequest->NumOverallRetries
1113       Вызывает AdjustMuxedDownload(NextRequest, MuxedSegmentDuration, EAdjustMuxType::Retry)
1114       Записывает в OutSegment значение MoveTemp(NextRequest)
1115       Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
1117     Иначе
1119       Вызывает unimplemented()
1122 Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound)
```

<a id="sym-446756"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetAverageSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 1130 · function

```
void Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetAverageSegmentDuration(FTimeValue & OutAverageSegmentDuration,const FString & AdaptationSetID,const FString & RepresentationID)
```

Границы Ctags · строки 1130–1137

```
1132 Объявляет — TSharedPtrTS<FTimelineAssetISOBMFF> ma = MediaAsset.Pin();
1133 Если (ma.IsValid())
1135   Вызывает ma->GetAverageSegmentDuration(OutAverageSegmentDuration, AdaptationSetID, RepresentationID)
```

<a id="sym-446757"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::IncreaseSegmentFetchDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 1145 · function

```
void Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::IncreaseSegmentFetchDelay(const FTimeValue & IncreaseAmount)
```

Границы Ctags · строки 1145–1148

```
1146 Пустое тело функции.
```

<a id="sym-446758"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::Build

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 1155 · function

```
FErrorDetail Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::Build(IPlayerSessionServices * InPlayerSessionServices,TArray<TSharedPtr<MP4Boxes::FMP4BoxBase,ESPMode::ThreadSafe>> && InParsedRootBoxes,const FString & InURL,TSharedPtr<FMP4DataLoader,ESPMode::ThreadSafe> InDataLoader,FMP4DataLoader::FCancellationCheckDelegate InCancelCheck)
```

Границы Ctags с фрагментами · строки 1155–1686

```
1158 Записывает в PlayerSessionServices значение InPlayerSessionServices
1159 Записывает в ParsedRootBoxes значение MoveTemp(InParsedRootBoxes)
1160 Записывает в MediaURL значение InURL
1161 Записывает в bIsLocalFile значение MediaURL.StartsWith(TEXT("file:"), ESearchCase::IgnoreCase)
1163 Объявляет — TArray<ElectraCDM::IMediaCDM::FCDMCandidate> DRMCandidates;
1164 Объявляет — auto DRMManager = PlayerSessionServices->GetDRMManager();
1166 Объявляет — FErrorDetail Error;
1167 Объявляет — auto SetError = [&Error](const FString& InMsg) -> void { Error.SetFacility(Facility::EFacility::ISOBMFFPlaylist); Error.SetMessage(InMsg); Error.SetCode(ERRCODE_MANIFEST_ISOBMFF_NO_PLAYABLE_STREAMS); };
1174 Объявляет — auto FindRootBox = [&](uint32 InType) -> TSharedPtr<MP4Boxes::FMP4BoxBase, ESPMode::ThreadSafe> { auto rb = ParsedRootBoxes.FindByPredicate([Type=InType](const TSharedPtr<MP4Boxes::FMP4BoxBase>& In) { return In->GetType() == Type;}); return rb ? *rb : nullptr; };
1179 Объявляет — TSharedPtr<MP4Boxes::FMP4BoxMOOV, ESPMode::ThreadSafe> MoovBox = StaticCastSharedPtr<MP4Boxes::FMP4BoxMOOV>(FindRootBox(MP4Utilities::MakeBoxAtom('m','o','o','v')));
1180 Если (!MoovBox)
1182   Вызывает SetError(TEXT("No `moov` box found, cannot play this file."))
1183   Возвращает Error
1186 Объявляет — auto MvhdBox = MoovBox->FindBoxRecursive<MP4Boxes::FMP4BoxMVHD>(MP4Utilities::MakeBoxAtom('m','v','h','d'), 0);
1187 Если (!MvhdBox)
1189   Вызывает SetError(TEXT("No `mvhd` box found. Invalid file."))
1190   Возвращает Error
1193 Объявляет — MP4Utilities::FFractionalTime FullMovieDuration = MvhdBox->GetDuration();
1196 Объявляет — TSharedPtr<MP4Boxes::FMP4BoxMOOF, ESPMode::ThreadSafe> FirstMoofBox = StaticCastSharedPtr<MP4Boxes::FMP4BoxMOOF>(FindRootBox(MP4Utilities::MakeBoxAtom('m','o','o','f')));
1197 Объявляет — auto MvexBox = MoovBox->FindBoxRecursive<MP4Boxes::FMP4BoxMVEX>(MP4Utilities::MakeBoxAtom('m','v','e','x'), 0);
1198 Если (FirstMoofBox && !MvexBox)
1200   Вызывает SetError(TEXT("No `mvex` box present in a file containing `moof` fragment boxes."))
1201   Возвращает Error
1203 Объявляет — const bool bIsFragmented = MvexBox || FirstMoofBox;
1204 Если (bIsFragmented)
1206   Объявляет — auto MehdBox = MvexBox->FindBoxRecursive<MP4Boxes::FMP4BoxMEHD>(MP4Utilities::MakeBoxAtom('m','e','h','d'), 0);
1207   Если (MehdBox)
1209     Вызывает FullMovieDuration.SetNumerator(MehdBox->GetFragmentDuration())
1211   Иначе
1211     Если (FullMovieDuration.GetNumerator() == 0)
1213       Вызывает SetError(TEXT("Duration in `mvhd` box is set to zero in a fragmented file that is missing a `mehd` box. This is not a usable mp4/mov file."))
1214       Возвращает Error
1218 Объявляет — TArray<TSharedPtr<FTrackInfo, ESPMode::ThreadSafe>> UsableTracks;
1219 Объявляет — TArray<TSharedPtr<MP4Boxes::FMP4BoxTRAK, ESPMode::ThreadSafe>> AllTracks;
1220 Вызывает MoovBox->GetAllBoxInstances(AllTracks, MP4Utilities::MakeBoxAtom('t','r','a','k'))
1221 Объявляет — int64 LongestTkD = 0;
1222 Объявляет — int64 ShortestTkD = TNumericLimits<int64>::Max();
1223 Объявляет — TMap<TSharedPtr<FTrackInfo, ESPMode::ThreadSafe>, TSharedPtr<MP4Boxes::FMP4BoxTRAK, ESPMode::ThreadSafe>> TrakMap;
1224 Объявляет — TSet<uint32> ReferencedTimecodeTrackIDs;
1225 Объявляет — TArray<TSharedPtr<FTrackInfo, ESPMode::ThreadSafe>> ExistingTimecodeTracks;
1226 Цикл — for(int32 i=0; i<AllTracks.Num(); ++i)
1228   Объявляет — const TSharedPtr<MP4Boxes::FMP4BoxTRAK, ESPMode::ThreadSafe>& ThisTrakBox(AllTracks[i]);
1230   Объявляет — TSharedPtr<FTrackInfo, ESPMode::ThreadSafe> TrkInf = MakeShared<FTrackInfo, ESPMode::ThreadSafe>();
1231   Объявляет — auto Tkhd = ThisTrakBox->FindBoxRecursive<MP4Boxes::FMP4BoxTKHD>(MP4Utilities::MakeBoxAtom('t','k','h','d'), 1);
1232   Объявляет — auto Mdhd = ThisTrakBox->FindBoxRecursive<MP4Boxes::FMP4BoxMDHD>(MP4Utilities::MakeBoxAtom('m','d','h','d'), 3);
1233   Если (!Tkhd || !Mdhd)
1235     Переходит к следующей итерации — continue;
1237   Записывает в TrkInf->TrackID значение Tkhd->GetTrackID()
1238   Записывает в TrkInf->TrackTimescale значение Mdhd->GetTimescale()
1239   Объявляет — int64 TrackDuration = Tkhd->GetDuration();
1240   Если (TrackDuration == TNumericLimits<int64>::Max())
1242     Переходит к следующей итерации — continue;
1248   Объявляет — auto Tref = ThisTrakBox->FindBoxRecursive<MP4Boxes::FMP4BoxTREF>(MP4Utilities::MakeBoxAtom('t','r','e','f'), 1);
1249   Если (Tref)
1251     Объявляет — auto References = Tref->GetEntriesOfType(MP4Utilities::MakeBoxAtom('t','m','c','d'));
1252     Если (References.Num())
1254       Если (References.Num() > 1)
1256         Вызывает LogMessage(IInfoLog::Warning, FString::Printf(TEXT("Track #%u contains more than one `tmcd` reference box. Using first reference only."), TrkInf->TrackID))
1258       Если (References[0].TrackIDs.Num())
1260         Если (References[0].TrackIDs.Num() > 1)
1262           Вызывает LogMessage(IInfoLog::Warning, FString::Printf(TEXT("Track #%u references more than one timecode track. Using first reference only."), TrkInf->TrackID))
1264         Записывает в TrkInf->ReferencedTimecodeTrackID значение References[0].TrackIDs[0]
1266         Перебор — for(auto& RefTkId : References[0].TrackIDs)
1268           Вызывает ReferencedTimecodeTrackIDs.Add(RefTkId)
1280   Объявляет — FString Msg;
1281   Если (!ElectraDecodersUtil::MP4::GetTrackFormatInfo(Msg, TrkInf->CodecFormat, TrkInf->DrmFormat, TrkInf->DecoderInformation, ThisTrakBox, TrkInf->TrackID, true))
1283     Переходит к следующей итерации — continue;
1286   Если (!TrkInf->DecoderInformation.bIsDecodable)
1288     Переходит к следующей итерации — continue;
1291   Если (TrkInf->DrmFormat.IsEncrypted())
1293     Если (!TrkInf->DrmFormat.EncryptionInfo.IsType<FDRMTypeFormat::FISOEncryptionInfo>() || !DRMManager)
1295       Переходит к следующей итерации — continue;
1297     Объявляет — const FDRMTypeFormat::FISOEncryptionInfo& EncInfo(TrkInf->DrmFormat.EncryptionInfo.Get<FDRMTypeFormat::FISOEncryptionInfo>());
1298     Если (!EncInfo.Scheme)
1300       Переходит к следующей итерации — continue;
1302     Объявляет — FString Scheme = FDRMManager::MakePrintableStringFromUint32(EncInfo.Scheme);
1303     Объявляет — TSharedPtr<ElectraCDM::IMediaCDMCapabilities, ESPMode::ThreadSafe> DRMCapabilities;
1304     Объявляет — bool bCanBeDecrypted = false;
1305     Цикл — for(int32 nI=0; nI<EncInfo.CDMInfos.Num(); ++nI)
1307       Объявляет — FString uuid = FDRMManager::MakeHexStringFromArray(EncInfo.CDMInfos[nI].SystemID);
1308       Записывает в DRMCapabilities значение DRMManager->GetCDMCapabilitiesForScheme(uuid, FString(), FString())
1309       Если (DRMCapabilities.IsValid())
1311         Объявляет — ElectraCDM::IMediaCDMCapabilities::ESupportResult Result = DRMCapabilities->SupportsCipher(Scheme);
1312         Если (Result == ElectraCDM::IMediaCDMCapabilities::ESupportResult::Supported)
1314           Записывает в bCanBeDecrypted значение true
1315           Объявляет — ElectraCDM::IMediaCDM::FCDMCandidate cand;
1316           Записывает в cand.SchemeId значение uuid
1317           Записывает в cand.CommonScheme значение Scheme
1318           Цикл — for(int32 j=0; j<EncInfo.CDMInfos[nI].KIDs.Num(); ++j)
1320             Вызывает cand.DefaultKIDs.Emplace(FDRMManager::MakeHexStringFromArray(EncInfo.CDMInfos[nI].KIDs[j]))
1322           Вызывает DRMCandidates.Emplace(MoveTemp(cand))
1327     Если (!bCanBeDecrypted)
1329       Переходит к следующей итерации — continue;
1334   Объявляет — FStreamCodecInformation ci(TrkInf->CodecFormat);
1335   Объявляет — IPlayerStreamFilter* StreamFilter = PlayerSessionServices->GetStreamFilter();
1336   Если (TrkInf->CodecFormat.Type == FCodecTypeFormat::EType::Timecode || (StreamFilter && StreamFilter->CanDecodeStream(ci)))
1339     Если (bIsFragmented)
1341       Записывает в TrkInf->FragmentInfo значение MakeShared<MP4Boxes::FMP4Track::FFragmentInfo, ESPMode::ThreadSafe>()
1342       Если (!TrkInf->FragmentInfo->Prepare(ThisTrakBox, MvexBox, ParsedRootBoxes))
1344         Вызывает LogMessage(IInfoLog::Warning, FString::Printf(TEXT("Fragmented track #%u could not be prepared, ignoring this track."), TrkInf->TrackID))
1345         Переходит к следующей итерации — continue;
1349       Объявляет — FTimeFraction MediaDur(TrkInf->FragmentInfo->GetTotalDuration(), Mdhd->GetTimescale());
1350       Записывает в TrackDuration значение MediaDur.GetAsTimebase(FullMovieDuration.GetDenominator())
1353       Если (TrkInf->CodecFormat.Type != FCodecTypeFormat::EType::Timecode && FullMovieDuration.GetNumerator() < TrackDuration)
1355         Вызывает FullMovieDuration.SetNumerator(TrackDuration)
1360     Если (TrkInf->CodecFormat.Type == FCodecTypeFormat::EType::Video || TrkInf->CodecFormat.Type == FCodecTypeFormat::EType::Audio)
1362       Если (TrackDuration > LongestTkD)
1364         Записывает в LongestTkD значение TrackDuration
1366       Если (TrackDuration < ShortestTkD)
1368         Записывает в ShortestTkD значение TrackDuration
1371     Вызывает TrakMap.Add(TrkInf, ThisTrakBox)
1373     Если (TrkInf->CodecFormat.Type == FCodecTypeFormat::EType::Timecode)
1375       Вызывает ExistingTimecodeTracks.Emplace(TrkInf)
1377     Вызывает UsableTracks.Emplace(MoveTemp(TrkInf))
1381 Объявляет — MP4Utilities::FFractionalTime AdjustedMovieDuration;
1382 Объявляет — bool bTruncateToShortestTrack = DEFAULT_TRUNCATE_MOVIE_TO_SHORTEST_TRACK;
1383 Объявляет — auto UserOpt = PlayerSessionServices->GetOptionValue(ISOBMFF::OptionKeyISOBMFFTruncateToShortestTrack);
1384 Если (UserOpt.IsValid())
1386   Записывает в bTruncateToShortestTrack значение UserOpt.SafeGetBool(false)
1388 Объявляет — int32 CVarOpt = CVarElectraISOBMFFPlayerForceDuration.GetValueOnAnyThread();
1389 Если (CVarOpt == 1)
1391   Записывает в bTruncateToShortestTrack значение true
1393 Иначе
1393   Если (CVarOpt == 2)
1395     Записывает в bTruncateToShortestTrack значение false
1397 Если (bTruncateToShortestTrack)
1399   Вызывает OverallTrackDuration.SetFromND(ShortestTkD, FullMovieDuration.GetDenominator())
1400   Вызывает AdjustedMovieDuration.SetFromND(ShortestTkD, FullMovieDuration.GetDenominator())
1402 Иначе
1404   Вызывает OverallTrackDuration.SetFromND(FullMovieDuration.GetNumerator(), FullMovieDuration.GetDenominator())
1405   Записывает в AdjustedMovieDuration значение FullMovieDuration
1408 Объявляет — int32 NumAddedTracks = 0;
1409 Цикл — for(int32 i=0; i<UsableTracks.Num(); ++i)
1411   Объявляет — TSharedPtr<FTrackInfo, ESPMode::ThreadSafe> TrkInf = UsableTracks[i];
1413   Объявляет — auto TRAKBox = TrakMap[TrkInf];
1414   Записывает в TrkInf->MP4Track значение MP4Boxes::FMP4Track::Create(TRAKBox, TrkInf->FragmentInfo)
1415   Если (!TrkInf->MP4Track->Prepare(FullMovieDuration, AdjustedMovieDuration))
1417     Переходит к следующей итерации — continue;
1420   Если (TrkInf->CodecFormat.Type == FCodecTypeFormat::EType::Timecode)
1422     Переходит к следующей итерации — continue;
1428   Выбор ветви — switch(TrkInf->CodecFormat.Type)
1430     Ветка FCodecTypeFormat::EType::Video
1432       Объявляет — TSharedPtrTS<FAdaptationSetISOBMFF> AdaptationSet = MakeSharedTS<FAdaptationSetISOBMFF>();
1433       Вызывает AdaptationSet->CreateFrom(TrkInf, FStreamCodecInformation(TrkInf->CodecFormat), NumAddedTracks, VideoAdaptationSets.Num())
1434       Вызывает VideoAdaptationSets.Add(MoveTemp(AdaptationSet))
1435       Выходит из ближайшего цикла или switch — break;
1437     Ветка FCodecTypeFormat::EType::Audio
1439       Объявляет — TSharedPtrTS<FAdaptationSetISOBMFF> AdaptationSet = MakeSharedTS<FAdaptationSetISOBMFF>();
1440       Вызывает AdaptationSet->CreateFrom(TrkInf, FStreamCodecInformation(TrkInf->CodecFormat), NumAddedTracks, AudioAdaptationSets.Num())
1441       Вызывает AudioAdaptationSets.Add(MoveTemp(AdaptationSet))
1442       Выходит из ближайшего цикла или switch — break;
1444     Ветка FCodecTypeFormat::EType::Subtitle
1446       Объявляет — TSharedPtrTS<FAdaptationSetISOBMFF> AdaptationSet = MakeSharedTS<FAdaptationSetISOBMFF>();
1447       Вызывает AdaptationSet->CreateFrom(TrkInf, FStreamCodecInformation(TrkInf->CodecFormat), NumAddedTracks, SubtitleAdaptationSets.Num())
1448       Вызывает SubtitleAdaptationSets.Add(MoveTemp(AdaptationSet))
1449       Выходит из ближайшего цикла или switch — break;
1451     Ветка default
1453       Выходит из ближайшего цикла или switch — break;
1456   Операция — ++NumAddedTracks
1460 Если (VideoAdaptationSets.Num() == 0 && AudioAdaptationSets.Num() == 0)
1462   Вызывает SetError(TEXT("No playable streams in this mp4"))
1463   Возвращает Error
1467 Если (bIsFragmented)
1470   Записывает в LoaderType значение ELoaderType::Fragmented
1472 Иначе
1472   Если (NumAddedTracks == 1)
1476     Записывает в LoaderType значение ELoaderType::Muxed
1478   Иначе
1484     Записывает в LoaderType значение ELoaderType::Muxed
1485     Объявляет — const int32 kNumProbeSamples = 100;
1486     Объявляет — const FTimespan kMaxPermittedInterleaveDuration(FTimespan::FromSeconds(0.75));
1487     Объявляет — bool bProbeDone = false;
1488     Цикл — for(int32 i=0; !bProbeDone && i<UsableTracks.Num(); ++i)
1490       Объявляет — TSharedPtr<FTrackInfo, ESPMode::ThreadSafe> TrkInf = UsableTracks[i];
1492       Если (TrkInf->CodecFormat.Type == FCodecTypeFormat::EType::Video || TrkInf->CodecFormat.Type == FCodecTypeFormat::EType::Audio)
1494         Объявляет — auto TkIt = TrkInf->MP4Track->CreateIterator();
1495         Объявляет — FTimespan Dur = TkIt->GetDurationAsTimespan();
1496         Объявляет — int64 Off = TkIt->GetSampleFileOffset();
1497         Объявляет — int64 NxtOff = Off + TkIt->GetSampleSize();
1498         Цикл — for(int32 si=1; si<kNumProbeSamples && TkIt->Next(); ++si)
1500           Если (TkIt->GetSampleFileOffset() != NxtOff)
1502             Выходит из ближайшего цикла или switch — break;
1504           Обновляет Dur операцией += с TkIt->GetDurationAsTimespan()
1505           Если (Dur > kMaxPermittedInterleaveDuration)
1507             Вызывает LogMessage(IInfoLog::Verbose, FString::Printf(TEXT("Track interleave duration seems large, using chunk read mode.")))
1508             Записывает в LoaderType значение ELoaderType::Chunks
1509             Записывает в bProbeDone значение true
1510             Выходит из ближайшего цикла или switch — break;
1512           Обновляет NxtOff операцией += с TkIt->GetSampleSize()
1519 Объявляет — bool bPrepareFirstTimecodes = PlayerSessionServices ? PlayerSessionServices->HaveOptionValue(Electra::OptionKeyParseTimecodeInfo) : false;
1522 Объявляет — auto Udta = MoovBox->FindBoxRecursive<MP4Boxes::FMP4BoxUDTA>(MP4Utilities::MakeBoxAtom('u','d','t','a'), 1);
1523 Если (Udta)
1525   Объявляет — auto Meta = Udta->FindBoxRecursive<MP4Boxes::FMP4BoxMETA>(MP4Utilities::MakeBoxAtom('m','e','t','a'), 1);
1526   Если (Meta)
1528     Объявляет — auto Hdlr = Meta->GetHandler();
1529     Если (Hdlr)
1531       Объявляет — uint32 hdlr = Hdlr->GetHandlerType();
1532       Объявляет — uint32 res0 = Hdlr->GetReservedValue(0);
1533       Объявляет — TArray<MP4Utilities::FMP4BoxInfo> Boxes;
1534       Перебор — for(auto &ch : Meta->GetChildren())
1536         Вызывает Boxes.Emplace(ch->GetBoxInfo())
1538       Записывает в MediaMetadata значение MakeSharedTS<FMetadataParser>()
1539       Если (MediaMetadata->Parse(hdlr, res0, Boxes) == FMetadataParser::EResult::Success)
1541         Вызывает PlayerSessionServices->SendMessageToPlayer(FPlaylistMetadataUpdateMessage::Create(FTimeValue(), MediaMetadata, false))
1543       Иначе
1545         Вызывает MediaMetadata.Reset()
1550   Если (bPrepareFirstTimecodes)
1552     Объявляет — auto CTIMBox = Udta->FindBoxRecursive<MP4Boxes::FMP4BoxBase>(MP4Utilities::MakeBoxAtom(0xa9U,'T','I','M'), 0);
1553     Объявляет — auto CTSCBox = Udta->FindBoxRecursive<MP4Boxes::FMP4BoxBase>(MP4Utilities::MakeBoxAtom(0xa9U,'T','S','C'), 0);
1554     Объявляет — auto CTSZBox = Udta->FindBoxRecursive<MP4Boxes::FMP4BoxBase>(MP4Utilities::MakeBoxAtom(0xa9U,'T','S','Z'), 0);
1555     Если (CTIMBox.IsValid() && CTSCBox.IsValid() && CTSZBox.IsValid())
1557       Объявляет — auto GetValue = [](const TSharedPtr<MP4Boxes::FMP4BoxBase, ESPMode::ThreadSafe>& InBox) -> FString { MP4Utilities::FMP4AtomReader timReader(InBox->GetBoxData()); FString String; uint16 StringLength, UnknownValue; if (timReader.Read(StringLength)&& timReader.Read(UnknownValue)) { if (timReader.ReadString(String, StringLength)) { return String; } } return FString(); };
1571       Объявляет — FTrackInfo::FFirstSampleTimecode tc;
1572       Объявляет — FFrameRate fr;
1573       Записывает в tc.Timecode значение GetValue(CTIMBox)
1574       Записывает в tc.Framerate значение FString::Printf(TEXT("%s/%s"), *GetValue(CTSCBox), *GetValue(CTSZBox))
1575       Объявляет — TOptional<FTimecode> ptc = FTimecode::ParseTimecode(tc.Timecode);
1576       Если (ptc.IsSet() && TryParseString(fr, *tc.Framerate))
1578         Объявляет — FFrameNumber fn = ptc.GetValue().ToFrameNumber(fr);
1579         Записывает в tc.TimecodeValue значение (uint32) fn.Value
1582       Цикл — for(int32 i=0; i<UsableTracks.Num(); ++i)
1584         Записывает в UsableTracks[i]->FirstSampleTimecode значение tc
1591 Если (bPrepareFirstTimecodes && ExistingTimecodeTracks.Num())
1593   Объявляет — TMap<uint32, FManifestISOBMFFInternal::FTrackInfo::FFirstSampleTimecode> TrackFirstTimecodeMap;
1594   Объявляет — auto LoadFirstTimecodeSample = [&](uint32 InTrackID) -> bool { if (auto TrInfp = ExistingTimecodeTracks.FindByPredicate([InTrackID](const TSharedPtr<FTrackInfo, ESPMode::ThreadSafe>& tk) { return tk->TrackID == InTrackID; } )) { if (auto TkIt = (*TrInfp)->MP4Track ? (*TrInfp)->MP4Track->CreateIterator() : nullptr) { TArray<uint8> Data; Data.SetNumUninitialized(TkIt->GetSampleSize()); int64 Result = InDataLoader->ReadData(Data.GetData(), TkIt->GetSampleSize(), TkIt->GetSampleFileOffset(), InCancelCheck); if (Result == TkIt->GetSampleSize()) { // Only handle 4 byte size timecode for now. if (TkIt->GetSampleSize() == 4) { FCodecTypeFormat::FTMCDTimecode TimecodeInfo((*TrInfp)->CodecFormat.Properties.Get<FCodecTypeFormat::FTMCDTimecode>()); FManifestISOBMFFInternal::FTrackInfo::FFirstSampleTimecode firstTC; firstTC.TimecodeValue = MP4Utilities::GetFromBigEndian(*reinterpret_cast<const uint32*>(Data.GetData())); firstTC.Framerate = TimecodeInfo.GetFrameRate().ToPrettyText().ToString(); firstTC.Timecode = TimecodeInfo.ConvertToTimecode(firstTC.TimecodeValue).ToString(); TrackFirstTimecodeMap.Add(InTrackID, firstTC); return true; } } } } return false; };
1623   Если (ReferencedTimecodeTrackIDs.Num())
1627     Перебор — for(auto& rttid : ReferencedTimecodeTrackIDs)
1629       Вызывает LoadFirstTimecodeSample(rttid)
1632     Перебор — for(auto &Tki : UsableTracks)
1634       Если (Tki->ReferencedTimecodeTrackID.IsSet() && TrackFirstTimecodeMap.Contains(Tki->ReferencedTimecodeTrackID.GetValue()))
1636         Записывает в Tki->FirstSampleTimecode значение TrackFirstTimecodeMap[Tki->ReferencedTimecodeTrackID.GetValue()]
1641   Иначе
1641     Если (ExistingTimecodeTracks.Num() == 1)
1643       Если (LoadFirstTimecodeSample(ExistingTimecodeTracks[0]->TrackID))
1645         Перебор — for(auto &Tki : UsableTracks)
1647           Записывает в Tki->FirstSampleTimecode значение TrackFirstTimecodeMap[ExistingTimecodeTracks[0]->TrackID]
1653 Если (bPrepareFirstTimecodes)
1655   Если (VideoAdaptationSets.Num())
1657     Объявляет — auto &tc = VideoAdaptationSets[0]->GetRepresentation()->GetTrackInfo()->FirstSampleTimecode;
1658     Если (tc.IsSet())
1660       Объявляет — const FVariantValue StartTimecodeValue(tc.GetValue().Timecode);
1661       Объявляет — const FVariantValue StartTimecodeFrameRate(tc.GetValue().Framerate);
1662       Вызывает PlayerSessionServices->GetMediaInfoDictionary().Set(MediaInfoStartTimecodeValue, StartTimecodeValue)
1663       Вызывает PlayerSessionServices->GetMediaInfoDictionary().Set(MediaInfoStartTimecodeFrameRate, StartTimecodeFrameRate)
1669 Если (DRMCandidates.Num())
1671   Объявляет — ElectraCDM::ECDMError Result = DRMManager->CreateDRMClient(DrmClient, DRMCandidates);
1672   Если (Result == ElectraCDM::ECDMError::Success && DrmClient.IsValid())
1674     Вызывает DrmClient->RegisterEventListener(DRMManager)
1675     Вызывает DrmClient->SetLicenseServerURL(MediaURL)
1676     Вызывает DrmClient->PrepareLicenses()
1678   Иначе
1680     Вызывает Error.SetFacility(Facility::EFacility::ISOBMFFPlaylist)
1681     Вызывает Error.SetMessage(FString::Printf(TEXT("Failed to create DRM client with error %d"), (int32)Result))
1682     Вызывает Error.SetCode(ERRCODE_MANIFEST_ISOBMFF_DRM_ERROR)
1685 Возвращает Error
```

<a id="sym-446759"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::Build::__anonff2cd3180502

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 1168 · function

```
void Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::Build::__anonff2cd3180502(const FString& InMsg)
```

Лямбда AST · строки 1168–1172

```
1167 Захват лямбды — [&Error]
1169 Вызывает Error.SetFacility(Facility::EFacility::ISOBMFFPlaylist)
1170 Вызывает Error.SetMessage(InMsg)
1171 Вызывает Error.SetCode(ERRCODE_MANIFEST_ISOBMFF_NO_PLAYABLE_STREAMS)
```

<a id="sym-446760"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::Build::__anonff2cd3180602

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 1175 · function

```
TSharedPtr<MP4Boxes::FMP4BoxBase,ESPMode::ThreadSafe> Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::Build::__anonff2cd3180602(uint32 InType)
```

Лямбда AST · строки 1175–1178

```
1174 Захват лямбды — [&]
1176 Объявляет — auto rb = ParsedRootBoxes.FindByPredicate([Type=InType](const TSharedPtr<MP4Boxes::FMP4BoxBase>& In) { return In->GetType() == Type;});
1177 Возвращает rb ? *rb : nullptr
```

<a id="sym-446761"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::Build::__anonff2cd3180602::__anonff2cd3180702

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 1176 · function

```
Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::Build::__anonff2cd3180602::__anonff2cd3180702(const TSharedPtr<MP4Boxes::FMP4BoxBase>& In)
```

Лямбда AST · строки 1176–1176

```
1176 Захват лямбды — [Type=InType]
1176 Возвращает In->GetType() == Type
```

<a id="sym-446762"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::Build::__anonff2cd3180802

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 1558 · function

```
FString Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::Build::__anonff2cd3180802(const TSharedPtr<MP4Boxes::FMP4BoxBase, ESPMode::ThreadSafe>& InBox)
```

Лямбда AST · строки 1558–1570

```
1557 Захват лямбды — []
1559 Объявляет — MP4Utilities::FMP4AtomReader timReader(InBox->GetBoxData());
1560 Объявляет — FString String;
1561 Объявляет — uint16 StringLength, UnknownValue;
1562 Если (timReader.Read(StringLength)&& timReader.Read(UnknownValue))
1564   Если (timReader.ReadString(String, StringLength))
1566     Возвращает String
1569 Возвращает FString()
```

<a id="sym-446763"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::Build::__anonff2cd3180902

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 1595 · function

```
bool Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::Build::__anonff2cd3180902(uint32 InTrackID)
```

Лямбда AST · строки 1595–1620

```
1594 Захват лямбды — [&]
1596 Если (auto TrInfp = ExistingTimecodeTracks.FindByPredicate([InTrackID](const TSharedPtr<FTrackInfo, ESPMode::ThreadSafe>& tk) { return tk->TrackID == InTrackID; } ))
1598   Если (auto TkIt = (*TrInfp)->MP4Track ? (*TrInfp)->MP4Track->CreateIterator() : nullptr)
1600     Объявляет — TArray<uint8> Data;
1601     Вызывает Data.SetNumUninitialized(TkIt->GetSampleSize())
1602     Объявляет — int64 Result = InDataLoader->ReadData(Data.GetData(), TkIt->GetSampleSize(), TkIt->GetSampleFileOffset(), InCancelCheck);
1603     Если (Result == TkIt->GetSampleSize())
1606       Если (TkIt->GetSampleSize() == 4)
1608         Объявляет — FCodecTypeFormat::FTMCDTimecode TimecodeInfo((*TrInfp)->CodecFormat.Properties.Get<FCodecTypeFormat::FTMCDTimecode>());
1609         Объявляет — FManifestISOBMFFInternal::FTrackInfo::FFirstSampleTimecode firstTC;
1610         Записывает в firstTC.TimecodeValue значение MP4Utilities::GetFromBigEndian(*reinterpret_cast<const uint32*>(Data.GetData()))
1611         Записывает в firstTC.Framerate значение TimecodeInfo.GetFrameRate().ToPrettyText().ToString()
1612         Записывает в firstTC.Timecode значение TimecodeInfo.ConvertToTimecode(firstTC.TimecodeValue).ToString()
1613         Вызывает TrackFirstTimecodeMap.Add(InTrackID, firstTC)
1614         Возвращает true
1619 Возвращает false
```

<a id="sym-446764"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::Build::__anonff2cd3180902::__anonff2cd3180a02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 1596 · function

```
Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::Build::__anonff2cd3180902::__anonff2cd3180a02(const TSharedPtr<FTrackInfo, ESPMode::ThreadSafe>& tk)
```

Лямбда AST · строки 1596–1596

```
1596 Захват лямбды — [InTrackID]
1596 Возвращает tk->TrackID == InTrackID
```

<a id="sym-446765"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 1689 · function

```
void Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

Границы Ctags · строки 1689–1695

```
1691 Если (PlayerSessionServices)
1693   Вызывает PlayerSessionServices->PostLog(Facility::EFacility::ISOBMFFPlaylist, Level, Message)
```

<a id="sym-446766"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetAverageSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 1698 · function

```
void Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetAverageSegmentDuration(FTimeValue & OutAverageSegmentDuration,const FString & AdaptationSetID,const FString & RepresentationID)
```

Передаёт управление OutAverageSegmentDuration.SetFromSeconds с аргументами 5.0. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1698–1702

```
1701 Вызывает OutAverageSegmentDuration.SetFromSeconds(5.0)
```

<a id="sym-446767"></a>

## Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::CreateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 1705 · function

```
void Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::CreateFrom(TSharedPtr<FTrackInfo,ESPMode::ThreadSafe> InTrack,const FStreamCodecInformation & InCodecInfo,int32,int32 InIndexOfType)
```

Границы Ctags · строки 1705–1715

```
1707 Записывает в Representation значение MakeSharedTS<FRepresentationISOBMFF>()
1708 Вызывает Representation->CreateFrom(InTrack, InCodecInfo)
1709 Записывает в CodecRFC6381 значение InTrack->CodecFormat.RFC6381
1710 Записывает в KindOfTrack значение InIndexOfType == 0 ? TEXT("main") : TEXT("translation")
1711 Записывает в LanguageTag значение InTrack->CodecFormat.LanguageTag
1712 Записывает в UniqueIdentifier значение Representation->GetUniqueIdentifier()
1713 Записывает в Duration значение InTrack->MP4Track->GetMappedTrackDuration().GetAsTimespan()
1714 Записывает в InternalTrackIndex значение InIndexOfType
```

<a id="sym-446768"></a>

## Electra::FManifestISOBMFFInternal::FRepresentationISOBMFF::CreateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.cpp, строка 1717 · function

```
void Electra::FManifestISOBMFFInternal::FRepresentationISOBMFF::CreateFrom(TSharedPtr<FTrackInfo,ESPMode::ThreadSafe> InTrack,const FStreamCodecInformation & InCodecInfo)
```

Границы Ctags · строки 1717–1768

```
1719 Записывает в Track значение MoveTemp(InTrack)
1720 Записывает в CodecInformation значение InCodecInfo
1724 Записывает в UniqueIdentifier значение LexToString(Track->TrackID)
1726 Записывает в Name значение Track->MP4Track->GetCommonMetadata().Name
1727 Если (Name.IsEmpty())
1729   Записывает в Name значение FString::Printf(TEXT("%s (ID=%u)"), *Track->MP4Track->GetCommonMetadata().HandlerName, Track->TrackID)
1733 Записывает в Bitrate значение Track->CodecFormat.Bitrate ? Track->CodecFormat.Bitrate : Track->CodecFormat.AverageBitrate
1737 Если (Bitrate == 0)
1739   Выбор ветви — switch(Track->CodecFormat.Type)
1741     Ветка FCodecTypeFormat::EType::Video
1743       Записывает в Bitrate значение 1 * 1024 * 1024
1744       Выходит из ближайшего цикла или switch — break;
1746     Ветка FCodecTypeFormat::EType::Audio
1748       Записывает в Bitrate значение 64 * 1024
1749       Выходит из ближайшего цикла или switch — break;
1751     Ветка FCodecTypeFormat::EType::Subtitle
1753       Записывает в Bitrate значение 8 * 1024
1754       Выходит из ближайшего цикла или switch — break;
1756     Ветка default
1759       Записывает в Bitrate значение 32 * 1024
1760       Выходит из ближайшего цикла или switch — break;
1764 Если (!CodecInformation.GetBitrate())
1766   Вызывает CodecInformation.SetBitrate(Bitrate)
```

<a id="sym-446769"></a>

## Electra::FManifestISOBMFFInternal::FManifestISOBMFFInternal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 49 · prototype

```
Electra::FManifestISOBMFFInternal::FManifestISOBMFFInternal(IPlayerSessionServices * InPlayerSessionServices)
```

[Разбор связанной реализации](symbols-0447.md#sym-446717)

<a id="sym-446770"></a>

## Electra::FManifestISOBMFFInternal::~FManifestISOBMFFInternal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 50 · prototype

```
Electra::FManifestISOBMFFInternal::~FManifestISOBMFFInternal()
```

[Разбор связанной реализации](symbols-0447.md#sym-446718)

<a id="sym-446771"></a>

## Electra::FManifestISOBMFFInternal::Build

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 52 · prototype

```
FErrorDetail Electra::FManifestISOBMFFInternal::Build(TArray<TSharedPtr<MP4Boxes::FMP4BoxBase>> && InParsedRootBoxes,const FString & URL,TSharedPtr<FMP4DataLoader,ESPMode::ThreadSafe> InDataLoader,FMP4DataLoader::FCancellationCheckDelegate InCancelCheck)
```

[Разбор связанной реализации](symbols-0447.md#sym-446719)

<a id="sym-446772"></a>

## Electra::FManifestISOBMFFInternal::GetMediaFormatType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 55 · function

```
EMediaFormatType Electra::FManifestISOBMFFInternal::GetMediaFormatType() const
```

AST · строки 55–56

```
56 Возвращает EMediaFormatType::ISOBMFF
```

<a id="sym-446773"></a>

## Electra::FManifestISOBMFFInternal::ReloadsPlaylistPeriodically

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 57 · function

```
bool Electra::FManifestISOBMFFInternal::ReloadsPlaylistPeriodically() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–58

```
58 Возвращает false
```

<a id="sym-446774"></a>

## Electra::FManifestISOBMFFInternal::SupportsMultipleTracksPerKind

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 59 · function

```
bool Electra::FManifestISOBMFFInternal::SupportsMultipleTracksPerKind() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–60

```
60 Возвращает true
```

<a id="sym-446775"></a>

## Electra::FManifestISOBMFFInternal::OrderOfTracksCanChangeDynamically

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 61 · function

```
bool Electra::FManifestISOBMFFInternal::OrderOfTracksCanChangeDynamically() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–62

```
62 Возвращает false
```

<a id="sym-446776"></a>

## Electra::FManifestISOBMFFInternal::GetPresentationType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 63 · function

```
EType Electra::FManifestISOBMFFInternal::GetPresentationType() const
```

AST · строки 63–64

```
64 Возвращает EType::OnDemand
```

<a id="sym-446777"></a>

## Electra::FManifestISOBMFFInternal::GetReplayType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 65 · function

```
EReplayEventType Electra::FManifestISOBMFFInternal::GetReplayType() const
```

AST · строки 65–66

```
66 Возвращает IManifest::EReplayEventType::NoReplay
```

<a id="sym-446778"></a>

## Electra::FManifestISOBMFFInternal::GetLowLatencyDescriptor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 67 · function

```
TSharedPtrTS<const FLowLatencyDescriptor> Electra::FManifestISOBMFFInternal::GetLowLatencyDescriptor() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 67–68

```
68 Возвращает nullptr
```

<a id="sym-446779"></a>

## Electra::FManifestISOBMFFInternal::CalculateCurrentLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 69 · function

```
FTimeValue Electra::FManifestISOBMFFInternal::CalculateCurrentLiveLatency(const FTimeValue & InCurrentPlaybackPosition,const FTimeValue & InEncoderLatency,bool bViaLatencyElement) const
```

Возвращает результат FTimeValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–70

```
70 Возвращает FTimeValue()
```

<a id="sym-446780"></a>

## Electra::FManifestISOBMFFInternal::GetAnchorTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 71 · function

```
FTimeValue Electra::FManifestISOBMFFInternal::GetAnchorTime() const
```

Возвращает результат FTimeValue::GetZero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–72

```
72 Возвращает FTimeValue::GetZero()
```

<a id="sym-446781"></a>

## Electra::FManifestISOBMFFInternal::GetTotalTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 73 · function

```
FTimeRange Electra::FManifestISOBMFFInternal::GetTotalTimeRange() const
```

AST · строки 73–74

```
74 Возвращает MediaAsset.IsValid() ? MediaAsset->GetTimeRange() : FTimeRange()
```

<a id="sym-446782"></a>

## Electra::FManifestISOBMFFInternal::GetSeekableTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 75 · function

```
FTimeRange Electra::FManifestISOBMFFInternal::GetSeekableTimeRange() const
```

Возвращает результат GetTotalTimeRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–76

```
76 Возвращает GetTotalTimeRange()
```

<a id="sym-446783"></a>

## Electra::FManifestISOBMFFInternal::GetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 77 · prototype

```
FTimeRange Electra::FManifestISOBMFFInternal::GetPlaybackRange(EPlaybackRangeType InRangeType) const
```

[Разбор связанной реализации](symbols-0447.md#sym-446722)

<a id="sym-446784"></a>

## Electra::FManifestISOBMFFInternal::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 78 · function

```
FTimeValue Electra::FManifestISOBMFFInternal::GetDuration() const
```

AST · строки 78–79

```
79 Возвращает MediaAsset.IsValid() ? MediaAsset->GetDuration() : FTimeValue()
```

<a id="sym-446785"></a>

## Electra::FManifestISOBMFFInternal::GetDefaultStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 80 · function

```
FTimeValue Electra::FManifestISOBMFFInternal::GetDefaultStartTime() const
```

AST · строки 80–81

```
81 Возвращает DefaultStartTime
```

<a id="sym-446786"></a>

## Electra::FManifestISOBMFFInternal::ClearDefaultStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 82 · function

```
void Electra::FManifestISOBMFFInternal::ClearDefaultStartTime()
```

Передаёт управление DefaultStartTime.SetToInvalid без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–83

```
83 Вызывает DefaultStartTime.SetToInvalid()
```

<a id="sym-446787"></a>

## Electra::FManifestISOBMFFInternal::GetDefaultEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 84 · function

```
FTimeValue Electra::FManifestISOBMFFInternal::GetDefaultEndTime() const
```

AST · строки 84–85

```
85 Возвращает DefaultEndTime
```

<a id="sym-446788"></a>

## Electra::FManifestISOBMFFInternal::ClearDefaultEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 86 · function

```
void Electra::FManifestISOBMFFInternal::ClearDefaultEndTime()
```

Передаёт управление DefaultEndTime.SetToInvalid без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 86–87

```
87 Вызывает DefaultEndTime.SetToInvalid()
```

<a id="sym-446789"></a>

## Electra::FManifestISOBMFFInternal::GetTrackMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 88 · prototype

```
void Electra::FManifestISOBMFFInternal::GetTrackMetadata(TArray<FTrackMetadata> & OutMetadata,EStreamType StreamType) const
```

[Разбор связанной реализации](symbols-0447.md#sym-446721)

<a id="sym-446790"></a>

## Electra::FManifestISOBMFFInternal::UpdateRunningMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 89 · function

```
void Electra::FManifestISOBMFFInternal::UpdateRunningMetaData(TSharedPtrTS<FMetadataParser> InUpdatedMetaData)
```

AST · строки 89–90

```
90 Пустое тело функции.
```

<a id="sym-446791"></a>

## Electra::FManifestISOBMFFInternal::GetMinBufferTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 91 · prototype

```
FTimeValue Electra::FManifestISOBMFFInternal::GetMinBufferTime() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446723)

<a id="sym-446792"></a>

## Electra::FManifestISOBMFFInternal::GetDesiredLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 92 · function

```
FTimeValue Electra::FManifestISOBMFFInternal::GetDesiredLiveLatency() const
```

Возвращает результат FTimeValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–93

```
93 Возвращает FTimeValue()
```

<a id="sym-446793"></a>

## Electra::FManifestISOBMFFInternal::GetLiveEdgePlayMode

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 94 · function

```
ELiveEdgePlayMode Electra::FManifestISOBMFFInternal::GetLiveEdgePlayMode() const
```

AST · строки 94–95

```
95 Возвращает IManifest::ELiveEdgePlayMode::Never
```

<a id="sym-446794"></a>

## Electra::FManifestISOBMFFInternal::GetPossiblePlaybackRates

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 96 · prototype

```
TRangeSet<double> Electra::FManifestISOBMFFInternal::GetPossiblePlaybackRates(EPlayRateType InForType) const
```

[Разбор связанной реализации](symbols-0447.md#sym-446725)

<a id="sym-446795"></a>

## Electra::FManifestISOBMFFInternal::GetProducerReferenceTimeInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 97 · prototype

```
TSharedPtrTS<IProducerReferenceTimeInfo> Electra::FManifestISOBMFFInternal::GetProducerReferenceTimeInfo(int64 ID) const
```

[Разбор связанной реализации](symbols-0447.md#sym-446724)

<a id="sym-446796"></a>

## Electra::FManifestISOBMFFInternal::UpdateDynamicRefetchCounter

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 98 · function

```
void Electra::FManifestISOBMFFInternal::UpdateDynamicRefetchCounter()
```

AST · строки 98–99

```
99 Пустое тело функции.
```

<a id="sym-446797"></a>

## Electra::FManifestISOBMFFInternal::PrepareForLooping

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 100 · function

```
void Electra::FManifestISOBMFFInternal::PrepareForLooping(int32 InNumLoopsToAdd)
```

AST · строки 100–101

```
101 Пустое тело функции.
```

<a id="sym-446798"></a>

## Electra::FManifestISOBMFFInternal::TriggerClockSync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 102 · function

```
void Electra::FManifestISOBMFFInternal::TriggerClockSync(EClockSyncType InClockSyncType)
```

AST · строки 102–103

```
103 Пустое тело функции.
```

<a id="sym-446799"></a>

## Electra::FManifestISOBMFFInternal::TriggerPlaylistRefresh

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 104 · function

```
void Electra::FManifestISOBMFFInternal::TriggerPlaylistRefresh()
```

AST · строки 104–105

```
105 Пустое тело функции.
```

<a id="sym-446800"></a>

## Electra::FManifestISOBMFFInternal::ReachedStableBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 106 · function

```
void Electra::FManifestISOBMFFInternal::ReachedStableBuffer()
```

AST · строки 106–107

```
107 Пустое тело функции.
```

<a id="sym-446801"></a>

## Electra::FManifestISOBMFFInternal::CreateStreamReaderHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 109 · prototype

```
IStreamReader * Electra::FManifestISOBMFFInternal::CreateStreamReaderHandler()
```

[Разбор связанной реализации](symbols-0447.md#sym-446726)

<a id="sym-446802"></a>

## Electra::FManifestISOBMFFInternal::FindPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 110 · prototype

```
FResult Electra::FManifestISOBMFFInternal::FindPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

[Разбор связанной реализации](symbols-0447.md#sym-446727)

<a id="sym-446803"></a>

## Electra::FManifestISOBMFFInternal::FindNextPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 111 · prototype

```
FResult Electra::FManifestISOBMFFInternal::FindNextPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,TSharedPtrTS<const IStreamSegment> CurrentSegment)
```

[Разбор связанной реализации](symbols-0447.md#sym-446728)

<a id="sym-446804"></a>

## Electra::FManifestISOBMFFInternal::FRepresentationISOBMFF::~FRepresentationISOBMFF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 117 · prototype

```
Electra::FManifestISOBMFFInternal::FRepresentationISOBMFF::~FRepresentationISOBMFF()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446805"></a>

## Electra::FManifestISOBMFFInternal::FRepresentationISOBMFF::CreateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 119 · prototype

```
void Electra::FManifestISOBMFFInternal::FRepresentationISOBMFF::CreateFrom(TSharedPtr<FTrackInfo,ESPMode::ThreadSafe> InTrack,const FStreamCodecInformation & InCodecInfo)
```

[Разбор связанной реализации](symbols-0447.md#sym-446768)

<a id="sym-446806"></a>

## Electra::FManifestISOBMFFInternal::FRepresentationISOBMFF::GetUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 121 · function

```
FString Electra::FManifestISOBMFFInternal::FRepresentationISOBMFF::GetUniqueIdentifier() const
```

AST · строки 121–122

```
122 Возвращает UniqueIdentifier
```

<a id="sym-446807"></a>

## Electra::FManifestISOBMFFInternal::FRepresentationISOBMFF::GetCodecInformation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 123 · function

```
const FStreamCodecInformation & Electra::FManifestISOBMFFInternal::FRepresentationISOBMFF::GetCodecInformation() const
```

Границы Ctags · строки 123–124

```
124 Возвращает CodecInformation
```

<a id="sym-446808"></a>

## Electra::FManifestISOBMFFInternal::FRepresentationISOBMFF::GetBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 125 · function

```
int32 Electra::FManifestISOBMFFInternal::FRepresentationISOBMFF::GetBitrate() const
```

AST · строки 125–126

```
126 Возвращает Bitrate
```

<a id="sym-446809"></a>

## Electra::FManifestISOBMFFInternal::FRepresentationISOBMFF::GetQualityIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 127 · function

```
int32 Electra::FManifestISOBMFFInternal::FRepresentationISOBMFF::GetQualityIndex() const
```

AST · строки 127–128

```
128 Возвращает 0
```

<a id="sym-446810"></a>

## Electra::FManifestISOBMFFInternal::FRepresentationISOBMFF::CanBePlayed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 129 · function

```
bool Electra::FManifestISOBMFFInternal::FRepresentationISOBMFF::CanBePlayed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 129–130

```
130 Возвращает true
```

<a id="sym-446811"></a>

## Electra::FManifestISOBMFFInternal::FRepresentationISOBMFF::GetName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 132 · function

```
const FString & Electra::FManifestISOBMFFInternal::FRepresentationISOBMFF::GetName() const
```

Границы Ctags · строки 132–133

```
133 Возвращает Name
```

<a id="sym-446812"></a>

## Electra::FManifestISOBMFFInternal::FRepresentationISOBMFF::GetTrackInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 134 · function

```
TSharedPtr<FTrackInfo,ESPMode::ThreadSafe> Electra::FManifestISOBMFFInternal::FRepresentationISOBMFF::GetTrackInfo() const
```

AST · строки 134–135

```
135 Возвращает Track
```

<a id="sym-446813"></a>

## Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::~FAdaptationSetISOBMFF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 147 · prototype

```
Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::~FAdaptationSetISOBMFF()
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446814"></a>

## Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::CreateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 149 · prototype

```
void Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::CreateFrom(TSharedPtr<FTrackInfo,ESPMode::ThreadSafe> InTrack,const FStreamCodecInformation & InCodecInfo,int32 InSequentialIndex,int32 InIndexOfType)
```

[Разбор связанной реализации](symbols-0447.md#sym-446767)

<a id="sym-446815"></a>

## Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::GetUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 151 · function

```
FString Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::GetUniqueIdentifier() const
```

AST · строки 151–152

```
152 Возвращает UniqueIdentifier
```

<a id="sym-446816"></a>

## Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::GetListOfCodecs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 153 · function

```
FString Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::GetListOfCodecs() const
```

AST · строки 153–154

```
154 Возвращает CodecRFC6381
```

<a id="sym-446817"></a>

## Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::GetLanguageTag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 155 · function

```
const BCP47::FLanguageTag & Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::GetLanguageTag() const
```

Границы Ctags · строки 155–156

```
156 Возвращает LanguageTag
```

<a id="sym-446818"></a>

## Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::GetNumberOfRepresentations

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 157 · function

```
int32 Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::GetNumberOfRepresentations() const
```

AST · строки 157–158

```
158 Возвращает 1
```

<a id="sym-446819"></a>

## Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::IsLowLatencyEnabled

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 159 · function

```
bool Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::IsLowLatencyEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 159–160

```
160 Возвращает false
```

<a id="sym-446820"></a>

## Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::GetRepresentationByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 161 · function

```
TSharedPtrTS<IPlaybackAssetRepresentation> Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::GetRepresentationByIndex(int32 RepresentationIndex) const
```

AST · строки 161–162

```
162 Возвращает RepresentationIndex == 0 ? Representation : TSharedPtrTS<IPlaybackAssetRepresentation>()
```

<a id="sym-446821"></a>

## Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::GetRepresentationByUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 163 · function

```
TSharedPtrTS<IPlaybackAssetRepresentation> Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::GetRepresentationByUniqueIdentifier(const FString & InUniqueIdentifier) const
```

AST · строки 163–164

```
164 Возвращает Representation.IsValid() && Representation->GetUniqueIdentifier() == InUniqueIdentifier ? Representation : TSharedPtrTS<IPlaybackAssetRepresentation>()
```

<a id="sym-446822"></a>

## Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::GetRepresentation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 165 · function

```
TSharedPtrTS<FRepresentationISOBMFF> Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::GetRepresentation() const
```

AST · строки 165–166

```
166 Возвращает Representation
```

<a id="sym-446823"></a>

## Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::GetTrackKind

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 167 · function

```
FString Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::GetTrackKind() const
```

AST · строки 167–168

```
168 Возвращает KindOfTrack
```

<a id="sym-446824"></a>

## Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::GetInternalTrackIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 169 · function

```
int32 Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::GetInternalTrackIndex() const
```

AST · строки 169–170

```
170 Возвращает InternalTrackIndex
```

<a id="sym-446825"></a>

## Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::GetInternalTrackDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 171 · function

```
FTimespan Electra::FManifestISOBMFFInternal::FAdaptationSetISOBMFF::GetInternalTrackDuration() const
```

AST · строки 171–172

```
172 Возвращает Duration
```

<a id="sym-446826"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::FTimelineAssetISOBMFF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 186 · function

```
Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::FTimelineAssetISOBMFF()
```

AST · строки 186–188

```
187 Инициализирует — : PlayerSessionServices(nullptr)
188 Пустое тело функции.
```

<a id="sym-446827"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::~FTimelineAssetISOBMFF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 190 · prototype

```
Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::~FTimelineAssetISOBMFF()
```

Явное объявление · строки 190–190

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446828"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::Build

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 192 · prototype

```
FErrorDetail Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::Build(IPlayerSessionServices * InPlayerSessionServices,TArray<TSharedPtr<MP4Boxes::FMP4BoxBase,ESPMode::ThreadSafe>> && InParsedRootBoxes,const FString & InURL,TSharedPtr<FMP4DataLoader,ESPMode::ThreadSafe> InDataLoader,FMP4DataLoader::FCancellationCheckDelegate InCancelCheck)
```

[Разбор связанной реализации](symbols-0447.md#sym-446758)

<a id="sym-446829"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 195 · function

```
FTimeRange Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetTimeRange() const
```

AST · строки 195–201

```
197 Объявляет — FTimeRange tr;
198 Вызывает tr.Start.SetToZero()
199 Записывает в tr.End значение GetDuration()
200 Возвращает tr
```

<a id="sym-446830"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 203 · function

```
FTimeValue Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetDuration() const
```

AST · строки 203–204

```
204 Возвращает OverallTrackDuration
```

<a id="sym-446831"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetAssetIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 206 · function

```
FString Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetAssetIdentifier() const
```

Возвращает результат FString с аргументами "mp4-asset.0". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–207

```
207 Возвращает FString("mp4-asset.0")
```

<a id="sym-446832"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 208 · function

```
FString Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetUniqueIdentifier() const
```

Возвращает результат FString с аргументами "mp4-media.0". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–209

```
209 Возвращает FString("mp4-media.0")
```

<a id="sym-446833"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetNumberOfAdaptationSets

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 210 · function

```
int32 Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetNumberOfAdaptationSets(EStreamType OfStreamType) const
```

AST · строки 210–231

```
212 Выбор ветви — switch(OfStreamType)
214   Ветка EStreamType::Video
216     Возвращает VideoAdaptationSets.Num()
218   Ветка EStreamType::Audio
220     Возвращает AudioAdaptationSets.Num()
222   Ветка EStreamType::Subtitle
224     Возвращает SubtitleAdaptationSets.Num()
226   Ветка default
228     Возвращает 0
```

<a id="sym-446834"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetAdaptationSetByTypeAndIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 232 · function

```
TSharedPtrTS<IPlaybackAssetAdaptationSet> Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetAdaptationSetByTypeAndIndex(EStreamType OfStreamType,int32 AdaptationSetIndex) const
```

AST · строки 232–250

```
234 Выбор ветви — switch(OfStreamType)
236   Ветка EStreamType::Video
238     Возвращает AdaptationSetIndex < VideoAdaptationSets.Num() ? VideoAdaptationSets[AdaptationSetIndex] : TSharedPtrTS<IPlaybackAssetAdaptationSet>()
240   Ветка EStreamType::Audio
242     Возвращает AdaptationSetIndex < AudioAdaptationSets.Num() ? AudioAdaptationSets[AdaptationSetIndex] : TSharedPtrTS<IPlaybackAssetAdaptationSet>()
244   Ветка EStreamType::Subtitle
246     Возвращает AdaptationSetIndex < SubtitleAdaptationSets.Num() ? SubtitleAdaptationSets[AdaptationSetIndex] : TSharedPtrTS<IPlaybackAssetAdaptationSet>()
249 Возвращает TSharedPtrTS<IPlaybackAssetAdaptationSet>()
```

<a id="sym-446835"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 252 · function

```
void Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetMetaData(TArray<FTrackMetadata> & OutMetadata,EStreamType StreamType) const
```

AST · строки 252–286

```
254 Цикл — for(int32 i=0, iMax=GetNumberOfAdaptationSets(StreamType); i<iMax; ++i)
256   Объявляет — TSharedPtrTS<FAdaptationSetISOBMFF> AdaptSet = StaticCastSharedPtr<FAdaptationSetISOBMFF>(GetAdaptationSetByTypeAndIndex(StreamType, i));
257   Если (AdaptSet.IsValid())
259     Объявляет — FTrackMetadata tm;
260     Записывает в tm.ID значение AdaptSet->GetUniqueIdentifier()
261     Записывает в tm.LanguageTagRFC5646 значение AdaptSet->GetLanguageTag()
262     Записывает в tm.Kind значение i==0 ? TEXT("main") : TEXT("translation")
263     Записывает в tm.Duration значение AdaptSet->GetInternalTrackDuration()
265     Цикл — for(int32 j=0, jMax=AdaptSet->GetNumberOfRepresentations(); j<jMax; ++j)
267       Объявляет — TSharedPtrTS<FRepresentationISOBMFF> Repr = StaticCastSharedPtr<FRepresentationISOBMFF>(AdaptSet->GetRepresentationByIndex(j));
268       Если (Repr.IsValid())
270         Объявляет — FStreamMetadata sd;
271         Записывает в sd.Bandwidth значение Repr->GetBitrate()
272         Записывает в sd.CodecInformation значение Repr->GetCodecInformation()
273         Записывает в sd.ID значение Repr->GetUniqueIdentifier()
275         Записывает в tm.HighestBandwidth значение sd.Bandwidth
276         Записывает в tm.HighestBandwidthCodec значение sd.CodecInformation
278         Записывает в tm.Label значение Repr->GetName()
280         Вызывает tm.StreamDetails.Emplace(MoveTemp(sd))
283     Вызывает OutMetadata.Emplace(MoveTemp(tm))
```

<a id="sym-446836"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::UpdateRunningMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 288 · function

```
void Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::UpdateRunningMetaData(const FString & InKindOfValue,const FVariant & InNewValue)
```

AST · строки 288–289

```
289 Пустое тело функции.
```

<a id="sym-446837"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetAverageSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 291 · prototype

```
void Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetAverageSegmentDuration(FTimeValue & OutAverageSegmentDuration,const FString & AdaptationSetID,const FString & RepresentationID)
```

[Разбор связанной реализации](symbols-0447.md#sym-446766)

<a id="sym-446838"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetMediaURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 292 · function

```
const FString & Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetMediaURL() const
```

Границы Ctags · строки 292–295

```
294 Возвращает MediaURL
```

<a id="sym-446839"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetAdaptationSetByTypeAndID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 297 · function

```
TSharedPtrTS<FAdaptationSetISOBMFF> Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetAdaptationSetByTypeAndID(EStreamType InStreamType,const FString & InID) const
```

AST · строки 297–324

```
299 Объявляет — const TArray<TSharedPtrTS<FAdaptationSetISOBMFF>>* AdSet = nullptr;
300 Выбор ветви — switch(InStreamType)
302   Ветка EStreamType::Video
304     Записывает в AdSet значение &VideoAdaptationSets
305     Выходит из ближайшего цикла или switch — break;
307   Ветка EStreamType::Audio
309     Записывает в AdSet значение &AudioAdaptationSets
310     Выходит из ближайшего цикла или switch — break;
312   Ветка EStreamType::Subtitle
314     Записывает в AdSet значение &SubtitleAdaptationSets
315     Выходит из ближайшего цикла или switch — break;
317   Ветка default
319     Возвращает nullptr
322 Объявляет — auto Adpt = (*AdSet).FindByPredicate([InID](const TSharedPtrTS<FAdaptationSetISOBMFF>& e) {return e->GetUniqueIdentifier().Equals(InID);});
323 Возвращает Adpt ? *Adpt : nullptr
```

<a id="sym-446840"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetAdaptationSetByTypeAndID::__anon763e563d0102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 322 · function

```
Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetAdaptationSetByTypeAndID::__anon763e563d0102(const TSharedPtrTS<FAdaptationSetISOBMFF>& e)
```

Лямбда AST · строки 322–322

```
322 Захват лямбды — [InID]
322 Возвращает e->GetUniqueIdentifier().Equals(InID)
```

<a id="sym-446841"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetLoaderType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 332 · function

```
ELoaderType Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetLoaderType() const
```

AST · строки 332–333

```
333 Возвращает LoaderType
```

<a id="sym-446842"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetDrmClient

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 335 · function

```
TSharedPtrTS<ElectraCDM::IMediaCDMClient> Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::GetDrmClient() const
```

AST · строки 335–336

```
336 Возвращает DrmClient
```

<a id="sym-446843"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::FPlayRangeEndInfo::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 341 · function

```
void Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::FPlayRangeEndInfo::Clear()
```

AST · строки 341–346

```
343 Вызывает Time.SetToInvalid()
344 Вызывает FileOffsetsPerTrackID.Empty()
345 Записывает в TotalFileEndOffset значение -1
```

<a id="sym-446844"></a>

## Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 352 · prototype

```
void Electra::FManifestISOBMFFInternal::FTimelineAssetISOBMFF::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

[Разбор связанной реализации](symbols-0447.md#sym-446765)

<a id="sym-446845"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::FPlayPeriodISOBMFF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 372 · prototype

```
Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::FPlayPeriodISOBMFF(TSharedPtrTS<FTimelineAssetISOBMFF> InMediaAsset)
```

Реализация для этой записи пока не установлена.

<a id="sym-446846"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::~FPlayPeriodISOBMFF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 373 · prototype

```
Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::~FPlayPeriodISOBMFF()
```

[Разбор связанной реализации](symbols-0447.md#sym-446730)

<a id="sym-446847"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::SetStreamPreferences

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 374 · prototype

```
void Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::SetStreamPreferences(EStreamType ForStreamType,const FStreamSelectionAttributes & StreamAttributes)
```

[Разбор связанной реализации](symbols-0447.md#sym-446731)

<a id="sym-446848"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetReadyState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 375 · prototype

```
EReadyState Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetReadyState()
```

[Разбор связанной реализации](symbols-0447.md#sym-446733)

<a id="sym-446849"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::Load

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 376 · prototype

```
void Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::Load()
```

[Разбор связанной реализации](symbols-0447.md#sym-446734)

<a id="sym-446850"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::PrepareForPlay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 377 · prototype

```
void Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::PrepareForPlay()
```

[Разбор связанной реализации](symbols-0447.md#sym-446735)

<a id="sym-446851"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetDefaultStartingBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 378 · prototype

```
int64 Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetDefaultStartingBitrate() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446732)

<a id="sym-446852"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetSelectedStreamBufferSourceInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 379 · prototype

```
TSharedPtrTS<FBufferSourceInfo> Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetSelectedStreamBufferSourceInfo(EStreamType StreamType)
```

[Разбор связанной реализации](symbols-0447.md#sym-446736)

<a id="sym-446853"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetSelectedAdaptationSetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 380 · prototype

```
FString Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetSelectedAdaptationSetID(EStreamType StreamType)
```

[Разбор связанной реализации](symbols-0447.md#sym-446737)

<a id="sym-446854"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::ChangeTrackStreamPreference

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 381 · prototype

```
ETrackChangeResult Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::ChangeTrackStreamPreference(EStreamType ForStreamType,const FStreamSelectionAttributes & StreamAttributes)
```

[Разбор связанной реализации](symbols-0447.md#sym-446738)

<a id="sym-446855"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetMediaAsset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 382 · prototype

```
TSharedPtrTS<ITimelineMediaAsset> Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetMediaAsset() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446742)

<a id="sym-446856"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::SelectStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 383 · prototype

```
void Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::SelectStream(const FString & AdaptationSetID,const FString & RepresentationID,int32 QualityIndex,int32 MaxQualityIndex)
```

[Разбор связанной реализации](symbols-0447.md#sym-446743)

<a id="sym-446857"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::TriggerInitSegmentPreload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 384 · prototype

```
void Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::TriggerInitSegmentPreload(const TArray<FInitSegmentPreload> & InitSegmentsToPreload)
```

[Разбор связанной реализации](symbols-0447.md#sym-446744)

<a id="sym-446858"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetStartingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 385 · prototype

```
FResult Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetStartingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

[Разбор связанной реализации](symbols-0447.md#sym-446749)

<a id="sym-446859"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetContinuationSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 386 · prototype

```
FResult Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetContinuationSegment(TSharedPtrTS<IStreamSegment> & OutSegment,EStreamType InStreamType,const FPlayerSequenceState & InLoopState,const FPlayStartPosition & InStartPosition,ESearchType InSearchType)
```

[Разбор связанной реализации](symbols-0447.md#sym-446754)

<a id="sym-446860"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetNextSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 387 · prototype

```
FResult Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetNextSegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options)
```

[Разбор связанной реализации](symbols-0447.md#sym-446752)

<a id="sym-446861"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetRetrySegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 388 · prototype

```
FResult Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetRetrySegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options,bool bReplaceWithFillerData)
```

[Разбор связанной реализации](symbols-0447.md#sym-446755)

<a id="sym-446862"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetLoopingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 389 · prototype

```
FResult Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetLoopingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

[Разбор связанной реализации](symbols-0447.md#sym-446753)

<a id="sym-446863"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::IncreaseSegmentFetchDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 390 · prototype

```
void Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::IncreaseSegmentFetchDelay(const FTimeValue & IncreaseAmount)
```

[Разбор связанной реализации](symbols-0447.md#sym-446757)

<a id="sym-446864"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetAverageSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 391 · prototype

```
void Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::GetAverageSegmentDuration(FTimeValue & OutAverageSegmentDuration,const FString & AdaptationSetID,const FString & RepresentationID)
```

[Разбор связанной реализации](symbols-0447.md#sym-446756)

<a id="sym-446865"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::SelectInitialStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 394 · prototype

```
void Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::SelectInitialStream(EStreamType StreamType)
```

[Разбор связанной реализации](symbols-0447.md#sym-446739)

<a id="sym-446866"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::SelectMetadataForAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 395 · prototype

```
TSharedPtrTS<FTrackMetadata> Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::SelectMetadataForAttributes(EStreamType StreamType,const FStreamSelectionAttributes & InAttributes)
```

[Разбор связанной реализации](symbols-0447.md#sym-446740)

<a id="sym-446867"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::MakeBufferSourceInfoFromMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 396 · prototype

```
void Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::MakeBufferSourceInfoFromMetadata(EStreamType StreamType,TSharedPtrTS<FBufferSourceInfo> & OutBufferSourceInfo,TSharedPtrTS<FTrackMetadata> InMetadata)
```

[Разбор связанной реализации](symbols-0447.md#sym-446741)

<a id="sym-446868"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::AggregateChunkSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 397 · prototype

```
void Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::AggregateChunkSamples(TSharedPtr<IStreamSegment,ESPMode::ThreadSafe> InOutRequest,const FTimespan & InMinDuration)
```

[Разбор связанной реализации](symbols-0447.md#sym-446745)

<a id="sym-446869"></a>

## Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::AdjustMuxedDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 404 · prototype

```
void Electra::FManifestISOBMFFInternal::FPlayPeriodISOBMFF::AdjustMuxedDownload(TSharedPtr<IStreamSegment,ESPMode::ThreadSafe> InOutRequest,const FTimespan & InMinDuration,EAdjustMuxType InType)
```

[Разбор связанной реализации](symbols-0447.md#sym-446746)

<a id="sym-446870"></a>

## Electra::FManifestISOBMFFInternal::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 422 · prototype

```
void Electra::FManifestISOBMFFInternal::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

[Разбор связанной реализации](symbols-0447.md#sym-446720)

<a id="sym-446871"></a>

## Electra::FManifestISOBMFFInternal::GetURLFragmentComponents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 424 · function

```
const TArray<FURL_RFC3986::FQueryParam> & Electra::FManifestISOBMFFInternal::GetURLFragmentComponents() const
```

Границы Ctags · строки 424–425

```
425 Возвращает URLFragmentComponents
```

<a id="sym-446872"></a>

## Electra::FManifestISOBMFFInternal::SetURLFragmentComponents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 427 · function

```
void Electra::FManifestISOBMFFInternal::SetURLFragmentComponents(TArray<FURL_RFC3986::FQueryParam> InURLFragmentComponents)
```

AST · строки 427–428

```
428 Записывает в URLFragmentComponents значение MoveTemp(InURLFragmentComponents)
```

<a id="sym-446873"></a>

## Electra::FManifestISOBMFFInternal::GetURLFragmentComponents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistISOBMFF.h, строка 430 · function

```
const TArray<FURL_RFC3986::FQueryParam> & Electra::FManifestISOBMFFInternal::GetURLFragmentComponents()
```

Границы Ctags · строки 430–431

```
431 Возвращает URLFragmentComponents
```

<a id="sym-446874"></a>

## Electra::FPlaylistReaderISOBMFF::FPlaylistReaderISOBMFF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 32 · prototype

```
Electra::FPlaylistReaderISOBMFF::FPlaylistReaderISOBMFF()
```

[Разбор связанной реализации](symbols-0447.md#sym-446890)

<a id="sym-446875"></a>

## Electra::FPlaylistReaderISOBMFF::Initialize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 33 · prototype

```
void Electra::FPlaylistReaderISOBMFF::Initialize(IPlayerSessionServices * PlayerSessionServices)
```

[Разбор связанной реализации](symbols-0447.md#sym-446892)

<a id="sym-446876"></a>

## Electra::FPlaylistReaderISOBMFF::~FPlaylistReaderISOBMFF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 35 · prototype

```
Electra::FPlaylistReaderISOBMFF::~FPlaylistReaderISOBMFF()
```

[Разбор связанной реализации](symbols-0447.md#sym-446891)

<a id="sym-446877"></a>

## Electra::FPlaylistReaderISOBMFF::GetMediaFormatType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 37 · function

```
EMediaFormatType Electra::FPlaylistReaderISOBMFF::GetMediaFormatType() const
```

AST · строки 37–38

```
38 Возвращает EMediaFormatType::ISOBMFF
```

<a id="sym-446878"></a>

## Electra::FPlaylistReaderISOBMFF::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 39 · prototype

```
void Electra::FPlaylistReaderISOBMFF::Close()
```

[Разбор связанной реализации](symbols-0447.md#sym-446893)

<a id="sym-446879"></a>

## Electra::FPlaylistReaderISOBMFF::HandleOnce

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 40 · function

```
void Electra::FPlaylistReaderISOBMFF::HandleOnce()
```

AST · строки 40–41

```
41 Пустое тело функции.
```

<a id="sym-446880"></a>

## Electra::FPlaylistReaderISOBMFF::GetPlaylistType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 43 · function

```
const FString & Electra::FPlaylistReaderISOBMFF::GetPlaylistType() const
```

Границы Ctags · строки 43–47

```
45 Объявляет — static FString Type("mp4");
46 Возвращает Type
```

<a id="sym-446881"></a>

## Electra::FPlaylistReaderISOBMFF::LoadAndParse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 49 · prototype

```
void Electra::FPlaylistReaderISOBMFF::LoadAndParse(const FString & InURL,const Playlist::FReplayEventParams & InReplayEventParams)
```

[Разбор связанной реализации](symbols-0447.md#sym-446898)

<a id="sym-446882"></a>

## Electra::FPlaylistReaderISOBMFF::GetURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 51 · function

```
FString Electra::FPlaylistReaderISOBMFF::GetURL() const
```

AST · строки 51–52

```
52 Возвращает MainPlaylistURL
```

<a id="sym-446883"></a>

## Electra::FPlaylistReaderISOBMFF::GetManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 55 · function

```
TSharedPtrTS<IManifest> Electra::FPlaylistReaderISOBMFF::GetManifest()
```

AST · строки 55–56

```
56 Возвращает Manifest
```

<a id="sym-446884"></a>

## Electra::FPlaylistReaderISOBMFF::StartWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 61 · prototype

```
void Electra::FPlaylistReaderISOBMFF::StartWorkerThread()
```

[Разбор связанной реализации](symbols-0447.md#sym-446894)

<a id="sym-446885"></a>

## Electra::FPlaylistReaderISOBMFF::StopWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 62 · prototype

```
void Electra::FPlaylistReaderISOBMFF::StopWorkerThread()
```

[Разбор связанной реализации](symbols-0447.md#sym-446895)

<a id="sym-446886"></a>

## Electra::FPlaylistReaderISOBMFF::WorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 63 · prototype

```
void Electra::FPlaylistReaderISOBMFF::WorkerThread()
```

[Разбор связанной реализации](symbols-0447.md#sym-446899)

<a id="sym-446887"></a>

## Electra::FPlaylistReaderISOBMFF::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 65 · prototype

```
void Electra::FPlaylistReaderISOBMFF::PostError(const FString & Message,uint16 Code,UEMediaError Error=UEMEDIA_ERROR_OK)
```

[Разбор связанной реализации](symbols-0447.md#sym-446896)

<a id="sym-446888"></a>

## Electra::FPlaylistReaderISOBMFF::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 66 · prototype

```
void Electra::FPlaylistReaderISOBMFF::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

[Разбор связанной реализации](symbols-0447.md#sym-446897)

<a id="sym-446889"></a>

## Electra::IPlaylistReaderISOBMFF::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 88 · function

```
TSharedPtrTS<IPlaylistReader> Electra::IPlaylistReaderISOBMFF::Create(IPlayerSessionServices * PlayerSessionServices)
```

AST · строки 88–96

```
90 Объявляет — TSharedPtrTS<FPlaylistReaderISOBMFF> PlaylistReader = MakeSharedTS<FPlaylistReaderISOBMFF>();
91 Если (PlaylistReader)
93   Вызывает PlaylistReader->Initialize(PlayerSessionServices)
95 Возвращает PlaylistReader
```

<a id="sym-446890"></a>

## Electra::FPlaylistReaderISOBMFF::FPlaylistReaderISOBMFF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 103 · function

```
Electra::FPlaylistReaderISOBMFF::FPlaylistReaderISOBMFF()
```

AST · строки 103–106

```
104 Инициализирует — : FMediaThread("ElectraPlayer::ISOBMFF Playlist")
105 Пустое тело функции.
```

<a id="sym-446891"></a>

## Electra::FPlaylistReaderISOBMFF::~FPlaylistReaderISOBMFF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 108 · function

```
Electra::FPlaylistReaderISOBMFF::~FPlaylistReaderISOBMFF()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает Close()
```

<a id="sym-446892"></a>

## Electra::FPlaylistReaderISOBMFF::Initialize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 113 · function

```
void Electra::FPlaylistReaderISOBMFF::Initialize(IPlayerSessionServices * InPlayerSessionServices)
```

Выполняет присваивание PlayerSessionServices из InPlayerSessionServices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–116

```
115 Записывает в PlayerSessionServices значение InPlayerSessionServices
```

<a id="sym-446893"></a>

## Electra::FPlaylistReaderISOBMFF::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 118 · function

```
void Electra::FPlaylistReaderISOBMFF::Close()
```

AST · строки 118–122

```
120 Записывает в bAbort значение true
121 Вызывает StopWorkerThread()
```

<a id="sym-446894"></a>

## Electra::FPlaylistReaderISOBMFF::StartWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 124 · function

```
void Electra::FPlaylistReaderISOBMFF::StartWorkerThread()
```

AST · строки 124–129

```
126 Вызывает check(!bIsWorkerThreadStarted)
127 Вызывает ThreadStart(FMediaRunnable::FStartDelegate::CreateRaw(this, &FPlaylistReaderISOBMFF::WorkerThread))
128 Записывает в bIsWorkerThreadStarted значение true
```

<a id="sym-446895"></a>

## Electra::FPlaylistReaderISOBMFF::StopWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 131 · function

```
void Electra::FPlaylistReaderISOBMFF::StopWorkerThread()
```

AST · строки 131–140

```
133 Если (bIsWorkerThreadStarted)
135   Вызывает WorkerThreadQuitSignal.Signal()
136   Вызывает ThreadWaitDone()
137   Вызывает ThreadReset()
138   Записывает в bIsWorkerThreadStarted значение false
```

<a id="sym-446896"></a>

## Electra::FPlaylistReaderISOBMFF::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 142 · function

```
void Electra::FPlaylistReaderISOBMFF::PostError(const FString & InMessage,uint16 InCode,UEMediaError InError)
```

AST · строки 142–154

```
144 Вызывает LastErrorDetail.Clear()
145 Вызывает LastErrorDetail.SetError(InError != UEMEDIA_ERROR_OK ? InError : UEMEDIA_ERROR_DETAIL)
146 Вызывает LastErrorDetail.SetFacility(Facility::EFacility::ISOBMFFPlaylistReader)
147 Вызывает LastErrorDetail.SetCode(InCode)
148 Вызывает LastErrorDetail.SetMessage(InMessage)
149 Вызывает check(PlayerSessionServices)
150 Если (PlayerSessionServices)
152   Вызывает PlayerSessionServices->PostError(LastErrorDetail)
```

<a id="sym-446897"></a>

## Electra::FPlaylistReaderISOBMFF::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 156 · function

```
void Electra::FPlaylistReaderISOBMFF::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

AST · строки 156–162

```
158 Если (PlayerSessionServices)
160   Вызывает PlayerSessionServices->PostLog(Facility::EFacility::ISOBMFFPlaylistReader, Level, Message)
```

<a id="sym-446898"></a>

## Electra::FPlaylistReaderISOBMFF::LoadAndParse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 164 · function

```
void Electra::FPlaylistReaderISOBMFF::LoadAndParse(const FString & InURL,const Playlist::FReplayEventParams & InReplayEventParams)
```

AST · строки 164–172

```
166 Объявляет — FURL_RFC3986 UrlParser;
167 Вызывает UrlParser.Parse(InURL)
168 Записывает в MainPlaylistURL значение UrlParser.Get(true, false)
169 Записывает в URLFragment значение UrlParser.GetFragment()
171 Вызывает StartWorkerThread()
```

<a id="sym-446899"></a>

## Electra::FPlaylistReaderISOBMFF::WorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 175 · function

```
void Electra::FPlaylistReaderISOBMFF::WorkerThread()
```

AST · строки 175–328

```
177 Вызывает LLM_SCOPE(ELLMTag::ElectraPlayer)
179 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_ISOBMFF_PlaylistWorker)
180 Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, ISOBMFF_PlaylistWorker)
182 Объявляет — TSharedPtrTS<IHTTPResponseCache> LocalCache = IHTTPResponseCache::Create(1024*1024, 32, nullptr);
184 Записывает в DataLoader значение FMP4DataLoader::Create()
185 Объявляет — auto DataLoaderCancel = FMP4DataLoader::FCancellationCheckDelegate::CreateLambda([&](){return bAbort;});
187 Объявляет — FMP4DataLoader::FHttpParams HttpParams;
188 Записывает в HttpParams.HTTPManager значение PlayerSessionServices->GetHTTPManager()
189 Записывает в HttpParams.HTTPResponseCache значение LocalCache
190 Вызывает DataLoader->Open(MainPlaylistURL, HttpParams)
191 Объявляет — bool bIsLocalFile = MainPlaylistURL.StartsWith(TEXT("file:"), ESearchCase::IgnoreCase);
193 Объявляет — MP4Utilities::FMP4BoxLocator BoxLocator;
194 Объявляет — TArray<TSharedPtr<MP4Utilities::FMP4BoxData, ESPMode::ThreadSafe>> RootBoxes;
195 Объявляет — const TArray<uint32> FirstBoxes { MP4Utilities::MakeBoxAtom('f','t','y','p'), MP4Utilities::MakeBoxAtom('s','t','y','p'), MP4Utilities::MakeBoxAtom('s','i','d','x'), MP4Utilities::MakeBoxAtom('f','r','e','e'), MP4Utilities::MakeBoxAtom('s','k','i','p') };
196 Объявляет — const TArray<uint32> StopAfterBoxes { MP4Utilities::MakeBoxAtom('m','o','o','v') };
197 Объявляет — const TArray<uint32> ReadBoxes;
198 Объявляет — bool bGotBoxes = BoxLocator.LocateAndReadRootBoxes(RootBoxes, DataLoader, FirstBoxes, StopAfterBoxes, false, ReadBoxes, DataLoaderCancel);
199 Записывает в ConnectionInfo значение DataLoader->GetConnectionInfo()
200 Объявляет — bool bHasErrored = ConnectionInfo.StatusInfo.ErrorDetail.IsSet();
202 Если (BoxLocator.GetLastError().Len())
204   Вызывает PostError(BoxLocator.GetLastError(), ERRCODE_ISOBMFF_INVALID_FILE, UEMEDIA_ERROR_FORMAT_ERROR)
208 Объявляет — const int32 Attempt = 1;
210 Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistDownloadMessage::Create(&ConnectionInfo, Playlist::EListType::Main, Playlist::ELoadType::Initial, Attempt))
212 Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistLoadedMessage::Create(LastErrorDetail, &ConnectionInfo, Playlist::EListType::Main, Playlist::ELoadType::Initial, Attempt))
214 Если (!bAbort && (!bGotBoxes || bHasErrored))
217   Если (ConnectionInfo.StatusInfo.ErrorDetail.IsError())
219     Вызывает PostError(FString::Printf(TEXT("%s while downloading \"%s\""), *ConnectionInfo.StatusInfo.ErrorDetail.GetMessage(), *ConnectionInfo.EffectiveURL), ERRCODE_ISOBMFF_DOWNLOAD_ERROR, UEMEDIA_ERROR_READ_ERROR)
222 Иначе
222   Если (bGotBoxes && !bAbort && !bHasErrored)
225     Если (RootBoxes.ContainsByPredicate([](const TSharedPtr<MP4Utilities::FMP4BoxData, ESPMode::ThreadSafe>& In){ return In->Type == MP4Utilities::MakeBoxAtom('m','o','o','v'); }))
227       Если (RootBoxes.ContainsByPredicate([](const TSharedPtr<MP4Utilities::FMP4BoxData, ESPMode::ThreadSafe>& In){ return In->Type == MP4Utilities::MakeBoxAtom('m','d','a','t'); }))
229         Вызывает LogMessage(IInfoLog::ELevel::Info, FString::Printf(TEXT("The movie at \"%s\" is not fast-startable. Consider moving the 'moov' box in front of the 'mdat' for faster startup times."), *ConnectionInfo.EffectiveURL))
233       Объявляет — TArray<TSharedPtr<MP4Boxes::FMP4BoxBase, ESPMode::ThreadSafe>> ParsedRootBoxes;
234       Вызывает ParsedRootBoxes.SetNum(RootBoxes.Num())
235       Объявляет — bool bIsFragmented = false;
236       Цикл — for(int32 i=0; i<RootBoxes.Num(); ++i)
238         Объявляет — MP4Boxes::FMP4BoxTreeParser tp;
239         Если (tp.ParseBoxTree(RootBoxes[i]))
241           Записывает в ParsedRootBoxes[i] значение tp.GetBoxTree()
243           Если (ParsedRootBoxes[i]->GetType() == MP4Utilities::MakeBoxAtom('m','o','o','v'))
245             Объявляет — auto MoovBox = StaticCastSharedPtr<MP4Boxes::FMP4BoxMOOV>(ParsedRootBoxes[i]);
246             Объявляет — auto MvexBox = MoovBox->FindBoxRecursive<MP4Boxes::FMP4BoxMVEX>(MP4Utilities::MakeBoxAtom('m','v','e','x'), 0);
247             Если (MvexBox)
249               Записывает в bIsFragmented значение true
253         Иначе
255           Вызывает PostError(FString::Printf(TEXT("Failed to parse the file's box structure.")), ERRCODE_ISOBMFF_INVALID_FILE, UEMEDIA_ERROR_FORMAT_ERROR)
256           Записывает в bHasErrored значение true
260       Если (bIsFragmented)
262         Если (!bIsLocalFile)
264           Вызывает LogMessage(IInfoLog::ELevel::Info, FString::Printf(TEXT("The movie at \"%s\" is fragmented and not a local file. Parsing the movie structure will be slow."), *ConnectionInfo.EffectiveURL))
268         Объявляет — TArray<TSharedPtr<MP4Utilities::FMP4BoxData, ESPMode::ThreadSafe>> FrgRootBoxes;
269         Объявляет — const TArray<uint32> FrgFirstBoxes;
270         Объявляет — const TArray<uint32> FrgStopAfterBoxes;
271         Объявляет — const TArray<uint32> FrgReadBoxes;
272         Записывает в bGotBoxes значение BoxLocator.LocateAndReadRootBoxes(FrgRootBoxes, DataLoader, FrgFirstBoxes, FrgStopAfterBoxes, false, FrgReadBoxes, DataLoaderCancel)
273         Записывает в ConnectionInfo значение DataLoader->GetConnectionInfo()
274         Записывает в bHasErrored значение ConnectionInfo.StatusInfo.ErrorDetail.IsSet()
275         Если (BoxLocator.GetLastError().Len())
277           Вызывает PostError(BoxLocator.GetLastError(), ERRCODE_ISOBMFF_INVALID_FILE, UEMEDIA_ERROR_FORMAT_ERROR)
279         Если (!bHasErrored)
281           Объявляет — int32 CurNumRootBoxes = RootBoxes.Num();
282           Вызывает RootBoxes.Append(MoveTemp(FrgRootBoxes))
283           Вызывает ParsedRootBoxes.SetNum(RootBoxes.Num())
284           Цикл — for(int32 i=CurNumRootBoxes; i<RootBoxes.Num(); ++i)
286             Объявляет — MP4Boxes::FMP4BoxTreeParser tp;
287             Если (tp.ParseBoxTree(RootBoxes[i]))
289               Записывает в ParsedRootBoxes[i] значение tp.GetBoxTree()
291             Иначе
293               Вызывает PostError(FString::Printf(TEXT("Failed to parse the file's box structure.")), ERRCODE_ISOBMFF_INVALID_FILE, UEMEDIA_ERROR_FORMAT_ERROR)
294               Записывает в bHasErrored значение true
300       Если (!bHasErrored)
302         Объявляет — TArray<FURL_RFC3986::FQueryParam> URLFragmentComponents;
303         Вызывает FURL_RFC3986::GetQueryParams(URLFragmentComponents, URLFragment, false)
304         Записывает в Manifest значение MakeSharedTS<FManifestISOBMFFInternal>(PlayerSessionServices)
305         Вызывает Manifest->SetURLFragmentComponents(MoveTemp(URLFragmentComponents))
306         Записывает в LastErrorDetail значение Manifest->Build(MoveTemp(ParsedRootBoxes), MainPlaylistURL, DataLoader, DataLoaderCancel)
307         Если (LastErrorDetail.IsSet())
309           Вызывает Manifest.Reset()
313         Вызывает PlayerSessionServices->ValidateMainPlaylistCustomProperty(GetPlaylistType(), MainPlaylistURL, TArray<FElectraHTTPStreamHeader>(), IPlayerSessionServices::FPlaylistProperty())
315         Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistLoadedMessage::Create(LastErrorDetail, &ConnectionInfo, Playlist::EListType::Variant, Playlist::ELoadType::Initial, Attempt))
318     Иначе
320       Вызывает PostError(FString::Printf(TEXT("No `moov` box found in \"%s\". This is not a valid file."), *ConnectionInfo.EffectiveURL), ERRCODE_ISOBMFF_INVALID_FILE, UEMEDIA_ERROR_FORMAT_ERROR)
324 Вызывает DataLoader->Close()
325 Вызывает DataLoader.Reset()
327 Вызывает WorkerThreadQuitSignal.Wait()
```

<a id="sym-446900"></a>

## Electra::FPlaylistReaderISOBMFF::WorkerThread::__anon1b95240b0102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 185 · function

```
Electra::FPlaylistReaderISOBMFF::WorkerThread::__anon1b95240b0102()
```

Лямбда AST · строки 185–185

```
185 Захват лямбды — [&]
185 Возвращает bAbort
```

<a id="sym-446901"></a>

## Electra::FPlaylistReaderISOBMFF::WorkerThread::__anon1b95240b0202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 225 · function

```
Electra::FPlaylistReaderISOBMFF::WorkerThread::__anon1b95240b0202(const TSharedPtr<MP4Utilities::FMP4BoxData, ESPMode::ThreadSafe>& In)
```

Лямбда AST · строки 225–225

```
225 Захват лямбды — []
225 Возвращает In->Type == MP4Utilities::MakeBoxAtom('m','o','o','v')
```

<a id="sym-446902"></a>

## Electra::FPlaylistReaderISOBMFF::WorkerThread::__anon1b95240b0302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.cpp, строка 227 · function

```
Electra::FPlaylistReaderISOBMFF::WorkerThread::__anon1b95240b0302(const TSharedPtr<MP4Utilities::FMP4BoxData, ESPMode::ThreadSafe>& In)
```

Лямбда AST · строки 227–227

```
227 Захват лямбды — []
227 Возвращает In->Type == MP4Utilities::MakeBoxAtom('m','d','a','t')
```

<a id="sym-446903"></a>

## Electra::IPlaylistReaderISOBMFF::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.h, строка 15 · prototype

```
TSharedPtrTS<IPlaylistReader> Electra::IPlaylistReaderISOBMFF::Create(IPlayerSessionServices * PlayerSessionServices)
```

[Разбор связанной реализации](symbols-0447.md#sym-446889)

<a id="sym-446904"></a>

## Electra::IPlaylistReaderISOBMFF::~IPlaylistReaderISOBMFF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/PlaylistReaderISOBMFF.h, строка 17 · prototype

```
Electra::IPlaylistReaderISOBMFF::~IPlaylistReaderISOBMFF()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446905"></a>

## Electra::FStreamSegmentRequestISOBMFF::GetDependentStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 26 · function

```
void Electra::FStreamSegmentRequestISOBMFF::GetDependentStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutDependentStreams) const
```

AST · строки 26–33

```
28 Вызывает OutDependentStreams.Empty()
29 Перебор — for(auto& Stream : DependentStreams)
31   Вызывает OutDependentStreams.Emplace(Stream)
```

<a id="sym-446906"></a>

## Electra::FStreamSegmentRequestISOBMFF::GetRequestedStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 35 · function

```
void Electra::FStreamSegmentRequestISOBMFF::GetRequestedStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutRequestedStreams)
```

AST · строки 35–49

```
37 Вызывает OutRequestedStreams.Empty()
38 Если (LoaderType == FStreamSegmentRequestISOBMFF::ELoaderType::Chunks || LoaderType == FStreamSegmentRequestISOBMFF::ELoaderType::Fragmented)
40   Перебор — for(auto& Stream : DependentStreams)
42     Вызывает OutRequestedStreams.Emplace(Stream)
45 Иначе
47   Вызывает OutRequestedStreams.Emplace(AsShared())
```

<a id="sym-446907"></a>

## Electra::FStreamSegmentRequestISOBMFF::GetEndedStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 51 · function

```
void Electra::FStreamSegmentRequestISOBMFF::GetEndedStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutAlreadyEndedStreams)
```

AST · строки 51–61

```
53 Вызывает OutAlreadyEndedStreams.Empty()
54 Если (LoaderType == FStreamSegmentRequestISOBMFF::ELoaderType::Muxed && PrimarySampleFileOffsetStart < 0)
56   Перебор — for(auto& Stream : DependentStreams)
58     Вызывает OutAlreadyEndedStreams.Emplace(Stream)
```

<a id="sym-446908"></a>

## Electra::FStreamSegmentRequestISOBMFF::GetTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 63 · function

```
FTimeRange Electra::FStreamSegmentRequestISOBMFF::GetTimeRange() const
```

AST · строки 63–71

```
65 Объявляет — FTimeRange tr;
66 Записывает в tr.Start значение FirstDTS
67 Записывает в tr.End значение tr.Start + SegmentDuration
68 Вызывает tr.Start.SetSequenceIndex(TimestampSequenceIndex)
69 Вызывает tr.End.SetSequenceIndex(TimestampSequenceIndex)
70 Возвращает tr
```

<a id="sym-446909"></a>

## Electra::FStreamReaderISOBMFF::~FStreamReaderISOBMFF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 79 · function

```
Electra::FStreamReaderISOBMFF::~FStreamReaderISOBMFF()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает Close()
```

<a id="sym-446910"></a>

## Electra::FStreamReaderISOBMFF::SetLoaderType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 84 · function

```
void Electra::FStreamReaderISOBMFF::SetLoaderType(FStreamSegmentRequestISOBMFF::ELoaderType InLoaderType)
```

Выполняет присваивание LoaderType из InLoaderType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в LoaderType значение InLoaderType
```

<a id="sym-446911"></a>

## Electra::FStreamReaderISOBMFF::LoadsMultiplexedTracksSequentially

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 89 · function

```
bool Electra::FStreamReaderISOBMFF::LoadsMultiplexedTracksSequentially()
```

Результат определяет оператор == для левого операнда LoaderType и правого операнда FStreamSegmentRequestISOBMFF::ELoaderType::Muxed.

AST · строки 89–92

```
91 Возвращает LoaderType == FStreamSegmentRequestISOBMFF::ELoaderType::Muxed
```

<a id="sym-446912"></a>

## Electra::FStreamReaderISOBMFF::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 94 · function

```
UEMediaError Electra::FStreamReaderISOBMFF::Create(IPlayerSessionServices * InPlayerSessionService,const CreateParam & InCreateParam)
```

AST · строки 94–135

```
96 Вызывает check(InPlayerSessionService)
97 Записывает в PlayerSessionService значение InPlayerSessionService
99 Если (!InCreateParam.MemoryProvider || !InCreateParam.EventListener)
101   Возвращает UEMEDIA_ERROR_BAD_ARGUMENTS
104 Записывает в bIsStarted значение true
105 Если (LoaderType == FStreamSegmentRequestISOBMFF::ELoaderType::Chunks || LoaderType == FStreamSegmentRequestISOBMFF::ELoaderType::Fragmented)
107   Цикл — for(int32 i=0; i<FMEDIA_STATIC_ARRAY_COUNT(StreamHandlers); ++i)
109     Записывает в StreamHandlers[i].PlayerSessionServices значение PlayerSessionService
110     Записывает в StreamHandlers[i].Parameters значение InCreateParam
111     Записывает в StreamHandlers[i].bTerminate значение false
112     Записывает в StreamHandlers[i].bWasStarted значение false
113     Записывает в StreamHandlers[i].bRequestCanceled значение false
114     Записывает в StreamHandlers[i].bSilentCancellation значение false
115     Записывает в StreamHandlers[i].bHasErrored значение false
116     Вызывает StreamHandlers[i].IsIdleSignal.Signal()
117     Вызывает StreamHandlers[i].ThreadSetName(i==0 ? "Electra ISOBMFF video loader" : i==1 ? "Electra ISOBMFF audio loader" : "Electra ISOBMFF subtitle loader")
122 Иначе
124   Записывает в StreamHandlers[0].PlayerSessionServices значение PlayerSessionService
125   Записывает в StreamHandlers[0].Parameters значение InCreateParam
126   Записывает в StreamHandlers[0].bTerminate значение false
127   Записывает в StreamHandlers[0].bWasStarted значение false
128   Записывает в StreamHandlers[0].bRequestCanceled значение false
129   Записывает в StreamHandlers[0].bSilentCancellation значение false
130   Записывает в StreamHandlers[0].bHasErrored значение false
131   Вызывает StreamHandlers[0].IsIdleSignal.Signal()
132   Вызывает StreamHandlers[0].ThreadSetName("Electra ISOBMFF loader")
134 Возвращает UEMEDIA_ERROR_OK
```

<a id="sym-446913"></a>

## Electra::FStreamReaderISOBMFF::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 138 · function

```
void Electra::FStreamReaderISOBMFF::Close()
```

AST · строки 138–160

```
140 Если (bIsStarted)
142   Записывает в bIsStarted значение false
144   Цикл — for(int32 i=0; i<FMEDIA_STATIC_ARRAY_COUNT(StreamHandlers); ++i)
146     Записывает в StreamHandlers[i].bTerminate значение true
147     Вызывает StreamHandlers[i].Cancel(true)
148     Вызывает StreamHandlers[i].SignalWork()
151   Цикл — for(int32 i=0; i<FMEDIA_STATIC_ARRAY_COUNT(StreamHandlers); ++i)
153     Если (StreamHandlers[i].bWasStarted)
155       Вызывает StreamHandlers[i].ThreadWaitDone()
156       Вызывает StreamHandlers[i].ThreadReset()
```

<a id="sym-446914"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 163 · function

```
void Electra::FStreamReaderISOBMFF::FStreamHandler::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

Передаёт управление PlayerSessionServices->PostLog с аргументами Facility::EFacility::ISOBMFFStreamReader, Level, Message. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 163–166

```
165 Вызывает PlayerSessionServices->PostLog(Facility::EFacility::ISOBMFFStreamReader, Level, Message)
```

<a id="sym-446915"></a>

## Electra::FStreamReaderISOBMFF::AddRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 168 · function

```
IStreamReader::EAddResult Electra::FStreamReaderISOBMFF::AddRequest(uint32 CurrentPlaybackSequenceID,TSharedPtrTS<IStreamSegment> InRequest)
```

AST · строки 168–237

```
170 Объявляет — TSharedPtrTS<FStreamSegmentRequestISOBMFF> Request = StaticCastSharedPtr<FStreamSegmentRequestISOBMFF>(InRequest);
171 Если ((LoaderType == FStreamSegmentRequestISOBMFF::ELoaderType::Chunks || LoaderType == FStreamSegmentRequestISOBMFF::ELoaderType::Fragmented) && !Request->DependentStreams.IsEmpty())
173   Вызывает PostError(PlayerSessionService, TEXT("Initial start request segments cannot be enqueued!"), 0)
174   Возвращает IStreamReader::EAddResult::Error
177 Иначе
177   Если (LoaderType != FStreamSegmentRequestISOBMFF::ELoaderType::Muxed || Request->PrimarySampleFileOffsetStart >= 0)
180     Объявляет — FStreamHandler* Handler = nullptr;
181     Если (LoaderType == FStreamSegmentRequestISOBMFF::ELoaderType::Chunks || LoaderType == FStreamSegmentRequestISOBMFF::ELoaderType::Fragmented)
183       Выбор ветви — switch(Request->GetType())
185         Ветка EStreamType::Video
187           Записывает в Handler значение &StreamHandlers[0]
188           Выходит из ближайшего цикла или switch — break;
190         Ветка EStreamType::Audio
192           Записывает в Handler значение &StreamHandlers[1]
193           Выходит из ближайшего цикла или switch — break;
195         Ветка EStreamType::Subtitle
197           Записывает в Handler значение &StreamHandlers[2]
198           Выходит из ближайшего цикла или switch — break;
200         Ветка default
202           Выходит из ближайшего цикла или switch — break;
206     Иначе
208       Записывает в Handler значение &StreamHandlers[0]
210     Если (!Handler)
212       Вызывает ErrorDetail.SetMessage(FString::Printf(TEXT("No handler for stream type")))
213       Возвращает IStreamReader::EAddResult::Error
216     Объявляет — bool bIsIdle = Handler->IsIdleSignal.WaitTimeout(1000 * 1000);
217     Если (!bIsIdle)
219       Вызывает ErrorDetail.SetMessage(FString::Printf(TEXT("The handler for this stream type is busy!?")))
220       Возвращает IStreamReader::EAddResult::Error
223     Вызывает Request->SetPlaybackSequenceID(CurrentPlaybackSequenceID)
224     Если (!Handler->bWasStarted)
226       Вызывает Handler->ThreadStart(FMediaRunnable::FStartDelegate::CreateRaw(Handler, &FStreamHandler::WorkerThread))
227       Записывает в Handler->bWasStarted значение true
230     Записывает в Handler->bRequestCanceled значение false
231     Записывает в Handler->bSilentCancellation значение false
232     Записывает в Handler->bHasErrored значение false
233     Записывает в Handler->CurrentRequest значение Request
234     Вызывает Handler->SignalWork()
236 Возвращает EAddResult::Added
```

<a id="sym-446916"></a>

## Electra::FStreamReaderISOBMFF::CancelRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 239 · function

```
void Electra::FStreamReaderISOBMFF::CancelRequest(EStreamType StreamType,bool bSilent)
```

AST · строки 239–260

```
241 Если (LoaderType == FStreamSegmentRequestISOBMFF::ELoaderType::Chunks || LoaderType == FStreamSegmentRequestISOBMFF::ELoaderType::Fragmented)
243   Если (StreamType == EStreamType::Video)
245     Вызывает StreamHandlers[0].Cancel(bSilent)
247   Иначе
247     Если (StreamType == EStreamType::Audio)
249       Вызывает StreamHandlers[1].Cancel(bSilent)
251     Иначе
251       Если (StreamType == EStreamType::Subtitle)
253         Вызывает StreamHandlers[2].Cancel(bSilent)
256 Иначе
258   Вызывает StreamHandlers[0].Cancel(bSilent)
```

<a id="sym-446917"></a>

## Electra::FStreamReaderISOBMFF::CancelRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 262 · function

```
void Electra::FStreamReaderISOBMFF::CancelRequests()
```

AST · строки 262–268

```
264 Цикл — for(int32 i=0; i<FMEDIA_STATIC_ARRAY_COUNT(StreamHandlers); ++i)
266   Вызывает StreamHandlers[i].Cancel(false)
```

<a id="sym-446918"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::Cancel

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 273 · function

```
void Electra::FStreamReaderISOBMFF::FStreamHandler::Cancel(bool bSilent)
```

Границы Ctags · строки 273–277

```
275 Записывает в bSilentCancellation значение bSilent
276 Записывает в bRequestCanceled значение true
```

<a id="sym-446919"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::SignalWork

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 279 · function

```
void Electra::FStreamReaderISOBMFF::FStreamHandler::SignalWork()
```

Передаёт управление WorkSignal.Release без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 279–282

```
281 Вызывает WorkSignal.Release()
```

<a id="sym-446920"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::HasBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 285 · function

```
bool Electra::FStreamReaderISOBMFF::FStreamHandler::HasBeenAborted() const
```

Границы Ctags · строки 285–288

```
287 Возвращает bRequestCanceled
```

<a id="sym-446921"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::HasErrored

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 290 · function

```
bool Electra::FStreamReaderISOBMFF::FStreamHandler::HasErrored() const
```

Границы Ctags · строки 290–293

```
292 Возвращает bHasErrored
```

<a id="sym-446922"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::HTTPProgressCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 295 · function

```
int32 Electra::FStreamReaderISOBMFF::FStreamHandler::HTTPProgressCallback(const IElectraHttpManager::FRequest * InRequest)
```

Границы Ctags · строки 295–299

```
298 Возвращает HasBeenAborted() ? 1 : 0
```

<a id="sym-446923"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::HTTPCompletionCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 301 · function

```
void Electra::FStreamReaderISOBMFF::FStreamHandler::HTTPCompletionCallback(const IElectraHttpManager::FRequest * InRequest)
```

Границы Ctags · строки 301–304

```
303 Записывает в bHasErrored значение InRequest->ConnectionInfo.StatusInfo.ErrorDetail.IsError()
```

<a id="sym-446924"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::WorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 307 · function

```
void Electra::FStreamReaderISOBMFF::FStreamHandler::WorkerThread()
```

Границы Ctags · строки 307–346

```
309 Вызывает LLM_SCOPE(ELLMTag::ElectraPlayer)
311 Цикл с условием — while(!bTerminate)
313   Вызывает WorkSignal.Obtain()
314   Если (!bTerminate)
316     Если (CurrentRequest.IsValid())
318       Вызывает IsIdleSignal.Reset()
319       Если (!bRequestCanceled)
321         Если (CurrentRequest->LoaderType == FStreamSegmentRequestISOBMFF::ELoaderType::Chunks || CurrentRequest->LoaderType == FStreamSegmentRequestISOBMFF::ELoaderType::Fragmented)
323           Вызывает HandleChunkOrFragmentRequest()
325         Иначе
325           Если (CurrentRequest->LoaderType == FStreamSegmentRequestISOBMFF::ELoaderType::Muxed)
327             Вызывает HandleMuxedRequest()
329           Иначе
331             Вызывает unimplemented()
332             Вызывает CurrentRequest.Reset()
335       Иначе
337         Вызывает CurrentRequest.Reset()
339       Вызывает IsIdleSignal.Signal()
341     Записывает в bRequestCanceled значение false
342     Записывает в bSilentCancellation значение false
343     Записывает в bHasErrored значение false
```

<a id="sym-446925"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::HandleMuxedRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 349 · function

```
void Electra::FStreamReaderISOBMFF::FStreamHandler::HandleMuxedRequest()
```

Границы Ctags с фрагментами · строки 349–775

```
351 Объявляет — TSharedPtrTS<FStreamSegmentRequestISOBMFF> Request = CurrentRequest;
354 Операция — struct FTrackVars { TSharedPtr<FAccessUnit::CodecData, ESPMode::ThreadSafe> CSD; TSharedPtr<FBufferSourceInfo, ESPMode::ThreadSafe> BufferInfo; TSharedPtr<ElectraCDM::IMediaCDMDecrypter, ESPMode::ThreadSafe> Decrypter; FDRMTypeFormat DrmFormat; ElectraCDM::FMediaCDMSampleInfo SampleEncryptionInfo; TArray<FAccessUnit*> AccessUnits; FTimeValue DurationSuccessfullyRead { FTimeValue::GetZero() }; FTimeValue DurationSuccessfullyDelivered { FTimeValue::GetZero() }; EStreamType StreamType { EStreamType::Unsupported }; bool bIsFirstInSequence { true }; bool bEndOfTrack { false }; bool bDeliveredLastAccessUnit { false }; bool bNotifiedOfTrackEnd { false }; bool bIsEncrypted { false }; int32 DependendStreamIdx { -1 }; }
372 Объявляет — TMap<uint32, FTrackVars> TrackMap;
373 Цикл — for(int32 i=0; i<Request->DependentStreams.Num(); ++i)
375   Объявляет — TSharedPtr<FAccessUnit::CodecData, ESPMode::ThreadSafe> CSD(new FAccessUnit::CodecData);
376   Записывает в CSD->CodecSpecificData значение Request->DependentStreams[i]->Track.TrackInfo->CodecFormat.CSD
377   Записывает в CSD->RawCSD значение Request->DependentStreams[i]->Track.TrackInfo->CodecFormat.DCR
378   Записывает в CSD->ParsedInfo значение FStreamCodecInformation(Request->DependentStreams[i]->Track.TrackInfo->CodecFormat)
379   Объявляет — TSharedPtr<FBufferSourceInfo, ESPMode::ThreadSafe> BufferInfo = MakeShared<FBufferSourceInfo, ESPMode::ThreadSafe>();
380   Записывает в BufferInfo->PlaybackSequenceID значение Request->GetPlaybackSequenceID()
381   Записывает в BufferInfo->PeriodID значение Request->AssetID
382   Записывает в BufferInfo->PeriodAdaptationSetID значение Request->AssetID + TEXT(".") + Request->DependentStreams[i]->AdaptationSetID
383   Записывает в BufferInfo->LanguageTag значение Request->DependentStreams[i]->LanguageTag
384   Записывает в BufferInfo->HardIndex значение Request->DependentStreams[i]->AdaptationSetTrackIndex
385   Записывает в BufferInfo->Codec значение CSD->ParsedInfo.GetCodecName()
386   Записывает в BufferInfo->Kind значение Request->DependentStreams[i]->KindOfTrack
387   Объявляет — FTrackVars tv;
388   Записывает в tv.DependendStreamIdx значение i
389   Записывает в tv.CSD значение MoveTemp(CSD)
390   Записывает в tv.BufferInfo значение MoveTemp(BufferInfo)
391   Записывает в tv.StreamType значение Request->DependentStreams[i]->StreamType
393   Записывает в tv.bEndOfTrack значение !Request->DependentStreams[i]->Track.TrackIterator
396   Если (tv.bEndOfTrack)
398     Записывает в tv.bNotifiedOfTrackEnd значение true
399     Вызывает Parameters.EventListener->OnFragmentReachedEOS(tv.StreamType, tv.BufferInfo)
402   Если (Request->DependentStreams[i]->Track.TrackInfo->DrmFormat.IsEncrypted())
404     Записывает в tv.bIsEncrypted значение true
405     Записывает в tv.DrmFormat значение Request->DependentStreams[i]->Track.TrackInfo->DrmFormat
406     Если (tv.DrmFormat.EncryptionInfo.IsType<FDRMTypeFormat::FISOEncryptionInfo>())
408       Объявляет — const FDRMTypeFormat::FISOEncryptionInfo& encInf(tv.DrmFormat.EncryptionInfo.Get<FDRMTypeFormat::FISOEncryptionInfo>());
409       Записывает в tv.SampleEncryptionInfo.DefaultKID значение encInf.DefaultKID
410       Записывает в tv.SampleEncryptionInfo.IV значение encInf.DefaultIV
411       Записывает в tv.SampleEncryptionInfo.Scheme4CC значение encInf.Scheme
412       Если (encInf.BlockPattern.IsSet())
414         Записывает в tv.SampleEncryptionInfo.Pattern.PatternType значение 1
415         Записывает в tv.SampleEncryptionInfo.Pattern.CryptByteBlock значение encInf.BlockPattern.GetValue().CryptByteBlock
416         Записывает в tv.SampleEncryptionInfo.Pattern.SkipByteBlock значение encInf.BlockPattern.GetValue().SkipByteBlock
418       Если (Request->DependentStreams[i]->DrmClient)
420         Вызывает Request->DependentStreams[i]->DrmClient->CreateDecrypter(tv.Decrypter, FString())
424   Вызывает TrackMap.Emplace(Request->DependentStreams[i]->Track.TrackInfo->TrackID, MoveTemp(tv))
427 Объявляет — Metrics::FSegmentDownloadStats& ds = Request->DownloadStats;
428 Записывает в ds.StatsID значение ++UniqueDownloadID
429 Записывает в ds.MediaAssetID значение Request->AssetID
430 Записывает в ds.AdaptationSetID значение Request->AdaptationSetID
431 Записывает в ds.RepresentationID значение Request->RepresentationID
432 Записывает в ds.Bitrate значение Request->Bitrate
433 Вызывает ds.FailureReason.Empty()
434 Записывает в ds.bWasSuccessful значение true
435 Записывает в ds.bWasAborted значение false
436 Записывает в ds.bDidTimeout значение false
437 Записывает в ds.HTTPStatusCode значение 0
438 Записывает в ds.StreamType значение Request->GetType()
439 Записывает в ds.SegmentType значение Metrics::ESegmentType::Media
440 Записывает в ds.PresentationTime значение Request->EarliestPTS.GetAsSeconds()
441 Записывает в ds.Duration значение Request->SegmentDuration.GetAsSeconds()
442 Записывает в ds.DurationDownloaded значение 0.0
443 Записывает в ds.DurationDelivered значение 0.0
444 Записывает в ds.TimeToFirstByte значение 0.0
445 Записывает в ds.TimeToDownload значение 0.0
446 Записывает в ds.ByteSize значение -1
447 Записывает в ds.NumBytesDownloaded значение 0
448 Записывает в ds.bInsertedFillerData значение false
449 Записывает в ds.URL.URL значение Request->MediaURL
450 Записывает в ds.bIsMissingSegment значение false
451 Записывает в ds.bParseFailure значение false
452 Записывает в ds.RetryNumber значение Request->NumOverallRetries
454 Вызывает Parameters.EventListener->OnFragmentOpen(Request)
456 Объявляет — TSharedPtrTS<IElectraHttpManager::FProgressListener> ProgressListener = MakeSharedTS<IElectraHttpManager::FProgressListener>();
457 Записывает в ProgressListener->CompletionDelegate значение IElectraHttpManager::FProgressListener::FCompletionDelegate::CreateRaw(this, &FStreamReaderISOBMFF::FStreamHandler::HTTPCompletionCallback)
458 Записывает в ProgressListener->ProgressDelegate значение IElectraHttpManager::FProgressListener::FProgressDelegate::CreateRaw(this, &FStreamReaderISOBMFF::FStreamHandler::HTTPProgressCallback)
460 Объявляет — const int64 StartOffset = Request->PrimarySampleFileOffsetStart;
461 Объявляет — const int64 EndOffset = Request->PrimarySampleFileOffsetEnd;
463 Вызывает ReceiveBuffer.Reset()
464 Записывает в ReceiveBuffer значение MakeSharedTS<FWaitableBuffer>()
465 Объявляет — TSharedPtrTS<IElectraHttpManager::FRequest> HTTP(new IElectraHttpManager::FRequest);
466 Записывает в HTTP->Parameters.URL значение Request->MediaURL
467 Записывает в HTTP->Parameters.Range.Start значение StartOffset
468 Записывает в HTTP->Parameters.Range.EndIncluding значение EndOffset - 1
469 Вызывает HTTP->Parameters.AcceptEncoding.Set(TEXT("identity"))
470 Записывает в HTTP->Parameters.ConnectTimeout значение PlayerSessionServices->GetOptionValue(ISOBMFF::OptionKeyISOBMFFLoadConnectTimeout).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(1000 * 8))
471 Записывает в HTTP->Parameters.NoDataTimeout значение PlayerSessionServices->GetOptionValue(ISOBMFF::OptionKeyISOBMFFLoadNoDataTimeout).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(1000 * 6))
472 Записывает в HTTP->ReceiveBuffer значение ReceiveBuffer
473 Записывает в HTTP->ProgressListener значение ProgressListener
474 Записывает в HTTP->ResponseCache значение PlayerSessionServices->GetHTTPResponseCache()
475 Вызывает PlayerSessionServices->GetHTTPManager()->AddRequest(HTTP, false)
477 Объявляет — bool bDone = false;
479 Объявляет — const uint32 PlaybackSequenceID = Request->GetPlaybackSequenceID();
482 Объявляет — auto GetNextTrackIndexToIterate = [&]() -> int32 { int64 NextIteratorFileDataOffset = TNumericLimits<int64>::Max(); int32 ItIdx = -1; for(int32 i=0; i<Request->DependentStreams.Num(); ++i) { if (Request->DependentStreams[i]->Track.TrackIterator && Request->DependentStreams[i]->Track.TrackIterator->GetSampleFileOffset() < NextIteratorFileDataOffset) { NextIteratorFileDataOffset = Request->DependentStreams[i]->Track.TrackIterator->GetSampleFileOffset(); ItIdx = i; } } return ItIdx; };
497 Объявляет — auto ShouldStop = [&]() -> bool { return HasErrored() || HasBeenAborted() || bTerminate; };
503 Объявляет — auto DiscardAllPendingAccessUnits = [&]() -> void { for(auto &tvit : TrackMap) { FTrackVars& tv(tvit.Value); while(!tv.AccessUnits.IsEmpty()) { FAccessUnit* AU = tv.AccessUnits.Pop(); FAccessUnit::Release(AU); AU = nullptr; } } };
517 Объявляет — auto DeliverAccessUnits = [&](bool bUntilDone) -> void { while(!HasBeenAborted() && !bTerminate) { int32 NumBlocked = 0; int32 NumWithAUs = 0; for(auto &tvit : TrackMap) { FTrackVars& tv(tvit.Value); if (tv.AccessUnits.Num()) { if (!tv.bDeliveredLastAccessUnit) { ++NumWithAUs; FAccessUnit* AU = tv.AccessUnits[0]; if (Parameters.EventListener->OnFragmentAccessUnitReceived(AU)) { tv.DurationSuccessfullyDelivered += AU->Duration; tv.bDeliveredLastAccessUnit |= AU->bIsLastInPeriod; tv.AccessUnits.RemoveAt(0); AU = nullptr; } else { ++NumBlocked; } } else { while(!tv.AccessUnits.IsEmpty()) { FAccessUnit* AU = tv.AccessUnits.Pop(); FAccessUnit::Release(AU); AU = nullptr; } } } else if (!tv.bNotifiedOfTrackEnd && !Request->DependentStreams[tv.DependendStreamIdx]->Track.TrackIterator) { tv.bNotifiedOfTrackEnd = true; Parameters.EventListener->OnFragmentReachedEOS(tv.StreamType, tv.BufferInfo); } } if (!bUntilDone || NumWithAUs == 0) { break; } if (NumBlocked == NumWithAUs) { FMediaRunnable::SleepMicroseconds(1000 * 10); } } };
571 Объявляет — int64 SizeNeededInBuffer = 0;
572 Объявляет — int32 NextTrackIndex = -1;
573 Цикл с условием — while(!bDone)
575   Если (NextTrackIndex < 0)
577     Записывает в NextTrackIndex значение GetNextTrackIndexToIterate()
579     Если (NextTrackIndex < 0)
581       Записывает в Request->bIsLastSegment значение true
582       Записывает в bDone значение true
583       Выходит из ближайшего цикла или switch — break;
586   Операция — TSharedPtrTS<FStreamSegmentRequestISOBMFF>& DepStr(Request->DependentStreams[NextTrackIndex])
588   Объявляет — FTrackVars& TrackVars(TrackMap[DepStr->Track.TrackInfo->TrackID]);
589   Вызывает check(DepStr->Track.TrackChunkSampleInfo.NumSamples)
591   Объявляет — const int64 SampleRelativeOffset = DepStr->Track.TrackIterator->GetSampleFileOffset() - StartOffset;
592   Объявляет — const int64 SampleSize = DepStr->Track.TrackIterator->GetSampleSize();
593   Записывает в SizeNeededInBuffer значение SampleRelativeOffset + SampleSize
596   Цикл с условием — while(!ShouldStop())
598     Если (ReceiveBuffer->WaitUntilSizeAvailable(SizeNeededInBuffer, 1000 * 100))
601       Если (ReceiveBuffer->GetLinearReadSize() < SizeNeededInBuffer)
603         Записывает в bDone значение true
605       Выходит из ближайшего цикла или switch — break;
607     Иначе
610       Вызывает DeliverAccessUnits(false)
613   Если (bDone || ShouldStop())
615     Выходит из ближайшего цикла или switch — break;
619   Объявляет — auto TrackIt = DepStr->Track.TrackIterator;
620   Объявляет — uint32 SampleNumber = TrackIt->GetSampleNumber();
621   Объявляет — MP4Utilities::FFractionalTime DTS = TrackIt->GetEffectiveDTS();
622   Объявляет — MP4Utilities::FFractionalTime PTS = TrackIt->GetEffectivePTS();
623   Объявляет — MP4Utilities::FFractionalTime Duration = TrackIt->GetDuration();
624   Объявляет — bool bIsSyncSample = TrackIt->IsSyncOrRAPSample();
627   Объявляет — FAccessUnit* AccessUnit = FAccessUnit::Create(Parameters.MemoryProvider);
628   Если (AccessUnit)
630     Объявляет — const int64 TimestampSequenceIndex = Request->TimestampSequenceIndex;
631     Записывает в AccessUnit->ESType значение DepStr->StreamType
632     Вызывает AccessUnit->PTS.SetFromND(PTS.GetNumerator(), PTS.GetDenominator(), TimestampSequenceIndex)
633     Вызывает AccessUnit->DTS.SetFromND(DTS.GetNumerator(), DTS.GetDenominator(), TimestampSequenceIndex)
634     Вызывает AccessUnit->Duration.SetFromND(Duration.GetNumerator(), Duration.GetDenominator())
636     Записывает в AccessUnit->SequenceIndex значение TimestampSequenceIndex
637     Записывает в AccessUnit->EarliestPTS значение DepStr->EarliestPTS
638     Вызывает AccessUnit->EarliestPTS.SetSequenceIndex(TimestampSequenceIndex)
639     Записывает в AccessUnit->LatestPTS значение DepStr->LastPTS
640     Вызывает AccessUnit->LatestPTS.SetSequenceIndex(TimestampSequenceIndex)
642     Записывает в AccessUnit->AUSize значение (uint32) SampleSize
643     Записывает в AccessUnit->AUCodecData значение TrackVars.CSD
644     Записывает в AccessUnit->BufferSourceInfo значение TrackVars.BufferInfo
646     Записывает в AccessUnit->bIsFirstInSequence значение TrackVars.bIsFirstInSequence
647     Записывает в TrackVars.bIsFirstInSequence значение false
648     Записывает в AccessUnit->bIsSyncSample значение bIsSyncSample
649     Записывает в AccessUnit->bIsDummyData значение false
650     Записывает в AccessUnit->AUData значение AccessUnit->AllocatePayloadBuffer(AccessUnit->AUSize)
652     Объявляет — FScopeLock lock(ReceiveBuffer->GetLock());
653     Вызывает FMemory::Memcpy(AccessUnit->AUData, reinterpret_cast<const uint8*>(ReceiveBuffer->GetLinearReadData()) + SampleRelativeOffset, SampleSize)
656     Если (TrackVars.bIsEncrypted)
658       Если (TrackVars.Decrypter)
661         Цикл с условием — while(!ShouldStop() && (TrackVars.Decrypter->GetState() == ElectraCDM::ECDMState::WaitingForKey || TrackVars.Decrypter->GetState() == ElectraCDM::ECDMState::Idle))
663           Вызывает FMediaRunnable::SleepMilliseconds(100)
666         Объявляет — const MP4Boxes::FMP4BoxSENC::FEntry& enc = TrackIt->GetEncryptionInfo();
667         Вызывает TrackVars.SampleEncryptionInfo.SubSamples.Empty()
668         Записывает в TrackVars.SampleEncryptionInfo.IV значение enc.IV
669         Перебор — for(auto &sub : enc.SubSamples)
671           Вызывает TrackVars.SampleEncryptionInfo.SubSamples.Add({.NumClearBytes = sub.NumClearBytes, .NumEncryptedBytes = sub.NumEncryptedBytes})
674         Объявляет — ElectraCDM::ECDMError DecryptResult = ElectraCDM::ECDMError::Failure;
675         Если (TrackVars.Decrypter->GetState() == ElectraCDM::ECDMState::Ready)
677           Записывает в DecryptResult значение TrackVars.Decrypter->DecryptInPlace((uint8*) AccessUnit->AUData, (int32) AccessUnit->AUSize, TrackVars.SampleEncryptionInfo)
679         Если (DecryptResult != ElectraCDM::ECDMError::Success)
681           Вызывает FAccessUnit::Release(AccessUnit)
682           Записывает в AccessUnit значение nullptr
683           Записывает в ds.FailureReason значение FString::Printf(TEXT("Failed to decrypt segment with error %d (%s)"), (int32)DecryptResult, *TrackVars.Decrypter->GetLastErrorMessage())
684           Записывает в bHasErrored значение true
685           Записывает в bDone значение true
686           Выходит из ближайшего цикла или switch — break;
689       Иначе
691         Вызывает FAccessUnit::Release(AccessUnit)
692         Записывает в AccessUnit значение nullptr
693         Записывает в ds.FailureReason значение FString::Printf(TEXT("No valid decrypter to decrypt track"))
694         Записывает в bHasErrored значение true
695         Записывает в bDone значение true
696         Выходит из ближайшего цикла или switch — break;
699     Если (AccessUnit->DTS >= AccessUnit->LatestPTS && AccessUnit->PTS >= AccessUnit->LatestPTS)
701       Записывает в AccessUnit->bIsLastInPeriod значение true
702       Записывает в TrackVars.bEndOfTrack значение true
704     Обновляет TrackVars.DurationSuccessfullyRead операцией += с AccessUnit->Duration
705     Вызывает TrackVars.AccessUnits.Emplace(AccessUnit)
706     Записывает в AccessUnit значение nullptr
708   Вызывает DeliverAccessUnits(false)
711   Объявляет — const bool bEOT = !TrackIt->Next();
712   Если (bEOT)
714     Записывает в NextTrackIndex значение -1
715     Записывает в TrackVars.bEndOfTrack значение true
717     Вызывает DepStr->Track.TrackIterator.Reset()
719   Иначе
719     Если (--DepStr->Track.TrackChunkSampleInfo.NumSamples == 0)
721       Вызывает TrackIt->GetCurrentChunkRemainingSampleInfo(DepStr->Track.TrackChunkSampleInfo)
722       Записывает в NextTrackIndex значение -1
726 Вызывает ProgressListener.Reset()
727 Вызывает PlayerSessionServices->GetHTTPManager()->RemoveRequest(HTTP, false)
728 Записывает в Request->ConnectionInfo значение HTTP->ConnectionInfo
729 Вызывает HTTP.Reset()
730 Вызывает ReceiveBuffer.Reset()
733 Вызывает DeliverAccessUnits(true)
735 Вызывает DiscardAllPendingAccessUnits()
737 Объявляет — bool bAllAtLastSample = true;
738 Перебор — for(auto &tvit : TrackMap)
740   Операция — FTrackVars& tv(tvit.Value)
741   Если (!tv.bEndOfTrack)
743     Записывает в bAllAtLastSample значение false
746 Обновляет Request->bIsLastSegment операцией |= с bAllAtLastSample
749 Записывает в ds.HTTPStatusCode значение Request->ConnectionInfo.StatusInfo.HTTPStatus
750 Записывает в ds.TimeToFirstByte значение Request->ConnectionInfo.TimeUntilFirstByte
751 Записывает в ds.TimeToDownload значение (Request->ConnectionInfo.RequestEndTime - Request->ConnectionInfo.RequestStartTime).GetAsSeconds()
752 Записывает в ds.ByteSize значение Request->ConnectionInfo.ContentLength
753 Записывает в ds.NumBytesDownloaded значение Request->ConnectionInfo.BytesReadSoFar
754 Если (ds.FailureReason.IsEmpty())
756   Записывает в ds.FailureReason значение Request->ConnectionInfo.StatusInfo.ErrorDetail.GetMessage()
758 Записывает в ds.bWasSuccessful значение !bHasErrored
759 Записывает в ds.URL.URL значение Request->ConnectionInfo.EffectiveURL
760 Если (Request->ReportingIndexInMux >= 0)
762   Объявляет — const FTrackVars& tv(TrackMap[Request->DependentStreams[Request->ReportingIndexInMux]->Track.TrackInfo->TrackID]);
763   Записывает в ds.DurationDownloaded значение tv.DurationSuccessfullyRead.GetAsSeconds()
764   Записывает в ds.DurationDelivered значение tv.DurationSuccessfullyDelivered.GetAsSeconds()
766 Записывает в ds.bIsCachedResponse значение Request->ConnectionInfo.bIsCachedResponse
769 Вызывает CurrentRequest.Reset()
770 Если (!bSilentCancellation)
772   Вызывает PlayerSessionServices->GetStreamSelector()->ReportDownloadEnd(ds)
773   Вызывает Parameters.EventListener->OnFragmentClose(Request)
```

<a id="sym-446926"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::HandleMuxedRequest::__anon5faa37650102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 483 · function

```
int32 Electra::FStreamReaderISOBMFF::FStreamHandler::HandleMuxedRequest::__anon5faa37650102()
```

Лямбда AST · строки 483–495

```
482 Захват лямбды — [&]
484 Объявляет — int64 NextIteratorFileDataOffset = TNumericLimits<int64>::Max();
485 Объявляет — int32 ItIdx = -1;
486 Цикл — for(int32 i=0; i<Request->DependentStreams.Num(); ++i)
488   Если (Request->DependentStreams[i]->Track.TrackIterator && Request->DependentStreams[i]->Track.TrackIterator->GetSampleFileOffset() < NextIteratorFileDataOffset)
490     Записывает в NextIteratorFileDataOffset значение Request->DependentStreams[i]->Track.TrackIterator->GetSampleFileOffset()
491     Записывает в ItIdx значение i
494 Возвращает ItIdx
```

<a id="sym-446927"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::HandleMuxedRequest::__anon5faa37650202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 498 · function

```
bool Electra::FStreamReaderISOBMFF::FStreamHandler::HandleMuxedRequest::__anon5faa37650202()
```

Лямбда AST · строки 498–500

```
497 Захват лямбды — [&]
499 Возвращает HasErrored() || HasBeenAborted() || bTerminate
```

<a id="sym-446928"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::HandleMuxedRequest::__anon5faa37650302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 504 · function

```
void Electra::FStreamReaderISOBMFF::FStreamHandler::HandleMuxedRequest::__anon5faa37650302()
```

Лямбда AST · строки 504–515

```
503 Захват лямбды — [&]
505 Перебор — for(auto &tvit : TrackMap)
507   Операция — FTrackVars& tv(tvit.Value)
508   Цикл с условием — while(!tv.AccessUnits.IsEmpty())
510     Объявляет — FAccessUnit* AU = tv.AccessUnits.Pop();
511     Вызывает FAccessUnit::Release(AU)
512     Записывает в AU значение nullptr
```

<a id="sym-446929"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::HandleMuxedRequest::__anon5faa37650402

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 518 · function

```
void Electra::FStreamReaderISOBMFF::FStreamHandler::HandleMuxedRequest::__anon5faa37650402(bool bUntilDone)
```

Лямбда AST · строки 518–569

```
517 Захват лямбды — [&]
519 Цикл с условием — while(!HasBeenAborted() && !bTerminate)
521   Объявляет — int32 NumBlocked = 0;
522   Объявляет — int32 NumWithAUs = 0;
523   Перебор — for(auto &tvit : TrackMap)
525     Операция — FTrackVars& tv(tvit.Value)
526     Если (tv.AccessUnits.Num())
528       Если (!tv.bDeliveredLastAccessUnit)
530         Операция — ++NumWithAUs
531         Объявляет — FAccessUnit* AU = tv.AccessUnits[0];
532         Если (Parameters.EventListener->OnFragmentAccessUnitReceived(AU))
534           Обновляет tv.DurationSuccessfullyDelivered операцией += с AU->Duration
535           Обновляет tv.bDeliveredLastAccessUnit операцией |= с AU->bIsLastInPeriod
536           Вызывает tv.AccessUnits.RemoveAt(0)
537           Записывает в AU значение nullptr
539         Иначе
541           Операция — ++NumBlocked
544       Иначе
546         Цикл с условием — while(!tv.AccessUnits.IsEmpty())
548           Объявляет — FAccessUnit* AU = tv.AccessUnits.Pop();
549           Вызывает FAccessUnit::Release(AU)
550           Записывает в AU значение nullptr
554     Иначе
554       Если (!tv.bNotifiedOfTrackEnd && !Request->DependentStreams[tv.DependendStreamIdx]->Track.TrackIterator)
556         Записывает в tv.bNotifiedOfTrackEnd значение true
557         Вызывает Parameters.EventListener->OnFragmentReachedEOS(tv.StreamType, tv.BufferInfo)
560   Если (!bUntilDone || NumWithAUs == 0)
562     Выходит из ближайшего цикла или switch — break;
564   Если (NumBlocked == NumWithAUs)
566     Вызывает FMediaRunnable::SleepMicroseconds(1000 * 10)
```

<a id="sym-446930"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::HandleChunkOrFragmentRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 777 · function

```
void Electra::FStreamReaderISOBMFF::FStreamHandler::HandleChunkOrFragmentRequest()
```

Границы Ctags с фрагментами · строки 777–1071

```
779 Объявляет — TSharedPtrTS<FStreamSegmentRequestISOBMFF> Request = CurrentRequest;
781 Объявляет — Metrics::FSegmentDownloadStats& ds = Request->DownloadStats;
782 Записывает в ds.StatsID значение ++UniqueDownloadID
783 Записывает в ds.MediaAssetID значение Request->AssetID
784 Записывает в ds.AdaptationSetID значение Request->AdaptationSetID
785 Записывает в ds.RepresentationID значение Request->RepresentationID
786 Записывает в ds.Bitrate значение Request->Bitrate
787 Вызывает ds.FailureReason.Empty()
788 Записывает в ds.bWasSuccessful значение true
789 Записывает в ds.bWasAborted значение false
790 Записывает в ds.bDidTimeout значение false
791 Записывает в ds.HTTPStatusCode значение 0
792 Записывает в ds.StreamType значение Request->GetType()
793 Записывает в ds.SegmentType значение Metrics::ESegmentType::Media
794 Записывает в ds.PresentationTime значение Request->EarliestPTS.GetAsSeconds()
795 Записывает в ds.Duration значение Request->SegmentDuration.GetAsSeconds()
796 Записывает в ds.DurationDownloaded значение 0.0
797 Записывает в ds.DurationDelivered значение 0.0
798 Записывает в ds.TimeToFirstByte значение 0.0
799 Записывает в ds.TimeToDownload значение 0.0
800 Записывает в ds.ByteSize значение -1
801 Записывает в ds.NumBytesDownloaded значение 0
802 Записывает в ds.bInsertedFillerData значение false
803 Записывает в ds.URL.URL значение Request->MediaURL
804 Записывает в ds.bIsMissingSegment значение false
805 Записывает в ds.bParseFailure значение false
806 Записывает в ds.RetryNumber значение Request->NumOverallRetries
808 Вызывает Parameters.EventListener->OnFragmentOpen(Request)
810 Объявляет — TSharedPtrTS<IElectraHttpManager::FProgressListener> ProgressListener = MakeSharedTS<IElectraHttpManager::FProgressListener>();
811 Записывает в ProgressListener->CompletionDelegate значение IElectraHttpManager::FProgressListener::FCompletionDelegate::CreateRaw(this, &FStreamReaderISOBMFF::FStreamHandler::HTTPCompletionCallback)
812 Записывает в ProgressListener->ProgressDelegate значение IElectraHttpManager::FProgressListener::FProgressDelegate::CreateRaw(this, &FStreamReaderISOBMFF::FStreamHandler::HTTPProgressCallback)
814 Объявляет — const int64 StartOffset = Request->Track.TrackIterator->GetSampleFileOffset();
815 Объявляет — const int64 EndOffset = StartOffset + Request->Track.TrackChunkSampleInfo.SizeInBytes;
817 Вызывает ReceiveBuffer.Reset()
818 Записывает в ReceiveBuffer значение MakeSharedTS<FWaitableBuffer>()
819 Объявляет — TSharedPtrTS<IElectraHttpManager::FRequest> HTTP(new IElectraHttpManager::FRequest);
820 Записывает в HTTP->Parameters.URL значение Request->MediaURL
821 Записывает в HTTP->Parameters.Range.Start значение StartOffset
822 Записывает в HTTP->Parameters.Range.EndIncluding значение EndOffset - 1
823 Вызывает HTTP->Parameters.AcceptEncoding.Set(TEXT("identity"))
824 Записывает в HTTP->Parameters.ConnectTimeout значение PlayerSessionServices->GetOptionValue(ISOBMFF::OptionKeyISOBMFFLoadConnectTimeout).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(1000 * 8))
825 Записывает в HTTP->Parameters.NoDataTimeout значение PlayerSessionServices->GetOptionValue(ISOBMFF::OptionKeyISOBMFFLoadNoDataTimeout).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(1000 * 6))
826 Записывает в HTTP->ReceiveBuffer значение ReceiveBuffer
827 Записывает в HTTP->ProgressListener значение ProgressListener
828 Записывает в HTTP->ResponseCache значение PlayerSessionServices->GetHTTPResponseCache()
829 Вызывает PlayerSessionServices->GetHTTPManager()->AddRequest(HTTP, false)
831 Объявляет — bool bDone = false;
834 Объявляет — TSharedPtrTS<FAccessUnit::CodecData> CSD(new FAccessUnit::CodecData);
835 Записывает в CSD->CodecSpecificData значение Request->Track.TrackInfo->CodecFormat.CSD
836 Записывает в CSD->RawCSD значение Request->Track.TrackInfo->CodecFormat.DCR
837 Записывает в CSD->ParsedInfo значение FStreamCodecInformation(Request->Track.TrackInfo->CodecFormat)
838 Объявляет — TSharedPtr<FBufferSourceInfo, ESPMode::ThreadSafe> BufferSource = MakeShared<FBufferSourceInfo, ESPMode::ThreadSafe>();
839 Записывает в BufferSource->PlaybackSequenceID значение Request->GetPlaybackSequenceID()
840 Записывает в BufferSource->PeriodID значение Request->AssetID
841 Записывает в BufferSource->PeriodAdaptationSetID значение Request->AssetID + TEXT(".") + Request->AdaptationSetID
842 Записывает в BufferSource->LanguageTag значение Request->LanguageTag
843 Записывает в BufferSource->HardIndex значение Request->AdaptationSetTrackIndex
844 Записывает в BufferSource->Codec значение CSD->ParsedInfo.GetCodecName()
845 Записывает в BufferSource->Kind значение Request->KindOfTrack
847 Операция — struct FDecryptVars { ElectraCDM::FMediaCDMSampleInfo SampleEncryptionInfo; FDRMTypeFormat DrmFormat; TSharedPtr<ElectraCDM::IMediaCDMDecrypter, ESPMode::ThreadSafe> Decrypter; bool bIsEncrypted { false }; }
854 Объявляет — FDecryptVars DecryptVars;
855 Если (Request->Track.TrackInfo->DrmFormat.IsEncrypted())
857   Записывает в DecryptVars.bIsEncrypted значение true
858   Записывает в DecryptVars.DrmFormat значение Request->Track.TrackInfo->DrmFormat
859   Если (DecryptVars.DrmFormat.EncryptionInfo.IsType<FDRMTypeFormat::FISOEncryptionInfo>())
861     Объявляет — const FDRMTypeFormat::FISOEncryptionInfo& encInf(DecryptVars.DrmFormat.EncryptionInfo.Get<FDRMTypeFormat::FISOEncryptionInfo>());
862     Записывает в DecryptVars.SampleEncryptionInfo.DefaultKID значение encInf.DefaultKID
863     Записывает в DecryptVars.SampleEncryptionInfo.IV значение encInf.DefaultIV
864     Записывает в DecryptVars.SampleEncryptionInfo.Scheme4CC значение encInf.Scheme
865     Если (encInf.BlockPattern.IsSet())
867       Записывает в DecryptVars.SampleEncryptionInfo.Pattern.PatternType значение 1
868       Записывает в DecryptVars.SampleEncryptionInfo.Pattern.CryptByteBlock значение encInf.BlockPattern.GetValue().CryptByteBlock
869       Записывает в DecryptVars.SampleEncryptionInfo.Pattern.SkipByteBlock значение encInf.BlockPattern.GetValue().SkipByteBlock
871     Если (Request->DrmClient)
873       Вызывает Request->DrmClient->CreateDecrypter(DecryptVars.Decrypter, FString())
878 Объявляет — auto ShouldStop = [&]() -> bool { return HasErrored() || HasBeenAborted() || bTerminate; };
883 Объявляет — uint32 PlaybackSequenceID = Request->GetPlaybackSequenceID();
884 Объявляет — auto TrackIt = Request->Track.TrackIterator;
885 Объявляет — int64 SizeNeededInBuffer = 0;
886 Объявляет — FTimeValue DurationSuccessfullyRead(FTimeValue::GetZero());
887 Объявляет — FTimeValue DurationSuccessfullyDelivered(FTimeValue::GetZero());
888 Объявляет — bool bIsFirstInSequence = true;
889 Объявляет — bool bSentLastAccessUnit = false;
890 Цикл с условием — while(!bDone && !ShouldStop())
893   Объявляет — int64 SampleSize = TrackIt->GetSampleSize();
894   Записывает в SizeNeededInBuffer значение TrackIt->GetSampleFileOffset() + SampleSize - StartOffset
896   Цикл с условием — while(!ShouldStop())
899     Если (ReceiveBuffer->WaitUntilSizeAvailable(SizeNeededInBuffer, 1000 * 100))
901       Выходит из ближайшего цикла или switch — break;
905   Если (ShouldStop())
907     Выходит из ближайшего цикла или switch — break;
910   Если (ReceiveBuffer->GetLinearReadSize() < SizeNeededInBuffer)
912     Записывает в bDone значение true
913     Выходит из ближайшего цикла или switch — break;
918   Объявляет — uint32 SampleNumber = TrackIt->GetSampleNumber();
919   Объявляет — MP4Utilities::FFractionalTime DTS = TrackIt->GetEffectiveDTS();
920   Объявляет — MP4Utilities::FFractionalTime PTS = TrackIt->GetEffectivePTS();
921   Объявляет — MP4Utilities::FFractionalTime Duration = TrackIt->GetDuration();
922   Объявляет — bool bIsSyncSample = TrackIt->IsSyncOrRAPSample();
925   Объявляет — FAccessUnit* AccessUnit = FAccessUnit::Create(Parameters.MemoryProvider);
926   Если (AccessUnit)
928     Записывает в AccessUnit->ESType значение Request->StreamType
929     Вызывает AccessUnit->PTS.SetFromND(PTS.GetNumerator(), PTS.GetDenominator(), Request->TimestampSequenceIndex)
930     Вызывает AccessUnit->DTS.SetFromND(DTS.GetNumerator(), DTS.GetDenominator(), Request->TimestampSequenceIndex)
931     Вызывает AccessUnit->Duration.SetFromND(Duration.GetNumerator(), Duration.GetDenominator())
933     Записывает в AccessUnit->SequenceIndex значение Request->TimestampSequenceIndex
934     Записывает в AccessUnit->EarliestPTS значение Request->EarliestPTS
935     Вызывает AccessUnit->EarliestPTS.SetSequenceIndex(Request->TimestampSequenceIndex)
936     Записывает в AccessUnit->LatestPTS значение Request->LastPTS
937     Вызывает AccessUnit->LatestPTS.SetSequenceIndex(Request->TimestampSequenceIndex)
939     Записывает в AccessUnit->AUSize значение (uint32) SampleSize
940     Записывает в AccessUnit->AUCodecData значение CSD
941     Записывает в AccessUnit->BufferSourceInfo значение BufferSource
943     Записывает в AccessUnit->bIsFirstInSequence значение bIsFirstInSequence
944     Записывает в bIsFirstInSequence значение false
945     Записывает в AccessUnit->bIsSyncSample значение bIsSyncSample
946     Записывает в AccessUnit->bIsDummyData значение false
947     Записывает в AccessUnit->AUData значение AccessUnit->AllocatePayloadBuffer(AccessUnit->AUSize)
949     Объявляет — const int64 SampleBufferOffset = TrackIt->GetSampleFileOffset() - StartOffset;
950     Объявляет — FScopeLock lock(ReceiveBuffer->GetLock());
951     Вызывает FMemory::Memcpy(AccessUnit->AUData, reinterpret_cast<const uint8*>(ReceiveBuffer->GetLinearReadData()) + SampleBufferOffset, SampleSize)
955     Если (DecryptVars.bIsEncrypted)
957       Если (DecryptVars.Decrypter)
960         Цикл с условием — while(!ShouldStop() && (DecryptVars.Decrypter->GetState() == ElectraCDM::ECDMState::WaitingForKey || DecryptVars.Decrypter->GetState() == ElectraCDM::ECDMState::Idle))
962           Вызывает FMediaRunnable::SleepMilliseconds(100)
965         Объявляет — const MP4Boxes::FMP4BoxSENC::FEntry& enc = TrackIt->GetEncryptionInfo();
966         Вызывает DecryptVars.SampleEncryptionInfo.SubSamples.Empty()
967         Записывает в DecryptVars.SampleEncryptionInfo.IV значение enc.IV
968         Перебор — for(auto &sub : enc.SubSamples)
970           Вызывает DecryptVars.SampleEncryptionInfo.SubSamples.Add({.NumClearBytes = sub.NumClearBytes, .NumEncryptedBytes = sub.NumEncryptedBytes})
973         Объявляет — ElectraCDM::ECDMError DecryptResult = ElectraCDM::ECDMError::Failure;
974         Если (DecryptVars.Decrypter->GetState() == ElectraCDM::ECDMState::Ready)
976           Записывает в DecryptResult значение DecryptVars.Decrypter->DecryptInPlace((uint8*) AccessUnit->AUData, (int32) AccessUnit->AUSize, DecryptVars.SampleEncryptionInfo)
978         Если (DecryptResult != ElectraCDM::ECDMError::Success)
980           Вызывает FAccessUnit::Release(AccessUnit)
981           Записывает в AccessUnit значение nullptr
982           Записывает в ds.FailureReason значение FString::Printf(TEXT("Failed to decrypt segment with error %d (%s)"), (int32)DecryptResult, *DecryptVars.Decrypter->GetLastErrorMessage())
983           Записывает в bHasErrored значение true
984           Записывает в bDone значение true
985           Выходит из ближайшего цикла или switch — break;
988       Иначе
990         Вызывает FAccessUnit::Release(AccessUnit)
991         Записывает в AccessUnit значение nullptr
992         Записывает в ds.FailureReason значение FString::Printf(TEXT("No valid decrypter to decrypt track"))
993         Записывает в bHasErrored значение true
994         Записывает в bDone значение true
995         Выходит из ближайшего цикла или switch — break;
1000     Если (AccessUnit->DTS >= AccessUnit->LatestPTS && AccessUnit->PTS >= AccessUnit->LatestPTS)
1004       Записывает в AccessUnit->bIsLastInPeriod значение true
1005       Записывает в Request->bIsLastSegment значение true
1008     Обновляет DurationSuccessfullyRead операцией += с AccessUnit->Duration
1009     Объявляет — bool bSentOff = bSentLastAccessUnit;
1010     Цикл с условием — while(!bSentOff && !HasBeenAborted() && !bTerminate)
1012       Если (Parameters.EventListener->OnFragmentAccessUnitReceived(AccessUnit))
1014         Обновляет DurationSuccessfullyDelivered операцией += с AccessUnit->Duration
1015         Обновляет bSentLastAccessUnit операцией |= с AccessUnit->bIsLastInPeriod
1016         Записывает в bSentOff значение true
1017         Записывает в AccessUnit значение nullptr
1019       Иначе
1021         Вызывает FMediaRunnable::SleepMicroseconds(1000 * 10)
1026     Вызывает FAccessUnit::Release(AccessUnit)
1027     Записывает в AccessUnit значение nullptr
1031   Если (!HasErrored() && !HasBeenAborted() && !bTerminate)
1033     Объявляет — bool bReachedLastSample = !TrackIt->Next();
1034     Если (bReachedLastSample)
1036       Записывает в bDone значение true
1042 Вызывает ProgressListener.Reset()
1043 Вызывает PlayerSessionServices->GetHTTPManager()->RemoveRequest(HTTP, false)
1044 Записывает в Request->ConnectionInfo значение HTTP->ConnectionInfo
1045 Вызывает HTTP.Reset()
1046 Вызывает ReceiveBuffer.Reset()
1049 Записывает в ds.HTTPStatusCode значение Request->ConnectionInfo.StatusInfo.HTTPStatus
1050 Записывает в ds.TimeToFirstByte значение Request->ConnectionInfo.TimeUntilFirstByte
1051 Записывает в ds.TimeToDownload значение (Request->ConnectionInfo.RequestEndTime - Request->ConnectionInfo.RequestStartTime).GetAsSeconds()
1052 Записывает в ds.ByteSize значение Request->ConnectionInfo.ContentLength
1053 Записывает в ds.NumBytesDownloaded значение Request->ConnectionInfo.BytesReadSoFar
1054 Если (ds.FailureReason.IsEmpty())
1056   Записывает в ds.FailureReason значение Request->ConnectionInfo.StatusInfo.ErrorDetail.GetMessage()
1058 Записывает в ds.bWasSuccessful значение !bHasErrored
1059 Записывает в ds.URL.URL значение Request->ConnectionInfo.EffectiveURL
1060 Записывает в ds.DurationDownloaded значение DurationSuccessfullyRead.GetAsSeconds()
1061 Записывает в ds.DurationDelivered значение DurationSuccessfullyDelivered.GetAsSeconds()
1062 Записывает в ds.bIsCachedResponse значение Request->ConnectionInfo.bIsCachedResponse
1065 Вызывает CurrentRequest.Reset()
1066 Если (!bSilentCancellation)
1068   Вызывает PlayerSessionServices->GetStreamSelector()->ReportDownloadEnd(ds)
1069   Вызывает Parameters.EventListener->OnFragmentClose(Request)
```

<a id="sym-446931"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::HandleChunkOrFragmentRequest::__anon5faa37650502

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.cpp, строка 879 · function

```
bool Electra::FStreamReaderISOBMFF::FStreamHandler::HandleChunkOrFragmentRequest::__anon5faa37650502()
```

Лямбда AST · строки 879–881

```
878 Захват лямбды — [&]
880 Возвращает HasErrored() || HasBeenAborted() || bTerminate
```

<a id="sym-446932"></a>

## Electra::FStreamSegmentRequestISOBMFF::FStreamSegmentRequestISOBMFF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 29 · prototype

```
Electra::FStreamSegmentRequestISOBMFF::FStreamSegmentRequestISOBMFF()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446933"></a>

## Electra::FStreamSegmentRequestISOBMFF::~FStreamSegmentRequestISOBMFF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 30 · prototype

```
Electra::FStreamSegmentRequestISOBMFF::~FStreamSegmentRequestISOBMFF()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446934"></a>

## Electra::FStreamSegmentRequestISOBMFF::SetPlaybackSequenceID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 32 · function

```
void Electra::FStreamSegmentRequestISOBMFF::SetPlaybackSequenceID(uint32 InPlaybackSequenceID)
```

Выполняет присваивание PlaybackSequenceID из InPlaybackSequenceID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–33

```
33 Записывает в PlaybackSequenceID значение InPlaybackSequenceID
```

<a id="sym-446935"></a>

## Electra::FStreamSegmentRequestISOBMFF::GetPlaybackSequenceID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 34 · function

```
uint32 Electra::FStreamSegmentRequestISOBMFF::GetPlaybackSequenceID() const
```

AST · строки 34–35

```
35 Возвращает PlaybackSequenceID
```

<a id="sym-446936"></a>

## Electra::FStreamSegmentRequestISOBMFF::SetExecutionDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 36 · function

```
void Electra::FStreamSegmentRequestISOBMFF::SetExecutionDelay(const FTimeValue & UTCNow,const FTimeValue & ExecutionDelay)
```

AST · строки 36–37

```
37 Пустое тело функции.
```

<a id="sym-446937"></a>

## Electra::FStreamSegmentRequestISOBMFF::GetExecuteAtUTCTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 38 · function

```
FTimeValue Electra::FStreamSegmentRequestISOBMFF::GetExecuteAtUTCTime() const
```

Возвращает результат FTimeValue::GetInvalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–39

```
39 Возвращает FTimeValue::GetInvalid()
```

<a id="sym-446938"></a>

## Electra::FStreamSegmentRequestISOBMFF::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 40 · function

```
EStreamType Electra::FStreamSegmentRequestISOBMFF::GetType() const
```

AST · строки 40–41

```
41 Возвращает StreamType
```

<a id="sym-446939"></a>

## Electra::FStreamSegmentRequestISOBMFF::GetDependentStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 43 · prototype

```
void Electra::FStreamSegmentRequestISOBMFF::GetDependentStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutDependentStreams) const
```

[Разбор связанной реализации](symbols-0447.md#sym-446905)

<a id="sym-446940"></a>

## Electra::FStreamSegmentRequestISOBMFF::GetRequestedStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 44 · prototype

```
void Electra::FStreamSegmentRequestISOBMFF::GetRequestedStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutRequestedStreams)
```

[Разбор связанной реализации](symbols-0447.md#sym-446906)

<a id="sym-446941"></a>

## Electra::FStreamSegmentRequestISOBMFF::GetEndedStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 45 · prototype

```
void Electra::FStreamSegmentRequestISOBMFF::GetEndedStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutAlreadyEndedStreams)
```

[Разбор связанной реализации](symbols-0447.md#sym-446907)

<a id="sym-446942"></a>

## Electra::FStreamSegmentRequestISOBMFF::GetFirstPTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 47 · function

```
FTimeValue Electra::FStreamSegmentRequestISOBMFF::GetFirstPTS() const
```

AST · строки 47–52

```
49 Объявляет — FTimeValue First(EarliestPTS);
50 Вызывает First.SetSequenceIndex(TimestampSequenceIndex)
51 Возвращает First
```

<a id="sym-446943"></a>

## Electra::FStreamSegmentRequestISOBMFF::GetTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 53 · prototype

```
FTimeRange Electra::FStreamSegmentRequestISOBMFF::GetTimeRange() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446908)

<a id="sym-446944"></a>

## Electra::FStreamSegmentRequestISOBMFF::GetQualityIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 55 · function

```
int32 Electra::FStreamSegmentRequestISOBMFF::GetQualityIndex() const
```

AST · строки 55–56

```
56 Возвращает 0
```

<a id="sym-446945"></a>

## Electra::FStreamSegmentRequestISOBMFF::GetBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 57 · function

```
int32 Electra::FStreamSegmentRequestISOBMFF::GetBitrate() const
```

AST · строки 57–58

```
58 Возвращает Bitrate
```

<a id="sym-446946"></a>

## Electra::FStreamSegmentRequestISOBMFF::GetDownloadStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 60 · function

```
void Electra::FStreamSegmentRequestISOBMFF::GetDownloadStats(Metrics::FSegmentDownloadStats & OutStats) const
```

Выполняет присваивание OutStats из DownloadStats. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–61

```
61 Записывает в OutStats значение DownloadStats
```

<a id="sym-446947"></a>

## Electra::FStreamSegmentRequestISOBMFF::GetStartupDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 62 · function

```
bool Electra::FStreamSegmentRequestISOBMFF::GetStartupDelay(FTimeValue & OutStartTime,FTimeValue & OutTimeIntoSegment,FTimeValue & OutSegmentDuration) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–63

```
63 Возвращает false
```

<a id="sym-446948"></a>

## Electra::FStreamReaderISOBMFF::FStreamReaderISOBMFF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 121 · prototype

```
Electra::FStreamReaderISOBMFF::FStreamReaderISOBMFF()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446949"></a>

## Electra::FStreamReaderISOBMFF::~FStreamReaderISOBMFF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 122 · prototype

```
Electra::FStreamReaderISOBMFF::~FStreamReaderISOBMFF()
```

[Разбор связанной реализации](symbols-0447.md#sym-446909)

<a id="sym-446950"></a>

## Electra::FStreamReaderISOBMFF::SetLoaderType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 123 · prototype

```
void Electra::FStreamReaderISOBMFF::SetLoaderType(FStreamSegmentRequestISOBMFF::ELoaderType InLoaderType)
```

[Разбор связанной реализации](symbols-0447.md#sym-446910)

<a id="sym-446951"></a>

## Electra::FStreamReaderISOBMFF::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 124 · prototype

```
UEMediaError Electra::FStreamReaderISOBMFF::Create(IPlayerSessionServices * PlayerSessionService,const CreateParam & createParam)
```

[Разбор связанной реализации](symbols-0447.md#sym-446912)

<a id="sym-446952"></a>

## Electra::FStreamReaderISOBMFF::LoadsMultiplexedTracksSequentially

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 125 · prototype

```
bool Electra::FStreamReaderISOBMFF::LoadsMultiplexedTracksSequentially()
```

[Разбор связанной реализации](symbols-0447.md#sym-446911)

<a id="sym-446953"></a>

## Electra::FStreamReaderISOBMFF::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 126 · prototype

```
void Electra::FStreamReaderISOBMFF::Close()
```

[Разбор связанной реализации](symbols-0447.md#sym-446913)

<a id="sym-446954"></a>

## Electra::FStreamReaderISOBMFF::AddRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 127 · prototype

```
EAddResult Electra::FStreamReaderISOBMFF::AddRequest(uint32 CurrentPlaybackSequenceID,TSharedPtrTS<IStreamSegment> Request)
```

[Разбор связанной реализации](symbols-0447.md#sym-446915)

<a id="sym-446955"></a>

## Electra::FStreamReaderISOBMFF::CancelRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 128 · prototype

```
void Electra::FStreamReaderISOBMFF::CancelRequest(EStreamType StreamType,bool bSilent)
```

[Разбор связанной реализации](symbols-0447.md#sym-446916)

<a id="sym-446956"></a>

## Electra::FStreamReaderISOBMFF::CancelRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 129 · prototype

```
void Electra::FStreamReaderISOBMFF::CancelRequests()
```

[Разбор связанной реализации](symbols-0447.md#sym-446917)

<a id="sym-446957"></a>

## Electra::FStreamReaderISOBMFF::ELECTRA_IMPL_DEFAULT_ERROR_METHODS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 132 · prototype

```
Electra::FStreamReaderISOBMFF::ELECTRA_IMPL_DEFAULT_ERROR_METHODS(ISOBMFFStreamReader)
```

[Одноимённые определения макроса](macros.md#macro-502)

<a id="sym-446958"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::FStreamHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 136 · prototype

```
Electra::FStreamReaderISOBMFF::FStreamHandler::FStreamHandler()
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446959"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::~FStreamHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 137 · prototype

```
Electra::FStreamReaderISOBMFF::FStreamHandler::~FStreamHandler()
```

Явное объявление · строки 137–137

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-446960"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::Cancel

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 138 · prototype

```
void Electra::FStreamReaderISOBMFF::FStreamHandler::Cancel(bool bSilent)
```

[Разбор связанной реализации](symbols-0447.md#sym-446918)

<a id="sym-446961"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::SignalWork

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 139 · prototype

```
void Electra::FStreamReaderISOBMFF::FStreamHandler::SignalWork()
```

[Разбор связанной реализации](symbols-0447.md#sym-446919)

<a id="sym-446962"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::WorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 140 · prototype

```
void Electra::FStreamReaderISOBMFF::FStreamHandler::WorkerThread()
```

[Разбор связанной реализации](symbols-0447.md#sym-446924)

<a id="sym-446963"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::SetError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 141 · prototype

```
void Electra::FStreamReaderISOBMFF::FStreamHandler::SetError(const FString & InMessage,uint16 InCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-446964"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::HasErrored

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 142 · prototype

```
bool Electra::FStreamReaderISOBMFF::FStreamHandler::HasErrored() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446921)

<a id="sym-446965"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 143 · prototype

```
void Electra::FStreamReaderISOBMFF::FStreamHandler::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

[Разбор связанной реализации](symbols-0447.md#sym-446914)

<a id="sym-446966"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::HTTPProgressCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 144 · prototype

```
int32 Electra::FStreamReaderISOBMFF::FStreamHandler::HTTPProgressCallback(const IElectraHttpManager::FRequest * Request)
```

[Разбор связанной реализации](symbols-0447.md#sym-446922)

<a id="sym-446967"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::HTTPCompletionCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 145 · prototype

```
void Electra::FStreamReaderISOBMFF::FStreamHandler::HTTPCompletionCallback(const IElectraHttpManager::FRequest * Request)
```

[Разбор связанной реализации](symbols-0447.md#sym-446923)

<a id="sym-446968"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::HTTPUpdateStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 146 · prototype

```
void Electra::FStreamReaderISOBMFF::FStreamHandler::HTTPUpdateStats(const FTimeValue & CurrentTime,const IElectraHttpManager::FRequest * Request)
```

Реализация для этой записи пока не установлена.

<a id="sym-446969"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::HandleMuxedRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 147 · prototype

```
void Electra::FStreamReaderISOBMFF::FStreamHandler::HandleMuxedRequest()
```

[Разбор связанной реализации](symbols-0447.md#sym-446925)

<a id="sym-446970"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::HandleChunkOrFragmentRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 148 · prototype

```
void Electra::FStreamReaderISOBMFF::FStreamHandler::HandleChunkOrFragmentRequest()
```

[Разбор связанной реализации](symbols-0447.md#sym-446930)

<a id="sym-446971"></a>

## Electra::FStreamReaderISOBMFF::FStreamHandler::HasBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/isobmff/StreamReaderISOBMFF.h, строка 149 · prototype

```
bool Electra::FStreamReaderISOBMFF::FStreamHandler::HasBeenAborted() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446920)

<a id="sym-446972"></a>

## Electra::FManifestMKVInternal::FManifestMKVInternal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 33 · function

```
Electra::FManifestMKVInternal::FManifestMKVInternal(IPlayerSessionServices * InPlayerSessionServices)
```

AST · строки 33–36

```
34 Инициализирует — : PlayerSessionServices(InPlayerSessionServices)
35 Пустое тело функции.
```

<a id="sym-446973"></a>

## Electra::FManifestMKVInternal::~FManifestMKVInternal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 43 · function

```
Electra::FManifestMKVInternal::~FManifestMKVInternal()
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-446974"></a>

## Electra::FManifestMKVInternal::Build

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 58 · function

```
FErrorDetail Electra::FManifestMKVInternal::Build(TSharedPtrTS<IParserMKV> MKVParser,const FString & URL,const HTTP::FConnectionInfo & InConnectionInfo)
```

AST · строки 58–67

```
60 Записывает в ConnectionInfo значение InConnectionInfo
61 Записывает в MediaAsset значение MakeSharedTS<FTimelineAssetMKV>()
62 Объявляет — FErrorDetail Error = MediaAsset->Build(PlayerSessionServices, MKVParser, URL);
63 Объявляет — FTimeRange PlaybackRange = GetPlaybackRange(IManifest::EPlaybackRangeType::TemporaryPlaystartRange);
64 Записывает в DefaultStartTime значение PlaybackRange.Start
65 Записывает в DefaultEndTime значение PlaybackRange.End
66 Возвращает Error
```

<a id="sym-446975"></a>

## Electra::FManifestMKVInternal::GetMediaFormatType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 70 · function

```
EMediaFormatType Electra::FManifestMKVInternal::GetMediaFormatType() const
```

AST · строки 70–73

```
72 Возвращает EMediaFormatType::MKV
```

<a id="sym-446976"></a>

## Electra::FManifestMKVInternal::ReloadsPlaylistPeriodically

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 75 · function

```
bool Electra::FManifestMKVInternal::ReloadsPlaylistPeriodically() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–78

```
77 Возвращает false
```

<a id="sym-446977"></a>

## Electra::FManifestMKVInternal::SupportsMultipleTracksPerKind

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 80 · function

```
bool Electra::FManifestMKVInternal::SupportsMultipleTracksPerKind() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 80–83

```
82 Возвращает true
```

<a id="sym-446978"></a>

## Electra::FManifestMKVInternal::OrderOfTracksCanChangeDynamically

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 85 · function

```
bool Electra::FManifestMKVInternal::OrderOfTracksCanChangeDynamically() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–88

```
87 Возвращает false
```

<a id="sym-446979"></a>

## Electra::FManifestMKVInternal::GetPresentationType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 98 · function

```
IManifest::EType Electra::FManifestMKVInternal::GetPresentationType() const
```

AST · строки 98–101

```
100 Возвращает IManifest::EType::OnDemand
```

<a id="sym-446980"></a>

## Electra::FManifestMKVInternal::GetTrackMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 111 · function

```
void Electra::FManifestMKVInternal::GetTrackMetadata(TArray<FTrackMetadata> & OutMetadata,EStreamType StreamType) const
```

AST · строки 111–117

```
113 Если (MediaAsset.IsValid())
115   Вызывает MediaAsset->GetMetaData(OutMetadata, StreamType)
```

<a id="sym-446981"></a>

## Electra::FManifestMKVInternal::UpdateRunningMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 119 · function

```
void Electra::FManifestMKVInternal::UpdateRunningMetaData(TSharedPtrTS<FMetadataParser> InUpdatedMetaData)
```

AST · строки 119–122

```
120 Пустое тело функции.
```

<a id="sym-446982"></a>

## Electra::FManifestMKVInternal::GetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 134 · function

```
FTimeRange Electra::FManifestMKVInternal::GetPlaybackRange(EPlaybackRangeType InRangeType) const
```

AST · строки 134–173

```
136 Объявляет — FTimeRange FromTo;
139 Объявляет — FString Time;
140 Перебор — for(auto& Fragment : URLFragmentComponents)
142   Если ((InRangeType == IManifest::EPlaybackRangeType::TemporaryPlaystartRange && Fragment.Name.Equals(TEXT("t"))) || (InRangeType == IManifest::EPlaybackRangeType::LockedPlaybackRange && Fragment.Name.Equals(TEXT("r"))))
145     Записывает в Time значение Fragment.Value
148 Если (!Time.IsEmpty())
150   Объявляет — FTimeRange TotalRange = GetTotalTimeRange();
151   Объявляет — TArray<FString> TimeRange;
152   Объявляет — const TCHAR* const TimeDelimiter = TEXT(",");
153   Вызывает Time.ParseIntoArray(TimeRange, TimeDelimiter, false)
154   Если (TimeRange.Num() && !TimeRange[0].IsEmpty())
156     Вызывает RFC2326::ParseNPTTime(FromTo.Start, TimeRange[0])
158   Если (TimeRange.Num() > 1 && !TimeRange[1].IsEmpty())
160     Вызывает RFC2326::ParseNPTTime(FromTo.End, TimeRange[1])
163   Если (FromTo.Start.IsValid() && TotalRange.Start.IsValid() && FromTo.Start < TotalRange.Start)
165     Записывает в FromTo.Start значение TotalRange.Start
167   Если (FromTo.End.IsValid() && TotalRange.End.IsValid() && FromTo.End > TotalRange.End)
169     Записывает в FromTo.End значение TotalRange.End
172 Возвращает FromTo
```

<a id="sym-446983"></a>

## Electra::FManifestMKVInternal::GetMinBufferTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 183 · function

```
FTimeValue Electra::FManifestMKVInternal::GetMinBufferTime() const
```

AST · строки 183–186

```
185 Возвращает FTimeValue().SetFromSeconds(0.5)
```

<a id="sym-446984"></a>

## Electra::FManifestMKVInternal::GetProducerReferenceTimeInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 189 · function

```
TSharedPtrTS<IProducerReferenceTimeInfo> Electra::FManifestMKVInternal::GetProducerReferenceTimeInfo(int64 ID) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 189–192

```
191 Возвращает nullptr
```

<a id="sym-446985"></a>

## Electra::FManifestMKVInternal::GetPossiblePlaybackRates

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 194 · function

```
TRangeSet<double> Electra::FManifestMKVInternal::GetPossiblePlaybackRates(EPlayRateType InForType) const
```

AST · строки 194–204

```
196 Объявляет — TRangeSet<double> Ranges;
197 Если (InForType == IManifest::EPlayRateType::ThinnedRate)
200   Вызывает Ranges.Add(TRange<double>::Inclusive(0.5, 4.0))
202 Вызывает Ranges.Add(TRange<double>{0.0})
203 Возвращает Ranges
```

<a id="sym-446986"></a>

## Electra::FManifestMKVInternal::UpdateDynamicRefetchCounter

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 206 · function

```
void Electra::FManifestMKVInternal::UpdateDynamicRefetchCounter()
```

AST · строки 206–209

```
207 Пустое тело функции.
```

<a id="sym-446987"></a>

## Electra::FManifestMKVInternal::TriggerClockSync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 211 · function

```
void Electra::FManifestMKVInternal::TriggerClockSync(IManifest::EClockSyncType InClockSyncType)
```

AST · строки 211–214

```
212 Пустое тело функции.
```

<a id="sym-446988"></a>

## Electra::FManifestMKVInternal::TriggerPlaylistRefresh

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 216 · function

```
void Electra::FManifestMKVInternal::TriggerPlaylistRefresh()
```

AST · строки 216–219

```
217 Пустое тело функции.
```

<a id="sym-446989"></a>

## Electra::FManifestMKVInternal::CreateStreamReaderHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 227 · function

```
IStreamReader * Electra::FManifestMKVInternal::CreateStreamReaderHandler()
```

AST · строки 227–230

```
229 Возвращает new FStreamReaderMKV
```

<a id="sym-446990"></a>

## Electra::FManifestMKVInternal::FindPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 242 · function

```
IManifest::FResult Electra::FManifestMKVInternal::FindPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

AST · строки 242–246

```
244 Записывает в OutPlayPeriod значение MakeSharedTS<FPlayPeriodMKV>(MediaAsset)
245 Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
```

<a id="sym-446991"></a>

## Electra::FManifestMKVInternal::FindNextPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 257 · function

```
IManifest::FResult Electra::FManifestMKVInternal::FindNextPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,TSharedPtrTS<const IStreamSegment> CurrentSegment)
```

Возвращает результат IManifest::FResult с аргументами IManifest::FResult::EType::PastEOS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–261

```
260 Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
```

<a id="sym-446992"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::FPlayPeriodMKV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 269 · function

```
Electra::FManifestMKVInternal::FPlayPeriodMKV::FPlayPeriodMKV(TSharedPtrTS<FManifestMKVInternal::FTimelineAssetMKV> InMediaAsset)
```

Границы Ctags · строки 269–273

```
272 Пустое тело функции.
```

<a id="sym-446993"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::~FPlayPeriodMKV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 279 · function

```
Electra::FManifestMKVInternal::FPlayPeriodMKV::~FPlayPeriodMKV()
```

Границы Ctags · строки 279–281

```
280 Пустое тело функции.
```

<a id="sym-446994"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::SetStreamPreferences

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 291 · function

```
void Electra::FManifestMKVInternal::FPlayPeriodMKV::SetStreamPreferences(EStreamType ForStreamType,const FStreamSelectionAttributes & StreamAttributes)
```

Границы Ctags · строки 291–305

```
293 Если (ForStreamType == EStreamType::Video)
295   Записывает в VideoPreferences значение StreamAttributes
297 Иначе
297   Если (ForStreamType == EStreamType::Audio)
299     Записывает в AudioPreferences значение StreamAttributes
301   Иначе
301     Если (ForStreamType == EStreamType::Subtitle)
303       Записывает в SubtitlePreferences значение StreamAttributes
```

<a id="sym-446995"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::GetDefaultStartingBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 315 · function

```
int64 Electra::FManifestMKVInternal::FPlayPeriodMKV::GetDefaultStartingBitrate() const
```

Границы Ctags · строки 315–318

```
317 Возвращает 1000000
```

<a id="sym-446996"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::GetReadyState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 326 · function

```
IManifest::IPlayPeriod::EReadyState Electra::FManifestMKVInternal::FPlayPeriodMKV::GetReadyState()
```

Границы Ctags · строки 326–329

```
328 Возвращает CurrentReadyState
```

<a id="sym-446997"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::Load

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 331 · function

```
void Electra::FManifestMKVInternal::FPlayPeriodMKV::Load()
```

Выполняет присваивание CurrentReadyState из IManifest::IPlayPeriod::EReadyState::Loaded. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 331–334

```
333 Записывает в CurrentReadyState значение IManifest::IPlayPeriod::EReadyState::Loaded
```

<a id="sym-446998"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::PrepareForPlay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 342 · function

```
void Electra::FManifestMKVInternal::FPlayPeriodMKV::PrepareForPlay()
```

Границы Ctags · строки 342–354

```
344 Вызывает SelectedVideoMetadata.Reset()
345 Вызывает SelectedAudioMetadata.Reset()
346 Вызывает SelectedSubtitleMetadata.Reset()
347 Вызывает VideoBufferSourceInfo.Reset()
348 Вызывает AudioBufferSourceInfo.Reset()
349 Вызывает SubtitleBufferSourceInfo.Reset()
350 Вызывает SelectInitialStream(EStreamType::Video)
351 Вызывает SelectInitialStream(EStreamType::Audio)
352 Вызывает SelectInitialStream(EStreamType::Subtitle)
353 Записывает в CurrentReadyState значение IManifest::IPlayPeriod::EReadyState::IsReady
```

<a id="sym-446999"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::GetSelectedStreamBufferSourceInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 356 · function

```
TSharedPtrTS<FBufferSourceInfo> Electra::FManifestMKVInternal::FPlayPeriodMKV::GetSelectedStreamBufferSourceInfo(EStreamType StreamType)
```

Границы Ctags · строки 356–361

```
358 Возвращает StreamType == EStreamType::Video ? VideoBufferSourceInfo : StreamType == EStreamType::Audio ? AudioBufferSourceInfo : StreamType == EStreamType::Subtitle ? SubtitleBufferSourceInfo : nullptr
```

<a id="sym-447000"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::GetSelectedAdaptationSetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 363 · function

```
FString Electra::FManifestMKVInternal::FPlayPeriodMKV::GetSelectedAdaptationSetID(EStreamType StreamType)
```

Границы Ctags · строки 363–384

```
365 Выбор ветви — switch(StreamType)
367   Ветка EStreamType::Video
369     Возвращает SelectedVideoMetadata.IsValid() ? SelectedVideoMetadata->ID : FString()
371   Ветка EStreamType::Audio
373     Возвращает SelectedAudioMetadata.IsValid() ? SelectedAudioMetadata->ID : FString()
375   Ветка EStreamType::Subtitle
377     Возвращает SelectedSubtitleMetadata.IsValid() ? SelectedSubtitleMetadata->ID : FString()
379   Ветка default
381     Возвращает FString()
```


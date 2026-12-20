# Записи 444001–445000

[По модулям](README.md) · [Предыдущий том](symbols-0444.md) · [Следующий том](symbols-0446.md)

<a id="sym-444001"></a>

## Electra::FAdaptiveStreamingPlayer::StopRendering

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2292 · prototype

```
void Electra::FAdaptiveStreamingPlayer::StopRendering()
```

[Разбор связанной реализации](symbols-0444.md#sym-443234)

<a id="sym-444002"></a>

## Electra::AdaptiveStreamingPlayerConfig::FConfiguration::FConfiguration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternalConfig.h, строка 13 · function

```
Electra::AdaptiveStreamingPlayerConfig::FConfiguration::FConfiguration()
```

AST · строки 13–30

```
16 Вызывает StreamBufferConfigVideo.MaxDuration.SetFromSeconds(6.0)
18 Вызывает StreamBufferConfigAudio.MaxDuration.SetFromSeconds(6.0)
19 Вызывает StreamBufferConfigAudioOnly.MaxDuration.SetFromSeconds(24.0)
23 Вызывает StreamBufferConfigText.MaxDuration.SetToPositiveInfinity()
25 Записывает в bHoldLastFrameDuringSeek значение true
27 Записывает в InitialBufferMinTimeAvailBeforePlayback значение 5.0
28 Записывает в SeekBufferMinTimeAvailBeforePlayback значение 5.0
29 Записывает в RebufferMinTimeAvailBeforePlayback значение 5.0
```

<a id="sym-444003"></a>

## Electra::Playlist::FixLocalFileSchemeURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerManifest.cpp, строка 53 · function

```
FString Electra::Playlist::FixLocalFileSchemeURL(const FString & InURL)
```

AST · строки 53–62

```
55 Объявляет — FString URL(InURL);
56 Если (URL.StartsWith("file:", ESearchCase::IgnoreCase))
58   Вызывает URL.ReplaceCharInline(TCHAR('\\'), TCHAR('/'))
59   Вызывает URL.ReplaceInline(TEXT(" "), TEXT("%20"))
61 Возвращает URL
```

<a id="sym-444004"></a>

## Electra::Playlist::GetMIMETypeForURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerManifest.cpp, строка 73 · function

```
FString Electra::Playlist::GetMIMETypeForURL(const FString & URL)
```

AST · строки 73–141

```
75 Объявляет — FString MimeType;
76 Объявляет — FURL_RFC3986 UrlParser;
77 Если (!UrlParser.Parse(URL))
79   Возвращает MimeType
83 Объявляет — TArray<FString> PathComponents;
84 Вызывает UrlParser.GetPathComponents(PathComponents)
85 Если (PathComponents.Num())
87   Объявляет — FString LowerCaseExtension = FPaths::GetExtension(PathComponents.Last().ToLower());
90   Объявляет — static const FString kTextMP4(TEXT("mp4"));
91   Объявляет — static const FString kTextMP4V(TEXT("m4v"));
92   Объявляет — static const FString kTextMP4A(TEXT("m4a"));
93   Объявляет — static const FString kTextMOV(TEXT("mov"));
94   Объявляет — static const FString kTextMPD(TEXT("mpd"));
95   Объявляет — static const FString kTextM3U8(TEXT("m3u8"));
96   Объявляет — static const FString kTextMKV(TEXT("mkv"));
97   Объявляет — static const FString kTextMKA(TEXT("mka"));
98   Объявляет — static const FString kTextWEBM(TEXT("webm"));
99   Объявляет — static const FString kTextMPA(TEXT("mpa"));
100   Объявляет — static const FString kTextMP3(TEXT("mp3"));
101   Объявляет — static const FString kTextAAC(TEXT("aac"));
102   Если (LowerCaseExtension == kTextMP4 || LowerCaseExtension == kTextMP4V)
104     Записывает в MimeType значение MIMETypeMP4
106   Иначе
106     Если (LowerCaseExtension == kTextMP4A)
108       Записывает в MimeType значение MIMETypeMP4A
110     Иначе
110       Если (LowerCaseExtension == kTextMOV)
112         Записывает в MimeType значение MIMETypeQuickTime
114       Иначе
114         Если (LowerCaseExtension == kTextMPD)
116           Записывает в MimeType значение MIMETypeDASH
118         Иначе
118           Если (LowerCaseExtension == kTextM3U8)
120             Записывает в MimeType значение MIMETypeHLS
122           Иначе
122             Если (LowerCaseExtension == kTextMKV || LowerCaseExtension == kTextWEBM)
124               Записывает в MimeType значение MIMETypeMKV
126             Иначе
126               Если (LowerCaseExtension == kTextMKA)
128                 Записывает в MimeType значение MIMETypeMKA
130               Иначе
130                 Если (LowerCaseExtension == kTextMPA || LowerCaseExtension == kTextMP3)
132                   Записывает в MimeType значение MIMETypeMPEGAudio
134                 Иначе
134                   Если (LowerCaseExtension == kTextAAC)
136                     Записывает в MimeType значение MIMETypeMPEGAudio4
140 Возвращает MimeType
```

<a id="sym-444005"></a>

## Electra::FAdaptiveStreamingPlayer::OnManifestGetMimeTypeComplete

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerManifest.cpp, строка 152 · function

```
void Electra::FAdaptiveStreamingPlayer::OnManifestGetMimeTypeComplete(TSharedPtrTS<FHTTPResourceRequest> InRequest)
```

AST · строки 152–176

```
154 Если (!InRequest->GetWasCanceled())
156   Объявляет — FString mimeType(TEXT("application/octet-stream"));
157   Если (InRequest->GetError() == 0)
159     Объявляет — const HTTP::FConnectionInfo* ci = InRequest->GetConnectionInfo();
160     Если (ci)
163       Если (ci->ContentType.Len())
165         Записывает в mimeType значение ci->ContentType
168       Если (ci->EffectiveURL.Len())
170         Записывает в ManifestURL значение ci->EffectiveURL
174   Вызывает WorkerThread.SendLoadManifestMessage(ManifestURL, mimeType)
```

<a id="sym-444006"></a>

## Electra::FAdaptiveStreamingPlayer::InternalCancelLoadManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerManifest.cpp, строка 179 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalCancelLoadManifest()
```

AST · строки 179–186

```
181 Если (ManifestMimeTypeRequest.IsValid())
183   Вызывает ManifestMimeTypeRequest->Cancel()
184   Вызывает ManifestMimeTypeRequest.Reset()
```

<a id="sym-444007"></a>

## Electra::FAdaptiveStreamingPlayer::InternalCloseManifestReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerManifest.cpp, строка 189 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalCloseManifestReader()
```

AST · строки 189–196

```
191 Если (ManifestReader.IsValid())
193   Вызывает ManifestReader->Close()
194   Вызывает ManifestReader.Reset()
```

<a id="sym-444008"></a>

## Electra::FAdaptiveStreamingPlayer::InternalLoadManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerManifest.cpp, строка 206 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalLoadManifest(const FString & InURL,const FString & MimeType)
```

AST · строки 206–299

```
209 Объявляет — FString URL = Playlist::FixLocalFileSchemeURL(InURL);
211 Записывает в ManifestURL значение URL
212 Вызывает ManifestMimeTypeRequest.Reset()
213 Если (CurrentState == EPlayerState::eState_Idle)
215   Объявляет — FString mimeType = MimeType;
216   Если (PlayerOptions.HaveKey(OptionKeyMimeType))
218     Записывает в mimeType значение PlayerOptions.GetValue(OptionKeyMimeType).GetFString()
220   Иначе
220     Если (mimeType.IsEmpty())
222       Записывает в mimeType значение Playlist::GetMIMETypeForURL(URL)
225   Если (mimeType.IsEmpty() && (URL.StartsWith("https://", ESearchCase::CaseSensitive) || URL.StartsWith("http://", ESearchCase::CaseSensitive)))
227     Записывает в ManifestMimeTypeRequest значение MakeSharedTS<FHTTPResourceRequest>()
228     Вызывает ManifestMimeTypeRequest->URL(URL)
229     Вызывает ManifestMimeTypeRequest->Verb(TEXT("HEAD"))
230     Вызывает ManifestMimeTypeRequest->Callback().BindThreadSafeSP(AsShared(), &FAdaptiveStreamingPlayer::OnManifestGetMimeTypeComplete)
231     Вызывает ManifestMimeTypeRequest->StartGet(this)
232     Завершает вызов без значения
234   Вызывает DispatchEvent(FMetricEvent::ReportOpenSource(URL))
235   Если (mimeType.Len())
237     Вызывает check(!ManifestReader.IsValid())
239     Записывает в CurrentState значение EPlayerState::eState_ParsingManifest
240     Если (mimeType == Playlist::MIMETypeHLS)
242       Записывает в ManifestReader значение IPlaylistHandlerHLS::Create(this)
243       Вызывает CMCDHandler->SetStreamingFormat(FCMCDHandler::EStreamingFormat::HLS)
245     Иначе
245       Если (mimeType == Playlist::MIMETypeMP4 || mimeType == Playlist::MIMETypeMP4A || mimeType == Playlist::MIMETypeQuickTime)
247         Если (CVarElectraUseLegacyMP4Player.GetValueOnAnyThread())
249           Записывает в ManifestReader значение IPlaylistReaderMP4::Create(this)
251         Иначе
253           Записывает в ManifestReader значение IPlaylistReaderISOBMFF::Create(this)
256       Иначе
256         Если (mimeType == Playlist::MIMETypeDASH)
258           Записывает в ManifestReader значение IPlaylistReaderDASH::Create(this)
259           Вызывает CMCDHandler->SetStreamingFormat(FCMCDHandler::EStreamingFormat::DASH)
261         Иначе
261           Если (mimeType == Playlist::MIMETypeMKV || mimeType == Playlist::MIMETypeMKA)
263             Записывает в ManifestReader значение IPlaylistReaderMKV::Create(this)
265           Иначе
265             Если (mimeType == Playlist::MIMETypeMPEGAudio || mimeType == Playlist::MIMETypeMPEGAudio4)
267               Записывает в ManifestReader значение IPlaylistReaderMPEGAudio::Create(this)
269             Иначе
271               Объявляет — FErrorDetail err;
272               Вызывает err.SetFacility(Facility::EFacility::Player)
273               Вызывает err.SetMessage(TEXT("Unsupported stream MIME type"))
274               Вызывает err.SetCode(INTERR_UNSUPPORTED_FORMAT)
275               Вызывает PostError(err)
278     Если (ManifestReader.IsValid())
280       Если (EventReplayParams.ParseFromURL(URL))
282         Объявляет — FLoopState ls;
283         Вызывает PlaybackState.GetLoopState(ls)
284         Записывает в URL значение EventReplayParams.GetCleanedURL()
285         Вызывает EventReplayParams.SetLoopingAtStart(ls.bIsEnabled)
287       Вызывает ManifestReader->LoadAndParse(URL, EventReplayParams)
290   Иначе
292     Объявляет — FErrorDetail err;
293     Вызывает err.SetFacility(Facility::EFacility::Player)
294     Вызывает err.SetMessage(TEXT("Could not determine stream MIME type"))
295     Вызывает err.SetCode(INTERR_UNSUPPORTED_FORMAT)
296     Вызывает PostError(err)
```

<a id="sym-444009"></a>

## Electra::FAdaptiveStreamingPlayer::InternalHandleManifestReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerManifest.cpp, строка 302 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalHandleManifestReader()
```

AST · строки 302–308

```
304 Если (ManifestReader.IsValid())
306   Вызывает ManifestReader->HandleOnce()
```

<a id="sym-444010"></a>

## Electra::FAdaptiveStreamingPlayer::SelectManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerManifest.cpp, строка 319 · function

```
bool Electra::FAdaptiveStreamingPlayer::SelectManifest()
```

AST · строки 319–425

```
321 Если (ManifestReader.IsValid())
323   Вызывает check(Manifest == nullptr)
324   Объявляет — TSharedPtrTS<IManifest> NewPresentation = ManifestReader->GetManifest();
325   Вызывает check(NewPresentation.IsValid())
327   Вызывает PlaybackState.SetSeekableRange(NewPresentation->GetSeekableTimeRange())
328   Вызывает PlaybackState.SetTimelineRange(NewPresentation->GetTotalTimeRange())
329   Вызывает PlaybackState.SetDuration(NewPresentation->GetDuration())
334   Объявляет — FPlaybackRange PlaybackRange;
335   Объявляет — FTimeRange RestrictedPlaybackRange;
336   Записывает в RestrictedPlaybackRange значение NewPresentation->GetPlaybackRange(IManifest::EPlaybackRangeType::LockedPlaybackRange)
337   Вызывает PlaybackState.GetPlayRange(PlaybackRange)
338   Если (RestrictedPlaybackRange.Start.IsValid() && !PlaybackRange.Start.Get(FTimeValue()).IsValid())
340     Записывает в PlaybackRange.Start значение RestrictedPlaybackRange.Start
342   Если (RestrictedPlaybackRange.End.IsValid() && !PlaybackRange.End.Get(FTimeValue()).IsValid())
344     Записывает в PlaybackRange.End значение RestrictedPlaybackRange.End
347   Вызывает PlaybackState.SetPlayRange(PlaybackRange)
348   Вызывает PlaybackState.ActivateNewPlayRange(nullptr)
350   Объявляет — TArray<FTrackMetadata> VideoTrackMetadata;
351   Объявляет — TArray<FTrackMetadata> AudioTrackMetadata;
352   Объявляет — TArray<FTrackMetadata> SubtitleTrackMetadata;
353   Вызывает NewPresentation->GetTrackMetadata(VideoTrackMetadata, EStreamType::Video)
354   Вызывает NewPresentation->GetTrackMetadata(AudioTrackMetadata, EStreamType::Audio)
355   Вызывает NewPresentation->GetTrackMetadata(SubtitleTrackMetadata, EStreamType::Subtitle)
356   Вызывает PlaybackState.SetTrackMetadata(VideoTrackMetadata, AudioTrackMetadata, SubtitleTrackMetadata)
357   Вызывает PlaybackState.SetHaveMetadata(true)
359   Вызывает PlaybackState.SetPlaybackRates(EPlaybackRateType::Unthinned, NewPresentation->GetPossiblePlaybackRates(IManifest::EPlayRateType::UnthinnedRate))
360   Вызывает PlaybackState.SetPlaybackRates(EPlaybackRateType::Thinned, NewPresentation->GetPossiblePlaybackRates(IManifest::EPlayRateType::ThinnedRate))
362   Записывает в Manifest значение NewPresentation
364   Записывает в CurrentState значение EPlayerState::eState_Ready
366   Объявляет — double minBufTimeMPD = Manifest->GetMinBufferTime().GetAsSeconds();
367   Записывает в PlayerConfig.InitialBufferMinTimeAvailBeforePlayback значение Utils::Min(minBufTimeMPD, PlayerConfig.InitialBufferMinTimeAvailBeforePlayback)
368   Записывает в PlayerConfig.SeekBufferMinTimeAvailBeforePlayback значение Utils::Min(minBufTimeMPD, PlayerConfig.SeekBufferMinTimeAvailBeforePlayback)
369   Записывает в PlayerConfig.RebufferMinTimeAvailBeforePlayback значение Utils::Min(minBufTimeMPD, PlayerConfig.RebufferMinTimeAvailBeforePlayback)
371   Если (VideoTrackMetadata.IsEmpty() && !AudioTrackMetadata.IsEmpty())
373     Записывает в PlayerConfig.StreamBufferConfigAudio значение PlayerConfig.StreamBufferConfigAudioOnly
378   Вызывает StreamSelector->SetFormatType(ManifestReader->GetMediaFormatType())
381   Если (NewPresentation->GetPresentationType() == IManifest::EType::Live && HttpResponseCache.IsValid())
383     Вызывает HttpResponseCache->Disable()
387   Выбор ветви — switch(ManifestReader->GetMediaFormatType())
389     Ветка EMediaFormatType::HLS
391       Вызывает CMCDHandler->SetStreamingFormat(FCMCDHandler::EStreamingFormat::HLS)
392       Вызывает CMCDHandler->SetStreamType(NewPresentation->GetPresentationType() == IManifest::EType::OnDemand ? FCMCDHandler::EStreamType::VOD : FCMCDHandler::EStreamType::Live)
393       Выходит из ближайшего цикла или switch — break;
395     Ветка EMediaFormatType::DASH
397       Вызывает CMCDHandler->SetStreamingFormat(NewPresentation->GetLowLatencyDescriptor().IsValid() ? FCMCDHandler::EStreamingFormat::LowLatencyDASH : FCMCDHandler::EStreamingFormat::DASH)
398       Вызывает CMCDHandler->SetStreamType(NewPresentation->GetPresentationType() == IManifest::EType::OnDemand ? FCMCDHandler::EStreamType::VOD : FCMCDHandler::EStreamType::Live)
399       Выходит из ближайшего цикла или switch — break;
401     Ветка default
403       Вызывает CMCDHandler->SetStreamingFormat(FCMCDHandler::EStreamingFormat::Undefined)
404       Выходит из ближайшего цикла или switch — break;
409   Если (!Manifest->ReloadsPlaylistPeriodically())
411     Вызывает InternalCloseManifestReader()
413   Возвращает true
415 Иначе
418   Объявляет — FErrorDetail err;
419   Вызывает err.SetFacility(Facility::EFacility::Player)
420   Вызывает err.SetMessage(TEXT("Unsupported playlist/manifest type"))
421   Вызывает err.SetCode(INTERR_UNSUPPORTED_FORMAT)
422   Вызывает PostError(err)
424 Возвращает false
```

<a id="sym-444011"></a>

## Electra::FAdaptiveStreamingPlayer::UpdateManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerManifest.cpp, строка 427 · function

```
void Electra::FAdaptiveStreamingPlayer::UpdateManifest()
```

AST · строки 427–435

```
429 Если (Manifest.IsValid())
431   Вызывает PlaybackState.SetSeekableRange(Manifest->GetSeekableTimeRange())
432   Вызывает PlaybackState.SetTimelineRange(Manifest->GetTotalTimeRange())
433   Вызывает PlaybackState.SetDuration(Manifest->GetDuration())
```

<a id="sym-444012"></a>

## Electra::FAdaptiveStreamingPlayer::FMediaMetadataUpdate::Handle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerManifest.cpp, строка 437 · function

```
FAdaptiveStreamingPlayer::FMediaMetadataUpdate::EResult Electra::FAdaptiveStreamingPlayer::FMediaMetadataUpdate::Handle(const FTimeValue & InAtTime)
```

Границы Ctags · строки 437–493

```
439 Объявляет — TSharedPtrTS<FMetadataParser> NextMetadata;
440 Объявляет — FTimeValue NextActiveTime;
441 Объявляет — bool bTriggerInternalRefresh = false;
442 Цикл с условием — while(NextEntries.Num())
445   Если (!InAtTime.IsValid() && !ActiveMetadata.IsValid())
447     Записывает в NextMetadata значение NextEntries[0].Metadata
448     Записывает в NextActiveTime значение NextEntries[0].ValidFrom
449     Записывает в bTriggerInternalRefresh значение NextEntries[0].bTriggerInternalRefresh
450     Выходит из ближайшего цикла или switch — break;
452   Иначе
454     Объявляет — const int64 s1 = NextEntries[0].ValidFrom.GetSequenceIndex();
455     Объявляет — const int64 s2 = InAtTime.GetSequenceIndex();
457     Если (s1 <= s2)
459       Если (NextEntries[0].ValidFrom <= InAtTime)
465         Если (!ActiveSince.IsValid() || NextEntries[0].ValidFrom.GetSequenceIndex() > ActiveSince.GetSequenceIndex() || NextEntries[0].ValidFrom > ActiveSince)
467           Записывает в NextMetadata значение NextEntries[0].Metadata
468           Записывает в NextActiveTime значение NextEntries[0].ValidFrom
469           Записывает в bTriggerInternalRefresh значение NextEntries[0].bTriggerInternalRefresh
471         Вызывает NextEntries.RemoveAt(0)
473       Иначе
475         Выходит из ближайшего цикла или switch — break;
478     Иначе
480       Выходит из ближайшего цикла или switch — break;
484 Если (NextMetadata.IsValid())
486   Объявляет — bool bChanged = !ActiveMetadata.IsValid() || ActiveMetadata->IsDifferentFrom(*NextMetadata);
487   Записывает в ActiveMetadata значение MoveTemp(NextMetadata)
488   Записывает в ActiveSince значение NextActiveTime
489   Возвращает bChanged ? bTriggerInternalRefresh ? EResult::ChangedAndUpdate : EResult::Changed : EResult::NoChange
492 Возвращает EResult::NoChange
```

<a id="sym-444013"></a>

## Electra::FAdaptiveStreamingPlayer::ValidateMainPlaylistCustomProperty

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerManifest.cpp, строка 496 · function

```
IPlayerSessionServices::ECustomPropertyResult Electra::FAdaptiveStreamingPlayer::ValidateMainPlaylistCustomProperty(const FString & InProtocol,const FString & InPlaylistURL,const TArray<FElectraHTTPStreamHeader> & InPlaylistFetchResponseHeaders,const FPlaylistProperty & InProperty)
```

AST · строки 496–550

```
498 Если (InProperty.Tag.Len())
500   Объявляет — FName AsName;
501   Если (PlaylistPropertyHandler.WantProperty(AsName, InProtocol, InProperty.Tag))
527     Объявляет — TSharedRef<FJsonObject> RootObject = MakeShareable(new FJsonObject);
528     Объявляет — TArray<TSharedPtr<FJsonValue>> HeaderArray;
529     Вызывает RootObject->SetField(TEXT("v"), MakeShareable(new FJsonValueString(InProperty.Value)))
530     Вызывает RootObject->SetField(TEXT("proto"), MakeShareable(new FJsonValueString(InProtocol)))
531     Вызывает RootObject->SetField(TEXT("url"), MakeShareable(new FJsonValueString(InPlaylistURL)))
532     Перебор — for(auto& Hdr : InPlaylistFetchResponseHeaders)
534       Объявляет — TArray<TSharedPtr<FJsonValue>> h;
535       Вызывает h.Add(MakeShareable(new FJsonValueString(Hdr.Header)))
536       Вызывает h.Add(MakeShareable(new FJsonValueString(Hdr.Value)))
537       Вызывает HeaderArray.Add(MakeShareable(new FJsonValueArray(h)))
539     Вызывает RootObject->SetArrayField(TEXT("headers"), HeaderArray)
540     Объявляет — FString PropertyJSON;
541     Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&PropertyJSON, 0);
542     Если (FJsonSerializer::Serialize(RootObject, JsonWriter))
544       Вызывает GetMediaInfoDictionary().Set(AsName, FVariantValue(PropertyJSON))
545       Возвращает IPlayerSessionServices::ECustomPropertyResult::Accept
549 Возвращает IPlayerSessionServices::ECustomPropertyResult::Default
```

<a id="sym-444014"></a>

## Electra::Metrics::GetSegmentTypeString

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 27 · function

```
const TCHAR * const Electra::Metrics::GetSegmentTypeString(ESegmentType SegmentType)
```

AST · строки 27–53

```
29 Выбор ветви — switch(SegmentType)
31   Ветка ESegmentType::Undefined
33     Возвращает TEXT("Undefined")
35   Ветка ESegmentType::Init
37     Возвращает TEXT("Init")
39   Ветка ESegmentType::Media
41     Возвращает TEXT("Media")
43   Ветка ESegmentType::Sideloaded
45     Возвращает TEXT("Sideloaded")
47   Ветка ESegmentType::PlaylistElement
49     Возвращает TEXT("Playlist element")
52 Возвращает TEXT("n/a")
```

<a id="sym-444015"></a>

## Electra::Metrics::GetBufferingReasonString

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 61 · function

```
const TCHAR * const Electra::Metrics::GetBufferingReasonString(EBufferingReason BufferingReason)
```

AST · строки 61–73

```
63 Выбор ветви — switch(BufferingReason)
65   Ветка EBufferingReason::Initial
66     Возвращает TEXT("Initial")
67   Ветка EBufferingReason::Seeking
68     Возвращает TEXT("Seeking")
69   Ветка EBufferingReason::Rebuffering
70     Возвращает TEXT("Rebuffering")
72 Возвращает TEXT("n/a")
```

<a id="sym-444016"></a>

## Electra::Metrics::GetTimejumpReasonString

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 82 · function

```
const TCHAR * const Electra::Metrics::GetTimejumpReasonString(ETimeJumpReason TimejumpReason)
```

AST · строки 82–96

```
84 Выбор ветви — switch(TimejumpReason)
86   Ветка ETimeJumpReason::UserSeek
87     Возвращает TEXT("User seek")
88   Ветка ETimeJumpReason::FellOffTimeline
89     Возвращает TEXT("Fell off timeline")
90   Ветка ETimeJumpReason::FellBehindWallclock
91     Возвращает TEXT("Fell behind wallclock")
92   Ветка ETimeJumpReason::Looping
93     Возвращает TEXT("Looping")
95 Возвращает TEXT("n/a")
```

<a id="sym-444017"></a>

## Electra::Metrics::FBufferStats::FBufferStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 100 · function

```
Electra::Metrics::FBufferStats::FBufferStats()
```

AST · строки 100–106

```
102 Записывает в BufferType значение EStreamType::Video
103 Записывает в MaxDurationInSeconds значение 0.0
104 Записывает в DurationInUse значение 0.0
105 Записывает в BytesInUse значение 0
```

<a id="sym-444018"></a>

## Electra::Metrics::FSegmentDownloadStats::FMovieChunkInfo::FMovieChunkInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 136 · function

```
Electra::Metrics::FSegmentDownloadStats::FMovieChunkInfo::FMovieChunkInfo()
```

AST · строки 136–136

```
136 Записывает в ContentDuration значение FTimeValue::GetZero()
```

<a id="sym-444019"></a>

## Electra::Metrics::FSegmentDownloadStats::FSegmentDownloadStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 179 · function

```
Electra::Metrics::FSegmentDownloadStats::FSegmentDownloadStats()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 179–180

```
180 Вызывает Reset()
```

<a id="sym-444020"></a>

## Electra::Metrics::FSegmentDownloadStats::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 181 · function

```
void Electra::Metrics::FSegmentDownloadStats::Reset()
```

AST · строки 181–199

```
183 Записывает в StreamType значение EStreamType::Unsupported
184 Записывает в SegmentType значение ESegmentType::Undefined
185 Вызывает URL.Empty()
186 Вызывает Range.Empty()
187 Вызывает MediaAssetID.Empty()
188 Вызывает AdaptationSetID.Empty()
189 Вызывает RepresentationID.Empty()
190 Записывает в PresentationTime значение 0.0
191 Записывает в Duration значение 0.0
192 Записывает в SteeringID значение 0
193 Записывает в Bitrate значение 0
194 Записывает в QualityIndex значение 0
195 Записывает в HighestQualityIndex значение 0
196 Записывает в RetryNumber значение 0
197 Записывает в bWaitingForRemoteRetryElement значение false
198 Вызывает ResetOutput()
```

<a id="sym-444021"></a>

## Electra::Metrics::FSegmentDownloadStats::ResetOutput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 200 · function

```
void Electra::Metrics::FSegmentDownloadStats::ResetOutput()
```

AST · строки 200–223

```
202 Записывает в StatsID значение 0
203 Вызывает FailureReason.Empty()
204 Записывает в AvailibilityDelay значение 0.0
205 Записывает в DurationDownloaded значение 0.0
206 Записывает в DurationDelivered значение 0.0
207 Записывает в TimeToFirstByte значение 0.0
208 Записывает в TimeToDownload значение 0.0
209 Записывает в ByteSize значение 0
210 Записывает в NumBytesDownloaded значение 0
211 Записывает в HTTPStatusCode значение 0
212 Записывает в bWasSuccessful значение false
213 Записывает в bWasAborted значение false
214 Записывает в bDidTimeout значение false
215 Записывает в bParseFailure значение false
216 Записывает в bIsMissingSegment значение false
217 Записывает в bWasSkipped значение false
218 Записывает в bWasFalloffSegment значение false
219 Записывает в bInsertedFillerData значение false
220 Записывает в bIsCachedResponse значение false
221 Вызывает TimingTraces.Empty()
222 Вызывает MovieChunkInfos.Empty()
```

<a id="sym-444022"></a>

## Electra::Metrics::FLicenseKeyStats::FLicenseKeyStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 228 · function

```
Electra::Metrics::FLicenseKeyStats::FLicenseKeyStats()
```

Выполняет присваивание bWasSuccessful из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 228–231

```
230 Записывает в bWasSuccessful значение false
```

<a id="sym-444023"></a>

## Electra::Metrics::FDataAvailabilityChange::FDataAvailabilityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 244 · function

```
Electra::Metrics::FDataAvailabilityChange::FDataAvailabilityChange()
```

AST · строки 244–246

```
245 Инициализирует — : StreamType(EStreamType::Unsupported), Availability(EAvailability::DataNotAvailable)
246 Пустое тело функции.
```

<a id="sym-444024"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::~IAdaptiveStreamingPlayerMetrics

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 274 · prototype

```
Electra::IAdaptiveStreamingPlayerMetrics::~IAdaptiveStreamingPlayerMetrics()
```

Явное объявление · строки 274–274

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444025"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportOpenSource

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 283 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportOpenSource(const FString & URL)
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444026"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportReceivedMainPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 288 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportReceivedMainPlaylist(const FString & EffectiveURL)
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444027"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportReceivedPlaylists

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 293 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportReceivedPlaylists()
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444028"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportTracksChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 298 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportTracksChanged()
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444029"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportPlaylistDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 303 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportPlaylistDownload(const Metrics::FPlaylistDownloadStats & PlaylistDownloadStats)
```

Явное объявление · строки 303–303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444030"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportBufferingStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 308 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportBufferingStart(Metrics::EBufferingReason BufferingReason)
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444031"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportBufferingEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 315 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportBufferingEnd(Metrics::EBufferingReason BufferingReason)
```

Явное объявление · строки 315–315

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444032"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 321 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportBandwidth(int64 EffectiveBps,int64 ThroughputBps,double LatencyInSeconds)
```

Явное объявление · строки 321–321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444033"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportBufferUtilization

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 326 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportBufferUtilization(const Metrics::FBufferStats & BufferStats)
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444034"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportSegmentDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 331 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportSegmentDownload(const Metrics::FSegmentDownloadStats & SegmentDownloadStats)
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444035"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportLicenseKey

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 336 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportLicenseKey(const Metrics::FLicenseKeyStats & LicenseKeyStats)
```

Явное объявление · строки 336–336

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444036"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportVideoQualityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 342 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportVideoQualityChange(int32 NewBitrate,int32 PreviousBitrate,bool bIsDrasticDownswitch)
```

Явное объявление · строки 342–342

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444037"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportAudioQualityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 348 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportAudioQualityChange(int32 NewBitrate,int32 PreviousBitrate,bool bIsDrasticDownswitch)
```

Явное объявление · строки 348–348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444038"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportDataAvailabilityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 353 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportDataAvailabilityChange(const Metrics::FDataAvailabilityChange & DataAvailability)
```

Явное объявление · строки 353–353

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444039"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportDecodingFormatChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 358 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportDecodingFormatChange(const FStreamCodecInformation & NewDecodingFormat)
```

Явное объявление · строки 358–358

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444040"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportPrerollStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 363 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportPrerollStart()
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444041"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportPrerollEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 368 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportPrerollEnd()
```

Явное объявление · строки 368–368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444042"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportPlaybackStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 375 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportPlaybackStart()
```

Явное объявление · строки 375–375

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444043"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportPlaybackPaused

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 380 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportPlaybackPaused()
```

Явное объявление · строки 380–380

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444044"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportPlaybackResumed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 385 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportPlaybackResumed()
```

Явное объявление · строки 385–385

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444045"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportPlaybackEnded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 390 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportPlaybackEnded()
```

Явное объявление · строки 390–390

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444046"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportJumpInPlayPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 396 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportJumpInPlayPosition(const FTimeValue & ToNewTime,const FTimeValue & FromTime,Metrics::ETimeJumpReason TimejumpReason)
```

Явное объявление · строки 396–396

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444047"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportPlaybackStopped

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 401 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportPlaybackStopped()
```

Явное объявление · строки 401–401

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444048"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportSeekCompleted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 407 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportSeekCompleted()
```

Явное объявление · строки 407–407

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444049"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportMediaMetadataChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 412 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportMediaMetadataChanged(TSharedPtrTS<FMetadataParser> Metadata)
```

Явное объявление · строки 412–412

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444050"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 417 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportError(const FString & ErrorReason)
```

Явное объявление · строки 417–417

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444051"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportLogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 422 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportLogMessage(IInfoLog::ELevel LogLevel,const FString & LogMessage,int64 PlayerWallclockMilliseconds)
```

Явное объявление · строки 422–422

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444052"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportVideoFrameStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 429 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportVideoFrameStats(const Metrics::FFrameStats & InFrameStats)
```

Явное объявление · строки 429–429

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444053"></a>

## Electra::IAdaptiveStreamingPlayerMetrics::ReportAudioFrameStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerMetrics.h, строка 430 · prototype

```
void Electra::IAdaptiveStreamingPlayerMetrics::ReportAudioFrameStats(const Metrics::FFrameStats & InFrameStats)
```

Явное объявление · строки 430–430

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444054"></a>

## Electra::FHTTPResourceRequest::FHTTPResourceRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.cpp, строка 15 · function

```
Electra::FHTTPResourceRequest::FHTTPResourceRequest()
```

AST · строки 15–24

```
17 Записывает в Request значение MakeSharedTS<IElectraHttpManager::FRequest>()
18 Записывает в ReceiveBuffer значение MakeSharedTS<FWaitableBuffer>()
19 Записывает в ProgressListener значение MakeSharedTS<IElectraHttpManager::FProgressListener>()
20 Записывает в ProgressListener->ProgressDelegate значение IElectraHttpManager::FProgressListener::FProgressDelegate::CreateRaw(this, &FHTTPResourceRequest::HTTPProgressCallback)
21 Записывает в ProgressListener->CompletionDelegate значение IElectraHttpManager::FProgressListener::FCompletionDelegate::CreateRaw(this, &FHTTPResourceRequest::HTTPCompletionCallback)
22 Записывает в Request->ProgressListener значение ProgressListener
23 Записывает в Request->ReceiveBuffer значение ReceiveBuffer
```

<a id="sym-444055"></a>

## Electra::FHTTPResourceRequest::~FHTTPResourceRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.cpp, строка 26 · function

```
Electra::FHTTPResourceRequest::~FHTTPResourceRequest()
```

AST · строки 26–39

```
28 Вызывает check(!bInCallback)
29 Вызывает Cancel()
30 Если (bWasAdded && Request.IsValid())
32   Объявляет — TSharedPtrTS<IElectraHttpManager> PinnedHTTPManager = HTTPManager.Pin();
33   Если (PinnedHTTPManager.IsValid())
35     Вызывает PinnedHTTPManager->RemoveRequest(Request, true)
38 Вызывает Request.Reset()
```

<a id="sym-444056"></a>

## Electra::FHTTPResourceRequest::SetFromJSON

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.cpp, строка 41 · function

```
bool Electra::FHTTPResourceRequest::SetFromJSON(const FString & InJSONParams)
```

AST · строки 41–109

```
43 Если (InJSONParams.Len())
45   Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(InJSONParams);
46   Объявляет — TSharedPtr<FJsonObject> JSONParams;
47   Если (FJsonSerializer::Deserialize(Reader, JSONParams))
49     Объявляет — TArray<FString> StringArray;
50     Объявляет — FString String;
52     Если (JSONParams->TryGetStringField(TEXT("verb"), String))
54       Вызывает Verb(String)
56       Если (String.Equals(TEXT("POST")) && JSONParams->TryGetStringField(TEXT("data"), String))
58         Объявляет — TArray<uint8> Data;
59         Если (FBase64::Decode(String, Data))
61           Вызывает PostData(Data)
65     Иначе
67       Вызывает Verb(TEXT("GET"))
71     Если (JSONParams->TryGetStringField(TEXT("agent"), String))
73       Вызывает UserAgent(String)
77     Если (JSONParams->TryGetStringField(TEXT("encoding"), String))
79       Вызывает AcceptEncoding(String)
83     Если (JSONParams->TryGetStringArrayField(TEXT("hdrs"), StringArray))
85       Вызывает Headers(StringArray)
86       Вызывает StringArray.Empty()
90     Объявляет — int32 TimeOutMS = 0;
91     Если (JSONParams->TryGetNumberField(TEXT("ctoms"), TimeOutMS))
93       Вызывает ConnectionTimeout(FTimeValue(FTimeValue::MillisecondsToHNS(TimeOutMS)))
97     Записывает в TimeOutMS значение 0
98     Если (JSONParams->TryGetNumberField(TEXT("ndtoms"), TimeOutMS))
100       Вызывает NoDataTimeout(FTimeValue(FTimeValue::MillisecondsToHNS(TimeOutMS)))
103   Иначе
105     Возвращает false
108 Возвращает true
```

<a id="sym-444057"></a>

## Electra::FHTTPResourceRequest::StartGet

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.cpp, строка 112 · function

```
void Electra::FHTTPResourceRequest::StartGet(IPlayerSessionServices * InPlayerSessionServices)
```

AST · строки 112–132

```
114 Записывает в PlayerSessionServices значение InPlayerSessionServices
115 Записывает в HTTPManager значение PlayerSessionServices->GetHTTPManager()
117 Объявляет — TSharedPtr<IAdaptiveStreamingPlayerResourceProvider, ESPMode::ThreadSafe> StaticResourceProvider = PlayerSessionServices->GetStaticResourceProvider();
118 Если (StaticQueryType.IsSet() && StaticResourceProvider.IsValid())
120   Объявляет — TSharedPtr<FStaticResourceRequest, ESPMode::ThreadSafe> StaticRequest = MakeShared<FStaticResourceRequest, ESPMode::ThreadSafe>(AsShared());
121   Вызывает StaticResourceProvider->ProvideStaticPlaybackDataForURL(StaticRequest)
123 Иначе
125   Записывает в bWasAdded значение true
126   Объявляет — TSharedPtrTS<IElectraHttpManager> PinnedHTTPManager = HTTPManager.Pin();
127   Если (PinnedHTTPManager.IsValid())
129     Вызывает PinnedHTTPManager->AddRequest(Request, false)
```

<a id="sym-444058"></a>

## Electra::FHTTPResourceRequest::Cancel

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.cpp, строка 134 · function

```
void Electra::FHTTPResourceRequest::Cancel()
```

AST · строки 134–148

```
136 Записывает в bWasCanceled значение true
137 Вызывает ProgressListener.Reset()
138 Вызывает ReceiveBuffer.Reset()
139 Если (bWasAdded && Request.IsValid())
141   Объявляет — TSharedPtrTS<IElectraHttpManager> PinnedHTTPManager = HTTPManager.Pin();
142   Если (PinnedHTTPManager.IsValid())
144     Вызывает PinnedHTTPManager->RemoveRequest(Request, true)
146   Записывает в bWasAdded значение false
```

<a id="sym-444059"></a>

## Electra::FHTTPResourceRequest::StaticDataReady

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.cpp, строка 151 · function

```
void Electra::FHTTPResourceRequest::StaticDataReady()
```

AST · строки 151–185

```
153 Объявляет — TSharedPtrTS<IElectraHttpManager::FRequest> Req = Request;
154 Если (Req.IsValid())
157   Если (!bStaticDataReady)
160     Записывает в bWasAdded значение true
161     Объявляет — TSharedPtrTS<IElectraHttpManager> PinnedHTTPManager = HTTPManager.Pin();
162     Если (PinnedHTTPManager.IsValid())
164       Вызывает PinnedHTTPManager->AddRequest(Req, false)
167   Иначе
169     Записывает в ConnectionInfo значение Req->ConnectionInfo
170     Записывает в ConnectionInfo.EffectiveURL значение Req->Parameters.URL
171     Записывает в ConnectionInfo.bIsConnected значение true
172     Записывает в ConnectionInfo.bHaveResponseHeaders значение true
173     Записывает в ConnectionInfo.bWasAborted значение false
174     Записывает в ConnectionInfo.bHasFinished значение true
175     Записывает в ConnectionInfo.HTTPVersionReceived значение 11
176     Записывает в ConnectionInfo.StatusInfo.HTTPStatus значение Req->Parameters.Range.IsSet() ? 206 : 200
177     Записывает в ConnectionInfo.ContentLength значение ConnectionInfo.BytesReadSoFar = ReceiveBuffer.IsValid() ? ReceiveBuffer->Num() : 0
179     Записывает в bInCallback значение true
180     Вызывает CompletedCallback.ExecuteIfBound(AsShared())
181     Записывает в bInCallback значение false
182     Записывает в bHasFinished значение true
```

<a id="sym-444060"></a>

## Electra::FHTTPResourceRequest::HTTPProgressCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.cpp, строка 187 · function

```
int32 Electra::FHTTPResourceRequest::HTTPProgressCallback(const IElectraHttpManager::FRequest * InRequest)
```

Выбирает возвращаемое выражение по условию bWasCanceled. При истинном условии вычисляется 1, при ложном — 0.

AST · строки 187–190

```
189 Возвращает bWasCanceled ? 1 : 0
```

<a id="sym-444061"></a>

## Electra::FHTTPResourceRequest::HTTPCompletionCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.cpp, строка 192 · function

```
void Electra::FHTTPResourceRequest::HTTPCompletionCallback(const IElectraHttpManager::FRequest * InRequest)
```

AST · строки 192–231

```
194 Объявляет — TSharedPtrTS<FHTTPResourceRequest> Self = AsShared();
195 Если (Self.IsValid())
197   Объявляет — TSharedPtrTS<IElectraHttpManager::FRequest> Req = Request;
198   Если (Req.IsValid())
200     Записывает в ConnectionInfo значение Req->ConnectionInfo
201     Если (!ConnectionInfo.bWasAborted)
203       Записывает в Error значение 0
204       Если (Req->ConnectionInfo.StatusInfo.ErrorDetail.IsError())
206         Если (ConnectionInfo.StatusInfo.ConnectionTimeoutAfterMilliseconds)
208           Записывает в Error значение 1
210         Иначе
210           Если (ConnectionInfo.StatusInfo.NoDataTimeoutAfterMilliseconds)
212             Записывает в Error значение 2
214           Иначе
214             Если (ConnectionInfo.StatusInfo.bReadError)
216               Записывает в Error значение 3
218             Иначе
220               Записывает в Error значение ConnectionInfo.StatusInfo.HTTPStatus ? ConnectionInfo.StatusInfo.HTTPStatus : 4
224       Записывает в bInCallback значение true
225       Вызывает CompletedCallback.ExecuteIfBound(Self)
226       Записывает в bInCallback значение false
229   Записывает в bHasFinished значение true
```

<a id="sym-444062"></a>

## Electra::IAdaptiveStreamingPlayerResourceRequest::~IAdaptiveStreamingPlayerResourceRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 26 · prototype

```
Electra::IAdaptiveStreamingPlayerResourceRequest::~IAdaptiveStreamingPlayerResourceRequest()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444063"></a>

## Electra::IAdaptiveStreamingPlayerResourceRequest::GetResourceType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 29 · prototype

```
EPlaybackResourceType Electra::IAdaptiveStreamingPlayerResourceRequest::GetResourceType() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444064"></a>

## Electra::IAdaptiveStreamingPlayerResourceRequest::GetResourceURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 31 · prototype

```
FString Electra::IAdaptiveStreamingPlayerResourceRequest::GetResourceURL() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444065"></a>

## Electra::IAdaptiveStreamingPlayerResourceRequest::SetPlaybackData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 36 · prototype

```
void Electra::IAdaptiveStreamingPlayerResourceRequest::SetPlaybackData(TSharedPtr<TArray<uint8>,ESPMode::ThreadSafe> PlaybackData,int64 TotalResourceSize)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444066"></a>

## Electra::IAdaptiveStreamingPlayerResourceRequest::SignalDataReady

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 39 · prototype

```
void Electra::IAdaptiveStreamingPlayerResourceRequest::SignalDataReady()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444067"></a>

## Electra::IAdaptiveStreamingPlayerResourceProvider::~IAdaptiveStreamingPlayerResourceProvider

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 47 · prototype

```
Electra::IAdaptiveStreamingPlayerResourceProvider::~IAdaptiveStreamingPlayerResourceProvider()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444068"></a>

## Electra::IAdaptiveStreamingPlayerResourceProvider::ProvideStaticPlaybackDataForURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 48 · prototype

```
void Electra::IAdaptiveStreamingPlayerResourceProvider::ProvideStaticPlaybackDataForURL(TSharedPtr<IAdaptiveStreamingPlayerResourceRequest,ESPMode::ThreadSafe> InOutRequest)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444069"></a>

## Electra::IHTTPResourceRequestObject::~IHTTPResourceRequestObject

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 57 · prototype

```
Electra::IHTTPResourceRequestObject::~IHTTPResourceRequestObject()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444070"></a>

## Electra::FHTTPResourceRequestCompletionSignal::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 65 · function

```
TSharedPtr<FHTTPResourceRequestCompletionSignal,ESPMode::ThreadSafe> Electra::FHTTPResourceRequestCompletionSignal::Create()
```

AST · строки 65–66

```
66 Возвращает MakeShared<FHTTPResourceRequestCompletionSignal, ESPMode::ThreadSafe>()
```

<a id="sym-444071"></a>

## Electra::FHTTPResourceRequestCompletionSignal::~FHTTPResourceRequestCompletionSignal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 67 · function

```
Electra::FHTTPResourceRequestCompletionSignal::~FHTTPResourceRequestCompletionSignal()
```

Передаёт управление Sig.Signal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–68

```
68 Вызывает Sig.Signal()
```

<a id="sym-444072"></a>

## Electra::FHTTPResourceRequestCompletionSignal::CompletionCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 69 · function

```
void Electra::FHTTPResourceRequestCompletionSignal::CompletionCallback(TSharedPtrTS<FHTTPResourceRequest> InRequest)
```

Передаёт управление Sig.Signal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–70

```
70 Вызывает Sig.Signal()
```

<a id="sym-444073"></a>

## Electra::FHTTPResourceRequestCompletionSignal::Wait

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 72 · function

```
void Electra::FHTTPResourceRequestCompletionSignal::Wait()
```

Передаёт управление Sig.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–73

```
73 Вызывает Sig.Wait()
```

<a id="sym-444074"></a>

## Electra::FHTTPResourceRequestCompletionSignal::WaitAndReset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 74 · function

```
void Electra::FHTTPResourceRequestCompletionSignal::WaitAndReset()
```

Передаёт управление Sig.WaitAndReset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–75

```
75 Вызывает Sig.WaitAndReset()
```

<a id="sym-444075"></a>

## Electra::FHTTPResourceRequestCompletionSignal::Signal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 76 · function

```
void Electra::FHTTPResourceRequestCompletionSignal::Signal()
```

Передаёт управление Sig.Signal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 76–77

```
77 Вызывает Sig.Signal()
```

<a id="sym-444076"></a>

## Electra::FHTTPResourceRequestCompletionSignal::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 78 · function

```
void Electra::FHTTPResourceRequestCompletionSignal::Reset()
```

Передаёт управление Sig.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–79

```
79 Вызывает Sig.Reset()
```

<a id="sym-444077"></a>

## Electra::FHTTPResourceRequestCompletionSignal::IsSignaled

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 80 · function

```
bool Electra::FHTTPResourceRequestCompletionSignal::IsSignaled() const
```

Возвращает результат Sig.IsSignaled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–81

```
81 Возвращает Sig.IsSignaled()
```

<a id="sym-444078"></a>

## Electra::FHTTPResourceRequestCompletionSignal::WaitTimeout

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 82 · function

```
bool Electra::FHTTPResourceRequestCompletionSignal::WaitTimeout(int64 MicroSeconds)
```

Возвращает результат Sig.WaitTimeout с аргументами MicroSeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–83

```
83 Возвращает Sig.WaitTimeout(MicroSeconds)
```

<a id="sym-444079"></a>

## Electra::FHTTPResourceRequestCompletionSignal::WaitTimeoutAndReset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 84 · function

```
bool Electra::FHTTPResourceRequestCompletionSignal::WaitTimeoutAndReset(int64 MicroSeconds)
```

Возвращает результат Sig.WaitTimeoutAndReset с аргументами MicroSeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–85

```
85 Возвращает Sig.WaitTimeoutAndReset(MicroSeconds)
```

<a id="sym-444080"></a>

## Electra::FHTTPResourceRequest::FHTTPResourceRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 96 · prototype

```
Electra::FHTTPResourceRequest::FHTTPResourceRequest()
```

[Разбор связанной реализации](symbols-0445.md#sym-444054)

<a id="sym-444081"></a>

## Electra::FHTTPResourceRequest::~FHTTPResourceRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 97 · prototype

```
Electra::FHTTPResourceRequest::~FHTTPResourceRequest()
```

[Разбор связанной реализации](symbols-0445.md#sym-444055)

<a id="sym-444082"></a>

## Electra::FHTTPResourceRequest::DECLARE_DELEGATE_OneParam

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 99 · prototype

```
Electra::FHTTPResourceRequest::DECLARE_DELEGATE_OneParam(FOnRequestCompletedCallback,TSharedPtrTS<FHTTPResourceRequest>)
```

Явное объявление · строки 99–99

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestCompletedCallback,TSharedPtrTS<FHTTPResourceRequest>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-444083"></a>

## Electra::FHTTPResourceRequest::SetFromJSON

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 101 · prototype

```
bool Electra::FHTTPResourceRequest::SetFromJSON(const FString & InJSONParams)
```

[Разбор связанной реализации](symbols-0445.md#sym-444056)

<a id="sym-444084"></a>

## Electra::FHTTPResourceRequest::URL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 103 · function

```
FHTTPResourceRequest & Electra::FHTTPResourceRequest::URL(const FString & InURL)
```

Границы Ctags · строки 103–104

```
104 Записывает в Request->Parameters.URL значение InURL
104 Возвращает *this
```

<a id="sym-444085"></a>

## Electra::FHTTPResourceRequest::Verb

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 106 · function

```
FHTTPResourceRequest & Electra::FHTTPResourceRequest::Verb(const FString & InVerb)
```

Границы Ctags · строки 106–107

```
107 Записывает в Request->Parameters.Verb значение InVerb
107 Возвращает *this
```

<a id="sym-444086"></a>

## Electra::FHTTPResourceRequest::UserAgent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 109 · function

```
FHTTPResourceRequest & Electra::FHTTPResourceRequest::UserAgent(const FString & InUserAgent)
```

Границы Ctags · строки 109–110

```
110 Вызывает Request->Parameters.UserAgent.Set(InUserAgent)
110 Возвращает *this
```

<a id="sym-444087"></a>

## Electra::FHTTPResourceRequest::PostData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 112 · function

```
FHTTPResourceRequest & Electra::FHTTPResourceRequest::PostData(TArray<uint8> InPostData)
```

Границы Ctags · строки 112–113

```
113 Записывает в Request->Parameters.PostData значение MoveTemp(InPostData)
113 Возвращает *this
```

<a id="sym-444088"></a>

## Electra::FHTTPResourceRequest::Range

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 115 · function

```
FHTTPResourceRequest & Electra::FHTTPResourceRequest::Range(const FString & InRange)
```

Границы Ctags · строки 115–116

```
116 Вызывает Request->Parameters.Range.Set(InRange)
116 Возвращает *this
```

<a id="sym-444089"></a>

## Electra::FHTTPResourceRequest::Headers

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 118 · function

```
FHTTPResourceRequest & Electra::FHTTPResourceRequest::Headers(const TArray<HTTP::FHTTPHeader> & InHeaders)
```

Границы Ctags · строки 118–119

```
119 Записывает в Request->Parameters.RequestHeaders значение InHeaders
119 Возвращает *this
```

<a id="sym-444090"></a>

## Electra::FHTTPResourceRequest::Headers

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 121 · function

```
FHTTPResourceRequest & Electra::FHTTPResourceRequest::Headers(const TArray<FString> & InHeaders)
```

Границы Ctags · строки 121–122

```
122 Вызывает Request->Parameters.AddFromHeaderList(InHeaders)
122 Возвращает *this
```

<a id="sym-444091"></a>

## Electra::FHTTPResourceRequest::AcceptEncoding

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 124 · function

```
FHTTPResourceRequest & Electra::FHTTPResourceRequest::AcceptEncoding(const FString & InAcceptEncoding)
```

Границы Ctags · строки 124–125

```
125 Вызывает Request->Parameters.AcceptEncoding.Set(InAcceptEncoding)
125 Возвращает *this
```

<a id="sym-444092"></a>

## Electra::FHTTPResourceRequest::ConnectionTimeout

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 127 · function

```
FHTTPResourceRequest & Electra::FHTTPResourceRequest::ConnectionTimeout(const FTimeValue & InTimeoutAfter)
```

Границы Ctags · строки 127–128

```
128 Записывает в Request->Parameters.ConnectTimeout значение InTimeoutAfter
128 Возвращает *this
```

<a id="sym-444093"></a>

## Electra::FHTTPResourceRequest::NoDataTimeout

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 130 · function

```
FHTTPResourceRequest & Electra::FHTTPResourceRequest::NoDataTimeout(const FTimeValue & InTimeoutAfter)
```

Границы Ctags · строки 130–131

```
131 Записывает в Request->Parameters.NoDataTimeout значение InTimeoutAfter
131 Возвращает *this
```

<a id="sym-444094"></a>

## Electra::FHTTPResourceRequest::AllowStaticQuery

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 133 · function

```
FHTTPResourceRequest & Electra::FHTTPResourceRequest::AllowStaticQuery(IAdaptiveStreamingPlayerResourceRequest::EPlaybackResourceType InStaticQueryType)
```

Границы Ctags · строки 133–134

```
134 Вызывает StaticQueryType.Set(InStaticQueryType)
134 Возвращает *this
```

<a id="sym-444095"></a>

## Electra::FHTTPResourceRequest::Object

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 136 · function

```
FHTTPResourceRequest & Electra::FHTTPResourceRequest::Object(TSharedPtrTS<IHTTPResourceRequestObject> InUserObject)
```

Границы Ctags · строки 136–137

```
137 Записывает в UserObject значение InUserObject
137 Возвращает *this
```

<a id="sym-444096"></a>

## Electra::FHTTPResourceRequest::StreamTypeAndQuality

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 139 · function

```
FHTTPResourceRequest & Electra::FHTTPResourceRequest::StreamTypeAndQuality(EStreamType InStreamType,int32 InQualityIndex,int32 InMaxQualityIndex)
```

Границы Ctags · строки 139–140

```
140 Записывает в Request->Parameters.StreamType значение InStreamType
140 Записывает в Request->Parameters.QualityIndex значение InQualityIndex
140 Записывает в Request->Parameters.MaxQualityIndex значение InMaxQualityIndex
140 Возвращает *this
```

<a id="sym-444097"></a>

## Electra::FHTTPResourceRequest::CompletionSignal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 142 · function

```
FHTTPResourceRequest & Electra::FHTTPResourceRequest::CompletionSignal(const TSharedPtr<FHTTPResourceRequestCompletionSignal,ESPMode::ThreadSafe> & InSig)
```

Границы Ctags · строки 142–143

```
143 Вызывает CompletedCallback.BindThreadSafeSP(InSig.ToSharedRef(), &FHTTPResourceRequestCompletionSignal::CompletionCallback)
143 Возвращает *this
```

<a id="sym-444098"></a>

## Electra::FHTTPResourceRequest::Callback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 145 · function

```
FOnRequestCompletedCallback & Electra::FHTTPResourceRequest::Callback()
```

Границы Ctags · строки 145–146

```
146 Возвращает CompletedCallback
```

<a id="sym-444099"></a>

## Electra::FHTTPResourceRequest::StartGet

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 148 · prototype

```
void Electra::FHTTPResourceRequest::StartGet(IPlayerSessionServices * InPlayerSessionServices)
```

[Разбор связанной реализации](symbols-0445.md#sym-444057)

<a id="sym-444100"></a>

## Electra::FHTTPResourceRequest::Cancel

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 149 · prototype

```
void Electra::FHTTPResourceRequest::Cancel()
```

[Разбор связанной реализации](symbols-0445.md#sym-444058)

<a id="sym-444101"></a>

## Electra::FHTTPResourceRequest::GetError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 152 · function

```
int32 Electra::FHTTPResourceRequest::GetError() const
```

AST · строки 152–153

```
153 Возвращает Error
```

<a id="sym-444102"></a>

## Electra::FHTTPResourceRequest::GetErrorString

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 155 · function

```
FString Electra::FHTTPResourceRequest::GetErrorString() const
```

AST · строки 155–165

```
157 Если (Error == 0)
157   Возвращает FString(TEXT("No error"))
158 Иначе
158   Если (Error == 1)
158     Возвращает FString(TEXT("Connection timeout"))
159   Иначе
159     Если (Error == 2)
159       Возвращает FString(TEXT("Data timeout"))
160     Иначе
160       Если (Error == 3)
160         Возвращает FString(TEXT("Connection closed"))
161       Иначе
161         Если (Error == 4)
161           Возвращает FString(TEXT("No connection"))
162         Иначе
162           Если (Error >= 100 && Error < 600)
162             Возвращает FString::Printf(TEXT("HTTP status code %d"), Error)
163           Иначе
163             Если (Error == -1)
163               Возвращает FString(TEXT("Could not connect"))
164             Иначе
164               Возвращает FString::Printf(TEXT("Unknown <code %d>"), Error)
```

<a id="sym-444103"></a>

## Electra::FHTTPResourceRequest::GetHasFinished

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 167 · function

```
bool Electra::FHTTPResourceRequest::GetHasFinished() const
```

AST · строки 167–168

```
168 Возвращает bHasFinished
```

<a id="sym-444104"></a>

## Electra::FHTTPResourceRequest::GetWasCanceled

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 170 · function

```
bool Electra::FHTTPResourceRequest::GetWasCanceled() const
```

AST · строки 170–171

```
171 Возвращает bWasCanceled
```

<a id="sym-444105"></a>

## Electra::FHTTPResourceRequest::GetURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 173 · function

```
FString Electra::FHTTPResourceRequest::GetURL() const
```

AST · строки 173–174

```
174 Возвращает Request.IsValid() ? Request->Parameters.URL : FString()
```

<a id="sym-444106"></a>

## Electra::FHTTPResourceRequest::GetConnectionTimeout

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 176 · function

```
FTimeValue Electra::FHTTPResourceRequest::GetConnectionTimeout() const
```

AST · строки 176–177

```
177 Возвращает Request.IsValid() ? Request->Parameters.ConnectTimeout : FTimeValue()
```

<a id="sym-444107"></a>

## Electra::FHTTPResourceRequest::GetNoDataTimeout

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 179 · function

```
FTimeValue Electra::FHTTPResourceRequest::GetNoDataTimeout() const
```

AST · строки 179–180

```
180 Возвращает Request.IsValid() ? Request->Parameters.NoDataTimeout : FTimeValue()
```

<a id="sym-444108"></a>

## Electra::FHTTPResourceRequest::GetStaticQuery

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 182 · function

```
IAdaptiveStreamingPlayerResourceRequest::EPlaybackResourceType Electra::FHTTPResourceRequest::GetStaticQuery() const
```

Возвращает результат StaticQueryType.GetWithDefault с аргументами IAdaptiveStreamingPlayerResourceRequest::EPlaybackResourceType::Empty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–183

```
183 Возвращает StaticQueryType.GetWithDefault(IAdaptiveStreamingPlayerResourceRequest::EPlaybackResourceType::Empty)
```

<a id="sym-444109"></a>

## Electra::FHTTPResourceRequest::GetObject

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 185 · function

```
TSharedPtrTS<IHTTPResourceRequestObject> Electra::FHTTPResourceRequest::GetObject() const
```

Возвращает результат UserObject.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–186

```
186 Возвращает UserObject.Pin()
```

<a id="sym-444110"></a>

## Electra::FHTTPResourceRequest::GetResponseBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 188 · function

```
TSharedPtrTS<FWaitableBuffer> Electra::FHTTPResourceRequest::GetResponseBuffer() const
```

AST · строки 188–189

```
189 Возвращает ReceiveBuffer
```

<a id="sym-444111"></a>

## Electra::FHTTPResourceRequest::GetConnectionInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 191 · function

```
const HTTP::FConnectionInfo * Electra::FHTTPResourceRequest::GetConnectionInfo() const
```

Применяет унарный оператор & к ConnectionInfo и возвращает результат.

AST · строки 191–192

```
192 Возвращает &ConnectionInfo
```

<a id="sym-444112"></a>

## Electra::FHTTPResourceRequest::GetRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 194 · function

```
TSharedPtrTS<IElectraHttpManager::FRequest> Electra::FHTTPResourceRequest::GetRequest() const
```

AST · строки 194–195

```
195 Возвращает Request
```

<a id="sym-444113"></a>

## Electra::FHTTPResourceRequest::FStaticResourceRequest::FStaticResourceRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 202 · function

```
Electra::FHTTPResourceRequest::FStaticResourceRequest::FStaticResourceRequest(TWeakPtrTS<FHTTPResourceRequest> InOwner)
```

AST · строки 202–202

```
202 Инициализирует — : Owner(InOwner)
202 Пустое тело функции.
```

<a id="sym-444114"></a>

## Electra::FHTTPResourceRequest::FStaticResourceRequest::~FStaticResourceRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 203 · prototype

```
Electra::FHTTPResourceRequest::FStaticResourceRequest::~FStaticResourceRequest()
```

Явное объявление · строки 203–203

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444115"></a>

## Electra::FHTTPResourceRequest::FStaticResourceRequest::GetResourceType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 205 · function

```
EPlaybackResourceType Electra::FHTTPResourceRequest::FStaticResourceRequest::GetResourceType() const
```

AST · строки 205–209

```
207 Объявляет — TSharedPtrTS<FHTTPResourceRequest> p(Owner.Pin());
208 Возвращает p.IsValid() ? p->GetStaticQuery() : EPlaybackResourceType::Empty
```

<a id="sym-444116"></a>

## Electra::FHTTPResourceRequest::FStaticResourceRequest::GetResourceURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 211 · function

```
FString Electra::FHTTPResourceRequest::FStaticResourceRequest::GetResourceURL() const
```

AST · строки 211–215

```
213 Объявляет — TSharedPtrTS<FHTTPResourceRequest> p(Owner.Pin());
214 Возвращает p.IsValid() ? p->GetURL() : FString()
```

<a id="sym-444117"></a>

## Electra::FHTTPResourceRequest::FStaticResourceRequest::SetPlaybackData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 217 · function

```
void Electra::FHTTPResourceRequest::FStaticResourceRequest::SetPlaybackData(TSharedPtr<TArray<uint8>,ESPMode::ThreadSafe> PlaybackData,int64 TotalResourceSize)
```

AST · строки 217–234

```
219 Если (PlaybackData.IsValid())
221   Объявляет — TSharedPtrTS<FHTTPResourceRequest> p(Owner.Pin());
222   Если (p.IsValid())
224     Объявляет — TSharedPtrTS<FWaitableBuffer> Buf = p->GetResponseBuffer();
225     Если (Buf.IsValid())
227       Вызывает Buf->Reserve(PlaybackData->Num())
228       Вызывает Buf->PushData(PlaybackData->GetData(), PlaybackData->Num())
229       Вызывает Buf->SetEOD()
231     Вызывает p->SetStaticDataReady()
```

<a id="sym-444118"></a>

## Electra::FHTTPResourceRequest::FStaticResourceRequest::SignalDataReady

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 237 · function

```
void Electra::FHTTPResourceRequest::FStaticResourceRequest::SignalDataReady()
```

AST · строки 237–244

```
239 Объявляет — TSharedPtrTS<FHTTPResourceRequest> p(Owner.Pin());
240 Если (p.IsValid())
242   Вызывает p->StaticDataReady()
```

<a id="sym-444119"></a>

## Electra::FHTTPResourceRequest::HTTPProgressCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 250 · prototype

```
int32 Electra::FHTTPResourceRequest::HTTPProgressCallback(const IElectraHttpManager::FRequest * Request)
```

[Разбор связанной реализации](symbols-0445.md#sym-444060)

<a id="sym-444120"></a>

## Electra::FHTTPResourceRequest::HTTPCompletionCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 251 · prototype

```
void Electra::FHTTPResourceRequest::HTTPCompletionCallback(const IElectraHttpManager::FRequest * Request)
```

[Разбор связанной реализации](symbols-0445.md#sym-444061)

<a id="sym-444121"></a>

## Electra::FHTTPResourceRequest::SetStaticDataReady

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 252 · function

```
void Electra::FHTTPResourceRequest::SetStaticDataReady()
```

Выполняет присваивание bStaticDataReady из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 252–253

```
253 Записывает в bStaticDataReady значение true
```

<a id="sym-444122"></a>

## Electra::FHTTPResourceRequest::StaticDataReady

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerResourceRequest.h, строка 254 · prototype

```
void Electra::FHTTPResourceRequest::StaticDataReady()
```

[Разбор связанной реализации](symbols-0445.md#sym-444059)

<a id="sym-444123"></a>

## Electra::FCMCDHandler::FCMCDHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 33 · function

```
Electra::FCMCDHandler::FCMCDHandler(IPlayerSessionServices * InPlayerSessionServices)
```

AST · строки 33–36

```
34 Инициализирует — : PlayerSessionServices(InPlayerSessionServices)
35 Пустое тело функции.
```

<a id="sym-444124"></a>

## Electra::FCMCDHandler::~FCMCDHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 38 · function

```
Electra::FCMCDHandler::~FCMCDHandler()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-444125"></a>

## Electra::FCMCDHandler::IsEnabled

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 42 · function

```
bool Electra::FCMCDHandler::IsEnabled()
```

AST · строки 42–45

```
44 Возвращает bInitOk && StreamingFormat != EStreamingFormat::Undefined && !ReportElements.IsEmpty()
```

<a id="sym-444126"></a>

## Electra::FCMCDHandler::PeriodicHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 47 · function

```
void Electra::FCMCDHandler::PeriodicHandle()
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-444127"></a>

## Electra::FCMCDHandler::Initialize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 51 · function

```
void Electra::FCMCDHandler::Initialize(const FString & InContentID,const FString & InSessionID,const FString & InConfiguration)
```

AST · строки 51–82

```
53 Объявляет — FString Configuration(InConfiguration);
55 Записывает в ContentID значение InContentID
56 Записывает в SessionID значение InSessionID
57 Записывает в PlatformID значение Electra::Platform::GetPlatformID()
59 Объявляет — int32 CMCDMetrics = CVarElectraCMCDMetrics.GetValueOnAnyThread();
61 Если (CMCDMetrics == 0)
63   Записывает в bInitOk значение false
64   Завершает вызов без значения
68 Если (Configuration.IsEmpty())
71   Если (CMCDMetrics == 1)
73     Записывает в Configuration значение FString(StandardCMCDConfig)
76   Иначе
76     Если (CMCDMetrics == 2)
78       Записывает в Configuration значение FString(DefaultEnabledCMCDConfig)
81 Записывает в bInitOk значение InitializeInternal(EInitFrom::GlobalConfig, Configuration)
```

<a id="sym-444128"></a>

## Electra::FCMCDHandler::InitializeInternal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 84 · function

```
bool Electra::FCMCDHandler::InitializeInternal(EInitFrom InInitFrom,const FString & InConfiguration)
```

AST · строки 84–338

```
86 Операция — #define V1MAPKEY(K) { TEXT(#K), EV1Keys::k_##K }
87 Объявляет — TMap<FString, EV1Keys> AllV1Keys { V1MAPKEY(br), V1MAPKEY(bl), V1MAPKEY(bs), V1MAPKEY(d), V1MAPKEY(cid), V1MAPKEY(dl), V1MAPKEY(mtp),V1MAPKEY(nor), V1MAPKEY(nrr), V1MAPKEY(ot), V1MAPKEY(pr), V1MAPKEY(rtp), V1MAPKEY(sf), V1MAPKEY(sid), V1MAPKEY(st), V1MAPKEY(su), V1MAPKEY(tb), V1MAPKEY(v) };
89 Операция — #undef V1MAPKEY
91 Объявляет — TSharedPtr<FJsonObject> Config;
92 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(InConfiguration);
93 Если (!FJsonSerializer::Deserialize(Reader, Config))
95   Если (InInitFrom == EInitFrom::GlobalConfig)
97     Вызывает PlayerSessionServices->PostLog(Facility::EFacility::Player, IInfoLog::ELevel::Warning, TEXT("Failed to parse CMCD configuration, handler will be deactivated."))
99   Иначе
101     Вызывает PlayerSessionServices->PostLog(Facility::EFacility::Player, IInfoLog::ELevel::Warning, TEXT("Failed to parse CMCD configuration, changes will not be applied."))
103   Возвращает false
106 Если (InInitFrom == EInitFrom::GlobalConfig)
108   Объявляет — FString CfgContentID;
109   Если (Config->TryGetStringField(Key_ContentId(), CfgContentID))
111     Записывает в ContentID значение CfgContentID
113   Объявляет — FString CfgSessionID;
114   Если (Config->TryGetStringField(Key_SessionId(), CfgSessionID))
116     Записывает в SessionID значение CfgSessionID
118   Если (ContentID.IsEmpty() || SessionID.IsEmpty())
120     Вызывает PlayerSessionServices->PostLog(Facility::EFacility::Player, IInfoLog::ELevel::Warning, TEXT("Missing content or session ID, handler will be deactivated."))
121     Возвращает false
125   Если (!(Config->TryGetStringField(TEXT("platformKey"), PlatformKey)))
127     Записывает в PlatformKey значение TEXT("platform-id")
131   Объявляет — bool bAllowPlaylistParams = false;
132   Если (Config->TryGetBoolField(TEXT("applyPlaylistParams"), bAllowPlaylistParams))
134     Записывает в bApplyPlaylistParams значение bAllowPlaylistParams
137   Если (!Config->TryGetStringField(TEXT("importFromPlaylistKey"), PlaylistParamImportKey))
139     Записывает в PlaylistParamImportKey значение TEXT("EPIC-CMCD")
144 Объявляет — const TArray<TSharedPtr<FJsonValue>>* CMCDArray = nullptr;
145 Если ((Config->TryGetArrayField(Key_CmcdArray(), CMCDArray) && CMCDArray))
147   Объявляет — auto GetVar = [](const TSharedPtr<FJsonObject>& InObj, FStringView InName, EJson InType) -> TSharedPtr<FJsonValue> { return InObj->HasField(InName) ? InObj->GetField(InName, InType) : nullptr; };
153   Объявляет — TArray<FReportElement> NewReportElements;
154   Перебор — for(auto& It : *CMCDArray)
156     Объявляет — const TSharedPtr<FJsonObject>* Obj = nullptr;
157     Если (!It.IsValid() || !It->TryGetObject(Obj))
159       Переходит к следующей итерации — continue;
163     Объявляет — FReportElement re;
164     Объявляет — TSharedPtr<FJsonValue> JVersion = GetVar(*Obj, Key_Version(), EJson::Number);
165     Объявляет — TSharedPtr<FJsonValue> JType = GetVar(*Obj, Key_Type(), EJson::String);
166     Объявляет — TSharedPtr<FJsonValue> JMode = GetVar(*Obj, Key_Mode(), EJson::String);
167     Объявляет — TSharedPtr<FJsonValue> JKeys = GetVar(*Obj, Key_Keys(), EJson::String);
168     Объявляет — TSharedPtr<FJsonValue> JCDNs = GetVar(*Obj, Key_CDNs(), EJson::String);
169     Объявляет — TSharedPtr<FJsonValue> JInclude = GetVar(*Obj, Key_IncludeInRequests(), EJson::String);
170     Объявляет — TSharedPtr<FJsonValue> JContentID = GetVar(*Obj, Key_ContentId(), EJson::String);
171     Объявляет — TSharedPtr<FJsonValue> JSessionID = GetVar(*Obj, Key_SessionId(), EJson::String);
173     Записывает в re.Version значение JVersion.IsValid() ? (int32)JVersion->AsNumber() : 1
175     Если (re.Version != 1)
177       Переходит к следующей итерации — continue;
179     Объявляет — FString Type = JType.IsValid() ? JType->AsString() : TEXT("request");
181     Если (!Type.Equals(TEXT("request")))
183       Переходит к следующей итерации — continue;
185     Записывает в re.Type значение FReportElement::EType::Request
187     Объявляет — FString Mode = JMode.IsValid() ? JMode->AsString() : TEXT("headers");
188     Если (!Mode.Equals(TEXT("headers")) && !Mode.Equals(TEXT("query")))
190       Переходит к следующей итерации — continue;
192     Записывает в re.Mode значение Mode.Equals(TEXT("headers")) ? FReportElement::EMode::Headers : FReportElement::EMode::Query
195     Записывает в re.ContentID значение JContentID.IsValid() ? JContentID->AsString() : ContentID
196     Записывает в re.SessionID значение JSessionID.IsValid() ? JSessionID->AsString() : SessionID
199     Если (!JKeys.IsValid() || JKeys->AsString().Equals(TEXT("*")))
201       Перебор — for(auto& En : AllV1Keys)
203         Вызывает re.EnableKey(En.Value)
206     Иначе
208       Объявляет — TArray<FString> EnabledKeywords;
209       Вызывает JKeys->AsString().ParseIntoArrayWS(EnabledKeywords, TEXT(","), true)
210       Перебор — for(auto& En : EnabledKeywords)
212         Если (AllV1Keys.Contains(En))
214           Вызывает re.EnableKey(AllV1Keys[En])
226     Если (JCDNs.IsValid() && !JCDNs->AsString().IsEmpty())
228       Вызывает JCDNs->AsString().ParseIntoArrayWS(re.CDNs, TEXT(","))
232     Если (JInclude.IsValid())
234       Объявляет — TArray<FString> incReqs;
235       Вызывает JInclude->AsString().ParseIntoArrayWS(incReqs, TEXT(","))
236       Перебор — for(auto& ir : incReqs)
238         Если (ir.Equals(IncludeInRequests_Segment()))
240           Вызывает re.EnableRequestType(ERequestType::InitSegment)
241           Вызывает re.EnableRequestType(ERequestType::IndexSegment)
242           Вызывает re.EnableRequestType(ERequestType::Segment)
244         Иначе
244           Если (ir.Equals(IncludeInRequests_FirstPlaylist()))
246             Вызывает re.EnableRequestType(ERequestType::FirstPlaylist)
248           Иначе
248             Если (ir.Equals(IncludeInRequests_Playlist()))
250               Вызывает re.EnableRequestType(ERequestType::FirstPlaylist)
251               Вызывает re.EnableRequestType(ERequestType::Playlist)
252               Вызывает re.EnableRequestType(ERequestType::PlaylistUpdate)
254             Иначе
254               Если (ir.Equals(IncludeInRequests_Steering()))
256                 Вызывает re.EnableRequestType(ERequestType::Steering)
258               Иначе
258                 Если (ir.Equals(IncludeInRequests_Other()))
260                   Вызывает re.EnableRequestType(ERequestType::Other)
262                 Иначе
262                   Если (ir.Equals(IncludeInRequests_DRM()))
264                     Вызывает re.EnableRequestType(ERequestType::DRM)
268     Иначе
271       Вызывает re.EnableRequestType(ERequestType::InitSegment)
272       Вызывает re.EnableRequestType(ERequestType::IndexSegment)
273       Вызывает re.EnableRequestType(ERequestType::Segment)
274       Вызывает re.EnableRequestType(ERequestType::FirstPlaylist)
275       Вызывает re.EnableRequestType(ERequestType::Playlist)
276       Вызывает re.EnableRequestType(ERequestType::PlaylistUpdate)
277       Вызывает re.EnableRequestType(ERequestType::Steering)
278       Вызывает re.EnableRequestType(ERequestType::Other)
279       Вызывает re.EnableRequestType(ERequestType::DRM)
283     Если (InInitFrom == EInitFrom::GlobalConfig)
285       Объявляет — TSharedPtr<FJsonValue> JHosts = GetVar(*Obj, TEXT("hosts"), EJson::String);
286       Объявляет — TSharedPtr<FJsonValue> JDisable = GetVar(*Obj, TEXT("disable"), EJson::String);
288       Если (JDisable.IsValid())
290         Объявляет — TArray<FString> DisabledKeywords;
291         Вызывает JDisable->AsString().ParseIntoArrayWS(DisabledKeywords, TEXT(","), true)
292         Перебор — for(auto& Dis : DisabledKeywords)
294           Если (AllV1Keys.Contains(Dis))
296             Вызывает re.DisableKey(AllV1Keys[Dis])
302       Если (JHosts.IsValid() && !JHosts->AsString().Equals(TEXT("*")))
304         Вызывает JHosts->AsString().ParseIntoArrayWS(re.Hosts, TEXT(","))
305         Цикл — for(int32 i=0; i<re.Hosts.Num(); ++i)
308           Если (re.Hosts[i].Contains(TEXT("*")))
311             Объявляет — FString Host(re.Hosts[i]);
312             Вызывает re.Hosts.RemoveAt(i)
313             Операция — --i
314             Вызывает Host.ReplaceInline(TEXT("."), TEXT("\\."))
316             Вызывает Host.ReplaceInline(TEXT("*"), TEXT(".*"))
317             Вызывает re.HostRegexPatterns.Emplace(MakeUnique<FRegexPattern>(Host))
324     Вызывает NewReportElements.Emplace(MoveTemp(re))
328   Если (InInitFrom == EInitFrom::GlobalConfig)
330     Записывает в ReportElements значение MoveTemp(NewReportElements)
332   Иначе
334     Вызывает ReportElements.Insert(MoveTemp(NewReportElements), 0)
337 Возвращает true
```

<a id="sym-444129"></a>

## Electra::FCMCDHandler::InitializeInternal::__anon621130400102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 148 · function

```
TSharedPtr<FJsonValue> Electra::FCMCDHandler::InitializeInternal::__anon621130400102(const TSharedPtr<FJsonObject>& InObj, FStringView InName, EJson InType)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — []
149 Возвращает InObj->HasField(InName) ? InObj->GetField(InName, InType) : nullptr
```

<a id="sym-444130"></a>

## Electra::FCMCDHandler::UseParametersFromPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 341 · function

```
bool Electra::FCMCDHandler::UseParametersFromPlaylist()
```

AST · строки 341–344

```
343 Возвращает bApplyPlaylistParams
```

<a id="sym-444131"></a>

## Electra::FCMCDHandler::UsePlaylistParametersFromKey

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 346 · function

```
FString Electra::FCMCDHandler::UsePlaylistParametersFromKey()
```

AST · строки 346–349

```
348 Возвращает PlaylistParamImportKey
```

<a id="sym-444132"></a>

## Electra::FCMCDHandler::UpdateParameters

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 351 · function

```
void Electra::FCMCDHandler::UpdateParameters(const FString & InUpdatedConfiguration)
```

Передаёт управление InitializeInternal с аргументами EInitFrom::Playlist, InUpdatedConfiguration. Сам вызов записан как отдельная инструкция.

AST · строки 351–354

```
353 Вызывает InitializeInternal(EInitFrom::Playlist, InUpdatedConfiguration)
```

<a id="sym-444133"></a>

## Electra::FCMCDHandler::SetStreamingFormat

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 357 · function

```
void Electra::FCMCDHandler::SetStreamingFormat(EStreamingFormat InStreamingFormat)
```

Выполняет присваивание StreamingFormat из InStreamingFormat. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 357–360

```
359 Записывает в StreamingFormat значение InStreamingFormat
```

<a id="sym-444134"></a>

## Electra::FCMCDHandler::SetStreamType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 362 · function

```
void Electra::FCMCDHandler::SetStreamType(EStreamType InStreamType)
```

Выполняет присваивание StreamType из InStreamType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 362–365

```
364 Записывает в StreamType значение InStreamType
```

<a id="sym-444135"></a>

## Electra::FCMCDHandler::SetPlayableBitrateRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 367 · function

```
void Electra::FCMCDHandler::SetPlayableBitrateRange(Electra::EStreamType InStreamType,int32 InLowestBitrate,int32 InHighestBitrate)
```

AST · строки 367–373

```
369 Объявляет — FBandwidths bw;
370 Записывает в bw.Lowest значение InLowestBitrate
371 Записывает в bw.Highest значение InHighestBitrate
372 Вызывает Bandwidths.Add(InStreamType, MoveTemp(bw))
```

<a id="sym-444136"></a>

## Electra::FCMCDHandler::RemoveParamsFromURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 376 · function

```
FString Electra::FCMCDHandler::RemoveParamsFromURL(FString InURL)
```

AST · строки 376–389

```
379 Объявляет — FURL_RFC3986 ParsedURL;
380 Если (ParsedURL.Parse(InURL))
382   Объявляет — TArray<FURL_RFC3986::FQueryParam> qps;
383   Вызывает ParsedURL.GetQueryParams(qps, false, false)
384   Вызывает qps.RemoveAll([](FURL_RFC3986::FQueryParam& e) { return e.Name.Equals(TEXT("CMCD")); })
385   Вызывает ParsedURL.SetQueryParams(qps)
386   Возвращает ParsedURL.Get()
388 Возвращает InURL
```

<a id="sym-444137"></a>

## Electra::FCMCDHandler::RemoveParamsFromURL::__anon621130400202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 384 · function

```
Electra::FCMCDHandler::RemoveParamsFromURL::__anon621130400202(FURL_RFC3986::FQueryParam& e)
```

Лямбда AST · строки 384–384

```
384 Захват лямбды — []
384 Возвращает e.Name.Equals(TEXT("CMCD"))
```

<a id="sym-444138"></a>

## Electra::FCMCDHandler::SetupRequestObject

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 392 · function

```
void Electra::FCMCDHandler::SetupRequestObject(ERequestType InRequestType,EObjectType InObject,FString & InOutRequestURL,TArray<HTTP::FHTTPHeader> & InOutRequestHeaders,const FString & InCDNId,const FRequestObjectInfo & InObjectInfo)
```

AST · строки 392–469

```
395 Если (!bInitOk || ReportElements.IsEmpty())
397   Завершает вызов без значения
400 Если (StreamingFormat == EStreamingFormat::Undefined)
402   Завершает вызов без значения
405 Объявляет — FURL_RFC3986 RequestHost;
406 Если (!RequestHost.Parse(InOutRequestURL))
408   Завершает вызов без значения
410 Объявляет — FString Host(RequestHost.GetHost());
412 Перебор — for(auto& Req : ReportElements)
414   Если (Req.Type != FReportElement::EType::Request)
416     Переходит к следующей итерации — continue;
420   Если (!Req.IsRequestTypeEnabled(InRequestType))
422     Переходит к следующей итерации — continue;
426   Если (Req.CDNs.Num())
428     Объявляет — bool bCDNMatch = false;
429     Перебор — for(auto& cdn : Req.CDNs)
433       Если ((cdn.Equals(TEXT(".")) && (InCDNId.IsEmpty() || InCDNId.Equals(TEXT(".")))) || (cdn.Equals(InCDNId, ESearchCase::IgnoreCase)))
436         Записывает в bCDNMatch значение true
437         Выходит из ближайшего цикла или switch — break;
440     Если (!bCDNMatch)
442       Переходит к следующей итерации — continue;
447   Объявляет — bool bMatch = (Req.Hosts.IsEmpty() && Req.HostRegexPatterns.IsEmpty()) || Req.Hosts.Contains(Host);
448   Если (!bMatch && !Req.HostRegexPatterns.IsEmpty())
450     Цикл — for(int32 i=0; i<Req.HostRegexPatterns.Num(); ++i)
452       Объявляет — FRegexMatcher HostNameMatcher(*Req.HostRegexPatterns[i], Host);
453       Если (HostNameMatcher.FindNext())
455         Записывает в bMatch значение true
456         Выходит из ближайшего цикла или switch — break;
460   Если (bMatch)
463     Вызывает ApplyReport(RequestHost, Req, InRequestType, InObject, InOutRequestURL, InOutRequestHeaders, InObjectInfo)
465     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-444139"></a>

## Electra::FCMCDHandler::ApplyReport

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 471 · function

```
void Electra::FCMCDHandler::ApplyReport(FURL_RFC3986 & InOutRequestHost,const FReportElement & InParams,ERequestType InRequestType,EObjectType InObject,FString & InOutRequestURL,TArray<HTTP::FHTTPHeader> & InOutRequestHeaders,const FRequestObjectInfo & InObjectInfo)
```

AST · строки 471–569

```
473 Объявляет — FReqHeaders Headers;
474 Выбор ветви — switch(InObject)
476   Ветка EObjectType::ManifestOrPlaylist
478     Вызывает ApplyManifestOrPlaylist(Headers, InParams, InObjectInfo)
479     Выходит из ближайшего цикла или switch — break;
481   Ветка EObjectType::InitSegment
483     Вызывает ApplyInitSegment(Headers, InParams, InObjectInfo)
484     Выходит из ближайшего цикла или switch — break;
486   Ветка EObjectType::VideoOnly
487   Ветка EObjectType::AudioOnly
488   Ветка EObjectType::MuxedAudioAndVideo
489   Ветка EObjectType::CaptionOrSubtitle
490   Ветка EObjectType::TimedTextTrack
492     Вызывает ApplyMediaSegment(Headers, InObject, InParams, InObjectInfo, InOutRequestHost)
493     Выходит из ближайшего цикла или switch — break;
495   Ветка EObjectType::Other
497     Вызывает ApplyGeneric(Headers, InParams, InObjectInfo)
498     Выходит из ближайшего цикла или switch — break;
503 Объявляет — auto MakeList = [](const TArray<FString>& InList) -> FString { FString Result; for(int32 i=0,iMax=InList.Num(); i<iMax; ++i) { if (i) { Result.Append(TEXT(",")); } Result.Append(InList[i]); } return Result; };
518 Если (InParams.Mode == FReportElement::EMode::Query)
520   Объявляет — TArray<FString> AllHeaders(Headers.Request);
521   Вызывает AllHeaders.Append(Headers.Object)
522   Вызывает AllHeaders.Append(Headers.Status)
523   Вызывает AllHeaders.Append(Headers.Session)
524   Если (AllHeaders.Num())
526     Вызывает AllHeaders.Sort()
527     Объявляет — TArray<FURL_RFC3986::FQueryParam> qps;
528     Если (!FURL_RFC3986::UrlEncode(qps.Emplace_GetRef().Value, MakeList(AllHeaders), FString()))
530       Завершает вызов без значения
532     Записывает в qps[0].Name значение TEXT("CMCD")
533     Вызывает InOutRequestHost.AddOrUpdateQueryParams(qps)
534     Записывает в InOutRequestURL значение InOutRequestHost.Get()
537 Иначе
539   Объявляет — HTTP::FHTTPHeader Hdr;
540   Если (Headers.Request.Num())
542     Вызывает Headers.Request.Sort()
543     Записывает в Hdr.Value значение MakeList(Headers.Request)
544     Записывает в Hdr.Header значение TEXT("CMCD-Request")
545     Вызывает InOutRequestHeaders.Emplace(MoveTemp(Hdr))
547   Если (Headers.Object.Num())
549     Вызывает Headers.Object.Sort()
550     Записывает в Hdr.Value значение MakeList(Headers.Object)
551     Записывает в Hdr.Header значение TEXT("CMCD-Object")
552     Вызывает InOutRequestHeaders.Emplace(MoveTemp(Hdr))
554   Если (Headers.Status.Num())
556     Вызывает Headers.Status.Sort()
557     Записывает в Hdr.Value значение MakeList(Headers.Status)
558     Записывает в Hdr.Header значение TEXT("CMCD-Status")
559     Вызывает InOutRequestHeaders.Emplace(MoveTemp(Hdr))
561   Если (Headers.Session.Num())
563     Вызывает Headers.Session.Sort()
564     Записывает в Hdr.Value значение MakeList(Headers.Session)
565     Записывает в Hdr.Header значение TEXT("CMCD-Session")
566     Вызывает InOutRequestHeaders.Emplace(MoveTemp(Hdr))
```

<a id="sym-444140"></a>

## Electra::FCMCDHandler::ApplyReport::__anon621130400302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 504 · function

```
FString Electra::FCMCDHandler::ApplyReport::__anon621130400302(const TArray<FString>& InList)
```

Лямбда AST · строки 504–515

```
503 Захват лямбды — []
505 Объявляет — FString Result;
506 Цикл — for(int32 i=0,iMax=InList.Num(); i<iMax; ++i)
508   Если (i)
510     Вызывает Result.Append(TEXT(","))
512   Вызывает Result.Append(InList[i])
514 Возвращает Result
```

<a id="sym-444141"></a>

## Electra::FCMCDHandler::ApplyManifestOrPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 572 · function

```
void Electra::FCMCDHandler::ApplyManifestOrPlaylist(FReqHeaders & OutHeaders,const FReportElement & InParams,const FRequestObjectInfo & InObjectInfo)
```

AST · строки 572–585

```
575 Вызывает Add_cid(OutHeaders, InParams)
576 Вызывает Add_ot(OutHeaders, InParams, GetOT(EObjectType::ManifestOrPlaylist))
577 Объявляет — double pr = PlayerSessionServices->GetPlayerARBControl()->ABRGetPlaySpeed().GetAsSeconds();
578 Вызывает Add_pr(OutHeaders, InParams, pr)
579 Вызывает Add_sf(OutHeaders, InParams)
580 Вызывает Add_sid(OutHeaders, InParams)
581 Вызывает Add_st(OutHeaders, InParams)
582 Вызывает Add_su(OutHeaders, InParams)
583 Вызывает Add_v(OutHeaders, InParams)
584 Вызывает Add_platform(OutHeaders, InParams)
```

<a id="sym-444142"></a>

## Electra::FCMCDHandler::ApplyGeneric

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 587 · function

```
void Electra::FCMCDHandler::ApplyGeneric(FReqHeaders & OutHeaders,const FReportElement & InParams,const FRequestObjectInfo & InObjectInfo)
```

AST · строки 587–600

```
590 Вызывает Add_cid(OutHeaders, InParams)
591 Вызывает Add_ot(OutHeaders, InParams, GetOT(EObjectType::Other))
592 Объявляет — double pr = PlayerSessionServices->GetPlayerARBControl()->ABRGetPlaySpeed().GetAsSeconds();
593 Вызывает Add_pr(OutHeaders, InParams, pr)
594 Вызывает Add_sf(OutHeaders, InParams)
595 Вызывает Add_sid(OutHeaders, InParams)
596 Вызывает Add_st(OutHeaders, InParams)
597 Вызывает Add_su(OutHeaders, InParams)
598 Вызывает Add_v(OutHeaders, InParams)
599 Вызывает Add_platform(OutHeaders, InParams)
```

<a id="sym-444143"></a>

## Electra::FCMCDHandler::ApplyInitSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 602 · function

```
void Electra::FCMCDHandler::ApplyInitSegment(FReqHeaders & OutHeaders,const FReportElement & InParams,const FRequestObjectInfo & InObjectInfo)
```

AST · строки 602–616

```
605 Вызывает Add_br(OutHeaders, InParams, InObjectInfo)
606 Вызывает Add_cid(OutHeaders, InParams)
607 Вызывает Add_ot(OutHeaders, InParams, GetOT(EObjectType::InitSegment))
608 Объявляет — double pr = PlayerSessionServices->GetPlayerARBControl()->ABRGetPlaySpeed().GetAsSeconds();
609 Вызывает Add_pr(OutHeaders, InParams, pr)
610 Вызывает Add_sf(OutHeaders, InParams)
611 Вызывает Add_sid(OutHeaders, InParams)
612 Вызывает Add_st(OutHeaders, InParams)
613 Вызывает Add_su(OutHeaders, InParams)
614 Вызывает Add_v(OutHeaders, InParams)
615 Вызывает Add_platform(OutHeaders, InParams)
```

<a id="sym-444144"></a>

## Electra::FCMCDHandler::ApplyMediaSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 618 · function

```
void Electra::FCMCDHandler::ApplyMediaSegment(FReqHeaders & OutHeaders,EObjectType InObject,const FReportElement & InParams,const FRequestObjectInfo & InObjectInfo,const FURL_RFC3986 & InRequestHost)
```

AST · строки 618–649

```
621 Объявляет — int32 bl = -1;
623 Если (InObject == EObjectType::VideoOnly || InObject == EObjectType::AudioOnly || InObject == EObjectType::MuxedAudioAndVideo)
625   Объявляет — IPlayerABRLiveControl::FABRBufferStats BufferStats;
626   Вызывает PlayerSessionServices->GetPlayerARBControl()->ABRGetStreamBufferStats(BufferStats, InObject == EObjectType::AudioOnly ? Electra::EStreamType::Audio : Electra::EStreamType::Video)
627   Записывает в bl значение (((int32)BufferStats.PlayableContentDuration.GetAsMilliseconds() + 50) / 100) * 100
628   Вызывает Add_bl(OutHeaders, InParams, bl)
630 Вызывает Add_br(OutHeaders, InParams, InObjectInfo)
631 Вызывает Add_bs(OutHeaders, InObject, InParams)
632 Вызывает Add_cid(OutHeaders, InParams)
633 Вызывает Add_d(OutHeaders, InParams, InObjectInfo)
635 Объявляет — int32 mtp = (int32)(((PlayerSessionServices->GetStreamSelector()->GetAverageBandwidth() + 50000) / 100000) * 100);
636 Вызывает Add_mtp(OutHeaders, InParams, mtp)
637 Вызывает Add_ot(OutHeaders, InParams, GetOT(InObject))
638 Объявляет — double pr = PlayerSessionServices->GetPlayerARBControl()->ABRGetPlaySpeed().GetAsSeconds();
639 Вызывает Add_pr(OutHeaders, InParams, pr)
640 Вызывает Add_nornrr(OutHeaders, InRequestHost, InParams, InObjectInfo)
642 Вызывает Add_sf(OutHeaders, InParams)
643 Вызывает Add_sid(OutHeaders, InParams)
644 Вызывает Add_st(OutHeaders, InParams)
645 Вызывает Add_su(OutHeaders, InParams)
646 Вызывает Add_tb(OutHeaders, InParams, InObjectInfo)
647 Вызывает Add_v(OutHeaders, InParams)
648 Вызывает Add_platform(OutHeaders, InParams)
```

<a id="sym-444145"></a>

## Electra::FCMCDHandler::GetOT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 651 · function

```
const TCHAR * Electra::FCMCDHandler::GetOT(EObjectType InObject)
```

AST · строки 651–666

```
653 Выбор ветви — switch(InObject)
655   Ветка EObjectType::ManifestOrPlaylist
655     Возвращает TEXT("m")
656   Ветка EObjectType::AudioOnly
656     Возвращает TEXT("a")
657   Ветка EObjectType::VideoOnly
657     Возвращает TEXT("v")
658   Ветка EObjectType::MuxedAudioAndVideo
658     Возвращает TEXT("av")
659   Ветка EObjectType::InitSegment
659     Возвращает TEXT("i")
660   Ветка EObjectType::CaptionOrSubtitle
660     Возвращает TEXT("c")
661   Ветка EObjectType::TimedTextTrack
661     Возвращает TEXT("tt")
662   Ветка EObjectType::CryptoKeyLicenseOrCert
662     Возвращает TEXT("k")
663   Ветка EObjectType::Other
663     Возвращает TEXT("o")
664   Ветка default
664     Возвращает TEXT("")
```

<a id="sym-444146"></a>

## Electra::FCMCDHandler::Add_br

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 669 · function

```
void Electra::FCMCDHandler::Add_br(FReqHeaders & OutHeaders,const FReportElement & InParams,const FRequestObjectInfo & InObjectInfo)
```

AST · строки 669–676

```
672 Если (InParams.IsKeyEnabled(EV1Keys::k_br) && InObjectInfo.EncodedBitrate.Get(0) > 0)
674   Вызывает OutHeaders.Object.Emplace(FString::Printf(TEXT("br=%d"), InObjectInfo.EncodedBitrate.GetValue() / 1000))
```

<a id="sym-444147"></a>

## Electra::FCMCDHandler::Add_bl

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 678 · function

```
void Electra::FCMCDHandler::Add_bl(FReqHeaders & OutHeaders,const FReportElement & InParams,int32 InBufferLength)
```

AST · строки 678–684

```
680 Если (InBufferLength >= 0 && InParams.IsKeyEnabled(EV1Keys::k_bl))
682   Вызывает OutHeaders.Request.Emplace(FString::Printf(TEXT("bl=%d"), InBufferLength))
```

<a id="sym-444148"></a>

## Electra::FCMCDHandler::Add_bs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 686 · function

```
void Electra::FCMCDHandler::Add_bs(FReqHeaders & OutHeaders,EObjectType InObject,const FReportElement & InParams)
```

AST · строки 686–703

```
688 Объявляет — bool bWasStarved = false;
689 Если (InObject == EObjectType::VideoOnly || InObject == EObjectType::MuxedAudioAndVideo)
691   Записывает в bWasStarved значение Vars.bVideoStarved
692   Записывает в Vars.bVideoStarved значение false
694 Иначе
694   Если (InObject == EObjectType::AudioOnly)
696     Записывает в bWasStarved значение Vars.bAudioStarved
697     Записывает в Vars.bAudioStarved значение false
699 Если (bWasStarved && InParams.IsKeyEnabled(EV1Keys::k_bs))
701   Вызывает OutHeaders.Status.Emplace(TEXT("bs"))
```

<a id="sym-444149"></a>

## Electra::FCMCDHandler::Add_cid

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 705 · function

```
void Electra::FCMCDHandler::Add_cid(FReqHeaders & OutHeaders,const FReportElement & InParams)
```

AST · строки 705–711

```
707 Если (InParams.IsKeyEnabled(EV1Keys::k_cid) && InParams.ContentID.Len())
709   Вызывает OutHeaders.Session.Emplace(FString::Printf(TEXT("cid=\"%s\""), *InParams.ContentID))
```

<a id="sym-444150"></a>

## Electra::FCMCDHandler::Add_d

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 713 · function

```
void Electra::FCMCDHandler::Add_d(FReqHeaders & OutHeaders,const FReportElement & InParams,const FRequestObjectInfo & InObjectInfo)
```

AST · строки 713–719

```
715 Если (InObjectInfo.ObjectDuration.IsSet() && InParams.IsKeyEnabled(EV1Keys::k_d))
717   Вызывает OutHeaders.Object.Emplace(FString::Printf(TEXT("d=%d"), InObjectInfo.ObjectDuration.GetValue()))
```

<a id="sym-444151"></a>

## Electra::FCMCDHandler::Add_mtp

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 721 · function

```
void Electra::FCMCDHandler::Add_mtp(FReqHeaders & OutHeaders,const FReportElement & InParams,int32 InMeasuredThroughput)
```

AST · строки 721–727

```
723 Если (InMeasuredThroughput > 0 && InParams.IsKeyEnabled(EV1Keys::k_mtp))
725   Вызывает OutHeaders.Request.Emplace(FString::Printf(TEXT("mtp=%d"), InMeasuredThroughput))
```

<a id="sym-444152"></a>

## Electra::FCMCDHandler::Add_nornrr

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 729 · function

```
void Electra::FCMCDHandler::Add_nornrr(FReqHeaders & OutHeaders,const FURL_RFC3986 & InRequestHost,const FReportElement & InParams,const FRequestObjectInfo & InObjectInfo)
```

AST · строки 729–768

```
731 Если (InParams.Version == 1 && InObjectInfo.NextObjectRequest.Num())
734   Если (InObjectInfo.NextObjectRequest[0].URL.IsEmpty() && !InObjectInfo.NextObjectRequest[0].Range.IsEmpty() && InParams.IsKeyEnabled(EV1Keys::k_nrr))
736     Вызывает OutHeaders.Request.Emplace(FString::Printf(TEXT("nrr=%s"), *InObjectInfo.NextObjectRequest[0].Range))
739   Иначе
739     Если (!InObjectInfo.NextObjectRequest[0].URL.IsEmpty() && InObjectInfo.NextObjectRequest[0].Range.IsEmpty() && InParams.IsKeyEnabled(EV1Keys::k_nor))
741       Объявляет — FString Rel, EscRel;
742       Если (!InRequestHost.MakeRelativePath(Rel, InObjectInfo.NextObjectRequest[0].URL) || !FURL_RFC3986::UrlEncode(EscRel, Rel, FString()))
745         Завершает вызов без значения
747       Если (EscRel.Len())
749         Вызывает OutHeaders.Request.Emplace(FString::Printf(TEXT("nor=\"%s\""), *EscRel))
753     Иначе
753       Если (!InObjectInfo.NextObjectRequest[0].URL.IsEmpty() && !InObjectInfo.NextObjectRequest[0].Range.IsEmpty() && InParams.IsKeyEnabled(EV1Keys::k_nor) && InParams.IsKeyEnabled(EV1Keys::k_nrr))
755         Объявляет — FString Rel, EscRel;
756         Если (!InRequestHost.MakeRelativePath(Rel, InObjectInfo.NextObjectRequest[0].URL) || !FURL_RFC3986::UrlEncode(EscRel, Rel, FString()))
759           Завершает вызов без значения
761         Если (EscRel.Len())
763           Вызывает OutHeaders.Request.Emplace(FString::Printf(TEXT("nor=\"%s\""), *EscRel))
765         Вызывает OutHeaders.Request.Emplace(FString::Printf(TEXT("nrr=%s"), *InObjectInfo.NextObjectRequest[0].Range))
```

<a id="sym-444153"></a>

## Electra::FCMCDHandler::Add_ot

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 770 · function

```
void Electra::FCMCDHandler::Add_ot(FReqHeaders & OutHeaders,const FReportElement & InParams,const TCHAR * InOT)
```

AST · строки 770–776

```
772 Если (InParams.IsKeyEnabled(EV1Keys::k_ot))
774   Вызывает OutHeaders.Object.Emplace(FString::Printf(TEXT("ot=%s"), InOT))
```

<a id="sym-444154"></a>

## Electra::FCMCDHandler::Add_pr

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 778 · function

```
void Electra::FCMCDHandler::Add_pr(FReqHeaders & OutHeaders,const FReportElement & InParams,double InPlayRate)
```

AST · строки 778–784

```
780 Если (InPlayRate != 1.0 && InParams.IsKeyEnabled(EV1Keys::k_pr))
782   Вызывает OutHeaders.Session.Emplace(FString::Printf(TEXT("pr=%s"), *FString::SanitizeFloat(InPlayRate, 0)))
```

<a id="sym-444155"></a>

## Electra::FCMCDHandler::Add_sf

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 786 · function

```
void Electra::FCMCDHandler::Add_sf(FReqHeaders & OutHeaders,const FReportElement & InParams)
```

AST · строки 786–821

```
788 Если (InParams.IsKeyEnabled(EV1Keys::k_sf))
790   Выбор ветви — switch(StreamingFormat)
792     Ветка EStreamingFormat::HLS
794       Вызывает OutHeaders.Session.Emplace(TEXT("sf=h"))
795       Выходит из ближайшего цикла или switch — break;
797     Ветка EStreamingFormat::DASH
799       Вызывает OutHeaders.Session.Emplace(TEXT("sf=d"))
800       Выходит из ближайшего цикла или switch — break;
802     Ветка EStreamingFormat::LowLatencyDASH
804       Если (InParams.Version == 1)
806         Вызывает OutHeaders.Session.Emplace(TEXT("sf=d"))
808       Иначе
810         Вызывает OutHeaders.Session.Emplace(TEXT("sf=ld"))
812       Выходит из ближайшего цикла или switch — break;
814     Ветка default
816       Вызывает unimplemented()
817       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-444156"></a>

## Electra::FCMCDHandler::Add_sid

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 823 · function

```
void Electra::FCMCDHandler::Add_sid(FReqHeaders & OutHeaders,const FReportElement & InParams)
```

AST · строки 823–829

```
825 Если (InParams.IsKeyEnabled(EV1Keys::k_sid) && InParams.SessionID.Len())
827   Вызывает OutHeaders.Session.Emplace(FString::Printf(TEXT("sid=\"%s\""), *InParams.SessionID))
```

<a id="sym-444157"></a>

## Electra::FCMCDHandler::Add_st

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 831 · function

```
void Electra::FCMCDHandler::Add_st(FReqHeaders & OutHeaders,const FReportElement & InParams)
```

AST · строки 831–844

```
833 Если (InParams.IsKeyEnabled(EV1Keys::k_st))
835   Если (StreamType == EStreamType::VOD)
837     Вызывает OutHeaders.Session.Emplace(TEXT("st=v"))
839   Иначе
839     Если (StreamType == EStreamType::Live)
841       Вызывает OutHeaders.Session.Emplace(TEXT("st=l"))
```

<a id="sym-444158"></a>

## Electra::FCMCDHandler::Add_su

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 846 · function

```
void Electra::FCMCDHandler::Add_su(FReqHeaders & OutHeaders,const FReportElement & InParams)
```

AST · строки 846–852

```
848 Если (Vars.bIsStartup && InParams.IsKeyEnabled(EV1Keys::k_su))
850   Вызывает OutHeaders.Request.Emplace(TEXT("su"))
```

<a id="sym-444159"></a>

## Electra::FCMCDHandler::Add_tb

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 854 · function

```
void Electra::FCMCDHandler::Add_tb(FReqHeaders & OutHeaders,const FReportElement & InParams,const FRequestObjectInfo & InObjectInfo)
```

AST · строки 854–863

```
856 Если (InParams.IsKeyEnabled(EV1Keys::k_tb) && InObjectInfo.MediaStreamType.IsSet() && Bandwidths.Contains(InObjectInfo.MediaStreamType.GetValue()))
858   Если (int32 bw = Bandwidths[InObjectInfo.MediaStreamType.GetValue()].Highest)
860     Вызывает OutHeaders.Object.Emplace(FString::Printf(TEXT("tb=%d"), bw / 1000))
```

<a id="sym-444160"></a>

## Electra::FCMCDHandler::Add_v

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 865 · function

```
void Electra::FCMCDHandler::Add_v(FReqHeaders & OutHeaders,const FReportElement & InParams)
```

AST · строки 865–871

```
867 Если (InParams.Version > 1 && InParams.IsKeyEnabled(EV1Keys::k_v))
869   Вызывает OutHeaders.Session.Emplace(FString::Printf(TEXT("v=%d"), InParams.Version))
```

<a id="sym-444161"></a>

## Electra::FCMCDHandler::Add_platform

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 873 · function

```
void Electra::FCMCDHandler::Add_platform(FReqHeaders & OutHeaders,const FReportElement & InParams)
```

AST · строки 873–879

```
875 Если (PlatformKey.Len() && PlatformID.Len())
877   Вызывает OutHeaders.Session.Emplace(FString::Printf(TEXT("%s=\"%s\""), *PlatformKey, *PlatformID))
```

<a id="sym-444162"></a>

## Electra::FCMCDHandler::ReportOpenSource

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 883 · function

```
void Electra::FCMCDHandler::ReportOpenSource(const FString & InURL)
```

AST · строки 883–883

```
883 Пустое тело функции.
```

<a id="sym-444163"></a>

## Electra::FCMCDHandler::ReportReceivedMainPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 884 · function

```
void Electra::FCMCDHandler::ReportReceivedMainPlaylist(const FString & InEffectiveURL)
```

AST · строки 884–884

```
884 Пустое тело функции.
```

<a id="sym-444164"></a>

## Electra::FCMCDHandler::ReportReceivedPlaylists

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 885 · function

```
void Electra::FCMCDHandler::ReportReceivedPlaylists()
```

AST · строки 885–885

```
885 Пустое тело функции.
```

<a id="sym-444165"></a>

## Electra::FCMCDHandler::ReportTracksChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 886 · function

```
void Electra::FCMCDHandler::ReportTracksChanged()
```

AST · строки 886–886

```
886 Пустое тело функции.
```

<a id="sym-444166"></a>

## Electra::FCMCDHandler::ReportPlaylistDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 887 · function

```
void Electra::FCMCDHandler::ReportPlaylistDownload(const Metrics::FPlaylistDownloadStats & InPlaylistDownloadStats)
```

AST · строки 887–887

```
887 Пустое тело функции.
```

<a id="sym-444167"></a>

## Electra::FCMCDHandler::ReportBufferingStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 888 · function

```
void Electra::FCMCDHandler::ReportBufferingStart(Metrics::EBufferingReason InBufferingReason)
```

AST · строки 888–904

```
890 Если (InBufferingReason == Metrics::EBufferingReason::Seeking)
892   Записывает в Vars.bIsStartup значение true
894 Иначе
894   Если (InBufferingReason == Metrics::EBufferingReason::Rebuffering)
896     Записывает в Vars.bIsStartup значение true
898     Объявляет — IPlayerABRLiveControl::FABRBufferStats bsV, bsA;
899     Вызывает PlayerSessionServices->GetPlayerARBControl()->ABRGetStreamBufferStats(bsV, Electra::EStreamType::Video)
900     Вызывает PlayerSessionServices->GetPlayerARBControl()->ABRGetStreamBufferStats(bsA, Electra::EStreamType::Audio)
901     Записывает в Vars.bVideoStarved значение bsV.PlayableContentDuration.GetAsMilliseconds() < 100
902     Записывает в Vars.bAudioStarved значение bsA.PlayableContentDuration.GetAsMilliseconds() < 100
```

<a id="sym-444168"></a>

## Electra::FCMCDHandler::ReportBufferingEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 906 · function

```
void Electra::FCMCDHandler::ReportBufferingEnd(Metrics::EBufferingReason InBufferingReason)
```

Выполняет присваивание Vars.bIsStartup из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 906–910

```
909 Записывает в Vars.bIsStartup значение false
```

<a id="sym-444169"></a>

## Electra::FCMCDHandler::ReportBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 912 · function

```
void Electra::FCMCDHandler::ReportBandwidth(int64 InEffectiveBps,int64 InThroughputBps,double InLatencyInSeconds)
```

AST · строки 912–912

```
912 Пустое тело функции.
```

<a id="sym-444170"></a>

## Electra::FCMCDHandler::ReportBufferUtilization

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 913 · function

```
void Electra::FCMCDHandler::ReportBufferUtilization(const Metrics::FBufferStats & InBufferStats)
```

AST · строки 913–913

```
913 Пустое тело функции.
```

<a id="sym-444171"></a>

## Electra::FCMCDHandler::ReportSegmentDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 914 · function

```
void Electra::FCMCDHandler::ReportSegmentDownload(const Metrics::FSegmentDownloadStats & InSegmentDownloadStats)
```

AST · строки 914–914

```
914 Пустое тело функции.
```

<a id="sym-444172"></a>

## Electra::FCMCDHandler::ReportLicenseKey

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 915 · function

```
void Electra::FCMCDHandler::ReportLicenseKey(const Metrics::FLicenseKeyStats & InLicenseKeyStats)
```

AST · строки 915–915

```
915 Пустое тело функции.
```

<a id="sym-444173"></a>

## Electra::FCMCDHandler::ReportVideoQualityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 916 · function

```
void Electra::FCMCDHandler::ReportVideoQualityChange(int32 InNewBitrate,int32 InPreviousBitrate,bool bInIsDrasticDownswitch)
```

AST · строки 916–916

```
916 Пустое тело функции.
```

<a id="sym-444174"></a>

## Electra::FCMCDHandler::ReportAudioQualityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 917 · function

```
void Electra::FCMCDHandler::ReportAudioQualityChange(int32 InNewBitrate,int32 InPreviousBitrate,bool bInIsDrasticDownswitch)
```

AST · строки 917–917

```
917 Пустое тело функции.
```

<a id="sym-444175"></a>

## Electra::FCMCDHandler::ReportDataAvailabilityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 918 · function

```
void Electra::FCMCDHandler::ReportDataAvailabilityChange(const Metrics::FDataAvailabilityChange & InDataAvailability)
```

AST · строки 918–918

```
918 Пустое тело функции.
```

<a id="sym-444176"></a>

## Electra::FCMCDHandler::ReportDecodingFormatChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 919 · function

```
void Electra::FCMCDHandler::ReportDecodingFormatChange(const FStreamCodecInformation & InNewDecodingFormat)
```

AST · строки 919–919

```
919 Пустое тело функции.
```

<a id="sym-444177"></a>

## Electra::FCMCDHandler::ReportPrerollStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 920 · function

```
void Electra::FCMCDHandler::ReportPrerollStart()
```

AST · строки 920–920

```
920 Пустое тело функции.
```

<a id="sym-444178"></a>

## Electra::FCMCDHandler::ReportPrerollEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 921 · function

```
void Electra::FCMCDHandler::ReportPrerollEnd()
```

AST · строки 921–921

```
921 Пустое тело функции.
```

<a id="sym-444179"></a>

## Electra::FCMCDHandler::ReportPlaybackStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 922 · function

```
void Electra::FCMCDHandler::ReportPlaybackStart()
```

AST · строки 922–922

```
922 Пустое тело функции.
```

<a id="sym-444180"></a>

## Electra::FCMCDHandler::ReportPlaybackPaused

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 923 · function

```
void Electra::FCMCDHandler::ReportPlaybackPaused()
```

AST · строки 923–923

```
923 Пустое тело функции.
```

<a id="sym-444181"></a>

## Electra::FCMCDHandler::ReportPlaybackResumed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 924 · function

```
void Electra::FCMCDHandler::ReportPlaybackResumed()
```

AST · строки 924–924

```
924 Пустое тело функции.
```

<a id="sym-444182"></a>

## Electra::FCMCDHandler::ReportPlaybackEnded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 925 · function

```
void Electra::FCMCDHandler::ReportPlaybackEnded()
```

AST · строки 925–925

```
925 Пустое тело функции.
```

<a id="sym-444183"></a>

## Electra::FCMCDHandler::ReportJumpInPlayPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 926 · function

```
void Electra::FCMCDHandler::ReportJumpInPlayPosition(const FTimeValue & InToNewTime,const FTimeValue & InFromTime,Metrics::ETimeJumpReason InTimejumpReason)
```

AST · строки 926–926

```
926 Пустое тело функции.
```

<a id="sym-444184"></a>

## Electra::FCMCDHandler::ReportPlaybackStopped

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 927 · function

```
void Electra::FCMCDHandler::ReportPlaybackStopped()
```

AST · строки 927–927

```
927 Пустое тело функции.
```

<a id="sym-444185"></a>

## Electra::FCMCDHandler::ReportSeekCompleted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 928 · function

```
void Electra::FCMCDHandler::ReportSeekCompleted()
```

AST · строки 928–928

```
928 Пустое тело функции.
```

<a id="sym-444186"></a>

## Electra::FCMCDHandler::ReportMediaMetadataChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 929 · function

```
void Electra::FCMCDHandler::ReportMediaMetadataChanged(TSharedPtrTS<FMetadataParser> InMetadata)
```

AST · строки 929–929

```
929 Пустое тело функции.
```

<a id="sym-444187"></a>

## Electra::FCMCDHandler::ReportError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 930 · function

```
void Electra::FCMCDHandler::ReportError(const FString & InErrorReason)
```

AST · строки 930–930

```
930 Пустое тело функции.
```

<a id="sym-444188"></a>

## Electra::FCMCDHandler::ReportLogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 931 · function

```
void Electra::FCMCDHandler::ReportLogMessage(IInfoLog::ELevel InLogLevel,const FString & InLogMessage,int64 InPlayerWallclockMilliseconds)
```

AST · строки 931–931

```
931 Пустое тело функции.
```

<a id="sym-444189"></a>

## Electra::FCMCDHandler::ReportVideoFrameStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 932 · function

```
void Electra::FCMCDHandler::ReportVideoFrameStats(const Metrics::FFrameStats & InFrameStats)
```

AST · строки 932–932

```
932 Пустое тело функции.
```

<a id="sym-444190"></a>

## Electra::FCMCDHandler::ReportAudioFrameStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.cpp, строка 933 · function

```
void Electra::FCMCDHandler::ReportAudioFrameStats(const Metrics::FFrameStats & InFrameStats)
```

AST · строки 933–933

```
933 Пустое тело функции.
```

<a id="sym-444191"></a>

## Electra::FCMCDHandler::FCMCDHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 39 · prototype

```
Electra::FCMCDHandler::FCMCDHandler(IPlayerSessionServices * InPlayerSessionServices)
```

[Разбор связанной реализации](symbols-0445.md#sym-444123)

<a id="sym-444192"></a>

## Electra::FCMCDHandler::~FCMCDHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 40 · prototype

```
Electra::FCMCDHandler::~FCMCDHandler()
```

[Разбор связанной реализации](symbols-0445.md#sym-444124)

<a id="sym-444193"></a>

## Electra::FCMCDHandler::IncludeInRequests_Segment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 100 · function

```
const TCHAR * Electra::FCMCDHandler::IncludeInRequests_Segment()
```

Возвращает результат TEXT с аргументами "segment". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает TEXT("segment")
```

<a id="sym-444194"></a>

## Electra::FCMCDHandler::IncludeInRequests_FirstPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 101 · function

```
const TCHAR * Electra::FCMCDHandler::IncludeInRequests_FirstPlaylist()
```

Возвращает результат TEXT с аргументами "firstplaylist". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает TEXT("firstplaylist")
```

<a id="sym-444195"></a>

## Electra::FCMCDHandler::IncludeInRequests_Playlist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 102 · function

```
const TCHAR * Electra::FCMCDHandler::IncludeInRequests_Playlist()
```

Возвращает результат TEXT с аргументами "playlist". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает TEXT("playlist")
```

<a id="sym-444196"></a>

## Electra::FCMCDHandler::IncludeInRequests_Steering

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 103 · function

```
const TCHAR * Electra::FCMCDHandler::IncludeInRequests_Steering()
```

Возвращает результат TEXT с аргументами "steering". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает TEXT("steering")
```

<a id="sym-444197"></a>

## Electra::FCMCDHandler::IncludeInRequests_Other

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 104 · function

```
const TCHAR * Electra::FCMCDHandler::IncludeInRequests_Other()
```

Возвращает результат TEXT с аргументами "other". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает TEXT("other")
```

<a id="sym-444198"></a>

## Electra::FCMCDHandler::IncludeInRequests_DRM

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 105 · function

```
const TCHAR * Electra::FCMCDHandler::IncludeInRequests_DRM()
```

Возвращает результат TEXT с аргументами "drm". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает TEXT("drm")
```

<a id="sym-444199"></a>

## Electra::FCMCDHandler::Key_CmcdArray

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 107 · function

```
const TCHAR * Electra::FCMCDHandler::Key_CmcdArray()
```

Возвращает результат TEXT с аргументами "cmcd". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает TEXT("cmcd")
```

<a id="sym-444200"></a>

## Electra::FCMCDHandler::Key_ContentId

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 108 · function

```
const TCHAR * Electra::FCMCDHandler::Key_ContentId()
```

Возвращает результат TEXT с аргументами "contentID". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает TEXT("contentID")
```

<a id="sym-444201"></a>

## Electra::FCMCDHandler::Key_SessionId

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 109 · function

```
const TCHAR * Electra::FCMCDHandler::Key_SessionId()
```

Возвращает результат TEXT с аргументами "sessionID". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает TEXT("sessionID")
```

<a id="sym-444202"></a>

## Electra::FCMCDHandler::Key_Type

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 110 · function

```
const TCHAR * Electra::FCMCDHandler::Key_Type()
```

Возвращает результат TEXT с аргументами "type". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает TEXT("type")
```

<a id="sym-444203"></a>

## Electra::FCMCDHandler::Key_Version

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 111 · function

```
const TCHAR * Electra::FCMCDHandler::Key_Version()
```

Возвращает результат TEXT с аргументами "v". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает TEXT("v")
```

<a id="sym-444204"></a>

## Electra::FCMCDHandler::Key_IncludeInRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 112 · function

```
const TCHAR * Electra::FCMCDHandler::Key_IncludeInRequests()
```

Возвращает результат TEXT с аргументами "include". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает TEXT("include")
```

<a id="sym-444205"></a>

## Electra::FCMCDHandler::Key_CDNs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 113 · function

```
const TCHAR * Electra::FCMCDHandler::Key_CDNs()
```

Возвращает результат TEXT с аргументами "cdns". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает TEXT("cdns")
```

<a id="sym-444206"></a>

## Electra::FCMCDHandler::Key_Mode

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 114 · function

```
const TCHAR * Electra::FCMCDHandler::Key_Mode()
```

Возвращает результат TEXT с аргументами "mode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает TEXT("mode")
```

<a id="sym-444207"></a>

## Electra::FCMCDHandler::Key_Keys

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 115 · function

```
const TCHAR * Electra::FCMCDHandler::Key_Keys()
```

Возвращает результат TEXT с аргументами "keys". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает TEXT("keys")
```

<a id="sym-444208"></a>

## Electra::FCMCDHandler::IsEnabled

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 121 · prototype

```
bool Electra::FCMCDHandler::IsEnabled()
```

[Разбор связанной реализации](symbols-0445.md#sym-444125)

Комментарий исходника

```
Returns true if CMCD is enabled for this session, false if not.
```

<a id="sym-444209"></a>

## Electra::FCMCDHandler::PeriodicHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 126 · prototype

```
void Electra::FCMCDHandler::PeriodicHandle()
```

[Разбор связанной реализации](symbols-0445.md#sym-444126)

<a id="sym-444210"></a>

## Electra::FCMCDHandler::Initialize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 131 · prototype

```
void Electra::FCMCDHandler::Initialize(const FString & InContentID,const FString & InSessionID,const FString & InConfiguration)
```

[Разбор связанной реализации](symbols-0445.md#sym-444127)

Комментарий исходника

```
Initialize the CMCD handler after creating it.
```

<a id="sym-444211"></a>

## Electra::FCMCDHandler::UseParametersFromPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 140 · prototype

```
bool Electra::FCMCDHandler::UseParametersFromPlaylist()
```

[Разбор связанной реализации](symbols-0445.md#sym-444130)

Комментарий исходника

```
Returns `true` when the initial configuration, either implicitly or by stream format defaults,
allows to use parameters provided by the playlist.
In that case construct a configuration structure from the parameters in the playlist and update
the configuration.
```

<a id="sym-444212"></a>

## Electra::FCMCDHandler::UsePlaylistParametersFromKey

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 147 · prototype

```
FString Electra::FCMCDHandler::UsePlaylistParametersFromKey()
```

[Разбор связанной реализации](symbols-0445.md#sym-444131)

Комментарий исходника

```
If `UseParametersFromPlaylist()` returns `true` and the streaming format does not have a standardized
way of conveying CMCD parameters, see if the playlist has a user data element of the name returned by
this function and if so, assume it contains the CMCD configuration.
```

<a id="sym-444213"></a>

## Electra::FCMCDHandler::UpdateParameters

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 152 · prototype

```
void Electra::FCMCDHandler::UpdateParameters(const FString & InUpdatedConfiguration)
```

[Разбор связанной реализации](symbols-0445.md#sym-444132)

Комментарий исходника

```
Update the initial configuration with this new config.
```

<a id="sym-444214"></a>

## Electra::FCMCDHandler::SetStreamingFormat

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 160 · prototype

```
void Electra::FCMCDHandler::SetStreamingFormat(EStreamingFormat InStreamingFormat)
```

[Разбор связанной реализации](symbols-0445.md#sym-444133)

Комментарий исходника

```
Set the streaming format. This should be done at least once before or after calling `Initialize()`.
If the precise sub-format is only known after loading the playlist, call this method again with the
final determined format.
```

<a id="sym-444215"></a>

## Electra::FCMCDHandler::SetStreamType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 166 · prototype

```
void Electra::FCMCDHandler::SetStreamType(EStreamType InStreamType)
```

[Разбор связанной реализации](symbols-0445.md#sym-444134)

Комментарий исходника

```
Set the stream type. This is not bound to change during playback (but it could, if Live turns into VoD)
and it is simpler to set it once instead of providing it in every `FRequestObjectInfo` (see below).
```

<a id="sym-444216"></a>

## Electra::FCMCDHandler::SetPlayableBitrateRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 172 · prototype

```
void Electra::FCMCDHandler::SetPlayableBitrateRange(Electra::EStreamType InStreamType,int32 InLowestBitrate,int32 InHighestBitrate)
```

[Разбор связанной реализации](symbols-0445.md#sym-444135)

Комментарий исходника

```
Sets the lowest and highest bitrates of a media type this platform is allowed to play.
Used for the `tb` (in v1; and later for v2 `tpb`, `lb`, `tab` and `lab`)
```

<a id="sym-444217"></a>

## Electra::FCMCDHandler::SetupRequestObject

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 245 · prototype

```
void Electra::FCMCDHandler::SetupRequestObject(ERequestType InRequestType,EObjectType InObject,FString & InOutRequestURL,TArray<HTTP::FHTTPHeader> & InOutRequestHeaders,const FString & InCDNId,const FRequestObjectInfo & InObjectInfo)
```

[Разбор связанной реализации](symbols-0445.md#sym-444138)

Комментарий исходника

```
Modifies the request headers or URL of the given request to include the CMCD metrics.
```

<a id="sym-444218"></a>

## Electra::FCMCDHandler::RemoveParamsFromURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 250 · prototype

```
FString Electra::FCMCDHandler::RemoveParamsFromURL(FString InURL)
```

[Разбор связанной реализации](symbols-0445.md#sym-444136)

Комментарий исходника

```
Removes a `CMCD` query parameter from the URL.
```

<a id="sym-444219"></a>

## Electra::FCMCDHandler::ReportOpenSource

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 253 · prototype

```
void Electra::FCMCDHandler::ReportOpenSource(const FString & InURL)
```

[Разбор связанной реализации](symbols-0445.md#sym-444162)

<a id="sym-444220"></a>

## Electra::FCMCDHandler::ReportReceivedMainPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 254 · prototype

```
void Electra::FCMCDHandler::ReportReceivedMainPlaylist(const FString & InEffectiveURL)
```

[Разбор связанной реализации](symbols-0445.md#sym-444163)

<a id="sym-444221"></a>

## Electra::FCMCDHandler::ReportReceivedPlaylists

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 255 · prototype

```
void Electra::FCMCDHandler::ReportReceivedPlaylists()
```

[Разбор связанной реализации](symbols-0445.md#sym-444164)

<a id="sym-444222"></a>

## Electra::FCMCDHandler::ReportTracksChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 256 · prototype

```
void Electra::FCMCDHandler::ReportTracksChanged()
```

[Разбор связанной реализации](symbols-0445.md#sym-444165)

<a id="sym-444223"></a>

## Electra::FCMCDHandler::ReportPlaylistDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 257 · prototype

```
void Electra::FCMCDHandler::ReportPlaylistDownload(const Metrics::FPlaylistDownloadStats & InPlaylistDownloadStats)
```

[Разбор связанной реализации](symbols-0445.md#sym-444166)

<a id="sym-444224"></a>

## Electra::FCMCDHandler::ReportBufferingStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 258 · prototype

```
void Electra::FCMCDHandler::ReportBufferingStart(Metrics::EBufferingReason InBufferingReason)
```

[Разбор связанной реализации](symbols-0445.md#sym-444167)

<a id="sym-444225"></a>

## Electra::FCMCDHandler::ReportBufferingEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 259 · prototype

```
void Electra::FCMCDHandler::ReportBufferingEnd(Metrics::EBufferingReason InBufferingReason)
```

[Разбор связанной реализации](symbols-0445.md#sym-444168)

<a id="sym-444226"></a>

## Electra::FCMCDHandler::ReportBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 260 · prototype

```
void Electra::FCMCDHandler::ReportBandwidth(int64 InEffectiveBps,int64 InThroughputBps,double InLatencyInSeconds)
```

[Разбор связанной реализации](symbols-0445.md#sym-444169)

<a id="sym-444227"></a>

## Electra::FCMCDHandler::ReportBufferUtilization

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 261 · prototype

```
void Electra::FCMCDHandler::ReportBufferUtilization(const Metrics::FBufferStats & InBufferStats)
```

[Разбор связанной реализации](symbols-0445.md#sym-444170)

<a id="sym-444228"></a>

## Electra::FCMCDHandler::ReportSegmentDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 262 · prototype

```
void Electra::FCMCDHandler::ReportSegmentDownload(const Metrics::FSegmentDownloadStats & InSegmentDownloadStats)
```

[Разбор связанной реализации](symbols-0445.md#sym-444171)

<a id="sym-444229"></a>

## Electra::FCMCDHandler::ReportLicenseKey

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 263 · prototype

```
void Electra::FCMCDHandler::ReportLicenseKey(const Metrics::FLicenseKeyStats & InLicenseKeyStats)
```

[Разбор связанной реализации](symbols-0445.md#sym-444172)

<a id="sym-444230"></a>

## Electra::FCMCDHandler::ReportVideoQualityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 264 · prototype

```
void Electra::FCMCDHandler::ReportVideoQualityChange(int32 InNewBitrate,int32 InPreviousBitrate,bool bInIsDrasticDownswitch)
```

[Разбор связанной реализации](symbols-0445.md#sym-444173)

<a id="sym-444231"></a>

## Electra::FCMCDHandler::ReportAudioQualityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 265 · prototype

```
void Electra::FCMCDHandler::ReportAudioQualityChange(int32 InNewBitrate,int32 InPreviousBitrate,bool bInIsDrasticDownswitch)
```

[Разбор связанной реализации](symbols-0445.md#sym-444174)

<a id="sym-444232"></a>

## Electra::FCMCDHandler::ReportDataAvailabilityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 266 · prototype

```
void Electra::FCMCDHandler::ReportDataAvailabilityChange(const Metrics::FDataAvailabilityChange & InDataAvailability)
```

[Разбор связанной реализации](symbols-0445.md#sym-444175)

<a id="sym-444233"></a>

## Electra::FCMCDHandler::ReportDecodingFormatChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 267 · prototype

```
void Electra::FCMCDHandler::ReportDecodingFormatChange(const FStreamCodecInformation & InNewDecodingFormat)
```

[Разбор связанной реализации](symbols-0445.md#sym-444176)

<a id="sym-444234"></a>

## Electra::FCMCDHandler::ReportPrerollStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 268 · prototype

```
void Electra::FCMCDHandler::ReportPrerollStart()
```

[Разбор связанной реализации](symbols-0445.md#sym-444177)

<a id="sym-444235"></a>

## Electra::FCMCDHandler::ReportPrerollEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 269 · prototype

```
void Electra::FCMCDHandler::ReportPrerollEnd()
```

[Разбор связанной реализации](symbols-0445.md#sym-444178)

<a id="sym-444236"></a>

## Electra::FCMCDHandler::ReportPlaybackStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 270 · prototype

```
void Electra::FCMCDHandler::ReportPlaybackStart()
```

[Разбор связанной реализации](symbols-0445.md#sym-444179)

<a id="sym-444237"></a>

## Electra::FCMCDHandler::ReportPlaybackPaused

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 271 · prototype

```
void Electra::FCMCDHandler::ReportPlaybackPaused()
```

[Разбор связанной реализации](symbols-0445.md#sym-444180)

<a id="sym-444238"></a>

## Electra::FCMCDHandler::ReportPlaybackResumed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 272 · prototype

```
void Electra::FCMCDHandler::ReportPlaybackResumed()
```

[Разбор связанной реализации](symbols-0445.md#sym-444181)

<a id="sym-444239"></a>

## Electra::FCMCDHandler::ReportPlaybackEnded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 273 · prototype

```
void Electra::FCMCDHandler::ReportPlaybackEnded()
```

[Разбор связанной реализации](symbols-0445.md#sym-444182)

<a id="sym-444240"></a>

## Electra::FCMCDHandler::ReportJumpInPlayPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 274 · prototype

```
void Electra::FCMCDHandler::ReportJumpInPlayPosition(const FTimeValue & InToNewTime,const FTimeValue & InFromTime,Metrics::ETimeJumpReason InTimejumpReason)
```

[Разбор связанной реализации](symbols-0445.md#sym-444183)

<a id="sym-444241"></a>

## Electra::FCMCDHandler::ReportPlaybackStopped

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 275 · prototype

```
void Electra::FCMCDHandler::ReportPlaybackStopped()
```

[Разбор связанной реализации](symbols-0445.md#sym-444184)

<a id="sym-444242"></a>

## Electra::FCMCDHandler::ReportSeekCompleted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 276 · prototype

```
void Electra::FCMCDHandler::ReportSeekCompleted()
```

[Разбор связанной реализации](symbols-0445.md#sym-444185)

<a id="sym-444243"></a>

## Electra::FCMCDHandler::ReportMediaMetadataChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 277 · prototype

```
void Electra::FCMCDHandler::ReportMediaMetadataChanged(TSharedPtrTS<FMetadataParser> InMetadata)
```

[Разбор связанной реализации](symbols-0445.md#sym-444186)

<a id="sym-444244"></a>

## Electra::FCMCDHandler::ReportError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 278 · prototype

```
void Electra::FCMCDHandler::ReportError(const FString & InErrorReason)
```

[Разбор связанной реализации](symbols-0445.md#sym-444187)

<a id="sym-444245"></a>

## Electra::FCMCDHandler::ReportLogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 279 · prototype

```
void Electra::FCMCDHandler::ReportLogMessage(IInfoLog::ELevel InLogLevel,const FString & InLogMessage,int64 InPlayerWallclockMilliseconds)
```

[Разбор связанной реализации](symbols-0445.md#sym-444188)

<a id="sym-444246"></a>

## Electra::FCMCDHandler::ReportVideoFrameStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 280 · prototype

```
void Electra::FCMCDHandler::ReportVideoFrameStats(const Metrics::FFrameStats & InFrameStats)
```

[Разбор связанной реализации](symbols-0445.md#sym-444189)

<a id="sym-444247"></a>

## Electra::FCMCDHandler::ReportAudioFrameStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 281 · prototype

```
void Electra::FCMCDHandler::ReportAudioFrameStats(const Metrics::FFrameStats & InFrameStats)
```

[Разбор связанной реализации](symbols-0445.md#sym-444190)

<a id="sym-444248"></a>

## Electra::FCMCDHandler::FReportElement::EnableKey

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 330 · function

```
void Electra::FCMCDHandler::FReportElement::EnableKey(EV1Keys InKey)
```

AST · строки 330–333

```
332 Обновляет EnabledKeys операцией |= с 1 << (int32)InKey
```

<a id="sym-444249"></a>

## Electra::FCMCDHandler::FReportElement::DisableKey

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 334 · function

```
void Electra::FCMCDHandler::FReportElement::DisableKey(EV1Keys InKey)
```

AST · строки 334–337

```
336 Обновляет EnabledKeys операцией &= с ~(1 << (int32)InKey)
```

<a id="sym-444250"></a>

## Electra::FCMCDHandler::FReportElement::IsKeyEnabled

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 338 · function

```
bool Electra::FCMCDHandler::FReportElement::IsKeyEnabled(EV1Keys InKey) const
```

AST · строки 338–341

```
340 Возвращает !!(EnabledKeys & (1 << (int32)InKey))
```

<a id="sym-444251"></a>

## Electra::FCMCDHandler::FReportElement::EnableRequestType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 343 · function

```
void Electra::FCMCDHandler::FReportElement::EnableRequestType(ERequestType InType)
```

AST · строки 343–346

```
345 Обновляет EnabledRequestTypes операцией |= с 1 << (int32)InType
```

<a id="sym-444252"></a>

## Electra::FCMCDHandler::FReportElement::DisableRequestType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 347 · function

```
void Electra::FCMCDHandler::FReportElement::DisableRequestType(ERequestType InType)
```

AST · строки 347–350

```
349 Обновляет EnabledRequestTypes операцией &= с ~(1 << (int32)InType)
```

<a id="sym-444253"></a>

## Electra::FCMCDHandler::FReportElement::IsRequestTypeEnabled

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 351 · function

```
bool Electra::FCMCDHandler::FReportElement::IsRequestTypeEnabled(ERequestType InType) const
```

AST · строки 351–354

```
353 Возвращает !!(EnabledRequestTypes & (1 << (int32)InType))
```

<a id="sym-444254"></a>

## Electra::FCMCDHandler::GetOT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 393 · prototype

```
const TCHAR * Electra::FCMCDHandler::GetOT(EObjectType InObject)
```

[Разбор связанной реализации](symbols-0445.md#sym-444145)

<a id="sym-444255"></a>

## Electra::FCMCDHandler::InitializeInternal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 400 · prototype

```
bool Electra::FCMCDHandler::InitializeInternal(EInitFrom InInitFrom,const FString & InConfiguration)
```

[Разбор связанной реализации](symbols-0445.md#sym-444128)

<a id="sym-444256"></a>

## Electra::FCMCDHandler::ApplyManifestOrPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 402 · prototype

```
void Electra::FCMCDHandler::ApplyManifestOrPlaylist(FReqHeaders & OutHeaders,const FReportElement & InParams,const FRequestObjectInfo & InObjectInfo)
```

[Разбор связанной реализации](symbols-0445.md#sym-444141)

<a id="sym-444257"></a>

## Electra::FCMCDHandler::ApplyGeneric

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 403 · prototype

```
void Electra::FCMCDHandler::ApplyGeneric(FReqHeaders & OutHeaders,const FReportElement & InParams,const FRequestObjectInfo & InObjectInfo)
```

[Разбор связанной реализации](symbols-0445.md#sym-444142)

<a id="sym-444258"></a>

## Electra::FCMCDHandler::ApplyInitSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 404 · prototype

```
void Electra::FCMCDHandler::ApplyInitSegment(FReqHeaders & OutHeaders,const FReportElement & InParams,const FRequestObjectInfo & InObjectInfo)
```

[Разбор связанной реализации](symbols-0445.md#sym-444143)

<a id="sym-444259"></a>

## Electra::FCMCDHandler::ApplyMediaSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 405 · prototype

```
void Electra::FCMCDHandler::ApplyMediaSegment(FReqHeaders & OutHeaders,EObjectType InObject,const FReportElement & InParams,const FRequestObjectInfo & InObjectInfo,const FURL_RFC3986 & InRequestHost)
```

[Разбор связанной реализации](symbols-0445.md#sym-444144)

<a id="sym-444260"></a>

## Electra::FCMCDHandler::ApplyReport

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 407 · prototype

```
void Electra::FCMCDHandler::ApplyReport(FURL_RFC3986 & InOutRequestHost,const FReportElement & InParams,ERequestType InRequestType,EObjectType InObject,FString & InOutRequestURL,TArray<HTTP::FHTTPHeader> & InOutRequestHeaders,const FRequestObjectInfo & InObjectInfo)
```

[Разбор связанной реализации](symbols-0445.md#sym-444139)

<a id="sym-444261"></a>

## Electra::FCMCDHandler::Add_br

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 409 · prototype

```
void Electra::FCMCDHandler::Add_br(FReqHeaders & OutHeaders,const FReportElement & InParams,const FRequestObjectInfo & InObjectInfo)
```

[Разбор связанной реализации](symbols-0445.md#sym-444146)

<a id="sym-444262"></a>

## Electra::FCMCDHandler::Add_bl

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 410 · prototype

```
void Electra::FCMCDHandler::Add_bl(FReqHeaders & OutHeaders,const FReportElement & InParams,int32 InBufferLength)
```

[Разбор связанной реализации](symbols-0445.md#sym-444147)

<a id="sym-444263"></a>

## Electra::FCMCDHandler::Add_bs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 411 · prototype

```
void Electra::FCMCDHandler::Add_bs(FReqHeaders & OutHeaders,EObjectType InObject,const FReportElement & InParams)
```

[Разбор связанной реализации](symbols-0445.md#sym-444148)

<a id="sym-444264"></a>

## Electra::FCMCDHandler::Add_cid

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 412 · prototype

```
void Electra::FCMCDHandler::Add_cid(FReqHeaders & OutHeaders,const FReportElement & InParams)
```

[Разбор связанной реализации](symbols-0445.md#sym-444149)

<a id="sym-444265"></a>

## Electra::FCMCDHandler::Add_d

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 413 · prototype

```
void Electra::FCMCDHandler::Add_d(FReqHeaders & OutHeaders,const FReportElement & InParams,const FRequestObjectInfo & InObjectInfo)
```

[Разбор связанной реализации](symbols-0445.md#sym-444150)

<a id="sym-444266"></a>

## Electra::FCMCDHandler::Add_mtp

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 415 · prototype

```
void Electra::FCMCDHandler::Add_mtp(FReqHeaders & OutHeaders,const FReportElement & InParams,int32 InMeasuredThroughput)
```

[Разбор связанной реализации](symbols-0445.md#sym-444151)

Комментарий исходника

```
void Add_dl(FReqHeaders& OutHeaders, const FReportElement& InParams, const FRequestObjectInfo& InObjectInfo);
```

<a id="sym-444267"></a>

## Electra::FCMCDHandler::Add_nornrr

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 416 · prototype

```
void Electra::FCMCDHandler::Add_nornrr(FReqHeaders & OutHeaders,const FURL_RFC3986 & InRequestHost,const FReportElement & InParams,const FRequestObjectInfo & InObjectInfo)
```

[Разбор связанной реализации](symbols-0445.md#sym-444152)

<a id="sym-444268"></a>

## Electra::FCMCDHandler::Add_ot

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 417 · prototype

```
void Electra::FCMCDHandler::Add_ot(FReqHeaders & OutHeaders,const FReportElement & InParams,const TCHAR * InOT)
```

[Разбор связанной реализации](symbols-0445.md#sym-444153)

<a id="sym-444269"></a>

## Electra::FCMCDHandler::Add_pr

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 418 · prototype

```
void Electra::FCMCDHandler::Add_pr(FReqHeaders & OutHeaders,const FReportElement & InParams,double InPlayRate)
```

[Разбор связанной реализации](symbols-0445.md#sym-444154)

<a id="sym-444270"></a>

## Electra::FCMCDHandler::Add_sf

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 420 · prototype

```
void Electra::FCMCDHandler::Add_sf(FReqHeaders & OutHeaders,const FReportElement & InParams)
```

[Разбор связанной реализации](symbols-0445.md#sym-444155)

Комментарий исходника

```
void Add_rtp(FReqHeaders& OutHeaders, const FReportElement& InParams, const FRequestObjectInfo& InObjectInfo);
```

<a id="sym-444271"></a>

## Electra::FCMCDHandler::Add_sid

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 421 · prototype

```
void Electra::FCMCDHandler::Add_sid(FReqHeaders & OutHeaders,const FReportElement & InParams)
```

[Разбор связанной реализации](symbols-0445.md#sym-444156)

<a id="sym-444272"></a>

## Electra::FCMCDHandler::Add_st

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 422 · prototype

```
void Electra::FCMCDHandler::Add_st(FReqHeaders & OutHeaders,const FReportElement & InParams)
```

[Разбор связанной реализации](symbols-0445.md#sym-444157)

<a id="sym-444273"></a>

## Electra::FCMCDHandler::Add_su

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 423 · prototype

```
void Electra::FCMCDHandler::Add_su(FReqHeaders & OutHeaders,const FReportElement & InParams)
```

[Разбор связанной реализации](symbols-0445.md#sym-444158)

<a id="sym-444274"></a>

## Electra::FCMCDHandler::Add_tb

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 424 · prototype

```
void Electra::FCMCDHandler::Add_tb(FReqHeaders & OutHeaders,const FReportElement & InParams,const FRequestObjectInfo & InObjectInfo)
```

[Разбор связанной реализации](symbols-0445.md#sym-444159)

<a id="sym-444275"></a>

## Electra::FCMCDHandler::Add_v

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 425 · prototype

```
void Electra::FCMCDHandler::Add_v(FReqHeaders & OutHeaders,const FReportElement & InParams)
```

[Разбор связанной реализации](symbols-0445.md#sym-444160)

<a id="sym-444276"></a>

## Electra::FCMCDHandler::Add_platform

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/CMCDHandler.h, строка 426 · prototype

```
void Electra::FCMCDHandler::Add_platform(FReqHeaders & OutHeaders,const FReportElement & InParams)
```

[Разбор связанной реализации](symbols-0445.md#sym-444161)

<a id="sym-444277"></a>

## Electra::FContentSteeringHandler::FContentSteeringHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 32 · function

```
Electra::FContentSteeringHandler::FContentSteeringHandler(IPlayerSessionServices * InPlayerSessionServices)
```

AST · строки 32–36

```
33 Инициализирует — : RandomStream((int32)FPlatformTime::Cycles()) , PlayerSessionService(InPlayerSessionServices)
35 Пустое тело функции.
```

<a id="sym-444278"></a>

## Electra::FContentSteeringHandler::~FContentSteeringHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 39 · function

```
Electra::FContentSteeringHandler::~FContentSteeringHandler()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-444279"></a>

## Electra::FContentSteeringHandler::IsValidPathway

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 44 · function

```
bool Electra::FContentSteeringHandler::IsValidPathway(const FString & InPathway) const
```

AST · строки 44–57

```
46 Цикл — for(StringHelpers::FStringIterator It(InPathway); It; ++It)
48   Если (!((*It >= TCHAR('a') && *It <= TCHAR('z')) || (*It >= TCHAR('A') && *It <= TCHAR('Z')) || (*It >= TCHAR('0') && *It <= TCHAR('9')) || *It == TCHAR('.') || *It == TCHAR('-') || *It == TCHAR('_')))
53     Возвращает false
56 Возвращает true
```

<a id="sym-444280"></a>

## Electra::FContentSteeringHandler::InitialSetup

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 61 · function

```
bool Electra::FContentSteeringHandler::InitialSetup(FContentSteeringHandler::EStreamingProtocol InStreamProtocol,const FContentSteeringHandler::FInitialParams & InInitialParams)
```

AST · строки 61–190

```
63 Если (bIsSetup)
65   Возвращает false
67 Объявляет — FScopeLock lock(&Lock);
68 Записывает в bIsSetup значение true
69 Записывает в StreamingProtocol значение InStreamProtocol
70 Записывает в InitialParams значение InInitialParams
82 Вызывает InitialParams.InitialDefaultCDN.ParseIntoArrayWS(CurrentCDNPriorities, TEXT(","), true)
83 Если (!InitialParams.bAllowAnyPathwayNames)
85   Перебор — for(auto& It : CurrentCDNPriorities)
87     Если (!IsValidPathway(It))
89       Вызывает UE_LOGF(LogElectraPlayer, Error, "Invalid initial pathway name \"%ls\"", *It)
90       Возвращает false
94 Если (InitialParams.CustomFirstCDNPrioritization.Len())
106   Объявляет — TArray<FString> OptionParts;
107   Вызывает InitialParams.CustomFirstCDNPrioritization.ParseIntoArray(OptionParts, TEXT(";"), true)
108   Если (OptionParts.IsEmpty())
110     Вызывает UE_LOGF(LogElectraPlayer, Error, "Invalid custom initial CDN selection parameters")
111     Возвращает false
113   Объявляет — TArray<FString> CDNChoices;
114   Вызывает OptionParts[0].ParseIntoArray(CDNChoices, TEXT(","), true)
115   Если (CDNChoices.IsEmpty())
117     Вызывает UE_LOGF(LogElectraPlayer, Error, "Invalid custom initial CDN selection parameters")
118     Возвращает false
120   Вызывает OptionParts.RemoveAt(0)
121   Объявляет — int32 TotalProbability = 0;
122   Объявляет — TArray<FInitialCDNChoice> InitialCustomCDNChoices;
123   Цикл — for(int32 i=0; i<CDNChoices.Num(); ++i)
125     Объявляет — TArray<FString> kv;
126     Вызывает CDNChoices[i].ParseIntoArray(kv, TEXT("="), true)
127     Если (kv.Num() != 2)
129       Вызывает UE_LOGF(LogElectraPlayer, Error, "Invalid custom initial CDN selection parameters")
130       Возвращает false
132     Объявляет — int32 prb=-1;
133     Вызывает LexFromString(prb, *kv[1])
134     Если (prb <= 0 || !IsValidPathway(kv[0]))
136       Вызывает UE_LOGF(LogElectraPlayer, Error, "Invalid custom initial CDN selection parameters")
137       Возвращает false
139     Вызывает InitialCustomCDNChoices.Emplace(FInitialCDNChoice({kv[0], prb}))
140     Обновляет TotalProbability операцией += с prb
143   Объявляет — FString InitiallyChosenCDN;
144   Объявляет — int32 DiceRoll = RandomStream.RandRange(0, TotalProbability-1);
145   Цикл — for(int32 i=0,s=0; i<InitialCustomCDNChoices.Num(); ++i)
147     Обновляет s операцией += с InitialCustomCDNChoices[i].Probability
148     Если (DiceRoll < s)
150       Записывает в InitiallyChosenCDN значение InitialCustomCDNChoices[i].CDN
151       Выходит из ближайшего цикла или switch — break;
154   Вызывает check(InitiallyChosenCDN.Len())
156   Записывает в bIsInitiallyChosenCDNLocked значение OptionParts.Contains(TEXT("locked"))
159   Вызывает CurrentCDNPriorities.Remove(InitiallyChosenCDN)
160   Вызывает CurrentCDNPriorities.Insert(InitiallyChosenCDN, 0)
161   Записывает в CurrentlyChosenDVBCDNForType[0] значение CurrentlyChosenDVBCDNForType[1] = InitiallyChosenCDN
163 Иначе
163   Если (StreamingProtocol == EStreamingProtocol::DASH && !InitialParams.bUseDVBPriorities && CurrentCDNPriorities.Num())
167     Записывает в CurrentlyChosenDVBCDNForType[0] значение CurrentlyChosenDVBCDNForType[1] = CurrentCDNPriorities[0]
169 Вызывает RebuildAvailableCDNList()
170 Записывает в bIsConfigured значение true
173 Если (StreamingProtocol == EStreamingProtocol::DASH || StreamingProtocol == EStreamingProtocol::HLS)
175   Записывает в bNewManifestNeeded значение InitialParams.bHasContentSteering && InitialParams.bQueryBeforeStart
176   Записывает в bDoFirstUpdateOnStableBuffer значение InitialParams.bHasContentSteering && !InitialParams.bQueryBeforeStart
177   Если (InitialParams.FirstSteeringURL.Len())
179     Объявляет — FURL_RFC3986 ru;
180     Если (ru.Parse(InitialParams.FirstSteeringURL))
182       Вызывает ru.ResolveAgainst(InitialParams.RootDocumentURL)
183       Записывает в NextServerRequestURL значение ru.Get(true, false)
186   Записывает в ProxyURL значение InitialParams.ProxyURL
189 Возвращает true
```

<a id="sym-444281"></a>

## Electra::FContentSteeringHandler::GetCurrentRequestID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 194 · function

```
int64 Electra::FContentSteeringHandler::GetCurrentRequestID()
```

AST · строки 194–198

```
196 Объявляет — FScopeLock lock(&Lock);
197 Возвращает SteeringRequestID
```

<a id="sym-444282"></a>

## Electra::FContentSteeringHandler::NeedToObtainNewSteeringManifestNow

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 200 · function

```
bool Electra::FContentSteeringHandler::NeedToObtainNewSteeringManifestNow()
```

AST · строки 200–204

```
202 Объявляет — FScopeLock lock(&Lock);
203 Возвращает bNewManifestNeeded && !bManifestRequestIsPending
```

<a id="sym-444283"></a>

## Electra::FContentSteeringHandler::GetBaseSteeringServerRequestURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 206 · function

```
FString Electra::FContentSteeringHandler::GetBaseSteeringServerRequestURL()
```

AST · строки 206–210

```
208 Объявляет — FScopeLock lock(&Lock);
209 Возвращает NextServerRequestURL
```

<a id="sym-444284"></a>

## Electra::FContentSteeringHandler::GetFinalSteeringServerRequestURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 212 · function

```
FString Electra::FContentSteeringHandler::GetFinalSteeringServerRequestURL(const FString & InBaseURL)
```

AST · строки 212–313

```
214 Объявляет — FScopeLock lock(&Lock);
215 Если (InBaseURL.IsEmpty() || InBaseURL.StartsWith(TEXT("data:")))
217   Возвращает InBaseURL
219 Объявляет — FString Url(InBaseURL);
221 Если (ProxyURL.Len())
228   Объявляет — FURL_RFC3986 pu;
229   Если (pu.Parse(ProxyURL))
233     Объявляет — FString encu;
234     Если (FURL_RFC3986::UrlEncode(encu, Url, FString()))
236       Вызывает pu.AddOrUpdateQueryParams(FString::Printf(TEXT("url=%s"), *encu))
237       Записывает в Url значение pu.Get(true, false)
243 Объявляет — FURL_RFC3986 su;
244 Если (!su.Parse(Url))
246   Возвращает FString()
249 Объявляет — FString SteeringParams;
251 Если (bIsFirstSteeringRequest)
255   Если (StreamingProtocol == EStreamingProtocol::DASH)
259   Иначе
259     Если (StreamingProtocol == EStreamingProtocol::HLS)
261       Объявляет — FString pw(CurrentlySelectedHLSPathway);
262       Если (pw.IsEmpty() && CurrentCDNPriorities.Num())
264         Записывает в pw значение CurrentCDNPriorities[0]
266       Записывает в SteeringParams значение FString::Printf(TEXT("%s=\"%s\""), _HLS_pathway, *pw)
269 Иначе
271   Если (StreamingProtocol == EStreamingProtocol::DASH)
273     Объявляет — FString pw, tp;
274     Цикл — for(int32 i=0; i<ReferencedCDNsSinceLastUpdate.Num(); ++i)
276       Если (i)
278         Вызывает pw.Append(TEXT(","))
279         Вызывает tp.Append(TEXT(","))
281       Вызывает pw.Append(ReferencedCDNsSinceLastUpdate[i])
282       Объявляет — int64 bw = ObservedBandwidths.Contains(ReferencedCDNsSinceLastUpdate[i]) ? ObservedBandwidths[ReferencedCDNsSinceLastUpdate[i]].Bandwidth.GetSMA() : 0;
283       Вызывает tp.Append(FString::Printf(TEXT("%lld"), (long long int)bw))
285     Если (pw.Len())
287       Записывает в SteeringParams значение FString::Printf(TEXT("%s=\"%s\"&%s=%s"), _DASH_pathway, *pw, _DASH_throughput, *tp)
290   Иначе
290     Если (StreamingProtocol == EStreamingProtocol::HLS)
292       Объявляет — int64 bw = ObservedBandwidths.Contains(CurrentlySelectedHLSPathway) ? ObservedBandwidths[CurrentlySelectedHLSPathway].Bandwidth.GetSMA() : 0;
293       Если (bw > 0)
295         Записывает в SteeringParams значение FString::Printf(TEXT("%s=\"%s\"&%s=%lld"), _HLS_pathway, *CurrentlySelectedHLSPathway, _HLS_throughput, (long long int)bw)
297       Иначе
299         Записывает в SteeringParams значение FString::Printf(TEXT("%s=\"%s\""), _HLS_pathway, *CurrentlySelectedHLSPathway)
303   Если (SteeringParams.Len())
305     Объявляет — FString esc;
306     Вызывает FURL_RFC3986::UrlEncode(esc, SteeringParams, FURL_RFC3986::GetUrlEncodeSubDelimsChars())
307     Записывает в SteeringParams значение MoveTemp(esc)
310 Вызывает su.AddOrUpdateQueryParams(SteeringParams)
311 Записывает в Url значение su.Get(true, false)
312 Возвращает Url
```

<a id="sym-444285"></a>

## Electra::FContentSteeringHandler::SetSteeringServerRequestIsPending

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 316 · function

```
void Electra::FContentSteeringHandler::SetSteeringServerRequestIsPending()
```

AST · строки 316–322

```
318 Объявляет — FScopeLock lock(&Lock);
319 Записывает в bManifestRequestIsPending значение true
320 Записывает в bDoFirstUpdateOnStableBuffer значение false
321 Записывает в bNewManifestNeeded значение false
```

<a id="sym-444286"></a>

## Electra::FContentSteeringHandler::UpdateWithSteeringServerResponse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 324 · function

```
void Electra::FContentSteeringHandler::UpdateWithSteeringServerResponse(const FString & InResponse,int32 InHTTPStatusCode,const TArray<HTTP::FHTTPHeader> & InResponseHeaders)
```

AST · строки 324–564

```
326 Объявляет — FScopeLock lock(&Lock);
327 Записывает в bManifestRequestIsPending значение false
329 Если (!InResponse.IsEmpty() && InHTTPStatusCode == 200)
331   Объявляет — TSharedPtr<FJsonObject> SteerParams;
332   Объявляет — bool bStopAllUpdates = false;
333   Объявляет — bool bIsValid = FJsonSerializer::Deserialize(TJsonReaderFactory<>::Create(InResponse), SteerParams);
334   Если (bIsValid)
336     Объявляет — int32 VERSION = 0;
337     Объявляет — int32 TTL = kDefaultTTL;
338     Если (!SteerParams->TryGetNumberField(TEXT("VERSION"), VERSION))
340       Вызывает UE_LOGF(LogElectraPlayer, Error, "Steering manifest is missing mandatory VERSION field")
341       Записывает в bIsValid значение false
343     Если (VERSION == 1)
345       Если (!SteerParams->TryGetNumberField(TEXT("TTL"), TTL))
347         Вызывает UE_LOGF(LogElectraPlayer, Error, "Steering manifest is missing mandatory TTL field")
350         Если (StreamingProtocol != EStreamingProtocol::DASH)
352           Записывает в bIsValid значение false
355       Если (TTL > 0)
357         Записывает в LastTTL значение TTL
358         Записывает в TimeForNextUpdate значение PlayerSessionService->GetSynchronizedUTCTime()->GetTime() + FTimeValue((double)TTL, 0)
360       Иначе
362         Вызывает UE_LOGF(LogElectraPlayer, Error, "Steering manifest has bad TTL field of %d seconds", TTL)
363         Записывает в bIsValid значение false
366       Объявляет — FString RELOAD_URI;
367       Вызывает SteerParams->TryGetStringField(TEXT("RELOAD-URI"), RELOAD_URI)
370       Если (!RELOAD_URI.IsEmpty())
373         Если (ProxyURL.IsEmpty())
375           Объявляет — FURL_RFC3986 ru;
376           Если (ru.Parse(RELOAD_URI))
378             Вызывает ru.ResolveAgainst(NextServerRequestURL)
379             Записывает в NextServerRequestURL значение ru.Get(true, false)
383         Иначе
385           Записывает в ProxyURL значение RELOAD_URI
389       Объявляет — const TArray<TSharedPtr<FJsonValue>>* PATHWAY_PRIORITIES = nullptr;
392       Если ((SteerParams->TryGetArrayField(TEXT("PATHWAY-PRIORITY"), PATHWAY_PRIORITIES)) || (StreamingProtocol == EStreamingProtocol::DASH && SteerParams->TryGetArrayField(TEXT("SERVICE-LOCATION-PRIORITY"), PATHWAY_PRIORITIES)))
395         Объявляет — TArray<FString> NewPriorities;
396         Перебор — for(auto& pwpri : *PATHWAY_PRIORITIES)
398           Объявляет — FString pw;
399           Если (pwpri->TryGetString(pw))
401             Вызывает NewPriorities.Emplace(MoveTemp(pw))
405         Если (NewPriorities.Num())
407           Записывает в CurrentCDNPriorities значение MoveTemp(NewPriorities)
411       Иначе
411         Если (StreamingProtocol == EStreamingProtocol::HLS)
413           Вызывает UE_LOGF(LogElectraPlayer, Error, "Steering manifest is missing mandatory PATHWAY-PRIORITY field")
414           Записывает в bIsValid значение false
417       Объявляет — const TArray<TSharedPtr<FJsonValue>>* PATHWAY_CLONES = nullptr;
419       Если (SteerParams->TryGetArrayField(TEXT("PATHWAY-CLONES"), PATHWAY_CLONES))
421         Перебор — for(auto& pwclnv : *PATHWAY_CLONES)
423           Объявляет — const TSharedPtr<FJsonObject>* pwcln;
424           Если (!pwclnv->TryGetObject(pwcln))
426             Вызывает UE_LOGF(LogElectraPlayer, Error, "Steering manifest PATHWAY-CLONES array element is not an object")
427             Записывает в bIsValid значение false
428             Переходит к следующей итерации — continue;
431           Объявляет — FPathwayCloneEntry CloneEntry;
433           Если (!(*pwcln)->TryGetStringField(TEXT("BASE-ID"), CloneEntry.BaseId))
435             Вызывает UE_LOGF(LogElectraPlayer, Error, "Steering manifest is missing mandatory BASE-ID field in PATHWAY-CLONES")
436             Записывает в bIsValid значение false
437             Переходит к следующей итерации — continue;
439           Если (!(*pwcln)->TryGetStringField(TEXT("ID"), CloneEntry.Id))
441             Вызывает UE_LOGF(LogElectraPlayer, Error, "Steering manifest is missing mandatory ID field in PATHWAY-CLONES")
442             Записывает в bIsValid значение false
443             Переходит к следующей итерации — continue;
445           Объявляет — const TSharedPtr<FJsonObject>* URI_REPLACEMENT;
446           Если (!(*pwcln)->TryGetObjectField(TEXT("URI-REPLACEMENT"), URI_REPLACEMENT))
448             Вызывает UE_LOGF(LogElectraPlayer, Error, "Steering manifest is missing mandatory URI-REPLACEMENT field in PATHWAY-CLONES")
449             Записывает в bIsValid значение false
450             Переходит к следующей итерации — continue;
453           Вызывает (*URI_REPLACEMENT)->TryGetStringField(TEXT("HOST"), CloneEntry.Host)
455           Объявляет — const TSharedPtr<FJsonObject>* PARAMS;
456           Если ((*URI_REPLACEMENT)->TryGetObjectField(TEXT("PARAMS"), PARAMS))
458             Перебор — for(auto& qp : (*PARAMS)->Values)
460               Объявляет — FString v;
461               Если (qp.Value->TryGetString(v))
463                 Операция — FURL_RFC3986::FQueryParam& qpv(CloneEntry.Params.Emplace_GetRef())
464                 Записывает в qpv.Name значение qp.Key
465                 Записывает в qpv.Value значение v
470           Объявляет — const TSharedPtr<FJsonObject>* PER_VARIANT_URIS;
471           Если ((*URI_REPLACEMENT)->TryGetObjectField(TEXT("PER-VARIANT-URIS"), PER_VARIANT_URIS))
473             Перебор — for(auto& pvu : (*PER_VARIANT_URIS)->Values)
475               Объявляет — FString v;
476               Если (pvu.Value->TryGetString(v))
478                 Вызывает CloneEntry.PerVariantURIs.Emplace(pvu.Key, v)
483           Объявляет — const TSharedPtr<FJsonObject>* PER_RENDITION_URIS;
484           Если ((*URI_REPLACEMENT)->TryGetObjectField(TEXT("PER-RENDITION-URIS"), PER_RENDITION_URIS))
486             Перебор — for(auto& pvu : (*PER_RENDITION_URIS)->Values)
488               Объявляет — FString v;
489               Если (pvu.Value->TryGetString(v))
491                 Вызывает CloneEntry.PerRenditionURIs.Emplace(pvu.Key, v)
496           Вызывает CurrentCloneEntries.RemoveAll([that=CloneEntry.Id](const FPathwayCloneEntry& InClone){return InClone.Id.Equals(that);})
498           Если (!AlreadyClonePathways.Contains(CloneEntry.Id))
500             Вызывает CurrentCloneEntries.Emplace(MoveTemp(CloneEntry))
505       Вызывает RebuildAvailableCDNList()
507     Иначе
509       Если (VERSION > 1)
511         Вызывает UE_LOGF(LogElectraPlayer, Error, "Steering manifest VERSION %d is not yet understood", VERSION)
513       Записывает в bIsValid значение false
514       Записывает в bStopAllUpdates значение false
518   Если (bStopAllUpdates)
520     Вызывает TimeForNextUpdate.SetToPositiveInfinity()
522   Записывает в bIsFirstSteeringRequest значение false
523   Операция — ++SteeringRequestID
524   Записывает в bNeedUpdateOfReferencedList значение true
527 Иначе
527   Если (InHTTPStatusCode == 410)
529     Вызывает TimeForNextUpdate.SetToPositiveInfinity()
532   Иначе
532     Если (InHTTPStatusCode == 429)
534       Объявляет — int32 TryAgainAfterSeconds = -1;
536       Перебор — for(auto& hdr : InResponseHeaders)
539         Если (hdr.Header.Equals(TEXT("Retry-After"), ESearchCase::IgnoreCase))
543           Объявляет — int32 Delay = -1;
544           Вызывает LexFromString(Delay, *hdr.Value)
545           Если (Delay > 0)
547             Записывает в TryAgainAfterSeconds значение Delay
548             Выходит из ближайшего цикла или switch — break;
552       Если (TryAgainAfterSeconds > 0)
554         Записывает в TimeForNextUpdate значение PlayerSessionService->GetSynchronizedUTCTime()->GetTime() + FTimeValue((double)TryAgainAfterSeconds, 0)
557     Иначе
561       Объявляет — int32 TTL = LastTTL > 0 ? LastTTL : kDefaultTTL;
562       Записывает в TimeForNextUpdate значение PlayerSessionService->GetSynchronizedUTCTime()->GetTime() + FTimeValue((double)TTL, 0)
```

<a id="sym-444287"></a>

## Electra::FContentSteeringHandler::UpdateWithSteeringServerResponse::__anon8ba63b450202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 496 · function

```
Electra::FContentSteeringHandler::UpdateWithSteeringServerResponse::__anon8ba63b450202(const FPathwayCloneEntry& InClone)
```

Лямбда AST · строки 496–496

```
496 Захват лямбды — [that=CloneEntry.Id]
496 Возвращает InClone.Id.Equals(that)
```

<a id="sym-444288"></a>

## Electra::FContentSteeringHandler::RebuildAvailableCDNList

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 567 · function

```
void Electra::FContentSteeringHandler::RebuildAvailableCDNList()
```

AST · строки 567–587

```
569 Записывает в AvailableCDNs значение CurrentCDNPriorities
570 Вызывает CDNPriorityDisplay.Empty()
572 Цикл — for(int32 i=0; i<AvailableCDNs.Num(); ++i)
574   Если (PenalizedCDNList.ContainsByPredicate([cdn=AvailableCDNs[i]](const FPenalizedCDN& pen) { return cdn.Equals(pen.CDN); }))
576     Вызывает AvailableCDNs.RemoveAt(i)
577     Операция — --i
578     Переходит к следующей итерации — continue;
581   Если (i)
583     Вызывает CDNPriorityDisplay.Append(TEXT(","))
585   Вызывает CDNPriorityDisplay.Append(AvailableCDNs[i])
```

<a id="sym-444289"></a>

## Electra::FContentSteeringHandler::RebuildAvailableCDNList::__anon8ba63b450302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 574 · function

```
Electra::FContentSteeringHandler::RebuildAvailableCDNList::__anon8ba63b450302(const FPenalizedCDN& pen)
```

Лямбда AST · строки 574–574

```
574 Захват лямбды — [cdn=AvailableCDNs[i]]
574 Возвращает cdn.Equals(pen.CDN)
```

<a id="sym-444290"></a>

## Electra::FContentSteeringHandler::ReachedStableBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 590 · function

```
void Electra::FContentSteeringHandler::ReachedStableBuffer()
```

AST · строки 590–608

```
592 Объявляет — FScopeLock lock(&Lock);
593 Если (!bIsSetup || !bIsConfigured)
595   Завершает вызов без значения
600 Если (bDoFirstUpdateOnStableBuffer)
602   Записывает в bDoFirstUpdateOnStableBuffer значение false
603   Если (!bNewManifestNeeded && !bManifestRequestIsPending)
605     Записывает в bNewManifestNeeded значение true
```

<a id="sym-444291"></a>

## Electra::FContentSteeringHandler::PeriodicHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 610 · function

```
void Electra::FContentSteeringHandler::PeriodicHandle()
```

AST · строки 610–647

```
612 Объявляет — FScopeLock lock(&Lock);
613 Если (!bIsSetup || !bIsConfigured)
615   Завершает вызов без значения
618 Объявляет — FTimeValue Now = PlayerSessionService->GetSynchronizedUTCTime()->GetTime();
621 Если (InitialParams.bHasContentSteering)
623   Если (TimeForNextUpdate.IsValid() && Now > TimeForNextUpdate)
625     Вызывает TimeForNextUpdate.SetToInvalid()
626     Записывает в bNewManifestNeeded значение true
635 Объявляет — TArray<FString> OutdatedCDNBWs;
636 Перебор — for(auto& cdnbwIt : ObservedBandwidths)
638   Если (!ReferencedCDNsSinceLastUpdate.Contains(cdnbwIt.Key) && Now > cdnbwIt.Value.ExpiresAt)
640     Вызывает OutdatedCDNBWs.Emplace(cdnbwIt.Key)
643 Перебор — for(auto& odcdn : OutdatedCDNBWs)
645   Вызывает ObservedBandwidths.Remove(odcdn)
```

<a id="sym-444292"></a>

## Electra::FContentSteeringHandler::FinishedDownloadRequestOn

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 650 · function

```
void Electra::FContentSteeringHandler::FinishedDownloadRequestOn(const Metrics::FSegmentDownloadStats & InDownloadStats,const FContentSteeringHandler::FStreamParams & InStreamParams)
```

AST с фрагментами · строки 650–726

```
652 Объявляет — FScopeLock lock(&Lock);
654 Записывает в bIsFirstSteeringRequest значение false
657 Если ((StreamingProtocol == EStreamingProtocol::DASH && InDownloadStats.SteeringID < SteeringRequestID) || InDownloadStats.URL.CDN.IsEmpty())
659   Завершает вызов без значения
666 Если (bNeedUpdateOfReferencedList)
668   Записывает в bNeedUpdateOfReferencedList значение false
669   Вызывает ReferencedCDNsSinceLastUpdate.Empty()
673 Вызывает ReferencedCDNsSinceLastUpdate.AddUnique(InDownloadStats.URL.CDN)
676 Если (InitialParams.bHasContentSteering)
678   Объявляет — bool bUseBW = false;
679   Если ((InDownloadStats.StreamType == EStreamType::Video && InStreamParams.bActiveVideo) || (InDownloadStats.StreamType == EStreamType::Audio && !InStreamParams.bActiveVideo && InStreamParams.bActiveAudio))
682     Если (InDownloadStats.bWasSuccessful && !InDownloadStats.bIsCachedResponse && InDownloadStats.SegmentType == Metrics::ESegmentType::Media)
684       Записывает в bUseBW значение true
688   Если (bUseBW)
690     Объявляет — const double ttdl = InDownloadStats.TimeToDownload - InDownloadStats.TimeToFirstByte;
691     Если (ttdl > 0.0)
693       Если (!ObservedBandwidths.Contains(InDownloadStats.URL.CDN))
695         Объявляет — FCDNThroughput& cdnThru = ObservedBandwidths.Add(InDownloadStats.URL.CDN);
696         Записывает в cdnThru.StreamType значение InDownloadStats.StreamType
697         Записывает в cdnThru.CDN значение InDownloadStats.URL.CDN
700       Объявляет — FCDNThroughput& cdnThru = ObservedBandwidths[InDownloadStats.URL.CDN];
701       Записывает в cdnThru.ExpiresAt значение PlayerSessionService->GetSynchronizedUTCTime()->GetTime() + FTimeValue((double)kCDNBandwidthExpiration)
702       Объявляет — int64 DlBps = (int64)(InDownloadStats.NumBytesDownloaded * 8 / ttdl);
703       Объявляет — int64 tpSoFar = cdnThru.Bandwidth.GetSMA();
705       Объявляет — const int32 kPrvThrs = 3;
706       Записывает в DlBps значение tpSoFar > 100000 && DlBps > tpSoFar * kPrvThrs ? tpSoFar * kPrvThrs : DlBps
707       Вызывает cdnThru.Bandwidth.AddValue(DlBps)
713 Вызывает CDNAccessDisplay.Empty()
714 Цикл — for(int32 i=0; i<ReferencedCDNsSinceLastUpdate.Num(); ++i)
716   Если (i)
718     Вызывает CDNAccessDisplay.Append(TEXT(","))
720   Вызывает CDNAccessDisplay.Append(ReferencedCDNsSinceLastUpdate[i])
721   Если (ObservedBandwidths.Contains(ReferencedCDNsSinceLastUpdate[i]))
723     Вызывает CDNAccessDisplay.Append(FString::Printf(TEXT(" (%" INT64_FMT " Kbps)"), ObservedBandwidths[ReferencedCDNsSinceLastUpdate[i]].Bandwidth.GetSMA() / 1000))
```

<a id="sym-444293"></a>

## Electra::FContentSteeringHandler::GetCurrentCDNListForDisplay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 729 · function

```
FString Electra::FContentSteeringHandler::GetCurrentCDNListForDisplay()
```

AST · строки 729–733

```
731 Объявляет — FScopeLock lock(&Lock);
732 Возвращает CDNPriorityDisplay
```

<a id="sym-444294"></a>

## Electra::FContentSteeringHandler::GetPenalizedCDNListForDisplay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 735 · function

```
FString Electra::FContentSteeringHandler::GetPenalizedCDNListForDisplay()
```

AST · строки 735–740

```
737 Объявляет — FScopeLock lock(&Lock);
739 Возвращает FString()
```

<a id="sym-444295"></a>

## Electra::FContentSteeringHandler::GetRecentlyAccessedCDNListForDisplay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 742 · function

```
FString Electra::FContentSteeringHandler::GetRecentlyAccessedCDNListForDisplay()
```

AST · строки 742–746

```
744 Объявляет — FScopeLock lock(&Lock);
745 Возвращает CDNAccessDisplay
```

<a id="sym-444296"></a>

## Electra::FContentSteeringHandler::PenalizeCDN

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 749 · function

```
void Electra::FContentSteeringHandler::PenalizeCDN(const FString & InCDN,int32 InDVBPriority,int32 InForSeconds)
```

AST · строки 749–754

```
751 Объявляет — FScopeLock lock(&Lock);
752 Вызывает check(!"not implemented yet")
```

<a id="sym-444297"></a>

## Electra::FContentSteeringHandler::SelectBestCandidateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 756 · function

```
FContentSteeringHandler::FSelectedCandidateURL Electra::FContentSteeringHandler::SelectBestCandidateFrom(FString & OutMessage,ESelectFor InForType,const TArray<FContentSteeringHandler::FCandidateURL> & InFromCandidates)
```

AST · строки 756–778

```
758 Если (InFromCandidates.IsEmpty())
760   Записывает в OutMessage значение FString::Printf(TEXT("No candidates provided"))
761   Возвращает FSelectedCandidateURL()
763 Выбор ветви — switch(StreamingProtocol)
765   Ветка EStreamingProtocol::HLS
767     Возвращает SelectBestHLSCandidateFrom(OutMessage, InForType, InFromCandidates)
769   Ветка EStreamingProtocol::DASH
771     Возвращает !InitialParams.bUseDVBPriorities ? SelectBestDASHCandidateFrom(OutMessage, InForType, InFromCandidates) : SelectBestDVBDASHCandidateFrom(OutMessage, InForType, InFromCandidates)
773   Ветка default
775     Возвращает FSelectedCandidateURL(InFromCandidates[0], SteeringRequestID, false)
```

<a id="sym-444298"></a>

## Electra::FContentSteeringHandler::SetCurrentlyActivePathway

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 780 · function

```
void Electra::FContentSteeringHandler::SetCurrentlyActivePathway(const FString & InCurrentPathway)
```

AST · строки 780–784

```
782 Объявляет — FScopeLock lock(&Lock);
783 Записывает в CurrentlySelectedHLSPathway значение InCurrentPathway
```

<a id="sym-444299"></a>

## Electra::FContentSteeringHandler::GetCurrentCloneEntries

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 786 · function

```
TArray<FContentSteeringHandler::FPathwayCloneEntry> Electra::FContentSteeringHandler::GetCurrentCloneEntries()
```

AST · строки 786–790

```
788 Объявляет — FScopeLock lock(&Lock);
789 Возвращает CurrentCloneEntries
```

<a id="sym-444300"></a>

## Electra::FContentSteeringHandler::CreatedClone

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 792 · function

```
void Electra::FContentSteeringHandler::CreatedClone(const FString & InClonedPathwayId)
```

AST · строки 792–797

```
794 Объявляет — FScopeLock lock(&Lock);
795 Вызывает AlreadyClonePathways.AddUnique(InClonedPathwayId)
796 Вызывает CurrentCloneEntries.RemoveAll([&](const FPathwayCloneEntry& ce){return InClonedPathwayId.Equals(ce.Id);})
```

<a id="sym-444301"></a>

## Electra::FContentSteeringHandler::CreatedClone::__anon8ba63b450402

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 796 · function

```
Electra::FContentSteeringHandler::CreatedClone::__anon8ba63b450402(const FPathwayCloneEntry& ce)
```

Лямбда AST · строки 796–796

```
796 Захват лямбды — [&]
796 Возвращает InClonedPathwayId.Equals(ce.Id)
```

<a id="sym-444302"></a>

## Electra::FContentSteeringHandler::AddDynamicDASHClonesToCandidateList

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 800 · function

```
void Electra::FContentSteeringHandler::AddDynamicDASHClonesToCandidateList(TArray<FSelectedCandidateURL> & InOutFromCandidates)
```

AST · строки 800–842

```
805 Цикл — for(int32 nC=0; nC<CurrentCloneEntries.Num(); ++nC)
807   Если (InOutFromCandidates.ContainsByPredicate([cloneId=CurrentCloneEntries[nC].Id](const FSelectedCandidateURL& InCand){return cloneId.Equals(InCand.MediaURL.CDN);}))
809     Переходит к следующей итерации — continue;
814   Перебор — for(auto& Base : InOutFromCandidates)
816     Если (CurrentCloneEntries[nC].BaseId.Equals(Base.MediaURL.CDN))
818       Объявляет — FURL_RFC3986 baseURL;
819       Если (baseURL.Parse(Base.MediaURL.URL))
822         Если (CurrentCloneEntries[nC].Host.Len())
824           Вызывает baseURL.SetHost(CurrentCloneEntries[nC].Host)
827         Если (CurrentCloneEntries[nC].Params.Num())
829           Вызывает baseURL.AddOrUpdateQueryParams(CurrentCloneEntries[nC].Params)
832         Объявляет — FSelectedCandidateURL& cu = InOutFromCandidates.Emplace_GetRef(Base);
833         Записывает в cu.MediaURL.CDN значение CurrentCloneEntries[nC].Id
834         Записывает в cu.MediaURL.URL значение baseURL.Get()
835         Записывает в cu.SteeringID значение SteeringRequestID
836         Записывает в cu.bWasDynamicallyCloned значение true
838       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-444303"></a>

## Electra::FContentSteeringHandler::AddDynamicDASHClonesToCandidateList::__anon8ba63b450502

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 807 · function

```
Electra::FContentSteeringHandler::AddDynamicDASHClonesToCandidateList::__anon8ba63b450502(const FSelectedCandidateURL& InCand)
```

Лямбда AST · строки 807–807

```
807 Захват лямбды — [cloneId=CurrentCloneEntries[nC].Id]
807 Возвращает cloneId.Equals(InCand.MediaURL.CDN)
```

<a id="sym-444304"></a>

## Electra::FContentSteeringHandler::SelectBestDASHCandidateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 844 · function

```
FContentSteeringHandler::FSelectedCandidateURL Electra::FContentSteeringHandler::SelectBestDASHCandidateFrom(FString & OutMessage,ESelectFor InForType,const TArray<FCandidateURL> & InFromCandidates)
```

AST · строки 844–899

```
846 Объявляет — FScopeLock lock(&Lock);
849 Если (!InitialParams.bHasContentSteering)
851   Возвращает SelectBestDVBDASHCandidateFrom(OutMessage, InForType, InFromCandidates)
855 Объявляет — TArray<FSelectedCandidateURL> Candidates;
856 Перебор — for(auto& cand : InFromCandidates)
858   Вызывает Candidates.Emplace(FSelectedCandidateURL(cand, SteeringRequestID, false))
860 Вызывает AddDynamicDASHClonesToCandidateList(Candidates)
864 Перебор — for(auto& av : AvailableCDNs)
866   Перебор — for(auto& cand : Candidates)
868     Если (av.Equals(cand.MediaURL.CDN))
870       Вызывает SteeringRequestIDWhenNoCandidatesMatched.Reset()
871       Возвращает cand
880 Если (SteeringRequestIDWhenNoCandidatesMatched.IsSet() && SteeringRequestID > SteeringRequestIDWhenNoCandidatesMatched.GetValue())
882   Записывает в OutMessage значение FString::Printf(TEXT("Still no candidate representation found on any priority pathway after steering manifest update."))
883   Возвращает FSelectedCandidateURL()
886 Записывает в SteeringRequestIDWhenNoCandidatesMatched значение SteeringRequestID
889 Перебор — for(auto& cand : Candidates)
891   Если (!PenalizedCDNList.ContainsByPredicate([candCDN=cand.MediaURL.CDN](const FPenalizedCDN& InPenCDN){return InPenCDN.CDN.Equals(candCDN);}))
893     Возвращает cand
897 Записывает в OutMessage значение FString::Printf(TEXT("All candidate representations are penalized or not on the priority list."))
898 Возвращает FSelectedCandidateURL()
```

<a id="sym-444305"></a>

## Electra::FContentSteeringHandler::SelectBestDASHCandidateFrom::__anon8ba63b450602

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 891 · function

```
Electra::FContentSteeringHandler::SelectBestDASHCandidateFrom::__anon8ba63b450602(const FPenalizedCDN& InPenCDN)
```

Лямбда AST · строки 891–891

```
891 Захват лямбды — [candCDN=cand.MediaURL.CDN]
891 Возвращает InPenCDN.CDN.Equals(candCDN)
```

<a id="sym-444306"></a>

## Electra::FContentSteeringHandler::SelectBestDVBDASHCandidateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 901 · function

```
FContentSteeringHandler::FSelectedCandidateURL Electra::FContentSteeringHandler::SelectBestDVBDASHCandidateFrom(FString & OutMessage,ESelectFor InForType,const TArray<FCandidateURL> & InFromCandidates)
```

AST · строки 901–957

```
903 Объявляет — FScopeLock lock(&Lock);
906 Объявляет — TArray<FCandidateURL> Candidates(InFromCandidates);
908 Перебор — for(auto& pencdn : PenalizedCDNList)
910   Вызывает Candidates.RemoveAll([cdn=pencdn.CDN,pri=pencdn.DVBpriority](const FCandidateURL& InCandidate){ return InCandidate.MediaURL.DVBpriority == pri || InCandidate.MediaURL.CDN.Equals(cdn); })
912 Если (Candidates.IsEmpty())
914   Записывает в OutMessage значение FString::Printf(TEXT("All candidate representations are penalized."))
915   Возвращает FSelectedCandidateURL()
918 Объявляет — int64 LowestPri = TNumericLimits<int64>::Max();
919 Перебор — for(auto& cand : Candidates)
921   Записывает в LowestPri значение cand.MediaURL.DVBpriority < LowestPri ? cand.MediaURL.DVBpriority : LowestPri
924 Вызывает Candidates.RemoveAll([LowestPri](const FCandidateURL& InCandidate){ return InCandidate.MediaURL.DVBpriority > LowestPri; })
927 Объявляет — const int32 TypIdx = InForType == ESelectFor::Playlist ? 0 : 1;
928 Если (!CurrentlyChosenDVBCDNForType[TypIdx].IsEmpty())
930   Если (const FCandidateURL* Best = Candidates.FindByPredicate([chosen=CurrentlyChosenDVBCDNForType[TypIdx]](const FCandidateURL& InCandidate){ return InCandidate.MediaURL.CDN.Equals(chosen);}))
932     Возвращает FSelectedCandidateURL(*Best, SteeringRequestID, false)
935   Вызывает CurrentlyChosenDVBCDNForType[TypIdx].Empty()
939 Объявляет — int32 TotalProbability = 0;
940 Перебор — for(auto& cand : Candidates)
942   Обновляет TotalProbability операцией += с cand.MediaURL.DVBweight
945 Объявляет — int32 DiceRoll = RandomStream.RandRange(0, TotalProbability-1);
946 Цикл — for(int32 i=0,s=0; i<Candidates.Num(); ++i)
948   Обновляет s операцией += с Candidates[i].MediaURL.DVBweight
949   Если (DiceRoll < s)
951     Записывает в CurrentlyChosenDVBCDNForType[TypIdx] значение Candidates[i].MediaURL.CDN
952     Возвращает FSelectedCandidateURL(Candidates[i], SteeringRequestID, false)
955 Записывает в OutMessage значение FString::Printf(TEXT("Failed to roll the dice."))
956 Возвращает FSelectedCandidateURL()
```

<a id="sym-444307"></a>

## Electra::FContentSteeringHandler::SelectBestDVBDASHCandidateFrom::__anon8ba63b450702

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 910 · function

```
Electra::FContentSteeringHandler::SelectBestDVBDASHCandidateFrom::__anon8ba63b450702(const FCandidateURL& InCandidate)
```

Лямбда AST · строки 910–910

```
910 Захват лямбды — [cdn=pencdn.CDN,pri=pencdn.DVBpriority]
910 Возвращает InCandidate.MediaURL.DVBpriority == pri || InCandidate.MediaURL.CDN.Equals(cdn)
```

<a id="sym-444308"></a>

## Electra::FContentSteeringHandler::SelectBestDVBDASHCandidateFrom::__anon8ba63b450802

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 924 · function

```
Electra::FContentSteeringHandler::SelectBestDVBDASHCandidateFrom::__anon8ba63b450802(const FCandidateURL& InCandidate)
```

Лямбда AST · строки 924–924

```
924 Захват лямбды — [LowestPri]
924 Возвращает InCandidate.MediaURL.DVBpriority > LowestPri
```

<a id="sym-444309"></a>

## Electra::FContentSteeringHandler::SelectBestDVBDASHCandidateFrom::__anon8ba63b450902

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 930 · function

```
Electra::FContentSteeringHandler::SelectBestDVBDASHCandidateFrom::__anon8ba63b450902(const FCandidateURL& InCandidate)
```

Лямбда AST · строки 930–930

```
930 Захват лямбды — [chosen=CurrentlyChosenDVBCDNForType[TypIdx]]
930 Возвращает InCandidate.MediaURL.CDN.Equals(chosen)
```

<a id="sym-444310"></a>

## Electra::FContentSteeringHandler::SelectBestHLSCandidateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 959 · function

```
FContentSteeringHandler::FSelectedCandidateURL Electra::FContentSteeringHandler::SelectBestHLSCandidateFrom(FString & OutMessage,ESelectFor InForType,const TArray<FCandidateURL> & InFromCandidates)
```

AST · строки 959–988

```
961 Объявляет — FScopeLock lock(&Lock);
965 Перебор — for(auto& av : AvailableCDNs)
967   Перебор — for(auto& cand : InFromCandidates)
969     Если (av.Equals(cand.MediaURL.CDN))
971       Возвращает FSelectedCandidateURL(cand, SteeringRequestID, false)
978 Перебор — for(auto& cand : InFromCandidates)
980   Если (!PenalizedCDNList.ContainsByPredicate([candCDN=cand.MediaURL.CDN](const FPenalizedCDN& InPenCDN){return InPenCDN.CDN.Equals(candCDN);}))
982     Возвращает FSelectedCandidateURL(cand, SteeringRequestID, false)
986 Записывает в OutMessage значение FString::Printf(TEXT("All candidate representations are penalized or not on the priority list."))
987 Возвращает FSelectedCandidateURL()
```

<a id="sym-444311"></a>

## Electra::FContentSteeringHandler::SelectBestHLSCandidateFrom::__anon8ba63b450a02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.cpp, строка 980 · function

```
Electra::FContentSteeringHandler::SelectBestHLSCandidateFrom::__anon8ba63b450a02(const FPenalizedCDN& InPenCDN)
```

Лямбда AST · строки 980–980

```
980 Захват лямбды — [candCDN=cand.MediaURL.CDN]
980 Возвращает InPenCDN.CDN.Equals(candCDN)
```

<a id="sym-444312"></a>

## Electra::FContentSteeringHandler::FContentSteeringHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 29 · prototype

```
Electra::FContentSteeringHandler::FContentSteeringHandler(IPlayerSessionServices * InPlayerSessionServices)
```

[Разбор связанной реализации](symbols-0445.md#sym-444277)

<a id="sym-444313"></a>

## Electra::FContentSteeringHandler::~FContentSteeringHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 30 · prototype

```
Electra::FContentSteeringHandler::~FContentSteeringHandler()
```

[Разбор связанной реализации](symbols-0445.md#sym-444278)

<a id="sym-444314"></a>

## Electra::FContentSteeringHandler::InitialSetup

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 68 · prototype

```
bool Electra::FContentSteeringHandler::InitialSetup(EStreamingProtocol InStreamProtocol,const FInitialParams & InInitialParams)
```

Комментарий исходника

```
Perform initial setup according to parameters provided in the main playlist.
Can be done just once.
Returns true if successful, false if already configured.
```

<a id="sym-444315"></a>

## Electra::FContentSteeringHandler::IsDVBDash

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 73 · function

```
bool Electra::FContentSteeringHandler::IsDVBDash() const
```

AST · строки 73–74

```
74 Возвращает InitialParams.bUseDVBPriorities
```

<a id="sym-444316"></a>

## Electra::FContentSteeringHandler::GetCurrentRequestID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 80 · prototype

```
int64 Electra::FContentSteeringHandler::GetCurrentRequestID()
```

[Разбор связанной реализации](symbols-0445.md#sym-444281)

Комментарий исходника

```
Returns the current internal request ID to associate the next steered HTTP request with.
This helps track of actively used CDNs when reporting back where a completed request was made on.
```

<a id="sym-444317"></a>

## Electra::FContentSteeringHandler::FinishedDownloadRequestOn

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 92 · prototype

```
void Electra::FContentSteeringHandler::FinishedDownloadRequestOn(const Metrics::FSegmentDownloadStats & InDownloadStats,const FStreamParams & InStreamParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-444318"></a>

## Electra::FContentSteeringHandler::NeedToObtainNewSteeringManifestNow

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 98 · prototype

```
bool Electra::FContentSteeringHandler::NeedToObtainNewSteeringManifestNow()
```

[Разбор связанной реализации](symbols-0445.md#sym-444282)

Комментарий исходника

```
Call this periodically to check if a new steering manifest needs to be retrieved.
Returns true if one is needed, false if not.
```

<a id="sym-444319"></a>

## Electra::FContentSteeringHandler::GetBaseSteeringServerRequestURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 107 · prototype

```
FString Electra::FContentSteeringHandler::GetBaseSteeringServerRequestURL()
```

[Разбор связанной реализации](symbols-0445.md#sym-444283)

Комментарий исходника

```
Returns the URL to perform the next steering manifest request against.
This returns the base URL only without any query parameters applied.
You may append query parameters of your own on this URL before calling
GetFinalSteeringServerRequestURL() to obtain the final URL to perform
the request against.
```

<a id="sym-444320"></a>

## Electra::FContentSteeringHandler::GetFinalSteeringServerRequestURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 114 · prototype

```
FString Electra::FContentSteeringHandler::GetFinalSteeringServerRequestURL(const FString & InBaseURL)
```

[Разбор связанной реализации](symbols-0445.md#sym-444284)

Комментарий исходника

```
Call this to prepare the base URL you got from GetBaseSteeringServerRequestURL()
to which you may have appended your own query parameters with the query parameters
necessary to make the steering server manifest request.
```

<a id="sym-444321"></a>

## Electra::FContentSteeringHandler::SetSteeringServerRequestIsPending

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 122 · prototype

```
void Electra::FContentSteeringHandler::SetSteeringServerRequestIsPending()
```

[Разбор связанной реализации](symbols-0445.md#sym-444285)

Комментарий исходника

```
Call this to set a flag that you are performing a steering manifest retrieval.
This will temporarily cause `NeedToObtainNewSteeringManifestNow()` to return false
to avoid making repeated requests.
This internal flag is cleared on the next `UpdateWithSteeringServerResponse()` call.
```

<a id="sym-444322"></a>

## Electra::FContentSteeringHandler::UpdateWithSteeringServerResponse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 127 · prototype

```
void Electra::FContentSteeringHandler::UpdateWithSteeringServerResponse(const FString & InResponse,int32 InHTTPStatusCode,const TArray<HTTP::FHTTPHeader> & InResponseHeaders)
```

[Разбор связанной реализации](symbols-0445.md#sym-444286)

Комментарий исходника

```
Call this to provide the steering server response.
```

<a id="sym-444323"></a>

## Electra::FContentSteeringHandler::ReachedStableBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 134 · prototype

```
void Electra::FContentSteeringHandler::ReachedStableBuffer()
```

[Разбор связанной реализации](symbols-0445.md#sym-444290)

Комментарий исходника

```
To be called when the player has reached a stable buffer for the first time.
This is used when the steering manifest is not queried before start in which case it is to
be queried when the player buffers have become stable.
```

<a id="sym-444324"></a>

## Electra::FContentSteeringHandler::PeriodicHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 139 · prototype

```
void Electra::FContentSteeringHandler::PeriodicHandle()
```

[Разбор связанной реализации](symbols-0445.md#sym-444291)

Комментарий исходника

```
Call this every so often to handle internal state.
```

<a id="sym-444325"></a>

## Electra::FContentSteeringHandler::PenalizeCDN

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 141 · prototype

```
void Electra::FContentSteeringHandler::PenalizeCDN(const FString & InCDN,int32 InDVBPriority,int32 InForSeconds)
```

[Разбор связанной реализации](symbols-0445.md#sym-444296)

<a id="sym-444326"></a>

## Electra::FContentSteeringHandler::FSelectedCandidateURL::FSelectedCandidateURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 157 · prototype

```
Electra::FContentSteeringHandler::FSelectedCandidateURL::FSelectedCandidateURL()
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444327"></a>

## Electra::FContentSteeringHandler::FSelectedCandidateURL::FSelectedCandidateURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 158 · function

```
Electra::FContentSteeringHandler::FSelectedCandidateURL::FSelectedCandidateURL(const FCandidateURL & InCandidate,int64 InSteeringID,bool bInWasCloned)
```

AST · строки 158–160

```
159 Инициализирует — : FCandidateURL(InCandidate), SteeringID(InSteeringID), bWasDynamicallyCloned(bInWasCloned)
160 Пустое тело функции.
```

<a id="sym-444328"></a>

## Electra::FContentSteeringHandler::SelectBestCandidateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 171 · prototype

```
FSelectedCandidateURL Electra::FContentSteeringHandler::SelectBestCandidateFrom(FString & OutMessage,ESelectFor InForType,const TArray<FCandidateURL> & InFromCandidates)
```

Реализация для этой записи пока не установлена.

<a id="sym-444329"></a>

## Electra::FContentSteeringHandler::SetCurrentlyActivePathway

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 176 · prototype

```
void Electra::FContentSteeringHandler::SetCurrentlyActivePathway(const FString & InCurrentPathway)
```

[Разбор связанной реализации](symbols-0445.md#sym-444298)

Комментарий исходника

```
Used by HLS to select the chosen pathway.
```

<a id="sym-444330"></a>

## Electra::FContentSteeringHandler::GetCurrentCloneEntries

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 192 · prototype

```
TArray<FPathwayCloneEntry> Electra::FContentSteeringHandler::GetCurrentCloneEntries()
```

Комментарий исходника

```
Returns the current list of to-be-cloned pathways.
```

<a id="sym-444331"></a>

## Electra::FContentSteeringHandler::CreatedClone

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 198 · prototype

```
void Electra::FContentSteeringHandler::CreatedClone(const FString & InClonedPathwayId)
```

[Разбор связанной реализации](symbols-0445.md#sym-444300)

Комментарий исходника

```
Notifies that a clone has been created. This removes the entry from the clone list and
prevents it from being added to the list again in future steering manifest updates
since we assume a clone can be created only once.
```

<a id="sym-444332"></a>

## Electra::FContentSteeringHandler::GetCurrentCDNListForDisplay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 205 · prototype

```
FString Electra::FContentSteeringHandler::GetCurrentCDNListForDisplay()
```

[Разбор связанной реализации](symbols-0445.md#sym-444293)

Комментарий исходника

```
Returns the current list of prioritized CDN pathways to be used.
Penalized CDNs are not included in this list.
```

<a id="sym-444333"></a>

## Electra::FContentSteeringHandler::GetPenalizedCDNListForDisplay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 206 · prototype

```
FString Electra::FContentSteeringHandler::GetPenalizedCDNListForDisplay()
```

[Разбор связанной реализации](symbols-0445.md#sym-444294)

<a id="sym-444334"></a>

## Electra::FContentSteeringHandler::GetRecentlyAccessedCDNListForDisplay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 207 · prototype

```
FString Electra::FContentSteeringHandler::GetRecentlyAccessedCDNListForDisplay()
```

[Разбор связанной реализации](symbols-0445.md#sym-444295)

<a id="sym-444335"></a>

## Electra::FContentSteeringHandler::RebuildAvailableCDNList

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 231 · prototype

```
void Electra::FContentSteeringHandler::RebuildAvailableCDNList()
```

[Разбор связанной реализации](symbols-0445.md#sym-444288)

<a id="sym-444336"></a>

## Electra::FContentSteeringHandler::IsValidPathway

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 233 · prototype

```
bool Electra::FContentSteeringHandler::IsValidPathway(const FString & InPathway) const
```

[Разбор связанной реализации](symbols-0445.md#sym-444279)

<a id="sym-444337"></a>

## Electra::FContentSteeringHandler::SelectBestHLSCandidateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 235 · prototype

```
FSelectedCandidateURL Electra::FContentSteeringHandler::SelectBestHLSCandidateFrom(FString & OutMessage,ESelectFor InForType,const TArray<FCandidateURL> & InFromCandidates)
```

[Разбор связанной реализации](symbols-0445.md#sym-444310)

<a id="sym-444338"></a>

## Electra::FContentSteeringHandler::SelectBestDASHCandidateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 236 · prototype

```
FSelectedCandidateURL Electra::FContentSteeringHandler::SelectBestDASHCandidateFrom(FString & OutMessage,ESelectFor InForType,const TArray<FCandidateURL> & InFromCandidates)
```

[Разбор связанной реализации](symbols-0445.md#sym-444304)

<a id="sym-444339"></a>

## Electra::FContentSteeringHandler::SelectBestDVBDASHCandidateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 237 · prototype

```
FSelectedCandidateURL Electra::FContentSteeringHandler::SelectBestDVBDASHCandidateFrom(FString & OutMessage,ESelectFor InForType,const TArray<FCandidateURL> & InFromCandidates)
```

[Разбор связанной реализации](symbols-0445.md#sym-444306)

<a id="sym-444340"></a>

## Electra::FContentSteeringHandler::AddDynamicDASHClonesToCandidateList

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ContentSteeringHandler.h, строка 239 · prototype

```
void Electra::FContentSteeringHandler::AddDynamicDASHClonesToCandidateList(TArray<FSelectedCandidateURL> & InOutFromCandidates)
```

[Разбор связанной реализации](symbols-0445.md#sym-444302)

<a id="sym-444341"></a>

## Electra::IDashMPDXMLElementBuilder::~IDashMPDXMLElementBuilder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 25 · prototype

```
Electra::IDashMPDXMLElementBuilder::~IDashMPDXMLElementBuilder()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444342"></a>

## Electra::IDashMPDXMLElementBuilder::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 26 · prototype

```
bool Electra::IDashMPDXMLElementBuilder::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444343"></a>

## Electra::IDashMPDXMLElementBuilder::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 27 · prototype

```
bool Electra::IDashMPDXMLElementBuilder::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444344"></a>

## Electra::IDashMPDXMLElementBuilder::ProcessClose

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 28 · prototype

```
bool Electra::IDashMPDXMLElementBuilder::ProcessClose(FManifestParserDASH * Builder,const TCHAR * ElementName)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444345"></a>

## Electra::IDashMPDXMLElementBuilder::GetName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 30 · prototype

```
const FString & Electra::IDashMPDXMLElementBuilder::GetName() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444346"></a>

## Electra::IDashMPDXMLElementBuilder::SetXMLLineNumber

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 32 · function

```
void Electra::IDashMPDXMLElementBuilder::SetXMLLineNumber(int32 XMLLineNumber)
```

Выполняет присваивание InXMLLineNumber из XMLLineNumber. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в InXMLLineNumber значение XMLLineNumber
```

<a id="sym-444347"></a>

## Electra::IDashMPDXMLElementBuilder::GetXMLLineNumber

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 36 · function

```
int32 Electra::IDashMPDXMLElementBuilder::GetXMLLineNumber() const
```

AST · строки 36–39

```
38 Возвращает InXMLLineNumber
```

<a id="sym-444348"></a>

## Electra::IDashMPDXMLElementBuilder::AddNamespace

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 40 · prototype

```
FErrorDetail Electra::IDashMPDXMLElementBuilder::AddNamespace(const TCHAR * Name,const TCHAR * URI)
```

[Разбор связанной реализации](symbols-0446.md#sym-445429)

<a id="sym-444349"></a>

## Electra::IDashMPDElement::FXmlAttribute::GetName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 106 · function

```
const FString & Electra::IDashMPDElement::FXmlAttribute::GetName() const
```

Границы Ctags · строки 106–106

```
106 Возвращает Name
```

<a id="sym-444350"></a>

## Electra::IDashMPDElement::FXmlAttribute::GetValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 107 · function

```
const FString & Electra::IDashMPDElement::FXmlAttribute::GetValue() const
```

Границы Ctags · строки 107–107

```
107 Возвращает Value
```

<a id="sym-444351"></a>

## Electra::IDashMPDElement::FXLink::IsSet

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 115 · function

```
bool Electra::IDashMPDElement::FXLink::IsSet() const
```

AST · строки 115–116

```
116 Возвращает Href.Len() > 0
```

<a id="sym-444352"></a>

## Electra::IDashMPDElement::FXLink::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 118 · function

```
void Electra::IDashMPDElement::FXLink::Clear()
```

AST · строки 118–123

```
120 Вызывает Href.Empty()
121 Вызывает Actuate.Empty()
122 Вызывает LoadRequest.Reset()
```

<a id="sym-444353"></a>

## Electra::IDashMPDElement::FXLink::GetHref

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 125 · function

```
const FString & Electra::IDashMPDElement::FXLink::GetHref() const
```

Границы Ctags · строки 125–125

```
125 Возвращает Href
```

<a id="sym-444354"></a>

## Electra::IDashMPDElement::FXLink::GetActuate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 126 · function

```
const FString & Electra::IDashMPDElement::FXLink::GetActuate() const
```

Границы Ctags · строки 126–126

```
126 Возвращает Actuate
```

<a id="sym-444355"></a>

## Electra::IDashMPDElement::IDashMPDElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 145 · function

```
Electra::IDashMPDElement::IDashMPDElement(const TCHAR * InName,const TCHAR * InData)
```

AST · строки 145–146

```
145 Инициализирует — : Name(InName), Data(InData)
146 Пустое тело функции.
```

<a id="sym-444356"></a>

## Electra::IDashMPDElement::~IDashMPDElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 147 · prototype

```
Electra::IDashMPDElement::~IDashMPDElement()
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444357"></a>

## Electra::IDashMPDElement::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 148 · prototype

```
bool Electra::IDashMPDElement::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445424)

<a id="sym-444358"></a>

## Electra::IDashMPDElement::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 149 · prototype

```
bool Electra::IDashMPDElement::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445427)

<a id="sym-444359"></a>

## Electra::IDashMPDElement::ProcessClose

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 150 · prototype

```
bool Electra::IDashMPDElement::ProcessClose(FManifestParserDASH * Builder,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-0446.md#sym-445426)

<a id="sym-444360"></a>

## Electra::IDashMPDElement::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 151 · prototype

```
EType Electra::IDashMPDElement::GetElementType() const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444361"></a>

## Electra::IDashMPDElement::GetName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 153 · function

```
const FString & Electra::IDashMPDElement::GetName() const
```

Границы Ctags · строки 153–154

```
154 Возвращает Name
```

<a id="sym-444362"></a>

## Electra::IDashMPDElement::GetParentElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 156 · function

```
TSharedPtrTS<IDashMPDElement> Electra::IDashMPDElement::GetParentElement() const
```

Возвращает результат ParentElement.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает ParentElement.Pin()
```

<a id="sym-444363"></a>

## Electra::IDashMPDElement::GetData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 157 · function

```
const FString & Electra::IDashMPDElement::GetData() const
```

Границы Ctags · строки 157–157

```
157 Возвращает Data
```

<a id="sym-444364"></a>

## Electra::IDashMPDElement::GetOtherAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 158 · function

```
const TArray<FXmlAttribute> & Electra::IDashMPDElement::GetOtherAttributes() const
```

Границы Ctags · строки 158–158

```
158 Возвращает OtherAttributes
```

<a id="sym-444365"></a>

## Electra::IDashMPDElement::GetOtherChildren

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 159 · function

```
const TArray<TSharedPtrTS<FDashMPD_OtherType>> & Electra::IDashMPDElement::GetOtherChildren() const
```

Границы Ctags · строки 159–159

```
159 Возвращает OtherChildren
```

<a id="sym-444366"></a>

## Electra::IDashMPDElement::GetDocumentURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 161 · prototype

```
FString Electra::IDashMPDElement::GetDocumentURL() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445418)

<a id="sym-444367"></a>

## Electra::IDashMPDElement::GetEssentialProperties

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 163 · prototype

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::IDashMPDElement::GetEssentialProperties() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445420)

<a id="sym-444368"></a>

## Electra::IDashMPDElement::GetSupplementalProperties

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 164 · prototype

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::IDashMPDElement::GetSupplementalProperties() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445421)

<a id="sym-444369"></a>

## Electra::IDashMPDElement::GetBaseURLs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 166 · prototype

```
const TArray<TSharedPtrTS<FDashMPD_BaseURLType>> & Electra::IDashMPDElement::GetBaseURLs() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445419)

<a id="sym-444370"></a>

## Electra::IDashMPDElement::GetXLink

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 168 · prototype

```
FXLink & Electra::IDashMPDElement::GetXLink()
```

[Разбор связанной реализации](symbols-0446.md#sym-445422)

<a id="sym-444371"></a>

## Electra::IDashMPDElement::ReplaceChildElementWithRemoteEntities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 173 · prototype

```
int32 Electra::IDashMPDElement::ReplaceChildElementWithRemoteEntities(TSharedPtrTS<IDashMPDElement> Element,const FDashMPD_RootEntities & NewRootEntities,int64 OldResolveID,int64 NewResolveID)
```

[Разбор связанной реализации](symbols-0446.md#sym-445423)

Комментарий исходника

```
This is to be called to replace the given child element with one or more remote elements.
```

<a id="sym-444372"></a>

## Electra::IDashMPDElement::SetParentElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 180 · function

```
void Electra::IDashMPDElement::SetParentElement(const TSharedPtrTS<IDashMPDElement> & InParentElement)
```

Выполняет присваивание ParentElement из InParentElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–183

```
182 Записывает в ParentElement значение InParentElement
```

<a id="sym-444373"></a>

## Electra::IDashMPDElement::NoChildElementAllowed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 185 · prototype

```
bool Electra::IDashMPDElement::NoChildElementAllowed(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445425)

<a id="sym-444374"></a>

## Electra::IDashMPDElement::HandleXLink

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 186 · prototype

```
bool Electra::IDashMPDElement::HandleXLink(FXLink & OutXLink,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-444375"></a>

## Electra::FDashMPD_OtherType::FDashMPD_OtherType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 207 · function

```
Electra::FDashMPD_OtherType::FDashMPD_OtherType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 207–208

```
207 Инициализирует — : Super(Name, Data)
208 Пустое тело функции.
```

<a id="sym-444376"></a>

## Electra::FDashMPD_OtherType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 209 · function

```
EType Electra::FDashMPD_OtherType::GetElementType() const
```

AST · строки 209–210

```
210 Возвращает EType::Other
```

<a id="sym-444377"></a>

## Electra::FDashMPD_BaseURLType::FDashMPD_BaseURLType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 221 · function

```
Electra::FDashMPD_BaseURLType::FDashMPD_BaseURLType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 221–222

```
221 Инициализирует — : Super(Name, Data)
222 Пустое тело функции.
```

<a id="sym-444378"></a>

## Electra::FDashMPD_BaseURLType::~FDashMPD_BaseURLType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 223 · prototype

```
Electra::FDashMPD_BaseURLType::~FDashMPD_BaseURLType()
```

Явное объявление · строки 223–223

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444379"></a>

## Electra::FDashMPD_BaseURLType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 224 · function

```
EType Electra::FDashMPD_BaseURLType::GetElementType() const
```

AST · строки 224–225

```
225 Возвращает EType::BaseURL
```

<a id="sym-444380"></a>

## Electra::FDashMPD_BaseURLType::GetURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 228 · function

```
const FString & Electra::FDashMPD_BaseURLType::GetURL() const
```

Границы Ctags · строки 228–228

```
228 Возвращает Data
```

<a id="sym-444381"></a>

## Electra::FDashMPD_BaseURLType::GetServiceLocation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 230 · function

```
const FString & Electra::FDashMPD_BaseURLType::GetServiceLocation() const
```

Границы Ctags · строки 230–230

```
230 Возвращает ServiceLocation
```

<a id="sym-444382"></a>

## Electra::FDashMPD_BaseURLType::GetByteRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 231 · function

```
const FString & Electra::FDashMPD_BaseURLType::GetByteRange() const
```

Границы Ctags · строки 231–231

```
231 Возвращает ByteRange
```

<a id="sym-444383"></a>

## Electra::FDashMPD_BaseURLType::GetAvailabilityTimeOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 232 · function

```
const FTimeValue & Electra::FDashMPD_BaseURLType::GetAvailabilityTimeOffset() const
```

Границы Ctags · строки 232–232

```
232 Возвращает AvailabilityTimeOffset
```

<a id="sym-444384"></a>

## Electra::FDashMPD_BaseURLType::GetAvailabilityTimeComplete

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 233 · function

```
const TMediaOptionalValue<bool> & Electra::FDashMPD_BaseURLType::GetAvailabilityTimeComplete() const
```

Границы Ctags · строки 233–233

```
233 Возвращает bAvailabilityTimeComplete
```

<a id="sym-444385"></a>

## Electra::FDashMPD_BaseURLType::GetTimeShiftBufferDepth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 234 · function

```
const FTimeValue & Electra::FDashMPD_BaseURLType::GetTimeShiftBufferDepth() const
```

Границы Ctags · строки 234–234

```
234 Возвращает TimeShiftBufferDepth
```

<a id="sym-444386"></a>

## Electra::FDashMPD_BaseURLType::GetDVBPriority

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 235 · function

```
const TMediaOptionalValue<int64> Electra::FDashMPD_BaseURLType::GetDVBPriority() const
```

AST · строки 235–235

```
235 Возвращает DVBPriority
```

<a id="sym-444387"></a>

## Electra::FDashMPD_BaseURLType::GetDVBWeight

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 236 · function

```
const TMediaOptionalValue<int64> Electra::FDashMPD_BaseURLType::GetDVBWeight() const
```

AST · строки 236–236

```
236 Возвращает DVBWeight
```

<a id="sym-444388"></a>

## Electra::FDashMPD_BaseURLType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 239 · prototype

```
bool Electra::FDashMPD_BaseURLType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445436)

<a id="sym-444389"></a>

## Electra::FDashMPD_BaseURLType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 240 · prototype

```
bool Electra::FDashMPD_BaseURLType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445437)

<a id="sym-444390"></a>

## Electra::FDashMPD_URLType::FDashMPD_URLType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 259 · function

```
Electra::FDashMPD_URLType::FDashMPD_URLType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 259–260

```
259 Инициализирует — : Super(Name, Data)
260 Пустое тело функции.
```

<a id="sym-444391"></a>

## Electra::FDashMPD_URLType::~FDashMPD_URLType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 261 · prototype

```
Electra::FDashMPD_URLType::~FDashMPD_URLType()
```

Явное объявление · строки 261–261

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444392"></a>

## Electra::FDashMPD_URLType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 262 · function

```
EType Electra::FDashMPD_URLType::GetElementType() const
```

AST · строки 262–263

```
263 Возвращает EType::URLType
```

<a id="sym-444393"></a>

## Electra::FDashMPD_URLType::GetSourceURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 265 · function

```
const FString & Electra::FDashMPD_URLType::GetSourceURL() const
```

Границы Ctags · строки 265–265

```
265 Возвращает SourceURL
```

<a id="sym-444394"></a>

## Electra::FDashMPD_URLType::GetRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 266 · function

```
const FString & Electra::FDashMPD_URLType::GetRange() const
```

Границы Ctags · строки 266–266

```
266 Возвращает Range
```

<a id="sym-444395"></a>

## Electra::FDashMPD_URLType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 269 · prototype

```
bool Electra::FDashMPD_URLType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445435)

<a id="sym-444396"></a>

## Electra::FDashMPD_SegmentURLType::FDashMPD_SegmentURLType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 283 · function

```
Electra::FDashMPD_SegmentURLType::FDashMPD_SegmentURLType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 283–284

```
283 Инициализирует — : Super(Name, Data)
284 Пустое тело функции.
```

<a id="sym-444397"></a>

## Electra::FDashMPD_SegmentURLType::~FDashMPD_SegmentURLType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 285 · prototype

```
Electra::FDashMPD_SegmentURLType::~FDashMPD_SegmentURLType()
```

Явное объявление · строки 285–285

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444398"></a>

## Electra::FDashMPD_SegmentURLType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 286 · function

```
EType Electra::FDashMPD_SegmentURLType::GetElementType() const
```

AST · строки 286–287

```
287 Возвращает EType::SegmentURL
```

<a id="sym-444399"></a>

## Electra::FDashMPD_SegmentURLType::GetMedia

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 289 · function

```
const FString & Electra::FDashMPD_SegmentURLType::GetMedia() const
```

Границы Ctags · строки 289–289

```
289 Возвращает Media
```

<a id="sym-444400"></a>

## Electra::FDashMPD_SegmentURLType::GetMediaRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 290 · function

```
const FString & Electra::FDashMPD_SegmentURLType::GetMediaRange() const
```

Границы Ctags · строки 290–290

```
290 Возвращает MediaRange
```

<a id="sym-444401"></a>

## Electra::FDashMPD_SegmentURLType::GetIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 291 · function

```
const FString & Electra::FDashMPD_SegmentURLType::GetIndex() const
```

Границы Ctags · строки 291–291

```
291 Возвращает Index
```

<a id="sym-444402"></a>

## Electra::FDashMPD_SegmentURLType::GetIndexRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 292 · function

```
const FString & Electra::FDashMPD_SegmentURLType::GetIndexRange() const
```

Границы Ctags · строки 292–292

```
292 Возвращает IndexRange
```

<a id="sym-444403"></a>

## Electra::FDashMPD_SegmentURLType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 295 · prototype

```
bool Electra::FDashMPD_SegmentURLType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445438)

<a id="sym-444404"></a>

## Electra::FDashMPD_UrlQueryInfoType::FDashMPD_UrlQueryInfoType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 320 · function

```
Electra::FDashMPD_UrlQueryInfoType::FDashMPD_UrlQueryInfoType(const TCHAR * Name,const TCHAR * Data,EExtendedUrlInfoType InExtendedUrlInfoType=EExtendedUrlInfoType::ExtUrlQueryInfo)
```

AST · строки 320–325

```
320 Инициализирует — : Super(Name, Data), ExtendedUrlInfoType(InExtendedUrlInfoType)
324 Вызывает IncludeInRequests.Add(TEXT("segment"))
```

<a id="sym-444405"></a>

## Electra::FDashMPD_UrlQueryInfoType::~FDashMPD_UrlQueryInfoType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 326 · prototype

```
Electra::FDashMPD_UrlQueryInfoType::~FDashMPD_UrlQueryInfoType()
```

Явное объявление · строки 326–326

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444406"></a>

## Electra::FDashMPD_UrlQueryInfoType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 327 · function

```
EType Electra::FDashMPD_UrlQueryInfoType::GetElementType() const
```

AST · строки 327–328

```
328 Возвращает EType::URLQueryInfo
```

<a id="sym-444407"></a>

## Electra::FDashMPD_UrlQueryInfoType::GetQueryTemplate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 330 · function

```
const FString & Electra::FDashMPD_UrlQueryInfoType::GetQueryTemplate() const
```

Границы Ctags · строки 330–330

```
330 Возвращает QueryTemplate
```

<a id="sym-444408"></a>

## Electra::FDashMPD_UrlQueryInfoType::GetUseMPDUrlQuery

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 331 · function

```
bool Electra::FDashMPD_UrlQueryInfoType::GetUseMPDUrlQuery() const
```

AST · строки 331–331

```
331 Возвращает bUseMPDUrlQuery
```

<a id="sym-444409"></a>

## Electra::FDashMPD_UrlQueryInfoType::GetQueryString

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 332 · function

```
const FString & Electra::FDashMPD_UrlQueryInfoType::GetQueryString() const
```

Границы Ctags · строки 332–332

```
332 Возвращает QueryString
```

<a id="sym-444410"></a>

## Electra::FDashMPD_UrlQueryInfoType::GetXLink

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 333 · function

```
FXLink & Electra::FDashMPD_UrlQueryInfoType::GetXLink()
```

Границы Ctags · строки 333–333

```
333 Возвращает XLink
```

<a id="sym-444411"></a>

## Electra::FDashMPD_UrlQueryInfoType::GetExtendedUrlInfoType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 335 · function

```
EExtendedUrlInfoType Electra::FDashMPD_UrlQueryInfoType::GetExtendedUrlInfoType() const
```

AST · строки 335–335

```
335 Возвращает ExtendedUrlInfoType
```

<a id="sym-444412"></a>

## Electra::FDashMPD_UrlQueryInfoType::GetIncludeInRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 336 · function

```
const TArray<FString> & Electra::FDashMPD_UrlQueryInfoType::GetIncludeInRequests() const
```

Границы Ctags · строки 336–336

```
336 Возвращает IncludeInRequests
```

<a id="sym-444413"></a>

## Electra::FDashMPD_UrlQueryInfoType::GetHeaderParamSources

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 337 · function

```
const TArray<FString> & Electra::FDashMPD_UrlQueryInfoType::GetHeaderParamSources() const
```

Границы Ctags · строки 337–337

```
337 Возвращает HeaderParamSources
```

<a id="sym-444414"></a>

## Electra::FDashMPD_UrlQueryInfoType::GetSameOriginOnly

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 338 · function

```
bool Electra::FDashMPD_UrlQueryInfoType::GetSameOriginOnly() const
```

AST · строки 338–338

```
338 Возвращает bSameOriginOnly
```

<a id="sym-444415"></a>

## Electra::FDashMPD_UrlQueryInfoType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 341 · prototype

```
bool Electra::FDashMPD_UrlQueryInfoType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445439)

<a id="sym-444416"></a>

## Electra::FDashMPD_DescriptorType::FDashMPD_DescriptorType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 362 · function

```
Electra::FDashMPD_DescriptorType::FDashMPD_DescriptorType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 362–363

```
362 Инициализирует — : Super(Name, Data)
363 Пустое тело функции.
```

<a id="sym-444417"></a>

## Electra::FDashMPD_DescriptorType::~FDashMPD_DescriptorType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 364 · prototype

```
Electra::FDashMPD_DescriptorType::~FDashMPD_DescriptorType()
```

Явное объявление · строки 364–364

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444418"></a>

## Electra::FDashMPD_DescriptorType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 365 · function

```
EType Electra::FDashMPD_DescriptorType::GetElementType() const
```

AST · строки 365–366

```
366 Возвращает EType::Descriptor
```

<a id="sym-444419"></a>

## Electra::FDashMPD_DescriptorType::GetSchemeIdUri

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 368 · function

```
const FString & Electra::FDashMPD_DescriptorType::GetSchemeIdUri() const
```

Границы Ctags · строки 368–368

```
368 Возвращает SchemeIdUri
```

<a id="sym-444420"></a>

## Electra::FDashMPD_DescriptorType::GetValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 369 · function

```
const FString & Electra::FDashMPD_DescriptorType::GetValue() const
```

Границы Ctags · строки 369–369

```
369 Возвращает Value
```

<a id="sym-444421"></a>

## Electra::FDashMPD_DescriptorType::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 370 · function

```
const FString & Electra::FDashMPD_DescriptorType::GetID() const
```

Границы Ctags · строки 370–370

```
370 Возвращает ID
```

<a id="sym-444422"></a>

## Electra::FDashMPD_DescriptorType::GetWellKnownDescriptors

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 372 · function

```
const TArray<TSharedPtrTS<IDashMPDElement>> & Electra::FDashMPD_DescriptorType::GetWellKnownDescriptors() const
```

Границы Ctags · строки 372–373

```
373 Возвращает WellKnownDescriptors
```

<a id="sym-444423"></a>

## Electra::FDashMPD_DescriptorType::GetCustomElementAndAttributeJSON

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 377 · function

```
const FString & Electra::FDashMPD_DescriptorType::GetCustomElementAndAttributeJSON() const
```

Границы Ctags · строки 377–378

```
378 Возвращает CustomElementAndAttributeJSON
```

<a id="sym-444424"></a>

## Electra::FDashMPD_DescriptorType::SetCustomElementAndAttributeJSON

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 379 · function

```
void Electra::FDashMPD_DescriptorType::SetCustomElementAndAttributeJSON(const FString & InCustomElementAndAttributeJSON)
```

Выполняет присваивание CustomElementAndAttributeJSON из InCustomElementAndAttributeJSON. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 379–380

```
380 Записывает в CustomElementAndAttributeJSON значение InCustomElementAndAttributeJSON
```

<a id="sym-444425"></a>

## Electra::FDashMPD_DescriptorType::SetSchemeIdUri

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 382 · function

```
void Electra::FDashMPD_DescriptorType::SetSchemeIdUri(const FString & InSchemeIdUri)
```

Выполняет присваивание SchemeIdUri из InSchemeIdUri. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 382–382

```
382 Записывает в SchemeIdUri значение InSchemeIdUri
```

<a id="sym-444426"></a>

## Electra::FDashMPD_DescriptorType::SetValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 383 · function

```
void Electra::FDashMPD_DescriptorType::SetValue(const FString & InValue)
```

Выполняет присваивание Value из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 383–383

```
383 Записывает в Value значение InValue
```

<a id="sym-444427"></a>

## Electra::FDashMPD_DescriptorType::SetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 384 · function

```
void Electra::FDashMPD_DescriptorType::SetID(const FString & InID)
```

Выполняет присваивание ID из InID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 384–384

```
384 Записывает в ID значение InID
```

<a id="sym-444428"></a>

## Electra::FDashMPD_DescriptorType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 387 · prototype

```
bool Electra::FDashMPD_DescriptorType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445440)

<a id="sym-444429"></a>

## Electra::FDashMPD_DescriptorType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 388 · prototype

```
bool Electra::FDashMPD_DescriptorType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445441)

<a id="sym-444430"></a>

## Electra::FDashMPD_DescriptorType::ReplaceChildElementWithRemoteEntities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 389 · prototype

```
int32 Electra::FDashMPD_DescriptorType::ReplaceChildElementWithRemoteEntities(TSharedPtrTS<IDashMPDElement> Element,const FDashMPD_RootEntities & NewRootEntities,int64 OldResolveID,int64 NewResolveID)
```

[Разбор связанной реализации](symbols-0446.md#sym-445442)

<a id="sym-444431"></a>

## Electra::FDashMPD_ProgramInformationType::FDashMPD_ProgramInformationType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 408 · function

```
Electra::FDashMPD_ProgramInformationType::FDashMPD_ProgramInformationType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 408–409

```
408 Инициализирует — : Super(Name, Data)
409 Пустое тело функции.
```

<a id="sym-444432"></a>

## Electra::FDashMPD_ProgramInformationType::~FDashMPD_ProgramInformationType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 410 · prototype

```
Electra::FDashMPD_ProgramInformationType::~FDashMPD_ProgramInformationType()
```

Явное объявление · строки 410–410

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444433"></a>

## Electra::FDashMPD_ProgramInformationType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 411 · function

```
EType Electra::FDashMPD_ProgramInformationType::GetElementType() const
```

AST · строки 411–412

```
412 Возвращает EType::ProgramInformation
```

<a id="sym-444434"></a>

## Electra::FDashMPD_ProgramInformationType::GetTitle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 414 · function

```
TSharedPtrTS<FDashMPD_OtherType> Electra::FDashMPD_ProgramInformationType::GetTitle() const
```

AST · строки 414–414

```
414 Возвращает Title
```

<a id="sym-444435"></a>

## Electra::FDashMPD_ProgramInformationType::GetSource

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 415 · function

```
TSharedPtrTS<FDashMPD_OtherType> Electra::FDashMPD_ProgramInformationType::GetSource() const
```

AST · строки 415–415

```
415 Возвращает Source
```

<a id="sym-444436"></a>

## Electra::FDashMPD_ProgramInformationType::GetCopyright

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 416 · function

```
TSharedPtrTS<FDashMPD_OtherType> Electra::FDashMPD_ProgramInformationType::GetCopyright() const
```

AST · строки 416–416

```
416 Возвращает Copyright
```

<a id="sym-444437"></a>

## Electra::FDashMPD_ProgramInformationType::GetLanguage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 417 · function

```
const FString & Electra::FDashMPD_ProgramInformationType::GetLanguage() const
```

Границы Ctags · строки 417–417

```
417 Возвращает Language
```

<a id="sym-444438"></a>

## Electra::FDashMPD_ProgramInformationType::GetMoreInformationURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 418 · function

```
const FString & Electra::FDashMPD_ProgramInformationType::GetMoreInformationURL() const
```

Границы Ctags · строки 418–418

```
418 Возвращает MoreInformationURL
```

<a id="sym-444439"></a>

## Electra::FDashMPD_ProgramInformationType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 421 · prototype

```
bool Electra::FDashMPD_ProgramInformationType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445433)

<a id="sym-444440"></a>

## Electra::FDashMPD_ProgramInformationType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 422 · prototype

```
bool Electra::FDashMPD_ProgramInformationType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445434)

<a id="sym-444441"></a>

## Electra::FDashMPD_EventType::FDashMPD_EventType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 439 · function

```
Electra::FDashMPD_EventType::FDashMPD_EventType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 439–440

```
439 Инициализирует — : Super(Name, Data)
440 Пустое тело функции.
```

<a id="sym-444442"></a>

## Electra::FDashMPD_EventType::~FDashMPD_EventType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 441 · prototype

```
Electra::FDashMPD_EventType::~FDashMPD_EventType()
```

Явное объявление · строки 441–441

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444443"></a>

## Electra::FDashMPD_EventType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 442 · function

```
EType Electra::FDashMPD_EventType::GetElementType() const
```

AST · строки 442–443

```
443 Возвращает EType::Event
```

<a id="sym-444444"></a>

## Electra::FDashMPD_EventType::GetPresentationTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 445 · function

```
uint64 Electra::FDashMPD_EventType::GetPresentationTime() const
```

AST · строки 445–445

```
445 Возвращает PresentationTime
```

<a id="sym-444445"></a>

## Electra::FDashMPD_EventType::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 446 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_EventType::GetDuration() const
```

Границы Ctags · строки 446–446

```
446 Возвращает Duration
```

<a id="sym-444446"></a>

## Electra::FDashMPD_EventType::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 447 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_EventType::GetID() const
```

Границы Ctags · строки 447–447

```
447 Возвращает ID
```

<a id="sym-444447"></a>

## Electra::FDashMPD_EventType::GetContentEncoding

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 448 · function

```
const FString & Electra::FDashMPD_EventType::GetContentEncoding() const
```

Границы Ctags · строки 448–448

```
448 Возвращает ContentEncoding
```

<a id="sym-444448"></a>

## Electra::FDashMPD_EventType::GetMessageData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 449 · function

```
const FString & Electra::FDashMPD_EventType::GetMessageData() const
```

Границы Ctags · строки 449–449

```
449 Возвращает MessageData
```

<a id="sym-444449"></a>

## Electra::FDashMPD_EventType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 452 · prototype

```
bool Electra::FDashMPD_EventType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445443)

<a id="sym-444450"></a>

## Electra::FDashMPD_EventStreamType::FDashMPD_EventStreamType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 471 · function

```
Electra::FDashMPD_EventStreamType::FDashMPD_EventStreamType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 471–472

```
471 Инициализирует — : Super(Name, Data)
472 Пустое тело функции.
```

<a id="sym-444451"></a>

## Electra::FDashMPD_EventStreamType::~FDashMPD_EventStreamType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 473 · prototype

```
Electra::FDashMPD_EventStreamType::~FDashMPD_EventStreamType()
```

Явное объявление · строки 473–473

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444452"></a>

## Electra::FDashMPD_EventStreamType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 474 · function

```
EType Electra::FDashMPD_EventStreamType::GetElementType() const
```

AST · строки 474–475

```
475 Возвращает EType::EventStream
```

<a id="sym-444453"></a>

## Electra::FDashMPD_EventStreamType::GetEvents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 477 · function

```
const TArray<TSharedPtrTS<FDashMPD_EventType>> & Electra::FDashMPD_EventStreamType::GetEvents() const
```

Границы Ctags · строки 477–477

```
477 Возвращает Events
```

<a id="sym-444454"></a>

## Electra::FDashMPD_EventStreamType::GetSchemeIdUri

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 479 · function

```
const FString & Electra::FDashMPD_EventStreamType::GetSchemeIdUri() const
```

Границы Ctags · строки 479–479

```
479 Возвращает SchemeIdUri
```

<a id="sym-444455"></a>

## Electra::FDashMPD_EventStreamType::GetValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 480 · function

```
const FString & Electra::FDashMPD_EventStreamType::GetValue() const
```

Границы Ctags · строки 480–480

```
480 Возвращает Value
```

<a id="sym-444456"></a>

## Electra::FDashMPD_EventStreamType::GetTimescale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 481 · function

```
const TMediaOptionalValue<uint32> & Electra::FDashMPD_EventStreamType::GetTimescale() const
```

Границы Ctags · строки 481–481

```
481 Возвращает Timescale
```

<a id="sym-444457"></a>

## Electra::FDashMPD_EventStreamType::GetPresentationTimeOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 482 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_EventStreamType::GetPresentationTimeOffset() const
```

Границы Ctags · строки 482–482

```
482 Возвращает PresentationTimeOffset
```

<a id="sym-444458"></a>

## Electra::FDashMPD_EventStreamType::GetXLink

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 483 · function

```
FXLink & Electra::FDashMPD_EventStreamType::GetXLink()
```

Границы Ctags · строки 483–483

```
483 Возвращает XLink
```

<a id="sym-444459"></a>

## Electra::FDashMPD_EventStreamType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 486 · prototype

```
bool Electra::FDashMPD_EventStreamType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445444)

<a id="sym-444460"></a>

## Electra::FDashMPD_EventStreamType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 487 · prototype

```
bool Electra::FDashMPD_EventStreamType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445445)

<a id="sym-444461"></a>

## Electra::FDashMPD_ContentComponentType::FDashMPD_ContentComponentType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 508 · function

```
Electra::FDashMPD_ContentComponentType::FDashMPD_ContentComponentType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 508–509

```
508 Инициализирует — : Super(Name, Data)
509 Пустое тело функции.
```

<a id="sym-444462"></a>

## Electra::FDashMPD_ContentComponentType::~FDashMPD_ContentComponentType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 510 · prototype

```
Electra::FDashMPD_ContentComponentType::~FDashMPD_ContentComponentType()
```

Явное объявление · строки 510–510

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444463"></a>

## Electra::FDashMPD_ContentComponentType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 511 · function

```
EType Electra::FDashMPD_ContentComponentType::GetElementType() const
```

AST · строки 511–512

```
512 Возвращает EType::ContentComponent
```

<a id="sym-444464"></a>

## Electra::FDashMPD_ContentComponentType::GetAccessibilities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 514 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_ContentComponentType::GetAccessibilities() const
```

Границы Ctags · строки 514–514

```
514 Возвращает Accessibilities
```

<a id="sym-444465"></a>

## Electra::FDashMPD_ContentComponentType::GetRoles

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 515 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_ContentComponentType::GetRoles() const
```

Границы Ctags · строки 515–515

```
515 Возвращает Roles
```

<a id="sym-444466"></a>

## Electra::FDashMPD_ContentComponentType::GetRatings

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 516 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_ContentComponentType::GetRatings() const
```

Границы Ctags · строки 516–516

```
516 Возвращает Ratings
```

<a id="sym-444467"></a>

## Electra::FDashMPD_ContentComponentType::GetViewpoints

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 517 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_ContentComponentType::GetViewpoints() const
```

Границы Ctags · строки 517–517

```
517 Возвращает Viewpoints
```

<a id="sym-444468"></a>

## Electra::FDashMPD_ContentComponentType::GetID_AsStr

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 519 · function

```
const FString & Electra::FDashMPD_ContentComponentType::GetID_AsStr() const
```

Границы Ctags · строки 519–519

```
519 Возвращает ID_AsStr
```

<a id="sym-444469"></a>

## Electra::FDashMPD_ContentComponentType::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 520 · function

```
const uint64 & Electra::FDashMPD_ContentComponentType::GetID() const
```

Границы Ctags · строки 520–520

```
520 Возвращает ID
```

<a id="sym-444470"></a>

## Electra::FDashMPD_ContentComponentType::GetLanguage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 521 · function

```
const FString & Electra::FDashMPD_ContentComponentType::GetLanguage() const
```

Границы Ctags · строки 521–521

```
521 Возвращает Language
```

<a id="sym-444471"></a>

## Electra::FDashMPD_ContentComponentType::GetContentType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 522 · function

```
const FString & Electra::FDashMPD_ContentComponentType::GetContentType() const
```

Границы Ctags · строки 522–522

```
522 Возвращает ContentType
```

<a id="sym-444472"></a>

## Electra::FDashMPD_ContentComponentType::GetPAR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 523 · function

```
const FTimeFraction & Electra::FDashMPD_ContentComponentType::GetPAR() const
```

Границы Ctags · строки 523–523

```
523 Возвращает PAR
```

<a id="sym-444473"></a>

## Electra::FDashMPD_ContentComponentType::GetTag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 524 · function

```
const FString & Electra::FDashMPD_ContentComponentType::GetTag() const
```

Границы Ctags · строки 524–524

```
524 Возвращает Tag
```

<a id="sym-444474"></a>

## Electra::FDashMPD_ContentComponentType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 527 · prototype

```
bool Electra::FDashMPD_ContentComponentType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445452)

<a id="sym-444475"></a>

## Electra::FDashMPD_ContentComponentType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 528 · prototype

```
bool Electra::FDashMPD_ContentComponentType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445453)

<a id="sym-444476"></a>

## Electra::FDashMPD_SegmentTimelineType::FSElement::FSElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 558 · function

```
Electra::FDashMPD_SegmentTimelineType::FSElement::FSElement()
```

AST · строки 558–565

```
560 Записывает в HaveT значение 0
561 Записывает в HaveN значение 0
562 Записывает в HaveD значение 0
563 Записывает в HaveR значение 0
564 Записывает в HaveK значение 0
```

<a id="sym-444477"></a>

## Electra::FDashMPD_SegmentTimelineType::FDashMPD_SegmentTimelineType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 578 · function

```
Electra::FDashMPD_SegmentTimelineType::FDashMPD_SegmentTimelineType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 578–579

```
578 Инициализирует — : Super(Name, Data)
579 Пустое тело функции.
```

<a id="sym-444478"></a>

## Electra::FDashMPD_SegmentTimelineType::~FDashMPD_SegmentTimelineType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 580 · prototype

```
Electra::FDashMPD_SegmentTimelineType::~FDashMPD_SegmentTimelineType()
```

Явное объявление · строки 580–580

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444479"></a>

## Electra::FDashMPD_SegmentTimelineType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 581 · function

```
EType Electra::FDashMPD_SegmentTimelineType::GetElementType() const
```

AST · строки 581–582

```
582 Возвращает EType::SegmentTimeline
```

<a id="sym-444480"></a>

## Electra::FDashMPD_SegmentTimelineType::GetS_Elements

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 584 · function

```
const TChunkedArray<FSElement,20480> & Electra::FDashMPD_SegmentTimelineType::GetS_Elements() const
```

Границы Ctags · строки 584–584

```
584 Возвращает S_Elements
```

<a id="sym-444481"></a>

## Electra::FDashMPD_SegmentTimelineType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 587 · prototype

```
bool Electra::FDashMPD_SegmentTimelineType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445508)

<a id="sym-444482"></a>

## Electra::FDashMPD_SegmentTimelineType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 588 · prototype

```
bool Electra::FDashMPD_SegmentTimelineType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445509)

<a id="sym-444483"></a>

## Electra::FDashMPD_SegmentTimelineType::ProcessClose

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 589 · prototype

```
bool Electra::FDashMPD_SegmentTimelineType::ProcessClose(FManifestParserDASH * Builder,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-0446.md#sym-445510)

<a id="sym-444484"></a>

## Electra::FDashMPD_FailoverContentType::FFCSElement::FFCSElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 609 · function

```
Electra::FDashMPD_FailoverContentType::FFCSElement::FFCSElement()
```

AST · строки 609–613

```
611 Записывает в HaveT значение 0
612 Записывает в HaveD значение 0
```

<a id="sym-444485"></a>

## Electra::FDashMPD_FailoverContentType::FDashMPD_FailoverContentType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 620 · function

```
Electra::FDashMPD_FailoverContentType::FDashMPD_FailoverContentType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 620–621

```
620 Инициализирует — : Super(Name, Data)
621 Пустое тело функции.
```

<a id="sym-444486"></a>

## Electra::FDashMPD_FailoverContentType::~FDashMPD_FailoverContentType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 622 · prototype

```
Electra::FDashMPD_FailoverContentType::~FDashMPD_FailoverContentType()
```

Явное объявление · строки 622–622

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444487"></a>

## Electra::FDashMPD_FailoverContentType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 623 · function

```
EType Electra::FDashMPD_FailoverContentType::GetElementType() const
```

AST · строки 623–624

```
624 Возвращает EType::FailoverContent
```

<a id="sym-444488"></a>

## Electra::FDashMPD_FailoverContentType::GetFCS_Elements

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 626 · function

```
const TChunkedArray<FFCSElement,3072> & Electra::FDashMPD_FailoverContentType::GetFCS_Elements() const
```

Границы Ctags · строки 626–626

```
626 Возвращает FCS_Elements
```

<a id="sym-444489"></a>

## Electra::FDashMPD_FailoverContentType::GetValid

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 628 · function

```
bool Electra::FDashMPD_FailoverContentType::GetValid() const
```

AST · строки 628–628

```
628 Возвращает bValid
```

<a id="sym-444490"></a>

## Electra::FDashMPD_FailoverContentType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 631 · prototype

```
bool Electra::FDashMPD_FailoverContentType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445513)

<a id="sym-444491"></a>

## Electra::FDashMPD_FailoverContentType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 632 · prototype

```
bool Electra::FDashMPD_FailoverContentType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445514)

<a id="sym-444492"></a>

## Electra::FDashMPD_FailoverContentType::ProcessClose

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 633 · prototype

```
bool Electra::FDashMPD_FailoverContentType::ProcessClose(FManifestParserDASH * Builder,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-0446.md#sym-445515)

<a id="sym-444493"></a>

## Electra::FDashMPD_SegmentBaseType::FDashMPD_SegmentBaseType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 651 · function

```
Electra::FDashMPD_SegmentBaseType::FDashMPD_SegmentBaseType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 651–652

```
651 Инициализирует — : Super(Name, Data)
652 Пустое тело функции.
```

<a id="sym-444494"></a>

## Electra::FDashMPD_SegmentBaseType::~FDashMPD_SegmentBaseType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 653 · prototype

```
Electra::FDashMPD_SegmentBaseType::~FDashMPD_SegmentBaseType()
```

Явное объявление · строки 653–653

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444495"></a>

## Electra::FDashMPD_SegmentBaseType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 654 · function

```
EType Electra::FDashMPD_SegmentBaseType::GetElementType() const
```

AST · строки 654–655

```
655 Возвращает EType::SegmentBase
```

<a id="sym-444496"></a>

## Electra::FDashMPD_SegmentBaseType::GetInitialization

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 657 · function

```
TSharedPtrTS<FDashMPD_URLType> Electra::FDashMPD_SegmentBaseType::GetInitialization() const
```

AST · строки 657–657

```
657 Возвращает Initialization
```

<a id="sym-444497"></a>

## Electra::FDashMPD_SegmentBaseType::GetRepresentationIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 658 · function

```
TSharedPtrTS<FDashMPD_URLType> Electra::FDashMPD_SegmentBaseType::GetRepresentationIndex() const
```

AST · строки 658–658

```
658 Возвращает RepresentationIndex
```

<a id="sym-444498"></a>

## Electra::FDashMPD_SegmentBaseType::GetFailoverContent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 659 · function

```
TSharedPtrTS<FDashMPD_FailoverContentType> Electra::FDashMPD_SegmentBaseType::GetFailoverContent() const
```

AST · строки 659–659

```
659 Возвращает FailoverContent
```

<a id="sym-444499"></a>

## Electra::FDashMPD_SegmentBaseType::GetTimescale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 661 · function

```
const TMediaOptionalValue<uint32> & Electra::FDashMPD_SegmentBaseType::GetTimescale() const
```

Границы Ctags · строки 661–661

```
661 Возвращает Timescale
```

<a id="sym-444500"></a>

## Electra::FDashMPD_SegmentBaseType::GetPresentationTimeOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 662 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_SegmentBaseType::GetPresentationTimeOffset() const
```

Границы Ctags · строки 662–662

```
662 Возвращает PresentationTimeOffset
```

<a id="sym-444501"></a>

## Electra::FDashMPD_SegmentBaseType::GetEptDelta

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 663 · function

```
const TMediaOptionalValue<int32> & Electra::FDashMPD_SegmentBaseType::GetEptDelta() const
```

Границы Ctags · строки 663–663

```
663 Возвращает EptDelta
```

<a id="sym-444502"></a>

## Electra::FDashMPD_SegmentBaseType::GetPresentationDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 665 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_SegmentBaseType::GetPresentationDuration() const
```

Границы Ctags · строки 665–665

```
665 Возвращает PresentationDuration
```

<a id="sym-444503"></a>

## Electra::FDashMPD_SegmentBaseType::GetTimeShiftBufferDepth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 666 · function

```
const FTimeValue & Electra::FDashMPD_SegmentBaseType::GetTimeShiftBufferDepth() const
```

Границы Ctags · строки 666–666

```
666 Возвращает TimeShiftBufferDepth
```

<a id="sym-444504"></a>

## Electra::FDashMPD_SegmentBaseType::GetIndexRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 667 · function

```
const FString & Electra::FDashMPD_SegmentBaseType::GetIndexRange() const
```

Границы Ctags · строки 667–667

```
667 Возвращает IndexRange
```

<a id="sym-444505"></a>

## Electra::FDashMPD_SegmentBaseType::GetIndexRangeExact

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 668 · function

```
bool Electra::FDashMPD_SegmentBaseType::GetIndexRangeExact() const
```

AST · строки 668–668

```
668 Возвращает bIndexRangeExact
```

<a id="sym-444506"></a>

## Electra::FDashMPD_SegmentBaseType::GetAvailabilityTimeOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 669 · function

```
const FTimeValue & Electra::FDashMPD_SegmentBaseType::GetAvailabilityTimeOffset() const
```

Границы Ctags · строки 669–669

```
669 Возвращает AvailabilityTimeOffset
```

<a id="sym-444507"></a>

## Electra::FDashMPD_SegmentBaseType::GetAvailabilityTimeComplete

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 670 · function

```
const TMediaOptionalValue<bool> & Electra::FDashMPD_SegmentBaseType::GetAvailabilityTimeComplete() const
```

Границы Ctags · строки 670–670

```
670 Возвращает bAvailabilityTimeComplete
```

<a id="sym-444508"></a>

## Electra::FDashMPD_SegmentBaseType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 673 · prototype

```
bool Electra::FDashMPD_SegmentBaseType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445501)

<a id="sym-444509"></a>

## Electra::FDashMPD_SegmentBaseType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 674 · prototype

```
bool Electra::FDashMPD_SegmentBaseType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445502)

<a id="sym-444510"></a>

## Electra::FDashMPD_MultipleSegmentBaseType::FDashMPD_MultipleSegmentBaseType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 701 · function

```
Electra::FDashMPD_MultipleSegmentBaseType::FDashMPD_MultipleSegmentBaseType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 701–702

```
701 Инициализирует — : Super(Name, Data)
702 Пустое тело функции.
```

<a id="sym-444511"></a>

## Electra::FDashMPD_MultipleSegmentBaseType::~FDashMPD_MultipleSegmentBaseType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 703 · prototype

```
Electra::FDashMPD_MultipleSegmentBaseType::~FDashMPD_MultipleSegmentBaseType()
```

Явное объявление · строки 703–703

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444512"></a>

## Electra::FDashMPD_MultipleSegmentBaseType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 704 · function

```
EType Electra::FDashMPD_MultipleSegmentBaseType::GetElementType() const
```

AST · строки 704–705

```
705 Возвращает EType::MultipleSegmentBase
```

<a id="sym-444513"></a>

## Electra::FDashMPD_MultipleSegmentBaseType::GetSegmentTimeline

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 707 · function

```
TSharedPtrTS<FDashMPD_SegmentTimelineType> Electra::FDashMPD_MultipleSegmentBaseType::GetSegmentTimeline() const
```

AST · строки 707–707

```
707 Возвращает SegmentTimeline
```

<a id="sym-444514"></a>

## Electra::FDashMPD_MultipleSegmentBaseType::GetBitstreamSwitching

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 708 · function

```
TSharedPtrTS<FDashMPD_URLType> Electra::FDashMPD_MultipleSegmentBaseType::GetBitstreamSwitching() const
```

AST · строки 708–708

```
708 Возвращает BitstreamSwitching
```

<a id="sym-444515"></a>

## Electra::FDashMPD_MultipleSegmentBaseType::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 710 · function

```
const TMediaOptionalValue<uint32> & Electra::FDashMPD_MultipleSegmentBaseType::GetDuration() const
```

Границы Ctags · строки 710–710

```
710 Возвращает Duration
```

<a id="sym-444516"></a>

## Electra::FDashMPD_MultipleSegmentBaseType::GetStartNumber

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 711 · function

```
const TMediaOptionalValue<uint32> & Electra::FDashMPD_MultipleSegmentBaseType::GetStartNumber() const
```

Границы Ctags · строки 711–711

```
711 Возвращает StartNumber
```

<a id="sym-444517"></a>

## Electra::FDashMPD_MultipleSegmentBaseType::GetEndNumber

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 712 · function

```
const TMediaOptionalValue<uint32> & Electra::FDashMPD_MultipleSegmentBaseType::GetEndNumber() const
```

Границы Ctags · строки 712–712

```
712 Возвращает EndNumber
```

<a id="sym-444518"></a>

## Electra::FDashMPD_MultipleSegmentBaseType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 715 · prototype

```
bool Electra::FDashMPD_MultipleSegmentBaseType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445503)

<a id="sym-444519"></a>

## Electra::FDashMPD_MultipleSegmentBaseType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 716 · prototype

```
bool Electra::FDashMPD_MultipleSegmentBaseType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445504)

<a id="sym-444520"></a>

## Electra::FDashMPD_SegmentListType::FDashMPD_SegmentListType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 736 · function

```
Electra::FDashMPD_SegmentListType::FDashMPD_SegmentListType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 736–737

```
736 Инициализирует — : Super(Name, Data)
737 Пустое тело функции.
```

<a id="sym-444521"></a>

## Electra::FDashMPD_SegmentListType::~FDashMPD_SegmentListType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 738 · prototype

```
Electra::FDashMPD_SegmentListType::~FDashMPD_SegmentListType()
```

Явное объявление · строки 738–738

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444522"></a>

## Electra::FDashMPD_SegmentListType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 739 · function

```
EType Electra::FDashMPD_SegmentListType::GetElementType() const
```

AST · строки 739–740

```
740 Возвращает EType::SegmentList
```

<a id="sym-444523"></a>

## Electra::FDashMPD_SegmentListType::GetSegmentURLs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 742 · function

```
const TArray<TSharedPtrTS<FDashMPD_SegmentURLType>> & Electra::FDashMPD_SegmentListType::GetSegmentURLs() const
```

Границы Ctags · строки 742–742

```
742 Возвращает SegmentURLs
```

<a id="sym-444524"></a>

## Electra::FDashMPD_SegmentListType::GetXLink

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 744 · function

```
FXLink & Electra::FDashMPD_SegmentListType::GetXLink()
```

Границы Ctags · строки 744–744

```
744 Возвращает XLink
```

<a id="sym-444525"></a>

## Electra::FDashMPD_SegmentListType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 747 · prototype

```
bool Electra::FDashMPD_SegmentListType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445505)

<a id="sym-444526"></a>

## Electra::FDashMPD_SegmentListType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 748 · prototype

```
bool Electra::FDashMPD_SegmentListType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445506)

<a id="sym-444527"></a>

## Electra::FDashMPD_SegmentTemplateType::FDashMPD_SegmentTemplateType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 765 · function

```
Electra::FDashMPD_SegmentTemplateType::FDashMPD_SegmentTemplateType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 765–766

```
765 Инициализирует — : Super(Name, Data)
766 Пустое тело функции.
```

<a id="sym-444528"></a>

## Electra::FDashMPD_SegmentTemplateType::~FDashMPD_SegmentTemplateType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 767 · prototype

```
Electra::FDashMPD_SegmentTemplateType::~FDashMPD_SegmentTemplateType()
```

Явное объявление · строки 767–767

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444529"></a>

## Electra::FDashMPD_SegmentTemplateType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 768 · function

```
EType Electra::FDashMPD_SegmentTemplateType::GetElementType() const
```

AST · строки 768–769

```
769 Возвращает EType::SegmentTemplate
```

<a id="sym-444530"></a>

## Electra::FDashMPD_SegmentTemplateType::GetMediaTemplate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 773 · function

```
const FString & Electra::FDashMPD_SegmentTemplateType::GetMediaTemplate() const
```

Границы Ctags · строки 773–773

```
773 Возвращает Media
```

<a id="sym-444531"></a>

## Electra::FDashMPD_SegmentTemplateType::GetIndexTemplate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 774 · function

```
const FString & Electra::FDashMPD_SegmentTemplateType::GetIndexTemplate() const
```

Границы Ctags · строки 774–774

```
774 Возвращает Index
```

<a id="sym-444532"></a>

## Electra::FDashMPD_SegmentTemplateType::GetInitializationTemplate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 775 · function

```
const FString & Electra::FDashMPD_SegmentTemplateType::GetInitializationTemplate() const
```

Границы Ctags · строки 775–775

```
775 Возвращает Initialization
```

<a id="sym-444533"></a>

## Electra::FDashMPD_SegmentTemplateType::GetBitstreamSwitchingTemplate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 776 · function

```
const FString & Electra::FDashMPD_SegmentTemplateType::GetBitstreamSwitchingTemplate() const
```

Границы Ctags · строки 776–776

```
776 Возвращает BitstreamSwitching
```

<a id="sym-444534"></a>

## Electra::FDashMPD_SegmentTemplateType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 779 · prototype

```
bool Electra::FDashMPD_SegmentTemplateType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445507)

<a id="sym-444535"></a>

## Electra::FDashMPD_SubsetType::FDashMPD_SubsetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 797 · function

```
Electra::FDashMPD_SubsetType::FDashMPD_SubsetType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 797–798

```
797 Инициализирует — : Super(Name, Data)
798 Пустое тело функции.
```

<a id="sym-444536"></a>

## Electra::FDashMPD_SubsetType::~FDashMPD_SubsetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 799 · prototype

```
Electra::FDashMPD_SubsetType::~FDashMPD_SubsetType()
```

Явное объявление · строки 799–799

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444537"></a>

## Electra::FDashMPD_SubsetType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 800 · function

```
EType Electra::FDashMPD_SubsetType::GetElementType() const
```

AST · строки 800–801

```
801 Возвращает EType::Subset
```

<a id="sym-444538"></a>

## Electra::FDashMPD_SubsetType::GetContains

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 803 · function

```
const TArray<uint64> & Electra::FDashMPD_SubsetType::GetContains() const
```

Границы Ctags · строки 803–803

```
803 Возвращает Contains
```

<a id="sym-444539"></a>

## Electra::FDashMPD_SubsetType::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 804 · function

```
const FString & Electra::FDashMPD_SubsetType::GetID() const
```

Границы Ctags · строки 804–804

```
804 Возвращает ID
```

<a id="sym-444540"></a>

## Electra::FDashMPD_SubsetType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 807 · prototype

```
bool Electra::FDashMPD_SubsetType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445458)

<a id="sym-444541"></a>

## Electra::FDashMPD_SubsetType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 808 · prototype

```
bool Electra::FDashMPD_SubsetType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445459)

<a id="sym-444542"></a>

## Electra::FDashMPD_SwitchingType::FDashMPD_SwitchingType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 823 · function

```
Electra::FDashMPD_SwitchingType::FDashMPD_SwitchingType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 823–824

```
823 Инициализирует — : Super(Name, Data)
824 Пустое тело функции.
```

<a id="sym-444543"></a>

## Electra::FDashMPD_SwitchingType::~FDashMPD_SwitchingType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 825 · prototype

```
Electra::FDashMPD_SwitchingType::~FDashMPD_SwitchingType()
```

Явное объявление · строки 825–825

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444544"></a>

## Electra::FDashMPD_SwitchingType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 826 · function

```
EType Electra::FDashMPD_SwitchingType::GetElementType() const
```

AST · строки 826–827

```
827 Возвращает EType::Switching
```

<a id="sym-444545"></a>

## Electra::FDashMPD_SwitchingType::GetInterval

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 829 · function

```
uint64 Electra::FDashMPD_SwitchingType::GetInterval() const
```

AST · строки 829–829

```
829 Возвращает Interval
```

<a id="sym-444546"></a>

## Electra::FDashMPD_SwitchingType::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 830 · function

```
const FString & Electra::FDashMPD_SwitchingType::GetType() const
```

Границы Ctags · строки 830–830

```
830 Возвращает Type
```

<a id="sym-444547"></a>

## Electra::FDashMPD_SwitchingType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 833 · prototype

```
bool Electra::FDashMPD_SwitchingType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445460)

<a id="sym-444548"></a>

## Electra::FDashMPD_SwitchingType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 834 · prototype

```
bool Electra::FDashMPD_SwitchingType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445461)

<a id="sym-444549"></a>

## Electra::FDashMPD_RandomAccessType::FDashMPD_RandomAccessType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 849 · function

```
Electra::FDashMPD_RandomAccessType::FDashMPD_RandomAccessType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 849–850

```
849 Инициализирует — : Super(Name, Data)
850 Пустое тело функции.
```

<a id="sym-444550"></a>

## Electra::FDashMPD_RandomAccessType::~FDashMPD_RandomAccessType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 851 · prototype

```
Electra::FDashMPD_RandomAccessType::~FDashMPD_RandomAccessType()
```

Явное объявление · строки 851–851

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444551"></a>

## Electra::FDashMPD_RandomAccessType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 852 · function

```
EType Electra::FDashMPD_RandomAccessType::GetElementType() const
```

AST · строки 852–853

```
853 Возвращает EType::RandomAccess
```

<a id="sym-444552"></a>

## Electra::FDashMPD_RandomAccessType::GetInterval

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 855 · function

```
uint64 Electra::FDashMPD_RandomAccessType::GetInterval() const
```

AST · строки 855–855

```
855 Возвращает Interval
```

<a id="sym-444553"></a>

## Electra::FDashMPD_RandomAccessType::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 856 · function

```
const FString & Electra::FDashMPD_RandomAccessType::GetType() const
```

Границы Ctags · строки 856–856

```
856 Возвращает Type
```

<a id="sym-444554"></a>

## Electra::FDashMPD_RandomAccessType::GetMinBufferTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 857 · function

```
const FTimeValue & Electra::FDashMPD_RandomAccessType::GetMinBufferTime() const
```

Границы Ctags · строки 857–857

```
857 Возвращает MinBufferTime
```

<a id="sym-444555"></a>

## Electra::FDashMPD_RandomAccessType::GetBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 858 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_RandomAccessType::GetBandwidth() const
```

Границы Ctags · строки 858–858

```
858 Возвращает Bandwidth
```

<a id="sym-444556"></a>

## Electra::FDashMPD_RandomAccessType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 861 · prototype

```
bool Electra::FDashMPD_RandomAccessType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445462)

<a id="sym-444557"></a>

## Electra::FDashMPD_RandomAccessType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 862 · prototype

```
bool Electra::FDashMPD_RandomAccessType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445463)

<a id="sym-444558"></a>

## Electra::FDashMPD_LabelType::FDashMPD_LabelType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 879 · function

```
Electra::FDashMPD_LabelType::FDashMPD_LabelType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 879–880

```
879 Инициализирует — : Super(Name, Data)
880 Пустое тело функции.
```

<a id="sym-444559"></a>

## Electra::FDashMPD_LabelType::~FDashMPD_LabelType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 881 · prototype

```
Electra::FDashMPD_LabelType::~FDashMPD_LabelType()
```

Явное объявление · строки 881–881

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444560"></a>

## Electra::FDashMPD_LabelType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 882 · function

```
EType Electra::FDashMPD_LabelType::GetElementType() const
```

AST · строки 882–883

```
883 Возвращает EType::Label
```

<a id="sym-444561"></a>

## Electra::FDashMPD_LabelType::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 885 · function

```
uint64 Electra::FDashMPD_LabelType::GetID() const
```

AST · строки 885–885

```
885 Возвращает ID
```

<a id="sym-444562"></a>

## Electra::FDashMPD_LabelType::GetLanguage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 886 · function

```
const FString & Electra::FDashMPD_LabelType::GetLanguage() const
```

Границы Ctags · строки 886–886

```
886 Возвращает Language
```

<a id="sym-444563"></a>

## Electra::FDashMPD_LabelType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 889 · prototype

```
bool Electra::FDashMPD_LabelType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445464)

<a id="sym-444564"></a>

## Electra::FDashMPD_LabelType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 890 · prototype

```
bool Electra::FDashMPD_LabelType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445465)

<a id="sym-444565"></a>

## Electra::FDashMPD_ProducerReferenceTimeType::FDashMPD_ProducerReferenceTimeType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 905 · function

```
Electra::FDashMPD_ProducerReferenceTimeType::FDashMPD_ProducerReferenceTimeType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 905–906

```
905 Инициализирует — : Super(Name, Data)
906 Пустое тело функции.
```

<a id="sym-444566"></a>

## Electra::FDashMPD_ProducerReferenceTimeType::~FDashMPD_ProducerReferenceTimeType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 907 · prototype

```
Electra::FDashMPD_ProducerReferenceTimeType::~FDashMPD_ProducerReferenceTimeType()
```

Явное объявление · строки 907–907

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444567"></a>

## Electra::FDashMPD_ProducerReferenceTimeType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 908 · function

```
EType Electra::FDashMPD_ProducerReferenceTimeType::GetElementType() const
```

AST · строки 908–909

```
909 Возвращает EType::ProducerReferenceTime
```

<a id="sym-444568"></a>

## Electra::FDashMPD_ProducerReferenceTimeType::GetUTCTiming

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 911 · function

```
TSharedPtrTS<FDashMPD_DescriptorType> Electra::FDashMPD_ProducerReferenceTimeType::GetUTCTiming() const
```

AST · строки 911–911

```
911 Возвращает UTCTiming
```

<a id="sym-444569"></a>

## Electra::FDashMPD_ProducerReferenceTimeType::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 913 · function

```
uint32 Electra::FDashMPD_ProducerReferenceTimeType::GetID() const
```

AST · строки 913–913

```
913 Возвращает (uint32)ID
```

<a id="sym-444570"></a>

## Electra::FDashMPD_ProducerReferenceTimeType::GetInband

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 914 · function

```
bool Electra::FDashMPD_ProducerReferenceTimeType::GetInband() const
```

AST · строки 914–914

```
914 Возвращает bInband
```

<a id="sym-444571"></a>

## Electra::FDashMPD_ProducerReferenceTimeType::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 915 · function

```
const FString & Electra::FDashMPD_ProducerReferenceTimeType::GetType() const
```

Границы Ctags · строки 915–915

```
915 Возвращает Type
```

<a id="sym-444572"></a>

## Electra::FDashMPD_ProducerReferenceTimeType::GetApplicationScheme

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 916 · function

```
const FString & Electra::FDashMPD_ProducerReferenceTimeType::GetApplicationScheme() const
```

Границы Ctags · строки 916–916

```
916 Возвращает ApplicationScheme
```

<a id="sym-444573"></a>

## Electra::FDashMPD_ProducerReferenceTimeType::GetWallclockTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 917 · function

```
const FString & Electra::FDashMPD_ProducerReferenceTimeType::GetWallclockTime() const
```

Границы Ctags · строки 917–917

```
917 Возвращает WallclockTime
```

<a id="sym-444574"></a>

## Electra::FDashMPD_ProducerReferenceTimeType::GetPresentationTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 918 · function

```
uint64 Electra::FDashMPD_ProducerReferenceTimeType::GetPresentationTime() const
```

AST · строки 918–918

```
918 Возвращает PresentationTime
```

<a id="sym-444575"></a>

## Electra::FDashMPD_ProducerReferenceTimeType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 921 · prototype

```
bool Electra::FDashMPD_ProducerReferenceTimeType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445466)

<a id="sym-444576"></a>

## Electra::FDashMPD_ProducerReferenceTimeType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 922 · prototype

```
bool Electra::FDashMPD_ProducerReferenceTimeType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445467)

<a id="sym-444577"></a>

## Electra::FDashMPD_LeapSecondInformationType::FDashMPD_LeapSecondInformationType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 943 · function

```
Electra::FDashMPD_LeapSecondInformationType::FDashMPD_LeapSecondInformationType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 943–944

```
943 Инициализирует — : Super(Name, Data)
944 Пустое тело функции.
```

<a id="sym-444578"></a>

## Electra::FDashMPD_LeapSecondInformationType::~FDashMPD_LeapSecondInformationType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 945 · prototype

```
Electra::FDashMPD_LeapSecondInformationType::~FDashMPD_LeapSecondInformationType()
```

Явное объявление · строки 945–945

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444579"></a>

## Electra::FDashMPD_LeapSecondInformationType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 946 · function

```
EType Electra::FDashMPD_LeapSecondInformationType::GetElementType() const
```

AST · строки 946–947

```
947 Возвращает EType::LeapSecondInformation
```

<a id="sym-444580"></a>

## Electra::FDashMPD_LeapSecondInformationType::GetAvailabilityStartLeapOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 949 · function

```
int64 Electra::FDashMPD_LeapSecondInformationType::GetAvailabilityStartLeapOffset() const
```

AST · строки 949–949

```
949 Возвращает AvailabilityStartLeapOffset
```

<a id="sym-444581"></a>

## Electra::FDashMPD_LeapSecondInformationType::GetNextAvailabilityStartLeapOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 950 · function

```
const TMediaOptionalValue<int64> & Electra::FDashMPD_LeapSecondInformationType::GetNextAvailabilityStartLeapOffset() const
```

Границы Ctags · строки 950–950

```
950 Возвращает NextAvailabilityStartLeapOffset
```

<a id="sym-444582"></a>

## Electra::FDashMPD_LeapSecondInformationType::GetNextLeapChangeTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 951 · function

```
const FTimeValue & Electra::FDashMPD_LeapSecondInformationType::GetNextLeapChangeTime() const
```

Границы Ctags · строки 951–951

```
951 Возвращает NextLeapChangeTime
```

<a id="sym-444583"></a>

## Electra::FDashMPD_LeapSecondInformationType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 954 · prototype

```
bool Electra::FDashMPD_LeapSecondInformationType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445468)

<a id="sym-444584"></a>

## Electra::FDashMPD_UIntVWithIDType::FDashMPD_UIntVWithIDType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 970 · function

```
Electra::FDashMPD_UIntVWithIDType::FDashMPD_UIntVWithIDType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 970–971

```
970 Инициализирует — : Super(Name, Data)
971 Пустое тело функции.
```

<a id="sym-444585"></a>

## Electra::FDashMPD_UIntVWithIDType::~FDashMPD_UIntVWithIDType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 972 · prototype

```
Electra::FDashMPD_UIntVWithIDType::~FDashMPD_UIntVWithIDType()
```

Явное объявление · строки 972–972

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444586"></a>

## Electra::FDashMPD_UIntVWithIDType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 973 · function

```
EType Electra::FDashMPD_UIntVWithIDType::GetElementType() const
```

AST · строки 973–974

```
974 Возвращает EType::UIntVWithID
```

<a id="sym-444587"></a>

## Electra::FDashMPD_UIntVWithIDType::GetElements

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 976 · function

```
const TArray<uint32> & Electra::FDashMPD_UIntVWithIDType::GetElements() const
```

Границы Ctags · строки 976–976

```
976 Возвращает Elements
```

<a id="sym-444588"></a>

## Electra::FDashMPD_UIntVWithIDType::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 978 · function

```
uint64 Electra::FDashMPD_UIntVWithIDType::GetID() const
```

AST · строки 978–978

```
978 Возвращает ID
```

<a id="sym-444589"></a>

## Electra::FDashMPD_UIntVWithIDType::GetProfiles

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 979 · function

```
const TArray<FString> & Electra::FDashMPD_UIntVWithIDType::GetProfiles() const
```

Границы Ctags · строки 979–979

```
979 Возвращает Profiles
```

<a id="sym-444590"></a>

## Electra::FDashMPD_UIntVWithIDType::GetContentType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 980 · function

```
const FString & Electra::FDashMPD_UIntVWithIDType::GetContentType() const
```

Границы Ctags · строки 980–980

```
980 Возвращает ContentType
```

<a id="sym-444591"></a>

## Electra::FDashMPD_UIntVWithIDType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 983 · prototype

```
bool Electra::FDashMPD_UIntVWithIDType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445480)

<a id="sym-444592"></a>

## Electra::FDashMPD_UIntVWithIDType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 984 · prototype

```
bool Electra::FDashMPD_UIntVWithIDType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445481)

<a id="sym-444593"></a>

## Electra::FDashMPD_UIntVWithIDType::ProcessClose

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 985 · prototype

```
bool Electra::FDashMPD_UIntVWithIDType::ProcessClose(FManifestParserDASH * Builder,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-0446.md#sym-445482)

<a id="sym-444594"></a>

## Electra::FDashMPD_UIntPairsWithIDType::FDashMPD_UIntPairsWithIDType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1003 · function

```
Electra::FDashMPD_UIntPairsWithIDType::FDashMPD_UIntPairsWithIDType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 1003–1004

```
1003 Инициализирует — : Super(Name, Data)
1004 Пустое тело функции.
```

<a id="sym-444595"></a>

## Electra::FDashMPD_UIntPairsWithIDType::~FDashMPD_UIntPairsWithIDType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1005 · prototype

```
Electra::FDashMPD_UIntPairsWithIDType::~FDashMPD_UIntPairsWithIDType()
```

Явное объявление · строки 1005–1005

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444596"></a>

## Electra::FDashMPD_UIntPairsWithIDType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1006 · function

```
EType Electra::FDashMPD_UIntPairsWithIDType::GetElementType() const
```

AST · строки 1006–1007

```
1007 Возвращает EType::UIntPairsWithID
```

<a id="sym-444597"></a>

## Electra::FDashMPD_UIntPairsWithIDType::GetElements

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1009 · function

```
const TArray<uint32> & Electra::FDashMPD_UIntPairsWithIDType::GetElements() const
```

Границы Ctags · строки 1009–1009

```
1009 Возвращает Elements
```

<a id="sym-444598"></a>

## Electra::FDashMPD_UIntPairsWithIDType::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1011 · function

```
const FString & Electra::FDashMPD_UIntPairsWithIDType::GetType() const
```

Границы Ctags · строки 1011–1011

```
1011 Возвращает Type
```

<a id="sym-444599"></a>

## Electra::FDashMPD_UIntPairsWithIDType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1014 · prototype

```
bool Electra::FDashMPD_UIntPairsWithIDType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445483)

<a id="sym-444600"></a>

## Electra::FDashMPD_UIntPairsWithIDType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1015 · prototype

```
bool Electra::FDashMPD_UIntPairsWithIDType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445484)

<a id="sym-444601"></a>

## Electra::FDashMPD_UIntPairsWithIDType::ProcessClose

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1016 · prototype

```
bool Electra::FDashMPD_UIntPairsWithIDType::ProcessClose(FManifestParserDASH * Builder,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-0446.md#sym-445485)

<a id="sym-444602"></a>

## Electra::FDashMPD_OperatingBandwidthType::FDashMPD_OperatingBandwidthType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1032 · function

```
Electra::FDashMPD_OperatingBandwidthType::FDashMPD_OperatingBandwidthType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 1032–1033

```
1032 Инициализирует — : Super(Name, Data)
1033 Пустое тело функции.
```

<a id="sym-444603"></a>

## Electra::FDashMPD_OperatingBandwidthType::~FDashMPD_OperatingBandwidthType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1034 · prototype

```
Electra::FDashMPD_OperatingBandwidthType::~FDashMPD_OperatingBandwidthType()
```

Явное объявление · строки 1034–1034

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444604"></a>

## Electra::FDashMPD_OperatingBandwidthType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1035 · function

```
EType Electra::FDashMPD_OperatingBandwidthType::GetElementType() const
```

AST · строки 1035–1036

```
1036 Возвращает EType::OperatingBandwidth
```

<a id="sym-444605"></a>

## Electra::FDashMPD_OperatingBandwidthType::GetMediaType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1038 · function

```
const FString & Electra::FDashMPD_OperatingBandwidthType::GetMediaType() const
```

Границы Ctags · строки 1038–1038

```
1038 Возвращает MediaType
```

<a id="sym-444606"></a>

## Electra::FDashMPD_OperatingBandwidthType::GetMin

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1039 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_OperatingBandwidthType::GetMin() const
```

Границы Ctags · строки 1039–1039

```
1039 Возвращает Min
```

<a id="sym-444607"></a>

## Electra::FDashMPD_OperatingBandwidthType::GetMax

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1040 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_OperatingBandwidthType::GetMax() const
```

Границы Ctags · строки 1040–1040

```
1040 Возвращает Max
```

<a id="sym-444608"></a>

## Electra::FDashMPD_OperatingBandwidthType::GetTarget

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1041 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_OperatingBandwidthType::GetTarget() const
```

Границы Ctags · строки 1041–1041

```
1041 Возвращает Target
```

<a id="sym-444609"></a>

## Electra::FDashMPD_OperatingBandwidthType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1044 · prototype

```
bool Electra::FDashMPD_OperatingBandwidthType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445486)

<a id="sym-444610"></a>

## Electra::FDashMPD_OperatingBandwidthType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1045 · prototype

```
bool Electra::FDashMPD_OperatingBandwidthType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445487)

<a id="sym-444611"></a>

## Electra::FDashMPD_OperatingQualityType::FDashMPD_OperatingQualityType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1062 · function

```
Electra::FDashMPD_OperatingQualityType::FDashMPD_OperatingQualityType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 1062–1063

```
1062 Инициализирует — : Super(Name, Data)
1063 Пустое тело функции.
```

<a id="sym-444612"></a>

## Electra::FDashMPD_OperatingQualityType::~FDashMPD_OperatingQualityType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1064 · prototype

```
Electra::FDashMPD_OperatingQualityType::~FDashMPD_OperatingQualityType()
```

Явное объявление · строки 1064–1064

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444613"></a>

## Electra::FDashMPD_OperatingQualityType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1065 · function

```
EType Electra::FDashMPD_OperatingQualityType::GetElementType() const
```

AST · строки 1065–1066

```
1066 Возвращает EType::OperatingQuality
```

<a id="sym-444614"></a>

## Electra::FDashMPD_OperatingQualityType::GetMediaType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1068 · function

```
const FString & Electra::FDashMPD_OperatingQualityType::GetMediaType() const
```

Границы Ctags · строки 1068–1068

```
1068 Возвращает MediaType
```

<a id="sym-444615"></a>

## Electra::FDashMPD_OperatingQualityType::GetMin

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1069 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_OperatingQualityType::GetMin() const
```

Границы Ctags · строки 1069–1069

```
1069 Возвращает Min
```

<a id="sym-444616"></a>

## Electra::FDashMPD_OperatingQualityType::GetMax

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1070 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_OperatingQualityType::GetMax() const
```

Границы Ctags · строки 1070–1070

```
1070 Возвращает Max
```

<a id="sym-444617"></a>

## Electra::FDashMPD_OperatingQualityType::GetTarget

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1071 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_OperatingQualityType::GetTarget() const
```

Границы Ctags · строки 1071–1071

```
1071 Возвращает Target
```

<a id="sym-444618"></a>

## Electra::FDashMPD_OperatingQualityType::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1072 · function

```
const FString & Electra::FDashMPD_OperatingQualityType::GetType() const
```

Границы Ctags · строки 1072–1072

```
1072 Возвращает Type
```

<a id="sym-444619"></a>

## Electra::FDashMPD_OperatingQualityType::GetMaxDifference

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1073 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_OperatingQualityType::GetMaxDifference() const
```

Границы Ctags · строки 1073–1073

```
1073 Возвращает MaxDifference
```

<a id="sym-444620"></a>

## Electra::FDashMPD_OperatingQualityType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1076 · prototype

```
bool Electra::FDashMPD_OperatingQualityType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445488)

<a id="sym-444621"></a>

## Electra::FDashMPD_OperatingQualityType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1077 · prototype

```
bool Electra::FDashMPD_OperatingQualityType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445489)

<a id="sym-444622"></a>

## Electra::FDashMPD_PlaybackRateType::FDashMPD_PlaybackRateType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1096 · function

```
Electra::FDashMPD_PlaybackRateType::FDashMPD_PlaybackRateType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 1096–1097

```
1096 Инициализирует — : Super(Name, Data)
1097 Пустое тело функции.
```

<a id="sym-444623"></a>

## Electra::FDashMPD_PlaybackRateType::~FDashMPD_PlaybackRateType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1098 · prototype

```
Electra::FDashMPD_PlaybackRateType::~FDashMPD_PlaybackRateType()
```

Явное объявление · строки 1098–1098

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444624"></a>

## Electra::FDashMPD_PlaybackRateType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1099 · function

```
EType Electra::FDashMPD_PlaybackRateType::GetElementType() const
```

AST · строки 1099–1100

```
1100 Возвращает EType::PlaybackRate
```

<a id="sym-444625"></a>

## Electra::FDashMPD_PlaybackRateType::GetMin

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1102 · function

```
const FTimeValue & Electra::FDashMPD_PlaybackRateType::GetMin() const
```

Границы Ctags · строки 1102–1102

```
1102 Возвращает Min
```

<a id="sym-444626"></a>

## Electra::FDashMPD_PlaybackRateType::GetMax

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1103 · function

```
const FTimeValue & Electra::FDashMPD_PlaybackRateType::GetMax() const
```

Границы Ctags · строки 1103–1103

```
1103 Возвращает Max
```

<a id="sym-444627"></a>

## Electra::FDashMPD_PlaybackRateType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1106 · prototype

```
bool Electra::FDashMPD_PlaybackRateType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445490)

<a id="sym-444628"></a>

## Electra::FDashMPD_PlaybackRateType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1107 · prototype

```
bool Electra::FDashMPD_PlaybackRateType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445491)

<a id="sym-444629"></a>

## Electra::FDashMPD_LatencyType::FDashMPD_LatencyType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1122 · function

```
Electra::FDashMPD_LatencyType::FDashMPD_LatencyType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 1122–1123

```
1122 Инициализирует — : Super(Name, Data)
1123 Пустое тело функции.
```

<a id="sym-444630"></a>

## Electra::FDashMPD_LatencyType::~FDashMPD_LatencyType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1124 · prototype

```
Electra::FDashMPD_LatencyType::~FDashMPD_LatencyType()
```

Явное объявление · строки 1124–1124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444631"></a>

## Electra::FDashMPD_LatencyType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1125 · function

```
EType Electra::FDashMPD_LatencyType::GetElementType() const
```

AST · строки 1125–1126

```
1126 Возвращает EType::Latency
```

<a id="sym-444632"></a>

## Electra::FDashMPD_LatencyType::GetQualityLatencies

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1128 · function

```
const TArray<TSharedPtrTS<FDashMPD_UIntPairsWithIDType>> & Electra::FDashMPD_LatencyType::GetQualityLatencies() const
```

Границы Ctags · строки 1128–1128

```
1128 Возвращает QualityLatencies
```

<a id="sym-444633"></a>

## Electra::FDashMPD_LatencyType::GetReferenceID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1130 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_LatencyType::GetReferenceID() const
```

Границы Ctags · строки 1130–1130

```
1130 Возвращает ReferenceID
```

<a id="sym-444634"></a>

## Electra::FDashMPD_LatencyType::GetTarget

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1131 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_LatencyType::GetTarget() const
```

Границы Ctags · строки 1131–1131

```
1131 Возвращает Target
```

<a id="sym-444635"></a>

## Electra::FDashMPD_LatencyType::GetMax

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1132 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_LatencyType::GetMax() const
```

Границы Ctags · строки 1132–1132

```
1132 Возвращает Max
```

<a id="sym-444636"></a>

## Electra::FDashMPD_LatencyType::GetMin

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1133 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_LatencyType::GetMin() const
```

Границы Ctags · строки 1133–1133

```
1133 Возвращает Min
```

<a id="sym-444637"></a>

## Electra::FDashMPD_LatencyType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1136 · prototype

```
bool Electra::FDashMPD_LatencyType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445492)

<a id="sym-444638"></a>

## Electra::FDashMPD_LatencyType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1137 · prototype

```
bool Electra::FDashMPD_LatencyType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445493)

<a id="sym-444639"></a>

## Electra::FDashMPD_ContentPopularityRateType::FPRElement::FPRElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1163 · function

```
Electra::FDashMPD_ContentPopularityRateType::FPRElement::FPRElement(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 1163–1164

```
1163 Инициализирует — : Super(Name, Data)
1164 Пустое тело функции.
```

<a id="sym-444640"></a>

## Electra::FDashMPD_ContentPopularityRateType::FPRElement::~FPRElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1165 · prototype

```
Electra::FDashMPD_ContentPopularityRateType::FPRElement::~FPRElement()
```

Явное объявление · строки 1165–1165

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444641"></a>

## Electra::FDashMPD_ContentPopularityRateType::FPRElement::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1166 · function

```
EType Electra::FDashMPD_ContentPopularityRateType::FPRElement::GetElementType() const
```

AST · строки 1166–1167

```
1167 Возвращает EType::ContentPopularityRate_PR
```

<a id="sym-444642"></a>

## Electra::FDashMPD_ContentPopularityRateType::FPRElement::GetPopularityRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1169 · function

```
uint64 Electra::FDashMPD_ContentPopularityRateType::FPRElement::GetPopularityRate() const
```

AST · строки 1169–1169

```
1169 Возвращает PopularityRate
```

<a id="sym-444643"></a>

## Electra::FDashMPD_ContentPopularityRateType::FPRElement::GetStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1170 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_ContentPopularityRateType::FPRElement::GetStart() const
```

Границы Ctags · строки 1170–1170

```
1170 Возвращает Start
```

<a id="sym-444644"></a>

## Electra::FDashMPD_ContentPopularityRateType::FPRElement::GetR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1171 · function

```
int32 Electra::FDashMPD_ContentPopularityRateType::FPRElement::GetR() const
```

AST · строки 1171–1171

```
1171 Возвращает R
```

<a id="sym-444645"></a>

## Electra::FDashMPD_ContentPopularityRateType::FPRElement::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1174 · prototype

```
bool Electra::FDashMPD_ContentPopularityRateType::FPRElement::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445473)

<a id="sym-444646"></a>

## Electra::FDashMPD_ContentPopularityRateType::FDashMPD_ContentPopularityRateType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1183 · function

```
Electra::FDashMPD_ContentPopularityRateType::FDashMPD_ContentPopularityRateType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 1183–1184

```
1183 Инициализирует — : Super(Name, Data)
1184 Пустое тело функции.
```

<a id="sym-444647"></a>

## Electra::FDashMPD_ContentPopularityRateType::~FDashMPD_ContentPopularityRateType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1185 · prototype

```
Electra::FDashMPD_ContentPopularityRateType::~FDashMPD_ContentPopularityRateType()
```

Явное объявление · строки 1185–1185

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444648"></a>

## Electra::FDashMPD_ContentPopularityRateType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1186 · function

```
EType Electra::FDashMPD_ContentPopularityRateType::GetElementType() const
```

AST · строки 1186–1187

```
1187 Возвращает EType::ContentPopularityRate
```

<a id="sym-444649"></a>

## Electra::FDashMPD_ContentPopularityRateType::GetPR_Elements

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1189 · function

```
const TArray<TSharedPtrTS<FPRElement>> & Electra::FDashMPD_ContentPopularityRateType::GetPR_Elements() const
```

Границы Ctags · строки 1189–1189

```
1189 Возвращает PR_Elements
```

<a id="sym-444650"></a>

## Electra::FDashMPD_ContentPopularityRateType::GetSource

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1191 · function

```
const FString & Electra::FDashMPD_ContentPopularityRateType::GetSource() const
```

Границы Ctags · строки 1191–1191

```
1191 Возвращает Source
```

<a id="sym-444651"></a>

## Electra::FDashMPD_ContentPopularityRateType::GetSource_Description

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1192 · function

```
const FString & Electra::FDashMPD_ContentPopularityRateType::GetSource_Description() const
```

Границы Ctags · строки 1192–1192

```
1192 Возвращает Source_Description
```

<a id="sym-444652"></a>

## Electra::FDashMPD_ContentPopularityRateType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1195 · prototype

```
bool Electra::FDashMPD_ContentPopularityRateType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445474)

<a id="sym-444653"></a>

## Electra::FDashMPD_ContentPopularityRateType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1196 · prototype

```
bool Electra::FDashMPD_ContentPopularityRateType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445475)

<a id="sym-444654"></a>

## Electra::FDashMPD_ContentSteeringType::FDashMPD_ContentSteeringType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1215 · function

```
Electra::FDashMPD_ContentSteeringType::FDashMPD_ContentSteeringType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 1215–1216

```
1215 Инициализирует — : Super(Name, Data)
1216 Пустое тело функции.
```

<a id="sym-444655"></a>

## Electra::FDashMPD_ContentSteeringType::~FDashMPD_ContentSteeringType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1217 · prototype

```
Electra::FDashMPD_ContentSteeringType::~FDashMPD_ContentSteeringType()
```

Явное объявление · строки 1217–1217

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444656"></a>

## Electra::FDashMPD_ContentSteeringType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1218 · function

```
EType Electra::FDashMPD_ContentSteeringType::GetElementType() const
```

AST · строки 1218–1219

```
1219 Возвращает EType::ContentSteering
```

<a id="sym-444657"></a>

## Electra::FDashMPD_ContentSteeringType::GetContentSteeringServer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1221 · function

```
const FString & Electra::FDashMPD_ContentSteeringType::GetContentSteeringServer() const
```

Возвращает результат GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1221–1221

```
1221 Возвращает GetData()
```

<a id="sym-444658"></a>

## Electra::FDashMPD_ContentSteeringType::GetProxyServerURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1222 · function

```
const FString & Electra::FDashMPD_ContentSteeringType::GetProxyServerURL() const
```

Границы Ctags · строки 1222–1222

```
1222 Возвращает ProxyServerURL
```

<a id="sym-444659"></a>

## Electra::FDashMPD_ContentSteeringType::GetDefaultServiceLocation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1223 · function

```
const FString & Electra::FDashMPD_ContentSteeringType::GetDefaultServiceLocation() const
```

Границы Ctags · строки 1223–1223

```
1223 Возвращает DefaultServiceLocation
```

<a id="sym-444660"></a>

## Electra::FDashMPD_ContentSteeringType::QueryBeforeStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1224 · function

```
bool Electra::FDashMPD_ContentSteeringType::QueryBeforeStart() const
```

AST · строки 1224–1224

```
1224 Возвращает bQueryBeforeStart
```

<a id="sym-444661"></a>

## Electra::FDashMPD_ContentSteeringType::ClientRequirement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1225 · function

```
bool Electra::FDashMPD_ContentSteeringType::ClientRequirement() const
```

AST · строки 1225–1225

```
1225 Возвращает bClientRequirement
```

<a id="sym-444662"></a>

## Electra::FDashMPD_ContentSteeringType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1228 · prototype

```
bool Electra::FDashMPD_ContentSteeringType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445469)

<a id="sym-444663"></a>

## Electra::FDashMPD_CMCDParametersType::FDashMPD_CMCDParametersType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1246 · function

```
Electra::FDashMPD_CMCDParametersType::FDashMPD_CMCDParametersType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 1246–1252

```
1246 Инициализирует — : Super(Name, Data)
1248 Записывает в Mode значение TEXT("query")
1251 Вызывает IncludeInRequests.Add(TEXT("segment"))
```

<a id="sym-444664"></a>

## Electra::FDashMPD_CMCDParametersType::~FDashMPD_CMCDParametersType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1253 · prototype

```
Electra::FDashMPD_CMCDParametersType::~FDashMPD_CMCDParametersType()
```

Явное объявление · строки 1253–1253

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444665"></a>

## Electra::FDashMPD_CMCDParametersType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1254 · function

```
EType Electra::FDashMPD_CMCDParametersType::GetElementType() const
```

AST · строки 1254–1255

```
1255 Возвращает EType::CMCDParameters
```

<a id="sym-444666"></a>

## Electra::FDashMPD_CMCDParametersType::GetVersion

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1257 · function

```
int32 Electra::FDashMPD_CMCDParametersType::GetVersion() const
```

AST · строки 1257–1257

```
1257 Возвращает Version
```

<a id="sym-444667"></a>

## Electra::FDashMPD_CMCDParametersType::GetIncludeInRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1258 · function

```
const TArray<FString> & Electra::FDashMPD_CMCDParametersType::GetIncludeInRequests() const
```

Границы Ctags · строки 1258–1258

```
1258 Возвращает IncludeInRequests
```

<a id="sym-444668"></a>

## Electra::FDashMPD_CMCDParametersType::GetKeys

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1259 · function

```
const TArray<FString> & Electra::FDashMPD_CMCDParametersType::GetKeys() const
```

Границы Ctags · строки 1259–1259

```
1259 Возвращает Keys
```

<a id="sym-444669"></a>

## Electra::FDashMPD_CMCDParametersType::GetMode

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1260 · function

```
const FString & Electra::FDashMPD_CMCDParametersType::GetMode() const
```

Границы Ctags · строки 1260–1260

```
1260 Возвращает Mode
```

<a id="sym-444670"></a>

## Electra::FDashMPD_CMCDParametersType::GetContentID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1261 · function

```
const FString & Electra::FDashMPD_CMCDParametersType::GetContentID() const
```

Границы Ctags · строки 1261–1261

```
1261 Возвращает ContentID
```

<a id="sym-444671"></a>

## Electra::FDashMPD_CMCDParametersType::GetSessionID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1262 · function

```
const FString & Electra::FDashMPD_CMCDParametersType::GetSessionID() const
```

Границы Ctags · строки 1262–1262

```
1262 Возвращает SessionID
```

<a id="sym-444672"></a>

## Electra::FDashMPD_CMCDParametersType::GetSchemeIdUri

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1263 · function

```
const FString & Electra::FDashMPD_CMCDParametersType::GetSchemeIdUri() const
```

Границы Ctags · строки 1263–1263

```
1263 Возвращает SchemeIdUri
```

<a id="sym-444673"></a>

## Electra::FDashMPD_CMCDParametersType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1265 · prototype

```
bool Electra::FDashMPD_CMCDParametersType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445472)

<a id="sym-444674"></a>

## Electra::FDashMPD_ClientDataReportingType::FDashMPD_ClientDataReportingType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1280 · function

```
Electra::FDashMPD_ClientDataReportingType::FDashMPD_ClientDataReportingType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 1280–1281

```
1280 Инициализирует — : Super(Name, Data)
1281 Пустое тело функции.
```

<a id="sym-444675"></a>

## Electra::FDashMPD_ClientDataReportingType::~FDashMPD_ClientDataReportingType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1282 · prototype

```
Electra::FDashMPD_ClientDataReportingType::~FDashMPD_ClientDataReportingType()
```

Явное объявление · строки 1282–1282

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444676"></a>

## Electra::FDashMPD_ClientDataReportingType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1283 · function

```
EType Electra::FDashMPD_ClientDataReportingType::GetElementType() const
```

AST · строки 1283–1284

```
1284 Возвращает EType::ClientDataReporting
```

<a id="sym-444677"></a>

## Electra::FDashMPD_ClientDataReportingType::GetServiceLocations

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1286 · function

```
const TArray<FString> & Electra::FDashMPD_ClientDataReportingType::GetServiceLocations() const
```

Границы Ctags · строки 1286–1286

```
1286 Возвращает ServiceLocations
```

<a id="sym-444678"></a>

## Electra::FDashMPD_ClientDataReportingType::GetAdaptationSets

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1287 · function

```
const TArray<FString> & Electra::FDashMPD_ClientDataReportingType::GetAdaptationSets() const
```

Границы Ctags · строки 1287–1287

```
1287 Возвращает AdaptationSets
```

<a id="sym-444679"></a>

## Electra::FDashMPD_ClientDataReportingType::GetCMCDParameters_Elements

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1289 · function

```
const TArray<TSharedPtrTS<FDashMPD_CMCDParametersType>> & Electra::FDashMPD_ClientDataReportingType::GetCMCDParameters_Elements() const
```

Границы Ctags · строки 1289–1289

```
1289 Возвращает CMCDParameters_Elements
```

<a id="sym-444680"></a>

## Electra::FDashMPD_ClientDataReportingType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1291 · prototype

```
bool Electra::FDashMPD_ClientDataReportingType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445470)

<a id="sym-444681"></a>

## Electra::FDashMPD_ClientDataReportingType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1292 · prototype

```
bool Electra::FDashMPD_ClientDataReportingType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445471)

<a id="sym-444682"></a>

## Electra::FDashMPD_ServiceDescriptionType::FDashMPD_ServiceDescriptionType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1308 · function

```
Electra::FDashMPD_ServiceDescriptionType::FDashMPD_ServiceDescriptionType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 1308–1309

```
1308 Инициализирует — : Super(Name, Data)
1309 Пустое тело функции.
```

<a id="sym-444683"></a>

## Electra::FDashMPD_ServiceDescriptionType::~FDashMPD_ServiceDescriptionType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1310 · prototype

```
Electra::FDashMPD_ServiceDescriptionType::~FDashMPD_ServiceDescriptionType()
```

Явное объявление · строки 1310–1310

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444684"></a>

## Electra::FDashMPD_ServiceDescriptionType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1311 · function

```
EType Electra::FDashMPD_ServiceDescriptionType::GetElementType() const
```

AST · строки 1311–1312

```
1312 Возвращает EType::ServiceDescription
```

<a id="sym-444685"></a>

## Electra::FDashMPD_ServiceDescriptionType::GetScopes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1314 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_ServiceDescriptionType::GetScopes() const
```

Границы Ctags · строки 1314–1314

```
1314 Возвращает Scopes
```

<a id="sym-444686"></a>

## Electra::FDashMPD_ServiceDescriptionType::GetLatencies

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1315 · function

```
const TArray<TSharedPtrTS<FDashMPD_LatencyType>> & Electra::FDashMPD_ServiceDescriptionType::GetLatencies() const
```

Границы Ctags · строки 1315–1315

```
1315 Возвращает Latencies
```

<a id="sym-444687"></a>

## Electra::FDashMPD_ServiceDescriptionType::GetPlaybackRates

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1316 · function

```
const TArray<TSharedPtrTS<FDashMPD_PlaybackRateType>> & Electra::FDashMPD_ServiceDescriptionType::GetPlaybackRates() const
```

Границы Ctags · строки 1316–1316

```
1316 Возвращает PlaybackRates
```

<a id="sym-444688"></a>

## Electra::FDashMPD_ServiceDescriptionType::GetOperatingQualities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1317 · function

```
const TArray<TSharedPtrTS<FDashMPD_OperatingQualityType>> & Electra::FDashMPD_ServiceDescriptionType::GetOperatingQualities() const
```

Границы Ctags · строки 1317–1317

```
1317 Возвращает OperatingQualities
```

<a id="sym-444689"></a>

## Electra::FDashMPD_ServiceDescriptionType::GetOperatingBandwidths

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1318 · function

```
const TArray<TSharedPtrTS<FDashMPD_OperatingBandwidthType>> & Electra::FDashMPD_ServiceDescriptionType::GetOperatingBandwidths() const
```

Границы Ctags · строки 1318–1318

```
1318 Возвращает OperatingBandwidths
```

<a id="sym-444690"></a>

## Electra::FDashMPD_ServiceDescriptionType::GetContentSteerings

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1319 · function

```
const TArray<TSharedPtrTS<FDashMPD_ContentSteeringType>> & Electra::FDashMPD_ServiceDescriptionType::GetContentSteerings() const
```

Границы Ctags · строки 1319–1319

```
1319 Возвращает ContentSteerings
```

<a id="sym-444691"></a>

## Electra::FDashMPD_ServiceDescriptionType::GetClientDataReportings

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1320 · function

```
const TArray<TSharedPtrTS<FDashMPD_ClientDataReportingType>> & Electra::FDashMPD_ServiceDescriptionType::GetClientDataReportings() const
```

Границы Ctags · строки 1320–1320

```
1320 Возвращает ClientDataReportings
```

<a id="sym-444692"></a>

## Electra::FDashMPD_ServiceDescriptionType::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1322 · function

```
uint32 Electra::FDashMPD_ServiceDescriptionType::GetID() const
```

AST · строки 1322–1322

```
1322 Возвращает (uint32) ID
```

<a id="sym-444693"></a>

## Electra::FDashMPD_ServiceDescriptionType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1325 · prototype

```
bool Electra::FDashMPD_ServiceDescriptionType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445494)

<a id="sym-444694"></a>

## Electra::FDashMPD_ServiceDescriptionType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1326 · prototype

```
bool Electra::FDashMPD_ServiceDescriptionType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445495)

<a id="sym-444695"></a>

## Electra::FDashMPD_ResyncType::FDashMPD_ResyncType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1349 · function

```
Electra::FDashMPD_ResyncType::FDashMPD_ResyncType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 1349–1350

```
1349 Инициализирует — : Super(Name, Data)
1350 Пустое тело функции.
```

<a id="sym-444696"></a>

## Electra::FDashMPD_ResyncType::~FDashMPD_ResyncType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1351 · prototype

```
Electra::FDashMPD_ResyncType::~FDashMPD_ResyncType()
```

Явное объявление · строки 1351–1351

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444697"></a>

## Electra::FDashMPD_ResyncType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1352 · function

```
EType Electra::FDashMPD_ResyncType::GetElementType() const
```

AST · строки 1352–1353

```
1353 Возвращает EType::Resync
```

<a id="sym-444698"></a>

## Electra::FDashMPD_ResyncType::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1355 · function

```
int32 Electra::FDashMPD_ResyncType::GetType() const
```

AST · строки 1355–1355

```
1355 Возвращает Type
```

<a id="sym-444699"></a>

## Electra::FDashMPD_ResyncType::GetdT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1356 · function

```
TMediaOptionalValue<uint32> Electra::FDashMPD_ResyncType::GetdT() const
```

AST · строки 1356–1356

```
1356 Возвращает dT
```

<a id="sym-444700"></a>

## Electra::FDashMPD_ResyncType::GetdIMax

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1357 · function

```
TMediaOptionalValue<double> Electra::FDashMPD_ResyncType::GetdIMax() const
```

AST · строки 1357–1357

```
1357 Возвращает dIMax
```

<a id="sym-444701"></a>

## Electra::FDashMPD_ResyncType::GetdIMin

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1358 · function

```
double Electra::FDashMPD_ResyncType::GetdIMin() const
```

AST · строки 1358–1358

```
1358 Возвращает dIMin
```

<a id="sym-444702"></a>

## Electra::FDashMPD_ResyncType::GetMarker

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1359 · function

```
bool Electra::FDashMPD_ResyncType::GetMarker() const
```

AST · строки 1359–1359

```
1359 Возвращает bMarker
```

<a id="sym-444703"></a>

## Electra::FDashMPD_ResyncType::GetRangeAccess

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1360 · function

```
bool Electra::FDashMPD_ResyncType::GetRangeAccess() const
```

AST · строки 1360–1360

```
1360 Возвращает bRangeAccess
```

<a id="sym-444704"></a>

## Electra::FDashMPD_ResyncType::GetIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1361 · function

```
const FString & Electra::FDashMPD_ResyncType::GetIndex() const
```

Границы Ctags · строки 1361–1361

```
1361 Возвращает Index
```

<a id="sym-444705"></a>

## Electra::FDashMPD_ResyncType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1364 · prototype

```
bool Electra::FDashMPD_ResyncType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445496)

<a id="sym-444706"></a>

## Electra::FDashMPD_ResyncType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1365 · prototype

```
bool Electra::FDashMPD_ResyncType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445497)

<a id="sym-444707"></a>

## Electra::FDashMPD_RepresentationBaseType::FDashMPD_RepresentationBaseType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1385 · function

```
Electra::FDashMPD_RepresentationBaseType::FDashMPD_RepresentationBaseType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 1385–1386

```
1385 Инициализирует — : Super(Name, Data)
1386 Пустое тело функции.
```

<a id="sym-444708"></a>

## Electra::FDashMPD_RepresentationBaseType::~FDashMPD_RepresentationBaseType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1387 · prototype

```
Electra::FDashMPD_RepresentationBaseType::~FDashMPD_RepresentationBaseType()
```

Явное объявление · строки 1387–1387

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444709"></a>

## Electra::FDashMPD_RepresentationBaseType::GetFramePackings

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1389 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_RepresentationBaseType::GetFramePackings() const
```

Границы Ctags · строки 1389–1389

```
1389 Возвращает FramePackings
```

<a id="sym-444710"></a>

## Electra::FDashMPD_RepresentationBaseType::GetAudioChannelConfigurations

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1390 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_RepresentationBaseType::GetAudioChannelConfigurations() const
```

Границы Ctags · строки 1390–1390

```
1390 Возвращает AudioChannelConfigurations
```

<a id="sym-444711"></a>

## Electra::FDashMPD_RepresentationBaseType::GetContentProtections

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1391 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_RepresentationBaseType::GetContentProtections() const
```

Границы Ctags · строки 1391–1391

```
1391 Возвращает ContentProtections
```

<a id="sym-444712"></a>

## Electra::FDashMPD_RepresentationBaseType::GetEssentialProperties

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1392 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_RepresentationBaseType::GetEssentialProperties() const
```

Границы Ctags · строки 1392–1392

```
1392 Возвращает EssentialProperties
```

<a id="sym-444713"></a>

## Electra::FDashMPD_RepresentationBaseType::GetSupplementalProperties

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1393 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_RepresentationBaseType::GetSupplementalProperties() const
```

Границы Ctags · строки 1393–1393

```
1393 Возвращает SupplementalProperties
```

<a id="sym-444714"></a>

## Electra::FDashMPD_RepresentationBaseType::GetInbandEventStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1394 · function

```
const TArray<TSharedPtrTS<FDashMPD_EventStreamType>> & Electra::FDashMPD_RepresentationBaseType::GetInbandEventStreams() const
```

Границы Ctags · строки 1394–1394

```
1394 Возвращает InbandEventStreams
```

<a id="sym-444715"></a>

## Electra::FDashMPD_RepresentationBaseType::GetSwitchings

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1395 · function

```
const TArray<TSharedPtrTS<FDashMPD_SwitchingType>> & Electra::FDashMPD_RepresentationBaseType::GetSwitchings() const
```

Границы Ctags · строки 1395–1395

```
1395 Возвращает Switchings
```

<a id="sym-444716"></a>

## Electra::FDashMPD_RepresentationBaseType::GetRandomAccesses

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1396 · function

```
const TArray<TSharedPtrTS<FDashMPD_RandomAccessType>> & Electra::FDashMPD_RepresentationBaseType::GetRandomAccesses() const
```

Границы Ctags · строки 1396–1396

```
1396 Возвращает RandomAccesses
```

<a id="sym-444717"></a>

## Electra::FDashMPD_RepresentationBaseType::GetGroupLabels

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1397 · function

```
const TArray<TSharedPtrTS<FDashMPD_LabelType>> & Electra::FDashMPD_RepresentationBaseType::GetGroupLabels() const
```

Границы Ctags · строки 1397–1397

```
1397 Возвращает GroupLabels
```

<a id="sym-444718"></a>

## Electra::FDashMPD_RepresentationBaseType::GetLabels

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1398 · function

```
const TArray<TSharedPtrTS<FDashMPD_LabelType>> & Electra::FDashMPD_RepresentationBaseType::GetLabels() const
```

Границы Ctags · строки 1398–1398

```
1398 Возвращает Labels
```

<a id="sym-444719"></a>

## Electra::FDashMPD_RepresentationBaseType::GetProducerReferenceTimes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1399 · function

```
const TArray<TSharedPtrTS<FDashMPD_ProducerReferenceTimeType>> & Electra::FDashMPD_RepresentationBaseType::GetProducerReferenceTimes() const
```

Границы Ctags · строки 1399–1399

```
1399 Возвращает ProducerReferenceTimes
```

<a id="sym-444720"></a>

## Electra::FDashMPD_RepresentationBaseType::GetContentPopularityRates

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1400 · function

```
const TArray<TSharedPtrTS<FDashMPD_ContentPopularityRateType>> & Electra::FDashMPD_RepresentationBaseType::GetContentPopularityRates() const
```

Границы Ctags · строки 1400–1400

```
1400 Возвращает ContentPopularityRates
```

<a id="sym-444721"></a>

## Electra::FDashMPD_RepresentationBaseType::GetResyncs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1401 · function

```
const TArray<TSharedPtrTS<FDashMPD_ResyncType>> & Electra::FDashMPD_RepresentationBaseType::GetResyncs() const
```

Границы Ctags · строки 1401–1401

```
1401 Возвращает Resyncs
```

<a id="sym-444722"></a>

## Electra::FDashMPD_RepresentationBaseType::GetProfiles

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1403 · function

```
const TArray<FString> & Electra::FDashMPD_RepresentationBaseType::GetProfiles() const
```

Границы Ctags · строки 1403–1403

```
1403 Возвращает Profiles
```

<a id="sym-444723"></a>

## Electra::FDashMPD_RepresentationBaseType::GetWidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1404 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_RepresentationBaseType::GetWidth() const
```

Границы Ctags · строки 1404–1404

```
1404 Возвращает Width
```

<a id="sym-444724"></a>

## Electra::FDashMPD_RepresentationBaseType::GetHeight

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1405 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_RepresentationBaseType::GetHeight() const
```

Границы Ctags · строки 1405–1405

```
1405 Возвращает Height
```

<a id="sym-444725"></a>

## Electra::FDashMPD_RepresentationBaseType::GetSAR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1406 · function

```
const FTimeFraction & Electra::FDashMPD_RepresentationBaseType::GetSAR() const
```

Границы Ctags · строки 1406–1406

```
1406 Возвращает SAR
```

<a id="sym-444726"></a>

## Electra::FDashMPD_RepresentationBaseType::GetFrameRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1407 · function

```
const FTimeFraction & Electra::FDashMPD_RepresentationBaseType::GetFrameRate() const
```

Границы Ctags · строки 1407–1407

```
1407 Возвращает FrameRate
```

<a id="sym-444727"></a>

## Electra::FDashMPD_RepresentationBaseType::GetAudioSamplingRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1408 · function

```
const TArray<uint64> & Electra::FDashMPD_RepresentationBaseType::GetAudioSamplingRate() const
```

Границы Ctags · строки 1408–1408

```
1408 Возвращает AudioSamplingRate
```

<a id="sym-444728"></a>

## Electra::FDashMPD_RepresentationBaseType::GetMimeType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1409 · function

```
const FString & Electra::FDashMPD_RepresentationBaseType::GetMimeType() const
```

Границы Ctags · строки 1409–1409

```
1409 Возвращает MimeType
```

<a id="sym-444729"></a>

## Electra::FDashMPD_RepresentationBaseType::GetSegmentProfiles

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1410 · function

```
const TArray<FString> & Electra::FDashMPD_RepresentationBaseType::GetSegmentProfiles() const
```

Границы Ctags · строки 1410–1410

```
1410 Возвращает SegmentProfiles
```

<a id="sym-444730"></a>

## Electra::FDashMPD_RepresentationBaseType::GetCodecs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1411 · function

```
const TArray<FString> & Electra::FDashMPD_RepresentationBaseType::GetCodecs() const
```

Границы Ctags · строки 1411–1411

```
1411 Возвращает Codecs
```

<a id="sym-444731"></a>

## Electra::FDashMPD_RepresentationBaseType::GetMaximumSAPPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1412 · function

```
const FTimeValue & Electra::FDashMPD_RepresentationBaseType::GetMaximumSAPPeriod() const
```

Границы Ctags · строки 1412–1412

```
1412 Возвращает MaximumSAPPeriod
```

<a id="sym-444732"></a>

## Electra::FDashMPD_RepresentationBaseType::GetStartWithSAP

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1413 · function

```
int64 Electra::FDashMPD_RepresentationBaseType::GetStartWithSAP() const
```

AST · строки 1413–1413

```
1413 Возвращает StartWithSAP
```

<a id="sym-444733"></a>

## Electra::FDashMPD_RepresentationBaseType::GetMaxPlayoutRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1414 · function

```
const FTimeValue & Electra::FDashMPD_RepresentationBaseType::GetMaxPlayoutRate() const
```

Границы Ctags · строки 1414–1414

```
1414 Возвращает MaxPlayoutRate
```

<a id="sym-444734"></a>

## Electra::FDashMPD_RepresentationBaseType::GetCodingDependency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1415 · function

```
const TMediaOptionalValue<bool> & Electra::FDashMPD_RepresentationBaseType::GetCodingDependency() const
```

Границы Ctags · строки 1415–1415

```
1415 Возвращает bCodingDependency
```

<a id="sym-444735"></a>

## Electra::FDashMPD_RepresentationBaseType::GetScanType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1416 · function

```
const FString & Electra::FDashMPD_RepresentationBaseType::GetScanType() const
```

Границы Ctags · строки 1416–1416

```
1416 Возвращает ScanType
```

<a id="sym-444736"></a>

## Electra::FDashMPD_RepresentationBaseType::GetSelectionPriority

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1417 · function

```
uint64 Electra::FDashMPD_RepresentationBaseType::GetSelectionPriority() const
```

AST · строки 1417–1417

```
1417 Возвращает SelectionPriority
```

<a id="sym-444737"></a>

## Electra::FDashMPD_RepresentationBaseType::GetTag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1418 · function

```
const FString & Electra::FDashMPD_RepresentationBaseType::GetTag() const
```

Границы Ctags · строки 1418–1418

```
1418 Возвращает Tag
```

<a id="sym-444738"></a>

## Electra::FDashMPD_RepresentationBaseType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1421 · prototype

```
bool Electra::FDashMPD_RepresentationBaseType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445449)

<a id="sym-444739"></a>

## Electra::FDashMPD_RepresentationBaseType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1422 · prototype

```
bool Electra::FDashMPD_RepresentationBaseType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445450)

<a id="sym-444740"></a>

## Electra::FDashMPD_RepresentationBaseType::ReplaceChildElementWithRemoteEntities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1423 · prototype

```
int32 Electra::FDashMPD_RepresentationBaseType::ReplaceChildElementWithRemoteEntities(TSharedPtrTS<IDashMPDElement> Element,const FDashMPD_RootEntities & NewRootEntities,int64 OldResolveID,int64 NewResolveID)
```

[Разбор связанной реализации](symbols-0446.md#sym-445451)

<a id="sym-444741"></a>

## Electra::FDashMPD_SubRepresentationType::FDashMPD_SubRepresentationType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1467 · function

```
Electra::FDashMPD_SubRepresentationType::FDashMPD_SubRepresentationType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 1467–1468

```
1467 Инициализирует — : Super(Name, Data)
1468 Пустое тело функции.
```

<a id="sym-444742"></a>

## Electra::FDashMPD_SubRepresentationType::~FDashMPD_SubRepresentationType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1469 · prototype

```
Electra::FDashMPD_SubRepresentationType::~FDashMPD_SubRepresentationType()
```

Явное объявление · строки 1469–1469

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444743"></a>

## Electra::FDashMPD_SubRepresentationType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1470 · function

```
EType Electra::FDashMPD_SubRepresentationType::GetElementType() const
```

AST · строки 1470–1471

```
1471 Возвращает EType::SubRepresentation
```

<a id="sym-444744"></a>

## Electra::FDashMPD_SubRepresentationType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1474 · prototype

```
bool Electra::FDashMPD_SubRepresentationType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445457)

<a id="sym-444745"></a>

## Electra::FDashMPD_InitializationSetType::FDashMPD_InitializationSetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1491 · function

```
Electra::FDashMPD_InitializationSetType::FDashMPD_InitializationSetType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 1491–1492

```
1491 Инициализирует — : Super(Name, Data)
1492 Пустое тело функции.
```

<a id="sym-444746"></a>

## Electra::FDashMPD_InitializationSetType::~FDashMPD_InitializationSetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1493 · prototype

```
Electra::FDashMPD_InitializationSetType::~FDashMPD_InitializationSetType()
```

Явное объявление · строки 1493–1493

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444747"></a>

## Electra::FDashMPD_InitializationSetType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1494 · function

```
EType Electra::FDashMPD_InitializationSetType::GetElementType() const
```

AST · строки 1494–1495

```
1495 Возвращает EType::InitializationSet
```

<a id="sym-444748"></a>

## Electra::FDashMPD_InitializationSetType::GetAccessibilities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1497 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_InitializationSetType::GetAccessibilities() const
```

Границы Ctags · строки 1497–1497

```
1497 Возвращает Accessibilities
```

<a id="sym-444749"></a>

## Electra::FDashMPD_InitializationSetType::GetRoles

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1498 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_InitializationSetType::GetRoles() const
```

Границы Ctags · строки 1498–1498

```
1498 Возвращает Roles
```

<a id="sym-444750"></a>

## Electra::FDashMPD_InitializationSetType::GetRatings

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1499 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_InitializationSetType::GetRatings() const
```

Границы Ctags · строки 1499–1499

```
1499 Возвращает Ratings
```

<a id="sym-444751"></a>

## Electra::FDashMPD_InitializationSetType::GetViewpoints

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1500 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_InitializationSetType::GetViewpoints() const
```

Границы Ctags · строки 1500–1500

```
1500 Возвращает Viewpoints
```

<a id="sym-444752"></a>

## Electra::FDashMPD_InitializationSetType::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1503 · function

```
uint64 Electra::FDashMPD_InitializationSetType::GetID() const
```

AST · строки 1503–1503

```
1503 Возвращает ID
```

<a id="sym-444753"></a>

## Electra::FDashMPD_InitializationSetType::GetInAllPeriods

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1504 · function

```
bool Electra::FDashMPD_InitializationSetType::GetInAllPeriods() const
```

AST · строки 1504–1504

```
1504 Возвращает bInAllPeriods
```

<a id="sym-444754"></a>

## Electra::FDashMPD_InitializationSetType::GetContentType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1505 · function

```
const FString & Electra::FDashMPD_InitializationSetType::GetContentType() const
```

Границы Ctags · строки 1505–1505

```
1505 Возвращает ContentType
```

<a id="sym-444755"></a>

## Electra::FDashMPD_InitializationSetType::GetPAR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1506 · function

```
const FTimeFraction & Electra::FDashMPD_InitializationSetType::GetPAR() const
```

Границы Ctags · строки 1506–1506

```
1506 Возвращает PAR
```

<a id="sym-444756"></a>

## Electra::FDashMPD_InitializationSetType::GetMaxWidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1507 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_InitializationSetType::GetMaxWidth() const
```

Границы Ctags · строки 1507–1507

```
1507 Возвращает MaxWidth
```

<a id="sym-444757"></a>

## Electra::FDashMPD_InitializationSetType::GetMaxHeight

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1508 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_InitializationSetType::GetMaxHeight() const
```

Границы Ctags · строки 1508–1508

```
1508 Возвращает MaxHeight
```

<a id="sym-444758"></a>

## Electra::FDashMPD_InitializationSetType::GetMaxFrameRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1509 · function

```
const FTimeFraction & Electra::FDashMPD_InitializationSetType::GetMaxFrameRate() const
```

Границы Ctags · строки 1509–1509

```
1509 Возвращает MaxFrameRate
```

<a id="sym-444759"></a>

## Electra::FDashMPD_InitializationSetType::GetInitialization

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1510 · function

```
const FString & Electra::FDashMPD_InitializationSetType::GetInitialization() const
```

Границы Ctags · строки 1510–1510

```
1510 Возвращает Initialization
```

<a id="sym-444760"></a>

## Electra::FDashMPD_InitializationSetType::GetXLink

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1511 · function

```
FXLink & Electra::FDashMPD_InitializationSetType::GetXLink()
```

Границы Ctags · строки 1511–1511

```
1511 Возвращает XLink
```

<a id="sym-444761"></a>

## Electra::FDashMPD_InitializationSetType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1514 · prototype

```
bool Electra::FDashMPD_InitializationSetType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445476)

<a id="sym-444762"></a>

## Electra::FDashMPD_InitializationSetType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1515 · prototype

```
bool Electra::FDashMPD_InitializationSetType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445477)

<a id="sym-444763"></a>

## Electra::FDashMPD_PreselectionType::FDashMPD_PreselectionType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1542 · function

```
Electra::FDashMPD_PreselectionType::FDashMPD_PreselectionType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 1542–1543

```
1542 Инициализирует — : Super(Name, Data)
1543 Пустое тело функции.
```

<a id="sym-444764"></a>

## Electra::FDashMPD_PreselectionType::~FDashMPD_PreselectionType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1544 · prototype

```
Electra::FDashMPD_PreselectionType::~FDashMPD_PreselectionType()
```

Явное объявление · строки 1544–1544

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444765"></a>

## Electra::FDashMPD_PreselectionType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1545 · function

```
EType Electra::FDashMPD_PreselectionType::GetElementType() const
```

AST · строки 1545–1546

```
1546 Возвращает EType::Preselection
```

<a id="sym-444766"></a>

## Electra::FDashMPD_PreselectionType::GetAccessibilities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1548 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_PreselectionType::GetAccessibilities() const
```

Границы Ctags · строки 1548–1548

```
1548 Возвращает Accessibilities
```

<a id="sym-444767"></a>

## Electra::FDashMPD_PreselectionType::GetRoles

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1549 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_PreselectionType::GetRoles() const
```

Границы Ctags · строки 1549–1549

```
1549 Возвращает Roles
```

<a id="sym-444768"></a>

## Electra::FDashMPD_PreselectionType::GetRatings

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1550 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_PreselectionType::GetRatings() const
```

Границы Ctags · строки 1550–1550

```
1550 Возвращает Ratings
```

<a id="sym-444769"></a>

## Electra::FDashMPD_PreselectionType::GetViewpoints

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1551 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_PreselectionType::GetViewpoints() const
```

Границы Ctags · строки 1551–1551

```
1551 Возвращает Viewpoints
```

<a id="sym-444770"></a>

## Electra::FDashMPD_PreselectionType::GetI

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1553 · function

```
const FString & Electra::FDashMPD_PreselectionType::GetI() const
```

Границы Ctags · строки 1553–1553

```
1553 Возвращает ID
```

<a id="sym-444771"></a>

## Electra::FDashMPD_PreselectionType::GetPreselectionComponents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1554 · function

```
const TArray<FString> & Electra::FDashMPD_PreselectionType::GetPreselectionComponents() const
```

Границы Ctags · строки 1554–1554

```
1554 Возвращает PreselectionComponents
```

<a id="sym-444772"></a>

## Electra::FDashMPD_PreselectionType::GetLanguage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1555 · function

```
const FString & Electra::FDashMPD_PreselectionType::GetLanguage() const
```

Границы Ctags · строки 1555–1555

```
1555 Возвращает Language
```

<a id="sym-444773"></a>

## Electra::FDashMPD_PreselectionType::GetOrder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1556 · function

```
const FString & Electra::FDashMPD_PreselectionType::GetOrder() const
```

Границы Ctags · строки 1556–1556

```
1556 Возвращает Order
```

<a id="sym-444774"></a>

## Electra::FDashMPD_PreselectionType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1559 · prototype

```
bool Electra::FDashMPD_PreselectionType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445478)

<a id="sym-444775"></a>

## Electra::FDashMPD_PreselectionType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1560 · prototype

```
bool Electra::FDashMPD_PreselectionType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445479)

<a id="sym-444776"></a>

## Electra::FDashMPD_RepresentationType::FDashMPD_RepresentationType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1582 · function

```
Electra::FDashMPD_RepresentationType::FDashMPD_RepresentationType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 1582–1583

```
1582 Инициализирует — : Super(Name, Data)
1583 Пустое тело функции.
```

<a id="sym-444777"></a>

## Electra::FDashMPD_RepresentationType::~FDashMPD_RepresentationType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1584 · prototype

```
Electra::FDashMPD_RepresentationType::~FDashMPD_RepresentationType()
```

Явное объявление · строки 1584–1584

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444778"></a>

## Electra::FDashMPD_RepresentationType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1585 · function

```
EType Electra::FDashMPD_RepresentationType::GetElementType() const
```

AST · строки 1585–1586

```
1586 Возвращает EType::Representation
```

<a id="sym-444779"></a>

## Electra::FDashMPD_RepresentationType::GetBaseURLs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1588 · function

```
const TArray<TSharedPtrTS<FDashMPD_BaseURLType>> & Electra::FDashMPD_RepresentationType::GetBaseURLs() const
```

Границы Ctags · строки 1588–1588

```
1588 Возвращает BaseURLs
```

<a id="sym-444780"></a>

## Electra::FDashMPD_RepresentationType::GetSubRepresentations

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1589 · function

```
const TArray<TSharedPtrTS<FDashMPD_SubRepresentationType>> & Electra::FDashMPD_RepresentationType::GetSubRepresentations() const
```

Границы Ctags · строки 1589–1589

```
1589 Возвращает SubRepresentations
```

<a id="sym-444781"></a>

## Electra::FDashMPD_RepresentationType::GetSegmentBase

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1590 · function

```
TSharedPtrTS<FDashMPD_SegmentBaseType> Electra::FDashMPD_RepresentationType::GetSegmentBase() const
```

AST · строки 1590–1590

```
1590 Возвращает SegmentBase
```

<a id="sym-444782"></a>

## Electra::FDashMPD_RepresentationType::GetSegmentList

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1591 · function

```
TSharedPtrTS<FDashMPD_SegmentListType> Electra::FDashMPD_RepresentationType::GetSegmentList() const
```

AST · строки 1591–1591

```
1591 Возвращает SegmentList
```

<a id="sym-444783"></a>

## Electra::FDashMPD_RepresentationType::GetSegmentTemplate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1592 · function

```
TSharedPtrTS<FDashMPD_SegmentTemplateType> Electra::FDashMPD_RepresentationType::GetSegmentTemplate() const
```

AST · строки 1592–1592

```
1592 Возвращает SegmentTemplate
```

<a id="sym-444784"></a>

## Electra::FDashMPD_RepresentationType::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1595 · function

```
const FString & Electra::FDashMPD_RepresentationType::GetID() const
```

Границы Ctags · строки 1595–1595

```
1595 Возвращает ID
```

<a id="sym-444785"></a>

## Electra::FDashMPD_RepresentationType::GetBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1596 · function

```
uint64 Electra::FDashMPD_RepresentationType::GetBandwidth() const
```

AST · строки 1596–1596

```
1596 Возвращает Bandwidth
```

<a id="sym-444786"></a>

## Electra::FDashMPD_RepresentationType::GetQualityRanking

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1597 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_RepresentationType::GetQualityRanking() const
```

Границы Ctags · строки 1597–1597

```
1597 Возвращает QualityRanking
```

<a id="sym-444787"></a>

## Electra::FDashMPD_RepresentationType::GetDependencyIDs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1598 · function

```
const TArray<FString> & Electra::FDashMPD_RepresentationType::GetDependencyIDs() const
```

Границы Ctags · строки 1598–1598

```
1598 Возвращает DependencyIDs
```

<a id="sym-444788"></a>

## Electra::FDashMPD_RepresentationType::GetAssociationIDs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1599 · function

```
const TArray<FString> & Electra::FDashMPD_RepresentationType::GetAssociationIDs() const
```

Границы Ctags · строки 1599–1599

```
1599 Возвращает AssociationIDs
```

<a id="sym-444789"></a>

## Electra::FDashMPD_RepresentationType::GetAssociationTypes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1600 · function

```
const TArray<FString> & Electra::FDashMPD_RepresentationType::GetAssociationTypes() const
```

Границы Ctags · строки 1600–1600

```
1600 Возвращает AssociationTypes
```

<a id="sym-444790"></a>

## Electra::FDashMPD_RepresentationType::GetMediaStreamStructureIDs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1601 · function

```
const TArray<FString> & Electra::FDashMPD_RepresentationType::GetMediaStreamStructureIDs() const
```

Границы Ctags · строки 1601–1601

```
1601 Возвращает MediaStreamStructureIDs
```

<a id="sym-444791"></a>

## Electra::FDashMPD_RepresentationType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1604 · prototype

```
bool Electra::FDashMPD_RepresentationType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445498)

<a id="sym-444792"></a>

## Electra::FDashMPD_RepresentationType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1605 · prototype

```
bool Electra::FDashMPD_RepresentationType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445499)

<a id="sym-444793"></a>

## Electra::FDashMPD_RepresentationType::ReplaceChildElementWithRemoteEntities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1606 · prototype

```
int32 Electra::FDashMPD_RepresentationType::ReplaceChildElementWithRemoteEntities(TSharedPtrTS<IDashMPDElement> Element,const FDashMPD_RootEntities & NewRootEntities,int64 OldResolveID,int64 NewResolveID)
```

[Разбор связанной реализации](symbols-0446.md#sym-445500)

<a id="sym-444794"></a>

## Electra::FDashMPD_AdaptationSetType::FDashMPD_AdaptationSetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1632 · function

```
Electra::FDashMPD_AdaptationSetType::FDashMPD_AdaptationSetType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 1632–1633

```
1632 Инициализирует — : Super(Name, Data)
1633 Пустое тело функции.
```

<a id="sym-444795"></a>

## Electra::FDashMPD_AdaptationSetType::~FDashMPD_AdaptationSetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1634 · prototype

```
Electra::FDashMPD_AdaptationSetType::~FDashMPD_AdaptationSetType()
```

Явное объявление · строки 1634–1634

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444796"></a>

## Electra::FDashMPD_AdaptationSetType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1635 · function

```
EType Electra::FDashMPD_AdaptationSetType::GetElementType() const
```

AST · строки 1635–1636

```
1636 Возвращает EType::AdaptationSet
```

<a id="sym-444797"></a>

## Electra::FDashMPD_AdaptationSetType::GetAccessibilities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1639 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_AdaptationSetType::GetAccessibilities() const
```

Границы Ctags · строки 1639–1639

```
1639 Возвращает Accessibilities
```

<a id="sym-444798"></a>

## Electra::FDashMPD_AdaptationSetType::GetRoles

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1640 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_AdaptationSetType::GetRoles() const
```

Границы Ctags · строки 1640–1640

```
1640 Возвращает Roles
```

<a id="sym-444799"></a>

## Electra::FDashMPD_AdaptationSetType::GetRatings

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1641 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_AdaptationSetType::GetRatings() const
```

Границы Ctags · строки 1641–1641

```
1641 Возвращает Ratings
```

<a id="sym-444800"></a>

## Electra::FDashMPD_AdaptationSetType::GetViewpoints

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1642 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_AdaptationSetType::GetViewpoints() const
```

Границы Ctags · строки 1642–1642

```
1642 Возвращает Viewpoints
```

<a id="sym-444801"></a>

## Electra::FDashMPD_AdaptationSetType::GetContentComponents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1643 · function

```
const TArray<TSharedPtrTS<FDashMPD_ContentComponentType>> & Electra::FDashMPD_AdaptationSetType::GetContentComponents() const
```

Границы Ctags · строки 1643–1643

```
1643 Возвращает ContentComponents
```

<a id="sym-444802"></a>

## Electra::FDashMPD_AdaptationSetType::GetBaseURLs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1644 · function

```
const TArray<TSharedPtrTS<FDashMPD_BaseURLType>> & Electra::FDashMPD_AdaptationSetType::GetBaseURLs() const
```

Границы Ctags · строки 1644–1644

```
1644 Возвращает BaseURLs
```

<a id="sym-444803"></a>

## Electra::FDashMPD_AdaptationSetType::GetSegmentBase

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1645 · function

```
TSharedPtrTS<FDashMPD_SegmentBaseType> Electra::FDashMPD_AdaptationSetType::GetSegmentBase() const
```

AST · строки 1645–1645

```
1645 Возвращает SegmentBase
```

<a id="sym-444804"></a>

## Electra::FDashMPD_AdaptationSetType::GetSegmentList

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1646 · function

```
TSharedPtrTS<FDashMPD_SegmentListType> Electra::FDashMPD_AdaptationSetType::GetSegmentList() const
```

AST · строки 1646–1646

```
1646 Возвращает SegmentList
```

<a id="sym-444805"></a>

## Electra::FDashMPD_AdaptationSetType::GetSegmentTemplate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1647 · function

```
TSharedPtrTS<FDashMPD_SegmentTemplateType> Electra::FDashMPD_AdaptationSetType::GetSegmentTemplate() const
```

AST · строки 1647–1647

```
1647 Возвращает SegmentTemplate
```

<a id="sym-444806"></a>

## Electra::FDashMPD_AdaptationSetType::GetRepresentations

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1648 · function

```
const TArray<TSharedPtrTS<FDashMPD_RepresentationType>> & Electra::FDashMPD_AdaptationSetType::GetRepresentations() const
```

Границы Ctags · строки 1648–1648

```
1648 Возвращает Representations
```

<a id="sym-444807"></a>

## Electra::FDashMPD_AdaptationSetType::GetID_AsStr

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1650 · function

```
const FString & Electra::FDashMPD_AdaptationSetType::GetID_AsStr() const
```

Границы Ctags · строки 1650–1650

```
1650 Возвращает ID_AsStr
```

<a id="sym-444808"></a>

## Electra::FDashMPD_AdaptationSetType::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1651 · function

```
uint64 Electra::FDashMPD_AdaptationSetType::GetID() const
```

AST · строки 1651–1651

```
1651 Возвращает ID
```

<a id="sym-444809"></a>

## Electra::FDashMPD_AdaptationSetType::GetGroup

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1652 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_AdaptationSetType::GetGroup() const
```

Границы Ctags · строки 1652–1652

```
1652 Возвращает Group
```

<a id="sym-444810"></a>

## Electra::FDashMPD_AdaptationSetType::GetLanguage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1653 · function

```
const FString & Electra::FDashMPD_AdaptationSetType::GetLanguage() const
```

Границы Ctags · строки 1653–1653

```
1653 Возвращает Language
```

<a id="sym-444811"></a>

## Electra::FDashMPD_AdaptationSetType::GetContentType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1654 · function

```
const FString & Electra::FDashMPD_AdaptationSetType::GetContentType() const
```

Границы Ctags · строки 1654–1654

```
1654 Возвращает ContentType
```

<a id="sym-444812"></a>

## Electra::FDashMPD_AdaptationSetType::GetPAR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1655 · function

```
const FTimeFraction & Electra::FDashMPD_AdaptationSetType::GetPAR() const
```

Границы Ctags · строки 1655–1655

```
1655 Возвращает PAR
```

<a id="sym-444813"></a>

## Electra::FDashMPD_AdaptationSetType::GetMinBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1656 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_AdaptationSetType::GetMinBandwidth() const
```

Границы Ctags · строки 1656–1656

```
1656 Возвращает MinBandwidth
```

<a id="sym-444814"></a>

## Electra::FDashMPD_AdaptationSetType::GetMaxBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1657 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_AdaptationSetType::GetMaxBandwidth() const
```

Границы Ctags · строки 1657–1657

```
1657 Возвращает MaxBandwidth
```

<a id="sym-444815"></a>

## Electra::FDashMPD_AdaptationSetType::GetMinWidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1658 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_AdaptationSetType::GetMinWidth() const
```

Границы Ctags · строки 1658–1658

```
1658 Возвращает MinWidth
```

<a id="sym-444816"></a>

## Electra::FDashMPD_AdaptationSetType::GetMaxWidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1659 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_AdaptationSetType::GetMaxWidth() const
```

Границы Ctags · строки 1659–1659

```
1659 Возвращает MaxWidth
```

<a id="sym-444817"></a>

## Electra::FDashMPD_AdaptationSetType::GetMinHeight

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1660 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_AdaptationSetType::GetMinHeight() const
```

Границы Ctags · строки 1660–1660

```
1660 Возвращает MinHeight
```

<a id="sym-444818"></a>

## Electra::FDashMPD_AdaptationSetType::GetMaxHeight

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1661 · function

```
const TMediaOptionalValue<uint64> & Electra::FDashMPD_AdaptationSetType::GetMaxHeight() const
```

Границы Ctags · строки 1661–1661

```
1661 Возвращает MaxHeight
```

<a id="sym-444819"></a>

## Electra::FDashMPD_AdaptationSetType::GetMinFrameRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1662 · function

```
const FTimeFraction & Electra::FDashMPD_AdaptationSetType::GetMinFrameRate() const
```

Границы Ctags · строки 1662–1662

```
1662 Возвращает MinFrameRate
```

<a id="sym-444820"></a>

## Electra::FDashMPD_AdaptationSetType::GetMaxFrameRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1663 · function

```
const FTimeFraction & Electra::FDashMPD_AdaptationSetType::GetMaxFrameRate() const
```

Границы Ctags · строки 1663–1663

```
1663 Возвращает MaxFrameRate
```

<a id="sym-444821"></a>

## Electra::FDashMPD_AdaptationSetType::GetSegmentAlignment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1664 · function

```
const FBoolUInt64 & Electra::FDashMPD_AdaptationSetType::GetSegmentAlignment() const
```

Границы Ctags · строки 1664–1664

```
1664 Возвращает bSegmentAlignment
```

<a id="sym-444822"></a>

## Electra::FDashMPD_AdaptationSetType::GetSubsegmentAlignment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1665 · function

```
const FBoolUInt64 & Electra::FDashMPD_AdaptationSetType::GetSubsegmentAlignment() const
```

Границы Ctags · строки 1665–1665

```
1665 Возвращает bSubsegmentAlignment
```

<a id="sym-444823"></a>

## Electra::FDashMPD_AdaptationSetType::GetSubsegmentStartsWithSAP

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1666 · function

```
int64 Electra::FDashMPD_AdaptationSetType::GetSubsegmentStartsWithSAP() const
```

AST · строки 1666–1666

```
1666 Возвращает SubsegmentStartsWithSAP
```

<a id="sym-444824"></a>

## Electra::FDashMPD_AdaptationSetType::GetBitstreamSwitching

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1667 · function

```
const TMediaOptionalValue<bool> & Electra::FDashMPD_AdaptationSetType::GetBitstreamSwitching() const
```

Границы Ctags · строки 1667–1667

```
1667 Возвращает bBitstreamSwitching
```

<a id="sym-444825"></a>

## Electra::FDashMPD_AdaptationSetType::GetInitializationSetRefs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1668 · function

```
const TArray<uint64> & Electra::FDashMPD_AdaptationSetType::GetInitializationSetRefs() const
```

Границы Ctags · строки 1668–1668

```
1668 Возвращает InitializationSetRefs
```

<a id="sym-444826"></a>

## Electra::FDashMPD_AdaptationSetType::GetXLink

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1669 · function

```
FXLink & Electra::FDashMPD_AdaptationSetType::GetXLink()
```

Границы Ctags · строки 1669–1669

```
1669 Возвращает XLink
```

<a id="sym-444827"></a>

## Electra::FDashMPD_AdaptationSetType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1672 · prototype

```
bool Electra::FDashMPD_AdaptationSetType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445454)

<a id="sym-444828"></a>

## Electra::FDashMPD_AdaptationSetType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1673 · prototype

```
bool Electra::FDashMPD_AdaptationSetType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445455)

<a id="sym-444829"></a>

## Electra::FDashMPD_AdaptationSetType::ReplaceChildElementWithRemoteEntities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1674 · prototype

```
int32 Electra::FDashMPD_AdaptationSetType::ReplaceChildElementWithRemoteEntities(TSharedPtrTS<IDashMPDElement> Element,const FDashMPD_RootEntities & NewRootEntities,int64 OldResolveID,int64 NewResolveID)
```

[Разбор связанной реализации](symbols-0446.md#sym-445456)

<a id="sym-444830"></a>

## Electra::FDashMPD_PeriodType::FDashMPD_PeriodType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1718 · function

```
Electra::FDashMPD_PeriodType::FDashMPD_PeriodType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 1718–1719

```
1718 Инициализирует — : Super(Name, Data)
1719 Пустое тело функции.
```

<a id="sym-444831"></a>

## Electra::FDashMPD_PeriodType::~FDashMPD_PeriodType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1720 · prototype

```
Electra::FDashMPD_PeriodType::~FDashMPD_PeriodType()
```

Явное объявление · строки 1720–1720

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444832"></a>

## Electra::FDashMPD_PeriodType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1721 · function

```
EType Electra::FDashMPD_PeriodType::GetElementType() const
```

AST · строки 1721–1722

```
1722 Возвращает EType::Period
```

<a id="sym-444833"></a>

## Electra::FDashMPD_PeriodType::GetBaseURLs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1724 · function

```
const TArray<TSharedPtrTS<FDashMPD_BaseURLType>> & Electra::FDashMPD_PeriodType::GetBaseURLs() const
```

Границы Ctags · строки 1724–1724

```
1724 Возвращает BaseURLs
```

<a id="sym-444834"></a>

## Electra::FDashMPD_PeriodType::GetSegmentBase

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1725 · function

```
TSharedPtrTS<FDashMPD_SegmentBaseType> Electra::FDashMPD_PeriodType::GetSegmentBase() const
```

AST · строки 1725–1725

```
1725 Возвращает SegmentBase
```

<a id="sym-444835"></a>

## Electra::FDashMPD_PeriodType::GetSegmentList

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1726 · function

```
TSharedPtrTS<FDashMPD_SegmentListType> Electra::FDashMPD_PeriodType::GetSegmentList() const
```

AST · строки 1726–1726

```
1726 Возвращает SegmentList
```

<a id="sym-444836"></a>

## Electra::FDashMPD_PeriodType::GetSegmentTemplate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1727 · function

```
TSharedPtrTS<FDashMPD_SegmentTemplateType> Electra::FDashMPD_PeriodType::GetSegmentTemplate() const
```

AST · строки 1727–1727

```
1727 Возвращает SegmentTemplate
```

<a id="sym-444837"></a>

## Electra::FDashMPD_PeriodType::GetAssetIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1728 · function

```
TSharedPtrTS<FDashMPD_DescriptorType> Electra::FDashMPD_PeriodType::GetAssetIdentifier() const
```

AST · строки 1728–1728

```
1728 Возвращает AssetIdentifier
```

<a id="sym-444838"></a>

## Electra::FDashMPD_PeriodType::GetEventStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1729 · function

```
const TArray<TSharedPtrTS<FDashMPD_EventStreamType>> & Electra::FDashMPD_PeriodType::GetEventStreams() const
```

Границы Ctags · строки 1729–1729

```
1729 Возвращает EventStreams
```

<a id="sym-444839"></a>

## Electra::FDashMPD_PeriodType::GetAdaptationSets

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1730 · function

```
const TArray<TSharedPtrTS<FDashMPD_AdaptationSetType>> & Electra::FDashMPD_PeriodType::GetAdaptationSets() const
```

Границы Ctags · строки 1730–1730

```
1730 Возвращает AdaptationSets
```

<a id="sym-444840"></a>

## Electra::FDashMPD_PeriodType::GetSubsets

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1731 · function

```
const TArray<TSharedPtrTS<FDashMPD_SubsetType>> & Electra::FDashMPD_PeriodType::GetSubsets() const
```

Границы Ctags · строки 1731–1731

```
1731 Возвращает Subsets
```

<a id="sym-444841"></a>

## Electra::FDashMPD_PeriodType::GetSupplementalProperties

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1732 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_PeriodType::GetSupplementalProperties() const
```

Границы Ctags · строки 1732–1732

```
1732 Возвращает SupplementalProperties
```

<a id="sym-444842"></a>

## Electra::FDashMPD_PeriodType::GetServiceDescriptions

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1733 · function

```
const TArray<TSharedPtrTS<FDashMPD_ServiceDescriptionType>> & Electra::FDashMPD_PeriodType::GetServiceDescriptions() const
```

Границы Ctags · строки 1733–1733

```
1733 Возвращает ServiceDescriptions
```

<a id="sym-444843"></a>

## Electra::FDashMPD_PeriodType::GetEmptyAdaptationSets

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1734 · function

```
const TArray<TSharedPtrTS<FDashMPD_AdaptationSetType>> & Electra::FDashMPD_PeriodType::GetEmptyAdaptationSets() const
```

Границы Ctags · строки 1734–1734

```
1734 Возвращает EmptyAdaptationSets
```

<a id="sym-444844"></a>

## Electra::FDashMPD_PeriodType::GetGroupLabels

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1735 · function

```
const TArray<TSharedPtrTS<FDashMPD_LabelType>> & Electra::FDashMPD_PeriodType::GetGroupLabels() const
```

Границы Ctags · строки 1735–1735

```
1735 Возвращает GroupLabels
```

<a id="sym-444845"></a>

## Electra::FDashMPD_PeriodType::GetPreselections

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1736 · function

```
const TArray<TSharedPtrTS<FDashMPD_PreselectionType>> & Electra::FDashMPD_PeriodType::GetPreselections() const
```

Границы Ctags · строки 1736–1736

```
1736 Возвращает Preselections
```

<a id="sym-444846"></a>

## Electra::FDashMPD_PeriodType::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1738 · function

```
const FString & Electra::FDashMPD_PeriodType::GetID() const
```

Границы Ctags · строки 1738–1738

```
1738 Возвращает ID
```

<a id="sym-444847"></a>

## Electra::FDashMPD_PeriodType::GetStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1739 · function

```
const FTimeValue & Electra::FDashMPD_PeriodType::GetStart() const
```

Границы Ctags · строки 1739–1739

```
1739 Возвращает Start
```

<a id="sym-444848"></a>

## Electra::FDashMPD_PeriodType::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1740 · function

```
const FTimeValue & Electra::FDashMPD_PeriodType::GetDuration() const
```

Границы Ctags · строки 1740–1740

```
1740 Возвращает Duration
```

<a id="sym-444849"></a>

## Electra::FDashMPD_PeriodType::GetBitstreamSwitching

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1741 · function

```
const TMediaOptionalValue<bool> & Electra::FDashMPD_PeriodType::GetBitstreamSwitching() const
```

Границы Ctags · строки 1741–1741

```
1741 Возвращает bBitstreamSwitching
```

<a id="sym-444850"></a>

## Electra::FDashMPD_PeriodType::GetXLink

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1742 · function

```
FXLink & Electra::FDashMPD_PeriodType::GetXLink()
```

Границы Ctags · строки 1742–1742

```
1742 Возвращает XLink
```

<a id="sym-444851"></a>

## Electra::FDashMPD_PeriodType::SetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1745 · function

```
void Electra::FDashMPD_PeriodType::SetDuration(const FTimeValue & NewDuration)
```

Выполняет присваивание Duration из NewDuration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1745–1748

```
1747 Записывает в Duration значение NewDuration
```

<a id="sym-444852"></a>

## Electra::FDashMPD_PeriodType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1751 · prototype

```
bool Electra::FDashMPD_PeriodType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445446)

<a id="sym-444853"></a>

## Electra::FDashMPD_PeriodType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1752 · prototype

```
bool Electra::FDashMPD_PeriodType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445447)

<a id="sym-444854"></a>

## Electra::FDashMPD_PeriodType::ReplaceChildElementWithRemoteEntities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1753 · prototype

```
int32 Electra::FDashMPD_PeriodType::ReplaceChildElementWithRemoteEntities(TSharedPtrTS<IDashMPDElement> Element,const FDashMPD_RootEntities & NewRootEntities,int64 OldResolveID,int64 NewResolveID)
```

[Разбор связанной реализации](symbols-0446.md#sym-445448)

<a id="sym-444855"></a>

## Electra::FDashMPD_MPDType::FDashMPD_MPDType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1788 · function

```
Electra::FDashMPD_MPDType::FDashMPD_MPDType(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 1788–1789

```
1788 Инициализирует — : Super(Name, Data)
1789 Пустое тело функции.
```

<a id="sym-444856"></a>

## Electra::FDashMPD_MPDType::~FDashMPD_MPDType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1790 · prototype

```
Electra::FDashMPD_MPDType::~FDashMPD_MPDType()
```

Явное объявление · строки 1790–1790

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444857"></a>

## Electra::FDashMPD_MPDType::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1791 · function

```
EType Electra::FDashMPD_MPDType::GetElementType() const
```

AST · строки 1791–1792

```
1792 Возвращает EType::MPD
```

<a id="sym-444858"></a>

## Electra::FDashMPD_MPDType::GetProgramInformations

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1794 · function

```
const TArray<TSharedPtrTS<FDashMPD_ProgramInformationType>> & Electra::FDashMPD_MPDType::GetProgramInformations() const
```

Границы Ctags · строки 1794–1794

```
1794 Возвращает ProgramInformations
```

<a id="sym-444859"></a>

## Electra::FDashMPD_MPDType::GetBaseURLs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1795 · function

```
const TArray<TSharedPtrTS<FDashMPD_BaseURLType>> & Electra::FDashMPD_MPDType::GetBaseURLs() const
```

Границы Ctags · строки 1795–1795

```
1795 Возвращает BaseURLs
```

<a id="sym-444860"></a>

## Electra::FDashMPD_MPDType::GetLocations

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1796 · function

```
const TArray<TSharedPtrTS<FDashMPD_OtherType>> & Electra::FDashMPD_MPDType::GetLocations() const
```

Границы Ctags · строки 1796–1796

```
1796 Возвращает Locations
```

<a id="sym-444861"></a>

## Electra::FDashMPD_MPDType::GetPeriods

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1797 · function

```
const TArray<TSharedPtrTS<FDashMPD_PeriodType>> & Electra::FDashMPD_MPDType::GetPeriods() const
```

Границы Ctags · строки 1797–1797

```
1797 Возвращает Periods
```

<a id="sym-444862"></a>

## Electra::FDashMPD_MPDType::GetEssentialProperties

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1798 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_MPDType::GetEssentialProperties() const
```

Границы Ctags · строки 1798–1798

```
1798 Возвращает EssentialProperties
```

<a id="sym-444863"></a>

## Electra::FDashMPD_MPDType::GetSupplementalProperties

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1799 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_MPDType::GetSupplementalProperties() const
```

Границы Ctags · строки 1799–1799

```
1799 Возвращает SupplementalProperties
```

<a id="sym-444864"></a>

## Electra::FDashMPD_MPDType::GetUTCTimings

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1800 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::FDashMPD_MPDType::GetUTCTimings() const
```

Границы Ctags · строки 1800–1800

```
1800 Возвращает UTCTimings
```

<a id="sym-444865"></a>

## Electra::FDashMPD_MPDType::GetServiceDescriptions

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1801 · function

```
const TArray<TSharedPtrTS<FDashMPD_ServiceDescriptionType>> & Electra::FDashMPD_MPDType::GetServiceDescriptions() const
```

Границы Ctags · строки 1801–1801

```
1801 Возвращает ServiceDescriptions
```

<a id="sym-444866"></a>

## Electra::FDashMPD_MPDType::GetInitializationSets

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1802 · function

```
const TArray<TSharedPtrTS<FDashMPD_InitializationSetType>> & Electra::FDashMPD_MPDType::GetInitializationSets() const
```

Границы Ctags · строки 1802–1802

```
1802 Возвращает InitializationSets
```

<a id="sym-444867"></a>

## Electra::FDashMPD_MPDType::GetInitializationGroups

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1803 · function

```
const TArray<TSharedPtrTS<FDashMPD_UIntVWithIDType>> & Electra::FDashMPD_MPDType::GetInitializationGroups() const
```

Границы Ctags · строки 1803–1803

```
1803 Возвращает InitializationGroups
```

<a id="sym-444868"></a>

## Electra::FDashMPD_MPDType::GetInitializationPresentations

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1804 · function

```
const TArray<TSharedPtrTS<FDashMPD_UIntVWithIDType>> & Electra::FDashMPD_MPDType::GetInitializationPresentations() const
```

Границы Ctags · строки 1804–1804

```
1804 Возвращает InitializationPresentations
```

<a id="sym-444869"></a>

## Electra::FDashMPD_MPDType::GetLeapSecondInformation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1805 · function

```
TSharedPtrTS<FDashMPD_LeapSecondInformationType> Electra::FDashMPD_MPDType::GetLeapSecondInformation() const
```

AST · строки 1805–1805

```
1805 Возвращает LeapSecondInformation
```

<a id="sym-444870"></a>

## Electra::FDashMPD_MPDType::GetContentSteering

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1806 · function

```
TSharedPtrTS<FDashMPD_ContentSteeringType> Electra::FDashMPD_MPDType::GetContentSteering() const
```

AST · строки 1806–1806

```
1806 Возвращает ContentSteering
```

<a id="sym-444871"></a>

## Electra::FDashMPD_MPDType::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1808 · function

```
const FString & Electra::FDashMPD_MPDType::GetID() const
```

Границы Ctags · строки 1808–1808

```
1808 Возвращает ID
```

<a id="sym-444872"></a>

## Electra::FDashMPD_MPDType::GetProfiles

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1809 · function

```
const TArray<FString> & Electra::FDashMPD_MPDType::GetProfiles()
```

Границы Ctags · строки 1809–1809

```
1809 Возвращает Profiles
```

<a id="sym-444873"></a>

## Electra::FDashMPD_MPDType::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1810 · function

```
const FString & Electra::FDashMPD_MPDType::GetType() const
```

Границы Ctags · строки 1810–1810

```
1810 Возвращает Type
```

<a id="sym-444874"></a>

## Electra::FDashMPD_MPDType::GetAvailabilityStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1811 · function

```
const FTimeValue & Electra::FDashMPD_MPDType::GetAvailabilityStartTime() const
```

Границы Ctags · строки 1811–1811

```
1811 Возвращает AvailabilityStartTime
```

<a id="sym-444875"></a>

## Electra::FDashMPD_MPDType::GetAvailabilityEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1812 · function

```
const FTimeValue & Electra::FDashMPD_MPDType::GetAvailabilityEndTime() const
```

Границы Ctags · строки 1812–1812

```
1812 Возвращает AvailabilityEndTime
```

<a id="sym-444876"></a>

## Electra::FDashMPD_MPDType::GetPublishTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1813 · function

```
const FTimeValue & Electra::FDashMPD_MPDType::GetPublishTime() const
```

Границы Ctags · строки 1813–1813

```
1813 Возвращает PublishTime
```

<a id="sym-444877"></a>

## Electra::FDashMPD_MPDType::GetMediaPresentationDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1814 · function

```
const FTimeValue & Electra::FDashMPD_MPDType::GetMediaPresentationDuration() const
```

Границы Ctags · строки 1814–1814

```
1814 Возвращает MediaPresentationDuration
```

<a id="sym-444878"></a>

## Electra::FDashMPD_MPDType::GetMinimumUpdatePeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1815 · function

```
const FTimeValue & Electra::FDashMPD_MPDType::GetMinimumUpdatePeriod() const
```

Границы Ctags · строки 1815–1815

```
1815 Возвращает MinimumUpdatePeriod
```

<a id="sym-444879"></a>

## Electra::FDashMPD_MPDType::GetMinBufferTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1816 · function

```
const FTimeValue & Electra::FDashMPD_MPDType::GetMinBufferTime() const
```

Границы Ctags · строки 1816–1816

```
1816 Возвращает MinBufferTime
```

<a id="sym-444880"></a>

## Electra::FDashMPD_MPDType::GetTimeShiftBufferDepth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1817 · function

```
const FTimeValue & Electra::FDashMPD_MPDType::GetTimeShiftBufferDepth() const
```

Границы Ctags · строки 1817–1817

```
1817 Возвращает TimeShiftBufferDepth
```

<a id="sym-444881"></a>

## Electra::FDashMPD_MPDType::GetSuggestedPresentationDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1818 · function

```
const FTimeValue & Electra::FDashMPD_MPDType::GetSuggestedPresentationDelay() const
```

Границы Ctags · строки 1818–1818

```
1818 Возвращает SuggestedPresentationDelay
```

<a id="sym-444882"></a>

## Electra::FDashMPD_MPDType::GetMaxSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1819 · function

```
const FTimeValue & Electra::FDashMPD_MPDType::GetMaxSegmentDuration() const
```

Границы Ctags · строки 1819–1819

```
1819 Возвращает MaxSegmentDuration
```

<a id="sym-444883"></a>

## Electra::FDashMPD_MPDType::GetMaxSubsegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1820 · function

```
const FTimeValue & Electra::FDashMPD_MPDType::GetMaxSubsegmentDuration() const
```

Границы Ctags · строки 1820–1820

```
1820 Возвращает MaxSubsegmentDuration
```

<a id="sym-444884"></a>

## Electra::FDashMPD_MPDType::GetDocumentURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1822 · function

```
FString Electra::FDashMPD_MPDType::GetDocumentURL() const
```

AST · строки 1822–1822

```
1822 Возвращает DocumentURL
```

<a id="sym-444885"></a>

## Electra::FDashMPD_MPDType::SetDocumentURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1823 · function

```
void Electra::FDashMPD_MPDType::SetDocumentURL(const FString & InDocumentURL)
```

Выполняет присваивание DocumentURL из InDocumentURL. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1823–1823

```
1823 Записывает в DocumentURL значение InDocumentURL
```

<a id="sym-444886"></a>

## Electra::FDashMPD_MPDType::GetFetchTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1824 · function

```
const FTimeValue & Electra::FDashMPD_MPDType::GetFetchTime() const
```

Границы Ctags · строки 1824–1824

```
1824 Объявляет — FScopeLock Lock(&UpdateLock);
1824 Возвращает FetchTime
```

<a id="sym-444887"></a>

## Electra::FDashMPD_MPDType::SetFetchTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1825 · function

```
void Electra::FDashMPD_MPDType::SetFetchTime(const FTimeValue & InFetchTime)
```

AST · строки 1825–1825

```
1825 Объявляет — FScopeLock Lock(&UpdateLock);
1825 Записывает в FetchTime значение InFetchTime
```

<a id="sym-444888"></a>

## Electra::FDashMPD_MPDType::GetETag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1826 · function

```
FString Electra::FDashMPD_MPDType::GetETag() const
```

AST · строки 1826–1826

```
1826 Возвращает ETag
```

<a id="sym-444889"></a>

## Electra::FDashMPD_MPDType::SetETag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1827 · function

```
void Electra::FDashMPD_MPDType::SetETag(const FString & InETag)
```

Выполняет присваивание ETag из InETag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1827–1827

```
1827 Записывает в ETag значение InETag
```

<a id="sym-444890"></a>

## Electra::FDashMPD_MPDType::RemoveUTCTimingElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1828 · function

```
void Electra::FDashMPD_MPDType::RemoveUTCTimingElement(TSharedPtrTS<FDashMPD_DescriptorType> TimingElement)
```

AST · строки 1828–1832

```
1830 Объявляет — FScopeLock lock(&UpdateLock);
1831 Вызывает UTCTimings.Remove(TimingElement)
```

<a id="sym-444891"></a>

## Electra::FDashMPD_MPDType::AddUTCTimingElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1833 · function

```
void Electra::FDashMPD_MPDType::AddUTCTimingElement(const FString & InData,const FString & InScheme,const FString & InID,const FString & InValue)
```

AST · строки 1833–1840

```
1835 Объявляет — FScopeLock lock(&UpdateLock);
1836 Объявляет — auto Element = UTCTimings.Emplace_GetRef(MakeSharedTS<FDashMPD_DescriptorType>(TEXT("UTCTiming"), *InData));
1837 Вызывает Element->SetSchemeIdUri(InScheme)
1838 Вызывает Element->SetID(InID)
1839 Вызывает Element->SetValue(InValue)
```

<a id="sym-444892"></a>

## Electra::FDashMPD_MPDType::SetDVBDash

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1842 · function

```
void Electra::FDashMPD_MPDType::SetDVBDash(bool bInDVBDash)
```

Выполняет присваивание bIsDVBDash из bInDVBDash. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1842–1842

```
1842 Записывает в bIsDVBDash значение bInDVBDash
```

<a id="sym-444893"></a>

## Electra::FDashMPD_MPDType::IsDVBDash

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1843 · function

```
bool Electra::FDashMPD_MPDType::IsDVBDash() const
```

AST · строки 1843–1843

```
1843 Возвращает bIsDVBDash
```

<a id="sym-444894"></a>

## Electra::FDashMPD_MPDType::LockAccess

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1846 · function

```
void Electra::FDashMPD_MPDType::LockAccess()
```

Передаёт управление UpdateLock.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1846–1846

```
1846 Вызывает UpdateLock.Lock()
```

<a id="sym-444895"></a>

## Electra::FDashMPD_MPDType::UnlockAccess

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1847 · function

```
void Electra::FDashMPD_MPDType::UnlockAccess()
```

Передаёт управление UpdateLock.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1847–1847

```
1847 Вызывает UpdateLock.Unlock()
```

<a id="sym-444896"></a>

## Electra::FDashMPD_MPDType::SetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1848 · function

```
void Electra::FDashMPD_MPDType::SetType(const FString & InType)
```

Выполняет присваивание Type из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1848–1848

```
1848 Записывает в Type значение InType
```

<a id="sym-444897"></a>

## Electra::FDashMPD_MPDType::SetPublishTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1849 · function

```
void Electra::FDashMPD_MPDType::SetPublishTime(const FTimeValue & InPUBT)
```

Выполняет присваивание PublishTime из InPUBT. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1849–1849

```
1849 Записывает в PublishTime значение InPUBT
```

<a id="sym-444898"></a>

## Electra::FDashMPD_MPDType::SetAvailabilityStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1850 · function

```
void Electra::FDashMPD_MPDType::SetAvailabilityStartTime(const FTimeValue & InAST)
```

Выполняет присваивание AvailabilityStartTime из InAST. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1850–1850

```
1850 Записывает в AvailabilityStartTime значение InAST
```

<a id="sym-444899"></a>

## Electra::FDashMPD_MPDType::SetAvailabilityEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1851 · function

```
void Electra::FDashMPD_MPDType::SetAvailabilityEndTime(const FTimeValue & InAET)
```

Выполняет присваивание AvailabilityEndTime из InAET. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1851–1851

```
1851 Записывает в AvailabilityEndTime значение InAET
```

<a id="sym-444900"></a>

## Electra::FDashMPD_MPDType::SetMediaPresentationDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1852 · function

```
void Electra::FDashMPD_MPDType::SetMediaPresentationDuration(const FTimeValue & InPD)
```

Выполняет присваивание MediaPresentationDuration из InPD. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1852–1852

```
1852 Записывает в MediaPresentationDuration значение InPD
```

<a id="sym-444901"></a>

## Electra::FDashMPD_MPDType::SetMinimumUpdatePeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1853 · function

```
void Electra::FDashMPD_MPDType::SetMinimumUpdatePeriod(const FTimeValue & InMUP)
```

Выполняет присваивание MinimumUpdatePeriod из InMUP. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1853–1853

```
1853 Записывает в MinimumUpdatePeriod значение InMUP
```

<a id="sym-444902"></a>

## Electra::FDashMPD_MPDType::SetTimeShiftBufferDepth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1854 · function

```
void Electra::FDashMPD_MPDType::SetTimeShiftBufferDepth(const FTimeValue & InTSB)
```

Выполняет присваивание TimeShiftBufferDepth из InTSB. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1854–1854

```
1854 Записывает в TimeShiftBufferDepth значение InTSB
```

<a id="sym-444903"></a>

## Electra::FDashMPD_MPDType::SetSuggestedPresentationDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1855 · function

```
void Electra::FDashMPD_MPDType::SetSuggestedPresentationDelay(const FTimeValue & InSPD)
```

Выполняет присваивание SuggestedPresentationDelay из InSPD. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1855–1855

```
1855 Записывает в SuggestedPresentationDelay значение InSPD
```

<a id="sym-444904"></a>

## Electra::FDashMPD_MPDType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1858 · prototype

```
bool Electra::FDashMPD_MPDType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445430)

<a id="sym-444905"></a>

## Electra::FDashMPD_MPDType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1859 · prototype

```
bool Electra::FDashMPD_MPDType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445431)

<a id="sym-444906"></a>

## Electra::FDashMPD_MPDType::ReplaceChildElementWithRemoteEntities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/MPDElementsDASH.h, строка 1860 · prototype

```
int32 Electra::FDashMPD_MPDType::ReplaceChildElementWithRemoteEntities(TSharedPtrTS<IDashMPDElement> Element,const FDashMPD_RootEntities & NewRootEntities,int64 OldResolveID,int64 NewResolveID)
```

[Разбор связанной реализации](symbols-0446.md#sym-445432)

<a id="sym-444907"></a>

## Electra::DASHAttributeHelpers::GetAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 127 · function

```
const IDashMPDElement::FXmlAttribute * Electra::DASHAttributeHelpers::GetAttribute(const TSharedPtrTS<FDashMPD_DescriptorType> & InDescriptor,const TCHAR * InAttribute,const TCHAR * InOptionalNamespace)
```

AST · строки 127–148

```
129 Объявляет — const TArray<IDashMPDElement::FXmlAttribute>& Attributes = InDescriptor->GetOtherAttributes();
130 Объявляет — FString NameWithNS = InOptionalNamespace ? FString::Printf(TEXT("%s:%s"), InOptionalNamespace, InAttribute) : FString(InAttribute);
131 Цикл — for(int32 i=0; i<Attributes.Num(); ++i)
133   Если (Attributes[i].GetName().Equals(NameWithNS) || Attributes[i].GetName().Equals(InAttribute))
135     Возвращает &Attributes[i]
141   Записывает в NameWithNS значение FString::Printf(TEXT(":%s"), InAttribute)
142   Если (Attributes[i].GetName().EndsWith(NameWithNS, ESearchCase::CaseSensitive))
144     Возвращает &Attributes[i]
147 Возвращает nullptr
```

<a id="sym-444908"></a>

## Electra::DASHUrlHelpers::ELECTRA_IMPL_DEFAULT_ERROR_METHODS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 154 · prototype

```
Electra::DASHUrlHelpers::ELECTRA_IMPL_DEFAULT_ERROR_METHODS(DASHMPDBuilder)
```

[Одноимённые определения макроса](macros.md#macro-502)

<a id="sym-444909"></a>

## Electra::DASHUrlHelpers::IsAbsoluteURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 156 · function

```
bool Electra::DASHUrlHelpers::IsAbsoluteURL(const FString & URL)
```

AST · строки 156–161

```
160 Возвращает URL.StartsWith(SchemeHTTPS) || URL.StartsWith(SchemeHTTP) || URL.StartsWith(SchemeDATA)
```

<a id="sym-444910"></a>

## Electra::DASHUrlHelpers::AreBaseURLsValid

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 163 · function

```
bool Electra::DASHUrlHelpers::AreBaseURLsValid(const TArray<TSharedPtrTS<FDashMPD_BaseURLType>> & InBaseURLs)
```

AST · строки 163–180

```
165 Объявляет — int32 NumRelativeURLs = 0;
166 Объявляет — int32 NumAbsoluteURLs = 0;
167 Перебор — for(auto& BUrl : InBaseURLs)
169   Если (DASHUrlHelpers::IsAbsoluteURL(BUrl->GetURL()))
171     Операция — ++NumAbsoluteURLs
173   Иначе
175     Операция — ++NumRelativeURLs
179 Возвращает NumRelativeURLs <= 1
```

<a id="sym-444911"></a>

## Electra::DASHUrlHelpers::AreURLQueryInfosValid

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 182 · function

```
bool Electra::DASHUrlHelpers::AreURLQueryInfosValid(const TSharedPtrTS<const IDashMPDElement> & InElement)
```

AST · строки 182–193

```
184 Если (!InElement.IsValid())
186   Возвращает true
190 Объявляет — int32 nEss2014 = InElement->GetEssentialProperties().FilterByPredicate([](const TSharedPtrTS<FDashMPD_DescriptorType>& d) {return d->GetSchemeIdUri().Equals(UrlParam2014);}).Num();
191 Объявляет — int32 nSupp2014 = InElement->GetSupplementalProperties().FilterByPredicate([](const TSharedPtrTS<FDashMPD_DescriptorType>& d) {return d->GetSchemeIdUri().Equals(UrlParam2014);}).Num();
192 Возвращает nEss2014 + nSupp2014 <= 1
```

<a id="sym-444912"></a>

## Electra::DASHUrlHelpers::AreURLQueryInfosValid::__anon4e0692f80202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 190 · function

```
Electra::DASHUrlHelpers::AreURLQueryInfosValid::__anon4e0692f80202(const TSharedPtrTS<FDashMPD_DescriptorType>& d)
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — []
190 Возвращает d->GetSchemeIdUri().Equals(UrlParam2014)
```

<a id="sym-444913"></a>

## Electra::DASHUrlHelpers::AreURLQueryInfosValid::__anon4e0692f80302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 191 · function

```
Electra::DASHUrlHelpers::AreURLQueryInfosValid::__anon4e0692f80302(const TSharedPtrTS<FDashMPD_DescriptorType>& d)
```

Лямбда AST · строки 191–191

```
191 Захват лямбды — []
191 Возвращает d->GetSchemeIdUri().Equals(UrlParam2014)
```

<a id="sym-444914"></a>

## Electra::DASHUrlHelpers::GetAllCandidateBaseURLs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 198 · function

```
bool Electra::DASHUrlHelpers::GetAllCandidateBaseURLs(TArray<FDASHMediaURL> & OutCandidateURLs,TSharedPtrTS<const IDashMPDElement> StartingAt,const FDASHMediaURL & InMPDUrl,bool bIsDVBDash)
```

AST · строки 198–303

```
202 Объявляет — TArray<TArray<TSharedPtrTS<FDashMPD_BaseURLType>>> HierarchicalBaseURLs;
203 Цикл с условием — while(StartingAt.IsValid())
205   Объявляет — const TArray<TSharedPtrTS<FDashMPD_BaseURLType>>& ElementBaseURLs = StartingAt->GetBaseURLs();
206   Если (ElementBaseURLs.Num())
209     Вызывает HierarchicalBaseURLs.Insert(ElementBaseURLs, 0)
211   Записывает в StartingAt значение StartingAt->GetParentElement()
214 Операция — struct FParsedDASHMediaURL : FDASHMediaURL { FURL_RFC3986 Parsed; void operator = (const FDASHMediaURL& InBase) { FDASHMediaURL::operator=(InBase); } bool operator == (const FDASHMediaURL& InOther) const { return URL.Equals(InOther.URL) && CDN.Equals(InOther.CDN); } }
220 Объявляет — FParsedDASHMediaURL RootDocument;
221 Записывает в RootDocument значение InMPDUrl
222 Если (!RootDocument.Parsed.Parse(RootDocument.URL))
224   Вызывает UE_LOGF(LogElectraPlayer, Error, "Could not parse the MPD URL when building element URL")
225   Возвращает false
227 Объявляет — TArray<FParsedDASHMediaURL> Base, Work;
228 Вызывает Base.Emplace(RootDocument)
229 Цикл — for(int32 nL=0; nL<HierarchicalBaseURLs.Num(); ++nL)
231   Цикл — for(int32 nI=0; nI<Base.Num(); ++nI)
234     Цикл — for(int32 j=0; j<HierarchicalBaseURLs[nL].Num(); ++j)
236       Объявляет — auto bu = HierarchicalBaseURLs[nL][j];
237       Объявляет — FURL_RFC3986 nextUrl;
238       Если (!nextUrl.Parse(bu->GetURL()))
240         Вызывает UE_LOGF(LogElectraPlayer, Error, "Could not parse a <BaseURL> element while resolving URL")
241         Возвращает false
243       Операция — FParsedDASHMediaURL& nxt(Work.Emplace_GetRef())
244       Записывает в nxt.Parsed значение Base[nI].Parsed
245       Вызывает nxt.Parsed.ResolveWith(nextUrl)
246       Записывает в nxt.URL значение nxt.Parsed.Get()
247       Если (nextUrl.IsAbsolute())
249         Записывает в nxt.CDN значение bu->GetServiceLocation()
251         Если (nxt.CDN.IsEmpty() && bIsDVBDash)
253           Записывает в nxt.CDN значение nxt.URL
255         Если (bu->GetDVBPriority().IsSet() && bu->GetDVBPriority().Value() < 0)
257           Вызывает UE_LOGF(LogElectraPlayer, Error, "Invalid @priority found on <BaseURL> element while resolving URL")
258           Возвращает false
260         Записывает в nxt.DVBpriority значение bu->GetDVBPriority().GetWithDefault(1)
261         Если (bu->GetDVBWeight().IsSet() && bu->GetDVBWeight().Value() < 0)
263           Вызывает UE_LOGF(LogElectraPlayer, Error, "Invalid @weight found on <BaseURL> element while resolving URL")
264           Возвращает false
266         Записывает в nxt.DVBweight значение bu->GetDVBWeight().GetWithDefault(1)
268       Иначе
270         Записывает в nxt.CDN значение Base[nI].CDN
271         Записывает в nxt.DVBpriority значение Base[nI].DVBpriority
272         Записывает в nxt.DVBweight значение Base[nI].DVBweight
274       Записывает в nxt.ATO значение Base[nI].ATO + (bu->GetAvailabilityTimeOffset().IsValid() ? bu->GetAvailabilityTimeOffset() : FTimeValue::GetZero())
275       Записывает в nxt.ByteRange значение bu->GetByteRange().Len() ? bu->GetByteRange() : Base[nI].ByteRange
276       Если (!Base[nI].ATOComplete.IsSet())
278         Записывает в nxt.ATOComplete значение bu->GetAvailabilityTimeComplete()
280       Иначе
280         Если (!Base[nI].ATOComplete.IsSet() && bu->GetAvailabilityTimeComplete().IsSet() && Base[nI].ATOComplete.Value() != bu->GetAvailabilityTimeComplete().Value())
282           Вызывает UE_LOGF(LogElectraPlayer, Warning, "Inconsistent @availabilityTimeComplete found on hierarchical <BaseURL> elements while resolving URL")
284           Записывает в nxt.ATOComplete значение bu->GetAvailabilityTimeComplete()
289   Записывает в Base значение MoveTemp(Work)
295 Перебор — for(auto& It : Base)
297   Если (!OutCandidateURLs.Contains(It))
299     Вызывает OutCandidateURLs.Add(It)
302 Возвращает true
```

<a id="sym-444915"></a>

## Electra::DASHUrlHelpers::GetAllCandidateBaseURLs::FParsedDASHMediaURL::operator =

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 217 · function

```
void Electra::DASHUrlHelpers::GetAllCandidateBaseURLs::FParsedDASHMediaURL::operator =(const FDASHMediaURL & InBase)
```

AST · строки 217–217

```
217 Вызывает FDASHMediaURL::operator=(InBase)
```

<a id="sym-444916"></a>

## Electra::DASHUrlHelpers::GetAllCandidateBaseURLs::FParsedDASHMediaURL::operator ==

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 218 · function

```
bool Electra::DASHUrlHelpers::GetAllCandidateBaseURLs::FParsedDASHMediaURL::operator ==(const FDASHMediaURL & InOther) const
```

AST · строки 218–218

```
218 Возвращает URL.Equals(InOther.URL) && CDN.Equals(InOther.CDN)
```

<a id="sym-444917"></a>

## Electra::DASHUrlHelpers::GetAllHierarchyBaseURLs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 310 · function

```
void Electra::DASHUrlHelpers::GetAllHierarchyBaseURLs(IPlayerSessionServices * InPlayerSessionServices,TArray<TSharedPtrTS<const FDashMPD_BaseURLType>> & OutBaseURLs,TSharedPtrTS<const IDashMPDElement> StartingAt)
```

AST · строки 310–321

```
312 Цикл с условием — while(StartingAt.IsValid())
314   Объявляет — const TArray<TSharedPtrTS<FDashMPD_BaseURLType>>& ElementBaseURLs = StartingAt->GetBaseURLs();
315   Если (ElementBaseURLs.Num())
317     Вызывает OutBaseURLs.Insert(ElementBaseURLs[0], 0)
319   Записывает в StartingAt значение StartingAt->GetParentElement()
```

<a id="sym-444918"></a>

## Electra::DASHUrlHelpers::GetAllHierarchyUrlQueries

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 329 · function

```
void Electra::DASHUrlHelpers::GetAllHierarchyUrlQueries(TArray<TSharedPtrTS<FDashMPD_UrlQueryInfoType>> & OutUrlQueries,TSharedPtrTS<const IDashMPDElement> StartingAt,EUrlQueryRequestType ForRequestType,bool bInclude2014)
```

AST · строки 329–371

```
331 Цикл с условием — while(StartingAt.IsValid())
333   Объявляет — TArray<TSharedPtrTS<FDashMPD_UrlQueryInfoType>> UrlQueries;
335   Объявляет — TArray<TSharedPtrTS<FDashMPD_DescriptorType>> Desc;
336   Записывает в Desc значение StartingAt->GetEssentialProperties().FilterByPredicate([bInclude2014](const TSharedPtrTS<FDashMPD_DescriptorType>& d) { return d->GetSchemeIdUri().Equals(UrlParam2016) || (bInclude2014 && d->GetSchemeIdUri().Equals(UrlParam2014)); })
338   Вызывает Desc.Append(StartingAt->GetSupplementalProperties().FilterByPredicate([bInclude2014](const TSharedPtrTS<FDashMPD_DescriptorType>& d) { return d->GetSchemeIdUri().Equals(UrlParam2016) || (bInclude2014 && d->GetSchemeIdUri().Equals(UrlParam2014)); }))
340   Цикл — for(int32 i=0; i<Desc.Num(); ++i)
342     Объявляет — const TArray<TSharedPtrTS<IDashMPDElement>>& WellKnown = Desc[i]->GetWellKnownDescriptors();
343     Цикл — for(int32 j=0; j<WellKnown.Num(); ++j)
345       Если (WellKnown[j]->GetElementType() == IDashMPDElement::EType::URLQueryInfo)
347         Объявляет — TSharedPtrTS<FDashMPD_UrlQueryInfoType> uq = StaticCastSharedPtr<FDashMPD_UrlQueryInfoType>(WellKnown[j]);
348         Объявляет — const TArray<FString>& IncIn = uq->GetIncludeInRequests();
349         Цикл — for(int32 k=0; k<IncIn.Num(); ++k)
353           Если (IncIn[k].Equals(TEXT("*")) || (ForRequestType == EUrlQueryRequestType::Segment && IncIn[k].Equals(TEXT("segment"))) || (ForRequestType == EUrlQueryRequestType::Xlink && IncIn[k].Equals(TEXT("xlink"))) || (ForRequestType == EUrlQueryRequestType::Mpd && IncIn[k].Equals(TEXT("mpd"))) || (ForRequestType == EUrlQueryRequestType::Callback && IncIn[k].Equals(TEXT("callback"))) || (ForRequestType == EUrlQueryRequestType::Chaining && IncIn[k].Equals(TEXT("chaining"))) || (ForRequestType == EUrlQueryRequestType::Fallback && IncIn[k].Equals(TEXT("fallback"))) || (ForRequestType == EUrlQueryRequestType::Steering && IncIn[k].Equals(TEXT("steering"))))
362             Вызывает UrlQueries.Emplace(MoveTemp(uq))
368   Вызывает OutUrlQueries.Insert(UrlQueries, 0)
369   Записывает в StartingAt значение StartingAt->GetParentElement()
```

<a id="sym-444919"></a>

## Electra::DASHUrlHelpers::GetAllHierarchyUrlQueries::__anon4e0692f80402

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 337 · function

```
Electra::DASHUrlHelpers::GetAllHierarchyUrlQueries::__anon4e0692f80402(const TSharedPtrTS<FDashMPD_DescriptorType>& d)
```

Лямбда AST · строки 337–337

```
336 Захват лямбды — [bInclude2014]
337 Возвращает d->GetSchemeIdUri().Equals(UrlParam2016) || (bInclude2014 && d->GetSchemeIdUri().Equals(UrlParam2014))
```

<a id="sym-444920"></a>

## Electra::DASHUrlHelpers::GetAllHierarchyUrlQueries::__anon4e0692f80502

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 339 · function

```
Electra::DASHUrlHelpers::GetAllHierarchyUrlQueries::__anon4e0692f80502(const TSharedPtrTS<FDashMPD_DescriptorType>& d)
```

Лямбда AST · строки 339–339

```
338 Захват лямбды — [bInclude2014]
339 Возвращает d->GetSchemeIdUri().Equals(UrlParam2016) || (bInclude2014 && d->GetSchemeIdUri().Equals(UrlParam2014))
```

<a id="sym-444921"></a>

## Electra::DASHUrlHelpers::ApplyUrlQueries

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 376 · function

```
FErrorDetail Electra::DASHUrlHelpers::ApplyUrlQueries(IPlayerSessionServices * PlayerSessionServices,const FString & InMPDUrl,FString & InOutURL,FString & OutRequestHeader,const TArray<TSharedPtrTS<FDashMPD_UrlQueryInfoType>> & UrlQueries)
```

AST · строки 376–704

```
378 Объявляет — FErrorDetail Error;
380 Если (UrlQueries.Num() == 0)
382   Возвращает Error
386 Если (InOutURL.StartsWith(SchemeDATA))
388   Возвращает Error
391 Объявляет — bool bAllowedToUse = true;
392 Объявляет — bool bMpdUrlParsed = false;
393 Объявляет — bool bInUrlParsed = false;
394 Объявляет — FURL_RFC3986 MpdUrl, InUrl;
396 Объявляет — FString TotalFinalQueryString;
397 Объявляет — FString TotalFinalHttpRequestHeader;
398 Объявляет — int32 NumBadQueryTemplates = 0;
401 Цикл — for(int32 nUrlQuery=0; nUrlQuery<UrlQueries.Num(); ++nUrlQuery)
403   Объявляет — const TSharedPtrTS<FDashMPD_UrlQueryInfoType>& uq = UrlQueries[nUrlQuery];
406   Если (uq->GetXLink().IsSet())
408     Записывает в Error значение CreateErrorAndLog(PlayerSessionServices, FString::Printf(TEXT("xlink is not supported on UrlQueryInfo / ExtUrlQueryInfo elements!")), ERRCODE_DASH_MPD_BUILDER_XLINK_NOT_SUPPORTED_ON_ELEMENT)
409     Возвращает Error
415   Объявляет — FString queryTemplate = uq->GetQueryTemplate();
416   Если (queryTemplate.IsEmpty())
418     Переходит к следующей итерации — continue;
421   Объявляет — TArray<FURL_RFC3986::FQueryParam> QueryParamList;
423   Если (uq->GetHeaderParamSources().Num() == 0)
427     Если (uq->GetUseMPDUrlQuery())
429       Если (!bMpdUrlParsed)
431         Записывает в bMpdUrlParsed значение true
432         Вызывает MpdUrl.Parse(InMPDUrl)
434       Вызывает MpdUrl.GetQueryParams(QueryParamList, false)
437     Если (!uq->GetQueryString().IsEmpty())
439       Вызывает FURL_RFC3986::GetQueryParams(QueryParamList, uq->GetQueryString(), false)
443     Цикл — for(int32 i=0; i<QueryParamList.Num(); ++i)
445       Если (QueryParamList[i].Value.StartsWith(TEXT("$urn:")))
447         Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Ignoring unsupported scheme \"%s\" in UrlQueryInfo."), *QueryParamList[i].Value))
448         Вызывает QueryParamList.RemoveAt(i)
449         Операция — --i
456     Если (uq->GetSameOriginOnly())
458       Если (!bMpdUrlParsed)
460         Записывает в bMpdUrlParsed значение true
461         Вызывает MpdUrl.Parse(InMPDUrl)
463       Если (!bInUrlParsed)
465         Записывает в bInUrlParsed значение true
466         Вызывает InUrl.Parse(InOutURL)
468       Если (!InUrl.HasSameOriginAs(MpdUrl))
471         Переходит к следующей итерации — continue;
475   Иначе
477     Объявляет — TSharedPtrTS<IPlayerEntityCache> EntityCache = PlayerSessionServices ? PlayerSessionServices->GetEntityCache() : nullptr;
478     Если (!EntityCache.IsValid())
480       Переходит к следующей итерации — continue;
493     Цикл — for(int32 nHdrSrc=0; nHdrSrc<uq->GetHeaderParamSources().Num(); ++nHdrSrc)
495       Объявляет — FString ResponseHeaderURL;
496       Объявляет — TArray<HTTP::FHTTPHeader> ResponseHeaders;
497       Если (uq->GetHeaderParamSources()[nHdrSrc].Equals(TEXT("segment")))
499         Вызывает EntityCache->GetRecentResponseHeaders(ResponseHeaderURL, ResponseHeaders, IPlayerEntityCache::EEntityType::Segment)
501       Иначе
501         Если (uq->GetHeaderParamSources()[nHdrSrc].Equals(TEXT("xlink")))
503           Вызывает EntityCache->GetRecentResponseHeaders(ResponseHeaderURL, ResponseHeaders, IPlayerEntityCache::EEntityType::XLink)
505         Иначе
505           Если (uq->GetHeaderParamSources()[nHdrSrc].Equals(TEXT("mpd")))
507             Вызывает EntityCache->GetRecentResponseHeaders(ResponseHeaderURL, ResponseHeaders, IPlayerEntityCache::EEntityType::Document)
509           Иначе
509             Если (uq->GetHeaderParamSources()[nHdrSrc].Equals(TEXT("callback")))
511               Вызывает EntityCache->GetRecentResponseHeaders(ResponseHeaderURL, ResponseHeaders, IPlayerEntityCache::EEntityType::Callback)
513             Иначе
516               Переходит к следующей итерации — continue;
519       Если (!ResponseHeaderURL.IsEmpty() && ResponseHeaders.Num())
522         Если (uq->GetSameOriginOnly())
524           Объявляет — FURL_RFC3986 HeaderUrl;
525           Вызывает HeaderUrl.Parse(ResponseHeaderURL)
526           Если (!bInUrlParsed)
528             Записывает в bInUrlParsed значение true
529             Вызывает InUrl.Parse(InOutURL)
531           Если (!InUrl.HasSameOriginAs(HeaderUrl))
534             Переходит к следующей итерации — continue;
538         Цикл — for(int32 i=0; i<ResponseHeaders.Num(); ++i)
541           Объявляет — bool bUpdated = false;
542           Цикл — for(int32 j=0; j<QueryParamList.Num(); ++j)
544             Если (QueryParamList[j].Name.Equals(*ResponseHeaders[i].Header))
546               Записывает в QueryParamList[j].Value значение ResponseHeaders[i].Value
547               Записывает в bUpdated значение true
548               Выходит из ближайшего цикла или switch — break;
551           Если (!bUpdated)
553             Вызывает QueryParamList.Emplace(FURL_RFC3986::FQueryParam({MoveTemp(ResponseHeaders[i].Header), MoveTemp(ResponseHeaders[i].Value)}))
561   Объявляет — FString FinalQueryString;
562   Цикл с условием — while(!queryTemplate.IsEmpty())
564     Объявляет — int32 tokenPos = INDEX_NONE;
565     Если (!queryTemplate.FindChar(TCHAR('$'), tokenPos))
568       Вызывает FinalQueryString.Append(queryTemplate)
569       Выходит из ближайшего цикла или switch — break;
571     Иначе
574       Если (tokenPos)
576         Вызывает FinalQueryString.Append(queryTemplate.Mid(0, tokenPos))
579       Объявляет — int32 token2Pos = queryTemplate.Find(TEXT("$"), ESearchCase::CaseSensitive, ESearchDir::FromStart, tokenPos+1);
580       Если (token2Pos != INDEX_NONE)
582         Объявляет — FString token(queryTemplate.Mid(tokenPos+1, token2Pos-tokenPos-1));
583         Вызывает queryTemplate.RightChopInline(token2Pos+1, EAllowShrinking::No)
585         Если (token.IsEmpty())
587           Вызывает FinalQueryString.AppendChar(TCHAR('$'))
590         Иначе
590           Если (token.Equals(TEXT("querypart")))
592             Объявляет — FString queryPart;
593             Цикл — for(int32 i=0; i<QueryParamList.Num(); ++i)
595               Если (i)
597                 Вызывает queryPart.AppendChar(TCHAR('&'))
599               Вызывает queryPart.Append(QueryParamList[i].Name)
600               Вызывает queryPart.AppendChar(TCHAR('='))
601               Вызывает queryPart.Append(QueryParamList[i].Value)
603             Вызывает FinalQueryString.Append(queryPart)
606           Иначе
606             Если (token.StartsWith(TEXT("query:"), ESearchCase::CaseSensitive))
608               Вызывает token.RightChopInline(6, EAllowShrinking::No)
609               Объявляет — int32 Index = QueryParamList.IndexOfByPredicate([token](const FURL_RFC3986::FQueryParam& qp){ return qp.Name.Equals(token); });
610               Если (Index != INDEX_NONE)
613                 Если (FinalQueryString.IsEmpty() || (FinalQueryString.Len() && FinalQueryString[FinalQueryString.Len()-1] != TCHAR('=')))
615                   Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("UrlQueryInfo does not provide a '=' to append the value of \"%s\" to."), *token))
618                 Вызывает FinalQueryString.Append(QueryParamList[Index].Value)
622             Иначе
622               Если (token.StartsWith(TEXT("header:"), ESearchCase::CaseSensitive))
624                 Вызывает token.RightChopInline(7, EAllowShrinking::No)
625                 Объявляет — int32 Index = QueryParamList.IndexOfByPredicate([token](const FURL_RFC3986::FQueryParam& qp){ return qp.Name.Equals(token); });
626                 Если (Index != INDEX_NONE)
629                   Если (FinalQueryString.IsEmpty() || (FinalQueryString.Len() && FinalQueryString[FinalQueryString.Len()-1] != TCHAR('=')))
631                     Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("UrlQueryInfo does not provide a '=' to append the value of \"%s\" to."), *token))
634                   Вызывает FinalQueryString.Append(QueryParamList[Index].Value)
637               Иначе
642       Иначе
645         Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("UrlQueryInfo has a malformed @queryTemplate string.")))
646         Вызывает FinalQueryString.Empty()
647         Операция — ++NumBadQueryTemplates
648         Выходит из ближайшего цикла или switch — break;
654   Цикл с условием — while(FinalQueryString.ReplaceInline(TEXT("&&"), TEXT("&")))
656   Если (FinalQueryString.Len() && FinalQueryString[FinalQueryString.Len()-1] == TCHAR('&'))
658     Вызывает FinalQueryString.LeftChopInline(1)
662   Если (uq->GetExtendedUrlInfoType() == FDashMPD_UrlQueryInfoType::EExtendedUrlInfoType::ExtUrlQueryInfo)
665     Если (FinalQueryString.Len() && TotalFinalQueryString.Len() && TotalFinalQueryString[0] != TCHAR('&'))
667       Вызывает TotalFinalQueryString.AppendChar(TCHAR('&'))
669     Вызывает TotalFinalQueryString.Append(FinalQueryString)
671   Иначе
671     Если (uq->GetExtendedUrlInfoType() == FDashMPD_UrlQueryInfoType::EExtendedUrlInfoType::ExtHttpHeaderInfo)
673       Объявляет — FString FinalHeaderString = FinalQueryString.Replace(TEXT("&"), TEXT(", "), ESearchCase::CaseSensitive);
674       Если (FinalHeaderString.Len() && TotalFinalHttpRequestHeader.Len() > 1 && TotalFinalHttpRequestHeader[0] != TCHAR(',') && TotalFinalHttpRequestHeader[1] != TCHAR(' '))
676         Вызывает TotalFinalHttpRequestHeader.Append(TEXT(", "))
678       Вызывает TotalFinalHttpRequestHeader.Append(FinalHeaderString)
680     Иначе
683       Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Unsupported type of UrlQueryInfo")))
688 Если (NumBadQueryTemplates == UrlQueries.Num())
691   Возвращает Error
694 Если (!bInUrlParsed)
696   Записывает в bInUrlParsed значение true
697   Вызывает InUrl.Parse(InOutURL)
699 Вызывает InUrl.AddOrUpdateQueryParams(TotalFinalQueryString)
700 Записывает в InOutURL значение InUrl.Get()
701 Записывает в OutRequestHeader значение TotalFinalHttpRequestHeader
703 Возвращает Error
```

<a id="sym-444922"></a>

## Electra::DASHUrlHelpers::ApplyUrlQueries::__anon4e0692f80602

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 609 · function

```
Electra::DASHUrlHelpers::ApplyUrlQueries::__anon4e0692f80602(const FURL_RFC3986::FQueryParam& qp)
```

Лямбда AST · строки 609–609

```
609 Захват лямбды — [token]
609 Возвращает qp.Name.Equals(token)
```

<a id="sym-444923"></a>

## Electra::DASHUrlHelpers::ApplyUrlQueries::__anon4e0692f80702

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 625 · function

```
Electra::DASHUrlHelpers::ApplyUrlQueries::__anon4e0692f80702(const FURL_RFC3986::FQueryParam& qp)
```

Лямбда AST · строки 625–625

```
625 Захват лямбды — [token]
625 Возвращает qp.Name.Equals(token)
```

<a id="sym-444924"></a>

## Electra::DASHUrlHelpers::BuildAbsoluteElementURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 712 · function

```
bool Electra::DASHUrlHelpers::BuildAbsoluteElementURL(FString & OutURL,FTimeValue & ATO,TMediaOptionalValue<bool> & bATOComplete,const FString & DocumentURL,const TArray<TSharedPtrTS<const FDashMPD_BaseURLType>> & BaseURLs,const FString & InElementURL)
```

AST · строки 712–759

```
714 Объявляет — FTimeValue SumOfUrlATOs(FTimeValue::GetZero());
715 Вызывает ATO.SetToZero()
716 Вызывает bATOComplete.Reset()
719 Если (InElementURL.StartsWith(TEXT("data:")))
721   Записывает в OutURL значение InElementURL
722   Возвращает true
725 Объявляет — FURL_RFC3986 UrlParser;
728 Если (InElementURL.IsEmpty() && BaseURLs.Num() == 0)
730   Записывает в OutURL значение DocumentURL
731   Возвращает true
737 Если (!UrlParser.Parse(DocumentURL))
739   Возвращает false
741 Цикл — for(int32 nBase=0; nBase<BaseURLs.Num(); ++nBase)
743   Вызывает UrlParser.ResolveWith(BaseURLs[nBase]->GetURL())
744   Обновляет SumOfUrlATOs операцией += с BaseURLs[nBase]->GetAvailabilityTimeOffset()
745   Если (!bATOComplete.IsSet())
747     Записывает в bATOComplete значение BaseURLs[nBase]->GetAvailabilityTimeComplete()
749   Иначе
749     Если (BaseURLs[nBase]->GetAvailabilityTimeComplete().IsSet() && BaseURLs[nBase]->GetAvailabilityTimeComplete().Value() != bATOComplete.Value())
755 Вызывает UrlParser.ResolveWith(InElementURL)
756 Записывает в OutURL значение UrlParser.Get()
757 Записывает в ATO значение SumOfUrlATOs
758 Возвращает UrlParser.IsAbsolute()
```

<a id="sym-444925"></a>

## Electra::DASHUrlHelpers::ApplyAnnexEByteRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 761 · function

```
FString Electra::DASHUrlHelpers::ApplyAnnexEByteRange(FString InURL,FString InRange,FString InByteRangeParam)
```

AST · строки 761–853

```
763 Если (InRange.IsEmpty() || InByteRangeParam.IsEmpty())
765   Возвращает MoveTemp(InURL)
767 Объявляет — int32 DashPos = INDEX_NONE;
768 Если (!InRange.FindChar(TCHAR('-'), DashPos))
770   Возвращает MoveTemp(InURL)
773 Объявляет — int32 QueryPos = INDEX_NONE;
774 Вызывает InURL.FindChar(TCHAR('?'), QueryPos)
776 Объявляет — FString NewURL;
777 Цикл с условием — while(!InByteRangeParam.IsEmpty())
779   Объявляет — int32 tokenPos = INDEX_NONE;
780   Если (!InByteRangeParam.FindChar(TCHAR('$'), tokenPos))
782     Вызывает NewURL.Append(InByteRangeParam)
783     Выходит из ближайшего цикла или switch — break;
785   Иначе
788     Если (tokenPos)
790       Вызывает NewURL.Append(InByteRangeParam.Mid(0, tokenPos))
793     Объявляет — int32 token2Pos = InByteRangeParam.Find(TEXT("$"), ESearchCase::CaseSensitive, ESearchDir::FromStart, tokenPos+1);
794     Если (token2Pos != INDEX_NONE)
796       Объявляет — FString token(InByteRangeParam.Mid(tokenPos+1, token2Pos-tokenPos-1));
797       Вызывает InByteRangeParam.RightChopInline(token2Pos+1, EAllowShrinking::No)
799       Если (token.IsEmpty())
801         Вызывает NewURL.AppendChar(TCHAR('$'))
804       Иначе
804         Если (token.Equals(TEXT("base")))
806           Вызывает NewURL.Append(InURL.Mid(0, QueryPos != INDEX_NONE ? QueryPos : MAX_int32))
809         Иначе
809           Если (token.Equals(TEXT("query")))
811             Объявляет — FString query = InURL.Mid(QueryPos != INDEX_NONE ? QueryPos + 1 : MAX_int32);
812             Если (query.IsEmpty())
815               Если (NewURL.Len() && NewURL[NewURL.Len() - 1] == TCHAR('&'))
817                 Вызывает NewURL.LeftChopInline(1, EAllowShrinking::No)
820               Если (InByteRangeParam.Len() && InByteRangeParam[0] == TCHAR('&'))
822                 Вызывает InByteRangeParam.RightChopInline(1, EAllowShrinking::No)
825             Иначе
827               Вызывает NewURL.Append(query)
831           Иначе
831             Если (token.Equals(TEXT("first")))
833               Вызывает NewURL.Append(InRange.Mid(0, DashPos))
836             Иначе
836               Если (token.Equals(TEXT("last")))
838                 Вызывает NewURL.Append(InRange.Mid(DashPos + 1))
840               Иначе
845     Иначе
848       Возвращает InURL
852 Возвращает NewURL
```

<a id="sym-444926"></a>

## Electra::DASHUrlHelpers::ApplyAnnexEByteRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 855 · function

```
FString Electra::DASHUrlHelpers::ApplyAnnexEByteRange(FString InURL,FString InRange,const TArray<TSharedPtrTS<const FDashMPD_BaseURLType>> & BaseURLs)
```

AST · строки 855–873

```
858 Если (InRange.IsEmpty() || BaseURLs.Num() == 0)
860   Возвращает MoveTemp(InURL)
863 Объявляет — FString byteRange;
864 Цикл — for(int32 i=0; i<BaseURLs.Num(); ++i)
866   Записывает в byteRange значение BaseURLs[i]->GetByteRange()
867   Если (!byteRange.IsEmpty())
869     Выходит из ближайшего цикла или switch — break;
872 Возвращает ApplyAnnexEByteRange(InURL, InRange, byteRange)
```

<a id="sym-444927"></a>

## Electra::FManifestBuilderDASH::FManifestBuilderDASH

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 883 · prototype

```
Electra::FManifestBuilderDASH::FManifestBuilderDASH(IPlayerSessionServices * InPlayerSessionServices)
```

[Разбор связанной реализации](symbols-0445.md#sym-444932)

<a id="sym-444928"></a>

## Electra::FManifestBuilderDASH::~FManifestBuilderDASH

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 884 · prototype

```
Electra::FManifestBuilderDASH::~FManifestBuilderDASH()
```

Явное объявление · строки 884–884

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444929"></a>

## Electra::FManifestBuilderDASH::BuildFromMPD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 886 · prototype

```
FErrorDetail Electra::FManifestBuilderDASH::BuildFromMPD(TSharedPtrTS<FManifestDASHInternal> & OutMPD,TCHAR * InOutMPDXML,const FString & EffectiveURL,const FString & ETag,const TArray<FElectraHTTPStreamHeader> & InResponseHeaders)
```

[Разбор связанной реализации](symbols-0445.md#sym-444933)

<a id="sym-444930"></a>

## Electra::FManifestBuilderDASH::ELECTRA_IMPL_DEFAULT_ERROR_METHODS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 889 · prototype

```
Electra::FManifestBuilderDASH::ELECTRA_IMPL_DEFAULT_ERROR_METHODS(DASHMPDBuilder)
```

[Одноимённые определения макроса](macros.md#macro-502)

<a id="sym-444931"></a>

## Electra::IManifestBuilderDASH::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 897 · function

```
IManifestBuilderDASH * Electra::IManifestBuilderDASH::Create(IPlayerSessionServices * InPlayerSessionServices)
```

AST · строки 897–900

```
899 Возвращает new FManifestBuilderDASH(InPlayerSessionServices)
```

<a id="sym-444932"></a>

## Electra::FManifestBuilderDASH::FManifestBuilderDASH

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 904 · function

```
Electra::FManifestBuilderDASH::FManifestBuilderDASH(IPlayerSessionServices * InPlayerSessionServices)
```

AST · строки 904–907

```
905 Инициализирует — : PlayerSessionServices(InPlayerSessionServices)
906 Пустое тело функции.
```

<a id="sym-444933"></a>

## Electra::FManifestBuilderDASH::BuildFromMPD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 909 · function

```
FErrorDetail Electra::FManifestBuilderDASH::BuildFromMPD(TSharedPtrTS<FManifestDASHInternal> & OutMPD,TCHAR * InOutMPDXML,const FString & EffectiveURL,const FString & ETag,const TArray<FElectraHTTPStreamHeader> & InResponseHeaders)
```

AST · строки 909–1038

```
911 Объявляет — TSharedPtrTS<FDashMPD_MPDType> NewMPD;
912 Объявляет — TArray<TWeakPtrTS<IDashMPDElement>> XLinkElements;
913 Объявляет — FDashMPD_RootEntities RootEntities;
915 Объявляет — FErrorDetail Error = IManifestParserDASH::BuildFromMPD(RootEntities, XLinkElements, InOutMPDXML, TEXT("MPD"), PlayerSessionServices);
916 Если (Error.IsSet())
918   Возвращает Error
920 Если (RootEntities.MPDs.Num() == 0)
922   Возвращает CreateErrorAndLog(PlayerSessionServices, FString::Printf(TEXT("No root <MPD> element found")), ERRCODE_DASH_MPD_BUILDER_MISSING_REQUIRED_ELEMENT)
924 Записывает в NewMPD значение RootEntities.MPDs[0]
925 Вызывает NewMPD->SetDocumentURL(EffectiveURL)
926 Вызывает NewMPD->SetETag(ETag)
929 Объявляет — bool bHasUsableProfile = UE_ARRAY_COUNT(SupportedProfiles) == 0;
930 Объявляет — const TArray<FString>& MPDProfiles = NewMPD->GetProfiles();
931 Если (MPDProfiles.Num() == 0)
933   Возвращает CreateErrorAndLog(PlayerSessionServices, FString::Printf(TEXT("MPD@profiles is required")), ERRCODE_DASH_MPD_BUILDER_MISSING_REQUIRED_ATTRIBUTE)
935 Объявляет — bool bUsesDVBDashProfile = false;
936 Цикл — for(int32 nSupportedProfile=0; !bHasUsableProfile && nSupportedProfile<UE_ARRAY_COUNT(SupportedProfiles); ++nSupportedProfile)
938   Цикл — for(int32 nProfile=0; nProfile<MPDProfiles.Num(); ++nProfile)
940     Если (MPDProfiles[nProfile].Equals(SupportedProfiles[nSupportedProfile]))
942       Записывает в bHasUsableProfile значение true
944     Если (MPDProfiles[nProfile].StartsWith(DVBDashProfilePrefix))
946       Записывает в bUsesDVBDashProfile значение true
950 Если (!bHasUsableProfile)
952   Возвращает CreateErrorAndLog(PlayerSessionServices, FString::Printf(TEXT("MPD is of no supported profile")), ERRCODE_DASH_MPD_BUILDER_UNSUPPORTED_PROFILE)
954 Вызывает NewMPD->SetDVBDash(bUsesDVBDashProfile)
957 Объявляет — FString DashProtocol(TEXT("dash"));
958 Объявляет — const TArray<TSharedPtrTS<FDashMPD_DescriptorType>>& EssentialProperties = NewMPD->GetEssentialProperties();
959 Объявляет — TArray<bool> IsSupported;
960 Вызывает IsSupported.SetNum(EssentialProperties.Num())
962 Цикл — for(int32 i=0; i<IsSupported.Num(); ++i)
964   Записывает в IsSupported[i] значение false
966 Цикл — for(int32 nEssProp=0; nEssProp<EssentialProperties.Num(); ++nEssProp)
969   Если (IsSupported[nEssProp])
971     Переходит к следующей итерации — continue;
974   Цикл — for(int32 nSupportedEssProp=0; nSupportedEssProp<UE_ARRAY_COUNT(SupportedEssentialProperties); ++nSupportedEssProp)
976     Если (EssentialProperties[nEssProp]->GetSchemeIdUri().Equals(SupportedEssentialProperties[nSupportedEssProp]))
978       Записывает в IsSupported[nEssProp] значение true
979       Выходит из ближайшего цикла или switch — break;
983   Если (!IsSupported[nEssProp] && !EssentialProperties[nEssProp]->GetSchemeIdUri().StartsWith(EssentialDashReservedPropertyPrefix))
985     Объявляет — IPlayerSessionServices::FPlaylistProperty Prop;
986     Записывает в Prop.Tag значение EssentialProperties[nEssProp]->GetSchemeIdUri()
987     Записывает в Prop.Value значение EssentialProperties[nEssProp]->GetValue()
988     Объявляет — IPlayerSessionServices::ECustomPropertyResult Result = PlayerSessionServices->ValidateMainPlaylistCustomProperty(DashProtocol, EffectiveURL, InResponseHeaders, Prop);
990     Записывает в IsSupported[nEssProp] значение Result == IPlayerSessionServices::ECustomPropertyResult::Accept
994   Если (IsSupported[nEssProp] && EssentialProperties[nEssProp]->GetID().Len())
996     Цикл — for(int32 j=0; j<EssentialProperties.Num(); ++j)
998       Если (j!=nEssProp && EssentialProperties[nEssProp]->GetID().Equals(EssentialProperties[j]->GetID()))
1000         Записывает в IsSupported[j] значение true
1006 Если (PlayerSessionServices->ValidateMainPlaylistCustomProperty(DashProtocol, EffectiveURL, InResponseHeaders, IPlayerSessionServices::FPlaylistProperty()) == IPlayerSessionServices::ECustomPropertyResult::Reject)
1008   Возвращает CreateErrorAndLog(PlayerSessionServices, FString::Printf(TEXT("MPD has been rejected by application")), ERRCODE_DASH_MPD_BUILDER_REJECTED_BY_APPLICATION)
1011 Цикл — for(int32 nEssProp=0; nEssProp<EssentialProperties.Num(); ++nEssProp)
1013   Если (!IsSupported[nEssProp])
1015     Возвращает CreateErrorAndLog(PlayerSessionServices, FString::Printf(TEXT("MPD requires unsupported EssentialProperty \"%s\" for playback"), *EssentialProperties[nEssProp]->GetSchemeIdUri()), ERRCODE_DASH_MPD_BUILDER_UNSUPPORTED_ESSENTIAL_PROPERTY)
1021 Цикл — for(int32 nRemoteElement=0; nRemoteElement<XLinkElements.Num(); ++nRemoteElement)
1023   Объявляет — TSharedPtrTS<IDashMPDElement> XElem = XLinkElements[nRemoteElement].Pin();
1024   Если (XElem.IsValid() && !XElem->GetXLink().GetActuate().Equals(XLinkActuateOnLoad))
1026     Вызывает XLinkElements.RemoveAt(nRemoteElement)
1027     Операция — --nRemoteElement
1031 Объявляет — TSharedPtrTS<FManifestDASHInternal> NewManifest = MakeSharedTS<FManifestDASHInternal>();
1032 Записывает в Error значение NewManifest->Build(PlayerSessionServices, NewMPD, MoveTemp(XLinkElements))
1033 Если (Error.IsOK() || Error.IsTryAgain())
1035   Записывает в OutMPD значение MoveTemp(NewManifest)
1037 Возвращает Error
```

<a id="sym-444934"></a>

## Electra::FManifestDASHInternal::PrepareRemoteElementLoadRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 1042 · function

```
FErrorDetail Electra::FManifestDASHInternal::PrepareRemoteElementLoadRequest(TArray<TWeakPtrTS<FMPDLoadRequestDASH>> & OutRemoteElementLoadRequests,TWeakPtrTS<IDashMPDElement> InElementWithXLink,int64 RequestID)
```

AST · строки 1042–1126

```
1044 Объявляет — FErrorDetail Error;
1045 Объявляет — TSharedPtrTS<IDashMPDElement> XElem = InElementWithXLink.Pin();
1046 Если (XElem.IsValid())
1048   Объявляет — IDashMPDElement::FXLink& xl = XElem->GetXLink();
1051   Вызывает check(!xl.LoadRequest.IsValid())
1052   Если (xl.LoadRequest.IsValid())
1055     Возвращает Error
1058   Объявляет — FMPDLoadRequestDASH::ELoadType LoadReqType = FMPDLoadRequestDASH::ELoadType::MPD;
1059   Выбор ветви — switch(XElem->GetElementType())
1061     Ветка IDashMPDElement::EType::Period
1061       Записывает в LoadReqType значение FMPDLoadRequestDASH::ELoadType::XLink_Period
1061       Выходит из ближайшего цикла или switch — break;
1062     Ветка IDashMPDElement::EType::AdaptationSet
1062       Записывает в LoadReqType значение FMPDLoadRequestDASH::ELoadType::XLink_AdaptationSet
1062       Выходит из ближайшего цикла или switch — break;
1063     Ветка IDashMPDElement::EType::URLQueryInfo
1063       Записывает в LoadReqType значение FMPDLoadRequestDASH::ELoadType::XLink_URLQuery
1063       Выходит из ближайшего цикла или switch — break;
1064     Ветка IDashMPDElement::EType::EventStream
1064       Записывает в LoadReqType значение FMPDLoadRequestDASH::ELoadType::XLink_EventStream
1064       Выходит из ближайшего цикла или switch — break;
1065     Ветка IDashMPDElement::EType::SegmentList
1065       Записывает в LoadReqType значение FMPDLoadRequestDASH::ELoadType::XLink_SegmentList
1065       Выходит из ближайшего цикла или switch — break;
1066     Ветка IDashMPDElement::EType::InitializationSet
1066       Записывает в LoadReqType значение FMPDLoadRequestDASH::ELoadType::XLink_InitializationSet
1066       Выходит из ближайшего цикла или switch — break;
1067     Ветка default
1068       Возвращает CreateErrorAndLog(PlayerSessionServices, FString::Printf(TEXT("xlink on %s element is not supported"), *XElem->GetName()), ERRCODE_DASH_MPD_BUILDER_XLINK_NOT_SUPPORTED_ON_ELEMENT)
1071   Объявляет — FString URL;
1072   Объявляет — FString RequestHeader;
1073   Объявляет — FTimeValue UrlATO;
1074   Объявляет — TMediaOptionalValue<bool> bATOComplete;
1076   Объявляет — FString XlinkHRef = xl.GetHref();
1077   Если (!XlinkHRef.Equals(XLinkResolveToZero))
1079     Если (DASHUrlHelpers::IsAbsoluteURL(XlinkHRef))
1081       Записывает в URL значение MoveTemp(XlinkHRef)
1083     Иначе
1085       Объявляет — TArray<TSharedPtrTS<const FDashMPD_BaseURLType>> OutBaseURLs;
1086       Вызывает DASHUrlHelpers::GetAllHierarchyBaseURLs(PlayerSessionServices, OutBaseURLs, XElem->GetParentElement())
1087       Если (!DASHUrlHelpers::BuildAbsoluteElementURL(URL, UrlATO, bATOComplete, MPDRoot->GetDocumentURL(), OutBaseURLs, XlinkHRef))
1090         Возвращает CreateErrorAndLog(PlayerSessionServices, FString::Printf(TEXT("xlink:href did not resolve to an absolute URL")), ERRCODE_DASH_MPD_BUILDER_URL_FAILED_TO_RESOLVE)
1095     Объявляет — TArray<TSharedPtrTS<FDashMPD_UrlQueryInfoType>> UrlQueries;
1096     Вызывает DASHUrlHelpers::GetAllHierarchyUrlQueries(UrlQueries, XElem->GetParentElement(), DASHUrlHelpers::EUrlQueryRequestType::Xlink, false)
1098     Записывает в Error значение DASHUrlHelpers::ApplyUrlQueries(PlayerSessionServices, MPDRoot->GetDocumentURL(), URL, RequestHeader, UrlQueries)
1099     Если (Error.IsSet())
1101       Возвращает Error
1104   Иначе
1106     Записывает в URL значение XlinkHRef
1109   Объявляет — TSharedPtrTS<FMPDLoadRequestDASH> LoadReq = MakeSharedTS<FMPDLoadRequestDASH>();
1110   Записывает в LoadReq->LoadType значение LoadReqType
1111   Записывает в LoadReq->Url.URL значение URL
1112   Если (RequestHeader.Len())
1114     Вызывает LoadReq->Headers.Emplace(HTTP::FHTTPHeader({DASH::HTTPHeaderOptionName, RequestHeader}))
1116   Записывает в LoadReq->XLinkElement значение XElem
1119   Записывает в xl.LoadRequest значение LoadReq
1120   Записывает в xl.LastResolveID значение RequestID
1123   Вызывает OutRemoteElementLoadRequests.Emplace(LoadReq)
1125 Возвращает Error
```

<a id="sym-444935"></a>

## Electra::FManifestDASHInternal::InjectEpicTimingSources

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 1129 · function

```
void Electra::FManifestDASHInternal::InjectEpicTimingSources()
```

AST с фрагментами · строки 1129–1147

```
1131 Объявляет — const TArray<TSharedPtrTS<FDashMPD_DescriptorType>>& UTCTimings = MPDRoot->GetUTCTimings();
1133 Объявляет — const TArray<FURL_RFC3986::FQueryParam>& frgs(ReplayEventParams.GetUrlFragmentParams());
1134 Цикл — for(int32 i=0,iMax=frgs.Num(); i<iMax; ++i)
1136   Если (frgs[i].Name.Equals(CustomOptions::Custom_EpicUTCUrl))
1138     Вызывает MPDRoot->AddUTCTimingElement(FString(), DASH::Schemes::TimingSources::Scheme_urn_mpeg_dash_utc_httpxsdate2014, FString(), frgs[i].Value)
1139     Записывает в bDidInjectUTCTimingElements значение true
1141   Иначе
1141     Если (frgs[i].Name.Equals(CustomOptions::Custom_EpicUTCNow))
1143       Вызывает MPDRoot->AddUTCTimingElement(FString(), DASH::Schemes::TimingSources::Scheme_urn_mpeg_dash_utc_direct2014, FString(), frgs[i].Value)
1144       Записывает в bDidInjectUTCTimingElements значение true
```

<a id="sym-444936"></a>

## Electra::FManifestDASHInternal::TransformIntoEpicEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 1149 · function

```
void Electra::FManifestDASHInternal::TransformIntoEpicEvent()
```

AST с фрагментами · строки 1149–1237

```
1152 Если (PresentationType == EPresentationType::Static)
1154   Объявляет — FString Arg;
1155   Объявляет — bool bStaticStart = false;
1156   Объявляет — bool bDynamicStart = false;
1158   Объявляет — const TArray<FURL_RFC3986::FQueryParam>& frgs(ReplayEventParams.GetUrlFragmentParams());
1159   Цикл — for(int32 i=0,iMax=frgs.Num(); i<iMax; ++i)
1161     Записывает в bStaticStart значение frgs[i].Name.Equals(CustomOptions::Custom_EpicStaticStart)
1162     Записывает в bDynamicStart значение frgs[i].Name.Equals(CustomOptions::Custom_EpicDynamicStart)
1163     Если (bStaticStart || bDynamicStart)
1165       Записывает в Arg значение frgs[i].Value
1166       Выходит из ближайшего цикла или switch — break;
1171   Если (!bStaticStart && !bDynamicStart)
1173     Завершает вызов без значения
1176   Объявляет — TArray<FString> Params;
1177   Если (!Arg.IsEmpty())
1179     Объявляет — const TCHAR* const Delimiter = TEXT(",");
1180     Вызывает Arg.ParseIntoArray(Params, Delimiter, true)
1182   Если (Params.Num())
1184     Записывает в EpicEventType значение bStaticStart ? EEpicEventType::Static : EEpicEventType::Dynamic
1187     Объявляет — FTimeValue Start;
1188     Объявляет — FString Time = Params[0];
1189     Если (Time.StartsWith(TEXT("now")))
1191       Вызывает Time.RightChopInline(3)
1192       Записывает в Start значение PlayerSessionServices->GetSynchronizedUTCTime()->GetTime()
1194     Если (!Time.IsEmpty())
1196       Объявляет — FTimeValue Posix = FTimeValue().SetFromTimeFraction(FTimeFraction().SetFromFloatString(Time));
1197       Если (Posix.IsValid())
1199         Если (Start.IsValid())
1201           Обновляет Start операцией += с Posix
1203         Иначе
1205           Записывает в Start значение Posix
1209     Если (Start.IsValid())
1211       Вызывает MPDRoot->SetAvailabilityStartTime(Start)
1212       Если (EpicEventType == EEpicEventType::Dynamic)
1214         Вызывает MPDRoot->SetPublishTime(Start)
1215         Вызывает MPDRoot->SetType(TEXT("dynamic"))
1216         Записывает в PresentationType значение EPresentationType::Dynamic
1217         Если (Params.Num() > 1)
1219           Объявляет — FTimeValue spd = FTimeValue().SetFromTimeFraction(FTimeFraction().SetFromFloatString(Params[1]));
1220           Вызывает MPDRoot->SetSuggestedPresentationDelay(spd)
1223         Иначе
1223           Если (!MPDRoot->GetSuggestedPresentationDelay().IsValid())
1225             Вызывает MPDRoot->SetSuggestedPresentationDelay(MPDRoot->GetMinBufferTime())
1229       Перебор — for(auto &Period : GetPeriods())
1231         Записывает в Period->StartAST значение Period->Start + Start
1232         Записывает в Period->EndAST значение Period->End + Start
```

<a id="sym-444937"></a>

## Electra::FManifestDASHInternal::PrepareEpicEventForLooping

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 1239 · function

```
void Electra::FManifestDASHInternal::PrepareEpicEventForLooping(int32 InNumLoopsToAdd)
```

AST · строки 1239–1257

```
1241 Если (OriginalPresentationDuration.IsValid())
1243   Объявляет — FTimeValue ast = GetAnchorTime();
1244   Объявляет — FTimeValue AddDur = OriginalPresentationDuration * InNumLoopsToAdd;
1245   Объявляет — FTimeValue Start = ast + AddDur;
1246   Вызывает MPDRoot->SetAvailabilityStartTime(Start)
1247   Если (EpicEventType == EEpicEventType::Dynamic)
1249     Вызывает MPDRoot->SetPublishTime(Start)
1251   Перебор — for(auto &Period : GetPeriods())
1253     Обновляет Period->StartAST операцией += с AddDur
1254     Обновляет Period->EndAST операцией += с AddDur
```

<a id="sym-444938"></a>

## Electra::FManifestDASHInternal::Build

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 1260 · function

```
FErrorDetail Electra::FManifestDASHInternal::Build(IPlayerSessionServices * InPlayerSessionServices,TSharedPtr<FDashMPD_MPDType,ESPMode::ThreadSafe> InMPDRoot,TArray<TWeakPtrTS<IDashMPDElement>> InXLinkElements)
```

AST · строки 1260–1317

```
1262 Записывает в PlayerSessionServices значение InPlayerSessionServices
1263 Записывает в RemoteElementsToResolve значение MoveTemp(InXLinkElements)
1265 Объявляет — FErrorDetail Error;
1267 Записывает в MPDRoot значение InMPDRoot
1271 Записывает в PresentationType значение MPDRoot->GetType().Equals(TEXT("static")) ? EPresentationType::Static : EPresentationType::Dynamic
1274 Если (PresentationType == EPresentationType::Dynamic)
1276   Если (!MPDRoot->GetAvailabilityStartTime().IsValid() || !MPDRoot->GetPublishTime().IsValid())
1278     Возвращает CreateErrorAndLog(PlayerSessionServices, FString::Printf(TEXT("Dynamic presentations require both MPD@availabilityStartTime and MPD@publishTime to be valid")), ERRCODE_DASH_MPD_BUILDER_MISSING_REQUIRED_ATTRIBUTE)
1281 Иначе
1283   Если (MPDRoot->GetMinimumUpdatePeriod().IsValid())
1285     Возвращает CreateErrorAndLog(PlayerSessionServices, FString::Printf(TEXT("Static presentations must not have MPD@minimumUpdatePeriod")), ERRCODE_DASH_MPD_BUILDER_UNREQUIRED_ATTRIBUTE)
1290 Если (!MPDRoot->GetMinBufferTime().IsValid())
1292   Возвращает CreateErrorAndLog(PlayerSessionServices, FString::Printf(TEXT("MPD@minBufferTime is required")), ERRCODE_DASH_MPD_BUILDER_MISSING_REQUIRED_ATTRIBUTE)
1296 Если (MPDRoot->GetPeriods().Num() == 0)
1298   Возвращает CreateErrorAndLog(PlayerSessionServices, FString::Printf(TEXT("At least one Period is required")), ERRCODE_DASH_MPD_BUILDER_MISSING_REQUIRED_ATTRIBUTE)
1304 Цикл — for(int32 nRemoteElement=0; nRemoteElement<RemoteElementsToResolve.Num(); ++nRemoteElement)
1306   Записывает в Error значение PrepareRemoteElementLoadRequest(PendingRemoteElementLoadRequests, RemoteElementsToResolve[nRemoteElement], 1)
1307   Если (Error.IsSet())
1309     Возвращает Error
1312 Если (PendingRemoteElementLoadRequests.Num())
1314   Возвращает Error.SetTryAgain()
1316 Возвращает BuildAfterInitialRemoteElementDownload()
```

<a id="sym-444939"></a>

## Electra::FManifestDASHInternal::BuildAfterInitialRemoteElementDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 1319 · function

```
FErrorDetail Electra::FManifestDASHInternal::BuildAfterInitialRemoteElementDownload()
```

AST · строки 1319–1577

```
1321 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_FManifestDASHInternal_Build)
1322 Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, FManifestDASHInternal_Build)
1324 Объявляет — FErrorDetail Error;
1326 Объявляет — FTimeValue AST = GetAnchorTime();
1327 Вызывает SegmentFetchDelay.SetToZero()
1331 Если (!DASHUrlHelpers::AreBaseURLsValid(MPDRoot->GetBaseURLs()))
1333   Возвращает CreateErrorAndLog(PlayerSessionServices, FString::Printf(TEXT("Inconsistent relative <BaseURL> elements found on MPD level")), ERRCODE_DASH_MPD_BUILDER_AMBIGUOUS_URLS)
1336 Если (!DASHUrlHelpers::AreURLQueryInfosValid(MPDRoot))
1338   Возвращает CreateErrorAndLog(PlayerSessionServices, FString::Printf(TEXT("Multiple Annex I.2 URL query elements found on MPD level")), ERRCODE_DASH_MPD_BUILDER_AMBIGUOUS_URLS)
1341 Объявляет — bool bWarnedPresentationDuration = false;
1343 Объявляет — FTimeValue CombinedPeriodDuration(FTimeValue::GetZero());
1344 Объявляет — const TArray<TSharedPtrTS<FDashMPD_PeriodType>>& MPDperiods = MPDRoot->GetPeriods();
1345 Цикл — for(int32 nPeriod=0,nPeriodMax=MPDperiods.Num(); nPeriod<nPeriodMax; ++nPeriod)
1347   Объявляет — TSharedPtrTS<FPeriod> p = MakeSharedTS<FPeriod>();
1350   Записывает в p->Period значение MPDperiods[nPeriod]
1352   Записывает в p->ID значение MPDperiods[nPeriod]->GetID()
1355   Если (p->ID.IsEmpty())
1357     Записывает в p->ID значение FString::Printf(TEXT("$period.%d$"), nPeriod)
1361   Если (!DASHUrlHelpers::AreBaseURLsValid(MPDperiods[nPeriod]->GetBaseURLs()))
1363     Возвращает CreateErrorAndLog(PlayerSessionServices, FString::Printf(TEXT("Inconsistent relative <BaseURL> elements found in period \"%s\""), *p->ID), ERRCODE_DASH_MPD_BUILDER_AMBIGUOUS_URLS)
1366   Если (!DASHUrlHelpers::AreURLQueryInfosValid(MPDperiods[nPeriod]))
1368     Возвращает CreateErrorAndLog(PlayerSessionServices, FString::Printf(TEXT("Multiple Annex I.2 URL query elements found in period \"%s\""), *p->ID), ERRCODE_DASH_MPD_BUILDER_AMBIGUOUS_URLS)
1371   Записывает в p->Start значение MPDperiods[nPeriod]->GetStart()
1372   Записывает в p->Duration значение MPDperiods[nPeriod]->GetDuration()
1375   Если (!p->Start.IsValid())
1377     Если (nPeriod == 0 && PresentationType == EPresentationType::Static)
1379       Вызывает p->Start.SetToZero()
1381     Иначе
1381       Если (nPeriod && MPDperiods[nPeriod-1]->GetDuration().IsValid())
1383         Записывает в p->Start значение Periods.Last()->Start + MPDperiods[nPeriod-1]->GetDuration()
1385       Иначе
1385         Если (PresentationType == EPresentationType::Dynamic)
1387           Если (nPeriod == 0)
1389             Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("The first period \"%s\" of this dynamic presentation has no start. Is this intended?"), *p->ID))
1391           Записывает в p->bIsEarlyPeriod значение true
1393         Иначе
1395           Возвращает CreateErrorAndLog(PlayerSessionServices, FString::Printf(TEXT("Period@start cannot be derived for period \"%s\""), *p->ID), ERRCODE_DASH_MPD_BUILDER_BAD_PERIOD_START)
1399   Если (!p->bIsEarlyPeriod)
1402     Если (Periods.Num() && Periods.Last()->bIsEarlyPeriod)
1404       Возвращает CreateErrorAndLog(PlayerSessionServices, FString::Printf(TEXT("Early available period \"%s\" must not be followed by a regular period (\"%s\")"), *Periods.Last()->ID, *p->ID), ERRCODE_DASH_MPD_BUILDER_EARLY_PERIODS_MUST_BE_LAST)
1408     Если (Periods.Num())
1410       Записывает в Periods.Last()->bHasFollowingPeriod значение true
1415     Если (Periods.Num() && !Periods.Last()->End.IsValid())
1417       Записывает в Periods.Last()->End значение p->Start
1420     Если (MPDperiods[nPeriod]->GetDuration().IsValid())
1422       Записывает в p->End значение p->Start + MPDperiods[nPeriod]->GetDuration()
1424     Иначе
1424       Если (nPeriod < nPeriodMax-1)
1426         Если (MPDperiods[nPeriod + 1]->GetStart().IsValid())
1428           Записывает в p->End значение MPDperiods[nPeriod + 1]->GetStart()
1429           Если (!p->Duration.IsValid())
1431             Записывает в p->Duration значение p->End - p->Start
1435       Иначе
1435         Если (nPeriod == nPeriodMax-1)
1437           Если (MPDRoot->GetMediaPresentationDuration().IsValid())
1439             Объявляет — FTimeValue firstPeriodStart = Periods.Num() ? Periods[0]->Start : p->Start;
1440             Записывает в p->End значение firstPeriodStart + MPDRoot->GetMediaPresentationDuration()
1441             Если (!p->Duration.IsValid())
1443               Записывает в p->Duration значение p->End - p->Start
1446           Иначе
1446             Если (PresentationType == EPresentationType::Static)
1448               Возвращает CreateErrorAndLog(PlayerSessionServices, FString::Printf(TEXT("Static presentations with the last Period@duration missing need to have MPD@mediaPresentationDuration set!")), ERRCODE_DASH_MPD_BUILDER_MEDIAPRESENTATIONDURATION_NEEDED)
1450             Иначе
1450               Если (PresentationType == EPresentationType::Dynamic && !MPDRoot->GetMinimumUpdatePeriod().IsValid())
1452                 Возвращает CreateErrorAndLog(PlayerSessionServices, FString::Printf(TEXT("Dynamic presentations with the last Period@duration missing and no MPD@minimumUpdateTime need to have MPD@mediaPresentationDuration set!")), ERRCODE_DASH_MPD_BUILDER_MEDIAPRESENTATIONDURATION_NEEDED)
1457     Если (Periods.Num())
1460       Если (p->Start.IsValid() && Periods.Last()->Start.IsValid() && p->Start < Periods.Last()->Start)
1462         Возвращает CreateErrorAndLog(PlayerSessionServices, FString::Printf(TEXT("Period@start times must be increasing for periods \"%s\" and \"%s\""), *p->ID, *Periods.Last()->ID), ERRCODE_DASH_MPD_BUILDER_MEDIAPRESENTATIONDURATION_NEEDED)
1465       Объявляет — FTimeValue diff = p->Start - Periods.Last()->End;
1467       Если (diff.IsValid() && diff < FTimeValue::GetZero())
1470         Записывает в Periods.Last()->End значение p->Start
1473       Иначе
1473         Если (diff.IsValid() && diff > FTimeValue::GetZero())
1477           Если (diff.GetAsSeconds() > 0.5)
1480             Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("There is a gap of %.f seconds between periods \"%s\" and \"%s\"!"), diff.GetAsSeconds(), *Periods.Last()->ID, *p->ID))
1487   Записывает в p->StartAST значение p->Start + AST
1488   Записывает в p->EndAST значение p->End + AST
1490   Если (p->Start.IsValid() && p->End.IsValid())
1492     Объявляет — FTimeValue periodDur = p->End - p->Start;
1493     Если (periodDur >= FTimeValue::GetZero())
1495       Если (p->Duration.IsValid() && periodDur > p->Duration)
1497         Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Period \"%s\" has %.f seconds shorter duration than next period start indicates!"), *p->ID, (periodDur - p->Duration).GetAsSeconds()))
1499       Обновляет CombinedPeriodDuration операцией += с periodDur
1501       Если (MPDRoot->GetMediaPresentationDuration().IsValid())
1503         Объявляет — FTimeValue diff = MPDRoot->GetMediaPresentationDuration() - CombinedPeriodDuration;
1504         Если (diff < FTimeValue::GetZero() && diff.GetAsSeconds() < -0.5 && !bWarnedPresentationDuration)
1506           Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("MPD@mediaPresentationDuration cuts into Period \"%s\" by %.f seconds!"), *p->ID, -diff.GetAsSeconds()))
1507           Записывает в bWarnedPresentationDuration значение true
1509         Иначе
1509           Если (nPeriod == nPeriodMax-1 && diff > FTimeValue::GetZero() && diff.GetAsSeconds() > 0.5 && !bWarnedPresentationDuration)
1511             Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("MPD@mediaPresentationDuration extends past the last period's end by %.f seconds. There is no content to play for that time!"), diff.GetAsSeconds()))
1512             Записывает в bWarnedPresentationDuration значение true
1516     Иначе
1518       Возвращает CreateErrorAndLog(PlayerSessionServices, FString::Printf(TEXT("Duration of Period \"%s\" is calculated as negative!"), *p->ID), ERRCODE_DASH_MPD_BUILDER_BAD_PERIOD_DURATION)
1523   Вызывает Periods.Emplace(MoveTemp(p))
1528 Объявляет — TArray<TSharedPtrTS<FDashMPD_ServiceDescriptionType>> ServiceDescs = MPDRoot->GetServiceDescriptions().FilterByPredicate([](const TSharedPtrTS<FDashMPD_ServiceDescriptionType>& InDesc) { // No <Scope> means this <ServiceDescription> applies to all clients, not specific ones. // If we need to look for specific scopes we can do this here. return InDesc->GetScopes().Num() == 0; });
1535 Объявляет — TArray<TSharedPtrTS<FDashMPD_ServiceDescriptionType>> LowLatencyDescs = ServiceDescs.FilterByPredicate([](const TSharedPtrTS<FDashMPD_ServiceDescriptionType>& InDesc) { return InDesc->GetLatencies().Num() != 0; });
1539 Если (LowLatencyDescs.Num())
1542   Если (LowLatencyDescs.Num() > 1)
1544     Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("MPD has more than one applicable low-latency <ServiceDescription> element. Using the first one.")))
1546   Объявляет — TSharedPtrTS<FDashMPD_ServiceDescriptionType> llDesc = LowLatencyDescs[0];
1547   Если (llDesc->GetLatencies().Num() > 1)
1549     Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Selected MPD <ServiceDescription> element has more than one <Latency> element. Using the first one.")))
1551   Если (llDesc->GetPlaybackRates().Num() > 1)
1553     Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Selected MPD <ServiceDescription> element has more than one <PlaybackRate> element. Using the first one.")))
1556   Объявляет — TSharedPtrTS<FDashMPD_LatencyType> llType = llDesc->GetLatencies()[0];
1557   Объявляет — TSharedPtrTS<FDashMPD_PlaybackRateType> llRate = llDesc->GetPlaybackRates().Num() ? llDesc->GetPlaybackRates()[0] : nullptr;
1559   Записывает в LowLatencyDescriptor значение MakeSharedTS<FLowLatencyDescriptor>()
1560   Записывает в LowLatencyDescriptor->Latency.ReferenceID значение llType->GetReferenceID().IsSet() ? (int64)llType->GetReferenceID().Value() : -1
1561   Записывает в LowLatencyDescriptor->Latency.Target значение llType->GetTarget().IsSet() ? FTimeValue((int64) llType->GetTarget().Value(), (uint32)1000) : FTimeValue()
1562   Записывает в LowLatencyDescriptor->Latency.Min значение llType->GetMin().IsSet() ? FTimeValue((int64) llType->GetMin().Value(), (uint32)1000) : FTimeValue()
1563   Записывает в LowLatencyDescriptor->Latency.Max значение llType->GetMax().IsSet() ? FTimeValue((int64) llType->GetMax().Value(), (uint32)1000) : FTimeValue()
1564   Записывает в LowLatencyDescriptor->PlayRate.Min значение llRate.IsValid() ? llRate->GetMin() : FTimeValue()
1565   Записывает в LowLatencyDescriptor->PlayRate.Max значение llRate.IsValid() ? llRate->GetMax() : FTimeValue()
1571 Цикл — for(int32 i=0; i<Periods.Num(); ++i)
1573   Вызывает SendEventsFromAllPeriodEventStreams(Periods[i])
1576 Возвращает Error
```

<a id="sym-444940"></a>

## Electra::FManifestDASHInternal::BuildAfterInitialRemoteElementDownload::__anon4e0692f80802

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 1529 · function

```
Electra::FManifestDASHInternal::BuildAfterInitialRemoteElementDownload::__anon4e0692f80802(const TSharedPtrTS<FDashMPD_ServiceDescriptionType>& InDesc)
```

Лямбда AST · строки 1529–1533

```
1528 Захват лямбды — []
1532 Возвращает InDesc->GetScopes().Num() == 0
```

<a id="sym-444941"></a>

## Electra::FManifestDASHInternal::BuildAfterInitialRemoteElementDownload::__anon4e0692f80902

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 1536 · function

```
Electra::FManifestDASHInternal::BuildAfterInitialRemoteElementDownload::__anon4e0692f80902(const TSharedPtrTS<FDashMPD_ServiceDescriptionType>& InDesc)
```

Лямбда AST · строки 1536–1538

```
1535 Захват лямбды — []
1537 Возвращает InDesc->GetLatencies().Num() != 0
```

<a id="sym-444942"></a>

## Electra::FManifestDASHInternal::PreparePeriodAdaptationSets

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 1580 · function

```
void Electra::FManifestDASHInternal::PreparePeriodAdaptationSets(TSharedPtrTS<FPeriod> Period,bool bRequestXlink)
```

AST · строки 1580–2372

```
1582 Вызывает check(Period.IsValid())
1583 Объявляет — TSharedPtrTS<FDashMPD_PeriodType> MPDPeriod = Period->Period.Pin();
1584 Если (MPDPeriod.IsValid())
1587   Если (Period->GetHasBeenPrepared() && !bRequestXlink)
1589     Завершает вызов без значения
1592   Вызывает check(MPDRoot.IsValid())
1593   Объявляет — const TArray<TSharedPtrTS<FDashMPD_DescriptorType>>& UTCTimings = MPDRoot->GetUTCTimings();
1595   Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_FManifestDASHInternal_Build)
1596   Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, FManifestDASHInternal_Build)
1598   Объявляет — IPlayerStreamFilter* StreamFilter = PlayerSessionServices->GetStreamFilter();
1600   Объявляет — auto CheckEssentialProperties = [](const TArray<TSharedPtrTS<FDashMPD_DescriptorType>>& InEssentialProperties) -> bool { for(int32 nEssProp=0; nEssProp<InEssentialProperties.Num(); ++nEssProp) { // Check against a fixed list of properties we support internally. for(int32 nSupportedEssProp=0; nSupportedEssProp<UE_ARRAY_COUNT(SupportedEssentialProperties); ++nSupportedEssProp) { if (!InEssentialProperties[nEssProp]->GetSchemeIdUri().Equals(SupportedEssentialProperties[nSupportedEssProp])) { return false; } } } return true; };
1616   Вызывает Period->AdaptationSets.Empty()
1617   Объявляет — const TArray<TSharedPtrTS<FDashMPD_AdaptationSetType>>& MPDAdaptationSets = MPDPeriod->GetAdaptationSets();
1618   Объявляет — int32 nAdapt=0, nAdaptMax=MPDAdaptationSets.Num();
1619   Цикл — for(; nAdapt<nAdaptMax; ++nAdapt)
1621     Объявляет — const TSharedPtrTS<FDashMPD_AdaptationSetType>& MPDAdaptationSet = MPDAdaptationSets[nAdapt];
1624     Если (!DASHUrlHelpers::AreBaseURLsValid(MPDAdaptationSet->GetBaseURLs()))
1626       Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Inconsistent relative <BaseURL> elements found in AdaptationSet, ignoring this AdaptationSet.")))
1627       Переходит к следующей итерации — continue;
1630     Если (!DASHUrlHelpers::AreURLQueryInfosValid(MPDAdaptationSet))
1632       Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Multiple Annex I.2 URL query elements found in AdaptationSet, ignoring this AdaptationSet.")))
1633       Переходит к следующей итерации — continue;
1636     Если (!CheckEssentialProperties(MPDAdaptationSet->GetEssentialProperties()))
1638       Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Unsupported <EssentialProperty> found in AdaptationSet, ignoring this AdaptationSet.")))
1639       Переходит к следующей итерации — continue;
1642     Объявляет — TSharedPtrTS<FAdaptationSet> AdaptationSet = MakeSharedTS<FAdaptationSet>();
1649     Записывает в AdaptationSet->UniqueSequentialSetIndex значение nAdapt
1650     Записывает в AdaptationSet->AdaptationSet значение MPDAdaptationSet
1651     Записывает в AdaptationSet->PAR значение MPDAdaptationSet->GetPAR()
1652     Вызывает BCP47::ParseRFC5646Tag(AdaptationSet->LanguageTag, MPDAdaptationSet->GetLanguage())
1653     Записывает в AdaptationSet->SelectionPriority значение (int32) MPDAdaptationSet->GetSelectionPriority()
1655     Перебор — for(auto& itLabel : MPDAdaptationSet->GetLabels())
1657       Объявляет — FLabelElement& Label = AdaptationSet->Labels.Emplace_GetRef();
1658       Записывает в Label.ID значение itLabel->GetID()
1659       Записывает в Label.Language значение ISO639::RFC5646To639_1(itLabel->GetLanguage())
1660       Записывает в Label.LabelText значение itLabel->GetData()
1664     Если (MPDAdaptationSet->GetContentComponents().Num())
1666       Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("ContentComponent in AdaptationSet is not supported, ignoring this AdaptationSet.")))
1667       Переходит к следующей итерации — continue;
1670     Иначе
1670       Если (MPDAdaptationSet->GetFramePackings().Num())
1672         Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("FramePacking in AdaptationSet is not supported, ignoring this AdaptationSet.")))
1673         Переходит к следующей итерации — continue;
1676       Иначе
1676         Если (MPDAdaptationSet->GetScanType().Equals(ScanTypeInterlace))
1678           Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Interlace video in AdaptationSet is not supported, ignoring this AdaptationSet.")))
1679           Переходит к следующей итерации — continue;
1682         Иначе
1682           Если (MPDAdaptationSet->GetRatings().Num())
1684             Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Rating in AdaptationSet is not supported, ignoring this AdaptationSet.")))
1685             Переходит к следующей итерации — continue;
1688           Иначе
1688             Если (MPDAdaptationSet->GetViewpoints().Num())
1690               Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Viewpoint in AdaptationSet is not supported, ignoring this AdaptationSet.")))
1691               Переходит к следующей итерации — continue;
1695     Объявляет — bool bBadRole = false;
1696     Цикл — for(int32 nRoles=0; nRoles<MPDAdaptationSet->GetRoles().Num(); ++nRoles)
1698       Если (MPDAdaptationSet->GetRoles()[nRoles]->GetSchemeIdUri().Equals(TEXT("urn:mpeg:dash:stereoid:2011")))
1700         Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Unsupported AdaptationSet Role found (\"%s\"), ignoring this AdaptationSet."), *MPDAdaptationSet->GetRoles()[nRoles]->GetSchemeIdUri()))
1701         Записывает в bBadRole значение true
1703       Иначе
1703         Если (MPDAdaptationSet->GetRoles()[nRoles]->GetSchemeIdUri().Equals(DASHRole))
1706           Объявляет — FString Role = MPDAdaptationSet->GetRoles()[nRoles]->GetValue();
1707           Если (Role.Equals(TEXT("main")) || Role.Equals(TEXT("alternate")) || Role.Equals(TEXT("supplementary")) || Role.Equals(TEXT("commentary")) || Role.Equals(TEXT("dub")) || Role.Equals(TEXT("emergency")) || Role.Equals(TEXT("caption")) || Role.Equals(TEXT("subtitle")) || Role.Equals(TEXT("sign")) || Role.Equals(TEXT("description")))
1710             Вызывает AdaptationSet->Roles.Emplace(Role)
1712           Иначе
1714             Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Unsupported Role type \"%s\" found."), *Role))
1718     Если (bBadRole)
1720       Переходит к следующей итерации — continue;
1723     Если (AdaptationSet->Roles.Num() == 0)
1725       Вызывает AdaptationSet->Roles.Emplace(FString(TEXT("main")))
1729     Цикл — for(int32 nAcc=0; nAcc<MPDAdaptationSet->GetAccessibilities().Num(); ++nAcc)
1731       Если (MPDAdaptationSet->GetAccessibilities()[nAcc]->GetSchemeIdUri().Equals(DASHRole))
1733         Объявляет — FString Accessibility = MPDAdaptationSet->GetAccessibilities()[nAcc]->GetValue();
1734         Если (Accessibility.Equals(TEXT("sign")) || Accessibility.Equals(TEXT("caption")) || Accessibility.Equals(TEXT("description")) || Accessibility.Equals(TEXT("enhanced-audio-intelligibility")))
1736           Вызывает AdaptationSet->Accessibilities.Emplace(Accessibility)
1738         Иначе
1740           Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Unsupported Accessibility type \"%s\" found."), *Accessibility))
1743       Иначе
1743         Если (MPDAdaptationSet->GetAccessibilities()[nAcc]->GetSchemeIdUri().Equals(TEXT("urn:scte:dash:cc:cea-608:2015")))
1746           Вызывает AdaptationSet->Accessibilities.Emplace(FString(TEXT("608:"))+MPDAdaptationSet->GetAccessibilities()[nAcc]->GetValue())
1748         Иначе
1748           Если (MPDAdaptationSet->GetAccessibilities()[nAcc]->GetSchemeIdUri().Equals(TEXT("urn:scte:dash:cc:cea-708:2015")))
1751             Вызывает AdaptationSet->Accessibilities.Emplace(FString(TEXT("708:"))+MPDAdaptationSet->GetAccessibilities()[nAcc]->GetValue())
1757     Объявляет — const TArray<TSharedPtrTS<FDashMPD_RepresentationType>>& MPDRepresentations = MPDAdaptationSet->GetRepresentations();
1758     Операция — struct FQualityEntry { int32 Bitrate = 0; int32 ListedIndex = 0; TSharedPtrTS<FRepresentation> Rep; }
1764     Объявляет — TArray<FQualityEntry> RepresentationQualityIndexList;
1765     Цикл — for(int32 nRepr=0, nReprMax=MPDRepresentations.Num(); nRepr<nReprMax; ++nRepr)
1767       Объявляет — const TSharedPtrTS<FDashMPD_RepresentationType>& MPDRepresentation = MPDRepresentations[nRepr];
1770       Если (!DASHUrlHelpers::AreBaseURLsValid(MPDRepresentation->GetBaseURLs()))
1772         Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Inconsistent relative <BaseURL> elements found in Representation, ignoring this Representation.")))
1773         Переходит к следующей итерации — continue;
1776       Если (!DASHUrlHelpers::AreURLQueryInfosValid(MPDRepresentation))
1778         Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Multiple Annex I.2 URL query elements found in Representation, ignoring this Representation.")))
1779         Переходит к следующей итерации — continue;
1782       Если (!CheckEssentialProperties(MPDRepresentation->GetEssentialProperties()))
1784         Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Unsupported <EssentialProperty> found in Representation, ignoring this Representation.")))
1785         Переходит к следующей итерации — continue;
1789       Если (MPDRepresentation->GetSubRepresentations().Num())
1791         Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("SubRepresentations are not supported, ignoring this Representation.")))
1792         Переходит к следующей итерации — continue;
1794       Иначе
1794         Если (MPDRepresentation->GetDependencyIDs().Num())
1796           Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Representation dependencies are not supported, ignoring this Representation.")))
1797           Переходит к следующей итерации — continue;
1799         Иначе
1799           Если (MPDRepresentation->GetMediaStreamStructureIDs().Num())
1801             Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Media stream structures are not supported, ignoring this Representation.")))
1802             Переходит к следующей итерации — continue;
1805           Иначе
1805             Если (MPDRepresentation->GetFramePackings().Num())
1807               Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("FramePacking in Representation is not supported, ignoring this Representation.")))
1808               Переходит к следующей итерации — continue;
1811             Иначе
1811               Если (MPDRepresentation->GetScanType().Equals(ScanTypeInterlace))
1813                 Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Interlace video in Representation is not supported, ignoring this Representation.")))
1814                 Переходит к следующей итерации — continue;
1818       Если (MPDRepresentation->GetContentProtections().Num())
1820         Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("ContentProtection in Representation is not supported. Must be on enclosing AdaptationSet! Ignoring this Representation.")))
1821         Переходит к следующей итерации — continue;
1826       Объявляет — TArray<FString> MPDCodecs = MPDRepresentation->GetCodecs();
1827       Если (MPDCodecs.Num() == 0)
1831         Записывает в MPDCodecs значение MPDAdaptationSet->GetCodecs()
1834       Если (MPDCodecs.Num() > 1)
1836         Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("More than one codec found for Representation, using only first codec.")))
1840       Объявляет — TSharedPtrTS<FRepresentation> Representation = MakeSharedTS<FRepresentation>();
1841       Записывает в Representation->Representation значение MPDRepresentation
1846       Объявляет — FString MimeType = MPDRepresentation->GetMimeType();
1847       Если (MimeType.IsEmpty())
1849         Записывает в MimeType значение MPDAdaptationSet->GetMimeType()
1852       Если (MimeType.IsEmpty())
1854         Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Could not mandatory Representation@mimeType or the enclosing AdaptationSet. Ignoring this Representation.")))
1855         Переходит к следующей итерации — continue;
1858       Если (MimeType.Equals(SubtitleMimeType_Streamed))
1862       Иначе
1862         Если (MimeType.Equals(SubtitleMimeType_SideloadedTTML))
1864           Если (MPDCodecs.Num() == 0)
1866             Вызывает MPDCodecs.Emplace(TEXT("stpp"))
1868           Записывает в Representation->bIsSideloadedSubtitle значение true
1869           Записывает в Representation->StreamContainerType значение FRepresentation::EStreamContainerType::ISO14496_12
1871         Иначе
1871           Если (MimeType.Equals(SubtitleMimeType_SideloadedVTT))
1873             Если (MPDCodecs.Num() == 0)
1875               Вызывает MPDCodecs.Emplace(TEXT("wvtt"))
1877             Записывает в Representation->bIsSideloadedSubtitle значение true
1878             Записывает в Representation->StreamContainerType значение FRepresentation::EStreamContainerType::ISO14496_12
1882       Если (MimeType.Equals(ThumbnailMimeType_Jpeg) || MimeType.Equals(ThumbnailMimeType_Png))
1884         Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Verbose, FString::Printf(TEXT("Thumbnail representations are not supported, ignoring this Representation.")))
1885         Переходит к следующей итерации — continue;
1888       Если (MPDCodecs.Num() == 0)
1890         Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Neither @codecs found on Representation or AdaptationSet level, ignoring this Representation.")))
1891         Переходит к следующей итерации — continue;
1893       Если (!Representation->CodecInfo.ParseFromRFC6381(MPDCodecs[0]))
1895         Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Could not parse Representation@codecs \"%s\", possibly unsupported codec. Ignoring this Representation."), *MPDCodecs[0]))
1896         Переходит к следующей итерации — continue;
1899       Записывает в Representation->ID значение MPDRepresentation->GetID()
1900       Записывает в Representation->Bitrate значение MPDRepresentation->GetBandwidth()
1901       Записывает в Representation->StreamMimeType значение MimeType
1902       Если (MimeType.Contains(TEXT("mp4"), ESearchCase::IgnoreCase))
1904         Записывает в Representation->StreamContainerType значение FRepresentation::EStreamContainerType::ISO14496_12
1906       Иначе
1906         Если (MimeType.Contains(TEXT("webm"), ESearchCase::IgnoreCase) || MimeType.Contains(TEXT("matroska"), ESearchCase::IgnoreCase))
1908           Записывает в Representation->StreamContainerType значение FRepresentation::EStreamContainerType::Matroska
1911       Вызывает Representation->CodecInfo.SetBitrate(Representation->Bitrate)
1914       Вызывает Representation->CodecInfo.SetStreamLanguageTag(AdaptationSet->LanguageTag)
1917       Если (Representation->CodecInfo.IsVideoCodec())
1920         Если (MPDRepresentation->GetWidth().IsSet() && MPDRepresentation->GetHeight().IsSet())
1922           Вызывает Representation->CodecInfo.SetResolution(FStreamCodecInformation::FResolution(MPDRepresentation->GetWidth().Value(), MPDRepresentation->GetHeight().Value()))
1925         Иначе
1925           Если (MPDAdaptationSet->GetWidth().IsSet() && MPDAdaptationSet->GetHeight().IsSet())
1927             Вызывает Representation->CodecInfo.SetResolution(FStreamCodecInformation::FResolution(MPDAdaptationSet->GetWidth().Value(), MPDAdaptationSet->GetHeight().Value()))
1931         Если (MPDRepresentation->GetFrameRate().IsValid())
1933           Вызывает Representation->CodecInfo.SetFrameRate(MPDRepresentation->GetFrameRate())
1935         Иначе
1935           Если (MPDAdaptationSet->GetFrameRate().IsValid())
1937             Вызывает Representation->CodecInfo.SetFrameRate(MPDAdaptationSet->GetFrameRate())
1941         Если (MPDRepresentation->GetSAR().IsValid())
1943           Вызывает Representation->CodecInfo.SetAspectRatio(FStreamCodecInformation::FAspectRatio(MPDRepresentation->GetSAR().GetNumerator(), MPDRepresentation->GetSAR().GetDenominator()))
1945         Иначе
1945           Если (MPDAdaptationSet->GetSAR().IsValid())
1947             Вызывает Representation->CodecInfo.SetAspectRatio(FStreamCodecInformation::FAspectRatio(MPDAdaptationSet->GetSAR().GetNumerator(), MPDAdaptationSet->GetSAR().GetDenominator()))
1951         Если (StreamFilter && !StreamFilter->CanDecodeStream(Representation->CodecInfo))
1953           Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Verbose, FString::Printf(TEXT("Video representation \"%s\" in Period \"%s\" rejected by application."), *MPDRepresentation->GetID(), *Period->GetID()))
1954           Переходит к следующей итерации — continue;
1958         Если (MPDRepresentation->GetBandwidth() > AdaptationSet->MaxBandwidth)
1960           Записывает в AdaptationSet->MaxBandwidth значение (int32) MPDRepresentation->GetBandwidth()
1961           Записывает в AdaptationSet->Codec значение Representation->CodecInfo
1964       Иначе
1964         Если (Representation->CodecInfo.IsAudioCodec())
1967           Если (MPDRepresentation->GetAudioSamplingRate().Num())
1969             Вызывает Representation->CodecInfo.SetSamplingRate((int32) MPDRepresentation->GetAudioSamplingRate()[0])
1971           Иначе
1971             Если (MPDAdaptationSet->GetAudioSamplingRate().Num())
1973               Вызывает Representation->CodecInfo.SetSamplingRate((int32) MPDAdaptationSet->GetAudioSamplingRate()[0])
1977           Объявляет — TArray<TSharedPtrTS<FDashMPD_DescriptorType>> AudioChannelConfigurations(MPDRepresentation->GetAudioChannelConfigurations());
1978           Вызывает AudioChannelConfigurations.Append(MPDAdaptationSet->GetAudioChannelConfigurations())
1980           Вызывает AudioChannelConfigurations.Append(MPDRepresentation->GetSupplementalProperties())
1981           Вызывает AudioChannelConfigurations.Append(MPDRepresentation->GetEssentialProperties())
1982           Вызывает AudioChannelConfigurations.Append(MPDAdaptationSet->GetSupplementalProperties())
1983           Вызывает AudioChannelConfigurations.Append(MPDAdaptationSet->GetEssentialProperties())
1984           Цикл — for(int32 nACC=0, nACCMax=AudioChannelConfigurations.Num(); nACC<nACCMax; ++nACC)
1986             Если (AudioChannelConfigurations[nACC]->GetSchemeIdUri().Equals(AudioChannelConfigurationLegacy) || // "urn:mpeg:dash:23003:3:audio_channel_configuration:2011" AudioChannelConfigurations[nACC]->GetSchemeIdUri().Equals(AudioChannelConfiguration))
1990               Объявляет — uint32 v = 0;
1991               Вызывает LexFromString(v, *AudioChannelConfigurations[nACC]->GetValue())
1992               Вызывает Representation->CodecInfo.SetChannelConfiguration(v)
1993               Вызывает Representation->CodecInfo.SetNumberOfChannels(ElectraDecodersUtil::MPEG::AACUtils::GetNumberOfChannelsFromChannelConfiguration(v))
1994               Выходит из ближайшего цикла или switch — break;
1996             Иначе
1996               Если (AudioChannelConfigurations[nACC]->GetSchemeIdUri().Equals(AudioChannelConfigurationDolby))
1999                 Переходит к следующей итерации — continue;
2001               Иначе
2019           Если (StreamFilter && !StreamFilter->CanDecodeStream(Representation->CodecInfo))
2021             Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Verbose, FString::Printf(TEXT("Audio representation \"%s\" in Period \"%s\" rejected by application."), *MPDRepresentation->GetID(), *Period->GetID()))
2022             Переходит к следующей итерации — continue;
2026           Если (MPDRepresentation->GetBandwidth() > AdaptationSet->MaxBandwidth)
2028             Записывает в AdaptationSet->MaxBandwidth значение (int32) MPDRepresentation->GetBandwidth()
2029             Записывает в AdaptationSet->Codec значение Representation->CodecInfo
2032         Иначе
2032           Если (Representation->CodecInfo.IsSubtitleCodec())
2035             Если (MimeType.Equals(TEXT("video/mp4")))
2037               Записывает в MimeType значение SubtitleMimeType_Streamed
2040             Вызывает Representation->CodecInfo.SetMimeType(MimeType)
2044             Объявляет — FString CodecMimeType, CodecName;
2045             Если (Representation->IsSideloadedSubtitle())
2047               Записывает в CodecMimeType значение Representation->GetCodecInformation().GetMimeType()
2049             Иначе
2051               Записывает в CodecName значение Representation->GetCodecInformation().GetCodecSpecifierRFC6381()
2053             Если (StreamFilter && !StreamFilter->CanDecodeSubtitle(CodecMimeType, CodecName))
2055               Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Verbose, FString::Printf(TEXT("Subtitle representation \"%s\" in Period \"%s\" cannot be decoded, ignoring."), *MPDRepresentation->GetID(), *Period->GetID()))
2056               Переходит к следующей итерации — continue;
2059             Если (Representation->bIsSideloadedSubtitle || MPDRepresentation->GetBandwidth() > AdaptationSet->MaxBandwidth)
2061               Записывает в AdaptationSet->MaxBandwidth значение (int32) MPDRepresentation->GetBandwidth()
2062               Записывает в AdaptationSet->Codec значение Representation->CodecInfo
2065           Иначе
2067             Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Verbose, FString::Printf(TEXT("Unknown type of representation \"%s\" in Period \"%s\", ignoring."), *MPDRepresentation->GetID(), *Period->GetID()))
2068             Переходит к следующей итерации — continue;
2077       Объявляет — TArray<TSharedPtrTS<FDashMPD_SegmentTemplateType>> SegmentTemplate({MPDRepresentation->GetSegmentTemplate(), MPDAdaptationSet->GetSegmentTemplate(), MPDPeriod->GetSegmentTemplate()});
2078       Вызывает SegmentTemplate.Remove(nullptr)
2079       Если (SegmentTemplate.Num())
2081         Объявляет — TMediaOptionalValue<bool> bTimeComplete;
2082         Объявляет — TArray<TSharedPtrTS<const FDashMPD_BaseURLType>> BaseURLElements;
2083         Вызывает DASHUrlHelpers::GetAllHierarchyBaseURLs(PlayerSessionServices, BaseURLElements, MPDRepresentation)
2084         Перебор — for(auto &segTemp : SegmentTemplate)
2086           Если (!bTimeComplete.IsSet())
2088             Записывает в bTimeComplete значение segTemp->GetAvailabilityTimeComplete()
2090           Иначе
2090             Если (segTemp->GetAvailabilityTimeComplete().IsSet() && segTemp->GetAvailabilityTimeComplete().Value() != bTimeComplete.Value())
2093               Если (!Representation->bWarnedAboutInconsistentAvailabilityTimeComplete)
2095                 Записывает в Representation->bWarnedAboutInconsistentAvailabilityTimeComplete значение true
2096                 Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Inconsistent @availabilityTimeComplete value across <SegmentTemplate> hierarchy for representation \"%s\" in Period \"%s\", ignoring."), *MPDRepresentation->GetID(), *Period->GetID()))
2098               Вызывает bTimeComplete.Reset()
2099               Выходит из ближайшего цикла или switch — break;
2102         Перебор — for(auto &baseUrl : BaseURLElements)
2104           Если (!bTimeComplete.IsSet())
2106             Записывает в bTimeComplete значение baseUrl->GetAvailabilityTimeComplete()
2108           Иначе
2108             Если (baseUrl->GetAvailabilityTimeComplete().IsSet() && baseUrl->GetAvailabilityTimeComplete().Value() != bTimeComplete.Value())
2111               Если (!Representation->bWarnedAboutInconsistentAvailabilityTimeComplete)
2113                 Записывает в Representation->bWarnedAboutInconsistentAvailabilityTimeComplete значение true
2114                 Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Inconsistent @availabilityTimeComplete value across <SegmentTemplate> / <BaseURL> hierarchy for representation \"%s\" in Period \"%s\", ignoring."), *MPDRepresentation->GetID(), *Period->GetID()))
2116               Вызывает bTimeComplete.Reset()
2117               Выходит из ближайшего цикла или switch — break;
2121         Если (bTimeComplete.IsSet() && bTimeComplete.Value() == false)
2123           Вызывает Representation->bAvailableAsLowLatency.Set(true)
2129       Объявляет — TArray<TSharedPtrTS<FDashMPD_ProducerReferenceTimeType>> ProducerReferenceTimes = MPDRepresentation->GetProducerReferenceTimes();
2130       Если (ProducerReferenceTimes.Num() == 0)
2132         Записывает в ProducerReferenceTimes значение MPDAdaptationSet->GetProducerReferenceTimes()
2134       Перебор — for(auto &ProdRef : ProducerReferenceTimes)
2136         Если (ProdRef->GetType().Equals(TEXT("encoder")) || ProdRef->GetType().Equals(TEXT("captured")))
2138           Объявляет — FProducerReferenceTimeInfo prti;
2139           Записывает в prti.ID значение ProdRef->GetID()
2140           Записывает в prti.bInband значение ProdRef->GetInband()
2141           Записывает в prti.Type значение ProdRef->GetType().Equals(TEXT("encoder")) ? FProducerReferenceTimeInfo::EType::Encoder : FProducerReferenceTimeInfo::EType::Captured
2142           Записывает в prti.PresentationTime значение ProdRef->GetPresentationTime()
2145           Объявляет — FTimeValue WallclockTime;
2146           Если (ProdRef->GetUTCTiming().IsValid())
2148             Объявляет — bool bFound = false;
2149             Перебор — for(auto &MPDUTCTiming : UTCTimings)
2153               Если (MPDUTCTiming->GetSchemeIdUri().Equals(ProdRef->GetUTCTiming()->GetSchemeIdUri()))
2155                 Записывает в bFound значение true
2156                 Если ((ProdRef->GetUTCTiming()->GetSchemeIdUri().Equals(DASH::Schemes::TimingSources::Scheme_urn_mpeg_dash_utc_httpiso2014)) || (ProdRef->GetUTCTiming()->GetSchemeIdUri().Equals(DASH::Schemes::TimingSources::Scheme_urn_mpeg_dash_utc_direct2014)))
2159                   Вызывает ISO8601::ParseDateTime(WallclockTime, ProdRef->GetWallclockTime())
2161                 Иначе
2161                   Если (ProdRef->GetUTCTiming()->GetSchemeIdUri().Equals(DASH::Schemes::TimingSources::Scheme_urn_mpeg_dash_utc_httpxsdate2014))
2163                     Если (!ISO8601::ParseDateTime(WallclockTime, ProdRef->GetWallclockTime()))
2165                       Вызывает UnixEpoch::ParseFloatString(WallclockTime, ProdRef->GetWallclockTime())
2168                   Иначе
2168                     Если (ProdRef->GetUTCTiming()->GetSchemeIdUri().Equals(DASH::Schemes::TimingSources::Scheme_urn_mpeg_dash_utc_httphead2014))
2170                       Вызывает RFC7231::ParseDateTime(WallclockTime, ProdRef->GetWallclockTime())
2172                     Иначе
2177                 Выходит из ближайшего цикла или switch — break;
2180             Если (!bFound)
2182               Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Representation <ProducerReferenceTime> references a <UTCTiming> element not present in the MPD! Ignoring this element!")))
2185           Записывает в prti.WallclockTime значение WallclockTime
2186           Если (WallclockTime.IsValid())
2189             Вызывает ProducerReferenceTimeElements.Add(prti.ID, MakeSharedTS<FProducerReferenceTimeInfo>(prti))
2191             Вызывает Representation->ProducerReferenceTimeInfos.Emplace(MoveTemp(prti))
2194         Иначе
2196           Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Verbose, FString::Printf(TEXT("Representation uses <ProducerReferenceTime> of unsupported type, ignoring.")))
2201       Записывает в Representation->bIsUsable значение true
2202       Вызывает AdaptationSet->Representations.Emplace(Representation)
2204       Объявляет — FQualityEntry& qe = RepresentationQualityIndexList.Emplace_GetRef();
2205       Записывает в qe.Bitrate значение MPDRepresentation->GetBandwidth()
2206       Записывает в qe.ListedIndex значение nRepr
2207       Записывает в qe.Rep значение Representation
2212     Если (AdaptationSet->Representations.Num())
2215       Если (MPDAdaptationSet->GetContentProtections().Num())
2217         Если (!CanUseEncryptedAdaptation(AdaptationSet))
2219           Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("ContentProtection is not supported, ignoring this AdaptationSet.")))
2220           Переходит к следующей итерации — continue;
2225       Вызывает RepresentationQualityIndexList.StableSort([](const FQualityEntry& a, const FQualityEntry& b) { return a.Bitrate == b.Bitrate ? a.ListedIndex < b.ListedIndex : a.Bitrate < b.Bitrate; })
2229       Объявляет — int32 CurrentQualityIndex = -1;
2230       Объявляет — int32 CurrentQualityBitrate = -1;
2231       Перебор — for(auto& qlIt : RepresentationQualityIndexList)
2233         Если (CurrentQualityBitrate != qlIt.Bitrate)
2235           Записывает в CurrentQualityBitrate значение qlIt.Bitrate
2236           Операция — ++CurrentQualityIndex
2238         Записывает в qlIt.Rep->QualityIndex значение CurrentQualityIndex
2241       Записывает в AdaptationSet->bIsUsable значение true
2243       Объявляет — TMediaOptionalValue<bool> lowLatencyUsable;
2244       Объявляет — bool bFirst = true;
2245       Перебор — for(auto &Repr : AdaptationSet->Representations)
2247         Если (bFirst)
2249           Записывает в bFirst значение false
2250           Записывает в lowLatencyUsable значение Repr->bAvailableAsLowLatency
2252         Если ((lowLatencyUsable.IsSet() && Repr->bAvailableAsLowLatency.IsSet() && lowLatencyUsable.Value() != Repr->bAvailableAsLowLatency.Value()) || (lowLatencyUsable.IsSet() != Repr->bAvailableAsLowLatency.IsSet()))
2256           Если (!AdaptationSet->bWarnedAboutInconsistentAvailabilityTimeComplete)
2258             Записывает в AdaptationSet->bWarnedAboutInconsistentAvailabilityTimeComplete значение true
2259             Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Inconsistent @availabilityTimeComplete value across the Representations in AdaptationSet \"%s\" in Period \"%s\", ignoring."), *MPDAdaptationSet->GetID_AsStr(), *Period->GetID()))
2264       Если (!AdaptationSet->bWarnedAboutInconsistentAvailabilityTimeComplete && lowLatencyUsable.GetWithDefault(false))
2266         Вызывает AdaptationSet->bAvailableAsLowLatency.Set(true)
2269       Вызывает Period->AdaptationSets.Emplace(AdaptationSet)
2274   Перебор — for(auto &AdaptationSet : Period->GetAdaptationSets())
2276     Объявляет — TArray<TSharedPtrTS<FDashMPD_DescriptorType>> SwitchedSets;
2277     Объявляет — TSharedPtrTS<FDashMPD_AdaptationSetType> MPDAdaptationSet = AdaptationSet->AdaptationSet.Pin();
2278     Записывает в SwitchedSets значение MPDAdaptationSet->GetSupplementalProperties().FilterByPredicate([](const TSharedPtrTS<FDashMPD_DescriptorType>& d) { return d->GetSchemeIdUri().Equals(TEXT("urn:mpeg:dash:adaptation-set-switching:2016")); })
2280     Если (SwitchedSets.Num())
2282       Объявляет — const TCHAR* const CommaDelimiter = TEXT(",");
2283       Перебор — for(auto &SwitchDesc : SwitchedSets)
2286         Объявляет — TArray<FString> SwitchedToIDs;
2287         Вызывает SwitchDesc->GetValue().ParseIntoArray(SwitchedToIDs, CommaDelimiter, true)
2288         Перебор — for(auto &SwitchID : SwitchedToIDs)
2293           Объявляет — TSharedPtrTS<FAdaptationSet> SwitchedAS = Period->GetAdaptationSetByMPDID(SwitchID.TrimStartAndEnd());
2294           Если (SwitchedAS.IsValid())
2297             Если (SwitchedAS == AdaptationSet)
2299               Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("AdaptationSet references self in adaptation-set-switching property!")))
2300               Переходит к следующей итерации — continue;
2303             Вызывает AdaptationSet->SwitchToSetIDs.AddUnique(SwitchedAS->GetUniqueIdentifier())
2304             Вызывает SwitchedAS->SwitchedFromSetIDs.AddUnique(AdaptationSet->GetUniqueIdentifier())
2312   Объявляет — TArray<TSharedPtrTS<FAdaptationSet>> SwitchingAdaptationSets;
2313   Перебор — for(auto &AdaptationSet : Period->GetAdaptationSets())
2315     Объявляет — TArray<FString> SwitchGroupIDs;
2316     Операция — struct FSwitchGroupBuilder { static void AddSet(TArray<FString>& SwitchGroupIDs, const TSharedPtrTS<const FPeriod>& P, const TSharedPtrTS<FAdaptationSet>& AS) { if (AS.IsValid() && !SwitchGroupIDs.Contains(AS->GetUniqueIdentifier())) { SwitchGroupIDs.Add(AS->GetUniqueIdentifier()); for(auto &N : AS->GetSwitchToSetIDs()) { AddSet(SwitchGroupIDs, P, P->GetAdaptationSetByUniqueID(N)); } for(auto &N : AS->GetSwitchedFromSetIDs()) { AddSet(SwitchGroupIDs, P, P->GetAdaptationSetByUniqueID(N)); } } } }
2335     Если (!AdaptationSet->bIsInSwitchGroup && (AdaptationSet->GetSwitchToSetIDs().Num() || AdaptationSet->GetSwitchedFromSetIDs().Num()))
2337       Вызывает FSwitchGroupBuilder::AddSet(SwitchGroupIDs, Period, AdaptationSet)
2339       Объявляет — TSharedPtrTS<FAdaptationSet> SwitchSet = MakeSharedTS<FAdaptationSet>();
2340       Записывает в SwitchSet->UniqueSequentialSetIndex значение nAdapt++
2341       Записывает в SwitchSet->bIsSwitchGroup значение true
2342       Записывает в SwitchSet->SwitchToSetIDs значение MoveTemp(SwitchGroupIDs)
2343       Записывает в SwitchSet->bIsUsable значение true
2344       Записывает в SwitchSet->bIsEnabled значение true
2345       Цикл — for(int32 i=0; i<SwitchSet->SwitchToSetIDs.Num(); ++i)
2347         Объявляет — TSharedPtrTS<FAdaptationSet> SwitchedAS = Period->GetAdaptationSetByUniqueID(SwitchSet->SwitchToSetIDs[i]);
2348         Записывает в SwitchedAS->bIsInSwitchGroup значение true
2349         Если (i == 0)
2351           Записывает в SwitchSet->Roles значение SwitchedAS->Roles
2352           Записывает в SwitchSet->Accessibilities значение SwitchedAS->Accessibilities
2353           Записывает в SwitchSet->PAR значение SwitchedAS->PAR
2354           Записывает в SwitchSet->LanguageTag значение SwitchedAS->LanguageTag
2356         Если (SwitchedAS->MaxBandwidth > SwitchSet->MaxBandwidth)
2358           Записывает в SwitchSet->MaxBandwidth значение SwitchedAS->MaxBandwidth
2359           Записывает в SwitchSet->Codec значение SwitchedAS->Codec
2362         Вызывает SwitchSet->Representations.Append(SwitchedAS->Representations)
2365       Вызывает SwitchingAdaptationSets.Emplace(MoveTemp(SwitchSet))
2368   Вызывает Period->AdaptationSets.Append(MoveTemp(SwitchingAdaptationSets))
2370   Вызывает Period->SetHasBeenPrepared(true)
```

<a id="sym-444943"></a>

## Electra::FManifestDASHInternal::PreparePeriodAdaptationSets::__anon4e0692f80a02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 1601 · function

```
bool Electra::FManifestDASHInternal::PreparePeriodAdaptationSets::__anon4e0692f80a02(const TArray<TSharedPtrTS<FDashMPD_DescriptorType>>& InEssentialProperties)
```

Лямбда AST · строки 1601–1614

```
1600 Захват лямбды — []
1602 Цикл — for(int32 nEssProp=0; nEssProp<InEssentialProperties.Num(); ++nEssProp)
1605   Цикл — for(int32 nSupportedEssProp=0; nSupportedEssProp<UE_ARRAY_COUNT(SupportedEssentialProperties); ++nSupportedEssProp)
1607     Если (!InEssentialProperties[nEssProp]->GetSchemeIdUri().Equals(SupportedEssentialProperties[nSupportedEssProp]))
1609       Возвращает false
1613 Возвращает true
```

<a id="sym-444944"></a>

## Electra::FManifestDASHInternal::PreparePeriodAdaptationSets::__anon4e0692f80b02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2226 · function

```
Electra::FManifestDASHInternal::PreparePeriodAdaptationSets::__anon4e0692f80b02(const FQualityEntry& a, const FQualityEntry& b)
```

Лямбда AST · строки 2226–2228

```
2225 Захват лямбды — []
2227 Возвращает a.Bitrate == b.Bitrate ? a.ListedIndex < b.ListedIndex : a.Bitrate < b.Bitrate
```

<a id="sym-444945"></a>

## Electra::FManifestDASHInternal::PreparePeriodAdaptationSets::__anon4e0692f80c02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2279 · function

```
Electra::FManifestDASHInternal::PreparePeriodAdaptationSets::__anon4e0692f80c02(const TSharedPtrTS<FDashMPD_DescriptorType>& d)
```

Лямбда AST · строки 2279–2279

```
2278 Захват лямбды — []
2279 Возвращает d->GetSchemeIdUri().Equals(TEXT("urn:mpeg:dash:adaptation-set-switching:2016"))
```

<a id="sym-444946"></a>

## Electra::FManifestDASHInternal::PreparePeriodAdaptationSets::FSwitchGroupBuilder::AddSet

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2318 · function

```
void Electra::FManifestDASHInternal::PreparePeriodAdaptationSets::FSwitchGroupBuilder::AddSet(TArray<FString> & SwitchGroupIDs,const TSharedPtrTS<const FPeriod> & P,const TSharedPtrTS<FAdaptationSet> & AS)
```

AST · строки 2318–2332

```
2320 Если (AS.IsValid() && !SwitchGroupIDs.Contains(AS->GetUniqueIdentifier()))
2322   Вызывает SwitchGroupIDs.Add(AS->GetUniqueIdentifier())
2323   Перебор — for(auto &N : AS->GetSwitchToSetIDs())
2325     Вызывает AddSet(SwitchGroupIDs, P, P->GetAdaptationSetByUniqueID(N))
2327   Перебор — for(auto &N : AS->GetSwitchedFromSetIDs())
2329     Вызывает AddSet(SwitchGroupIDs, P, P->GetAdaptationSetByUniqueID(N))
```

<a id="sym-444947"></a>

## Electra::FManifestDASHInternal::CanUseEncryptedAdaptation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2375 · function

```
bool Electra::FManifestDASHInternal::CanUseEncryptedAdaptation(const TSharedPtrTS<FAdaptationSet> & InAdaptationSet)
```

AST · строки 2375–2445

```
2377 Объявляет — TSharedPtrTS<FDRMManager> DRMManager = PlayerSessionServices->GetDRMManager();
2378 Если (DRMManager.IsValid())
2380   Объявляет — const TSharedPtrTS<FDashMPD_AdaptationSetType> MPDAdaptationSet = InAdaptationSet->AdaptationSet.Pin();
2381   Объявляет — const TArray<TSharedPtrTS<FDashMPD_DescriptorType>>& ContentProtections = MPDAdaptationSet->GetContentProtections();
2382   Объявляет — FString Mime = InAdaptationSet->GetCodec().GetMimeTypeWithCodecAndFeatures();
2384   Цикл — for(int32 i=0; i<ContentProtections.Num(); ++i)
2386     Если (ContentProtections[i]->GetSchemeIdUri().Equals(Scheme_urn_mpeg_dash_mp4protection_2011, ESearchCase::IgnoreCase))
2388       Записывает в InAdaptationSet->CommonEncryptionScheme значение ContentProtections[i]->GetValue()
2389       Объявляет — const IDashMPDElement::FXmlAttribute* default_KID = DASHAttributeHelpers::GetAttribute(ContentProtections[i], TEXT("default_KID"), TEXT("cenc"));
2390       Записывает в InAdaptationSet->DefaultKID значение default_KID ? default_KID->GetValue() : FString()
2391       Выходит из ближайшего цикла или switch — break;
2394   Цикл — for(int32 i=0; i<ContentProtections.Num(); ++i)
2396     Объявляет — TSharedPtr<ElectraCDM::IMediaCDMCapabilities, ESPMode::ThreadSafe> DRMCapabilities;
2398     Если (ContentProtections[i]->GetSchemeIdUri().Equals(Scheme_urn_mpeg_dash_mp4protection_2011, ESearchCase::IgnoreCase))
2400       Переходит к следующей итерации — continue;
2405     Объявляет — FString SchemeSpecificData = ContentProtections[i]->GetCustomElementAndAttributeJSON();
2406     Если (SchemeSpecificData.IsEmpty())
2408       Объявляет — FString AttrPrefix, TextProp;
2409       Объявляет — bool bNoNamespaces = false;
2410       Вызывает DRMManager->GetCDMCustomJSONPrefixes(ContentProtections[i]->GetSchemeIdUri(), ContentProtections[i]->GetValue(), AttrPrefix, TextProp, bNoNamespaces)
2411       Вызывает IManifestParserDASH::BuildJSONFromCustomElement(SchemeSpecificData, ContentProtections[i], false, bNoNamespaces, false, true, *AttrPrefix, *TextProp)
2412       Вызывает ContentProtections[i]->SetCustomElementAndAttributeJSON(SchemeSpecificData)
2415     Записывает в DRMCapabilities значение DRMManager->GetCDMCapabilitiesForScheme(ContentProtections[i]->GetSchemeIdUri(), ContentProtections[i]->GetValue(), SchemeSpecificData)
2416     Если (DRMCapabilities.IsValid())
2418       Объявляет — ElectraCDM::IMediaCDMCapabilities::ESupportResult Result;
2419       Записывает в Result значение DRMCapabilities->SupportsCipher(InAdaptationSet->CommonEncryptionScheme)
2420       Если (Result != ElectraCDM::IMediaCDMCapabilities::ESupportResult::Supported)
2422         Переходит к следующей итерации — continue;
2424       Записывает в Result значение DRMCapabilities->SupportsType(Mime)
2425       Если (Result != ElectraCDM::IMediaCDMCapabilities::ESupportResult::Supported)
2427         Переходит к следующей итерации — continue;
2429       Записывает в Result значение DRMCapabilities->RequiresSecureDecoder(Mime)
2430       Если (Result == ElectraCDM::IMediaCDMCapabilities::ESupportResult::SecureDecoderRequired)
2433         Переходит к следующей итерации — continue;
2436       Объявляет — FAdaptationSet::FContentProtection Prot;
2437       Записывает в Prot.Descriptor значение ContentProtections[i]
2438       Записывает в Prot.DefaultKID значение InAdaptationSet->GetDefaultKID()
2439       Записывает в Prot.CommonScheme значение InAdaptationSet->GetCommonEncryptionScheme()
2440       Вызывает InAdaptationSet->PossibleContentProtections.Emplace(MoveTemp(Prot))
2444 Возвращает InAdaptationSet->PossibleContentProtections.Num() > 0
```

<a id="sym-444948"></a>

## Electra::FManifestDASHInternal::SendEventsFromAllPeriodEventStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2449 · function

```
void Electra::FManifestDASHInternal::SendEventsFromAllPeriodEventStreams(TSharedPtrTS<FPeriod> InPeriod)
```

AST · строки 2449–2502

```
2451 Вызывает check(InPeriod.IsValid())
2452 Объявляет — TSharedPtrTS<FDashMPD_PeriodType> MPDPeriod = InPeriod->Period.Pin();
2453 Если (MPDPeriod.IsValid())
2455   Объявляет — FTimeValue PeriodTimeOffset = GetAnchorTime() + InPeriod->GetStart();
2457   Объявляет — const TArray<TSharedPtrTS<FDashMPD_EventStreamType>>& MPDEventStreams = MPDPeriod->GetEventStreams();
2458   Цикл — for(int32 nEvS=0; nEvS<MPDEventStreams.Num(); ++nEvS)
2460     Объявляет — const TSharedPtrTS<FDashMPD_EventStreamType>& EvS = MPDEventStreams[nEvS];
2461     Объявляет — uint32 Timescale = EvS->GetTimescale().GetWithDefault(1);
2462     Объявляет — int64 PTO = (int64) EvS->GetPresentationTimeOffset().GetWithDefault(0);
2464     Объявляет — const TArray<TSharedPtrTS<FDashMPD_EventType>>& Events = EvS->GetEvents();
2465     Цикл — for(int32 i=0; i<Events.Num(); ++i)
2467       Объявляет — const TSharedPtrTS<FDashMPD_EventType>& Event = Events[i];
2468       Объявляет — TSharedPtrTS<DASH::FPlayerEvent> NewEvent = MakeSharedTS<DASH::FPlayerEvent>();
2469       Вызывает NewEvent->SetOrigin(IAdaptiveStreamingPlayerAEMSEvent::EOrigin::EventStream)
2470       Вызывает NewEvent->SetSchemeIdUri(EvS->GetSchemeIdUri())
2471       Вызывает NewEvent->SetValue(EvS->GetValue())
2472       Если (Event->GetID().IsSet())
2474         Вызывает NewEvent->SetID(LexToString(Event->GetID().Value()))
2476       Объявляет — FTimeValue PTS((int64)Event->GetPresentationTime() - PTO, Timescale);
2477       Обновляет PTS операцией += с PeriodTimeOffset
2478       Вызывает NewEvent->SetPresentationTime(PTS)
2479       Если (Event->GetDuration().IsSet())
2481         Вызывает NewEvent->SetDuration(FTimeValue((int64)Event->GetDuration().Value(), Timescale))
2483       Объявляет — FString Data = Event->GetData();
2484       Если (Data.IsEmpty())
2486         Записывает в Data значение Event->GetMessageData()
2495       Вызывает NewEvent->SetMessageData(Data, Event->GetContentEncoding().Equals(TEXT("base64")))
2496       Вызывает NewEvent->SetPeriodID(InPeriod->GetUniqueIdentifier())
2498       Вызывает PlayerSessionServices->GetAEMSEventHandler()->AddEvent(NewEvent, InPeriod->GetID(), IAdaptiveStreamingPlayerAEMSHandler::EEventAddMode::UpdateIfExists)
```

<a id="sym-444949"></a>

## Electra::FManifestDASHInternal::ResolveInitialRemoteElementRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2509 · function

```
FErrorDetail Electra::FManifestDASHInternal::ResolveInitialRemoteElementRequest(TSharedPtrTS<FMPDLoadRequestDASH> RequestResponse,FString XMLResponse,bool bSuccess)
```

AST · строки 2509–2623

```
2511 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_FManifestDASHInternal_XLink)
2512 Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, FManifestDASHInternal_XLink)
2516 Объявляет — FErrorDetail Error;
2519 Вызывает PendingRemoteElementLoadRequests.Remove(RequestResponse)
2521 Вызывает RemoteElementsToResolve.Remove(RequestResponse->XLinkElement)
2523 Объявляет — TSharedPtrTS<IDashMPDElement> XLinkElement = RequestResponse->XLinkElement.Pin();
2524 Если (XLinkElement.IsValid())
2526   Объявляет — int64 LastResolveID = XLinkElement->GetXLink().LastResolveID;
2527   Объявляет — int64 NewResolveID = LastResolveID;
2528   Объявляет — FDashMPD_RootEntities RootEntities;
2529   Объявляет — TArray<TWeakPtrTS<IDashMPDElement>> NewXLinkElements;
2532   Если (XLinkElement->GetXLink().GetHref().Equals(XLinkResolveToZero))
2534     Объявляет — int32 Result = ReplaceElementWithRemoteEntities(XLinkElement, RootEntities, LastResolveID, NewResolveID);
2536     Если (Result < 0)
2538       Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("xlink element to resolve-to-zero was not found.")))
2542     Если (!XLinkElement.IsUnique())
2544       Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("xlink element resolved-to-zero is presently being referenced.")))
2547   Иначе
2547     Если (bSuccess && !XMLResponse.IsEmpty())
2550       Записывает в Error значение IManifestParserDASH::BuildFromMPD(RootEntities, NewXLinkElements, XMLResponse.GetCharArray().GetData(), *XLinkElement->GetName(), PlayerSessionServices)
2551       Если (Error.IsOK())
2554         Объявляет — bool bCircularXLink = false;
2555         Цикл — for(int32 i=0; i<NewXLinkElements.Num(); ++i)
2557           Объявляет — TSharedPtrTS<IDashMPDElement> xl = NewXLinkElements[i].Pin();
2558           Если (xl.IsValid() && xl->GetXLink().GetActuate().Equals(XLinkActuateOnLoad))
2560             Записывает в bCircularXLink значение true
2561             Выходит из ближайшего цикла или switch — break;
2565         Если (RootEntities.SegmentLists.Num() > 1)
2567           Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Remote xlink element <SegmentList> cannot contain more than one instance. Ignoring all but the first.")))
2569         Если (!bCircularXLink)
2571           Объявляет — int32 Result = ReplaceElementWithRemoteEntities(XLinkElement, RootEntities, LastResolveID, NewResolveID);
2573           Если (Result == 0)
2575             Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("xlink element to be updated was not found. May have been removed through an MPD update.")))
2577           Иначе
2577             Если (Result < 0)
2579               Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("xlink element could not be updated (%d)"), Result))
2583           Если (!XLinkElement.IsUnique())
2585             Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("xlink element being update is presently being referenced somewhere.")))
2588         Иначе
2590           Вызывает XLinkElement->GetXLink().Clear()
2591           Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Got circular reference on remote entity (an xlink:actuate=onLoad). Invalidating xlink")))
2594       Иначе
2597         Вызывает Error.Clear()
2598         Вызывает XLinkElement->GetXLink().Clear()
2599         Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Got inappropriate target for remote entity. Invalidating xlink")))
2602     Иначе
2605       Вызывает XLinkElement->GetXLink().Clear()
2606       Если (bSuccess)
2608         Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Got empty remote entity. Invalidating xlink")))
2610       Иначе
2612         Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Failed to fetch remote entity. Invalidating xlink")))
2617 Если (RemoteElementsToResolve.Num())
2620   Вызывает Error.SetTryAgain()
2622 Возвращает Error
```

<a id="sym-444950"></a>

## Electra::FManifestDASHInternal::ReplaceElementWithRemoteEntities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2626 · function

```
int32 Electra::FManifestDASHInternal::ReplaceElementWithRemoteEntities(TSharedPtrTS<IDashMPDElement> Element,const FDashMPD_RootEntities & NewRootEntities,int64 OldResolveID,int64 NewResolveID)
```

AST · строки 2626–2637

```
2628 Если (Element.IsValid())
2630   Объявляет — TSharedPtrTS<IDashMPDElement> Parent = Element->GetParentElement();
2631   Если (Parent.IsValid())
2633     Возвращает Parent->ReplaceChildElementWithRemoteEntities(Element, NewRootEntities, OldResolveID, NewResolveID)
2636 Возвращает 0
```

<a id="sym-444951"></a>

## Electra::FManifestDASHInternal::GetAnchorTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2640 · function

```
FTimeValue Electra::FManifestDASHInternal::GetAnchorTime() const
```

AST · строки 2640–2643

```
2642 Возвращает MPDRoot->GetAvailabilityStartTime().IsValid() ? MPDRoot->GetAvailabilityStartTime() : FTimeValue::GetZero()
```

<a id="sym-444952"></a>

## Electra::FManifestDASHInternal::GetTotalTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2645 · function

```
FTimeRange Electra::FManifestDASHInternal::GetTotalTimeRange() const
```

AST · строки 2645–2692

```
2647 Если (GetPresentationType() == FManifestDASHInternal::EPresentationType::Static)
2649   Объявляет — FTimeValue Anchor = GetAnchorTime();
2650   Записывает в TotalTimeRange.Start значение Anchor + GetPeriods()[0]->GetStart()
2651   Записывает в TotalTimeRange.End значение TotalTimeRange.Start + GetDuration()
2653 Иначе
2655   Объявляет — bool bIsUpdating = AreUpdatesExpected();
2656   Объявляет — FTimeValue ast = GetAnchorTime();
2657   Объявляет — FTimeValue Now = PlayerSessionServices->GetSynchronizedUTCTime()->GetTime();
2658   Объявляет — FTimeValue LastEnd = GetLastPeriodEndTime(true);
2659   Записывает в TotalTimeRange.End значение bIsUpdating ? Now : LastEnd
2660   Если (TotalTimeRange.End.IsValid())
2662     Если (LastEnd.IsValid() && TotalTimeRange.End > LastEnd)
2664       Записывает в TotalTimeRange.End значение LastEnd
2667     Объявляет — FTimeValue tsb = MPDRoot->GetTimeShiftBufferDepth();
2668     Если (tsb.IsValid())
2670       Записывает в TotalTimeRange.Start значение TotalTimeRange.End - tsb
2672     Иначе
2674       Записывает в TotalTimeRange.Start значение ast
2676     Объявляет — FTimeValue PST = ast + GetPeriods()[0]->GetStart();
2677     Если (TotalTimeRange.Start < PST)
2679       Записывает в TotalTimeRange.Start значение PST
2681     Если (TotalTimeRange.End < TotalTimeRange.Start)
2683       Записывает в TotalTimeRange.End значение TotalTimeRange.Start
2686   Иначе
2688     Записывает в TotalTimeRange.Start значение TotalTimeRange.End = ast
2691 Возвращает TotalTimeRange
```

<a id="sym-444953"></a>

## Electra::FManifestDASHInternal::GetDesiredLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2694 · function

```
FTimeValue Electra::FManifestDASHInternal::GetDesiredLiveLatency() const
```

Возвращает результат CalculateDistanceToLiveEdge без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2694–2697

```
2696 Возвращает CalculateDistanceToLiveEdge()
```

<a id="sym-444954"></a>

## Electra::FManifestDASHInternal::CalculateDistanceToLiveEdge

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2700 · function

```
FTimeValue Electra::FManifestDASHInternal::CalculateDistanceToLiveEdge() const
```

AST · строки 2700–2760

```
2702 Если (CalculatedLiveDistance.IsValid())
2704   Возвращает CalculatedLiveDistance
2708 Объявляет — FTimeValue Distance = PlayerSessionServices->GetOptionValue(OptionKeyLiveSeekableEndOffset).SafeGetTimeValue(FTimeValue());
2711 Если (LowLatencyDescriptor.IsValid())
2713   Записывает в Distance значение LowLatencyDescriptor->Latency.Target
2717 Если (!Distance.IsValid())
2719   Записывает в Distance значение MPDRoot->GetSuggestedPresentationDelay()
2720   Ветка препроцессора — #if 0
2726     Если (Distance < MPDRoot->GetMinBufferTime() && !bWarnedAboutTooSmallSuggestedPresentationDelay)
2728       Записывает в bWarnedAboutTooSmallSuggestedPresentationDelay значение true
2729       Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("MPD@suggestedPresentationDelay of %.3fs is less than MPD@minBufferTime of %.3fs"), Distance.GetAsSeconds(), MPDRoot->GetMinBufferTime().GetAsSeconds()))
2734 Если (!Distance.IsValid())
2738   Записывает в Distance значение MPDRoot->GetMaxSegmentDuration() * 3
2740   Если (Distance.GetAsMilliseconds(4000) < 4000)
2742     Вызывает Distance.SetFromMilliseconds(4000)
2746 Если (!Distance.IsValid())
2750   Записывает в Distance значение MPDRoot->GetMinBufferTime() * 3
2753 Если (Distance > MPDRoot->GetTimeShiftBufferDepth())
2755   Записывает в Distance значение MPDRoot->GetTimeShiftBufferDepth()
2757 Вызывает check(Distance.IsValid())
2758 Записывает в CalculatedLiveDistance значение Distance
2759 Возвращает Distance
```

<a id="sym-444955"></a>

## Electra::FManifestDASHInternal::UsesAST

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2762 · function

```
bool Electra::FManifestDASHInternal::UsesAST() const
```

AST · строки 2762–2765

```
2764 Возвращает MPDRoot->GetAvailabilityStartTime().IsValid()
```

<a id="sym-444956"></a>

## Electra::FManifestDASHInternal::IsStaticType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2767 · function

```
bool Electra::FManifestDASHInternal::IsStaticType() const
```

AST · строки 2767–2770

```
2769 Возвращает GetPresentationType() == FManifestDASHInternal::EPresentationType::Static
```

<a id="sym-444957"></a>

## Electra::FManifestDASHInternal::HasInjectedTimingSources

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2772 · function

```
bool Electra::FManifestDASHInternal::HasInjectedTimingSources() const
```

AST · строки 2772–2775

```
2774 Возвращает bDidInjectUTCTimingElements
```

<a id="sym-444958"></a>

## Electra::FManifestDASHInternal::GetMinimumUpdatePeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2777 · function

```
FTimeValue Electra::FManifestDASHInternal::GetMinimumUpdatePeriod() const
```

AST · строки 2777–2784

```
2779 Если (GetPresentationType() == FManifestDASHInternal::EPresentationType::Dynamic && MPDRoot.IsValid())
2781   Возвращает MPDRoot->GetMinimumUpdatePeriod()
2783 Возвращает FTimeValue::GetInvalid()
```

<a id="sym-444959"></a>

## Electra::FManifestDASHInternal::AreUpdatesExpected

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2786 · function

```
bool Electra::FManifestDASHInternal::AreUpdatesExpected() const
```

AST · строки 2786–2794

```
2789 Если (GetPresentationType() == FManifestDASHInternal::EPresentationType::Static)
2791   Возвращает false
2793 Возвращает MPDRoot.IsValid() && MPDRoot->GetMinimumUpdatePeriod().IsValid()
```

<a id="sym-444960"></a>

## Electra::FManifestDASHInternal::GetAvailabilityEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2797 · function

```
FTimeValue Electra::FManifestDASHInternal::GetAvailabilityEndTime() const
```

AST · строки 2797–2800

```
2799 Возвращает GetMPDRoot()->GetAvailabilityEndTime()
```

<a id="sym-444961"></a>

## Electra::FManifestDASHInternal::GetTimeshiftBufferDepth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2802 · function

```
FTimeValue Electra::FManifestDASHInternal::GetTimeshiftBufferDepth() const
```

AST · строки 2802–2812

```
2804 Объявляет — FTimeValue TSB = GetMPDRoot()->GetTimeShiftBufferDepth();
2805 Если (!TSB.IsValid())
2809   Записывает в TSB значение GetPresentationType() == FManifestDASHInternal::EPresentationType::Static ? FTimeValue::GetZero() : FTimeValue::GetPositiveInfinity()
2811 Возвращает TSB
```

<a id="sym-444962"></a>

## Electra::FManifestDASHInternal::GetLastPeriodEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2815 · function

```
FTimeValue Electra::FManifestDASHInternal::GetLastPeriodEndTime(bool bForTimeline) const
```

AST · строки 2815–2847

```
2818 Объявляет — FTimeValue ast = GetAnchorTime();
2819 Объявляет — FTimeValue FetchTime = MPDRoot->GetFetchTime();
2820 Объявляет — FTimeValue MediaPresentationDuration = FTimeValue::GetPositiveInfinity();
2821 Если (MPDRoot->GetMediaPresentationDuration().IsValid())
2823   Записывает в MediaPresentationDuration значение MPDRoot->GetMediaPresentationDuration()
2825 Иначе
2825   Если (Periods.Last()->GetDuration().IsValid())
2827     Записывает в MediaPresentationDuration значение Periods.Last()->GetStart() + Periods.Last()->GetDuration() - Periods[0]->GetStart()
2829   Иначе
2829     Если (Periods.Last()->GetEnd().IsValid())
2831       Записывает в MediaPresentationDuration значение Periods.Last()->GetEnd() - Periods[0]->GetStart()
2834 Объявляет — FTimeValue End = ast + MediaPresentationDuration;
2838 Если (bForTimeline && MPDRoot->GetMinimumUpdatePeriod().IsValid() && MPDRoot->GetMinimumUpdatePeriod() > FTimeValue::GetZero())
2840   Объявляет — FTimeValue CheckTime = FetchTime + MPDRoot->GetMinimumUpdatePeriod();
2841   Возвращает CheckTime < End ? CheckTime : End
2843 Иначе
2845   Возвращает End
```

<a id="sym-444963"></a>

## Electra::FManifestDASHInternal::GetMPDValidityEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2850 · function

```
FTimeValue Electra::FManifestDASHInternal::GetMPDValidityEndTime() const
```

AST · строки 2850–2860

```
2853 Объявляет — FTimeValue ast = GetAnchorTime();
2854 Объявляет — FTimeValue FetchTime = MPDRoot->GetFetchTime();
2855 Если (MPDRoot->GetMinimumUpdatePeriod().IsValid())
2857   Возвращает FetchTime + MPDRoot->GetMinimumUpdatePeriod()
2859 Возвращает FetchTime
```

<a id="sym-444964"></a>

## Electra::FManifestDASHInternal::GetSeekableTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2863 · function

```
FTimeRange Electra::FManifestDASHInternal::GetSeekableTimeRange() const
```

AST · строки 2863–2932

```
2865 Объявляет — const FTimeValue FixedSeekEndDistance(0.0);
2866 Если (GetPresentationType() == FManifestDASHInternal::EPresentationType::Static)
2868   Объявляет — FTimeValue Anchor = GetAnchorTime();
2869   Записывает в SeekableTimeRange.Start значение Anchor + GetPeriods()[0]->GetStart()
2872   Записывает в SeekableTimeRange.End значение Anchor + GetPeriods().Last()->GetEnd() - FixedSeekEndDistance
2873   Если (SeekableTimeRange.End < SeekableTimeRange.Start)
2875     Записывает в SeekableTimeRange.End значение SeekableTimeRange.Start
2878 Иначе
2884   Объявляет — bool bIsUpdating = AreUpdatesExpected() || EpicEventType == EEpicEventType::Dynamic;
2885   Объявляет — FTimeValue Distance = bIsUpdating ? CalculateDistanceToLiveEdge() : FixedSeekEndDistance;
2886   Объявляет — FTimeValue Now = PlayerSessionServices->GetSynchronizedUTCTime()->GetTime();
2887   Объявляет — FTimeValue LastEnd = GetLastPeriodEndTime(true);
2888   Объявляет — FTimeValue CurrentEnd = Now;
2889   Если (LastEnd.IsValid() && CurrentEnd > LastEnd)
2891     Записывает в CurrentEnd значение LastEnd
2893   Объявляет — FTimeValue ast = GetAnchorTime();
2894   Если (CurrentEnd.IsValid())
2896     Записывает в SeekableTimeRange.End значение CurrentEnd - Distance
2898     Объявляет — FTimeValue tsb = MPDRoot->GetTimeShiftBufferDepth();
2899     Если (tsb.IsValid())
2901       Записывает в SeekableTimeRange.Start значение CurrentEnd - tsb
2903     Иначе
2905       Записывает в SeekableTimeRange.Start значение ast
2912     Объявляет — FTimeValue PST = ast + GetPeriods()[0]->GetStart();
2913     Если (SeekableTimeRange.Start < PST)
2915       Записывает в SeekableTimeRange.Start значение PST
2917     Если (SeekableTimeRange.End < SeekableTimeRange.Start)
2919       Записывает в SeekableTimeRange.End значение SeekableTimeRange.Start
2921     Иначе
2921       Если (SeekableTimeRange.End > LastEnd - Distance)
2923         Записывает в SeekableTimeRange.End значение LastEnd - Distance
2926   Иначе
2928     Записывает в SeekableTimeRange.Start значение SeekableTimeRange.End = ast
2931 Возвращает SeekableTimeRange
```

<a id="sym-444965"></a>

## Electra::FManifestDASHInternal::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2934 · function

```
FTimeValue Electra::FManifestDASHInternal::GetDuration() const
```

AST · строки 2934–2961

```
2937 Если (MPDRoot->GetMediaPresentationDuration().IsValid())
2939   Возвращает MPDRoot->GetMediaPresentationDuration()
2941 Иначе
2941   Если (GetPresentationType() == FManifestDASHInternal::EPresentationType::Static)
2943     Если (MPDRoot->GetMediaPresentationDuration().IsValid())
2945       Возвращает MPDRoot->GetMediaPresentationDuration()
2947     Иначе
2950       Возвращает Periods.Last()->GetEnd() - Periods[0]->GetStart()
2953   Иначе
2955     Если (!MPDRoot->GetMinimumUpdatePeriod().IsValid() && (Periods.Last()->GetDuration().IsValid() || Periods.Last()->GetEnd().IsValid()))
2957       Возвращает (Periods.Last()->GetEnd().IsValid() ? Periods.Last()->GetEnd() : Periods.Last()->GetStart() + Periods.Last()->GetDuration()) - Periods[0]->GetStart()
2959     Возвращает FTimeValue::GetPositiveInfinity()
```

<a id="sym-444966"></a>

## Electra::FManifestDASHInternal::EndPresentationAt

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2964 · function

```
void Electra::FManifestDASHInternal::EndPresentationAt(const FTimeValue & EndsAt,const FString & InPeriod)
```

AST · строки 2964–2986

```
2966 Объявляет — TSharedPtrTS<FPeriod> Period;
2967 Если (InPeriod.IsEmpty() && Periods.Num())
2969   Записывает в Period значение Periods.Last()
2971 Иначе
2973   Записывает в Period значение GetPeriodByUniqueID(InPeriod)
2975 Если (Period.IsValid())
2977   Вызывает Period->EndPresentationAt(EndsAt - GetAnchorTime())
2980 Вызывает MPDRoot->SetMinimumUpdatePeriod(FTimeValue::GetInvalid())
2981 Если (Periods.Num())
2983   Объявляет — FTimeValue NewDuration = EndsAt - (GetAnchorTime() + Periods[0]->GetStart());
2984   Вызывает MPDRoot->SetMediaPresentationDuration(NewDuration)
```

<a id="sym-444967"></a>

## Electra::FManifestDASHInternal::PrepareDefaultStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2990 · function

```
void Electra::FManifestDASHInternal::PrepareDefaultStartTime()
```

AST · строки 2990–2995

```
2992 Объявляет — FTimeRange PlaybackRange = GetPlayTimesFromURI(IManifest::EPlaybackRangeType::TemporaryPlaystartRange);
2993 Записывает в DefaultStartTime значение PlaybackRange.Start
2994 Записывает в DefaultEndTime значение PlaybackRange.End
```

<a id="sym-444968"></a>

## Electra::FManifestDASHInternal::GetPlayTimesFromURI

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 2998 · function

```
FTimeRange Electra::FManifestDASHInternal::GetPlayTimesFromURI(IManifest::EPlaybackRangeType InRangeType) const
```

AST · строки 2998–3149

```
3000 Объявляет — FTimeRange FromTo;
3003 Объявляет — FString Time, PeriodID;
3004 Цикл — for(int32 i=0,iMax=URLFragmentComponents.Num(); i<iMax; ++i)
3006   Если (InRangeType == IManifest::EPlaybackRangeType::TemporaryPlaystartRange)
3008     Если (URLFragmentComponents[i].Name.Equals(TEXT("t")))
3010       Записывает в Time значение URLFragmentComponents[i].Value
3012     Иначе
3012       Если (URLFragmentComponents[i].Name.Equals(TEXT("period")))
3014         Записывает в PeriodID значение URLFragmentComponents[i].Value
3017   Иначе
3017     Если (InRangeType == IManifest::EPlaybackRangeType::LockedPlaybackRange)
3019       Если (URLFragmentComponents[i].Name.Equals(TEXT("r")))
3021         Записывает в Time значение URLFragmentComponents[i].Value
3025 Если (Time.IsEmpty() && PeriodID.IsEmpty())
3027   Возвращает FromTo
3030 Объявляет — FTimeRange AvailableTimeRange = GetTotalTimeRange();
3032 Объявляет — TArray<FString> TimeRange;
3033 Объявляет — const TCHAR* const TimeDelimiter = TEXT(",");
3034 Если (Time.StartsWith(TEXT("posix")))
3036   Вызывает Time.RightChopInline(6)
3037   Вызывает Time.ParseIntoArray(TimeRange, TimeDelimiter, false)
3038   Объявляет — FTimeValue Now = PlayerSessionServices->GetSynchronizedUTCTime()->GetTime();
3039   Если (TimeRange.Num() && !TimeRange[0].IsEmpty())
3042     Если (TimeRange[0].Equals(TEXT("now")))
3046       Если (EpicEventType == EEpicEventType::Static)
3048         Записывает в FromTo.Start значение Now
3050       Иначе
3056         Вызывает FromTo.Start.SetToInvalid()
3059     Иначе
3061       Объявляет — FTimeValue s;
3062       Если (UnixEpoch::ParseFloatString(s, *TimeRange[0]))
3064         Записывает в FromTo.Start значение s
3068   Если (TimeRange.Num() > 1 && !TimeRange[1].IsEmpty())
3070     Если (TimeRange[1].Equals(TEXT("now")))
3072       Записывает в FromTo.End значение Now
3074     Иначе
3076       Объявляет — FTimeValue e;
3077       Если (UnixEpoch::ParseFloatString(e, *TimeRange[1]))
3079         Записывает в FromTo.End значение e
3084 Иначе
3086   Объявляет — FTimeValue PeriodStart;
3088   Если (PeriodID.IsEmpty())
3090     Записывает в PeriodStart значение Periods[0]->GetStart()
3092   Иначе
3095     Цикл — for(int32 i=0; i<Periods.Num(); ++i)
3097       Если (Periods[i]->GetID().Equals(PeriodID))
3099         Записывает в PeriodStart значение Periods[i]->GetStart()
3100         Выходит из ближайшего цикла или switch — break;
3104     Если (!FromTo.Start.IsValid())
3106       Записывает в PeriodStart значение Periods[0]->GetStart()
3110   Обновляет PeriodStart операцией += с GetAnchorTime()
3111   Записывает в FromTo.Start значение PeriodStart
3113   Если (!Time.IsEmpty())
3115     Объявляет — FTimeValue Offset;
3117     Вызывает Time.ParseIntoArray(TimeRange, TimeDelimiter, false)
3118     Если (TimeRange.Num() && !TimeRange[0].IsEmpty())
3120       Если (RFC2326::ParseNPTTime(Offset, TimeRange[0]))
3122         Записывает в FromTo.Start значение PeriodStart + Offset
3125     Если (TimeRange.Num() > 1 && !TimeRange[1].IsEmpty())
3127       Если (RFC2326::ParseNPTTime(Offset, TimeRange[1]))
3129         Записывает в FromTo.End значение PeriodStart + Offset
3135 Если (FromTo.Start.IsValid())
3137   Если (AvailableTimeRange.Start.IsValid() && FromTo.Start < AvailableTimeRange.Start)
3139     Записывает в FromTo.Start значение AvailableTimeRange.Start
3148 Возвращает FromTo
```

<a id="sym-444969"></a>

## Electra::FManifestDASHInternal::GetDefaultStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 3151 · function

```
FTimeValue Electra::FManifestDASHInternal::GetDefaultStartTime() const
```

AST · строки 3151–3154

```
3153 Возвращает DefaultStartTime
```

<a id="sym-444970"></a>

## Electra::FManifestDASHInternal::ClearDefaultStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 3156 · function

```
void Electra::FManifestDASHInternal::ClearDefaultStartTime()
```

Передаёт управление DefaultStartTime.SetToInvalid без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3156–3159

```
3158 Вызывает DefaultStartTime.SetToInvalid()
```

<a id="sym-444971"></a>

## Electra::FManifestDASHInternal::GetDefaultEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 3161 · function

```
FTimeValue Electra::FManifestDASHInternal::GetDefaultEndTime() const
```

AST · строки 3161–3164

```
3163 Возвращает DefaultEndTime
```

<a id="sym-444972"></a>

## Electra::FManifestDASHInternal::ClearDefaultEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.cpp, строка 3166 · function

```
void Electra::FManifestDASHInternal::ClearDefaultEndTime()
```

Передаёт управление DefaultEndTime.SetToInvalid без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3166–3169

```
3168 Вызывает DefaultEndTime.SetToInvalid()
```

<a id="sym-444973"></a>

## Electra::IManifestBuilderDASH::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.h, строка 21 · prototype

```
IManifestBuilderDASH * Electra::IManifestBuilderDASH::Create(IPlayerSessionServices * PlayerSessionServices)
```

[Разбор связанной реализации](symbols-0445.md#sym-444931)

<a id="sym-444974"></a>

## Electra::IManifestBuilderDASH::~IManifestBuilderDASH

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.h, строка 23 · prototype

```
Electra::IManifestBuilderDASH::~IManifestBuilderDASH()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-444975"></a>

## Electra::IManifestBuilderDASH::BuildFromMPD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestBuilderDASH.h, строка 36 · prototype

```
FErrorDetail Electra::IManifestBuilderDASH::BuildFromMPD(TSharedPtrTS<FManifestDASHInternal> & OutMPD,TCHAR * InOutMPDXML,const FString & EffectiveURL,const FString & ETag,const TArray<FElectraHTTPStreamHeader> & InResponseHeaders)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-444976"></a>

## Electra::DashUtils::GETPLAYEROPTION

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 55 · prototype

```
Electra::DashUtils::GETPLAYEROPTION(FString,SafeGetFString)
```

[Одноимённые определения макроса](macros.md#macro-581)

<a id="sym-444977"></a>

## Electra::DashUtils::GETPLAYEROPTION

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 56 · prototype

```
Electra::DashUtils::GETPLAYEROPTION(double,SafeGetDouble)
```

[Одноимённые определения макроса](macros.md#macro-581)

<a id="sym-444978"></a>

## Electra::DashUtils::GETPLAYEROPTION

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 57 · prototype

```
Electra::DashUtils::GETPLAYEROPTION(int64,SafeGetInt64)
```

[Одноимённые определения макроса](macros.md#macro-581)

<a id="sym-444979"></a>

## Electra::DashUtils::GETPLAYEROPTION

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 58 · prototype

```
Electra::DashUtils::GETPLAYEROPTION(bool,SafeGetBool)
```

[Одноимённые определения макроса](macros.md#macro-581)

<a id="sym-444980"></a>

## Electra::DashUtils::GETPLAYEROPTION

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 59 · prototype

```
Electra::DashUtils::GETPLAYEROPTION(FTimeValue,SafeGetTimeValue)
```

[Одноимённые определения макроса](macros.md#macro-581)

<a id="sym-444981"></a>

## Electra::DashUtils::FMatroskaParserDataReader::~FMatroskaParserDataReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 66 · function

```
Electra::DashUtils::FMatroskaParserDataReader::~FMatroskaParserDataReader()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-444982"></a>

## Electra::DashUtils::FMatroskaParserDataReader::FMatroskaParserDataReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 68 · function

```
Electra::DashUtils::FMatroskaParserDataReader::FMatroskaParserDataReader(TSharedPtrTS<FMPDLoadRequestDASH> InLoadReq)
```

AST · строки 68–70

```
69 Инициализирует — : LoadRequest(MoveTemp(InLoadReq))
70 Пустое тело функции.
```

<a id="sym-444983"></a>

## Electra::DashUtils::FMatroskaParserDataReader::ReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 72 · function

```
int64 Electra::DashUtils::FMatroskaParserDataReader::ReadData(void * InDestinationBuffer,int64 InNumBytesToRead,int64 InFromOffset)
```

AST · строки 72–81

```
74 Объявляет — int64 nr = -1;
75 Если (LoadChunk(InNumBytesToRead, InFromOffset) && ResponseBuffer.IsValid())
77   Записывает в nr значение ResponseBuffer->GetLinearReadSize()
78   Вызывает FMemory::Memcpy(InDestinationBuffer, ResponseBuffer->GetLinearReadData(), nr)
80 Возвращает nr
```

<a id="sym-444984"></a>

## Electra::DashUtils::FMatroskaParserDataReader::GetCurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 83 · function

```
int64 Electra::DashUtils::FMatroskaParserDataReader::GetCurrentOffset() const
```

AST · строки 83–84

```
84 Вызывает check(!"should not be called!")
84 Возвращает -1
```

<a id="sym-444985"></a>

## Electra::DashUtils::FMatroskaParserDataReader::GetTotalSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 85 · function

```
int64 Electra::DashUtils::FMatroskaParserDataReader::GetTotalSize() const
```

AST · строки 85–86

```
86 Возвращает FileSize
```

<a id="sym-444986"></a>

## Electra::DashUtils::FMatroskaParserDataReader::HasReadBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 87 · function

```
bool Electra::DashUtils::FMatroskaParserDataReader::HasReadBeenAborted() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–88

```
88 Возвращает false
```

<a id="sym-444987"></a>

## Electra::DashUtils::FMatroskaParserDataReader::HasReachedEOF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 89 · function

```
bool Electra::DashUtils::FMatroskaParserDataReader::HasReachedEOF() const
```

AST · строки 89–90

```
90 Вызывает check(!"this should not be called")
90 Возвращает false
```

<a id="sym-444988"></a>

## Electra::DashUtils::FMatroskaParserDataReader::LoadChunk

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 93 · function

```
bool Electra::DashUtils::FMatroskaParserDataReader::LoadChunk(int64 InNumBytesToRead,int64 InFromOffset)
```

AST · строки 93–133

```
95 Объявляет — auto Matches = [this](const TSharedPtrTS<FMPDLoadRequestDASH>& lr, int64 NumBytesToRead, int64 FromOffset) -> bool { if (lr.IsValid()) { ElectraHTTPStream::FHttpRange crh; const HTTP::FConnectionInfo* ci = lr->GetConnectionInfo(); if (ci && crh.ParseFromContentRangeResponse(ci->ContentRangeHeader)) { if (FromOffset >= crh.GetStart() && FromOffset <= crh.GetEndIncluding()) { FileSize = FileSize < 0 ? crh.GetDocumentSize() : FileSize; ResponseBuffer = lr->Request->GetResponseBuffer(); return true; } } } return false; };
114 Вызывает ResponseBuffer.Reset()
115 Если (LoadRequest.IsValid())
117   Если (Matches(LoadRequest, InNumBytesToRead, InFromOffset))
119     Возвращает true
121   Иначе
123     Перебор — for(auto &Chained : LoadRequest->CompletedRequestChain)
125       Если (Matches(Chained, InNumBytesToRead, InFromOffset))
127         Возвращает true
132 Возвращает false
```

<a id="sym-444989"></a>

## Electra::DashUtils::FMatroskaParserDataReader::LoadChunk::__anonae37abf10102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 96 · function

```
bool Electra::DashUtils::FMatroskaParserDataReader::LoadChunk::__anonae37abf10102(const TSharedPtrTS<FMPDLoadRequestDASH>& lr, int64 NumBytesToRead, int64 FromOffset)
```

Лямбда AST · строки 96–112

```
95 Захват лямбды — [this]
97 Если (lr.IsValid())
99   Объявляет — ElectraHTTPStream::FHttpRange crh;
100   Объявляет — const HTTP::FConnectionInfo* ci = lr->GetConnectionInfo();
101   Если (ci && crh.ParseFromContentRangeResponse(ci->ContentRangeHeader))
103     Если (FromOffset >= crh.GetStart() && FromOffset <= crh.GetEndIncluding())
105       Записывает в FileSize значение FileSize < 0 ? crh.GetDocumentSize() : FileSize
106       Записывает в ResponseBuffer значение lr->Request->GetResponseBuffer()
107       Возвращает true
111 Возвращает false
```

<a id="sym-444990"></a>

## Electra::FDASHPlayPeriod::FDASHPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 150 · function

```
Electra::FDASHPlayPeriod::FDASHPlayPeriod(IPlayerSessionServices * InPlayerSessionServices,const FString & SelectedPeriodID)
```

AST · строки 150–154

```
151 Инициализирует — : PlayerSessionServices(InPlayerSessionServices) , PeriodID(SelectedPeriodID)
153 Пустое тело функции.
```

<a id="sym-444991"></a>

## Electra::FDASHPlayPeriod::~FDASHPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 156 · function

```
Electra::FDASHPlayPeriod::~FDASHPlayPeriod()
```

AST · строки 156–162

```
158 Если (DrmClient.IsValid())
160   Вызывает DrmClient->UnregisterEventListener(PlayerSessionServices->GetDRMManager())
```

<a id="sym-444992"></a>

## Electra::FDASHPlayPeriod::SetStreamPreferences

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 167 · prototype

```
void Electra::FDASHPlayPeriod::SetStreamPreferences(EStreamType ForStreamType,const FStreamSelectionAttributes & StreamAttributes)
```

[Разбор связанной реализации](symbols-0446.md#sym-445065)

Комментарий исходника

```
----------------------------------------------
Methods from IManifest::IPlayPeriod
```

<a id="sym-444993"></a>

## Electra::FDASHPlayPeriod::GetReadyState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 168 · prototype

```
EReadyState Electra::FDASHPlayPeriod::GetReadyState()
```

[Разбор связанной реализации](symbols-0446.md#sym-445066)

<a id="sym-444994"></a>

## Electra::FDASHPlayPeriod::Load

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 169 · prototype

```
void Electra::FDASHPlayPeriod::Load()
```

[Разбор связанной реализации](symbols-0446.md#sym-445073)

<a id="sym-444995"></a>

## Electra::FDASHPlayPeriod::PrepareForPlay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 170 · prototype

```
void Electra::FDASHPlayPeriod::PrepareForPlay()
```

[Разбор связанной реализации](symbols-0446.md#sym-445074)

<a id="sym-444996"></a>

## Electra::FDASHPlayPeriod::GetDefaultStartingBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 171 · prototype

```
int64 Electra::FDASHPlayPeriod::GetDefaultStartingBitrate() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445072)

<a id="sym-444997"></a>

## Electra::FDASHPlayPeriod::GetSelectedStreamBufferSourceInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 172 · prototype

```
TSharedPtrTS<FBufferSourceInfo> Electra::FDASHPlayPeriod::GetSelectedStreamBufferSourceInfo(EStreamType StreamType)
```

[Разбор связанной реализации](symbols-0446.md#sym-445075)

<a id="sym-444998"></a>

## Electra::FDASHPlayPeriod::GetSelectedAdaptationSetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 173 · prototype

```
FString Electra::FDASHPlayPeriod::GetSelectedAdaptationSetID(EStreamType StreamType)
```

[Разбор связанной реализации](symbols-0446.md#sym-445076)

<a id="sym-444999"></a>

## Electra::FDASHPlayPeriod::ChangeTrackStreamPreference

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 174 · prototype

```
ETrackChangeResult Electra::FDASHPlayPeriod::ChangeTrackStreamPreference(EStreamType ForStreamType,const FStreamSelectionAttributes & StreamAttributes)
```

[Разбор связанной реализации](symbols-0446.md#sym-445077)

<a id="sym-445000"></a>

## Electra::FDASHPlayPeriod::GetMediaAsset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 175 · prototype

```
TSharedPtrTS<ITimelineMediaAsset> Electra::FDASHPlayPeriod::GetMediaAsset() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445079)


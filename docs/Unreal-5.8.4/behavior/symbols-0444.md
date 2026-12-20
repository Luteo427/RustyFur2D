# Записи 443001–444000

[По модулям](README.md) · [Предыдущий том](symbols-0443.md) · [Следующий том](symbols-0445.md)

<a id="sym-443001"></a>

## Electra::FABRLiveStream::SetForcedNextBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 49 · prototype

```
void Electra::FABRLiveStream::SetForcedNextBandwidth(int64 bitsPerSecond,double minBufferTimeBeforePlayback)
```

[Разбор связанной реализации](symbols-0444.md#sym-443047)

<a id="sym-443002"></a>

## Electra::FABRLiveStream::GetLastBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 50 · prototype

```
int64 Electra::FABRLiveStream::GetLastBandwidth()
```

[Разбор связанной реализации](symbols-0444.md#sym-443048)

<a id="sym-443003"></a>

## Electra::FABRLiveStream::GetAverageBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 51 · prototype

```
int64 Electra::FABRLiveStream::GetAverageBandwidth()
```

[Разбор связанной реализации](symbols-0444.md#sym-443049)

<a id="sym-443004"></a>

## Electra::FABRLiveStream::GetAverageThroughput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 52 · prototype

```
int64 Electra::FABRLiveStream::GetAverageThroughput()
```

[Разбор связанной реализации](symbols-0444.md#sym-443050)

<a id="sym-443005"></a>

## Electra::FABRLiveStream::GetAverageLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 53 · prototype

```
double Electra::FABRLiveStream::GetAverageLatency()
```

[Разбор связанной реализации](symbols-0444.md#sym-443051)

<a id="sym-443006"></a>

## Electra::FABRLiveStream::PrepareStreamCandidateList

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 55 · prototype

```
void Electra::FABRLiveStream::PrepareStreamCandidateList(TArray<TSharedPtrTS<FABRStreamInformation>> & OutCandidates,EStreamType StreamType,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const FTimeValue & TimeNow)
```

[Разбор связанной реализации](symbols-0444.md#sym-443052)

<a id="sym-443007"></a>

## Electra::FABRLiveStream::EvaluateForError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 56 · prototype

```
IAdaptiveStreamSelector::ESegmentAction Electra::FABRLiveStream::EvaluateForError(TArray<TSharedPtrTS<FABRStreamInformation>> & InOutCandidates,EStreamType StreamType,FTimeValue & OutDelay,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const TSharedPtrTS<const IStreamSegment> & CurrentSegment,const FTimeValue & TimeNow)
```

[Разбор связанной реализации](symbols-0444.md#sym-443053)

<a id="sym-443008"></a>

## Electra::FABRLiveStream::EvaluateForQuality

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 57 · prototype

```
IAdaptiveStreamSelector::ESegmentAction Electra::FABRLiveStream::EvaluateForQuality(TArray<TSharedPtrTS<FABRStreamInformation>> & InOutCandidates,EStreamType StreamType,FTimeValue & OutDelay,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const TSharedPtrTS<const IStreamSegment> & CurrentSegment,const FTimeValue & TimeNow)
```

[Разбор связанной реализации](symbols-0444.md#sym-443054)

<a id="sym-443009"></a>

## Electra::FABRLiveStream::PerformSelection

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 58 · prototype

```
IAdaptiveStreamSelector::ESegmentAction Electra::FABRLiveStream::PerformSelection(const TArray<TSharedPtrTS<FABRStreamInformation>> & InCandidates,EStreamType StreamType,FTimeValue & OutDelay,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const TSharedPtrTS<const IStreamSegment> & CurrentSegment,const FTimeValue & TimeNow)
```

[Разбор связанной реализации](symbols-0444.md#sym-443055)

<a id="sym-443010"></a>

## Electra::FABRLiveStream::FLatencyConfiguration::FLatencyConfiguration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 63 · function

```
Electra::FABRLiveStream::FLatencyConfiguration::FLatencyConfiguration()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–64

```
64 Вызывает Reset()
```

<a id="sym-443011"></a>

## Electra::FABRLiveStream::FLatencyConfiguration::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 65 · function

```
void Electra::FABRLiveStream::FLatencyConfiguration::Reset()
```

AST · строки 65–73

```
68 Записывает в TargetLatency значение 6.0
69 Записывает в MinLatency значение 2.0
70 Записывает в MaxLatency значение 12.0
71 Записывает в MinPlayRate значение 0.9
72 Записывает в MaxPlayRate значение 1.2
```

<a id="sym-443012"></a>

## Electra::FABRLiveStream::FQualityMetrics::FQualityMetrics

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 105 · function

```
Electra::FABRLiveStream::FQualityMetrics::FQualityMetrics()
```

AST · строки 105–109

```
107 Вызывает AverageKbps.Resize(5)
108 Вызывает Reset()
```

<a id="sym-443013"></a>

## Electra::FABRLiveStream::FQualityMetrics::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 110 · function

```
void Electra::FABRLiveStream::FQualityMetrics::Reset()
```

AST · строки 110–119

```
112 Вызывает AverageKbps.Reset()
113 Записывает в SelectedAtRatio значение 0.0
114 Записывает в SelectedAtTime значение 0.0
115 Записывает в DeselectedAtTime значение 0.0
116 Записывает в DeselectReason значение EDeselectReason::None
117 Записывает в LastEvaluationCount значение 0
118 Записывает в TickleCount значение 0
```

<a id="sym-443014"></a>

## Electra::FABRLiveStream::FStreamWorkVars::FStreamWorkVars

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 161 · function

```
Electra::FABRLiveStream::FStreamWorkVars::FStreamWorkVars()
```

AST · строки 161–169

```
163 Объявляет — const int32 HistorySize = 3;
164 Вызывает AverageBandwidth.Resize(HistorySize)
165 Вызывает AverageThroughput.Resize(HistorySize)
166 Объявляет — const int32 LatencyHistorySize = 5;
167 Вызывает AverageLatency.Resize(LatencyHistorySize)
168 Вызывает Reset()
```

<a id="sym-443015"></a>

## Electra::FABRLiveStream::FStreamWorkVars::ClearForNextDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 171 · function

```
void Electra::FABRLiveStream::FStreamWorkVars::ClearForNextDownload()
```

AST · строки 171–182

```
173 Записывает в BufferContentDurationAtSegmentStart значение -1.0
174 Записывает в ExpectedNetworkLatency значение -1.0
175 Записывает в QualityIndexDownloading значение 0
176 Записывает в BitrateDownloading значение 0
177 Записывает в Decision значение EDecision::AllGood
178 Записывает в bSufferedRebuffering значение false
179 Записывает в bRebufferingPenaltyApplied значение false
180 Записывает в bWentIntoOvertime значение false
181 Вызывает StreamReaderDecision.Reset()
```

<a id="sym-443016"></a>

## Electra::FABRLiveStream::FStreamWorkVars::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 183 · function

```
void Electra::FABRLiveStream::FStreamWorkVars::Reset()
```

AST · строки 183–197

```
185 Вызывает ClearForNextDownload()
186 Вызывает AverageSegmentDuration.SetToInvalid()
187 Записывает в HighestQualityStreamBitrate значение 0
188 Записывает в LowestQualityStreamBitrate значение 0
189 Записывает в NumQualities значение 0
190 Записывает в NumConsecutiveSegmentErrors значение 0
191 Вызывает SegmentDownloadHistory.Clear()
192 Записывает в OverDownloadTimeTotal значение 0.0
193 Вызывает QualityMetrics.Empty()
194 Записывает в EvaluationCount значение 0
195 Записывает в NumSegmentsRebuffered значение 0
```

<a id="sym-443017"></a>

## Electra::FABRLiveStream::FStreamWorkVars::ApplyRebufferingPenalty

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 199 · function

```
void Electra::FABRLiveStream::FStreamWorkVars::ApplyRebufferingPenalty(const TArray<TSharedPtrTS<FABRStreamInformation>> & InCandidates,int32 NumLevelsToDrop)
```

AST · строки 199–213

```
202 Объявляет — FScopeLock lock(&Lock);
203 Если (!bRebufferingPenaltyApplied)
205   Записывает в bRebufferingPenaltyApplied значение true
206   Объявляет — int32 DropQDownBitrate = QualityIndexDownloading >= NumLevelsToDrop ? InCandidates[QualityIndexDownloading - NumLevelsToDrop]->Bitrate : BitrateDownloading;
207   Вызывает AverageThroughput.Reset()
208   Вызывает AverageBandwidth.Reset()
209   Объявляет — int64 nv = Utils::Min(BitrateDownloading / 2, DropQDownBitrate);
210   Вызывает AverageThroughput.AddValue(nv)
211   Вызывает AverageBandwidth.AddValue(nv)
```

<a id="sym-443018"></a>

## Electra::FABRLiveStream::FLatencyExceededVars::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 255 · function

```
void Electra::FABRLiveStream::FLatencyExceededVars::Reset()
```

Выполняет присваивание bLiveSeekRequestIssued из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 255–258

```
257 Записывает в bLiveSeekRequestIssued значение false
```

<a id="sym-443019"></a>

## Electra::FABRLiveStream::PrepareLatencyConfiguration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 262 · prototype

```
void Electra::FABRLiveStream::PrepareLatencyConfiguration()
```

[Разбор связанной реализации](symbols-0444.md#sym-443035)

<a id="sym-443020"></a>

## Electra::FABRLiveStream::GetQualityIndexForBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 264 · function

```
int32 Electra::FABRLiveStream::GetQualityIndexForBitrate(EStreamType InStreamType,int32 InForBitrate)
```

AST · строки 264–269

```
266 Объявляет — const TArray<TSharedPtrTS<FABRStreamInformation>>& StreamInfos = Info->GetStreamInformations(InStreamType);
267 Объявляет — const TSharedPtrTS<FABRStreamInformation>* Stream = StreamInfos.FindByPredicate([InForBitrate](const TSharedPtrTS<FABRStreamInformation>& InInfo) { return InForBitrate == InInfo->Bitrate;} );
268 Возвращает Stream ? (*Stream)->QualityIndex : -1
```

<a id="sym-443021"></a>

## Electra::FABRLiveStream::GetQualityIndexForBitrate::__anon7b5beaab0102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 267 · function

```
Electra::FABRLiveStream::GetQualityIndexForBitrate::__anon7b5beaab0102(const TSharedPtrTS<FABRStreamInformation>& InInfo)
```

Лямбда AST · строки 267–267

```
267 Захват лямбды — [InForBitrate]
267 Возвращает InForBitrate == InInfo->Bitrate
```

<a id="sym-443022"></a>

## Electra::FABRLiveStream::GetStreamInfoForQualityIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 271 · function

```
TSharedPtrTS<FABRStreamInformation> Electra::FABRLiveStream::GetStreamInfoForQualityIndex(EStreamType InStreamType,int32 InQualityIndex)
```

AST · строки 271–276

```
273 Объявляет — const TArray<TSharedPtrTS<FABRStreamInformation>>& StreamInfos = Info->GetStreamInformations(InStreamType);
274 Объявляет — const TSharedPtrTS<FABRStreamInformation>* Stream = StreamInfos.FindByPredicate([InQualityIndex](const TSharedPtrTS<FABRStreamInformation>& InInfo) { return InQualityIndex == InInfo->QualityIndex;} );
275 Возвращает Stream ? (*Stream) : nullptr
```

<a id="sym-443023"></a>

## Electra::FABRLiveStream::GetStreamInfoForQualityIndex::__anon7b5beaab0202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 274 · function

```
Electra::FABRLiveStream::GetStreamInfoForQualityIndex::__anon7b5beaab0202(const TSharedPtrTS<FABRStreamInformation>& InInfo)
```

Лямбда AST · строки 274–274

```
274 Захват лямбды — [InQualityIndex]
274 Возвращает InQualityIndex == InInfo->QualityIndex
```

<a id="sym-443024"></a>

## Electra::FABRLiveStream::GetPlayablePlayerDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 278 · function

```
double Electra::FABRLiveStream::GetPlayablePlayerDuration(bool & bEOS,EStreamType InStreamType)
```

AST · строки 278–284

```
280 Объявляет — IPlayerABRLiveControl::FABRBufferStats bs;
281 Вызывает Info->ABRGetStreamBufferStats(bs, InStreamType)
282 Записывает в bEOS значение bs.bReachedEnd || bs.bEndOfTrack
283 Возвращает bs.PlayableContentDuration.GetAsSeconds()
```

<a id="sym-443025"></a>

## Electra::FABRLiveStream::HasStableBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 286 · prototype

```
bool Electra::FABRLiveStream::HasStableBuffer(int32 & OutGain,int32 & OutTrend,EStreamType InStreamType,double ExtraContentDuration)
```

[Разбор связанной реализации](symbols-0444.md#sym-443057)

<a id="sym-443026"></a>

## Electra::FABRLiveStream::GetPrimaryStreamType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 288 · function

```
EStreamType Electra::FABRLiveStream::GetPrimaryStreamType() const
```

Выбирает возвращаемое выражение по условию VideoWorkVars.HighestQualityStreamBitrate. При истинном условии вычисляется EStreamType::Video, при ложном — EStreamType::Audio.

AST · строки 288–291

```
290 Возвращает VideoWorkVars.HighestQualityStreamBitrate ? EStreamType::Video : EStreamType::Audio
```

<a id="sym-443027"></a>

## Electra::FABRLiveStream::GetWorkVars

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 293 · function

```
FStreamWorkVars * Electra::FABRLiveStream::GetWorkVars(EStreamType ForStreamType)
```

AST · строки 293–296

```
295 Возвращает ForStreamType == EStreamType::Video ? &VideoWorkVars : ForStreamType == EStreamType::Audio ? &AudioWorkVars : nullptr
```

<a id="sym-443028"></a>

## Electra::FABRLiveStream::GetFilenameFromURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 298 · function

```
FString Electra::FABRLiveStream::GetFilenameFromURL(const FString & InURL)
```

AST · строки 298–303

```
300 Объявляет — FURL_RFC3986 UrlParser;
301 Вызывает UrlParser.Parse(InURL)
302 Возвращает UrlParser.GetLastPathComponent()
```

<a id="sym-443029"></a>

## Electra::FABRLiveStream::ApplyRebufferingPenalty

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 305 · prototype

```
void Electra::FABRLiveStream::ApplyRebufferingPenalty()
```

[Разбор связанной реализации](symbols-0444.md#sym-443037)

<a id="sym-443030"></a>

## Electra::FABRLiveStream::CalculateCatchupPlayRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 307 · prototype

```
double Electra::FABRLiveStream::CalculateCatchupPlayRate(const FLatencyConfiguration & InCfg,double Distance)
```

[Разбор связанной реализации](symbols-0444.md#sym-443062)

<a id="sym-443031"></a>

## Electra::FABRLiveStream::SetRenderRateScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 308 · prototype

```
void Electra::FABRLiveStream::SetRenderRateScale(double InNewRate)
```

[Разбор связанной реализации](symbols-0444.md#sym-443061)

<a id="sym-443032"></a>

## Electra::IABRLiveStream::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 385 · function

```
IABRLiveStream * Electra::IABRLiveStream::Create(IABRInfoInterface * InInfo,EMediaFormatType InFormatType,EABRPresentationType InPresentationType)
```

AST · строки 385–388

```
387 Возвращает new FABRLiveStream(InInfo, InFormatType, InPresentationType)
```

<a id="sym-443033"></a>

## Electra::FABRLiveStream::FABRLiveStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 395 · function

```
Electra::FABRLiveStream::FABRLiveStream(IABRInfoInterface * InInfo,EMediaFormatType InFormatType,EABRPresentationType InPresentationType)
```

AST · строки 395–414

```
396 Инициализирует — : Info(InInfo) , FormatType(InFormatType) , PresentationType(InPresentationType)
400 Записывает в bRebufferingJustResumesLoading значение Info->GetOptionValue(OptionRebufferingContinuesLoading).SafeGetBool(false)
401 Если (Info->HaveOptionValue(ABR::OptionKeyABR_CDNSegmentDenyHTTPStatus))
403   Вызывает HTTPStatusCodeToDenyStream.Set((int32) Info->GetOptionValue(ABR::OptionKeyABR_CDNSegmentDenyHTTPStatus).SafeGetInt64(-1))
405 Вызывает PrepareLatencyConfiguration()
407 Объявляет — FTimeRange RenderRange = Info->ABRGetSupportedRenderRateScale();
408 Записывает в bEmergencyBufferSlowdownPossible значение RenderRange.IsValid() && RenderRange.Start.GetAsSeconds() <= LatencyConfig.LowBufferMinMinPlayRate
410 Записывает в bIsBuffering значение false
411 Записывает в bIsSeeking значение false
412 Записывает в bIsPaused значение Info->ABRGetPlaySpeed() == FTimeValue::GetZero()
413 Записывает в bFalloffDetected значение false
```

<a id="sym-443034"></a>

## Electra::FABRLiveStream::~FABRLiveStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 416 · function

```
Electra::FABRLiveStream::~FABRLiveStream()
```

AST · строки 416–418

```
417 Пустое тело функции.
```

<a id="sym-443035"></a>

## Electra::FABRLiveStream::PrepareLatencyConfiguration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 420 · function

```
void Electra::FABRLiveStream::PrepareLatencyConfiguration()
```

AST · строки 420–448

```
422 Объявляет — TSharedPtrTS<const FLowLatencyDescriptor> lld = Info->ABRGetLowLatencyDescriptor();
423 Объявляет — double TargetLatency = Info->ABRGetDesiredLiveEdgeLatency().GetAsSeconds();
424 Объявляет — FTimeRange TimelineRange = Info->ABRGetTimeline();
426 Объявляет — FScopeLock lock(&Lock);
427 Вызывает LatencyConfig.Reset()
428 Записывает в LatencyConfig.TargetLatency значение TargetLatency
434 Если (TargetLatency * 2.0 > LatencyConfig.MaxLatency)
436   Записывает в LatencyConfig.MaxLatency значение TargetLatency * 2.0
438 Если (lld.IsValid())
440   Записывает в LatencyConfig.MinLatency значение lld->GetLatencyMin().IsValid() ? lld->GetLatencyMin().GetAsSeconds() : LatencyConfig.TargetLatency
441   Записывает в LatencyConfig.MaxLatency значение lld->GetLatencyMax().IsValid() ? lld->GetLatencyMax().GetAsSeconds() : LatencyConfig.MaxLatency
442   Записывает в LatencyConfig.MinPlayRate значение lld->GetPlayrateMin().IsValid() ? lld->GetPlayrateMin().GetAsSeconds() : LatencyConfig.MinPlayRate
443   Записывает в LatencyConfig.MaxPlayRate значение lld->GetPlayrateMax().IsValid() ? lld->GetPlayrateMax().GetAsSeconds() : LatencyConfig.MaxPlayRate
445 Ветка препроцессора — #ifdef ENABLE_LATENCY_OVERRIDE_CVAR
446   Вызывает AsyncTask(ENamedThreads::GameThread, [=]() {(*CVarElectraTL).Set(*LexToString(TargetLatency), EConsoleVariableFlags::ECVF_SetByCode);})
```

<a id="sym-443036"></a>

## Electra::FABRLiveStream::PrepareLatencyConfiguration::__anon7b5beaab0302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 446 · function

```
Electra::FABRLiveStream::PrepareLatencyConfiguration::__anon7b5beaab0302()
```

Лямбда AST · строки 446–446

```
446 Захват лямбды — [=]
446 Вызывает (*CVarElectraTL).Set(*LexToString(TargetLatency), EConsoleVariableFlags::ECVF_SetByCode)
```

<a id="sym-443037"></a>

## Electra::FABRLiveStream::ApplyRebufferingPenalty

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 451 · function

```
void Electra::FABRLiveStream::ApplyRebufferingPenalty()
```

AST · строки 451–460

```
453 Объявляет — const TArray<TSharedPtrTS<FABRStreamInformation>>& Candidates = Info->GetStreamInformations(GetPrimaryStreamType());
454 Объявляет — FStreamWorkVars* WorkVars = GetWorkVars(GetPrimaryStreamType());
455 Если (WorkVars)
457   Вызывает WorkVars->ApplyRebufferingPenalty(Candidates, NumQualityLevelDropsWhenAborting)
```

<a id="sym-443038"></a>

## Electra::FABRLiveStream::ReportDownloadProgress

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 463 · function

```
FABRDownloadProgressDecision Electra::FABRLiveStream::ReportDownloadProgress(const Metrics::FSegmentDownloadStats & SegmentDownloadStats)
```

AST · строки 463–639

```
465 Объявляет — FStreamWorkVars* WorkVars = GetWorkVars(SegmentDownloadStats.StreamType);
466 Если (WorkVars)
468   Объявляет — uint32 Flags = WorkVars->StreamReaderDecision.Flags;
470   Если (SegmentDownloadStats.SegmentType == Metrics::ESegmentType::Media)
472     Объявляет — bool bEOS = false;
473     Объявляет — const double playableSeconds = GetPlayablePlayerDuration(bEOS, SegmentDownloadStats.StreamType);
475     Объявляет — FScopeLock lock(&WorkVars->Lock);
477     Если (WorkVars->bIsLowLatencyEnabled)
480       Записывает в Flags значение FABRDownloadProgressDecision::EDecisionFlags::eABR_EmitPartialData
484       Объявляет — double CheckTime = Utils::Min(Utils::Max(SegmentDownloadStats.Duration * ConnectCheckTimeBySegmentDurationScale, WorkVars->ExpectedNetworkLatency), ConnectCheckTimeMin);
487       Если (WorkVars->SegmentDownloadHistory.Num() == 0)
489         Записывает в CheckTime значение SegmentDownloadStats.Duration
491       Если (SegmentDownloadStats.TimeToDownload > CheckTime)
493         Если (SegmentDownloadStats.TimeToFirstByte <= 0.0)
495           Объявляет — int32 QualityIndex = GetQualityIndexForBitrate(SegmentDownloadStats.StreamType, SegmentDownloadStats.Bitrate);
497           Если (QualityIndex > 0)
499             Вызывает Info->LogMessage(IInfoLog::ELevel::Verbose, FString::Printf(TEXT("Not connected to server after %.3fs for \"%s\""), SegmentDownloadStats.TimeToDownload, *GetFilenameFromURL(SegmentDownloadStats.URL.URL)))
500             Записывает в Flags значение FABRDownloadProgressDecision::EDecisionFlags::eABR_AbortDownload
501             Записывает в WorkVars->Decision значение FStreamWorkVars::EDecision::NotConnectedAbort
508       Записывает в CheckTime значение Utils::Min(SegmentDownloadStats.Duration * SlowdownAfterDownloadTimeBySegmentDurationScale, SegmentDownloadStats.Duration + SlowdownAfterDownloadCheckTimeMaxOverSegmentDuration)
509       Если (SegmentDownloadStats.TimeToDownload > CheckTime)
511         Записывает в WorkVars->bWentIntoOvertime значение true
515       Записывает в CheckTime значение Utils::Min(SegmentDownloadStats.Duration * AbortDownloadTimeBySegmentDurationScale, SegmentDownloadStats.Duration + AbortDownloadCheckTimeMaxOverSegmentDuration)
516       Если (SegmentDownloadStats.TimeToDownload > CheckTime)
518         Объявляет — const double missingDuration = SegmentDownloadStats.Duration - SegmentDownloadStats.DurationDelivered;
519         Объявляет — bool bCancel = missingDuration > playableSeconds || playableSeconds/missingDuration < 4.0 || playableSeconds < 0.5;
521         Если (bCancel)
523           Записывает в WorkVars->Decision значение FStreamWorkVars::EDecision::ConnectedAbort
524           Записывает в Flags значение FABRDownloadProgressDecision::EDecisionFlags::eABR_AbortDownload
525           Если (SegmentDownloadStats.DurationDelivered > 0.0)
527             Обновляет Flags операцией |= с FABRDownloadProgressDecision::EDecisionFlags::eABR_InsertFillerData
532     Иначе
534       Объявляет — double EstimatedTotalDownloadTime = SegmentDownloadStats.Duration;
536       Объявляет — const int32 QualityIndex = WorkVars->QualityIndexDownloading;
537       Объявляет — const bool bIsEmittingPartial = (Flags & FABRDownloadProgressDecision::EDecisionFlags::eABR_EmitPartialData) != 0;
541       Если (SegmentDownloadStats.NumBytesDownloaded > 0 && SegmentDownloadStats.ByteSize > 0)
543         Записывает в EstimatedTotalDownloadTime значение (SegmentDownloadStats.TimeToDownload / SegmentDownloadStats.NumBytesDownloaded) * SegmentDownloadStats.ByteSize
546       Иначе
546         Если (SegmentDownloadStats.DurationDownloaded > 0.0 && SegmentDownloadStats.Duration > 0.0)
548           Записывает в EstimatedTotalDownloadTime значение (SegmentDownloadStats.TimeToDownload / SegmentDownloadStats.DurationDownloaded) * SegmentDownloadStats.Duration
551       Объявляет — bool bCheck = !bIsBuffering && !bIsPaused;
553       Если (bCheck && QualityIndex > 0)
555         Если (SegmentDownloadStats.TimeToDownload > SegmentDownloadStats.Duration)
557           Если (!bIsEmittingPartial)
561             Если (EstimatedTotalDownloadTime > playableSeconds + SegmentDownloadStats.DurationDownloaded)
563               Записывает в Flags значение FABRDownloadProgressDecision::EDecisionFlags::eABR_AbortDownload
564               Записывает в WorkVars->Decision значение FStreamWorkVars::EDecision::ConnectedAbort
567           Иначе
571             Если (EstimatedTotalDownloadTime > playableSeconds)
573               Если (bEmergencyBufferSlowdownPossible)
575                 Записывает в WorkVars->bWentIntoOvertime значение true
577               Иначе
579                 Записывает в Flags значение FABRDownloadProgressDecision::EDecisionFlags::eABR_AbortDownload
580                 Обновляет Flags операцией |= с FABRDownloadProgressDecision::EDecisionFlags::eABR_InsertFillerData
581                 Записывает в WorkVars->Decision значение FStreamWorkVars::EDecision::ConnectedAbort
588         Если (!bIsEmittingPartial && (Flags & FABRDownloadProgressDecision::EDecisionFlags::eABR_AbortDownload) == 0)
590           Если (playableSeconds < EmitPartialDataNonLLBufferDurationBelow && SegmentDownloadStats.DurationDownloaded > 0.0 && SegmentDownloadStats.DurationDelivered == 0.0)
592             Обновляет Flags операцией |= с FABRDownloadProgressDecision::EDecisionFlags::eABR_EmitPartialData
599       Если (bIsBuffering && (Flags & FABRDownloadProgressDecision::EDecisionFlags::eABR_AbortDownload) == 0)
601         Объявляет — const double EstimatedDownloadTimeRemaining = EstimatedTotalDownloadTime - SegmentDownloadStats.TimeToDownload;
602         Если (SegmentDownloadStats.DurationDownloaded / SegmentDownloadStats.Duration > BufferingNonLLCompleteStableScaleBySegmentDuration && playableSeconds > EstimatedDownloadTimeRemaining)
605           Записывает в WorkVars->bBufferingWillCompleteOnTime значение true
608         Если (SegmentDownloadStats.DurationDownloaded > 0.0 && SegmentDownloadStats.DurationDelivered == 0.0)
610           Обновляет Flags операцией |= с FABRDownloadProgressDecision::EDecisionFlags::eABR_EmitPartialData
616     Если ((Flags & FABRDownloadProgressDecision::EDecisionFlags::eABR_AbortDownload) != 0)
618       Записывает в WorkVars->StreamReaderDecision.Reason значение FString::Printf(TEXT("Abort download of %s segment @ %d bps for time %.3f with %.3fs in buffer and %.3fs of %.3fs fetched after %.3fs.") , GetStreamTypeName(SegmentDownloadStats.StreamType) , SegmentDownloadStats.Bitrate , SegmentDownloadStats.PresentationTime , playableSeconds , SegmentDownloadStats.DurationDownloaded , SegmentDownloadStats.Duration , SegmentDownloadStats.TimeToDownload)
630   Записывает в WorkVars->StreamReaderDecision.Flags значение (FABRDownloadProgressDecision::EDecisionFlags) Flags
631   Возвращает WorkVars->StreamReaderDecision
633 Иначе
635   Объявляет — FABRDownloadProgressDecision Decision;
636   Записывает в Decision.Flags значение FABRDownloadProgressDecision::EDecisionFlags::eABR_EmitPartialData
637   Возвращает Decision
```

<a id="sym-443039"></a>

## Electra::FABRLiveStream::ReportDownloadEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 641 · function

```
void Electra::FABRLiveStream::ReportDownloadEnd(const Metrics::FSegmentDownloadStats & SegmentDownloadStats)
```

AST · строки 641–780

```
643 Если (SegmentDownloadStats.bWasSkipped)
645   Завершает вызов без значения
647 Иначе
647   Если (SegmentDownloadStats.bWasFalloffSegment)
649     Записывает в bFalloffDetected значение true
650     Завершает вызов без значения
653 Объявляет — FStreamWorkVars* WorkVars = GetWorkVars(SegmentDownloadStats.StreamType);
655 Если (WorkVars && SegmentDownloadStats.SegmentType == Metrics::ESegmentType::Media)
657   Объявляет — const int32 QualityIndex = GetQualityIndexForBitrate(SegmentDownloadStats.StreamType, SegmentDownloadStats.Bitrate);
658   Объявляет — int64 Throughput = -1;
660   Объявляет — FScopeLock lock(&WorkVars->Lock);
661   Если (!SegmentDownloadStats.bIsCachedResponse)
663     Если (WorkVars->bSufferedRebuffering)
665       Операция — ++WorkVars->NumSegmentsRebuffered
666       Записывает в WorkVars->Decision значение WorkVars->Decision == FStreamWorkVars::EDecision::AllGood ? FStreamWorkVars::EDecision::Rebuffered : WorkVars->Decision
670     Если (SegmentDownloadStats.TimeToFirstByte > 0.0)
672       Вызывает WorkVars->AverageLatency.AddValue(SegmentDownloadStats.TimeToFirstByte)
674     Обновляет WorkVars->OverDownloadTimeTotal операцией += с SegmentDownloadStats.TimeToDownload - SegmentDownloadStats.DurationDelivered
677     Объявляет — int64 Bandwidth = -1;
678     Если (SegmentDownloadStats.NumBytesDownloaded && SegmentDownloadStats.TimeToDownload > 0.0)
680       Объявляет — const double DlBandwidth = SegmentDownloadStats.NumBytesDownloaded * 8 / (SegmentDownloadStats.TimeToDownload - SegmentDownloadStats.TimeToFirstByte);
681       Если (DlBandwidth > 0.0)
683         Записывает в Bandwidth значение Utils::Min((int64)DlBandwidth, (int64)(WorkVars->HighestQualityStreamBitrate * ClampBandwidthToMaxStreamBitrateScaleFactor))
688     Объявляет — FChunkedDownloadBandwidthCalculator Chunker(SegmentDownloadStats);
689     Объявляет — const double ChunkThroughput = Chunker.Calculate();
690     Если (ChunkThroughput > 0.0)
692       Записывает в Throughput значение Utils::Min((int64)ChunkThroughput, (int64)(WorkVars->HighestQualityStreamBitrate * ClampBandwidthToMaxStreamBitrateScaleFactor))
696     Если (WorkVars->Decision == FStreamWorkVars::EDecision::NotConnectedAbort || WorkVars->Decision == FStreamWorkVars::EDecision::ConnectedAbort)
698       Объявляет — const TArray<TSharedPtrTS<FABRStreamInformation>>& Candidates = Info->GetStreamInformations(SegmentDownloadStats.StreamType);
699       Вызывает WorkVars->ApplyRebufferingPenalty(Candidates, NumQualityLevelDropsWhenAborting)
700       Записывает в Throughput значение WorkVars->AverageThroughput.GetLastSample()
702     Иначе
704       Записывает в Throughput значение Throughput > 0 ? Throughput : Bandwidth
705       Если (Throughput > 0)
707         Вызывает WorkVars->AverageThroughput.AddValue(Throughput)
709       Иначе
711         Вызывает WorkVars->AverageThroughput.AddValue(WorkVars->AverageThroughput.GetLastSample() / 2)
713       Если (Bandwidth > 0)
715         Вызывает WorkVars->AverageBandwidth.AddValue(Bandwidth)
719   Иначе
723     Записывает в Throughput значение SegmentDownloadStats.Bitrate
724     Объявляет — const TArray<TSharedPtrTS<FABRStreamInformation>>& StreamInformation = Info->GetStreamInformations(SegmentDownloadStats.StreamType);
725     Объявляет — const int64 LastAddedThroughput = WorkVars->AverageThroughput.GetLastSample();
726     Объявляет — const int32 NextHighestQualityIndex = QualityIndex + 1 < StreamInformation.Num() ? QualityIndex + 1 : QualityIndex;
727     Объявляет — const int32 NextHighestBitrate = StreamInformation[NextHighestQualityIndex]->Bitrate;
729     Если (LastAddedThroughput > NextHighestBitrate)
733       Записывает в Throughput значение (LastAddedThroughput + NextHighestBitrate) / 2
734       Вызывает WorkVars->AverageThroughput.AddValue(Throughput)
735       Вызывает WorkVars->AverageBandwidth.AddValue(Throughput)
737     Иначе
737       Если (LastAddedThroughput > Throughput)
743         Записывает в Throughput значение NextHighestBitrate
744         Вызывает WorkVars->AverageThroughput.InitializeTo(Throughput)
745         Вызывает WorkVars->AverageBandwidth.InitializeTo(Throughput)
747       Иначе
750         Записывает в Throughput значение (int32)(Throughput * 0.2 + NextHighestBitrate * 0.8)
751         Вызывает WorkVars->AverageThroughput.AddValue(Throughput)
752         Вызывает WorkVars->AverageBandwidth.AddValue(Throughput)
756   Если (WorkVars->QualityMetrics.Contains(QualityIndex))
759     Объявляет — FQualityMetrics& segQM = WorkVars->QualityMetrics[QualityIndex];
760     Вызывает segQM.AverageKbps.AddValue((double) Throughput / 1000.0)
763   Объявляет — FStreamWorkVars::FSegmentInfo si;
764   Объявляет — bool bEOS = false;
765   Записывает в si.BufferDurationAtStart значение WorkVars->BufferContentDurationAtSegmentStart
766   Записывает в si.BufferDurationAtEnd значение GetPlayablePlayerDuration(bEOS, SegmentDownloadStats.StreamType)
767   Записывает в si.ExpectedNetworkLatency значение WorkVars->ExpectedNetworkLatency
768   Записывает в si.SegmentDuration значение SegmentDownloadStats.Duration
769   Записывает в si.DownloadTime значение SegmentDownloadStats.TimeToDownload
770   Записывает в si.PlayPosAtDownloadEnd значение Info->ABRGetPlayPosition().GetAsSeconds()
771   Записывает в si.Bitrate значение SegmentDownloadStats.Bitrate
772   Записывает в si.QualityIndex значение QualityIndex
773   Записывает в si.bAborted значение SegmentDownloadStats.bWasAborted
774   Если (WorkVars->SegmentDownloadHistory.IsFull())
776     Вызывает WorkVars->SegmentDownloadHistory.Pop()
778   Вызывает WorkVars->SegmentDownloadHistory.Push(si)
```

<a id="sym-443040"></a>

## Electra::FABRLiveStream::ReportBufferingStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 783 · function

```
void Electra::FABRLiveStream::ReportBufferingStart(Metrics::EBufferingReason BufferingReason)
```

AST · строки 783–796

```
785 Записывает в bIsBuffering значение true
786 Записывает в bIsRebuffering значение BufferingReason == Metrics::EBufferingReason::Rebuffering
787 Записывает в bIsSeeking значение BufferingReason == Metrics::EBufferingReason::Seeking
789 Записывает в VideoWorkVars.bBufferingWillCompleteOnTime значение false
790 Записывает в AudioWorkVars.bBufferingWillCompleteOnTime значение false
791 Если (BufferingReason == Metrics::EBufferingReason::Rebuffering)
793   Записывает в VideoWorkVars.bSufferedRebuffering значение true
794   Записывает в AudioWorkVars.bSufferedRebuffering значение true
```

<a id="sym-443041"></a>

## Electra::FABRLiveStream::ReportBufferingEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 798 · function

```
void Electra::FABRLiveStream::ReportBufferingEnd(Metrics::EBufferingReason BufferingReason)
```

AST · строки 798–805

```
800 Записывает в bIsBuffering значение false
801 Записывает в bIsRebuffering значение false
802 Записывает в bIsSeeking значение false
803 Записывает в bFalloffDetected значение false
804 Вызывает LatencyExceededVars.Reset()
```

<a id="sym-443042"></a>

## Electra::FABRLiveStream::ReportPlaybackPaused

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 807 · function

```
void Electra::FABRLiveStream::ReportPlaybackPaused()
```

Выполняет присваивание bIsPaused из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 807–810

```
809 Записывает в bIsPaused значение true
```

<a id="sym-443043"></a>

## Electra::FABRLiveStream::ReportPlaybackResumed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 812 · function

```
void Electra::FABRLiveStream::ReportPlaybackResumed()
```

Выполняет присваивание bIsPaused из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 812–815

```
814 Записывает в bIsPaused значение false
```

<a id="sym-443044"></a>

## Electra::FABRLiveStream::ReportPlaybackEnded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 817 · function

```
void Electra::FABRLiveStream::ReportPlaybackEnded()
```

AST · строки 817–823

```
819 Записывает в bIsBuffering значение false
820 Записывает в bIsSeeking значение false
821 Записывает в bIsPaused значение true
822 Записывает в bFalloffDetected значение false
```

<a id="sym-443045"></a>

## Electra::FABRLiveStream::RepresentationsChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 825 · function

```
void Electra::FABRLiveStream::RepresentationsChanged(EStreamType InStreamType,TSharedPtrTS<IManifest::IPlayPeriod> InCurrentPlayPeriod)
```

AST · строки 825–860

```
827 Объявляет — FStreamWorkVars* WorkVars = GetWorkVars(InStreamType);
828 Если (WorkVars)
830   Объявляет — TArray<TSharedPtrTS<FABRStreamInformation>> Representations = Info->GetStreamInformations(InStreamType);
832   Объявляет — FScopeLock lock(&WorkVars->Lock);
833   Вызывает WorkVars->Reset()
834   Вызывает WorkVars->AverageSegmentDuration.SetToInvalid()
835   Записывает в WorkVars->HighestQualityStreamBitrate значение 0
836   Записывает в WorkVars->LowestQualityStreamBitrate значение 1000000000
837   Записывает в WorkVars->bIsLowLatencyEnabled значение false
838   Записывает в WorkVars->NumQualities значение Representations.Num()
840   Если (Representations.Num())
842     Вызывает InCurrentPlayPeriod->GetAverageSegmentDuration(WorkVars->AverageSegmentDuration, Representations[0]->AdaptationSetUniqueID, Representations[0]->RepresentationUniqueID)
843     Перебор — for(auto &Rep : Representations)
845       Если (Rep->Bitrate > WorkVars->HighestQualityStreamBitrate)
847         Записывает в WorkVars->HighestQualityStreamBitrate значение Rep->Bitrate
849       Если (Rep->Bitrate < WorkVars->LowestQualityStreamBitrate)
851         Записывает в WorkVars->LowestQualityStreamBitrate значение Rep->Bitrate
855     Записывает в WorkVars->bIsLowLatencyEnabled значение Representations[0]->bLowLatencyEnabled
859 Вызывает PrepareLatencyConfiguration()
```

<a id="sym-443046"></a>

## Electra::FABRLiveStream::SetBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 862 · function

```
void Electra::FABRLiveStream::SetBandwidth(int64 bitsPerSecond)
```

AST · строки 862–865

```
864 Записывает в ForcedInitialBandwidth значение (int32)bitsPerSecond
```

<a id="sym-443047"></a>

## Electra::FABRLiveStream::SetForcedNextBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 867 · function

```
void Electra::FABRLiveStream::SetForcedNextBandwidth(int64 bitsPerSecond,double)
```

AST · строки 867–870

```
869 Записывает в ForcedInitialBandwidth значение (int32)bitsPerSecond
```

<a id="sym-443048"></a>

## Electra::FABRLiveStream::GetLastBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 872 · function

```
int64 Electra::FABRLiveStream::GetLastBandwidth()
```

AST · строки 872–876

```
874 Объявляет — FStreamWorkVars* WorkVars = GetWorkVars(GetPrimaryStreamType());
875 Возвращает WorkVars ? WorkVars->AverageBandwidth.GetLastSample() : ForcedInitialBandwidth
```

<a id="sym-443049"></a>

## Electra::FABRLiveStream::GetAverageBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 878 · function

```
int64 Electra::FABRLiveStream::GetAverageBandwidth()
```

AST · строки 878–882

```
880 Объявляет — FStreamWorkVars* WorkVars = GetWorkVars(GetPrimaryStreamType());
881 Возвращает WorkVars ? WorkVars->AverageBandwidth.GetSMA(ForcedInitialBandwidth) : ForcedInitialBandwidth
```

<a id="sym-443050"></a>

## Electra::FABRLiveStream::GetAverageThroughput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 884 · function

```
int64 Electra::FABRLiveStream::GetAverageThroughput()
```

AST · строки 884–888

```
886 Объявляет — FStreamWorkVars* WorkVars = GetWorkVars(GetPrimaryStreamType());
887 Возвращает WorkVars ? WorkVars->AverageThroughput.GetSMA(ForcedInitialBandwidth) : ForcedInitialBandwidth
```

<a id="sym-443051"></a>

## Electra::FABRLiveStream::GetAverageLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 890 · function

```
double Electra::FABRLiveStream::GetAverageLatency()
```

AST · строки 890–894

```
892 Объявляет — FStreamWorkVars* WorkVars = GetWorkVars(GetPrimaryStreamType());
893 Возвращает WorkVars ? WorkVars->AverageLatency.GetWeightedMax() : 0.0
```

<a id="sym-443052"></a>

## Electra::FABRLiveStream::PrepareStreamCandidateList

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 897 · function

```
void Electra::FABRLiveStream::PrepareStreamCandidateList(TArray<TSharedPtrTS<FABRStreamInformation>> & OutCandidates,EStreamType StreamType,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const FTimeValue & TimeNow)
```

AST · строки 897–904

```
899 Записывает в bRetryIfPossible значение false
900 Записывает в bSkipWithFiller значение false
903 Записывает в OutCandidates значение Info->GetStreamInformations(StreamType)
```

<a id="sym-443053"></a>

## Electra::FABRLiveStream::EvaluateForError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 906 · function

```
IAdaptiveStreamSelector::ESegmentAction Electra::FABRLiveStream::EvaluateForError(TArray<TSharedPtrTS<FABRStreamInformation>> & InOutCandidates,EStreamType StreamType,FTimeValue & OutDelay,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const TSharedPtrTS<const IStreamSegment> & CurrentSegment,const FTimeValue & TimeNow)
```

AST · строки 906–1085

```
908 Объявляет — FStreamWorkVars* WorkVars = GetWorkVars(StreamType);
909 Объявляет — double Now = Info->ABRGetWallclockTime().GetAsSeconds();
912 Если (WorkVars->LastTimePlaylistRefreshRequested > 0.0 && Now - WorkVars->LastTimePlaylistRefreshRequested > TimeUntilNextPlaylistRefresh)
914   Записывает в WorkVars->LastTimePlaylistRefreshRequested значение -1.0
917 Если (CurrentSegment.IsValid())
919   Объявляет — Metrics::FSegmentDownloadStats _Stats;
920   Вызывает CurrentSegment->GetDownloadStats(_Stats)
921   Объявляет — const Metrics::FSegmentDownloadStats& Stats = _Stats;
924   Объявляет — TSharedPtrTS<FABRStreamInformation> CurrentStreamInfo = Info->GetStreamInformation(Stats);
925   Если (CurrentStreamInfo.IsValid())
928     Записывает в CurrentStreamInfo->Health.LastDownloadStats значение Stats
930     Если (!Stats.bWasSuccessful)
932       Если (Stats.bWaitingForRemoteRetryElement)
934         Возвращает IAdaptiveStreamSelector::ESegmentAction::Retry
939       Если (Stats.RetryNumber == 0)
941         Операция — ++WorkVars->NumConsecutiveSegmentErrors
948       Если (Stats.AvailibilityDelay && Utils::AbsoluteValue(Stats.AvailibilityDelay) < 0.5)
952         Если (WorkVars->bIsLowLatencyEnabled)
954           Вызывает Info->ABRTriggerClockSync(IPlayerABRLiveControl::EClockSyncType::Required)
956         Иначе
959           Вызывает CurrentPlayPeriod->IncreaseSegmentFetchDelay(FTimeValue(FTimeValue::MillisecondsToHNS(100)))
961         Вызывает OutDelay.SetFromMilliseconds(150)
963         Если (Stats.RetryNumber > TriggerPlaylistRefreshAfterNumLateSegments && WorkVars->LastTimePlaylistRefreshRequested < 0.0)
965           Записывает в WorkVars->LastTimePlaylistRefreshRequested значение Info->ABRGetWallclockTime().GetAsSeconds()
966           Вызывает Info->ABRTriggerPlaylistRefresh()
968         Возвращает Stats.RetryNumber < MaxTimesToRetryLateSegment ? IAdaptiveStreamSelector::ESegmentAction::Retry : IAdaptiveStreamSelector::ESegmentAction::Fail
972       Если (Stats.RetryNumber >= 3)
974         Вызывает Info->LogMessage(IInfoLog::ELevel::Error, FString::Printf(TEXT("Exceeded permissable number of retries (%d). Failing now."), Stats.RetryNumber))
975         Возвращает IAdaptiveStreamSelector::ESegmentAction::Fail
977       Если (WorkVars->NumConsecutiveSegmentErrors >= 5)
979         Вызывает Info->LogMessage(IInfoLog::ELevel::Error, FString::Printf(TEXT("Exceeded permissable number of consecutive segment failures (%d). Failing now."), WorkVars->NumConsecutiveSegmentErrors))
980         Возвращает IAdaptiveStreamSelector::ESegmentAction::Fail
984       Если (Stats.SegmentType == Metrics::ESegmentType::Init)
986         Записывает в bRetryIfPossible значение true
988         Если (!Stats.bWasAborted)
992           Если (Stats.bParseFailure || (HTTPStatusCodeToDenyStream.IsSet() && HTTPStatusCodeToDenyStream.Value() == Stats.HTTPStatusCode))
994             Вызывает CurrentStreamInfo->Health.BecomesAvailableAgainAtUTC.SetToInvalid()
996           Иначе
996             Если (Stats.HTTPStatusCode && Stats.RetryNumber == 0)
999               Вызывает OutDelay.SetFromMilliseconds(150)
1002             Иначе
1002               Если (CurrentStreamInfo->Health.BecomesAvailableAgainAtUTC == FTimeValue::GetZero())
1004                 Записывает в CurrentStreamInfo->Health.BecomesAvailableAgainAtUTC значение TimeNow + FTimeValue().SetFromMilliseconds(1000)
1009       Иначе
1012         Если (HTTPStatusCodeToDenyStream.IsSet() && HTTPStatusCodeToDenyStream.Value() == Stats.HTTPStatusCode)
1014           Вызывает CurrentStreamInfo->Health.BecomesAvailableAgainAtUTC.SetToInvalid()
1015           Записывает в bRetryIfPossible значение true
1016           Записывает в bSkipWithFiller значение false
1018         Иначе
1020           Записывает в bRetryIfPossible значение true
1021           Записывает в bSkipWithFiller значение true
1024           Если (!Stats.bWasAborted)
1027             Если (Stats.StreamType == EStreamType::Video)
1029               Если (CurrentStreamInfo->QualityIndex != 0)
1031                 Если (CurrentStreamInfo->Health.BecomesAvailableAgainAtUTC == FTimeValue::GetZero())
1033                   Записывает в CurrentStreamInfo->Health.BecomesAvailableAgainAtUTC значение TimeNow + FTimeValue().SetFromMilliseconds(1000)
1036               Иначе
1039                 Записывает в bRetryIfPossible значение false
1042             Иначе
1047               Если (PresentationType == EABRPresentationType::OnDemand)
1049                 Если (Stats.RetryNumber == 0)
1051                   Вызывает OutDelay.SetFromMilliseconds(150)
1052                   Записывает в bRetryIfPossible значение true
1054                 Иначе
1056                   Записывает в bRetryIfPossible значение false
1059               Иначе
1061                 Записывает в bRetryIfPossible значение false
1067           Если (Stats.DurationDelivered > 0.0)
1069             Записывает в bRetryIfPossible значение false
1070             Записывает в bSkipWithFiller значение false
1075     Иначе
1077       Если (!Stats.bInsertedFillerData)
1079         Записывает в WorkVars->NumConsecutiveSegmentErrors значение 0
1084 Возвращает IAdaptiveStreamSelector::ESegmentAction::FetchNext
```

<a id="sym-443054"></a>

## Electra::FABRLiveStream::EvaluateForQuality

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 1088 · function

```
IAdaptiveStreamSelector::ESegmentAction Electra::FABRLiveStream::EvaluateForQuality(TArray<TSharedPtrTS<FABRStreamInformation>> & InOutCandidates,EStreamType StreamType,FTimeValue & OutDelay,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const TSharedPtrTS<const IStreamSegment> & CurrentSegment,const FTimeValue & TimeNow)
```

AST · строки 1088–1118

```
1095 Если (StreamType != EStreamType::Video)
1097   Записывает в InOutCandidates значение Info->GetStreamInformations(StreamType)
1098   Возвращает IAdaptiveStreamSelector::ESegmentAction::FetchNext
1101 Если (InOutCandidates.Num())
1103   Объявляет — TArray<TSharedPtrTS<FABRStreamInformation>> PossibleRepresentations;
1104   Вызывает PossibleRepresentations.Add(InOutCandidates[0])
1105   Объявляет — const int32 MaxAllowedBandwidth = Info->GetBandwidthCeiling();
1106   Объявляет — const FStreamCodecInformation::FResolution MaxAllowedResolution = Info->GetMaxStreamResolution();
1107   Цикл — for(int32 nStr=1; nStr<InOutCandidates.Num(); ++nStr)
1110     Если (InOutCandidates[nStr]->Bitrate <= MaxAllowedBandwidth && !InOutCandidates[nStr]->Resolution.ExceedsLimit(MaxAllowedResolution))
1112       Вызывает PossibleRepresentations.Add(InOutCandidates[nStr])
1115   Вызывает Swap(InOutCandidates, PossibleRepresentations)
1117 Возвращает IAdaptiveStreamSelector::ESegmentAction::FetchNext
```

<a id="sym-443055"></a>

## Electra::FABRLiveStream::PerformSelection

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 1121 · function

```
IAdaptiveStreamSelector::ESegmentAction Electra::FABRLiveStream::PerformSelection(const TArray<TSharedPtrTS<FABRStreamInformation>> & InCandidates,EStreamType StreamType,FTimeValue & OutDelay,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const TSharedPtrTS<const IStreamSegment> & CurrentSegment,const FTimeValue & TimeNow)
```

AST · строки 1121–1493

```
1123 Если (InCandidates.Num())
1125   Объявляет — FStreamWorkVars* WorkVars = GetWorkVars(StreamType);
1126   Объявляет — double Now = Info->ABRGetWallclockTime().GetAsSeconds();
1128   Объявляет — double BandwidthScore = 1.0;
1129   Объявляет — int32 NewQualityIndex = -1;
1131   Объявляет — int32 CurrentStreamQualityIndex = -1;
1133   Объявляет — int32 BufferTrend = 0;
1134   Объявляет — int32 BufferGain = 0;
1135   Объявляет — bool bIsBufferStable = true;
1137   Объявляет — double ConsumptionRateScale = Info->ABRGetRenderRateScale();
1143   Если (ConsumptionRateScale < 1.0)
1145     Записывает в ConsumptionRateScale значение 1.0
1148   Объявляет — bool bEOS = false;
1149   Объявляет — const double AvailableDuration = GetPlayablePlayerDuration(bEOS, StreamType);
1150   Объявляет — const double DownloadLatency = WorkVars ? WorkVars->AverageLatency.GetWeightedMax(DefaultNetworkLatency) : DefaultNetworkLatency;
1152   Если (WorkVars && StreamType == EStreamType::Video)
1154     Объявляет — FScopeLock lock(&WorkVars->Lock);
1156     Объявляет — int64 AvailableDownloadBPS = 0;
1157     Объявляет — const int64 DefaultInitialBandwidth = Utils::Max(WorkVars->LowestQualityStreamBitrate, (int64)ForcedInitialBandwidth);
1158     Если (WorkVars->bIsLowLatencyEnabled)
1160       Записывает в AvailableDownloadBPS значение WorkVars->AverageThroughput.GetWMA(DefaultInitialBandwidth)
1162     Иначе
1164       Записывает в AvailableDownloadBPS значение Utils::Min(WorkVars->AverageBandwidth.GetWMA(DefaultInitialBandwidth), WorkVars->AverageThroughput.GetWMA(DefaultInitialBandwidth))
1166     Обновляет AvailableDownloadBPS операцией *= с UsableBandwidthScaleFactor
1168     Операция — ++WorkVars->EvaluationCount
1170     Объявляет — TArray<FDecisionAttributes> QualityDecision;
1172     Записывает в bIsBufferStable значение HasStableBuffer(BufferGain, BufferTrend, StreamType, 0.0)
1173     Записывает в CurrentStreamQualityIndex значение WorkVars->SegmentDownloadHistory.Num() ? WorkVars->SegmentDownloadHistory.BackRef().QualityIndex : -1
1175     Объявляет — double OvertimePenalty = WorkVars->OverDownloadTimeTotal > 0.0 ? WorkVars->OverDownloadTimeTotal * DownloadOvertimePenaltyScale : 0.0;
1176     Записывает в WorkVars->OverDownloadTimeTotal значение 0.0
1178     Объявляет — const double AvgSegDur = WorkVars->AverageSegmentDuration.GetAsSeconds(DefaultAssumedSegmentDuration);
1179     Перебор — for(auto &Can : InCandidates)
1181       Объявляет — int64 EstimatedSegmentBitSize = Can->Bitrate * AvgSegDur;
1182       Объявляет — FDecisionAttributes da;
1183       Записывает в da.QualityIndex значение Can->QualityIndex
1184       Записывает в da.Bitrate значение Can->Bitrate
1185       Записывает в da.EstimatedTimeToDownload значение DownloadLatency + OvertimePenalty + EstimatedSegmentBitSize / (double)AvailableDownloadBPS
1186       Записывает в da.BandwidthScore значение AvgSegDur / (da.EstimatedTimeToDownload * ConsumptionRateScale)
1187       Вызывает QualityDecision.Emplace(MoveTemp(da))
1191     Если (CurrentStreamQualityIndex < 0)
1193       Цикл — for(int32 i=QualityDecision.Num()-1; i>=0; --i)
1195         Если (QualityDecision[i].BandwidthScore >= 1.0 || i==0)
1197           Записывает в QualityDecision[i].bIsCandidate значение true
1198           Записывает в BandwidthScore значение QualityDecision[i].BandwidthScore
1199           Записывает в NewQualityIndex значение QualityDecision[i].QualityIndex
1200           Выходит из ближайшего цикла или switch — break;
1204     Иначе
1207       Объявляет — double UpswitchRatio = 1.2;
1208       Объявляет — double DownswitchRatio = 1.0;
1209       Объявляет — int32 MaxQualityUpswitchLevels = 2;
1210       Вызывает check(BufferTrend >= -2 && BufferTrend <= 2)
1211       Если (BufferTrend >= -2 && BufferTrend <= 2)
1213         Если (bIsBufferStable)
1215           Объявляет — const double UpRatios[] = { 100.0, 10.0, 1.3, 1.1, 1.05 };
1216           Объявляет — const double DownRatios[] = { 1.0, 1.0, 1.0, 0.95, 0.9 };
1217           Объявляет — const int32 MaxUpLevels[] = { 0, 0, 1, 1, 2 };
1219           Записывает в UpswitchRatio значение UpRatios[ BufferTrend + 2 ]
1220           Записывает в DownswitchRatio значение DownRatios[ BufferTrend + 2 ]
1221           Записывает в MaxQualityUpswitchLevels значение MaxUpLevels[ BufferTrend + 2 ]
1223         Иначе
1225           Объявляет — const double UpRatios[] = { 100.0, 10.0, 1.2, 1.2, 1.2 };
1226           Объявляет — const double DownRatios[] = { 1.1, 1.0, 1.0, 1.0, 1.0 };
1227           Объявляет — const int32 MaxUpLevels[] = { 0, 0, 1, 1, 1 };
1229           Записывает в UpswitchRatio значение UpRatios[ BufferTrend + 2 ]
1230           Записывает в DownswitchRatio значение DownRatios[ BufferTrend + 2 ]
1231           Записывает в MaxQualityUpswitchLevels значение MaxUpLevels[ BufferTrend + 2 ]
1235       Перебор — for(auto &qd : QualityDecision)
1237         Если (qd.QualityIndex > CurrentStreamQualityIndex && qd.BandwidthScore >= UpswitchRatio)
1239           Объявляет — bool bIsUsable = true;
1240           Если (WorkVars->QualityMetrics.Contains(qd.QualityIndex))
1242             Объявляет — FQualityMetrics& candQM = WorkVars->QualityMetrics[qd.QualityIndex];
1243             Если (candQM.DeselectReason == FQualityMetrics::EDeselectReason::BufferLoss)
1245               Записывает в bIsUsable значение false
1246               Объявляет — uint32 PrevEvalCount = candQM.LastEvaluationCount;
1247               Записывает в candQM.LastEvaluationCount значение WorkVars->EvaluationCount
1248               Если (candQM.LastEvaluationCount - PrevEvalCount == 1)
1250                 Операция — ++candQM.TickleCount
1252               Иначе
1254                 Записывает в candQM.TickleCount значение 0
1257               Объявляет — const double TimeSinceLoss = Now - candQM.DeselectedAtTime;
1263               Если (TimeSinceLoss > SecondsToReconsiderDeselectedStreamAfter || candQM.TickleCount >= NumTicklesToReconsiderDeselectedStreamAfter)
1265                 Вызывает candQM.AverageKbps.AddValue(qd.Bitrate / 1000)
1267               Объявляет — int64 PlayedAt = candQM.AverageKbps.GetAverage();
1268               Если (AvailableDownloadBPS/1000.0 > PlayedAt * BandwidthScaleToReconsiderDeselectedStream)
1270                 Записывает в bIsUsable значение true
1276           Если (qd.QualityIndex - CurrentStreamQualityIndex > MaxQualityUpswitchLevels)
1278             Записывает в bIsUsable значение false
1281           Записывает в qd.bIsCandidate значение bIsUsable
1283         Если (qd.QualityIndex <= CurrentStreamQualityIndex && qd.BandwidthScore >= DownswitchRatio)
1285           Записывает в qd.bIsCandidate значение true
1290     Цикл — for(int32 i=QualityDecision.Num()-1; i>=0; --i)
1293       Если (QualityDecision[i].QualityIndex >= CurrentStreamQualityIndex && (WorkVars->Decision == FStreamWorkVars::EDecision::NotConnectedAbort || WorkVars->Decision == FStreamWorkVars::EDecision::ConnectedAbort || WorkVars->Decision == FStreamWorkVars::EDecision::Rebuffered))
1298         Записывает в QualityDecision[i].bIsCandidate значение false
1301       Если (QualityDecision[i].bIsCandidate || i==0)
1303         Записывает в BandwidthScore значение QualityDecision[i].BandwidthScore
1304         Записывает в NewQualityIndex значение QualityDecision[i].QualityIndex
1305         Выходит из ближайшего цикла или switch — break;
1315     Если (!Info->ABRShouldPlayOnLiveEdge() && Info->ABRGetLatency().GetAsSeconds() > BufferLowQualityHoldbackThreshold)
1317       Если (WorkVars->NumQualities && NewQualityIndex < (int32)(WorkVars->NumQualities * BufferLowestQualityRange + 0.5))
1319         Если (AvailableDuration > BufferLowQualityHoldbackThreshold)
1321           Вызывает OutDelay.SetFromSeconds(AvailableDuration - BufferLowQualityHoldbackThreshold)
1327   Иначе
1329     Если (WorkVars)
1331       Объявляет — FScopeLock lock(&WorkVars->Lock);
1333       Объявляет — TArray<FDecisionAttributes> QualityDecision;
1335       Записывает в CurrentStreamQualityIndex значение WorkVars->SegmentDownloadHistory.Num() ? WorkVars->SegmentDownloadHistory.BackRef().QualityIndex : -1
1337       Перебор — for(auto &Can : InCandidates)
1339         Объявляет — FDecisionAttributes da;
1340         Записывает в da.QualityIndex значение Can->QualityIndex
1341         Записывает в da.Bitrate значение Can->Bitrate
1342         Записывает в da.bIsCandidate значение true
1343         Вызывает QualityDecision.Emplace(MoveTemp(da))
1346       Цикл — for(int32 i=QualityDecision.Num()-1; i>=0; --i)
1348         Если (QualityDecision[i].bIsCandidate || i==0)
1350           Записывает в BandwidthScore значение QualityDecision[i].BandwidthScore
1351           Записывает в NewQualityIndex значение QualityDecision[i].QualityIndex
1352           Выходит из ближайшего цикла или switch — break;
1358   Вызывает check(NewQualityIndex >= 0)
1359   Объявляет — TSharedPtrTS<FABRStreamInformation> Candidate = GetStreamInfoForQualityIndex(StreamType, NewQualityIndex);
1360   Если (Candidate.IsValid())
1362     Если (WorkVars)
1364       Если (NewQualityIndex != CurrentStreamQualityIndex)
1366         Объявляет — FQualityMetrics& newQM = WorkVars->QualityMetrics.FindOrAdd(NewQualityIndex);
1367         Вызывает newQM.AverageKbps.Reset()
1368         Записывает в newQM.SelectedAtRatio значение BandwidthScore
1369         Записывает в newQM.SelectedAtTime значение Now
1370         Записывает в newQM.DeselectedAtTime значение Now
1371         Записывает в newQM.DeselectReason значение FQualityMetrics::EDeselectReason::None
1373         Если (CurrentStreamQualityIndex >= 0)
1375           Объявляет — FQualityMetrics& leaveQM = WorkVars->QualityMetrics.FindOrAdd(CurrentStreamQualityIndex);
1376           Записывает в leaveQM.DeselectedAtTime значение Now
1378           Объявляет — FQualityMetrics::EDeselectReason SwitchReason = FQualityMetrics::EDeselectReason::None;
1379           Если (NewQualityIndex < CurrentStreamQualityIndex)
1381             Если (WorkVars->Decision == FStreamWorkVars::EDecision::AllGood)
1383               Если (!bIsBufferStable && BufferTrend < 0)
1385                 Записывает в SwitchReason значение FQualityMetrics::EDeselectReason::BufferLoss
1387               Иначе
1389                 Записывает в SwitchReason значение FQualityMetrics::EDeselectReason::Bandwidth
1392             Иначе
1394               Записывает в SwitchReason значение FQualityMetrics::EDeselectReason::DownloadError
1397           Иначе
1403             Перебор — for(auto &qm : WorkVars->QualityMetrics)
1405               Если (qm.Key < NewQualityIndex)
1407                 Записывает в qm.Value.DeselectReason значение qm.Value.DeselectReason == FQualityMetrics::EDeselectReason::BufferLoss ? FQualityMetrics::EDeselectReason::Bandwidth : qm.Value.DeselectReason
1410             Записывает в SwitchReason значение FQualityMetrics::EDeselectReason::Upswitch
1412           Записывает в leaveQM.DeselectReason значение SwitchReason
1416       Вызывает WorkVars->ClearForNextDownload()
1417       Записывает в WorkVars->QualityIndexDownloading значение NewQualityIndex
1418       Записывает в WorkVars->BitrateDownloading значение Candidate->Bitrate
1419       Записывает в WorkVars->BufferContentDurationAtSegmentStart значение AvailableDuration
1420       Записывает в WorkVars->ExpectedNetworkLatency значение DownloadLatency
1425       Если (WorkVars->bIsLowLatencyEnabled)
1427         Объявляет — auto GetNeighbour = [&](bool bUp) -> TSharedPtrTS<FABRStreamInformation> { for(int32 i=0; i<InCandidates.Num(); ++i) { if (InCandidates[i]->QualityIndex == NewQualityIndex) { if (bUp && i+1 < InCandidates.Num()) { return InCandidates[i+1]; } else if (!bUp && i>0) { return InCandidates[i-1]; } } } return nullptr; };
1446         Объявляет — TArray<IManifest::IPlayPeriod::FInitSegmentPreload> InitSegmentsToPreload;
1447         Объявляет — TSharedPtrTS<FABRStreamInformation> OneUp = GetNeighbour(true);
1448         Объявляет — TSharedPtrTS<FABRStreamInformation> OneDown = GetNeighbour(false);
1449         Если (OneUp.IsValid() || OneDown.IsValid())
1451           Объявляет — IManifest::IPlayPeriod::FInitSegmentPreload pl;
1452           Если (OneUp.IsValid())
1454             Записывает в pl.AdaptationSetID значение OneUp->AdaptationSetUniqueID
1455             Записывает в pl.RepresentationID значение OneUp->RepresentationUniqueID
1456             Вызывает InitSegmentsToPreload.Emplace(MoveTemp(pl))
1458           Если (OneDown.IsValid())
1460             Записывает в pl.AdaptationSetID значение OneDown->AdaptationSetUniqueID
1461             Записывает в pl.RepresentationID значение OneDown->RepresentationUniqueID
1462             Вызывает InitSegmentsToPreload.Emplace(MoveTemp(pl))
1464           Вызывает CurrentPlayPeriod->TriggerInitSegmentPreload(InitSegmentsToPreload)
1469     Вызывает CurrentPlayPeriod->SelectStream(Candidate->AdaptationSetUniqueID, Candidate->RepresentationUniqueID, Candidate->QualityIndex, Info->GetStreamInformations(StreamType).Num()-1)
1470     Если (bRetryIfPossible)
1472       Возвращает IAdaptiveStreamSelector::ESegmentAction::Retry
1474     Иначе
1474       Если (bSkipWithFiller)
1476         Возвращает IAdaptiveStreamSelector::ESegmentAction::Fill
1478       Иначе
1480         Возвращает IAdaptiveStreamSelector::ESegmentAction::FetchNext
1484 Иначе
1487   Если (bSkipWithFiller)
1489     Возвращает IAdaptiveStreamSelector::ESegmentAction::Fill
1492 Возвращает IAdaptiveStreamSelector::ESegmentAction::Fail
```

<a id="sym-443056"></a>

## Electra::FABRLiveStream::PerformSelection::__anon7b5beaab0402

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 1428 · function

```
TSharedPtrTS<FABRStreamInformation> Electra::FABRLiveStream::PerformSelection::__anon7b5beaab0402(bool bUp)
```

Лямбда AST · строки 1428–1444

```
1427 Захват лямбды — [&]
1429 Цикл — for(int32 i=0; i<InCandidates.Num(); ++i)
1431   Если (InCandidates[i]->QualityIndex == NewQualityIndex)
1433     Если (bUp && i+1 < InCandidates.Num())
1435       Возвращает InCandidates[i+1]
1437     Иначе
1437       Если (!bUp && i>0)
1439         Возвращает InCandidates[i-1]
1443 Возвращает nullptr
```

<a id="sym-443057"></a>

## Electra::FABRLiveStream::HasStableBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 1501 · function

```
bool Electra::FABRLiveStream::HasStableBuffer(int32 & OutGain,int32 & OutTrend,EStreamType InStreamType,double ExtraContentDuration)
```

AST · строки 1501–1625

```
1503 Записывает в OutTrend значение 0
1504 Записывает в OutGain значение 0
1506 Объявляет — const FStreamWorkVars* WorkVars = GetWorkVars(InStreamType);
1507 Если (!WorkVars)
1509   Возвращает true
1511 Объявляет — FScopeLock lock(&WorkVars->Lock);
1513 Объявляет — bool bEOS = false;
1514 Объявляет — const double AvailableDuration = GetPlayablePlayerDuration(bEOS, InStreamType) + ExtraContentDuration;
1515 Объявляет — const double DesiredLatency = LatencyConfig.TargetLatency;
1524 Объявляет — const double SegmentDuration = Utils::Min(WorkVars->AverageSegmentDuration.GetAsSeconds(DefaultAssumedSegmentDuration), DesiredLatency);
1527 Если (WorkVars && WorkVars->SegmentDownloadHistory.Num() > 1)
1529   Объявляет — const FStreamWorkVars::FSegmentInfo& Last = WorkVars->SegmentDownloadHistory.BackRef();
1530   Объявляет — const double NetworkLatency = WorkVars->AverageLatency.GetSMA();
1533   Если (Last.BufferDurationAtEnd == 0.0 || Last.BufferDurationAtStart == 0.0)
1535     Возвращает false
1540   Объявляет — double r = Last.BufferDurationAtEnd / Last.BufferDurationAtStart;
1541   Записывает в OutGain значение (int32)(r >= 1.0 ? (r - 1.0) * 100.0 : (1.0 - r) * -100.0)
1543   Если (OutGain < StableBufferDramaticDropPercentage)
1545     Записывает в OutTrend значение -2
1546     Возвращает false
1550   Если (OutGain < 0 && Last.BufferDurationAtEnd * r < SegmentDuration * StableBufferNextHitBadDropSegmentDurationScale)
1552     Записывает в OutTrend значение -2
1553     Возвращает false
1557   Объявляет — const double BestExpectedBufferedDuration = DesiredLatency * StableBufferBestBufferDurationByLatencyScale;
1560   Если (AvailableDuration >= BestExpectedBufferedDuration)
1562     Записывает в OutTrend значение 2
1563     Возвращает true
1567   Объявляет — const bool bMoreThanNetworkLatency = AvailableDuration >= NetworkLatency * StableBufferByNetworkLatencyScale;
1568   Объявляет — const bool bConsiderStable = bMoreThanNetworkLatency;
1571   Объявляет — const int32 kLastN = 3;
1572   Объявляет — const int32 kLastI = WorkVars->SegmentDownloadHistory.Num();
1573   Объявляет — const int32 NumRecents = Utils::Min(kLastN, kLastI);
1574   Объявляет — int32 SignChanges = 0;
1575   Объявляет — double PrevChange = 0.0;
1576   Объявляет — TValueHistory<double> AvgBuffDiffs;
1577   Вызывает AvgBuffDiffs.Resize(NumRecents - 1)
1578   Цикл — for(int32 i=kLastI-NumRecents; i<kLastI-1; ++i)
1580     Объявляет — double dx = WorkVars->SegmentDownloadHistory[i+1].BufferDurationAtEnd - WorkVars->SegmentDownloadHistory[i].BufferDurationAtEnd;
1581     Вызывает AvgBuffDiffs.AddValue(dx)
1582     Записывает в PrevChange значение i==kLastI-NumRecents ? dx : PrevChange
1583     Обновляет SignChanges операцией += с PrevChange * dx < 0.0 ? 1 : 0
1584     Записывает в PrevChange значение dx
1586   Объявляет — const double tdiff = Last.BufferDurationAtEnd - WorkVars->SegmentDownloadHistory[kLastI-NumRecents].BufferDurationAtEnd;
1588   Если (SignChanges == 0 && tdiff > 0.0)
1590     Если (AvailableDuration > SegmentDuration * StableBufferConstantIncreaseBySegmentDuration)
1592       Записывает в OutTrend значение 1
1593       Возвращает bConsiderStable
1596   Если (SignChanges == 0 && -tdiff > SegmentDuration * StableBufferConstantDecreaseBySegmentDuration)
1598     Записывает в OutTrend значение -1
1599     Возвращает false
1603   Объявляет — const double avgChange = AvgBuffDiffs.GetWMA(tdiff);
1604   Если (avgChange > 0.0 && AvailableDuration > SegmentDuration)
1606     Записывает в OutTrend значение 1
1607     Возвращает bConsiderStable
1611   Записывает в OutTrend значение 0
1614   Если (avgChange < 0.0 || tdiff < 0.0 || OutGain < 0)
1616     Записывает в OutTrend значение -1
1619   Если (AvailableDuration > SegmentDuration * StableBufferRiskyLevelBySegmentDuration)
1621     Возвращает bConsiderStable
1624 Возвращает false
```

<a id="sym-443058"></a>

## Electra::FABRLiveStream::GetMinBufferTimeForPlayback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 1628 · function

```
FTimeValue Electra::FABRLiveStream::GetMinBufferTimeForPlayback(IAdaptiveStreamSelector::EMinBufferType InBufferingType,FTimeValue InDefaultMBT)
```

AST · строки 1628–1650

```
1630 Если (FormatType == EMediaFormatType::DASH)
1632   Объявляет — const FStreamWorkVars* WorkVars = GetWorkVars(GetPrimaryStreamType());
1633   Если (WorkVars)
1637     Если (WorkVars->bIsLowLatencyEnabled)
1639       Возвращает FTimeValue(0.3)
1643     Иначе
1643       Если (WorkVars->bBufferingWillCompleteOnTime)
1645         Возвращает FTimeValue(0.1)
1649 Возвращает FTimeValue()
```

<a id="sym-443059"></a>

## Electra::FABRLiveStream::GetRebufferAction

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 1652 · function

```
IAdaptiveStreamSelector::FRebufferAction Electra::FABRLiveStream::GetRebufferAction()
```

AST · строки 1652–1683

```
1654 Объявляет — IAdaptiveStreamSelector::FRebufferAction Action;
1656 Если (PresentationType == EABRPresentationType::OnDemand)
1658   Записывает в Action.Action значение bRebufferingJustResumesLoading ? IAdaptiveStreamSelector::FRebufferAction::EAction::ContinueLoading : IAdaptiveStreamSelector::FRebufferAction::EAction::Restart
1660 Иначе
1662   Если (FormatType == EMediaFormatType::DASH)
1664     Объявляет — const FStreamWorkVars* WorkVars = GetWorkVars(GetPrimaryStreamType());
1665     Если (WorkVars && WorkVars->bIsLowLatencyEnabled)
1667       Записывает в Action.Action значение IAdaptiveStreamSelector::FRebufferAction::EAction::ContinueLoading
1669     Иначе
1671       Вызывает ApplyRebufferingPenalty()
1672       Записывает в Action.Action значение Info->ABRShouldPlayOnLiveEdge() ? IAdaptiveStreamSelector::FRebufferAction::EAction::GoToLive : IAdaptiveStreamSelector::FRebufferAction::EAction::Restart
1675   Иначе
1677     Вызывает ApplyRebufferingPenalty()
1678     Записывает в Action.Action значение Info->ABRShouldPlayOnLiveEdge() ? IAdaptiveStreamSelector::FRebufferAction::EAction::GoToLive : IAdaptiveStreamSelector::FRebufferAction::EAction::Restart
1682 Возвращает Action
```

<a id="sym-443060"></a>

## Electra::FABRLiveStream::PeriodicHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 1686 · function

```
IAdaptiveStreamSelector::EHandlingAction Electra::FABRLiveStream::PeriodicHandle()
```

AST · строки 1686–1775

```
1688 Объявляет — IAdaptiveStreamSelector::EHandlingAction NextAction = IAdaptiveStreamSelector::EHandlingAction::None;
1690 Вызывает Lock.Lock()
1691 Ветка препроцессора — #ifdef ENABLE_LATENCY_OVERRIDE_CVAR
1692   Записывает в LatencyConfig.TargetLatency значение CVarElectraTL.GetValueOnAnyThread()
1694 Объявляет — FLatencyConfiguration lc(LatencyConfig);
1695 Вызывает Lock.Unlock()
1698 Если (!bIsPaused && !bIsBuffering && Info->ABRGetPlaySpeed() != FTimeValue::GetZero())
1700   Если (bFalloffDetected)
1702     Записывает в bFalloffDetected значение false
1703     Если (!LatencyExceededVars.bLiveSeekRequestIssued)
1705       Записывает в LatencyExceededVars.bLiveSeekRequestIssued значение true
1706       Записывает в NextAction значение IAdaptiveStreamSelector::EHandlingAction::SeekToLive
1707       Вызывает Info->LogMessage(IInfoLog::ELevel::Info, FString::Printf(TEXT("Timeline fall off detected, requesting seek to Live edge")))
1710   Иначе
1712     Объявляет — const EStreamType StreamType = GetPrimaryStreamType();
1713     Объявляет — const FStreamWorkVars* WorkVars = GetWorkVars(StreamType);
1714     Если (WorkVars)
1716       Объявляет — bool bEOS = false;
1717       Объявляет — const double AvailableBufferedDuration = GetPlayablePlayerDuration(bEOS, StreamType);
1718       Объявляет — const double CurrentLatency = Info->ABRGetLatency().GetAsSeconds();
1719       Объявляет — const double TargetLatency = lc.TargetLatency;
1720       Объявляет — const double NetworkLatency = WorkVars->AverageLatency.GetWeightedMax(DefaultNetworkLatency);
1721       Объявляет — const double Distance = CurrentLatency - TargetLatency;
1722       Объявляет — const double AbsDistance = Utils::AbsoluteValue(Distance);
1723       Объявляет — const double CurrentPlayRate = Info->ABRGetRenderRateScale();
1724       Объявляет — const bool bOvertime = WorkVars->bWentIntoOvertime;
1726       Объявляет — int32 Gain, Trend;
1727       Объявляет — const bool bStable = HasStableBuffer(Gain, Trend, StreamType, 0.0);
1728       Объявляет — const bool bMaybeSpeedUp = bStable || Trend>=0;
1731       Объявляет — bool bBufferSlowDown = bOvertime || (!bEOS && AvailableBufferedDuration < Utils::Max(lc.LowBufferContentBackoff, NetworkLatency));
1733       Если (Info->ABRShouldPlayOnLiveEdge() && Distance > lc.LowBufferMaxTargetLatencyDistance)
1735         Записывает в bBufferSlowDown значение false
1737       Если (bBufferSlowDown)
1739         Объявляет — const double NewRate = lc.LowBufferMinMinPlayRate;
1740         Вызывает SetRenderRateScale(NewRate)
1743       Иначе
1743         Если (Info->ABRShouldPlayOnLiveEdge() && AbsDistance > lc.ActivationThreshold * TargetLatency)
1745           Объявляет — double NewRate = CalculateCatchupPlayRate(lc, Distance);
1746           Если (Utils::AbsoluteValue(NewRate - CurrentPlayRate) > lc.MinRateChangeUseThreshold)
1749             Если (NewRate > 1.0 && !bMaybeSpeedUp)
1751               Записывает в NewRate значение 1.0
1753             Вызывает SetRenderRateScale(NewRate)
1756         Иначе
1756           Если (CurrentPlayRate != 1.0)
1758             Вызывает SetRenderRateScale(1.0)
1762       Если (Info->ABRShouldPlayOnLiveEdge() && CurrentLatency > lc.MaxLatency)
1764         Если (!LatencyExceededVars.bLiveSeekRequestIssued)
1766           Записывает в LatencyExceededVars.bLiveSeekRequestIssued значение true
1767           Записывает в NextAction значение IAdaptiveStreamSelector::EHandlingAction::SeekToLive
1768           Вызывает Info->LogMessage(IInfoLog::ELevel::Info, FString::Printf(TEXT("Maximum latency exceeded, requesting seek to Live edge")))
1774 Возвращает NextAction
```

<a id="sym-443061"></a>

## Electra::FABRLiveStream::SetRenderRateScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 1777 · function

```
void Electra::FABRLiveStream::SetRenderRateScale(double InNewRate)
```

AST · строки 1777–1786

```
1779 Объявляет — FTimeRange pr = Info->ABRGetSupportedRenderRateScale();
1780 Если (pr.IsValid())
1782   Объявляет — double MinAllowed = pr.Start.GetAsSeconds(1.0);
1783   Объявляет — double MaxAllowed = pr.End.GetAsSeconds(1.0);
1784   Вызывает Info->ABRSetRenderRateScale(Utils::Min(Utils::Max(MinAllowed, InNewRate), MaxAllowed))
```

<a id="sym-443062"></a>

## Electra::FABRLiveStream::CalculateCatchupPlayRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 1788 · function

```
double Electra::FABRLiveStream::CalculateCatchupPlayRate(const FLatencyConfiguration & InCfg,double Distance)
```

AST · строки 1788–1800

```
1790 Объявляет — const double PlayRate = Distance >= 0.0 ? InCfg.MaxPlayRate - 1.0 : 1.0 - InCfg.MinPlayRate;
1798 Объявляет — const double Rate = (1.0 - PlayRate) + (2.0 * PlayRate) / (1.0 + FMath::Pow(DOUBLE_EULERS_NUMBER, Distance * -5.0));
1799 Возвращает Rate
```

<a id="sym-443063"></a>

## Electra::FABRLiveStream::DebugPrint

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.cpp, строка 1804 · function

```
void Electra::FABRLiveStream::DebugPrint(void * pThat,void (* pPrintFN)(void * pThat,const char * pFmt,...))
```

AST · строки 1804–1835

```
1806 Объявляет — const EStreamType StreamType = GetPrimaryStreamType();
1807 Объявляет — const FStreamWorkVars* WorkVars = GetWorkVars(StreamType);
1809 Вызывает pPrintFN(pThat, "===== (LL) Live ABR state =====")
1811 Вызывает pPrintFN(pThat, "Buffering: %d", bIsBuffering)
1812 Вызывает pPrintFN(pThat, "Rebuffering: %d", bIsRebuffering)
1813 Вызывает pPrintFN(pThat, "Seeking: %d", bIsSeeking)
1814 Вызывает pPrintFN(pThat, "Paused: %d", bIsPaused)
1816 Вызывает pPrintFN(pThat, "   Low latency: %s", WorkVars->bIsLowLatencyEnabled ? "Yes" : "No")
1817 Вызывает pPrintFN(pThat, "  Live latency: %.3f", Info->ABRGetLatency().GetAsSeconds())
1818 Вызывает pPrintFN(pThat, "Target latency: %.3f", LatencyConfig.TargetLatency)
1819 Вызывает pPrintFN(pThat, "  Play on edge: %s", Info->ABRShouldPlayOnLiveEdge() ? "Yes" : "No")
1820 Вызывает pPrintFN(pThat, "  Catchup rate: %.3f", Info->ABRGetRenderRateScale())
1821 Вызывает pPrintFN(pThat, "Network latency: %.3f", WorkVars->AverageLatency.GetWeightedMax(DefaultNetworkLatency))
1822 Вызывает pPrintFN(pThat, " Num rebuffers: %d", WorkVars->NumSegmentsRebuffered)
1823 Объявляет — bool bEOS = false;
1824 Объявляет — double Dur = GetPlayablePlayerDuration(bEOS, GetPrimaryStreamType());
1825 Вызывает pPrintFN(pThat, "Duration avail: %.3f, EOS=%d", Dur, bEOS)
1826 Ветка препроцессора — #if 0
1827   Объявляет — int32 Gain, Trend;
1828   Объявляет — bool bStable = HasStableBuffer(Gain, Trend, StreamType, 0.0);
1829   Объявляет — const char* TrendChars[5] = { "dropping", "draining", "same", "gaining", "rising" };
1830   Вызывает pPrintFN(pThat, " Buffer stable: %d %s(%d) %d%% gain", bStable, TrendChars[Trend+2], Trend, Gain)
1832 Вызывает pPrintFN(pThat, " ll min: %.3f, max: %.3f", LatencyConfig.MinLatency, LatencyConfig.MaxLatency)
1833 Вызывает pPrintFN(pThat, " pr min: %.3f, max: %.3f", LatencyConfig.MinPlayRate, LatencyConfig.MaxPlayRate)
```

<a id="sym-443064"></a>

## Electra::IABRLiveStream::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.h, строка 13 · prototype

```
IABRLiveStream * Electra::IABRLiveStream::Create(IABRInfoInterface * InIInfo,EMediaFormatType InFormatType,EABRPresentationType InPresentationType)
```

[Разбор связанной реализации](symbols-0444.md#sym-443032)

<a id="sym-443065"></a>

## Electra::IABRLiveStream::~IABRLiveStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRLiveStream.h, строка 14 · prototype

```
Electra::IABRLiveStream::~IABRLiveStream()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-443066"></a>

## Electra::TRollingAverage::TRollingAverage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 16 · function

```
Electra::TRollingAverage::TRollingAverage()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–17

```
17 Вызывает Reset()
```

<a id="sym-443067"></a>

## Electra::TRollingAverage::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 19 · function

```
void Electra::TRollingAverage::Reset()
```

AST · строки 19–23

```
21 Записывает в Avg значение Min = Max = T(0)
22 Записывает в N значение 0
```

<a id="sym-443068"></a>

## Electra::TRollingAverage::AddValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 25 · function

```
T Electra::TRollingAverage::AddValue(T InNewValue)
```

AST · строки 25–44

```
27 Если (++N == 1)
29   Записывает в Avg значение Min = Max = InNewValue
31 Иначе
33   Если (InNewValue < Min)
35     Записывает в Min значение InNewValue
37   Если (InNewValue > Max)
39     Записывает в Max значение InNewValue
41   Записывает в Avg значение Avg + ((InNewValue - Avg) / N)
43 Возвращает Avg
```

<a id="sym-443069"></a>

## Electra::TRollingAverage::GetAverage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 46 · function

```
T Electra::TRollingAverage::GetAverage() const
```

AST · строки 46–49

```
48 Возвращает Avg
```

<a id="sym-443070"></a>

## Electra::TRollingAverage::GetMin

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 51 · function

```
T Electra::TRollingAverage::GetMin() const
```

AST · строки 51–54

```
53 Возвращает Min
```

<a id="sym-443071"></a>

## Electra::TRollingAverage::GetMax

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 56 · function

```
T Electra::TRollingAverage::GetMax() const
```

AST · строки 56–59

```
58 Возвращает Max
```

<a id="sym-443072"></a>

## Electra::TRollingAverage::GetNumSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 61 · function

```
int32 Electra::TRollingAverage::GetNumSamples() const
```

AST · строки 61–64

```
63 Возвращает N
```

<a id="sym-443073"></a>

## Electra::TSimpleMovingAverage::TSimpleMovingAverage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 77 · function

```
Electra::TSimpleMovingAverage::TSimpleMovingAverage(int32 maxNumSMASamples=kMaxSMASamples)
```

AST · строки 77–82

```
78 Инициализирует — : MaxSamples(maxNumSMASamples)
80 Вызывает SimpleMovingAverage.Resize(MaxSamples)
81 Записывает в LastSample значение T(0)
```

<a id="sym-443074"></a>

## Electra::TSimpleMovingAverage::TSimpleMovingAverage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 84 · function

```
Electra::TSimpleMovingAverage::TSimpleMovingAverage(const TSimpleMovingAverage & Other)
```

Передаёт управление InternalCopy с аргументами Other. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает InternalCopy(Other)
```

<a id="sym-443075"></a>

## Electra::TSimpleMovingAverage::Resize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 89 · function

```
void Electra::TSimpleMovingAverage::Resize(int32 maxSMASamples)
```

AST · строки 89–95

```
91 Объявляет — FScopeLock lock(&CriticalSection);
92 Записывает в MaxSamples значение maxSMASamples
93 Вызывает SimpleMovingAverage.Clear()
94 Вызывает SimpleMovingAverage.Resize(MaxSamples)
```

<a id="sym-443076"></a>

## Electra::TSimpleMovingAverage::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 97 · function

```
void Electra::TSimpleMovingAverage::Reset()
```

AST · строки 97–101

```
99 Объявляет — FScopeLock lock(&CriticalSection);
100 Вызывает SimpleMovingAverage.Clear()
```

<a id="sym-443077"></a>

## Electra::TSimpleMovingAverage::InitializeTo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 103 · function

```
void Electra::TSimpleMovingAverage::InitializeTo(const T & v)
```

AST · строки 103–108

```
105 Объявляет — FScopeLock lock(&CriticalSection);
106 Вызывает Reset()
107 Вызывает AddValue(v)
```

<a id="sym-443078"></a>

## Electra::TSimpleMovingAverage::AddValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 111 · function

```
void Electra::TSimpleMovingAverage::AddValue(const T & value)
```

AST · строки 111–126

```
113 Объявляет — FScopeLock lock(&CriticalSection);
115 Записывает в LastSample значение value
117 Если (SimpleMovingAverage.Capacity())
119   Если (SimpleMovingAverage.Num() >= MaxSamples)
121     Вызывает SimpleMovingAverage.Pop()
123   Вызывает check(!SimpleMovingAverage.IsFull())
124   Вызывает SimpleMovingAverage.Push(LastSample)
```

<a id="sym-443079"></a>

## Electra::TSimpleMovingAverage::GetLastSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 129 · function

```
T Electra::TSimpleMovingAverage::GetLastSample(T V=T (0)) const
```

AST · строки 129–133

```
131 Объявляет — FScopeLock lock(&CriticalSection);
132 Возвращает SimpleMovingAverage.Num() ? LastSample : V
```

<a id="sym-443080"></a>

## Electra::TSimpleMovingAverage::GetSMA

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 139 · function

```
T Electra::TSimpleMovingAverage::GetSMA(T V=T (0)) const
```

AST · строки 139–152

```
141 Объявляет — FScopeLock lock(&CriticalSection);
142 Если (SimpleMovingAverage.Num())
144   Объявляет — T sum = 0;
145   Цикл — for(int32 i=0; i<SimpleMovingAverage.Num(); ++i)
147     Обновляет sum операцией += с SimpleMovingAverage[i]
149   Возвращает T(sum / SimpleMovingAverage.Num())
151 Возвращает V
```

<a id="sym-443081"></a>

## Electra::TSimpleMovingAverage::GetAverage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 153 · function

```
T Electra::TSimpleMovingAverage::GetAverage(T V=T (0)) const
```

Возвращает результат GetSMA с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает GetSMA(V)
```

<a id="sym-443082"></a>

## Electra::TSimpleMovingAverage::GetWMA

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 162 · function

```
T Electra::TSimpleMovingAverage::GetWMA(T V=T (0)) const
```

AST · строки 162–176

```
164 Объявляет — FScopeLock lock(&CriticalSection);
165 Объявляет — int32 iMax=SimpleMovingAverage.Num();
166 Если (iMax)
168   Объявляет — T sum = 0;
169   Цикл — for(int32 i=0; i<iMax; ++i)
171     Обновляет sum операцией += с SimpleMovingAverage[i] * (i+1)
173   Возвращает T(sum / ((iMax * (iMax+1) / 2)))
175 Возвращает V
```

<a id="sym-443083"></a>

## Electra::TSimpleMovingAverage::InternalCopy

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 184 · function

```
void Electra::TSimpleMovingAverage::InternalCopy(const TSimpleMovingAverage & Other)
```

AST · строки 184–193

```
186 Объявляет — FScopeLock l1(&CriticalSection);
187 Объявляет — FScopeLock l2(&Other.CriticalSection);
189 Записывает в MaxSamples значение Other.kMaxSMASamples
190 Записывает в LastSample значение Other.LastSample
191 Вызывает SimpleMovingAverage.Resize(MaxSamples)
192 Вызывает SimpleMovingAverage.AppendFirstElements(Other.SimpleMovingAverage)
```

<a id="sym-443084"></a>

## Electra::TValueHistory::TValueHistory

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 208 · function

```
Electra::TValueHistory::TValueHistory(int32 InMaxSamples=5)
```

AST · строки 208–213

```
210 Вызывает check(InMaxSamples)
211 Записывает в MaxSamples значение InMaxSamples
212 Вызывает Samples.Reserve(MaxSamples)
```

<a id="sym-443085"></a>

## Electra::TValueHistory::TValueHistory

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 216 · function

```
Electra::TValueHistory::TValueHistory(const TValueHistory & Other)
```

Передаёт управление InternalCopy с аргументами Other. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает InternalCopy(Other)
```

<a id="sym-443086"></a>

## Electra::TValueHistory::Resize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 222 · function

```
void Electra::TValueHistory::Resize(int32 InMaxSamples)
```

AST · строки 222–230

```
224 Вызывает check(InMaxSamples)
225 Объявляет — FScopeLock lock(&Lock);
226 Вызывает Samples.Reset(InMaxSamples)
227 Записывает в MaxSamples значение InMaxSamples
228 Записывает в NextIndex значение 0
229 Записывает в CurrentSortOrder значение ESortOrder::Index
```

<a id="sym-443087"></a>

## Electra::TValueHistory::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 232 · function

```
void Electra::TValueHistory::Reset()
```

AST · строки 232–238

```
234 Объявляет — FScopeLock lock(&Lock);
235 Вызывает Samples.Reset()
236 Записывает в NextIndex значение 0
237 Записывает в CurrentSortOrder значение ESortOrder::Index
```

<a id="sym-443088"></a>

## Electra::TValueHistory::InitializeTo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 240 · function

```
void Electra::TValueHistory::InitializeTo(const T & v)
```

AST · строки 240–245

```
242 Объявляет — FScopeLock lock(&Lock);
243 Вызывает Reset()
244 Вызывает AddValue(v)
```

<a id="sym-443089"></a>

## Electra::TValueHistory::AddValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 247 · function

```
void Electra::TValueHistory::AddValue(const T & value)
```

AST · строки 247–263

```
249 Объявляет — FScopeLock lock(&Lock);
251 Вызывает SortByIndex()
252 Если (MaxSamples)
254   Цикл с условием — while(Samples.Num() >= MaxSamples)
256     Вызывает Samples.RemoveAt(0)
258   Объявляет — FSample s;
259   Записывает в s.Value значение value
260   Записывает в s.Index значение ++NextIndex
261   Вызывает Samples.Emplace(MoveTemp(s))
```

<a id="sym-443090"></a>

## Electra::TValueHistory::GetWeightedMax

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 265 · function

```
T Electra::TValueHistory::GetWeightedMax(T V=T (0)) const
```

AST · строки 265–270

```
267 Объявляет — FScopeLock lock(&Lock);
268 Вызывает SortByValueDescending()
269 Возвращает InternalWMA(V)
```

<a id="sym-443091"></a>

## Electra::TValueHistory::GetSMA

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 272 · function

```
T Electra::TValueHistory::GetSMA(T V=T (0)) const
```

AST · строки 272–286

```
274 Объявляет — FScopeLock lock(&Lock);
275 Объявляет — int32 iMax=Samples.Num();
276 Если (iMax)
278   Объявляет — T sum = 0;
279   Цикл — for(int32 i=0; i<iMax; ++i)
281     Обновляет sum операцией += с Samples[i].Value
283   Возвращает T(sum / iMax)
285 Возвращает V
```

<a id="sym-443092"></a>

## Electra::TValueHistory::GetWMA

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 288 · function

```
T Electra::TValueHistory::GetWMA(T V=T (0)) const
```

AST · строки 288–293

```
290 Объявляет — FScopeLock lock(&Lock);
291 Вызывает SortByIndex()
292 Возвращает InternalWMA(V)
```

<a id="sym-443093"></a>

## Electra::TValueHistory::InternalCopy

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 307 · function

```
void Electra::TValueHistory::InternalCopy(const TValueHistory & Other)
```

AST · строки 307–316

```
309 Объявляет — FScopeLock lock1(&Lock);
310 Объявляет — FScopeLock lock2(&Other.Lock);
312 Записывает в Samples значение Other.Samples
313 Записывает в NextIndex значение Other.NextIndex
314 Записывает в MaxSamples значение Other.MaxSamples
315 Записывает в CurrentSortOrder значение Other.CurrentSortOrder
```

<a id="sym-443094"></a>

## Electra::TValueHistory::InternalWMA

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 318 · function

```
T Electra::TValueHistory::InternalWMA(T V=T (0)) const
```

AST · строки 318–331

```
320 Объявляет — int32 iMax=Samples.Num();
321 Если (iMax)
323   Объявляет — T sum = 0;
324   Цикл — for(int32 i=0; i<iMax; ++i)
326     Обновляет sum операцией += с Samples[i].Value * (i+1)
328   Возвращает T(sum / ((iMax * (iMax+1) / 2)))
330 Возвращает V
```

<a id="sym-443095"></a>

## Electra::TValueHistory::SortByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 333 · function

```
void Electra::TValueHistory::SortByIndex() const
```

AST · строки 333–340

```
335 Если (CurrentSortOrder != ESortOrder::Index)
337   Записывает в CurrentSortOrder значение ESortOrder::Index
338   Вызывает Samples.Sort([](const FSample& a, const FSample&b) { return a.Index < b.Index; })
```

<a id="sym-443096"></a>

## Electra::TValueHistory::SortByIndex::__anon7353f9210202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 338 · function

```
Electra::TValueHistory::SortByIndex::__anon7353f9210202(const FSample& a, const FSample&b)
```

Лямбда AST · строки 338–338

```
338 Захват лямбды — []
338 Возвращает a.Index < b.Index
```

<a id="sym-443097"></a>

## Electra::TValueHistory::SortByValueDescending

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 342 · function

```
void Electra::TValueHistory::SortByValueDescending() const
```

AST · строки 342–349

```
344 Если (CurrentSortOrder != ESortOrder::Value)
346   Записывает в CurrentSortOrder значение ESortOrder::Value
347   Вызывает Samples.Sort([](const FSample& a, const FSample&b) { return b.Value < a.Value; })
```

<a id="sym-443098"></a>

## Electra::TValueHistory::SortByValueDescending::__anon7353f9210302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 347 · function

```
Electra::TValueHistory::SortByValueDescending::__anon7353f9210302(const FSample& a, const FSample&b)
```

Лямбда AST · строки 347–347

```
347 Захват лямбды — []
347 Возвращает b.Value < a.Value
```

<a id="sym-443099"></a>

## Electra::FChunkedDownloadBandwidthCalculator::FChunkedDownloadBandwidthCalculator

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 364 · function

```
Electra::FChunkedDownloadBandwidthCalculator::FChunkedDownloadBandwidthCalculator(const Metrics::FSegmentDownloadStats & InSegmentStats)
```

AST · строки 364–366

```
365 Инициализирует — : SegmentStats(InSegmentStats)
366 Пустое тело функции.
```

<a id="sym-443100"></a>

## Electra::FChunkedDownloadBandwidthCalculator::Calculate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 368 · function

```
double Electra::FChunkedDownloadBandwidthCalculator::Calculate()
```

AST · строки 368–521

```
370 Операция — struct FE { double T; double Bps; const double GetY() const { return Bps; } }
377 Объявляет — TArray<FE> Throughput;
379 Записывает в TimeUntilFirstByte значение SegmentStats.TimeToFirstByte
380 Записывает в LastAvailByteCount значение SegmentStats.TimingTraces.Num() ? SegmentStats.TimingTraces.Last().TotalBytesAdded : 0
381 Объявляет — int32 StartTrace = 0;
382 Объявляет — bool bDone = false;
383 Цикл — for(int32 nC=0; !bDone && nC<SegmentStats.MovieChunkInfos.Num(); )
385   Объявляет — int32 firstNC = nC;
386   Объявляет — int32 chkIdx0 = GetDownloadChunkIndexForPos(SegmentStats.MovieChunkInfos[nC].PayloadStartOffset, StartTrace);
387   Если (chkIdx0 < 0)
389     Выходит из ближайшего цикла или switch — break;
391   Объявляет — int32 chkIdx1 = -1;
392   Цикл с условием — while(!bDone && nC<SegmentStats.MovieChunkInfos.Num())
394     Записывает в chkIdx1 значение GetDownloadChunkIndexForPos(SegmentStats.MovieChunkInfos[nC].PayloadEndOffset, chkIdx0)
395     Если (chkIdx1 < 0)
397       Записывает в bDone значение true
398       Выходит из ближайшего цикла или switch — break;
400     Объявляет — int32 nextC;
401     Цикл — for(nextC=nC+1; nextC<SegmentStats.MovieChunkInfos.Num(); ++nextC)
403       Объявляет — int32 chkIdxN = GetDownloadChunkIndexForPos(SegmentStats.MovieChunkInfos[nextC].PayloadEndOffset, chkIdx1);
404       Если (chkIdxN != chkIdx1)
406         Выходит из ближайшего цикла или switch — break;
410     Объявляет — const double minDl = 0.001;
411     Объявляет — double dlStart = chkIdx1 != chkIdx0 ? SegmentStats.TimingTraces[chkIdx0].TimeSinceStart : chkIdx0 ? SegmentStats.TimingTraces[chkIdx0 - 1].TimeSinceStart : SegmentStats.TimeToFirstByte;
412     Объявляет — double dlDur = SegmentStats.TimingTraces[chkIdx1].TimeSinceStart - dlStart;
413     Записывает в nC значение nextC
414     Если (dlDur > minDl)
416       Объявляет — int64 dlNum = SegmentStats.TimingTraces[chkIdx1].TotalBytesAdded - SegmentStats.MovieChunkInfos[firstNC].HeaderOffset;
417       Объявляет — FE fe;
418       Записывает в fe.T значение dlStart - SegmentStats.TimeToFirstByte
419       Записывает в fe.Bps значение dlNum * 8.0 / dlDur
420       Вызывает Throughput.Emplace(MoveTemp(fe))
421       Выходит из ближайшего цикла или switch — break;
423     Иначе
425       Объявляет — int x=0;
428   Записывает в StartTrace значение chkIdx1
432 Операция — class FInterquartileRange { public: void Apply(TArray<FE>& Out, const TArray<FE>& In) { Out = In; const int32 N = Out.Num(); if (N > 2) { Out.Sort([](const FE& e1, const FE& e2) { return e1.GetY() < e2.GetY(); }); double Q1, Q3; int32 R = N % 4; if (R > 1) { Q1 = Out[N / 4].GetY(); Q3 = Out[3*N / 4].GetY(); } else { int32 N1 = N / 4; int32 N3 = 3*N / 4; Q1 = (Out[N1 - 1].GetY() + Out[N1].GetY()) / 2.0; Q3 = (R == 0 ? (Out[N3-1].GetY() + Out[N3].GetY()) : (Out[N3].GetY() + Out[N3+1].GetY())) / 2.0; } Out.Reset(); for(auto& E : In) { if (E.GetY() >= Q1 && E.GetY() <= Q3) { Out.Add(E); } } check(Out.Num()); } } }
470 Объявляет — TArray<FE> Filtered;
471 Объявляет — FInterquartileRange Filter;
472 Вызывает Filter.Apply(Filtered, Throughput)
475 Ветка препроцессора — #if 0
476   Объявляет — double sx = 0.0;
477   Объявляет — double sy = 0.0;
478   Объявляет — double sxy = 0.0;
479   Объявляет — double sx2 = 0.0;
480   Объявляет — double N = Throughput.Num();
481   Перебор — for(auto& tp : Throughput)
483     Обновляет sx операцией += с tp.T
484     Обновляет sy операцией += с tp.Bps
485     Обновляет sxy операцией += с tp.T * tp.Bps
486     Записывает в sx2 значение tp.T * tp.T
488   Объявляет — double M = (N * sxy - sx * sy) / (N * sx2 - sx * sx);
489   Объявляет — double B = (sy - M * sx) / N;
491   Объявляет — double lrls = B + M * 0.5;
492   Возвращает lrls
495   Ветка препроцессора — #elif 1
496     Объявляет — double Average = -1.0;
497     Если (Throughput.Num())
499       Записывает в Average значение 0.0
500       Цикл — for(int32 i=0; i<Throughput.Num(); ++i)
502         Обновляет Average операцией += с Throughput[i].Bps
504       Записывает в Average значение Average / Throughput.Num()
506     Возвращает Average
508     Ветка препроцессора — #elif 1
509       Объявляет — double HarmonicMean = -1.0;
510       Если (Throughput.Num())
512         Записывает в HarmonicMean значение 0.0
513         Цикл — for(int32 i=0; i<Throughput.Num(); ++i)
515           Обновляет HarmonicMean операцией += с 1.0 / Throughput[i].Bps
517         Записывает в HarmonicMean значение Throughput.Num() / HarmonicMean
519       Возвращает HarmonicMean
```

<a id="sym-443101"></a>

## Electra::FChunkedDownloadBandwidthCalculator::Calculate::FE::GetY

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 374 · function

```
const double Electra::FChunkedDownloadBandwidthCalculator::Calculate::FE::GetY() const
```

AST · строки 374–375

```
375 Возвращает Bps
```

<a id="sym-443102"></a>

## Electra::FChunkedDownloadBandwidthCalculator::Calculate::FInterquartileRange::Apply

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 435 · function

```
void Electra::FChunkedDownloadBandwidthCalculator::Calculate::FInterquartileRange::Apply(TArray<FE> & Out,const TArray<FE> & In)
```

AST · строки 435–466

```
437 Записывает в Out значение In
438 Объявляет — const int32 N = Out.Num();
439 Если (N > 2)
441   Вызывает Out.Sort([](const FE& e1, const FE& e2) { return e1.GetY() < e2.GetY(); })
442   Объявляет — double Q1, Q3;
443   Объявляет — int32 R = N % 4;
444   Если (R > 1)
446     Записывает в Q1 значение Out[N / 4].GetY()
447     Записывает в Q3 значение Out[3*N / 4].GetY()
449   Иначе
451     Объявляет — int32 N1 = N / 4;
452     Объявляет — int32 N3 = 3*N / 4;
453     Записывает в Q1 значение (Out[N1 - 1].GetY() + Out[N1].GetY()) / 2.0
454     Записывает в Q3 значение (R == 0 ? (Out[N3-1].GetY() + Out[N3].GetY()) : (Out[N3].GetY() + Out[N3+1].GetY())) / 2.0
456   Вызывает Out.Reset()
457   Перебор — for(auto& E : In)
459     Если (E.GetY() >= Q1 && E.GetY() <= Q3)
461       Вызывает Out.Add(E)
464   Вызывает check(Out.Num())
```

<a id="sym-443103"></a>

## Electra::FChunkedDownloadBandwidthCalculator::Calculate::FInterquartileRange::Apply::__anon7353f9210402

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 441 · function

```
Electra::FChunkedDownloadBandwidthCalculator::Calculate::FInterquartileRange::Apply::__anon7353f9210402(const FE& e1, const FE& e2)
```

Лямбда AST · строки 441–441

```
441 Захват лямбды — []
441 Возвращает e1.GetY() < e2.GetY()
```

<a id="sym-443104"></a>

## Electra::FChunkedDownloadBandwidthCalculator::GetDownloadChunkIndexForPos

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRStatisticTypes.h, строка 524 · function

```
int32 Electra::FChunkedDownloadBandwidthCalculator::GetDownloadChunkIndexForPos(int64 InByteOffset,int32 InStartAtTrace)
```

AST · строки 524–537

```
526 Если (InByteOffset <= LastAvailByteCount)
528   Цикл — for(int32 i=InStartAtTrace; i<SegmentStats.TimingTraces.Num(); ++i)
530     Если (InByteOffset <= SegmentStats.TimingTraces[i].TotalBytesAdded)
532       Возвращает i
536 Возвращает -1
```

<a id="sym-443105"></a>

## Electra::FABROnDemandPlus::FABROnDemandPlus

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 39 · prototype

```
Electra::FABROnDemandPlus::FABROnDemandPlus(IABRInfoInterface * InInfo,EMediaFormatType InFormatType,EABRPresentationType InPresentationType)
```

[Разбор связанной реализации](symbols-0444.md#sym-443146)

<a id="sym-443106"></a>

## Electra::FABROnDemandPlus::~FABROnDemandPlus

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 40 · prototype

```
Electra::FABROnDemandPlus::~FABROnDemandPlus()
```

[Разбор связанной реализации](symbols-0444.md#sym-443147)

<a id="sym-443107"></a>

## Electra::FABROnDemandPlus::ReportDownloadProgress

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 42 · prototype

```
FABRDownloadProgressDecision Electra::FABROnDemandPlus::ReportDownloadProgress(const Metrics::FSegmentDownloadStats & SegmentDownloadStats)
```

[Разбор связанной реализации](symbols-0444.md#sym-443149)

<a id="sym-443108"></a>

## Electra::FABROnDemandPlus::ReportDownloadEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 43 · prototype

```
void Electra::FABROnDemandPlus::ReportDownloadEnd(const Metrics::FSegmentDownloadStats & SegmentDownloadStats)
```

[Разбор связанной реализации](symbols-0444.md#sym-443150)

<a id="sym-443109"></a>

## Electra::FABROnDemandPlus::ReportBufferingStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 44 · prototype

```
void Electra::FABROnDemandPlus::ReportBufferingStart(Metrics::EBufferingReason BufferingReason)
```

[Разбор связанной реализации](symbols-0444.md#sym-443151)

<a id="sym-443110"></a>

## Electra::FABROnDemandPlus::ReportBufferingEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 45 · prototype

```
void Electra::FABROnDemandPlus::ReportBufferingEnd(Metrics::EBufferingReason BufferingReason)
```

[Разбор связанной реализации](symbols-0444.md#sym-443152)

<a id="sym-443111"></a>

## Electra::FABROnDemandPlus::ReportPlaybackPaused

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 46 · prototype

```
void Electra::FABROnDemandPlus::ReportPlaybackPaused()
```

[Разбор связанной реализации](symbols-0444.md#sym-443153)

<a id="sym-443112"></a>

## Electra::FABROnDemandPlus::ReportPlaybackResumed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 47 · prototype

```
void Electra::FABROnDemandPlus::ReportPlaybackResumed()
```

[Разбор связанной реализации](symbols-0444.md#sym-443154)

<a id="sym-443113"></a>

## Electra::FABROnDemandPlus::ReportPlaybackEnded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 48 · prototype

```
void Electra::FABROnDemandPlus::ReportPlaybackEnded()
```

[Разбор связанной реализации](symbols-0444.md#sym-443155)

<a id="sym-443114"></a>

## Electra::FABROnDemandPlus::GetMinBufferTimeForPlayback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 50 · prototype

```
FTimeValue Electra::FABROnDemandPlus::GetMinBufferTimeForPlayback(IAdaptiveStreamSelector::EMinBufferType InBufferingType,FTimeValue InDefaultMBT)
```

[Разбор связанной реализации](symbols-0444.md#sym-443168)

<a id="sym-443115"></a>

## Electra::FABROnDemandPlus::GetRebufferAction

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 51 · prototype

```
IAdaptiveStreamSelector::FRebufferAction Electra::FABROnDemandPlus::GetRebufferAction()
```

[Разбор связанной реализации](symbols-0444.md#sym-443169)

<a id="sym-443116"></a>

## Electra::FABROnDemandPlus::PeriodicHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 52 · prototype

```
IAdaptiveStreamSelector::EHandlingAction Electra::FABROnDemandPlus::PeriodicHandle()
```

[Разбор связанной реализации](symbols-0444.md#sym-443170)

<a id="sym-443117"></a>

## Electra::FABROnDemandPlus::DebugPrint

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 53 · prototype

```
void Electra::FABROnDemandPlus::DebugPrint(void * pThat,void (* pPrintFN)(void * pThat,const char * pFmt,...))
```

[Разбор связанной реализации](symbols-0444.md#sym-443172)

<a id="sym-443118"></a>

## Electra::FABROnDemandPlus::RepresentationsChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 55 · prototype

```
void Electra::FABROnDemandPlus::RepresentationsChanged(EStreamType InStreamType,TSharedPtrTS<IManifest::IPlayPeriod> InCurrentPlayPeriod)
```

[Разбор связанной реализации](symbols-0444.md#sym-443156)

<a id="sym-443119"></a>

## Electra::FABROnDemandPlus::SetBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 56 · prototype

```
void Electra::FABROnDemandPlus::SetBandwidth(int64 bitsPerSecond)
```

[Разбор связанной реализации](symbols-0444.md#sym-443157)

<a id="sym-443120"></a>

## Electra::FABROnDemandPlus::SetForcedNextBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 57 · prototype

```
void Electra::FABROnDemandPlus::SetForcedNextBandwidth(int64 bitsPerSecond,double minBufferTimeBeforePlayback)
```

[Разбор связанной реализации](symbols-0444.md#sym-443158)

<a id="sym-443121"></a>

## Electra::FABROnDemandPlus::GetLastBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 58 · prototype

```
int64 Electra::FABROnDemandPlus::GetLastBandwidth()
```

[Разбор связанной реализации](symbols-0444.md#sym-443159)

<a id="sym-443122"></a>

## Electra::FABROnDemandPlus::GetAverageBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 59 · prototype

```
int64 Electra::FABROnDemandPlus::GetAverageBandwidth()
```

[Разбор связанной реализации](symbols-0444.md#sym-443160)

<a id="sym-443123"></a>

## Electra::FABROnDemandPlus::GetAverageThroughput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 60 · prototype

```
int64 Electra::FABROnDemandPlus::GetAverageThroughput()
```

[Разбор связанной реализации](symbols-0444.md#sym-443161)

<a id="sym-443124"></a>

## Electra::FABROnDemandPlus::GetAverageLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 61 · prototype

```
double Electra::FABROnDemandPlus::GetAverageLatency()
```

[Разбор связанной реализации](symbols-0444.md#sym-443162)

<a id="sym-443125"></a>

## Electra::FABROnDemandPlus::PrepareStreamCandidateList

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 63 · prototype

```
void Electra::FABROnDemandPlus::PrepareStreamCandidateList(TArray<TSharedPtrTS<FABRStreamInformation>> & OutCandidates,EStreamType StreamType,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const FTimeValue & TimeNow)
```

[Разбор связанной реализации](symbols-0444.md#sym-443163)

<a id="sym-443126"></a>

## Electra::FABROnDemandPlus::EvaluateForError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 64 · prototype

```
IAdaptiveStreamSelector::ESegmentAction Electra::FABROnDemandPlus::EvaluateForError(TArray<TSharedPtrTS<FABRStreamInformation>> & InOutCandidates,EStreamType StreamType,FTimeValue & OutDelay,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const TSharedPtrTS<const IStreamSegment> & CurrentSegment,const FTimeValue & TimeNow)
```

[Разбор связанной реализации](symbols-0444.md#sym-443164)

<a id="sym-443127"></a>

## Electra::FABROnDemandPlus::EvaluateForQuality

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 65 · prototype

```
IAdaptiveStreamSelector::ESegmentAction Electra::FABROnDemandPlus::EvaluateForQuality(TArray<TSharedPtrTS<FABRStreamInformation>> & InOutCandidates,EStreamType StreamType,FTimeValue & OutDelay,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const TSharedPtrTS<const IStreamSegment> & CurrentSegment,const FTimeValue & TimeNow)
```

[Разбор связанной реализации](symbols-0444.md#sym-443165)

<a id="sym-443128"></a>

## Electra::FABROnDemandPlus::PerformSelection

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 66 · prototype

```
IAdaptiveStreamSelector::ESegmentAction Electra::FABROnDemandPlus::PerformSelection(const TArray<TSharedPtrTS<FABRStreamInformation>> & InCandidates,EStreamType StreamType,FTimeValue & OutDelay,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const TSharedPtrTS<const IStreamSegment> & CurrentSegment,const FTimeValue & TimeNow)
```

[Разбор связанной реализации](symbols-0444.md#sym-443166)

<a id="sym-443129"></a>

## Electra::FABROnDemandPlus::FStreamWorkVars::FStreamWorkVars

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 79 · function

```
Electra::FABROnDemandPlus::FStreamWorkVars::FStreamWorkVars()
```

AST · строки 79–86

```
81 Объявляет — const int32 HistorySize = 5;
82 Вызывает AverageBandwidth.Resize(HistorySize)
83 Объявляет — const int32 LatencyHistorySize = 5;
84 Вызывает AverageLatency.Resize(LatencyHistorySize)
85 Вызывает Reset()
```

<a id="sym-443130"></a>

## Electra::FABROnDemandPlus::FStreamWorkVars::ClearForNextDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 88 · function

```
void Electra::FABROnDemandPlus::FStreamWorkVars::ClearForNextDownload()
```

AST · строки 88–97

```
90 Записывает в QualityIndexDownloading значение 0
91 Записывает в BitrateDownloading значение 0
92 Записывает в Decision значение EDecision::AllGood
93 Записывает в bSufferedRebuffering значение false
94 Записывает в bRebufferingPenaltyApplied значение false
95 Записывает в bWentIntoOvertime значение false
96 Вызывает StreamReaderDecision.Reset()
```

<a id="sym-443131"></a>

## Electra::FABROnDemandPlus::FStreamWorkVars::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 98 · function

```
void Electra::FABROnDemandPlus::FStreamWorkVars::Reset()
```

AST · строки 98–107

```
100 Вызывает ClearForNextDownload()
101 Вызывает AverageSegmentDuration.SetToInvalid()
102 Записывает в LowestQualityStreamBitrate значение 0
103 Записывает в HighestQualityStreamBitrate значение 0
104 Записывает в NumQualities значение 0
105 Записывает в NumConsecutiveSegmentErrors значение 0
```

<a id="sym-443132"></a>

## Electra::FABROnDemandPlus::FStreamWorkVars::ApplyRebufferingPenalty

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 109 · function

```
void Electra::FABROnDemandPlus::FStreamWorkVars::ApplyRebufferingPenalty(const TArray<TSharedPtrTS<FABRStreamInformation>> & InCandidates,int32 NumLevelsToDrop)
```

AST · строки 109–121

```
112 Объявляет — FScopeLock lock(&Lock);
113 Если (!bRebufferingPenaltyApplied)
115   Записывает в bRebufferingPenaltyApplied значение true
116   Объявляет — int32 DropQDownBitrate = QualityIndexDownloading >= NumLevelsToDrop ? InCandidates[QualityIndexDownloading - NumLevelsToDrop]->Bitrate : BitrateDownloading;
117   Вызывает AverageBandwidth.Reset()
118   Объявляет — int64 nv = Utils::Min(BitrateDownloading / 2, DropQDownBitrate);
119   Вызывает AverageBandwidth.AddValue(nv)
```

<a id="sym-443133"></a>

## Electra::FABROnDemandPlus::GetQualityIndexForBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 148 · function

```
int32 Electra::FABROnDemandPlus::GetQualityIndexForBitrate(EStreamType InStreamType,int32 InForBitrate)
```

AST · строки 148–153

```
150 Объявляет — const TArray<TSharedPtrTS<FABRStreamInformation>>& StreamInfos = Info->GetStreamInformations(InStreamType);
151 Объявляет — const TSharedPtrTS<FABRStreamInformation>* Stream = StreamInfos.FindByPredicate([InForBitrate](const TSharedPtrTS<FABRStreamInformation>& InInfo) { return InForBitrate == InInfo->Bitrate;} );
152 Возвращает Stream ? (*Stream)->QualityIndex : -1
```

<a id="sym-443134"></a>

## Electra::FABROnDemandPlus::GetQualityIndexForBitrate::__anonfdc07a9c0102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 151 · function

```
Electra::FABROnDemandPlus::GetQualityIndexForBitrate::__anonfdc07a9c0102(const TSharedPtrTS<FABRStreamInformation>& InInfo)
```

Лямбда AST · строки 151–151

```
151 Захват лямбды — [InForBitrate]
151 Возвращает InForBitrate == InInfo->Bitrate
```

<a id="sym-443135"></a>

## Electra::FABROnDemandPlus::GetStreamInfoForQualityIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 155 · function

```
TSharedPtrTS<FABRStreamInformation> Electra::FABROnDemandPlus::GetStreamInfoForQualityIndex(EStreamType InStreamType,int32 InQualityIndex)
```

AST · строки 155–160

```
157 Объявляет — const TArray<TSharedPtrTS<FABRStreamInformation>>& StreamInfos = Info->GetStreamInformations(InStreamType);
158 Объявляет — const TSharedPtrTS<FABRStreamInformation>* Stream = StreamInfos.FindByPredicate([InQualityIndex](const TSharedPtrTS<FABRStreamInformation>& InInfo) { return InQualityIndex == InInfo->QualityIndex;} );
159 Возвращает Stream ? (*Stream) : nullptr
```

<a id="sym-443136"></a>

## Electra::FABROnDemandPlus::GetStreamInfoForQualityIndex::__anonfdc07a9c0202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 158 · function

```
Electra::FABROnDemandPlus::GetStreamInfoForQualityIndex::__anonfdc07a9c0202(const TSharedPtrTS<FABRStreamInformation>& InInfo)
```

Лямбда AST · строки 158–158

```
158 Захват лямбды — [InQualityIndex]
158 Возвращает InQualityIndex == InInfo->QualityIndex
```

<a id="sym-443137"></a>

## Electra::FABROnDemandPlus::GetPlayablePlayerDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 162 · function

```
double Electra::FABROnDemandPlus::GetPlayablePlayerDuration(bool & bEOS,EStreamType InStreamType)
```

AST · строки 162–168

```
164 Объявляет — IPlayerABRLiveControl::FABRBufferStats bs;
165 Вызывает Info->ABRGetStreamBufferStats(bs, InStreamType)
166 Записывает в bEOS значение bs.bReachedEnd || bs.bEndOfTrack
167 Возвращает bs.PlayableContentDuration.GetAsSeconds()
```

<a id="sym-443138"></a>

## Electra::FABROnDemandPlus::GetPrimaryStreamType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 170 · function

```
EStreamType Electra::FABROnDemandPlus::GetPrimaryStreamType() const
```

Выбирает возвращаемое выражение по условию VideoWorkVars.HighestQualityStreamBitrate. При истинном условии вычисляется EStreamType::Video, при ложном — EStreamType::Audio.

AST · строки 170–173

```
172 Возвращает VideoWorkVars.HighestQualityStreamBitrate ? EStreamType::Video : EStreamType::Audio
```

<a id="sym-443139"></a>

## Electra::FABROnDemandPlus::GetWorkVars

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 175 · function

```
FStreamWorkVars * Electra::FABROnDemandPlus::GetWorkVars(EStreamType ForStreamType)
```

AST · строки 175–178

```
177 Возвращает ForStreamType == EStreamType::Video ? &VideoWorkVars : ForStreamType == EStreamType::Audio ? &AudioWorkVars : nullptr
```

<a id="sym-443140"></a>

## Electra::FABROnDemandPlus::GetFilenameFromURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 180 · function

```
FString Electra::FABROnDemandPlus::GetFilenameFromURL(const FString & InURL)
```

AST · строки 180–185

```
182 Объявляет — FURL_RFC3986 UrlParser;
183 Вызывает UrlParser.Parse(InURL)
184 Возвращает UrlParser.GetLastPathComponent()
```

<a id="sym-443141"></a>

## Electra::FABROnDemandPlus::ApplyRebufferingPenalty

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 187 · prototype

```
void Electra::FABROnDemandPlus::ApplyRebufferingPenalty()
```

[Разбор связанной реализации](symbols-0444.md#sym-443148)

<a id="sym-443142"></a>

## Electra::FABROnDemandPlus::SetRenderRateScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 189 · prototype

```
void Electra::FABROnDemandPlus::SetRenderRateScale(double InNewRate)
```

[Разбор связанной реализации](symbols-0444.md#sym-443171)

<a id="sym-443143"></a>

## Electra::FABROnDemandPlus::IsVideoOnly

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 191 · function

```
bool Electra::FABROnDemandPlus::IsVideoOnly() const
```

Результат определяет оператор == для левого операнда AudioWorkVars.NumQualities и правого операнда 0.

AST · строки 191–194

```
193 Возвращает AudioWorkVars.NumQualities == 0
```

<a id="sym-443144"></a>

## Electra::FABROnDemandPlus::IsAudioOnly

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 196 · function

```
bool Electra::FABROnDemandPlus::IsAudioOnly() const
```

Результат определяет оператор == для левого операнда VideoWorkVars.NumQualities и правого операнда 0.

AST · строки 196–199

```
198 Возвращает VideoWorkVars.NumQualities == 0
```

<a id="sym-443145"></a>

## Electra::IABROnDemandPlus::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 268 · function

```
IABROnDemandPlus * Electra::IABROnDemandPlus::Create(IABRInfoInterface * InInfo,EMediaFormatType InFormatType,EABRPresentationType InPresentationType)
```

AST · строки 268–271

```
270 Возвращает new FABROnDemandPlus(InInfo, InFormatType, InPresentationType)
```

<a id="sym-443146"></a>

## Electra::FABROnDemandPlus::FABROnDemandPlus

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 278 · function

```
Electra::FABROnDemandPlus::FABROnDemandPlus(IABRInfoInterface * InInfo,EMediaFormatType InFormatType,EABRPresentationType InPresentationType)
```

AST · строки 278–295

```
279 Инициализирует — : Info(InInfo) , FormatType(InFormatType) , PresentationType(InPresentationType)
283 Записывает в bRebufferingJustResumesLoading значение Info->GetOptionValue(OptionRebufferingContinuesLoading).SafeGetBool(false)
284 Если (Info->HaveOptionValue(ABR::OptionKeyABR_CDNSegmentDenyHTTPStatus))
286   Вызывает HTTPStatusCodeToDenyStream.Set((int32) Info->GetOptionValue(ABR::OptionKeyABR_CDNSegmentDenyHTTPStatus).SafeGetInt64(-1))
289 Объявляет — FTimeRange RenderRange = Info->ABRGetSupportedRenderRateScale();
290 Записывает в bEmergencyBufferSlowdownPossible значение RenderRange.IsValid()
292 Записывает в bIsBuffering значение false
293 Записывает в bIsRebuffering значение false
294 Записывает в bIsPaused значение Info->ABRGetPlaySpeed() == FTimeValue::GetZero()
```

<a id="sym-443147"></a>

## Electra::FABROnDemandPlus::~FABROnDemandPlus

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 297 · function

```
Electra::FABROnDemandPlus::~FABROnDemandPlus()
```

AST · строки 297–299

```
298 Пустое тело функции.
```

<a id="sym-443148"></a>

## Electra::FABROnDemandPlus::ApplyRebufferingPenalty

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 301 · function

```
void Electra::FABROnDemandPlus::ApplyRebufferingPenalty()
```

AST · строки 301–309

```
303 Объявляет — const TArray<TSharedPtrTS<FABRStreamInformation>>& Candidates = Info->GetStreamInformations(GetPrimaryStreamType());
304 Объявляет — FStreamWorkVars* WorkVars = GetWorkVars(GetPrimaryStreamType());
305 Если (WorkVars)
307   Вызывает WorkVars->ApplyRebufferingPenalty(Candidates, NumQualityLevelDropsWhenAborting)
```

<a id="sym-443149"></a>

## Electra::FABROnDemandPlus::ReportDownloadProgress

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 312 · function

```
FABRDownloadProgressDecision Electra::FABROnDemandPlus::ReportDownloadProgress(const Metrics::FSegmentDownloadStats & SegmentDownloadStats)
```

AST · строки 312–429

```
314 Объявляет — FStreamWorkVars* WorkVars = GetWorkVars(SegmentDownloadStats.StreamType);
315 Если (WorkVars)
317   Объявляет — uint32 Flags = WorkVars->StreamReaderDecision.Flags;
319   Если (SegmentDownloadStats.SegmentType == Metrics::ESegmentType::Media)
321     Объявляет — FScopeLock lock(&WorkVars->Lock);
323     Объявляет — double EstimatedTotalDownloadTime = SegmentDownloadStats.Duration;
325     Объявляет — const int32 QualityIndex = WorkVars->QualityIndexDownloading;
326     Объявляет — bool bEOS = false;
327     Объявляет — const double playableSeconds = GetPlayablePlayerDuration(bEOS, SegmentDownloadStats.StreamType);
328     Объявляет — const bool bIsEmittingPartial = (Flags & FABRDownloadProgressDecision::EDecisionFlags::eABR_EmitPartialData) != 0;
332     Если (SegmentDownloadStats.NumBytesDownloaded > 0 && SegmentDownloadStats.ByteSize > 0)
334       Записывает в EstimatedTotalDownloadTime значение (SegmentDownloadStats.TimeToDownload / SegmentDownloadStats.NumBytesDownloaded) * SegmentDownloadStats.ByteSize
337     Иначе
337       Если (SegmentDownloadStats.DurationDownloaded > 0.0 && SegmentDownloadStats.Duration > 0.0)
339         Записывает в EstimatedTotalDownloadTime значение (SegmentDownloadStats.TimeToDownload / SegmentDownloadStats.DurationDownloaded) * SegmentDownloadStats.Duration
342     Объявляет — bool bCheck = !bIsBuffering && !bIsPaused;
344     Если (bCheck && QualityIndex > 0)
346       Объявляет — double MaxSegmentDownloadDuration = SegmentDownloadStats.Duration;
348       Если (bIsBuffering || (SegmentDownloadStats.StreamType == EStreamType::Video && ForcedInitialBandwidth && ForcedInitialBandwidthUntilSecondsBuffered > 0.0))
350         Обновляет MaxSegmentDownloadDuration операцией *= с 2.0
352       Если (SegmentDownloadStats.TimeToDownload > MaxSegmentDownloadDuration)
354         Если (!bIsEmittingPartial)
358           Если (EstimatedTotalDownloadTime > playableSeconds + SegmentDownloadStats.DurationDownloaded)
360             Записывает в Flags значение FABRDownloadProgressDecision::EDecisionFlags::eABR_AbortDownload
361             Записывает в WorkVars->Decision значение FStreamWorkVars::EDecision::ConnectedAbort
364         Иначе
368           Если (EstimatedTotalDownloadTime > playableSeconds)
370             Если (bEmergencyBufferSlowdownPossible)
372               Записывает в WorkVars->bWentIntoOvertime значение true
374             Иначе
376               Записывает в Flags значение FABRDownloadProgressDecision::EDecisionFlags::eABR_AbortDownload
377               Обновляет Flags операцией |= с FABRDownloadProgressDecision::EDecisionFlags::eABR_InsertFillerData
378               Записывает в WorkVars->Decision значение FStreamWorkVars::EDecision::ConnectedAbort
385       Если (!bIsEmittingPartial && (Flags & FABRDownloadProgressDecision::EDecisionFlags::eABR_AbortDownload) == 0)
387         Если (playableSeconds < EmitPartialDataWhenBufferDurationBelow && SegmentDownloadStats.DurationDownloaded > 0.0 && SegmentDownloadStats.DurationDelivered == 0.0)
389           Обновляет Flags операцией |= с FABRDownloadProgressDecision::EDecisionFlags::eABR_EmitPartialData
394       Если ((Flags & FABRDownloadProgressDecision::EDecisionFlags::eABR_AbortDownload) != 0)
396         Записывает в WorkVars->StreamReaderDecision.Reason значение FString::Printf(TEXT("Abort download of %s segment @ %d bps for time %.3f with %.3fs in buffer and %.3fs of %.3fs fetched after %.3fs.") , GetStreamTypeName(SegmentDownloadStats.StreamType) , SegmentDownloadStats.Bitrate , SegmentDownloadStats.PresentationTime , playableSeconds , SegmentDownloadStats.DurationDownloaded , SegmentDownloadStats.Duration , SegmentDownloadStats.TimeToDownload)
410     Если (bIsBuffering && (Flags & FABRDownloadProgressDecision::EDecisionFlags::eABR_AbortDownload) == 0)
413       Если (SegmentDownloadStats.DurationDownloaded > 0.0 && SegmentDownloadStats.DurationDelivered == 0.0)
415         Обновляет Flags операцией |= с FABRDownloadProgressDecision::EDecisionFlags::eABR_EmitPartialData
420   Записывает в WorkVars->StreamReaderDecision.Flags значение (FABRDownloadProgressDecision::EDecisionFlags) Flags
421   Возвращает WorkVars->StreamReaderDecision
423 Иначе
425   Объявляет — FABRDownloadProgressDecision Decision;
426   Записывает в Decision.Flags значение FABRDownloadProgressDecision::EDecisionFlags::eABR_EmitPartialData
427   Возвращает Decision
```

<a id="sym-443150"></a>

## Electra::FABROnDemandPlus::ReportDownloadEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 431 · function

```
void Electra::FABROnDemandPlus::ReportDownloadEnd(const Metrics::FSegmentDownloadStats & SegmentDownloadStats)
```

AST · строки 431–523

```
433 Если (SegmentDownloadStats.bWasSkipped)
435   Завершает вызов без значения
437 Объявляет — FStreamWorkVars* WorkVars = GetWorkVars(SegmentDownloadStats.StreamType);
439 Если (WorkVars && SegmentDownloadStats.SegmentType == Metrics::ESegmentType::Media)
441   Объявляет — const int32 QualityIndex = GetQualityIndexForBitrate(SegmentDownloadStats.StreamType, SegmentDownloadStats.Bitrate);
442   Объявляет — FScopeLock lock(&WorkVars->Lock);
443   Если (!SegmentDownloadStats.bIsCachedResponse)
445     Если (WorkVars->bSufferedRebuffering)
447       Записывает в WorkVars->Decision значение WorkVars->Decision == FStreamWorkVars::EDecision::AllGood ? FStreamWorkVars::EDecision::Rebuffered : WorkVars->Decision
451     Если (SegmentDownloadStats.TimeToFirstByte > 0.0)
453       Вызывает WorkVars->AverageLatency.AddValue(SegmentDownloadStats.TimeToFirstByte)
457     Объявляет — int64 Bandwidth = -1;
458     Если (SegmentDownloadStats.NumBytesDownloaded)
460       Объявляет — double ttdl = SegmentDownloadStats.TimeToDownload - SegmentDownloadStats.TimeToFirstByte;
461       Объявляет — const double DlBandwidth = SegmentDownloadStats.NumBytesDownloaded * 8 / (ttdl > 0.0 ? ttdl : 0.1);
462       Если (DlBandwidth > 0.0)
464         Записывает в Bandwidth значение (int64) Utils::Min(DlBandwidth, Utils::Max(WorkVars->HighestQualityStreamBitrate * ClampBandwidthToMaxStreamBitrateScaleFactor, ClampBandwidthToMaxNonStreamBitrate))
469     Если (WorkVars->Decision == FStreamWorkVars::EDecision::NotConnectedAbort || WorkVars->Decision == FStreamWorkVars::EDecision::ConnectedAbort)
471       Объявляет — const TArray<TSharedPtrTS<FABRStreamInformation>>& Candidates = Info->GetStreamInformations(SegmentDownloadStats.StreamType);
472       Вызывает WorkVars->ApplyRebufferingPenalty(Candidates, NumQualityLevelDropsWhenAborting)
474     Иначе
474       Если (Bandwidth > 0)
476         Вызывает WorkVars->AverageBandwidth.AddValue(Bandwidth)
479   Иначе
483     Объявляет — int64 ThisBitrate = SegmentDownloadStats.Bitrate;
484     Объявляет — const TArray<TSharedPtrTS<FABRStreamInformation>>& StreamInformation = Info->GetStreamInformations(SegmentDownloadStats.StreamType);
485     Объявляет — const int64 LastAddedBandwidth = WorkVars->AverageBandwidth.GetLastSample();
486     Объявляет — const int32 NextHighestQualityIndex = QualityIndex + 1 < StreamInformation.Num() ? QualityIndex + 1 : QualityIndex;
487     Объявляет — const int32 NextHighestBitrate = StreamInformation[NextHighestQualityIndex]->Bitrate;
488     Объявляет — const double InverseUsableBandwidthScaleFactor = IsAudioOnly() ? 2.0 / UsableBandwidthScaleFactor : 1.0 / UsableBandwidthScaleFactor;
489     Объявляет — const double PretendedLatency = IsAudioOnly() ? 0.06 : 0.12;
492     Если (LastAddedBandwidth > NextHighestBitrate)
496       Записывает в ThisBitrate значение (LastAddedBandwidth + NextHighestBitrate) / 2
497       Вызывает WorkVars->AverageBandwidth.AddValue(ThisBitrate * InverseUsableBandwidthScaleFactor)
499     Иначе
499       Если (LastAddedBandwidth > ThisBitrate)
505         Записывает в ThisBitrate значение NextHighestBitrate
506         Вызывает WorkVars->AverageBandwidth.InitializeTo(ThisBitrate * InverseUsableBandwidthScaleFactor)
508       Иначе
511         Записывает в ThisBitrate значение (int32)(ThisBitrate * 0.2 + NextHighestBitrate * 0.8)
512         Вызывает WorkVars->AverageBandwidth.AddValue(ThisBitrate * InverseUsableBandwidthScaleFactor)
514     Вызывает WorkVars->AverageLatency.AddValue(PretendedLatency)
518   Если (ForcedInitialBandwidthUntilSecondsBuffered > 0.0 && (SegmentDownloadStats.StreamType == EStreamType::Video || IsAudioOnly()))
520     Обновляет ForcedInitialBandwidthUntilSecondsBuffered операцией -= с SegmentDownloadStats.DurationDownloaded
```

<a id="sym-443151"></a>

## Electra::FABROnDemandPlus::ReportBufferingStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 526 · function

```
void Electra::FABROnDemandPlus::ReportBufferingStart(Metrics::EBufferingReason BufferingReason)
```

AST · строки 526–536

```
528 Записывает в bIsBuffering значение true
530 Если (BufferingReason == Metrics::EBufferingReason::Rebuffering)
532   Записывает в bIsRebuffering значение true
533   Записывает в VideoWorkVars.bSufferedRebuffering значение true
534   Записывает в AudioWorkVars.bSufferedRebuffering значение true
```

<a id="sym-443152"></a>

## Electra::FABROnDemandPlus::ReportBufferingEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 538 · function

```
void Electra::FABROnDemandPlus::ReportBufferingEnd(Metrics::EBufferingReason BufferingReason)
```

AST · строки 538–542

```
540 Записывает в bIsBuffering значение false
541 Записывает в bIsRebuffering значение false
```

<a id="sym-443153"></a>

## Electra::FABROnDemandPlus::ReportPlaybackPaused

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 544 · function

```
void Electra::FABROnDemandPlus::ReportPlaybackPaused()
```

Выполняет присваивание bIsPaused из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 544–547

```
546 Записывает в bIsPaused значение true
```

<a id="sym-443154"></a>

## Electra::FABROnDemandPlus::ReportPlaybackResumed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 549 · function

```
void Electra::FABROnDemandPlus::ReportPlaybackResumed()
```

Выполняет присваивание bIsPaused из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 549–552

```
551 Записывает в bIsPaused значение false
```

<a id="sym-443155"></a>

## Electra::FABROnDemandPlus::ReportPlaybackEnded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 554 · function

```
void Electra::FABROnDemandPlus::ReportPlaybackEnded()
```

AST · строки 554–559

```
556 Записывает в bIsBuffering значение false
557 Записывает в bIsRebuffering значение false
558 Записывает в bIsPaused значение true
```

<a id="sym-443156"></a>

## Electra::FABROnDemandPlus::RepresentationsChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 561 · function

```
void Electra::FABROnDemandPlus::RepresentationsChanged(EStreamType InStreamType,TSharedPtrTS<IManifest::IPlayPeriod> InCurrentPlayPeriod)
```

AST · строки 561–590

```
563 Объявляет — FStreamWorkVars* WorkVars = GetWorkVars(InStreamType);
564 Если (WorkVars)
566   Объявляет — TArray<TSharedPtrTS<FABRStreamInformation>> Representations = Info->GetStreamInformations(InStreamType);
568   Объявляет — FScopeLock lock(&WorkVars->Lock);
569   Вызывает WorkVars->Reset()
570   Вызывает WorkVars->AverageSegmentDuration.SetToInvalid()
571   Записывает в WorkVars->HighestQualityStreamBitrate значение 0
572   Записывает в WorkVars->LowestQualityStreamBitrate значение 1000000000
573   Записывает в WorkVars->NumQualities значение Representations.Num()
574   Если (Representations.Num())
576     Вызывает InCurrentPlayPeriod->GetAverageSegmentDuration(WorkVars->AverageSegmentDuration, Representations[0]->AdaptationSetUniqueID, Representations[0]->RepresentationUniqueID)
577     Перебор — for(auto &Rep : Representations)
579       Если (Rep->Bitrate > WorkVars->HighestQualityStreamBitrate)
581         Записывает в WorkVars->HighestQualityStreamBitrate значение Rep->Bitrate
583       Если (Rep->Bitrate < WorkVars->LowestQualityStreamBitrate)
585         Записывает в WorkVars->LowestQualityStreamBitrate значение Rep->Bitrate
```

<a id="sym-443157"></a>

## Electra::FABROnDemandPlus::SetBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 592 · function

```
void Electra::FABROnDemandPlus::SetBandwidth(int64 bitsPerSecond)
```

AST · строки 592–595

```
594 Записывает в ForcedInitialBandwidth значение (int32)bitsPerSecond
```

<a id="sym-443158"></a>

## Electra::FABROnDemandPlus::SetForcedNextBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 597 · function

```
void Electra::FABROnDemandPlus::SetForcedNextBandwidth(int64 bitsPerSecond,double minBufferTimeBeforePlayback)
```

AST · строки 597–601

```
599 Записывает в ForcedInitialBandwidth значение (int32)bitsPerSecond
600 Записывает в ForcedInitialBandwidthUntilSecondsBuffered значение minBufferTimeBeforePlayback
```

<a id="sym-443159"></a>

## Electra::FABROnDemandPlus::GetLastBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 603 · function

```
int64 Electra::FABROnDemandPlus::GetLastBandwidth()
```

AST · строки 603–607

```
605 Объявляет — FStreamWorkVars* WorkVars = GetWorkVars(GetPrimaryStreamType());
606 Возвращает WorkVars ? WorkVars->AverageBandwidth.GetLastSample() : ForcedInitialBandwidth
```

<a id="sym-443160"></a>

## Electra::FABROnDemandPlus::GetAverageBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 609 · function

```
int64 Electra::FABROnDemandPlus::GetAverageBandwidth()
```

AST · строки 609–613

```
611 Объявляет — FStreamWorkVars* WorkVars = GetWorkVars(GetPrimaryStreamType());
612 Возвращает WorkVars ? WorkVars->AverageBandwidth.GetSMA(ForcedInitialBandwidth) : ForcedInitialBandwidth
```

<a id="sym-443161"></a>

## Electra::FABROnDemandPlus::GetAverageThroughput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 615 · function

```
int64 Electra::FABROnDemandPlus::GetAverageThroughput()
```

Возвращает результат GetAverageBandwidth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 615–618

```
617 Возвращает GetAverageBandwidth()
```

<a id="sym-443162"></a>

## Electra::FABROnDemandPlus::GetAverageLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 620 · function

```
double Electra::FABROnDemandPlus::GetAverageLatency()
```

AST · строки 620–624

```
622 Объявляет — FStreamWorkVars* WorkVars = GetWorkVars(GetPrimaryStreamType());
623 Возвращает WorkVars ? WorkVars->AverageLatency.GetWeightedMax() : 0.0
```

<a id="sym-443163"></a>

## Electra::FABROnDemandPlus::PrepareStreamCandidateList

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 627 · function

```
void Electra::FABROnDemandPlus::PrepareStreamCandidateList(TArray<TSharedPtrTS<FABRStreamInformation>> & OutCandidates,EStreamType StreamType,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const FTimeValue & TimeNow)
```

AST · строки 627–634

```
629 Записывает в bRetryIfPossible значение false
630 Записывает в bSkipWithFiller значение false
633 Записывает в OutCandidates значение Info->GetStreamInformations(StreamType)
```

<a id="sym-443164"></a>

## Electra::FABROnDemandPlus::EvaluateForError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 636 · function

```
IAdaptiveStreamSelector::ESegmentAction Electra::FABROnDemandPlus::EvaluateForError(TArray<TSharedPtrTS<FABRStreamInformation>> & InOutCandidates,EStreamType StreamType,FTimeValue & OutDelay,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const TSharedPtrTS<const IStreamSegment> & CurrentSegment,const FTimeValue & TimeNow)
```

AST · строки 636–802

```
638 Объявляет — FStreamWorkVars* WorkVars = GetWorkVars(StreamType);
640 Если (CurrentSegment.IsValid())
642   Объявляет — Metrics::FSegmentDownloadStats Stats;
643   Вызывает CurrentSegment->GetDownloadStats(Stats)
646   Объявляет — TSharedPtrTS<FABRStreamInformation> CurrentStreamInfo = Info->GetStreamInformation(Stats);
647   Если (CurrentStreamInfo.IsValid())
650     Записывает в CurrentStreamInfo->Health.LastDownloadStats значение Stats
652     Если (!Stats.bWasSuccessful)
654       Если (Stats.bWaitingForRemoteRetryElement)
659         Записывает в WorkVars->NumConsecutiveSegmentErrors значение 0
660         Возвращает IAdaptiveStreamSelector::ESegmentAction::Retry
665       Если (Stats.RetryNumber == 0)
667         Операция — ++WorkVars->NumConsecutiveSegmentErrors
675       Если (Stats.AvailibilityDelay && Utils::AbsoluteValue(Stats.AvailibilityDelay) < 0.5)
678         Вызывает CurrentPlayPeriod->IncreaseSegmentFetchDelay(FTimeValue(FTimeValue::MillisecondsToHNS(100)))
679         Вызывает OutDelay.SetFromMilliseconds(150)
680         Возвращает Stats.RetryNumber < 3 ? IAdaptiveStreamSelector::ESegmentAction::Retry : IAdaptiveStreamSelector::ESegmentAction::Fail
684       Если (Stats.RetryNumber >= 3)
686         Вызывает Info->LogMessage(IInfoLog::ELevel::Error, FString::Printf(TEXT("Exceeded permissable number of retries (%d). Failing now."), Stats.RetryNumber))
687         Возвращает IAdaptiveStreamSelector::ESegmentAction::Fail
689       Если (WorkVars->NumConsecutiveSegmentErrors >= 3)
691         Вызывает Info->LogMessage(IInfoLog::ELevel::Error, FString::Printf(TEXT("Exceeded permissable number of consecutive segment failures (%d). Failing now."), WorkVars->NumConsecutiveSegmentErrors))
692         Возвращает IAdaptiveStreamSelector::ESegmentAction::Fail
696       Если (Stats.SegmentType == Metrics::ESegmentType::Init)
698         Записывает в bRetryIfPossible значение true
700         Если (!Stats.bWasAborted)
704           Если (Stats.bParseFailure || (HTTPStatusCodeToDenyStream.IsSet() && HTTPStatusCodeToDenyStream.Value() == Stats.HTTPStatusCode))
706             Вызывает CurrentStreamInfo->Health.BecomesAvailableAgainAtUTC.SetToInvalid()
708           Иначе
708             Если (Stats.HTTPStatusCode && Stats.RetryNumber == 0)
711               Вызывает OutDelay.SetFromMilliseconds(150)
714             Иначе
714               Если (CurrentStreamInfo->Health.BecomesAvailableAgainAtUTC == FTimeValue::GetZero())
716                 Записывает в CurrentStreamInfo->Health.BecomesAvailableAgainAtUTC значение TimeNow + FTimeValue().SetFromMilliseconds(1000)
721       Иначе
724         Если (HTTPStatusCodeToDenyStream.IsSet() && HTTPStatusCodeToDenyStream.Value() == Stats.HTTPStatusCode)
726           Вызывает CurrentStreamInfo->Health.BecomesAvailableAgainAtUTC.SetToInvalid()
727           Записывает в bRetryIfPossible значение true
728           Записывает в bSkipWithFiller значение false
730         Иначе
732           Записывает в bRetryIfPossible значение true
733           Записывает в bSkipWithFiller значение true
736           Если (!Stats.bWasAborted)
739             Если (Stats.StreamType == EStreamType::Video || IsAudioOnly())
741               Если (CurrentStreamInfo->QualityIndex != 0)
743                 Если (CurrentStreamInfo->Health.BecomesAvailableAgainAtUTC == FTimeValue::GetZero())
745                   Записывает в CurrentStreamInfo->Health.BecomesAvailableAgainAtUTC значение TimeNow + FTimeValue().SetFromMilliseconds(1000)
748               Иначе
748                 Если (IsAudioOnly() && Stats.RetryNumber < 2)
750                   Вызывает OutDelay.SetFromMilliseconds(400)
751                   Записывает в bRetryIfPossible значение true
753                 Иначе
756                   Записывает в bRetryIfPossible значение false
759             Иначе
764               Если (PresentationType == EABRPresentationType::OnDemand)
766                 Если (Stats.RetryNumber == 0)
768                   Вызывает OutDelay.SetFromMilliseconds(150)
769                   Записывает в bRetryIfPossible значение true
771                 Иначе
773                   Записывает в bRetryIfPossible значение false
776               Иначе
778                 Записывает в bRetryIfPossible значение false
785         Если (Stats.DurationDelivered > 0.0)
787           Записывает в bRetryIfPossible значение false
788           Записывает в bSkipWithFiller значение false
792     Иначе
794       Если (!Stats.bInsertedFillerData)
796         Записывает в WorkVars->NumConsecutiveSegmentErrors значение 0
801 Возвращает IAdaptiveStreamSelector::ESegmentAction::FetchNext
```

<a id="sym-443165"></a>

## Electra::FABROnDemandPlus::EvaluateForQuality

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 805 · function

```
IAdaptiveStreamSelector::ESegmentAction Electra::FABROnDemandPlus::EvaluateForQuality(TArray<TSharedPtrTS<FABRStreamInformation>> & InOutCandidates,EStreamType StreamType,FTimeValue & OutDelay,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const TSharedPtrTS<const IStreamSegment> & CurrentSegment,const FTimeValue & TimeNow)
```

AST · строки 805–854

```
812 Если (InOutCandidates.Num())
814   Если (StreamType == EStreamType::Video)
816     Объявляет — TArray<TSharedPtrTS<FABRStreamInformation>> PossibleRepresentations;
817     Вызывает PossibleRepresentations.Add(InOutCandidates[0])
818     Объявляет — const int32 MaxAllowedBandwidth = Info->GetBandwidthCeiling();
819     Объявляет — const FStreamCodecInformation::FResolution MaxAllowedResolution = Info->GetMaxStreamResolution();
820     Цикл — for(int32 nStr=1; nStr<InOutCandidates.Num(); ++nStr)
823       Если (InOutCandidates[nStr]->Bitrate <= MaxAllowedBandwidth && !InOutCandidates[nStr]->Resolution.ExceedsLimit(MaxAllowedResolution))
825         Вызывает PossibleRepresentations.Add(InOutCandidates[nStr])
828     Вызывает Swap(InOutCandidates, PossibleRepresentations)
830   Иначе
830     Если (StreamType == EStreamType::Audio)
832       Если (IsAudioOnly())
834         Объявляет — TArray<TSharedPtrTS<FABRStreamInformation>> PossibleRepresentations;
835         Вызывает PossibleRepresentations.Add(InOutCandidates[0])
836         Объявляет — const int32 MaxAllowedBandwidth = Info->GetBandwidthCeiling();
837         Цикл — for(int32 nStr=1; nStr<InOutCandidates.Num(); ++nStr)
840           Если (InOutCandidates[nStr]->Bitrate <= MaxAllowedBandwidth)
842             Вызывает PossibleRepresentations.Add(InOutCandidates[nStr])
845         Вызывает Swap(InOutCandidates, PossibleRepresentations)
847       Иначе
849         Записывает в InOutCandidates значение Info->GetStreamInformations(StreamType)
853 Возвращает IAdaptiveStreamSelector::ESegmentAction::FetchNext
```

<a id="sym-443166"></a>

## Electra::FABROnDemandPlus::PerformSelection

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 857 · function

```
IAdaptiveStreamSelector::ESegmentAction Electra::FABROnDemandPlus::PerformSelection(const TArray<TSharedPtrTS<FABRStreamInformation>> & InCandidates,EStreamType StreamType,FTimeValue & OutDelay,const TSharedPtrTS<IManifest::IPlayPeriod> & CurrentPlayPeriod,const TSharedPtrTS<const IStreamSegment> & CurrentSegment,const FTimeValue & TimeNow)
```

AST · строки 857–1016

```
859 Если (InCandidates.Num())
861   Объявляет — FStreamWorkVars* WorkVars = GetWorkVars(StreamType);
863   Объявляет — int32 NewQualityIndex = -1;
865   Объявляет — bool bEOS = false;
866   Объявляет — const double AvailableDuration = GetPlayablePlayerDuration(bEOS, StreamType);
867   Объявляет — const double DownloadLatency = WorkVars ? WorkVars->AverageLatency.GetWeightedMax(DefaultNetworkLatency) : DefaultNetworkLatency;
869   Если (WorkVars && (StreamType == EStreamType::Video || IsAudioOnly()))
871     Объявляет — FScopeLock lock(&WorkVars->Lock);
873     Объявляет — const int64 DefaultInitialBandwidth = Utils::Max(WorkVars->LowestQualityStreamBitrate, (int64)ForcedInitialBandwidth);
874     Объявляет — double AverageDownloadBPS = (double) WorkVars->AverageBandwidth.GetWMA(DefaultInitialBandwidth) * UsableBandwidthScaleFactor;
875     Объявляет — double LastDownloadBPS = (double) WorkVars->AverageBandwidth.GetLastSample(DefaultInitialBandwidth) * UsableBandwidthScaleFactor;
877     Объявляет — const double AvgSegDur = WorkVars->AverageSegmentDuration.GetAsSeconds(DefaultAssumedSegmentDuration);
879     Объявляет — int32 NumSimulationSegments = (int32)(SimulateForwardDuration / AvgSegDur + 0.5);
880     Если (NumSimulationSegments == 0)
882       Записывает в NumSimulationSegments значение 1
884     Перебор — for(auto &Can : InCandidates)
893       Объявляет — const int64 EstimatedSegmentBitSize = Can->Bitrate * AvgSegDur;
894       Объявляет — const double EstimatedSegmentDownloadTime = DownloadLatency + EstimatedSegmentBitSize / AverageDownloadBPS;
895       Объявляет — const double GainPerSegment = AvgSegDur - EstimatedSegmentDownloadTime;
896       Объявляет — const double DurationGained = NumSimulationSegments * GainPerSegment;
897       Объявляет — const double SmallestGain = GainPerSegment;
898       Объявляет — const double SecondsInBufferAfterNext = AvailableDuration + AvgSegDur - (DownloadLatency + EstimatedSegmentBitSize / LastDownloadBPS);
900       Объявляет — const bool bCond1 = SmallestGain > 0.0 && AvailableDuration < BufferLowWatermark;
901       Объявляет — const bool bCond2 = SmallestGain + SecondsInBufferAfterNext > BufferLowWatermark;
902       Объявляет — const bool bCond3 = DurationGained + AvailableDuration > BufferHighWatermark;
903       Объявляет — bool bIsFeasible = (bCond1 || bCond2) && bCond3;
906       Если (ForcedInitialBandwidthUntilSecondsBuffered > 0.0 && ForcedInitialBandwidth)
908         Записывает в bIsFeasible значение Can->Bitrate <= ForcedInitialBandwidth
910       Если (bIsFeasible)
912         Записывает в NewQualityIndex значение Can->QualityIndex
918     Если (NewQualityIndex < 0)
920       Записывает в NewQualityIndex значение InCandidates[0]->QualityIndex
928     Если (WorkVars->NumQualities && NewQualityIndex < (int32)(WorkVars->NumQualities * BufferLowestQualityRange + 0.5))
930       Если (AvailableDuration > BufferLowQualityHoldbackThreshold)
932         Вызывает OutDelay.SetFromSeconds(AvailableDuration - BufferLowQualityHoldbackThreshold)
937     Ветка препроцессора — #if ENABLE_CYCLE_CVAR
938       Если (bForceQualityCycling)
940         Если (QualityCyclingIndex >= Utils::Min(InCandidates.Num(), QualityCyclingLimit))
942           Записывает в QualityCyclingIndex значение 0
944         Записывает в NewQualityIndex значение InCandidates[QualityCyclingIndex++]->QualityIndex
945         Объявляет — TSharedPtrTS<FABRStreamInformation> Cnd = GetStreamInfoForQualityIndex(StreamType, NewQualityIndex);
946         Если (Cnd.IsValid())
948           Вызывает Info->LogMessage(IInfoLog::ELevel::Info, FString::Printf(TEXT("Cycling to quality index %d (%d*%d @ %d bps)"), NewQualityIndex, Cnd->Resolution.Width, Cnd->Resolution.Height, Cnd->Bitrate))
951       Если (bForceQualityLock)
953         Записывает в NewQualityIndex значение Utils::Min(InCandidates.Num(), QualityLockIndex) - 1
954         Объявляет — TSharedPtrTS<FABRStreamInformation> Cnd = GetStreamInfoForQualityIndex(StreamType, NewQualityIndex);
955         Если (Cnd.IsValid())
957           Вызывает Info->LogMessage(IInfoLog::ELevel::Info, FString::Printf(TEXT("Forcing quality index %d (%d*%d @ %d bps)"), NewQualityIndex, Cnd->Resolution.Width, Cnd->Resolution.Height, Cnd->Bitrate))
962   Иначе
965     Операция — struct FDecisionAttributes { int32 Bitrate = 0; int32 QualityIndex = 0; }
970     Объявляет — TArray<FDecisionAttributes> QualityLevels;
971     Перебор — for(auto &Can : InCandidates)
973       Объявляет — FDecisionAttributes& da = QualityLevels.Emplace_GetRef();
974       Записывает в da.QualityIndex значение Can->QualityIndex
975       Записывает в da.Bitrate значение Can->Bitrate
977     Вызывает QualityLevels.StableSort([](const FDecisionAttributes& a, const FDecisionAttributes& b){ return a.Bitrate > b.Bitrate; })
978     Записывает в NewQualityIndex значение QualityLevels[0].QualityIndex
981   Вызывает check(NewQualityIndex >= 0)
982   Объявляет — TSharedPtrTS<FABRStreamInformation> Candidate = GetStreamInfoForQualityIndex(StreamType, NewQualityIndex);
983   Если (Candidate.IsValid())
985     Если (WorkVars)
987       Вызывает WorkVars->ClearForNextDownload()
988       Записывает в WorkVars->QualityIndexDownloading значение NewQualityIndex
989       Записывает в WorkVars->BitrateDownloading значение Candidate->Bitrate
992     Вызывает CurrentPlayPeriod->SelectStream(Candidate->AdaptationSetUniqueID, Candidate->RepresentationUniqueID, NewQualityIndex, Info->GetStreamInformations(StreamType).Num()-1)
993     Если (bRetryIfPossible)
995       Возвращает IAdaptiveStreamSelector::ESegmentAction::Retry
997     Иначе
997       Если (bSkipWithFiller)
999         Возвращает IAdaptiveStreamSelector::ESegmentAction::Fill
1001       Иначе
1003         Возвращает IAdaptiveStreamSelector::ESegmentAction::FetchNext
1007 Иначе
1010   Если (bSkipWithFiller)
1012     Возвращает IAdaptiveStreamSelector::ESegmentAction::Fill
1015 Возвращает IAdaptiveStreamSelector::ESegmentAction::Fail
```

<a id="sym-443167"></a>

## Electra::FABROnDemandPlus::PerformSelection::__anonfdc07a9c0302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 977 · function

```
Electra::FABROnDemandPlus::PerformSelection::__anonfdc07a9c0302(const FDecisionAttributes& a, const FDecisionAttributes& b)
```

Лямбда AST · строки 977–977

```
977 Захват лямбды — []
977 Возвращает a.Bitrate > b.Bitrate
```

<a id="sym-443168"></a>

## Electra::FABROnDemandPlus::GetMinBufferTimeForPlayback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 1021 · function

```
FTimeValue Electra::FABROnDemandPlus::GetMinBufferTimeForPlayback(IAdaptiveStreamSelector::EMinBufferType InBufferingType,FTimeValue InDefaultMBT)
```

Возвращает результат FTimeValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1021–1024

```
1023 Возвращает FTimeValue()
```

<a id="sym-443169"></a>

## Electra::FABROnDemandPlus::GetRebufferAction

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 1026 · function

```
IAdaptiveStreamSelector::FRebufferAction Electra::FABROnDemandPlus::GetRebufferAction()
```

AST · строки 1026–1032

```
1028 Объявляет — IAdaptiveStreamSelector::FRebufferAction Action;
1029 Записывает в Action.Action значение bRebufferingJustResumesLoading ? IAdaptiveStreamSelector::FRebufferAction::EAction::ContinueLoading : IAdaptiveStreamSelector::FRebufferAction::EAction::Restart
1030 Вызывает ApplyRebufferingPenalty()
1031 Возвращает Action
```

<a id="sym-443170"></a>

## Electra::FABROnDemandPlus::PeriodicHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 1035 · function

```
IAdaptiveStreamSelector::EHandlingAction Electra::FABROnDemandPlus::PeriodicHandle()
```

AST · строки 1035–1097

```
1037 Объявляет — IAdaptiveStreamSelector::EHandlingAction NextAction = IAdaptiveStreamSelector::EHandlingAction::None;
1040 Если (!bIsPaused && !bIsBuffering && Info->ABRGetPlaySpeed() != FTimeValue::GetZero())
1042   Объявляет — const EStreamType StreamType = GetPrimaryStreamType();
1043   Объявляет — const FStreamWorkVars* WorkVars = GetWorkVars(StreamType);
1044   Если (WorkVars)
1046     Объявляет — bool bEOS = false;
1047     Объявляет — const double AvailableBufferedDuration = GetPlayablePlayerDuration(bEOS, StreamType);
1048     Объявляет — const double NetworkLatency = WorkVars->AverageLatency.GetWeightedMax(DefaultNetworkLatency);
1049     Объявляет — const double CurrentPlayRate = Info->ABRGetRenderRateScale();
1050     Объявляет — const bool bOvertime = WorkVars->bWentIntoOvertime;
1053     Объявляет — bool bBufferSlowDown = bOvertime || (!bEOS && AvailableBufferedDuration < Utils::Max(SlowDownWhenBufferDurationUnder, NetworkLatency));
1054     Если (bBufferSlowDown)
1056       Вызывает SetRenderRateScale(SlowDownRateWhenBufferDurationUnder)
1058     Иначе
1058       Если (CurrentPlayRate != 1.0)
1060         Вызывает SetRenderRateScale(1.0)
1065 Ветка препроцессора — #if ENABLE_CYCLE_CVAR
1066   Объявляет — int32 CycleQuality = CVarElectraABRVODCycle.GetValueOnAnyThread();
1067   Если (CycleQuality && CycleQuality!=QualityCyclingLimit)
1069     Записывает в QualityCyclingIndex значение bForceQualityCycling ? QualityCyclingIndex : 0
1070     Записывает в QualityCyclingLimit значение CycleQuality
1071     Записывает в bForceQualityCycling значение true
1072     Вызывает Info->LogMessage(IInfoLog::ELevel::Info, FString::Printf(TEXT("Enabling quality cycling up to quality %d"), CycleQuality))
1074   Иначе
1074     Если (CycleQuality == 0 && bForceQualityCycling)
1076       Записывает в bForceQualityCycling значение false
1077       Записывает в QualityCyclingLimit значение 0
1078       Вызывает Info->LogMessage(IInfoLog::ELevel::Info, FString::Printf(TEXT("Diable quality cycling")))
1081   Объявляет — int32 LockQuality = CVarElectraABRVODFixedStream.GetValueOnAnyThread();
1082   Если (LockQuality && LockQuality!=QualityLockIndex)
1084     Записывает в bForceQualityLock значение true
1085     Записывает в QualityLockIndex значение LockQuality
1086     Вызывает Info->LogMessage(IInfoLog::ELevel::Info, FString::Printf(TEXT("Locking quality to index %d"), LockQuality))
1088   Иначе
1088     Если (LockQuality == 0 && bForceQualityLock)
1090       Записывает в bForceQualityLock значение false
1091       Записывает в QualityLockIndex значение 0
1092       Вызывает Info->LogMessage(IInfoLog::ELevel::Info, FString::Printf(TEXT("Diable quality locking")))
1096 Возвращает NextAction
```

<a id="sym-443171"></a>

## Electra::FABROnDemandPlus::SetRenderRateScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 1099 · function

```
void Electra::FABROnDemandPlus::SetRenderRateScale(double InNewRate)
```

AST · строки 1099–1111

```
1101 Если (!IsAudioOnly())
1103   Объявляет — FTimeRange pr = Info->ABRGetSupportedRenderRateScale();
1104   Если (pr.IsValid())
1106     Объявляет — double MinAllowed = pr.Start.GetAsSeconds(1.0);
1107     Объявляет — double MaxAllowed = pr.End.GetAsSeconds(1.0);
1108     Вызывает Info->ABRSetRenderRateScale(Utils::Min(Utils::Max(MinAllowed, InNewRate), MaxAllowed))
```

<a id="sym-443172"></a>

## Electra::FABROnDemandPlus::DebugPrint

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.cpp, строка 1116 · function

```
void Electra::FABROnDemandPlus::DebugPrint(void * pThat,void (* pPrintFN)(void * pThat,const char * pFmt,...))
```

AST · строки 1116–1129

```
1118 Вызывает pPrintFN(pThat, "===== VoD+ ABR state =====")
1120 Вызывает pPrintFN(pThat, "Buffering: %d", bIsBuffering)
1121 Вызывает pPrintFN(pThat, "Rebuffering: %d", bIsRebuffering)
1122 Вызывает pPrintFN(pThat, "Paused: %d", bIsPaused)
1124 Вызывает pPrintFN(pThat, "  Catchup rate: %.3f", Info->ABRGetRenderRateScale())
1125 Вызывает pPrintFN(pThat, "Network latency: %.3f", VideoWorkVars.AverageLatency.GetWeightedMax(DefaultNetworkLatency))
1126 Объявляет — bool bEOS = false;
1127 Объявляет — double Dur = GetPlayablePlayerDuration(bEOS, GetPrimaryStreamType());
1128 Вызывает pPrintFN(pThat, "Duration avail: %.3f, EOS=%d", Dur, bEOS)
```

<a id="sym-443173"></a>

## Electra::IABROnDemandPlus::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.h, строка 13 · prototype

```
IABROnDemandPlus * Electra::IABROnDemandPlus::Create(IABRInfoInterface * InIInfo,EMediaFormatType InFormatType,EABRPresentationType InPresentationType)
```

[Разбор связанной реализации](symbols-0444.md#sym-443145)

<a id="sym-443174"></a>

## Electra::IABROnDemandPlus::~IABROnDemandPlus

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/ABRRules/ABRVoDPlus.h, строка 14 · prototype

```
Electra::IABROnDemandPlus::~IABROnDemandPlus()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-443175"></a>

## Electra::IAdaptiveStreamingPlayer::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 29 · function

```
TSharedPtr<IAdaptiveStreamingPlayer,ESPMode::ThreadSafe> Electra::IAdaptiveStreamingPlayer::Create(const IAdaptiveStreamingPlayer::FCreateParam & InCreateParameters)
```

AST · строки 29–32

```
31 Возвращает MakeShareable(new FAdaptiveStreamingPlayer(InCreateParameters), FAdaptiveStreamingPlayer::TDeleter())
```

<a id="sym-443176"></a>

## Electra::IAdaptiveStreamingPlayer::DebugHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 34 · function

```
void Electra::IAdaptiveStreamingPlayer::DebugHandle(void * pPlayer,void (* debugDrawPrintf)(void * pPlayer,const char * pFmt,...))
```

Передаёт управление FAdaptiveStreamingPlayer::DebugHandle с аргументами pPlayer, debugDrawPrintf. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает FAdaptiveStreamingPlayer::DebugHandle(pPlayer, debugDrawPrintf)
```

<a id="sym-443177"></a>

## Electra::FAdaptiveStreamingPlayer::FAdaptiveStreamingPlayer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 48 · function

```
Electra::FAdaptiveStreamingPlayer::FAdaptiveStreamingPlayer(const IAdaptiveStreamingPlayer::FCreateParam & InCreateParameters)
```

AST · строки 48–123

```
50 Вызывает Electra::AddActivePlayerInstance()
52 Записывает в CurrentMediaSamples значение MakeShared<FMediaSamples, ESPMode::ThreadSafe>()
53 Записывает в EmptyMediaSamples значение MakeShared<FMediaSamples, ESPMode::ThreadSafe>()
54 Записывает в VideoOutput.OutputHandler значение MakeShared<FOutputHandlerVideo, ESPMode::ThreadSafe>()
55 Вызывает VideoOutput.OutputHandler->SetOutputTexturePool(InCreateParameters.OutputTexturePool)
56 Вызывает VideoOutput.OutputHandler->SetMediaSamples(CurrentMediaSamples)
57 Записывает в AudioOutput.OutputHandler значение MakeShared<FOutputHandlerAudio, ESPMode::ThreadSafe>()
58 Вызывает AudioOutput.OutputHandler->SetOutputAudioSamplePool(InCreateParameters.OutputAudioSamplePool)
59 Вызывает AudioOutput.OutputHandler->SetMediaSamples(CurrentMediaSamples)
61 Записывает в ExternalPlayerGUID значение InCreateParameters.ExternalPlayerGUID
62 Записывает в UseSharedWorkerThreads значение InCreateParameters.WorkerThreads
63 Записывает в CurrentState значение EPlayerState::eState_Idle
64 Записывает в PipelineState значение EPipelineState::ePipeline_Stopped
65 Записывает в DecoderState значение EDecoderState::eDecoder_Paused
66 Записывает в StreamState значение EStreamState::eStream_Running
67 Записывает в RenderRateScale значение 1.0
68 Записывает в StreamReaderHandler значение nullptr
69 Записывает в bStreamingHasStarted значение false
70 Записывает в RebufferCause значение ERebufferCause::None
71 Записывает в Manifest значение nullptr
72 Записывает в LastBufferingState значение EPlayerState::eState_Buffering
73 Записывает в bIsClosing значение false
75 Вызывает RebufferDetectedAtPlayPos.SetToInvalid()
77 Записывает в CurrentPlaybackSequenceID[0] значение 0
78 Записывает в CurrentPlaybackSequenceID[1] значение 0
79 Записывает в CurrentPlaybackSequenceID[2] значение 0
80 Записывает в CurrentPlaybackSequenceID[3] значение 0
81 Вызывает CurrentPlaybackSequenceState.Reset()
83 Записывает в bIsVideoDeselected значение false
84 Записывает в bIsAudioDeselected значение false
85 Записывает в bIsTextDeselected значение false
87 Записывает в DataAvailabilityStateVid.StreamType значение EStreamType::Video
88 Записывает в DataAvailabilityStateVid.Availability значение Metrics::FDataAvailabilityChange::EAvailability::DataNotAvailable
89 Записывает в DataAvailabilityStateAud.StreamType значение EStreamType::Audio
90 Записывает в DataAvailabilityStateAud.Availability значение Metrics::FDataAvailabilityChange::EAvailability::DataNotAvailable
91 Записывает в DataAvailabilityStateTxt.StreamType значение EStreamType::Subtitle
92 Записывает в DataAvailabilityStateTxt.Availability значение Metrics::FDataAvailabilityChange::EAvailability::DataNotAvailable
95 Вызывает SelectedStreamAttributesTxt.Deselect()
99 Записывает в SynchronizedUTCTime значение ISynchronizedUTCTime::Create()
100 Вызывает SynchronizedUTCTime->SetTime(MEDIAutcTime::Current())
103 Записывает в RenderClock значение MakeSharedTS<FMediaRenderClock>()
106 Записывает в AEMSEventHandler значение IAdaptiveStreamingPlayerAEMSHandler::Create()
108 Записывает в bShouldBePaused значение false
109 Записывает в bShouldBePlaying значение false
111 Вызывает SeekVars.Reset()
112 Записывает в CurrentLoopState значение {}
113 Вызывает NextLoopStates.Empty()
114 Записывает в bFirstSegmentRequestIsForLooping значение false
116 Записывает в BitrateCeiling значение 0
117 Записывает в VideoResolutionLimitWidth значение 0
118 Записывает в VideoResolutionLimitHeight значение 0
120 Вызывает TMediaInterlockedExchangePointer(PointerToLatestPlayer, this)
122 Вызывает StartWorkerThread()
```

<a id="sym-443178"></a>

## Electra::FAdaptiveStreamingPlayer::~FAdaptiveStreamingPlayer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 131 · function

```
Electra::FAdaptiveStreamingPlayer::~FAdaptiveStreamingPlayer()
```

AST · строки 131–150

```
133 Вызывает TMediaInterlockedExchangePointer(PointerToLatestPlayer, (FAdaptiveStreamingPlayer*)0)
135 Объявляет — FMediaEvent doneSig;
136 Вызывает WorkerThread.SendCloseMessage(&doneSig)
137 Вызывает doneSig.Wait()
138 Вызывает StopWorkerThread()
140 Вызывает MetricListenerCriticalSection.Lock()
141 Вызывает MetricListeners.Empty()
142 Вызывает MetricListenerCriticalSection.Unlock()
144 Вызывает RenderClock.Reset()
145 Операция — delete SynchronizedUTCTime
147 Операция — delete AEMSEventHandler
149 Вызывает Electra::RemoveActivePlayerInstance()
```

<a id="sym-443179"></a>

## Electra::FAdaptiveStreamingPlayer::GetError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 160 · function

```
FErrorDetail Electra::FAdaptiveStreamingPlayer::GetError() const
```

AST · строки 160–164

```
162 Объявляет — FScopeLock lock(&DiagnosticsCriticalSection);
163 Возвращает LastErrorDetail
```

<a id="sym-443180"></a>

## Electra::FAdaptiveStreamingPlayer::GetStreamBufferUtilization

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 174 · function

```
void Electra::FAdaptiveStreamingPlayer::GetStreamBufferUtilization(FAccessUnitBufferInfo & OutInfo,const FAccessUnit * InForThis)
```

AST · строки 174–214

```
176 Объявляет — FScopeLock lock(&DataBuffersCriticalSection);
177 Объявляет — bool bFirst = true;
178 Если (ActiveDataOutputBuffers.IsValid())
180   Объявляет — TSharedPtrTS<FMultiTrackAccessUnitBuffer> MultiBuffer = ActiveDataOutputBuffers->GetBuffer(InForThis->ESType);
181   Объявляет — TSharedPtrTS<FAccessUnitBuffer> TrackBuffer = MultiBuffer ? MultiBuffer->FindBufferFor(InForThis->BufferSourceInfo) : nullptr;
182   Если (TrackBuffer)
184     Вызывает TrackBuffer->GetStats(OutInfo)
185     Записывает в bFirst значение false
188 Цикл — for(int32 i=0,iMax=NextDataBuffers.Num(); i<iMax; ++i)
190   Объявляет — TSharedPtrTS<FMultiTrackAccessUnitBuffer> MultiBuffer = NextDataBuffers[i]->GetBuffer(InForThis->ESType);
191   Объявляет — TSharedPtrTS<FAccessUnitBuffer> TrackBuffer = MultiBuffer ? MultiBuffer->FindBufferFor(InForThis->BufferSourceInfo) : nullptr;
192   Если (TrackBuffer)
194     Если (bFirst)
196       Вызывает TrackBuffer->GetStats(OutInfo)
197       Записывает в bFirst значение false
199     Иначе
201       Объявляет — FAccessUnitBufferInfo info;
202       Вызывает TrackBuffer->GetStats(info)
203       Обновляет OutInfo.PlayableDuration операцией += с info.PlayableDuration
204       Обновляет OutInfo.CurrentMemInUse операцией += с info.CurrentMemInUse
205       Обновляет OutInfo.NumCurrentAccessUnits операцией += с info.NumCurrentAccessUnits
206       Обновляет OutInfo.bEndOfData операцией |= с info.bEndOfData
207       Если (i == iMax-1)
209         Записывает в OutInfo.bLastPushWasBlocked значение info.bLastPushWasBlocked
```

<a id="sym-443181"></a>

## Electra::FAdaptiveStreamingPlayer::GetStreamBufferUtilization

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 216 · function

```
void Electra::FAdaptiveStreamingPlayer::GetStreamBufferUtilization(FAccessUnitBufferInfo & OutInfo,EStreamType BufferType)
```

AST · строки 216–263

```
218 Объявляет — FScopeLock lock(&DataBuffersCriticalSection);
221 Объявляет — bool bFirst = true;
222 Если (ActiveDataOutputBuffers.IsValid())
224   Объявляет — TSharedPtrTS<FMultiTrackAccessUnitBuffer> Buffer = ActiveDataOutputBuffers->GetBuffer(BufferType);
225   Если (Buffer.IsValid())
227     Вызывает Buffer->GetStats(OutInfo)
228     Записывает в bFirst значение false
233 Цикл — for(int32 i=0,iMax=NextDataBuffers.Num(); i<iMax; ++i)
235   Объявляет — TSharedPtrTS<FMultiTrackAccessUnitBuffer> Buffer = NextDataBuffers[i]->GetBuffer(BufferType);
236   Если (Buffer.IsValid())
238     Если (bFirst)
240       Вызывает Buffer->GetStats(OutInfo)
241       Записывает в bFirst значение false
243     Иначе
245       Объявляет — FAccessUnitBufferInfo info;
246       Вызывает Buffer->GetStats(info)
247       Обновляет OutInfo.PlayableDuration операцией += с info.PlayableDuration
248       Обновляет OutInfo.CurrentMemInUse операцией += с info.CurrentMemInUse
249       Обновляет OutInfo.NumCurrentAccessUnits операцией += с info.NumCurrentAccessUnits
252       Если (info.bEndOfData)
254         Записывает в OutInfo.bEndOfData значение info.bEndOfData
256       Если (i == iMax-1)
258         Записывает в OutInfo.bLastPushWasBlocked значение info.bLastPushWasBlocked
```

<a id="sym-443182"></a>

## Electra::FAdaptiveStreamingPlayer::UpdateDiagnostics

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 272 · function

```
void Electra::FAdaptiveStreamingPlayer::UpdateDiagnostics()
```

AST · строки 272–289

```
274 Объявляет — FAccessUnitBufferInfo vidInf;
275 Объявляет — FAccessUnitBufferInfo audInf;
276 Объявляет — FAccessUnitBufferInfo txtInf;
277 Вызывает GetStreamBufferUtilization(vidInf, EStreamType::Video)
278 Вызывает GetStreamBufferUtilization(audInf, EStreamType::Audio)
279 Вызывает GetStreamBufferUtilization(txtInf, EStreamType::Subtitle)
280 Объявляет — int64 tNow = MEDIAutcTime::CurrentMSec();
281 Вызывает DiagnosticsCriticalSection.Lock()
282 Записывает в VideoBufferStats.StreamBuffer значение vidInf
283 Записывает в AudioBufferStats.StreamBuffer значение audInf
284 Записывает в TextBufferStats.StreamBuffer значение txtInf
285 Вызывает VideoBufferStats.UpdateStalledDuration(tNow)
286 Вызывает AudioBufferStats.UpdateStalledDuration(tNow)
287 Вызывает TextBufferStats.UpdateStalledDuration(tNow)
288 Вызывает DiagnosticsCriticalSection.Unlock()
```

<a id="sym-443183"></a>

## Electra::FAdaptiveStreamingPlayer::UpdateFrameStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 291 · function

```
void Electra::FAdaptiveStreamingPlayer::UpdateFrameStats(bool bFinal)
```

AST · строки 291–357

```
293 Объявляет — bool bSendReport = bFinal;
295 Если (CurrentState == EPlayerState::eState_Paused)
297   Если (DroppedFrameStats.LastProcessedTime >= 0 && DroppedFrameStats.PausedDelta < 0)
299     Записывает в DroppedFrameStats.PausedDelta значение MEDIAutcTime::CurrentMSec() - DroppedFrameStats.LastProcessedTime
302 Иначе
302   Если (CurrentState == EPlayerState::eState_Playing)
305     Объявляет — uint64 NumNewDroppedVideoFrames = VideoOutput.PeekNewlyNumDroppedSamples();
306     Обновляет bSendReport операцией |= с NumNewDroppedVideoFrames != 0
307     Если (DroppedFrameStats.ReportingIntervalMs > 0)
310       Если (NumNewDroppedVideoFrames)
312         Объявляет — FDroppedFrameStats::FEntry& NewEntry = DroppedFrameStats.Entries.Emplace_GetRef();
313         Записывает в NewEntry.DropCount значение NumNewDroppedVideoFrames
315       Объявляет — int64 tNow = MEDIAutcTime::CurrentMSec();
317       Если (DroppedFrameStats.LastProcessedTime < 0)
319         Записывает в DroppedFrameStats.LastProcessedTime значение tNow
322       Если (DroppedFrameStats.PausedDelta > 0)
324         Записывает в DroppedFrameStats.LastProcessedTime значение tNow - DroppedFrameStats.PausedDelta
325         Записывает в DroppedFrameStats.PausedDelta значение -1
327       Объявляет — int64 tElapsed = tNow - DroppedFrameStats.LastProcessedTime;
328       Если (bFinal || tElapsed >= DroppedFrameStats.ReportingIntervalMs)
331         Объявляет — uint64 DropsInInterval = 0;
332         Перебор — for(auto& e : DroppedFrameStats.Entries)
334           Обновляет DropsInInterval операцией += с e.DropCount
336         Вызывает DroppedFrameStats.Entries.Empty()
337         Если (DropsInInterval)
339           Вызывает DroppedFrameStats.AverageDropsPerInterval.AddValue((int64)DropsInInterval)
340           Операция — ++DroppedFrameStats.NumIntervalsWithDrops
342         Записывает в DroppedFrameStats.LastProcessedTime значение tNow
343         Операция — ++DroppedFrameStats.NumIntervals
344         Записывает в bSendReport значение true
348 Если (bSendReport)
350   Вызывает DispatchEvent(FMetricEvent::ReportVideoFrameStats(VideoOutput.GetTotalAddedSamples(), VideoOutput.GetTotalNumDroppedSamples(), VideoOutput.GetNewlyNumDroppedSamples(), DroppedFrameStats))
353 Если (bFinal)
355   Записывает в DroppedFrameStats.ReportingIntervalMs значение -1
```

<a id="sym-443184"></a>

## Electra::FAdaptiveStreamingPlayer::Initialize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 368 · function

```
void Electra::FAdaptiveStreamingPlayer::Initialize(const FParamDict & Options)
```

AST · строки 368–372

```
370 Записывает в PlayerOptions значение Options
371 Вызывает WorkerThread.SendInitializeMessage()
```

<a id="sym-443185"></a>

## Electra::FAdaptiveStreamingPlayer::ModifyOptions

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 374 · function

```
void Electra::FAdaptiveStreamingPlayer::ModifyOptions(const FParamDict & InOptionsToSetOrChange,const FParamDict & InOptionsToClear)
```

Передаёт управление WorkerThread.SendOptionChangeMessage с аргументами InOptionsToSetOrChange, InOptionsToClear. Сам вызов записан как отдельная инструкция.

AST · строки 374–377

```
376 Вызывает WorkerThread.SendOptionChangeMessage(InOptionsToSetOrChange, InOptionsToClear)
```

<a id="sym-443186"></a>

## Electra::FAdaptiveStreamingPlayer::GetMediaInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 379 · function

```
FVariantValue Electra::FAdaptiveStreamingPlayer::GetMediaInfo(FName InKey) const
```

Возвращает результат MediaInfoDictionary.GetValue с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–382

```
381 Возвращает MediaInfoDictionary.GetValue(InKey)
```

<a id="sym-443187"></a>

## Electra::FAdaptiveStreamingPlayer::SetStaticResourceProviderCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 384 · function

```
void Electra::FAdaptiveStreamingPlayer::SetStaticResourceProviderCallback(const TSharedPtr<IAdaptiveStreamingPlayerResourceProvider,ESPMode::ThreadSafe> & InStaticResourceProvider)
```

Выполняет присваивание StaticResourceProvider из InStaticResourceProvider. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 384–387

```
386 Записывает в StaticResourceProvider значение InStaticResourceProvider
```

<a id="sym-443188"></a>

## Electra::FAdaptiveStreamingPlayer::AddMetricsReceiver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 389 · function

```
void Electra::FAdaptiveStreamingPlayer::AddMetricsReceiver(IAdaptiveStreamingPlayerMetrics * InMetricsReceiver)
```

AST · строки 389–399

```
391 Если (InMetricsReceiver)
393   Объявляет — FScopeLock lock(&MetricListenerCriticalSection);
394   Если (MetricListeners.Find(InMetricsReceiver) == INDEX_NONE)
396     Вызывает MetricListeners.Push(InMetricsReceiver)
```

<a id="sym-443189"></a>

## Electra::FAdaptiveStreamingPlayer::RemoveMetricsReceiver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 401 · function

```
void Electra::FAdaptiveStreamingPlayer::RemoveMetricsReceiver(IAdaptiveStreamingPlayerMetrics * InMetricsReceiver)
```

AST · строки 401–408

```
403 Если (InMetricsReceiver)
405   Объявляет — FScopeLock lock(&MetricListenerCriticalSection);
406   Вызывает MetricListeners.Remove(InMetricsReceiver)
```

<a id="sym-443190"></a>

## Electra::FAdaptiveStreamingPlayer::AddAEMSReceiver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 410 · function

```
void Electra::FAdaptiveStreamingPlayer::AddAEMSReceiver(TWeakPtrTS<IAdaptiveStreamingPlayerAEMSReceiver> InReceiver,FString InForSchemeIdUri,FString InForValue,IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode InDispatchMode)
```

Передаёт управление AEMSEventHandler->AddAEMSReceiver с аргументами InReceiver, InForSchemeIdUri, InForValue, InDispatchMode, true. Сам вызов записан как отдельная инструкция.

AST · строки 410–413

```
412 Вызывает AEMSEventHandler->AddAEMSReceiver(InReceiver, InForSchemeIdUri, InForValue, InDispatchMode, true)
```

<a id="sym-443191"></a>

## Electra::FAdaptiveStreamingPlayer::RemoveAEMSReceiver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 415 · function

```
void Electra::FAdaptiveStreamingPlayer::RemoveAEMSReceiver(TWeakPtrTS<IAdaptiveStreamingPlayerAEMSReceiver> InReceiver,FString InForSchemeIdUri,FString InForValue,IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode InDispatchMode)
```

Передаёт управление AEMSEventHandler->RemoveAEMSReceiver с аргументами InReceiver, InForSchemeIdUri, InForValue, InDispatchMode. Сам вызов записан как отдельная инструкция.

AST · строки 415–418

```
417 Вызывает AEMSEventHandler->RemoveAEMSReceiver(InReceiver, InForSchemeIdUri, InForValue, InDispatchMode)
```

<a id="sym-443192"></a>

## Electra::FAdaptiveStreamingPlayer::DispatchEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 430 · function

```
void Electra::FAdaptiveStreamingPlayer::DispatchEvent(TSharedPtrTS<FMetricEvent> Event)
```

AST · строки 430–440

```
432 Если (EventDispatcher.IsValid())
434   Если (DoesSharedInstanceExist())
436     Записывает в Event->Player значение SharedThis(this)
438   Вызывает EventDispatcher->DispatchEvent(Event)
```

<a id="sym-443193"></a>

## Electra::FAdaptiveStreamingPlayer::FireSyncEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 442 · function

```
void Electra::FAdaptiveStreamingPlayer::FireSyncEvent(TSharedPtrTS<FMetricEvent> Event)
```

AST · строки 442–541

```
444 Вызывает LockMetricsReceivers()
445 Объявляет — const TArray<IAdaptiveStreamingPlayerMetrics*, TInlineAllocator<4>>& Listeners = GetMetricsReceivers();
446 Цикл — for(int32 i=0; i<Listeners.Num(); ++i)
448   Выбор ветви — switch(Event->Type)
450     Ветка FMetricEvent::EType::OpenSource
451       Вызывает Listeners[i]->ReportOpenSource(Event->Param.URL)
452       Выходит из ближайшего цикла или switch — break;
453     Ветка FMetricEvent::EType::ReceivedMainPlaylist
454       Вызывает Listeners[i]->ReportReceivedMainPlaylist(Event->Param.URL)
455       Выходит из ближайшего цикла или switch — break;
456     Ветка FMetricEvent::EType::ReceivedPlaylists
457       Вызывает Listeners[i]->ReportReceivedPlaylists()
458       Выходит из ближайшего цикла или switch — break;
459     Ветка FMetricEvent::EType::TracksChanged
460       Вызывает Listeners[i]->ReportTracksChanged()
461       Выходит из ближайшего цикла или switch — break;
462     Ветка FMetricEvent::EType::BufferingStart
463       Вызывает Listeners[i]->ReportBufferingStart(Event->Param.BufferingReason)
464       Выходит из ближайшего цикла или switch — break;
465     Ветка FMetricEvent::EType::BufferingEnd
466       Вызывает Listeners[i]->ReportBufferingEnd(Event->Param.BufferingReason)
467       Выходит из ближайшего цикла или switch — break;
468     Ветка FMetricEvent::EType::Bandwidth
469       Вызывает Listeners[i]->ReportBandwidth(Event->Param.Bandwidth.EffectiveBps, Event->Param.Bandwidth.ThroughputBps, Event->Param.Bandwidth.Latency)
470       Выходит из ближайшего цикла или switch — break;
471     Ветка FMetricEvent::EType::BufferUtilization
472       Вызывает Listeners[i]->ReportBufferUtilization(Event->Param.BufferStats)
473       Выходит из ближайшего цикла или switch — break;
474     Ветка FMetricEvent::EType::PlaylistDownload
475       Вызывает Listeners[i]->ReportPlaylistDownload(Event->Param.PlaylistStats)
476       Выходит из ближайшего цикла или switch — break;
477     Ветка FMetricEvent::EType::SegmentDownload
478       Вызывает Listeners[i]->ReportSegmentDownload(Event->Param.SegmentStats)
479       Выходит из ближайшего цикла или switch — break;
480     Ветка FMetricEvent::EType::LicenseKey
481       Вызывает Listeners[i]->ReportLicenseKey(Event->Param.LicenseKeyStats)
482       Выходит из ближайшего цикла или switch — break;
483     Ветка FMetricEvent::EType::DataAvailabilityChange
484       Вызывает Listeners[i]->ReportDataAvailabilityChange(Event->Param.DataAvailability)
485       Выходит из ближайшего цикла или switch — break;
486     Ветка FMetricEvent::EType::VideoQualityChange
487       Вызывает Listeners[i]->ReportVideoQualityChange(Event->Param.QualityChange.NewBitrate, Event->Param.QualityChange.PrevBitrate, Event->Param.QualityChange.bIsDrastic)
488       Выходит из ближайшего цикла или switch — break;
489     Ветка FMetricEvent::EType::AudioQualityChange
490       Вызывает Listeners[i]->ReportAudioQualityChange(Event->Param.QualityChange.NewBitrate, Event->Param.QualityChange.PrevBitrate, Event->Param.QualityChange.bIsDrastic)
491       Выходит из ближайшего цикла или switch — break;
492     Ветка FMetricEvent::EType::CodecFormatChange
493       Вызывает Listeners[i]->ReportDecodingFormatChange(Event->Param.CodecFormatChange)
494       Выходит из ближайшего цикла или switch — break;
495     Ветка FMetricEvent::EType::PrerollStart
496       Вызывает Listeners[i]->ReportPrerollStart()
497       Выходит из ближайшего цикла или switch — break;
498     Ветка FMetricEvent::EType::PrerollEnd
499       Вызывает Listeners[i]->ReportPrerollEnd()
500       Выходит из ближайшего цикла или switch — break;
501     Ветка FMetricEvent::EType::PlaybackStart
502       Вызывает Listeners[i]->ReportPlaybackStart()
503       Выходит из ближайшего цикла или switch — break;
504     Ветка FMetricEvent::EType::PlaybackPaused
505       Вызывает Listeners[i]->ReportPlaybackPaused()
506       Выходит из ближайшего цикла или switch — break;
507     Ветка FMetricEvent::EType::PlaybackResumed
508       Вызывает Listeners[i]->ReportPlaybackResumed()
509       Выходит из ближайшего цикла или switch — break;
510     Ветка FMetricEvent::EType::PlaybackEnded
511       Вызывает Listeners[i]->ReportPlaybackEnded()
512       Выходит из ближайшего цикла или switch — break;
513     Ветка FMetricEvent::EType::PlaybackJumped
514       Вызывает Listeners[i]->ReportJumpInPlayPosition(Event->Param.TimeJump.ToNewTime, Event->Param.TimeJump.FromTime, Event->Param.TimeJump.Reason)
515       Выходит из ближайшего цикла или switch — break;
516     Ветка FMetricEvent::EType::PlaybackStopped
517       Вызывает Listeners[i]->ReportPlaybackStopped()
518       Выходит из ближайшего цикла или switch — break;
519     Ветка FMetricEvent::EType::SeekCompleted
520       Вызывает Listeners[i]->ReportSeekCompleted()
521       Выходит из ближайшего цикла или switch — break;
522     Ветка FMetricEvent::EType::MediaMetadataChanged
523       Вызывает Listeners[i]->ReportMediaMetadataChanged(Event->Param.MediaMetadataChange.NewMetadata)
524       Выходит из ближайшего цикла или switch — break;
525     Ветка FMetricEvent::EType::Errored
526       Вызывает Listeners[i]->ReportError(Event->Param.ErrorDetail.GetPrintable())
527       Выходит из ближайшего цикла или switch — break;
528     Ветка FMetricEvent::EType::LogMessage
529       Вызывает Listeners[i]->ReportLogMessage(Event->Param.LogMessage.Level, Event->Param.LogMessage.Message, Event->Param.LogMessage.AtMillis)
530       Выходит из ближайшего цикла или switch — break;
531     Ветка FMetricEvent::EType::VideoFrameStats
532       Вызывает Listeners[i]->ReportVideoFrameStats(Event->Param.FrameStats)
533       Выходит из ближайшего цикла или switch — break;
536 Вызывает UnlockMetricsReceivers()
537 Если (Event->EventSignal)
539   Вызывает Event->EventSignal->Signal()
```

<a id="sym-443194"></a>

## Electra::FAdaptiveStreamingPlayer::StartWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 548 · function

```
void Electra::FAdaptiveStreamingPlayer::StartWorkerThread()
```

AST · строки 548–561

```
551 Если (!EventDispatcher.IsValid())
553   Записывает в EventDispatcher значение FAdaptiveStreamingPlayerEventHandler::Create(UseSharedWorkerThreads != IAdaptiveStreamingPlayer::FCreateParam::EWorkerThreads::DedicatedWorkerAndEventDispatch)
555 Если (!SharedWorkerThread.IsValid())
557   Записывает в SharedWorkerThread значение FAdaptiveStreamingPlayerWorkerThread::Create(UseSharedWorkerThreads == IAdaptiveStreamingPlayer::FCreateParam::EWorkerThreads::Shared)
558   Вызывает WorkerThread.SetSharedWorkerThread(SharedWorkerThread)
559   Вызывает SharedWorkerThread->AddPlayerInstance(this)
```

<a id="sym-443195"></a>

## Electra::FAdaptiveStreamingPlayer::StopWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 568 · function

```
void Electra::FAdaptiveStreamingPlayer::StopWorkerThread()
```

AST · строки 568–577

```
570 Если (SharedWorkerThread.IsValid())
572   Вызывает WorkerThread.SetSharedWorkerThread(nullptr)
573   Вызывает SharedWorkerThread->RemovePlayerInstance(this)
574   Вызывает SharedWorkerThread.Reset()
576 Вызывает EventDispatcher.Reset()
```

<a id="sym-443196"></a>

## Electra::FAdaptiveStreamingPlayer::EnableFrameAccurateSeeking

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 584 · function

```
void Electra::FAdaptiveStreamingPlayer::EnableFrameAccurateSeeking(bool bEnabled)
```

AST · строки 584–587

```
586 Вызывает PlayerOptions.Set(OptionKeyFrameAccurateSeek, FVariantValue(bEnabled))
```

<a id="sym-443197"></a>

## Electra::FAdaptiveStreamingPlayer::SetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 594 · function

```
void Electra::FAdaptiveStreamingPlayer::SetPlaybackRange(const FPlaybackRange & InPlaybackRange)
```

Передаёт управление PlaybackState.SetPlayRange с аргументами InPlaybackRange. Сам вызов записан как отдельная инструкция.

AST · строки 594–597

```
596 Вызывает PlaybackState.SetPlayRange(InPlaybackRange)
```

<a id="sym-443198"></a>

## Electra::FAdaptiveStreamingPlayer::GetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 604 · function

```
void Electra::FAdaptiveStreamingPlayer::GetPlaybackRange(FPlaybackRange & OutPlaybackRange)
```

Передаёт управление PlaybackState.GetPlayRange с аргументами OutPlaybackRange. Сам вызов записан как отдельная инструкция.

AST · строки 604–607

```
606 Вызывает PlaybackState.GetPlayRange(OutPlaybackRange)
```

<a id="sym-443199"></a>

## Electra::FAdaptiveStreamingPlayer::GetSupportedRates

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 610 · function

```
TRangeSet<double> Electra::FAdaptiveStreamingPlayer::GetSupportedRates(EPlaybackRateType InForPlayRateType)
```

Возвращает результат PlaybackState.GetPlaybackRates с аргументами InForPlayRateType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 610–613

```
612 Возвращает PlaybackState.GetPlaybackRates(InForPlayRateType)
```

<a id="sym-443200"></a>

## Electra::FAdaptiveStreamingPlayer::SetPlayRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 615 · function

```
void Electra::FAdaptiveStreamingPlayer::SetPlayRate(double InDesiredPlayRate,const FTrickplayParams & InParameters)
```

Передаёт управление PlaybackState.SetDesiredPlayRate с аргументами InDesiredPlayRate, InParameters. Сам вызов записан как отдельная инструкция.

AST · строки 615–618

```
617 Вызывает PlaybackState.SetDesiredPlayRate(InDesiredPlayRate, InParameters)
```

<a id="sym-443201"></a>

## Electra::FAdaptiveStreamingPlayer::GetPlayRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 620 · function

```
double Electra::FAdaptiveStreamingPlayer::GetPlayRate() const
```

Возвращает результат PlaybackState.GetDesiredPlayRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 620–624

```
623 Возвращает PlaybackState.GetDesiredPlayRate()
```

<a id="sym-443202"></a>

## Electra::FAdaptiveStreamingPlayer::LoadManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 631 · function

```
void Electra::FAdaptiveStreamingPlayer::LoadManifest(const FString & InManifestURL)
```

AST · строки 631–634

```
633 Вызывает WorkerThread.SendLoadManifestMessage(InManifestURL, FString())
```

<a id="sym-443203"></a>

## Electra::FAdaptiveStreamingPlayer::GetMediaSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 641 · function

```
TSharedPtr<FMediaSamples,ESPMode::ThreadSafe> Electra::FAdaptiveStreamingPlayer::GetMediaSamples()
```

AST · строки 641–645

```
643 Объявляет — TSharedPtr<FMediaSamples, ESPMode::ThreadSafe> ms(CurrentMediaSamples);
644 Возвращает ms.IsValid() ? ms : EmptyMediaSamples
```

<a id="sym-443204"></a>

## Electra::FAdaptiveStreamingPlayer::Pause

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 653 · function

```
void Electra::FAdaptiveStreamingPlayer::Pause()
```

Передаёт управление WorkerThread.SendPauseMessage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 653–656

```
655 Вызывает WorkerThread.SendPauseMessage()
```

<a id="sym-443205"></a>

## Electra::FAdaptiveStreamingPlayer::Resume

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 664 · function

```
void Electra::FAdaptiveStreamingPlayer::Resume()
```

Передаёт управление WorkerThread.SendResumeMessage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 664–667

```
666 Вызывает WorkerThread.SendResumeMessage()
```

<a id="sym-443206"></a>

## Electra::FAdaptiveStreamingPlayer::SeekTo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 677 · function

```
void Electra::FAdaptiveStreamingPlayer::SeekTo(const FSeekParam & NewPosition)
```

AST · строки 677–684

```
679 Объявляет — FTimeRange NewPlayRange = PlaybackState.GetPlayRange();
680 Объявляет — FScopeLock lock(&SeekVars.Lock);
681 Записывает в SeekVars.PendingRequest значение NewPosition
682 Записывает в SeekVars.PlayrangeOnRequest значение NewPlayRange
683 Вызывает WorkerThread.TriggerSharedWorkerThread()
```

<a id="sym-443207"></a>

## Electra::FAdaptiveStreamingPlayer::Stop

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 692 · function

```
void Electra::FAdaptiveStreamingPlayer::Stop()
```

AST · строки 692–697

```
694 Объявляет — FMediaEvent doneSig;
695 Вызывает WorkerThread.SendCloseMessage(&doneSig)
696 Вызывает doneSig.Wait()
```

<a id="sym-443208"></a>

## Electra::FAdaptiveStreamingPlayer::SetLooping

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 706 · function

```
void Electra::FAdaptiveStreamingPlayer::SetLooping(const FLoopParam & InLoopParams)
```

Передаёт управление PlaybackState.RequestLooping с аргументами InLoopParams. Сам вызов записан как отдельная инструкция.

AST · строки 706–709

```
708 Вызывает PlaybackState.RequestLooping(InLoopParams)
```

<a id="sym-443209"></a>

## Electra::FAdaptiveStreamingPlayer::HaveMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 718 · function

```
bool Electra::FAdaptiveStreamingPlayer::HaveMetadata() const
```

Возвращает результат PlaybackState.GetHaveMetadata без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 718–721

```
720 Возвращает PlaybackState.GetHaveMetadata()
```

<a id="sym-443210"></a>

## Electra::FAdaptiveStreamingPlayer::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 730 · function

```
FTimeValue Electra::FAdaptiveStreamingPlayer::GetDuration() const
```

Возвращает результат PlaybackState.GetDuration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 730–733

```
732 Возвращает PlaybackState.GetDuration()
```

<a id="sym-443211"></a>

## Electra::FAdaptiveStreamingPlayer::GetPlayPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 741 · function

```
FTimeValue Electra::FAdaptiveStreamingPlayer::GetPlayPosition() const
```

Возвращает результат PlaybackState.GetPlayPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 741–744

```
743 Возвращает PlaybackState.GetPlayPosition()
```

<a id="sym-443212"></a>

## Electra::FAdaptiveStreamingPlayer::GetSeekableRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 753 · function

```
void Electra::FAdaptiveStreamingPlayer::GetSeekableRange(FTimeRange & OutRange) const
```

Передаёт управление PlaybackState.GetSeekableRange с аргументами OutRange. Сам вызов записан как отдельная инструкция.

AST · строки 753–756

```
755 Вызывает PlaybackState.GetSeekableRange(OutRange)
```

<a id="sym-443213"></a>

## Electra::FAdaptiveStreamingPlayer::GetTimelineRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 764 · function

```
void Electra::FAdaptiveStreamingPlayer::GetTimelineRange(FTimeRange & OutRange) const
```

Передаёт управление PlaybackState.GetTimelineRange с аргументами OutRange. Сам вызов записан как отдельная инструкция.

AST · строки 764–767

```
766 Вызывает PlaybackState.GetTimelineRange(OutRange)
```

<a id="sym-443214"></a>

## Electra::FAdaptiveStreamingPlayer::HasEnded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 775 · function

```
bool Electra::FAdaptiveStreamingPlayer::HasEnded() const
```

Возвращает результат PlaybackState.GetHasEnded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 775–778

```
777 Возвращает PlaybackState.GetHasEnded()
```

<a id="sym-443215"></a>

## Electra::FAdaptiveStreamingPlayer::IsSeeking

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 786 · function

```
bool Electra::FAdaptiveStreamingPlayer::IsSeeking() const
```

Возвращает результат PlaybackState.GetIsSeeking без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 786–789

```
788 Возвращает PlaybackState.GetIsSeeking()
```

<a id="sym-443216"></a>

## Electra::FAdaptiveStreamingPlayer::IsBuffering

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 797 · function

```
bool Electra::FAdaptiveStreamingPlayer::IsBuffering() const
```

Возвращает результат PlaybackState.GetIsBuffering без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 797–800

```
799 Возвращает PlaybackState.GetIsBuffering()
```

<a id="sym-443217"></a>

## Electra::FAdaptiveStreamingPlayer::IsPlaying

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 808 · function

```
bool Electra::FAdaptiveStreamingPlayer::IsPlaying() const
```

Возвращает результат PlaybackState.GetIsPlaying без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 808–811

```
810 Возвращает PlaybackState.GetIsPlaying()
```

<a id="sym-443218"></a>

## Electra::FAdaptiveStreamingPlayer::IsPaused

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 819 · function

```
bool Electra::FAdaptiveStreamingPlayer::IsPaused() const
```

Возвращает результат PlaybackState.GetIsPaused без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 819–822

```
821 Возвращает PlaybackState.GetIsPaused()
```

<a id="sym-443219"></a>

## Electra::FAdaptiveStreamingPlayer::GetLoopState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 831 · function

```
void Electra::FAdaptiveStreamingPlayer::GetLoopState(FLoopState & OutLoopState) const
```

AST · строки 831–845

```
833 Вызывает PlaybackState.GetLoopState(OutLoopState)
841 Если (SeekVars.PendingRequest.IsSet())
843   Записывает в OutLoopState.Count значение 0
```

<a id="sym-443220"></a>

## Electra::FAdaptiveStreamingPlayer::GetReplayEventState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 847 · function

```
void Electra::FAdaptiveStreamingPlayer::GetReplayEventState(FEventReplayState & OutReplayEventState) const
```

AST · строки 847–850

```
849 Записывает в OutReplayEventState.bIsReplayEvent значение Manifest.IsValid() ? Manifest->GetReplayType() != IManifest::EReplayEventType::NoReplay : EventReplayParams.HaveReplayParams()
```

<a id="sym-443221"></a>

## Electra::FAdaptiveStreamingPlayer::GetTrackMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 860 · function

```
void Electra::FAdaptiveStreamingPlayer::GetTrackMetadata(TArray<FTrackMetadata> & OutTrackMetadata,EStreamType StreamType) const
```

AST · строки 860–879

```
862 Объявляет — TArray<FTrackMetadata> dummy1, dummy2;
863 Если (StreamType == EStreamType::Video)
865   Вызывает PlaybackState.GetTrackMetadata(OutTrackMetadata, dummy1, dummy2)
867 Иначе
867   Если (StreamType == EStreamType::Audio)
869     Вызывает PlaybackState.GetTrackMetadata(dummy1, OutTrackMetadata, dummy2)
871   Иначе
871     Если (StreamType == EStreamType::Subtitle)
873       Вызывает PlaybackState.GetTrackMetadata(dummy1, dummy2, OutTrackMetadata)
875     Иначе
877       Вызывает OutTrackMetadata.Empty()
```

<a id="sym-443222"></a>

## Electra::FAdaptiveStreamingPlayer::GetSelectedTrackAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 895 · function

```
void Electra::FAdaptiveStreamingPlayer::GetSelectedTrackAttributes(FStreamSelectionAttributes & OutAttributes,EStreamType StreamType) const
```

AST · строки 895–946

```
897 Объявляет — TSharedPtrTS<FBufferSourceInfo> BufferInfo;
899 Объявляет — auto SetOutAttributes = [&](const TSharedPtrTS<FBufferSourceInfo>& BufferInfo, const FStreamSelectionAttributes& CurrentAttr, bool bIsValidInfo) -> void { if (BufferInfo.IsValid()) { OutAttributes.Kind = BufferInfo->Kind; FString Lang = BufferInfo->LanguageTag.Get(); if (!Lang.IsEmpty()) { OutAttributes.Language_RFC4647 = MoveTemp(Lang); } else { OutAttributes.Language_RFC4647.Reset(); } OutAttributes.Codec = BufferInfo->Codec; OutAttributes.OverrideIndex = BufferInfo->HardIndex; } else { OutAttributes = CurrentAttr; // If the information is known to be valid then the stream is currently not available. // We set the override index to reflect this and return the intended selection. if (bIsValidInfo) { OutAttributes.OverrideIndex = -1; } } };
928 Объявляет — FTimeValue Now = PlaybackState.GetPlayPosition();
929 Объявляет — bool bHavePeriods;
930 Объявляет — bool bFoundTime;
931 Записывает в BufferInfo значение GetStreamBufferInfoAtTime(bHavePeriods, bFoundTime, StreamType, Now)
932 Объявляет — bool bBufferInfoValid = bHavePeriods && bFoundTime;
934 Если (StreamType == EStreamType::Video)
936   Вызывает SetOutAttributes(BufferInfo, SelectedStreamAttributesVid, bBufferInfoValid)
938 Иначе
938   Если (StreamType == EStreamType::Audio)
940     Вызывает SetOutAttributes(BufferInfo, SelectedStreamAttributesAud, bBufferInfoValid)
942   Иначе
942     Если (StreamType == EStreamType::Subtitle)
944       Вызывает SetOutAttributes(BufferInfo, SelectedStreamAttributesTxt, bBufferInfoValid)
```

<a id="sym-443223"></a>

## Electra::FAdaptiveStreamingPlayer::GetSelectedTrackAttributes::__anoned8bf1900102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 900 · function

```
void Electra::FAdaptiveStreamingPlayer::GetSelectedTrackAttributes::__anoned8bf1900102(const TSharedPtrTS<FBufferSourceInfo>& BufferInfo, const FStreamSelectionAttributes& CurrentAttr, bool bIsValidInfo)
```

Лямбда AST · строки 900–926

```
899 Захват лямбды — [&]
901 Если (BufferInfo.IsValid())
903   Записывает в OutAttributes.Kind значение BufferInfo->Kind
904   Объявляет — FString Lang = BufferInfo->LanguageTag.Get();
905   Если (!Lang.IsEmpty())
907     Записывает в OutAttributes.Language_RFC4647 значение MoveTemp(Lang)
909   Иначе
911     Вызывает OutAttributes.Language_RFC4647.Reset()
913   Записывает в OutAttributes.Codec значение BufferInfo->Codec
914   Записывает в OutAttributes.OverrideIndex значение BufferInfo->HardIndex
916 Иначе
918   Записывает в OutAttributes значение CurrentAttr
921   Если (bIsValidInfo)
923     Записывает в OutAttributes.OverrideIndex значение -1
```

<a id="sym-443224"></a>

## Electra::FAdaptiveStreamingPlayer::SetBitrateCeiling

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 955 · function

```
void Electra::FAdaptiveStreamingPlayer::SetBitrateCeiling(int32 highestSelectableBitrate)
```

Передаёт управление WorkerThread.SendBitrateMessage с аргументами EStreamType::Video, highestSelectableBitrate, 1. Сам вызов записан как отдельная инструкция.

AST · строки 955–958

```
957 Вызывает WorkerThread.SendBitrateMessage(EStreamType::Video, highestSelectableBitrate, 1)
```

<a id="sym-443225"></a>

## Electra::FAdaptiveStreamingPlayer::SetMaxResolution

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 969 · function

```
void Electra::FAdaptiveStreamingPlayer::SetMaxResolution(int32 MaxWidth,int32 MaxHeight)
```

Передаёт управление WorkerThread.SendResolutionMessage с аргументами MaxWidth, MaxHeight. Сам вызов записан как отдельная инструкция.

AST · строки 969–972

```
971 Вызывает WorkerThread.SendResolutionMessage(MaxWidth, MaxHeight)
```

<a id="sym-443226"></a>

## Electra::FAdaptiveStreamingPlayer::SetInitialStreamAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 975 · function

```
void Electra::FAdaptiveStreamingPlayer::SetInitialStreamAttributes(EStreamType StreamType,FStreamSelectionAttributes InitialSelection)
```

AST · строки 975–1014

```
977 Объявляет — bool bInitiallyDisabled = InitialSelection.OverrideIndex.IsSet() && InitialSelection.OverrideIndex.GetValue() < 0;
978 Если (bInitiallyDisabled)
980   Вызывает InitialSelection.ClearOverrideIndex()
982 Выбор ветви — switch(StreamType)
984   Ветка EStreamType::Video
986     Записывает в StreamSelectionAttributesVid значение InitialSelection
987     Выходит из ближайшего цикла или switch — break;
989   Ветка EStreamType::Audio
991     Записывает в StreamSelectionAttributesAud значение InitialSelection
992     Выходит из ближайшего цикла или switch — break;
994   Ветка EStreamType::Subtitle
996     Записывает в StreamSelectionAttributesTxt значение InitialSelection
999     Если (StreamSelectionAttributesTxt.IsSet())
1001       Вызывает SelectedStreamAttributesTxt.Select()
1003     Выходит из ближайшего цикла или switch — break;
1005   Ветка default
1007     Выходит из ближайшего цикла или switch — break;
1010 Если (bInitiallyDisabled)
1012   Вызывает InternalDeselectStream(StreamType)
```

<a id="sym-443227"></a>

## Electra::FAdaptiveStreamingPlayer::SelectTrackByAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1030 · function

```
void Electra::FAdaptiveStreamingPlayer::SelectTrackByAttributes(EStreamType StreamType,const FStreamSelectionAttributes & Attributes)
```

Передаёт управление WorkerThread.SendTrackSelectByAttributeMessage с аргументами StreamType, Attributes. Сам вызов записан как отдельная инструкция.

AST · строки 1030–1033

```
1032 Вызывает WorkerThread.SendTrackSelectByAttributeMessage(StreamType, Attributes)
```

<a id="sym-443228"></a>

## Electra::FAdaptiveStreamingPlayer::DeselectTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1042 · function

```
void Electra::FAdaptiveStreamingPlayer::DeselectTrack(EStreamType StreamType)
```

Передаёт управление WorkerThread.SendTrackDeselectMessage с аргументами StreamType. Сам вызов записан как отдельная инструкция.

AST · строки 1042–1045

```
1044 Вызывает WorkerThread.SendTrackDeselectMessage(StreamType)
```

<a id="sym-443229"></a>

## Electra::FAdaptiveStreamingPlayer::IsTrackDeselected

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1047 · function

```
bool Electra::FAdaptiveStreamingPlayer::IsTrackDeselected(EStreamType StreamType)
```

AST · строки 1047–1060

```
1049 Выбор ветви — switch(StreamType)
1051   Ветка EStreamType::Video
1052     Возвращает bIsVideoDeselected
1053   Ветка EStreamType::Audio
1054     Возвращает bIsAudioDeselected
1055   Ветка EStreamType::Subtitle
1056     Возвращает bIsTextDeselected
1057   Ветка default
1058     Возвращает true
```

<a id="sym-443230"></a>

## Electra::FAdaptiveStreamingPlayer::QueryStreamBufferInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1063 · function

```
void Electra::FAdaptiveStreamingPlayer::QueryStreamBufferInfo(FStreamBufferInfo & OutStreamBufferInfo,EStreamType InStreamType)
```

AST · строки 1063–1144

```
1065 Вызывает OutStreamBufferInfo.TimeAvailable.Empty()
1066 Вызывает OutStreamBufferInfo.TimeRequested.Empty()
1067 Вызывает OutStreamBufferInfo.TimeEnqueued.Empty()
1068 Записывает в OutStreamBufferInfo.bIsBufferActive значение IsExpectedToStreamNow(InStreamType)
1069 Объявляет — FTimeRange dl = PlaybackState.GetCurrentDownloadRequestTimeRange(InStreamType);
1070 Если (dl.IsValid())
1072   Вызывает OutStreamBufferInfo.TimeRequested.Emplace(MoveTemp(dl))
1074 Если (OutStreamBufferInfo.bIsBufferActive)
1076   Выбор ветви — switch(InStreamType)
1078     Ветка EStreamType::Video
1079     Ветка EStreamType::Audio
1081       Объявляет — auto AddBufferInfo = [](TArray<FTimeRange>& OutRanges, const TSharedPtrTS<FMultiTrackAccessUnitBuffer>& InBuffer) -> void { if (InBuffer.IsValid()) { FAccessUnitBufferInfo bi; InBuffer->GetStats(bi); if (bi.SmallestPTS.IsValid()) { FTimeRange tr; tr.Start = bi.SmallestPTS; tr.End = bi.LargestPTSPlusDur; OutRanges.Emplace(MoveTemp(tr)); } } };
1098       Объявляет — TArray<IOutputHandlerBase::FEnqueuedSampleInfo> Enqueued;
1099       Если (InStreamType == EStreamType::Video && VideoOutput.OutputHandler.IsValid())
1101         Вызывает VideoOutput.OutputHandler->GetEnqueuedSampleInfo(Enqueued)
1103       Иначе
1103         Если (InStreamType == EStreamType::Audio && AudioOutput.OutputHandler.IsValid())
1105           Вызывает AudioOutput.OutputHandler->GetEnqueuedSampleInfo(Enqueued)
1107       Если (Enqueued.Num())
1110         Объявляет — FTimeRange tr;
1111         Вызывает tr.Start.SetFromTimespan(Enqueued[0].Timestamp.GetTime())
1112         Вызывает tr.End.SetFromTimespan(Enqueued.Last().Timestamp.GetTime() + Enqueued.Last().Duration)
1113         Вызывает OutStreamBufferInfo.TimeEnqueued.Emplace(MoveTemp(tr))
1119       Объявляет — FScopeLock lock(&DiagnosticsCriticalSection);
1121       Объявляет — IDecoderOutputBufferListener::FDecodeReadyStats* Ready = InStreamType == EStreamType::Video ? &VideoBufferStats.DecoderOutputBuffer : &AudioBufferStats.DecoderOutputBuffer;
1122       Если (Ready && Ready->InDecoderTimeRangePTS.IsValid())
1124         Вызывает OutStreamBufferInfo.TimeEnqueued.Emplace(Ready->InDecoderTimeRangePTS)
1130       Объявляет — FScopeLock lock(&DataBuffersCriticalSection);
1131       Если (ActiveDataOutputBuffers.IsValid())
1133         Вызывает AddBufferInfo(OutStreamBufferInfo.TimeAvailable, ActiveDataOutputBuffers->GetBuffer(InStreamType))
1135       Цикл — for(int32 i=0,iMax=NextDataBuffers.Num(); i<iMax; ++i)
1137         Вызывает AddBufferInfo(OutStreamBufferInfo.TimeAvailable, NextDataBuffers[i]->GetBuffer(InStreamType))
1140       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-443231"></a>

## Electra::FAdaptiveStreamingPlayer::QueryStreamBufferInfo::__anoned8bf1900202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1082 · function

```
void Electra::FAdaptiveStreamingPlayer::QueryStreamBufferInfo::__anoned8bf1900202(TArray<FTimeRange>& OutRanges, const TSharedPtrTS<FMultiTrackAccessUnitBuffer>& InBuffer)
```

Лямбда AST · строки 1082–1095

```
1081 Захват лямбды — []
1083 Если (InBuffer.IsValid())
1085   Объявляет — FAccessUnitBufferInfo bi;
1086   Вызывает InBuffer->GetStats(bi)
1087   Если (bi.SmallestPTS.IsValid())
1089     Объявляет — FTimeRange tr;
1090     Записывает в tr.Start значение bi.SmallestPTS
1091     Записывает в tr.End значение bi.LargestPTSPlusDur
1092     Вызывает OutRanges.Emplace(MoveTemp(tr))
```

<a id="sym-443232"></a>

## Electra::FAdaptiveStreamingPlayer::SuspendOrResumeDecoders

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1147 · function

```
void Electra::FAdaptiveStreamingPlayer::SuspendOrResumeDecoders(bool bSuspend,const FParamDict & InOptions)
```

AST · строки 1147–1151

```
1149 Вызывает VideoDecoder.SuspendOrResume(bSuspend, InOptions)
1150 Вызывает AudioDecoder.SuspendOrResume(bSuspend, InOptions)
```

<a id="sym-443233"></a>

## Electra::FAdaptiveStreamingPlayer::StartRendering

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1159 · function

```
void Electra::FAdaptiveStreamingPlayer::StartRendering()
```

AST · строки 1159–1171

```
1161 Вызывает RenderClock->Start()
1163 Если (VideoOutput.OutputHandler)
1165   Вызывает VideoOutput.OutputHandler->StartOutput()
1167 Если (AudioOutput.OutputHandler)
1169   Вызывает AudioOutput.OutputHandler->StartOutput()
```

<a id="sym-443234"></a>

## Electra::FAdaptiveStreamingPlayer::StopRendering

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1177 · function

```
void Electra::FAdaptiveStreamingPlayer::StopRendering()
```

AST · строки 1177–1189

```
1179 Вызывает RenderClock->Stop()
1181 Если (VideoOutput.OutputHandler)
1183   Вызывает VideoOutput.OutputHandler->StopOutput()
1185 Если (AudioOutput.OutputHandler)
1187   Вызывает AudioOutput.OutputHandler->StopOutput()
```

<a id="sym-443235"></a>

## Electra::FAdaptiveStreamingPlayer::CreateRenderers

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1197 · function

```
int32 Electra::FAdaptiveStreamingPlayer::CreateRenderers()
```

AST · строки 1197–1215

```
1199 Объявляет — double CurrentRate = PlaybackState.GetCurrentPlayRate();
1200 Объявляет — double IntendedRate = PlaybackState.GetDesiredPlayRate();
1201 Объявляет — const bool bCurrentlyPaused = PlaybackState.GetIsPaused();
1204 Если (VideoOutput.OutputHandler)
1206   Вызывает VideoOutput.OutputHandler->SetClock(RenderClock)
1208 Если (AudioOutput.OutputHandler)
1210   Вызывает AudioOutput.OutputHandler->SetClock(RenderClock)
1211   Вызывает AudioOutput.OutputHandler->SetPlaybackRate(CurrentRate, IntendedRate, bCurrentlyPaused)
1214 Возвращает 0
```

<a id="sym-443236"></a>

## Electra::FAdaptiveStreamingPlayer::DestroyRenderers

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1222 · function

```
void Electra::FAdaptiveStreamingPlayer::DestroyRenderers()
```

AST · строки 1222–1229

```
1225 Вызывает check(!VideoDecoder.Decoder)
1226 Вызывает check(!AudioDecoder.Decoder)
1227 Вызывает AudioOutput.Close()
1228 Вызывает VideoOutput.Close()
```

<a id="sym-443237"></a>

## Electra::FAdaptiveStreamingPlayer::PostLog

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1235 · function

```
void Electra::FAdaptiveStreamingPlayer::PostLog(Facility::EFacility FromFacility,IInfoLog::ELevel InLogLevel,const FString & Message)
```

AST · строки 1235–1240

```
1237 Объявляет — int64 millisNow = SynchronizedUTCTime->GetTime().GetAsMilliseconds();
1238 Объявляет — FString msg = FString::Printf(TEXT("%s: %s"), Facility::GetName(FromFacility), *Message);
1239 Вызывает DispatchEvent(FMetricEvent::ReportLogMessage(InLogLevel, msg, millisNow))
```

<a id="sym-443238"></a>

## Electra::FAdaptiveStreamingPlayer::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1242 · function

```
void Electra::FAdaptiveStreamingPlayer::PostError(const FErrorDetail & InError)
```

AST · строки 1242–1246

```
1244 Объявляет — TSharedPtrTS<FErrorDetail> Error(new FErrorDetail(InError));
1245 Вызывает ErrorQueue.Push(Error)
```

<a id="sym-443239"></a>

## Electra::FAdaptiveStreamingPlayer::SendMessageToPlayer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1248 · function

```
void Electra::FAdaptiveStreamingPlayer::SendMessageToPlayer(TSharedPtrTS<IPlayerMessage> PlayerMessage)
```

Передаёт управление WorkerThread.SendPlayerSessionMessage с аргументами PlayerMessage. Сам вызов записан как отдельная инструкция.

AST · строки 1248–1251

```
1250 Вызывает WorkerThread.SendPlayerSessionMessage(PlayerMessage)
```

<a id="sym-443240"></a>

## Electra::FAdaptiveStreamingPlayer::GetExternalGuid

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1257 · function

```
void Electra::FAdaptiveStreamingPlayer::GetExternalGuid(FGuid & OutExternalGuid)
```

Выполняет присваивание OutExternalGuid из ExternalPlayerGUID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1257–1260

```
1259 Записывает в OutExternalGuid значение ExternalPlayerGUID
```

<a id="sym-443241"></a>

## Electra::FAdaptiveStreamingPlayer::GetSynchronizedUTCTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1262 · function

```
ISynchronizedUTCTime * Electra::FAdaptiveStreamingPlayer::GetSynchronizedUTCTime()
```

AST · строки 1262–1265

```
1264 Возвращает SynchronizedUTCTime
```

<a id="sym-443242"></a>

## Electra::FAdaptiveStreamingPlayer::GetStaticResourceProvider

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1267 · function

```
TSharedPtr<IAdaptiveStreamingPlayerResourceProvider,ESPMode::ThreadSafe> Electra::FAdaptiveStreamingPlayer::GetStaticResourceProvider()
```

Возвращает результат StaticResourceProvider.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1267–1270

```
1269 Возвращает StaticResourceProvider.Pin()
```

<a id="sym-443243"></a>

## Electra::FAdaptiveStreamingPlayer::GetHTTPManager

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1272 · function

```
TSharedPtrTS<IElectraHttpManager> Electra::FAdaptiveStreamingPlayer::GetHTTPManager()
```

AST · строки 1272–1275

```
1274 Возвращает HttpManager
```

<a id="sym-443244"></a>

## Electra::FAdaptiveStreamingPlayer::GetStreamSelector

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1277 · function

```
TSharedPtrTS<IAdaptiveStreamSelector> Electra::FAdaptiveStreamingPlayer::GetStreamSelector()
```

AST · строки 1277–1280

```
1279 Возвращает StreamSelector
```

<a id="sym-443245"></a>

## Electra::FAdaptiveStreamingPlayer::GetPlayerARBControl

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1282 · function

```
IPlayerABRLiveControl * Electra::FAdaptiveStreamingPlayer::GetPlayerARBControl()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1282–1285

```
1284 Возвращает this
```

<a id="sym-443246"></a>

## Electra::FAdaptiveStreamingPlayer::GetManifestReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1287 · function

```
TSharedPtrTS<IPlaylistReader> Electra::FAdaptiveStreamingPlayer::GetManifestReader()
```

AST · строки 1287–1290

```
1289 Возвращает ManifestReader
```

<a id="sym-443247"></a>

## Electra::FAdaptiveStreamingPlayer::GetContentSteeringHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1292 · function

```
TSharedPtrTS<FContentSteeringHandler> Electra::FAdaptiveStreamingPlayer::GetContentSteeringHandler()
```

AST · строки 1292–1295

```
1294 Возвращает ContentSteeringHandler
```

<a id="sym-443248"></a>

## Electra::FAdaptiveStreamingPlayer::GetCMCDHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1297 · function

```
TSharedPtrTS<FCMCDHandler> Electra::FAdaptiveStreamingPlayer::GetCMCDHandler()
```

AST · строки 1297–1300

```
1299 Возвращает CMCDHandler
```

<a id="sym-443249"></a>

## Electra::FAdaptiveStreamingPlayer::GetEntityCache

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1302 · function

```
TSharedPtrTS<IPlayerEntityCache> Electra::FAdaptiveStreamingPlayer::GetEntityCache()
```

AST · строки 1302–1305

```
1304 Возвращает EntityCache
```

<a id="sym-443250"></a>

## Electra::FAdaptiveStreamingPlayer::GetHTTPResponseCache

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1307 · function

```
TSharedPtrTS<IHTTPResponseCache> Electra::FAdaptiveStreamingPlayer::GetHTTPResponseCache()
```

AST · строки 1307–1310

```
1309 Возвращает HttpResponseCache
```

<a id="sym-443251"></a>

## Electra::FAdaptiveStreamingPlayer::GetAEMSEventHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1312 · function

```
IAdaptiveStreamingPlayerAEMSHandler * Electra::FAdaptiveStreamingPlayer::GetAEMSEventHandler()
```

AST · строки 1312–1315

```
1314 Возвращает AEMSEventHandler
```

<a id="sym-443252"></a>

## Electra::FAdaptiveStreamingPlayer::GetMediaInfoDictionary

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1316 · function

```
FParamDictTS & Electra::FAdaptiveStreamingPlayer::GetMediaInfoDictionary()
```

Границы Ctags · строки 1316–1319

```
1318 Возвращает MediaInfoDictionary
```

<a id="sym-443253"></a>

## Electra::FAdaptiveStreamingPlayer::GetMutableOptions

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1320 · function

```
FParamDictTS & Electra::FAdaptiveStreamingPlayer::GetMutableOptions()
```

Границы Ctags · строки 1320–1323

```
1322 Возвращает PlayerOptions
```

<a id="sym-443254"></a>

## Electra::FAdaptiveStreamingPlayer::HaveOptionValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1324 · function

```
bool Electra::FAdaptiveStreamingPlayer::HaveOptionValue(const FName & InOption)
```

Возвращает результат PlayerOptions.HaveKey с аргументами InOption. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1324–1327

```
1326 Возвращает PlayerOptions.HaveKey(InOption)
```

<a id="sym-443255"></a>

## Electra::FAdaptiveStreamingPlayer::GetOptionValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1328 · function

```
const FVariantValue Electra::FAdaptiveStreamingPlayer::GetOptionValue(const FName & InOption)
```

Возвращает результат PlayerOptions.GetValue с аргументами InOption. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1328–1331

```
1330 Возвращает PlayerOptions.GetValue(InOption)
```

<a id="sym-443256"></a>

## Electra::FAdaptiveStreamingPlayer::GetDRMManager

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1333 · function

```
TSharedPtrTS<FDRMManager> Electra::FAdaptiveStreamingPlayer::GetDRMManager()
```

AST · строки 1333–1336

```
1335 Возвращает DrmManager
```

<a id="sym-443257"></a>

## Electra::FAdaptiveStreamingPlayer::SetPlaybackEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1338 · function

```
void Electra::FAdaptiveStreamingPlayer::SetPlaybackEnd(const FTimeValue & InEndAtTime,IPlayerSessionServices::EPlayEndReason InEndingReason,TSharedPtrTS<IPlayerSessionServices::IPlayEndReason> InCustomManifestObject)
```

Передаёт управление WorkerThread.SendPlaybackEndMessage с аргументами InEndAtTime, InEndingReason, InCustomManifestObject. Сам вызов записан как отдельная инструкция.

AST · строки 1338–1341

```
1340 Вызывает WorkerThread.SendPlaybackEndMessage(InEndAtTime, InEndingReason, InCustomManifestObject)
```

<a id="sym-443258"></a>

## Electra::FAdaptiveStreamingPlayer::OnFragmentOpen

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1351 · function

```
void Electra::FAdaptiveStreamingPlayer::OnFragmentOpen(TSharedPtrTS<IStreamSegment> pRequest)
```

Передаёт управление WorkerThread.Enqueue с аргументами FWorkerThreadMessages::FMessage::EType::FragmentOpen, pRequest. Сам вызов записан как отдельная инструкция.

AST · строки 1351–1354

```
1353 Вызывает WorkerThread.Enqueue(FWorkerThreadMessages::FMessage::EType::FragmentOpen, pRequest)
```

<a id="sym-443259"></a>

## Electra::FAdaptiveStreamingPlayer::OnFragmentAccessUnitReceived

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1368 · function

```
bool Electra::FAdaptiveStreamingPlayer::OnFragmentAccessUnitReceived(FAccessUnit * InAccessUnit)
```

AST · строки 1368–1392

```
1371 Если (bIsClosing)
1373   Возвращает true
1375 Объявляет — TSharedPtrTS<FMultiTrackAccessUnitBuffer> Buffer = GetCurrentReceiveStreamBuffer(InAccessUnit->ESType);
1376 Если (!Buffer.IsValid())
1378   Возвращает true
1383 Объявляет — FAccessUnitBufferInfo bufferInfo;
1384 Вызывает GetStreamBufferUtilization(bufferInfo, InAccessUnit)
1385 Объявляет — const FAccessUnitBuffer::FConfiguration* BufferConfig = InAccessUnit->ESType == EStreamType::Video ? &PlayerConfig.StreamBufferConfigVideo : InAccessUnit->ESType == EStreamType::Audio ? &PlayerConfig.StreamBufferConfigAudio : InAccessUnit->ESType == EStreamType::Subtitle ? &PlayerConfig.StreamBufferConfigText : nullptr;
1388 Объявляет — FAccessUnitBuffer::FExternalBufferInfo TotalUtilization;
1389 Записывает в TotalUtilization.Duration значение bufferInfo.PlayableDuration
1391 Возвращает Buffer->Push(InAccessUnit, BufferConfig, &TotalUtilization)
```

<a id="sym-443260"></a>

## Electra::FAdaptiveStreamingPlayer::OnFragmentReachedEOS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1402 · function

```
void Electra::FAdaptiveStreamingPlayer::OnFragmentReachedEOS(EStreamType InStreamType,TSharedPtr<const FBufferSourceInfo,ESPMode::ThreadSafe> InStreamSourceInfo)
```

AST · строки 1402–1412

```
1404 Если (!bIsClosing)
1406   Объявляет — TSharedPtrTS<FMultiTrackAccessUnitBuffer> Buffer = GetCurrentReceiveStreamBuffer(InStreamType);
1407   Если (Buffer.IsValid())
1409     Вызывает Buffer->PushEndOfDataFor(InStreamSourceInfo)
```

<a id="sym-443261"></a>

## Electra::FAdaptiveStreamingPlayer::OnFragmentClose

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1423 · function

```
void Electra::FAdaptiveStreamingPlayer::OnFragmentClose(TSharedPtrTS<IStreamSegment> InRequest)
```

Передаёт управление WorkerThread.Enqueue с аргументами FWorkerThreadMessages::FMessage::EType::FragmentClose, InRequest. Сам вызов записан как отдельная инструкция.

AST · строки 1423–1426

```
1425 Вызывает WorkerThread.Enqueue(FWorkerThreadMessages::FMessage::EType::FragmentClose, InRequest)
```

<a id="sym-443262"></a>

## Electra::FAdaptiveStreamingPlayer::InternalHandleOnce

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1431 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalHandleOnce()
```

AST · строки 1431–1521

```
1433 Если (!bIsClosing)
1436   Если (!PlaybackState.GetHasEnded())
1438     Если (RenderClock->IsRunning())
1440       Объявляет — IMediaRenderClock::ERendererType ClockSource = IMediaRenderClock::ERendererType::Audio;
1441       Если (DataAvailabilityStateAud.Availability == Metrics::FDataAvailabilityChange::EAvailability::DataNotAvailable)
1443         Записывает в ClockSource значение IMediaRenderClock::ERendererType::Video
1445       Объявляет — FTimeValue playPos = RenderClock->GetInterpolatedRenderTime(ClockSource);
1446       Вызывает PlaybackState.SetPlayPosition(ClampTimeToCurrentRange(playPos, false, true))
1449   Иначе
1455     Вызывает PlaybackState.SetPlayPosition(ClampTimeToCurrentRange(FTimeValue::GetPositiveInfinity(), false, true))
1459   Вызывает HandlePlayStateChanges()
1461   Вызывает UpdateDiagnostics()
1463   Вызывает UpdateFrameStats(false)
1465   Вызывает HandleSeeking()
1467   Вызывает CheckForStreamEnd()
1469   Вызывает CheckForErrors()
1471   Вызывает HandlePendingMediaSegmentRequests()
1473   Вызывает HandleMetadataChanges()
1475   Вызывает HandleAEMSEvents()
1477   Вызывает HandleSubtitleDecoder()
1479   Вызывает HandleNewBufferedData()
1481   Вызывает HandleNewOutputData()
1483   Вызывает HandleDeselectedBuffers()
1485   Вызывает HandleDecoderChanges()
1487   Если (EntityCache.IsValid())
1489     Вызывает EntityCache->HandleEntityExpiration()
1492   Если (HttpResponseCache.IsValid())
1494     Вызывает HttpResponseCache->HandleEntityExpiration()
1497   Если (DrmManager.IsValid())
1499     Вызывает DrmManager->Tick()
1502   Если (StreamSelector.IsValid())
1504     Объявляет — IAdaptiveStreamSelector::EHandlingAction ABRAction = StreamSelector->PeriodicHandle();
1505     Если (ABRAction == IAdaptiveStreamSelector::EHandlingAction::SeekToLive)
1507       Вызывает InternalStartoverAtLiveEdge()
1511   Если (ContentSteeringHandler.IsValid())
1513     Вызывает ContentSteeringHandler->PeriodicHandle()
1516   Если (CMCDHandler.IsValid())
1518     Вызывает CMCDHandler->PeriodicHandle()
```

<a id="sym-443263"></a>

## Electra::FAdaptiveStreamingPlayer::InternalHandleThreadMessages

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1523 · function

```
bool Electra::FAdaptiveStreamingPlayer::InternalHandleThreadMessages()
```

AST · строки 1523–1784

```
1525 Объявляет — bool bGotMessage = false;
1526 Объявляет — FWorkerThreadMessages::FMessage msg;
1527 Цикл с условием — while(WorkerThread.WorkMessages.Dequeue(msg))
1530   Если (bIsClosing)
1532     Если (msg.Data.IsType<FWorkerThreadMessages::FMessage::FEvent>())
1534       Объявляет — FWorkerThreadMessages::FMessage::FEvent& ev = msg.Data.Get<FWorkerThreadMessages::FMessage::FEvent>();
1535       Если (ev.Event)
1537         Вызывает ev.Event->Signal()
1540     Переходит к следующей итерации — continue;
1543   Записывает в bGotMessage значение true
1545   Выбор ветви — switch(msg.Type)
1547     Ветка FWorkerThreadMessages::FMessage::EType::Initialize
1549       Вызывает FAdaptiveStreamingPlayer::InternalInitialize()
1550       Выходит из ближайшего цикла или switch — break;
1552     Ветка FWorkerThreadMessages::FMessage::EType::ChangeOptions
1554       Объявляет — FWorkerThreadMessages::FMessage::FOptionChange& ev = msg.Data.Get<FWorkerThreadMessages::FMessage::FOptionChange>();
1555       Объявляет — TArray<FName> Keys;
1556       Вызывает ev.OptionsToClear.GetKeys(Keys)
1557       Перебор — for(auto &Key : Keys)
1559         Вызывает PlayerOptions.Remove(Key)
1561       Вызывает ev.OptionsToSetOrChange.GetKeys(Keys)
1562       Перебор — for(auto &Key : Keys)
1564         Объявляет — FVariantValue Value = ev.OptionsToSetOrChange.GetValue(Key);
1565         Вызывает PlayerOptions.Set(Key, Value)
1567       Выходит из ближайшего цикла или switch — break;
1569     Ветка FWorkerThreadMessages::FMessage::EType::LoadManifest
1571       Объявляет — FWorkerThreadMessages::FMessage::FLoadManifest& ev = msg.Data.Get<FWorkerThreadMessages::FMessage::FLoadManifest>();
1572       Вызывает InternalLoadManifest(ev.URL, ev.MimeType)
1573       Выходит из ближайшего цикла или switch — break;
1575     Ветка FWorkerThreadMessages::FMessage::EType::Pause
1577       Записывает в bShouldBePaused значение true
1578       Записывает в bShouldBePlaying значение false
1579       Выходит из ближайшего цикла или switch — break;
1581     Ветка FWorkerThreadMessages::FMessage::EType::Resume
1583       Записывает в bShouldBePaused значение false
1584       Записывает в bShouldBePlaying значение true
1585       Выходит из ближайшего цикла или switch — break;
1587     Ветка FWorkerThreadMessages::FMessage::EType::Close
1589       Если (!bIsClosing)
1591         Записывает в bIsClosing значение true
1592         Вызывает InternalStop(false)
1593         Вызывает InternalClose()
1594         Вызывает DispatchEvent(FMetricEvent::ReportPlaybackStopped())
1596       Объявляет — FWorkerThreadMessages::FMessage::FEvent& ev = msg.Data.Get<FWorkerThreadMessages::FMessage::FEvent>();
1597       Если (ev.Event)
1599         Вызывает ev.Event->Signal()
1601       Выходит из ближайшего цикла или switch — break;
1604     Ветка FWorkerThreadMessages::FMessage::EType::ChangeBitrate
1606       Объявляет — FWorkerThreadMessages::FMessage::FBitrate& ev = msg.Data.Get<FWorkerThreadMessages::FMessage::FBitrate>();
1607       Записывает в BitrateCeiling значение ev.Value
1608       Вызывает StreamSelector->SetBandwidthCeiling(BitrateCeiling)
1609       Выходит из ближайшего цикла или switch — break;
1612     Ветка FWorkerThreadMessages::FMessage::EType::LimitResolution
1614       Объявляет — FWorkerThreadMessages::FMessage::FResolution& ev = msg.Data.Get<FWorkerThreadMessages::FMessage::FResolution>();
1615       Записывает в VideoResolutionLimitWidth значение ev.Width
1616       Записывает в VideoResolutionLimitHeight значение ev.Height
1617       Вызывает UpdateStreamResolutionLimit()
1618       Выходит из ближайшего цикла или switch — break;
1621     Ветка FWorkerThreadMessages::FMessage::EType::SelectTrackByAttributes
1623       Если (!bIsClosing)
1625         Объявляет — FWorkerThreadMessages::FMessage::FMetadataTrackSelection& ev = msg.Data.Get<FWorkerThreadMessages::FMessage::FMetadataTrackSelection>();
1626         Выбор ветви — switch(ev.StreamType)
1628           Ветка EStreamType::Video
1630             Записывает в PendingTrackSelectionVid значение MakeSharedTS<FStreamSelectionAttributes>(ev.TrackAttributes)
1631             Записывает в bIsVideoDeselected значение false
1632             Выходит из ближайшего цикла или switch — break;
1634           Ветка EStreamType::Audio
1636             Записывает в PendingTrackSelectionAud значение MakeSharedTS<FStreamSelectionAttributes>(ev.TrackAttributes)
1637             Записывает в bIsAudioDeselected значение false
1638             Выходит из ближайшего цикла или switch — break;
1640           Ветка EStreamType::Subtitle
1642             Записывает в PendingTrackSelectionTxt значение MakeSharedTS<FStreamSelectionAttributes>(ev.TrackAttributes)
1643             Записывает в bIsTextDeselected значение false
1644             Выходит из ближайшего цикла или switch — break;
1646           Ветка default
1648             Выходит из ближайшего цикла или switch — break;
1652       Выходит из ближайшего цикла или switch — break;
1655     Ветка FWorkerThreadMessages::FMessage::EType::SelectTrackByMetadata
1658       Выходит из ближайшего цикла или switch — break;
1661     Ветка FWorkerThreadMessages::FMessage::EType::DeselectTrack
1663       Объявляет — FWorkerThreadMessages::FMessage::FMetadataTrackSelection& ev = msg.Data.Get<FWorkerThreadMessages::FMessage::FMetadataTrackSelection>();
1664       Вызывает InternalDeselectStream(ev.StreamType)
1665       Выходит из ближайшего цикла или switch — break;
1668     Ветка FWorkerThreadMessages::FMessage::EType::FragmentOpen
1670       Объявляет — FWorkerThreadMessages::FMessage::FStreamReader& ev = msg.Data.Get<FWorkerThreadMessages::FMessage::FStreamReader>();
1671       Объявляет — TSharedPtrTS<IStreamSegment> pRequest = ev.Request;
1672       Объявляет — EStreamType reqType = ev.Request->GetType();
1674       Если (pRequest.IsValid() && pRequest->GetPlaybackSequenceID() == CurrentPlaybackSequenceID[StreamTypeToArrayIndex(reqType)])
1676         Вызывает PlaybackState.SetCurrentDownloadRequestTimeRange(reqType, pRequest->GetTimeRange())
1678         Вызывает DispatchBufferUtilizationEvent(ev.Request->GetType())
1681         Если (ev.Request->GetType() == EStreamType::Video)
1683           Объявляет — int32 SegmentBitrate = pRequest->GetBitrate();
1684           Объявляет — int32 SegmentQualityLevel = pRequest->GetQualityIndex();
1685           Если (SegmentBitrate != CurrentVideoStreamBitrate.Bitrate)
1687             Объявляет — bool bDrastic = CurrentVideoStreamBitrate.Bitrate && SegmentQualityLevel < CurrentVideoStreamBitrate.QualityLevel-1;
1688             Вызывает DispatchEvent(FMetricEvent::ReportVideoQualityChange(SegmentBitrate, CurrentVideoStreamBitrate.Bitrate, bDrastic))
1689             Записывает в CurrentVideoStreamBitrate.Bitrate значение SegmentBitrate
1690             Записывает в CurrentVideoStreamBitrate.QualityLevel значение SegmentQualityLevel
1691             Вызывает GetMediaInfoDictionary().Set(MediaInfoVideoBitrateBuffering.Resolve(), FVariantValue((int64)SegmentBitrate))
1695         Иначе
1695           Если (ev.Request->GetType() == EStreamType::Audio)
1697             Объявляет — int32 SegmentBitrate = pRequest->GetBitrate();
1698             Объявляет — int32 SegmentQualityLevel = pRequest->GetQualityIndex();
1699             Если (SegmentBitrate != CurrentAudioStreamBitrate.Bitrate)
1701               Объявляет — bool bDrastic = CurrentAudioStreamBitrate.Bitrate && SegmentQualityLevel < CurrentAudioStreamBitrate.QualityLevel-1;
1702               Вызывает DispatchEvent(FMetricEvent::ReportAudioQualityChange(SegmentBitrate, CurrentAudioStreamBitrate.Bitrate, bDrastic))
1703               Записывает в CurrentAudioStreamBitrate.Bitrate значение SegmentBitrate
1704               Записывает в CurrentAudioStreamBitrate.QualityLevel значение SegmentQualityLevel
1705               Вызывает GetMediaInfoDictionary().Set(MediaInfoAudioBitrateBuffering.Resolve(), FVariantValue((int64)SegmentBitrate))
1709       Выходит из ближайшего цикла или switch — break;
1712     Ветка FWorkerThreadMessages::FMessage::EType::FragmentClose
1714       Объявляет — FWorkerThreadMessages::FMessage::FStreamReader& ev = msg.Data.Get<FWorkerThreadMessages::FMessage::FStreamReader>();
1715       Объявляет — TSharedPtrTS<IStreamSegment> pRequest = ev.Request;
1716       Объявляет — EStreamType reqType = ev.Request->GetType();
1718       Если (pRequest.IsValid() && pRequest->GetPlaybackSequenceID() == CurrentPlaybackSequenceID[StreamTypeToArrayIndex(reqType)])
1720         Вызывает PlaybackState.ClearCurrentDownloadRequestTimeRange(reqType)
1722         Объявляет — Metrics::FSegmentDownloadStats stats;
1723         Вызывает pRequest->GetDownloadStats(stats)
1726         Объявляет — FContentSteeringHandler::FStreamParams streamParams;
1727         Записывает в streamParams.bActiveVideo значение IsExpectedToStreamNow(EStreamType::Video)
1728         Записывает в streamParams.bActiveAudio значение IsExpectedToStreamNow(EStreamType::Audio)
1729         Записывает в streamParams.bActiveSubtitles значение IsExpectedToStreamNow(EStreamType::Subtitle)
1730         Вызывает GetContentSteeringHandler()->FinishedDownloadRequestOn(stats, streamParams)
1733         Вызывает DispatchEvent(FMetricEvent::ReportSegmentDownload(stats))
1736         Вызывает DispatchBufferUtilizationEvent(reqType)
1739         Если (reqType == EStreamType::Video)
1741           Вызывает DispatchEvent(FMetricEvent::ReportBandwidth(StreamSelector->GetAverageBandwidth(), StreamSelector->GetAverageThroughput(), StreamSelector->GetAverageLatency()))
1745         Объявляет — FPendingSegmentRequest NextReq;
1746         Записывает в NextReq.Request значение pRequest
1747         Вызывает NextPendingSegmentRequests->Enqueue(MoveTemp(NextReq))
1749       Выходит из ближайшего цикла или switch — break;
1752     Ветка FWorkerThreadMessages::FMessage::EType::BufferUnderrun
1754       Вызывает InternalRebuffer()
1755       Выходит из ближайшего цикла или switch — break;
1758     Ветка FWorkerThreadMessages::FMessage::EType::PlayerSession
1760       Объявляет — FWorkerThreadMessages::FMessage::FSession& ev = msg.Data.Get<FWorkerThreadMessages::FMessage::FSession>();
1761       Вызывает HandleSessionMessage(ev.PlayerMessage)
1762       Выходит из ближайшего цикла или switch — break;
1765     Ветка FWorkerThreadMessages::FMessage::EType::EndPlaybackAt
1767       Объявляет — FWorkerThreadMessages::FMessage::FEndPlaybackAt& ev = msg.Data.Get<FWorkerThreadMessages::FMessage::FEndPlaybackAt>();
1769       Вызывает PlaybackState.SetShouldPlayOnLiveEdge(false)
1770       Вызывает PlaybackState.SetPlaybackEndAtTime(ev.EndAtTime)
1771       Выходит из ближайшего цикла или switch — break;
1774     Ветка default
1776       Вызывает checkNoEntry()
1777       Выходит из ближайшего цикла или switch — break;
1781   Вызывает InternalHandleOnce()
1783 Возвращает bGotMessage
```

<a id="sym-443264"></a>

## Electra::FAdaptiveStreamingPlayer::HandleOnce

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1790 · function

```
void Electra::FAdaptiveStreamingPlayer::HandleOnce()
```

AST · строки 1790–1804

```
1792 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_AdaptiveWorker)
1793 Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, AdaptiveStreamingPlayer_Worker)
1795 Если (!InternalHandleThreadMessages())
1797   Вызывает InternalHandleOnce()
1803 Вызывает InternalHandleManifestReader()
```

<a id="sym-443265"></a>

## Electra::FAdaptiveStreamingPlayer::HandlePlayStateChanges

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1808 · function

```
void Electra::FAdaptiveStreamingPlayer::HandlePlayStateChanges()
```

AST · строки 1808–1860

```
1810 Если (CurrentState == EPlayerState::eState_Error)
1812   Завершает вызов без значения
1816 Если (bShouldBePaused)
1819   Если (CurrentState == EPlayerState::eState_Playing)
1821     Вызывает PlaybackState.SetShouldPlayOnLiveEdge(false)
1822     Вызывает InternalPause()
1827 Если (bShouldBePlaying)
1830   Если (CurrentState == EPlayerState::eState_Paused)
1832     Вызывает InternalResume()
1837 Вызывает InternalHandlePendingLoopRequest()
1840 Если (PlaybackState.GetPlayRangeHasChanged() || PlaybackState.GetLoopStateHasChanged())
1843   Если (CurrentState == EPlayerState::eState_Playing)
1845     Вызывает InternalStartoverAtCurrentPosition()
1850 Вызывает PlaybackState.SetCurrentLiveLatency(CalculateCurrentLiveLatency(false))
1853 Объявляет — const double CurrentRate = PlaybackState.GetCurrentPlayRate();
1854 Объявляет — const double IntendedRate = PlaybackState.GetDesiredPlayRate();
1855 Объявляет — const bool bCurrentlyPaused = PlaybackState.GetIsPaused();
1856 Если (AudioOutput.OutputHandler)
1858   Вызывает AudioOutput.OutputHandler->SetPlaybackRate(CurrentRate, IntendedRate, bCurrentlyPaused)
```

<a id="sym-443266"></a>

## Electra::FAdaptiveStreamingPlayer::HandleSeeking

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1863 · function

```
void Electra::FAdaptiveStreamingPlayer::HandleSeeking()
```

AST · строки 1863–1929

```
1866 Если (CurrentState == EPlayerState::eState_Idle || CurrentState == EPlayerState::eState_ParsingManifest || CurrentState == EPlayerState::eState_PreparingStreams || CurrentState == EPlayerState::eState_Error || !Manifest.IsValid())
1870   Завершает вызов без значения
1873 Объявляет — FScopeLock lock(&SeekVars.Lock);
1875 Если (SeekVars.PendingRequest.IsSet())
1878   Вызывает PlaybackState.SetShouldPlayOnLiveEdge(false)
1881   Если (SeekVars.PendingRequest.GetValue().NewSequenceIndex.IsSet())
1883     Записывает в CurrentPlaybackSequenceState.PrimaryIndex значение SeekVars.PendingRequest.GetValue().NewSequenceIndex.GetValue()
1886   Записывает в CurrentPlaybackSequenceState.SecondaryIndex значение 0
1888   Объявляет — FInternalLoopState LoopStateNow;
1889   Вызывает PlaybackState.GetLoopState(LoopStateNow)
1890   Записывает в LoopStateNow.Count значение 0
1891   Вызывает PlaybackState.SetLoopState(LoopStateNow)
1892   Записывает в CurrentLoopState.Count значение 0
1895   Объявляет — FSeekParam SeekParam = SeekVars.PendingRequest.GetValue();
1896   Объявляет — FTimeRange SeekPlayrangeOnRequest = SeekVars.PlayrangeOnRequest;
1897   Вызывает SeekVars.PendingRequest.Reset()
1898   Вызывает SeekVars.ClearWorkVars()
1900   Если (SeekVars.bIsPlayStart)
1902     Записывает в CurrentState значение EPlayerState::eState_Buffering
1904   Иначе
1909     Вызывает SeekVars.Lock.Unlock()
1910     Вызывает InternalStop(PlayerConfig.bHoldLastFrameDuringSeek)
1911     Если (Manifest.IsValid())
1913       Вызывает Manifest->UpdateDynamicRefetchCounter()
1915     Записывает в CurrentState значение EPlayerState::eState_Seeking
1916     Вызывает SeekVars.Lock.Lock()
1920     Если (Manifest.IsValid())
1922       Вызывает Manifest->ClearDefaultEndTime()
1925   Записывает в SeekVars.ActiveRequest значение SeekParam
1926   Вызывает lock.Unlock()
1927   Вызывает InternalStartAt(SeekVars.ActiveRequest.GetValue(), &SeekPlayrangeOnRequest)
```

<a id="sym-443267"></a>

## Electra::FAdaptiveStreamingPlayer::HandleMetadataChanges

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 1937 · function

```
void Electra::FAdaptiveStreamingPlayer::HandleMetadataChanges()
```

AST · строки 1937–2048

```
1940 Если (Manifest.IsValid() && Manifest->ReloadsPlaylistPeriodically())
1942   Вызывает PlaybackState.SetSeekableRange(Manifest->GetSeekableTimeRange())
1943   Вызывает PlaybackState.SetTimelineRange(Manifest->GetTotalTimeRange())
1944   Вызывает PlaybackState.SetDuration(Manifest->GetDuration())
1947 Объявляет — FTimeValue CurrentTime = PlaybackState.GetPlayPosition();
1950 Если (UpcomingPeriods.Num() && CurrentTime.IsValid() && CurrentTime != MetadataHandlingState.LastHandlingTime)
1953   Цикл — for(int32 i=0; i<UpcomingPeriods.Num(); ++i)
1955     Если (UpcomingPeriods[i].TimeRange.Contains(CurrentTime))
1957       Если (!UpcomingPeriods[i].ID.Equals(MetadataHandlingState.LastSentPeriodID))
1959         Записывает в MetadataHandlingState.LastSentPeriodID значение UpcomingPeriods[i].ID
1961         Объявляет — TArray<FTrackMetadata> MetadataVideo;
1962         Объявляет — TArray<FTrackMetadata> MetadataAudio;
1963         Объявляет — TArray<FTrackMetadata> MetadataSubtitle;
1964         Вызывает UpcomingPeriods[i].Period->GetMetaData(MetadataVideo, EStreamType::Video)
1965         Вызывает UpcomingPeriods[i].Period->GetMetaData(MetadataAudio, EStreamType::Audio)
1966         Вызывает UpcomingPeriods[i].Period->GetMetaData(MetadataSubtitle, EStreamType::Subtitle)
1968         Объявляет — bool bMetadataChanged = PlaybackState.SetTrackMetadata(MetadataVideo, MetadataAudio, MetadataSubtitle);
1969         Вызывает PlaybackState.SetHaveMetadata(true)
1970         Если (bMetadataChanged)
1972           Вызывает DispatchEvent(FMetricEvent::ReportTracksChanged())
1976         Вызывает UpdateDataAvailabilityState(DataAvailabilityStateVid, MetadataVideo.Num() ? Metrics::FDataAvailabilityChange::EAvailability::DataAvailable : Metrics::FDataAvailabilityChange::EAvailability::DataNotAvailable)
1977         Вызывает UpdateDataAvailabilityState(DataAvailabilityStateAud, MetadataAudio.Num() ? Metrics::FDataAvailabilityChange::EAvailability::DataAvailable : Metrics::FDataAvailabilityChange::EAvailability::DataNotAvailable)
1978         Вызывает UpdateDataAvailabilityState(DataAvailabilityStateTxt, MetadataSubtitle.Num() ? Metrics::FDataAvailabilityChange::EAvailability::DataAvailable : Metrics::FDataAvailabilityChange::EAvailability::DataNotAvailable)
1981         Вызывает AEMSEventHandler->PlaybackPeriodTransition(UpcomingPeriods[i].ID, UpcomingPeriods[i].TimeRange)
1983       Выходит из ближайшего цикла или switch — break;
1990   Цикл — for(int32 i=0; i<UpcomingPeriods.Num(); ++i)
1992     Если ((UpcomingPeriods[i].TimeRange.End.IsValid() && CurrentTime >= UpcomingPeriods[i].TimeRange.End && UpcomingPeriods[i].LoopCount <= CurrentTime.GetSequenceIndex()) || (UpcomingPeriods[i].TimeRange.Start.IsValid() && CurrentTime < UpcomingPeriods[i].TimeRange.Start && UpcomingPeriods[i].LoopCount < CurrentTime.GetSequenceIndex()))
1995       Вызывает UpcomingPeriods.RemoveAt(i)
1996       Операция — --i
2000   Записывает в MetadataHandlingState.LastHandlingTime значение CurrentTime
2005 Если (CurrentTime.IsValid())
2007   Объявляет — FTimeValue PastTime = CurrentTime - FTimeValue().SetFromMilliseconds(1000);
2008   Объявляет — FScopeLock Lock(&ActivePeriodCriticalSection);
2009   Цикл — for(int32 i=0; i<ActivePeriods.Num(); ++i)
2011     Если (((ActivePeriods[i].TimeRange.End.IsValid() && PastTime > ActivePeriods[i].TimeRange.End) || (!ActivePeriods[i].TimeRange.End.IsValid() && (i+1) < ActivePeriods.Num() && PastTime >= ActivePeriods[i+1].TimeRange.Start)) && ActivePeriods[i].LoopCount <= CurrentTime.GetSequenceIndex())
2016       Если (ActivePeriods.Num() > 1)
2018         Вызывает ActivePeriods.RemoveAt(i)
2019         Операция — --i
2026 Объявляет — FMediaMetadataUpdate::EResult MetaResult = MediaMetadataUpdates.Handle(CurrentTime);
2027 Если (MetaResult != FMediaMetadataUpdate::EResult::NoChange)
2029   Если (MetaResult == FMediaMetadataUpdate::EResult::ChangedAndUpdate && Manifest.IsValid())
2031     Вызывает Manifest->UpdateRunningMetaData(MediaMetadataUpdates.GetActive())
2032     Если (ActivePeriods.Num())
2034       Объявляет — TArray<FTrackMetadata> MetadataVideo;
2035       Объявляет — TArray<FTrackMetadata> MetadataAudio;
2036       Объявляет — TArray<FTrackMetadata> MetadataSubtitle;
2039       Вызывает ActivePeriods[0].Period->GetMetaData(MetadataVideo, EStreamType::Video)
2040       Вызывает ActivePeriods[0].Period->GetMetaData(MetadataAudio, EStreamType::Audio)
2041       Вызывает ActivePeriods[0].Period->GetMetaData(MetadataSubtitle, EStreamType::Subtitle)
2042       Вызывает PlaybackState.SetTrackMetadata(MetadataVideo, MetadataAudio, MetadataSubtitle)
2043       Вызывает PlaybackState.SetHaveMetadata(true)
2046   Вызывает DispatchEvent(FMetricEvent::ReportMediaMetadataChanged(MediaMetadataUpdates.GetActive()))
```

<a id="sym-443268"></a>

## Electra::FAdaptiveStreamingPlayer::HandleAEMSEvents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 2057 · function

```
void Electra::FAdaptiveStreamingPlayer::HandleAEMSEvents()
```

AST · строки 2057–2064

```
2059 Если (CurrentState == EPlayerState::eState_Playing)
2061   Объявляет — FTimeValue Current = PlaybackState.GetPlayPosition();
2062   Вызывает AEMSEventHandler->ExecutePendingEvents(Current)
```

<a id="sym-443269"></a>

## Electra::FAdaptiveStreamingPlayer::HandleSessionMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 2073 · function

```
void Electra::FAdaptiveStreamingPlayer::HandleSessionMessage(TSharedPtrTS<IPlayerMessage> SessionMessage)
```

AST · строки 2073–2157

```
2076 Если (SessionMessage->GetType() == IPlaylistReader::PlaylistDownloadMessage::Type())
2078   Объявляет — IPlaylistReader::PlaylistDownloadMessage* pMsg = static_cast<IPlaylistReader::PlaylistDownloadMessage *>(SessionMessage.Get());
2079   Объявляет — Metrics::FPlaylistDownloadStats stats;
2080   Записывает в stats.bWasSuccessful значение !pMsg->GetConnectionInfo().StatusInfo.ErrorDetail.IsSet()
2081   Записывает в stats.bWasAborted значение pMsg->GetConnectionInfo().bWasAborted
2082   Записывает в stats.bDidTimeout значение pMsg->GetConnectionInfo().StatusInfo.ErrorCode == HTTP::EStatusErrorCode::ERRCODE_HTTP_CONNECTION_TIMEOUT
2083   Записывает в stats.ListType значение pMsg->GetListType()
2084   Записывает в stats.LoadType значение pMsg->GetLoadType()
2085   Записывает в stats.Url.URL значение pMsg->GetConnectionInfo().EffectiveURL
2086   Записывает в stats.FailureReason значение pMsg->GetConnectionInfo().StatusInfo.ErrorDetail.GetMessage()
2087   Записывает в stats.HTTPStatusCode значение pMsg->GetConnectionInfo().StatusInfo.HTTPStatus
2088   Записывает в stats.RetryNumber значение Utils::Max(pMsg->GetAttempts() - 1, 0)
2089   Вызывает DispatchEvent(FMetricEvent::ReportPlaylistDownload(stats))
2092 Иначе
2092   Если (SessionMessage->GetType() == IPlaylistReader::PlaylistLoadedMessage::Type())
2094     Если (ManifestReader.IsValid())
2096       Объявляет — IPlaylistReader::PlaylistLoadedMessage* pMsg = static_cast<IPlaylistReader::PlaylistLoadedMessage *>(SessionMessage.Get());
2097       Объявляет — const FErrorDetail& Result = pMsg->GetResult();
2099       Если (!Result.IsError())
2101         Если (!Result.WasAborted())
2103           Если (pMsg->GetListType() == Playlist::EListType::Main && pMsg->GetLoadType() == Playlist::ELoadType::Initial)
2105             Вызывает DispatchEvent(FMetricEvent::ReportReceivedMainPlaylist(pMsg->GetConnectionInfo().EffectiveURL))
2107           Иначе
2107             Если (pMsg->GetLoadType() == Playlist::ELoadType::Initial)
2109               Вызывает SelectManifest()
2110               Вызывает DispatchEvent(FMetricEvent::ReportReceivedPlaylists())
2112             Иначе
2114               Вызывает UpdateManifest()
2118       Иначе
2120         Вызывает PostError(Result)
2125   Иначе
2125     Если (SessionMessage->GetType() == FPlaylistMetadataUpdateMessage::Type())
2127       Объявляет — FPlaylistMetadataUpdateMessage* pMsg = static_cast<FPlaylistMetadataUpdateMessage*>(SessionMessage.Get());
2128       Вызывает MediaMetadataUpdates.AddEntry(pMsg->GetValidFrom(), pMsg->GetMetadata(), pMsg->GetTriggerInternalRefresh())
2131     Иначе
2131       Если (SessionMessage->GetType() == FLicenseKeyMessage::Type())
2133         Объявляет — FLicenseKeyMessage* pMsg = static_cast<FLicenseKeyMessage*>(SessionMessage.Get());
2134         Объявляет — Metrics::FLicenseKeyStats stats;
2135         Записывает в stats.bWasSuccessful значение !pMsg->GetResult().IsError()
2136         Записывает в stats.URL значение pMsg->GetConnectionInfo().EffectiveURL
2137         Записывает в stats.FailureReason значение pMsg->GetResult().IsError() ? pMsg->GetResult().GetPrintable() : FString()
2138         Вызывает DispatchEvent(FMetricEvent::ReportLicenseKey(stats))
2139         Если (pMsg->GetResult().IsError())
2141           Вызывает PostError(pMsg->GetResult())
2145       Иначе
2145         Если (SessionMessage->GetType() == FDecoderMessage::Type())
2147           Объявляет — FDecoderMessage* pMsg = static_cast<FDecoderMessage*>(SessionMessage.Get());
2148           Если (pMsg->GetStreamType() == EStreamType::Video)
2150             Записывает в VideoDecoder.bDrainingForCodecChangeDone значение true
2153         Иначе
2155           Вызывает checkNoEntry()
```

<a id="sym-443270"></a>

## Electra::FAdaptiveStreamingPlayer::CalculateCurrentLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 2162 · function

```
FTimeValue Electra::FAdaptiveStreamingPlayer::CalculateCurrentLiveLatency(bool bViaLatencyElement)
```

AST · строки 2162–2170

```
2164 Объявляет — FTimeValue LiveLatency;
2165 Если (Manifest.IsValid())
2167   Записывает в LiveLatency значение Manifest->CalculateCurrentLiveLatency(PlaybackState.GetPlayPosition(), PlaybackState.GetEncoderLatency(), bViaLatencyElement)
2169 Возвращает LiveLatency
```

<a id="sym-443271"></a>

## Electra::FAdaptiveStreamingPlayer::GetMinBufferTimeBeforePlayback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 2177 · function

```
double Electra::FAdaptiveStreamingPlayer::GetMinBufferTimeBeforePlayback()
```

AST · строки 2177–2188

```
2180 Объявляет — double kMinBufferBeforePlayback = LastBufferingState == EPlayerState::eState_Seeking ? PlayerConfig.SeekBufferMinTimeAvailBeforePlayback : LastBufferingState == EPlayerState::eState_Rebuffering ? PlayerConfig.RebufferMinTimeAvailBeforePlayback : PlayerConfig.InitialBufferMinTimeAvailBeforePlayback;
2183 Объявляет — FTimeValue mbtAbr = StreamSelector.IsValid() ? StreamSelector->GetMinBufferTimeForPlayback(LastBufferingState == EPlayerState::eState_Seeking ? IAdaptiveStreamSelector::EMinBufferType::Seeking : LastBufferingState == EPlayerState::eState_Rebuffering ? IAdaptiveStreamSelector::EMinBufferType::Rebuffering : IAdaptiveStreamSelector::EMinBufferType::Initial, Manifest->GetMinBufferTime()) : FTimeValue();
2186 Записывает в kMinBufferBeforePlayback значение mbtAbr.IsValid() ? mbtAbr.GetAsSeconds() : kMinBufferBeforePlayback
2187 Возвращает kMinBufferBeforePlayback
```

<a id="sym-443272"></a>

## Electra::FAdaptiveStreamingPlayer::IsExpectedToStreamNow

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 2190 · function

```
bool Electra::FAdaptiveStreamingPlayer::IsExpectedToStreamNow(EStreamType InType)
```

AST · строки 2190–2209

```
2192 Если (!StreamReaderHandler)
2194   Возвращает false
2196 Если (InType == EStreamType::Video)
2198   Возвращает CurrentPlayPeriodVideo.IsValid() ? CurrentPlayPeriodVideo->GetSelectedStreamBufferSourceInfo(InType).IsValid() : false
2200 Иначе
2200   Если (InType == EStreamType::Audio)
2202     Возвращает CurrentPlayPeriodAudio.IsValid() ? CurrentPlayPeriodAudio->GetSelectedStreamBufferSourceInfo(InType).IsValid() : false
2204   Иначе
2204     Если (InType == EStreamType::Subtitle)
2206       Возвращает CurrentPlayPeriodText.IsValid() ? CurrentPlayPeriodText->GetSelectedStreamBufferSourceInfo(InType).IsValid() : false
2208 Возвращает false
```

<a id="sym-443273"></a>

## Electra::FAdaptiveStreamingPlayer::HaveEnoughBufferedDataToStartPlayback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 2212 · function

```
bool Electra::FAdaptiveStreamingPlayer::HaveEnoughBufferedDataToStartPlayback()
```

AST · строки 2212–2289

```
2214 Объявляет — double kMinBufferBeforePlayback = GetMinBufferTimeBeforePlayback();
2216 Вызывает DiagnosticsCriticalSection.Lock()
2218 Объявляет — bool bHaveEnoughVideo = true;
2219 Если (IsExpectedToStreamNow(EStreamType::Video))
2221   Записывает в bHaveEnoughVideo значение false
2223   Если (VideoBufferStats.StreamBuffer.bEndOfData)
2225     Записывает в bHaveEnoughVideo значение true
2227   Иначе
2230     Если (VideoBufferStats.StreamBuffer.PlayableDuration.GetAsSeconds() >= kMinBufferBeforePlayback)
2232       Записывает в bHaveEnoughVideo значение true
2234     Иначе
2237       Если (VideoBufferStats.StreamBuffer.bLastPushWasBlocked)
2240         Записывает в bHaveEnoughVideo значение true
2246 Объявляет — bool bHaveEnoughAudio = true;
2247 Если (IsExpectedToStreamNow(EStreamType::Audio))
2249   Записывает в bHaveEnoughAudio значение false
2251   Если (AudioBufferStats.StreamBuffer.bEndOfData)
2253     Записывает в bHaveEnoughAudio значение true
2255   Иначе
2258     Если (AudioBufferStats.StreamBuffer.PlayableDuration.GetAsSeconds() >= kMinBufferBeforePlayback)
2260       Записывает в bHaveEnoughAudio значение true
2262     Иначе
2265       Если (AudioBufferStats.StreamBuffer.bLastPushWasBlocked)
2268         Записывает в bHaveEnoughAudio значение true
2276 Если (StreamReaderHandler && StreamReaderHandler->LoadsMultiplexedTracksSequentially())
2278   Если (VideoBufferStats.StreamBuffer.bLastPushWasBlocked || AudioBufferStats.StreamBuffer.bLastPushWasBlocked || TextBufferStats.StreamBuffer.bLastPushWasBlocked)
2282     Записывает в bHaveEnoughVideo значение bHaveEnoughAudio = true
2286 Вызывает DiagnosticsCriticalSection.Unlock()
2288 Возвращает bHaveEnoughVideo && bHaveEnoughAudio
```

<a id="sym-443274"></a>

## Electra::FAdaptiveStreamingPlayer::PrepareForPrerolling

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 2292 · function

```
void Electra::FAdaptiveStreamingPlayer::PrepareForPrerolling()
```

AST · строки 2292–2326

```
2294 Записывает в PrerollVars.StartTime значение MEDIAutcTime::CurrentMSec()
2299 Вызывает DiagnosticsCriticalSection.Lock()
2302 Если (IsExpectedToStreamNow(EStreamType::Video))
2304   Если (VideoBufferStats.StreamBuffer.bEndOfData && (VideoBufferStats.StreamBuffer.PlayableDuration == FTimeValue::GetZero() || VideoBufferStats.StreamBuffer.NumCurrentAccessUnits == 0))
2306     Записывает в PrerollVars.bHaveEnoughVideo значение true
2307     Записывает в VideoBufferStats.DecoderInputBuffer.bEODSignaled значение true
2308     Записывает в VideoBufferStats.DecoderInputBuffer.bEODReached значение true
2309     Записывает в VideoBufferStats.DecoderOutputBuffer.bEODreached значение true
2314 Если (IsExpectedToStreamNow(EStreamType::Audio))
2316   Если (AudioBufferStats.StreamBuffer.bEndOfData && (AudioBufferStats.StreamBuffer.PlayableDuration == FTimeValue::GetZero() || AudioBufferStats.StreamBuffer.NumCurrentAccessUnits == 0))
2318     Записывает в PrerollVars.bHaveEnoughAudio значение true
2319     Записывает в AudioBufferStats.DecoderInputBuffer.bEODSignaled значение true
2320     Записывает в AudioBufferStats.DecoderInputBuffer.bEODReached значение true
2321     Записывает в AudioBufferStats.DecoderOutputBuffer.bEODreached значение true
2325 Вызывает DiagnosticsCriticalSection.Unlock()
```

<a id="sym-443275"></a>

## Electra::FAdaptiveStreamingPlayer::HandleNewBufferedData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 2333 · function

```
void Electra::FAdaptiveStreamingPlayer::HandleNewBufferedData()
```

AST · строки 2333–2364

```
2336 Если (bStreamingHasStarted && CurrentState == EPlayerState::eState_Buffering && DecoderState == EDecoderState::eDecoder_Paused)
2339   Если (!SeekVars.bPrerollDone)
2341     Вызывает DataBuffersCriticalSection.Lock()
2342     Если (!ActiveDataOutputBuffers.IsValid())
2344       Объявляет — TSharedPtrTS<FStreamDataBuffers> NewOutputBuffers;
2345       Если (NextDataBuffers.Num())
2347         Записывает в NewOutputBuffers значение NextDataBuffers[0]
2348         Вызывает NextDataBuffers.RemoveAt(0)
2350       Записывает в ActiveDataOutputBuffers значение MoveTemp(NewOutputBuffers)
2352     Объявляет — bool bHaveActiveOutputBuffer = ActiveDataOutputBuffers.IsValid();
2353     Вызывает DataBuffersCriticalSection.Unlock()
2354     Если (bHaveActiveOutputBuffer)
2356       Вызывает PrepareForPrerolling()
2357       Записывает в PipelineState значение EPipelineState::ePipeline_Prerolling
2358       Записывает в DecoderState значение EDecoderState::eDecoder_Running
2359       Вызывает PostrollVars.Clear()
2360       Вызывает DispatchEvent(FMetricEvent::ReportPrerollStart())
```

<a id="sym-443276"></a>

## Electra::FAdaptiveStreamingPlayer::HandleDeselectedBuffers

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 2373 · function

```
void Electra::FAdaptiveStreamingPlayer::HandleDeselectedBuffers()
```

AST · строки 2373–2434

```
2375 Если (bIsVideoDeselected || bIsAudioDeselected || bIsTextDeselected)
2377   Объявляет — FAccessUnitBufferInfo BufferStats;
2379   Объявляет — FTimeValue DiscardUntilTime = PlaybackState.GetPlayPosition();
2381   Объявляет — TSharedPtrTS<FMultiTrackAccessUnitBuffer> VidOutBuffer = GetCurrentOutputStreamBuffer(EStreamType::Video);
2382   Объявляет — TSharedPtrTS<FMultiTrackAccessUnitBuffer> AudOutBuffer = GetCurrentOutputStreamBuffer(EStreamType::Audio);
2383   Объявляет — TSharedPtrTS<FMultiTrackAccessUnitBuffer> TxtOutBuffer = GetCurrentOutputStreamBuffer(EStreamType::Subtitle);
2386   Если (!bIsVideoDeselected && VidOutBuffer.IsValid())
2388     Объявляет — FTimeValue v = VidOutBuffer->GetLastPoppedPTS();
2389     Если (v.IsValid())
2391       Записывает в DiscardUntilTime значение v
2393     Вызывает VidOutBuffer->GetStats(BufferStats)
2394     Если (BufferStats.bEndOfData && BufferStats.NumCurrentAccessUnits == 0)
2396       Вызывает DiscardUntilTime.SetToPositiveInfinity()
2400   Если (!bIsAudioDeselected && AudOutBuffer.IsValid())
2402     Объявляет — FTimeValue v = AudOutBuffer->GetLastPoppedPTS();
2403     Если (v.IsValid())
2405       Записывает в DiscardUntilTime значение v
2407     Вызывает AudOutBuffer->GetStats(BufferStats)
2408     Если (BufferStats.bEndOfData && BufferStats.NumCurrentAccessUnits == 0)
2410       Вызывает DiscardUntilTime.SetToPositiveInfinity()
2415   Если (DiscardUntilTime.IsValid())
2417     Если (bIsVideoDeselected && VidOutBuffer.IsValid())
2419       Объявляет — FMultiTrackAccessUnitBuffer::FScopedLock lock(VidOutBuffer);
2420       Вызывает VidOutBuffer->PopDiscardUntil(DiscardUntilTime)
2422     Если (bIsAudioDeselected && AudOutBuffer.IsValid())
2424       Объявляет — FMultiTrackAccessUnitBuffer::FScopedLock lock(AudOutBuffer);
2425       Вызывает AudOutBuffer->PopDiscardUntil(DiscardUntilTime)
2427     Если (bIsTextDeselected && TxtOutBuffer.IsValid())
2429       Объявляет — FMultiTrackAccessUnitBuffer::FScopedLock lock(TxtOutBuffer);
2430       Вызывает TxtOutBuffer->PopDiscardUntil(DiscardUntilTime)
```

<a id="sym-443277"></a>

## Electra::FAdaptiveStreamingPlayer::HandleNewOutputData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 2441 · function

```
void Electra::FAdaptiveStreamingPlayer::HandleNewOutputData()
```

AST · строки 2441–2533

```
2443 Объявляет — int64 timeNow = MEDIAutcTime::CurrentMSec();
2446 Если (PipelineState == EPipelineState::ePipeline_Prerolling)
2449   Вызывает DiagnosticsCriticalSection.Lock()
2452   Объявляет — bool bHaveEnoughVideo = PrerollVars.bHaveEnoughVideo;
2453   Если (IsExpectedToStreamNow(EStreamType::Video))
2457     Если (VideoBufferStats.DecoderOutputBuffer.bOutputStalled || (VideoBufferStats.StreamBuffer.bEndOfData && VideoBufferStats.DecoderInputBuffer.bEODSignaled && VideoBufferStats.DecoderInputBuffer.bEODReached) || bIsVideoDeselected)
2461       Записывает в bHaveEnoughVideo значение true
2464   Иначе
2466     Записывает в bHaveEnoughVideo значение true
2470   Объявляет — bool bHaveEnoughAudio = PrerollVars.bHaveEnoughAudio;
2471   Если (IsExpectedToStreamNow(EStreamType::Audio))
2475     Если (AudioBufferStats.DecoderOutputBuffer.bOutputStalled || (AudioBufferStats.StreamBuffer.bEndOfData && AudioBufferStats.DecoderInputBuffer.bEODSignaled && AudioBufferStats.DecoderInputBuffer.bEODReached) || bIsAudioDeselected)
2479       Записывает в bHaveEnoughAudio значение true
2482   Иначе
2484     Записывает в bHaveEnoughAudio значение true
2487   Вызывает DiagnosticsCriticalSection.Unlock()
2490   Если (bHaveEnoughVideo)
2492     Записывает в PrerollVars.bHaveEnoughVideo значение true
2494   Если (bHaveEnoughAudio)
2496     Записывает в PrerollVars.bHaveEnoughAudio значение true
2500   Если (bHaveEnoughVideo && bHaveEnoughAudio)
2505     Если (!SeekVars.bPrerollDone)
2507       Записывает в SeekVars.bPrerollDone значение true
2508       Вызывает SeekVars.SetFinished()
2509       Вызывает DispatchEvent(FMetricEvent::ReportSeekCompleted())
2511       Записывает в DecoderState значение EDecoderState::eDecoder_Paused
2514     Если (HaveEnoughBufferedDataToStartPlayback())
2516       Вызывает PlaybackState.SetIsBuffering(false)
2517       Вызывает PlaybackState.SetIsSeeking(false)
2519       Вызывает SeekVars.ClearWorkVars()
2520       Записывает в PipelineState значение EPipelineState::ePipeline_Stopped
2521       Записывает в CurrentState значение EPlayerState::eState_Paused
2522       Записывает в DecoderState значение EDecoderState::eDecoder_Running
2523       Вызывает PrerollVars.Clear()
2524       Вызывает DispatchBufferingEvent(false, LastBufferingState)
2525       Вызывает DispatchEvent(FMetricEvent::ReportPrerollEnd())
2526       Если (Manifest.IsValid())
2528         Вызывает Manifest->ReachedStableBuffer()
```

<a id="sym-443278"></a>

## Electra::FAdaptiveStreamingPlayer::InternalHandlePendingStartRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 2537 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalHandlePendingStartRequest(const FTimeValue & CurrentTime)
```

AST · строки 2537–3032

```
2540 Если (PendingStartRequest.IsValid())
2542   Объявляет — FPlayStartPosition StartAt = PendingStartRequest->StartAt;
2545   Если (Manifest.IsValid())
2547     Если (PendingStartRequest->RetryAtTime.IsValid() && CurrentTime < PendingStartRequest->RetryAtTime)
2549       Завершает вызов без значения
2554     Если (Manifest->GetPresentationType() != IManifest::EType::OnDemand && Manifest->GetReplayType() == IManifest::EReplayEventType::NoReplay)
2556       Записывает в CurrentLoopParam.bEnableLooping значение false
2560     Если (!StartAt.Time.IsValid())
2563       Записывает в StartAt.Time значение Manifest->GetDefaultStartTime()
2564       Если (!StartAt.Time.IsValid())
2566         Объявляет — FTimeRange Seekable = Manifest->GetSeekableTimeRange();
2567         Если (Manifest->GetPresentationType() == IManifest::EType::OnDemand)
2569           Вызывает check(Seekable.Start.IsValid())
2570           Записывает в StartAt.Time значение Seekable.Start
2572         Иначе
2579           Если (Seekable.End - Seekable.Start <= FTimeValue::GetZero())
2581             Завершает вызов без значения
2583           Вызывает check(Seekable.End.IsValid())
2586           Если (CurrentLoopParam.bEnableLooping && Manifest->GetReplayType() != IManifest::EReplayEventType::NoReplay)
2588             Записывает в StartAt.Time значение GetSynchronizedUTCTime()->GetTime()
2589             Объявляет — FTimeValue LiveLatency = Manifest->GetDesiredLiveLatency();
2590             Если (LiveLatency.IsValid())
2592               Обновляет StartAt.Time операцией -= с LiveLatency
2595           Иначе
2597             Записывает в StartAt.Time значение Seekable.End
2599           Выбор ветви — switch(Manifest->GetLiveEdgePlayMode())
2601             Ветка IManifest::ELiveEdgePlayMode::Default
2602             Ветка IManifest::ELiveEdgePlayMode::Always
2604               Вызывает PlaybackState.SetShouldPlayOnLiveEdge(true)
2605               Выходит из ближайшего цикла или switch — break;
2607             Ветка default
2609               Выходит из ближайшего цикла или switch — break;
2616     Вызывает SetPlaystartOptions(StartAt.Options)
2617     Вызывает ClampStartRequestTime(StartAt.Time)
2621     Если (!InitialPlayPeriod.IsValid())
2623       Объявляет — IManifest::FResult Result = Manifest->FindPlayPeriod(InitialPlayPeriod, StartAt, PendingStartRequest->SearchType);
2624       Выбор ветви — switch(Result.GetType())
2626         Ветка IManifest::FResult::EType::TryAgainLater
2628           Записывает в PendingStartRequest->RetryAtTime значение Result.GetRetryAgainAtTime()
2629           Выходит из ближайшего цикла или switch — break;
2631         Ветка IManifest::FResult::EType::Found
2634           Выходит из ближайшего цикла или switch — break;
2636         Ветка IManifest::FResult::EType::PastEOS
2640           Объявляет — bool bEnded = !CurrentLoopParam.bEnableLooping;
2641           Если (CurrentLoopParam.bEnableLooping)
2643             Если (Manifest->GetReplayType() == IManifest::EReplayEventType::NoReplay)
2646               Объявляет — FTimeRange Seekable = Manifest->GetSeekableTimeRange();
2647               Записывает в PendingStartRequest->SearchType значение IManifest::ESearchType::Closest
2648               Записывает в StartAt.Time значение Seekable.Start
2649               Вызывает ClampStartRequestTime(StartAt.Time)
2650               Записывает в PendingStartRequest->StartAt.Time значение StartAt.Time
2652             Иначе
2656               Объявляет — FTimeRange TotalRange = Manifest->GetTotalTimeRange();
2657               Если (TotalRange.IsValid())
2659                 Объявляет — const FTimeValue RangeDuration = TotalRange.End - TotalRange.Start;
2660                 Объявляет — const FTimeValue OverTime = StartAt.Time - TotalRange.Start;
2661                 Объявляет — int32 NumWraps = OverTime.GetAsHNS() / RangeDuration.GetAsHNS();
2664                 Если (NumWraps > 1)
2666                   Вызывает Manifest->PrepareForLooping(NumWraps - 1)
2669                 Цикл с условием — while(StartAt.Time >= Manifest->GetTotalTimeRange().End)
2671                   Вызывает Manifest->PrepareForLooping(1)
2674               Иначе
2676                 Записывает в bEnded значение true
2680           Если (bEnded)
2682             Вызывает PendingStartRequest.Reset()
2683             Вызывает InternalSetPlaybackEnded()
2685           Выходит из ближайшего цикла или switch — break;
2687         Ветка IManifest::FResult::EType::NotFound
2688         Ветка IManifest::FResult::EType::BeforeStart
2689         Ветка IManifest::FResult::EType::NotLoaded
2692           Объявляет — FErrorDetail err;
2693           Вызывает err.SetFacility(Facility::EFacility::Player)
2694           Вызывает err.SetMessage(TEXT("Could not locate the playback period to begin playback at."))
2695           Вызывает err.SetCode(INTERR_COULD_NOT_LOCATE_START_PERIOD)
2696           Вызывает PostError(err)
2697           Вызывает InitialPlayPeriod.Reset()
2698           Вызывает PendingStartRequest.Reset()
2699           Выходит из ближайшего цикла или switch — break;
2701         Ветка IManifest::FResult::EType::Error
2702         Ветка default
2704           Объявляет — FErrorDetail err;
2705           Вызывает err.SetFacility(Facility::EFacility::Player)
2706           Вызывает err.SetMessage(FString::Printf(TEXT("Error selecting the initial set of streams (%s)."), *Result.GetErrorDetail().GetMessage()))
2707           Вызывает err.SetCode(INTERR_GENERAL_FAILURE)
2708           Вызывает PostError(err)
2709           Вызывает PendingStartRequest.Reset()
2710           Вызывает InitialPlayPeriod.Reset()
2711           Выходит из ближайшего цикла или switch — break;
2716     Если (InitialPlayPeriod.IsValid())
2719       Выбор ветви — switch(InitialPlayPeriod->GetReadyState())
2721         Ветка IManifest::IPlayPeriod::EReadyState::NotLoaded
2724           Если (PendingTrackSelectionVid.IsValid())
2726             Записывает в StreamSelectionAttributesVid значение *PendingTrackSelectionVid
2727             Вызывает PendingTrackSelectionVid.Reset()
2729           Если (PendingTrackSelectionAud.IsValid())
2731             Записывает в StreamSelectionAttributesAud значение *PendingTrackSelectionAud
2732             Вызывает PendingTrackSelectionAud.Reset()
2734           Если (PendingTrackSelectionTxt.IsValid())
2736             Записывает в StreamSelectionAttributesTxt значение *PendingTrackSelectionTxt
2737             Вызывает PendingTrackSelectionTxt.Reset()
2741           Вызывает InitialPlayPeriod->SetStreamPreferences(EStreamType::Video, StreamSelectionAttributesVid)
2742           Вызывает InitialPlayPeriod->SetStreamPreferences(EStreamType::Audio, StreamSelectionAttributesAud)
2743           Вызывает InitialPlayPeriod->SetStreamPreferences(EStreamType::Subtitle, StreamSelectionAttributesTxt)
2744           Вызывает InitialPlayPeriod->Load()
2745           Выходит из ближайшего цикла или switch — break;
2747         Ветка IManifest::IPlayPeriod::EReadyState::Loading
2750           Выходит из ближайшего цикла или switch — break;
2752         Ветка IManifest::IPlayPeriod::EReadyState::Loaded
2756           Объявляет — int64 StartingBitrate = -1;
2757           Объявляет — bool bForceInitial = false;
2758           Объявляет — bool bForceStartRate = false;
2759           Если (PendingStartRequest->StartingBitrate.IsSet())
2762             Записывает в StartingBitrate значение PendingStartRequest->StartingBitrate.GetValue()
2763             Записывает в bForceInitial значение true
2764             Записывает в bForceStartRate значение true
2766           Иначе
2768             Записывает в StartingBitrate значение StreamSelector->GetAverageBandwidth()
2769             Если (PendingStartRequest->StartType == FPendingStartRequest::EStartType::PlayStart)
2771               Записывает в StartingBitrate значение PlayerOptions.GetValue(OptionKeyInitialBitrate).SafeGetInt64(StartingBitrate)
2772               Записывает в bForceInitial значение true
2773               Записывает в bForceStartRate значение true
2775             Иначе
2775               Если (PendingStartRequest->StartType == FPendingStartRequest::EStartType::Seeking)
2777                 Если (PlayerOptions.HaveKey(OptionKeySeekStartBitrate))
2779                   Записывает в StartingBitrate значение PlayerOptions.GetValue(OptionKeySeekStartBitrate).SafeGetInt64(StartingBitrate)
2780                   Записывает в bForceInitial значение true
2781                   Записывает в bForceStartRate значение true
2786           Если (StartingBitrate <= 0)
2789             Записывает в StartingBitrate значение InitialPlayPeriod->GetDefaultStartingBitrate()
2791             Если (StartingBitrate <= 0)
2793               Записывает в StartingBitrate значение 1000000
2796           Если (bForceStartRate)
2798             Вызывает StreamSelector->SetBandwidth(StartingBitrate)
2800           Если (bForceInitial)
2802             Вызывает StreamSelector->SetForcedNextBandwidth(StartingBitrate, GetMinBufferTimeBeforePlayback())
2806           Вызывает PlayerOptions.Set(OptionKeyCurrentAvgStartingVideoBitrate, FVariantValue(StreamSelector->GetAverageBandwidth()))
2808           Вызывает InitialPlayPeriod->PrepareForPlay()
2809           Выходит из ближайшего цикла или switch — break;
2811         Ветка IManifest::IPlayPeriod::EReadyState::Preparing
2814           Выходит из ближайшего цикла или switch — break;
2816         Ветка IManifest::IPlayPeriod::EReadyState::IsReady
2819           Вызывает check(PendingStartRequest.IsValid())
2822           Записывает в CurrentPlayPeriodVideo значение InitialPlayPeriod
2823           Записывает в CurrentPlayPeriodAudio значение InitialPlayPeriod
2824           Записывает в CurrentPlayPeriodText значение InitialPlayPeriod
2827           Вызывает StreamSelector->SetCurrentPlaybackPeriod(EStreamType::Video, CurrentPlayPeriodVideo)
2828           Вызывает StreamSelector->SetCurrentPlaybackPeriod(EStreamType::Audio, CurrentPlayPeriodAudio)
2830           Объявляет — TSharedPtrTS<FBufferSourceInfo> BufferSourceInfoVid = CurrentPlayPeriodVideo->GetSelectedStreamBufferSourceInfo(EStreamType::Video);
2831           Объявляет — TSharedPtrTS<FBufferSourceInfo> BufferSourceInfoAud = CurrentPlayPeriodAudio->GetSelectedStreamBufferSourceInfo(EStreamType::Audio);
2832           Объявляет — TSharedPtrTS<FBufferSourceInfo> BufferSourceInfoTxt = CurrentPlayPeriodText->GetSelectedStreamBufferSourceInfo(EStreamType::Subtitle);
2833           Если (BufferSourceInfoVid.IsValid())
2835             Вызывает SelectedStreamAttributesVid.UpdateWith(BufferSourceInfoVid->Kind, BufferSourceInfoVid->LanguageTag, BufferSourceInfoVid->Codec, BufferSourceInfoVid->HardIndex)
2836             Если (StreamReaderHandler && !StreamReaderHandler->LoadsMultiplexedTracksSequentially())
2838               Вызывает StreamSelectionAttributesVid.UpdateIfOverrideSet(BufferSourceInfoVid->Kind, BufferSourceInfoVid->LanguageTag, BufferSourceInfoVid->Codec)
2841           Если (BufferSourceInfoAud.IsValid())
2843             Вызывает SelectedStreamAttributesAud.UpdateWith(BufferSourceInfoAud->Kind, BufferSourceInfoAud->LanguageTag, BufferSourceInfoAud->Codec, BufferSourceInfoAud->HardIndex)
2844             Если (StreamReaderHandler && !StreamReaderHandler->LoadsMultiplexedTracksSequentially())
2846               Вызывает StreamSelectionAttributesAud.UpdateIfOverrideSet(BufferSourceInfoAud->Kind, BufferSourceInfoAud->LanguageTag, BufferSourceInfoAud->Codec)
2849           Если (BufferSourceInfoTxt.IsValid())
2851             Вызывает SelectedStreamAttributesTxt.UpdateWith(BufferSourceInfoTxt->Kind, BufferSourceInfoTxt->LanguageTag, BufferSourceInfoTxt->Codec, BufferSourceInfoTxt->HardIndex)
2852             Если (StreamReaderHandler && !StreamReaderHandler->LoadsMultiplexedTracksSequentially())
2854               Вызывает StreamSelectionAttributesTxt.UpdateIfOverrideSet(BufferSourceInfoTxt->Kind, BufferSourceInfoTxt->LanguageTag, BufferSourceInfoTxt->Codec)
2859           Вызывает UpdateStreamResolutionLimit()
2862           Объявляет — FTimeValue ActionDelay;
2863           Объявляет — IAdaptiveStreamSelector::ESegmentAction Action = StreamSelector->SelectSuitableStreams(ActionDelay, TSharedPtrTS<IStreamSegment>());
2864           Вызывает check(Action == IAdaptiveStreamSelector::ESegmentAction::FetchNext || Action == IAdaptiveStreamSelector::ESegmentAction::Fail)
2865           Если (Action != IAdaptiveStreamSelector::ESegmentAction::FetchNext)
2867             Объявляет — FErrorDetail err;
2868             Вызывает err.SetFacility(Facility::EFacility::Player)
2869             Вызывает err.SetMessage(TEXT("All streams have failed. There is nothing to play any more."))
2870             Вызывает err.SetCode(INTERR_ALL_STREAMS_HAVE_FAILED)
2871             Вызывает PostError(err)
2872             Вызывает PendingStartRequest.Reset()
2873             Выходит из ближайшего цикла или switch — break;
2876           Если (!PendingStartRequest->RetryAtTime.IsValid() || CurrentTime >= PendingStartRequest->RetryAtTime)
2878             Объявляет — TSharedPtrTS<IStreamSegment> FirstSegmentRequest;
2879             Объявляет — IManifest::FResult Result;
2880             Если (PendingStartRequest->StartType != FPendingStartRequest::EStartType::LoopPoint)
2884               Объявляет — FInternalLoopState LoopStateNow;
2885               Вызывает PlaybackState.GetLoopState(LoopStateNow)
2886               Записывает в CurrentLoopState.Count значение LoopStateNow.Count
2888               Записывает в Result значение InitialPlayPeriod->GetStartingSegment(FirstSegmentRequest, CurrentPlaybackSequenceState, StartAt, PendingStartRequest->SearchType)
2889               Записывает в bFirstSegmentRequestIsForLooping значение false
2891             Иначе
2893               Объявляет — FPlayerSequenceState NextPlaybackState = CurrentPlaybackSequenceState;
2894               Операция — ++NextPlaybackState.SecondaryIndex
2895               Записывает в Result значение InitialPlayPeriod->GetLoopingSegment(FirstSegmentRequest, NextPlaybackState, StartAt, PendingStartRequest->SearchType)
2896               Если (Result.GetType() == IManifest::FResult::EType::Found)
2898                 Записывает в CurrentPlaybackSequenceState значение NextPlaybackState
2900               Записывает в bFirstSegmentRequestIsForLooping значение true
2902             Выбор ветви — switch(Result.GetType())
2904               Ветка IManifest::FResult::EType::TryAgainLater
2906                 Записывает в PendingStartRequest->RetryAtTime значение Result.GetRetryAgainAtTime()
2907                 Выходит из ближайшего цикла или switch — break;
2909               Ветка IManifest::FResult::EType::Found
2913                 Вызывает Manifest->ClearDefaultStartTime()
2916                 Если (Manifest->GetMediaFormatType() == EMediaFormatType::DASH && Manifest->GetPresentationType() != IManifest::EType::OnDemand)
2919                   Операция — struct FSegTime { FTimeValue Start, Into, Duration; }
2920                   Объявляет — FSegTime t0;
2921                   Если (FirstSegmentRequest->GetStartupDelay(t0.Start, t0.Into, t0.Duration))
2923                     Объявляет — TSharedPtrTS<IStreamSegment> NextStartSegmentRequest;
2924                     Объявляет — FPlayStartPosition LaterStart = StartAt;
2925                     Объявляет — FTimeValue RemainingSegmentDuration = t0.Duration - t0.Into;
2926                     Обновляет LaterStart.Time операцией += с RemainingSegmentDuration
2927                     Записывает в LaterStart.Options.bFrameAccuracy значение false
2928                     Объявляет — IManifest::FResult LaterResult = InitialPlayPeriod->GetStartingSegment(NextStartSegmentRequest, CurrentPlaybackSequenceState, LaterStart, IManifest::ESearchType::Closest);
2929                     Если (LaterResult.GetType() == IManifest::FResult::EType::Found && NextStartSegmentRequest.IsValid())
2932                       Если (t0.Into >= t0.Duration/2)
2935                         Объявляет — bool bStartWithNextSegment = RemainingSegmentDuration.GetAsSeconds() < 1.0;
2939                         Если (ABRShouldPlayOnLiveEdge())
2941                           Объявляет — double NextSegStartLiveLatency = (ABRGetWallclockTime() - NextStartSegmentRequest->GetFirstPTS()).GetAsSeconds();
2942                           Объявляет — double MinLiveLatency = 0.0;
2943                           Объявляет — TSharedPtrTS<const FLowLatencyDescriptor> llDesc = ABRGetLowLatencyDescriptor();
2944                           Записывает в MinLiveLatency значение llDesc.IsValid() ? llDesc->GetLatencyMin().GetAsSeconds(MinLiveLatency) : MinLiveLatency
2945                           Если (NextSegStartLiveLatency < MinLiveLatency)
2947                             Записывает в bStartWithNextSegment значение false
2951                         Если (bStartWithNextSegment)
2953                           Вызывает PostLog(Facility::EFacility::Player, IInfoLog::ELevel::Verbose, FString::Printf(TEXT("Using next segment since it has a nearer start time.")))
2954                           Записывает в FirstSegmentRequest значение NextStartSegmentRequest
2963                 Вызывает AddUpcomingPeriod(InitialPlayPeriod)
2965                 Вызывает UpdatePeriodStreamBufferSourceInfo(InitialPlayPeriod, EStreamType::Video, BufferSourceInfoVid)
2966                 Вызывает UpdatePeriodStreamBufferSourceInfo(InitialPlayPeriod, EStreamType::Audio, BufferSourceInfoAud)
2967                 Вызывает UpdatePeriodStreamBufferSourceInfo(InitialPlayPeriod, EStreamType::Subtitle, BufferSourceInfoTxt)
2969                 Записывает в PendingFirstSegmentRequest значение FirstSegmentRequest
2971                 Вызывает PendingStartRequest.Reset()
2973                 Вызывает InitialPlayPeriod.Reset()
2974                 Выходит из ближайшего цикла или switch — break;
2976               Ветка IManifest::FResult::EType::NotFound
2977               Ветка IManifest::FResult::EType::NotLoaded
2980                 Вызывает PostLog(Facility::EFacility::Player, IInfoLog::ELevel::Info, FString::Printf(TEXT("Period start segments not found. Reselecting start period.")))
2981                 Вызывает InitialPlayPeriod.Reset()
2982                 Выходит из ближайшего цикла или switch — break;
2984               Ветка IManifest::FResult::EType::BeforeStart
2985               Ветка IManifest::FResult::EType::PastEOS
2987                 Вызывает PostLog(Facility::EFacility::Player, IInfoLog::ELevel::Info, FString::Printf(TEXT("miss(%d,a=%d,l=%d) for %lld/%d in range %lld/%d - %lld/%d"), (int32)Result.GetType(), StartAt.Options.bFrameAccuracy, PendingStartRequest->StartType == FPendingStartRequest::EStartType::LoopPoint, (long long int) StartAt.Time.GetAsHNS(), StartAt.Time.IsValid(), (long long int) StartAt.Options.PlaybackRange.Start.GetAsHNS(), StartAt.Options.PlaybackRange.Start.IsValid(), (long long int) StartAt.Options.PlaybackRange.End.GetAsHNS(), StartAt.Options.PlaybackRange.End.IsValid()))
2993                 Объявляет — FTimeRange Seekable = Manifest->GetSeekableTimeRange();
2994                 Вызывает PostLog(Facility::EFacility::Player, IInfoLog::ELevel::Info, FString::Printf(TEXT("timeline is %lld/%d - %lld/%d"), (long long int) Seekable.Start.GetAsHNS(), Seekable.Start.IsValid(), (long long int) Seekable.End.GetAsHNS(), Seekable.End.IsValid()))
2998                 Объявляет — FErrorDetail err;
2999                 Вызывает err.SetFacility(Facility::EFacility::Player)
3000                 Вызывает err.SetMessage(TEXT("Could not locate the stream segment to begin playback at."))
3001                 Вызывает err.SetCode(INTERR_COULD_NOT_LOCATE_START_SEGMENT)
3002                 Вызывает PostError(err)
3003                 Вызывает PendingStartRequest.Reset()
3004                 Вызывает InitialPlayPeriod.Reset()
3005                 Выходит из ближайшего цикла или switch — break;
3007               Ветка IManifest::FResult::EType::Error
3008               Ветка default
3010                 Объявляет — FErrorDetail err;
3011                 Вызывает err.SetFacility(Facility::EFacility::Player)
3012                 Вызывает err.SetMessage(FString::Printf(TEXT("Error selecting the initial set of streams (%s)."), *Result.GetErrorDetail().GetMessage()))
3013                 Вызывает err.SetCode(INTERR_GENERAL_FAILURE)
3014                 Вызывает PostError(err)
3015                 Вызывает PendingStartRequest.Reset()
3016                 Вызывает InitialPlayPeriod.Reset()
3017                 Выходит из ближайшего цикла или switch — break;
3021           Выходит из ближайшего цикла или switch — break;
3026   Иначе
3029     Вызывает PendingStartRequest.Reset()
```

<a id="sym-443279"></a>

## Electra::FAdaptiveStreamingPlayer::InternalHandlePendingFirstSegmentRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 3035 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalHandlePendingFirstSegmentRequest(const FTimeValue & CurrentTime)
```

AST · строки 3035–3155

```
3038 Если (PendingFirstSegmentRequest.IsValid())
3040   Вызывает check(StreamReaderHandler)
3041   Если (StreamReaderHandler)
3044     Объявляет — TSharedPtrTS<FBufferSourceInfo> BufferSourceInfoVid = CurrentPlayPeriodVideo.IsValid() ? CurrentPlayPeriodVideo->GetSelectedStreamBufferSourceInfo(EStreamType::Video) : nullptr;
3045     Объявляет — TSharedPtrTS<FBufferSourceInfo> BufferSourceInfoAud = CurrentPlayPeriodAudio.IsValid() ? CurrentPlayPeriodAudio->GetSelectedStreamBufferSourceInfo(EStreamType::Audio) : nullptr;
3046     Объявляет — TSharedPtrTS<FBufferSourceInfo> BufferSourceInfoTxt = CurrentPlayPeriodText.IsValid() ? CurrentPlayPeriodText->GetSelectedStreamBufferSourceInfo(EStreamType::Subtitle) : nullptr;
3048     Объявляет — TSharedPtrTS<FStreamDataBuffers> NewReceiveBuffers = MakeSharedTS<FStreamDataBuffers>();
3049     Записывает в NewReceiveBuffers->VidBuffer значение MakeSharedTS<FMultiTrackAccessUnitBuffer>(EStreamType::Video)
3050     Записывает в NewReceiveBuffers->AudBuffer значение MakeSharedTS<FMultiTrackAccessUnitBuffer>(EStreamType::Audio)
3051     Записывает в NewReceiveBuffers->TxtBuffer значение MakeSharedTS<FMultiTrackAccessUnitBuffer>(EStreamType::Subtitle)
3054     Если (StreamReaderHandler && StreamReaderHandler->LoadsMultiplexedTracksSequentially())
3056       Вызывает NewReceiveBuffers->VidBuffer->SetParallelTrackMode()
3057       Вызывает NewReceiveBuffers->AudBuffer->SetParallelTrackMode()
3058       Вызывает NewReceiveBuffers->TxtBuffer->SetParallelTrackMode()
3060     Вызывает NewReceiveBuffers->VidBuffer->SelectTrackWhenAvailable(CurrentPlaybackSequenceID[StreamTypeToArrayIndex(EStreamType::Video)], BufferSourceInfoVid)
3061     Вызывает NewReceiveBuffers->AudBuffer->SelectTrackWhenAvailable(CurrentPlaybackSequenceID[StreamTypeToArrayIndex(EStreamType::Audio)], BufferSourceInfoAud)
3062     Вызывает NewReceiveBuffers->TxtBuffer->SelectTrackWhenAvailable(CurrentPlaybackSequenceID[StreamTypeToArrayIndex(EStreamType::Subtitle)], BufferSourceInfoTxt)
3064     Если (!BufferSourceInfoVid.IsValid())
3066       Вызывает NewReceiveBuffers->VidBuffer->SetEndOfTrackAll()
3068     Если (!BufferSourceInfoAud.IsValid())
3070       Вызывает NewReceiveBuffers->AudBuffer->SetEndOfTrackAll()
3072     Если (!BufferSourceInfoTxt.IsValid())
3074       Вызывает NewReceiveBuffers->TxtBuffer->SetEndOfTrackAll()
3078     Вызывает DataBuffersCriticalSection.Lock()
3079     Вызывает NextDataBuffers.Emplace(NewReceiveBuffers)
3081     Записывает в CurrentDataReceiveBuffers значение MoveTemp(NewReceiveBuffers)
3082     Вызывает DataBuffersCriticalSection.Unlock()
3084     Если (!bFirstSegmentRequestIsForLooping)
3086       Объявляет — FTimeValue CurrentPlayPos = PlaybackState.GetPlayPosition();
3087       Объявляет — FTimeValue NewPlayPos = PendingFirstSegmentRequest->GetFirstPTS();
3090       Если (NewPlayPos < FTimeValue::GetZero())
3092         Вызывает NewPlayPos.SetToZero()
3094       Вызывает PlaybackState.SetPlayPosition(NewPlayPos)
3095       Если (CurrentState == EPlayerState::eState_Seeking)
3099         Объявляет — FInternalLoopState LoopStateNow;
3100         Вызывает PlaybackState.GetLoopState(LoopStateNow)
3101         Записывает в CurrentLoopState.Count значение LoopStateNow.Count
3103       Вызывает PlaybackState.SetLoopState(CurrentLoopState)
3105       Вызывает check(CurrentState == EPlayerState::eState_Buffering || CurrentState == EPlayerState::eState_Rebuffering || CurrentState == EPlayerState::eState_Seeking)
3106       Если (CurrentState == EPlayerState::eState_Seeking)
3108         Вызывает DispatchEvent(FMetricEvent::ReportJumpInPlayPosition(NewPlayPos, CurrentPlayPos, Metrics::ETimeJumpReason::UserSeek))
3111       Вызывает RenderClock->SetCurrentTime(IMediaRenderClock::ERendererType::Audio, NewPlayPos)
3112       Вызывает RenderClock->SetCurrentTime(IMediaRenderClock::ERendererType::Video, NewPlayPos)
3114       Вызывает PlaybackState.SetIsBuffering(true)
3115       Вызывает PlaybackState.SetIsSeeking(true)
3118       Вызывает DispatchBufferingEvent(true, CurrentState)
3121       Записывает в LastBufferingState значение CurrentState
3124       Записывает в CurrentState значение EPlayerState::eState_Buffering
3126     Иначе
3128       Вызывает PostLog(Facility::EFacility::Player, IInfoLog::ELevel::Verbose, FString::Printf(TEXT("Enqueuing stream loop start request.")))
3130       Записывает в CurrentLoopState.To значение PendingFirstSegmentRequest->GetFirstPTS()
3131       Вызывает NextLoopStates.Enqueue(CurrentLoopState)
3136     Объявляет — TArray<TSharedPtrTS<IStreamSegment>> AlreadyEndedStreams;
3137     Вызывает PendingFirstSegmentRequest->GetEndedStreams(AlreadyEndedStreams)
3138     Цикл — for(int32 i=0; i<AlreadyEndedStreams.Num(); ++i)
3140       Вызывает CompletedSegmentRequests.Add(AlreadyEndedStreams[i]->GetType(), AlreadyEndedStreams[i])
3145     Объявляет — TArray<TSharedPtrTS<IStreamSegment>> RequestedStreams;
3146     Вызывает PendingFirstSegmentRequest->GetRequestedStreams(RequestedStreams)
3147     Перебор — for(auto &RequestedStream : RequestedStreams)
3149       Вызывает ReadyWaitingSegmentRequests->Enqueue(RequestedStream)
3152   Вызывает PendingFirstSegmentRequest.Reset()
3153   Записывает в bStreamingHasStarted значение true
```

<a id="sym-443280"></a>

## Electra::FAdaptiveStreamingPlayer::InternalHandleCompletedSegmentRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 3158 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalHandleCompletedSegmentRequests(const FTimeValue & CurrentTime)
```

AST · строки 3158–3221

```
3161 Если (CompletedSegmentRequests.Num())
3163   Объявляет — bool bAllAtEOS = true;
3165   Объявляет — auto CheckStreamTypeEOS = [this](bool& bInOutAllEOS, EStreamType InStreamType) -> void { TSharedPtrTS<FMultiTrackAccessUnitBuffer> RcvBuffer = GetCurrentReceiveStreamBuffer(InStreamType); if (IsExpectedToStreamNow(InStreamType)) { if (!CompletedSegmentRequests.Contains(InStreamType)) { bInOutAllEOS = false; } else if (RcvBuffer.IsValid()) { RcvBuffer->SetEndOfTrackAll(); RcvBuffer->PushEndOfDataAll(); } } else if (RcvBuffer.IsValid()) { RcvBuffer->SetEndOfTrackAll(); RcvBuffer->PushEndOfDataAll(); } };
3187   Вызывает CheckStreamTypeEOS(bAllAtEOS, EStreamType::Video)
3188   Вызывает CheckStreamTypeEOS(bAllAtEOS, EStreamType::Audio)
3189   Вызывает CheckStreamTypeEOS(bAllAtEOS, EStreamType::Subtitle)
3191   Если (bAllAtEOS)
3194     Объявляет — TMultiMap<EStreamType, TSharedPtrTS<IStreamSegment>> LocalFinishedRequests(MoveTemp(CompletedSegmentRequests));
3197     Если (CurrentLoopParam.bEnableLooping)
3199       Если (Manifest.IsValid())
3202         Вызывает Manifest->PrepareForLooping(1)
3204         Объявляет — FTimeRange Seekable = Manifest->GetSeekableTimeRange();
3206         Записывает в PendingStartRequest значение MakeSharedTS<FPendingStartRequest>()
3209         Записывает в PendingStartRequest->SearchType значение IManifest::ESearchType::Closest
3210         Записывает в PendingStartRequest->StartAt.Time значение Seekable.Start
3211         Вызывает SetPlaystartOptions(PendingStartRequest->StartAt.Options)
3212         Записывает в PendingStartRequest->StartType значение FPendingStartRequest::EStartType::LoopPoint
3214         Операция — ++CurrentLoopState.Count
3215         Записывает в CurrentLoopState.To значение ClampTimeToCurrentRange(Seekable.Start, true, false)
3216         Записывает в CurrentLoopState.From значение ClampTimeToCurrentRange(FTimeValue::GetPositiveInfinity(), false, true)
```

<a id="sym-443281"></a>

## Electra::FAdaptiveStreamingPlayer::InternalHandleCompletedSegmentRequests::__anoned8bf1900302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 3166 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalHandleCompletedSegmentRequests::__anoned8bf1900302(bool& bInOutAllEOS, EStreamType InStreamType)
```

Лямбда AST · строки 3166–3185

```
3165 Захват лямбды — [this]
3167 Объявляет — TSharedPtrTS<FMultiTrackAccessUnitBuffer> RcvBuffer = GetCurrentReceiveStreamBuffer(InStreamType);
3168 Если (IsExpectedToStreamNow(InStreamType))
3170   Если (!CompletedSegmentRequests.Contains(InStreamType))
3172     Записывает в bInOutAllEOS значение false
3174   Иначе
3174     Если (RcvBuffer.IsValid())
3176       Вызывает RcvBuffer->SetEndOfTrackAll()
3177       Вызывает RcvBuffer->PushEndOfDataAll()
3180 Иначе
3180   Если (RcvBuffer.IsValid())
3182     Вызывает RcvBuffer->SetEndOfTrackAll()
3183     Вызывает RcvBuffer->PushEndOfDataAll()
```

<a id="sym-443282"></a>

## Electra::FAdaptiveStreamingPlayer::RequestNewPeriodStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 3224 · function

```
void Electra::FAdaptiveStreamingPlayer::RequestNewPeriodStreams(EStreamType InType,FPendingSegmentRequest & InOutCurrentRequest)
```

AST · строки 3224–3263

```
3228 Если (!InOutCurrentRequest.bDidRequestNewPeriodStreams)
3230   Записывает в InOutCurrentRequest.bDidRequestNewPeriodStreams значение true
3232   Объявляет — auto RequestIfNeeded = [this, &InOutCurrentRequest](EStreamType InStreamType) { if (!IsExpectedToStreamNow(InStreamType)) { FPendingSegmentRequest NextReq; NextReq.Period = InOutCurrentRequest.Period; NextReq.StreamType = InStreamType; NextReq.StartoverPosition.Time = InOutCurrentRequest.Period->GetMediaAsset()->GetTimeRange().Start; SetPlaystartOptions(NextReq.StartoverPosition.Options); NextReq.bStartOver = true; NextReq.bDidRequestNewPeriodStreams = true; NextPendingSegmentRequests->Enqueue(MoveTemp(NextReq)); } };
3247   Если (InType == EStreamType::Video)
3249     Вызывает RequestIfNeeded(EStreamType::Audio)
3250     Вызывает RequestIfNeeded(EStreamType::Subtitle)
3252   Иначе
3252     Если (InType == EStreamType::Audio)
3254       Вызывает RequestIfNeeded(EStreamType::Video)
3255       Вызывает RequestIfNeeded(EStreamType::Subtitle)
3257     Иначе
3257       Если (InType == EStreamType::Subtitle)
3259         Вызывает RequestIfNeeded(EStreamType::Video)
3260         Вызывает RequestIfNeeded(EStreamType::Audio)
```

<a id="sym-443283"></a>

## Electra::FAdaptiveStreamingPlayer::RequestNewPeriodStreams::__anoned8bf1900402

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 3233 · function

```
Electra::FAdaptiveStreamingPlayer::RequestNewPeriodStreams::__anoned8bf1900402(EStreamType InStreamType)
```

Лямбда AST · строки 3233–3245

```
3232 Захват лямбды — [this, &InOutCurrentRequest]
3234 Если (!IsExpectedToStreamNow(InStreamType))
3236   Объявляет — FPendingSegmentRequest NextReq;
3237   Записывает в NextReq.Period значение InOutCurrentRequest.Period
3238   Записывает в NextReq.StreamType значение InStreamType
3239   Записывает в NextReq.StartoverPosition.Time значение InOutCurrentRequest.Period->GetMediaAsset()->GetTimeRange().Start
3240   Вызывает SetPlaystartOptions(NextReq.StartoverPosition.Options)
3241   Записывает в NextReq.bStartOver значение true
3242   Записывает в NextReq.bDidRequestNewPeriodStreams значение true
3243   Вызывает NextPendingSegmentRequests->Enqueue(MoveTemp(NextReq))
```

<a id="sym-443284"></a>

## Electra::FAdaptiveStreamingPlayer::HandlePendingMediaSegmentRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 3270 · function

```
void Electra::FAdaptiveStreamingPlayer::HandlePendingMediaSegmentRequests()
```

AST · строки 3270–3661

```
3272 Если (CurrentState == EPlayerState::eState_Error)
3274   Завершает вызов без значения
3277 Объявляет — FTimeValue UTCNow = GetSynchronizedUTCTime()->GetTime();
3278 Объявляет — FTimeValue CurrentTime = MEDIAutcTime::Current();
3279 Вызывает InternalHandlePendingStartRequest(CurrentTime)
3280 Вызывает InternalHandlePendingFirstSegmentRequest(CurrentTime)
3281 Вызывает InternalHandleSegmentTrackChanges(CurrentTime)
3283 Объявляет — FTimeValue CurrentPlaybackPos = GetPlayPosition();
3286 Объявляет — TUniqueObj<TQueue<FPendingSegmentRequest>> pendingRequests;
3287 Вызывает Swap(pendingRequests, NextPendingSegmentRequests)
3288 Цикл с условием — while(!pendingRequests->IsEmpty())
3290   Объявляет — FPendingSegmentRequest FinishedReq;
3291   Вызывает pendingRequests->Dequeue(FinishedReq)
3293   Объявляет — TSharedPtrTS<IManifest::IPlayPeriod> SegmentPlayPeriod;
3295   Объявляет — EStreamType StreamType = FinishedReq.StreamType != EStreamType::Unsupported ? FinishedReq.StreamType : FinishedReq.Request.IsValid() ? FinishedReq.Request->GetType() : EStreamType::Unsupported;
3296   Выбор ветви — switch(StreamType)
3298     Ветка default
3300       Выходит из ближайшего цикла или switch — break;
3302     Ветка EStreamType::Video
3304       Записывает в SegmentPlayPeriod значение CurrentPlayPeriodVideo
3305       Выходит из ближайшего цикла или switch — break;
3307     Ветка EStreamType::Audio
3309       Записывает в SegmentPlayPeriod значение CurrentPlayPeriodAudio
3310       Выходит из ближайшего цикла или switch — break;
3312     Ветка EStreamType::Subtitle
3314       Записывает в SegmentPlayPeriod значение CurrentPlayPeriodText
3315       Выходит из ближайшего цикла или switch — break;
3320   Если (FinishedReq.AtTime.IsValid() && FinishedReq.AtTime > CurrentTime)
3322     Вызывает NextPendingSegmentRequests->Enqueue(MoveTemp(FinishedReq))
3324   Иначе
3324     Если (SegmentPlayPeriod.IsValid())
3327       Если ((FinishedReq.bStartOver || FinishedReq.bPlayPosAutoReselect) && !FinishedReq.Period.IsValid())
3330         Объявляет — TSharedPtrTS<IManifest::IPlayPeriod> StartoverPeriod;
3331         Объявляет — IManifest::FResult PeriodResult = Manifest->FindPlayPeriod(StartoverPeriod, FinishedReq.StartoverPosition, IManifest::ESearchType::After);
3333         Если (PeriodResult.GetType() == IManifest::FResult::EType::Found)
3335           Записывает в FinishedReq.Period значение MoveTemp(StartoverPeriod)
3337         Иначе
3337           Если (PeriodResult.GetType() == IManifest::FResult::EType::PastEOS)
3340             Переходит к следующей итерации — continue;
3342           Иначе
3344             Объявляет — FErrorDetail err;
3345             Вызывает err.SetFacility(Facility::EFacility::Player)
3346             Вызывает err.SetMessage(TEXT("Could not locate startover period for track switch"))
3347             Вызывает err.SetCode(INTERR_COULD_NOT_LOCATE_START_PERIOD)
3348             Вызывает PostError(err)
3349             Выходит из ближайшего цикла или switch — break;
3354       Если (FinishedReq.Period.IsValid())
3356         Объявляет — IManifest::IPlayPeriod::EReadyState PeriodState = FinishedReq.Period->GetReadyState();
3357         Если (PeriodState == IManifest::IPlayPeriod::EReadyState::NotLoaded)
3359           Вызывает FinishedReq.Period->SetStreamPreferences(EStreamType::Video, StreamSelectionAttributesVid)
3360           Вызывает FinishedReq.Period->SetStreamPreferences(EStreamType::Audio, StreamSelectionAttributesAud)
3361           Вызывает FinishedReq.Period->SetStreamPreferences(EStreamType::Subtitle, StreamSelectionAttributesTxt)
3362           Вызывает FinishedReq.Period->Load()
3363           Вызывает NextPendingSegmentRequests->Enqueue(MoveTemp(FinishedReq))
3364           Переходит к следующей итерации — continue;
3366         Иначе
3366           Если (PeriodState == IManifest::IPlayPeriod::EReadyState::Loading)
3368             Вызывает NextPendingSegmentRequests->Enqueue(MoveTemp(FinishedReq))
3369             Переходит к следующей итерации — continue;
3371           Иначе
3371             Если (PeriodState == IManifest::IPlayPeriod::EReadyState::Loaded)
3374               Вызывает PlayerOptions.Set(OptionKeyCurrentAvgStartingVideoBitrate, FVariantValue(StreamSelector->GetAverageBandwidth()))
3375               Вызывает FinishedReq.Period->PrepareForPlay()
3376               Вызывает NextPendingSegmentRequests->Enqueue(MoveTemp(FinishedReq))
3377               Переходит к следующей итерации — continue;
3379             Иначе
3379               Если (PeriodState == IManifest::IPlayPeriod::EReadyState::Preparing)
3381                 Вызывает NextPendingSegmentRequests->Enqueue(MoveTemp(FinishedReq))
3382                 Переходит к следующей итерации — continue;
3384               Иначе
3384                 Если (PeriodState == IManifest::IPlayPeriod::EReadyState::IsReady)
3386                   Вызывает RequestNewPeriodStreams(StreamType, FinishedReq)
3388                   Объявляет — TSharedPtrTS<FMultiTrackAccessUnitBuffer> StreamRcvBuffer = GetCurrentReceiveStreamBuffer(StreamType);
3389                   Если (StreamType == EStreamType::Video)
3391                     Записывает в SegmentPlayPeriod значение FinishedReq.Period
3392                     Записывает в CurrentPlayPeriodVideo значение FinishedReq.Period
3393                     Вызывает StreamSelector->SetCurrentPlaybackPeriod(EStreamType::Video, CurrentPlayPeriodVideo)
3394                     Вызывает UpdateStreamResolutionLimit()
3396                   Иначе
3396                     Если (StreamType == EStreamType::Audio)
3398                       Записывает в SegmentPlayPeriod значение FinishedReq.Period
3399                       Записывает в CurrentPlayPeriodAudio значение FinishedReq.Period
3400                       Вызывает StreamSelector->SetCurrentPlaybackPeriod(EStreamType::Audio, CurrentPlayPeriodAudio)
3402                     Иначе
3402                       Если (StreamType == EStreamType::Subtitle)
3404                         Записывает в SegmentPlayPeriod значение FinishedReq.Period
3405                         Записывает в CurrentPlayPeriodText значение FinishedReq.Period
3410                   Если (!FinishedReq.bStartOver || FinishedReq.bPlayPosAutoReselect)
3412                     Вызывает AddUpcomingPeriod(SegmentPlayPeriod)
3414                   Вызывает UpdatePeriodStreamBufferSourceInfo(SegmentPlayPeriod, StreamType, SegmentPlayPeriod->GetSelectedStreamBufferSourceInfo(StreamType))
3419       Объявляет — FTimeValue ActionDelay(FTimeValue::GetZero());
3420       Объявляет — IAdaptiveStreamSelector::ESegmentAction Action = StreamSelector->SelectSuitableStreams(ActionDelay, FinishedReq.Request);
3421       Если (Action == IAdaptiveStreamSelector::ESegmentAction::Fail)
3423         Объявляет — FErrorDetail err;
3424         Вызывает err.SetFacility(Facility::EFacility::Player)
3425         Вызывает err.SetMessage(TEXT("All streams have failed. There is nothing to play any more."))
3426         Вызывает err.SetCode(INTERR_ALL_STREAMS_HAVE_FAILED)
3427         Вызывает PostError(err)
3428         Выходит из ближайшего цикла или switch — break;
3431       Объявляет — TSharedPtrTS<IStreamSegment> NextSegment;
3432       Объявляет — IManifest::FResult Result;
3433       Если (!FinishedReq.bStartOver && !FinishedReq.bPlayPosAutoReselect)
3435         Объявляет — FPlayStartOptions Options;
3436         Вызывает SetPlaystartOptions(Options)
3437         Если (Action == IAdaptiveStreamSelector::ESegmentAction::FetchNext)
3439           Записывает в Result значение SegmentPlayPeriod->GetNextSegment(NextSegment, FinishedReq.Request, Options)
3441         Иначе
3441           Если (Action == IAdaptiveStreamSelector::ESegmentAction::Retry || Action == IAdaptiveStreamSelector::ESegmentAction::Fill)
3443             Записывает в Result значение SegmentPlayPeriod->GetRetrySegment(NextSegment, FinishedReq.Request, Options, Action == IAdaptiveStreamSelector::ESegmentAction::Fill)
3446       Иначе
3448         Записывает в Result значение SegmentPlayPeriod->GetContinuationSegment(NextSegment, StreamType, CurrentPlaybackSequenceState, FinishedReq.StartoverPosition, IManifest::ESearchType::After)
3450       Выбор ветви — switch(Result.GetType())
3452         Ветка IManifest::FResult::EType::TryAgainLater
3454           Записывает в FinishedReq.AtTime значение Result.GetRetryAgainAtTime()
3455           Вызывает NextPendingSegmentRequests->Enqueue(MoveTemp(FinishedReq))
3456           Выходит из ближайшего цикла или switch — break;
3458         Ветка IManifest::FResult::EType::Found
3461           Если (FinishedReq.bStartOver)
3464             Объявляет — TSharedPtrTS<FBufferSourceInfo> BufferSourceInfo = SegmentPlayPeriod->GetSelectedStreamBufferSourceInfo(StreamType);
3465             Если (BufferSourceInfo.IsValid())
3467               Объявляет — TSharedPtrTS<FMultiTrackAccessUnitBuffer> StreamRcvBuffer = GetCurrentReceiveStreamBuffer(StreamType);
3468               Если (StreamRcvBuffer.IsValid())
3470                 Вызывает StreamRcvBuffer->SelectTrackWhenAvailable(CurrentPlaybackSequenceID[StreamTypeToArrayIndex(StreamType)], BufferSourceInfo)
3472               Выбор ветви — switch(StreamType)
3474                 Ветка EStreamType::Video
3476                   Вызывает SelectedStreamAttributesVid.UpdateWith(BufferSourceInfo->Kind, BufferSourceInfo->LanguageTag, BufferSourceInfo->Codec, BufferSourceInfo->HardIndex)
3477                   Если (Manifest->OrderOfTracksCanChangeDynamically())
3479                     Вызывает StreamSelectionAttributesVid.ClearOverrideIndex()
3481                   Выходит из ближайшего цикла или switch — break;
3483                 Ветка EStreamType::Audio
3485                   Вызывает SelectedStreamAttributesAud.UpdateWith(BufferSourceInfo->Kind, BufferSourceInfo->LanguageTag, BufferSourceInfo->Codec, BufferSourceInfo->HardIndex)
3486                   Если (Manifest->OrderOfTracksCanChangeDynamically())
3488                     Вызывает StreamSelectionAttributesAud.ClearOverrideIndex()
3490                   Выходит из ближайшего цикла или switch — break;
3492                 Ветка EStreamType::Subtitle
3494                   Вызывает SelectedStreamAttributesTxt.UpdateWith(BufferSourceInfo->Kind, BufferSourceInfo->LanguageTag, BufferSourceInfo->Codec, BufferSourceInfo->HardIndex)
3495                   Если (Manifest->OrderOfTracksCanChangeDynamically())
3497                     Вызывает StreamSelectionAttributesTxt.ClearOverrideIndex()
3499                   Выходит из ближайшего цикла или switch — break;
3501                 Ветка default
3503                   Выходит из ближайшего цикла или switch — break;
3507             Вызывает UpdatePeriodStreamBufferSourceInfo(SegmentPlayPeriod, StreamType, BufferSourceInfo)
3510           Вызывает NextSegment->SetExecutionDelay(UTCNow, ActionDelay)
3511           Вызывает ReadyWaitingSegmentRequests->Enqueue(NextSegment)
3512           Выходит из ближайшего цикла или switch — break;
3514         Ветка IManifest::FResult::EType::PastEOS
3516           Объявляет — TSharedPtrTS<IManifest::IPlayPeriod> NextPeriod;
3517           Объявляет — IManifest::FResult NextPeriodResult = Manifest->FindNextPlayPeriod(NextPeriod, FinishedReq.Request);
3518           Выбор ветви — switch(NextPeriodResult.GetType())
3520             Ветка IManifest::FResult::EType::TryAgainLater
3523               Записывает в FinishedReq.AtTime значение Result.GetRetryAgainAtTime()
3524               Вызывает NextPendingSegmentRequests->Enqueue(MoveTemp(FinishedReq))
3525               Выходит из ближайшего цикла или switch — break;
3527             Ветка IManifest::FResult::EType::Found
3530               Записывает в FinishedReq.Period значение NextPeriod
3531               Вызывает NextPendingSegmentRequests->Enqueue(MoveTemp(FinishedReq))
3532               Выходит из ближайшего цикла или switch — break;
3534             Ветка IManifest::FResult::EType::PastEOS
3535             Ветка IManifest::FResult::EType::NotFound
3536             Ветка IManifest::FResult::EType::BeforeStart
3537             Ветка IManifest::FResult::EType::NotLoaded
3538             Ветка IManifest::FResult::EType::Error
3545               Если (FinishedReq.Request.IsValid())
3547                 Объявляет — TArray<TSharedPtrTS<IStreamSegment>> DependentStreams;
3548                 Вызывает FinishedReq.Request->GetDependentStreams(DependentStreams)
3549                 Цикл — for(int32 i=0; i<DependentStreams.Num(); ++i)
3551                   Вызывает CompletedSegmentRequests.Add(DependentStreams[i]->GetType(), FinishedReq.Request)
3555               Вызывает CompletedSegmentRequests.Add(StreamType, FinishedReq.Request)
3556               Выходит из ближайшего цикла или switch — break;
3559           Выходит из ближайшего цикла или switch — break;
3561         Ветка IManifest::FResult::EType::NotFound
3564           Объявляет — TSharedPtrTS<ITimelineMediaAsset> ThisPeriod = SegmentPlayPeriod->GetMediaAsset();
3565           Если (ThisPeriod.IsValid())
3567             Вызывает UpdatePeriodStreamBufferSourceInfo(SegmentPlayPeriod, StreamType, TSharedPtrTS<FBufferSourceInfo>())
3568             Объявляет — TSharedPtrTS<FMultiTrackAccessUnitBuffer> RcvBuffer = GetCurrentReceiveStreamBuffer(StreamType);
3569             Если (RcvBuffer.IsValid())
3571               Вызывает RcvBuffer->SetEndOfTrackAll()
3574           Выходит из ближайшего цикла или switch — break;
3576         Ветка IManifest::FResult::EType::BeforeStart
3577         Ветка IManifest::FResult::EType::NotLoaded
3578         Ветка IManifest::FResult::EType::Error
3579         Ветка default
3582           Объявляет — FErrorDetail err;
3583           Вызывает err.SetFacility(Facility::EFacility::Player)
3584           Вызывает err.SetMessage(FString::Printf(TEXT("Could not locate next segment (%s)"), *Result.GetErrorDetail().GetMessage()))
3585           Вызывает err.SetCode(INTERR_FRAGMENT_NOT_AVAILABLE)
3586           Вызывает PostError(err)
3587           Выходит из ближайшего цикла или switch — break;
3595 Объявляет — TUniqueObj<TQueue<TSharedPtrTS<IStreamSegment>>> readyRequests;
3596 Вызывает Swap(readyRequests, ReadyWaitingSegmentRequests)
3597 Цикл с условием — while(!readyRequests->IsEmpty())
3599   Объявляет — TSharedPtrTS<IStreamSegment> ReadyReq;
3600   Вызывает readyRequests->Dequeue(ReadyReq)
3602   Объявляет — bool bExecuteNow = true;
3603   Объявляет — bool bSkipOver = false;
3606   Объявляет — FTimeValue When = ReadyReq->GetExecuteAtUTCTime();
3607   Если (When.IsValid() && When > UTCNow)
3609     Записывает в bExecuteNow значение false
3614   Если (ReadyReq->GetType() == EStreamType::Subtitle)
3618     Объявляет — FTimeValue NextPTS = ReadyReq->GetFirstPTS();
3619     Если (CurrentPlaybackPos.IsValid() && NextPTS.IsValid())
3621       Объявляет — const FTimeValue AdvanceFetchThreshold(FTimeValue::MillisecondsToHNS(1000 * 20));
3622       Если (NextPTS.GetSequenceIndex() != CurrentPlaybackPos.GetSequenceIndex() || (CurrentPlaybackPos + AdvanceFetchThreshold) < NextPTS)
3624         Записывает в bExecuteNow значение false
3628     Записывает в bSkipOver значение SelectedStreamAttributesTxt.IsDeselected()
3631   Если (bExecuteNow)
3633     Если (!bSkipOver)
3635       Объявляет — IStreamReader::EAddResult ReqResult = StreamReaderHandler->AddRequest(CurrentPlaybackSequenceID[StreamTypeToArrayIndex(ReadyReq->GetType())], ReadyReq);
3636       Если (ReqResult != IStreamReader::EAddResult::Added)
3638         Объявляет — FErrorDetail err;
3639         Вызывает err.SetFacility(Facility::EFacility::Player)
3640         Вызывает err.SetMessage(TEXT("Failed to add stream segment request to reader"))
3641         Вызывает err.SetCode(INTERR_FRAGMENT_READER_REQUEST)
3642         Вызывает PostError(err)
3643         Выходит из ближайшего цикла или switch — break;
3646     Иначе
3649       Объявляет — FPendingSegmentRequest NextReq;
3650       Записывает в NextReq.Request значение ReadyReq
3651       Вызывает NextPendingSegmentRequests->Enqueue(MoveTemp(NextReq))
3654   Иначе
3656     Вызывает ReadyWaitingSegmentRequests->Enqueue(ReadyReq)
3660 Вызывает InternalHandleCompletedSegmentRequests(CurrentTime)
```

<a id="sym-443285"></a>

## Electra::FAdaptiveStreamingPlayer::CancelPendingMediaSegmentRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 3663 · function

```
void Electra::FAdaptiveStreamingPlayer::CancelPendingMediaSegmentRequests(EStreamType StreamType)
```

AST · строки 3663–3693

```
3665 Если (StreamReaderHandler)
3667   Вызывает StreamReaderHandler->CancelRequest(StreamType, true)
3670 Объявляет — TUniqueObj<TQueue<TSharedPtrTS<IStreamSegment>>> readyRequests;
3671 Вызывает Swap(readyRequests, ReadyWaitingSegmentRequests)
3672 Цикл с условием — while(!readyRequests->IsEmpty())
3674   Объявляет — TSharedPtrTS<IStreamSegment> ReadyReq;
3675   Вызывает readyRequests->Dequeue(ReadyReq)
3676   Если (ReadyReq->GetType() != StreamType)
3678     Вызывает ReadyWaitingSegmentRequests->Enqueue(ReadyReq)
3682 Объявляет — TUniqueObj<TQueue<FPendingSegmentRequest>> pendingRequests;
3683 Вызывает Swap(pendingRequests, NextPendingSegmentRequests)
3684 Цикл с условием — while(!pendingRequests->IsEmpty())
3686   Объявляет — FPendingSegmentRequest PendingReq;
3687   Вызывает pendingRequests->Dequeue(PendingReq)
3688   Если (PendingReq.StreamType != StreamType)
3690     Вызывает NextPendingSegmentRequests->Enqueue(PendingReq)
```

<a id="sym-443286"></a>

## Electra::FAdaptiveStreamingPlayer::InternalDeselectStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 3696 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalDeselectStream(EStreamType StreamType)
```

AST · строки 3696–3728

```
3698 Выбор ветви — switch(StreamType)
3700   Ветка EStreamType::Video
3702     Записывает в bIsVideoDeselected значение true
3703     Вызывает SelectedStreamAttributesVid.Deselect()
3704     Вызывает VideoDecoder.Flush()
3705     Вызывает VideoOutput.Flush(false)
3706     Выходит из ближайшего цикла или switch — break;
3708   Ветка EStreamType::Audio
3710     Записывает в bIsAudioDeselected значение true
3711     Вызывает SelectedStreamAttributesAud.Deselect()
3712     Вызывает AudioDecoder.Flush()
3713     Вызывает AudioOutput.Flush()
3714     Выходит из ближайшего цикла или switch — break;
3716   Ветка EStreamType::Subtitle
3718     Записывает в bIsTextDeselected значение true
3719     Вызывает SelectedStreamAttributesTxt.Deselect()
3720     Вызывает SubtitleDecoder.Flush()
3721     Выходит из ближайшего цикла или switch — break;
3723   Ветка default
3725     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-443287"></a>

## Electra::FAdaptiveStreamingPlayer::InternalStartoverAtCurrentPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 3730 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalStartoverAtCurrentPosition()
```

AST · строки 3730–3750

```
3734 Объявляет — FScopeLock lock(&SeekVars.Lock);
3736 Если (SeekVars.PendingRequest.IsSet())
3739   Вызывает SeekVars.ActiveRequest.Reset()
3740   Завершает вызов без значения
3743 Объявляет — FSeekParam NewPosition;
3744 Записывает в NewPosition.Time значение PlaybackState.GetPlayPosition()
3745 Вызывает InternalStop(PlayerConfig.bHoldLastFrameDuringSeek)
3746 Записывает в CurrentState значение EPlayerState::eState_Seeking
3748 Вызывает PlaybackState.GetLoopState(CurrentLoopState)
3749 Вызывает InternalStartAt(NewPosition, nullptr)
```

<a id="sym-443288"></a>

## Electra::FAdaptiveStreamingPlayer::InternalStartoverAtLiveEdge

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 3752 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalStartoverAtLiveEdge()
```

AST · строки 3752–3759

```
3754 Объявляет — FSeekParam NewPosition;
3755 Вызывает InternalStop(PlayerConfig.bHoldLastFrameDuringSeek)
3756 Записывает в CurrentState значение EPlayerState::eState_Seeking
3757 Вызывает PlaybackState.GetLoopState(CurrentLoopState)
3758 Вызывает InternalStartAt(NewPosition, nullptr)
```

<a id="sym-443289"></a>

## Electra::FAdaptiveStreamingPlayer::InternalHandleSegmentTrackChanges

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 3762 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalHandleSegmentTrackChanges(const FTimeValue & CurrentTime)
```

AST · строки 3762–3870

```
3764 Объявляет — bool bChangeMade = false;
3765 Объявляет — bool bForceStartover = false;
3767 Если (Manifest.IsValid() && Manifest->SupportsMultipleTracksPerKind() && StreamReaderHandler)
3769   Если (StreamReaderHandler->LoadsMultiplexedTracksSequentially())
3771     Объявляет — auto HandleMultiplexedTrackSelection = [&bChangeMade, this](FStreamSelectionAttributes& OutSelectionAttributes, FInternalStreamSelectionAttributes& InOutSelectedAttributes, EStreamType InType, TSharedPtrTS<FStreamSelectionAttributes>& InPendingSelection, TSharedPtrTS<IManifest::IPlayPeriod> InCurrentPeriod) -> void { if (InPendingSelection.IsValid() && InCurrentPeriod.IsValid()) { IManifest::IPlayPeriod::ETrackChangeResult Result = InCurrentPeriod->ChangeTrackStreamPreference(InType, *InPendingSelection); TSharedPtrTS<FBufferSourceInfo> BufferSourceInfo = InCurrentPeriod->GetSelectedStreamBufferSourceInfo(InType); if (Result == IManifest::IPlayPeriod::ETrackChangeResult::Changed) { TSharedPtrTS<FMultiTrackAccessUnitBuffer> StreamRcvBuf = GetCurrentReceiveStreamBuffer(InType); if (StreamRcvBuf.IsValid()) { StreamRcvBuf->SelectTrackWhenAvailable(CurrentPlaybackSequenceID[StreamTypeToArrayIndex(InType)], BufferSourceInfo); } UpdatePeriodStreamBufferSourceInfo(InCurrentPeriod, InType, BufferSourceInfo); OutSelectionAttributes = *InPendingSelection; bChangeMade = true; } InOutSelectedAttributes.UpdateWith(BufferSourceInfo->Kind, BufferSourceInfo->LanguageTag, BufferSourceInfo->Codec, BufferSourceInfo->HardIndex); InOutSelectedAttributes.Select(); InPendingSelection.Reset(); } };
3795     Вызывает HandleMultiplexedTrackSelection(StreamSelectionAttributesVid, SelectedStreamAttributesVid, EStreamType::Video, PendingTrackSelectionVid, CurrentPlayPeriodVideo)
3796     Вызывает HandleMultiplexedTrackSelection(StreamSelectionAttributesAud, SelectedStreamAttributesAud, EStreamType::Audio, PendingTrackSelectionAud, CurrentPlayPeriodAudio)
3797     Вызывает HandleMultiplexedTrackSelection(StreamSelectionAttributesTxt, SelectedStreamAttributesTxt, EStreamType::Subtitle, PendingTrackSelectionTxt, CurrentPlayPeriodText)
3799   Иначе
3801     Если (PendingStartRequest.IsValid() || PendingFirstSegmentRequest.IsValid())
3803       Завершает вызов без значения
3806     Объявляет — auto HandleElementaryStreamTrackSelection = [&bChangeMade, &bForceStartover, this](FStreamSelectionAttributes& OutSelectionAttributes, FInternalStreamSelectionAttributes& InOutSelectedAttributes, EStreamType InType, TSharedPtrTS<FStreamSelectionAttributes>& InPendingSelection, TSharedPtrTS<IManifest::IPlayPeriod> InCurrentPeriod) -> void { if (InPendingSelection.IsValid() && InCurrentPeriod.IsValid()) { if (InOutSelectedAttributes.IsDeselected() || !InOutSelectedAttributes.IsCompatibleWith(*InPendingSelection)) { IManifest::IPlayPeriod::ETrackChangeResult TrackChangeResult = InCurrentPeriod->ChangeTrackStreamPreference(InType, *InPendingSelection); if (TrackChangeResult == IManifest::IPlayPeriod::ETrackChangeResult::NewPeriodNeeded) { // Make sure any finishing current requests will be ignored by increasing the sequence ID. ++CurrentPlaybackSequenceID[StreamTypeToArrayIndex(InType)]; // Cancel any ongoing segment download now. CancelPendingMediaSegmentRequests(InType); OutSelectionAttributes = *InPendingSelection; InOutSelectedAttributes.Select(); FPendingSegmentRequest NextReq; NextReq.bStartOver = true; NextReq.StartoverPosition.Time = PlaybackState.GetPlayPosition(); SetPlaystartOptions(NextReq.StartoverPosition.Options); NextReq.StreamType = InType; NextPendingSegmentRequests->Enqueue(MoveTemp(NextReq)); bChangeMade = true; } else if (TrackChangeResult == IManifest::IPlayPeriod::ETrackChangeResult::StartOver) { OutSelectionAttributes = *InPendingSelection; InOutSelectedAttributes.Select(); bChangeMade = true; bForceStartover = true; } } InOutSelectedAttributes.Select(); InPendingSelection.Reset(); } };
3846     Вызывает HandleElementaryStreamTrackSelection(StreamSelectionAttributesVid, SelectedStreamAttributesVid, EStreamType::Video, PendingTrackSelectionVid, CurrentPlayPeriodVideo)
3847     Вызывает HandleElementaryStreamTrackSelection(StreamSelectionAttributesAud, SelectedStreamAttributesAud, EStreamType::Audio, PendingTrackSelectionAud, CurrentPlayPeriodAudio)
3848     Вызывает HandleElementaryStreamTrackSelection(StreamSelectionAttributesTxt, SelectedStreamAttributesTxt, EStreamType::Subtitle, PendingTrackSelectionTxt, CurrentPlayPeriodText)
3851 Иначе
3853   Вызывает PendingTrackSelectionVid.Reset()
3854   Вызывает PendingTrackSelectionAud.Reset()
3855   Вызывает PendingTrackSelectionTxt.Reset()
3860 Если (bChangeMade)
3862   Вызывает DataBuffersCriticalSection.Lock()
3863   Объявляет — bool bNeedStartover = bForceStartover || (ActiveDataOutputBuffers.IsValid() && NextDataBuffers.Num() > 0) || NextDataBuffers.Num() > 1;
3864   Вызывает DataBuffersCriticalSection.Unlock()
3865   Если (bNeedStartover)
3867     Вызывает InternalStartoverAtCurrentPosition()
```

<a id="sym-443290"></a>

## Electra::FAdaptiveStreamingPlayer::InternalHandleSegmentTrackChanges::__anoned8bf1900502

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 3773 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalHandleSegmentTrackChanges::__anoned8bf1900502(FStreamSelectionAttributes& OutSelectionAttributes, FInternalStreamSelectionAttributes& InOutSelectedAttributes, EStreamType InType, TSharedPtrTS<FStreamSelectionAttributes>& InPendingSelection, TSharedPtrTS<IManifest::IPlayPeriod> InCurrentPeriod)
```

Лямбда AST · строки 3773–3793

```
3771 Захват лямбды — [&bChangeMade, this]
3774 Если (InPendingSelection.IsValid() && InCurrentPeriod.IsValid())
3776   Объявляет — IManifest::IPlayPeriod::ETrackChangeResult Result = InCurrentPeriod->ChangeTrackStreamPreference(InType, *InPendingSelection);
3777   Объявляет — TSharedPtrTS<FBufferSourceInfo> BufferSourceInfo = InCurrentPeriod->GetSelectedStreamBufferSourceInfo(InType);
3778   Если (Result == IManifest::IPlayPeriod::ETrackChangeResult::Changed)
3780     Объявляет — TSharedPtrTS<FMultiTrackAccessUnitBuffer> StreamRcvBuf = GetCurrentReceiveStreamBuffer(InType);
3781     Если (StreamRcvBuf.IsValid())
3783       Вызывает StreamRcvBuf->SelectTrackWhenAvailable(CurrentPlaybackSequenceID[StreamTypeToArrayIndex(InType)], BufferSourceInfo)
3785     Вызывает UpdatePeriodStreamBufferSourceInfo(InCurrentPeriod, InType, BufferSourceInfo)
3786     Записывает в OutSelectionAttributes значение *InPendingSelection
3787     Записывает в bChangeMade значение true
3789   Вызывает InOutSelectedAttributes.UpdateWith(BufferSourceInfo->Kind, BufferSourceInfo->LanguageTag, BufferSourceInfo->Codec, BufferSourceInfo->HardIndex)
3790   Вызывает InOutSelectedAttributes.Select()
3791   Вызывает InPendingSelection.Reset()
```

<a id="sym-443291"></a>

## Electra::FAdaptiveStreamingPlayer::InternalHandleSegmentTrackChanges::__anoned8bf1900602

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 3808 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalHandleSegmentTrackChanges::__anoned8bf1900602(FStreamSelectionAttributes& OutSelectionAttributes, FInternalStreamSelectionAttributes& InOutSelectedAttributes, EStreamType InType, TSharedPtrTS<FStreamSelectionAttributes>& InPendingSelection, TSharedPtrTS<IManifest::IPlayPeriod> InCurrentPeriod)
```

Лямбда AST · строки 3808–3844

```
3806 Захват лямбды — [&bChangeMade, &bForceStartover, this]
3809 Если (InPendingSelection.IsValid() && InCurrentPeriod.IsValid())
3811   Если (InOutSelectedAttributes.IsDeselected() || !InOutSelectedAttributes.IsCompatibleWith(*InPendingSelection))
3813     Объявляет — IManifest::IPlayPeriod::ETrackChangeResult TrackChangeResult = InCurrentPeriod->ChangeTrackStreamPreference(InType, *InPendingSelection);
3814     Если (TrackChangeResult == IManifest::IPlayPeriod::ETrackChangeResult::NewPeriodNeeded)
3817       Операция — ++CurrentPlaybackSequenceID[StreamTypeToArrayIndex(InType)]
3819       Вызывает CancelPendingMediaSegmentRequests(InType)
3821       Записывает в OutSelectionAttributes значение *InPendingSelection
3822       Вызывает InOutSelectedAttributes.Select()
3824       Объявляет — FPendingSegmentRequest NextReq;
3825       Записывает в NextReq.bStartOver значение true
3826       Записывает в NextReq.StartoverPosition.Time значение PlaybackState.GetPlayPosition()
3827       Вызывает SetPlaystartOptions(NextReq.StartoverPosition.Options)
3828       Записывает в NextReq.StreamType значение InType
3829       Вызывает NextPendingSegmentRequests->Enqueue(MoveTemp(NextReq))
3831       Записывает в bChangeMade значение true
3833     Иначе
3833       Если (TrackChangeResult == IManifest::IPlayPeriod::ETrackChangeResult::StartOver)
3835         Записывает в OutSelectionAttributes значение *InPendingSelection
3836         Вызывает InOutSelectedAttributes.Select()
3837         Записывает в bChangeMade значение true
3838         Записывает в bForceStartover значение true
3841   Вызывает InOutSelectedAttributes.Select()
3842   Вызывает InPendingSelection.Reset()
```

<a id="sym-443292"></a>

## Electra::FAdaptiveStreamingPlayer::AddUpcomingPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 3878 · function

```
void Electra::FAdaptiveStreamingPlayer::AddUpcomingPeriod(TSharedPtrTS<IManifest::IPlayPeriod> InUpcomingPeriod)
```

AST · строки 3878–3952

```
3892 Объявляет — TSharedPtrTS<ITimelineMediaAsset> Period = InUpcomingPeriod->GetMediaAsset();
3893 Если (Period.IsValid())
3895   Объявляет — FString PeriodID = Period->GetUniqueIdentifier();
3896   Объявляет — int64 LoopCountNow = CurrentLoopState.Count;
3901   Объявляет — bool bHaveAsActive = false;
3902   Вызывает ActivePeriodCriticalSection.Lock()
3903   Перебор — for(auto& P : ActivePeriods)
3905     Если (P.ID.Equals(PeriodID))
3907       Записывает в bHaveAsActive значение true
3908       Записывает в P.LoopCount значение LoopCountNow
3911   Вызывает ActivePeriodCriticalSection.Unlock()
3913   Объявляет — bool bHaveAsUpcoming = false;
3914   Перебор — for(auto& P : UpcomingPeriods)
3916     Если (P.ID.Equals(PeriodID))
3918       Записывает в bHaveAsUpcoming значение true
3919       Записывает в P.LoopCount значение LoopCountNow
3923   Объявляет — FPeriodInformation Next;
3924   Записывает в Next.ID значение MoveTemp(PeriodID)
3925   Записывает в Next.TimeRange значение Period->GetTimeRange()
3926   Записывает в Next.Period значение MoveTemp(Period)
3927   Записывает в Next.LoopCount значение LoopCountNow
3929   Если (!bHaveAsActive)
3932     Вызывает AEMSEventHandler->NewUpcomingPeriod(Next.ID, Next.TimeRange)
3934     Вызывает ActivePeriodCriticalSection.Lock()
3935     Вызывает ActivePeriods.Emplace(Next)
3936     Вызывает ActivePeriods.Sort([](const FPeriodInformation& e1, const FPeriodInformation& e2) { return e1.TimeRange.Start < e2.TimeRange.Start; })
3940     Вызывает ActivePeriodCriticalSection.Unlock()
3943   Если (!bHaveAsUpcoming)
3945     Вызывает UpcomingPeriods.Emplace(Next)
3946     Вызывает UpcomingPeriods.Sort([](const FPeriodInformation& e1, const FPeriodInformation& e2) { return e1.TimeRange.Start < e2.TimeRange.Start; })
```

<a id="sym-443293"></a>

## Electra::FAdaptiveStreamingPlayer::AddUpcomingPeriod::__anoned8bf1900702

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 3937 · function

```
Electra::FAdaptiveStreamingPlayer::AddUpcomingPeriod::__anoned8bf1900702(const FPeriodInformation& e1, const FPeriodInformation& e2)
```

Лямбда AST · строки 3937–3939

```
3936 Захват лямбды — []
3938 Возвращает e1.TimeRange.Start < e2.TimeRange.Start
```

<a id="sym-443294"></a>

## Electra::FAdaptiveStreamingPlayer::AddUpcomingPeriod::__anoned8bf1900802

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 3947 · function

```
Electra::FAdaptiveStreamingPlayer::AddUpcomingPeriod::__anoned8bf1900802(const FPeriodInformation& e1, const FPeriodInformation& e2)
```

Лямбда AST · строки 3947–3949

```
3946 Захват лямбды — []
3948 Возвращает e1.TimeRange.Start < e2.TimeRange.Start
```

<a id="sym-443295"></a>

## Electra::FAdaptiveStreamingPlayer::UpdatePeriodStreamBufferSourceInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 3960 · function

```
void Electra::FAdaptiveStreamingPlayer::UpdatePeriodStreamBufferSourceInfo(TSharedPtrTS<IManifest::IPlayPeriod> InForPeriod,EStreamType InStreamType,TSharedPtrTS<FBufferSourceInfo> InBufferSourceInfo)
```

AST · строки 3960–4007

```
3962 Объявляет — TSharedPtrTS<ITimelineMediaAsset> Period = InForPeriod->GetMediaAsset();
3963 Если (Period.IsValid())
3965   Объявляет — FString PeriodID = Period->GetUniqueIdentifier();
3967   Объявляет — auto UpdatePeriods = [&](TArray<FPeriodInformation>& Periods) -> void { for(auto &P : Periods) { if (P.ID.Equals(PeriodID)) { switch(InStreamType) { case EStreamType::Video: { P.BufferSourceInfoVid = InBufferSourceInfo; break; } case EStreamType::Audio: { P.BufferSourceInfoAud = InBufferSourceInfo; break; } case EStreamType::Subtitle: { P.BufferSourceInfoTxt = InBufferSourceInfo; break; } default: { break; } } } } };
4000   Вызывает UpdatePeriods(UpcomingPeriods)
4003   Вызывает ActivePeriodCriticalSection.Lock()
4004   Вызывает UpdatePeriods(ActivePeriods)
4005   Вызывает ActivePeriodCriticalSection.Unlock()
```

<a id="sym-443296"></a>

## Electra::FAdaptiveStreamingPlayer::UpdatePeriodStreamBufferSourceInfo::__anoned8bf1900902

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 3968 · function

```
void Electra::FAdaptiveStreamingPlayer::UpdatePeriodStreamBufferSourceInfo::__anoned8bf1900902(TArray<FPeriodInformation>& Periods)
```

Лямбда AST · строки 3968–3997

```
3967 Захват лямбды — [&]
3969 Перебор — for(auto &P : Periods)
3971   Если (P.ID.Equals(PeriodID))
3973     Выбор ветви — switch(InStreamType)
3975       Ветка EStreamType::Video
3977         Записывает в P.BufferSourceInfoVid значение InBufferSourceInfo
3978         Выходит из ближайшего цикла или switch — break;
3980       Ветка EStreamType::Audio
3982         Записывает в P.BufferSourceInfoAud значение InBufferSourceInfo
3983         Выходит из ближайшего цикла или switch — break;
3985       Ветка EStreamType::Subtitle
3987         Записывает в P.BufferSourceInfoTxt значение InBufferSourceInfo
3988         Выходит из ближайшего цикла или switch — break;
3990       Ветка default
3992         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-443297"></a>

## Electra::FAdaptiveStreamingPlayer::GetStreamBufferInfoAtTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4011 · function

```
TSharedPtrTS<FBufferSourceInfo> Electra::FAdaptiveStreamingPlayer::GetStreamBufferInfoAtTime(bool & bOutHavePeriods,bool & bOutFoundTime,EStreamType InStreamType,const FTimeValue & InAtTime) const
```

AST · строки 4011–4049

```
4013 Объявляет — TSharedPtrTS<FBufferSourceInfo> BufferSourceInfo;
4015 Вызывает ActivePeriodCriticalSection.Lock()
4016 Записывает в bOutHavePeriods значение ActivePeriods.Num() != 0
4017 Записывает в bOutFoundTime значение false
4018 Цикл — for(int32 i=0; i<ActivePeriods.Num(); ++i)
4020   Если (InAtTime >= ActivePeriods[i].TimeRange.Start && InAtTime < (ActivePeriods[i].TimeRange.End.IsValid() ? ActivePeriods[i].TimeRange.End : FTimeValue::GetPositiveInfinity()))
4022     Записывает в bOutFoundTime значение true
4023     Выбор ветви — switch(InStreamType)
4025       Ветка EStreamType::Video
4027         Записывает в BufferSourceInfo значение ActivePeriods[i].BufferSourceInfoVid
4028         Выходит из ближайшего цикла или switch — break;
4030       Ветка EStreamType::Audio
4032         Записывает в BufferSourceInfo значение ActivePeriods[i].BufferSourceInfoAud
4033         Выходит из ближайшего цикла или switch — break;
4035       Ветка EStreamType::Subtitle
4037         Записывает в BufferSourceInfo значение ActivePeriods[i].BufferSourceInfoTxt
4038         Выходит из ближайшего цикла или switch — break;
4040       Ветка default
4042         Выходит из ближайшего цикла или switch — break;
4047 Вызывает ActivePeriodCriticalSection.Unlock()
4048 Возвращает BufferSourceInfo
```

<a id="sym-443298"></a>

## Electra::FAdaptiveStreamingPlayer::SetPlaystartOptions

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4052 · function

```
void Electra::FAdaptiveStreamingPlayer::SetPlaystartOptions(FPlayStartOptions & OutOptions)
```

AST · строки 4052–4060

```
4054 Объявляет — FTimeRange ActiveRange = PlaybackState.GetActivePlayRange();
4056 Записывает в OutOptions.PlaybackRange.Start значение ActiveRange.Start.IsValid() ? ActiveRange.Start : FTimeValue::GetZero()
4057 Записывает в OutOptions.PlaybackRange.End значение ActiveRange.End.IsValid() ? ActiveRange.End : FTimeValue::GetPositiveInfinity()
4059 Записывает в OutOptions.bFrameAccuracy значение PlayerOptions.GetValue(OptionKeyFrameAccurateSeek).SafeGetBool(false)
```

<a id="sym-443299"></a>

## Electra::FAdaptiveStreamingPlayer::ClampStartRequestTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4062 · function

```
void Electra::FAdaptiveStreamingPlayer::ClampStartRequestTime(FTimeValue & InOutTimeToClamp)
```

AST · строки 4062–4084

```
4064 Если (PendingStartRequest.IsValid())
4067   Объявляет — FTimeValue RangeStart = PendingStartRequest->StartAt.Options.PlaybackRange.Start;
4068   Объявляет — FTimeValue RangeEnd = PendingStartRequest->StartAt.Options.PlaybackRange.End;
4069   Если (InOutTimeToClamp < RangeStart)
4071     Записывает в InOutTimeToClamp значение RangeStart
4073   Если (InOutTimeToClamp > RangeEnd)
4075     Записывает в InOutTimeToClamp значение RangeEnd
4078     Если (CurrentLoopParam.bEnableLooping)
4080       Записывает в InOutTimeToClamp значение RangeStart
```

<a id="sym-443300"></a>

## Electra::FAdaptiveStreamingPlayer::ClampTimeToCurrentRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4086 · function

```
FTimeValue Electra::FAdaptiveStreamingPlayer::ClampTimeToCurrentRange(const FTimeValue & InTime,bool bClampToStart,bool bClampToEnd)
```

AST · строки 4086–4115

```
4088 Объявляет — FTimeValue Out(InTime);
4090 Объявляет — FTimeRange TimelineRange, ActiveRange = PlaybackState.GetActivePlayRange();
4091 Вызывает PlaybackState.GetTimelineRange(TimelineRange)
4092 Если (bClampToEnd)
4094   Если (ActiveRange.End.IsValid() && ActiveRange.End < TimelineRange.End)
4096     Записывает в TimelineRange.End значение ActiveRange.End
4098   Если (Out > TimelineRange.End)
4100     Записывает в Out значение TimelineRange.End
4103 Если (bClampToStart)
4105   Если (ActiveRange.Start.IsValid() && ActiveRange.Start > TimelineRange.Start)
4107     Записывает в TimelineRange.Start значение ActiveRange.Start
4109   Если (Out < TimelineRange.Start)
4111     Записывает в Out значение TimelineRange.Start
4114 Возвращает Out
```

<a id="sym-443301"></a>

## Electra::FAdaptiveStreamingPlayer::CheckForErrors

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4123 · function

```
void Electra::FAdaptiveStreamingPlayer::CheckForErrors()
```

AST · строки 4123–4147

```
4125 Цикл с условием — while(!ErrorQueue.IsEmpty())
4127   Объявляет — TSharedPtrTS<FErrorDetail> Error = ErrorQueue.Pop();
4129   Если (CurrentState != EPlayerState::eState_Error)
4132     Вызывает InternalPause()
4134     Записывает в CurrentState значение EPlayerState::eState_Error
4136     Если (!LastErrorDetail.IsSet())
4138       Вызывает DiagnosticsCriticalSection.Lock()
4139       Записывает в LastErrorDetail значение *Error
4140       Вызывает DiagnosticsCriticalSection.Unlock()
4141       Вызывает DispatchEvent(FMetricEvent::ReportError(LastErrorDetail))
4144     Вызывает InternalCloseManifestReader()
```

<a id="sym-443302"></a>

## Electra::FAdaptiveStreamingPlayer::UpdateDataAvailabilityState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4159 · function

```
void Electra::FAdaptiveStreamingPlayer::UpdateDataAvailabilityState(Metrics::FDataAvailabilityChange & DataAvailabilityState,Metrics::FDataAvailabilityChange::EAvailability NewAvailability)
```

AST · строки 4159–4166

```
4161 Если (DataAvailabilityState.Availability != NewAvailability)
4163   Записывает в DataAvailabilityState.Availability значение NewAvailability
4164   Вызывает DispatchEvent(FMetricEvent::ReportDataAvailabilityChange(DataAvailabilityState))
```

<a id="sym-443303"></a>

## Electra::FAdaptiveStreamingPlayer::UpdateStreamResolutionLimit

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4173 · function

```
void Electra::FAdaptiveStreamingPlayer::UpdateStreamResolutionLimit()
```

Передаёт управление StreamSelector->SetMaxVideoResolution с аргументами VideoResolutionLimitWidth, VideoResolutionLimitHeight. Сам вызов записан как отдельная инструкция.

AST · строки 4173–4176

```
4175 Вызывает StreamSelector->SetMaxVideoResolution(VideoResolutionLimitWidth, VideoResolutionLimitHeight)
```

<a id="sym-443304"></a>

## Electra::FAdaptiveStreamingPlayer::CheckForStreamEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4183 · function

```
void Electra::FAdaptiveStreamingPlayer::CheckForStreamEnd()
```

AST · строки 4183–4364

```
4185 Если (CurrentState == EPlayerState::eState_Playing || CurrentState == EPlayerState::eState_Paused)
4187   Если (StreamState == EStreamState::eStream_Running)
4194     Если (CurrentState == EPlayerState::eState_Playing)
4196       Объявляет — FTimeValue EndAtTime = PlaybackState.GetPlaybackEndAtTime();
4197       Объявляет — FTimeValue InitialEndTime = Manifest.IsValid() ? Manifest->GetDefaultEndTime() : FTimeValue();
4198       Если (EndAtTime.IsValid() && InitialEndTime.IsValid())
4200         Записывает в EndAtTime значение EndAtTime < InitialEndTime ? EndAtTime : InitialEndTime
4202       Иначе
4202         Если (InitialEndTime.IsValid())
4204           Записывает в EndAtTime значение InitialEndTime
4206       Если (EndAtTime.IsValid())
4208         Если (PlaybackState.GetPlayPosition() >= EndAtTime)
4211           Вызывает InternalSetPlaybackEnded()
4212           Вызывает DataBuffersCriticalSection.Lock()
4213           Вызывает NextDataBuffers.Empty()
4214           Вызывает DataBuffersCriticalSection.Unlock()
4215           Завершает вызов без значения
4220     Вызывает DiagnosticsCriticalSection.Lock()
4221     Объявляет — FBufferStats vidStats = VideoBufferStats;
4222     Объявляет — FBufferStats audStats = AudioBufferStats;
4223     Вызывает DiagnosticsCriticalSection.Unlock()
4226     Если (!vidStats.StreamBuffer.bEndOfData && !audStats.StreamBuffer.bEndOfData)
4228       Завершает вызов без значения
4232     Объявляет — bool bHaveVid = false;
4233     Объявляет — bool bHaveAud = false;
4234     Объявляет — bool bHavetxt = false;
4235     Вызывает ActivePeriodCriticalSection.Lock()
4236     Если (ActivePeriods.Num())
4238       Записывает в bHaveVid значение ActivePeriods.Last().BufferSourceInfoVid.IsValid()
4239       Записывает в bHaveAud значение ActivePeriods.Last().BufferSourceInfoAud.IsValid()
4240       Записывает в bHavetxt значение ActivePeriods.Last().BufferSourceInfoTxt.IsValid()
4242     Вызывает ActivePeriodCriticalSection.Unlock()
4245     Объявляет — bool bEndVid = true;
4246     Объявляет — bool bEndAud = true;
4247     Объявляет — bool bEndTxt = true;
4248     Объявляет — int64 VidStalled = 0;
4249     Объявляет — int64 AudStalled = 0;
4252     Если (bHaveVid)
4257       Записывает в bEndVid значение (vidStats.StreamBuffer.bEndOfData && vidStats.DecoderInputBuffer.bEODSignaled && vidStats.DecoderInputBuffer.bEODReached)
4258       Записывает в VidStalled значение vidStats.StreamBuffer.bEndOfData ? vidStats.GetStalledDurationMillisec() : 0
4259       Ветка препроцессора — #if NOTIFY_DATA_AVAILABILITY_AT_START_AND_END
4260         Если (bEndVid)
4262           Вызывает UpdateDataAvailabilityState(DataAvailabilityStateVid, Metrics::FDataAvailabilityChange::EAvailability::DataNotAvailable)
4268     Если (bHaveAud)
4273       Записывает в bEndAud значение (audStats.StreamBuffer.bEndOfData && audStats.DecoderInputBuffer.bEODSignaled && audStats.DecoderInputBuffer.bEODReached)
4274       Записывает в AudStalled значение audStats.StreamBuffer.bEndOfData ? audStats.GetStalledDurationMillisec() : 0
4275       Ветка препроцессора — #if NOTIFY_DATA_AVAILABILITY_AT_START_AND_END
4276         Если (bEndAud)
4278           Вызывает UpdateDataAvailabilityState(DataAvailabilityStateAud, Metrics::FDataAvailabilityChange::EAvailability::DataNotAvailable)
4289     Если ((bHaveVid && bHaveAud) && (bEndVid || bEndAud))
4291       Объявляет — int64 OtherStallTime = bEndAud ? VidStalled : AudStalled;
4292       Если (OtherStallTime > 500)
4294         Записывает в bEndVid значение bEndAud = true
4299     Если (bEndVid && bEndAud && bEndTxt)
4302       Если (!CurrentLoopParam.bEnableLooping)
4304         Вызывает InternalSetPlaybackEnded()
4305         Вызывает DataBuffersCriticalSection.Lock()
4306         Вызывает NextDataBuffers.Empty()
4307         Вызывает DataBuffersCriticalSection.Unlock()
4309       Иначе
4312         Вызывает ClearAllDecoderEODs()
4314         Вызывает DataBuffersCriticalSection.Lock()
4315         Если (NextDataBuffers.Num())
4317           Объявляет — TSharedPtrTS<FStreamDataBuffers> NewOutputBuffers;
4318           Записывает в NewOutputBuffers значение NextDataBuffers[0]
4319           Вызывает NextDataBuffers.RemoveAt(0)
4320           Вызывает DataBuffersCriticalSection.Unlock()
4324           Объявляет — bool bSeamlessSwitchPossible = bHaveVid ? IsSeamlessBufferSwitchPossible(EStreamType::Video, NewOutputBuffers) : true;
4325           Если (!bSeamlessSwitchPossible)
4327             Вызывает StopRendering()
4328             Записывает в PipelineState значение EPipelineState::ePipeline_Prerolling
4329             Вызывает PrerollVars.Clear()
4330             Записывает в PrerollVars.bIsMidSequencePreroll значение true
4331             Записывает в PrerollVars.StartTime значение MEDIAutcTime::CurrentMSec()
4332             Вызывает PostrollVars.Clear()
4335           Вызывает DataBuffersCriticalSection.Lock()
4336           Записывает в ActiveDataOutputBuffers значение MoveTemp(NewOutputBuffers)
4337           Вызывает DataBuffersCriticalSection.Unlock()
4340           Объявляет — FInternalLoopState newLoopState;
4341           Если (NextLoopStates.Peek(newLoopState))
4343             Вызывает NextLoopStates.Pop()
4344             Вызывает PlaybackState.SetLoopState(newLoopState)
4345             Вызывает DispatchEvent(FMetricEvent::ReportJumpInPlayPosition(newLoopState.To, newLoopState.From, Metrics::ETimeJumpReason::Looping))
4348           Вызывает MetadataHandlingState.Reset()
4350         Иначе
4352           Вызывает DataBuffersCriticalSection.Unlock()
4355         Вызывает UpdateDiagnostics()
4359   Иначе
4359     Если (StreamState == EStreamState::eStream_ReachedEnd)
```

<a id="sym-443305"></a>

## Electra::FAdaptiveStreamingPlayer::InternalStartAt

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4375 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalStartAt(const FSeekParam & NewPosition,const FTimeRange * InTimeRange)
```

AST · строки 4375–4462

```
4377 Объявляет — uint32 NextPlaybackID = Utils::Max(Utils::Max(CurrentPlaybackSequenceID[0], CurrentPlaybackSequenceID[1]), CurrentPlaybackSequenceID[2]) + 1;
4378 Записывает в CurrentPlaybackSequenceID[0] значение NextPlaybackID
4379 Записывает в CurrentPlaybackSequenceID[1] значение NextPlaybackID
4380 Записывает в CurrentPlaybackSequenceID[2] значение NextPlaybackID
4382 Записывает в StreamState значение EStreamState::eStream_Running
4384 Вызывает PlaybackState.SetHasEnded(false)
4385 Вызывает PlaybackState.SetLoopStateHasChanged(false)
4386 Вызывает PlaybackState.SetEncoderLatency(FTimeValue::GetInvalid())
4388 Вызывает VideoBufferStats.Clear()
4389 Вызывает AudioBufferStats.Clear()
4390 Вызывает TextBufferStats.Clear()
4391 Вызывает DroppedFrameStats.Clear()
4393 Ветка препроцессора — #if NOTIFY_DATA_AVAILABILITY_AT_START_AND_END
4395   Вызывает UpdateDataAvailabilityState(DataAvailabilityStateVid, Metrics::FDataAvailabilityChange::EAvailability::DataNotAvailable)
4396   Вызывает UpdateDataAvailabilityState(DataAvailabilityStateAud, Metrics::FDataAvailabilityChange::EAvailability::DataNotAvailable)
4397   Вызывает UpdateDataAvailabilityState(DataAvailabilityStateTxt, Metrics::FDataAvailabilityChange::EAvailability::DataNotAvailable)
4401 Вызывает StreamSelector->SetBandwidthCeiling(BitrateCeiling)
4402 Вызывает StreamSelector->SetMaxVideoResolution(VideoResolutionLimitWidth, VideoResolutionLimitHeight)
4405 Вызывает check(StreamReaderHandler == nullptr)
4406 Записывает в StreamReaderHandler значение Manifest->CreateStreamReaderHandler()
4407 Вызывает check(StreamReaderHandler)
4408 Объявляет — IStreamReader::CreateParam srhParam;
4409 Записывает в srhParam.EventListener значение this
4410 Записывает в srhParam.MemoryProvider значение this
4411 Если (StreamReaderHandler->Create(this, srhParam) != UEMEDIA_ERROR_OK)
4413   Объявляет — FErrorDetail err;
4414   Вызывает err.SetFacility(Facility::EFacility::Player)
4415   Вызывает err.SetMessage(TEXT("Failed to create stream reader"))
4416   Вызывает err.SetCode(INTERR_CREATE_FRAGMENT_READER)
4417   Вызывает PostError(err)
4418   Завершает вызов без значения
4421 Вызывает check(!PendingStartRequest.IsValid())
4422 Вызывает check(!InitialPlayPeriod.IsValid())
4423 Вызывает check(!PendingFirstSegmentRequest.IsValid())
4424 Вызывает check(NextPendingSegmentRequests->IsEmpty())
4425 Вызывает check(ReadyWaitingSegmentRequests->IsEmpty())
4426 Вызывает check(CompletedSegmentRequests.Num() == 0)
4427 Вызывает NextPendingSegmentRequests->Empty()
4428 Вызывает ReadyWaitingSegmentRequests->Empty()
4429 Вызывает PendingFirstSegmentRequest.Reset()
4430 Вызывает CompletedSegmentRequests.Empty()
4431 Вызывает InitialPlayPeriod.Reset()
4432 Вызывает CurrentPlayPeriodVideo.Reset()
4433 Вызывает CurrentPlayPeriodAudio.Reset()
4434 Вызывает CurrentPlayPeriodText.Reset()
4435 Записывает в PendingStartRequest значение MakeSharedTS<FPendingStartRequest>()
4436 Записывает в PendingStartRequest->SearchType значение IManifest::ESearchType::Closest
4437 Записывает в PendingStartRequest->StartAt.Time значение NewPosition.Time
4438 Записывает в PendingStartRequest->StartingBitrate значение NewPosition.StartingBitrate
4439 Записывает в PendingStartRequest->StartType значение SeekVars.bIsPlayStart ? FPendingStartRequest::EStartType::PlayStart : FPendingStartRequest::EStartType::Seeking
4440 Вызывает PlaybackState.ActivateNewPlayRange(InTimeRange)
4441 Вызывает SetPlaystartOptions(PendingStartRequest->StartAt.Options)
4452 Записывает в PendingStartRequest->SearchType значение IManifest::ESearchType::Closest
4454 Записывает в bFirstSegmentRequestIsForLooping значение false
4455 Записывает в bStreamingHasStarted значение false
4458 Вызывает AEMSEventHandler->PlaybackStartingUp()
4461 Записывает в SeekVars.bIsPlayStart значение false
```

<a id="sym-443306"></a>

## Electra::FAdaptiveStreamingPlayer::InternalSetPlaybackEnded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4465 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalSetPlaybackEnded()
```

AST · строки 4465–4505

```
4467 Вызывает PostrollVars.Clear()
4469 Объявляет — FTimeRange TimelineRange;
4470 Вызывает PlaybackState.GetTimelineRange(TimelineRange)
4471 Объявляет — FTimeValue RangeEnd = PlaybackState.GetActivePlayRange().End;
4472 Если (RangeEnd.IsValid() && RangeEnd < TimelineRange.End)
4474   Записывает в TimelineRange.End значение RangeEnd
4476 Если (Manifest.IsValid() && Manifest->GetDefaultEndTime().IsValid())
4478   Если (Manifest->GetDefaultEndTime() < TimelineRange.End)
4480     Записывает в TimelineRange.End значение Manifest->GetDefaultEndTime()
4484 Вызывает PlaybackState.SetPlayPosition(TimelineRange.End)
4486 Если (LastBufferingState == EPlayerState::eState_Seeking)
4488   Вызывает DispatchEvent(FMetricEvent::ReportSeekCompleted())
4490 Вызывает SeekVars.Reset()
4492 Вызывает PlaybackState.SetHasEnded(true)
4493 Вызывает PlaybackState.SetShouldPlayOnLiveEdge(false)
4494 Записывает в StreamState значение EStreamState::eStream_ReachedEnd
4497 Вызывает InternalPause()
4499 Вызывает UpdateFrameStats(true)
4500 Вызывает DispatchEvent(FMetricEvent::ReportPlaybackEnded())
4502 Записывает в PrerollVars.bIsVeryFirstStart значение true
4504 Вызывает AEMSEventHandler->PlaybackReachedEnd(TimelineRange.End)
```

<a id="sym-443307"></a>

## Electra::FAdaptiveStreamingPlayer::InternalPause

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4512 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalPause()
```

AST · строки 4512–4531

```
4517 Записывает в DecoderState значение EDecoderState::eDecoder_Paused
4518 Вызывает SubtitleDecoder.Stop()
4521 Вызывает StopRendering()
4522 Записывает в PipelineState значение EPipelineState::ePipeline_Stopped
4525 Если (CurrentState != EPlayerState::eState_Error)
4527   Записывает в CurrentState значение EPlayerState::eState_Paused
4528   Вызывает PlaybackState.SetPausedAndPlaying(true, false)
4529   Вызывает DispatchEvent(FMetricEvent::ReportPlaybackPaused())
```

<a id="sym-443308"></a>

## Electra::FAdaptiveStreamingPlayer::InternalResume

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4538 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalResume()
```

AST · строки 4538–4565

```
4541 Если (CurrentState != EPlayerState::eState_Error && StreamState != EStreamState::eStream_ReachedEnd)
4544   Вызывает check(PipelineState == EPipelineState::ePipeline_Stopped)
4545   Вызывает StartRendering()
4546   Записывает в PipelineState значение EPipelineState::ePipeline_Running
4549   Записывает в DecoderState значение EDecoderState::eDecoder_Running
4550   Вызывает SubtitleDecoder.Start()
4552   Если (PrerollVars.bIsVeryFirstStart)
4554     Записывает в PrerollVars.bIsVeryFirstStart значение false
4556     Вызывает DispatchEvent(FMetricEvent::ReportPlaybackStart())
4560   Записывает в CurrentState значение EPlayerState::eState_Playing
4561   Вызывает PlaybackState.SetPausedAndPlaying(false, true)
4562   Вызывает PostrollVars.Clear()
4563   Вызывает DispatchEvent(FMetricEvent::ReportPlaybackResumed())
```

<a id="sym-443309"></a>

## Electra::FAdaptiveStreamingPlayer::InternalStop

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4571 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalStop(bool bHoldCurrentFrame)
```

AST · строки 4571–4646

```
4575 Операция — ++CurrentPlaybackSequenceID[0]
4576 Операция — ++CurrentPlaybackSequenceID[1]
4577 Операция — ++CurrentPlaybackSequenceID[2]
4582 Записывает в DecoderState значение EDecoderState::eDecoder_Paused
4585 Вызывает StopRendering()
4586 Записывает в PipelineState значение EPipelineState::ePipeline_Stopped
4589 Объявляет — IStreamReader* CurrentStreamReader = TMediaInterlockedExchangePointer(StreamReaderHandler, (IStreamReader*)nullptr);
4590 Если (CurrentStreamReader)
4592   Вызывает CurrentStreamReader->Close()
4594 Операция — delete CurrentStreamReader
4595 Записывает в bStreamingHasStarted значение false
4598 Вызывает PendingStartRequest.Reset()
4599 Вызывает PendingFirstSegmentRequest.Reset()
4600 Вызывает NextPendingSegmentRequests->Empty()
4601 Вызывает ReadyWaitingSegmentRequests->Empty()
4602 Вызывает CompletedSegmentRequests.Empty()
4603 Вызывает InitialPlayPeriod.Reset()
4604 Вызывает CurrentPlayPeriodVideo.Reset()
4605 Вызывает CurrentPlayPeriodAudio.Reset()
4606 Вызывает CurrentPlayPeriodText.Reset()
4607 Вызывает ActivePeriodCriticalSection.Lock()
4608 Вызывает ActivePeriods.Empty()
4609 Вызывает ActivePeriodCriticalSection.Unlock()
4610 Вызывает UpcomingPeriods.Empty()
4611 Вызывает MetadataHandlingState.Reset()
4612 Вызывает MediaMetadataUpdates.Reset()
4613 Вызывает NextLoopStates.Empty()
4614 Вызывает SeekVars.Reset()
4616 Записывает в CurrentState значение EPlayerState::eState_Paused
4617 Вызывает PlaybackState.SetPausedAndPlaying(false, false)
4618 Вызывает PlaybackState.SetPlaybackEndAtTime(FTimeValue::GetInvalid())
4621 Вызывает DataBuffersCriticalSection.Lock()
4622 Вызывает CurrentDataReceiveBuffers.Reset()
4623 Вызывает NextDataBuffers.Empty()
4624 Вызывает ActiveDataOutputBuffers.Reset()
4625 Вызывает DataBuffersCriticalSection.Unlock()
4630 Вызывает AudioOutput.Flush()
4631 Вызывает VideoOutput.Flush(bHoldCurrentFrame)
4634 Вызывает AudioDecoder.Flush()
4635 Вызывает VideoDecoder.Flush()
4636 Вызывает SubtitleDecoder.Flush()
4638 Вызывает ClearAllDecoderEODs()
4641 Вызывает AudioOutput.Flush()
4642 Вызывает VideoOutput.Flush(bHoldCurrentFrame)
4645 Вызывает AEMSEventHandler->FlushDynamic()
```

<a id="sym-443310"></a>

## Electra::FAdaptiveStreamingPlayer::InternalInitialize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4649 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalInitialize()
```

AST · строки 4649–4733

```
4652 Записывает в HttpManager значение IElectraHttpManager::Create()
4655 Записывает в DrmManager значение FDRMManager::Create(this)
4658 Записывает в EntityCache значение IPlayerEntityCache::Create(this)
4661 Записывает в HttpResponseCache значение IHTTPResponseCache::Create(GetOptionValue(OptionKeyResponseCacheMaxByteSize).SafeGetInt64(0), (int32)GetOptionValue(OptionKeyResponseCacheMaxEntries).SafeGetInt64(8192), nullptr)
4664 Записывает в StreamSelector значение IAdaptiveStreamSelector::Create(this)
4665 Вызывает AddMetricsReceiver(StreamSelector.Get())
4668 Записывает в ContentSteeringHandler значение MakeSharedTS<FContentSteeringHandler>(this)
4671 Записывает в CMCDHandler значение MakeSharedTS<FCMCDHandler>(this)
4672 Вызывает CMCDHandler->Initialize(GetOptionValue(OptionKeyContentID).SafeGetFString(), GetOptionValue(OptionKeySessionID).SafeGetFString(), GetOptionValue(OptionKeyCMCDConfiguration).SafeGetFString(FString()))
4673 Вызывает AddMetricsReceiver(CMCDHandler.Get())
4676 Вызывает CreateRenderers()
4679 Объявляет — auto GetExcludedCodecPrefixes = [](TArray<FString>& OutList, const FParamDictTS& InOptions, const FName& InKey) -> void { if (InOptions.HaveKey(InKey)) { const TCHAR* const CommaDelimiter = TEXT(","); TArray<FString> Prefixes; FString Value = InOptions.GetValue(InKey).GetFString(); Value.TrimQuotesInline(); Value.ParseIntoArray(Prefixes, CommaDelimiter, true); for (auto& Prefix : Prefixes) { OutList.Emplace(Prefix.TrimStartAndEnd().TrimQuotes().TrimStartAndEnd()); } } };
4694 Вызывает GetExcludedCodecPrefixes(ExcludedVideoDecoderPrefixes, PlayerOptions, OptionKeyExcludedCodecsVideo)
4695 Вызывает GetExcludedCodecPrefixes(ExcludedAudioDecoderPrefixes, PlayerOptions, OptionKeyExcludedCodecsAudio)
4696 Вызывает GetExcludedCodecPrefixes(ExcludedSubtitleDecoderPrefixes, PlayerOptions, OptionKeyExcludedCodecsSubtitles)
4698 Объявляет — auto GetCodecSelectionPriorities = [this](FCodecSelectionPriorities& OutPriorities, const FParamDictTS& InOptions, const FName& InKey, const TCHAR* const InType) -> void { if (InOptions.HaveKey(InKey)) { if (!OutPriorities.Initialize(InOptions.GetValue(InKey).GetFString())) { PostLog(Facility::EFacility::Player, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Failed to parse %s codec selection priority configuration"), InType)); } } };
4708 Вызывает GetCodecSelectionPriorities(CodecPrioritiesVideo, PlayerOptions, OptionKeyPreferredCodecsVideo, TEXT("video"))
4709 Вызывает GetCodecSelectionPriorities(CodecPrioritiesAudio, PlayerOptions, OptionKeyPreferredCodecsAudio, TEXT("audio"))
4710 Вызывает GetCodecSelectionPriorities(CodecPrioritiesSubtitles, PlayerOptions, OptionKeyPreferredCodecsSubtitles, TEXT("subtitle"))
4713 Если (!PlayerOptions.HaveKey(OptionKeyFrameAccurateSeek))
4715   Вызывает PlayerOptions.Set(OptionKeyFrameAccurateSeek, FVariantValue(true))
4719 Если (PlayerOptions.HaveKey(OptionKeyPlaylistProperties))
4721   Если (!PlaylistPropertyHandler.ConfigureFromJSON(PlayerOptions.GetValue(OptionKeyPlaylistProperties).GetFString()))
4723     Вызывает PostLog(Facility::EFacility::Player, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Failed to parse playlist property JSON configuration, ignoring.")))
4728 Записывает в DroppedFrameStats.ReportingIntervalMs значение GetOptionValue(OptionKeyFrameStatInterval).SafeGetInt64(4000)
4732 Вызывает Deprecate_InternalInitializeDecoderLimits()
```

<a id="sym-443311"></a>

## Electra::FAdaptiveStreamingPlayer::InternalInitialize::__anoned8bf1900a02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4680 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalInitialize::__anoned8bf1900a02(TArray<FString>& OutList, const FParamDictTS& InOptions, const FName& InKey)
```

Лямбда AST · строки 4680–4693

```
4679 Захват лямбды — []
4681 Если (InOptions.HaveKey(InKey))
4683   Объявляет — const TCHAR* const CommaDelimiter = TEXT(",");
4684   Объявляет — TArray<FString> Prefixes;
4685   Объявляет — FString Value = InOptions.GetValue(InKey).GetFString();
4686   Вызывает Value.TrimQuotesInline()
4687   Вызывает Value.ParseIntoArray(Prefixes, CommaDelimiter, true)
4688   Перебор — for (auto& Prefix : Prefixes)
4690     Вызывает OutList.Emplace(Prefix.TrimStartAndEnd().TrimQuotes().TrimStartAndEnd())
```

<a id="sym-443312"></a>

## Electra::FAdaptiveStreamingPlayer::InternalInitialize::__anoned8bf1900b02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4699 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalInitialize::__anoned8bf1900b02(FCodecSelectionPriorities& OutPriorities, const FParamDictTS& InOptions, const FName& InKey, const TCHAR* const InType)
```

Лямбда AST · строки 4699–4707

```
4698 Захват лямбды — [this]
4700 Если (InOptions.HaveKey(InKey))
4702   Если (!OutPriorities.Initialize(InOptions.GetValue(InKey).GetFString()))
4704     Вызывает PostLog(Facility::EFacility::Player, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Failed to parse %s codec selection priority configuration"), InType))
```

<a id="sym-443313"></a>

## Electra::FAdaptiveStreamingPlayer::InternalClose

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4736 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalClose()
```

AST · строки 4736–4802

```
4739 Вызывает InternalCancelLoadManifest()
4740 Вызывает InternalCloseManifestReader()
4742 Вызывает DestroyDecoders()
4743 Вызывает DestroyRenderers()
4744 Вызывает CurrentMediaSamples.Reset()
4750 Вызывает Manifest.Reset()
4752 Если (DrmManager.IsValid())
4754   Вызывает DrmManager->Close()
4755   Вызывает DrmManager.Reset()
4758 Вызывает RemoveMetricsReceiver(StreamSelector.Get())
4759 Вызывает StreamSelector.Reset()
4760 Вызывает ContentSteeringHandler.Reset()
4761 Вызывает RemoveMetricsReceiver(CMCDHandler.Get())
4762 Вызывает CMCDHandler.Reset()
4764 Вызывает HttpManager.Reset()
4765 Вызывает EntityCache.Reset()
4766 Вызывает HttpResponseCache.Reset()
4769 Записывает в CurrentState значение EPlayerState::eState_Idle
4770 Записывает в StreamState значение EStreamState::eStream_Running
4771 Записывает в RebufferCause значение ERebufferCause::None
4772 Записывает в LastBufferingState значение EPlayerState::eState_Buffering
4773 Вызывает RebufferDetectedAtPlayPos.SetToInvalid()
4774 Вызывает PrerollVars.Clear()
4775 Вызывает PostrollVars.Clear()
4777 Записывает в bShouldBePaused значение false
4778 Записывает в bShouldBePlaying значение false
4779 Записывает в CurrentLoopState значение {}
4780 Вызывает NextLoopStates.Empty()
4782 Вызывает CurrentPlaybackSequenceState.Reset()
4784 Вызывает PendingTrackSelectionVid.Reset()
4785 Вызывает PendingTrackSelectionAud.Reset()
4786 Вызывает PendingTrackSelectionTxt.Reset()
4789 Вызывает AEMSEventHandler->FlushEverything()
4792 Вызывает LastErrorDetail.Clear()
4793 Вызывает ErrorQueue.Clear()
4796 Вызывает DiagnosticsCriticalSection.Lock()
4797 Вызывает VideoBufferStats.Clear()
4798 Вызывает AudioBufferStats.Clear()
4799 Вызывает TextBufferStats.Clear()
4800 Вызывает DiagnosticsCriticalSection.Unlock()
4801 Вызывает DroppedFrameStats.Clear()
```

<a id="sym-443314"></a>

## Electra::FAdaptiveStreamingPlayer::InternalHandlePendingLoopRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4805 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalHandlePendingLoopRequest()
```

AST · строки 4805–4847

```
4807 Объявляет — TUniquePtr<FLoopParam> NewLoopParam(PlaybackState.GetPendingLoopRequest());
4808 Если (NewLoopParam.IsValid())
4814   Если (!Manifest || Manifest->GetPresentationType() == IManifest::EType::OnDemand || Manifest->GetReplayType() == IManifest::EReplayEventType::IsReplay)
4816     Объявляет — bool bStartOver = false;
4818     Если (Manifest && !CurrentLoopParam.bEnableLooping && NewLoopParam->bEnableLooping)
4823       Если (CompletedSegmentRequests.Num() == 0)
4825         Объявляет — TSharedPtrTS<FMultiTrackAccessUnitBuffer> RcvBuffer;
4826         Объявляет — bool bAnyReceiveBufferAtEOD = false;
4827         Записывает в RcvBuffer значение GetCurrentReceiveStreamBuffer(EStreamType::Video)
4828         Обновляет bAnyReceiveBufferAtEOD операцией |= с RcvBuffer.IsValid() ? RcvBuffer->IsEODFlagSet() || RcvBuffer->IsEndOfTrack() : false
4829         Записывает в RcvBuffer значение GetCurrentReceiveStreamBuffer(EStreamType::Audio)
4830         Обновляет bAnyReceiveBufferAtEOD операцией |= с RcvBuffer.IsValid() ? RcvBuffer->IsEODFlagSet() || RcvBuffer->IsEndOfTrack() : false
4831         Записывает в RcvBuffer значение GetCurrentReceiveStreamBuffer(EStreamType::Subtitle)
4832         Обновляет bAnyReceiveBufferAtEOD операцией |= с RcvBuffer.IsValid() ? RcvBuffer->IsEODFlagSet() || RcvBuffer->IsEndOfTrack() : false
4834         Записывает в bStartOver значение bAnyReceiveBufferAtEOD
4837     Записывает в CurrentLoopParam значение *NewLoopParam
4839     Записывает в CurrentLoopState.bIsEnabled значение NewLoopParam->bEnableLooping
4840     Вызывает PlaybackState.SetLoopStateEnable(NewLoopParam->bEnableLooping)
4841     Если (bStartOver)
4843       Вызывает PlaybackState.SetLoopStateHasChanged(true)
```

<a id="sym-443315"></a>

## Electra::FAdaptiveStreamingPlayer::InternalRebuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4855 · function

```
void Electra::FAdaptiveStreamingPlayer::InternalRebuffer()
```

AST · строки 4855–4934

```
4857 Объявляет — IAdaptiveStreamSelector::FRebufferAction Action;
4858 Вызывает check(StreamSelector.IsValid())
4859 Если (StreamSelector.IsValid())
4861   Записывает в Action значение StreamSelector->GetRebufferAction()
4866 Если (Action.Action == IAdaptiveStreamSelector::FRebufferAction::EAction::ThrowError)
4868   Объявляет — FErrorDetail err;
4869   Вызывает err.SetFacility(Facility::EFacility::Player)
4870   Вызывает err.SetMessage(TEXT("Rebuffering is set to generate a playback error"))
4871   Вызывает err.SetCode(INTERR_REBUFFER_SHALL_THROW_ERROR)
4872   Вызывает PostError(err)
4874 Иначе
4879   Записывает в DecoderState значение EDecoderState::eDecoder_Paused
4882   Вызывает StopRendering()
4883   Записывает в PipelineState значение EPipelineState::ePipeline_Stopped
4885   Записывает в CurrentState значение EPlayerState::eState_Rebuffering
4886   Записывает в LastBufferingState значение EPlayerState::eState_Rebuffering
4890   Если (RebufferCause == ERebufferCause::TrackswitchUnderrun && Action.Action == IAdaptiveStreamSelector::FRebufferAction::EAction::ContinueLoading)
4892     Записывает в Action.Action значение IAdaptiveStreamSelector::FRebufferAction::EAction::Restart
4893     Вызывает PostLog(Facility::EFacility::Player, IInfoLog::ELevel::Info, FString::Printf(TEXT("Rebuffering during track change switches rebuffering policy from continue to restart.")))
4895   Записывает в RebufferCause значение ERebufferCause::None
4898   Если (Action.Action == IAdaptiveStreamSelector::FRebufferAction::EAction::ContinueLoading)
4900     Вызывает RebufferDetectedAtPlayPos.SetToInvalid()
4901     Вызывает PostLog(Facility::EFacility::Player, IInfoLog::ELevel::Info, FString::Printf(TEXT("Rebuffering is waiting for new data.")))
4902     Вызывает DispatchBufferingEvent(true, CurrentState)
4903     Записывает в CurrentState значение EPlayerState::eState_Buffering
4905   Иначе
4908     Объявляет — FSeekParam StartAtTime;
4909     Если (Action.Action == IAdaptiveStreamSelector::FRebufferAction::EAction::GoToLive)
4911       Вызывает StartAtTime.Time.SetToInvalid()
4912       Вызывает PostLog(Facility::EFacility::Player, IInfoLog::ELevel::Info, FString::Printf(TEXT("Rebuffering jumps to the live edge")))
4914     Иначе
4916       Если (!RebufferDetectedAtPlayPos.IsValid())
4918         Записывает в RebufferDetectedAtPlayPos значение PlaybackState.GetPlayPosition()
4920       Записывает в StartAtTime.Time значение RebufferDetectedAtPlayPos
4921       Вызывает PostLog(Facility::EFacility::Player, IInfoLog::ELevel::Info, FString::Printf(TEXT("Rebuffering starts over at current position")))
4923     Вызывает RebufferDetectedAtPlayPos.SetToInvalid()
4924     Вызывает InternalStop(PlayerConfig.bHoldLastFrameDuringSeek)
4925     Записывает в CurrentState значение EPlayerState::eState_Rebuffering
4926     Если (Action.SuggestedRestartBitrate > 0)
4928       Записывает в StartAtTime.StartingBitrate значение Action.SuggestedRestartBitrate
4931     Вызывает InternalStartAt(StartAtTime, nullptr)
```

<a id="sym-443316"></a>

## Electra::FAdaptiveStreamingPlayer::ABRGetPlayPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4943 · function

```
FTimeValue Electra::FAdaptiveStreamingPlayer::ABRGetPlayPosition() const
```

Возвращает результат PlaybackState.GetPlayPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4943–4946

```
4945 Возвращает PlaybackState.GetPlayPosition()
```

<a id="sym-443317"></a>

## Electra::FAdaptiveStreamingPlayer::ABRGetTimeline

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4947 · function

```
FTimeRange Electra::FAdaptiveStreamingPlayer::ABRGetTimeline() const
```

AST · строки 4947–4952

```
4949 Объявляет — FTimeRange Timeline;
4950 Вызывает PlaybackState.GetTimelineRange(Timeline)
4951 Возвращает Timeline
```

<a id="sym-443318"></a>

## Electra::FAdaptiveStreamingPlayer::ABRGetWallclockTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4953 · function

```
FTimeValue Electra::FAdaptiveStreamingPlayer::ABRGetWallclockTime() const
```

Возвращает результат SynchronizedUTCTime->GetTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4953–4956

```
4955 Возвращает SynchronizedUTCTime->GetTime()
```

<a id="sym-443319"></a>

## Electra::FAdaptiveStreamingPlayer::ABRIsLive

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4957 · function

```
bool Electra::FAdaptiveStreamingPlayer::ABRIsLive() const
```

AST · строки 4957–4961

```
4959 Объявляет — TSharedPtrTS<IManifest> Current = Manifest;
4960 Возвращает Current.IsValid() ? Current->GetPresentationType() == IManifest::EType::Live : false
```

<a id="sym-443320"></a>

## Electra::FAdaptiveStreamingPlayer::ABRShouldPlayOnLiveEdge

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4962 · function

```
bool Electra::FAdaptiveStreamingPlayer::ABRShouldPlayOnLiveEdge() const
```

Возвращает результат PlaybackState.GetShouldPlayOnLiveEdge без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4962–4965

```
4964 Возвращает PlaybackState.GetShouldPlayOnLiveEdge()
```

<a id="sym-443321"></a>

## Electra::FAdaptiveStreamingPlayer::ABRGetLowLatencyDescriptor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4966 · function

```
TSharedPtrTS<const FLowLatencyDescriptor> Electra::FAdaptiveStreamingPlayer::ABRGetLowLatencyDescriptor() const
```

AST · строки 4966–4970

```
4968 Объявляет — TSharedPtrTS<IManifest> Current = Manifest;
4969 Возвращает Current.IsValid() ? Current->GetLowLatencyDescriptor() : nullptr
```

<a id="sym-443322"></a>

## Electra::FAdaptiveStreamingPlayer::ABRGetDesiredLiveEdgeLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4971 · function

```
FTimeValue Electra::FAdaptiveStreamingPlayer::ABRGetDesiredLiveEdgeLatency() const
```

AST · строки 4971–4975

```
4973 Объявляет — TSharedPtrTS<IManifest> Current = Manifest;
4974 Возвращает Current.IsValid() ? Current->GetDesiredLiveLatency() : FTimeValue()
```

<a id="sym-443323"></a>

## Electra::FAdaptiveStreamingPlayer::ABRGetLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4976 · function

```
FTimeValue Electra::FAdaptiveStreamingPlayer::ABRGetLatency() const
```

Возвращает результат PlaybackState.GetCurrentLiveLatency без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4976–4979

```
4978 Возвращает PlaybackState.GetCurrentLiveLatency()
```

<a id="sym-443324"></a>

## Electra::FAdaptiveStreamingPlayer::ABRGetPlaySpeed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4980 · function

```
FTimeValue Electra::FAdaptiveStreamingPlayer::ABRGetPlaySpeed() const
```

AST · строки 4980–4983

```
4982 Возвращает FTimeValue(RenderClock->IsRunning() ? 1.0 : 0.0)
```

<a id="sym-443325"></a>

## Electra::FAdaptiveStreamingPlayer::ABRGetStreamBufferStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 4984 · function

```
void Electra::FAdaptiveStreamingPlayer::ABRGetStreamBufferStats(IPlayerABRLiveControl::FABRBufferStats & OutBufferStats,EStreamType ForStream)
```

AST · строки 4984–5025

```
4986 Вызывает UpdateDiagnostics()
4987 Вызывает DiagnosticsCriticalSection.Lock()
4988 Выбор ветви — switch(ForStream)
4990   Ветка EStreamType::Video
4992     Записывает в OutBufferStats.PlayableContentDuration значение VideoBufferStats.StreamBuffer.PlayableDuration
4993     Записывает в OutBufferStats.bReachedEnd значение VideoBufferStats.StreamBuffer.bEndOfData
4994     Записывает в OutBufferStats.bEndOfTrack значение VideoBufferStats.StreamBuffer.bEndOfTrack
4995     Выходит из ближайшего цикла или switch — break;
4997   Ветка EStreamType::Audio
4999     Записывает в OutBufferStats.PlayableContentDuration значение AudioBufferStats.StreamBuffer.PlayableDuration
5000     Записывает в OutBufferStats.bReachedEnd значение AudioBufferStats.StreamBuffer.bEndOfData
5001     Записывает в OutBufferStats.bEndOfTrack значение AudioBufferStats.StreamBuffer.bEndOfTrack
5002     Выходит из ближайшего цикла или switch — break;
5004   Ветка EStreamType::Subtitle
5006     Записывает в OutBufferStats.PlayableContentDuration значение TextBufferStats.StreamBuffer.PlayableDuration
5007     Записывает в OutBufferStats.bReachedEnd значение TextBufferStats.StreamBuffer.bEndOfData
5008     Записывает в OutBufferStats.bEndOfTrack значение TextBufferStats.StreamBuffer.bEndOfTrack
5009     Выходит из ближайшего цикла или switch — break;
5011   Ветка default
5013     Выходит из ближайшего цикла или switch — break;
5016 Вызывает DiagnosticsCriticalSection.Unlock()
5017 Если (ForStream == EStreamType::Video && VideoOutput.OutputHandler.IsValid())
5019   Обновляет OutBufferStats.PlayableContentDuration операцией += с FTimeValue().SetFromTimespan(VideoOutput.OutputHandler->GetEnqueuedSampleDuration())
5021 Иначе
5021   Если (ForStream == EStreamType::Audio && AudioOutput.OutputHandler.IsValid())
5023     Обновляет OutBufferStats.PlayableContentDuration операцией += с FTimeValue().SetFromTimespan(AudioOutput.OutputHandler->GetEnqueuedSampleDuration())
```

<a id="sym-443326"></a>

## Electra::FAdaptiveStreamingPlayer::ABRSetRenderRateScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 5026 · function

```
void Electra::FAdaptiveStreamingPlayer::ABRSetRenderRateScale(double InRenderRateScale)
```

AST · строки 5026–5033

```
5028 Записывает в RenderRateScale значение InRenderRateScale
5029 Если (AudioOutput.OutputHandler.IsValid())
5031   Вызывает AudioOutput.OutputHandler->SetPlayRateScale(InRenderRateScale)
```

<a id="sym-443327"></a>

## Electra::FAdaptiveStreamingPlayer::ABRGetSupportedRenderRateScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 5034 · function

```
FTimeRange Electra::FAdaptiveStreamingPlayer::ABRGetSupportedRenderRateScale()
```

AST · строки 5034–5042

```
5036 Объявляет — FTimeRange Range;
5037 Если (AudioOutput.OutputHandler.IsValid())
5039   Записывает в Range значение AudioOutput.OutputHandler->GetSupportedRenderRateScale()
5041 Возвращает Range
```

<a id="sym-443328"></a>

## Electra::FAdaptiveStreamingPlayer::ABRGetRenderRateScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 5044 · function

```
double Electra::FAdaptiveStreamingPlayer::ABRGetRenderRateScale() const
```

AST · строки 5044–5047

```
5046 Возвращает RenderRateScale
```

<a id="sym-443329"></a>

## Electra::FAdaptiveStreamingPlayer::ABRTriggerClockSync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 5049 · function

```
void Electra::FAdaptiveStreamingPlayer::ABRTriggerClockSync(IPlayerABRLiveControl::EClockSyncType InClockSyncType)
```

AST · строки 5049–5056

```
5051 Если (Manifest.IsValid())
5053   Вызывает Manifest->TriggerClockSync(InClockSyncType == IPlayerABRLiveControl::EClockSyncType::Required ? IManifest::EClockSyncType::Required : IManifest::EClockSyncType::Recommended)
```

<a id="sym-443330"></a>

## Electra::FAdaptiveStreamingPlayer::ABRTriggerPlaylistRefresh

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 5058 · function

```
void Electra::FAdaptiveStreamingPlayer::ABRTriggerPlaylistRefresh()
```

AST · строки 5058–5064

```
5060 Если (Manifest.IsValid())
5062   Вызывает Manifest->TriggerPlaylistRefresh()
```

<a id="sym-443331"></a>

## Electra::FAdaptiveStreamingPlayer::DebugPrint

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 5074 · function

```
void Electra::FAdaptiveStreamingPlayer::DebugPrint(void * pPlayer,void (* pPrintFN)(void * pPlayer,const char * pFmt,...))
```

AST · строки 5074–5130

```
5076 Ветка препроцессора — #if 1
5077   Вызывает DiagnosticsCriticalSection.Lock()
5078   Объявляет — const FAccessUnitBufferInfo *pD = nullptr;
5079   Если (1)
5081     Записывает в pD значение &VideoBufferStats.StreamBuffer
5082     Вызывает pPrintFN(pPlayer, "Video buffer  : EOT %d; EOS %d; %3u AUs; %8lld bytes in; %#7.4fs", pD->bEndOfTrack, pD->bEndOfData, (uint32)pD->NumCurrentAccessUnits, (long long int)pD->CurrentMemInUse, pD->PlayableDuration.GetAsSeconds())
5083     Вызывает pPrintFN(pPlayer, "Video decoder : %2u in decoder, %zu total; EOD in %d; EOD out %d; %s", (uint32)VideoBufferStats.DecoderOutputBuffer.NumElementsInDecoder, (uint32)VideoBufferStats.DecoderOutputBuffer.OutputBufferPoolSize, VideoBufferStats.DecoderInputBuffer.bEODReached, VideoBufferStats.DecoderOutputBuffer.bEODreached, VideoBufferStats.DecoderOutputBuffer.bOutputStalled?"stalled":"not stalled")
5084     Вызывает pPrintFN(pPlayer, "Video renderer: %#7.4fs enqueued", VideoOutput.OutputHandler.IsValid() ? VideoOutput.OutputHandler->GetEnqueuedSampleDuration().GetTotalSeconds() : 0.0)
5086   Если (1)
5088     Записывает в pD значение &AudioBufferStats.StreamBuffer
5089     Вызывает pPrintFN(pPlayer, "Audio buffer  : EOT %d; EOS %d; %3u AUs; %8lld bytes in; %#7.4fs", pD->bEndOfTrack, pD->bEndOfData, (uint32)pD->NumCurrentAccessUnits, (long long int)pD->CurrentMemInUse, pD->PlayableDuration.GetAsSeconds())
5090     Вызывает pPrintFN(pPlayer, "Audio decoder : %2u in decoder, %2u total; EOD in %d; EOD out %d; %s", (uint32)AudioBufferStats.DecoderOutputBuffer.NumElementsInDecoder, (uint32)AudioBufferStats.DecoderOutputBuffer.OutputBufferPoolSize, AudioBufferStats.DecoderInputBuffer.bEODReached, AudioBufferStats.DecoderOutputBuffer.bEODreached, AudioBufferStats.DecoderOutputBuffer.bOutputStalled?"stalled":"not stalled")
5091     Вызывает pPrintFN(pPlayer, "Audio renderer: %#7.4fs enqueued", AudioOutput.OutputHandler.IsValid() ? AudioOutput.OutputHandler->GetEnqueuedSampleDuration().GetTotalSeconds() : 0.0)
5093   Если (1)
5095     Записывает в pD значение &TextBufferStats.StreamBuffer
5096     Вызывает pPrintFN(pPlayer, "Text buffer   : EOT %d; EOS %d; %3u AUs; %8lld bytes in; %#7.4fs", pD->bEndOfTrack, pD->bEndOfData, (uint32)pD->NumCurrentAccessUnits, (long long int)pD->CurrentMemInUse, pD->PlayableDuration.GetAsSeconds())
5098   Вызывает DiagnosticsCriticalSection.Unlock()
5100   Вызывает pPrintFN(pPlayer, "Player state  : %s", GetPlayerStateName(CurrentState))
5101   Вызывает pPrintFN(pPlayer, "Decoder state : %s", GetDecoderStateName(DecoderState))
5102   Вызывает pPrintFN(pPlayer, "Pipeline state: %s", GetPipelineStateName(PipelineState))
5103   Вызывает pPrintFN(pPlayer, "Stream state  : %s", GetStreamStateName(StreamState))
5104   Вызывает pPrintFN(pPlayer, "-----------------------------------")
5105   Если (auto csh = ContentSteeringHandler)
5107     Вызывает pPrintFN(pPlayer, "CDN priority: %s", (ANSICHAR*)StringCast<ANSICHAR>(static_cast<const TCHAR*>( *ContentSteeringHandler->GetCurrentCDNListForDisplay() )).Get())
5108     Вызывает pPrintFN(pPlayer, "CDN access  : %s", (ANSICHAR*)StringCast<ANSICHAR>(static_cast<const TCHAR*>( *ContentSteeringHandler->GetRecentlyAccessedCDNListForDisplay() )).Get())
5110   Объявляет — FTimeRange ActiveRange = PlaybackState.GetActivePlayRange();
5111   Объявляет — FTimeRange seekable, timeline;
5112   Вызывает GetSeekableRange(seekable)
5113   Вызывает PlaybackState.GetTimelineRange(timeline)
5114   Вызывает pPrintFN(pPlayer, " have metadata: %s", HaveMetadata() ? "Yes" : "No")
5115   Вызывает pPrintFN(pPlayer, "      duration: %.3f", GetDuration().GetAsSeconds())
5116   Вызывает pPrintFN(pPlayer, "timeline range: %.3f - %.3f", timeline.Start.GetAsSeconds(), timeline.End.GetAsSeconds())
5117   Вызывает pPrintFN(pPlayer, "seekable range: %.3f - %.3f", seekable.Start.GetAsSeconds(), seekable.End.GetAsSeconds())
5118   Вызывает pPrintFN(pPlayer, "playback range: %.3f - %.3f", ActiveRange.Start.GetAsSeconds(), ActiveRange.End.GetAsSeconds())
5119   Вызывает pPrintFN(pPlayer, " play position: [%d] %.3f", (int32) GetPlayPosition().GetSequenceIndex(), GetPlayPosition().GetAsSeconds())
5120   Вызывает pPrintFN(pPlayer, "  is buffering: %s", IsBuffering() ? "Yes" : "No")
5121   Вызывает pPrintFN(pPlayer, "    is playing: %s", IsPlaying() ? "Yes" : "No")
5122   Вызывает pPrintFN(pPlayer, "     is paused: %s", IsPaused() ? "Yes" : "No")
5123   Вызывает pPrintFN(pPlayer, "    is seeking: %s", IsSeeking() ? "Yes" : "No")
5124   Вызывает pPrintFN(pPlayer, "     has ended: %s", HasEnded() ? "Yes" : "No")
5126 Если (auto strstel = StreamSelector)
5128   Вызывает StreamSelector->DebugPrint(pPlayer, pPrintFN)
```

<a id="sym-443332"></a>

## Electra::FAdaptiveStreamingPlayer::DebugHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 5131 · function

```
void Electra::FAdaptiveStreamingPlayer::DebugHandle(void * pPlayer,void (* debugDrawPrintf)(void * pPlayer,const char * pFmt,...))
```

AST · строки 5131–5137

```
5133 Если (PointerToLatestPlayer)
5135   Вызывает PointerToLatestPlayer->DebugPrint(pPlayer, debugDrawPrintf)
```

<a id="sym-443333"></a>

## Electra::FAdaptiveStreamingPlayerWorkerThread::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 5149 · function

```
TSharedPtrTS<FAdaptiveStreamingPlayerWorkerThread> Electra::FAdaptiveStreamingPlayerWorkerThread::Create(bool bUseSharedWorkerThread)
```

AST · строки 5149–5172

```
5151 Если (bUseSharedWorkerThread)
5153   Объявляет — FScopeLock lock(&SingletonLock);
5154   Объявляет — TSharedPtrTS<FAdaptiveStreamingPlayerWorkerThread> Self = SingletonSelf.Pin();
5155   Если (!Self.IsValid())
5157     Объявляет — FAdaptiveStreamingPlayerWorkerThread* Handler = new FAdaptiveStreamingPlayerWorkerThread;
5158     Записывает в Handler->bIsDedicatedWorker значение !bUseSharedWorkerThread
5159     Вызывает Handler->StartWorkerThread()
5160     Записывает в Self значение MakeShareable(Handler)
5161     Записывает в SingletonSelf значение Self
5163   Возвращает Self
5165 Иначе
5167   Объявляет — FAdaptiveStreamingPlayerWorkerThread* Handler = new FAdaptiveStreamingPlayerWorkerThread;
5168   Записывает в Handler->bIsDedicatedWorker значение !bUseSharedWorkerThread
5169   Вызывает Handler->StartWorkerThread()
5170   Возвращает MakeShareable(Handler)
```

<a id="sym-443334"></a>

## Electra::FAdaptiveStreamingPlayerWorkerThread::~FAdaptiveStreamingPlayerWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 5174 · function

```
Electra::FAdaptiveStreamingPlayerWorkerThread::~FAdaptiveStreamingPlayerWorkerThread()
```

Передаёт управление StopWorkerThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5174–5177

```
5176 Вызывает StopWorkerThread()
```

<a id="sym-443335"></a>

## Electra::FAdaptiveStreamingPlayerWorkerThread::StartWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 5179 · function

```
void Electra::FAdaptiveStreamingPlayerWorkerThread::StartWorkerThread()
```

AST · строки 5179–5190

```
5181 Если (bIsDedicatedWorker)
5183   Вызывает WorkerThread.ThreadSetName("ElectraPlayer::Worker")
5185 Иначе
5187   Вызывает WorkerThread.ThreadSetName("ElectraPlayer::SharedWorker")
5189 Вызывает WorkerThread.ThreadStart(FMediaRunnable::FStartDelegate::CreateRaw(this, &FAdaptiveStreamingPlayerWorkerThread::WorkerThreadFN))
```

<a id="sym-443336"></a>

## Electra::FAdaptiveStreamingPlayerWorkerThread::StopWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 5192 · function

```
void Electra::FAdaptiveStreamingPlayerWorkerThread::StopWorkerThread()
```

AST · строки 5192–5198

```
5194 Записывает в bTerminate значение true
5195 Вызывает HaveWorkSignal.Signal()
5196 Вызывает WorkerThread.ThreadWaitDone()
5197 Вызывает WorkerThread.ThreadReset()
```

<a id="sym-443337"></a>

## Electra::FAdaptiveStreamingPlayerWorkerThread::WorkerThreadFN

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 5200 · function

```
void Electra::FAdaptiveStreamingPlayerWorkerThread::WorkerThreadFN()
```

AST · строки 5200–5235

```
5202 Вызывает LLM_SCOPE(ELLMTag::ElectraPlayer)
5204 Объявляет — auto RemoveInstances = [this]() -> void { FInstanceToRemove DelInstance; while(InstancesToRemove.Dequeue(DelInstance)) { PlayerInstances.Remove(DelInstance.Player); if (DelInstance.DoneSignal) { DelInstance.DoneSignal->Signal(); } } };
5217 Цикл с условием — while(!bTerminate)
5219   Вызывает HaveWorkSignal.WaitTimeoutAndReset(1000 * 20)
5221   Объявляет — FAdaptiveStreamingPlayer* NewInstance;
5222   Цикл с условием — while(InstancesToAdd.Dequeue(NewInstance))
5224     Вызывает PlayerInstances.Add(NewInstance)
5227   Цикл — for(int32 i=0; i<PlayerInstances.Num(); ++i)
5229     Вызывает PlayerInstances[i]->HandleOnce()
5232   Вызывает RemoveInstances()
5234 Вызывает RemoveInstances()
```

<a id="sym-443338"></a>

## Electra::FAdaptiveStreamingPlayerWorkerThread::WorkerThreadFN::__anoned8bf1900c02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 5205 · function

```
void Electra::FAdaptiveStreamingPlayerWorkerThread::WorkerThreadFN::__anoned8bf1900c02()
```

Лямбда AST · строки 5205–5215

```
5204 Захват лямбды — [this]
5206 Объявляет — FInstanceToRemove DelInstance;
5207 Цикл с условием — while(InstancesToRemove.Dequeue(DelInstance))
5209   Вызывает PlayerInstances.Remove(DelInstance.Player)
5210   Если (DelInstance.DoneSignal)
5212     Вызывает DelInstance.DoneSignal->Signal()
```

<a id="sym-443339"></a>

## Electra::FAdaptiveStreamingPlayerEventHandler::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 5245 · function

```
TSharedPtrTS<FAdaptiveStreamingPlayerEventHandler> Electra::FAdaptiveStreamingPlayerEventHandler::Create(bool bUseSharedWorkerThread)
```

AST · строки 5245–5266

```
5247 Если (bUseSharedWorkerThread)
5249   Объявляет — FScopeLock lock(&SingletonLock);
5250   Объявляет — TSharedPtrTS<FAdaptiveStreamingPlayerEventHandler> Self = SingletonSelf.Pin();
5251   Если (!Self.IsValid())
5253     Объявляет — FAdaptiveStreamingPlayerEventHandler* Handler = new FAdaptiveStreamingPlayerEventHandler;
5254     Вызывает Handler->StartWorkerThread()
5255     Записывает в Self значение MakeShareable(Handler)
5256     Записывает в SingletonSelf значение Self
5258   Возвращает Self
5260 Иначе
5262   Объявляет — FAdaptiveStreamingPlayerEventHandler* Handler = new FAdaptiveStreamingPlayerEventHandler;
5263   Вызывает Handler->StartWorkerThread()
5264   Возвращает MakeShareable(Handler)
```

<a id="sym-443340"></a>

## Electra::FAdaptiveStreamingPlayerEventHandler::DispatchEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 5268 · function

```
void Electra::FAdaptiveStreamingPlayerEventHandler::DispatchEvent(TSharedPtrTS<FMetricEvent> InEvent)
```

Передаёт управление EventQueue.SendMessage с аргументами InEvent. Сам вызов записан как отдельная инструкция.

AST · строки 5268–5271

```
5270 Вызывает EventQueue.SendMessage(InEvent)
```

<a id="sym-443341"></a>

## Electra::FAdaptiveStreamingPlayerEventHandler::~FAdaptiveStreamingPlayerEventHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 5273 · function

```
Electra::FAdaptiveStreamingPlayerEventHandler::~FAdaptiveStreamingPlayerEventHandler()
```

Передаёт управление StopWorkerThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5273–5276

```
5275 Вызывает StopWorkerThread()
```

<a id="sym-443342"></a>

## Electra::FAdaptiveStreamingPlayerEventHandler::StartWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 5278 · function

```
void Electra::FAdaptiveStreamingPlayerEventHandler::StartWorkerThread()
```

AST · строки 5278–5282

```
5280 Вызывает WorkerThread.ThreadSetName("ElectraPlayer::EventDispatch")
5281 Вызывает WorkerThread.ThreadStart(FMediaRunnable::FStartDelegate::CreateRaw(this, &FAdaptiveStreamingPlayerEventHandler::WorkerThreadFN))
```

<a id="sym-443343"></a>

## Electra::FAdaptiveStreamingPlayerEventHandler::StopWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 5284 · function

```
void Electra::FAdaptiveStreamingPlayerEventHandler::StopWorkerThread()
```

AST · строки 5284–5289

```
5286 Вызывает EventQueue.SendMessage(TSharedPtrTS<FMetricEvent>())
5287 Вызывает WorkerThread.ThreadWaitDone()
5288 Вызывает WorkerThread.ThreadReset()
```

<a id="sym-443344"></a>

## Electra::FAdaptiveStreamingPlayerEventHandler::WorkerThreadFN

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.cpp, строка 5291 · function

```
void Electra::FAdaptiveStreamingPlayerEventHandler::WorkerThreadFN()
```

AST · строки 5291–5314

```
5293 Вызывает LLM_SCOPE(ELLMTag::ElectraPlayer)
5294 Цикл с условием — while(1)
5296   Объявляет — TSharedPtrTS<FMetricEvent> pEvt = EventQueue.ReceiveMessage();
5297   Если (!pEvt.IsValid())
5299     Выходит из ближайшего цикла или switch — break;
5303   Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_EventWorker)
5304   Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, AdaptiveStreamingPlayer_Event)
5307   Объявляет — TSharedPtrTS<FAdaptiveStreamingPlayer> Player = pEvt->Player.Pin();
5308   Если (Player.IsValid())
5310     Вызывает Player->FireSyncEvent(pEvt)
```

<a id="sym-443345"></a>

## Electra::IAdaptiveStreamingPlayer::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 44 · prototype

```
TSharedPtr<IAdaptiveStreamingPlayer,ESPMode::ThreadSafe> Electra::IAdaptiveStreamingPlayer::Create(const FCreateParam & InCreateParameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-443346"></a>

## Electra::IAdaptiveStreamingPlayer::SetStaticResourceProviderCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 51 · prototype

```
void Electra::IAdaptiveStreamingPlayer::SetStaticResourceProviderCallback(const TSharedPtr<IAdaptiveStreamingPlayerResourceProvider,ESPMode::ThreadSafe> & InStaticResourceProvider)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443347"></a>

## Electra::IAdaptiveStreamingPlayer::AddMetricsReceiver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 57 · prototype

```
void Electra::IAdaptiveStreamingPlayer::AddMetricsReceiver(IAdaptiveStreamingPlayerMetrics * InMetricsReceiver)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443348"></a>

## Electra::IAdaptiveStreamingPlayer::RemoveMetricsReceiver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 58 · prototype

```
void Electra::IAdaptiveStreamingPlayer::RemoveMetricsReceiver(IAdaptiveStreamingPlayerMetrics * InMetricsReceiver)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443349"></a>

## Electra::IAdaptiveStreamingPlayer::AddAEMSReceiver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 64 · prototype

```
void Electra::IAdaptiveStreamingPlayer::AddAEMSReceiver(TWeakPtrTS<IAdaptiveStreamingPlayerAEMSReceiver> InReceiver,FString InForSchemeIdUri,FString InForValue,IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode InDispatchMode)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443350"></a>

## Electra::IAdaptiveStreamingPlayer::RemoveAEMSReceiver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 65 · prototype

```
void Electra::IAdaptiveStreamingPlayer::RemoveAEMSReceiver(TWeakPtrTS<IAdaptiveStreamingPlayerAEMSReceiver> InReceiver,FString InForSchemeIdUri,FString InForValue,IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode InDispatchMode)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443351"></a>

## Electra::IAdaptiveStreamingPlayer::Initialize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 71 · prototype

```
void Electra::IAdaptiveStreamingPlayer::Initialize(const FParamDict & InOptions)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443352"></a>

## Electra::IAdaptiveStreamingPlayer::ModifyOptions

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 76 · prototype

```
void Electra::IAdaptiveStreamingPlayer::ModifyOptions(const FParamDict & InOptionsToSetOrChange,const FParamDict & InOptionsToClear)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443353"></a>

## Electra::IAdaptiveStreamingPlayer::GetMediaInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 81 · prototype

```
FVariantValue Electra::IAdaptiveStreamingPlayer::GetMediaInfo(FName InKey) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443354"></a>

## Electra::IAdaptiveStreamingPlayer::SetInitialStreamAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 91 · prototype

```
void Electra::IAdaptiveStreamingPlayer::SetInitialStreamAttributes(EStreamType StreamType,FStreamSelectionAttributes InitialSelection)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443355"></a>

## Electra::IAdaptiveStreamingPlayer::EnableFrameAccurateSeeking

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 105 · prototype

```
void Electra::IAdaptiveStreamingPlayer::EnableFrameAccurateSeeking(bool bEnabled)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443356"></a>

## Electra::IAdaptiveStreamingPlayer::GetMediaSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 111 · prototype

```
TSharedPtr<FMediaSamples,ESPMode::ThreadSafe> Electra::IAdaptiveStreamingPlayer::GetMediaSamples()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443357"></a>

## Electra::IAdaptiveStreamingPlayer::LoadManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 118 · prototype

```
void Electra::IAdaptiveStreamingPlayer::LoadManifest(const FString & ManifestURL)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443358"></a>

## Electra::IAdaptiveStreamingPlayer::FSeekParam::FSeekParam

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 126 · function

```
Electra::IAdaptiveStreamingPlayer::FSeekParam::FSeekParam()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает Reset()
```

<a id="sym-443359"></a>

## Electra::IAdaptiveStreamingPlayer::FSeekParam::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 130 · function

```
void Electra::IAdaptiveStreamingPlayer::FSeekParam::Reset()
```

AST · строки 130–135

```
132 Вызывает Time.SetToInvalid()
133 Вызывает StartingBitrate.Reset()
134 Вызывает bOptimizeForScrubbing.Reset()
```

<a id="sym-443360"></a>

## Electra::IAdaptiveStreamingPlayer::SeekTo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 166 · prototype

```
void Electra::IAdaptiveStreamingPlayer::SeekTo(const FSeekParam & NewPosition)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443361"></a>

## Electra::IAdaptiveStreamingPlayer::Pause

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 169 · prototype

```
void Electra::IAdaptiveStreamingPlayer::Pause()
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443362"></a>

## Electra::IAdaptiveStreamingPlayer::Resume

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 172 · prototype

```
void Electra::IAdaptiveStreamingPlayer::Resume()
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443363"></a>

## Electra::IAdaptiveStreamingPlayer::Stop

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 175 · prototype

```
void Electra::IAdaptiveStreamingPlayer::Stop()
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443364"></a>

## Electra::IAdaptiveStreamingPlayer::SetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 205 · prototype

```
void Electra::IAdaptiveStreamingPlayer::SetPlaybackRange(const FPlaybackRange & InPlaybackRange)
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443365"></a>

## Electra::IAdaptiveStreamingPlayer::GetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 206 · prototype

```
void Electra::IAdaptiveStreamingPlayer::GetPlaybackRange(FPlaybackRange & OutPlaybackRange)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443366"></a>

## Electra::IAdaptiveStreamingPlayer::FLoopParam::FLoopParam

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 211 · function

```
Electra::IAdaptiveStreamingPlayer::FLoopParam::FLoopParam()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает Reset()
```

<a id="sym-443367"></a>

## Electra::IAdaptiveStreamingPlayer::FLoopParam::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 215 · function

```
void Electra::IAdaptiveStreamingPlayer::FLoopParam::Reset()
```

Выполняет присваивание bEnableLooping из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 215–218

```
217 Записывает в bEnableLooping значение false
```

<a id="sym-443368"></a>

## Electra::IAdaptiveStreamingPlayer::SetLooping

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 223 · prototype

```
void Electra::IAdaptiveStreamingPlayer::SetLooping(const FLoopParam & InLoopParams)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443369"></a>

## Electra::IAdaptiveStreamingPlayer::GetSupportedRates

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 254 · prototype

```
TRangeSet<double> Electra::IAdaptiveStreamingPlayer::GetSupportedRates(EPlaybackRateType InForPlayRateType)
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443370"></a>

## Electra::IAdaptiveStreamingPlayer::SetPlayRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 259 · prototype

```
void Electra::IAdaptiveStreamingPlayer::SetPlayRate(double InDesiredPlayRate,const FTrickplayParams & InParameters)
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443371"></a>

## Electra::IAdaptiveStreamingPlayer::GetPlayRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 260 · prototype

```
double Electra::IAdaptiveStreamingPlayer::GetPlayRate() const
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443372"></a>

## Electra::IAdaptiveStreamingPlayer::GetError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 267 · prototype

```
FErrorDetail Electra::IAdaptiveStreamingPlayer::GetError() const
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443373"></a>

## Electra::IAdaptiveStreamingPlayer::HaveMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 274 · prototype

```
bool Electra::IAdaptiveStreamingPlayer::HaveMetadata() const
```

Явное объявление · строки 274–274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443374"></a>

## Electra::IAdaptiveStreamingPlayer::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 276 · prototype

```
FTimeValue Electra::IAdaptiveStreamingPlayer::GetDuration() const
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443375"></a>

## Electra::IAdaptiveStreamingPlayer::GetPlayPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 278 · prototype

```
FTimeValue Electra::IAdaptiveStreamingPlayer::GetPlayPosition() const
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443376"></a>

## Electra::IAdaptiveStreamingPlayer::GetSeekableRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 280 · prototype

```
void Electra::IAdaptiveStreamingPlayer::GetSeekableRange(FTimeRange & OutRange) const
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443377"></a>

## Electra::IAdaptiveStreamingPlayer::GetTimelineRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 282 · prototype

```
void Electra::IAdaptiveStreamingPlayer::GetTimelineRange(FTimeRange & OutRange) const
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443378"></a>

## Electra::IAdaptiveStreamingPlayer::HasEnded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 284 · prototype

```
bool Electra::IAdaptiveStreamingPlayer::HasEnded() const
```

Явное объявление · строки 284–284

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443379"></a>

## Electra::IAdaptiveStreamingPlayer::IsBuffering

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 286 · prototype

```
bool Electra::IAdaptiveStreamingPlayer::IsBuffering() const
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443380"></a>

## Electra::IAdaptiveStreamingPlayer::IsSeeking

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 288 · prototype

```
bool Electra::IAdaptiveStreamingPlayer::IsSeeking() const
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443381"></a>

## Electra::IAdaptiveStreamingPlayer::IsPlaying

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 290 · prototype

```
bool Electra::IAdaptiveStreamingPlayer::IsPlaying() const
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443382"></a>

## Electra::IAdaptiveStreamingPlayer::IsPaused

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 292 · prototype

```
bool Electra::IAdaptiveStreamingPlayer::IsPaused() const
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443383"></a>

## Electra::IAdaptiveStreamingPlayer::GetLoopState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 301 · prototype

```
void Electra::IAdaptiveStreamingPlayer::GetLoopState(FLoopState & OutLoopState) const
```

Явное объявление · строки 301–301

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443384"></a>

## Electra::IAdaptiveStreamingPlayer::GetTrackMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 304 · prototype

```
void Electra::IAdaptiveStreamingPlayer::GetTrackMetadata(TArray<FTrackMetadata> & OutTrackMetadata,EStreamType StreamType) const
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443385"></a>

## Electra::IAdaptiveStreamingPlayer::GetSelectedTrackAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 307 · prototype

```
void Electra::IAdaptiveStreamingPlayer::GetSelectedTrackAttributes(FStreamSelectionAttributes & OutAttributes,EStreamType StreamType) const
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443386"></a>

## Electra::IAdaptiveStreamingPlayer::GetReplayEventState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 315 · prototype

```
void Electra::IAdaptiveStreamingPlayer::GetReplayEventState(FEventReplayState & OutReplayEventState) const
```

Явное объявление · строки 315–315

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443387"></a>

## Electra::IAdaptiveStreamingPlayer::SetBitrateCeiling

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 323 · prototype

```
void Electra::IAdaptiveStreamingPlayer::SetBitrateCeiling(int32 HighestSelectableBitrate)
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443388"></a>

## Electra::IAdaptiveStreamingPlayer::SetMaxResolution

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 327 · prototype

```
void Electra::IAdaptiveStreamingPlayer::SetMaxResolution(int32 MaxWidth,int32 MaxHeight)
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443389"></a>

## Electra::IAdaptiveStreamingPlayer::SelectTrackByAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 331 · prototype

```
void Electra::IAdaptiveStreamingPlayer::SelectTrackByAttributes(EStreamType StreamType,const FStreamSelectionAttributes & Attributes)
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443390"></a>

## Electra::IAdaptiveStreamingPlayer::DeselectTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 334 · prototype

```
void Electra::IAdaptiveStreamingPlayer::DeselectTrack(EStreamType StreamType)
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443391"></a>

## Electra::IAdaptiveStreamingPlayer::IsTrackDeselected

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 337 · prototype

```
bool Electra::IAdaptiveStreamingPlayer::IsTrackDeselected(EStreamType StreamType)
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443392"></a>

## Electra::IAdaptiveStreamingPlayer::QueryStreamBufferInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 350 · prototype

```
void Electra::IAdaptiveStreamingPlayer::QueryStreamBufferInfo(FStreamBufferInfo & OutStreamBufferInfo,EStreamType InStreamType)
```

Явное объявление · строки 350–350

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443393"></a>

## Electra::IAdaptiveStreamingPlayer::SuspendOrResumeDecoders

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 356 · prototype

```
void Electra::IAdaptiveStreamingPlayer::SuspendOrResumeDecoders(bool bSuspend,const FParamDict & InOptions)
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443394"></a>

## Electra::IAdaptiveStreamingPlayer::DebugHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 362 · prototype

```
void Electra::IAdaptiveStreamingPlayer::DebugHandle(void * pPlayer,void (* debugDrawPrintf)(void * pPlayer,const char * pFmt,...))
```

[Разбор связанной реализации](symbols-0444.md#sym-443176)

Комментарий исходника

```
-------------------------------------------------------------------------
Debug functions
```

<a id="sym-443395"></a>

## Electra::IAdaptiveStreamingPlayer::~IAdaptiveStreamingPlayer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayer.h, строка 365 · prototype

```
Electra::IAdaptiveStreamingPlayer::~IAdaptiveStreamingPlayer()
```

Явное объявление · строки 365–365

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-443396"></a>

## Electra::FAdaptiveStreamSelector::FAdaptiveStreamSelector

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 25 · prototype

```
Electra::FAdaptiveStreamSelector::FAdaptiveStreamSelector(IPlayerSessionServices * PlayerSessionServices,IPlayerABRLiveControl * InPlayerLiveControl)
```

[Разбор связанной реализации](symbols-0444.md#sym-443472)

<a id="sym-443397"></a>

## Electra::FAdaptiveStreamSelector::~FAdaptiveStreamSelector

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 26 · prototype

```
Electra::FAdaptiveStreamSelector::~FAdaptiveStreamSelector()
```

[Разбор связанной реализации](symbols-0444.md#sym-443473)

<a id="sym-443398"></a>

## Electra::FAdaptiveStreamSelector::SetFormatType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 27 · prototype

```
void Electra::FAdaptiveStreamSelector::SetFormatType(EMediaFormatType FormatType)
```

[Разбор связанной реализации](symbols-0444.md#sym-443474)

<a id="sym-443399"></a>

## Electra::FAdaptiveStreamSelector::SetBandwidthCeiling

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 28 · prototype

```
void Electra::FAdaptiveStreamSelector::SetBandwidthCeiling(int32 HighestManifestBitrate)
```

[Разбор связанной реализации](symbols-0444.md#sym-443481)

<a id="sym-443400"></a>

## Electra::FAdaptiveStreamSelector::SetMaxVideoResolution

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 29 · prototype

```
void Electra::FAdaptiveStreamSelector::SetMaxVideoResolution(int32 MaxWidth,int32 MaxHeight)
```

[Разбор связанной реализации](symbols-0444.md#sym-443482)

<a id="sym-443401"></a>

## Electra::FAdaptiveStreamSelector::SetCurrentPlaybackPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 30 · prototype

```
void Electra::FAdaptiveStreamSelector::SetCurrentPlaybackPeriod(EStreamType InStreamType,TSharedPtrTS<IManifest::IPlayPeriod> InCurrentPlayPeriod)
```

[Разбор связанной реализации](symbols-0444.md#sym-443478)

<a id="sym-443402"></a>

## Electra::FAdaptiveStreamSelector::SetBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 31 · prototype

```
void Electra::FAdaptiveStreamSelector::SetBandwidth(int64 bitsPerSecond)
```

[Разбор связанной реализации](symbols-0444.md#sym-443479)

<a id="sym-443403"></a>

## Electra::FAdaptiveStreamSelector::SetForcedNextBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 32 · prototype

```
void Electra::FAdaptiveStreamSelector::SetForcedNextBandwidth(int64 bitsPerSecond,double minBufferTimeBeforePlayback)
```

[Разбор связанной реализации](symbols-0444.md#sym-443480)

<a id="sym-443404"></a>

## Electra::FAdaptiveStreamSelector::GetMinBufferTimeForPlayback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 33 · prototype

```
FTimeValue Electra::FAdaptiveStreamSelector::GetMinBufferTimeForPlayback(EMinBufferType InBufferingType,FTimeValue InDefaultMBT)
```

Реализация для этой записи пока не установлена.

<a id="sym-443405"></a>

## Electra::FAdaptiveStreamSelector::GetRebufferAction

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 34 · prototype

```
FRebufferAction Electra::FAdaptiveStreamSelector::GetRebufferAction()
```

[Разбор связанной реализации](symbols-0444.md#sym-443491)

<a id="sym-443406"></a>

## Electra::FAdaptiveStreamSelector::PeriodicHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 35 · prototype

```
EHandlingAction Electra::FAdaptiveStreamSelector::PeriodicHandle()
```

[Разбор связанной реализации](symbols-0444.md#sym-443490)

<a id="sym-443407"></a>

## Electra::FAdaptiveStreamSelector::MarkStreamAsUnavailable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 36 · prototype

```
void Electra::FAdaptiveStreamSelector::MarkStreamAsUnavailable(const FDenylistedStream & DenylistedStream)
```

[Разбор связанной реализации](symbols-0444.md#sym-443483)

<a id="sym-443408"></a>

## Electra::FAdaptiveStreamSelector::MarkStreamAsAvailable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 37 · prototype

```
void Electra::FAdaptiveStreamSelector::MarkStreamAsAvailable(const FDenylistedStream & NoLongerDenylistedStream)
```

[Разбор связанной реализации](symbols-0444.md#sym-443484)

<a id="sym-443409"></a>

## Electra::FAdaptiveStreamSelector::PathwayChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 38 · prototype

```
void Electra::FAdaptiveStreamSelector::PathwayChanged(const FString & InNewPathway)
```

[Разбор связанной реализации](symbols-0444.md#sym-443485)

<a id="sym-443410"></a>

## Electra::FAdaptiveStreamSelector::GetLastBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 39 · prototype

```
int64 Electra::FAdaptiveStreamSelector::GetLastBandwidth()
```

[Разбор связанной реализации](symbols-0444.md#sym-443486)

<a id="sym-443411"></a>

## Electra::FAdaptiveStreamSelector::GetAverageBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 40 · prototype

```
int64 Electra::FAdaptiveStreamSelector::GetAverageBandwidth()
```

[Разбор связанной реализации](symbols-0444.md#sym-443487)

<a id="sym-443412"></a>

## Electra::FAdaptiveStreamSelector::GetAverageThroughput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 41 · prototype

```
int64 Electra::FAdaptiveStreamSelector::GetAverageThroughput()
```

[Разбор связанной реализации](symbols-0444.md#sym-443488)

<a id="sym-443413"></a>

## Electra::FAdaptiveStreamSelector::GetAverageLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 42 · prototype

```
double Electra::FAdaptiveStreamSelector::GetAverageLatency()
```

[Разбор связанной реализации](symbols-0444.md#sym-443489)

<a id="sym-443414"></a>

## Electra::FAdaptiveStreamSelector::DebugPrint

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 44 · prototype

```
void Electra::FAdaptiveStreamSelector::DebugPrint(void * pThat,void (* pPrintFN)(void * pThat,const char * pFmt,...))
```

[Разбор связанной реализации](symbols-0444.md#sym-443493)

<a id="sym-443415"></a>

## Electra::FAdaptiveStreamSelector::SelectSuitableStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 46 · prototype

```
ESegmentAction Electra::FAdaptiveStreamSelector::SelectSuitableStreams(FTimeValue & OutDelay,TSharedPtrTS<const IStreamSegment> CurrentSegment)
```

[Разбор связанной реализации](symbols-0444.md#sym-443503)

<a id="sym-443416"></a>

## Electra::FAdaptiveStreamSelector::ReportDownloadProgress

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 48 · prototype

```
FABRDownloadProgressDecision Electra::FAdaptiveStreamSelector::ReportDownloadProgress(const Metrics::FSegmentDownloadStats & SegmentDownloadStats)
```

[Разбор связанной реализации](symbols-0444.md#sym-443497)

<a id="sym-443417"></a>

## Electra::FAdaptiveStreamSelector::ReportDownloadEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 49 · prototype

```
void Electra::FAdaptiveStreamSelector::ReportDownloadEnd(const Metrics::FSegmentDownloadStats & SegmentDownloadStats)
```

[Разбор связанной реализации](symbols-0444.md#sym-443498)

<a id="sym-443418"></a>

## Electra::FAdaptiveStreamSelector::ReportBufferingStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 50 · prototype

```
void Electra::FAdaptiveStreamSelector::ReportBufferingStart(Metrics::EBufferingReason BufferingReason)
```

[Разбор связанной реализации](symbols-0444.md#sym-443499)

<a id="sym-443419"></a>

## Electra::FAdaptiveStreamSelector::ReportBufferingEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 51 · prototype

```
void Electra::FAdaptiveStreamSelector::ReportBufferingEnd(Metrics::EBufferingReason BufferingReason)
```

[Разбор связанной реализации](symbols-0444.md#sym-443500)

<a id="sym-443420"></a>

## Electra::FAdaptiveStreamSelector::ReportOpenSource

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 52 · function

```
void Electra::FAdaptiveStreamSelector::ReportOpenSource(const FString & URL)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-443421"></a>

## Electra::FAdaptiveStreamSelector::ReportReceivedMainPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 53 · function

```
void Electra::FAdaptiveStreamSelector::ReportReceivedMainPlaylist(const FString & EffectiveURL)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-443422"></a>

## Electra::FAdaptiveStreamSelector::ReportReceivedPlaylists

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 54 · function

```
void Electra::FAdaptiveStreamSelector::ReportReceivedPlaylists()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-443423"></a>

## Electra::FAdaptiveStreamSelector::ReportTracksChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 55 · function

```
void Electra::FAdaptiveStreamSelector::ReportTracksChanged()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-443424"></a>

## Electra::FAdaptiveStreamSelector::ReportPlaylistDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 56 · function

```
void Electra::FAdaptiveStreamSelector::ReportPlaylistDownload(const Metrics::FPlaylistDownloadStats & PlaylistDownloadStats)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-443425"></a>

## Electra::FAdaptiveStreamSelector::ReportBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 57 · function

```
void Electra::FAdaptiveStreamSelector::ReportBandwidth(int64 EffectiveBps,int64 ThroughputBps,double LatencyInSeconds)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-443426"></a>

## Electra::FAdaptiveStreamSelector::ReportBufferUtilization

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 58 · function

```
void Electra::FAdaptiveStreamSelector::ReportBufferUtilization(const Metrics::FBufferStats & BufferStats)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-443427"></a>

## Electra::FAdaptiveStreamSelector::ReportSegmentDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 59 · function

```
void Electra::FAdaptiveStreamSelector::ReportSegmentDownload(const Metrics::FSegmentDownloadStats & SegmentDownloadStats)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-443428"></a>

## Electra::FAdaptiveStreamSelector::ReportLicenseKey

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 60 · function

```
void Electra::FAdaptiveStreamSelector::ReportLicenseKey(const Metrics::FLicenseKeyStats & LicenseKeyStats)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-443429"></a>

## Electra::FAdaptiveStreamSelector::ReportDataAvailabilityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 61 · function

```
void Electra::FAdaptiveStreamSelector::ReportDataAvailabilityChange(const Metrics::FDataAvailabilityChange & DataAvailability)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-443430"></a>

## Electra::FAdaptiveStreamSelector::ReportVideoQualityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 62 · function

```
void Electra::FAdaptiveStreamSelector::ReportVideoQualityChange(int32 NewBitrate,int32 PreviousBitrate,bool bIsDrasticDownswitch)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-443431"></a>

## Electra::FAdaptiveStreamSelector::ReportAudioQualityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 63 · function

```
void Electra::FAdaptiveStreamSelector::ReportAudioQualityChange(int32 NewBitrate,int32 PreviousBitrate,bool bIsDrasticDownswitch)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-443432"></a>

## Electra::FAdaptiveStreamSelector::ReportDecodingFormatChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 64 · function

```
void Electra::FAdaptiveStreamSelector::ReportDecodingFormatChange(const FStreamCodecInformation & NewDecodingFormat)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-443433"></a>

## Electra::FAdaptiveStreamSelector::ReportPrerollStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 65 · function

```
void Electra::FAdaptiveStreamSelector::ReportPrerollStart()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-443434"></a>

## Electra::FAdaptiveStreamSelector::ReportPrerollEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 66 · function

```
void Electra::FAdaptiveStreamSelector::ReportPrerollEnd()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-443435"></a>

## Electra::FAdaptiveStreamSelector::ReportPlaybackStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 67 · function

```
void Electra::FAdaptiveStreamSelector::ReportPlaybackStart()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-443436"></a>

## Electra::FAdaptiveStreamSelector::ReportPlaybackPaused

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 68 · prototype

```
void Electra::FAdaptiveStreamSelector::ReportPlaybackPaused()
```

[Разбор связанной реализации](symbols-0444.md#sym-443494)

<a id="sym-443437"></a>

## Electra::FAdaptiveStreamSelector::ReportPlaybackResumed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 69 · prototype

```
void Electra::FAdaptiveStreamSelector::ReportPlaybackResumed()
```

[Разбор связанной реализации](symbols-0444.md#sym-443495)

<a id="sym-443438"></a>

## Electra::FAdaptiveStreamSelector::ReportPlaybackEnded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 70 · prototype

```
void Electra::FAdaptiveStreamSelector::ReportPlaybackEnded()
```

[Разбор связанной реализации](symbols-0444.md#sym-443496)

<a id="sym-443439"></a>

## Electra::FAdaptiveStreamSelector::ReportJumpInPlayPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 71 · function

```
void Electra::FAdaptiveStreamSelector::ReportJumpInPlayPosition(const FTimeValue & ToNewTime,const FTimeValue & FromTime,Metrics::ETimeJumpReason TimejumpReason)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-443440"></a>

## Electra::FAdaptiveStreamSelector::ReportPlaybackStopped

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 72 · function

```
void Electra::FAdaptiveStreamSelector::ReportPlaybackStopped()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-443441"></a>

## Electra::FAdaptiveStreamSelector::ReportSeekCompleted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 73 · function

```
void Electra::FAdaptiveStreamSelector::ReportSeekCompleted()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-443442"></a>

## Electra::FAdaptiveStreamSelector::ReportMediaMetadataChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 74 · function

```
void Electra::FAdaptiveStreamSelector::ReportMediaMetadataChanged(TSharedPtrTS<FMetadataParser> Metadata)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-443443"></a>

## Electra::FAdaptiveStreamSelector::ReportError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 75 · function

```
void Electra::FAdaptiveStreamSelector::ReportError(const FString & ErrorReason)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-443444"></a>

## Electra::FAdaptiveStreamSelector::ReportLogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 76 · function

```
void Electra::FAdaptiveStreamSelector::ReportLogMessage(IInfoLog::ELevel InLogLevel,const FString & LogMessage,int64 PlayerWallclockMilliseconds)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-443445"></a>

## Electra::FAdaptiveStreamSelector::ReportVideoFrameStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 77 · function

```
void Electra::FAdaptiveStreamSelector::ReportVideoFrameStats(const Metrics::FFrameStats & InFrameStats)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-443446"></a>

## Electra::FAdaptiveStreamSelector::ReportAudioFrameStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 78 · function

```
void Electra::FAdaptiveStreamSelector::ReportAudioFrameStats(const Metrics::FFrameStats & InFrameStats)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-443447"></a>

## Electra::FAdaptiveStreamSelector::HaveOptionValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 81 · function

```
bool Electra::FAdaptiveStreamSelector::HaveOptionValue(const FName & InOption)
```

Возвращает результат PlayerSessionServices->HaveOptionValue с аргументами InOption. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–82

```
82 Возвращает PlayerSessionServices->HaveOptionValue(InOption)
```

<a id="sym-443448"></a>

## Electra::FAdaptiveStreamSelector::GetOptionValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 83 · function

```
const FVariantValue Electra::FAdaptiveStreamSelector::GetOptionValue(const FName & InOption)
```

Возвращает результат PlayerSessionServices->GetOptionValue с аргументами InOption. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–84

```
84 Возвращает PlayerSessionServices->GetOptionValue(InOption)
```

<a id="sym-443449"></a>

## Electra::FAdaptiveStreamSelector::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 85 · function

```
void Electra::FAdaptiveStreamSelector::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

Передаёт управление PlayerSessionServices->PostLog с аргументами Facility::EFacility::ABR, Level, Message. Сам вызов записан как отдельная инструкция.

AST · строки 85–86

```
86 Вызывает PlayerSessionServices->PostLog(Facility::EFacility::ABR, Level, Message)
```

<a id="sym-443450"></a>

## Electra::FAdaptiveStreamSelector::GetStreamInformation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 87 · prototype

```
TSharedPtrTS<FABRStreamInformation> Electra::FAdaptiveStreamSelector::GetStreamInformation(const Metrics::FSegmentDownloadStats & FromDownloadStats)
```

[Разбор связанной реализации](symbols-0444.md#sym-443502)

<a id="sym-443451"></a>

## Electra::FAdaptiveStreamSelector::GetStreamInformations

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 88 · prototype

```
const TArray<TSharedPtrTS<FABRStreamInformation>> & Electra::FAdaptiveStreamSelector::GetStreamInformations(EStreamType InForStreamType)
```

[Разбор связанной реализации](symbols-0444.md#sym-443501)

<a id="sym-443452"></a>

## Electra::FAdaptiveStreamSelector::GetMaxStreamResolution

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 89 · function

```
FStreamCodecInformation::FResolution Electra::FAdaptiveStreamSelector::GetMaxStreamResolution()
```

AST · строки 89–90

```
90 Возвращает MaxStreamResolution
```

<a id="sym-443453"></a>

## Electra::FAdaptiveStreamSelector::GetBandwidthCeiling

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 91 · function

```
int32 Electra::FAdaptiveStreamSelector::GetBandwidthCeiling()
```

AST · строки 91–92

```
92 Возвращает BandwidthCeiling
```

<a id="sym-443454"></a>

## Electra::FAdaptiveStreamSelector::UpdateCurrentPlaybackPeriods

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 94 · prototype

```
void Electra::FAdaptiveStreamSelector::UpdateCurrentPlaybackPeriods()
```

[Разбор связанной реализации](symbols-0444.md#sym-443475)

<a id="sym-443455"></a>

## Electra::FAdaptiveStreamSelector::SelectSuitableStreamByType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 95 · prototype

```
ESegmentAction Electra::FAdaptiveStreamSelector::SelectSuitableStreamByType(FTimeValue & OutDelay,TSharedPtrTS<const IStreamSegment> CurrentSegment,TSharedPtrTS<IManifest::IPlayPeriod> CurrentPlayPeriod,EStreamType StreamType)
```

[Разбор связанной реализации](symbols-0444.md#sym-443504)

<a id="sym-443456"></a>

## Electra::FAdaptiveStreamSelector::ABRGetPlayPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 97 · function

```
FTimeValue Electra::FAdaptiveStreamSelector::ABRGetPlayPosition() const
```

Возвращает результат PlayerLiveControl->ABRGetPlayPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–98

```
98 Возвращает PlayerLiveControl->ABRGetPlayPosition()
```

<a id="sym-443457"></a>

## Electra::FAdaptiveStreamSelector::ABRGetTimeline

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 99 · function

```
FTimeRange Electra::FAdaptiveStreamSelector::ABRGetTimeline() const
```

Возвращает результат PlayerLiveControl->ABRGetTimeline без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–100

```
100 Возвращает PlayerLiveControl->ABRGetTimeline()
```

<a id="sym-443458"></a>

## Electra::FAdaptiveStreamSelector::ABRGetWallclockTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 101 · function

```
FTimeValue Electra::FAdaptiveStreamSelector::ABRGetWallclockTime() const
```

Возвращает результат PlayerLiveControl->ABRGetWallclockTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–102

```
102 Возвращает PlayerLiveControl->ABRGetWallclockTime()
```

<a id="sym-443459"></a>

## Electra::FAdaptiveStreamSelector::ABRIsLive

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 103 · function

```
bool Electra::FAdaptiveStreamSelector::ABRIsLive() const
```

Возвращает результат PlayerLiveControl->ABRIsLive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–104

```
104 Возвращает PlayerLiveControl->ABRIsLive()
```

<a id="sym-443460"></a>

## Electra::FAdaptiveStreamSelector::ABRShouldPlayOnLiveEdge

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 105 · function

```
bool Electra::FAdaptiveStreamSelector::ABRShouldPlayOnLiveEdge() const
```

Возвращает результат PlayerLiveControl->ABRShouldPlayOnLiveEdge без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–106

```
106 Возвращает PlayerLiveControl->ABRShouldPlayOnLiveEdge()
```

<a id="sym-443461"></a>

## Electra::FAdaptiveStreamSelector::ABRGetLowLatencyDescriptor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 107 · function

```
TSharedPtrTS<const FLowLatencyDescriptor> Electra::FAdaptiveStreamSelector::ABRGetLowLatencyDescriptor() const
```

Возвращает результат PlayerLiveControl->ABRGetLowLatencyDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–108

```
108 Возвращает PlayerLiveControl->ABRGetLowLatencyDescriptor()
```

<a id="sym-443462"></a>

## Electra::FAdaptiveStreamSelector::ABRGetDesiredLiveEdgeLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 109 · function

```
FTimeValue Electra::FAdaptiveStreamSelector::ABRGetDesiredLiveEdgeLatency() const
```

Возвращает результат PlayerLiveControl->ABRGetDesiredLiveEdgeLatency без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–110

```
110 Возвращает PlayerLiveControl->ABRGetDesiredLiveEdgeLatency()
```

<a id="sym-443463"></a>

## Electra::FAdaptiveStreamSelector::ABRGetLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 111 · function

```
FTimeValue Electra::FAdaptiveStreamSelector::ABRGetLatency() const
```

Возвращает результат PlayerLiveControl->ABRGetLatency без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–112

```
112 Возвращает PlayerLiveControl->ABRGetLatency()
```

<a id="sym-443464"></a>

## Electra::FAdaptiveStreamSelector::ABRGetPlaySpeed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 113 · function

```
FTimeValue Electra::FAdaptiveStreamSelector::ABRGetPlaySpeed() const
```

Возвращает результат PlayerLiveControl->ABRGetPlaySpeed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–114

```
114 Возвращает PlayerLiveControl->ABRGetPlaySpeed()
```

<a id="sym-443465"></a>

## Electra::FAdaptiveStreamSelector::ABRGetStreamBufferStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 115 · function

```
void Electra::FAdaptiveStreamSelector::ABRGetStreamBufferStats(IPlayerABRLiveControl::FABRBufferStats & OutBufferStats,EStreamType ForStream)
```

Передаёт управление PlayerLiveControl->ABRGetStreamBufferStats с аргументами OutBufferStats, ForStream. Сам вызов записан как отдельная инструкция.

AST · строки 115–116

```
116 Вызывает PlayerLiveControl->ABRGetStreamBufferStats(OutBufferStats, ForStream)
```

<a id="sym-443466"></a>

## Electra::FAdaptiveStreamSelector::ABRGetSupportedRenderRateScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 117 · function

```
FTimeRange Electra::FAdaptiveStreamSelector::ABRGetSupportedRenderRateScale()
```

Возвращает результат PlayerLiveControl->ABRGetSupportedRenderRateScale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–118

```
118 Возвращает PlayerLiveControl->ABRGetSupportedRenderRateScale()
```

<a id="sym-443467"></a>

## Electra::FAdaptiveStreamSelector::ABRSetRenderRateScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 119 · function

```
void Electra::FAdaptiveStreamSelector::ABRSetRenderRateScale(double InRenderRateScale)
```

Передаёт управление PlayerLiveControl->ABRSetRenderRateScale с аргументами InRenderRateScale. Сам вызов записан как отдельная инструкция.

AST · строки 119–120

```
120 Вызывает PlayerLiveControl->ABRSetRenderRateScale(InRenderRateScale)
```

<a id="sym-443468"></a>

## Electra::FAdaptiveStreamSelector::ABRGetRenderRateScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 121 · function

```
double Electra::FAdaptiveStreamSelector::ABRGetRenderRateScale() const
```

Возвращает результат PlayerLiveControl->ABRGetRenderRateScale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–122

```
122 Возвращает PlayerLiveControl->ABRGetRenderRateScale()
```

<a id="sym-443469"></a>

## Electra::FAdaptiveStreamSelector::ABRTriggerClockSync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 123 · function

```
void Electra::FAdaptiveStreamSelector::ABRTriggerClockSync(IPlayerABRLiveControl::EClockSyncType InClockSyncType)
```

Передаёт управление PlayerLiveControl->ABRTriggerClockSync с аргументами InClockSyncType. Сам вызов записан как отдельная инструкция.

AST · строки 123–124

```
124 Вызывает PlayerLiveControl->ABRTriggerClockSync(InClockSyncType)
```

<a id="sym-443470"></a>

## Electra::FAdaptiveStreamSelector::ABRTriggerPlaylistRefresh

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 125 · function

```
void Electra::FAdaptiveStreamSelector::ABRTriggerPlaylistRefresh()
```

Передаёт управление PlayerLiveControl->ABRTriggerPlaylistRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 125–126

```
126 Вызывает PlayerLiveControl->ABRTriggerPlaylistRefresh()
```

<a id="sym-443471"></a>

## Electra::IAdaptiveStreamSelector::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 160 · function

```
TSharedPtrTS<IAdaptiveStreamSelector> Electra::IAdaptiveStreamSelector::Create(IPlayerSessionServices * InPlayerSessionServices)
```

AST · строки 160–163

```
162 Возвращает TSharedPtrTS<IAdaptiveStreamSelector>(new FAdaptiveStreamSelector(InPlayerSessionServices, InPlayerSessionServices->GetPlayerARBControl()))
```

<a id="sym-443472"></a>

## Electra::FAdaptiveStreamSelector::FAdaptiveStreamSelector

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 172 · function

```
Electra::FAdaptiveStreamSelector::FAdaptiveStreamSelector(IPlayerSessionServices * InPlayerSessionServices,IPlayerABRLiveControl * InPlayerLiveControl)
```

AST · строки 172–177

```
173 Инициализирует — : PlayerSessionServices(InPlayerSessionServices) , PlayerLiveControl(InPlayerLiveControl)
176 Записывает в MaxStreamResolution.Width значение MaxStreamResolution.Height = 32768
```

<a id="sym-443473"></a>

## Electra::FAdaptiveStreamSelector::~FAdaptiveStreamSelector

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 183 · function

```
Electra::FAdaptiveStreamSelector::~FAdaptiveStreamSelector()
```

AST · строки 183–185

```
184 Пустое тело функции.
```

<a id="sym-443474"></a>

## Electra::FAdaptiveStreamSelector::SetFormatType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 195 · function

```
void Electra::FAdaptiveStreamSelector::SetFormatType(EMediaFormatType InFormatType)
```

AST · строки 195–218

```
198 Если (InFormatType == EMediaFormatType::ISOBMFF || InFormatType == EMediaFormatType::MKV)
200   Вызывает ABRMethod.Reset(IABRFixedStream::Create(this, InFormatType, EABRPresentationType::OnDemand))
202 Иначе
204   Объявляет — EABRPresentationType PresentationType;
206   Если (!PlayerLiveControl->ABRIsLive())
208     Записывает в PresentationType значение EABRPresentationType::OnDemand
209     Вызывает ABRMethod.Reset(IABROnDemandPlus::Create(this, InFormatType, PresentationType))
212   Иначе
214     Записывает в PresentationType значение PlayerLiveControl->ABRGetLowLatencyDescriptor().IsValid() ? EABRPresentationType::LowLatency : EABRPresentationType::Live
215     Вызывает ABRMethod.Reset(IABRLiveStream::Create(this, InFormatType, PresentationType))
```

<a id="sym-443475"></a>

## Electra::FAdaptiveStreamSelector::UpdateCurrentPlaybackPeriods

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 220 · function

```
void Electra::FAdaptiveStreamSelector::UpdateCurrentPlaybackPeriods()
```

AST · строки 220–327

```
222 Объявляет — FScopeLock lock(&AccessMutex);
223 Если (CurrentPlayPeriodVideo.IsValid())
225   Объявляет — TSharedPtrTS<ITimelineMediaAsset> Asset = CurrentPlayPeriodVideo->GetMediaAsset();
226   Если (Asset.IsValid())
228     Записывает в CurrentVideoAdaptationSetID значение CurrentPlayPeriodVideo->GetSelectedAdaptationSetID(EStreamType::Video)
229     Вызывает StreamInformationVideo.Empty()
231     Если (!CurrentVideoAdaptationSetID.IsEmpty())
233       Цикл — for(int32 nA=0, maxA=Asset->GetNumberOfAdaptationSets(EStreamType::Video); nA<maxA; ++nA)
235         Объявляет — TSharedPtrTS<IPlaybackAssetAdaptationSet> Adapt = Asset->GetAdaptationSetByTypeAndIndex(EStreamType::Video, nA);
236         Если (CurrentVideoAdaptationSetID.Equals(Adapt->GetUniqueIdentifier()))
238           Объявляет — bool bLowLatency = Adapt->IsLowLatencyEnabled();
239           Цикл — for(int32 i=0, iMax=Adapt->GetNumberOfRepresentations(); i<iMax; ++i)
241             Объявляет — TSharedPtrTS<IPlaybackAssetRepresentation> Repr = Adapt->GetRepresentationByIndex(i);
242             Объявляет — TSharedPtrTS<FABRStreamInformation> si = MakeSharedTS<FABRStreamInformation>();
243             Записывает в si->AdaptationSetUniqueID значение Adapt->GetUniqueIdentifier()
244             Записывает в si->RepresentationUniqueID значение Repr->GetUniqueIdentifier()
245             Записывает в si->Bitrate значение Repr->GetBitrate()
246             Записывает в si->QualityIndex значение Repr->GetQualityIndex()
247             Записывает в si->bLowLatencyEnabled значение bLowLatency
248             Если (Repr->GetCodecInformation().IsVideoCodec())
250               Записывает в si->Resolution значение Repr->GetCodecInformation().GetResolution()
252             Вызывает StreamInformationVideo.Push(si)
255           Вызывает StreamInformationVideo.StableSort([](const TSharedPtrTS<FABRStreamInformation>& a, const TSharedPtrTS<FABRStreamInformation>& b) { return a->Bitrate < b->Bitrate; })
261           Вызывает PlayerSessionServices->GetCMCDHandler()->SetPlayableBitrateRange(EStreamType::Video, StreamInformationVideo.Num() ? StreamInformationVideo[0]->Bitrate : 0, StreamInformationVideo.Num() ? StreamInformationVideo.Last()->Bitrate : 0)
262           Выходит из ближайшего цикла или switch — break;
268 Иначе
270   Вызывает CurrentVideoAdaptationSetID.Empty()
271   Вызывает StreamInformationVideo.Empty()
274 Если (CurrentPlayPeriodAudio.IsValid())
276   Объявляет — TSharedPtrTS<ITimelineMediaAsset> Asset = CurrentPlayPeriodAudio->GetMediaAsset();
277   Если (Asset.IsValid())
279     Записывает в CurrentAudioAdaptationSetID значение CurrentPlayPeriodAudio->GetSelectedAdaptationSetID(EStreamType::Audio)
280     Вызывает StreamInformationAudio.Empty()
282     Если (!CurrentAudioAdaptationSetID.IsEmpty())
284       Цикл — for(int32 nA=0, maxA=Asset->GetNumberOfAdaptationSets(EStreamType::Audio); nA<maxA; ++nA)
286         Объявляет — TSharedPtrTS<IPlaybackAssetAdaptationSet> Adapt = Asset->GetAdaptationSetByTypeAndIndex(EStreamType::Audio, nA);
287         Если (CurrentAudioAdaptationSetID.Equals(Adapt->GetUniqueIdentifier()))
289           Объявляет — bool bLowLatency = Adapt->IsLowLatencyEnabled();
290           Цикл — for(int32 i=0, iMax=Adapt->GetNumberOfRepresentations(); i<iMax; ++i)
292             Объявляет — TSharedPtrTS<IPlaybackAssetRepresentation> Repr = Adapt->GetRepresentationByIndex(i);
293             Объявляет — TSharedPtrTS<FABRStreamInformation> si = MakeSharedTS<FABRStreamInformation>();
294             Записывает в si->AdaptationSetUniqueID значение Adapt->GetUniqueIdentifier()
295             Записывает в si->RepresentationUniqueID значение Repr->GetUniqueIdentifier()
296             Записывает в si->Bitrate значение Repr->GetBitrate()
297             Записывает в si->QualityIndex значение Repr->GetQualityIndex()
298             Записывает в si->bLowLatencyEnabled значение bLowLatency
299             Вызывает StreamInformationAudio.Push(si)
302           Вызывает StreamInformationAudio.StableSort([](const TSharedPtrTS<FABRStreamInformation>& a, const TSharedPtrTS<FABRStreamInformation>& b) { return a->Bitrate < b->Bitrate; })
308           Вызывает PlayerSessionServices->GetCMCDHandler()->SetPlayableBitrateRange(EStreamType::Audio, StreamInformationAudio.Num() ? StreamInformationAudio[0]->Bitrate : 0, StreamInformationAudio.Num() ? StreamInformationAudio.Last()->Bitrate : 0)
309           Выходит из ближайшего цикла или switch — break;
315 Иначе
317   Вызывает CurrentAudioAdaptationSetID.Empty()
318   Вызывает StreamInformationAudio.Empty()
322 Если (ABRMethod.IsValid())
324   Вызывает ABRMethod->RepresentationsChanged(EStreamType::Video, CurrentPlayPeriodVideo)
325   Вызывает ABRMethod->RepresentationsChanged(EStreamType::Audio, CurrentPlayPeriodAudio)
```

<a id="sym-443476"></a>

## Electra::FAdaptiveStreamSelector::UpdateCurrentPlaybackPeriods::__anonf17831050102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 256 · function

```
Electra::FAdaptiveStreamSelector::UpdateCurrentPlaybackPeriods::__anonf17831050102(const TSharedPtrTS<FABRStreamInformation>& a, const TSharedPtrTS<FABRStreamInformation>& b)
```

Лямбда AST · строки 256–258

```
255 Захват лямбды — []
257 Возвращает a->Bitrate < b->Bitrate
```

<a id="sym-443477"></a>

## Electra::FAdaptiveStreamSelector::UpdateCurrentPlaybackPeriods::__anonf17831050202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 303 · function

```
Electra::FAdaptiveStreamSelector::UpdateCurrentPlaybackPeriods::__anonf17831050202(const TSharedPtrTS<FABRStreamInformation>& a, const TSharedPtrTS<FABRStreamInformation>& b)
```

Лямбда AST · строки 303–305

```
302 Захват лямбды — []
304 Возвращает a->Bitrate < b->Bitrate
```

<a id="sym-443478"></a>

## Electra::FAdaptiveStreamSelector::SetCurrentPlaybackPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 336 · function

```
void Electra::FAdaptiveStreamSelector::SetCurrentPlaybackPeriod(EStreamType InStreamType,TSharedPtrTS<IManifest::IPlayPeriod> InCurrentPlayPeriod)
```

AST · строки 336–348

```
338 Объявляет — FScopeLock lock(&AccessMutex);
339 Если (InStreamType == EStreamType::Video)
341   Записывает в CurrentPlayPeriodVideo значение InCurrentPlayPeriod
343 Иначе
343   Если (InStreamType == EStreamType::Audio)
345     Записывает в CurrentPlayPeriodAudio значение InCurrentPlayPeriod
347 Вызывает UpdateCurrentPlaybackPeriods()
```

<a id="sym-443479"></a>

## Electra::FAdaptiveStreamSelector::SetBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 356 · function

```
void Electra::FAdaptiveStreamSelector::SetBandwidth(int64 InBitsPerSecond)
```

AST · строки 356–360

```
358 Вызывает check(ABRMethod.IsValid())
359 Вызывает ABRMethod->SetBandwidth(InBitsPerSecond)
```

<a id="sym-443480"></a>

## Electra::FAdaptiveStreamSelector::SetForcedNextBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 370 · function

```
void Electra::FAdaptiveStreamSelector::SetForcedNextBandwidth(int64 InBitsPerSecond,double InMinBufferTimeBeforePlayback)
```

AST · строки 370–374

```
372 Вызывает check(ABRMethod.IsValid())
373 Вызывает ABRMethod->SetForcedNextBandwidth(InBitsPerSecond, InMinBufferTimeBeforePlayback)
```

<a id="sym-443481"></a>

## Electra::FAdaptiveStreamSelector::SetBandwidthCeiling

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 382 · function

```
void Electra::FAdaptiveStreamSelector::SetBandwidthCeiling(int32 InHighestManifestBitrate)
```

AST · строки 382–386

```
384 Объявляет — FScopeLock lock(&AccessMutex);
385 Записывает в BandwidthCeiling значение InHighestManifestBitrate > 0 ? InHighestManifestBitrate : 0x7fffffff
```

<a id="sym-443482"></a>

## Electra::FAdaptiveStreamSelector::SetMaxVideoResolution

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 395 · function

```
void Electra::FAdaptiveStreamSelector::SetMaxVideoResolution(int32 InMaxWidth,int32 InMaxHeight)
```

AST · строки 395–400

```
397 Объявляет — FScopeLock lock(&AccessMutex);
398 Записывает в MaxStreamResolution.Width значение InMaxWidth
399 Записывает в MaxStreamResolution.Height значение InMaxHeight
```

<a id="sym-443483"></a>

## Electra::FAdaptiveStreamSelector::MarkStreamAsUnavailable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 410 · function

```
void Electra::FAdaptiveStreamSelector::MarkStreamAsUnavailable(const FDenylistedStream & InDenylistedStream)
```

AST · строки 410–414

```
412 Объявляет — FScopeLock lock(&AccessMutex);
413 Вызывает DenylistedExternally.Push(InDenylistedStream)
```

<a id="sym-443484"></a>

## Electra::FAdaptiveStreamSelector::MarkStreamAsAvailable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 423 · function

```
void Electra::FAdaptiveStreamSelector::MarkStreamAsAvailable(const FDenylistedStream & InNoLongerDenylistedStream)
```

AST · строки 423–427

```
425 Объявляет — FScopeLock lock(&AccessMutex);
426 Вызывает DenylistedExternally.Remove(InNoLongerDenylistedStream)
```

<a id="sym-443485"></a>

## Electra::FAdaptiveStreamSelector::PathwayChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 437 · function

```
void Electra::FAdaptiveStreamSelector::PathwayChanged(const FString & InNewPathway)
```

Передаёт управление UpdateCurrentPlaybackPeriods без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 437–440

```
439 Вызывает UpdateCurrentPlaybackPeriods()
```

<a id="sym-443486"></a>

## Electra::FAdaptiveStreamSelector::GetLastBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 446 · function

```
int64 Electra::FAdaptiveStreamSelector::GetLastBandwidth()
```

AST · строки 446–449

```
448 Возвращает ABRMethod.IsValid() ? ABRMethod->GetLastBandwidth() : 0
```

<a id="sym-443487"></a>

## Electra::FAdaptiveStreamSelector::GetAverageBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 455 · function

```
int64 Electra::FAdaptiveStreamSelector::GetAverageBandwidth()
```

AST · строки 455–458

```
457 Возвращает ABRMethod.IsValid() ? ABRMethod->GetAverageBandwidth() : 0
```

<a id="sym-443488"></a>

## Electra::FAdaptiveStreamSelector::GetAverageThroughput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 464 · function

```
int64 Electra::FAdaptiveStreamSelector::GetAverageThroughput()
```

AST · строки 464–467

```
466 Возвращает ABRMethod.IsValid() ? ABRMethod->GetAverageThroughput() : 0
```

<a id="sym-443489"></a>

## Electra::FAdaptiveStreamSelector::GetAverageLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 473 · function

```
double Electra::FAdaptiveStreamSelector::GetAverageLatency()
```

AST · строки 473–476

```
475 Возвращает ABRMethod.IsValid() ? ABRMethod->GetAverageLatency() : 0.0
```

<a id="sym-443490"></a>

## Electra::FAdaptiveStreamSelector::PeriodicHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 479 · function

```
IAdaptiveStreamSelector::EHandlingAction Electra::FAdaptiveStreamSelector::PeriodicHandle()
```

AST · строки 479–482

```
481 Возвращает ABRMethod.IsValid() ? ABRMethod->PeriodicHandle() : IAdaptiveStreamSelector::EHandlingAction::None
```

<a id="sym-443491"></a>

## Electra::FAdaptiveStreamSelector::GetRebufferAction

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 484 · function

```
IAdaptiveStreamSelector::FRebufferAction Electra::FAdaptiveStreamSelector::GetRebufferAction()
```

AST · строки 484–487

```
486 Возвращает ABRMethod.IsValid() ? ABRMethod->GetRebufferAction() : IAdaptiveStreamSelector::FRebufferAction()
```

<a id="sym-443492"></a>

## Electra::FAdaptiveStreamSelector::GetMinBufferTimeForPlayback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 489 · function

```
FTimeValue Electra::FAdaptiveStreamSelector::GetMinBufferTimeForPlayback(IAdaptiveStreamSelector::EMinBufferType InBufferingType,FTimeValue InDefaultMBT)
```

AST · строки 489–492

```
491 Возвращает ABRMethod.IsValid() ? ABRMethod->GetMinBufferTimeForPlayback(InBufferingType, InDefaultMBT) : FTimeValue()
```

<a id="sym-443493"></a>

## Electra::FAdaptiveStreamSelector::DebugPrint

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 494 · function

```
void Electra::FAdaptiveStreamSelector::DebugPrint(void * pThat,void (* pPrintFN)(void * pThat,const char * pFmt,...))
```

AST · строки 494–500

```
496 Если (ABRMethod.IsValid())
498   Вызывает ABRMethod->DebugPrint(pThat, pPrintFN)
```

<a id="sym-443494"></a>

## Electra::FAdaptiveStreamSelector::ReportPlaybackPaused

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 503 · function

```
void Electra::FAdaptiveStreamSelector::ReportPlaybackPaused()
```

AST · строки 503–509

```
505 Если (ABRMethod.IsValid())
507   Вызывает ABRMethod->ReportPlaybackPaused()
```

<a id="sym-443495"></a>

## Electra::FAdaptiveStreamSelector::ReportPlaybackResumed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 511 · function

```
void Electra::FAdaptiveStreamSelector::ReportPlaybackResumed()
```

AST · строки 511–517

```
513 Если (ABRMethod.IsValid())
515   Вызывает ABRMethod->ReportPlaybackResumed()
```

<a id="sym-443496"></a>

## Electra::FAdaptiveStreamSelector::ReportPlaybackEnded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 519 · function

```
void Electra::FAdaptiveStreamSelector::ReportPlaybackEnded()
```

AST · строки 519–525

```
521 Если (ABRMethod.IsValid())
523   Вызывает ABRMethod->ReportPlaybackEnded()
```

<a id="sym-443497"></a>

## Electra::FAdaptiveStreamSelector::ReportDownloadProgress

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 527 · function

```
FABRDownloadProgressDecision Electra::FAdaptiveStreamSelector::ReportDownloadProgress(const Metrics::FSegmentDownloadStats & SegmentDownloadStats)
```

AST · строки 527–531

```
529 Вызывает check(ABRMethod.IsValid())
530 Возвращает ABRMethod->ReportDownloadProgress(SegmentDownloadStats)
```

<a id="sym-443498"></a>

## Electra::FAdaptiveStreamSelector::ReportDownloadEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 533 · function

```
void Electra::FAdaptiveStreamSelector::ReportDownloadEnd(const Metrics::FSegmentDownloadStats & SegmentDownloadStats)
```

AST · строки 533–537

```
535 Вызывает check(ABRMethod.IsValid())
536 Вызывает ABRMethod->ReportDownloadEnd(SegmentDownloadStats)
```

<a id="sym-443499"></a>

## Electra::FAdaptiveStreamSelector::ReportBufferingStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 539 · function

```
void Electra::FAdaptiveStreamSelector::ReportBufferingStart(Metrics::EBufferingReason BufferingReason)
```

AST · строки 539–543

```
541 Вызывает check(ABRMethod.IsValid())
542 Вызывает ABRMethod->ReportBufferingStart(BufferingReason)
```

<a id="sym-443500"></a>

## Electra::FAdaptiveStreamSelector::ReportBufferingEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 545 · function

```
void Electra::FAdaptiveStreamSelector::ReportBufferingEnd(Metrics::EBufferingReason BufferingReason)
```

AST · строки 545–549

```
547 Вызывает check(ABRMethod.IsValid())
548 Вызывает ABRMethod->ReportBufferingEnd(BufferingReason)
```

<a id="sym-443501"></a>

## Electra::FAdaptiveStreamSelector::GetStreamInformations

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 551 · function

```
const TArray<TSharedPtrTS<FABRStreamInformation>> & Electra::FAdaptiveStreamSelector::GetStreamInformations(EStreamType InForStreamType)
```

Границы Ctags · строки 551–554

```
553 Возвращает InForStreamType == EStreamType::Video ? StreamInformationVideo : StreamInformationAudio
```

<a id="sym-443502"></a>

## Electra::FAdaptiveStreamSelector::GetStreamInformation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 556 · function

```
TSharedPtrTS<FABRStreamInformation> Electra::FAdaptiveStreamSelector::GetStreamInformation(const Metrics::FSegmentDownloadStats & FromDownloadStats)
```

AST · строки 556–582

```
558 Объявляет — FScopeLock lock(&AccessMutex);
559 Объявляет — const TArray<TSharedPtrTS<FABRStreamInformation>>* StreamInfos = nullptr;
560 Если (FromDownloadStats.StreamType == EStreamType::Video)
562   Записывает в StreamInfos значение &StreamInformationVideo
564 Иначе
564   Если (FromDownloadStats.StreamType == EStreamType::Audio)
566     Записывает в StreamInfos значение &StreamInformationAudio
568 Если (StreamInfos)
570   Цикл — for(int32 i=0, iMax=StreamInfos->Num(); i<iMax; ++i)
572     Если (FromDownloadStats.AdaptationSetID == (*StreamInfos)[i]->AdaptationSetUniqueID && FromDownloadStats.RepresentationID == (*StreamInfos)[i]->RepresentationUniqueID && //FromDownloadStats.CDN == (*StreamInfos)[i]->CDN && 1)
577       Возвращает (*StreamInfos)[i]
581 Возвращает nullptr
```

<a id="sym-443503"></a>

## Electra::FAdaptiveStreamSelector::SelectSuitableStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 593 · function

```
IAdaptiveStreamSelector::ESegmentAction Electra::FAdaptiveStreamSelector::SelectSuitableStreams(FTimeValue & OutDelay,TSharedPtrTS<const IStreamSegment> CurrentSegment)
```

AST · строки 593–663

```
595 Объявляет — FTimeValue TimeNow = PlayerSessionServices->GetSynchronizedUTCTime()->GetTime();
598 Вызывает OutDelay.SetToZero()
601 Вызывает AccessMutex.Lock()
602 Цикл — for(int32 i=0, iMax=StreamInformationVideo.Num(); i<iMax; ++i)
604   Если (StreamInformationVideo[i]->Health.BecomesAvailableAgainAtUTC <= TimeNow)
606     Вызывает StreamInformationVideo[i]->Health.BecomesAvailableAgainAtUTC.SetToZero()
609 Цикл — for(int32 i=0, iMax=StreamInformationAudio.Num(); i<iMax; ++i)
611   Если (StreamInformationAudio[i]->Health.BecomesAvailableAgainAtUTC <= TimeNow)
613     Вызывает StreamInformationAudio[i]->Health.BecomesAvailableAgainAtUTC.SetToZero()
616 Вызывает AccessMutex.Unlock()
619 Объявляет — TSharedPtrTS<IManifest::IPlayPeriod> CurrentPlayPeriod;
620 Объявляет — EStreamType StreamType = CurrentSegment.IsValid() ? CurrentSegment->GetType() : StreamInformationVideo.Num() ? EStreamType::Video : EStreamType::Audio;
621 Если (StreamType == EStreamType::Video)
623   Записывает в CurrentPlayPeriod значение CurrentPlayPeriodVideo
625 Иначе
625   Если (StreamType == EStreamType::Audio)
627     Записывает в CurrentPlayPeriod значение CurrentPlayPeriodAudio
630 Если (!CurrentPlayPeriod.IsValid())
632   Возвращает ESegmentAction::FetchNext
636 Если (CurrentSegment.IsValid())
638   Возвращает SelectSuitableStreamByType(OutDelay, CurrentSegment, CurrentPlayPeriod, StreamType)
640 Иначе
643   Если (StreamInformationVideo.IsEmpty() && StreamInformationAudio.IsEmpty())
645     Возвращает IAdaptiveStreamSelector::ESegmentAction::Fail
647   Объявляет — ESegmentAction ActionV = ESegmentAction::FetchNext;
648   Объявляет — ESegmentAction ActionA = ESegmentAction::FetchNext;
649   Если (StreamInformationVideo.Num())
651     Записывает в ActionV значение SelectSuitableStreamByType(OutDelay, CurrentSegment, CurrentPlayPeriodVideo, EStreamType::Video)
653   Если (StreamInformationAudio.Num())
655     Записывает в ActionA значение SelectSuitableStreamByType(OutDelay, CurrentSegment, CurrentPlayPeriodAudio, EStreamType::Audio)
657   Если (ActionV == IAdaptiveStreamSelector::ESegmentAction::Fail || ActionA == IAdaptiveStreamSelector::ESegmentAction::Fail)
659     Возвращает IAdaptiveStreamSelector::ESegmentAction::Fail
661   Возвращает StreamInformationVideo.Num() ? ActionV : ActionA
```

<a id="sym-443504"></a>

## Electra::FAdaptiveStreamSelector::SelectSuitableStreamByType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.cpp, строка 665 · function

```
IAdaptiveStreamSelector::ESegmentAction Electra::FAdaptiveStreamSelector::SelectSuitableStreamByType(FTimeValue & OutDelay,TSharedPtrTS<const IStreamSegment> CurrentSegment,TSharedPtrTS<IManifest::IPlayPeriod> CurrentPlayPeriod,EStreamType StreamType)
```

AST · строки 665–754

```
667 Объявляет — FTimeValue TimeNow = PlayerSessionServices->GetSynchronizedUTCTime()->GetTime();
670 Объявляет — TArray<TSharedPtrTS<FABRStreamInformation>> CandidateRepresentations;
671 Вызывает ABRMethod->PrepareStreamCandidateList(CandidateRepresentations, StreamType, CurrentPlayPeriod, TimeNow)
673 Если (CandidateRepresentations.Num() == 0)
675   Возвращает ESegmentAction::FetchNext
679 Объявляет — IAdaptiveStreamSelector::ESegmentAction NextSegmentAction = ABRMethod->EvaluateForError(CandidateRepresentations, StreamType, OutDelay, CurrentPlayPeriod, CurrentSegment, TimeNow);
681 Если (NextSegmentAction != IAdaptiveStreamSelector::ESegmentAction::FetchNext)
683   Возвращает NextSegmentAction
687 Объявляет — TSharedPtrTS<ITimelineMediaAsset> Asset = CurrentPlayPeriod->GetMediaAsset();
688 Если (Asset.IsValid())
690   Объявляет — FString AdaptationSetId = CurrentPlayPeriod->GetSelectedAdaptationSetID(StreamType);
691   Если (!AdaptationSetId.IsEmpty())
693     Цикл — for(int32 nA=0, maxA=Asset->GetNumberOfAdaptationSets(StreamType); nA<maxA; ++nA)
695       Объявляет — TSharedPtrTS<IPlaybackAssetAdaptationSet> Adapt = Asset->GetAdaptationSetByTypeAndIndex(StreamType, nA);
696       Если (!AdaptationSetId.Equals(Adapt->GetUniqueIdentifier()))
698         Переходит к следующей итерации — continue;
700       Цикл — for(int32 i=0; i<CandidateRepresentations.Num(); ++i)
702         Объявляет — TSharedPtrTS<IPlaybackAssetRepresentation> Repr = Adapt->GetRepresentationByUniqueIdentifier(CandidateRepresentations[i]->RepresentationUniqueID);
703         Если (Repr.IsValid() && !Repr->CanBePlayed())
705           Вызывает CandidateRepresentations.RemoveAt(i)
706           Операция — --i
709       Выходит из ближайшего цикла или switch — break;
715 Записывает в NextSegmentAction значение ABRMethod->EvaluateForQuality(CandidateRepresentations, StreamType, OutDelay, CurrentPlayPeriod, CurrentSegment, TimeNow)
716 Если (NextSegmentAction != IAdaptiveStreamSelector::ESegmentAction::FetchNext)
718   Возвращает NextSegmentAction
722 Цикл — for(int32 i=0; i<CandidateRepresentations.Num(); ++i)
724   Если (!CandidateRepresentations[i]->Health.BecomesAvailableAgainAtUTC.IsValid() || (CandidateRepresentations[i]->Health.BecomesAvailableAgainAtUTC.IsValid() && CandidateRepresentations[i]->Health.BecomesAvailableAgainAtUTC > TimeNow))
727     Вызывает CandidateRepresentations.RemoveAt(i)
728     Операция — --i
733 Вызывает AccessMutex.Lock()
734 Если (DenylistedExternally.Num())
736   Цикл — for(int32 j=0; j<CandidateRepresentations.Num(); ++j)
738     Цикл — for(int32 i=0, iMax=DenylistedExternally.Num(); i<iMax; ++i)
740       Если (CandidateRepresentations[j]->AdaptationSetUniqueID == DenylistedExternally[i].AdaptationSetUniqueID && CandidateRepresentations[j]->RepresentationUniqueID == DenylistedExternally[i].RepresentationUniqueID)
743         Вызывает CandidateRepresentations.RemoveAt(j)
744         Операция — --j
745         Выходит из ближайшего цикла или switch — break;
750 Вызывает AccessMutex.Unlock()
753 Возвращает ABRMethod->PerformSelection(CandidateRepresentations, StreamType, OutDelay, CurrentPlayPeriod, CurrentSegment, TimeNow)
```

<a id="sym-443505"></a>

## Electra::IPlayerABRLiveControl::~IPlayerABRLiveControl

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 20 · prototype

```
Electra::IPlayerABRLiveControl::~IPlayerABRLiveControl()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-443506"></a>

## Electra::IPlayerABRLiveControl::ABRGetPlayPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 23 · prototype

```
FTimeValue Electra::IPlayerABRLiveControl::ABRGetPlayPosition() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443507"></a>

## Electra::IPlayerABRLiveControl::ABRGetTimeline

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 26 · prototype

```
FTimeRange Electra::IPlayerABRLiveControl::ABRGetTimeline() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443508"></a>

## Electra::IPlayerABRLiveControl::ABRGetWallclockTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 29 · prototype

```
FTimeValue Electra::IPlayerABRLiveControl::ABRGetWallclockTime() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443509"></a>

## Electra::IPlayerABRLiveControl::ABRIsLive

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 32 · prototype

```
bool Electra::IPlayerABRLiveControl::ABRIsLive() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443510"></a>

## Electra::IPlayerABRLiveControl::ABRShouldPlayOnLiveEdge

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 35 · prototype

```
bool Electra::IPlayerABRLiveControl::ABRShouldPlayOnLiveEdge() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443511"></a>

## Electra::IPlayerABRLiveControl::ABRGetLowLatencyDescriptor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 38 · prototype

```
TSharedPtrTS<const FLowLatencyDescriptor> Electra::IPlayerABRLiveControl::ABRGetLowLatencyDescriptor() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443512"></a>

## Electra::IPlayerABRLiveControl::ABRGetDesiredLiveEdgeLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 41 · prototype

```
FTimeValue Electra::IPlayerABRLiveControl::ABRGetDesiredLiveEdgeLatency() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443513"></a>

## Electra::IPlayerABRLiveControl::ABRGetLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 44 · prototype

```
FTimeValue Electra::IPlayerABRLiveControl::ABRGetLatency() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443514"></a>

## Electra::IPlayerABRLiveControl::ABRGetPlaySpeed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 47 · prototype

```
FTimeValue Electra::IPlayerABRLiveControl::ABRGetPlaySpeed() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443515"></a>

## Electra::IPlayerABRLiveControl::ABRGetStreamBufferStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 56 · prototype

```
void Electra::IPlayerABRLiveControl::ABRGetStreamBufferStats(FABRBufferStats & OutBufferStats,EStreamType ForStream)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443516"></a>

## Electra::IPlayerABRLiveControl::ABRGetSupportedRenderRateScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 58 · prototype

```
FTimeRange Electra::IPlayerABRLiveControl::ABRGetSupportedRenderRateScale()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443517"></a>

## Electra::IPlayerABRLiveControl::ABRSetRenderRateScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 59 · prototype

```
void Electra::IPlayerABRLiveControl::ABRSetRenderRateScale(double InRenderRateScale)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443518"></a>

## Electra::IPlayerABRLiveControl::ABRGetRenderRateScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 60 · prototype

```
double Electra::IPlayerABRLiveControl::ABRGetRenderRateScale() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443519"></a>

## Electra::IPlayerABRLiveControl::ABRTriggerClockSync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 67 · prototype

```
void Electra::IPlayerABRLiveControl::ABRTriggerClockSync(EClockSyncType InClockSyncType)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443520"></a>

## Electra::IPlayerABRLiveControl::ABRTriggerPlaylistRefresh

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 69 · prototype

```
void Electra::IPlayerABRLiveControl::ABRTriggerPlaylistRefresh()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443521"></a>

## Electra::IAdaptiveStreamSelector::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 77 · prototype

```
TSharedPtrTS<IAdaptiveStreamSelector> Electra::IAdaptiveStreamSelector::Create(IPlayerSessionServices * PlayerSessionServices)
```

[Разбор связанной реализации](symbols-0444.md#sym-443471)

Комментарий исходника

```
! Create an instance of this class
```

<a id="sym-443522"></a>

## Electra::IAdaptiveStreamSelector::~IAdaptiveStreamSelector

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 78 · prototype

```
Electra::IAdaptiveStreamSelector::~IAdaptiveStreamSelector()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-443523"></a>

## Electra::IAdaptiveStreamSelector::SetFormatType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 80 · prototype

```
void Electra::IAdaptiveStreamSelector::SetFormatType(EMediaFormatType FormatType)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443524"></a>

## Electra::IAdaptiveStreamSelector::SetCurrentPlaybackPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 83 · prototype

```
void Electra::IAdaptiveStreamSelector::SetCurrentPlaybackPeriod(EStreamType InStreamType,TSharedPtrTS<IManifest::IPlayPeriod> CurrentPlayPeriod)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443525"></a>

## Electra::IAdaptiveStreamSelector::SetBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 86 · prototype

```
void Electra::IAdaptiveStreamSelector::SetBandwidth(int64 bitsPerSecond)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443526"></a>

## Electra::IAdaptiveStreamSelector::SetForcedNextBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 89 · prototype

```
void Electra::IAdaptiveStreamSelector::SetForcedNextBandwidth(int64 bitsPerSecond,double minBufferTimeBeforePlayback)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443527"></a>

## Electra::IAdaptiveStreamSelector::GetMinBufferTimeForPlayback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 97 · prototype

```
FTimeValue Electra::IAdaptiveStreamSelector::GetMinBufferTimeForPlayback(EMinBufferType InBufferingType,FTimeValue InDefaultMBT)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443528"></a>

## Electra::IAdaptiveStreamSelector::PeriodicHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 105 · prototype

```
EHandlingAction Electra::IAdaptiveStreamSelector::PeriodicHandle()
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443529"></a>

## Electra::IAdaptiveStreamSelector::GetRebufferAction

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 122 · prototype

```
FRebufferAction Electra::IAdaptiveStreamSelector::GetRebufferAction()
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443530"></a>

## Electra::IAdaptiveStreamSelector::FDenylistedStream::operator ==

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 130 · function

```
bool Electra::IAdaptiveStreamSelector::FDenylistedStream::operator ==(const FDenylistedStream & rhs) const
```

AST · строки 130–136

```
132 Возвращает AssetUniqueID == rhs.AssetUniqueID && AdaptationSetUniqueID == rhs.AdaptationSetUniqueID && RepresentationUniqueID == rhs.RepresentationUniqueID && CDN == rhs.CDN
```

<a id="sym-443531"></a>

## Electra::IAdaptiveStreamSelector::MarkStreamAsUnavailable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 138 · prototype

```
void Electra::IAdaptiveStreamSelector::MarkStreamAsUnavailable(const FDenylistedStream & DenylistedStream)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443532"></a>

## Electra::IAdaptiveStreamSelector::MarkStreamAsAvailable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 139 · prototype

```
void Electra::IAdaptiveStreamSelector::MarkStreamAsAvailable(const FDenylistedStream & NoLongerDenylistedStream)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443533"></a>

## Electra::IAdaptiveStreamSelector::PathwayChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 141 · prototype

```
void Electra::IAdaptiveStreamSelector::PathwayChanged(const FString & InNewPathway)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443534"></a>

## Electra::IAdaptiveStreamSelector::ReportDownloadProgress

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 143 · prototype

```
FABRDownloadProgressDecision Electra::IAdaptiveStreamSelector::ReportDownloadProgress(const Metrics::FSegmentDownloadStats & SegmentDownloadStats)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443535"></a>

## Electra::IAdaptiveStreamSelector::ReportDownloadEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 144 · prototype

```
void Electra::IAdaptiveStreamSelector::ReportDownloadEnd(const Metrics::FSegmentDownloadStats & SegmentDownloadStats)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443536"></a>

## Electra::IAdaptiveStreamSelector::GetLastBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 148 · prototype

```
int64 Electra::IAdaptiveStreamSelector::GetLastBandwidth()
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443537"></a>

## Electra::IAdaptiveStreamSelector::GetAverageBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 151 · prototype

```
int64 Electra::IAdaptiveStreamSelector::GetAverageBandwidth()
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443538"></a>

## Electra::IAdaptiveStreamSelector::GetAverageThroughput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 154 · prototype

```
int64 Electra::IAdaptiveStreamSelector::GetAverageThroughput()
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443539"></a>

## Electra::IAdaptiveStreamSelector::GetAverageLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 157 · prototype

```
double Electra::IAdaptiveStreamSelector::GetAverageLatency()
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443540"></a>

## Electra::IAdaptiveStreamSelector::SetBandwidthCeiling

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 160 · prototype

```
void Electra::IAdaptiveStreamSelector::SetBandwidthCeiling(int32 HighestManifestBitrate)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443541"></a>

## Electra::IAdaptiveStreamSelector::SetMaxVideoResolution

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 163 · prototype

```
void Electra::IAdaptiveStreamSelector::SetMaxVideoResolution(int32 MaxWidth,int32 MaxHeight)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443542"></a>

## Electra::IAdaptiveStreamSelector::SelectSuitableStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 174 · prototype

```
ESegmentAction Electra::IAdaptiveStreamSelector::SelectSuitableStreams(FTimeValue & OutDelay,TSharedPtrTS<const IStreamSegment> CurrentSegment)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443543"></a>

## Electra::IAdaptiveStreamSelector::DebugPrint

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR.h, строка 177 · prototype

```
void Electra::IAdaptiveStreamSelector::DebugPrint(void * pThat,void (* pPrintFN)(void * pThat,const char * pFmt,...))
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443544"></a>

## Electra::FABRDownloadProgressDecision::FABRDownloadProgressDecision

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR_State.h, строка 12 · function

```
Electra::FABRDownloadProgressDecision::FABRDownloadProgressDecision()
```

AST · строки 12–15

```
13 Инициализирует — : Flags(EDecisionFlags::eABR_Continue)
14 Пустое тело функции.
```

<a id="sym-443545"></a>

## Electra::FABRDownloadProgressDecision::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerABR_State.h, строка 16 · function

```
void Electra::FABRDownloadProgressDecision::Reset()
```

AST · строки 16–20

```
18 Записывает в Flags значение EDecisionFlags::eABR_Continue
19 Вызывает Reason.Empty()
```

<a id="sym-443546"></a>

## Electra::FAdaptiveStreamingPlayer::AUAllocate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerDecoders.cpp, строка 21 · function

```
void * Electra::FAdaptiveStreamingPlayer::AUAllocate(IAccessUnitMemoryProvider::EDataType type,SIZE_T NumBytes,SIZE_T Alignment)
```

AST · строки 21–28

```
23 Если (Alignment)
25   Возвращает FMemory::Malloc(NumBytes, Alignment)
27 Возвращает FMemory::Malloc(NumBytes)
```

<a id="sym-443547"></a>

## Electra::FAdaptiveStreamingPlayer::AUDeallocate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerDecoders.cpp, строка 30 · function

```
void Electra::FAdaptiveStreamingPlayer::AUDeallocate(IAccessUnitMemoryProvider::EDataType type,void * Address)
```

Передаёт управление FMemory::Free с аргументами Address. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает FMemory::Free(Address)
```

<a id="sym-443548"></a>

## Electra::FAdaptiveStreamingPlayer::GetStreamFilter

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerDecoders.cpp, строка 35 · function

```
IPlayerStreamFilter * Electra::FAdaptiveStreamingPlayer::GetStreamFilter()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 35–38

```
37 Возвращает this
```

<a id="sym-443549"></a>

## Electra::FAdaptiveStreamingPlayer::GetCodecSelectionPriorities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerDecoders.cpp, строка 40 · function

```
const FCodecSelectionPriorities & Electra::FAdaptiveStreamingPlayer::GetCodecSelectionPriorities(EStreamType ForStream)
```

Границы Ctags · строки 40–62

```
42 Выбор ветви — switch(ForStream)
44   Ветка EStreamType::Video
46     Возвращает CodecPrioritiesVideo
48   Ветка EStreamType::Audio
50     Возвращает CodecPrioritiesAudio
52   Ветка EStreamType::Subtitle
54     Возвращает CodecPrioritiesSubtitles
56   Ветка default
58     Объявляет — static FCodecSelectionPriorities Dummy;
59     Возвращает Dummy
```

<a id="sym-443550"></a>

## Electra::FAdaptiveStreamingPlayer::CanDecodeStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerDecoders.cpp, строка 66 · function

```
bool Electra::FAdaptiveStreamingPlayer::CanDecodeStream(const FStreamCodecInformation & InStreamCodecInfo) const
```

AST · строки 66–116

```
68 Объявляет — auto IsCodecPrefixExcluded = [](const FString& InCodec, const TArray<FString>& InExcludedPrefixes) -> bool { for(auto &Prefix : InExcludedPrefixes) { if (InCodec.StartsWith(Prefix, ESearchCase::IgnoreCase)) { return true; } } return false; };
81 Если (InStreamCodecInfo.IsVideoCodec())
84   Если (IsCodecPrefixExcluded(InStreamCodecInfo.GetCodecSpecifierRFC6381(), ExcludedVideoDecoderPrefixes))
86     Возвращает false
90   Если (!Deprecate_InternalStreamAllowedAsPerLimits(InStreamCodecInfo))
92     Возвращает false
95   Возвращает IVideoDecoder::CanDecodeStream(InStreamCodecInfo)
97 Иначе
97   Если (InStreamCodecInfo.IsAudioCodec())
100     Если (IsCodecPrefixExcluded(InStreamCodecInfo.GetCodecSpecifierRFC6381(), ExcludedAudioDecoderPrefixes))
102       Возвращает false
104     Возвращает IAudioDecoder::CanDecodeStream(InStreamCodecInfo)
106   Иначе
106     Если (InStreamCodecInfo.IsSubtitleCodec())
109       Если (IsCodecPrefixExcluded(InStreamCodecInfo.GetCodecSpecifierRFC6381(), ExcludedSubtitleDecoderPrefixes))
111         Возвращает false
115 Возвращает true
```

<a id="sym-443551"></a>

## Electra::FAdaptiveStreamingPlayer::CanDecodeStream::__anon462349d90102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerDecoders.cpp, строка 69 · function

```
bool Electra::FAdaptiveStreamingPlayer::CanDecodeStream::__anon462349d90102(const FString& InCodec, const TArray<FString>& InExcludedPrefixes)
```

Лямбда AST · строки 69–78

```
68 Захват лямбды — []
70 Перебор — for(auto &Prefix : InExcludedPrefixes)
72   Если (InCodec.StartsWith(Prefix, ESearchCase::IgnoreCase))
74     Возвращает true
77 Возвращает false
```

<a id="sym-443552"></a>

## Electra::FAdaptiveStreamingPlayer::CanDecodeSubtitle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerDecoders.cpp, строка 119 · function

```
bool Electra::FAdaptiveStreamingPlayer::CanDecodeSubtitle(const FString & MimeType,const FString & Codec) const
```

Возвращает результат ISubtitleDecoder::IsSupported с аргументами MimeType, Codec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает ISubtitleDecoder::IsSupported(MimeType, Codec)
```

<a id="sym-443553"></a>

## Electra::FAdaptiveStreamingPlayer::GetHighestVideoProfileResolution

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerDecoders.cpp, строка 127 · function

```
bool Electra::FAdaptiveStreamingPlayer::GetHighestVideoProfileResolution(FStreamCodecInformation & OutStreamInfo,TSharedPtrTS<const FBufferSourceInfo> InBufferSource,const FTimeValue & AtTime,const FStreamCodecInformation & InForCodec)
```

AST с фрагментами · строки 127–211

```
129 Если (!InBufferSource)
131   Возвращает false
135 Вызывает ActivePeriodCriticalSection.Lock()
136 Если (ActivePeriods.Num() == 0)
138   Вызывает ActivePeriodCriticalSection.Unlock()
139   Возвращает false
141 Объявляет — TSharedPtrTS<ITimelineMediaAsset> Asset;
142 Объявляет — const FString& PeriodID(InBufferSource->PeriodID);
143 Если (PeriodID.Len())
145   Цикл — for(int32 i=0; i<ActivePeriods.Num(); ++i)
147     Если (ActivePeriods[i].ID.Equals(PeriodID))
149       Записывает в Asset значение ActivePeriods[i].Period
150       Выходит из ближайшего цикла или switch — break;
154 Если (!Asset && AtTime.IsValid())
156   Цикл — for(int32 i=0; i<ActivePeriods.Num(); ++i)
158     Если (AtTime >= ActivePeriods[i].TimeRange.Start && AtTime < (ActivePeriods[i].TimeRange.End.IsValid() ? ActivePeriods[i].TimeRange.End : FTimeValue::GetPositiveInfinity()))
160       Записывает в Asset значение ActivePeriods[i].Period
164 Если (!Asset)
166   Записывает в Asset значение ActivePeriods[0].Period
168 Вызывает ActivePeriodCriticalSection.Unlock()
169 Если (Asset.IsValid())
171   Объявляет — TSharedPtrTS<IPlaybackAssetAdaptationSet> VideoAdaptationSet;
172   Если (InBufferSource->HardIndex >= 0 && InBufferSource->HardIndex < Asset->GetNumberOfAdaptationSets(EStreamType::Video))
174     Записывает в VideoAdaptationSet значение Asset->GetAdaptationSetByTypeAndIndex(EStreamType::Video, InBufferSource->HardIndex)
176   Если (VideoAdaptationSet && VideoAdaptationSet->GetNumberOfRepresentations())
178     Объявляет — TArray<FStreamCodecInformation> VideoCodecInfos;
179     Цикл — for(int32 i=0, iMax=VideoAdaptationSet->GetNumberOfRepresentations(); i<iMax; ++i)
181       Вызывает VideoCodecInfos.Push(VideoAdaptationSet->GetRepresentationByIndex(i)->GetCodecInformation())
187     Записывает в OutStreamInfo значение VideoCodecInfos[0]
188     Объявляет — int32 Profile = VideoCodecInfos[0].GetProfile();
189     Объявляет — int32 Level = VideoCodecInfos[0].GetProfileLevel();
190     Цикл — for(int32 i=1; i<VideoCodecInfos.Num(); ++i)
192       Если (VideoCodecInfos[i].GetResolution().Width * VideoCodecInfos[i].GetResolution().Height > OutStreamInfo.GetResolution().Width * OutStreamInfo.GetResolution().Height)
194         Записывает в OutStreamInfo значение VideoCodecInfos[i]
196       Если (VideoCodecInfos[i].GetProfile() > Profile)
198         Записывает в Profile значение VideoCodecInfos[i].GetProfile()
200       Если (VideoCodecInfos[i].GetProfileLevel() > Level)
202         Записывает в Level значение VideoCodecInfos[i].GetProfileLevel()
205     Вызывает OutStreamInfo.SetProfile(Profile)
206     Вызывает OutStreamInfo.SetProfileLevel(Level)
207     Возвращает true
210 Возвращает false
```

<a id="sym-443554"></a>

## Electra::FAdaptiveStreamingPlayer::CreateDecoder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerDecoders.cpp, строка 220 · function

```
int32 Electra::FAdaptiveStreamingPlayer::CreateDecoder(EStreamType type)
```

AST · строки 220–389

```
222 Если (IsTrackDeselected(type))
224   Возвращает 0
226 Если (type == EStreamType::Video)
228   Если (VideoDecoder.Decoder == nullptr)
230     Объявляет — FAccessUnit* AccessUnit = nullptr;
231     Объявляет — bool bOk = GetCurrentOutputStreamBuffer(type).IsValid() && GetCurrentOutputStreamBuffer(type)->PeekAndAddRef(AccessUnit);
232     Если (AccessUnit)
234       Объявляет — FTimeValue DecodeTime = AccessUnit->EarliestPTS.IsValid() ? AccessUnit->EarliestPTS : AccessUnit->PTS;
235       Вызывает check(AccessUnit->BufferSourceInfo.IsValid())
236       Вызывает VideoDecoder.CurrentCodecInfo.Clear()
237       Записывает в VideoDecoder.LastBufferSourceInfo значение AccessUnit->BufferSourceInfo
238       Если (AccessUnit->AUCodecData.IsValid())
240         Записывает в VideoDecoder.CurrentCodecInfo значение AccessUnit->AUCodecData->ParsedInfo
241         Записывает в VideoDecoder.LastSentAUCodecData значение AccessUnit->AUCodecData
242         Вызывает GetMediaInfoDictionary().Set(MediaInfoVideoBitrateCurrent.Resolve(), FVariantValue((int64)VideoDecoder.CurrentCodecInfo.GetBitrate()))
243         Вызывает DispatchEvent(FMetricEvent::ReportCodecFormatChange(VideoDecoder.CurrentCodecInfo))
249       Объявляет — FStreamCodecInformation HighestStream;
250       Записывает в bOk значение GetHighestVideoProfileResolution(HighestStream, AccessUnit->BufferSourceInfo, DecodeTime, VideoDecoder.CurrentCodecInfo)
251       Вызывает FAccessUnit::Release(AccessUnit)
252       Если (!bOk)
254         Объявляет — FErrorDetail err;
255         Вызывает err.SetFacility(Facility::EFacility::Player)
256         Вызывает err.SetMessage("Stream information not found when creating video decoder")
257         Вызывает err.SetCode(INTERR_NO_STREAM_INFORMATION)
258         Вызывает PostError(err)
259         Возвращает -1
263       Записывает в VideoDecoder.Decoder значение IVideoDecoder::Create()
264       Если (VideoDecoder.Decoder)
266         Записывает в VideoDecoder.Parent значение this
267         Вызывает VideoDecoder.Decoder->SetPlayerSessionServices(this)
269         Вызывает VideoDecoder.Decoder->SetAUInputBufferListener(&VideoDecoder)
270         Вызывает VideoDecoder.Decoder->SetReadyBufferListener(&VideoDecoder)
272         Вызывает VideoDecoder.Decoder->SetOutputHandler(VideoOutput.OutputHandler)
274         Вызывает VideoDecoder.Decoder->Open(VideoDecoder.LastSentAUCodecData, PlayerOptions.GetDictionary(), &HighestStream)
277       Вызывает VideoDecoder.CheckIfNewDecoderMustBeSuspendedImmediately()
278       Если (VideoDecoder.Decoder)
281         Вызывает UpdateStreamResolutionLimit()
283       Иначе
285         Объявляет — FErrorDetail err;
286         Вызывает err.SetFacility(Facility::EFacility::Player)
287         Вызывает err.SetMessage("Unsupported video codec")
288         Вызывает err.SetCode(INTERR_UNSUPPORTED_CODEC)
289         Вызывает PostError(err)
290         Возвращает -1
294   Возвращает 0
296 Иначе
296   Если (type == EStreamType::Audio)
298     Если (AudioDecoder.Decoder == nullptr)
300       Объявляет — FAccessUnit* AccessUnit = nullptr;
301       Объявляет — bool bOk = GetCurrentOutputStreamBuffer(type).IsValid() && GetCurrentOutputStreamBuffer(type)->PeekAndAddRef(AccessUnit);
302       Если (AccessUnit)
304         Вызывает AudioDecoder.CurrentCodecInfo.Clear()
305         Если (AccessUnit->AUCodecData.IsValid())
307           Записывает в AudioDecoder.CurrentCodecInfo значение AccessUnit->AUCodecData->ParsedInfo
308           Записывает в AudioDecoder.LastSentAUCodecData значение AccessUnit->AUCodecData
309           Вызывает GetMediaInfoDictionary().Set(MediaInfoAudioBitrateCurrent.Resolve(), FVariantValue((int64)AudioDecoder.CurrentCodecInfo.GetBitrate()))
310           Вызывает DispatchEvent(FMetricEvent::ReportCodecFormatChange(AudioDecoder.CurrentCodecInfo))
312         Вызывает FAccessUnit::Release(AccessUnit)
315         Записывает в AudioDecoder.Decoder значение IAudioDecoder::Create()
316         Если (AudioDecoder.Decoder)
318           Записывает в AudioDecoder.Parent значение this
319           Вызывает AudioDecoder.Decoder->SetPlayerSessionServices(this)
321           Вызывает AudioDecoder.Decoder->SetAUInputBufferListener(&AudioDecoder)
322           Вызывает AudioDecoder.Decoder->SetReadyBufferListener(&AudioDecoder)
324           Вызывает AudioDecoder.Decoder->SetOutputHandler(AudioOutput.OutputHandler)
326           Вызывает AudioDecoder.Decoder->Open(AudioDecoder.LastSentAUCodecData)
329         Вызывает AudioDecoder.CheckIfNewDecoderMustBeSuspendedImmediately()
330         Если (!AudioDecoder.Decoder)
332           Объявляет — FErrorDetail err;
333           Вызывает err.SetFacility(Facility::EFacility::Player)
334           Вызывает err.SetMessage("Unsupported audio codec")
335           Вызывает err.SetCode(INTERR_UNSUPPORTED_CODEC)
336           Вызывает PostError(err)
337           Возвращает -1
341     Возвращает 0
343   Иначе
343     Если (type == EStreamType::Subtitle)
345       Если (SubtitleDecoder.Decoder == nullptr)
347         Объявляет — FAccessUnit* AccessUnit = nullptr;
348         Объявляет — bool bOk = GetCurrentOutputStreamBuffer(type).IsValid() && GetCurrentOutputStreamBuffer(type)->PeekAndAddRef(AccessUnit);
349         Если (AccessUnit)
351           Вызывает SubtitleDecoder.CurrentCodecInfo.Clear()
352           Если (AccessUnit->AUCodecData.IsValid())
354             Записывает в SubtitleDecoder.CurrentCodecInfo значение AccessUnit->AUCodecData->ParsedInfo
355             Записывает в SubtitleDecoder.LastSentAUCodecData значение AccessUnit->AUCodecData
356             Вызывает DispatchEvent(FMetricEvent::ReportCodecFormatChange(SubtitleDecoder.CurrentCodecInfo))
359           Записывает в SubtitleDecoder.Decoder значение ISubtitleDecoder::Create(AccessUnit)
360           Вызывает FAccessUnit::Release(AccessUnit)
361           Если (SubtitleDecoder.Decoder)
363             Объявляет — FParamDict Options;
364             Вызывает Options.Set(DecoderOptionKeys::SendEmptySubtitleDuringGaps, Electra::FVariantValue(true))
366             Вызывает SubtitleDecoder.Decoder->SetPlayerSessionServices(this)
367             Вызывает SubtitleDecoder.Decoder->SetMediaSamples(CurrentMediaSamples)
368             Вызывает SubtitleDecoder.Decoder->Open(Options)
370             Если (DecoderState == EDecoderState::eDecoder_Running)
372               Вызывает SubtitleDecoder.Start()
375           Иначе
377             Объявляет — FErrorDetail err;
378             Вызывает err.SetFacility(Facility::EFacility::Player)
379             Вызывает err.SetMessage("Unsupported subtitle codec")
380             Вызывает err.SetCode(INTERR_UNSUPPORTED_CODEC)
381             Вызывает PostError(err)
382             Возвращает -1
386       Возвращает 0
388 Возвращает -1
```

<a id="sym-443555"></a>

## Electra::FAdaptiveStreamingPlayer::DestroyDecoders

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerDecoders.cpp, строка 396 · function

```
void Electra::FAdaptiveStreamingPlayer::DestroyDecoders()
```

AST · строки 396–410

```
407 Вызывает AudioDecoder.Close()
408 Вызывает VideoDecoder.Close()
409 Вызывает SubtitleDecoder.Close()
```

<a id="sym-443556"></a>

## Electra::FAdaptiveStreamingPlayer::HandleDecoderChanges

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerDecoders.cpp, строка 417 · function

```
void Electra::FAdaptiveStreamingPlayer::HandleDecoderChanges()
```

AST · строки 417–433

```
419 Если (VideoDecoder.bDrainingForCodecChange && VideoDecoder.bDrainingForCodecChangeDone)
421   Вызывает VideoDecoder.Close()
422   Записывает в VideoDecoder.bDrainingForCodecChange значение false
423   Записывает в VideoDecoder.bDrainingForCodecChangeDone значение false
425 Если (SubtitleDecoder.bRequireCodecChange)
427   Вызывает SubtitleDecoder.Close()
428   Записывает в SubtitleDecoder.bRequireCodecChange значение false
430 Вызывает CreateDecoder(EStreamType::Video)
431 Вызывает CreateDecoder(EStreamType::Audio)
432 Вызывает CreateDecoder(EStreamType::Subtitle)
```

<a id="sym-443557"></a>

## Electra::FAdaptiveStreamingPlayer::HandleSubtitleDecoder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerDecoders.cpp, строка 436 · function

```
void Electra::FAdaptiveStreamingPlayer::HandleSubtitleDecoder()
```

AST · строки 436–473

```
441 Если (SubtitleDecoder.Decoder && !bIsTextDeselected)
443   Объявляет — TSharedPtrTS<FMultiTrackAccessUnitBuffer> CurrentTxtOutputBuffer = GetCurrentOutputStreamBuffer(EStreamType::Subtitle);
444   Объявляет — FAccessUnit* PeekedAU = nullptr;
445   Если (CurrentTxtOutputBuffer.IsValid())
447     Вызывает CurrentTxtOutputBuffer->PeekAndAddRef(PeekedAU)
449   Объявляет — FTimeValue NextPTS = PeekedAU ? PeekedAU->PTS - SubtitleDecoder.Decoder->GetStreamedDeliveryTimeOffset() : FTimeValue::GetInvalid();
450   Вызывает FAccessUnit::Release(PeekedAU)
451   Объявляет — FTimeValue CurrentPos = PlaybackState.GetPlayPosition();
452   Если (NextPTS.IsValid() && CurrentPos >= NextPTS)
454     Вызывает FeedDecoder(EStreamType::Subtitle, SubtitleDecoder.Decoder, false)
457   Если (CurrentPos.IsValid() && RenderClock->IsRunning())
459     Вызывает ActivePeriodCriticalSection.Lock()
460     Объявляет — FTimeValue LocalPos;
461     Цикл — for(int32 i=0, iMax=ActivePeriods.Num(); i<iMax; ++i)
463       Если (CurrentPos >= ActivePeriods[i].TimeRange.Start && ((i+1 == iMax) || CurrentPos < ActivePeriods[i+1].TimeRange.Start))
465         Записывает в LocalPos значение CurrentPos - ActivePeriods[i].TimeRange.Start
466         Выходит из ближайшего цикла или switch — break;
469     Вызывает ActivePeriodCriticalSection.Unlock()
470     Вызывает SubtitleDecoder.Decoder->UpdatePlaybackPosition(CurrentPos, LocalPos)
```

<a id="sym-443558"></a>

## Electra::FAdaptiveStreamingPlayer::VideoDecoderInputNeeded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerDecoders.cpp, строка 477 · function

```
void Electra::FAdaptiveStreamingPlayer::VideoDecoderInputNeeded(const IAccessUnitBufferListener::FBufferStats & currentInputBufferStats)
```

AST · строки 477–490

```
479 Вызывает DiagnosticsCriticalSection.Lock()
480 Записывает в VideoBufferStats.DecoderInputBuffer значение currentInputBufferStats
481 Вызывает DiagnosticsCriticalSection.Unlock()
482 Если (!VideoDecoder.bDrainingForCodecChange)
484   Объявляет — EDecoderState decState = DecoderState;
485   Если (decState == EDecoderState::eDecoder_Running)
487     Вызывает FeedDecoder(EStreamType::Video, VideoDecoder.Decoder, true)
```

<a id="sym-443559"></a>

## Electra::FAdaptiveStreamingPlayer::VideoDecoderOutputReady

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerDecoders.cpp, строка 492 · function

```
void Electra::FAdaptiveStreamingPlayer::VideoDecoderOutputReady(const IDecoderOutputBufferListener::FDecodeReadyStats & currentReadyStats)
```

AST · строки 492–504

```
494 Вызывает DiagnosticsCriticalSection.Lock()
495 Записывает в VideoBufferStats.DecoderOutputBuffer значение currentReadyStats
498 Если (!currentReadyStats.bOutputStalled)
501   Вызывает VideoBufferStats.UpdateStalledDuration(0)
503 Вызывает DiagnosticsCriticalSection.Unlock()
```

<a id="sym-443560"></a>

## Electra::FAdaptiveStreamingPlayer::AudioDecoderInputNeeded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerDecoders.cpp, строка 507 · function

```
void Electra::FAdaptiveStreamingPlayer::AudioDecoderInputNeeded(const IAccessUnitBufferListener::FBufferStats & currentInputBufferStats)
```

AST · строки 507–517

```
509 Вызывает DiagnosticsCriticalSection.Lock()
510 Записывает в AudioBufferStats.DecoderInputBuffer значение currentInputBufferStats
511 Вызывает DiagnosticsCriticalSection.Unlock()
512 Объявляет — EDecoderState decState = DecoderState;
513 Если (decState == EDecoderState::eDecoder_Running)
515   Вызывает FeedDecoder(EStreamType::Audio, AudioDecoder.Decoder, true)
```

<a id="sym-443561"></a>

## Electra::FAdaptiveStreamingPlayer::AudioDecoderOutputReady

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerDecoders.cpp, строка 519 · function

```
void Electra::FAdaptiveStreamingPlayer::AudioDecoderOutputReady(const IDecoderOutputBufferListener::FDecodeReadyStats & currentReadyStats)
```

AST · строки 519–531

```
521 Вызывает DiagnosticsCriticalSection.Lock()
522 Записывает в AudioBufferStats.DecoderOutputBuffer значение currentReadyStats
525 Если (!currentReadyStats.bOutputStalled)
528   Вызывает AudioBufferStats.UpdateStalledDuration(0)
530 Вызывает DiagnosticsCriticalSection.Unlock()
```

<a id="sym-443562"></a>

## Electra::FAdaptiveStreamingPlayer::FeedDecoder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerDecoders.cpp, строка 545 · function

```
void Electra::FAdaptiveStreamingPlayer::FeedDecoder(EStreamType Type,IAccessUnitBufferInterface * Decoder,bool bHandleUnderrun)
```

AST · строки 545–793

```
547 Объявляет — TSharedPtrTS<FMultiTrackAccessUnitBuffer> FromMultistreamBuffer = GetCurrentOutputStreamBuffer(Type);
548 Если (!FromMultistreamBuffer.IsValid())
550   Завершает вызов без значения
556 Если (SeekVars.HasPendingSeek())
558   Завершает вызов без значения
561 Объявляет — FBufferStats* pStats = nullptr;
562 Объявляет — FStreamCodecInformation* CurrentCodecInfo = nullptr;
563 Объявляет — TSharedPtrTS<FAccessUnit::CodecData>* LastSentAUCodecData = nullptr;
564 Объявляет — TSharedPtrTS<const FBufferSourceInfo>* LastBufferSourceInfo = nullptr;
566 Объявляет — bool bCodecChangeDetected = false;
567 Объявляет — bool bIsDeselected = false;
569 Выбор ветви — switch(Type)
571   Ветка EStreamType::Video
573     Записывает в pStats значение &VideoBufferStats
574     Записывает в CurrentCodecInfo значение &VideoDecoder.CurrentCodecInfo
575     Записывает в LastSentAUCodecData значение &VideoDecoder.LastSentAUCodecData
576     Записывает в LastBufferSourceInfo значение &VideoDecoder.LastBufferSourceInfo
577     Записывает в bIsDeselected значение bIsVideoDeselected
578     Выходит из ближайшего цикла или switch — break;
580   Ветка EStreamType::Audio
582     Записывает в pStats значение &AudioBufferStats
583     Записывает в CurrentCodecInfo значение &AudioDecoder.CurrentCodecInfo
584     Записывает в LastSentAUCodecData значение &AudioDecoder.LastSentAUCodecData
586     Записывает в bIsDeselected значение bIsAudioDeselected
587     Выходит из ближайшего цикла или switch — break;
589   Ветка EStreamType::Subtitle
591     Записывает в pStats значение &TextBufferStats
592     Записывает в CurrentCodecInfo значение &SubtitleDecoder.CurrentCodecInfo
593     Записывает в LastSentAUCodecData значение &SubtitleDecoder.LastSentAUCodecData
595     Записывает в bIsDeselected значение bIsTextDeselected
596     Выходит из ближайшего цикла или switch — break;
598   Ветка default
600     Вызывает checkNoEntry()
601     Завершает вызов без значения
608 Объявляет — FMultiTrackAccessUnitBuffer::FScopedLock lock(FromMultistreamBuffer);
611 Если (!bIsDeselected)
614   Если (bHandleUnderrun && RebufferCause == ERebufferCause::None && CurrentState == EPlayerState::eState_Playing && StreamState == EStreamState::eStream_Running && PipelineState == EPipelineState::ePipeline_Running)
616     Объявляет — const FTimeValue MinPushedDuration(FTimeValue::MillisecondsToHNS(500));
617     Объявляет — bool bEODSet = FromMultistreamBuffer->IsEODFlagSet();
618     Объявляет — bool bEOTSet = FromMultistreamBuffer->IsEndOfTrack();
619     Объявляет — FTimeValue PushedDuration = FromMultistreamBuffer->GetPlayableDurationPushedSinceEOT();
620     Если (!bEODSet && !bEOTSet && FromMultistreamBuffer->Num() == 0 && PushedDuration >= MinPushedDuration)
622       Объявляет — int32 NumEnqueuedSamples = 0;
623       Если (Type == EStreamType::Video && VideoOutput.OutputHandler.IsValid())
625         Объявляет — TArray<IOutputHandlerBase::FEnqueuedSampleInfo> sampleInfos;
626         Вызывает VideoOutput.OutputHandler->GetEnqueuedSampleInfo(sampleInfos)
627         Записывает в NumEnqueuedSamples значение sampleInfos.Num()
629       Иначе
629         Если (Type == EStreamType::Audio && AudioOutput.OutputHandler.IsValid())
631           Объявляет — TArray<IOutputHandlerBase::FEnqueuedSampleInfo> sampleInfos;
632           Вызывает AudioOutput.OutputHandler->GetEnqueuedSampleInfo(sampleInfos)
633           Записывает в NumEnqueuedSamples значение sampleInfos.Num()
635       Если (NumEnqueuedSamples <= 1)
638         Записывает в RebufferCause значение FromMultistreamBuffer->HasPendingTrackSwitch() ? ERebufferCause::TrackswitchUnderrun : ERebufferCause::Underrun
639         Объявляет — FTimeValue LastKnownPTS = FromMultistreamBuffer->GetLastPoppedPTS();
643         Если (LastKnownPTS.IsValid())
645           Записывает в RebufferDetectedAtPlayPos значение LastKnownPTS
647         Вызывает WorkerThread.EnqueueBufferUnderrun()
652   Объявляет — FAccessUnit* PeekedAU = nullptr;
653   Вызывает FromMultistreamBuffer->PeekAndAddRef(PeekedAU)
654   Если (PeekedAU)
657     Если (CurrentCodecInfo && PeekedAU->AUCodecData.IsValid())
660       Если (PeekedAU->AUCodecData->ParsedInfo.GetCodec() != CurrentCodecInfo->GetCodec())
662         Записывает в bCodecChangeDetected значение true
665       Если (Type == EStreamType::Subtitle && !PeekedAU->AUCodecData->ParsedInfo.GetMimeType().Equals(CurrentCodecInfo->GetMimeType()))
667         Записывает в bCodecChangeDetected значение true
670       Если (!bCodecChangeDetected && Type == EStreamType::Video && VideoDecoder.Decoder && LastBufferSourceInfo && PeekedAU->BufferSourceInfo.IsValid() && (((*LastBufferSourceInfo)->PeriodID != PeekedAU->BufferSourceInfo->PeriodID) || ((*LastBufferSourceInfo)->PeriodAdaptationSetID != PeekedAU->BufferSourceInfo->PeriodAdaptationSetID)))
674         Объявляет — FStreamCodecInformation HighestStream;
675         Если (GetHighestVideoProfileResolution(HighestStream, PeekedAU->BufferSourceInfo, PeekedAU->EarliestPTS.IsValid() ? PeekedAU->EarliestPTS : PeekedAU->PTS, PeekedAU->AUCodecData->ParsedInfo))
677           Если (!VideoDecoder.Decoder->Reopen(PeekedAU->AUCodecData, PlayerOptions.GetDictionary(), &HighestStream))
679             Записывает в bCodecChangeDetected значение true
686     Если (bCodecChangeDetected)
688       Если (Decoder)
691         Если (Type == EStreamType::Video)
693           Если (VideoDecoder.Decoder && !VideoDecoder.bDrainingForCodecChange)
695             Записывает в VideoDecoder.bDrainingForCodecChange значение true
696             Вызывает VideoDecoder.Decoder->DrainForCodecChange()
699         Иначе
699           Если (Type == EStreamType::Subtitle)
701             Записывает в SubtitleDecoder.bRequireCodecChange значение true
703           Иначе
705             Объявляет — FErrorDetail err;
706             Вызывает err.SetFacility(Facility::EFacility::Player)
707             Вызывает err.SetMessage("Codec change not supported")
708             Вызывает err.SetCode(INTERR_CODEC_CHANGE_NOT_SUPPORTED)
709             Вызывает PostError(err)
712       Вызывает FAccessUnit::Release(PeekedAU)
714     Иначе
717       Объявляет — FAccessUnit* AccessUnit = nullptr;
718       Вызывает FromMultistreamBuffer->Pop(AccessUnit)
719       Вызывает check(PeekedAU == AccessUnit)
720       Вызывает FAccessUnit::Release(PeekedAU)
721       Записывает в PeekedAU значение nullptr
723       Если (Decoder)
727         Если (pStats && pStats->DecoderInputBuffer.bEODSignaled)
729           Записывает в pStats->DecoderInputBuffer.bEODSignaled значение false
730           Записывает в pStats->DecoderInputBuffer.bEODReached значение false
731           Вызывает Decoder->AUdataClearEOD()
733         Вызывает Decoder->AUdataPushAU(AccessUnit)
735         Если (Type == EStreamType::Video)
737           Записывает в VideoDecoder.LastBufferSourceInfo значение AccessUnit->BufferSourceInfo
742       Если (AccessUnit->AUCodecData.IsValid() && LastSentAUCodecData && LastSentAUCodecData->IsValid())
744         Объявляет — const bool bBitrateChanged = AccessUnit->AUCodecData->ParsedInfo.GetBitrate() != (*LastSentAUCodecData)->ParsedInfo.GetBitrate();
746         Если (*LastSentAUCodecData != AccessUnit->AUCodecData)
748           Объявляет — bool bFormatChanged = bBitrateChanged || !AccessUnit->AUCodecData->ParsedInfo.Equals((*LastSentAUCodecData)->ParsedInfo);
749           Если (bFormatChanged)
751             Вызывает DispatchEvent(FMetricEvent::ReportCodecFormatChange(AccessUnit->AUCodecData->ParsedInfo))
753           Записывает в *LastSentAUCodecData значение AccessUnit->AUCodecData
756         Если (bBitrateChanged)
758           Если (Type == EStreamType::Video)
760             Вызывает GetMediaInfoDictionary().Set(MediaInfoVideoBitrateCurrent.Resolve(), FVariantValue((int64)((*LastSentAUCodecData)->ParsedInfo.GetBitrate())))
762           Иначе
762             Если (Type == EStreamType::Audio)
764               Вызывает GetMediaInfoDictionary().Set(MediaInfoAudioBitrateCurrent.Resolve(), FVariantValue((int64)((*LastSentAUCodecData)->ParsedInfo.GetBitrate())))
772       Если (AccessUnit->ProducerReferenceTime.IsValid())
774         Вызывает PlaybackState.SetEncoderLatency(AccessUnit->DTS - AccessUnit->ProducerReferenceTime)
777       Вызывает FAccessUnit::Release(AccessUnit)
783 Если (!bCodecChangeDetected && (FromMultistreamBuffer->IsEODFlagSet() || FromMultistreamBuffer->IsEndOfTrack()) && FromMultistreamBuffer->Num() == 0)
785   Если (pStats && !pStats->DecoderInputBuffer.bEODSignaled)
787     Если (Decoder)
789       Вызывает Decoder->AUdataPushEOD()
```

<a id="sym-443563"></a>

## Electra::FAdaptiveStreamingPlayer::ClearAllDecoderEODs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerDecoders.cpp, строка 796 · function

```
void Electra::FAdaptiveStreamingPlayer::ClearAllDecoderEODs()
```

AST · строки 796–812

```
798 Вызывает VideoDecoder.ClearEOD()
799 Вызывает AudioDecoder.ClearEOD()
800 Вызывает SubtitleDecoder.ClearEOD()
801 Вызывает DiagnosticsCriticalSection.Lock()
802 Записывает в VideoBufferStats.DecoderInputBuffer.bEODReached значение false
803 Записывает в VideoBufferStats.DecoderInputBuffer.bEODSignaled значение false
804 Записывает в VideoBufferStats.DecoderOutputBuffer.bEODreached значение false
805 Записывает в AudioBufferStats.DecoderInputBuffer.bEODReached значение false
806 Записывает в AudioBufferStats.DecoderInputBuffer.bEODSignaled значение false
807 Записывает в AudioBufferStats.DecoderOutputBuffer.bEODreached значение false
808 Записывает в TextBufferStats.DecoderInputBuffer.bEODReached значение false
809 Записывает в TextBufferStats.DecoderInputBuffer.bEODSignaled значение false
810 Записывает в TextBufferStats.DecoderOutputBuffer.bEODreached значение false
811 Вызывает DiagnosticsCriticalSection.Unlock()
```

<a id="sym-443564"></a>

## Electra::FAdaptiveStreamingPlayer::IsSeamlessBufferSwitchPossible

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerDecoders.cpp, строка 816 · function

```
bool Electra::FAdaptiveStreamingPlayer::IsSeamlessBufferSwitchPossible(EStreamType InStreamType,const TSharedPtrTS<FStreamDataBuffers> & InFromStreamBuffers)
```

AST · строки 816–832

```
818 Объявляет — TSharedPtrTS<FMultiTrackAccessUnitBuffer> Buffer = GetStreamBuffer(InStreamType, InFromStreamBuffers);
819 Если (Buffer.IsValid())
822   Объявляет — FAccessUnit* PeekedAU = nullptr;
823   Вызывает Buffer->PeekAndAddRef(PeekedAU)
824   Если (PeekedAU)
826     Объявляет — bool bFirstIsRenderedKeyframe = PeekedAU->bIsSyncSample && (!PeekedAU->EarliestPTS.IsValid() || (PeekedAU->EarliestPTS.IsValid() && PeekedAU->PTS >= PeekedAU->EarliestPTS));
827     Вызывает FAccessUnit::Release(PeekedAU)
828     Возвращает bFirstIsRenderedKeyframe
831 Возвращает false
```

<a id="sym-443565"></a>

## Electra::FAdaptiveStreamingPlayer::Deprecate_InternalInitializeDecoderLimits

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerDecoders.cpp, строка 835 · function

```
void Electra::FAdaptiveStreamingPlayer::Deprecate_InternalInitializeDecoderLimits()
```

AST · строки 835–851

```
841 Если (PlayerOptions.HaveKey(OptionKeyMaxVerticalResolution))
843   Записывает в PlayerConfig.H264LimitUpto30fps.MaxResolution.Height значение PlayerConfig.H264LimitAbove30fps.MaxResolution.Height = (int32)PlayerOptions.GetValue(OptionKeyMaxVerticalResolution).GetInt64()
847 Если (PlayerOptions.HaveKey(OptionKeyMaxVerticalResolutionAbove30fps))
849   Записывает в PlayerConfig.H264LimitAbove30fps.MaxResolution.Height значение (int32)PlayerOptions.GetValue(OptionKeyMaxVerticalResolutionAbove30fps).GetInt64()
```

<a id="sym-443566"></a>

## Electra::FAdaptiveStreamingPlayer::Deprecate_InternalStreamAllowedAsPerLimits

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerDecoders.cpp, строка 853 · function

```
bool Electra::FAdaptiveStreamingPlayer::Deprecate_InternalStreamAllowedAsPerLimits(const FStreamCodecInformation & InStreamCodecInfo) const
```

AST · строки 853–870

```
855 Если (InStreamCodecInfo.GetCodec() == FStreamCodecInformation::ECodec::H264)
857   Объявляет — const double Rate = InStreamCodecInfo.GetFrameRate().IsValid() ? InStreamCodecInfo.GetFrameRate().GetAsDouble() : 30.0;
858   Объявляет — const AdaptiveStreamingPlayerConfig::FConfiguration::FVideoDecoderLimit* DecoderLimit = &PlayerConfig.H264LimitUpto30fps;
859   Если (Rate > 31.0)
861     Записывает в DecoderLimit значение &PlayerConfig.H264LimitAbove30fps
864   Если (DecoderLimit->MaxResolution.Height && InStreamCodecInfo.GetResolution().Height > DecoderLimit->MaxResolution.Height)
866     Возвращает false
869 Возвращает true
```

<a id="sym-443567"></a>

## Electra::FAdaptiveStreamingPlayer::DispatchBufferingEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 17 · function

```
void Electra::FAdaptiveStreamingPlayer::DispatchBufferingEvent(bool bBegin,FAdaptiveStreamingPlayer::EPlayerState Reason)
```

AST · строки 17–31

```
19 Если (bBegin)
21   Вызывает DispatchEvent(FMetricEvent::ReportBufferingStart(Reason == EPlayerState::eState_Buffering ? Metrics::EBufferingReason::Initial : Reason == EPlayerState::eState_Rebuffering ? Metrics::EBufferingReason::Rebuffering : Reason == EPlayerState::eState_Seeking ? Metrics::EBufferingReason::Seeking : Metrics::EBufferingReason::Rebuffering))
25 Иначе
27   Вызывает DispatchEvent(FMetricEvent::ReportBufferingEnd(Reason == EPlayerState::eState_Buffering ? Metrics::EBufferingReason::Initial : Reason == EPlayerState::eState_Rebuffering ? Metrics::EBufferingReason::Rebuffering : Reason == EPlayerState::eState_Seeking ? Metrics::EBufferingReason::Seeking : Metrics::EBufferingReason::Rebuffering))
```

<a id="sym-443568"></a>

## Electra::FAdaptiveStreamingPlayer::DispatchBufferUtilizationEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 35 · function

```
void Electra::FAdaptiveStreamingPlayer::DispatchBufferUtilizationEvent(EStreamType BufferType)
```

AST · строки 35–63

```
37 Объявляет — const FAccessUnitBufferInfo* BufferStats = nullptr;
38 Объявляет — const FAccessUnitBuffer::FConfiguration* BufferConfig = nullptr;
39 Если (BufferType == EStreamType::Video)
41   Записывает в BufferStats значение &VideoBufferStats.StreamBuffer
42   Записывает в BufferConfig значение &PlayerConfig.StreamBufferConfigVideo
44 Иначе
44   Если (BufferType == EStreamType::Audio)
46     Записывает в BufferStats значение &AudioBufferStats.StreamBuffer
47     Записывает в BufferConfig значение &PlayerConfig.StreamBufferConfigAudio
49   Иначе
49     Если (BufferType == EStreamType::Subtitle)
51       Записывает в BufferStats значение &TextBufferStats.StreamBuffer
52       Записывает в BufferConfig значение &PlayerConfig.StreamBufferConfigText
54 Если (BufferStats)
56   Объявляет — Metrics::FBufferStats stats;
57   Записывает в stats.BufferType значение BufferType
58   Записывает в stats.MaxDurationInSeconds значение BufferConfig ? BufferConfig->MaxDuration.GetAsSeconds() : 0.0
59   Записывает в stats.DurationInUse значение BufferStats->PlayableDuration.GetAsSeconds()
60   Записывает в stats.BytesInUse значение BufferStats->CurrentMemInUse
61   Вызывает DispatchEvent(FMetricEvent::ReportBufferUtilization(stats))
```

<a id="sym-443569"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::FAdaptiveStreamingPlayerAEMSHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 84 · prototype

```
Electra::FAdaptiveStreamingPlayerAEMSHandler::FAdaptiveStreamingPlayerAEMSHandler()
```

[Разбор связанной реализации](symbols-0444.md#sym-443585)

<a id="sym-443570"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::~FAdaptiveStreamingPlayerAEMSHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 85 · prototype

```
Electra::FAdaptiveStreamingPlayerAEMSHandler::~FAdaptiveStreamingPlayerAEMSHandler()
```

[Разбор связанной реализации](symbols-0444.md#sym-443586)

<a id="sym-443571"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::ExecutePendingEvents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 87 · prototype

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::ExecutePendingEvents(FTimeValue CurrentPlaybackTime)
```

[Разбор связанной реализации](symbols-0444.md#sym-443587)

<a id="sym-443572"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::FlushEverything

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 88 · prototype

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::FlushEverything()
```

[Разбор связанной реализации](symbols-0444.md#sym-443588)

<a id="sym-443573"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::FlushDynamic

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 89 · prototype

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::FlushDynamic()
```

[Разбор связанной реализации](symbols-0444.md#sym-443589)

<a id="sym-443574"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::NewUpcomingPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 90 · prototype

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::NewUpcomingPeriod(FString NewPeriodID,FTimeRange NewPeriodTimeRange)
```

[Разбор связанной реализации](symbols-0444.md#sym-443591)

<a id="sym-443575"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::PlaybackStartingUp

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 91 · prototype

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::PlaybackStartingUp()
```

[Разбор связанной реализации](symbols-0444.md#sym-443592)

<a id="sym-443576"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::PlaybackPeriodTransition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 92 · prototype

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::PlaybackPeriodTransition(FString NewPeriodID,FTimeRange NewPeriodTimeRange)
```

[Разбор связанной реализации](symbols-0444.md#sym-443593)

<a id="sym-443577"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::PlaybackReachedEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 93 · prototype

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::PlaybackReachedEnd(FTimeValue CurrentPlaybackTime)
```

[Разбор связанной реализации](symbols-0444.md#sym-443594)

<a id="sym-443578"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::AddEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 95 · prototype

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::AddEvent(TSharedPtrTS<IAdaptiveStreamingPlayerAEMSEvent> InNewEvent,FString InPeriodID,EEventAddMode InAddMode)
```

[Разбор связанной реализации](symbols-0444.md#sym-443595)

<a id="sym-443579"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::AddAEMSReceiver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 96 · prototype

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::AddAEMSReceiver(TWeakPtrTS<IAdaptiveStreamingPlayerAEMSReceiver> InReceiver,FString InForSchemeIdUri,FString InForValue,IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode InDispatchMode,bool bIsAppReceiver)
```

[Разбор связанной реализации](symbols-0444.md#sym-443597)

<a id="sym-443580"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::RemoveAEMSReceiver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 97 · prototype

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::RemoveAEMSReceiver(TWeakPtrTS<IAdaptiveStreamingPlayerAEMSReceiver> InReceiver,FString InForSchemeIdUri,FString InForValue,IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode InDispatchMode)
```

[Разбор связанной реализации](symbols-0444.md#sym-443598)

<a id="sym-443581"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::DiscardAllPeriodEvents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 116 · prototype

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::DiscardAllPeriodEvents(const FString & ForPeriod)
```

[Разбор связанной реализации](symbols-0444.md#sym-443590)

<a id="sym-443582"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::FireEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 117 · prototype

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::FireEvent(TSharedPtrTS<FEnqueuedEvent> InEvent,IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode InDispatchMode)
```

[Разбор связанной реализации](symbols-0444.md#sym-443599)

<a id="sym-443583"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::FireEventsInRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 118 · prototype

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::FireEventsInRange(FTimeRange InRange)
```

[Разбор связанной реализации](symbols-0444.md#sym-443600)

<a id="sym-443584"></a>

## Electra::IAdaptiveStreamingPlayerAEMSHandler::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 137 · function

```
IAdaptiveStreamingPlayerAEMSHandler * Electra::IAdaptiveStreamingPlayerAEMSHandler::Create()
```

AST · строки 137–140

```
139 Возвращает new FAdaptiveStreamingPlayerAEMSHandler
```

<a id="sym-443585"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::FAdaptiveStreamingPlayerAEMSHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 144 · function

```
Electra::FAdaptiveStreamingPlayerAEMSHandler::FAdaptiveStreamingPlayerAEMSHandler()
```

AST · строки 144–146

```
145 Пустое тело функции.
```

<a id="sym-443586"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::~FAdaptiveStreamingPlayerAEMSHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 148 · function

```
Electra::FAdaptiveStreamingPlayerAEMSHandler::~FAdaptiveStreamingPlayerAEMSHandler()
```

Передаёт управление FlushEverything без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает FlushEverything()
```

<a id="sym-443587"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::ExecutePendingEvents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 153 · function

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::ExecutePendingEvents(FTimeValue CurrentPlaybackTime)
```

AST · строки 153–170

```
155 Объявляет — FTimeValue DeltaTime = CurrentPlaybackTime - LastPlayPos;
156 Если (!DeltaTime.IsValid() || DeltaTime < FTimeValue::GetZero())
158   Записывает в DeltaTime значение HandlingInterval
162 Если (DeltaTime >= HandlingInterval)
164   Объявляет — FTimeRange TriggerRange;
165   Записывает в TriggerRange.Start значение LastPlayPos.IsValid() ? LastPlayPos : CurrentPlaybackTime - HandlingInterval
166   Записывает в TriggerRange.End значение CurrentPlaybackTime
167   Записывает в LastPlayPos значение CurrentPlaybackTime
168   Вызывает FireEventsInRange(TriggerRange)
```

<a id="sym-443588"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::FlushEverything

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 172 · function

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::FlushEverything()
```

AST · строки 172–176

```
174 Объявляет — FScopeLock lock(&Lock);
175 Вызывает EnqueuedEvents.Empty()
```

<a id="sym-443589"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::FlushDynamic

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 178 · function

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::FlushDynamic()
```

AST · строки 178–194

```
180 Объявляет — FScopeLock lock(&Lock);
181 Цикл — for(int32 i=0; i<EnqueuedEvents.Num(); ++i)
183   Выбор ветви — switch(EnqueuedEvents[i]->Event->GetOrigin())
186     Ветка IAdaptiveStreamingPlayerAEMSEvent::EOrigin::EventStream
187       Выходит из ближайшего цикла или switch — break;
188     Ветка default
189       Вызывает EnqueuedEvents.RemoveAt(i)
190       Операция — --i
191       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-443590"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::DiscardAllPeriodEvents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 196 · function

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::DiscardAllPeriodEvents(const FString & ForPeriod)
```

AST · строки 196–207

```
198 Объявляет — FScopeLock lock(&Lock);
199 Цикл — for(int32 i=0; i<EnqueuedEvents.Num(); ++i)
201   Если (EnqueuedEvents[i]->PeriodID.Equals(ForPeriod))
203     Вызывает EnqueuedEvents.RemoveAt(i)
204     Операция — --i
```

<a id="sym-443591"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::NewUpcomingPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 210 · function

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::NewUpcomingPeriod(FString NewPeriodID,FTimeRange NewPeriodTimeRange)
```

AST · строки 210–213

```
211 Пустое тело функции.
```

<a id="sym-443592"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::PlaybackStartingUp

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 215 · function

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::PlaybackStartingUp()
```

AST · строки 215–221

```
217 Вызывает CurrentPeriodID.Empty()
218 Записывает в bHaveCurrentPlayPeriod значение false
219 Вызывает FlushDynamic()
220 Вызывает LastPlayPos.SetToInvalid()
```

<a id="sym-443593"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::PlaybackPeriodTransition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 223 · function

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::PlaybackPeriodTransition(FString NewPeriodID,FTimeRange NewPeriodTimeRange)
```

AST · строки 223–232

```
225 Если (bHaveCurrentPlayPeriod)
228   Вызывает DiscardAllPeriodEvents(CurrentPeriodID)
230 Записывает в CurrentPeriodID значение NewPeriodID
231 Записывает в bHaveCurrentPlayPeriod значение true
```

<a id="sym-443594"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::PlaybackReachedEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 234 · function

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::PlaybackReachedEnd(FTimeValue CurrentPlaybackTime)
```

AST · строки 234–241

```
236 Объявляет — FTimeRange TriggerRange;
238 Записывает в TriggerRange.Start значение CurrentPlaybackTime - HandlingInterval
239 Записывает в TriggerRange.End значение CurrentPlaybackTime + PlaybackEndThreshold
240 Вызывает FireEventsInRange(TriggerRange)
```

<a id="sym-443595"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::AddEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 243 · function

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::AddEvent(TSharedPtrTS<IAdaptiveStreamingPlayerAEMSEvent> InNewEvent,FString InPeriodID,EEventAddMode InAddMode)
```

AST · строки 243–290

```
247 Объявляет — FScopeLock lock(&Lock);
249 Объявляет — TArray<TSharedPtrTS<FSubscriber>> Receivers;
250 Вызывает Subscribers.MultiFind(InNewEvent->GetSchemeIdUri(), Receivers)
251 Вызывает Subscribers.MultiFind(AllSchemeWildcard, Receivers)
252 Если (Receivers.Num())
256   Объявляет — int32 EventIdx = EnqueuedEvents.IndexOfByPredicate([InNewEvent](const TSharedPtrTS<FEnqueuedEvent>& This) { return InNewEvent->GetSchemeIdUri().Equals(This->Event->GetSchemeIdUri()) && InNewEvent->GetID().Equals(This->Event->GetID()) && (InNewEvent->GetValue().IsEmpty() || InNewEvent->GetValue().Equals(This->Event->GetValue())); });
262   Объявляет — TSharedPtrTS<FEnqueuedEvent> Ev;
263   Объявляет — bool bIsNewEvent = false;
264   Если (EventIdx == INDEX_NONE)
266     Записывает в Ev значение MakeSharedTS<FEnqueuedEvent>()
267     Записывает в bIsNewEvent значение true
269   Иначе
269     Если (InAddMode == EEventAddMode::UpdateIfExists)
271       Записывает в Ev значение EnqueuedEvents[EventIdx]
273   Если (Ev.IsValid())
275     Записывает в Ev->PeriodID значение MoveTemp(InPeriodID)
276     Записывает в Ev->Event значение InNewEvent
277     Вызывает Ev->Subscribers.Empty()
278     Цикл — for(int32 i=0; i<Receivers.Num(); ++i)
280       Вызывает Ev->Subscribers.Emplace(Receivers[i])
282     Если (bIsNewEvent)
284       Вызывает EnqueuedEvents.Emplace(Ev)
285       Вызывает lock.Unlock()
286       Вызывает FireEvent(Ev, IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode::OnReceive)
```

<a id="sym-443596"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::AddEvent::__anone1f803c50102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 256 · function

```
Electra::FAdaptiveStreamingPlayerAEMSHandler::AddEvent::__anone1f803c50102(const TSharedPtrTS<FEnqueuedEvent>& This)
```

Лямбда AST · строки 256–260

```
256 Захват лямбды — [InNewEvent]
257 Возвращает InNewEvent->GetSchemeIdUri().Equals(This->Event->GetSchemeIdUri()) && InNewEvent->GetID().Equals(This->Event->GetID()) && (InNewEvent->GetValue().IsEmpty() || InNewEvent->GetValue().Equals(This->Event->GetValue()))
```

<a id="sym-443597"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::AddAEMSReceiver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 292 · function

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::AddAEMSReceiver(TWeakPtrTS<IAdaptiveStreamingPlayerAEMSReceiver> InReceiver,FString InForSchemeIdUri,FString InForValue,IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode InDispatchMode,bool bIsAppReceiver)
```

AST · строки 292–313

```
294 Объявляет — bool bWildcard = InForSchemeIdUri.Equals(TEXT("*"));
296 Если (InForSchemeIdUri.Equals(TEXT("urn:mpeg:dash:event:catchall:2020")))
298   Записывает в InForSchemeIdUri значение AllSchemeWildcard
300 Если (InForSchemeIdUri.Equals(AllSchemeWildcard))
302   Вызывает InForValue.Empty()
305 Объявляет — TSharedPtrTS<FSubscriber> sub = MakeSharedTS<FSubscriber>();
306 Записывает в sub->Receiver значение InReceiver
307 Записывает в sub->ForValue значение InForValue
308 Записывает в sub->DispatchMode значение InDispatchMode
309 Записывает в sub->bIsAppSubscriber значение bIsAppReceiver
310 Записывает в sub->bReceivesAll значение bWildcard
311 Объявляет — FScopeLock lock(&Lock);
312 Вызывает Subscribers.Add(InForSchemeIdUri, sub)
```

<a id="sym-443598"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::RemoveAEMSReceiver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 315 · function

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::RemoveAEMSReceiver(TWeakPtrTS<IAdaptiveStreamingPlayerAEMSReceiver> InReceiver,FString InForSchemeIdUri,FString InForValue,IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode InDispatchMode)
```

AST · строки 315–334

```
317 Если (InForSchemeIdUri.Equals(TEXT("urn:mpeg:dash:event:catchall:2020")))
319   Записывает в InForSchemeIdUri значение AllSchemeWildcard
321 Если (InForSchemeIdUri.Equals(AllSchemeWildcard))
323   Вызывает InForValue.Empty()
325 Объявляет — FScopeLock lock(&Lock);
326 Цикл — for(TMultiMap<FString, TSharedPtrTS<FSubscriber>>::TKeyIterator It = Subscribers.CreateKeyIterator(InForSchemeIdUri); It; ++It)
328   Если (It.Value()->Receiver == InReceiver && It.Value()->ForValue == InForValue && It.Value()->DispatchMode == InDispatchMode)
330     Вызывает It.RemoveCurrent()
331     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-443599"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::FireEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 337 · function

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::FireEvent(TSharedPtrTS<FEnqueuedEvent> InEvent,IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode InDispatchMode)
```

AST · строки 337–366

```
339 Цикл — for(int32 nSub=0; nSub<InEvent->Subscribers.Num(); ++nSub)
341   Объявляет — TSharedPtrTS<FSubscriber> Subscriber = InEvent->Subscribers[nSub].Pin();
342   Если (Subscriber.IsValid())
344     Объявляет — TSharedPtrTS<IAdaptiveStreamingPlayerAEMSReceiver> Receiver = Subscriber->Receiver.Pin();
345     Если (Receiver.IsValid())
347       Если (Subscriber->DispatchMode == InDispatchMode && (Subscriber->ForValue.IsEmpty() || Subscriber->ForValue.Equals(InEvent->Event->GetValue())))
351         Если (Subscriber->bIsAppSubscriber && Subscriber->bReceivesAll)
356           Если (ReservedEventSchemeNames::IgnoredByWildcard.Contains(InEvent->Event->GetSchemeIdUri()))
358             Переходит к следующей итерации — continue;
361         Вызывает Receiver->OnMediaPlayerEventReceived(InEvent->Event, InDispatchMode)
```

<a id="sym-443600"></a>

## Electra::FAdaptiveStreamingPlayerAEMSHandler::FireEventsInRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.cpp, строка 368 · function

```
void Electra::FAdaptiveStreamingPlayerAEMSHandler::FireEventsInRange(FTimeRange InRange)
```

AST · строки 368–399

```
370 Объявляет — TArray<TSharedPtrTS<FEnqueuedEvent>> EventsToFire;
371 Объявляет — FScopeLock lock(&Lock);
374 Цикл — for(int32 i=0; i<EnqueuedEvents.Num(); ++i)
376   Объявляет — FTimeValue evS = EnqueuedEvents[i]->Event->GetPresentationTime();
377   Объявляет — FTimeValue evD = EnqueuedEvents[i]->Event->GetDuration();
378   Объявляет — FTimeValue evE = evS + (evD.IsValid() ? evD : FTimeValue::GetZero());
381   Если (evE < InRange.Start)
383     Вызывает EnqueuedEvents.RemoveAt(i)
384     Операция — --i
386   Иначе
386     Если (evS >= InRange.Start && evS <= InRange.End)
388       Вызывает EventsToFire.Emplace(EnqueuedEvents[i])
389       Вызывает EnqueuedEvents.RemoveAt(i)
390       Операция — --i
393 Вызывает lock.Unlock()
395 Цикл — for(int32 i=0; i<EventsToFire.Num(); ++i)
397   Вызывает FireEvent(EventsToFire[i], IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode::OnStart)
```

<a id="sym-443601"></a>

## Electra::IAdaptiveStreamingPlayerAEMSEvent::~IAdaptiveStreamingPlayerAEMSEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.h, строка 21 · prototype

```
Electra::IAdaptiveStreamingPlayerAEMSEvent::~IAdaptiveStreamingPlayerAEMSEvent()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-443602"></a>

## Electra::IAdaptiveStreamingPlayerAEMSEvent::GetOrigin

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.h, строка 24 · prototype

```
EOrigin Electra::IAdaptiveStreamingPlayerAEMSEvent::GetOrigin() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443603"></a>

## Electra::IAdaptiveStreamingPlayerAEMSEvent::GetSchemeIdUri

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.h, строка 27 · prototype

```
FString Electra::IAdaptiveStreamingPlayerAEMSEvent::GetSchemeIdUri() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443604"></a>

## Electra::IAdaptiveStreamingPlayerAEMSEvent::GetValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.h, строка 30 · prototype

```
FString Electra::IAdaptiveStreamingPlayerAEMSEvent::GetValue() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443605"></a>

## Electra::IAdaptiveStreamingPlayerAEMSEvent::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.h, строка 33 · prototype

```
FString Electra::IAdaptiveStreamingPlayerAEMSEvent::GetID() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443606"></a>

## Electra::IAdaptiveStreamingPlayerAEMSEvent::GetPresentationTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.h, строка 36 · prototype

```
FTimeValue Electra::IAdaptiveStreamingPlayerAEMSEvent::GetPresentationTime() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443607"></a>

## Electra::IAdaptiveStreamingPlayerAEMSEvent::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.h, строка 39 · prototype

```
FTimeValue Electra::IAdaptiveStreamingPlayerAEMSEvent::GetDuration() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443608"></a>

## Electra::IAdaptiveStreamingPlayerAEMSEvent::GetMessageData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.h, строка 42 · prototype

```
const TArray<uint8> & Electra::IAdaptiveStreamingPlayerAEMSEvent::GetMessageData() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443609"></a>

## Electra::IAdaptiveStreamingPlayerAEMSReceiver::~IAdaptiveStreamingPlayerAEMSReceiver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.h, строка 60 · prototype

```
Electra::IAdaptiveStreamingPlayerAEMSReceiver::~IAdaptiveStreamingPlayerAEMSReceiver()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-443610"></a>

## Electra::IAdaptiveStreamingPlayerAEMSReceiver::OnMediaPlayerEventReceived

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.h, строка 68 · prototype

```
void Electra::IAdaptiveStreamingPlayerAEMSReceiver::OnMediaPlayerEventReceived(TSharedPtrTS<IAdaptiveStreamingPlayerAEMSEvent> InEvent,EDispatchMode InDispatchMode)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443611"></a>

## Electra::IAdaptiveStreamingPlayerAEMSHandler::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.h, строка 77 · prototype

```
IAdaptiveStreamingPlayerAEMSHandler * Electra::IAdaptiveStreamingPlayerAEMSHandler::Create()
```

[Разбор связанной реализации](symbols-0444.md#sym-443584)

<a id="sym-443612"></a>

## Electra::IAdaptiveStreamingPlayerAEMSHandler::~IAdaptiveStreamingPlayerAEMSHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.h, строка 78 · prototype

```
Electra::IAdaptiveStreamingPlayerAEMSHandler::~IAdaptiveStreamingPlayerAEMSHandler()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-443613"></a>

## Electra::IAdaptiveStreamingPlayerAEMSHandler::ExecutePendingEvents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.h, строка 81 · prototype

```
void Electra::IAdaptiveStreamingPlayerAEMSHandler::ExecutePendingEvents(FTimeValue CurrentPlaybackTime)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443614"></a>

## Electra::IAdaptiveStreamingPlayerAEMSHandler::FlushEverything

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.h, строка 83 · prototype

```
void Electra::IAdaptiveStreamingPlayerAEMSHandler::FlushEverything()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443615"></a>

## Electra::IAdaptiveStreamingPlayerAEMSHandler::FlushDynamic

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.h, строка 85 · prototype

```
void Electra::IAdaptiveStreamingPlayerAEMSHandler::FlushDynamic()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443616"></a>

## Electra::IAdaptiveStreamingPlayerAEMSHandler::NewUpcomingPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.h, строка 87 · prototype

```
void Electra::IAdaptiveStreamingPlayerAEMSHandler::NewUpcomingPeriod(FString NewPeriodID,FTimeRange NewPeriodTimeRange)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443617"></a>

## Electra::IAdaptiveStreamingPlayerAEMSHandler::PlaybackStartingUp

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.h, строка 89 · prototype

```
void Electra::IAdaptiveStreamingPlayerAEMSHandler::PlaybackStartingUp()
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443618"></a>

## Electra::IAdaptiveStreamingPlayerAEMSHandler::PlaybackPeriodTransition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.h, строка 91 · prototype

```
void Electra::IAdaptiveStreamingPlayerAEMSHandler::PlaybackPeriodTransition(FString NewPeriodID,FTimeRange NewPeriodTimeRange)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443619"></a>

## Electra::IAdaptiveStreamingPlayerAEMSHandler::PlaybackReachedEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.h, строка 93 · prototype

```
void Electra::IAdaptiveStreamingPlayerAEMSHandler::PlaybackReachedEnd(FTimeValue CurrentPlaybackTime)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443620"></a>

## Electra::IAdaptiveStreamingPlayerAEMSHandler::AddEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.h, строка 102 · prototype

```
void Electra::IAdaptiveStreamingPlayerAEMSHandler::AddEvent(TSharedPtrTS<IAdaptiveStreamingPlayerAEMSEvent> InNewEvent,FString InPeriodID,EEventAddMode InAddMode)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443621"></a>

## Electra::IAdaptiveStreamingPlayerAEMSHandler::AddAEMSReceiver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.h, строка 106 · prototype

```
void Electra::IAdaptiveStreamingPlayerAEMSHandler::AddAEMSReceiver(TWeakPtrTS<IAdaptiveStreamingPlayerAEMSReceiver> InReceiver,FString InForSchemeIdUri,FString InForValue,IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode InDispatchMode,bool bIsAppReceiver)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443622"></a>

## Electra::IAdaptiveStreamingPlayerAEMSHandler::RemoveAEMSReceiver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerEvents.h, строка 107 · prototype

```
void Electra::IAdaptiveStreamingPlayerAEMSHandler::RemoveAEMSReceiver(TWeakPtrTS<IAdaptiveStreamingPlayerAEMSReceiver> InReceiver,FString InForSchemeIdUri,FString InForValue,IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode InDispatchMode)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-443623"></a>

## Electra::FMediaRenderClock::FMediaRenderClock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 72 · function

```
Electra::FMediaRenderClock::FMediaRenderClock()
```

AST · строки 72–75

```
73 Инициализирует — : bIsPaused(true)
74 Пустое тело функции.
```

<a id="sym-443624"></a>

## Electra::FMediaRenderClock::~FMediaRenderClock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 77 · prototype

```
Electra::FMediaRenderClock::~FMediaRenderClock()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-443625"></a>

## Electra::FMediaRenderClock::SetCurrentTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 79 · function

```
void Electra::FMediaRenderClock::SetCurrentTime(ERendererType ForRenderer,const FTimeValue & CurrentRenderTime)
```

AST · строки 79–90

```
81 Объявляет — FClock* Clk = GetClock(ForRenderer);
82 Если (Clk)
84   Объявляет — FTimeValue Now(MEDIAutcTime::Current());
85   Объявляет — FScopeLock lock(&Lock);
86   Записывает в Clk->RenderTime значение CurrentRenderTime
87   Записывает в Clk->LastSystemBaseTime значение Now
88   Вызывает Clk->RunningTimeOffset.SetToZero()
```

<a id="sym-443626"></a>

## Electra::FMediaRenderClock::GetInterpolatedRenderTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 92 · function

```
FTimeValue Electra::FMediaRenderClock::GetInterpolatedRenderTime(ERendererType FromRenderer)
```

AST · строки 92–105

```
94 Объявляет — FClock* Clk = GetClock(FromRenderer);
95 Если (Clk)
97   Объявляет — FTimeValue Now(MEDIAutcTime::Current());
98   Объявляет — FScopeLock lock(&Lock);
99   Объявляет — FTimeValue diff = !bIsPaused ? Now - Clk->LastSystemBaseTime : FTimeValue::GetZero();
100   Объявляет — FTimeValue r(Clk->RenderTime);
101   Обновляет r операцией += с Clk->RunningTimeOffset + diff
102   Возвращает r
104 Возвращает FTimeValue()
```

<a id="sym-443627"></a>

## Electra::FMediaRenderClock::Start

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 107 · function

```
void Electra::FMediaRenderClock::Start()
```

AST · строки 107–119

```
109 Объявляет — FTimeValue Now(MEDIAutcTime::Current());
110 Объявляет — FScopeLock lock(&Lock);
111 Если (bIsPaused)
113   Цикл — for(int32 i = 0; i < FMEDIA_STATIC_ARRAY_COUNT(Clock); ++i)
115     Записывает в Clock[i].LastSystemBaseTime значение Now
117   Записывает в bIsPaused значение false
```

<a id="sym-443628"></a>

## Electra::FMediaRenderClock::Stop

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 121 · function

```
void Electra::FMediaRenderClock::Stop()
```

AST · строки 121–134

```
123 Объявляет — FTimeValue Now(MEDIAutcTime::Current());
124 Объявляет — FScopeLock lock(&Lock);
125 Если (!bIsPaused)
127   Записывает в bIsPaused значение true
128   Цикл — for(int32 i=0; i<FMEDIA_STATIC_ARRAY_COUNT(Clock); ++i)
130     Объявляет — FTimeValue diff = Now - Clock[i].LastSystemBaseTime;
131     Обновляет Clock[i].RunningTimeOffset операцией += с diff
```

<a id="sym-443629"></a>

## Electra::FMediaRenderClock::IsRunning

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 136 · function

```
bool Electra::FMediaRenderClock::IsRunning() const
```

Возвращает результат применения оператора ! к bIsPaused.

AST · строки 136–139

```
138 Возвращает !bIsPaused
```

<a id="sym-443630"></a>

## Electra::FMediaRenderClock::FClock::FClock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 144 · function

```
Electra::FMediaRenderClock::FClock::FClock()
```

AST · строки 144–148

```
146 Записывает в LastSystemBaseTime значение MEDIAutcTime::Current()
147 Вызывает RunningTimeOffset.SetToZero()
```

<a id="sym-443631"></a>

## Electra::FMediaRenderClock::GetClock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 154 · function

```
FClock * Electra::FMediaRenderClock::GetClock(ERendererType ForRenderer)
```

AST · строки 154–173

```
156 Объявляет — FClock* Clk = nullptr;
157 Выбор ветви — switch(ForRenderer)
159   Ветка IMediaRenderClock::ERendererType::Video
160     Записывает в Clk значение &Clock[0]
161     Выходит из ближайшего цикла или switch — break;
162   Ветка IMediaRenderClock::ERendererType::Audio
163     Записывает в Clk значение &Clock[1]
164     Выходит из ближайшего цикла или switch — break;
165   Ветка IMediaRenderClock::ERendererType::Subtitles
166     Записывает в Clk значение &Clock[2]
167     Выходит из ближайшего цикла или switch — break;
168   Ветка default
169     Записывает в Clk значение nullptr
170     Выходит из ближайшего цикла или switch — break;
172 Возвращает Clk
```

<a id="sym-443632"></a>

## Electra::FDroppedFrameStats::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 188 · function

```
void Electra::FDroppedFrameStats::Clear()
```

AST · строки 188–195

```
190 Вызывает Entries.Empty()
191 Записывает в LastProcessedTime значение -1
192 Записывает в PausedDelta значение -1
193 Записывает в NumIntervals значение 0
194 Записывает в NumIntervalsWithDrops значение 0
```

<a id="sym-443633"></a>

## Electra::FPlaybackState::FPlaybackState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 213 · function

```
Electra::FPlaybackState::FPlaybackState()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает Reset()
```

<a id="sym-443634"></a>

## Electra::FPlaybackState::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 217 · function

```
void Electra::FPlaybackState::Reset()
```

AST · строки 217–246

```
219 Объявляет — FScopeLock lock(&Lock);
220 Вызывает SeekableRange.Reset()
221 Вызывает Duration.SetToInvalid()
222 Вызывает CurrentPlayPosition.SetToInvalid()
223 Вызывает EncoderLatency.SetToInvalid()
224 Вызывает CurrentLiveLatency.SetToInvalid()
225 Вызывает EndPlaybackAtTime.SetToInvalid()
226 Записывает в LoopState значение {}
227 Вызывает ActivePlaybackRange.Reset()
228 Вызывает NewPlaybackRange.Reset()
229 Вызывает UnthinnedPlaybackRates.Empty()
230 Вызывает ThinnedPlaybackRates.Empty()
231 Записывает в CurrentPlaybackRate значение 0.0
232 Записывает в DesiredPlaybackRate значение 0.0
233 Записывает в bHaveMetadata значение false
234 Записывает в bHasEnded значение false
235 Записывает в bIsSeeking значение false
236 Записывает в bIsBuffering значение false
237 Записывает в bIsPlaying значение false
238 Записывает в bIsPaused значение false
239 Записывает в bPlayrangeHasChanged значение false
240 Записывает в bLoopStateHasChanged значение false
241 Записывает в bShouldPlayOnLiveEdge значение false
242 Цикл — for(int32 i=0; i<UE_ARRAY_COUNT(CurrentSegmentDownloadTimeRange); ++i)
244   Вызывает CurrentSegmentDownloadTimeRange[i].Reset()
```

<a id="sym-443635"></a>

## Electra::FPlaybackState::SetSeekableRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 279 · function

```
void Electra::FPlaybackState::SetSeekableRange(const FTimeRange & TimeRange)
```

AST · строки 279–283

```
281 Объявляет — FScopeLock lock(&Lock);
282 Записывает в SeekableRange значение TimeRange
```

<a id="sym-443636"></a>

## Electra::FPlaybackState::GetSeekableRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 284 · function

```
void Electra::FPlaybackState::GetSeekableRange(FTimeRange & OutRange) const
```

AST · строки 284–288

```
286 Объявляет — FScopeLock lock(&Lock);
287 Записывает в OutRange значение SeekableRange
```

<a id="sym-443637"></a>

## Electra::FPlaybackState::SetTimelineRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 290 · function

```
void Electra::FPlaybackState::SetTimelineRange(const FTimeRange & TimeRange)
```

AST · строки 290–294

```
292 Объявляет — FScopeLock lock(&Lock);
293 Записывает в TimelineRange значение TimeRange
```

<a id="sym-443638"></a>

## Electra::FPlaybackState::GetTimelineRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 295 · function

```
void Electra::FPlaybackState::GetTimelineRange(FTimeRange & OutRange) const
```

AST · строки 295–299

```
297 Объявляет — FScopeLock lock(&Lock);
298 Записывает в OutRange значение TimelineRange
```

<a id="sym-443639"></a>

## Electra::FPlaybackState::SetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 301 · function

```
void Electra::FPlaybackState::SetDuration(const FTimeValue & InDuration)
```

AST · строки 301–305

```
303 Объявляет — FScopeLock lock(&Lock);
304 Записывает в Duration значение InDuration
```

<a id="sym-443640"></a>

## Electra::FPlaybackState::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 306 · function

```
FTimeValue Electra::FPlaybackState::GetDuration() const
```

AST · строки 306–310

```
308 Объявляет — FScopeLock lock(&Lock);
309 Возвращает Duration
```

<a id="sym-443641"></a>

## Electra::FPlaybackState::SetPlayPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 312 · function

```
void Electra::FPlaybackState::SetPlayPosition(const FTimeValue & InPosition)
```

AST · строки 312–316

```
314 Объявляет — FScopeLock lock(&Lock);
315 Записывает в CurrentPlayPosition значение InPosition
```

<a id="sym-443642"></a>

## Electra::FPlaybackState::GetPlayPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 317 · function

```
FTimeValue Electra::FPlaybackState::GetPlayPosition() const
```

AST · строки 317–321

```
319 Объявляет — FScopeLock lock(&Lock);
320 Возвращает CurrentPlayPosition
```

<a id="sym-443643"></a>

## Electra::FPlaybackState::SetEncoderLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 323 · function

```
void Electra::FPlaybackState::SetEncoderLatency(const FTimeValue & InEncoderLatency)
```

AST · строки 323–327

```
325 Объявляет — FScopeLock lock(&Lock);
326 Записывает в EncoderLatency значение InEncoderLatency
```

<a id="sym-443644"></a>

## Electra::FPlaybackState::GetEncoderLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 328 · function

```
FTimeValue Electra::FPlaybackState::GetEncoderLatency() const
```

AST · строки 328–332

```
330 Объявляет — FScopeLock lock(&Lock);
331 Возвращает EncoderLatency
```

<a id="sym-443645"></a>

## Electra::FPlaybackState::SetCurrentLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 334 · function

```
void Electra::FPlaybackState::SetCurrentLiveLatency(const FTimeValue & InCurrentLiveLatency)
```

AST · строки 334–338

```
336 Объявляет — FScopeLock lock(&Lock);
337 Записывает в CurrentLiveLatency значение InCurrentLiveLatency
```

<a id="sym-443646"></a>

## Electra::FPlaybackState::GetCurrentLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 339 · function

```
FTimeValue Electra::FPlaybackState::GetCurrentLiveLatency() const
```

AST · строки 339–343

```
341 Объявляет — FScopeLock lock(&Lock);
342 Возвращает CurrentLiveLatency
```

<a id="sym-443647"></a>

## Electra::FPlaybackState::SetShouldPlayOnLiveEdge

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 345 · function

```
void Electra::FPlaybackState::SetShouldPlayOnLiveEdge(bool bInShouldPlayOnLiveEdge)
```

AST · строки 345–349

```
347 Объявляет — FScopeLock lock(&Lock);
348 Записывает в bShouldPlayOnLiveEdge значение bInShouldPlayOnLiveEdge
```

<a id="sym-443648"></a>

## Electra::FPlaybackState::GetShouldPlayOnLiveEdge

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 350 · function

```
bool Electra::FPlaybackState::GetShouldPlayOnLiveEdge() const
```

AST · строки 350–354

```
352 Объявляет — FScopeLock lock(&Lock);
353 Возвращает bShouldPlayOnLiveEdge
```

<a id="sym-443649"></a>

## Electra::FPlaybackState::SetHaveMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 356 · function

```
void Electra::FPlaybackState::SetHaveMetadata(bool bInHaveMetadata)
```

AST · строки 356–360

```
358 Объявляет — FScopeLock lock(&Lock);
359 Записывает в bHaveMetadata значение bInHaveMetadata
```

<a id="sym-443650"></a>

## Electra::FPlaybackState::GetHaveMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 361 · function

```
bool Electra::FPlaybackState::GetHaveMetadata() const
```

AST · строки 361–365

```
363 Объявляет — FScopeLock lock(&Lock);
364 Возвращает bHaveMetadata
```

<a id="sym-443651"></a>

## Electra::FPlaybackState::SetHasEnded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 367 · function

```
void Electra::FPlaybackState::SetHasEnded(bool bInHasEnded)
```

AST · строки 367–371

```
369 Объявляет — FScopeLock lock(&Lock);
370 Записывает в bHasEnded значение bInHasEnded
```

<a id="sym-443652"></a>

## Electra::FPlaybackState::GetHasEnded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 372 · function

```
bool Electra::FPlaybackState::GetHasEnded() const
```

AST · строки 372–376

```
374 Объявляет — FScopeLock lock(&Lock);
375 Возвращает bHasEnded
```

<a id="sym-443653"></a>

## Electra::FPlaybackState::SetIsSeeking

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 378 · function

```
void Electra::FPlaybackState::SetIsSeeking(bool bInIsSeeking)
```

AST · строки 378–382

```
380 Объявляет — FScopeLock lock(&Lock);
381 Записывает в bIsSeeking значение bInIsSeeking
```

<a id="sym-443654"></a>

## Electra::FPlaybackState::GetIsSeeking

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 383 · function

```
bool Electra::FPlaybackState::GetIsSeeking() const
```

AST · строки 383–387

```
385 Объявляет — FScopeLock lock(&Lock);
386 Возвращает bIsSeeking
```

<a id="sym-443655"></a>

## Electra::FPlaybackState::SetIsBuffering

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 389 · function

```
void Electra::FPlaybackState::SetIsBuffering(bool bInIsBuffering)
```

AST · строки 389–393

```
391 Объявляет — FScopeLock lock(&Lock);
392 Записывает в bIsBuffering значение bInIsBuffering
```

<a id="sym-443656"></a>

## Electra::FPlaybackState::GetIsBuffering

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 394 · function

```
bool Electra::FPlaybackState::GetIsBuffering() const
```

AST · строки 394–398

```
396 Объявляет — FScopeLock lock(&Lock);
397 Возвращает bIsBuffering
```

<a id="sym-443657"></a>

## Electra::FPlaybackState::SetIsPlaying

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 400 · function

```
void Electra::FPlaybackState::SetIsPlaying(bool bInIsPlaying)
```

AST · строки 400–404

```
402 Объявляет — FScopeLock lock(&Lock);
403 Записывает в bIsPlaying значение bInIsPlaying
```

<a id="sym-443658"></a>

## Electra::FPlaybackState::GetIsPlaying

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 405 · function

```
bool Electra::FPlaybackState::GetIsPlaying() const
```

AST · строки 405–409

```
407 Объявляет — FScopeLock lock(&Lock);
408 Возвращает bIsPlaying
```

<a id="sym-443659"></a>

## Electra::FPlaybackState::SetIsPaused

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 411 · function

```
void Electra::FPlaybackState::SetIsPaused(bool bInIsPaused)
```

AST · строки 411–415

```
413 Объявляет — FScopeLock lock(&Lock);
414 Записывает в bIsPaused значение bInIsPaused
```

<a id="sym-443660"></a>

## Electra::FPlaybackState::GetIsPaused

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 416 · function

```
bool Electra::FPlaybackState::GetIsPaused() const
```

AST · строки 416–420

```
418 Объявляет — FScopeLock lock(&Lock);
419 Возвращает bIsPaused
```

<a id="sym-443661"></a>

## Electra::FPlaybackState::SetPausedAndPlaying

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 422 · function

```
void Electra::FPlaybackState::SetPausedAndPlaying(bool bInIsPaused,bool bInIsPlaying)
```

AST · строки 422–434

```
424 Объявляет — FScopeLock lock(&Lock);
425 Записывает в bIsPaused значение bInIsPaused
426 Записывает в bIsPlaying значение bInIsPlaying
429 Если (bIsPlaying && DesiredPlaybackRate == 0.0)
431   Записывает в DesiredPlaybackRate значение 1.0
433 Записывает в CurrentPlaybackRate значение bIsPaused ? 0.0 : bIsPlaying ? DesiredPlaybackRate : 0.0
```

<a id="sym-443662"></a>

## Electra::FPlaybackState::SetTrackMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 436 · function

```
bool Electra::FPlaybackState::SetTrackMetadata(const TArray<FTrackMetadata> & InVideoTracks,const TArray<FTrackMetadata> & InAudioTracks,const TArray<FTrackMetadata> & InSubtitleTracks)
```

AST · строки 436–461

```
438 Объявляет — FScopeLock lock(&Lock);
440 Объявляет — auto ChangedTrackMetadata = [](const TArray<FTrackMetadata> &These, const TArray<FTrackMetadata>& Other) -> bool { if (These.Num() == Other.Num()) { for(int32 i=0; i<These.Num(); ++i) { if (!These[i].Equals(Other[i])) { return true; } } return false; } return true; };
456 Объявляет — bool bChanged = ChangedTrackMetadata(VideoTracks, InVideoTracks) || ChangedTrackMetadata(AudioTracks, InAudioTracks) || ChangedTrackMetadata(SubtitleTracks, InSubtitleTracks);
457 Записывает в VideoTracks значение InVideoTracks
458 Записывает в AudioTracks значение InAudioTracks
459 Записывает в SubtitleTracks значение InSubtitleTracks
460 Возвращает bChanged
```

<a id="sym-443663"></a>

## Electra::FPlaybackState::SetTrackMetadata::__anon6c655ff20102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 441 · function

```
bool Electra::FPlaybackState::SetTrackMetadata::__anon6c655ff20102(const TArray<FTrackMetadata> &These, const TArray<FTrackMetadata>& Other)
```

Лямбда AST · строки 441–454

```
440 Захват лямбды — []
442 Если (These.Num() == Other.Num())
444   Цикл — for(int32 i=0; i<These.Num(); ++i)
446     Если (!These[i].Equals(Other[i]))
448       Возвращает true
451   Возвращает false
453 Возвращает true
```

<a id="sym-443664"></a>

## Electra::FPlaybackState::GetTrackMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 462 · function

```
void Electra::FPlaybackState::GetTrackMetadata(TArray<FTrackMetadata> & OutVideoTracks,TArray<FTrackMetadata> & OutAudioTracks,TArray<FTrackMetadata> & OutSubtitleTracks) const
```

AST · строки 462–468

```
464 Объявляет — FScopeLock lock(&Lock);
465 Записывает в OutVideoTracks значение VideoTracks
466 Записывает в OutAudioTracks значение AudioTracks
467 Записывает в OutSubtitleTracks значение SubtitleTracks
```

<a id="sym-443665"></a>

## Electra::FPlaybackState::HaveTrackMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 469 · function

```
void Electra::FPlaybackState::HaveTrackMetadata(bool & bOutHaveVideo,bool & bOutHaveAudio,bool & bOutHaveSubtitle) const
```

AST · строки 469–475

```
471 Объявляет — FScopeLock lock(&Lock);
472 Записывает в bOutHaveVideo значение VideoTracks.Num() != 0
473 Записывает в bOutHaveAudio значение AudioTracks.Num() != 0
474 Записывает в bOutHaveSubtitle значение SubtitleTracks.Num() != 0
```

<a id="sym-443666"></a>

## Electra::FPlaybackState::SetLoopState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 477 · function

```
void Electra::FPlaybackState::SetLoopState(const IAdaptiveStreamingPlayer::FLoopState & InLoopState)
```

AST · строки 477–481

```
479 Объявляет — FScopeLock lock(&Lock);
480 Записывает в LoopState значение InLoopState
```

<a id="sym-443667"></a>

## Electra::FPlaybackState::GetLoopState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 482 · function

```
void Electra::FPlaybackState::GetLoopState(IAdaptiveStreamingPlayer::FLoopState & OutLoopState) const
```

AST · строки 482–492

```
484 Объявляет — FScopeLock lock(&Lock);
485 Записывает в OutLoopState значение LoopState
488 Если (PendingLoopParams.IsValid())
490   Записывает в OutLoopState.bIsEnabled значение PendingLoopParams->bEnableLooping
```

<a id="sym-443668"></a>

## Electra::FPlaybackState::SetLoopStateEnable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 493 · function

```
void Electra::FPlaybackState::SetLoopStateEnable(bool bEnable)
```

AST · строки 493–497

```
495 Объявляет — FScopeLock lock(&Lock);
496 Записывает в LoopState.bIsEnabled значение bEnable
```

<a id="sym-443669"></a>

## Electra::FPlaybackState::SetPlayRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 499 · function

```
void Electra::FPlaybackState::SetPlayRange(const IAdaptiveStreamingPlayer::FPlaybackRange & InNewRange)
```

AST · строки 499–510

```
501 Объявляет — FScopeLock lock(&Lock);
502 Объявляет — FTimeValue NewRangeStart = InNewRange.Start.IsSet() ? InNewRange.Start.GetValue() : FTimeValue();
503 Объявляет — FTimeValue NewRangeEnd = InNewRange.End.IsSet() ? InNewRange.End.GetValue() : FTimeValue();
504 Если (NewRangeStart != NewPlaybackRange.Start || NewRangeEnd != NewPlaybackRange.End)
506   Записывает в NewPlaybackRange.Start значение NewRangeStart
507   Записывает в NewPlaybackRange.End значение NewRangeEnd
508   Записывает в bPlayrangeHasChanged значение true
```

<a id="sym-443670"></a>

## Electra::FPlaybackState::SetPlayRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 511 · function

```
void Electra::FPlaybackState::SetPlayRange(const FTimeRange & InNewRange)
```

AST · строки 511–519

```
513 Объявляет — FScopeLock lock(&Lock);
514 Если (InNewRange.Start != NewPlaybackRange.Start || InNewRange.End != NewPlaybackRange.End)
516   Записывает в NewPlaybackRange значение InNewRange
517   Записывает в bPlayrangeHasChanged значение true
```

<a id="sym-443671"></a>

## Electra::FPlaybackState::GetPlayRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 520 · function

```
FTimeRange Electra::FPlaybackState::GetPlayRange()
```

AST · строки 520–524

```
522 Объявляет — FScopeLock lock(&Lock);
523 Возвращает NewPlaybackRange
```

<a id="sym-443672"></a>

## Electra::FPlaybackState::GetPlayRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 525 · function

```
void Electra::FPlaybackState::GetPlayRange(IAdaptiveStreamingPlayer::FPlaybackRange & OutRange)
```

AST · строки 525–538

```
527 Вызывает OutRange.Start.Reset()
528 Вызывает OutRange.End.Reset()
529 Объявляет — FScopeLock lock(&Lock);
530 Если (NewPlaybackRange.Start.IsValid())
532   Записывает в OutRange.Start значение NewPlaybackRange.Start
534 Если (NewPlaybackRange.End.IsValid())
536   Записывает в OutRange.End значение NewPlaybackRange.End
```

<a id="sym-443673"></a>

## Electra::FPlaybackState::ActivateNewPlayRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 539 · function

```
void Electra::FPlaybackState::ActivateNewPlayRange(const FTimeRange * InTimeRange)
```

AST · строки 539–544

```
541 Объявляет — FScopeLock lock(&Lock);
542 Записывает в ActivePlaybackRange значение InTimeRange ? *InTimeRange : NewPlaybackRange
543 Записывает в bPlayrangeHasChanged значение false
```

<a id="sym-443674"></a>

## Electra::FPlaybackState::GetActivePlayRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 545 · function

```
FTimeRange Electra::FPlaybackState::GetActivePlayRange()
```

AST · строки 545–549

```
547 Объявляет — FScopeLock lock(&Lock);
548 Возвращает ActivePlaybackRange
```

<a id="sym-443675"></a>

## Electra::FPlaybackState::GetPlayRangeHasChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 550 · function

```
bool Electra::FPlaybackState::GetPlayRangeHasChanged()
```

AST · строки 550–554

```
552 Объявляет — FScopeLock lock(&Lock);
553 Возвращает bPlayrangeHasChanged
```

<a id="sym-443676"></a>

## Electra::FPlaybackState::SetPlaybackRates

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 556 · function

```
void Electra::FPlaybackState::SetPlaybackRates(IAdaptiveStreamingPlayer::EPlaybackRateType InForType,const TRangeSet<double> & InRates)
```

AST · строки 556–567

```
558 Объявляет — FScopeLock lock(&Lock);
559 Если (InForType == IAdaptiveStreamingPlayer::EPlaybackRateType::Unthinned)
561   Записывает в UnthinnedPlaybackRates значение InRates
563 Иначе
565   Записывает в ThinnedPlaybackRates значение InRates
```

<a id="sym-443677"></a>

## Electra::FPlaybackState::GetPlaybackRates

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 568 · function

```
TRangeSet<double> Electra::FPlaybackState::GetPlaybackRates(IAdaptiveStreamingPlayer::EPlaybackRateType InForType)
```

AST · строки 568–572

```
570 Объявляет — FScopeLock lock(&Lock);
571 Возвращает InForType == IAdaptiveStreamingPlayer::EPlaybackRateType::Unthinned ? UnthinnedPlaybackRates : ThinnedPlaybackRates
```

<a id="sym-443678"></a>

## Electra::FPlaybackState::SetDesiredPlayRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 574 · function

```
void Electra::FPlaybackState::SetDesiredPlayRate(double InDesiredPlayRate,const IAdaptiveStreamingPlayer::FTrickplayParams &)
```

AST · строки 574–578

```
576 Объявляет — FScopeLock lock(&Lock);
577 Записывает в DesiredPlaybackRate значение InDesiredPlayRate
```

<a id="sym-443679"></a>

## Electra::FPlaybackState::GetDesiredPlayRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 579 · function

```
double Electra::FPlaybackState::GetDesiredPlayRate() const
```

AST · строки 579–583

```
581 Объявляет — FScopeLock lock(&Lock);
582 Возвращает DesiredPlaybackRate
```

<a id="sym-443680"></a>

## Electra::FPlaybackState::SetCurrentPlayRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 584 · function

```
void Electra::FPlaybackState::SetCurrentPlayRate(double InRate)
```

AST · строки 584–588

```
586 Объявляет — FScopeLock lock(&Lock);
587 Записывает в CurrentPlaybackRate значение InRate
```

<a id="sym-443681"></a>

## Electra::FPlaybackState::GetCurrentPlayRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 589 · function

```
double Electra::FPlaybackState::GetCurrentPlayRate() const
```

AST · строки 589–593

```
591 Объявляет — FScopeLock lock(&Lock);
592 Возвращает CurrentPlaybackRate
```

<a id="sym-443682"></a>

## Electra::FPlaybackState::RequestLooping

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 596 · function

```
void Electra::FPlaybackState::RequestLooping(const IAdaptiveStreamingPlayer::FLoopParam & InLoopParams)
```

AST · строки 596–600

```
598 Объявляет — FScopeLock lock(&Lock);
599 Вызывает PendingLoopParams.Reset(new IAdaptiveStreamingPlayer::FLoopParam(InLoopParams))
```

<a id="sym-443683"></a>

## Electra::FPlaybackState::GetPendingLoopRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 601 · function

```
TUniquePtr<IAdaptiveStreamingPlayer::FLoopParam> Electra::FPlaybackState::GetPendingLoopRequest()
```

AST · строки 601–605

```
603 Объявляет — FScopeLock lock(&Lock);
604 Возвращает MoveTemp(PendingLoopParams)
```

<a id="sym-443684"></a>

## Electra::FPlaybackState::SetLoopStateHasChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 606 · function

```
void Electra::FPlaybackState::SetLoopStateHasChanged(bool bWasChanged)
```

AST · строки 606–610

```
608 Объявляет — FScopeLock lock(&Lock);
609 Записывает в bLoopStateHasChanged значение bWasChanged
```

<a id="sym-443685"></a>

## Electra::FPlaybackState::GetLoopStateHasChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 611 · function

```
bool Electra::FPlaybackState::GetLoopStateHasChanged()
```

AST · строки 611–615

```
613 Объявляет — FScopeLock lock(&Lock);
614 Возвращает bLoopStateHasChanged
```

<a id="sym-443686"></a>

## Electra::FPlaybackState::SetPlaybackEndAtTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 617 · function

```
void Electra::FPlaybackState::SetPlaybackEndAtTime(const FTimeValue & InAtTime)
```

AST · строки 617–621

```
619 Объявляет — FScopeLock lock(&Lock);
620 Записывает в EndPlaybackAtTime значение InAtTime
```

<a id="sym-443687"></a>

## Electra::FPlaybackState::GetPlaybackEndAtTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 622 · function

```
FTimeValue Electra::FPlaybackState::GetPlaybackEndAtTime() const
```

AST · строки 622–626

```
624 Объявляет — FScopeLock lock(&Lock);
625 Возвращает EndPlaybackAtTime
```

<a id="sym-443688"></a>

## Electra::FPlaybackState::GetCurrentDownloadRequestTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 628 · function

```
FTimeRange Electra::FPlaybackState::GetCurrentDownloadRequestTimeRange(EStreamType InStreamType)
```

AST · строки 628–632

```
630 Объявляет — FScopeLock lock(&Lock);
631 Возвращает CurrentSegmentDownloadTimeRange[StreamTypeToArrayIndex(InStreamType)]
```

<a id="sym-443689"></a>

## Electra::FPlaybackState::SetCurrentDownloadRequestTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 633 · function

```
void Electra::FPlaybackState::SetCurrentDownloadRequestTimeRange(EStreamType InStreamType,const FTimeRange & InRange)
```

AST · строки 633–637

```
635 Объявляет — FScopeLock lock(&Lock);
636 Записывает в CurrentSegmentDownloadTimeRange[StreamTypeToArrayIndex(InStreamType)] значение InRange
```

<a id="sym-443690"></a>

## Electra::FPlaybackState::ClearCurrentDownloadRequestTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 638 · function

```
void Electra::FPlaybackState::ClearCurrentDownloadRequestTimeRange(EStreamType InStreamType)
```

AST · строки 638–642

```
640 Объявляет — FScopeLock lock(&Lock);
641 Вызывает CurrentSegmentDownloadTimeRange[StreamTypeToArrayIndex(InStreamType)].Reset()
```

<a id="sym-443691"></a>

## Electra::FMetricEvent::ReportOpenSource

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 743 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportOpenSource(const FString & URL)
```

AST · строки 743–749

```
745 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
746 Записывает в Evt->Type значение EType::OpenSource
747 Записывает в Evt->Param.URL значение URL
748 Возвращает Evt
```

<a id="sym-443692"></a>

## Electra::FMetricEvent::ReportReceivedMainPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 750 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportReceivedMainPlaylist(const FString & EffectiveURL)
```

AST · строки 750–756

```
752 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
753 Записывает в Evt->Type значение EType::ReceivedMainPlaylist
754 Записывает в Evt->Param.URL значение EffectiveURL
755 Возвращает Evt
```

<a id="sym-443693"></a>

## Electra::FMetricEvent::ReportReceivedPlaylists

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 757 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportReceivedPlaylists()
```

AST · строки 757–762

```
759 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
760 Записывает в Evt->Type значение EType::ReceivedPlaylists
761 Возвращает Evt
```

<a id="sym-443694"></a>

## Electra::FMetricEvent::ReportTracksChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 763 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportTracksChanged()
```

AST · строки 763–768

```
765 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
766 Записывает в Evt->Type значение EType::TracksChanged
767 Возвращает Evt
```

<a id="sym-443695"></a>

## Electra::FMetricEvent::ReportBufferingStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 769 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportBufferingStart(Metrics::EBufferingReason BufferingReason)
```

AST · строки 769–775

```
771 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
772 Записывает в Evt->Type значение EType::BufferingStart
773 Записывает в Evt->Param.BufferingReason значение BufferingReason
774 Возвращает Evt
```

<a id="sym-443696"></a>

## Electra::FMetricEvent::ReportBufferingEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 776 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportBufferingEnd(Metrics::EBufferingReason BufferingReason)
```

AST · строки 776–782

```
778 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
779 Записывает в Evt->Type значение EType::BufferingEnd
780 Записывает в Evt->Param.BufferingReason значение BufferingReason
781 Возвращает Evt
```

<a id="sym-443697"></a>

## Electra::FMetricEvent::ReportBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 783 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportBandwidth(int64 EffectiveBps,int64 ThroughputBps,double LatencyInSeconds)
```

AST · строки 783–791

```
785 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
786 Записывает в Evt->Type значение EType::Bandwidth
787 Записывает в Evt->Param.Bandwidth.EffectiveBps значение EffectiveBps
788 Записывает в Evt->Param.Bandwidth.ThroughputBps значение ThroughputBps
789 Записывает в Evt->Param.Bandwidth.Latency значение LatencyInSeconds
790 Возвращает Evt
```

<a id="sym-443698"></a>

## Electra::FMetricEvent::ReportBufferUtilization

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 792 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportBufferUtilization(const Metrics::FBufferStats & BufferStats)
```

AST · строки 792–798

```
794 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
795 Записывает в Evt->Type значение EType::BufferUtilization
796 Записывает в Evt->Param.BufferStats значение BufferStats
797 Возвращает Evt
```

<a id="sym-443699"></a>

## Electra::FMetricEvent::ReportPlaylistDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 799 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportPlaylistDownload(const Metrics::FPlaylistDownloadStats & PlaylistDownloadStats)
```

AST · строки 799–805

```
801 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
802 Записывает в Evt->Type значение EType::PlaylistDownload
803 Записывает в Evt->Param.PlaylistStats значение PlaylistDownloadStats
804 Возвращает Evt
```

<a id="sym-443700"></a>

## Electra::FMetricEvent::ReportSegmentDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 806 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportSegmentDownload(const Metrics::FSegmentDownloadStats & SegmentDownloadStats)
```

AST · строки 806–812

```
808 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
809 Записывает в Evt->Type значение EType::SegmentDownload
810 Записывает в Evt->Param.SegmentStats значение SegmentDownloadStats
811 Возвращает Evt
```

<a id="sym-443701"></a>

## Electra::FMetricEvent::ReportLicenseKey

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 813 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportLicenseKey(const Metrics::FLicenseKeyStats & LicenseKeyStats)
```

AST · строки 813–819

```
815 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
816 Записывает в Evt->Type значение EType::LicenseKey
817 Записывает в Evt->Param.LicenseKeyStats значение LicenseKeyStats
818 Возвращает Evt
```

<a id="sym-443702"></a>

## Electra::FMetricEvent::ReportDataAvailabilityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 820 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportDataAvailabilityChange(const Metrics::FDataAvailabilityChange & DataAvailability)
```

AST · строки 820–826

```
822 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
823 Записывает в Evt->Type значение EType::DataAvailabilityChange
824 Записывает в Evt->Param.DataAvailability значение DataAvailability
825 Возвращает Evt
```

<a id="sym-443703"></a>

## Electra::FMetricEvent::ReportVideoQualityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 827 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportVideoQualityChange(int32 NewBitrate,int32 PreviousBitrate,bool bIsDrasticDownswitch)
```

AST · строки 827–835

```
829 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
830 Записывает в Evt->Type значение EType::VideoQualityChange
831 Записывает в Evt->Param.QualityChange.NewBitrate значение NewBitrate
832 Записывает в Evt->Param.QualityChange.PrevBitrate значение PreviousBitrate
833 Записывает в Evt->Param.QualityChange.bIsDrastic значение bIsDrasticDownswitch
834 Возвращает Evt
```

<a id="sym-443704"></a>

## Electra::FMetricEvent::ReportAudioQualityChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 836 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportAudioQualityChange(int32 NewBitrate,int32 PreviousBitrate,bool bIsDrasticDownswitch)
```

AST · строки 836–844

```
838 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
839 Записывает в Evt->Type значение EType::AudioQualityChange
840 Записывает в Evt->Param.QualityChange.NewBitrate значение NewBitrate
841 Записывает в Evt->Param.QualityChange.PrevBitrate значение PreviousBitrate
842 Записывает в Evt->Param.QualityChange.bIsDrastic значение bIsDrasticDownswitch
843 Возвращает Evt
```

<a id="sym-443705"></a>

## Electra::FMetricEvent::ReportCodecFormatChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 845 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportCodecFormatChange(const FStreamCodecInformation & NewDecodingFormat)
```

AST · строки 845–851

```
847 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
848 Записывает в Evt->Type значение EType::CodecFormatChange
849 Записывает в Evt->Param.CodecFormatChange значение NewDecodingFormat
850 Возвращает Evt
```

<a id="sym-443706"></a>

## Electra::FMetricEvent::ReportPrerollStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 852 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportPrerollStart()
```

AST · строки 852–857

```
854 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
855 Записывает в Evt->Type значение EType::PrerollStart
856 Возвращает Evt
```

<a id="sym-443707"></a>

## Electra::FMetricEvent::ReportPrerollEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 858 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportPrerollEnd()
```

AST · строки 858–863

```
860 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
861 Записывает в Evt->Type значение EType::PrerollEnd
862 Возвращает Evt
```

<a id="sym-443708"></a>

## Electra::FMetricEvent::ReportPlaybackStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 864 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportPlaybackStart()
```

AST · строки 864–869

```
866 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
867 Записывает в Evt->Type значение EType::PlaybackStart
868 Возвращает Evt
```

<a id="sym-443709"></a>

## Electra::FMetricEvent::ReportPlaybackPaused

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 870 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportPlaybackPaused()
```

AST · строки 870–875

```
872 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
873 Записывает в Evt->Type значение EType::PlaybackPaused
874 Возвращает Evt
```

<a id="sym-443710"></a>

## Electra::FMetricEvent::ReportPlaybackResumed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 876 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportPlaybackResumed()
```

AST · строки 876–881

```
878 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
879 Записывает в Evt->Type значение EType::PlaybackResumed
880 Возвращает Evt
```

<a id="sym-443711"></a>

## Electra::FMetricEvent::ReportPlaybackEnded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 882 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportPlaybackEnded()
```

AST · строки 882–887

```
884 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
885 Записывает в Evt->Type значение EType::PlaybackEnded
886 Возвращает Evt
```

<a id="sym-443712"></a>

## Electra::FMetricEvent::ReportJumpInPlayPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 888 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportJumpInPlayPosition(const FTimeValue & ToNewTime,const FTimeValue & FromTime,Metrics::ETimeJumpReason TimejumpReason)
```

AST · строки 888–896

```
890 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
891 Записывает в Evt->Type значение EType::PlaybackJumped
892 Записывает в Evt->Param.TimeJump.ToNewTime значение ToNewTime
893 Записывает в Evt->Param.TimeJump.FromTime значение FromTime
894 Записывает в Evt->Param.TimeJump.Reason значение TimejumpReason
895 Возвращает Evt
```

<a id="sym-443713"></a>

## Electra::FMetricEvent::ReportPlaybackStopped

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 897 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportPlaybackStopped()
```

AST · строки 897–902

```
899 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
900 Записывает в Evt->Type значение EType::PlaybackStopped
901 Возвращает Evt
```

<a id="sym-443714"></a>

## Electra::FMetricEvent::ReportSeekCompleted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 903 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportSeekCompleted(bool bWasAlreadyThere=false)
```

AST · строки 903–909

```
905 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
906 Записывает в Evt->Type значение EType::SeekCompleted
907 Записывает в Evt->Param.SeekComplete.bWasAlreadyThere значение bWasAlreadyThere
908 Возвращает Evt
```

<a id="sym-443715"></a>

## Electra::FMetricEvent::ReportMediaMetadataChanged

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 910 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportMediaMetadataChanged(const TSharedPtrTS<FMetadataParser> & InNextMetadata)
```

AST · строки 910–916

```
912 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
913 Записывает в Evt->Type значение EType::MediaMetadataChanged
914 Записывает в Evt->Param.MediaMetadataChange.NewMetadata значение InNextMetadata
915 Возвращает Evt
```

<a id="sym-443716"></a>

## Electra::FMetricEvent::ReportError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 917 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportError(const FErrorDetail & ErrorDetail)
```

AST · строки 917–923

```
919 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
920 Записывает в Evt->Type значение EType::Errored
921 Записывает в Evt->Param.ErrorDetail значение ErrorDetail
922 Возвращает Evt
```

<a id="sym-443717"></a>

## Electra::FMetricEvent::ReportLogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 924 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportLogMessage(IInfoLog::ELevel inLogLevel,const FString & LogMessage,int64 PlayerWallclockMilliseconds)
```

AST · строки 924–932

```
926 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
927 Записывает в Evt->Type значение EType::LogMessage
928 Записывает в Evt->Param.LogMessage.Level значение inLogLevel
929 Записывает в Evt->Param.LogMessage.Message значение LogMessage
930 Записывает в Evt->Param.LogMessage.AtMillis значение PlayerWallclockMilliseconds
931 Возвращает Evt
```

<a id="sym-443718"></a>

## Electra::FMetricEvent::ReportVideoFrameStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 933 · function

```
TSharedPtrTS<FMetricEvent> Electra::FMetricEvent::ReportVideoFrameStats(uint64 InNumTotalFrames,uint64 InNumTotalDroppedFrames,uint64 InNumNewDroppedFrames,const FDroppedFrameStats & InDropStats)
```

AST · строки 933–947

```
935 Объявляет — TSharedPtrTS<FMetricEvent> Evt = MakeSharedTS<FMetricEvent>();
936 Записывает в Evt->Type значение EType::VideoFrameStats
937 Записывает в Evt->Param.FrameStats.NumTotal значение InNumTotalFrames
938 Записывает в Evt->Param.FrameStats.NumDropped значение InNumTotalDroppedFrames
939 Записывает в Evt->Param.FrameStats.NumNewDrops значение (uint32) InNumNewDroppedFrames
940 Записывает в Evt->Param.FrameStats.AvgDropsPerInterval значение (uint32)InDropStats.AverageDropsPerInterval.GetAverage()
941 Записывает в Evt->Param.FrameStats.MinDropsPerInterval значение (uint32)InDropStats.AverageDropsPerInterval.GetMin()
942 Записывает в Evt->Param.FrameStats.MaxDropsPerInterval значение (uint32)InDropStats.AverageDropsPerInterval.GetMax()
943 Записывает в Evt->Param.FrameStats.DropIntervalMs значение (uint32)(InDropStats.ReportingIntervalMs > 0 ? InDropStats.ReportingIntervalMs : 0)
944 Записывает в Evt->Param.FrameStats.NumIntervals значение InDropStats.NumIntervals
945 Записывает в Evt->Param.FrameStats.NumIntervalsWithDrops значение InDropStats.NumIntervalsWithDrops
946 Возвращает Evt
```

<a id="sym-443719"></a>

## Electra::FAdaptiveStreamingPlayerWorkerThread::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 956 · prototype

```
TSharedPtrTS<FAdaptiveStreamingPlayerWorkerThread> Electra::FAdaptiveStreamingPlayerWorkerThread::Create(bool bUseSharedWorkerThread)
```

[Разбор связанной реализации](symbols-0444.md#sym-443333)

<a id="sym-443720"></a>

## Electra::FAdaptiveStreamingPlayerWorkerThread::AddPlayerInstance

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 958 · function

```
void Electra::FAdaptiveStreamingPlayerWorkerThread::AddPlayerInstance(FAdaptiveStreamingPlayer * Instance)
```

AST · строки 958–962

```
960 Вызывает InstancesToAdd.Enqueue(Instance)
961 Вызывает TriggerWork()
```

<a id="sym-443721"></a>

## Electra::FAdaptiveStreamingPlayerWorkerThread::RemovePlayerInstance

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 963 · function

```
void Electra::FAdaptiveStreamingPlayerWorkerThread::RemovePlayerInstance(FAdaptiveStreamingPlayer * Instance)
```

AST · строки 963–972

```
965 Объявляет — FInstanceToRemove That;
966 Объявляет — FMediaEvent Done;
967 Записывает в That.Player значение Instance
968 Записывает в That.DoneSignal значение &Done
969 Вызывает InstancesToRemove.Enqueue(MoveTemp(That))
970 Вызывает TriggerWork()
971 Вызывает Done.Wait()
```

<a id="sym-443722"></a>

## Electra::FAdaptiveStreamingPlayerWorkerThread::TriggerWork

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 974 · function

```
void Electra::FAdaptiveStreamingPlayerWorkerThread::TriggerWork()
```

Передаёт управление HaveWorkSignal.Signal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 974–977

```
976 Вызывает HaveWorkSignal.Signal()
```

<a id="sym-443723"></a>

## Electra::FAdaptiveStreamingPlayerWorkerThread::~FAdaptiveStreamingPlayerWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 979 · prototype

```
Electra::FAdaptiveStreamingPlayerWorkerThread::~FAdaptiveStreamingPlayerWorkerThread()
```

[Разбор связанной реализации](symbols-0444.md#sym-443334)

<a id="sym-443724"></a>

## Electra::FAdaptiveStreamingPlayerWorkerThread::StartWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 981 · prototype

```
void Electra::FAdaptiveStreamingPlayerWorkerThread::StartWorkerThread()
```

[Разбор связанной реализации](symbols-0444.md#sym-443335)

<a id="sym-443725"></a>

## Electra::FAdaptiveStreamingPlayerWorkerThread::StopWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 982 · prototype

```
void Electra::FAdaptiveStreamingPlayerWorkerThread::StopWorkerThread()
```

[Разбор связанной реализации](symbols-0444.md#sym-443336)

<a id="sym-443726"></a>

## Electra::FAdaptiveStreamingPlayerWorkerThread::WorkerThreadFN

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 983 · prototype

```
void Electra::FAdaptiveStreamingPlayerWorkerThread::WorkerThreadFN()
```

[Разбор связанной реализации](symbols-0444.md#sym-443337)

<a id="sym-443727"></a>

## Electra::FAdaptiveStreamingPlayerEventHandler::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1007 · prototype

```
TSharedPtrTS<FAdaptiveStreamingPlayerEventHandler> Electra::FAdaptiveStreamingPlayerEventHandler::Create(bool bUseSharedWorkerThread)
```

[Разбор связанной реализации](symbols-0444.md#sym-443339)

<a id="sym-443728"></a>

## Electra::FAdaptiveStreamingPlayerEventHandler::DispatchEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1009 · prototype

```
void Electra::FAdaptiveStreamingPlayerEventHandler::DispatchEvent(TSharedPtrTS<FMetricEvent> InEvent)
```

[Разбор связанной реализации](symbols-0444.md#sym-443340)

<a id="sym-443729"></a>

## Electra::FAdaptiveStreamingPlayerEventHandler::~FAdaptiveStreamingPlayerEventHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1011 · prototype

```
Electra::FAdaptiveStreamingPlayerEventHandler::~FAdaptiveStreamingPlayerEventHandler()
```

[Разбор связанной реализации](symbols-0444.md#sym-443341)

<a id="sym-443730"></a>

## Electra::FAdaptiveStreamingPlayerEventHandler::StartWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1013 · prototype

```
void Electra::FAdaptiveStreamingPlayerEventHandler::StartWorkerThread()
```

[Разбор связанной реализации](symbols-0444.md#sym-443342)

<a id="sym-443731"></a>

## Electra::FAdaptiveStreamingPlayerEventHandler::StopWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1014 · prototype

```
void Electra::FAdaptiveStreamingPlayerEventHandler::StopWorkerThread()
```

[Разбор связанной реализации](symbols-0444.md#sym-443343)

<a id="sym-443732"></a>

## Electra::FAdaptiveStreamingPlayerEventHandler::WorkerThreadFN

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1015 · prototype

```
void Electra::FAdaptiveStreamingPlayerEventHandler::WorkerThreadFN()
```

[Разбор связанной реализации](symbols-0444.md#sym-443344)

<a id="sym-443733"></a>

## Electra::FAdaptiveStreamingPlayerPlaylistPropertyHandler::FAdaptiveStreamingPlayerPlaylistPropertyHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1028 · prototype

```
Electra::FAdaptiveStreamingPlayerPlaylistPropertyHandler::FAdaptiveStreamingPlayerPlaylistPropertyHandler()
```

Явное объявление · строки 1028–1028

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-443734"></a>

## Electra::FAdaptiveStreamingPlayerPlaylistPropertyHandler::~FAdaptiveStreamingPlayerPlaylistPropertyHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1029 · prototype

```
Electra::FAdaptiveStreamingPlayerPlaylistPropertyHandler::~FAdaptiveStreamingPlayerPlaylistPropertyHandler()
```

Явное объявление · строки 1029–1029

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-443735"></a>

## Electra::FAdaptiveStreamingPlayerPlaylistPropertyHandler::ConfigureFromJSON

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1030 · function

```
bool Electra::FAdaptiveStreamingPlayerPlaylistPropertyHandler::ConfigureFromJSON(const FString & InJSONConfig)
```

AST · строки 1030–1038

```
1032 Если (InJSONConfig.Len())
1034   Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(InJSONConfig);
1035   Возвращает FJsonSerializer::Deserialize(Reader, Config)
1037 Возвращает true
```

<a id="sym-443736"></a>

## Electra::FAdaptiveStreamingPlayerPlaylistPropertyHandler::WantProperty

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1039 · function

```
bool Electra::FAdaptiveStreamingPlayerPlaylistPropertyHandler::WantProperty(FName & OutAsName,const FString & InProtocol,const FString & InProperty)
```

AST · строки 1039–1090

```
1041 Объявляет — static const FString AnyProtocol(TEXT("*"));
1042 Если (!Config.IsValid())
1044   Возвращает false
1047 Объявляет — TArray<TArray<TSharedPtr<FJsonValue>>> Protocols;
1048 Объявляет — const TArray<TSharedPtr<FJsonValue>>* ProtocolObj = nullptr;
1049 Если (Config->TryGetArrayField(InProtocol, ProtocolObj) && ProtocolObj)
1051   Вызывает Protocols.Emplace(*ProtocolObj)
1053 Записывает в ProtocolObj значение nullptr
1054 Если (Config->TryGetArrayField(AnyProtocol, ProtocolObj) && ProtocolObj)
1056   Вызывает Protocols.Emplace(*ProtocolObj)
1058 Если (Protocols.IsEmpty())
1060   Возвращает false
1062 Перебор — for(auto& Protocol : Protocols)
1064   Перебор — for(auto& It : Protocol)
1066     Объявляет — const TSharedPtr<FJsonObject>* Obj = nullptr;
1067     Если (!It.IsValid() || !It->TryGetObject(Obj))
1069       Переходит к следующей итерации — continue;
1071     Вызывает check(Obj)
1072     Объявляет — FString Key;
1073     Если (!(*Obj)->TryGetStringField(TEXT("k"), Key))
1075       Переходит к следующей итерации — continue;
1077     Если (Key.Equals(InProperty, ESearchCase::IgnoreCase))
1079       Объявляет — FString As;
1080       Если (!(*Obj)->TryGetStringField(TEXT("as"), As))
1082         Записывает в As значение Key
1084       Записывает в OutAsName значение FName(*As)
1085       Возвращает true
1089 Возвращает false
```

<a id="sym-443737"></a>

## Electra::FAdaptiveStreamingPlayer::TDeleter::operator ()

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1108 · function

```
void Electra::FAdaptiveStreamingPlayer::TDeleter::operator ()(FAdaptiveStreamingPlayer * InInstanceToDelete)
```

AST · строки 1108–1115

```
1110 Объявляет — TFunction<void()> DeleteTask = [InInstanceToDelete]() { delete InInstanceToDelete; };
1114 Вызывает FMediaRunnable::EnqueueAsyncTask(MoveTemp(DeleteTask))
```

<a id="sym-443738"></a>

## Electra::FAdaptiveStreamingPlayer::TDeleter::operator ()::__anon6c655ff20202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1111 · function

```
Electra::FAdaptiveStreamingPlayer::TDeleter::operator ()::__anon6c655ff20202()
```

Лямбда AST · строки 1111–1113

```
1110 Захват лямбды — [InInstanceToDelete]
1112 Операция — delete InInstanceToDelete
```

<a id="sym-443739"></a>

## Electra::FAdaptiveStreamingPlayer::FAdaptiveStreamingPlayer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1118 · prototype

```
Electra::FAdaptiveStreamingPlayer::FAdaptiveStreamingPlayer(const IAdaptiveStreamingPlayer::FCreateParam & InCreateParameters)
```

[Разбор связанной реализации](symbols-0444.md#sym-443177)

<a id="sym-443740"></a>

## Electra::FAdaptiveStreamingPlayer::~FAdaptiveStreamingPlayer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1119 · prototype

```
Electra::FAdaptiveStreamingPlayer::~FAdaptiveStreamingPlayer()
```

[Разбор связанной реализации](symbols-0444.md#sym-443178)

<a id="sym-443741"></a>

## Electra::FAdaptiveStreamingPlayer::SetStaticResourceProviderCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1121 · prototype

```
void Electra::FAdaptiveStreamingPlayer::SetStaticResourceProviderCallback(const TSharedPtr<IAdaptiveStreamingPlayerResourceProvider,ESPMode::ThreadSafe> & InStaticResourceProvider)
```

[Разбор связанной реализации](symbols-0444.md#sym-443187)

<a id="sym-443742"></a>

## Electra::FAdaptiveStreamingPlayer::AddMetricsReceiver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1123 · prototype

```
void Electra::FAdaptiveStreamingPlayer::AddMetricsReceiver(IAdaptiveStreamingPlayerMetrics * InMetricsReceiver)
```

[Разбор связанной реализации](symbols-0444.md#sym-443188)

<a id="sym-443743"></a>

## Electra::FAdaptiveStreamingPlayer::RemoveMetricsReceiver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1124 · prototype

```
void Electra::FAdaptiveStreamingPlayer::RemoveMetricsReceiver(IAdaptiveStreamingPlayerMetrics * InMetricsReceiver)
```

[Разбор связанной реализации](symbols-0444.md#sym-443189)

<a id="sym-443744"></a>

## Electra::FAdaptiveStreamingPlayer::HandleOnce

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1126 · prototype

```
void Electra::FAdaptiveStreamingPlayer::HandleOnce()
```

[Разбор связанной реализации](symbols-0444.md#sym-443264)

<a id="sym-443745"></a>

## Electra::FAdaptiveStreamingPlayer::LockMetricsReceivers

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1129 · function

```
void Electra::FAdaptiveStreamingPlayer::LockMetricsReceivers()
```

Передаёт управление MetricListenerCriticalSection.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1129–1132

```
1131 Вызывает MetricListenerCriticalSection.Lock()
```

<a id="sym-443746"></a>

## Electra::FAdaptiveStreamingPlayer::UnlockMetricsReceivers

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1133 · function

```
void Electra::FAdaptiveStreamingPlayer::UnlockMetricsReceivers()
```

Передаёт управление MetricListenerCriticalSection.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1133–1136

```
1135 Вызывает MetricListenerCriticalSection.Unlock()
```

<a id="sym-443747"></a>

## Electra::FAdaptiveStreamingPlayer::GetMetricsReceivers

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1137 · function

```
const TArray<IAdaptiveStreamingPlayerMetrics *,TInlineAllocator<4>> & Electra::FAdaptiveStreamingPlayer::GetMetricsReceivers()
```

Границы Ctags · строки 1137–1140

```
1139 Возвращает MetricListeners
```

<a id="sym-443748"></a>

## Electra::FAdaptiveStreamingPlayer::FireSyncEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1141 · prototype

```
void Electra::FAdaptiveStreamingPlayer::FireSyncEvent(TSharedPtrTS<FMetricEvent> Event)
```

[Разбор связанной реализации](symbols-0444.md#sym-443193)

<a id="sym-443749"></a>

## Electra::FAdaptiveStreamingPlayer::AddAEMSReceiver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1144 · prototype

```
void Electra::FAdaptiveStreamingPlayer::AddAEMSReceiver(TWeakPtrTS<IAdaptiveStreamingPlayerAEMSReceiver> InReceiver,FString InForSchemeIdUri,FString InForValue,IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode InDispatchMode)
```

[Разбор связанной реализации](symbols-0444.md#sym-443190)

<a id="sym-443750"></a>

## Electra::FAdaptiveStreamingPlayer::RemoveAEMSReceiver

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1145 · prototype

```
void Electra::FAdaptiveStreamingPlayer::RemoveAEMSReceiver(TWeakPtrTS<IAdaptiveStreamingPlayerAEMSReceiver> InReceiver,FString InForSchemeIdUri,FString InForValue,IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode InDispatchMode)
```

[Разбор связанной реализации](symbols-0444.md#sym-443191)

<a id="sym-443751"></a>

## Electra::FAdaptiveStreamingPlayer::Initialize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1147 · prototype

```
void Electra::FAdaptiveStreamingPlayer::Initialize(const FParamDict & Options)
```

[Разбор связанной реализации](symbols-0444.md#sym-443184)

<a id="sym-443752"></a>

## Electra::FAdaptiveStreamingPlayer::ModifyOptions

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1148 · prototype

```
void Electra::FAdaptiveStreamingPlayer::ModifyOptions(const FParamDict & InOptionsToSetOrChange,const FParamDict & InOptionsToClear)
```

[Разбор связанной реализации](symbols-0444.md#sym-443185)

<a id="sym-443753"></a>

## Electra::FAdaptiveStreamingPlayer::GetMediaInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1149 · prototype

```
FVariantValue Electra::FAdaptiveStreamingPlayer::GetMediaInfo(FName InKey) const
```

[Разбор связанной реализации](symbols-0444.md#sym-443186)

<a id="sym-443754"></a>

## Electra::FAdaptiveStreamingPlayer::SetInitialStreamAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1151 · prototype

```
void Electra::FAdaptiveStreamingPlayer::SetInitialStreamAttributes(EStreamType StreamType,FStreamSelectionAttributes InitialSelection)
```

[Разбор связанной реализации](symbols-0444.md#sym-443226)

<a id="sym-443755"></a>

## Electra::FAdaptiveStreamingPlayer::EnableFrameAccurateSeeking

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1152 · prototype

```
void Electra::FAdaptiveStreamingPlayer::EnableFrameAccurateSeeking(bool bEnabled)
```

[Разбор связанной реализации](symbols-0444.md#sym-443196)

<a id="sym-443756"></a>

## Electra::FAdaptiveStreamingPlayer::GetMediaSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1153 · prototype

```
TSharedPtr<FMediaSamples,ESPMode::ThreadSafe> Electra::FAdaptiveStreamingPlayer::GetMediaSamples()
```

[Разбор связанной реализации](symbols-0444.md#sym-443203)

<a id="sym-443757"></a>

## Electra::FAdaptiveStreamingPlayer::LoadManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1154 · prototype

```
void Electra::FAdaptiveStreamingPlayer::LoadManifest(const FString & manifestURL)
```

[Разбор связанной реализации](symbols-0444.md#sym-443202)

<a id="sym-443758"></a>

## Electra::FAdaptiveStreamingPlayer::SeekTo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1156 · prototype

```
void Electra::FAdaptiveStreamingPlayer::SeekTo(const FSeekParam & NewPosition)
```

[Разбор связанной реализации](symbols-0444.md#sym-443206)

<a id="sym-443759"></a>

## Electra::FAdaptiveStreamingPlayer::Pause

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1157 · prototype

```
void Electra::FAdaptiveStreamingPlayer::Pause()
```

[Разбор связанной реализации](symbols-0444.md#sym-443204)

<a id="sym-443760"></a>

## Electra::FAdaptiveStreamingPlayer::Resume

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1158 · prototype

```
void Electra::FAdaptiveStreamingPlayer::Resume()
```

[Разбор связанной реализации](symbols-0444.md#sym-443205)

<a id="sym-443761"></a>

## Electra::FAdaptiveStreamingPlayer::Stop

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1159 · prototype

```
void Electra::FAdaptiveStreamingPlayer::Stop()
```

[Разбор связанной реализации](symbols-0444.md#sym-443207)

<a id="sym-443762"></a>

## Electra::FAdaptiveStreamingPlayer::SetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1160 · prototype

```
void Electra::FAdaptiveStreamingPlayer::SetPlaybackRange(const FPlaybackRange & InPlaybackRange)
```

[Разбор связанной реализации](symbols-0444.md#sym-443197)

<a id="sym-443763"></a>

## Electra::FAdaptiveStreamingPlayer::GetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1161 · prototype

```
void Electra::FAdaptiveStreamingPlayer::GetPlaybackRange(FPlaybackRange & OutPlaybackRange)
```

[Разбор связанной реализации](symbols-0444.md#sym-443198)

<a id="sym-443764"></a>

## Electra::FAdaptiveStreamingPlayer::SetLooping

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1162 · prototype

```
void Electra::FAdaptiveStreamingPlayer::SetLooping(const FLoopParam & InLoopParams)
```

[Разбор связанной реализации](symbols-0444.md#sym-443208)

<a id="sym-443765"></a>

## Electra::FAdaptiveStreamingPlayer::GetSupportedRates

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1163 · prototype

```
TRangeSet<double> Electra::FAdaptiveStreamingPlayer::GetSupportedRates(EPlaybackRateType InForPlayRateType)
```

[Разбор связанной реализации](symbols-0444.md#sym-443199)

<a id="sym-443766"></a>

## Electra::FAdaptiveStreamingPlayer::SetPlayRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1164 · prototype

```
void Electra::FAdaptiveStreamingPlayer::SetPlayRate(double InDesiredPlayRate,const FTrickplayParams & InParameters)
```

[Разбор связанной реализации](symbols-0444.md#sym-443200)

<a id="sym-443767"></a>

## Electra::FAdaptiveStreamingPlayer::GetPlayRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1165 · prototype

```
double Electra::FAdaptiveStreamingPlayer::GetPlayRate() const
```

[Разбор связанной реализации](symbols-0444.md#sym-443201)

<a id="sym-443768"></a>

## Electra::FAdaptiveStreamingPlayer::GetError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1167 · prototype

```
FErrorDetail Electra::FAdaptiveStreamingPlayer::GetError() const
```

[Разбор связанной реализации](symbols-0444.md#sym-443179)

<a id="sym-443769"></a>

## Electra::FAdaptiveStreamingPlayer::HaveMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1169 · prototype

```
bool Electra::FAdaptiveStreamingPlayer::HaveMetadata() const
```

[Разбор связанной реализации](symbols-0444.md#sym-443209)

<a id="sym-443770"></a>

## Electra::FAdaptiveStreamingPlayer::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1170 · prototype

```
FTimeValue Electra::FAdaptiveStreamingPlayer::GetDuration() const
```

[Разбор связанной реализации](symbols-0444.md#sym-443210)

<a id="sym-443771"></a>

## Electra::FAdaptiveStreamingPlayer::GetPlayPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1171 · prototype

```
FTimeValue Electra::FAdaptiveStreamingPlayer::GetPlayPosition() const
```

[Разбор связанной реализации](symbols-0444.md#sym-443211)

<a id="sym-443772"></a>

## Electra::FAdaptiveStreamingPlayer::GetTimelineRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1172 · prototype

```
void Electra::FAdaptiveStreamingPlayer::GetTimelineRange(FTimeRange & OutRange) const
```

[Разбор связанной реализации](symbols-0444.md#sym-443213)

<a id="sym-443773"></a>

## Electra::FAdaptiveStreamingPlayer::GetSeekableRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1173 · prototype

```
void Electra::FAdaptiveStreamingPlayer::GetSeekableRange(FTimeRange & OutRange) const
```

[Разбор связанной реализации](symbols-0444.md#sym-443212)

<a id="sym-443774"></a>

## Electra::FAdaptiveStreamingPlayer::HasEnded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1174 · prototype

```
bool Electra::FAdaptiveStreamingPlayer::HasEnded() const
```

[Разбор связанной реализации](symbols-0444.md#sym-443214)

<a id="sym-443775"></a>

## Electra::FAdaptiveStreamingPlayer::IsSeeking

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1175 · prototype

```
bool Electra::FAdaptiveStreamingPlayer::IsSeeking() const
```

[Разбор связанной реализации](symbols-0444.md#sym-443215)

<a id="sym-443776"></a>

## Electra::FAdaptiveStreamingPlayer::IsBuffering

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1176 · prototype

```
bool Electra::FAdaptiveStreamingPlayer::IsBuffering() const
```

[Разбор связанной реализации](symbols-0444.md#sym-443216)

<a id="sym-443777"></a>

## Electra::FAdaptiveStreamingPlayer::IsPlaying

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1177 · prototype

```
bool Electra::FAdaptiveStreamingPlayer::IsPlaying() const
```

[Разбор связанной реализации](symbols-0444.md#sym-443217)

<a id="sym-443778"></a>

## Electra::FAdaptiveStreamingPlayer::IsPaused

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1178 · prototype

```
bool Electra::FAdaptiveStreamingPlayer::IsPaused() const
```

[Разбор связанной реализации](symbols-0444.md#sym-443218)

<a id="sym-443779"></a>

## Electra::FAdaptiveStreamingPlayer::GetLoopState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1180 · prototype

```
void Electra::FAdaptiveStreamingPlayer::GetLoopState(FLoopState & OutLoopState) const
```

[Разбор связанной реализации](symbols-0444.md#sym-443219)

<a id="sym-443780"></a>

## Electra::FAdaptiveStreamingPlayer::GetTrackMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1181 · prototype

```
void Electra::FAdaptiveStreamingPlayer::GetTrackMetadata(TArray<FTrackMetadata> & OutTrackMetadata,EStreamType StreamType) const
```

[Разбор связанной реализации](symbols-0444.md#sym-443221)

<a id="sym-443781"></a>

## Electra::FAdaptiveStreamingPlayer::GetSelectedTrackAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1183 · prototype

```
void Electra::FAdaptiveStreamingPlayer::GetSelectedTrackAttributes(FStreamSelectionAttributes & OutAttributes,EStreamType StreamType) const
```

[Разбор связанной реализации](symbols-0444.md#sym-443222)

Комментарий исходника

```
void GetSelectedTrackMetadata(TOptional<FTrackMetadata>& OutSelectedTrackMetadata, EStreamType StreamType) const override;
```

<a id="sym-443782"></a>

## Electra::FAdaptiveStreamingPlayer::GetReplayEventState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1184 · prototype

```
void Electra::FAdaptiveStreamingPlayer::GetReplayEventState(FEventReplayState & OutReplayEventState) const
```

[Разбор связанной реализации](symbols-0444.md#sym-443220)

<a id="sym-443783"></a>

## Electra::FAdaptiveStreamingPlayer::SetBitrateCeiling

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1186 · prototype

```
void Electra::FAdaptiveStreamingPlayer::SetBitrateCeiling(int32 highestSelectableBitrate)
```

[Разбор связанной реализации](symbols-0444.md#sym-443224)

<a id="sym-443784"></a>

## Electra::FAdaptiveStreamingPlayer::SetMaxResolution

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1187 · prototype

```
void Electra::FAdaptiveStreamingPlayer::SetMaxResolution(int32 MaxWidth,int32 MaxHeight)
```

[Разбор связанной реализации](symbols-0444.md#sym-443225)

<a id="sym-443785"></a>

## Electra::FAdaptiveStreamingPlayer::SelectTrackByAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1190 · prototype

```
void Electra::FAdaptiveStreamingPlayer::SelectTrackByAttributes(EStreamType StreamType,const FStreamSelectionAttributes & Attributes)
```

[Разбор связанной реализации](symbols-0444.md#sym-443227)

Комментарий исходника

```
void SelectTrackByMetadata(EStreamType StreamType, const FTrackMetadata& StreamMetadata) override;
```

<a id="sym-443786"></a>

## Electra::FAdaptiveStreamingPlayer::DeselectTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1191 · prototype

```
void Electra::FAdaptiveStreamingPlayer::DeselectTrack(EStreamType StreamType)
```

[Разбор связанной реализации](symbols-0444.md#sym-443228)

<a id="sym-443787"></a>

## Electra::FAdaptiveStreamingPlayer::IsTrackDeselected

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1192 · prototype

```
bool Electra::FAdaptiveStreamingPlayer::IsTrackDeselected(EStreamType StreamType)
```

[Разбор связанной реализации](symbols-0444.md#sym-443229)

<a id="sym-443788"></a>

## Electra::FAdaptiveStreamingPlayer::QueryStreamBufferInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1194 · prototype

```
void Electra::FAdaptiveStreamingPlayer::QueryStreamBufferInfo(FStreamBufferInfo & OutStreamBufferInfo,EStreamType InStreamType)
```

[Разбор связанной реализации](symbols-0444.md#sym-443230)

<a id="sym-443789"></a>

## Electra::FAdaptiveStreamingPlayer::SuspendOrResumeDecoders

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1196 · prototype

```
void Electra::FAdaptiveStreamingPlayer::SuspendOrResumeDecoders(bool bSuspend,const FParamDict & InOptions)
```

[Разбор связанной реализации](symbols-0444.md#sym-443232)

<a id="sym-443790"></a>

## Electra::FAdaptiveStreamingPlayer::DebugPrint

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1198 · prototype

```
void Electra::FAdaptiveStreamingPlayer::DebugPrint(void * pPlayer,void (* debugDrawPrintf)(void * pPlayer,const char * pFmt,...))
```

Реализация для этой записи пока не установлена.

<a id="sym-443791"></a>

## Electra::FAdaptiveStreamingPlayer::DebugHandle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1199 · prototype

```
void Electra::FAdaptiveStreamingPlayer::DebugHandle(void * pPlayer,void (* debugDrawPrintf)(void * pPlayer,const char * pFmt,...))
```

[Разбор связанной реализации](symbols-0444.md#sym-443332)

<a id="sym-443792"></a>

## Electra::FAdaptiveStreamingPlayer::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1203 · prototype

```
void Electra::FAdaptiveStreamingPlayer::PostError(const FErrorDetail & Error)
```

[Разбор связанной реализации](symbols-0444.md#sym-443238)

Комментарий исходника

```
Methods from IPlayerSessionServices
```

<a id="sym-443793"></a>

## Electra::FAdaptiveStreamingPlayer::PostLog

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1204 · prototype

```
void Electra::FAdaptiveStreamingPlayer::PostLog(Facility::EFacility FromFacility,IInfoLog::ELevel LogLevel,const FString & Message)
```

[Разбор связанной реализации](symbols-0444.md#sym-443237)

<a id="sym-443794"></a>

## Electra::FAdaptiveStreamingPlayer::SendMessageToPlayer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1205 · prototype

```
void Electra::FAdaptiveStreamingPlayer::SendMessageToPlayer(TSharedPtrTS<IPlayerMessage> PlayerMessage)
```

[Разбор связанной реализации](symbols-0444.md#sym-443239)

<a id="sym-443795"></a>

## Electra::FAdaptiveStreamingPlayer::GetExternalGuid

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1206 · prototype

```
void Electra::FAdaptiveStreamingPlayer::GetExternalGuid(FGuid & OutExternalGuid)
```

[Разбор связанной реализации](symbols-0444.md#sym-443240)

<a id="sym-443796"></a>

## Electra::FAdaptiveStreamingPlayer::GetSynchronizedUTCTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1207 · prototype

```
ISynchronizedUTCTime * Electra::FAdaptiveStreamingPlayer::GetSynchronizedUTCTime()
```

[Разбор связанной реализации](symbols-0444.md#sym-443241)

<a id="sym-443797"></a>

## Electra::FAdaptiveStreamingPlayer::GetStaticResourceProvider

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1208 · prototype

```
TSharedPtr<IAdaptiveStreamingPlayerResourceProvider,ESPMode::ThreadSafe> Electra::FAdaptiveStreamingPlayer::GetStaticResourceProvider()
```

[Разбор связанной реализации](symbols-0444.md#sym-443242)

<a id="sym-443798"></a>

## Electra::FAdaptiveStreamingPlayer::GetHTTPManager

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1209 · prototype

```
TSharedPtrTS<IElectraHttpManager> Electra::FAdaptiveStreamingPlayer::GetHTTPManager()
```

[Разбор связанной реализации](symbols-0444.md#sym-443243)

<a id="sym-443799"></a>

## Electra::FAdaptiveStreamingPlayer::GetStreamSelector

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1210 · prototype

```
TSharedPtrTS<IAdaptiveStreamSelector> Electra::FAdaptiveStreamingPlayer::GetStreamSelector()
```

[Разбор связанной реализации](symbols-0444.md#sym-443244)

<a id="sym-443800"></a>

## Electra::FAdaptiveStreamingPlayer::GetPlayerARBControl

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1211 · prototype

```
IPlayerABRLiveControl * Electra::FAdaptiveStreamingPlayer::GetPlayerARBControl()
```

[Разбор связанной реализации](symbols-0444.md#sym-443245)

<a id="sym-443801"></a>

## Electra::FAdaptiveStreamingPlayer::GetStreamFilter

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1212 · prototype

```
IPlayerStreamFilter * Electra::FAdaptiveStreamingPlayer::GetStreamFilter()
```

[Разбор связанной реализации](symbols-0444.md#sym-443548)

<a id="sym-443802"></a>

## Electra::FAdaptiveStreamingPlayer::GetCodecSelectionPriorities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1213 · prototype

```
const FCodecSelectionPriorities & Electra::FAdaptiveStreamingPlayer::GetCodecSelectionPriorities(EStreamType ForStream)
```

[Разбор связанной реализации](symbols-0444.md#sym-443549)

<a id="sym-443803"></a>

## Electra::FAdaptiveStreamingPlayer::GetManifestReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1214 · prototype

```
TSharedPtrTS<IPlaylistReader> Electra::FAdaptiveStreamingPlayer::GetManifestReader()
```

[Разбор связанной реализации](symbols-0444.md#sym-443246)

<a id="sym-443804"></a>

## Electra::FAdaptiveStreamingPlayer::GetContentSteeringHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1215 · prototype

```
TSharedPtrTS<FContentSteeringHandler> Electra::FAdaptiveStreamingPlayer::GetContentSteeringHandler()
```

[Разбор связанной реализации](symbols-0444.md#sym-443247)

<a id="sym-443805"></a>

## Electra::FAdaptiveStreamingPlayer::GetCMCDHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1216 · prototype

```
TSharedPtrTS<FCMCDHandler> Electra::FAdaptiveStreamingPlayer::GetCMCDHandler()
```

[Разбор связанной реализации](symbols-0444.md#sym-443248)

<a id="sym-443806"></a>

## Electra::FAdaptiveStreamingPlayer::GetEntityCache

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1217 · prototype

```
TSharedPtrTS<IPlayerEntityCache> Electra::FAdaptiveStreamingPlayer::GetEntityCache()
```

[Разбор связанной реализации](symbols-0444.md#sym-443249)

<a id="sym-443807"></a>

## Electra::FAdaptiveStreamingPlayer::GetHTTPResponseCache

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1218 · prototype

```
TSharedPtrTS<IHTTPResponseCache> Electra::FAdaptiveStreamingPlayer::GetHTTPResponseCache()
```

[Разбор связанной реализации](symbols-0444.md#sym-443250)

<a id="sym-443808"></a>

## Electra::FAdaptiveStreamingPlayer::GetAEMSEventHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1219 · prototype

```
IAdaptiveStreamingPlayerAEMSHandler * Electra::FAdaptiveStreamingPlayer::GetAEMSEventHandler()
```

[Разбор связанной реализации](symbols-0444.md#sym-443251)

<a id="sym-443809"></a>

## Electra::FAdaptiveStreamingPlayer::GetMediaInfoDictionary

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1220 · prototype

```
FParamDictTS & Electra::FAdaptiveStreamingPlayer::GetMediaInfoDictionary()
```

[Разбор связанной реализации](symbols-0444.md#sym-443252)

<a id="sym-443810"></a>

## Electra::FAdaptiveStreamingPlayer::GetMutableOptions

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1221 · prototype

```
FParamDictTS & Electra::FAdaptiveStreamingPlayer::GetMutableOptions()
```

[Разбор связанной реализации](symbols-0444.md#sym-443253)

<a id="sym-443811"></a>

## Electra::FAdaptiveStreamingPlayer::HaveOptionValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1222 · prototype

```
bool Electra::FAdaptiveStreamingPlayer::HaveOptionValue(const FName & InOption)
```

[Разбор связанной реализации](symbols-0444.md#sym-443254)

<a id="sym-443812"></a>

## Electra::FAdaptiveStreamingPlayer::GetOptionValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1223 · prototype

```
const FVariantValue Electra::FAdaptiveStreamingPlayer::GetOptionValue(const FName & InOption)
```

[Разбор связанной реализации](symbols-0444.md#sym-443255)

<a id="sym-443813"></a>

## Electra::FAdaptiveStreamingPlayer::GetDRMManager

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1224 · prototype

```
TSharedPtrTS<FDRMManager> Electra::FAdaptiveStreamingPlayer::GetDRMManager()
```

[Разбор связанной реализации](symbols-0444.md#sym-443256)

<a id="sym-443814"></a>

## Electra::FAdaptiveStreamingPlayer::SetPlaybackEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1225 · prototype

```
void Electra::FAdaptiveStreamingPlayer::SetPlaybackEnd(const FTimeValue & InEndAtTime,IPlayerSessionServices::EPlayEndReason InEndingReason,TSharedPtrTS<IPlayerSessionServices::IPlayEndReason> InCustomManifestObject)
```

[Разбор связанной реализации](symbols-0444.md#sym-443257)

<a id="sym-443815"></a>

## Electra::FAdaptiveStreamingPlayer::ValidateMainPlaylistCustomProperty

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1226 · prototype

```
ECustomPropertyResult Electra::FAdaptiveStreamingPlayer::ValidateMainPlaylistCustomProperty(const FString & InProtocol,const FString & InPlaylistURL,const TArray<FElectraHTTPStreamHeader> & InPlaylistFetchResponseHeaders,const FPlaylistProperty & InProperty)
```

[Разбор связанной реализации](symbols-0445.md#sym-444013)

<a id="sym-443816"></a>

## Electra::FAdaptiveStreamingPlayer::CanDecodeStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1229 · prototype

```
bool Electra::FAdaptiveStreamingPlayer::CanDecodeStream(const FStreamCodecInformation & InStreamCodecInfo) const
```

[Разбор связанной реализации](symbols-0444.md#sym-443550)

Комментарий исходника

```
Methods from IPlayerStreamFilter
```

<a id="sym-443817"></a>

## Electra::FAdaptiveStreamingPlayer::CanDecodeSubtitle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1230 · prototype

```
bool Electra::FAdaptiveStreamingPlayer::CanDecodeSubtitle(const FString & MimeType,const FString & Codec) const
```

[Разбор связанной реализации](symbols-0444.md#sym-443552)

<a id="sym-443818"></a>

## Electra::FAdaptiveStreamingPlayer::ABRGetPlayPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1234 · prototype

```
FTimeValue Electra::FAdaptiveStreamingPlayer::ABRGetPlayPosition() const
```

[Разбор связанной реализации](symbols-0444.md#sym-443316)

Комментарий исходника

```
Methods from IPlayerABRLiveControl
```

<a id="sym-443819"></a>

## Electra::FAdaptiveStreamingPlayer::ABRGetTimeline

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1235 · prototype

```
FTimeRange Electra::FAdaptiveStreamingPlayer::ABRGetTimeline() const
```

[Разбор связанной реализации](symbols-0444.md#sym-443317)

<a id="sym-443820"></a>

## Electra::FAdaptiveStreamingPlayer::ABRGetWallclockTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1236 · prototype

```
FTimeValue Electra::FAdaptiveStreamingPlayer::ABRGetWallclockTime() const
```

[Разбор связанной реализации](symbols-0444.md#sym-443318)

<a id="sym-443821"></a>

## Electra::FAdaptiveStreamingPlayer::ABRIsLive

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1237 · prototype

```
bool Electra::FAdaptiveStreamingPlayer::ABRIsLive() const
```

[Разбор связанной реализации](symbols-0444.md#sym-443319)

<a id="sym-443822"></a>

## Electra::FAdaptiveStreamingPlayer::ABRShouldPlayOnLiveEdge

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1238 · prototype

```
bool Electra::FAdaptiveStreamingPlayer::ABRShouldPlayOnLiveEdge() const
```

[Разбор связанной реализации](symbols-0444.md#sym-443320)

<a id="sym-443823"></a>

## Electra::FAdaptiveStreamingPlayer::ABRGetLowLatencyDescriptor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1239 · prototype

```
TSharedPtrTS<const FLowLatencyDescriptor> Electra::FAdaptiveStreamingPlayer::ABRGetLowLatencyDescriptor() const
```

[Разбор связанной реализации](symbols-0444.md#sym-443321)

<a id="sym-443824"></a>

## Electra::FAdaptiveStreamingPlayer::ABRGetDesiredLiveEdgeLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1240 · prototype

```
FTimeValue Electra::FAdaptiveStreamingPlayer::ABRGetDesiredLiveEdgeLatency() const
```

[Разбор связанной реализации](symbols-0444.md#sym-443322)

<a id="sym-443825"></a>

## Electra::FAdaptiveStreamingPlayer::ABRGetLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1241 · prototype

```
FTimeValue Electra::FAdaptiveStreamingPlayer::ABRGetLatency() const
```

[Разбор связанной реализации](symbols-0444.md#sym-443323)

<a id="sym-443826"></a>

## Electra::FAdaptiveStreamingPlayer::ABRGetPlaySpeed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1242 · prototype

```
FTimeValue Electra::FAdaptiveStreamingPlayer::ABRGetPlaySpeed() const
```

[Разбор связанной реализации](symbols-0444.md#sym-443324)

<a id="sym-443827"></a>

## Electra::FAdaptiveStreamingPlayer::ABRGetStreamBufferStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1243 · prototype

```
void Electra::FAdaptiveStreamingPlayer::ABRGetStreamBufferStats(IPlayerABRLiveControl::FABRBufferStats & OutBufferStats,EStreamType ForStream)
```

[Разбор связанной реализации](symbols-0444.md#sym-443325)

<a id="sym-443828"></a>

## Electra::FAdaptiveStreamingPlayer::ABRGetSupportedRenderRateScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1244 · prototype

```
FTimeRange Electra::FAdaptiveStreamingPlayer::ABRGetSupportedRenderRateScale()
```

[Разбор связанной реализации](symbols-0444.md#sym-443327)

<a id="sym-443829"></a>

## Electra::FAdaptiveStreamingPlayer::ABRSetRenderRateScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1245 · prototype

```
void Electra::FAdaptiveStreamingPlayer::ABRSetRenderRateScale(double InRenderRateScale)
```

[Разбор связанной реализации](symbols-0444.md#sym-443326)

<a id="sym-443830"></a>

## Electra::FAdaptiveStreamingPlayer::ABRGetRenderRateScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1246 · prototype

```
double Electra::FAdaptiveStreamingPlayer::ABRGetRenderRateScale() const
```

[Разбор связанной реализации](symbols-0444.md#sym-443328)

<a id="sym-443831"></a>

## Electra::FAdaptiveStreamingPlayer::ABRTriggerClockSync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1247 · prototype

```
void Electra::FAdaptiveStreamingPlayer::ABRTriggerClockSync(IPlayerABRLiveControl::EClockSyncType InClockSyncType)
```

[Разбор связанной реализации](symbols-0444.md#sym-443329)

<a id="sym-443832"></a>

## Electra::FAdaptiveStreamingPlayer::ABRTriggerPlaylistRefresh

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1248 · prototype

```
void Electra::FAdaptiveStreamingPlayer::ABRTriggerPlaylistRefresh()
```

[Разбор связанной реализации](symbols-0444.md#sym-443330)

<a id="sym-443833"></a>

## Electra::FAdaptiveStreamingPlayer::GetPlayerStateName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1264 · function

```
const char * Electra::FAdaptiveStreamingPlayer::GetPlayerStateName(EPlayerState s)
```

AST · строки 1264–1280

```
1266 Выбор ветви — switch(s)
1268   Ветка EPlayerState::eState_Idle
1268     Возвращает ("Idle")
1269   Ветка EPlayerState::eState_ParsingManifest
1269     Возвращает ("Parsing manifest")
1270   Ветка EPlayerState::eState_PreparingStreams
1270     Возвращает ("Preparing streams")
1271   Ветка EPlayerState::eState_Ready
1271     Возвращает ("Ready")
1272   Ветка EPlayerState::eState_Buffering
1272     Возвращает ("Buffering")
1273   Ветка EPlayerState::eState_Playing
1273     Возвращает ("Playing")
1274   Ветка EPlayerState::eState_Paused
1274     Возвращает ("Paused")
1275   Ветка EPlayerState::eState_Rebuffering
1275     Возвращает ("Rebuffering")
1276   Ветка EPlayerState::eState_Seeking
1276     Возвращает ("Seeking")
1277   Ветка EPlayerState::eState_Error
1277     Возвращает ("Error")
1278   Ветка default
1278     Возвращает ("undefined")
```

<a id="sym-443834"></a>

## Electra::FAdaptiveStreamingPlayer::GetDecoderStateName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1287 · function

```
const char * Electra::FAdaptiveStreamingPlayer::GetDecoderStateName(EDecoderState s)
```

AST · строки 1287–1295

```
1289 Выбор ветви — switch(s)
1291   Ветка EDecoderState::eDecoder_Paused
1291     Возвращает ("Paused")
1292   Ветка EDecoderState::eDecoder_Running
1292     Возвращает ("Running")
1293   Ветка default
1293     Возвращает ("undefined")
```

<a id="sym-443835"></a>

## Electra::FAdaptiveStreamingPlayer::GetPipelineStateName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1303 · function

```
const char * Electra::FAdaptiveStreamingPlayer::GetPipelineStateName(EPipelineState s)
```

AST · строки 1303–1312

```
1305 Выбор ветви — switch(s)
1307   Ветка EPipelineState::ePipeline_Stopped
1307     Возвращает ("Stopped")
1308   Ветка EPipelineState::ePipeline_Prerolling
1308     Возвращает ("Prerolling")
1309   Ветка EPipelineState::ePipeline_Running
1309     Возвращает ("Running")
1310   Ветка default
1310     Возвращает ("undefined")
```

<a id="sym-443836"></a>

## Electra::FAdaptiveStreamingPlayer::GetStreamStateName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1319 · function

```
const char * Electra::FAdaptiveStreamingPlayer::GetStreamStateName(EStreamState s)
```

AST · строки 1319–1327

```
1321 Выбор ветви — switch(s)
1323   Ветка EStreamState::eStream_Running
1323     Возвращает ("Running")
1324   Ветка EStreamState::eStream_ReachedEnd
1324     Возвращает ("Reached end")
1325   Ветка default
1325     Возвращает ("undefined")
```

<a id="sym-443837"></a>

## Electra::FAdaptiveStreamingPlayer::FVideoOutput::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1338 · function

```
void Electra::FAdaptiveStreamingPlayer::FVideoOutput::Close()
```

AST · строки 1338–1345

```
1340 Если (OutputHandler.IsValid())
1342   Вызывает OutputHandler->SetMediaSamples(nullptr)
1343   Вызывает OutputHandler.Reset()
```

<a id="sym-443838"></a>

## Electra::FAdaptiveStreamingPlayer::FVideoOutput::Flush

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1346 · function

```
void Electra::FAdaptiveStreamingPlayer::FVideoOutput::Flush(bool bHoldCurrentFrame)
```

AST · строки 1346–1352

```
1348 Если (OutputHandler.IsValid())
1350   Вызывает OutputHandler->Flush()
```

<a id="sym-443839"></a>

## Electra::FAdaptiveStreamingPlayer::FVideoOutput::GetTotalAddedSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1353 · function

```
uint64 Electra::FAdaptiveStreamingPlayer::FVideoOutput::GetTotalAddedSamples()
```

AST · строки 1353–1356

```
1355 Возвращает OutputHandler.IsValid() ? OutputHandler->GetTotalAddedSamples() : (uint64)0
```

<a id="sym-443840"></a>

## Electra::FAdaptiveStreamingPlayer::FVideoOutput::GetTotalNumDroppedSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1357 · function

```
uint64 Electra::FAdaptiveStreamingPlayer::FVideoOutput::GetTotalNumDroppedSamples()
```

AST · строки 1357–1360

```
1359 Возвращает OutputHandler.IsValid() ? OutputHandler->GetTotalNumDroppedSamples() : (uint64)0
```

<a id="sym-443841"></a>

## Electra::FAdaptiveStreamingPlayer::FVideoOutput::GetNewlyNumDroppedSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1361 · function

```
uint64 Electra::FAdaptiveStreamingPlayer::FVideoOutput::GetNewlyNumDroppedSamples()
```

AST · строки 1361–1364

```
1363 Возвращает OutputHandler.IsValid() ? OutputHandler->GetNewlyNumDroppedSamples(true) : (uint64)0
```

<a id="sym-443842"></a>

## Electra::FAdaptiveStreamingPlayer::FVideoOutput::PeekNewlyNumDroppedSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1365 · function

```
uint64 Electra::FAdaptiveStreamingPlayer::FVideoOutput::PeekNewlyNumDroppedSamples()
```

AST · строки 1365–1368

```
1367 Возвращает OutputHandler.IsValid() ? OutputHandler->GetNewlyNumDroppedSamples(false) : (uint64)0
```

<a id="sym-443843"></a>

## Electra::FAdaptiveStreamingPlayer::FAudioOutput::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1374 · function

```
void Electra::FAdaptiveStreamingPlayer::FAudioOutput::Close()
```

AST · строки 1374–1381

```
1376 Если (OutputHandler.IsValid())
1378   Вызывает OutputHandler->SetMediaSamples(nullptr)
1379   Вызывает OutputHandler.Reset()
```

<a id="sym-443844"></a>

## Electra::FAdaptiveStreamingPlayer::FAudioOutput::Flush

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1382 · function

```
void Electra::FAdaptiveStreamingPlayer::FAudioOutput::Flush()
```

AST · строки 1382–1388

```
1384 Если (OutputHandler.IsValid())
1386   Вызывает OutputHandler->Flush()
```

<a id="sym-443845"></a>

## Electra::FAdaptiveStreamingPlayer::FVideoDecoder::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1394 · function

```
void Electra::FAdaptiveStreamingPlayer::FVideoDecoder::Close()
```

AST · строки 1394–1405

```
1396 Если (Decoder)
1398   Вызывает Decoder->SetAUInputBufferListener(nullptr)
1399   Вызывает Decoder->SetReadyBufferListener(nullptr)
1401 Операция — delete Decoder
1402 Записывает в Decoder значение nullptr
1403 Вызывает LastSentAUCodecData.Reset()
1404 Вызывает LastBufferSourceInfo.Reset()
```

<a id="sym-443846"></a>

## Electra::FAdaptiveStreamingPlayer::FVideoDecoder::Flush

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1406 · function

```
void Electra::FAdaptiveStreamingPlayer::FVideoDecoder::Flush()
```

AST · строки 1406–1412

```
1408 Если (Decoder)
1410   Вызывает Decoder->AUdataFlushEverything()
```

<a id="sym-443847"></a>

## Electra::FAdaptiveStreamingPlayer::FVideoDecoder::ClearEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1413 · function

```
void Electra::FAdaptiveStreamingPlayer::FVideoDecoder::ClearEOD()
```

AST · строки 1413–1419

```
1415 Если (Decoder)
1417   Вызывает Decoder->AUdataClearEOD()
```

<a id="sym-443848"></a>

## Electra::FAdaptiveStreamingPlayer::FVideoDecoder::SuspendOrResume

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1420 · function

```
void Electra::FAdaptiveStreamingPlayer::FVideoDecoder::SuspendOrResume(bool bInSuspend,const FParamDict & InOptions)
```

AST · строки 1420–1427

```
1422 Если (Decoder && ((bInSuspend && !bSuspended) || (!bInSuspend && bSuspended)))
1424   Вызывает Decoder->SuspendOrResumeDecoder(bInSuspend, InOptions)
1426 Записывает в bSuspended значение bInSuspend
```

<a id="sym-443849"></a>

## Electra::FAdaptiveStreamingPlayer::FVideoDecoder::CheckIfNewDecoderMustBeSuspendedImmediately

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1428 · function

```
void Electra::FAdaptiveStreamingPlayer::FVideoDecoder::CheckIfNewDecoderMustBeSuspendedImmediately()
```

AST · строки 1428–1434

```
1430 Если (Decoder && bSuspended)
1432   Вызывает Decoder->SuspendOrResumeDecoder(true, FParamDict())
```

<a id="sym-443850"></a>

## Electra::FAdaptiveStreamingPlayer::FVideoDecoder::DecoderInputNeeded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1435 · function

```
void Electra::FAdaptiveStreamingPlayer::FVideoDecoder::DecoderInputNeeded(const IAccessUnitBufferListener::FBufferStats & currentInputBufferStats)
```

AST · строки 1435–1441

```
1437 Если (Parent)
1439   Вызывает Parent->VideoDecoderInputNeeded(currentInputBufferStats)
```

<a id="sym-443851"></a>

## Electra::FAdaptiveStreamingPlayer::FVideoDecoder::DecoderOutputReady

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1443 · function

```
void Electra::FAdaptiveStreamingPlayer::FVideoDecoder::DecoderOutputReady(const IDecoderOutputBufferListener::FDecodeReadyStats & currentReadyStats)
```

AST · строки 1443–1449

```
1445 Если (Parent)
1447   Вызывает Parent->VideoDecoderOutputReady(currentReadyStats)
```

<a id="sym-443852"></a>

## Electra::FAdaptiveStreamingPlayer::FAudioDecoder::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1463 · function

```
void Electra::FAdaptiveStreamingPlayer::FAudioDecoder::Close()
```

AST · строки 1463–1473

```
1465 Если (Decoder)
1467   Вызывает Decoder->SetAUInputBufferListener(nullptr)
1468   Вызывает Decoder->SetReadyBufferListener(nullptr)
1470 Операция — delete Decoder
1471 Записывает в Decoder значение nullptr
1472 Вызывает LastSentAUCodecData.Reset()
```

<a id="sym-443853"></a>

## Electra::FAdaptiveStreamingPlayer::FAudioDecoder::Flush

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1474 · function

```
void Electra::FAdaptiveStreamingPlayer::FAudioDecoder::Flush()
```

AST · строки 1474–1480

```
1476 Если (Decoder)
1478   Вызывает Decoder->AUdataFlushEverything()
```

<a id="sym-443854"></a>

## Electra::FAdaptiveStreamingPlayer::FAudioDecoder::ClearEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1481 · function

```
void Electra::FAdaptiveStreamingPlayer::FAudioDecoder::ClearEOD()
```

AST · строки 1481–1487

```
1483 Если (Decoder)
1485   Вызывает Decoder->AUdataClearEOD()
```

<a id="sym-443855"></a>

## Electra::FAdaptiveStreamingPlayer::FAudioDecoder::SuspendOrResume

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1488 · function

```
void Electra::FAdaptiveStreamingPlayer::FAudioDecoder::SuspendOrResume(bool bInSuspend,const FParamDict & InOptions)
```

AST · строки 1488–1495

```
1490 Если (Decoder && ((bInSuspend && !bSuspended) || (!bInSuspend && bSuspended)))
1492   Вызывает Decoder->SuspendOrResumeDecoder(bInSuspend, InOptions)
1494 Записывает в bSuspended значение bInSuspend
```

<a id="sym-443856"></a>

## Electra::FAdaptiveStreamingPlayer::FAudioDecoder::CheckIfNewDecoderMustBeSuspendedImmediately

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1496 · function

```
void Electra::FAdaptiveStreamingPlayer::FAudioDecoder::CheckIfNewDecoderMustBeSuspendedImmediately()
```

AST · строки 1496–1502

```
1498 Если (Decoder && bSuspended)
1500   Вызывает Decoder->SuspendOrResumeDecoder(true, FParamDict())
```

<a id="sym-443857"></a>

## Electra::FAdaptiveStreamingPlayer::FAudioDecoder::DecoderInputNeeded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1503 · function

```
void Electra::FAdaptiveStreamingPlayer::FAudioDecoder::DecoderInputNeeded(const IAccessUnitBufferListener::FBufferStats & currentInputBufferStats)
```

AST · строки 1503–1509

```
1505 Если (Parent)
1507   Вызывает Parent->AudioDecoderInputNeeded(currentInputBufferStats)
```

<a id="sym-443858"></a>

## Electra::FAdaptiveStreamingPlayer::FAudioDecoder::DecoderOutputReady

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1511 · function

```
void Electra::FAdaptiveStreamingPlayer::FAudioDecoder::DecoderOutputReady(const IDecoderOutputBufferListener::FDecodeReadyStats & currentReadyStats)
```

AST · строки 1511–1517

```
1513 Если (Parent)
1515   Вызывает Parent->AudioDecoderOutputReady(currentReadyStats)
```

<a id="sym-443859"></a>

## Electra::FAdaptiveStreamingPlayer::FSubtitleDecoder::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1528 · function

```
void Electra::FAdaptiveStreamingPlayer::FSubtitleDecoder::Close()
```

AST · строки 1528–1539

```
1530 Если (Decoder)
1532   Вызывает Stop()
1533   Вызывает Decoder->Close()
1534   Операция — delete Decoder
1535   Записывает в Decoder значение nullptr
1536   Записывает в bIsRunning значение false
1538 Вызывает LastSentAUCodecData.Reset()
```

<a id="sym-443860"></a>

## Electra::FAdaptiveStreamingPlayer::FSubtitleDecoder::Flush

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1540 · function

```
void Electra::FAdaptiveStreamingPlayer::FSubtitleDecoder::Flush()
```

AST · строки 1540–1546

```
1542 Если (Decoder)
1544   Вызывает Decoder->AUdataFlushEverything()
```

<a id="sym-443861"></a>

## Electra::FAdaptiveStreamingPlayer::FSubtitleDecoder::ClearEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1547 · function

```
void Electra::FAdaptiveStreamingPlayer::FSubtitleDecoder::ClearEOD()
```

AST · строки 1547–1553

```
1549 Если (Decoder)
1551   Вызывает Decoder->AUdataClearEOD()
```

<a id="sym-443862"></a>

## Electra::FAdaptiveStreamingPlayer::FSubtitleDecoder::Start

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1555 · function

```
void Electra::FAdaptiveStreamingPlayer::FSubtitleDecoder::Start()
```

AST · строки 1555–1565

```
1557 Если (Decoder)
1559   Если (!bIsRunning)
1561     Вызывает Decoder->Start()
1562     Записывает в bIsRunning значение true
```

<a id="sym-443863"></a>

## Electra::FAdaptiveStreamingPlayer::FSubtitleDecoder::Stop

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1567 · function

```
void Electra::FAdaptiveStreamingPlayer::FSubtitleDecoder::Stop()
```

AST · строки 1567–1577

```
1569 Если (bIsRunning)
1571   Если (Decoder)
1573     Вызывает Decoder->Stop()
1575   Записывает в bIsRunning значение false
```

<a id="sym-443864"></a>

## Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::~FWorkerThreadMessages

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1589 · function

```
Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::~FWorkerThreadMessages()
```

AST · строки 1589–1592

```
1591 Вызывает check(WorkMessages.IsEmpty())
```

<a id="sym-443865"></a>

## Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SetSharedWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1593 · function

```
void Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SetSharedWorkerThread(TSharedPtrTS<FAdaptiveStreamingPlayerWorkerThread> InSharedWorkerThread)
```

Выполняет присваивание SharedWorkerThread из InSharedWorkerThread. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1593–1596

```
1595 Записывает в SharedWorkerThread значение InSharedWorkerThread
```

<a id="sym-443866"></a>

## Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::Enqueue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1688 · function

```
void Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::Enqueue(FMessage::EType type,const TSharedPtrTS<IStreamSegment> & InRequest)
```

AST · строки 1688–1695

```
1690 Объявляет — FMessage::FStreamReader sr { InRequest };
1691 Объявляет — FMessage Msg;
1692 Записывает в Msg.Type значение type
1693 Вызывает Msg.Data.Emplace<FMessage::FStreamReader>(MoveTemp(sr))
1694 Вызывает TriggerSharedWorkerThread(MoveTemp(Msg))
```

<a id="sym-443867"></a>

## Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::Enqueue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1696 · function

```
void Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::Enqueue(FMessage::EType type,FMediaEvent * InEventSignal)
```

AST · строки 1696–1704

```
1698 Вызывает check(InEventSignal)
1699 Объявляет — FMessage::FEvent ev { InEventSignal };
1700 Объявляет — FMessage Msg;
1701 Записывает в Msg.Type значение type
1702 Вызывает Msg.Data.Emplace<FMessage::FEvent>(MoveTemp(ev))
1703 Вызывает TriggerSharedWorkerThread(MoveTemp(Msg))
```

<a id="sym-443868"></a>

## Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::EnqueueBufferUnderrun

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1705 · function

```
void Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::EnqueueBufferUnderrun()
```

AST · строки 1705–1710

```
1707 Объявляет — FMessage Msg;
1708 Записывает в Msg.Type значение FMessage::EType::BufferUnderrun
1709 Вызывает TriggerSharedWorkerThread(MoveTemp(Msg))
```

<a id="sym-443869"></a>

## Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendInitializeMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1711 · function

```
void Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendInitializeMessage()
```

AST · строки 1711–1716

```
1713 Объявляет — FMessage Msg;
1714 Записывает в Msg.Type значение FMessage::EType::Initialize
1715 Вызывает TriggerSharedWorkerThread(MoveTemp(Msg))
```

<a id="sym-443870"></a>

## Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendOptionChangeMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1717 · function

```
void Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendOptionChangeMessage(const FParamDict & InOptionsToSetOrChange,const FParamDict & InOptionsToClear)
```

AST · строки 1717–1724

```
1719 Объявляет — FMessage::FOptionChange oc { InOptionsToSetOrChange, InOptionsToClear };
1720 Объявляет — FMessage Msg;
1721 Записывает в Msg.Type значение FMessage::EType::ChangeOptions
1722 Вызывает Msg.Data.Emplace<FMessage::FOptionChange>(MoveTemp(oc))
1723 Вызывает TriggerSharedWorkerThread(MoveTemp(Msg))
```

<a id="sym-443871"></a>

## Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendLoadManifestMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1725 · function

```
void Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendLoadManifestMessage(const FString & InURL,const FString & InMimeType)
```

AST · строки 1725–1732

```
1727 Объявляет — FMessage::FLoadManifest lm { InURL, InMimeType };
1728 Объявляет — FMessage Msg;
1729 Записывает в Msg.Type значение FMessage::EType::LoadManifest
1730 Вызывает Msg.Data.Emplace<FMessage::FLoadManifest>(MoveTemp(lm))
1731 Вызывает TriggerSharedWorkerThread(MoveTemp(Msg))
```

<a id="sym-443872"></a>

## Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendPauseMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1733 · function

```
void Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendPauseMessage()
```

AST · строки 1733–1738

```
1735 Объявляет — FMessage Msg;
1736 Записывает в Msg.Type значение FMessage::EType::Pause
1737 Вызывает TriggerSharedWorkerThread(MoveTemp(Msg))
```

<a id="sym-443873"></a>

## Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendResumeMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1739 · function

```
void Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendResumeMessage()
```

AST · строки 1739–1744

```
1741 Объявляет — FMessage Msg;
1742 Записывает в Msg.Type значение FMessage::EType::Resume
1743 Вызывает TriggerSharedWorkerThread(MoveTemp(Msg))
```

<a id="sym-443874"></a>

## Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendCloseMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1745 · function

```
void Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendCloseMessage(FMediaEvent * InEventSignal)
```

AST · строки 1745–1753

```
1747 Вызывает check(InEventSignal)
1748 Объявляет — FMessage::FEvent ev { InEventSignal };
1749 Объявляет — FMessage Msg;
1750 Записывает в Msg.Type значение FMessage::EType::Close
1751 Вызывает Msg.Data.Emplace<FMessage::FEvent>(MoveTemp(ev))
1752 Вызывает TriggerSharedWorkerThread(MoveTemp(Msg))
```

<a id="sym-443875"></a>

## Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendBitrateMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1754 · function

```
void Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendBitrateMessage(EStreamType,int32 InValue,int32)
```

AST · строки 1754–1761

```
1756 Объявляет — FMessage::FBitrate br { InValue };
1757 Объявляет — FMessage Msg;
1758 Записывает в Msg.Type значение FMessage::EType::ChangeBitrate
1759 Вызывает Msg.Data.Emplace<FMessage::FBitrate>(MoveTemp(br))
1760 Вызывает TriggerSharedWorkerThread(MoveTemp(Msg))
```

<a id="sym-443876"></a>

## Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendPlayerSessionMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1762 · function

```
void Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendPlayerSessionMessage(const TSharedPtrTS<IPlayerMessage> & InMessage)
```

AST · строки 1762–1769

```
1764 Объявляет — FMessage::FSession sess { InMessage };
1765 Объявляет — FMessage Msg;
1766 Записывает в Msg.Type значение FMessage::EType::PlayerSession
1767 Вызывает Msg.Data.Emplace<FMessage::FSession>(MoveTemp(sess))
1768 Вызывает TriggerSharedWorkerThread(MoveTemp(Msg))
```

<a id="sym-443877"></a>

## Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendResolutionMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1770 · function

```
void Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendResolutionMessage(int32 InWidth,int32 InHeight)
```

AST · строки 1770–1777

```
1772 Объявляет — FMessage::FResolution reso { InWidth, InHeight };
1773 Объявляет — FMessage Msg;
1774 Записывает в Msg.Type значение FMessage::EType::LimitResolution
1775 Вызывает Msg.Data.Emplace<FMessage::FResolution>(MoveTemp(reso))
1776 Вызывает TriggerSharedWorkerThread(MoveTemp(Msg))
```

<a id="sym-443878"></a>

## Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendTrackSelectByMetadataMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1778 · function

```
void Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendTrackSelectByMetadataMessage(EStreamType InStreamType,const FTrackMetadata & InTrackMetadata)
```

AST · строки 1778–1785

```
1780 Объявляет — FMessage::FMetadataTrackSelection mts { InStreamType, InTrackMetadata };
1781 Объявляет — FMessage Msg;
1782 Записывает в Msg.Type значение FMessage::EType::SelectTrackByMetadata
1783 Вызывает Msg.Data.Emplace<FMessage::FMetadataTrackSelection>(MoveTemp(mts))
1784 Вызывает TriggerSharedWorkerThread(MoveTemp(Msg))
```

<a id="sym-443879"></a>

## Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendTrackSelectByAttributeMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1786 · function

```
void Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendTrackSelectByAttributeMessage(EStreamType InStreamType,const FStreamSelectionAttributes & InTrackAttributes)
```

AST · строки 1786–1794

```
1788 Объявляет — FMessage::FMetadataTrackSelection mts { InStreamType };
1789 Записывает в mts.TrackAttributes значение InTrackAttributes
1790 Объявляет — FMessage Msg;
1791 Записывает в Msg.Type значение FMessage::EType::SelectTrackByAttributes
1792 Вызывает Msg.Data.Emplace<FMessage::FMetadataTrackSelection>(MoveTemp(mts))
1793 Вызывает TriggerSharedWorkerThread(MoveTemp(Msg))
```

<a id="sym-443880"></a>

## Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendTrackDeselectMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1795 · function

```
void Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendTrackDeselectMessage(EStreamType InStreamType)
```

AST · строки 1795–1802

```
1797 Объявляет — FMessage::FMetadataTrackSelection mts { InStreamType };
1798 Объявляет — FMessage Msg;
1799 Записывает в Msg.Type значение FMessage::EType::DeselectTrack
1800 Вызывает Msg.Data.Emplace<FMessage::FMetadataTrackSelection>(MoveTemp(mts))
1801 Вызывает TriggerSharedWorkerThread(MoveTemp(Msg))
```

<a id="sym-443881"></a>

## Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendPlaybackEndMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1803 · function

```
void Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::SendPlaybackEndMessage(const FTimeValue & InEndAtTime,IPlayerSessionServices::EPlayEndReason InEndingReason,const TSharedPtrTS<IPlayerSessionServices::IPlayEndReason> & InCustomManifestObject)
```

AST · строки 1803–1810

```
1805 Объявляет — FMessage::FEndPlaybackAt epa { InEndAtTime, InEndingReason, InCustomManifestObject };
1806 Объявляет — FMessage Msg;
1807 Записывает в Msg.Type значение FMessage::EType::EndPlaybackAt
1808 Вызывает Msg.Data.Emplace<FMessage::FEndPlaybackAt>(MoveTemp(epa))
1809 Вызывает TriggerSharedWorkerThread(MoveTemp(Msg))
```

<a id="sym-443882"></a>

## Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::TriggerSharedWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1812 · function

```
void Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::TriggerSharedWorkerThread(FMessage Mesg)
```

AST · строки 1812–1819

```
1814 Вызывает WorkMessages.Enqueue(MoveTemp(Mesg))
1815 Если (SharedWorkerThread.IsValid())
1817   Вызывает SharedWorkerThread->TriggerWork()
```

<a id="sym-443883"></a>

## Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::TriggerSharedWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1821 · function

```
void Electra::FAdaptiveStreamingPlayer::FWorkerThreadMessages::TriggerSharedWorkerThread()
```

AST · строки 1821–1827

```
1823 Если (SharedWorkerThread.IsValid())
1825   Вызывает SharedWorkerThread->TriggerWork()
```

<a id="sym-443884"></a>

## Electra::FAdaptiveStreamingPlayer::FBufferStats::FStallMonitor::FStallMonitor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1855 · function

```
Electra::FAdaptiveStreamingPlayer::FBufferStats::FStallMonitor::FStallMonitor()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1855–1858

```
1857 Вызывает Clear()
```

<a id="sym-443885"></a>

## Electra::FAdaptiveStreamingPlayer::FBufferStats::FStallMonitor::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1859 · function

```
void Electra::FAdaptiveStreamingPlayer::FBufferStats::FStallMonitor::Clear()
```

AST · строки 1859–1864

```
1861 Записывает в DurationMillisec значение 0
1862 Записывает в PreviousCheckTime значение 0
1863 Записывает в bPreviousState значение false
```

<a id="sym-443886"></a>

## Electra::FAdaptiveStreamingPlayer::FBufferStats::FStallMonitor::Update

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1865 · function

```
void Electra::FAdaptiveStreamingPlayer::FBufferStats::FStallMonitor::Update(int64 tNowMillisec,bool bInCurrentStallState)
```

AST · строки 1865–1884

```
1867 Если (bInCurrentStallState)
1869   Если (!bPreviousState)
1871     Записывает в PreviousCheckTime значение tNowMillisec
1872     Записывает в DurationMillisec значение 0
1874   Иначе
1876     Записывает в DurationMillisec значение tNowMillisec - PreviousCheckTime
1879 Иначе
1881   Записывает в DurationMillisec значение 0
1883 Записывает в bPreviousState значение bInCurrentStallState
```

<a id="sym-443887"></a>

## Electra::FAdaptiveStreamingPlayer::FBufferStats::FStallMonitor::GetStalledDurationMillisec

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1885 · function

```
int64 Electra::FAdaptiveStreamingPlayer::FBufferStats::FStallMonitor::GetStalledDurationMillisec() const
```

AST · строки 1885–1888

```
1887 Возвращает DurationMillisec
```

<a id="sym-443888"></a>

## Electra::FAdaptiveStreamingPlayer::FBufferStats::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1891 · function

```
void Electra::FAdaptiveStreamingPlayer::FBufferStats::Clear()
```

AST · строки 1891–1897

```
1893 Вызывает StreamBuffer.Clear()
1894 Вызывает DecoderInputBuffer.Clear()
1895 Вызывает DecoderOutputBuffer.Clear()
1896 Вызывает DecoderOutputStalledMonitor.Clear()
```

<a id="sym-443889"></a>

## Electra::FAdaptiveStreamingPlayer::FBufferStats::UpdateStalledDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1898 · function

```
void Electra::FAdaptiveStreamingPlayer::FBufferStats::UpdateStalledDuration(int64 tNowMillisec)
```

Передаёт управление DecoderOutputStalledMonitor.Update с аргументами tNowMillisec, DecoderOutputBuffer.bOutputStalled. Сам вызов записан как отдельная инструкция.

AST · строки 1898–1901

```
1900 Вызывает DecoderOutputStalledMonitor.Update(tNowMillisec, DecoderOutputBuffer.bOutputStalled)
```

<a id="sym-443890"></a>

## Electra::FAdaptiveStreamingPlayer::FBufferStats::GetStalledDurationMillisec

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1902 · function

```
int64 Electra::FAdaptiveStreamingPlayer::FBufferStats::GetStalledDurationMillisec() const
```

Возвращает результат DecoderOutputStalledMonitor.GetStalledDurationMillisec без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1902–1905

```
1904 Возвращает DecoderOutputStalledMonitor.GetStalledDurationMillisec()
```

<a id="sym-443891"></a>

## Electra::FAdaptiveStreamingPlayer::FPrerollVars::FPrerollVars

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1914 · function

```
Electra::FAdaptiveStreamingPlayer::FPrerollVars::FPrerollVars()
```

AST · строки 1914–1918

```
1916 Вызывает Clear()
1917 Записывает в bIsVeryFirstStart значение true
```

<a id="sym-443892"></a>

## Electra::FAdaptiveStreamingPlayer::FPrerollVars::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1919 · function

```
void Electra::FAdaptiveStreamingPlayer::FPrerollVars::Clear()
```

AST · строки 1919–1926

```
1921 Записывает в StartTime значение -1
1922 Записывает в bHaveEnoughVideo значение false
1923 Записывает в bHaveEnoughAudio значение false
1924 Записывает в bHaveEnoughText значение false
1925 Записывает в bIsMidSequencePreroll значение false
```

<a id="sym-443893"></a>

## Electra::FAdaptiveStreamingPlayer::FPostrollVars::FRenderState::FRenderState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1939 · function

```
Electra::FAdaptiveStreamingPlayer::FPostrollVars::FRenderState::FRenderState()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1939–1942

```
1941 Вызывает Clear()
```

<a id="sym-443894"></a>

## Electra::FAdaptiveStreamingPlayer::FPostrollVars::FRenderState::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1943 · function

```
void Electra::FAdaptiveStreamingPlayer::FPostrollVars::FRenderState::Clear()
```

AST · строки 1943–1947

```
1945 Записывает в LastCheckTime значение -1
1946 Записывает в LastBufferCount значение 0
```

<a id="sym-443895"></a>

## Electra::FAdaptiveStreamingPlayer::FPostrollVars::FPostrollVars

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1952 · function

```
Electra::FAdaptiveStreamingPlayer::FPostrollVars::FPostrollVars()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1952–1955

```
1954 Вызывает Clear()
```

<a id="sym-443896"></a>

## Electra::FAdaptiveStreamingPlayer::FPostrollVars::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1957 · function

```
void Electra::FAdaptiveStreamingPlayer::FPostrollVars::Clear()
```

AST · строки 1957–1961

```
1959 Вызывает Video.Clear()
1960 Вызывает Audio.Clear()
```

<a id="sym-443897"></a>

## Electra::FAdaptiveStreamingPlayer::FSeekVars::ClearWorkVars

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1969 · function

```
void Electra::FAdaptiveStreamingPlayer::FSeekVars::ClearWorkVars()
```

Выполняет присваивание bPrerollDone из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1969–1972

```
1971 Записывает в bPrerollDone значение false
```

<a id="sym-443898"></a>

## Electra::FAdaptiveStreamingPlayer::FSeekVars::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1974 · function

```
void Electra::FAdaptiveStreamingPlayer::FSeekVars::Reset()
```

AST · строки 1974–1983

```
1976 Объявляет — FScopeLock lock(&Lock);
1980 Вызывает ActiveRequest.Reset()
1981 Вызывает PlayrangeOnRequest.Reset()
1982 Записывает в bPrerollDone значение false
```

<a id="sym-443899"></a>

## Electra::FAdaptiveStreamingPlayer::FSeekVars::SetFinished

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1985 · function

```
void Electra::FAdaptiveStreamingPlayer::FSeekVars::SetFinished()
```

Передаёт управление ActiveRequest.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1985–1988

```
1987 Вызывает ActiveRequest.Reset()
```

<a id="sym-443900"></a>

## Electra::FAdaptiveStreamingPlayer::FSeekVars::HasPendingSeek

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 1990 · function

```
bool Electra::FAdaptiveStreamingPlayer::FSeekVars::HasPendingSeek()
```

AST · строки 1990–1994

```
1992 Объявляет — FScopeLock lock(&Lock);
1993 Возвращает PendingRequest.IsSet()
```

<a id="sym-443901"></a>

## Electra::FAdaptiveStreamingPlayer::FStreamBitrateInfo::FStreamBitrateInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2009 · function

```
Electra::FAdaptiveStreamingPlayer::FStreamBitrateInfo::FStreamBitrateInfo()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2009–2012

```
2011 Вызывает Clear()
```

<a id="sym-443902"></a>

## Electra::FAdaptiveStreamingPlayer::FStreamBitrateInfo::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2013 · function

```
void Electra::FAdaptiveStreamingPlayer::FStreamBitrateInfo::Clear()
```

AST · строки 2013–2017

```
2015 Записывает в Bitrate значение 0
2016 Записывает в QualityLevel значение 0
```

<a id="sym-443903"></a>

## Electra::FAdaptiveStreamingPlayer::FInternalStreamSelectionAttributes::IsDeselected

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2050 · function

```
bool Electra::FAdaptiveStreamingPlayer::FInternalStreamSelectionAttributes::IsDeselected() const
```

Возвращает результат применения оператора ! к bIsSelected.

AST · строки 2050–2051

```
2051 Возвращает !bIsSelected
```

<a id="sym-443904"></a>

## Electra::FAdaptiveStreamingPlayer::FInternalStreamSelectionAttributes::Select

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2052 · function

```
void Electra::FAdaptiveStreamingPlayer::FInternalStreamSelectionAttributes::Select()
```

Выполняет присваивание bIsSelected из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2052–2053

```
2053 Записывает в bIsSelected значение true
```

<a id="sym-443905"></a>

## Electra::FAdaptiveStreamingPlayer::FInternalStreamSelectionAttributes::Deselect

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2054 · function

```
void Electra::FAdaptiveStreamingPlayer::FInternalStreamSelectionAttributes::Deselect()
```

Выполняет присваивание bIsSelected из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2054–2055

```
2055 Записывает в bIsSelected значение false
```

<a id="sym-443906"></a>

## Electra::FAdaptiveStreamingPlayer::FStreamDataBuffers::GetBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2067 · function

```
TSharedPtrTS<FMultiTrackAccessUnitBuffer> Electra::FAdaptiveStreamingPlayer::FStreamDataBuffers::GetBuffer(EStreamType InStreamType)
```

AST · строки 2067–2076

```
2069 Выбор ветви — switch(InStreamType)
2071   Ветка EStreamType::Video
2071     Возвращает VidBuffer
2072   Ветка EStreamType::Audio
2072     Возвращает AudBuffer
2073   Ветка EStreamType::Subtitle
2073     Возвращает TxtBuffer
2074   Ветка default
2074     Возвращает TSharedPtrTS<FMultiTrackAccessUnitBuffer>()
```

<a id="sym-443907"></a>

## Electra::FAdaptiveStreamingPlayer::FMediaMetadataUpdate::FMediaMetadataUpdate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2089 · function

```
Electra::FAdaptiveStreamingPlayer::FMediaMetadataUpdate::FMediaMetadataUpdate()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2089–2092

```
2091 Вызывает Reset()
```

<a id="sym-443908"></a>

## Electra::FAdaptiveStreamingPlayer::FMediaMetadataUpdate::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2093 · function

```
void Electra::FAdaptiveStreamingPlayer::FMediaMetadataUpdate::Reset()
```

AST · строки 2093–2098

```
2095 Вызывает NextEntries.Empty()
2097 Вызывает ActiveSince.SetToInvalid()
```

<a id="sym-443909"></a>

## Electra::FAdaptiveStreamingPlayer::FMediaMetadataUpdate::AddEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2099 · function

```
void Electra::FAdaptiveStreamingPlayer::FMediaMetadataUpdate::AddEntry(const FTimeValue & InValidFrom,const TSharedPtrTS<FMetadataParser> & InMetadata,bool bInTriggerInternalRefresh)
```

AST · строки 2099–2113

```
2101 Объявляет — FEntry& e = NextEntries.Emplace_GetRef();
2102 Записывает в e.ValidFrom значение InValidFrom.IsValid() ? InValidFrom : FTimeValue::GetZero()
2103 Записывает в e.Metadata значение InMetadata
2104 Записывает в e.bTriggerInternalRefresh значение bInTriggerInternalRefresh
2105 Вызывает NextEntries.StableSort([](const FEntry& a, const FEntry& b) { const FTimeValue& t1 = a.ValidFrom; const FTimeValue& t2 = b.ValidFrom; const int64 s1 = t1.GetSequenceIndex(); const int64 s2 = t2.GetSequenceIndex(); return (s1 == s2 && t1 < t2) || (s1 < s2); })
```

<a id="sym-443910"></a>

## Electra::FAdaptiveStreamingPlayer::FMediaMetadataUpdate::AddEntry::__anon6c655ff20302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2106 · function

```
Electra::FAdaptiveStreamingPlayer::FMediaMetadataUpdate::AddEntry::__anon6c655ff20302(const FEntry& a, const FEntry& b)
```

Лямбда AST · строки 2106–2112

```
2105 Захват лямбды — []
2107 Объявляет — const FTimeValue& t1 = a.ValidFrom;
2108 Объявляет — const FTimeValue& t2 = b.ValidFrom;
2109 Объявляет — const int64 s1 = t1.GetSequenceIndex();
2110 Объявляет — const int64 s2 = t2.GetSequenceIndex();
2111 Возвращает (s1 == s2 && t1 < t2) || (s1 < s2)
```

<a id="sym-443911"></a>

## Electra::FAdaptiveStreamingPlayer::FMediaMetadataUpdate::Handle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2120 · prototype

```
EResult Electra::FAdaptiveStreamingPlayer::FMediaMetadataUpdate::Handle(const FTimeValue & InAtTime)
```

[Разбор связанной реализации](symbols-0445.md#sym-444012)

<a id="sym-443912"></a>

## Electra::FAdaptiveStreamingPlayer::FMediaMetadataUpdate::GetActive

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2121 · function

```
TSharedPtrTS<FMetadataParser> Electra::FAdaptiveStreamingPlayer::FMediaMetadataUpdate::GetActive() const
```

AST · строки 2121–2124

```
2123 Возвращает ActiveMetadata
```

<a id="sym-443913"></a>

## Electra::FAdaptiveStreamingPlayer::FMetadataHandlingState::FMetadataHandlingState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2139 · function

```
Electra::FAdaptiveStreamingPlayer::FMetadataHandlingState::FMetadataHandlingState()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2139–2142

```
2141 Вызывает Reset()
```

<a id="sym-443914"></a>

## Electra::FAdaptiveStreamingPlayer::FMetadataHandlingState::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2143 · function

```
void Electra::FAdaptiveStreamingPlayer::FMetadataHandlingState::Reset()
```

AST · строки 2143–2147

```
2145 Вызывает LastSentPeriodID.Empty()
2146 Вызывает LastHandlingTime.SetToInvalid()
```

<a id="sym-443915"></a>

## Electra::FAdaptiveStreamingPlayer::InternalLoadManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2152 · prototype

```
void Electra::FAdaptiveStreamingPlayer::InternalLoadManifest(const FString & URL,const FString & MimeType)
```

[Разбор связанной реализации](symbols-0445.md#sym-444008)

<a id="sym-443916"></a>

## Electra::FAdaptiveStreamingPlayer::InternalCancelLoadManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2153 · prototype

```
void Electra::FAdaptiveStreamingPlayer::InternalCancelLoadManifest()
```

[Разбор связанной реализации](symbols-0445.md#sym-444006)

<a id="sym-443917"></a>

## Electra::FAdaptiveStreamingPlayer::InternalCloseManifestReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2154 · prototype

```
void Electra::FAdaptiveStreamingPlayer::InternalCloseManifestReader()
```

[Разбор связанной реализации](symbols-0445.md#sym-444007)

<a id="sym-443918"></a>

## Electra::FAdaptiveStreamingPlayer::SelectManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2155 · prototype

```
bool Electra::FAdaptiveStreamingPlayer::SelectManifest()
```

[Разбор связанной реализации](symbols-0445.md#sym-444010)

<a id="sym-443919"></a>

## Electra::FAdaptiveStreamingPlayer::UpdateManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2156 · prototype

```
void Electra::FAdaptiveStreamingPlayer::UpdateManifest()
```

[Разбор связанной реализации](symbols-0445.md#sym-444011)

<a id="sym-443920"></a>

## Electra::FAdaptiveStreamingPlayer::OnManifestGetMimeTypeComplete

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2157 · prototype

```
void Electra::FAdaptiveStreamingPlayer::OnManifestGetMimeTypeComplete(TSharedPtrTS<FHTTPResourceRequest> InRequest)
```

[Разбор связанной реализации](symbols-0445.md#sym-444005)

<a id="sym-443921"></a>

## Electra::FAdaptiveStreamingPlayer::VideoDecoderInputNeeded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2159 · prototype

```
void Electra::FAdaptiveStreamingPlayer::VideoDecoderInputNeeded(const IAccessUnitBufferListener::FBufferStats & currentInputBufferStats)
```

[Разбор связанной реализации](symbols-0444.md#sym-443558)

<a id="sym-443922"></a>

## Electra::FAdaptiveStreamingPlayer::VideoDecoderOutputReady

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2160 · prototype

```
void Electra::FAdaptiveStreamingPlayer::VideoDecoderOutputReady(const IDecoderOutputBufferListener::FDecodeReadyStats & currentReadyStats)
```

[Разбор связанной реализации](symbols-0444.md#sym-443559)

<a id="sym-443923"></a>

## Electra::FAdaptiveStreamingPlayer::AudioDecoderInputNeeded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2162 · prototype

```
void Electra::FAdaptiveStreamingPlayer::AudioDecoderInputNeeded(const IAccessUnitBufferListener::FBufferStats & currentInputBufferStats)
```

[Разбор связанной реализации](symbols-0444.md#sym-443560)

<a id="sym-443924"></a>

## Electra::FAdaptiveStreamingPlayer::AudioDecoderOutputReady

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2163 · prototype

```
void Electra::FAdaptiveStreamingPlayer::AudioDecoderOutputReady(const IDecoderOutputBufferListener::FDecodeReadyStats & currentReadyStats)
```

[Разбор связанной реализации](symbols-0444.md#sym-443561)

<a id="sym-443925"></a>

## Electra::FAdaptiveStreamingPlayer::StartWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2165 · prototype

```
void Electra::FAdaptiveStreamingPlayer::StartWorkerThread()
```

[Разбор связанной реализации](symbols-0444.md#sym-443194)

<a id="sym-443926"></a>

## Electra::FAdaptiveStreamingPlayer::StopWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2166 · prototype

```
void Electra::FAdaptiveStreamingPlayer::StopWorkerThread()
```

[Разбор связанной реализации](symbols-0444.md#sym-443195)

<a id="sym-443927"></a>

## Electra::FAdaptiveStreamingPlayer::CreateRenderers

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2168 · prototype

```
int32 Electra::FAdaptiveStreamingPlayer::CreateRenderers()
```

[Разбор связанной реализации](symbols-0444.md#sym-443235)

<a id="sym-443928"></a>

## Electra::FAdaptiveStreamingPlayer::DestroyRenderers

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2169 · prototype

```
void Electra::FAdaptiveStreamingPlayer::DestroyRenderers()
```

[Разбор связанной реализации](symbols-0444.md#sym-443236)

<a id="sym-443929"></a>

## Electra::FAdaptiveStreamingPlayer::CreateDecoder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2171 · prototype

```
int32 Electra::FAdaptiveStreamingPlayer::CreateDecoder(EStreamType type)
```

[Разбор связанной реализации](symbols-0444.md#sym-443554)

<a id="sym-443930"></a>

## Electra::FAdaptiveStreamingPlayer::DestroyDecoders

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2172 · prototype

```
void Electra::FAdaptiveStreamingPlayer::DestroyDecoders()
```

[Разбор связанной реализации](symbols-0444.md#sym-443555)

<a id="sym-443931"></a>

## Electra::FAdaptiveStreamingPlayer::GetHighestVideoProfileResolution

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2173 · prototype

```
bool Electra::FAdaptiveStreamingPlayer::GetHighestVideoProfileResolution(FStreamCodecInformation & OutStreamInfo,TSharedPtrTS<const FBufferSourceInfo> InBufferSource,const FTimeValue & AtTime,const FStreamCodecInformation & InForCodec)
```

[Разбор связанной реализации](symbols-0444.md#sym-443553)

<a id="sym-443932"></a>

## Electra::FAdaptiveStreamingPlayer::UpdateStreamResolutionLimit

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2174 · prototype

```
void Electra::FAdaptiveStreamingPlayer::UpdateStreamResolutionLimit()
```

[Разбор связанной реализации](symbols-0444.md#sym-443303)

<a id="sym-443933"></a>

## Electra::FAdaptiveStreamingPlayer::AddUpcomingPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2175 · prototype

```
void Electra::FAdaptiveStreamingPlayer::AddUpcomingPeriod(TSharedPtrTS<IManifest::IPlayPeriod> InUpcomingPeriod)
```

[Разбор связанной реализации](symbols-0444.md#sym-443292)

<a id="sym-443934"></a>

## Electra::FAdaptiveStreamingPlayer::RequestNewPeriodStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2176 · prototype

```
void Electra::FAdaptiveStreamingPlayer::RequestNewPeriodStreams(EStreamType InType,FPendingSegmentRequest & InOutCurrentRequest)
```

[Разбор связанной реализации](symbols-0444.md#sym-443282)

<a id="sym-443935"></a>

## Electra::FAdaptiveStreamingPlayer::UpdatePeriodStreamBufferSourceInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2177 · prototype

```
void Electra::FAdaptiveStreamingPlayer::UpdatePeriodStreamBufferSourceInfo(TSharedPtrTS<IManifest::IPlayPeriod> InForPeriod,EStreamType InStreamType,TSharedPtrTS<FBufferSourceInfo> InBufferSourceInfo)
```

[Разбор связанной реализации](symbols-0444.md#sym-443295)

<a id="sym-443936"></a>

## Electra::FAdaptiveStreamingPlayer::GetStreamBufferInfoAtTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2178 · prototype

```
TSharedPtrTS<FBufferSourceInfo> Electra::FAdaptiveStreamingPlayer::GetStreamBufferInfoAtTime(bool & bOutHavePeriods,bool & bOutFoundTime,EStreamType InStreamType,const FTimeValue & InAtTime) const
```

[Разбор связанной реализации](symbols-0444.md#sym-443297)

<a id="sym-443937"></a>

## Electra::FAdaptiveStreamingPlayer::AUAllocate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2182 · prototype

```
void * Electra::FAdaptiveStreamingPlayer::AUAllocate(IAccessUnitMemoryProvider::EDataType type,SIZE_T size,SIZE_T alignment)
```

[Разбор связанной реализации](symbols-0444.md#sym-443546)

Комментарий исходника

```
AU memory / generic stream reader memory
```

<a id="sym-443938"></a>

## Electra::FAdaptiveStreamingPlayer::AUDeallocate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2183 · prototype

```
void Electra::FAdaptiveStreamingPlayer::AUDeallocate(IAccessUnitMemoryProvider::EDataType type,void * pAddr)
```

[Разбор связанной реализации](symbols-0444.md#sym-443547)

<a id="sym-443939"></a>

## Electra::FAdaptiveStreamingPlayer::OnFragmentOpen

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2186 · prototype

```
void Electra::FAdaptiveStreamingPlayer::OnFragmentOpen(TSharedPtrTS<IStreamSegment> pRequest)
```

[Разбор связанной реализации](symbols-0444.md#sym-443258)

Комментарий исходника

```
Stream reader events
```

<a id="sym-443940"></a>

## Electra::FAdaptiveStreamingPlayer::OnFragmentAccessUnitReceived

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2187 · prototype

```
bool Electra::FAdaptiveStreamingPlayer::OnFragmentAccessUnitReceived(FAccessUnit * pAccessUnit)
```

[Разбор связанной реализации](symbols-0444.md#sym-443259)

<a id="sym-443941"></a>

## Electra::FAdaptiveStreamingPlayer::OnFragmentReachedEOS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2188 · prototype

```
void Electra::FAdaptiveStreamingPlayer::OnFragmentReachedEOS(EStreamType InStreamType,TSharedPtr<const FBufferSourceInfo,ESPMode::ThreadSafe> InStreamSourceInfo)
```

[Разбор связанной реализации](symbols-0444.md#sym-443260)

<a id="sym-443942"></a>

## Electra::FAdaptiveStreamingPlayer::OnFragmentClose

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2189 · prototype

```
void Electra::FAdaptiveStreamingPlayer::OnFragmentClose(TSharedPtrTS<IStreamSegment> pRequest)
```

[Разбор связанной реализации](symbols-0444.md#sym-443261)

<a id="sym-443943"></a>

## Electra::FAdaptiveStreamingPlayer::Deprecate_InternalInitializeDecoderLimits

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2191 · prototype

```
void Electra::FAdaptiveStreamingPlayer::Deprecate_InternalInitializeDecoderLimits()
```

[Разбор связанной реализации](symbols-0444.md#sym-443565)

<a id="sym-443944"></a>

## Electra::FAdaptiveStreamingPlayer::Deprecate_InternalStreamAllowedAsPerLimits

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2192 · prototype

```
bool Electra::FAdaptiveStreamingPlayer::Deprecate_InternalStreamAllowedAsPerLimits(const FStreamCodecInformation & InStreamCodecInfo) const
```

[Разбор связанной реализации](symbols-0444.md#sym-443566)

<a id="sym-443945"></a>

## Electra::FAdaptiveStreamingPlayer::InternalInitialize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2194 · prototype

```
void Electra::FAdaptiveStreamingPlayer::InternalInitialize()
```

[Разбор связанной реализации](symbols-0444.md#sym-443310)

<a id="sym-443946"></a>

## Electra::FAdaptiveStreamingPlayer::InternalHandleOnce

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2195 · prototype

```
void Electra::FAdaptiveStreamingPlayer::InternalHandleOnce()
```

[Разбор связанной реализации](symbols-0444.md#sym-443262)

<a id="sym-443947"></a>

## Electra::FAdaptiveStreamingPlayer::InternalHandleThreadMessages

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2196 · prototype

```
bool Electra::FAdaptiveStreamingPlayer::InternalHandleThreadMessages()
```

[Разбор связанной реализации](symbols-0444.md#sym-443263)

<a id="sym-443948"></a>

## Electra::FAdaptiveStreamingPlayer::InternalHandleManifestReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2197 · prototype

```
void Electra::FAdaptiveStreamingPlayer::InternalHandleManifestReader()
```

[Разбор связанной реализации](symbols-0445.md#sym-444009)

<a id="sym-443949"></a>

## Electra::FAdaptiveStreamingPlayer::InternalHandlePendingStartRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2198 · prototype

```
void Electra::FAdaptiveStreamingPlayer::InternalHandlePendingStartRequest(const FTimeValue & CurrentTime)
```

[Разбор связанной реализации](symbols-0444.md#sym-443278)

<a id="sym-443950"></a>

## Electra::FAdaptiveStreamingPlayer::InternalHandlePendingFirstSegmentRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2199 · prototype

```
void Electra::FAdaptiveStreamingPlayer::InternalHandlePendingFirstSegmentRequest(const FTimeValue & CurrentTime)
```

[Разбор связанной реализации](symbols-0444.md#sym-443279)

<a id="sym-443951"></a>

## Electra::FAdaptiveStreamingPlayer::InternalHandleCompletedSegmentRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2200 · prototype

```
void Electra::FAdaptiveStreamingPlayer::InternalHandleCompletedSegmentRequests(const FTimeValue & CurrentTime)
```

[Разбор связанной реализации](symbols-0444.md#sym-443280)

<a id="sym-443952"></a>

## Electra::FAdaptiveStreamingPlayer::InternalHandleSegmentTrackChanges

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2201 · prototype

```
void Electra::FAdaptiveStreamingPlayer::InternalHandleSegmentTrackChanges(const FTimeValue & CurrentTime)
```

[Разбор связанной реализации](symbols-0444.md#sym-443289)

<a id="sym-443953"></a>

## Electra::FAdaptiveStreamingPlayer::InternalStartoverAtCurrentPosition

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2202 · prototype

```
void Electra::FAdaptiveStreamingPlayer::InternalStartoverAtCurrentPosition()
```

[Разбор связанной реализации](symbols-0444.md#sym-443287)

<a id="sym-443954"></a>

## Electra::FAdaptiveStreamingPlayer::InternalStartoverAtLiveEdge

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2203 · prototype

```
void Electra::FAdaptiveStreamingPlayer::InternalStartoverAtLiveEdge()
```

[Разбор связанной реализации](symbols-0444.md#sym-443288)

<a id="sym-443955"></a>

## Electra::FAdaptiveStreamingPlayer::UpdateDiagnostics

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2205 · prototype

```
void Electra::FAdaptiveStreamingPlayer::UpdateDiagnostics()
```

[Разбор связанной реализации](symbols-0444.md#sym-443182)

<a id="sym-443956"></a>

## Electra::FAdaptiveStreamingPlayer::UpdateFrameStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2206 · prototype

```
void Electra::FAdaptiveStreamingPlayer::UpdateFrameStats(bool bFinal)
```

[Разбор связанной реализации](symbols-0444.md#sym-443183)

<a id="sym-443957"></a>

## Electra::FAdaptiveStreamingPlayer::HandleNewBufferedData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2207 · prototype

```
void Electra::FAdaptiveStreamingPlayer::HandleNewBufferedData()
```

[Разбор связанной реализации](symbols-0444.md#sym-443275)

<a id="sym-443958"></a>

## Electra::FAdaptiveStreamingPlayer::HandleNewOutputData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2208 · prototype

```
void Electra::FAdaptiveStreamingPlayer::HandleNewOutputData()
```

[Разбор связанной реализации](symbols-0444.md#sym-443277)

<a id="sym-443959"></a>

## Electra::FAdaptiveStreamingPlayer::HandleSessionMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2209 · prototype

```
void Electra::FAdaptiveStreamingPlayer::HandleSessionMessage(TSharedPtrTS<IPlayerMessage> SessionMessage)
```

[Разбор связанной реализации](symbols-0444.md#sym-443269)

<a id="sym-443960"></a>

## Electra::FAdaptiveStreamingPlayer::HandlePlayStateChanges

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2210 · prototype

```
void Electra::FAdaptiveStreamingPlayer::HandlePlayStateChanges()
```

[Разбор связанной реализации](symbols-0444.md#sym-443265)

<a id="sym-443961"></a>

## Electra::FAdaptiveStreamingPlayer::HandleSeeking

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2211 · prototype

```
void Electra::FAdaptiveStreamingPlayer::HandleSeeking()
```

[Разбор связанной реализации](symbols-0444.md#sym-443266)

<a id="sym-443962"></a>

## Electra::FAdaptiveStreamingPlayer::HandlePendingMediaSegmentRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2212 · prototype

```
void Electra::FAdaptiveStreamingPlayer::HandlePendingMediaSegmentRequests()
```

[Разбор связанной реализации](symbols-0444.md#sym-443284)

<a id="sym-443963"></a>

## Electra::FAdaptiveStreamingPlayer::CancelPendingMediaSegmentRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2213 · prototype

```
void Electra::FAdaptiveStreamingPlayer::CancelPendingMediaSegmentRequests(EStreamType StreamType)
```

[Разбор связанной реализации](symbols-0444.md#sym-443285)

<a id="sym-443964"></a>

## Electra::FAdaptiveStreamingPlayer::HandleDeselectedBuffers

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2214 · prototype

```
void Electra::FAdaptiveStreamingPlayer::HandleDeselectedBuffers()
```

[Разбор связанной реализации](symbols-0444.md#sym-443276)

<a id="sym-443965"></a>

## Electra::FAdaptiveStreamingPlayer::HandleDecoderChanges

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2215 · prototype

```
void Electra::FAdaptiveStreamingPlayer::HandleDecoderChanges()
```

[Разбор связанной реализации](symbols-0444.md#sym-443556)

<a id="sym-443966"></a>

## Electra::FAdaptiveStreamingPlayer::HandleSubtitleDecoder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2216 · prototype

```
void Electra::FAdaptiveStreamingPlayer::HandleSubtitleDecoder()
```

[Разбор связанной реализации](symbols-0444.md#sym-443557)

<a id="sym-443967"></a>

## Electra::FAdaptiveStreamingPlayer::HandleMetadataChanges

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2217 · prototype

```
void Electra::FAdaptiveStreamingPlayer::HandleMetadataChanges()
```

[Разбор связанной реализации](symbols-0444.md#sym-443267)

<a id="sym-443968"></a>

## Electra::FAdaptiveStreamingPlayer::HandleAEMSEvents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2218 · prototype

```
void Electra::FAdaptiveStreamingPlayer::HandleAEMSEvents()
```

[Разбор связанной реализации](symbols-0444.md#sym-443268)

<a id="sym-443969"></a>

## Electra::FAdaptiveStreamingPlayer::CheckForStreamEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2220 · prototype

```
void Electra::FAdaptiveStreamingPlayer::CheckForStreamEnd()
```

[Разбор связанной реализации](symbols-0444.md#sym-443304)

<a id="sym-443970"></a>

## Electra::FAdaptiveStreamingPlayer::CheckForErrors

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2222 · prototype

```
void Electra::FAdaptiveStreamingPlayer::CheckForErrors()
```

[Разбор связанной реализации](symbols-0444.md#sym-443301)

<a id="sym-443971"></a>

## Electra::FAdaptiveStreamingPlayer::CalculateCurrentLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2224 · prototype

```
FTimeValue Electra::FAdaptiveStreamingPlayer::CalculateCurrentLiveLatency(bool bViaLatencyElement)
```

[Разбор связанной реализации](symbols-0444.md#sym-443270)

<a id="sym-443972"></a>

## Electra::FAdaptiveStreamingPlayer::GetMinBufferTimeBeforePlayback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2225 · prototype

```
double Electra::FAdaptiveStreamingPlayer::GetMinBufferTimeBeforePlayback()
```

[Разбор связанной реализации](symbols-0444.md#sym-443271)

<a id="sym-443973"></a>

## Electra::FAdaptiveStreamingPlayer::HaveEnoughBufferedDataToStartPlayback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2226 · prototype

```
bool Electra::FAdaptiveStreamingPlayer::HaveEnoughBufferedDataToStartPlayback()
```

[Разбор связанной реализации](symbols-0444.md#sym-443273)

<a id="sym-443974"></a>

## Electra::FAdaptiveStreamingPlayer::PrepareForPrerolling

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2227 · prototype

```
void Electra::FAdaptiveStreamingPlayer::PrepareForPrerolling()
```

[Разбор связанной реализации](symbols-0444.md#sym-443274)

<a id="sym-443975"></a>

## Electra::FAdaptiveStreamingPlayer::SetPlaystartOptions

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2229 · prototype

```
void Electra::FAdaptiveStreamingPlayer::SetPlaystartOptions(FPlayStartOptions & OutOptions)
```

[Разбор связанной реализации](symbols-0444.md#sym-443298)

<a id="sym-443976"></a>

## Electra::FAdaptiveStreamingPlayer::ClampStartRequestTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2230 · prototype

```
void Electra::FAdaptiveStreamingPlayer::ClampStartRequestTime(FTimeValue & InOutTimeToClamp)
```

[Разбор связанной реализации](symbols-0444.md#sym-443299)

<a id="sym-443977"></a>

## Electra::FAdaptiveStreamingPlayer::ClampTimeToCurrentRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2231 · prototype

```
FTimeValue Electra::FAdaptiveStreamingPlayer::ClampTimeToCurrentRange(const FTimeValue & InTime,bool bClampToStart,bool bClampToEnd)
```

[Разбор связанной реализации](symbols-0444.md#sym-443300)

<a id="sym-443978"></a>

## Electra::FAdaptiveStreamingPlayer::GetStreamBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2233 · function

```
TSharedPtrTS<FMultiTrackAccessUnitBuffer> Electra::FAdaptiveStreamingPlayer::GetStreamBuffer(EStreamType InStreamType,const TSharedPtrTS<FStreamDataBuffers> & InFromStreamBuffers)
```

AST · строки 2233–2251

```
2235 Если (InFromStreamBuffers.IsValid())
2237   Если (InStreamType == EStreamType::Video)
2239     Возвращает InFromStreamBuffers->VidBuffer
2241   Иначе
2241     Если (InStreamType == EStreamType::Audio)
2243       Возвращает InFromStreamBuffers->AudBuffer
2245     Иначе
2245       Если (InStreamType == EStreamType::Subtitle)
2247         Возвращает InFromStreamBuffers->TxtBuffer
2250 Возвращает TSharedPtrTS<FMultiTrackAccessUnitBuffer>()
```

<a id="sym-443979"></a>

## Electra::FAdaptiveStreamingPlayer::GetCurrentOutputStreamBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2253 · function

```
TSharedPtrTS<FMultiTrackAccessUnitBuffer> Electra::FAdaptiveStreamingPlayer::GetCurrentOutputStreamBuffer(EStreamType InStreamType)
```

AST · строки 2253–2257

```
2255 Объявляет — FScopeLock lock(&DataBuffersCriticalSection);
2256 Возвращает GetStreamBuffer(InStreamType, ActiveDataOutputBuffers)
```

<a id="sym-443980"></a>

## Electra::FAdaptiveStreamingPlayer::GetCurrentReceiveStreamBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2259 · function

```
TSharedPtrTS<FMultiTrackAccessUnitBuffer> Electra::FAdaptiveStreamingPlayer::GetCurrentReceiveStreamBuffer(EStreamType InStreamType)
```

AST · строки 2259–2263

```
2261 Объявляет — FScopeLock lock(&DataBuffersCriticalSection);
2262 Возвращает GetStreamBuffer(InStreamType, CurrentDataReceiveBuffers)
```

<a id="sym-443981"></a>

## Electra::FAdaptiveStreamingPlayer::IsExpectedToStreamNow

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2265 · prototype

```
bool Electra::FAdaptiveStreamingPlayer::IsExpectedToStreamNow(EStreamType InType)
```

[Разбор связанной реализации](symbols-0444.md#sym-443272)

<a id="sym-443982"></a>

## Electra::FAdaptiveStreamingPlayer::IsSeamlessBufferSwitchPossible

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2267 · prototype

```
bool Electra::FAdaptiveStreamingPlayer::IsSeamlessBufferSwitchPossible(EStreamType InStreamType,const TSharedPtrTS<FStreamDataBuffers> & InFromStreamBuffers)
```

[Разбор связанной реализации](symbols-0444.md#sym-443564)

<a id="sym-443983"></a>

## Electra::FAdaptiveStreamingPlayer::GetStreamBufferUtilization

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2269 · prototype

```
void Electra::FAdaptiveStreamingPlayer::GetStreamBufferUtilization(FAccessUnitBufferInfo & OutInfo,EStreamType BufferType)
```

[Разбор связанной реализации](symbols-0444.md#sym-443181)

<a id="sym-443984"></a>

## Electra::FAdaptiveStreamingPlayer::GetStreamBufferUtilization

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2270 · prototype

```
void Electra::FAdaptiveStreamingPlayer::GetStreamBufferUtilization(FAccessUnitBufferInfo & OutInfo,const FAccessUnit * InForThis)
```

[Разбор связанной реализации](symbols-0444.md#sym-443180)

<a id="sym-443985"></a>

## Electra::FAdaptiveStreamingPlayer::FeedDecoder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2272 · prototype

```
void Electra::FAdaptiveStreamingPlayer::FeedDecoder(EStreamType Type,IAccessUnitBufferInterface * Decoder,bool bHandleUnderrun)
```

[Разбор связанной реализации](symbols-0444.md#sym-443562)

<a id="sym-443986"></a>

## Electra::FAdaptiveStreamingPlayer::ClearAllDecoderEODs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2273 · prototype

```
void Electra::FAdaptiveStreamingPlayer::ClearAllDecoderEODs()
```

[Разбор связанной реализации](symbols-0444.md#sym-443563)

<a id="sym-443987"></a>

## Electra::FAdaptiveStreamingPlayer::InternalStartAt

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2275 · prototype

```
void Electra::FAdaptiveStreamingPlayer::InternalStartAt(const FSeekParam & NewPosition,const FTimeRange * InTimeRange)
```

[Разбор связанной реализации](symbols-0444.md#sym-443305)

<a id="sym-443988"></a>

## Electra::FAdaptiveStreamingPlayer::InternalPause

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2276 · prototype

```
void Electra::FAdaptiveStreamingPlayer::InternalPause()
```

[Разбор связанной реализации](symbols-0444.md#sym-443307)

<a id="sym-443989"></a>

## Electra::FAdaptiveStreamingPlayer::InternalResume

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2277 · prototype

```
void Electra::FAdaptiveStreamingPlayer::InternalResume()
```

[Разбор связанной реализации](symbols-0444.md#sym-443308)

<a id="sym-443990"></a>

## Electra::FAdaptiveStreamingPlayer::InternalRebuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2278 · prototype

```
void Electra::FAdaptiveStreamingPlayer::InternalRebuffer()
```

[Разбор связанной реализации](symbols-0444.md#sym-443315)

<a id="sym-443991"></a>

## Electra::FAdaptiveStreamingPlayer::InternalStop

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2279 · prototype

```
void Electra::FAdaptiveStreamingPlayer::InternalStop(bool bHoldCurrentFrame)
```

[Разбор связанной реализации](symbols-0444.md#sym-443309)

<a id="sym-443992"></a>

## Electra::FAdaptiveStreamingPlayer::InternalClose

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2280 · prototype

```
void Electra::FAdaptiveStreamingPlayer::InternalClose()
```

[Разбор связанной реализации](symbols-0444.md#sym-443313)

<a id="sym-443993"></a>

## Electra::FAdaptiveStreamingPlayer::InternalHandlePendingLoopRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2281 · prototype

```
void Electra::FAdaptiveStreamingPlayer::InternalHandlePendingLoopRequest()
```

[Разбор связанной реализации](symbols-0444.md#sym-443314)

<a id="sym-443994"></a>

## Electra::FAdaptiveStreamingPlayer::InternalSetPlaybackEnded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2282 · prototype

```
void Electra::FAdaptiveStreamingPlayer::InternalSetPlaybackEnded()
```

[Разбор связанной реализации](symbols-0444.md#sym-443306)

<a id="sym-443995"></a>

## Electra::FAdaptiveStreamingPlayer::InternalDeselectStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2283 · prototype

```
void Electra::FAdaptiveStreamingPlayer::InternalDeselectStream(EStreamType StreamType)
```

[Разбор связанной реализации](symbols-0444.md#sym-443286)

<a id="sym-443996"></a>

## Electra::FAdaptiveStreamingPlayer::DispatchEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2285 · prototype

```
void Electra::FAdaptiveStreamingPlayer::DispatchEvent(TSharedPtrTS<FMetricEvent> Event)
```

[Разбор связанной реализации](symbols-0444.md#sym-443192)

<a id="sym-443997"></a>

## Electra::FAdaptiveStreamingPlayer::DispatchBufferingEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2286 · prototype

```
void Electra::FAdaptiveStreamingPlayer::DispatchBufferingEvent(bool bBegin,EPlayerState Reason)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2524](symbols-0444.md#sym-443277) · [строка 3118](symbols-0444.md#sym-443279) · [строка 4902](symbols-0444.md#sym-443315)

<a id="sym-443998"></a>

## Electra::FAdaptiveStreamingPlayer::DispatchBufferUtilizationEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2287 · prototype

```
void Electra::FAdaptiveStreamingPlayer::DispatchBufferUtilizationEvent(EStreamType BufferType)
```

[Разбор связанной реализации](symbols-0444.md#sym-443568)

<a id="sym-443999"></a>

## Electra::FAdaptiveStreamingPlayer::UpdateDataAvailabilityState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2289 · prototype

```
void Electra::FAdaptiveStreamingPlayer::UpdateDataAvailabilityState(Metrics::FDataAvailabilityChange & DataAvailabilityState,Metrics::FDataAvailabilityChange::EAvailability NewAvailability)
```

[Разбор связанной реализации](symbols-0444.md#sym-443302)

<a id="sym-444000"></a>

## Electra::FAdaptiveStreamingPlayer::StartRendering

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/AdaptiveStreamingPlayerInternal.h, строка 2291 · prototype

```
void Electra::FAdaptiveStreamingPlayer::StartRendering()
```

[Разбор связанной реализации](symbols-0444.md#sym-443233)


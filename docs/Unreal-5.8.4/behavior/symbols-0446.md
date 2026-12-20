# Записи 445001–446000

[По модулям](README.md) · [Предыдущий том](symbols-0445.md) · [Следующий том](symbols-0447.md)

<a id="sym-445001"></a>

## Electra::FDASHPlayPeriod::SelectStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 176 · prototype

```
void Electra::FDASHPlayPeriod::SelectStream(const FString & AdaptationSetID,const FString & RepresentationID,int32 QualityIndex,int32 MaxQualityIndex)
```

[Разбор связанной реализации](symbols-0446.md#sym-445080)

<a id="sym-445002"></a>

## Electra::FDASHPlayPeriod::TriggerInitSegmentPreload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 177 · prototype

```
void Electra::FDASHPlayPeriod::TriggerInitSegmentPreload(const TArray<FInitSegmentPreload> & InitSegmentsToPreload)
```

[Разбор связанной реализации](symbols-0446.md#sym-445081)

<a id="sym-445003"></a>

## Electra::FDASHPlayPeriod::GetStartingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 178 · prototype

```
IManifest::FResult Electra::FDASHPlayPeriod::GetStartingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & StartPosition,IManifest::ESearchType SearchType)
```

[Разбор связанной реализации](symbols-0446.md#sym-445083)

<a id="sym-445004"></a>

## Electra::FDASHPlayPeriod::GetContinuationSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 179 · prototype

```
IManifest::FResult Electra::FDASHPlayPeriod::GetContinuationSegment(TSharedPtrTS<IStreamSegment> & OutSegment,EStreamType StreamType,const FPlayerSequenceState & SequenceState,const FPlayStartPosition & StartPosition,IManifest::ESearchType SearchType)
```

[Разбор связанной реализации](symbols-0446.md#sym-445084)

<a id="sym-445005"></a>

## Electra::FDASHPlayPeriod::GetLoopingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 180 · prototype

```
IManifest::FResult Electra::FDASHPlayPeriod::GetLoopingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & SequenceState,const FPlayStartPosition & StartPosition,IManifest::ESearchType SearchType)
```

[Разбор связанной реализации](symbols-0446.md#sym-445088)

<a id="sym-445006"></a>

## Electra::FDASHPlayPeriod::GetNextSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 181 · prototype

```
IManifest::FResult Electra::FDASHPlayPeriod::GetNextSegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options)
```

[Разбор связанной реализации](symbols-0446.md#sym-445086)

<a id="sym-445007"></a>

## Electra::FDASHPlayPeriod::GetRetrySegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 182 · prototype

```
IManifest::FResult Electra::FDASHPlayPeriod::GetRetrySegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options,bool bReplaceWithFillerData)
```

[Разбор связанной реализации](symbols-0446.md#sym-445087)

<a id="sym-445008"></a>

## Electra::FDASHPlayPeriod::IncreaseSegmentFetchDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 183 · prototype

```
void Electra::FDASHPlayPeriod::IncreaseSegmentFetchDelay(const FTimeValue & IncreaseAmount)
```

[Разбор связанной реализации](symbols-0446.md#sym-445089)

<a id="sym-445009"></a>

## Electra::FDASHPlayPeriod::GetAverageSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 184 · prototype

```
void Electra::FDASHPlayPeriod::GetAverageSegmentDuration(FTimeValue & OutAverageSegmentDuration,const FString & AdaptationSetID,const FString & RepresentationID)
```

[Разбор связанной реализации](symbols-0446.md#sym-445090)

<a id="sym-445010"></a>

## Electra::FDASHPlayPeriod::ELECTRA_IMPL_DEFAULT_ERROR_METHODS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 187 · prototype

```
Electra::FDASHPlayPeriod::ELECTRA_IMPL_DEFAULT_ERROR_METHODS(DASHManifest)
```

[Одноимённые определения макроса](macros.md#macro-502)

<a id="sym-445011"></a>

## Electra::FDASHPlayPeriod::FInitSegmentInfo::FAcceptBoxes::~FAcceptBoxes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 208 · prototype

```
Electra::FDASHPlayPeriod::FInitSegmentInfo::FAcceptBoxes::~FAcceptBoxes()
```

Явное объявление · строки 208–208

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-445012"></a>

## Electra::FDASHPlayPeriod::FInitSegmentInfo::FAcceptBoxes::OnFoundBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 209 · function

```
IParserISO14496_12::IBoxCallback::EParseContinuation Electra::FDASHPlayPeriod::FInitSegmentInfo::FAcceptBoxes::OnFoundBox(IParserISO14496_12::FBoxType Box,int64 BoxSizeInBytes,int64 FileDataOffset,int64 BoxDataOffset)
```

AST · строки 209–210

```
210 Возвращает IParserISO14496_12::IBoxCallback::EParseContinuation::Continue
```

<a id="sym-445013"></a>

## Electra::FDASHPlayPeriod::FInitSegmentInfo::FAcceptBoxes::OnEndOfBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 211 · function

```
IParserISO14496_12::IBoxCallback::EParseContinuation Electra::FDASHPlayPeriod::FInitSegmentInfo::FAcceptBoxes::OnEndOfBox(IParserISO14496_12::FBoxType Box,int64 BoxSizeInBytes,int64 FileDataOffset,int64 BoxDataOffset)
```

AST · строки 211–212

```
212 Возвращает IParserISO14496_12::IBoxCallback::EParseContinuation::Continue
```

<a id="sym-445014"></a>

## Electra::FDASHPlayPeriod::GetCurrentManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 216 · prototype

```
TSharedPtrTS<FManifestDASHInternal> Electra::FDASHPlayPeriod::GetCurrentManifest() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445064)

<a id="sym-445015"></a>

## Electra::FDASHPlayPeriod::GetRepresentationFromAdaptationByMaxBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 218 · prototype

```
TSharedPtrTS<IPlaybackAssetRepresentation> Electra::FDASHPlayPeriod::GetRepresentationFromAdaptationByMaxBandwidth(TWeakPtrTS<IPlaybackAssetAdaptationSet> InAdaptationSet,int32 NotExceedingBandwidth)
```

[Разбор связанной реализации](symbols-0446.md#sym-445091)

<a id="sym-445016"></a>

## Electra::FDASHPlayPeriod::GetRepresentationFromAdaptationByPriorityAndMaxBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 219 · prototype

```
TSharedPtrTS<IPlaybackAssetRepresentation> Electra::FDASHPlayPeriod::GetRepresentationFromAdaptationByPriorityAndMaxBandwidth(TWeakPtrTS<IPlaybackAssetAdaptationSet> InAdaptationSet,int32 NotExceedingBandwidth,EStreamType StreamType)
```

[Разбор связанной реализации](symbols-0446.md#sym-445092)

<a id="sym-445017"></a>

## Electra::FDASHPlayPeriod::GetRepresentationInitSegmentsFromAdaptation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 221 · prototype

```
void Electra::FDASHPlayPeriod::GetRepresentationInitSegmentsFromAdaptation(TArray<FInitSegmentInfo> & OutInitSegInfos,TWeakPtrTS<IPlaybackAssetAdaptationSet> InAdaptationSet)
```

[Разбор связанной реализации](symbols-0446.md#sym-445094)

<a id="sym-445018"></a>

## Electra::FDASHPlayPeriod::MergeRepresentationInitSegments

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 222 · prototype

```
void Electra::FDASHPlayPeriod::MergeRepresentationInitSegments(TArray<FInitSegmentInfo> & InOutInitSegInfos,const TArray<FInitSegmentInfo> & NewInitSegInfos)
```

[Разбор связанной реализации](symbols-0446.md#sym-445095)

<a id="sym-445019"></a>

## Electra::FDASHPlayPeriod::HandleRepresentationInitSegmentLoading

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 223 · prototype

```
void Electra::FDASHPlayPeriod::HandleRepresentationInitSegmentLoading(const TArray<FInitSegmentPreload> & InitSegmentsToPreload)
```

[Разбор связанной реализации](symbols-0446.md#sym-445097)

<a id="sym-445020"></a>

## Electra::FDASHPlayPeriod::InitSegmentMP4DownloadComplete

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 224 · prototype

```
void Electra::FDASHPlayPeriod::InitSegmentMP4DownloadComplete(TSharedPtrTS<FMPDLoadRequestDASH> LoadRequest,bool bSuccess)
```

[Разбор связанной реализации](symbols-0446.md#sym-445099)

<a id="sym-445021"></a>

## Electra::FDASHPlayPeriod::InitSegmentMKVDownloadComplete

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 225 · prototype

```
void Electra::FDASHPlayPeriod::InitSegmentMKVDownloadComplete(TSharedPtrTS<FMPDLoadRequestDASH> LoadRequest,bool bSuccess)
```

[Разбор связанной реализации](symbols-0446.md#sym-445100)

<a id="sym-445022"></a>

## Electra::FDASHPlayPeriod::GetNextOrRetrySegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 234 · prototype

```
IManifest::FResult Electra::FDASHPlayPeriod::GetNextOrRetrySegment(TSharedPtrTS<IStreamSegment> & OutSegment,bool & OutWaitForRemoteElement,TSharedPtrTS<const IStreamSegment> InCurrentSegment,ENextSegType InNextType,const FPlayStartOptions & Options)
```

[Разбор связанной реализации](symbols-0446.md#sym-445085)

<a id="sym-445023"></a>

## Electra::FDASHPlayPeriod::PrepareDRM

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 236 · prototype

```
bool Electra::FDASHPlayPeriod::PrepareDRM(const TArray<FManifestDASHInternal::FAdaptationSet::FContentProtection> & InContentProtections)
```

[Разбор связанной реализации](symbols-0446.md#sym-445078)

<a id="sym-445024"></a>

## Electra::FDASHPlayPeriod::SetupCommonSegmentRequestInfos

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 238 · prototype

```
void Electra::FDASHPlayPeriod::SetupCommonSegmentRequestInfos(TSharedPtrTS<FStreamSegmentRequestCommon> & InOutSegmentRequest)
```

[Разбор связанной реализации](symbols-0446.md#sym-445082)

<a id="sym-445025"></a>

## Electra::FDASHPlayPeriod::PrioritizeSelection

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 240 · prototype

```
void Electra::FDASHPlayPeriod::PrioritizeSelection(TArray<FPrioritizedSelection> & Selection,EStreamType StreamType,bool bAdaptationSetLevel,bool bSortByBitrateDescending)
```

[Разбор связанной реализации](symbols-0446.md#sym-445067)

<a id="sym-445026"></a>

## Electra::FDASHPlayPeriod::SelectAdaptationSetByAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 242 · prototype

```
TSharedPtrTS<FManifestDASHInternal::FAdaptationSet> Electra::FDASHPlayPeriod::SelectAdaptationSetByAttributes(TSharedPtrTS<FBufferSourceInfo> & OutBufferSourceInfo,TSharedPtrTS<FManifestDASHInternal::FPeriod> Period,EStreamType StreamType,const FStreamSelectionAttributes & Attributes)
```

[Разбор связанной реализации](symbols-0446.md#sym-445070)

<a id="sym-445027"></a>

## Electra::FDASHPlayPeriod::FSelectedQualityIndex::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 264 · function

```
void Electra::FDASHPlayPeriod::FSelectedQualityIndex::Reset()
```

AST · строки 264–268

```
266 Записывает в Index значение 0
267 Записывает в MaxIndex значение 0
```

<a id="sym-445028"></a>

## Electra::FManifestDASH::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 289 · function

```
TSharedPtrTS<FManifestDASH> Electra::FManifestDASH::Create(IPlayerSessionServices * SessionServices,TSharedPtrTS<FManifestDASHInternal> Manifest)
```

AST · строки 289–293

```
291 Объявляет — FManifestDASH* m = new FManifestDASH(SessionServices, Manifest);
292 Возвращает MakeShareable<FManifestDASH>(m)
```

<a id="sym-445029"></a>

## Electra::FManifestDASH::FManifestDASH

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 295 · function

```
Electra::FManifestDASH::FManifestDASH(IPlayerSessionServices * InSessionServices,TSharedPtrTS<FManifestDASHInternal> InManifest)
```

AST · строки 295–299

```
296 Инициализирует — : PlayerSessionServices(InSessionServices) , CurrentManifest(InManifest)
298 Пустое тело функции.
```

<a id="sym-445030"></a>

## Electra::FManifestDASH::~FManifestDASH

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 301 · function

```
Electra::FManifestDASH::~FManifestDASH()
```

AST · строки 301–303

```
302 Пустое тело функции.
```

<a id="sym-445031"></a>

## Electra::FManifestDASH::UpdateInternalManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 305 · function

```
void Electra::FManifestDASH::UpdateInternalManifest(TSharedPtrTS<FManifestDASHInternal> UpdatedManifest)
```

Выполняет присваивание CurrentManifest из UpdatedManifest. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 305–308

```
307 Записывает в CurrentManifest значение UpdatedManifest
```

<a id="sym-445032"></a>

## Electra::FManifestDASH::GetMediaFormatType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 310 · function

```
EMediaFormatType Electra::FManifestDASH::GetMediaFormatType() const
```

AST · строки 310–313

```
312 Возвращает EMediaFormatType::DASH
```

<a id="sym-445033"></a>

## Electra::FManifestDASH::ReloadsPlaylistPeriodically

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 315 · function

```
bool Electra::FManifestDASH::ReloadsPlaylistPeriodically() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 315–318

```
317 Возвращает true
```

<a id="sym-445034"></a>

## Electra::FManifestDASH::SupportsMultipleTracksPerKind

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 320 · function

```
bool Electra::FManifestDASH::SupportsMultipleTracksPerKind() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 320–323

```
322 Возвращает true
```

<a id="sym-445035"></a>

## Electra::FManifestDASH::OrderOfTracksCanChangeDynamically

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 325 · function

```
bool Electra::FManifestDASH::OrderOfTracksCanChangeDynamically() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 325–328

```
327 Возвращает true
```

<a id="sym-445036"></a>

## Electra::FManifestDASH::GetPresentationType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 330 · function

```
IManifest::EType Electra::FManifestDASH::GetPresentationType() const
```

AST · строки 330–338

```
332 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest(CurrentManifest);
333 Если (Manifest.IsValid())
335   Возвращает Manifest->GetPresentationType() == FManifestDASHInternal::EPresentationType::Static ? IManifest::EType::OnDemand : IManifest::EType::Live
337 Возвращает IManifest::EType::OnDemand
```

<a id="sym-445037"></a>

## Electra::FManifestDASH::GetReplayType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 340 · function

```
IManifest::EReplayEventType Electra::FManifestDASH::GetReplayType() const
```

AST · строки 340–348

```
342 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest(CurrentManifest);
343 Если (Manifest.IsValid())
345   Возвращает Manifest->IsEpicEvent() ? IManifest::EReplayEventType::IsReplay : IManifest::EReplayEventType::NoReplay
347 Возвращает IManifest::EReplayEventType::NoReplay
```

<a id="sym-445038"></a>

## Electra::FManifestDASH::GetLowLatencyDescriptor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 351 · function

```
TSharedPtrTS<const FLowLatencyDescriptor> Electra::FManifestDASH::GetLowLatencyDescriptor() const
```

AST · строки 351–355

```
353 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest(CurrentManifest);
354 Возвращает Manifest.IsValid() ? Manifest->GetLowLatencyDescriptor() : nullptr
```

<a id="sym-445039"></a>

## Electra::FManifestDASH::CalculateCurrentLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 357 · function

```
FTimeValue Electra::FManifestDASH::CalculateCurrentLiveLatency(const FTimeValue & InCurrentPlaybackPosition,const FTimeValue & InEncoderLatency,bool bViaLatencyElement) const
```

AST · строки 357–383

```
359 Объявляет — FTimeValue LiveLatency;
360 Если (GetPresentationType() != IManifest::EType::OnDemand)
362   Объявляет — FTimeValue UTCNow = PlayerSessionServices->GetSynchronizedUTCTime()->GetTime();
363   Записывает в LiveLatency значение UTCNow - InCurrentPlaybackPosition
365   Если (bViaLatencyElement)
367     Объявляет — TSharedPtrTS<const FLowLatencyDescriptor> llDesc = GetLowLatencyDescriptor();
368     Если (llDesc.IsValid())
371       Объявляет — TSharedPtrTS<IProducerReferenceTimeInfo> ProdRefTime = GetProducerReferenceTimeInfo(llDesc->Latency.ReferenceID);
372       Если (ProdRefTime.IsValid())
374         Если (InEncoderLatency.IsValid())
376           Обновляет LiveLatency операцией += с InEncoderLatency
382 Возвращает LiveLatency
```

<a id="sym-445040"></a>

## Electra::FManifestDASH::GetAnchorTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 385 · function

```
FTimeValue Electra::FManifestDASH::GetAnchorTime() const
```

AST · строки 385–389

```
387 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest(CurrentManifest);
388 Возвращает Manifest.IsValid() ? Manifest->GetAnchorTime() : FTimeValue()
```

<a id="sym-445041"></a>

## Electra::FManifestDASH::GetTotalTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 391 · function

```
FTimeRange Electra::FManifestDASH::GetTotalTimeRange() const
```

AST · строки 391–395

```
393 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest(CurrentManifest);
394 Возвращает Manifest.IsValid() ? Manifest->GetTotalTimeRange() : FTimeRange()
```

<a id="sym-445042"></a>

## Electra::FManifestDASH::GetSeekableTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 397 · function

```
FTimeRange Electra::FManifestDASH::GetSeekableTimeRange() const
```

AST · строки 397–401

```
399 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest(CurrentManifest);
400 Возвращает Manifest.IsValid() ? Manifest->GetSeekableTimeRange() : FTimeRange()
```

<a id="sym-445043"></a>

## Electra::FManifestDASH::GetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 403 · function

```
FTimeRange Electra::FManifestDASH::GetPlaybackRange(EPlaybackRangeType InRangeType) const
```

AST · строки 403–407

```
405 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest(CurrentManifest);
406 Возвращает Manifest.IsValid() ? Manifest->GetPlayTimesFromURI(InRangeType) : FTimeRange()
```

<a id="sym-445044"></a>

## Electra::FManifestDASH::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 409 · function

```
FTimeValue Electra::FManifestDASH::GetDuration() const
```

AST · строки 409–413

```
411 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest(CurrentManifest);
412 Возвращает Manifest.IsValid() ? Manifest->GetDuration() : FTimeValue()
```

<a id="sym-445045"></a>

## Electra::FManifestDASH::GetDefaultStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 415 · function

```
FTimeValue Electra::FManifestDASH::GetDefaultStartTime() const
```

AST · строки 415–419

```
417 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest(CurrentManifest);
418 Возвращает Manifest.IsValid() ? Manifest->GetDefaultStartTime() : FTimeValue()
```

<a id="sym-445046"></a>

## Electra::FManifestDASH::ClearDefaultStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 421 · function

```
void Electra::FManifestDASH::ClearDefaultStartTime()
```

AST · строки 421–428

```
423 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest(CurrentManifest);
424 Если (Manifest.IsValid())
426   Вызывает Manifest->ClearDefaultStartTime()
```

<a id="sym-445047"></a>

## Electra::FManifestDASH::GetDefaultEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 430 · function

```
FTimeValue Electra::FManifestDASH::GetDefaultEndTime() const
```

AST · строки 430–434

```
432 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest(CurrentManifest);
433 Возвращает Manifest.IsValid() ? Manifest->GetDefaultEndTime() : FTimeValue()
```

<a id="sym-445048"></a>

## Electra::FManifestDASH::ClearDefaultEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 436 · function

```
void Electra::FManifestDASH::ClearDefaultEndTime()
```

AST · строки 436–443

```
438 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest(CurrentManifest);
439 Если (Manifest.IsValid())
441   Вызывает Manifest->ClearDefaultEndTime()
```

<a id="sym-445049"></a>

## Electra::FManifestDASH::GetMinBufferTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 445 · function

```
FTimeValue Electra::FManifestDASH::GetMinBufferTime() const
```

AST · строки 445–454

```
447 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest(CurrentManifest);
448 Если (Manifest.IsValid())
450   Объявляет — TSharedPtrTS<const FDashMPD_MPDType> MPDRoot = Manifest->GetMPDRoot();
451   Возвращает MPDRoot->GetMinBufferTime()
453 Возвращает FTimeValue()
```

<a id="sym-445050"></a>

## Electra::FManifestDASH::GetDesiredLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 456 · function

```
FTimeValue Electra::FManifestDASH::GetDesiredLiveLatency() const
```

AST · строки 456–460

```
458 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest(CurrentManifest);
459 Возвращает Manifest.IsValid() ? Manifest->GetDesiredLiveLatency() : FTimeValue()
```

<a id="sym-445051"></a>

## Electra::FManifestDASH::GetLiveEdgePlayMode

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 462 · function

```
IManifest::ELiveEdgePlayMode Electra::FManifestDASH::GetLiveEdgePlayMode() const
```

AST · строки 462–465

```
464 Возвращает IManifest::ELiveEdgePlayMode::Default
```

<a id="sym-445052"></a>

## Electra::FManifestDASH::GetProducerReferenceTimeInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 468 · function

```
TSharedPtrTS<IProducerReferenceTimeInfo> Electra::FManifestDASH::GetProducerReferenceTimeInfo(int64 ID) const
```

AST · строки 468–472

```
470 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest(CurrentManifest);
471 Возвращает Manifest.IsValid() ? Manifest->GetProducerReferenceTimeElement(ID) : nullptr
```

<a id="sym-445053"></a>

## Electra::FManifestDASH::GetPossiblePlaybackRates

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 474 · function

```
TRangeSet<double> Electra::FManifestDASH::GetPossiblePlaybackRates(EPlayRateType InForType) const
```

AST · строки 474–487

```
476 Объявляет — TRangeSet<double> Ranges;
477 Если (InForType == IManifest::EPlayRateType::UnthinnedRate)
479   Вызывает Ranges.Add(TRange<double>::Inclusive(0.1, 4.0))
481 Иначе
483   Вызывает Ranges.Add(TRange<double>{1.0})
485 Вызывает Ranges.Add(TRange<double>{0.0})
486 Возвращает Ranges
```

<a id="sym-445054"></a>

## Electra::FManifestDASH::GetTrackMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 490 · function

```
void Electra::FManifestDASH::GetTrackMetadata(TArray<FTrackMetadata> & OutMetadata,EStreamType StreamType) const
```

AST · строки 490–500

```
492 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest(CurrentManifest);
493 Если (Manifest.IsValid() && Manifest->GetPeriods().Num())
497   Вызывает Manifest->PreparePeriodAdaptationSets(Manifest->GetPeriods()[0], false)
498   Вызывает Manifest->GetPeriods()[0]->GetMetaData(OutMetadata, StreamType)
```

<a id="sym-445055"></a>

## Electra::FManifestDASH::UpdateRunningMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 501 · function

```
void Electra::FManifestDASH::UpdateRunningMetaData(TSharedPtrTS<FMetadataParser> InUpdatedMetaData)
```

AST · строки 501–504

```
502 Пустое тело функции.
```

<a id="sym-445056"></a>

## Electra::FManifestDASH::UpdateDynamicRefetchCounter

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 506 · function

```
void Electra::FManifestDASH::UpdateDynamicRefetchCounter()
```

AST · строки 506–520

```
508 Операция — ++CurrentPeriodAndAdaptationXLinkResolveID
512 Объявляет — TSharedPtrTS<IPlaylistReader> ManifestReader = PlayerSessionServices->GetManifestReader();
513 Объявляет — IPlaylistReaderDASH* Reader = static_cast<IPlaylistReaderDASH*>(ManifestReader.Get());
514 Если (Reader)
516   Вызывает Reader->SetStreamInbandEventUsage(EStreamType::Video, false)
517   Вызывает Reader->SetStreamInbandEventUsage(EStreamType::Audio, false)
518   Вызывает Reader->SetStreamInbandEventUsage(EStreamType::Subtitle, false)
```

<a id="sym-445057"></a>

## Electra::FManifestDASH::PrepareForLooping

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 522 · function

```
void Electra::FManifestDASH::PrepareForLooping(int32 InNumLoopsToAdd)
```

AST · строки 522–529

```
524 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest = CurrentManifest;
525 Если (Manifest.IsValid() && Manifest->IsEpicEvent())
527   Вызывает Manifest->PrepareEpicEventForLooping(InNumLoopsToAdd)
```

<a id="sym-445058"></a>

## Electra::FManifestDASH::TriggerClockSync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 532 · function

```
void Electra::FManifestDASH::TriggerClockSync(IManifest::EClockSyncType InClockSyncType)
```

AST · строки 532–536

```
534 Объявляет — IPlaylistReaderDASH* Reader = static_cast<IPlaylistReaderDASH*>(PlayerSessionServices->GetManifestReader().Get());
535 Вызывает Reader->RequestClockResync()
```

<a id="sym-445059"></a>

## Electra::FManifestDASH::TriggerPlaylistRefresh

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 538 · function

```
void Electra::FManifestDASH::TriggerPlaylistRefresh()
```

AST · строки 538–547

```
540 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest = CurrentManifest;
542 Если (Manifest.IsValid() && Manifest->AreUpdatesExpected() && (Manifest->GetMinimumUpdatePeriod() == FTimeValue::GetZero() || Manifest->GetMinimumUpdatePeriod() > FTimeValue(10.0)))
544   Объявляет — IPlaylistReaderDASH* Reader = static_cast<IPlaylistReaderDASH*>(PlayerSessionServices->GetManifestReader().Get());
545   Вызывает Reader->RequestMPDUpdate(IPlaylistReaderDASH::EMPDRequestType::GetLatestSegment)
```

<a id="sym-445060"></a>

## Electra::FManifestDASH::ReachedStableBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 549 · function

```
void Electra::FManifestDASH::ReachedStableBuffer()
```

AST · строки 549–556

```
551 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest = CurrentManifest;
552 Если (Manifest.IsValid())
554   Вызывает PlayerSessionServices->GetContentSteeringHandler()->ReachedStableBuffer()
```

<a id="sym-445061"></a>

## Electra::FManifestDASH::CreateStreamReaderHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 559 · function

```
IStreamReader * Electra::FManifestDASH::CreateStreamReaderHandler()
```

AST · строки 559–562

```
561 Возвращает new FStreamSegmentReaderCommon
```

<a id="sym-445062"></a>

## Electra::FManifestDASH::FindPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 564 · function

```
IManifest::FResult Electra::FManifestDASH::FindPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

AST · строки 564–720

```
566 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest(CurrentManifest);
567 Если (!Manifest.IsValid())
569   Возвращает IManifest::FResult(IManifest::FResult::EType::NotLoaded)
572 Объявляет — const TArray<TSharedPtrTS<FManifestDASHInternal::FPeriod>>& Periods = Manifest->GetPeriods();
573 Объявляет — TSharedPtrTS<FManifestDASHInternal::FPeriod> SelectedPeriod;
574 Если (Periods.Num() == 0)
576   Возвращает IManifest::FResult(IManifest::FResult::EType::TryAgainLater).RetryAfterMilliseconds(1000)
579 Объявляет — FTimeValue PlayRangeEnd = StartPosition.Options.PlaybackRange.End;
580 Вызывает check(PlayRangeEnd.IsValid())
582 Объявляет — FTimeValue StartTime = StartPosition.Time;
585 Обновляет StartTime операцией -= с Manifest->GetAnchorTime()
586 Обновляет PlayRangeEnd операцией -= с Manifest->GetAnchorTime()
589 Объявляет — FTimeValue TotalEndTime = Manifest->GetLastPeriodEndTime(true);
590 Обновляет TotalEndTime операцией -= с Manifest->GetAnchorTime()
591 Если (PlayRangeEnd.IsValid() && TotalEndTime.IsValid() && PlayRangeEnd < TotalEndTime)
593   Записывает в TotalEndTime значение PlayRangeEnd
595 Если (StartTime >= TotalEndTime)
597   Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
600 Иначе
600   Если (StartTime < Periods[0]->GetStart())
602     Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Verbose, FString::Printf(TEXT("Start time is before the start of the first period. Using first period!")))
603     Записывает в StartTime значение Periods[0]->GetStart()
607 Цикл — for(int32 nPeriod=0; !SelectedPeriod.IsValid() && nPeriod<Periods.Num(); ++nPeriod)
609   Если (!Periods[nPeriod]->GetIsEarlyPeriod())
611     Объявляет — FTimeValue PeriodStartTime = Periods[nPeriod]->GetStart();
612     Объявляет — FTimeValue PeriodEndTime = Periods[nPeriod]->GetEnd();
614     Если (!PeriodEndTime.IsValid())
616       Вызывает PeriodEndTime.SetToPositiveInfinity()
619     Если (StartTime >= PeriodStartTime && StartTime < PeriodEndTime)
621       Объявляет — FTimeValue DiffToNextPeriod = nPeriod + 1 < Periods.Num() && !Periods[nPeriod+1]->GetIsEarlyPeriod() ? Periods[nPeriod + 1]->GetStart() - StartTime : FTimeValue::GetPositiveInfinity();
622       Если (!DiffToNextPeriod.IsValid())
624         Записывает в DiffToNextPeriod значение FTimeValue::GetPositiveInfinity()
626       Объявляет — FTimeValue DiffToStart = StartTime - PeriodStartTime;
627       Выбор ветви — switch(SearchType)
629         Ветка ESearchType::Closest
633           Записывает в SelectedPeriod значение Periods[nPeriod]
634           Выходит из ближайшего цикла или switch — break;
636         Ветка ESearchType::Before
637         Ветка ESearchType::Same
638         Ветка ESearchType::After
641           Записывает в SelectedPeriod значение Periods[nPeriod]
642           Выходит из ближайшего цикла или switch — break;
644         Ветка ESearchType::StrictlyAfter
646           Если (!DiffToNextPeriod.IsInfinity())
648             Записывает в SelectedPeriod значение Periods[nPeriod + 1]
650           Выходит из ближайшего цикла или switch — break;
652         Ветка ESearchType::StrictlyBefore
654           Если (nPeriod)
656             Записывает в SelectedPeriod значение Periods[nPeriod - 1]
658           Выходит из ближайшего цикла или switch — break;
662       Выходит из ближайшего цикла или switch — break;
667 Если (SelectedPeriod.IsValid())
670   Если (TotalEndTime.IsValid() && TotalEndTime <= SelectedPeriod->GetStart())
672     Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
676   Если (Manifest->IsDynamicEpicEvent())
678     Объявляет — FTimeValue Now = PlayerSessionServices->GetSynchronizedUTCTime()->GetTime();
679     Объявляет — FTimeValue End = Manifest->GetLastPeriodEndTime(true);
680     Если (Now >= End)
682       Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
687   Объявляет — TSharedPtrTS<FDashMPD_PeriodType> MPDPeriod = SelectedPeriod->GetMPDPeriod();
688   Если (MPDPeriod.IsValid())
691     Если (MPDPeriod->GetXLink().IsSet())
694       Если (MPDPeriod->GetXLink().LastResolveID < CurrentPeriodAndAdaptationXLinkResolveID && !MPDPeriod->GetXLink().LoadRequest.IsValid())
697         Вызывает check(!"TODO")
698         Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Triggering period xlink resolve")))
699         Возвращает IManifest::FResult(IManifest::FResult::EType::TryAgainLater).RetryAfterMilliseconds(100)
703     Объявляет — TSharedPtrTS<FDASHPlayPeriod> PlayPeriod = MakeSharedTS<FDASHPlayPeriod>(PlayerSessionServices, SelectedPeriod->GetUniqueIdentifier());
704     Записывает в OutPlayPeriod значение PlayPeriod
705     Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
707   Иначе
711     Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Verbose, FString::Printf(TEXT("Original MPD period not available, trying again.")))
712     Возвращает IManifest::FResult(IManifest::FResult::EType::TryAgainLater).RetryAfterMilliseconds(100)
719 Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
```

<a id="sym-445063"></a>

## Electra::FManifestDASH::FindNextPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 722 · function

```
IManifest::FResult Electra::FManifestDASH::FindNextPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,TSharedPtrTS<const IStreamSegment> InCurrentSegment)
```

AST · строки 722–736

```
724 Объявляет — const FStreamSegmentRequestCommon* CurrentRequest = static_cast<const FStreamSegmentRequestCommon*>(InCurrentSegment.Get());
725 Если (CurrentRequest)
727   Объявляет — FPlayStartPosition SearchTime;
731   Объявляет — int64 MediaTime = Utils::Max((int64)0, CurrentRequest->Segment.Time - CurrentRequest->Segment.PTO);
732   Записывает в SearchTime.Time значение CurrentRequest->AST + CurrentRequest->PeriodStart + FTimeValue(MediaTime, CurrentRequest->Segment.Timescale)
733   Возвращает FindPlayPeriod(OutPlayPeriod, SearchTime, IManifest::ESearchType::StrictlyAfter)
735 Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
```

<a id="sym-445064"></a>

## Electra::FDASHPlayPeriod::GetCurrentManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 743 · function

```
TSharedPtrTS<FManifestDASHInternal> Electra::FDASHPlayPeriod::GetCurrentManifest() const
```

AST · строки 743–752

```
745 Объявляет — TSharedPtrTS<IPlaylistReader> ManifestReader = PlayerSessionServices->GetManifestReader();
746 Если (ManifestReader.IsValid())
748   Объявляет — IPlaylistReaderDASH* Reader = static_cast<IPlaylistReaderDASH*>(ManifestReader.Get());
749   Возвращает Reader->GetCurrentMPD()
751 Возвращает nullptr
```

<a id="sym-445065"></a>

## Electra::FDASHPlayPeriod::SetStreamPreferences

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 754 · function

```
void Electra::FDASHPlayPeriod::SetStreamPreferences(EStreamType ForStreamType,const FStreamSelectionAttributes & StreamAttributes)
```

AST · строки 754–768

```
756 Если (ForStreamType == EStreamType::Video)
758   Записывает в VideoStreamPreferences значение StreamAttributes
760 Иначе
760   Если (ForStreamType == EStreamType::Audio)
762     Записывает в AudioStreamPreferences значение StreamAttributes
764   Иначе
764     Если (ForStreamType == EStreamType::Subtitle)
766       Записывает в SubtitleStreamPreferences значение StreamAttributes
```

<a id="sym-445066"></a>

## Electra::FDASHPlayPeriod::GetReadyState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 770 · function

```
IManifest::IPlayPeriod::EReadyState Electra::FDASHPlayPeriod::GetReadyState()
```

AST · строки 770–773

```
772 Возвращает ReadyState
```

<a id="sym-445067"></a>

## Electra::FDASHPlayPeriod::PrioritizeSelection

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 775 · function

```
void Electra::FDASHPlayPeriod::PrioritizeSelection(TArray<FPrioritizedSelection> & Selection,EStreamType StreamType,bool bAdaptationSetLevel,bool bSortByBitrateDescending)
```

AST · строки 775–807

```
777 Объявляет — const FCodecSelectionPriorities& SelectionPriorities = PlayerSessionServices->GetCodecSelectionPriorities(StreamType);
778 Перебор — for(auto &Candidate : Selection)
780   Объявляет — int32 NewPriority = -1;
781   Если (bAdaptationSetLevel)
783     Записывает в NewPriority значение SelectionPriorities.GetClassPriority(Candidate.CodecInfo.GetCodecSpecifierRFC6381())
785   Иначе
787     Записывает в NewPriority значение SelectionPriorities.GetStreamPriority(Candidate.CodecInfo.GetCodecSpecifierRFC6381())
789   Если (NewPriority >= 0)
791     Записывает в Candidate.Priority значение NewPriority
795 Если (bSortByBitrateDescending)
797   Вызывает Selection.StableSort([](const FPrioritizedSelection& a, const FPrioritizedSelection& b) { return a.Bitrate > b.Bitrate; })
803 Вызывает Selection.StableSort([](const FPrioritizedSelection& a, const FPrioritizedSelection& b) { return a.Priority > b.Priority; })
```

<a id="sym-445068"></a>

## Electra::FDASHPlayPeriod::PrioritizeSelection::__anonae37abf10202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 798 · function

```
Electra::FDASHPlayPeriod::PrioritizeSelection::__anonae37abf10202(const FPrioritizedSelection& a, const FPrioritizedSelection& b)
```

Лямбда AST · строки 798–800

```
797 Захват лямбды — []
799 Возвращает a.Bitrate > b.Bitrate
```

<a id="sym-445069"></a>

## Electra::FDASHPlayPeriod::PrioritizeSelection::__anonae37abf10302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 804 · function

```
Electra::FDASHPlayPeriod::PrioritizeSelection::__anonae37abf10302(const FPrioritizedSelection& a, const FPrioritizedSelection& b)
```

Лямбда AST · строки 804–806

```
803 Захват лямбды — []
805 Возвращает a.Priority > b.Priority
```

<a id="sym-445070"></a>

## Electra::FDASHPlayPeriod::SelectAdaptationSetByAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 810 · function

```
TSharedPtrTS<FManifestDASHInternal::FAdaptationSet> Electra::FDASHPlayPeriod::SelectAdaptationSetByAttributes(TSharedPtrTS<FBufferSourceInfo> & OutBufferSourceInfo,TSharedPtrTS<FManifestDASHInternal::FPeriod> Period,EStreamType StreamType,const FStreamSelectionAttributes & Attributes)
```

AST · строки 810–923

```
812 Объявляет — TArray<FPrioritizedSelection> Selection;
814 Объявляет — auto AddAdaptationSetToSelection = [](TArray<FPrioritizedSelection>& InOutSelection, const TSharedPtrTS<FManifestDASHInternal::FAdaptationSet>& AS, int32 Index) -> void { if (AS->GetIsUsable() && !AS->GetIsInSwitchGroup()) { FPrioritizedSelection Candidate; Candidate.CodecInfo = AS->GetCodec(); Candidate.Index = Index; Candidate.Priority = AS->GetSelectionPriority(); InOutSelection.Emplace(MoveTemp(Candidate)); } };
826 Объявляет — TSharedPtrTS<FManifestDASHInternal::FAdaptationSet> AS;
827 Объявляет — int32 NumAdaptationSets = Period->GetNumberOfAdaptationSets(StreamType);
828 Если (NumAdaptationSets > 0)
830   Объявляет — int32 SelectedTypeIndex = 0;
831   Если (StreamType == EStreamType::Video || StreamType == EStreamType::Audio || StreamType == EStreamType::Subtitle)
835     Если (Attributes.Language_RFC4647.IsSet())
837       Объявляет — TArray<int32> CandidateIndices;
838       Объявляет — TArray<BCP47::FLanguageTag> CandList;
839       Цикл — for(int32 i=0; i<NumAdaptationSets; ++i)
841         Объявляет — TSharedPtrTS<FManifestDASHInternal::FAdaptationSet> A = StaticCastSharedPtr<FManifestDASHInternal::FAdaptationSet>(Period->GetAdaptationSetByTypeAndIndex(StreamType, i));
842         Вызывает CandList.Emplace(A->GetLanguageTag())
844       Записывает в CandidateIndices значение BCP47::FindExtendedFilteringMatch(CandList, Attributes.Language_RFC4647.GetValue())
845       Цикл — for(int32 i=0; i<CandidateIndices.Num(); ++i)
847         Объявляет — TSharedPtrTS<FManifestDASHInternal::FAdaptationSet> A = StaticCastSharedPtr<FManifestDASHInternal::FAdaptationSet>(Period->GetAdaptationSetByTypeAndIndex(StreamType, CandidateIndices[i]));
848         Вызывает AddAdaptationSetToSelection(Selection, A, CandidateIndices[i])
851       Вызывает PrioritizeSelection(Selection, StreamType, true, false)
852       Если (Selection.Num())
855         Записывает в SelectedTypeIndex значение Selection[0].Index
860         Если (Attributes.Codec.IsSet())
862           Объявляет — FString PreferredCodec = Attributes.Codec.GetValue();
863           Если (!PreferredCodec.IsEmpty())
865             Цикл — for(int32 i=0; i<Selection.Num(); ++i)
867               Если (Selection[i].CodecInfo.GetCodecName().Equals(PreferredCodec))
869                 Записывает в SelectedTypeIndex значение Selection[i].Index
870                 Выходит из ближайшего цикла или switch — break;
876         Записывает в AS значение StaticCastSharedPtr<FManifestDASHInternal::FAdaptationSet>(Period->GetAdaptationSetByTypeAndIndex(StreamType, SelectedTypeIndex))
885     Если (Attributes.OverrideIndex.IsSet() && Attributes.OverrideIndex.GetValue() >= 0 && Attributes.OverrideIndex.GetValue() < NumAdaptationSets)
887       Записывает в SelectedTypeIndex значение Attributes.OverrideIndex.GetValue()
888       Записывает в AS значение StaticCastSharedPtr<FManifestDASHInternal::FAdaptationSet>(Period->GetAdaptationSetByTypeAndIndex(StreamType, SelectedTypeIndex))
892     Если (!AS.IsValid() && StreamType != EStreamType::Subtitle)
894       Вызывает Selection.Empty()
895       Цикл — for(int32 i=0; i<NumAdaptationSets; ++i)
897         Объявляет — TSharedPtrTS<FManifestDASHInternal::FAdaptationSet> A = StaticCastSharedPtr<FManifestDASHInternal::FAdaptationSet>(Period->GetAdaptationSetByTypeAndIndex(StreamType, i));
898         Вызывает AddAdaptationSetToSelection(Selection, A, i)
900       Вызывает PrioritizeSelection(Selection, StreamType, true, false)
901       Если (Selection.Num())
904         Записывает в SelectedTypeIndex значение Selection[0].Index
905         Записывает в AS значение StaticCastSharedPtr<FManifestDASHInternal::FAdaptationSet>(Period->GetAdaptationSetByTypeAndIndex(StreamType, SelectedTypeIndex))
909   Если (AS.IsValid())
911     Объявляет — FTrackMetadata tm;
912     Вызывает AS->GetMetaData(tm, StreamType)
913     Записывает в OutBufferSourceInfo значение MakeSharedTS<FBufferSourceInfo>()
914     Записывает в OutBufferSourceInfo->Kind значение tm.Kind
915     Записывает в OutBufferSourceInfo->LanguageTag значение tm.LanguageTagRFC5646
916     Записывает в OutBufferSourceInfo->Codec значение tm.HighestBandwidthCodec.GetCodecName()
917     Записывает в OutBufferSourceInfo->HardIndex значение SelectedTypeIndex
918     Записывает в OutBufferSourceInfo->PeriodID значение Period->GetUniqueIdentifier()
919     Записывает в OutBufferSourceInfo->PeriodAdaptationSetID значение Period->GetUniqueIdentifier() + TEXT("/") + AS->GetUniqueIdentifier()
922 Возвращает AS
```

<a id="sym-445071"></a>

## Electra::FDASHPlayPeriod::SelectAdaptationSetByAttributes::__anonae37abf10402

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 815 · function

```
void Electra::FDASHPlayPeriod::SelectAdaptationSetByAttributes::__anonae37abf10402(TArray<FPrioritizedSelection>& InOutSelection, const TSharedPtrTS<FManifestDASHInternal::FAdaptationSet>& AS, int32 Index)
```

Лямбда AST · строки 815–824

```
814 Захват лямбды — []
816 Если (AS->GetIsUsable() && !AS->GetIsInSwitchGroup())
818   Объявляет — FPrioritizedSelection Candidate;
819   Записывает в Candidate.CodecInfo значение AS->GetCodec()
820   Записывает в Candidate.Index значение Index
821   Записывает в Candidate.Priority значение AS->GetSelectionPriority()
822   Вызывает InOutSelection.Emplace(MoveTemp(Candidate))
```

<a id="sym-445072"></a>

## Electra::FDASHPlayPeriod::GetDefaultStartingBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 926 · function

```
int64 Electra::FDASHPlayPeriod::GetDefaultStartingBitrate() const
```

AST · строки 926–947

```
928 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest = GetCurrentManifest();
929 Объявляет — TSharedPtrTS<FManifestDASHInternal::FPeriod> Period = Manifest.IsValid() ? Manifest->GetPeriodByUniqueID(PeriodID) : nullptr;
930 Если (Period.IsValid())
932   Объявляет — TSharedPtrTS<FManifestDASHInternal::FAdaptationSet> VideoAS = Period->GetAdaptationSetByUniqueID(ActiveVideoAdaptationSetID);
933   Если (VideoAS.IsValid() && VideoAS->GetNumberOfRepresentations())
935     Объявляет — TSharedPtrTS<IPlaybackAssetRepresentation> VideoRepr = VideoAS->GetRepresentationByIndex(0);
936     Возвращает VideoRepr->GetBitrate()
939   Объявляет — TSharedPtrTS<FManifestDASHInternal::FAdaptationSet> AudioAS = Period->GetAdaptationSetByUniqueID(ActiveAudioAdaptationSetID);
940   Если (AudioAS.IsValid() && AudioAS->GetNumberOfRepresentations())
942     Объявляет — TSharedPtrTS<IPlaybackAssetRepresentation> AudioRepr = AudioAS->GetRepresentationByIndex(0);
943     Возвращает AudioRepr->GetBitrate()
946 Возвращает 2 * 1000 * 1000
```

<a id="sym-445073"></a>

## Electra::FDASHPlayPeriod::Load

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 949 · function

```
void Electra::FDASHPlayPeriod::Load()
```

AST · строки 949–1046

```
951 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest = GetCurrentManifest();
952 Объявляет — TSharedPtrTS<FManifestDASHInternal::FPeriod> Period = Manifest.IsValid() ? Manifest->GetPeriodByUniqueID(PeriodID) : nullptr;
953 Если (Period.IsValid())
955   Объявляет — TArray<FManifestDASHInternal::FAdaptationSet::FContentProtection> ContentProtections;
958   Вызывает Manifest->PreparePeriodAdaptationSets(Period, false)
961   Объявляет — TSharedPtrTS<FManifestDASHInternal::FAdaptationSet> VideoAS = SelectAdaptationSetByAttributes(SourceBufferInfoVideo, Period, EStreamType::Video, VideoStreamPreferences);
962   Если (VideoAS.IsValid())
964     Записывает в ActiveVideoAdaptationSetID значение VideoAS->GetUniqueIdentifier()
967     Если (VideoAS->GetIsSwitchGroup())
969       Перебор — for(auto &SwitchedID : VideoAS->GetSwitchToSetIDs())
971         Объявляет — TSharedPtrTS<FManifestDASHInternal::FAdaptationSet> SwitchedAS = Period->GetAdaptationSetByUniqueID(SwitchedID);
972         Если (SwitchedAS.IsValid())
974           Вызывает ContentProtections.Append(SwitchedAS->GetPossibleContentProtections())
978     Иначе
980       Вызывает ContentProtections.Append(VideoAS->GetPossibleContentProtections())
984   Объявляет — TSharedPtrTS<FManifestDASHInternal::FAdaptationSet> AudioAS = SelectAdaptationSetByAttributes(SourceBufferInfoAudio, Period, EStreamType::Audio, AudioStreamPreferences);
985   Если (AudioAS.IsValid())
987     Записывает в ActiveAudioAdaptationSetID значение AudioAS->GetUniqueIdentifier()
990     Если (AudioAS->GetIsSwitchGroup())
992       Перебор — for(auto &SwitchedID : AudioAS->GetSwitchToSetIDs())
994         Объявляет — TSharedPtrTS<FManifestDASHInternal::FAdaptationSet> SwitchedAS = Period->GetAdaptationSetByUniqueID(SwitchedID);
995         Если (SwitchedAS.IsValid())
997           Вызывает ContentProtections.Append(SwitchedAS->GetPossibleContentProtections())
1001     Иначе
1003       Вызывает ContentProtections.Append(AudioAS->GetPossibleContentProtections())
1007   Объявляет — TSharedPtrTS<FManifestDASHInternal::FAdaptationSet> SubtitleAS = SelectAdaptationSetByAttributes(SourceBufferInfoSubtitles, Period, EStreamType::Subtitle, SubtitleStreamPreferences);
1008   Если (SubtitleAS.IsValid())
1010     Записывает в ActiveSubtitleAdaptationSetID значение SubtitleAS->GetUniqueIdentifier()
1013     Если (SubtitleAS->GetIsSwitchGroup())
1015       Перебор — for(auto &SwitchedID : SubtitleAS->GetSwitchToSetIDs())
1017         Объявляет — TSharedPtrTS<FManifestDASHInternal::FAdaptationSet> SwitchedAS = Period->GetAdaptationSetByUniqueID(SwitchedID);
1018         Если (SwitchedAS.IsValid())
1020           Вызывает ContentProtections.Append(SwitchedAS->GetPossibleContentProtections())
1024     Иначе
1026       Вызывает ContentProtections.Append(SubtitleAS->GetPossibleContentProtections())
1031   Если (PrepareDRM(ContentProtections))
1033     Записывает в ReadyState значение EReadyState::Loaded
1035   Иначе
1039     Записывает в ReadyState значение EReadyState::Loading
1042 Иначе
1044   Записывает в ReadyState значение EReadyState::Loading
```

<a id="sym-445074"></a>

## Electra::FDASHPlayPeriod::PrepareForPlay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 1048 · function

```
void Electra::FDASHPlayPeriod::PrepareForPlay()
```

AST · строки 1048–1117

```
1050 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest = GetCurrentManifest();
1051 Объявляет — TSharedPtrTS<FManifestDASHInternal::FPeriod> Period = Manifest.IsValid() ? Manifest->GetPeriodByUniqueID(PeriodID) : nullptr;
1052 Если (Period.IsValid())
1054   Объявляет — TSharedPtrTS<FManifestDASHInternal::FAdaptationSet> VideoAS = Period->GetAdaptationSetByUniqueID(ActiveVideoAdaptationSetID);
1055   Если (VideoAS.IsValid())
1058     Объявляет — int64 StartingBitrate = PlayerSessionServices->GetOptionValue(OptionKeyCurrentAvgStartingVideoBitrate).SafeGetInt64(2*1000*1000);
1060     Объявляет — TSharedPtrTS<IPlaybackAssetRepresentation> VideoRepr = GetRepresentationFromAdaptationByMaxBandwidth(VideoAS, (int32) StartingBitrate);
1061     Если (VideoRepr.IsValid())
1063       Записывает в ActiveVideoRepresentationID значение VideoRepr->GetUniqueIdentifier()
1067     Объявляет — TArray<FInitSegmentInfo> InitSegInfos;
1068     Вызывает GetRepresentationInitSegmentsFromAdaptation(InitSegInfos, VideoAS)
1069     Вызывает MergeRepresentationInitSegments(VideoInitSegmentInfos, InitSegInfos)
1072   Объявляет — TSharedPtrTS<FManifestDASHInternal::FAdaptationSet> AudioAS = Period->GetAdaptationSetByUniqueID(ActiveAudioAdaptationSetID);
1073   Если (AudioAS.IsValid())
1075     Объявляет — TSharedPtrTS<IPlaybackAssetRepresentation> AudioRepr = GetRepresentationFromAdaptationByPriorityAndMaxBandwidth(AudioAS, 256 * 1000, EStreamType::Audio);
1076     Если (AudioRepr.IsValid())
1078       Записывает в ActiveAudioRepresentationID значение AudioRepr->GetUniqueIdentifier()
1082   Объявляет — TSharedPtrTS<FManifestDASHInternal::FAdaptationSet> SubtitleAS = Period->GetAdaptationSetByUniqueID(ActiveSubtitleAdaptationSetID);
1083   Если (SubtitleAS.IsValid())
1085     Объявляет — TSharedPtrTS<IPlaybackAssetRepresentation> SubtitleRepr = GetRepresentationFromAdaptationByPriorityAndMaxBandwidth(SubtitleAS, 256 * 1000, EStreamType::Subtitle);
1086     Если (SubtitleRepr.IsValid())
1088       Записывает в ActiveSubtitleRepresentationID значение SubtitleRepr->GetUniqueIdentifier()
1095   Объявляет — TSharedPtrTS<const FLowLatencyDescriptor> llDesc = Manifest->GetLowLatencyDescriptor();
1096   Если (llDesc.IsValid())
1098     Если (llDesc->Latency.ReferenceID >= 0)
1100       Вызывает PlayerSessionServices->GetMutableOptions().Set(DASH::OptionKey_LatencyReferenceId, FVariantValue(llDesc->Latency.ReferenceID))
1102     Иначе
1104       Вызывает PlayerSessionServices->GetMutableOptions().Remove(DASH::OptionKey_LatencyReferenceId)
1109   Вызывает Manifest->SendEventsFromAllPeriodEventStreams(Period)
1111   Записывает в ReadyState значение EReadyState::IsReady
1113 Иначе
1115   Записывает в ReadyState значение EReadyState::Preparing
```

<a id="sym-445075"></a>

## Electra::FDASHPlayPeriod::GetSelectedStreamBufferSourceInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 1119 · function

```
TSharedPtrTS<FBufferSourceInfo> Electra::FDASHPlayPeriod::GetSelectedStreamBufferSourceInfo(EStreamType StreamType)
```

AST · строки 1119–1140

```
1121 Выбор ветви — switch(StreamType)
1123   Ветка EStreamType::Video
1125     Возвращает SourceBufferInfoVideo
1127   Ветка EStreamType::Audio
1129     Возвращает SourceBufferInfoAudio
1131   Ветка EStreamType::Subtitle
1133     Возвращает SourceBufferInfoSubtitles
1135   Ветка default
1137     Возвращает nullptr
```

<a id="sym-445076"></a>

## Electra::FDASHPlayPeriod::GetSelectedAdaptationSetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 1142 · function

```
FString Electra::FDASHPlayPeriod::GetSelectedAdaptationSetID(EStreamType StreamType)
```

AST · строки 1142–1163

```
1144 Выбор ветви — switch(StreamType)
1146   Ветка EStreamType::Video
1148     Возвращает ActiveVideoAdaptationSetID
1150   Ветка EStreamType::Audio
1152     Возвращает ActiveAudioAdaptationSetID
1154   Ветка EStreamType::Subtitle
1156     Возвращает ActiveSubtitleAdaptationSetID
1158   Ветка default
1160     Возвращает FString()
```

<a id="sym-445077"></a>

## Electra::FDASHPlayPeriod::ChangeTrackStreamPreference

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 1166 · function

```
IManifest::IPlayPeriod::ETrackChangeResult Electra::FDASHPlayPeriod::ChangeTrackStreamPreference(EStreamType ForStreamType,const FStreamSelectionAttributes & StreamAttributes)
```

AST · строки 1166–1176

```
1171 Если (ForStreamType == EStreamType::Video)
1173   Возвращает IManifest::IPlayPeriod::ETrackChangeResult::StartOver
1175 Возвращает IManifest::IPlayPeriod::ETrackChangeResult::NewPeriodNeeded
```

<a id="sym-445078"></a>

## Electra::FDASHPlayPeriod::PrepareDRM

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 1179 · function

```
bool Electra::FDASHPlayPeriod::PrepareDRM(const TArray<FManifestDASHInternal::FAdaptationSet::FContentProtection> & InContentProtections)
```

AST · строки 1179–1210

```
1181 Если (InContentProtections.Num())
1183   Объявляет — static const TCHAR* const Delimiters[] { TEXT(" "), TEXT("\t"), TEXT("\n"), TEXT("\r") };
1185   Объявляет — TArray<ElectraCDM::IMediaCDM::FCDMCandidate> Candidates;
1186   Объявляет — ElectraCDM::IMediaCDM::FCDMCandidate cand;
1187   Цикл — for(int32 i=0; i<InContentProtections.Num(); ++i)
1189     Записывает в cand.SchemeId значение InContentProtections[i].Descriptor->GetSchemeIdUri()
1190     Записывает в cand.Value значение InContentProtections[i].Descriptor->GetValue()
1191     Записывает в cand.CommonScheme значение InContentProtections[i].CommonScheme
1192     Записывает в cand.AdditionalElements значение InContentProtections[i].Descriptor->GetCustomElementAndAttributeJSON()
1193     Вызывает InContentProtections[i].DefaultKID.ParseIntoArray(cand.DefaultKIDs, Delimiters, UE_ARRAY_COUNT(Delimiters), true)
1194     Вызывает Candidates.Emplace(MoveTemp(cand))
1196   Объявляет — ElectraCDM::ECDMError Result = PlayerSessionServices->GetDRMManager()->CreateDRMClient(DrmClient, Candidates);
1197   Если (Result == ElectraCDM::ECDMError::Success && DrmClient.IsValid())
1199     Вызывает DrmClient->RegisterEventListener(PlayerSessionServices->GetDRMManager())
1200     Вызывает DrmClient->PrepareLicenses()
1201     Возвращает true
1203   Иначе
1205     Вызывает PostError(PlayerSessionServices, FString::Printf(TEXT("Failed to create DRM client with error %d"), (int32)Result), ERRCODE_DASH_DRM_ERROR)
1206     Возвращает false
1209 Возвращает true
```

<a id="sym-445079"></a>

## Electra::FDASHPlayPeriod::GetMediaAsset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 1213 · function

```
TSharedPtrTS<ITimelineMediaAsset> Electra::FDASHPlayPeriod::GetMediaAsset() const
```

AST · строки 1213–1225

```
1215 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest = GetCurrentManifest();
1216 Объявляет — TSharedPtrTS<FManifestDASHInternal::FPeriod> Period = Manifest.IsValid() ? Manifest->GetPeriodByUniqueID(PeriodID) : nullptr;
1217 Если (Period.IsValid())
1221   Вызывает Manifest->PreparePeriodAdaptationSets(Period, false)
1222   Возвращает Period
1224 Возвращает nullptr
```

<a id="sym-445080"></a>

## Electra::FDASHPlayPeriod::SelectStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 1227 · function

```
void Electra::FDASHPlayPeriod::SelectStream(const FString & AdaptationSetID,const FString & RepresentationID,int32 QualityIndex,int32 MaxQualityIndex)
```

AST · строки 1227–1252

```
1230 Если (AdaptationSetID == ActiveVideoAdaptationSetID)
1232   Записывает в ActiveVideoRepresentationID значение RepresentationID
1233   Записывает в ActiveVideoQualityIndex.Index значение QualityIndex
1234   Записывает в ActiveVideoQualityIndex.MaxIndex значение MaxQualityIndex
1236 Иначе
1236   Если (AdaptationSetID == ActiveAudioAdaptationSetID)
1238     Записывает в ActiveAudioRepresentationID значение RepresentationID
1239     Записывает в ActiveAudioQualityIndex.Index значение QualityIndex
1240     Записывает в ActiveAudioQualityIndex.MaxIndex значение MaxQualityIndex
1242   Иначе
1242     Если (AdaptationSetID == ActiveSubtitleAdaptationSetID)
1244       Записывает в ActiveSubtitleRepresentationID значение RepresentationID
1245       Записывает в ActiveSubtitleQualityIndex.Index значение QualityIndex
1246       Записывает в ActiveSubtitleQualityIndex.MaxIndex значение MaxQualityIndex
1248     Иначе
1250       Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("ABR tried to activate a stream from an inactive AdaptationSet!")))
```

<a id="sym-445081"></a>

## Electra::FDASHPlayPeriod::TriggerInitSegmentPreload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 1254 · function

```
void Electra::FDASHPlayPeriod::TriggerInitSegmentPreload(const TArray<FInitSegmentPreload> & InitSegmentsToPreload)
```

Передаёт управление HandleRepresentationInitSegmentLoading с аргументами InitSegmentsToPreload. Сам вызов записан как отдельная инструкция.

AST · строки 1254–1257

```
1256 Вызывает HandleRepresentationInitSegmentLoading(InitSegmentsToPreload)
```

<a id="sym-445082"></a>

## Electra::FDASHPlayPeriod::SetupCommonSegmentRequestInfos

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 1260 · function

```
void Electra::FDASHPlayPeriod::SetupCommonSegmentRequestInfos(TSharedPtrTS<FStreamSegmentRequestCommon> & InOutSegmentRequest)
```

AST · строки 1260–1277

```
1262 Объявляет — FManifestDASHInternal::FRepresentation* Repr = static_cast<FManifestDASHInternal::FRepresentation*>(InOutSegmentRequest->Representation.Get());
1265 Записывает в InOutSegmentRequest->SourceBufferInfo[StreamTypeToArrayIndex(InOutSegmentRequest->StreamType)] значение InOutSegmentRequest->StreamType == EStreamType::Video ? SourceBufferInfoVideo : InOutSegmentRequest->StreamType == EStreamType::Audio ? SourceBufferInfoAudio : InOutSegmentRequest->StreamType == EStreamType::Subtitle ? SourceBufferInfoSubtitles : nullptr
1271 Записывает в InOutSegmentRequest->DrmMedia.DrmClient значение DrmClient
1272 Записывает в InOutSegmentRequest->DrmMedia.DrmMimeType значение Repr->GetCodecInformation().GetMimeTypeWithCodecAndFeatures()
1275 Записывает в InOutSegmentRequest->StreamingProtocol значение FStreamSegmentRequestCommon::EStreamingProtocol::DASH
1276 Записывает в InOutSegmentRequest->ExpectedContainerFormat значение InOutSegmentRequest->Segment.ContainerType == FSegmentInformationCommon::EContainerType::ISO14496_12 ? FStreamSegmentRequestCommon::EContainerFormat::ISO_14496_12 : FStreamSegmentRequestCommon::EContainerFormat::Matroska_WebM
```

<a id="sym-445083"></a>

## Electra::FDASHPlayPeriod::GetStartingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 1280 · function

```
IManifest::FResult Electra::FDASHPlayPeriod::GetStartingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & StartPosition,IManifest::ESearchType SearchType)
```

AST · строки 1280–1528

```
1282 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest = GetCurrentManifest();
1283 Если (!Manifest.IsValid())
1285   Возвращает IManifest::FResult(IManifest::FResult::EType::NotLoaded).SetErrorDetail(FErrorDetail().SetMessage("The manifest to locate the period start segment in has disappeared"))
1287 Объявляет — TSharedPtrTS<FManifestDASHInternal::FPeriod> Period = Manifest->GetPeriodByUniqueID(PeriodID);
1288 Если (!Period.IsValid())
1291   Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound).SetErrorDetail(FErrorDetail().SetMessage("Period to locate start segment in has disappeared"))
1293 Вызывает Manifest->PreparePeriodAdaptationSets(Period, false)
1296 Объявляет — bool bFrameAccurateSearch = StartPosition.Options.bFrameAccuracy;
1297 Если (bFrameAccurateSearch)
1300   Записывает в SearchType значение IManifest::ESearchType::Before
1302 Объявляет — FTimeValue PlayRangeEnd = StartPosition.Options.PlaybackRange.End;
1303 Вызывает check(PlayRangeEnd.IsValid())
1305 Объявляет — FTimeValue SegmentFetchDelay = Manifest->GetSegmentFetchDelay();
1306 Объявляет — FTimeValue AST = Manifest->GetAnchorTime();
1307 Объявляет — FTimeValue StartTime = StartPosition.Time;
1309 Обновляет StartTime операцией -= с AST
1310 Обновляет PlayRangeEnd операцией -= с AST
1313 Если (StartTime < Period->GetStart())
1315   Записывает в StartTime значение Period->GetStart()
1317 Иначе
1317   Если (StartTime >= Period->GetEnd())
1319     Записывает в StartTime значение Period->GetEnd()
1322 Обновляет StartTime операцией -= с Period->GetStart()
1324 Обновляет PlayRangeEnd операцией -= с Period->GetStart()
1326 Объявляет — bool bUsesAST = Manifest->UsesAST();
1327 Объявляет — bool bIsStaticType = Manifest->IsStaticType() || Manifest->IsDynamicEpicEvent();
1331 Объявляет — TSharedPtrTS<FStreamSegmentRequestCommon> StartSegmentRequest = MakeSharedTS<FStreamSegmentRequestCommon>();
1332 Записывает в StartSegmentRequest->bIsInitialStartRequest значение true
1333 Записывает в StartSegmentRequest->TimestampSequenceIndex значение InSequenceState.GetSequenceIndex()
1335 Операция — struct FSelectedStream { EStreamType StreamType; FString RepresentationID; FString AdaptationSetID; FSelectedQualityIndex QualityIndex; }
1342 Объявляет — TArray<FSelectedStream> ActiveSelection;
1343 Если (!ActiveVideoRepresentationID.IsEmpty())
1345   Вызывает ActiveSelection.Emplace(FSelectedStream({EStreamType::Video, ActiveVideoRepresentationID, ActiveVideoAdaptationSetID, ActiveVideoQualityIndex}))
1347 Если (!ActiveAudioRepresentationID.IsEmpty())
1349   Вызывает ActiveSelection.Emplace(FSelectedStream({EStreamType::Audio, ActiveAudioRepresentationID, ActiveAudioAdaptationSetID, ActiveAudioQualityIndex}))
1351 Если (!ActiveSubtitleRepresentationID.IsEmpty())
1353   Вызывает ActiveSelection.Emplace(FSelectedStream({EStreamType::Subtitle, ActiveSubtitleRepresentationID, ActiveSubtitleAdaptationSetID, ActiveSubtitleQualityIndex}))
1356 Объявляет — bool bDidAdjustStartTime = false;
1357 Объявляет — bool bTryAgainLater = false;
1358 Объявляет — bool bAnyStreamAtEOS = false;
1359 Объявляет — bool bAllStreamsAtEOS = true;
1360 Цикл — for(int32 i=0; i<ActiveSelection.Num(); ++i)
1362   Если (ActiveSelection[i].AdaptationSetID.Len() && ActiveSelection[i].RepresentationID.Len())
1364     Объявляет — TSharedPtrTS<FManifestDASHInternal::FAdaptationSet> Adapt = Period->GetAdaptationSetByUniqueID(ActiveSelection[i].AdaptationSetID);
1365     Объявляет — TSharedPtrTS<FManifestDASHInternal::FRepresentation> Repr = Adapt.IsValid()? Adapt->GetRepresentationByUniqueID(ActiveSelection[i].RepresentationID) : nullptr;
1366     Если (!Repr.IsValid())
1370       Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound).SetErrorDetail(FErrorDetail().SetMessage("Period no longer has the selected AdaptationSet or Representation."))
1373     Объявляет — FSegmentInformationCommon SegmentInfo;
1374     Объявляет — FManifestDASHInternal::FSegmentSearchOption SearchOpt;
1375     Объявляет — TArray<TWeakPtrTS<FMPDLoadRequestDASH>> RemoteElementLoadRequests;
1376     Записывает в SearchOpt.PeriodLocalTime значение StartTime
1377     Записывает в SearchOpt.PeriodDuration значение Period->GetDuration()
1378     Если (!SearchOpt.PeriodDuration.IsValid() || SearchOpt.PeriodDuration.IsPositiveInfinity())
1380       Записывает в SearchOpt.PeriodDuration значение Manifest->GetLastPeriodEndTime(false) - AST - Period->GetStart()
1382     Записывает в SearchOpt.PeriodPresentationEnd значение PlayRangeEnd
1383     Записывает в SearchOpt.bHasFollowingPeriod значение Period->GetHasFollowingPeriod()
1384     Записывает в SearchOpt.SearchType значение SearchType
1385     Записывает в SearchOpt.bFrameAccurateSearch значение bFrameAccurateSearch
1386     Записывает в SearchOpt.QualityIndex значение ActiveSelection[i].QualityIndex.Index
1387     Записывает в SearchOpt.MaxQualityIndex значение ActiveSelection[i].QualityIndex.MaxIndex
1388     Записывает в SearchOpt.StreamType значение ActiveSelection[i].StreamType
1389     Объявляет — FManifestDASHInternal::FRepresentation::ESearchResult SearchResult = Repr->FindSegment(PlayerSessionServices, SegmentInfo, RemoteElementLoadRequests, SearchOpt);
1390     Если (SearchResult == FManifestDASHInternal::FRepresentation::ESearchResult::NeedElement)
1392       Объявляет — TSharedPtrTS<IPlaylistReader> ManifestReader = PlayerSessionServices->GetManifestReader();
1393       Если (!ManifestReader.IsValid())
1395         Возвращает IManifest::FResult(IManifest::FResult::EType::NotLoaded).SetErrorDetail(FErrorDetail().SetMessage("Entity loader disappeared"))
1397       Объявляет — IPlaylistReaderDASH* Reader = static_cast<IPlaylistReaderDASH*>(ManifestReader.Get());
1398       Вызывает Reader->AddElementLoadRequests(RemoteElementLoadRequests)
1399       Записывает в bTryAgainLater значение true
1401     Иначе
1401       Если (SearchResult == FManifestDASHInternal::FRepresentation::ESearchResult::PastEOS)
1403         Объявляет — TSharedPtrTS<FStreamSegmentRequestCommon> SegmentRequest = MakeSharedTS<FStreamSegmentRequestCommon>();
1404         Записывает в SegmentRequest->StreamType значение ActiveSelection[i].StreamType
1405         Записывает в SegmentRequest->CodecInfo[StreamTypeToArrayIndex(SegmentRequest->StreamType)] значение Repr->GetCodecInformation()
1406         Записывает в SegmentRequest->Representation значение Repr
1407         Записывает в SegmentRequest->AdaptationSet значение Adapt
1408         Записывает в SegmentRequest->Period значение Period
1409         Записывает в SegmentRequest->PeriodStart значение Period->GetStart()
1410         Записывает в SegmentRequest->AST значение AST
1411         Если (bUsesAST)
1413           Записывает в SegmentRequest->ASAST значение SegmentInfo.CalculateASAST(AST, Period->GetStart(), bIsStaticType) + SegmentFetchDelay
1414           Записывает в SegmentRequest->SAET значение SegmentInfo.CalculateSAET(AST, Period->GetStart(), Manifest->GetAvailabilityEndTime(), Manifest->GetTimeshiftBufferDepth(), bIsStaticType)
1416         Записывает в SegmentRequest->Segment значение MoveTemp(SegmentInfo)
1417         Записывает в SegmentRequest->bIsEOSSegment значение true
1418         Записывает в SegmentRequest->TimestampSequenceIndex значение InSequenceState.GetSequenceIndex()
1419         Вызывает SetupCommonSegmentRequestInfos(SegmentRequest)
1420         Вызывает StartSegmentRequest->DependentStreams.Emplace(MoveTemp(SegmentRequest))
1421         Записывает в bAnyStreamAtEOS значение true
1423       Иначе
1423         Если (SearchResult == FManifestDASHInternal::FRepresentation::ESearchResult::Gone)
1426           Записывает в bTryAgainLater значение true
1428         Иначе
1428           Если (SearchResult == FManifestDASHInternal::FRepresentation::ESearchResult::BadType)
1432             Возвращает IManifest::FResult().RetryAfterMilliseconds(0)
1434           Иначе
1434             Если (SearchResult == FManifestDASHInternal::FRepresentation::ESearchResult::Found)
1436               Если (!bFrameAccurateSearch)
1443                 Если (ActiveSelection[i].StreamType == EStreamType::Video && !bDidAdjustStartTime)
1445                   Записывает в bDidAdjustStartTime значение true
1451                   Записывает в SegmentInfo.MediaLocalFirstAUTime значение SegmentInfo.Time
1453                   Записывает в StartTime значение FTimeValue().SetFromND(SegmentInfo.Time - SegmentInfo.PTO, SegmentInfo.Timescale)
1454                   Записывает в SearchType значение IManifest::ESearchType::Before
1458               Объявляет — TSharedPtrTS<FStreamSegmentRequestCommon> SegmentRequest = MakeSharedTS<FStreamSegmentRequestCommon>();
1459               Записывает в SegmentRequest->StreamType значение ActiveSelection[i].StreamType
1460               Записывает в SegmentRequest->QualityIndex значение ActiveSelection[i].QualityIndex.Index
1461               Записывает в SegmentRequest->MaxQualityIndex значение ActiveSelection[i].QualityIndex.MaxIndex
1462               Записывает в SegmentRequest->CodecInfo[StreamTypeToArrayIndex(SegmentRequest->StreamType)] значение Repr->GetCodecInformation()
1463               Записывает в SegmentRequest->Representation значение Repr
1464               Записывает в SegmentRequest->AdaptationSet значение Adapt
1465               Записывает в SegmentRequest->Period значение Period
1466               Записывает в SegmentRequest->PeriodStart значение Period->GetStart()
1467               Записывает в SegmentRequest->AST значение AST
1468               Если (bUsesAST)
1470                 Записывает в SegmentRequest->ASAST значение SegmentInfo.CalculateASAST(AST, Period->GetStart(), bIsStaticType) + SegmentFetchDelay
1471                 Записывает в SegmentRequest->SAET значение SegmentInfo.CalculateSAET(AST, Period->GetStart(), Manifest->GetAvailabilityEndTime(), Manifest->GetTimeshiftBufferDepth(), bIsStaticType)
1474               Если (SegmentInfo.bIsMissing)
1476                 Записывает в SegmentRequest->bInsertFillerData значение true
1478               Записывает в SegmentRequest->Segment значение MoveTemp(SegmentInfo)
1479               Записывает в SegmentRequest->TimestampSequenceIndex значение InSequenceState.GetSequenceIndex()
1480               Если (bFrameAccurateSearch)
1482                 Записывает в SegmentRequest->FrameAccurateStartTime значение StartPosition.Time
1487               Если (!StartSegmentRequest->GetFirstPTS().IsValid())
1489                 Записывает в StartSegmentRequest->AST значение SegmentRequest->AST
1490                 Записывает в StartSegmentRequest->AdditionalAdjustmentTime значение SegmentRequest->AdditionalAdjustmentTime
1491                 Записывает в StartSegmentRequest->PeriodStart значение SegmentRequest->PeriodStart
1492                 Записывает в StartSegmentRequest->Segment значение SegmentRequest->Segment
1496               Если (bUsesAST && !StartSegmentRequest->ASAST.IsValid())
1498                 Записывает в StartSegmentRequest->ASAST значение SegmentRequest->ASAST
1499                 Записывает в StartSegmentRequest->SAET значение SegmentRequest->SAET
1502               Вызывает SetupCommonSegmentRequestInfos(SegmentRequest)
1503               Вызывает StartSegmentRequest->DependentStreams.Emplace(MoveTemp(SegmentRequest))
1504               Записывает в bAllStreamsAtEOS значение false
1506             Иначе
1508               Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound).SetErrorDetail(FErrorDetail().SetMessage("Unhandled search result!"))
1514 Если (bTryAgainLater)
1516   Возвращает IManifest::FResult().RetryAfterMilliseconds(100)
1520 Если (bAnyStreamAtEOS && bAllStreamsAtEOS)
1522   Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
1526 Записывает в OutSegment значение MoveTemp(StartSegmentRequest)
1527 Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
```

<a id="sym-445084"></a>

## Electra::FDASHPlayPeriod::GetContinuationSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 1536 · function

```
IManifest::FResult Electra::FDASHPlayPeriod::GetContinuationSegment(TSharedPtrTS<IStreamSegment> & OutSegment,EStreamType StreamType,const FPlayerSequenceState & SequenceState,const FPlayStartPosition & StartPosition,IManifest::ESearchType SearchType)
```

AST · строки 1536–1546

```
1540 Объявляет — bool bNeedRemoteElement = false;
1541 Объявляет — auto DummyReq = MakeSharedTS<FStreamSegmentRequestCommon>();
1542 Записывает в DummyReq->StreamType значение StreamType
1543 Записывает в DummyReq->PeriodStart значение StartPosition.Time
1544 Записывает в DummyReq->TimestampSequenceIndex значение SequenceState.GetSequenceIndex()
1545 Возвращает GetNextOrRetrySegment(OutSegment, bNeedRemoteElement, DummyReq, ENextSegType::SamePeriodStartOver, StartPosition.Options)
```

<a id="sym-445085"></a>

## Electra::FDASHPlayPeriod::GetNextOrRetrySegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 1550 · function

```
IManifest::FResult Electra::FDASHPlayPeriod::GetNextOrRetrySegment(TSharedPtrTS<IStreamSegment> & OutSegment,bool & OutWaitForRemoteElement,TSharedPtrTS<const IStreamSegment> InCurrentSegment,ENextSegType InNextType,const FPlayStartOptions & Options)
```

AST · строки 1550–1782

```
1552 Записывает в OutWaitForRemoteElement значение false
1553 Объявляет — TSharedPtrTS<const FStreamSegmentRequestCommon> Current = StaticCastSharedPtr<const FStreamSegmentRequestCommon>(InCurrentSegment);
1554 Если (Current->bIsInitialStartRequest)
1556   Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound).SetErrorDetail(FErrorDetail().SetMessage("The next segment cannot be located for the initial start request, only for an actual media request!"))
1559 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest = GetCurrentManifest();
1560 Объявляет — TSharedPtrTS<FManifestDASHInternal::FPeriod> Period = Manifest->GetPeriodByUniqueID(PeriodID);
1561 Если (!Period.IsValid())
1563   Возвращает IManifest::FResult(IManifest::FResult::EType::NotLoaded).SetErrorDetail(FErrorDetail().SetMessage("Period to locate start segment in has disappeared"))
1565 Вызывает Manifest->PreparePeriodAdaptationSets(Period, false)
1567 Объявляет — FString ActiveRepresentationIDByType;
1568 Объявляет — FString ActiveAdaptationSetIDByType;
1569 Объявляет — FSelectedQualityIndex ActiveQualityIndex;
1570 Выбор ветви — switch(Current->GetType())
1572   Ветка EStreamType::Video
1574     Записывает в ActiveAdaptationSetIDByType значение ActiveVideoAdaptationSetID
1575     Записывает в ActiveRepresentationIDByType значение ActiveVideoRepresentationID
1576     Записывает в ActiveQualityIndex значение ActiveVideoQualityIndex
1577     Выходит из ближайшего цикла или switch — break;
1579   Ветка EStreamType::Audio
1581     Записывает в ActiveAdaptationSetIDByType значение ActiveAudioAdaptationSetID
1582     Записывает в ActiveRepresentationIDByType значение ActiveAudioRepresentationID
1583     Записывает в ActiveQualityIndex значение ActiveAudioQualityIndex
1584     Выходит из ближайшего цикла или switch — break;
1586   Ветка EStreamType::Subtitle
1588     Записывает в ActiveAdaptationSetIDByType значение ActiveSubtitleAdaptationSetID
1589     Записывает в ActiveRepresentationIDByType значение ActiveSubtitleRepresentationID
1590     Записывает в ActiveQualityIndex значение ActiveSubtitleQualityIndex
1591     Выходит из ближайшего цикла или switch — break;
1593   Ветка default
1595     Выходит из ближайшего цикла или switch — break;
1598 Объявляет — TSharedPtrTS<FManifestDASHInternal::FAdaptationSet> Adapt = Period->GetAdaptationSetByUniqueID(ActiveAdaptationSetIDByType);
1599 Объявляет — TSharedPtrTS<FManifestDASHInternal::FRepresentation> Repr = Adapt.IsValid()? Adapt->GetRepresentationByUniqueID(ActiveRepresentationIDByType) : nullptr;
1600 Если (!Repr.IsValid())
1602   Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound).SetErrorDetail(FErrorDetail().SetMessage("No active stream found to get next segment for"))
1605 Объявляет — FTimeValue SegmentFetchDelay = Manifest->GetSegmentFetchDelay();
1606 Объявляет — FTimeValue AST = Manifest->GetAnchorTime();
1607 Объявляет — bool bUsesAST = Manifest->UsesAST();
1608 Объявляет — bool bIsStaticType = Manifest->IsStaticType() || Manifest->IsDynamicEpicEvent();
1611 Объявляет — bool bFrameAccurateSearch = Options.bFrameAccuracy;
1612 Объявляет — FTimeValue PlayRangeEnd = Options.PlaybackRange.End;
1613 Вызывает check(PlayRangeEnd.IsValid())
1614 Обновляет PlayRangeEnd операцией -= с AST
1615 Обновляет PlayRangeEnd операцией -= с Period->GetStart()
1617 Объявляет — FSegmentInformationCommon SegmentInfo;
1618 Объявляет — FManifestDASHInternal::FSegmentSearchOption SearchOpt;
1619 Объявляет — TArray<TWeakPtrTS<FMPDLoadRequestDASH>> RemoteElementLoadRequests;
1620 Если (InNextType == ENextSegType::SamePeriodNext)
1624   Вызывает SearchOpt.PeriodLocalTime.SetFromND(Current->Segment.Time - Current->Segment.PTO + Current->Segment.Duration*3/4, Current->Segment.Timescale)
1625   Записывает в SearchOpt.SearchType значение IManifest::ESearchType::After
1626   Записывает в bFrameAccurateSearch значение false
1629   Если (Repr.IsValid() && Repr->IsSideloadedSubtitle())
1631     Вызывает SearchOpt.PeriodLocalTime.SetToPositiveInfinity()
1634 Иначе
1634   Если (InNextType == ENextSegType::SamePeriodRetry)
1638     Вызывает SearchOpt.PeriodLocalTime.SetFromND(Current->Segment.Time - Current->Segment.PTO + Current->Segment.Duration*1/10, Current->Segment.Timescale)
1639     Записывает в SearchOpt.SearchType значение bFrameAccurateSearch ? IManifest::ESearchType::Before : IManifest::ESearchType::Closest
1641   Иначе
1641     Если (InNextType == ENextSegType::SamePeriodStartOver)
1643       Объявляет — FTimeValue StartTime = Current->PeriodStart - AST;
1644       Если (StartTime < Period->GetStart())
1646         Записывает в StartTime значение Period->GetStart()
1648       Иначе
1648         Если (StartTime >= Period->GetEnd())
1650           Записывает в StartTime значение Period->GetEnd()
1652       Обновляет StartTime операцией -= с Period->GetStart()
1654       Записывает в SearchOpt.PeriodLocalTime значение StartTime
1655       Записывает в SearchOpt.SearchType значение IManifest::ESearchType::Before
1657     Иначе
1659       Вызывает SearchOpt.PeriodLocalTime.SetToZero()
1660       Записывает в SearchOpt.SearchType значение bFrameAccurateSearch ? IManifest::ESearchType::Before : IManifest::ESearchType::Closest
1662 Записывает в SearchOpt.bHasFollowingPeriod значение Period->GetHasFollowingPeriod()
1663 Записывает в SearchOpt.bFrameAccurateSearch значение bFrameAccurateSearch
1664 Записывает в SearchOpt.PeriodPresentationEnd значение PlayRangeEnd
1665 Записывает в SearchOpt.PeriodDuration значение Period->GetDuration()
1666 Если (!SearchOpt.PeriodDuration.IsValid() || SearchOpt.PeriodDuration.IsPositiveInfinity())
1668   Записывает в SearchOpt.PeriodDuration значение Manifest->GetLastPeriodEndTime(false) - AST
1670 Записывает в SearchOpt.QualityIndex значение ActiveQualityIndex.Index
1671 Записывает в SearchOpt.MaxQualityIndex значение ActiveQualityIndex.MaxIndex
1672 Записывает в SearchOpt.StreamType значение Current->GetType()
1674 Объявляет — FManifestDASHInternal::FRepresentation::ESearchResult SearchResult;
1675 Если (Repr.IsValid())
1677   Записывает в SearchResult значение Repr->FindSegment(PlayerSessionServices, SegmentInfo, RemoteElementLoadRequests, SearchOpt)
1679 Иначе
1681   Записывает в SearchResult значение FManifestDASHInternal::FRepresentation::ESearchResult::PastEOS
1683 Если (SearchResult == FManifestDASHInternal::FRepresentation::ESearchResult::NeedElement)
1685   Объявляет — TSharedPtrTS<IPlaylistReader> ManifestReader = PlayerSessionServices->GetManifestReader();
1686   Если (!ManifestReader.IsValid())
1688     Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound).SetErrorDetail(FErrorDetail().SetMessage("Entity loader disappeared"))
1690   Записывает в OutWaitForRemoteElement значение true
1691   Объявляет — IPlaylistReaderDASH* Reader = static_cast<IPlaylistReaderDASH*>(ManifestReader.Get());
1692   Вызывает Reader->AddElementLoadRequests(RemoteElementLoadRequests)
1693   Возвращает IManifest::FResult().RetryAfterMilliseconds(100)
1695 Иначе
1695   Если (SearchResult == FManifestDASHInternal::FRepresentation::ESearchResult::PastEOS)
1699     Если (!Manifest->AreUpdatesExpected())
1702       Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
1705     Если (Manifest->HasFollowingRegularPeriod(Period))
1708       Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
1711     Объявляет — IPlaylistReaderDASH* Reader = static_cast<IPlaylistReaderDASH*>(PlayerSessionServices->GetManifestReader().Get());
1712     Вызывает Reader->RequestMPDUpdate(IPlaylistReaderDASH::EMPDRequestType::GetLatestSegment)
1713     Возвращает IManifest::FResult().RetryAfterMilliseconds(250)
1715   Иначе
1715     Если (SearchResult == FManifestDASHInternal::FRepresentation::ESearchResult::Gone)
1718       Возвращает IManifest::FResult().RetryAfterMilliseconds(100)
1720     Иначе
1720       Если (SearchResult == FManifestDASHInternal::FRepresentation::ESearchResult::BadType)
1724         Возвращает IManifest::FResult().RetryAfterMilliseconds(0)
1726       Иначе
1726         Если (SearchResult == FManifestDASHInternal::FRepresentation::ESearchResult::Found)
1728           Объявляет — TSharedPtrTS<FStreamSegmentRequestCommon> SegmentRequest = MakeSharedTS<FStreamSegmentRequestCommon>();
1729           Записывает в SegmentRequest->TimestampSequenceIndex значение Current->TimestampSequenceIndex
1730           Записывает в SegmentRequest->StreamType значение Current->GetType()
1731           Записывает в SegmentRequest->QualityIndex значение ActiveQualityIndex.Index
1732           Записывает в SegmentRequest->MaxQualityIndex значение ActiveQualityIndex.MaxIndex
1733           Записывает в SegmentRequest->CodecInfo[StreamTypeToArrayIndex(SegmentRequest->StreamType)] значение Repr->GetCodecInformation()
1734           Записывает в SegmentRequest->Representation значение Repr
1735           Записывает в SegmentRequest->AdaptationSet значение Adapt
1736           Записывает в SegmentRequest->Period значение Period
1737           Записывает в SegmentRequest->PeriodStart значение Period->GetStart()
1738           Записывает в SegmentRequest->AST значение Manifest->GetAnchorTime()
1739           Если (bUsesAST)
1741             Записывает в SegmentRequest->ASAST значение SegmentInfo.CalculateASAST(AST, Period->GetStart(), bIsStaticType) + SegmentFetchDelay
1742             Записывает в SegmentRequest->SAET значение SegmentInfo.CalculateSAET(AST, Period->GetStart(), Manifest->GetAvailabilityEndTime(), Manifest->GetTimeshiftBufferDepth(), bIsStaticType)
1745           Если (SegmentInfo.bIsMissing)
1747             Записывает в SegmentRequest->bInsertFillerData значение true
1750           Если (InNextType == ENextSegType::SamePeriodNext || InNextType == ENextSegType::SamePeriodRetry)
1758             Записывает в SegmentInfo.MediaLocalFirstAUTime значение FTimeFraction(Current->Segment.MediaLocalFirstAUTime - Current->Segment.PTO, Current->Segment.Timescale).GetAsTimebase(SegmentInfo.Timescale) + SegmentInfo.PTO
1761           Если (InNextType == ENextSegType::SamePeriodRetry)
1763             Записывает в SegmentRequest->NumOverallRetries значение Current->NumOverallRetries + 1
1768           Если (SegmentRequest->Representation == Current->Representation)
1770             Записывает в SegmentRequest->bWarnedAboutTimescale значение Current->bWarnedAboutTimescale
1773           Записывает в SegmentRequest->Segment значение MoveTemp(SegmentInfo)
1774           Вызывает SetupCommonSegmentRequestInfos(SegmentRequest)
1775           Записывает в OutSegment значение MoveTemp(SegmentRequest)
1776           Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
1778         Иначе
1780           Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound).SetErrorDetail(FErrorDetail().SetMessage("Unhandled search result!"))
```

<a id="sym-445086"></a>

## Electra::FDASHPlayPeriod::GetNextSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 1785 · function

```
IManifest::FResult Electra::FDASHPlayPeriod::GetNextSegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> InCurrentSegment,const FPlayStartOptions & Options)
```

AST · строки 1785–1810

```
1787 Если (!InCurrentSegment.IsValid())
1789   Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound).SetErrorDetail(FErrorDetail().SetMessage("There is no current segment to locate the next one for!"))
1793 Объявляет — const FStreamSegmentRequestCommon* CurrentRequest = static_cast<const FStreamSegmentRequestCommon*>(InCurrentSegment.Get());
1796 Объявляет — bool bNeedRemoteElement = false;
1797 Если (CurrentRequest->Period->GetUniqueIdentifier().Equals(PeriodID))
1799   Если (CurrentRequest->Segment.bSawLMSG)
1801     Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
1803   Возвращает GetNextOrRetrySegment(OutSegment, bNeedRemoteElement, InCurrentSegment, ENextSegType::SamePeriodNext, Options)
1805 Иначе
1808   Возвращает GetNextOrRetrySegment(OutSegment, bNeedRemoteElement, InCurrentSegment, ENextSegType::NextPeriod, Options)
```

<a id="sym-445087"></a>

## Electra::FDASHPlayPeriod::GetRetrySegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 1812 · function

```
IManifest::FResult Electra::FDASHPlayPeriod::GetRetrySegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> InCurrentSegment,const FPlayStartOptions & Options,bool bReplaceWithFillerData)
```

AST · строки 1812–1836

```
1814 Если (!InCurrentSegment.IsValid())
1816   Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound).SetErrorDetail(FErrorDetail().SetMessage("There is no current segment to locate a retry segment for!"))
1819 Если (bReplaceWithFillerData)
1821   Объявляет — const FStreamSegmentRequestCommon* CurrentRequest = static_cast<const FStreamSegmentRequestCommon*>(InCurrentSegment.Get());
1822   Объявляет — TSharedPtrTS<FStreamSegmentRequestCommon> NewRequest = MakeSharedTS<FStreamSegmentRequestCommon>();
1823   Записывает в *NewRequest значение *CurrentRequest
1824   Записывает в NewRequest->bInsertFillerData значение true
1826   Операция — ++NewRequest->NumOverallRetries
1827   Записывает в OutSegment значение NewRequest
1828   Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
1833 Объявляет — FStreamSegmentRequestCommon* CurrentRequest = const_cast<FStreamSegmentRequestCommon*>(static_cast<const FStreamSegmentRequestCommon*>(InCurrentSegment.Get()));
1834 Объявляет — IManifest::FResult Result = GetNextOrRetrySegment(OutSegment, CurrentRequest->DownloadStats.bWaitingForRemoteRetryElement, InCurrentSegment, ENextSegType::SamePeriodRetry, Options);
1835 Возвращает Result
```

<a id="sym-445088"></a>

## Electra::FDASHPlayPeriod::GetLoopingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 1839 · function

```
IManifest::FResult Electra::FDASHPlayPeriod::GetLoopingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & StartPosition,IManifest::ESearchType SearchType)
```

Возвращает результат GetStartingSegment с аргументами OutSegment, InSequenceState, StartPosition, SearchType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1839–1842

```
1841 Возвращает GetStartingSegment(OutSegment, InSequenceState, StartPosition, SearchType)
```

<a id="sym-445089"></a>

## Electra::FDASHPlayPeriod::IncreaseSegmentFetchDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 1845 · function

```
void Electra::FDASHPlayPeriod::IncreaseSegmentFetchDelay(const FTimeValue & IncreaseAmount)
```

AST · строки 1845–1860

```
1847 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest = GetCurrentManifest();
1848 Если (Manifest.IsValid())
1850   Объявляет — FTimeValue NewFetchDelay = Manifest->GetSegmentFetchDelay() + IncreaseAmount;
1851   Вызывает Manifest->SetSegmentFetchDelay(NewFetchDelay)
1854   Если (NewFetchDelay.GetAsSeconds() > 0.5)
1856     Объявляет — IPlaylistReaderDASH* Reader = static_cast<IPlaylistReaderDASH*>(PlayerSessionServices->GetManifestReader().Get());
1857     Вызывает Reader->RequestClockResync()
```

<a id="sym-445090"></a>

## Electra::FDASHPlayPeriod::GetAverageSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 1863 · function

```
void Electra::FDASHPlayPeriod::GetAverageSegmentDuration(FTimeValue & OutAverageSegmentDuration,const FString & AdaptationSetID,const FString & RepresentationID)
```

AST · строки 1863–1885

```
1865 Вызывает OutAverageSegmentDuration.SetToInvalid()
1867 Объявляет — TSharedPtrTS<FManifestDASHInternal> Manifest = GetCurrentManifest();
1868 Если (Manifest.IsValid())
1870   Объявляет — TSharedPtrTS<FManifestDASHInternal::FPeriod> Period = Manifest->GetPeriodByUniqueID(PeriodID);
1871   Если (Period.IsValid())
1873     Вызывает Manifest->PreparePeriodAdaptationSets(Period, false)
1874     Объявляет — TSharedPtrTS<FManifestDASHInternal::FAdaptationSet> AdaptationSet = Period->GetAdaptationSetByUniqueID(AdaptationSetID);
1875     Если (AdaptationSet.IsValid())
1877       Объявляет — TSharedPtrTS<FManifestDASHInternal::FRepresentation> Repr = AdaptationSet->GetRepresentationByUniqueID(RepresentationID);
1878       Если (Repr.IsValid())
1880         Вызывает Repr->GetAverageSegmentDuration(OutAverageSegmentDuration, AdaptationSet)
```

<a id="sym-445091"></a>

## Electra::FDASHPlayPeriod::GetRepresentationFromAdaptationByMaxBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 1887 · function

```
TSharedPtrTS<IPlaybackAssetRepresentation> Electra::FDASHPlayPeriod::GetRepresentationFromAdaptationByMaxBandwidth(TWeakPtrTS<IPlaybackAssetAdaptationSet> InAdaptationSet,int32 NotExceedingBandwidth)
```

AST · строки 1887–1921

```
1889 Объявляет — TSharedPtrTS<IPlaybackAssetAdaptationSet> AS = InAdaptationSet.Pin();
1890 Объявляет — TSharedPtrTS<IPlaybackAssetRepresentation> BestRepr;
1891 Объявляет — TSharedPtrTS<IPlaybackAssetRepresentation> WorstRepr;
1892 Если (AS.IsValid())
1894   Объявляет — int32 BestBW = 0;
1895   Объявляет — int32 LowestBW = TNumericLimits<int32>::Max();
1896   Объявляет — int32 NumRepr = AS->GetNumberOfRepresentations();
1897   Цикл — for(int32 i=0; i<NumRepr; ++i)
1899     Объявляет — TSharedPtrTS<IPlaybackAssetRepresentation> Repr = AS->GetRepresentationByIndex(i);
1901     Если (Repr->CanBePlayed())
1903       Если (Repr->GetBitrate() < LowestBW)
1905         Записывает в LowestBW значение Repr->GetBitrate()
1906         Записывает в WorstRepr значение Repr
1908       Если (Repr->GetBitrate() <= NotExceedingBandwidth && Repr->GetBitrate() > BestBW)
1910         Записывает в BestBW значение Repr->GetBitrate()
1911         Записывает в BestRepr значение Repr
1915   Если (!BestRepr.IsValid())
1917     Записывает в BestRepr значение WorstRepr
1920 Возвращает BestRepr
```

<a id="sym-445092"></a>

## Electra::FDASHPlayPeriod::GetRepresentationFromAdaptationByPriorityAndMaxBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 1923 · function

```
TSharedPtrTS<IPlaybackAssetRepresentation> Electra::FDASHPlayPeriod::GetRepresentationFromAdaptationByPriorityAndMaxBandwidth(TWeakPtrTS<IPlaybackAssetAdaptationSet> InAdaptationSet,int32 NotExceedingBandwidth,EStreamType StreamType)
```

AST · строки 1923–1968

```
1925 Объявляет — TSharedPtrTS<IPlaybackAssetAdaptationSet> AS = InAdaptationSet.Pin();
1926 Объявляет — TSharedPtrTS<IPlaybackAssetRepresentation> BestRepr;
1927 Если (AS.IsValid())
1929   Объявляет — auto AddRepresentationToSelection = [](TArray<FPrioritizedSelection>& InOutSelection, const TSharedPtrTS<FManifestDASHInternal::FRepresentation>& R, int32 Index) -> void { if (R->CanBePlayed()) { FPrioritizedSelection Candidate; Candidate.CodecInfo = R->GetCodecInformation(); Candidate.Index = Index; Candidate.Priority = R->GetSelectionPriority(); Candidate.Bitrate = R->GetBitrate(); InOutSelection.Emplace(MoveTemp(Candidate)); } };
1941   Объявляет — TArray<FPrioritizedSelection> Selection;
1943   Цикл — for(int32 i=0; i<AS->GetNumberOfRepresentations(); ++i)
1945     Объявляет — TSharedPtrTS<FManifestDASHInternal::FRepresentation> Repr = StaticCastSharedPtr<FManifestDASHInternal::FRepresentation>(AS->GetRepresentationByIndex(i));
1946     Вызывает AddRepresentationToSelection(Selection, Repr, i)
1948   Вызывает PrioritizeSelection(Selection, StreamType, false, true)
1949   Если (Selection.Num())
1951     Цикл — for(int32 i=0; i<Selection.Num(); ++i)
1953       Объявляет — TSharedPtrTS<FManifestDASHInternal::FRepresentation> Repr = StaticCastSharedPtr<FManifestDASHInternal::FRepresentation>(AS->GetRepresentationByIndex(Selection[i].Index));
1954       Если (Repr->GetBitrate() <= NotExceedingBandwidth)
1956         Записывает в BestRepr значение Repr
1957         Выходит из ближайшего цикла или switch — break;
1960     Если (!BestRepr.IsValid())
1962       Объявляет — TSharedPtrTS<FManifestDASHInternal::FRepresentation> Repr = StaticCastSharedPtr<FManifestDASHInternal::FRepresentation>(AS->GetRepresentationByIndex(Selection.Last().Index));
1963       Записывает в BestRepr значение Repr
1967 Возвращает BestRepr
```

<a id="sym-445093"></a>

## Electra::FDASHPlayPeriod::GetRepresentationFromAdaptationByPriorityAndMaxBandwidth::__anonae37abf10502

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 1930 · function

```
void Electra::FDASHPlayPeriod::GetRepresentationFromAdaptationByPriorityAndMaxBandwidth::__anonae37abf10502(TArray<FPrioritizedSelection>& InOutSelection, const TSharedPtrTS<FManifestDASHInternal::FRepresentation>& R, int32 Index)
```

Лямбда AST · строки 1930–1940

```
1929 Захват лямбды — []
1931 Если (R->CanBePlayed())
1933   Объявляет — FPrioritizedSelection Candidate;
1934   Записывает в Candidate.CodecInfo значение R->GetCodecInformation()
1935   Записывает в Candidate.Index значение Index
1936   Записывает в Candidate.Priority значение R->GetSelectionPriority()
1937   Записывает в Candidate.Bitrate значение R->GetBitrate()
1938   Вызывает InOutSelection.Emplace(MoveTemp(Candidate))
```

<a id="sym-445094"></a>

## Electra::FDASHPlayPeriod::GetRepresentationInitSegmentsFromAdaptation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 1970 · function

```
void Electra::FDASHPlayPeriod::GetRepresentationInitSegmentsFromAdaptation(TArray<FInitSegmentInfo> & OutInitSegInfos,TWeakPtrTS<IPlaybackAssetAdaptationSet> InAdaptationSet)
```

AST · строки 1970–1994

```
1972 Объявляет — TSharedPtrTS<IPlaybackAssetAdaptationSet> AS = InAdaptationSet.Pin();
1973 Если (AS.IsValid())
1975   Объявляет — TArray<TWeakPtrTS<FMPDLoadRequestDASH>> DummyRequests;
1976   Объявляет — FManifestDASHInternal::FSegmentSearchOption SearchOpt;
1977   Записывает в SearchOpt.bInitSegmentSetupOnly значение true
1978   Объявляет — int32 NumRepr = AS->GetNumberOfRepresentations();
1979   Цикл — for(int32 i=0; i<NumRepr; ++i)
1981     Объявляет — TSharedPtrTS<FManifestDASHInternal::FRepresentation> Repr = StaticCastSharedPtr<FManifestDASHInternal::FRepresentation>(AS->GetRepresentationByIndex(i));
1982     Если (Repr->CanBePlayed())
1984       Объявляет — FInitSegmentInfo SegInfo;
1985       Если (Repr->FindSegment(PlayerSessionServices, SegInfo.InitSegmentInfo, DummyRequests, SearchOpt) == FManifestDASHInternal::FRepresentation::ESearchResult::Found)
1987         Записывает в SegInfo.AdaptationSetID значение AS->GetUniqueIdentifier()
1988         Записывает в SegInfo.RepresentationSetID значение Repr->GetUniqueIdentifier()
1989         Вызывает OutInitSegInfos.Emplace(MoveTemp(SegInfo))
```

<a id="sym-445095"></a>

## Electra::FDASHPlayPeriod::MergeRepresentationInitSegments

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 1996 · function

```
void Electra::FDASHPlayPeriod::MergeRepresentationInitSegments(TArray<FInitSegmentInfo> & InOutInitSegInfos,const TArray<FInitSegmentInfo> & NewInitSegInfos)
```

AST · строки 1996–2005

```
1998 Перебор — for(auto &ni : NewInitSegInfos)
2000   Если (!InOutInitSegInfos.ContainsByPredicate([ni](const FInitSegmentInfo& Other) { return ni.AdaptationSetID.Equals(Other.AdaptationSetID) && ni.RepresentationSetID.Equals(Other.RepresentationSetID); }))
2002     Вызывает InOutInitSegInfos.Add(ni)
```

<a id="sym-445096"></a>

## Electra::FDASHPlayPeriod::MergeRepresentationInitSegments::__anonae37abf10602

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 2000 · function

```
Electra::FDASHPlayPeriod::MergeRepresentationInitSegments::__anonae37abf10602(const FInitSegmentInfo& Other)
```

Лямбда AST · строки 2000–2000

```
2000 Захват лямбды — [ni]
2000 Возвращает ni.AdaptationSetID.Equals(Other.AdaptationSetID) && ni.RepresentationSetID.Equals(Other.RepresentationSetID)
```

<a id="sym-445097"></a>

## Electra::FDASHPlayPeriod::HandleRepresentationInitSegmentLoading

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 2007 · function

```
void Electra::FDASHPlayPeriod::HandleRepresentationInitSegmentLoading(const TArray<FInitSegmentPreload> & InitSegmentsToPreload)
```

AST · строки 2007–2075

```
2009 Объявляет — TArray<TWeakPtrTS<FMPDLoadRequestDASH>> RemoteElementLoadRequests;
2011 Объявляет — auto GetInitSegInfo = [](TArray<FInitSegmentInfo>& InitSegList, const FString& InRepID) -> FInitSegmentInfo* { for(int32 i=0; i<InitSegList.Num(); ++i) { if (InitSegList[i].RepresentationSetID == InRepID) { return &InitSegList[i]; } } return nullptr; };
2023 Перебор — for(auto& pl : InitSegmentsToPreload)
2025   Объявляет — FInitSegmentInfo* InitSeg = nullptr;
2027   Если (pl.AdaptationSetID == ActiveVideoAdaptationSetID)
2029     Записывает в InitSeg значение GetInitSegInfo(VideoInitSegmentInfos, pl.RepresentationID)
2031   Если (!InitSeg)
2033     Переходит к следующей итерации — continue;
2035   Объявляет — FInitSegmentInfo& is = *InitSeg;
2036   Если (!is.bRequested)
2038     Записывает в is.bRequested значение true
2040     Объявляет — IPlayerEntityCache::FCacheItem CachedItem;
2041     Если (!PlayerSessionServices->GetEntityCache()->GetCachedEntity(CachedItem, is.InitSegmentInfo.InitializationURL.Url.URL, is.InitSegmentInfo.InitializationURL.Range))
2043       Записывает в is.LoadRequest значение MakeSharedTS<FMPDLoadRequestDASH>()
2044       Записывает в is.LoadRequest->LoadType значение FMPDLoadRequestDASH::ELoadType::InitSegment
2045       Записывает в is.LoadRequest->Url.URL значение is.InitSegmentInfo.InitializationURL.Url.URL
2046       Записывает в is.LoadRequest->Range значение is.InitSegmentInfo.InitializationURL.Range
2047       Если (is.InitSegmentInfo.InitializationURL.CustomHeader.Len())
2049         Вызывает is.LoadRequest->Headers.Emplace(HTTP::FHTTPHeader({DASH::HTTPHeaderOptionName, is.InitSegmentInfo.InitializationURL.CustomHeader}))
2051       Записывает в is.LoadRequest->PlayerSessionServices значение PlayerSessionServices
2052       Если (is.InitSegmentInfo.ContainerType == FSegmentInformationCommon::EContainerType::ISO14496_12)
2054         Вызывает is.LoadRequest->CompleteCallback.BindThreadSafeSP(AsShared(), &FDASHPlayPeriod::InitSegmentMP4DownloadComplete)
2056       Иначе
2056         Если (is.InitSegmentInfo.ContainerType == FSegmentInformationCommon::EContainerType::Matroska)
2058           Вызывает is.LoadRequest->CompleteCallback.BindThreadSafeSP(AsShared(), &FDASHPlayPeriod::InitSegmentMKVDownloadComplete)
2060         Иначе
2062           Вызывает check(!"not implemented:")
2064       Вызывает RemoteElementLoadRequests.Emplace(is.LoadRequest)
2069 Объявляет — TSharedPtrTS<IPlaylistReader> ManifestReader = PlayerSessionServices->GetManifestReader();
2070 Если (ManifestReader.IsValid())
2072   Объявляет — IPlaylistReaderDASH* Reader = static_cast<IPlaylistReaderDASH*>(ManifestReader.Get());
2073   Вызывает Reader->AddElementLoadRequests(RemoteElementLoadRequests)
```

<a id="sym-445098"></a>

## Electra::FDASHPlayPeriod::HandleRepresentationInitSegmentLoading::__anonae37abf10702

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 2012 · function

```
FInitSegmentInfo * Electra::FDASHPlayPeriod::HandleRepresentationInitSegmentLoading::__anonae37abf10702(TArray<FInitSegmentInfo>& InitSegList, const FString& InRepID)
```

Лямбда AST · строки 2012–2021

```
2011 Захват лямбды — []
2013 Цикл — for(int32 i=0; i<InitSegList.Num(); ++i)
2015   Если (InitSegList[i].RepresentationSetID == InRepID)
2017     Возвращает &InitSegList[i]
2020 Возвращает nullptr
```

<a id="sym-445099"></a>

## Electra::FDASHPlayPeriod::InitSegmentMP4DownloadComplete

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 2077 · function

```
void Electra::FDASHPlayPeriod::InitSegmentMP4DownloadComplete(TSharedPtrTS<FMPDLoadRequestDASH> LoadRequest,bool bSuccess)
```

AST · строки 2077–2120

```
2079 Если (bSuccess)
2081   Если (Stream::CVarElectraStreamUseLegacyMP4.GetValueOnAnyThread())
2083     Объявляет — FInitSegmentInfo::FAcceptBoxes AllBoxes;
2084     Объявляет — FMP4StaticDataReader StaticDataReader;
2085     Вызывает StaticDataReader.SetParseData(LoadRequest->Request->GetResponseBuffer())
2086     Объявляет — TSharedPtrTS<IParserISO14496_12> Init = IParserISO14496_12::CreateParser();
2087     Объявляет — UEMediaError parseError = Init->ParseHeader(&StaticDataReader, &AllBoxes, PlayerSessionServices, nullptr);
2088     Если (parseError == UEMEDIA_ERROR_OK || parseError == UEMEDIA_ERROR_END_OF_STREAM)
2091       Записывает в parseError значение Init->PrepareTracks(PlayerSessionServices, TSharedPtrTS<const IParserISO14496_12>())
2092       Если (parseError == UEMEDIA_ERROR_OK)
2095         Объявляет — IPlayerEntityCache::FCacheItem CacheItem;
2096         Записывает в CacheItem.URL значение LoadRequest->Url.URL
2097         Записывает в CacheItem.Range значение LoadRequest->Range
2098         Записывает в CacheItem.Parsed14496_12Data значение Init
2099         Вызывает PlayerSessionServices->GetEntityCache()->CacheEntity(CacheItem)
2103   Иначе
2105     Объявляет — TSharedPtrTS<IPlayerEntityCache> EntityCache = PlayerSessionServices ? PlayerSessionServices->GetEntityCache() : nullptr;
2106     Если (EntityCache)
2108       Объявляет — TSharedPtr<FParsedMOOVCommon, ESPMode::ThreadSafe> ParsedMOOV = MakeShared<FParsedMOOVCommon, ESPMode::ThreadSafe>();
2109       Если (ParsedMOOV->Parse(MakeConstArrayView<uint8>(LoadRequest->Request->GetResponseBuffer()->GetLinearReadData(), LoadRequest->Request->GetResponseBuffer()->GetLinearReadSize())))
2111         Объявляет — IPlayerEntityCache::FCacheItem CacheItem;
2112         Записывает в CacheItem.URL значение LoadRequest->Url.URL
2113         Записывает в CacheItem.Range значение LoadRequest->Range
2114         Записывает в CacheItem.ParsedMOOV значение MoveTemp(ParsedMOOV)
2115         Вызывает EntityCache->CacheEntity(CacheItem)
```

<a id="sym-445100"></a>

## Electra::FDASHPlayPeriod::InitSegmentMKVDownloadComplete

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 2122 · function

```
void Electra::FDASHPlayPeriod::InitSegmentMKVDownloadComplete(TSharedPtrTS<FMPDLoadRequestDASH> LoadRequest,bool bSuccess)
```

Передаёт управление check с аргументами !"this should not get called for now". Сам вызов записан как отдельная инструкция.

AST · строки 2122–2125

```
2124 Вызывает check(!"this should not get called for now")
```

<a id="sym-445101"></a>

## Electra::__anonae37abf10811::GetAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 2135 · function

```
T Electra::__anonae37abf10811::GetAttribute(const TArray<TSharedPtrTS<FDashMPD_SegmentBaseType>> & Arr,GetValue Get,Validate IsValid,T Default)
```

AST · строки 2135–2146

```
2137 Цикл — for(int32 i=0; i<Arr.Num(); ++i)
2139   Объявляет — T v(Get(Arr[i]));
2140   Если (IsValid(v))
2142     Возвращает v
2145 Возвращает Default
```

<a id="sym-445102"></a>

## Electra::__anonae37abf10811::GetAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 2149 · function

```
T Electra::__anonae37abf10811::GetAttribute(const TArray<TSharedPtrTS<FDashMPD_SegmentTemplateType>> & Arr,GetValue Get,Validate IsValid,T Default)
```

AST · строки 2149–2160

```
2151 Цикл — for(int32 i=0; i<Arr.Num(); ++i)
2153   Объявляет — T v(Get(Arr[i]));
2154   Если (IsValid(v))
2156     Возвращает v
2159 Возвращает Default
```

<a id="sym-445103"></a>

## Electra::__anonae37abf10811::CalculateSegmentAvailabilityTimeOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 2165 · function

```
FTimeValue Electra::__anonae37abf10811::CalculateSegmentAvailabilityTimeOffset(const TArray<TSharedPtrTS<FDashMPD_SegmentBaseType>> & Arr)
```

AST · строки 2165–2177

```
2167 Объявляет — FTimeValue Sum(FTimeValue::GetZero());
2168 Цикл — for(int32 i=0; i<Arr.Num(); ++i)
2170   Объявляет — FTimeValue v = Arr[i]->GetAvailabilityTimeOffset();
2171   Если (v.IsValid())
2173     Обновляет Sum операцией += с v
2176 Возвращает Sum
```

<a id="sym-445104"></a>

## Electra::__anonae37abf10811::CalculateSegmentAvailabilityTimeOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 2178 · function

```
FTimeValue Electra::__anonae37abf10811::CalculateSegmentAvailabilityTimeOffset(const TArray<TSharedPtrTS<FDashMPD_SegmentTemplateType>> & Arr)
```

AST · строки 2178–2190

```
2180 Объявляет — FTimeValue Sum(FTimeValue::GetZero());
2181 Цикл — for(int32 i=0; i<Arr.Num(); ++i)
2183   Объявляет — FTimeValue v = Arr[i]->GetAvailabilityTimeOffset();
2184   Если (v.IsValid())
2186     Обновляет Sum операцией += с v
2189 Возвращает Sum
```

<a id="sym-445105"></a>

## Electra::FManifestDASHInternal::FRepresentation::PrepareSegmentIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 2238 · function

```
FManifestDASHInternal::FRepresentation::ESearchResult Electra::FManifestDASHInternal::FRepresentation::PrepareSegmentIndex(IPlayerSessionServices * InPlayerSessionServices,const TArray<TSharedPtrTS<FDashMPD_SegmentBaseType>> & SegmentBase,TArray<TWeakPtrTS<FMPDLoadRequestDASH>> & OutRemoteElementLoadRequests,const FSegmentSearchOption & InSearchOptions)
```

Границы Ctags · строки 2238–2400

```
2241 Если (PendingSegmentIndexLoadRequest.IsValid())
2243   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::NeedElement
2247 Если (!SIDXBox.IsValid() && bNeedsSegmentIndex)
2250   Объявляет — TSharedPtrTS<FDashMPD_RepresentationType> MPDRepresentation = Representation.Pin();
2252   Записывает в bNeedsSegmentIndex значение false
2255   Объявляет — TSharedPtrTS<FDashMPD_URLType> RepresentationIndex = GET_ATTR(SegmentBase, GetRepresentationIndex(), IsValid(), TSharedPtrTS<FDashMPD_URLType>());
2256   Объявляет — FString RepresentationIndexSegmentURL, RepresentationIndexSegmentURLRange;
2257   Если (RepresentationIndex.IsValid())
2259     Записывает в RepresentationIndexSegmentURLRange значение RepresentationIndex->GetRange()
2260     Записывает в RepresentationIndexSegmentURL значение RepresentationIndex->GetSourceURL()
2261     Если (RepresentationIndexSegmentURL.Len())
2263       Вызывает LogMessage(InPlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("The <RepresentationIndex> within a <SegmentBase> specifies a URL, which is probably not correct.")))
2273       Вызывает RepresentationIndexSegmentURL.Empty()
2276   Объявляет — FString IndexRangeAttribute = GET_ATTR(SegmentBase, GetIndexRange(), Len(), FString());
2277   Если (RepresentationIndexSegmentURLRange.Len() && IndexRangeAttribute.Len() && !RepresentationIndexSegmentURLRange.Equals(IndexRangeAttribute))
2279     Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("The <RepresentationIndex> within a <SegmentBase> specifies a byte range different from the @indexRange attribute")), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
2280     Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
2282   Если (RepresentationIndexSegmentURLRange.IsEmpty())
2284     Записывает в RepresentationIndexSegmentURLRange значение IndexRangeAttribute
2286   Если (RepresentationIndexSegmentURLRange.IsEmpty())
2288     Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("The <SegmentBase> does not specify any byte range for the index")), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
2289     Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
2294   Если (RepresentationIndexSegmentURLRange.Len())
2296     Объявляет — ElectraHTTPStream::FHttpRange r;
2297     Вызывает r.Set(RepresentationIndexSegmentURLRange)
2298     Записывает в SegmentIndexRangeStart значение r.GetStart()
2299     Записывает в SegmentIndexRangeSize значение r.GetEndIncluding() + 1 - SegmentIndexRangeStart
2302   Если (RepresentationIndexSegmentURLRange.Len() || RepresentationIndexSegmentURL.Len())
2305     Объявляет — TArray<TSharedPtrTS<FDashMPD_UrlQueryInfoType>> UrlQueries;
2306     Вызывает DASHUrlHelpers::GetAllHierarchyUrlQueries(UrlQueries, MPDRepresentation, DASHUrlHelpers::EUrlQueryRequestType::Segment, true)
2308     Объявляет — TArray<DASHUrlHelpers::FDASHMediaURL> CandidateURLs;
2310     Объявляет — DASHUrlHelpers::FDASHMediaURL RootDocument;
2311     Записывает в RootDocument.URL значение MPDRepresentation->GetDocumentURL()
2313     Если (InPlayerSessionServices->GetContentSteeringHandler()->IsDVBDash())
2315       Записывает в RootDocument.CDN значение RootDocument.URL
2317     Записывает в RootDocument.DVBpriority значение 1
2318     Записывает в RootDocument.DVBweight значение 1
2319     Вызывает DASHUrlHelpers::GetAllCandidateBaseURLs(CandidateURLs, MPDRepresentation, RootDocument, InPlayerSessionServices->GetContentSteeringHandler()->IsDVBDash())
2321     Объявляет — TArray<FContentSteeringHandler::FCandidateURL> SteeringCandidates;
2322     Объявляет — FString SteeringMessage;
2323     Вызывает PrepareSteeringCandidates(SteeringCandidates, InPlayerSessionServices, RootDocument.URL, CandidateURLs, UrlQueries, RepresentationIndexSegmentURL)
2324     Объявляет — FContentSteeringHandler::FSelectedCandidateURL ChosenIndex = InPlayerSessionServices->GetContentSteeringHandler()->SelectBestCandidateFrom(SteeringMessage, FContentSteeringHandler::ESelectFor::Segment, SteeringCandidates);
2325     Если (ChosenIndex.MediaURL.URL.IsEmpty())
2327       Вызывает PostError(InPlayerSessionServices, SteeringMessage, ERRCODE_DASH_MPD_BAD_REPRESENTATION)
2328       Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
2330     Записывает в ChosenIndex.MediaURL.URL значение DASHUrlHelpers::ApplyAnnexEByteRange(ChosenIndex.MediaURL.URL, RepresentationIndexSegmentURLRange, ChosenIndex.AdditionalParams.GetValue(DASHUrlHelpers::SteerOption_ByteRange).SafeGetFString())
2333     Объявляет — IPlayerEntityCache::FCacheItem CachedItem;
2334     Если (InPlayerSessionServices->GetEntityCache()->GetCachedEntity(CachedItem, ChosenIndex.MediaURL.URL, RepresentationIndexSegmentURLRange))
2337       Записывает в SIDXBox значение StaticCastSharedPtr<MP4Boxes::FMP4BoxSIDX>(CachedItem.ISOBMFFBox)
2338       Записывает в SegmentMKV значение CachedItem.ParsedMatroskaData
2340     Иначе
2342       Объявляет — FString RequestHeader = ChosenIndex.AdditionalParams.GetValue(DASHUrlHelpers::SteerOption_AnnexIRequestHeader).SafeGetFString();
2343       Если (GetStreamContainerType() == EStreamContainerType::ISO14496_12)
2346         Объявляет — TSharedPtrTS<FMPDLoadRequestDASH> LoadReq = MakeSharedTS<FMPDLoadRequestDASH>();
2347         Записывает в LoadReq->LoadType значение FMPDLoadRequestDASH::ELoadType::IndexSegment
2348         Записывает в LoadReq->Url.URL значение ChosenIndex.MediaURL.URL
2349         Записывает в LoadReq->Range значение RepresentationIndexSegmentURLRange
2350         Если (RequestHeader.Len())
2352           Вызывает LoadReq->Headers.Emplace(HTTP::FHTTPHeader(DASH::HTTPHeaderOptionName, RequestHeader))
2354         Записывает в LoadReq->PlayerSessionServices значение InPlayerSessionServices
2355         Записывает в LoadReq->XLinkElement значение MPDRepresentation
2356         Записывает в LoadReq->SegmentStreamType значение InSearchOptions.StreamType
2357         Записывает в LoadReq->SegmentQualityIndex значение InSearchOptions.QualityIndex
2358         Записывает в LoadReq->SegmentQualityIndexMax значение InSearchOptions.MaxQualityIndex
2359         Записывает в LoadReq->Bitrate значение Bitrate
2360         Вызывает LoadReq->CompleteCallback.BindThreadSafeSP(AsShared(), &FManifestDASHInternal::FRepresentation::SegmentIndexDownloadComplete)
2361         Вызывает OutRemoteElementLoadRequests.Emplace(LoadReq)
2362         Записывает в PendingSegmentIndexLoadRequest значение MoveTemp(LoadReq)
2364       Иначе
2364         Если (GetStreamContainerType() == EStreamContainerType::Matroska)
2366           Объявляет — TSharedPtrTS<FMPDLoadRequestDASH> LoadReq = MakeSharedTS<FMPDLoadRequestDASH>();
2367           Объявляет — FSegmentInformationCommon InitSegInfo;
2368           Если (PrepareDownloadURLs(InPlayerSessionServices, InitSegInfo, SegmentBase))
2370             Записывает в LoadReq->Range2 значение InitSegInfo.InitializationURL.Range
2371             Записывает в LoadReq->NumRemainingInChain значение 1
2374           Записывает в LoadReq->LoadType значение FMPDLoadRequestDASH::ELoadType::IndexSegment
2375           Записывает в LoadReq->Url.URL значение ChosenIndex.MediaURL.URL
2375           Операция — ;
2376           Записывает в LoadReq->Range значение RepresentationIndexSegmentURLRange
2377           Если (RequestHeader.Len())
2379             Вызывает LoadReq->Headers.Emplace(HTTP::FHTTPHeader(DASH::HTTPHeaderOptionName, RequestHeader))
2381           Записывает в LoadReq->PlayerSessionServices значение InPlayerSessionServices
2382           Записывает в LoadReq->XLinkElement значение MPDRepresentation
2383           Записывает в LoadReq->SegmentStreamType значение InSearchOptions.StreamType
2384           Записывает в LoadReq->SegmentQualityIndex значение InSearchOptions.QualityIndex
2385           Записывает в LoadReq->SegmentQualityIndexMax значение InSearchOptions.MaxQualityIndex
2386           Записывает в LoadReq->Bitrate значение Bitrate
2387           Вызывает LoadReq->CompleteCallback.BindThreadSafeSP(AsShared(), &FManifestDASHInternal::FRepresentation::SegmentIndexDownloadComplete)
2388           Вызывает OutRemoteElementLoadRequests.Emplace(LoadReq)
2389           Записывает в PendingSegmentIndexLoadRequest значение MoveTemp(LoadReq)
2391         Иначе
2393           Вызывает check(!"Not implemented yet")
2395       Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::NeedElement
2399 Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::Found
```

<a id="sym-445106"></a>

## Electra::FManifestDASHInternal::FRepresentation::PrepareSteeringCandidates

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 2403 · function

```
void Electra::FManifestDASHInternal::FRepresentation::PrepareSteeringCandidates(TArray<FContentSteeringHandler::FCandidateURL> & OutSteeringCandidates,IPlayerSessionServices * InPlayerSessionServices,const FString & InDocumentURL,const TArray<DASHUrlHelpers::FDASHMediaURL> & InCandidateURLs,const TArray<TSharedPtrTS<FDashMPD_UrlQueryInfoType>> & InUrlQueries,const FString & InTemplateURL)
```

Границы Ctags · строки 2403–2431

```
2405 Вызывает OutSteeringCandidates.Empty()
2406 Перебор — for(auto& cand : InCandidateURLs)
2408   Операция — FContentSteeringHandler::FCandidateURL& sc(OutSteeringCandidates.Emplace_GetRef())
2409   Записывает в sc.MediaURL значение cand
2412   Если (InTemplateURL.Len())
2414     Объявляет — FURL_RFC3986 AbsoluteURL;
2415     Вызывает AbsoluteURL.Parse(sc.MediaURL.URL)
2416     Вызывает AbsoluteURL.ResolveWith(InTemplateURL)
2417     Записывает в sc.MediaURL.URL значение AbsoluteURL.Get()
2420   Объявляет — FString AnnexIRequestHeader;
2421   Вызывает DASHUrlHelpers::ApplyUrlQueries(InPlayerSessionServices, InDocumentURL, sc.MediaURL.URL, AnnexIRequestHeader, InUrlQueries)
2426   Вызывает sc.AdditionalParams.Set(DASHUrlHelpers::SteerOption_ByteRange, FVariantValue(cand.ByteRange))
2427   Вызывает sc.AdditionalParams.Set(DASHUrlHelpers::SteerOption_ATO, FVariantValue(cand.ATO))
2428   Вызывает sc.AdditionalParams.Set(DASHUrlHelpers::SteerOption_ATOComplete, FVariantValue((int64)(cand.ATOComplete.IsSet()?(cand.ATOComplete.Value()?1:0):-1)))
2429   Вызывает sc.AdditionalParams.Set(DASHUrlHelpers::SteerOption_AnnexIRequestHeader, FVariantValue(AnnexIRequestHeader))
```

<a id="sym-445107"></a>

## Electra::FManifestDASHInternal::FRepresentation::PrepareDownloadURLs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 2433 · function

```
bool Electra::FManifestDASHInternal::FRepresentation::PrepareDownloadURLs(IPlayerSessionServices * InPlayerSessionServices,FSegmentInformationCommon & InOutSegmentInfo,const TArray<TSharedPtrTS<FDashMPD_SegmentBaseType>> & SegmentBase)
```

Границы Ctags · строки 2433–2525

```
2435 Объявляет — TSharedPtrTS<FDashMPD_RepresentationType> MPDRepresentation = Representation.Pin();
2438 Объявляет — TSharedPtrTS<FDashMPD_URLType> Initialization = GET_ATTR(SegmentBase, GetInitialization(), IsValid(), TSharedPtrTS<FDashMPD_URLType>());
2439 Объявляет — FString InitializationSegmentURL, InitializationSegmentURLRange;
2440 Если (Initialization.IsValid())
2442   Записывает в InitializationSegmentURLRange значение Initialization->GetRange()
2443   Записывает в InitializationSegmentURL значение Initialization->GetSourceURL()
2447 Объявляет — TArray<TSharedPtrTS<FDashMPD_UrlQueryInfoType>> UrlQueries;
2448 Вызывает DASHUrlHelpers::GetAllHierarchyUrlQueries(UrlQueries, MPDRepresentation, DASHUrlHelpers::EUrlQueryRequestType::Segment, true)
2450 Объявляет — TArray<DASHUrlHelpers::FDASHMediaURL> CandidateURLs;
2452 Объявляет — DASHUrlHelpers::FDASHMediaURL RootDocument;
2453 Записывает в RootDocument.URL значение MPDRepresentation->GetDocumentURL()
2455 Если (InPlayerSessionServices->GetContentSteeringHandler()->IsDVBDash())
2457   Записывает в RootDocument.CDN значение RootDocument.URL
2459 Записывает в RootDocument.DVBpriority значение 1
2460 Записывает в RootDocument.DVBweight значение 1
2461 Вызывает DASHUrlHelpers::GetAllCandidateBaseURLs(CandidateURLs, MPDRepresentation, RootDocument, InPlayerSessionServices->GetContentSteeringHandler()->IsDVBDash())
2463 Объявляет — TArray<FContentSteeringHandler::FCandidateURL> SteeringCandidates;
2464 Вызывает PrepareSteeringCandidates(SteeringCandidates, InPlayerSessionServices, RootDocument.URL, CandidateURLs, UrlQueries, FString())
2466 Объявляет — FString SteeringMessage;
2467 Объявляет — FContentSteeringHandler::FSelectedCandidateURL ChosenMedia = InPlayerSessionServices->GetContentSteeringHandler()->SelectBestCandidateFrom(SteeringMessage, FContentSteeringHandler::ESelectFor::Segment, SteeringCandidates);
2468 Если (ChosenMedia.MediaURL.URL.IsEmpty())
2470   Вызывает PostError(InPlayerSessionServices, SteeringMessage, ERRCODE_DASH_MPD_BAD_REPRESENTATION)
2471   Возвращает false
2475 Записывает в InOutSegmentInfo.MediaURL.Url значение ChosenMedia.MediaURL
2476 Записывает в InOutSegmentInfo.MediaURL.CustomHeader значение ChosenMedia.AdditionalParams.GetValue(DASHUrlHelpers::SteerOption_AnnexIRequestHeader).SafeGetFString()
2477 Записывает в InOutSegmentInfo.MediaURL.SteeringID значение ChosenMedia.SteeringID
2479 Если (InOutSegmentInfo.FirstByteOffset && InOutSegmentInfo.NumberOfBytes)
2481   Объявляет — ElectraHTTPStream::FHttpRange r;
2482   Вызывает r.SetStart(InOutSegmentInfo.FirstByteOffset)
2483   Вызывает r.SetEndIncluding(InOutSegmentInfo.FirstByteOffset + InOutSegmentInfo.NumberOfBytes - 1)
2484   Записывает в InOutSegmentInfo.MediaURL.Range значение r.GetString()
2485   Записывает в InOutSegmentInfo.MediaURL.Url.URL значение DASHUrlHelpers::ApplyAnnexEByteRange(InOutSegmentInfo.MediaURL.Url.URL, InOutSegmentInfo.MediaURL.Range, ChosenMedia.AdditionalParams.GetValue(DASHUrlHelpers::SteerOption_ByteRange).SafeGetFString())
2489 Если (InitializationSegmentURL.Len())
2491   Вызывает PrepareSteeringCandidates(SteeringCandidates, InPlayerSessionServices, RootDocument.URL, CandidateURLs, UrlQueries, InitializationSegmentURL)
2492   Объявляет — FContentSteeringHandler::FSelectedCandidateURL ChosenInit = InPlayerSessionServices->GetContentSteeringHandler()->SelectBestCandidateFrom(SteeringMessage, FContentSteeringHandler::ESelectFor::Segment, SteeringCandidates);
2493   Если (ChosenInit.MediaURL.URL.IsEmpty())
2495     Вызывает PostError(InPlayerSessionServices, SteeringMessage, ERRCODE_DASH_MPD_BAD_REPRESENTATION)
2496     Возвращает false
2500   Записывает в InOutSegmentInfo.InitializationURL.Url значение ChosenInit.MediaURL
2501   Записывает в InOutSegmentInfo.InitializationURL.CustomHeader значение ChosenInit.AdditionalParams.GetValue(DASHUrlHelpers::SteerOption_AnnexIRequestHeader).SafeGetFString()
2502   Записывает в InOutSegmentInfo.InitializationURL.SteeringID значение ChosenInit.SteeringID
2503   Записывает в InOutSegmentInfo.InitializationURL.Range значение InitializationSegmentURLRange
2504   Записывает в InOutSegmentInfo.InitializationURL.Url.URL значение DASHUrlHelpers::ApplyAnnexEByteRange(InOutSegmentInfo.InitializationURL.Url.URL, InOutSegmentInfo.InitializationURL.Range, ChosenInit.AdditionalParams.GetValue(DASHUrlHelpers::SteerOption_ByteRange).SafeGetFString())
2506 Иначе
2509   Записывает в InOutSegmentInfo.InitializationURL значение InOutSegmentInfo.MediaURL
2511   Записывает в InOutSegmentInfo.InitializationURL.Range значение InitializationSegmentURLRange
2512   Записывает в InOutSegmentInfo.InitializationURL.Url.URL значение DASHUrlHelpers::ApplyAnnexEByteRange(InOutSegmentInfo.InitializationURL.Url.URL, InOutSegmentInfo.InitializationURL.Range, ChosenMedia.AdditionalParams.GetValue(DASHUrlHelpers::SteerOption_ByteRange).SafeGetFString())
2519 Обновляет InOutSegmentInfo.ATO операцией += с ChosenMedia.AdditionalParams.GetValue(DASHUrlHelpers::SteerOption_ATO).SafeGetTimeValue(FTimeValue::GetZero())
2522 Записывает в InOutSegmentInfo.bLowLatencyChunkedEncodingExpected значение bAvailableAsLowLatency.GetWithDefault(false)
2523 Записывает в InOutSegmentInfo.ContainerType значение StreamContainerType == EStreamContainerType::ISO14496_12 ? FSegmentInformationCommon::EContainerType::ISO14496_12 : FSegmentInformationCommon::EContainerType::Matroska
2524 Возвращает true
```

<a id="sym-445108"></a>

## Electra::FManifestDASHInternal::FRepresentation::PrepareDownloadURLs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 2527 · function

```
bool Electra::FManifestDASHInternal::FRepresentation::PrepareDownloadURLs(IPlayerSessionServices * InPlayerSessionServices,FSegmentInformationCommon & InOutSegmentInfo,const TArray<TSharedPtrTS<FDashMPD_SegmentTemplateType>> & SegmentTemplate)
```

Границы Ctags · строки 2527–2640

```
2529 Объявляет — TSharedPtrTS<FDashMPD_RepresentationType> MPDRepresentation = Representation.Pin();
2533 Объявляет — FString MediaTemplate = GET_ATTR(SegmentTemplate, GetMediaTemplate(), Len(), FString());
2534 Если (MediaTemplate.Len() == 0)
2536   Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Representation \"%s\" provides no media template!"), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
2537   Возвращает false
2540 Объявляет — FString InitializationTemplate = GET_ATTR(SegmentTemplate, GetInitializationTemplate(), Len(), FString());
2541 Если (InitializationTemplate.Len() == 0)
2543   Объявляет — TSharedPtrTS<FDashMPD_URLType> Initialization = GET_ATTR(SegmentTemplate, GetInitialization(), IsValid(), TSharedPtrTS<FDashMPD_URLType>());
2544   Если (Initialization.IsValid())
2546     Записывает в InOutSegmentInfo.InitializationURL.Range значение Initialization->GetRange()
2547     Если (Initialization->GetSourceURL().IsEmpty())
2549       Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Representation \"%s\" provides no initialization segment!"), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
2550       Возвращает false
2553     Записывает в InitializationTemplate значение Initialization->GetSourceURL()
2558 Объявляет — FString MediaTemplateURL = ApplyTemplateStrings(MediaTemplate, InOutSegmentInfo.Number, InOutSegmentInfo.Time, InOutSegmentInfo.SubIndex);
2559 Объявляет — FString InitTemplateURL = ApplyTemplateStrings(InitializationTemplate, InOutSegmentInfo.Number, InOutSegmentInfo.Time, InOutSegmentInfo.SubIndex);
2562 Объявляет — TArray<TSharedPtrTS<FDashMPD_UrlQueryInfoType>> UrlQueries;
2563 Вызывает DASHUrlHelpers::GetAllHierarchyUrlQueries(UrlQueries, MPDRepresentation, DASHUrlHelpers::EUrlQueryRequestType::Segment, true)
2565 Объявляет — TArray<DASHUrlHelpers::FDASHMediaURL> CandidateURLs;
2567 Объявляет — DASHUrlHelpers::FDASHMediaURL RootDocument;
2568 Записывает в RootDocument.URL значение MPDRepresentation->GetDocumentURL()
2570 Если (InPlayerSessionServices->GetContentSteeringHandler()->IsDVBDash())
2572   Записывает в RootDocument.CDN значение RootDocument.URL
2574 Записывает в RootDocument.DVBpriority значение 1
2575 Записывает в RootDocument.DVBweight значение 1
2576 Вызывает DASHUrlHelpers::GetAllCandidateBaseURLs(CandidateURLs, MPDRepresentation, RootDocument, InPlayerSessionServices->GetContentSteeringHandler()->IsDVBDash())
2578 Объявляет — TArray<FContentSteeringHandler::FCandidateURL> SteeringCandidates;
2579 Вызывает PrepareSteeringCandidates(SteeringCandidates, InPlayerSessionServices, RootDocument.URL, CandidateURLs, UrlQueries, MediaTemplateURL)
2581 Объявляет — FString SteeringMessage;
2582 Объявляет — FContentSteeringHandler::FSelectedCandidateURL ChosenMedia = InPlayerSessionServices->GetContentSteeringHandler()->SelectBestCandidateFrom(SteeringMessage, FContentSteeringHandler::ESelectFor::Segment, SteeringCandidates);
2583 Если (ChosenMedia.MediaURL.URL.IsEmpty())
2585   Вызывает PostError(InPlayerSessionServices, SteeringMessage, ERRCODE_DASH_MPD_BAD_REPRESENTATION)
2586   Возвращает false
2590 Записывает в InOutSegmentInfo.MediaURL.Url значение ChosenMedia.MediaURL
2591 Записывает в InOutSegmentInfo.MediaURL.CustomHeader значение ChosenMedia.AdditionalParams.GetValue(DASHUrlHelpers::SteerOption_AnnexIRequestHeader).SafeGetFString()
2592 Записывает в InOutSegmentInfo.MediaURL.SteeringID значение ChosenMedia.SteeringID
2595 Цикл — for(int32 nf=0; nf<InOutSegmentInfo.NextMediaCMCDNumberTimes.Num(); ++nf)
2597   Объявляет — FString NextMediaURL = ApplyTemplateStrings(MediaTemplate, InOutSegmentInfo.NextMediaCMCDNumberTimes[nf].Number, InOutSegmentInfo.NextMediaCMCDNumberTimes[nf].Time, 0);
2599   Объявляет — TArray<FContentSteeringHandler::FCandidateURL> NextSteeringCandidates;
2600   Вызывает PrepareSteeringCandidates(NextSteeringCandidates, InPlayerSessionServices, RootDocument.URL, CandidateURLs, UrlQueries, NextMediaURL)
2601   Объявляет — FString DummyMessage;
2602   Объявляет — FContentSteeringHandler::FSelectedCandidateURL NextChosenMedia = InPlayerSessionServices->GetContentSteeringHandler()->SelectBestCandidateFrom(DummyMessage, FContentSteeringHandler::ESelectFor::Segment, NextSteeringCandidates);
2603   Если (NextChosenMedia.MediaURL.URL.IsEmpty())
2605     Выходит из ближайшего цикла или switch — break;
2607   Записывает в InOutSegmentInfo.NextMediaURLS.Emplace_GetRef().Url.URL значение NextChosenMedia.MediaURL.URL
2611 Если (!InitTemplateURL.IsEmpty())
2613   Вызывает PrepareSteeringCandidates(SteeringCandidates, InPlayerSessionServices, RootDocument.URL, CandidateURLs, UrlQueries, InitTemplateURL)
2614   Объявляет — FContentSteeringHandler::FSelectedCandidateURL ChosenInit = InPlayerSessionServices->GetContentSteeringHandler()->SelectBestCandidateFrom(SteeringMessage, FContentSteeringHandler::ESelectFor::Segment, SteeringCandidates);
2615   Если (ChosenInit.MediaURL.URL.IsEmpty())
2617     Вызывает PostError(InPlayerSessionServices, SteeringMessage, ERRCODE_DASH_MPD_BAD_REPRESENTATION)
2618     Возвращает false
2622   Записывает в InOutSegmentInfo.InitializationURL.Url значение ChosenInit.MediaURL
2623   Записывает в InOutSegmentInfo.InitializationURL.CustomHeader значение ChosenInit.AdditionalParams.GetValue(DASHUrlHelpers::SteerOption_AnnexIRequestHeader).SafeGetFString()
2624   Записывает в InOutSegmentInfo.InitializationURL.SteeringID значение ChosenInit.SteeringID
2628   Записывает в InOutSegmentInfo.InitializationURL.Url.URL значение DASHUrlHelpers::ApplyAnnexEByteRange(InOutSegmentInfo.InitializationURL.Url.URL, InOutSegmentInfo.InitializationURL.Range, ChosenInit.AdditionalParams.GetValue(DASHUrlHelpers::SteerOption_ByteRange).SafeGetFString())
2634 Обновляет InOutSegmentInfo.ATO операцией += с ChosenMedia.AdditionalParams.GetValue(DASHUrlHelpers::SteerOption_ATO).SafeGetTimeValue(FTimeValue::GetZero())
2637 Записывает в InOutSegmentInfo.bLowLatencyChunkedEncodingExpected значение bAvailableAsLowLatency.GetWithDefault(false)
2638 Записывает в InOutSegmentInfo.ContainerType значение StreamContainerType == EStreamContainerType::ISO14496_12 ? FSegmentInformationCommon::EContainerType::ISO14496_12 : FSegmentInformationCommon::EContainerType::Matroska
2639 Возвращает true
```

<a id="sym-445109"></a>

## Electra::FManifestDASHInternal::FRepresentation::ApplyTemplateStrings

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 2642 · function

```
FString Electra::FManifestDASHInternal::FRepresentation::ApplyTemplateStrings(FString TemplateURL,int64 InNumber,int64 InTime,int64 InSubIndex)
```

Границы Ctags · строки 2642–2732

```
2644 Объявляет — auto PrintWithWidth = [](int64 Value, int32 Width) -> FString { FString Out = FString::Printf(TEXT("%lld"), Value); while(Out.Len() < Width) { Out = TEXT("0") + Out; } return Out; };
2654 Объявляет — auto GetFormatWidth = [](FString In) -> int32 { int32 Width = 1; if (In.Len() && In[0] == TCHAR('%') && In[In.Len()-1] == TCHAR('d')) { LexFromString(Width, *In.Mid(1, In.Len()-2)); } return Width; };
2664 Объявляет — FString NewURL;
2665 Цикл с условием — while(!TemplateURL.IsEmpty())
2667   Объявляет — int32 tokenPos = INDEX_NONE;
2668   Если (!TemplateURL.FindChar(TCHAR('$'), tokenPos))
2670     Вызывает NewURL.Append(TemplateURL)
2671     Выходит из ближайшего цикла или switch — break;
2673   Иначе
2676     Если (tokenPos)
2678       Вызывает NewURL.Append(TemplateURL.Mid(0, tokenPos))
2681     Объявляет — int32 token2Pos = TemplateURL.Find(TEXT("$"), ESearchCase::CaseSensitive, ESearchDir::FromStart, tokenPos+1);
2682     Если (token2Pos != INDEX_NONE)
2684       Объявляет — FString token(TemplateURL.Mid(tokenPos+1, token2Pos-tokenPos-1));
2685       Вызывает TemplateURL.RightChopInline(token2Pos+1, EAllowShrinking::No)
2687       Если (token.IsEmpty())
2689         Вызывает NewURL.AppendChar(TCHAR('$'))
2692       Иначе
2692         Если (token.Equals(TEXT("RepresentationID")))
2694           Вызывает NewURL.Append(GetUniqueIdentifier())
2697         Иначе
2697           Если (token.StartsWith(TEXT("Number")))
2699             Вызывает NewURL.Append(PrintWithWidth(InNumber, GetFormatWidth(token.Mid(6))))
2702           Иначе
2702             Если (token.StartsWith(TEXT("Bandwidth")))
2704               Вызывает NewURL.Append(PrintWithWidth(GetBitrate(), GetFormatWidth(token.Mid(9))))
2707             Иначе
2707               Если (token.StartsWith(TEXT("Time")))
2709                 Вызывает NewURL.Append(PrintWithWidth(InTime, GetFormatWidth(token.Mid(4))))
2712               Иначе
2712                 Если (token.StartsWith(TEXT("SubNumber")))
2714                   Вызывает NewURL.Append(PrintWithWidth(InSubIndex, GetFormatWidth(token.Mid(9))))
2716                 Иначе
2719                   Вызывает NewURL.Empty()
2720                   Выходит из ближайшего цикла или switch — break;
2723     Иначе
2726       Вызывает NewURL.Empty()
2727       Выходит из ближайшего цикла или switch — break;
2731 Возвращает NewURL
```

<a id="sym-445110"></a>

## Electra::FManifestDASHInternal::FRepresentation::ApplyTemplateStrings::__anonae37abf10902

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 2645 · function

```
FString Electra::FManifestDASHInternal::FRepresentation::ApplyTemplateStrings::__anonae37abf10902(int64 Value, int32 Width)
```

Лямбда AST · строки 2645–2652

```
2644 Захват лямбды — []
2646 Объявляет — FString Out = FString::Printf(TEXT("%lld"), Value);
2647 Цикл с условием — while(Out.Len() < Width)
2649   Записывает в Out значение TEXT("0") + Out
2651 Возвращает Out
```

<a id="sym-445111"></a>

## Electra::FManifestDASHInternal::FRepresentation::ApplyTemplateStrings::__anonae37abf10a02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 2655 · function

```
int32 Electra::FManifestDASHInternal::FRepresentation::ApplyTemplateStrings::__anonae37abf10a02(FString In)
```

Лямбда AST · строки 2655–2662

```
2654 Захват лямбды — []
2656 Объявляет — int32 Width = 1;
2657 Если (In.Len() && In[0] == TCHAR('%') && In[In.Len()-1] == TCHAR('d'))
2659   Вызывает LexFromString(Width, *In.Mid(1, In.Len()-2))
2661 Возвращает Width
```

<a id="sym-445112"></a>

## Electra::FManifestDASHInternal::FRepresentation::CollectInbandEventStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 2734 · function

```
void Electra::FManifestDASHInternal::FRepresentation::CollectInbandEventStreams(IPlayerSessionServices * InPlayerSessionServices,FSegmentInformationCommon & InOutSegmentInfo)
```

Границы Ctags · строки 2734–2756

```
2736 Объявляет — TSharedPtrTS<FDashMPD_RepresentationType> MPDRepresentation = Representation.Pin();
2738 Объявляет — TArray<TSharedPtrTS<FDashMPD_EventStreamType>> EvS = MPDRepresentation->GetInbandEventStreams();
2739 Цикл — for(TSharedPtrTS<const IDashMPDElement> Parent = MPDRepresentation->GetParentElement(); Parent.IsValid(); Parent=Parent->GetParentElement())
2741   Если (Parent->GetElementType() == IDashMPDElement::EType::AdaptationSet)
2743     Вызывает EvS.Append(static_cast<const FDashMPD_AdaptationSetType*>(Parent.Get())->GetInbandEventStreams())
2744     Выходит из ближайшего цикла или switch — break;
2747 Цикл — for(int32 i=0; i<EvS.Num(); ++i)
2749   Объявляет — FSegmentInformationCommon::FInbandEventStream ibs;
2750   Записывает в ibs.SchemeIdUri значение EvS[i]->GetSchemeIdUri()
2751   Записывает в ibs.Value значение EvS[i]->GetValue()
2752   Записывает в ibs.PTO значение (int64) EvS[i]->GetPresentationTimeOffset().GetWithDefault(0)
2753   Записывает в ibs.Timescale значение EvS[i]->GetTimescale().GetWithDefault(1)
2754   Вызывает InOutSegmentInfo.InbandEventStreams.Emplace(MoveTemp(ibs))
```

<a id="sym-445113"></a>

## Electra::FManifestDASHInternal::FRepresentation::SetupProducerReferenceTimeInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 2758 · function

```
void Electra::FManifestDASHInternal::FRepresentation::SetupProducerReferenceTimeInfo(IPlayerSessionServices * InPlayerSessionServices,FSegmentInformationCommon & InOutSegmentInfo)
```

Границы Ctags · строки 2758–2762

```
2760 Записывает в InOutSegmentInfo.ProducerReferenceTimeInfos значение ProducerReferenceTimeInfos
2761 Вызывает DashUtils::GetPlayerOption(InPlayerSessionServices, InOutSegmentInfo.MeasureLatencyViaReferenceTimeInfoID, DASH::OptionKey_LatencyReferenceId, (int64)-1)
```

<a id="sym-445114"></a>

## Electra::FManifestDASHInternal::FRepresentation::FindSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 2766 · function

```
FManifestDASHInternal::FRepresentation::ESearchResult Electra::FManifestDASHInternal::FRepresentation::FindSegment(IPlayerSessionServices * InPlayerSessionServices,FSegmentInformationCommon & OutSegmentInfo,TArray<TWeakPtrTS<FMPDLoadRequestDASH>> & OutRemoteElementLoadRequests,const FSegmentSearchOption & InSearchOptions)
```

Границы Ctags · строки 2766–2903

```
2768 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_DASH_FindSegment)
2769 Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, DASH_FindSegment)
2778 Объявляет — TSharedPtrTS<FDashMPD_RepresentationType> MPDRepresentation = Representation.Pin();
2779 Если (!MPDRepresentation.IsValid())
2781   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::Gone
2783 Объявляет — TSharedPtrTS<FDashMPD_AdaptationSetType> MPDAdaptation = StaticCastSharedPtr<FDashMPD_AdaptationSetType>(MPDRepresentation->GetParentElement());
2784 Если (!MPDAdaptation.IsValid())
2786   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::Gone
2788 Объявляет — TSharedPtrTS<FDashMPD_PeriodType> MPDPeriod = StaticCastSharedPtr<FDashMPD_PeriodType>(MPDAdaptation->GetParentElement());
2789 Если (!MPDPeriod.IsValid())
2791   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::Gone
2793 Объявляет — TSharedPtrTS<FDashMPD_MPDType> MPD = StaticCastSharedPtr<FDashMPD_MPDType>(MPDPeriod->GetParentElement());
2794 Если (!MPD.IsValid())
2796   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::Gone
2803 Если (MPDRepresentation->GetSegmentList().IsValid() || MPDAdaptation->GetSegmentList().IsValid() || MPDPeriod->GetSegmentList().IsValid())
2805   Записывает в bIsUsable значение false
2806   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
2809 Объявляет — TArray<TSharedPtrTS<FDashMPD_SegmentBaseType>> SegmentBase({MPDRepresentation->GetSegmentBase(), MPDAdaptation->GetSegmentBase(), MPDPeriod->GetSegmentBase()});
2810 Объявляет — TArray<TSharedPtrTS<FDashMPD_SegmentTemplateType>> SegmentTemplate({MPDRepresentation->GetSegmentTemplate(), MPDAdaptation->GetSegmentTemplate(), MPDPeriod->GetSegmentTemplate()});
2812 Если (SegmentBase[0].IsValid() && SegmentTemplate[0].IsValid())
2814   Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Representation \"%s\" must have only one of <SegmentBase> or <SegmentTemplate>!"), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
2815   Записывает в bIsUsable значение false
2816   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
2819 Иначе
2819   Если (!SegmentBase[0].IsValid() && !SegmentTemplate[0].IsValid())
2822     Если (SegmentBase[1].IsValid() && SegmentTemplate[1].IsValid())
2824       Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Representation \"%s\" must only inherit one of <SegmentBase> or <SegmentTemplate> from enclosing AdaptationSet!"), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
2825       Записывает в bIsUsable значение false
2826       Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
2829     Иначе
2829       Если (!SegmentBase[1].IsValid() && !SegmentTemplate[1].IsValid())
2832         Если (SegmentBase[2].IsValid() && SegmentTemplate[2].IsValid())
2834           Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Representation \"%s\" must only inherit one of <SegmentBase> or <SegmentTemplate> from enclosing Period!"), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
2835           Записывает в bIsUsable значение false
2836           Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
2841 Если (IsSideloadedSubtitle())
2843   Возвращает SetupSideloadedFile(InPlayerSessionServices, OutSegmentInfo, InSearchOptions, MPDRepresentation)
2845 Иначе
2848   Вызывает SegmentBase.Remove(nullptr)
2849   Вызывает SegmentTemplate.Remove(nullptr)
2851   Если (SegmentBase.Num() == 0 && SegmentTemplate.Num() == 0)
2853     Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Representation \"%s\" does not have one of <SegmentBase> or <SegmentTemplate> anywhere in the MPD hierarchy!"), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
2854     Записывает в bIsUsable значение false
2855     Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
2858   Если (!InSearchOptions.bInitSegmentSetupOnly)
2860     Если (SegmentBase.Num())
2862       Если (GetStreamContainerType() == EStreamContainerType::ISO14496_12)
2864         Возвращает FindSegment_Base_MP4(InPlayerSessionServices, OutSegmentInfo, OutRemoteElementLoadRequests, InSearchOptions, MPDRepresentation, SegmentBase)
2866       Иначе
2866         Если (GetStreamContainerType() == EStreamContainerType::Matroska)
2868           Возвращает FindSegment_Base_MKV(InPlayerSessionServices, OutSegmentInfo, OutRemoteElementLoadRequests, InSearchOptions, MPDRepresentation, SegmentBase)
2870         Иначе
2872           Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Representation \"%s\" uses an unsupported media container format!"), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
2873           Записывает в bIsUsable значение false
2874           Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
2877     Иначе
2880       Объявляет — TSharedPtrTS<FDashMPD_SegmentTimelineType> SegmentTimeline = GET_ATTR(SegmentTemplate, GetSegmentTimeline(), IsValid(), TSharedPtrTS<FDashMPD_SegmentTimelineType>());
2881       Если (SegmentTimeline.IsValid())
2883         Возвращает FindSegment_Timeline(InPlayerSessionServices, OutSegmentInfo, OutRemoteElementLoadRequests, InSearchOptions, MPDRepresentation, SegmentTemplate, SegmentTimeline)
2885       Иначе
2887         Возвращает FindSegment_Template(InPlayerSessionServices, OutSegmentInfo, OutRemoteElementLoadRequests, InSearchOptions, MPDRepresentation, SegmentTemplate)
2891   Иначе
2893     Если (SegmentBase.Num())
2895       Возвращает PrepareDownloadURLs(InPlayerSessionServices, OutSegmentInfo, SegmentBase) ? FManifestDASHInternal::FRepresentation::ESearchResult::Found : FManifestDASHInternal::FRepresentation::ESearchResult::BadType
2897     Иначе
2899       Возвращает PrepareDownloadURLs(InPlayerSessionServices, OutSegmentInfo, SegmentTemplate) ? FManifestDASHInternal::FRepresentation::ESearchResult::Found : FManifestDASHInternal::FRepresentation::ESearchResult::BadType
```

<a id="sym-445115"></a>

## Electra::FManifestDASHInternal::FRepresentation::FindSegment_Base_MP4

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 2906 · function

```
FManifestDASHInternal::FRepresentation::ESearchResult Electra::FManifestDASHInternal::FRepresentation::FindSegment_Base_MP4(IPlayerSessionServices * InPlayerSessionServices,FSegmentInformationCommon & OutSegmentInfo,TArray<TWeakPtrTS<FMPDLoadRequestDASH>> & OutRemoteElementLoadRequests,const FSegmentSearchOption & InSearchOptions,const TSharedPtrTS<FDashMPD_RepresentationType> & MPDRepresentation,const TArray<TSharedPtrTS<FDashMPD_SegmentBaseType>> & SegmentBase)
```

Границы Ctags · строки 2906–3159

```
2908 Если (!bIsUsable)
2910   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
2912 Объявляет — ESearchResult SegIndexResult = PrepareSegmentIndex(InPlayerSessionServices, SegmentBase, OutRemoteElementLoadRequests, InSearchOptions);
2913 Если (SegIndexResult != ESearchResult::Found)
2915   Возвращает SegIndexResult
2917 Если (!SIDXBox.IsValid())
2919   Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("A segment index is required for Representation \"%s\""), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
2920   Записывает в bIsUsable значение false
2921   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
2923 Объявляет — uint32 SidxTimescale = SIDXBox->GetTimescale();
2924 Если (SidxTimescale == 0)
2926   Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Timescale of segment index for Representation \"%s\" is invalid!"), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
2927   Записывает в bIsUsable значение false
2928   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
2933 Объявляет — uint64 PTO = GET_ATTR(SegmentBase, GetPresentationTimeOffset(), IsSet(), TMediaOptionalValue<uint64>(0)).Value();
2934 Объявляет — uint32 MPDTimescale = GET_ATTR(SegmentBase, GetTimescale(), IsSet(), TMediaOptionalValue<uint32>(1)).Value();
2936 Если (PTO && MPDTimescale != SidxTimescale && !bWarnedAboutTimescale)
2938   Записывает в bWarnedAboutTimescale значение true
2939   Вызывает LogMessage(InPlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Representation timescale (%u) in MPD is not equal to timescale used in the segment index (%u) for Representation \"%s\"."), MPDTimescale, SidxTimescale, *MPDRepresentation->GetID()))
2941 Объявляет — FTimeValue ATO = CalculateSegmentAvailabilityTimeOffset(SegmentBase);
2948 Объявляет — int64 MediaLocalSearchTime = InSearchOptions.PeriodLocalTime.GetAsTimebase(SidxTimescale) + PTO;
2949 Если (MediaLocalSearchTime < 0)
2951   Записывает в MediaLocalSearchTime значение 0
2953 Объявляет — int64 MediaLocalPeriodEnd = InSearchOptions.PeriodDuration.IsValid() && !InSearchOptions.PeriodDuration.IsInfinity() ? InSearchOptions.PeriodDuration.GetAsTimebase(SidxTimescale) + PTO : TNumericLimits<int64>::Max();
2954 Объявляет — int64 MediaLocalPresentationEnd = InSearchOptions.PeriodPresentationEnd.IsValid() && !InSearchOptions.PeriodPresentationEnd.IsInfinity() ? InSearchOptions.PeriodPresentationEnd.GetAsTimebase(SidxTimescale) + PTO : TNumericLimits<int64>::Max();
2955 Объявляет — int64 MediaLocalEndTime = Utils::Min(MediaLocalPeriodEnd, MediaLocalPresentationEnd);
2956 Если (MediaLocalSearchTime >= MediaLocalEndTime)
2958   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::PastEOS
2965 Объявляет — int64 EarliestPresentationTime = SIDXBox->GetEarliestPresentationTime();
2966 Объявляет — int64 CurrentT = EarliestPresentationTime;
2967 Объявляет — int32 CurrentN, StartNumber=0, EndNumber=SIDXBox->GetEntries().Num();
2968 Объявляет — int32 CurrentD = 0;
2969 Объявляет — int64 PreviousT = CurrentT;
2970 Объявляет — int32 PreviousD = 0;
2971 Объявляет — int32 PreviousN = 0;
2972 Объявляет — int64 CurrentOffset = 0;
2973 Объявляет — int64 PreviousOffset = 0;
2974 Объявляет — bool bFound = false;
2975 Цикл — for(CurrentN=0; CurrentN<EndNumber; ++CurrentN)
2977   Объявляет — const MP4Boxes::FMP4BoxSIDX::FEntry& SegmentInfo = SIDXBox->GetEntries()[CurrentN];
2980   Если (SegmentInfo.IsReferenceType)
2982     Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Segment index for Representation \"%s\" must directly reference the media, not another index!"), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
2983     Записывает в bIsUsable значение false
2984     Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
2986   Иначе
2986     Если (SegmentInfo.StartsWithSAP == 0)
2988       Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Segment index for Representation \"%s\" must have starts_with_sap set!"), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
2989       Записывает в bIsUsable значение false
2990       Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
2999     Иначе
2999       Если (SegmentInfo.SAPType != 1 && SegmentInfo.SAPType != 2)
3001         Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Segment index for Representation \"%s\" must have SAP_type 1 or 2 only!"), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
3002         Записывает в bIsUsable значение false
3003         Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
3016   Записывает в CurrentD значение SegmentInfo.SubSegmentDuration
3018   Если (CurrentT >= MediaLocalSearchTime)
3020     Записывает в bFound значение true
3023     Если (InSearchOptions.SearchType == IManifest::ESearchType::Closest)
3026       Если (CurrentN > StartNumber)
3028         Если (MediaLocalSearchTime - PreviousT < CurrentT - MediaLocalSearchTime)
3030           Операция — --CurrentN
3031           Записывает в CurrentD значение PreviousD
3032           Записывает в CurrentT значение PreviousT
3033           Записывает в CurrentOffset значение PreviousOffset
3036       Выходит из ближайшего цикла или switch — break;
3038     Иначе
3038       Если (InSearchOptions.SearchType == IManifest::ESearchType::After || InSearchOptions.SearchType == IManifest::ESearchType::StrictlyAfter)
3044         Если (CurrentT >= MediaLocalEndTime)
3046           Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::PastEOS
3048         Выходит из ближайшего цикла или switch — break;
3050       Иначе
3050         Если (InSearchOptions.SearchType == IManifest::ESearchType::Same || InSearchOptions.SearchType == IManifest::ESearchType::Before)
3055           Если (CurrentT > MediaLocalSearchTime && CurrentN > StartNumber)
3058             Операция — --CurrentN
3059             Записывает в CurrentD значение PreviousD
3060             Записывает в CurrentT значение PreviousT
3061             Записывает в CurrentOffset значение PreviousOffset
3063           Выходит из ближайшего цикла или switch — break;
3065         Иначе
3065           Если (InSearchOptions.SearchType == IManifest::ESearchType::StrictlyBefore)
3070             Если (CurrentN > StartNumber)
3072               Операция — --CurrentN
3073               Записывает в CurrentD значение PreviousD
3074               Записывает в CurrentT значение PreviousT
3075               Записывает в CurrentOffset значение PreviousOffset
3077             Выходит из ближайшего цикла или switch — break;
3079           Иначе
3081             Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Unsupported segment search mode!")), ERRCODE_DASH_MPD_INTERNAL)
3082             Записывает в bIsUsable значение false
3083             Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
3086   Записывает в PreviousT значение CurrentT
3087   Записывает в PreviousN значение CurrentN
3088   Записывает в PreviousD значение CurrentD
3089   Записывает в PreviousOffset значение CurrentOffset
3090   Обновляет CurrentT операцией += с CurrentD
3091   Обновляет CurrentOffset операцией += с SegmentInfo.Size
3095 Если (!bFound && CurrentT >= MediaLocalSearchTime && CurrentN == EndNumber)
3097   Если (InSearchOptions.SearchType == IManifest::ESearchType::Closest || InSearchOptions.SearchType == IManifest::ESearchType::Same || InSearchOptions.SearchType == IManifest::ESearchType::Before || InSearchOptions.SearchType == IManifest::ESearchType::StrictlyBefore)
3099     Операция — --CurrentN
3100     Записывает в CurrentD значение PreviousD
3101     Записывает в CurrentT значение PreviousT
3102     Обновляет CurrentOffset операцией -= с SIDXBox->GetEntries()[CurrentN].Size
3103     Записывает в bFound значение true
3108 Если (bFound && CurrentT < MediaLocalEndTime)
3110   Записывает в OutSegmentInfo.Time значение CurrentT
3111   Записывает в OutSegmentInfo.PTO значение PTO
3112   Записывает в OutSegmentInfo.Duration значение CurrentD
3113   Записывает в OutSegmentInfo.Number значение CurrentN
3114   Записывает в OutSegmentInfo.NumberOfBytes значение SIDXBox->GetEntries()[CurrentN].Size
3115   Записывает в OutSegmentInfo.FirstByteOffset значение SIDXBox->GetFirstOffset() + SegmentIndexRangeStart + SegmentIndexRangeSize + CurrentOffset
3116   Записывает в OutSegmentInfo.MediaLocalFirstAUTime значение OutSegmentInfo.MediaLocalFirstPTS = MediaLocalSearchTime
3117   Записывает в OutSegmentInfo.MediaLocalLastAUTime значение MediaLocalEndTime
3118   Записывает в OutSegmentInfo.Timescale значение SidxTimescale
3119   Записывает в OutSegmentInfo.ATO значение ATO
3120   Записывает в OutSegmentInfo.bIsLastInPeriod значение CurrentT + CurrentD >= MediaLocalEndTime
3121   Записывает в OutSegmentInfo.bFrameAccuracyRequired значение InSearchOptions.bFrameAccurateSearch
3123   Если (!OutSegmentInfo.bIsLastInPeriod && InPlayerSessionServices->GetCMCDHandler()->IsEnabled())
3125     Объявляет — int64 cbo = OutSegmentInfo.FirstByteOffset + OutSegmentInfo.NumberOfBytes;
3126     Объявляет — int64 nlt = CurrentT + CurrentD;
3127     Цикл — for(int32 jj=CurrentN+1; jj<EndNumber && nlt<MediaLocalEndTime; ++jj)
3129       Объявляет — int64 nss = SIDXBox->GetEntries()[jj].Size;
3130       Объявляет — int64 nsd = SIDXBox->GetEntries()[jj].SubSegmentDuration;
3131       Объявляет — int64 NextSegStart = cbo;
3132       Объявляет — int64 NextSegEnd = cbo + nss - 1;
3133       Записывает в OutSegmentInfo.NextMediaURLS.Emplace_GetRef().Range значение FString::Printf(TEXT("%lld-%lld"), (long long int)NextSegStart, (long long int)NextSegEnd)
3134       Если (OutSegmentInfo.NextMediaURLS.Num() >= MAX_NEXT_SEGMENTS_FOR_CMCD)
3136         Выходит из ближайшего цикла или switch — break;
3138       Обновляет cbo операцией += с nss
3139       Обновляет nlt операцией += с nsd
3143   Вызывает CollectInbandEventStreams(InPlayerSessionServices, OutSegmentInfo)
3144   Вызывает SetupProducerReferenceTimeInfo(InPlayerSessionServices, OutSegmentInfo)
3145   Если (!PrepareDownloadURLs(InPlayerSessionServices, OutSegmentInfo, SegmentBase))
3147     Записывает в bIsUsable значение false
3148     Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
3150   Иначе
3152     Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::Found
3155 Иначе
3157   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::PastEOS
```

<a id="sym-445116"></a>

## Electra::FManifestDASHInternal::FRepresentation::FindSegment_Base_MKV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 3162 · function

```
FManifestDASHInternal::FRepresentation::ESearchResult Electra::FManifestDASHInternal::FRepresentation::FindSegment_Base_MKV(IPlayerSessionServices * InPlayerSessionServices,FSegmentInformationCommon & OutSegmentInfo,TArray<TWeakPtrTS<FMPDLoadRequestDASH>> & OutRemoteElementLoadRequests,const FSegmentSearchOption & InSearchOptions,const TSharedPtrTS<FDashMPD_RepresentationType> & MPDRepresentation,const TArray<TSharedPtrTS<FDashMPD_SegmentBaseType>> & SegmentBase)
```

Границы Ctags · строки 3162–3259

```
3164 Объявляет — ESearchResult SegIndexResult = PrepareSegmentIndex(InPlayerSessionServices, SegmentBase, OutRemoteElementLoadRequests, InSearchOptions);
3165 Если (SegIndexResult != ESearchResult::Found)
3167   Возвращает SegIndexResult
3169 Если (!SegmentMKV.IsValid())
3171   Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("A segment index is required for Representation \"%s\""), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
3172   Записывает в bIsUsable значение false
3173   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
3175 Если (SegmentMKV->GetNumberOfTracks() <= 0)
3177   Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Representation \"%s\" contains no usable track"), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
3178   Записывает в bIsUsable значение false
3179   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
3181 Иначе
3181   Если (SegmentMKV->GetNumberOfTracks() > 1)
3183     Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Representation \"%s\" contains more than one track"), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
3184     Записывает в bIsUsable значение false
3185     Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
3190 Объявляет — int64 PTO = 0;
3191 Объявляет — FTimeValue ATO = CalculateSegmentAvailabilityTimeOffset(SegmentBase);
3194 Объявляет — uint32 MPDTimescale = GET_ATTR(SegmentBase, GetTimescale(), IsSet(), TMediaOptionalValue<uint32>(1)).Value();
3195 Объявляет — uint64 pto = GET_ATTR(SegmentBase, GetPresentationTimeOffset(), IsSet(), TMediaOptionalValue<uint64>(0)).Value();
3196 Объявляет — FTimeFraction ptof(pto, MPDTimescale);
3197 Записывает в PTO значение ptof.GetAsTimebase(10000000)
3204 Объявляет — int64 MediaLocalSearchTime = InSearchOptions.PeriodLocalTime.GetAsHNS() + PTO;
3205 Если (MediaLocalSearchTime < 0)
3207   Записывает в MediaLocalSearchTime значение 0
3209 Объявляет — int64 MediaLocalPeriodEnd = InSearchOptions.PeriodDuration.IsValid() && !InSearchOptions.PeriodDuration.IsInfinity() ? InSearchOptions.PeriodDuration.GetAsHNS() + PTO : TNumericLimits<int64>::Max();
3210 Объявляет — int64 MediaLocalPresentationEnd = InSearchOptions.PeriodPresentationEnd.IsValid() && !InSearchOptions.PeriodPresentationEnd.IsInfinity() ? InSearchOptions.PeriodPresentationEnd.GetAsHNS() + PTO : TNumericLimits<int64>::Max();
3211 Объявляет — int64 MediaLocalEndTime = Utils::Min(MediaLocalPeriodEnd, MediaLocalPresentationEnd);
3212 Если (MediaLocalSearchTime >= MediaLocalEndTime)
3214   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::PastEOS
3217 Объявляет — const IParserMKV::ITrack* Track = SegmentMKV->GetTrackByIndex(0);
3218 Если (!Track)
3220   Записывает в bIsUsable значение false
3221   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
3223 Объявляет — TSharedPtrTS<IParserMKV::ICueIterator> TrackIt(Track->CreateCueIterator());
3224 Объявляет — IParserMKV::ICueIterator::ESearchMode SearchMode = InSearchOptions.SearchType == IManifest::ESearchType::After || InSearchOptions.SearchType == IManifest::ESearchType::StrictlyAfter ? IParserMKV::ICueIterator::ESearchMode::After : InSearchOptions.SearchType == IManifest::ESearchType::Before || InSearchOptions.SearchType == IManifest::ESearchType::StrictlyBefore ? IParserMKV::ICueIterator::ESearchMode::Before : IParserMKV::ICueIterator::ESearchMode::Closest;
3228 Объявляет — UEMediaError Error;
3229 Записывает в Error значение TrackIt->StartAtTime(FTimeValue(MediaLocalSearchTime), SearchMode)
3231 Если (Error == UEMEDIA_ERROR_OK)
3233   Записывает в OutSegmentInfo.Time значение TrackIt->GetTimestamp().GetAsHNS()
3234   Записывает в OutSegmentInfo.PTO значение PTO
3235   Записывает в OutSegmentInfo.Duration значение TrackIt->GetClusterDuration().GetAsHNS()
3236   Записывает в OutSegmentInfo.Number значение TrackIt->GetUniqueID()
3237   Записывает в OutSegmentInfo.NumberOfBytes значение TrackIt->GetClusterFileSize()
3238   Записывает в OutSegmentInfo.FirstByteOffset значение TrackIt->GetClusterFileOffset()
3239   Записывает в OutSegmentInfo.MediaLocalFirstAUTime значение OutSegmentInfo.MediaLocalFirstPTS = MediaLocalSearchTime
3240   Записывает в OutSegmentInfo.MediaLocalLastAUTime значение MediaLocalEndTime
3241   Записывает в OutSegmentInfo.Timescale значение 10000000
3242   Записывает в OutSegmentInfo.ATO значение ATO
3243   Записывает в OutSegmentInfo.bIsLastInPeriod значение TrackIt->IsLastCluster() || (TrackIt->GetTimestamp() + TrackIt->GetClusterDuration()).GetAsHNS() >= MediaLocalEndTime
3244   Записывает в OutSegmentInfo.bFrameAccuracyRequired значение InSearchOptions.bFrameAccurateSearch
3245   Если (!PrepareDownloadURLs(InPlayerSessionServices, OutSegmentInfo, SegmentBase))
3247     Записывает в bIsUsable значение false
3248     Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
3250   Иначе
3252     Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::Found
3255 Иначе
3257   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::PastEOS
```

<a id="sym-445117"></a>

## Electra::FManifestDASHInternal::FRepresentation::FindSegment_Template

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 3261 · function

```
FManifestDASHInternal::FRepresentation::ESearchResult Electra::FManifestDASHInternal::FRepresentation::FindSegment_Template(IPlayerSessionServices * InPlayerSessionServices,FSegmentInformationCommon & OutSegmentInfo,TArray<TWeakPtrTS<FMPDLoadRequestDASH>> & OutRemoteElementLoadRequests,const FSegmentSearchOption & InSearchOptions,const TSharedPtrTS<FDashMPD_RepresentationType> & MPDRepresentation,const TArray<TSharedPtrTS<FDashMPD_SegmentTemplateType>> & SegmentTemplate)
```

Границы Ctags · строки 3261–3422

```
3263 Объявляет — uint64 PTO = GET_ATTR(SegmentTemplate, GetPresentationTimeOffset(), IsSet(), TMediaOptionalValue<uint64>(0)).Value();
3264 Объявляет — uint32 MPDTimescale = GET_ATTR(SegmentTemplate, GetTimescale(), IsSet(), TMediaOptionalValue<uint32>(1)).Value();
3265 Объявляет — uint32 StartNumber = GET_ATTR(SegmentTemplate, GetStartNumber(), IsSet(), TMediaOptionalValue<uint32>(1)).Value();
3266 Объявляет — TMediaOptionalValue<uint32> EndNumber = GET_ATTR(SegmentTemplate, GetEndNumber(), IsSet(), TMediaOptionalValue<uint32>());
3267 Объявляет — TMediaOptionalValue<uint32> Duration = GET_ATTR(SegmentTemplate, GetDuration(), IsSet(), TMediaOptionalValue<uint32>());
3268 Объявляет — TMediaOptionalValue<int32> EptDelta = GET_ATTR(SegmentTemplate, GetEptDelta(), IsSet(), TMediaOptionalValue<int32>());
3269 Объявляет — FTimeValue ATO = CalculateSegmentAvailabilityTimeOffset(SegmentTemplate);
3274 Если (MPDTimescale == 0)
3276   Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Timescale for Representation \"%s\" is invalid!"), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
3277   Записывает в bIsUsable значение false
3278   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
3280 Иначе
3280   Если (MPDTimescale == 1 && !bWarnedAboutTimescale)
3282     Записывает в bWarnedAboutTimescale значение true
3283     Вызывает LogMessage(InPlayerSessionServices, IInfoLog::ELevel::Verbose, FString::Printf(TEXT("Timescale for Representation \"%s\" is given as 1. Is this intended?"), *MPDRepresentation->GetID()))
3287 Если (!Duration.IsSet() || Duration.Value() == 0)
3289   Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Representation \"%s\" has no valid segment duration!"), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
3290   Записывает в bIsUsable значение false
3291   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
3293 Объявляет — uint32 SegmentDuration = Duration.Value();
3297 Объявляет — int64 MediaLocalSearchTime = InSearchOptions.PeriodLocalTime.GetAsTimebase(MPDTimescale);
3300 Объявляет — int32 EPTdelta = EptDelta.GetWithDefault(0);
3301 Обновляет MediaLocalSearchTime операцией -= с EPTdelta
3302 Если (MediaLocalSearchTime < 0)
3304   Записывает в MediaLocalSearchTime значение 0
3307 Объявляет — int64 MediaLocalPeriodEnd = InSearchOptions.PeriodDuration.IsValid() && !InSearchOptions.PeriodDuration.IsInfinity() ? InSearchOptions.PeriodDuration.GetAsTimebase(MPDTimescale) - EPTdelta : TNumericLimits<int64>::Max();
3308 Объявляет — int64 MediaLocalPresentationEnd = InSearchOptions.PeriodPresentationEnd.IsValid() && !InSearchOptions.PeriodPresentationEnd.IsInfinity() ? InSearchOptions.PeriodPresentationEnd.GetAsTimebase(MPDTimescale) : TNumericLimits<int64>::Max();
3309 Объявляет — int64 MediaLocalEndTime = Utils::Min(MediaLocalPeriodEnd, MediaLocalPresentationEnd);
3310 Объявляет — uint32 MaxSegmentsInPeriod = MediaLocalEndTime == TNumericLimits<int64>::Max() ? TNumericLimits<uint32>::Max() : (uint32)((MediaLocalEndTime + SegmentDuration - 1) / SegmentDuration);
3314 Если (EndNumber.IsSet())
3316   Если ((int64)MaxSegmentsInPeriod > (int64)EndNumber.Value() - StartNumber + 1)
3318     Записывает в MaxSegmentsInPeriod значение (uint32)((int64)EndNumber.Value() - StartNumber + 1)
3323 Объявляет — uint32 SegmentNum = MediaLocalSearchTime / SegmentDuration;
3324 Объявляет — uint32 SegDurRemainder = MediaLocalSearchTime - SegmentNum * SegmentDuration;
3326 Если (InSearchOptions.SearchType == IManifest::ESearchType::Closest)
3332   Если (SegDurRemainder > SegmentDuration / 2 && SegmentNum+1 < MaxSegmentsInPeriod)
3334     Операция — ++SegmentNum
3337 Иначе
3337   Если (InSearchOptions.SearchType == IManifest::ESearchType::After || InSearchOptions.SearchType == IManifest::ESearchType::StrictlyAfter)
3345     Если (SegDurRemainder)
3347       Операция — ++SegmentNum
3350   Иначе
3350     Если (InSearchOptions.SearchType == IManifest::ESearchType::Same || InSearchOptions.SearchType == IManifest::ESearchType::Before)
3357     Иначе
3357       Если (InSearchOptions.SearchType == IManifest::ESearchType::StrictlyBefore)
3362         Если (SegmentNum > 0)
3364           Операция — --SegmentNum
3367       Иначе
3369         Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Unsupported segment search mode!")), ERRCODE_DASH_MPD_INTERNAL)
3370         Записывает в bIsUsable значение false
3371         Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
3375 Если (SegmentNum >= MaxSegmentsInPeriod)
3377   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::PastEOS
3380 Записывает в OutSegmentInfo.Time значение PTO + EPTdelta + SegmentNum * (int64)SegmentDuration
3381 Записывает в OutSegmentInfo.PTO значение PTO
3382 Записывает в OutSegmentInfo.EPTdelta значение EPTdelta
3383 Записывает в OutSegmentInfo.Duration значение SegmentDuration
3384 Записывает в OutSegmentInfo.Number значение StartNumber + SegmentNum
3385 Записывает в OutSegmentInfo.MediaLocalFirstAUTime значение OutSegmentInfo.MediaLocalFirstPTS = MediaLocalSearchTime + PTO
3386 Если ((OutSegmentInfo.MediaLocalLastAUTime = MediaLocalEndTime + PTO) < 0)
3388   Записывает в OutSegmentInfo.MediaLocalLastAUTime значение TNumericLimits<int64>::Max()
3390 Записывает в OutSegmentInfo.Timescale значение MPDTimescale
3391 Записывает в OutSegmentInfo.bMayBeMissing значение SegmentNum + 1 >= MaxSegmentsInPeriod
3392 Записывает в OutSegmentInfo.bIsLastInPeriod значение OutSegmentInfo.bMayBeMissing && InSearchOptions.bHasFollowingPeriod
3393 Записывает в OutSegmentInfo.bFrameAccuracyRequired значение InSearchOptions.bFrameAccurateSearch
3394 Записывает в OutSegmentInfo.ATO значение ATO
3397 Если (!OutSegmentInfo.bIsLastInPeriod && InPlayerSessionServices->GetCMCDHandler()->IsEnabled())
3399   Цикл — for(uint32 jj=SegmentNum+1; jj<MaxSegmentsInPeriod; ++jj)
3401     Объявляет — auto& nxt = OutSegmentInfo.NextMediaCMCDNumberTimes.Emplace_GetRef();
3402     Записывает в nxt.Number значение StartNumber + jj
3403     Записывает в nxt.Time значение PTO + EPTdelta + jj * (int64)SegmentDuration
3404     Если (OutSegmentInfo.NextMediaCMCDNumberTimes.Num() >= MAX_NEXT_SEGMENTS_FOR_CMCD)
3406       Выходит из ближайшего цикла или switch — break;
3411 Вызывает CollectInbandEventStreams(InPlayerSessionServices, OutSegmentInfo)
3412 Вызывает SetupProducerReferenceTimeInfo(InPlayerSessionServices, OutSegmentInfo)
3413 Если (!PrepareDownloadURLs(InPlayerSessionServices, OutSegmentInfo, SegmentTemplate))
3415   Записывает в bIsUsable значение false
3416   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
3418 Иначе
3420   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::Found
```

<a id="sym-445118"></a>

## Electra::FManifestDASHInternal::FRepresentation::FindSegment_Timeline

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 3424 · function

```
FManifestDASHInternal::FRepresentation::ESearchResult Electra::FManifestDASHInternal::FRepresentation::FindSegment_Timeline(IPlayerSessionServices * InPlayerSessionServices,FSegmentInformationCommon & OutSegmentInfo,TArray<TWeakPtrTS<FMPDLoadRequestDASH>> & OutRemoteElementLoadRequests,const FSegmentSearchOption & InSearchOptions,const TSharedPtrTS<FDashMPD_RepresentationType> & MPDRepresentation,const TArray<TSharedPtrTS<FDashMPD_SegmentTemplateType>> & SegmentTemplate,const TSharedPtrTS<FDashMPD_SegmentTimelineType> & SegmentTimeline)
```

Границы Ctags · строки 3424–3814

```
3427 Объявляет — auto Selements = SegmentTimeline->GetS_Elements();
3428 Если (Selements.Num() == 0)
3430   Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Representation \"%s\" has an empty <SegmentTimeline>!"), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
3431   Записывает в bIsUsable значение false
3432   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
3434 Иначе
3434   Если (!Selements[0].HaveD)
3436     Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Representation \"%s\" <SegmentTimeline> does not have mandatory 'd' element!"), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
3437     Записывает в bIsUsable значение false
3438     Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
3441 Объявляет — uint64 PTO = GET_ATTR(SegmentTemplate, GetPresentationTimeOffset(), IsSet(), TMediaOptionalValue<uint64>(0)).Value();
3442 Объявляет — uint32 MPDTimescale = GET_ATTR(SegmentTemplate, GetTimescale(), IsSet(), TMediaOptionalValue<uint32>(1)).Value();
3443 Объявляет — uint32 StartNumber = GET_ATTR(SegmentTemplate, GetStartNumber(), IsSet(), TMediaOptionalValue<uint32>(1)).Value();
3444 Объявляет — uint32 EndNumber = GET_ATTR(SegmentTemplate, GetEndNumber(), IsSet(), TMediaOptionalValue<uint32>(~0U)).Value();
3446 Объявляет — FTimeValue ATO = CalculateSegmentAvailabilityTimeOffset(SegmentTemplate);
3451 Если (MPDTimescale == 0)
3453   Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Timescale for Representation \"%s\" is invalid!"), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
3454   Записывает в bIsUsable значение false
3455   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
3457 Иначе
3457   Если (MPDTimescale == 1 && !bWarnedAboutTimescale)
3459     Записывает в bWarnedAboutTimescale значение true
3460     Вызывает LogMessage(InPlayerSessionServices, IInfoLog::ELevel::Verbose, FString::Printf(TEXT("Timescale for Representation \"%s\" is given as 1. Is this intended?"), *MPDRepresentation->GetID()))
3464 Объявляет — int64 MediaLocalSearchTime = InSearchOptions.PeriodLocalTime.GetAsTimebase(MPDTimescale) + PTO;
3465 Если (MediaLocalSearchTime < 0)
3467   Записывает в MediaLocalSearchTime значение 0
3469 Объявляет — int64 MediaLocalPeriodEnd = InSearchOptions.PeriodDuration.IsValid() && !InSearchOptions.PeriodDuration.IsInfinity() ? InSearchOptions.PeriodDuration.GetAsTimebase(MPDTimescale) + PTO : TNumericLimits<int64>::Max();
3470 Объявляет — int64 MediaLocalPresentationEnd = InSearchOptions.PeriodPresentationEnd.IsValid() && !InSearchOptions.PeriodPresentationEnd.IsInfinity() ? InSearchOptions.PeriodPresentationEnd.GetAsTimebase(MPDTimescale) + PTO : TNumericLimits<int64>::Max();
3471 Объявляет — int64 MediaLocalEndTime = Utils::Min(MediaLocalPeriodEnd, MediaLocalPresentationEnd);
3478 Объявляет — int64 CurrentT = Selements[0].HaveT ? Selements[0].T : 0;
3479 Объявляет — int64 CurrentN = Selements[0].HaveN ? Selements[0].N : StartNumber;
3480 Объявляет — int32 CurrentR = Selements[0].HaveR ? Selements[0].R : 0;
3481 Объявляет — int64 CurrentD = Selements[0].D;
3482 Объявляет — int32 nIndex = 0;
3483 Объявляет — bool bIsCurrentlyAGap = false;
3485 Объявляет — bool bFound = false;
3486 Объявляет — bool bFirstContentMissing = false;
3488 Если (CurrentT > MediaLocalSearchTime)
3494   Объявляет — double MissingContentDuration = FTimeValue(CurrentT - MediaLocalSearchTime, MPDTimescale).GetAsSeconds();
3495   Если (MissingContentDuration > 0.1 && !bWarnedAboutTimelineStartGap)
3497     Записывает в bWarnedAboutTimelineStartGap значение true
3498     Вызывает LogMessage(InPlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Representation \"%s\" <SegmentTimeline> starts with %.3f seconds of missing content that will be skipped over and might lead to playback issues."), *MPDRepresentation->GetID(), MissingContentDuration))
3500   Записывает в bFound значение true
3501   Записывает в bFirstContentMissing значение true
3503 Иначе
3505   Объявляет — int64 PreviousD = CurrentD;
3506   Объявляет — int64 PreviousN = CurrentN - 1;
3507   Объявляет — int64 PreviousT = CurrentT - CurrentD;
3508   Цикл — for(nIndex=0; nIndex<Selements.Num(); ++nIndex)
3510     Если (!Selements[nIndex].HaveD)
3512       Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Representation \"%s\" <SegmentTimeline> does not have mandatory 'd' element!"), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
3513       Записывает в bIsUsable значение false
3514       Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
3517     Записывает в CurrentT значение Selements[nIndex].HaveT ? Selements[nIndex].T : CurrentT
3518     Записывает в CurrentN значение Selements[nIndex].HaveN ? Selements[nIndex].N : CurrentN
3519     Записывает в CurrentR значение Selements[nIndex].HaveR ? Selements[nIndex].R : 0
3520     Записывает в CurrentD значение Selements[nIndex].D
3522     Если (CurrentD == 0)
3524       Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Representation \"%s\" <SegmentTimeline> has an entry with 'd'=0, which is invalid."), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
3525       Записывает в bIsUsable значение false
3526       Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
3530     Если (CurrentN > MAX_uint32 && !bWarnedAboutTimelineNumberOverflow)
3532       Записывает в bWarnedAboutTimelineNumberOverflow значение true
3533       Вызывает LogMessage(InPlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Representation \"%s\" <SegmentTimeline> 'n' value exceeds unsignedInt (32 bits)."), *MPDRepresentation->GetID()))
3537     Если (CurrentN != PreviousN+1)
3539       Если (!bWarnedAboutInconsistentNumbering)
3541         Записывает в bWarnedAboutInconsistentNumbering значение true
3542         Вызывает LogMessage(InPlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Representation \"%s\" <SegmentTimeline> 'n' value %lld is not the expected %lld. This may cause playback issues"), *MPDRepresentation->GetID(), (long long int)CurrentN, (long long int)PreviousN+1))
3546     Записывает в bIsCurrentlyAGap значение false
3548     Объявляет — int64 ExpectedT = PreviousT + PreviousD;
3549     Если (CurrentT != ExpectedT)
3557       Если (FTimeValue(Utils::AbsoluteValue(CurrentT - ExpectedT), MPDTimescale).GetAsMilliseconds() >= 20)
3560         Если (CurrentT < ExpectedT)
3562           Если (!bWarnedAboutTimelineOverlap)
3564             Записывает в bWarnedAboutTimelineOverlap значение true
3565             Вызывает LogMessage(InPlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Representation \"%s\" <SegmentTimeline> 't' value %lld overlaps with preceeding segment (ends at %lld). This may cause playback issues"), *MPDRepresentation->GetID(), (long long int)CurrentT, (long long int)ExpectedT))
3568         Иначе
3576           Записывает в CurrentD значение CurrentT - ExpectedT
3577           Записывает в CurrentT значение ExpectedT
3578           Операция — --CurrentN
3579           Записывает в CurrentR значение 0
3580           Записывает в bIsCurrentlyAGap значение true
3582           Операция — --nIndex
3587     Если (CurrentR < 0)
3592       Объявляет — int64 EndTime = MediaLocalEndTime;
3593       Если (nIndex+1 < Selements.Num())
3595         Если (!Selements[nIndex+1].HaveT)
3597           Если (!bWarnedAboutTimelineNoTAfterNegativeR)
3599             Записывает в bWarnedAboutTimelineNoTAfterNegativeR значение true
3600             Вызывает LogMessage(InPlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Representation \"%s\" <SegmentTimeline> element following after a 'r'=-1 repeat count does not have a new 't' value!"), *MPDRepresentation->GetID()))
3603         Иначе
3605           Записывает в EndTime значение Selements[nIndex + 1].T
3609       Записывает в CurrentR значение (EndTime - CurrentT + CurrentD - 1) / CurrentD - 1
3611       Если (EndTime == TNumericLimits<int64>::Max())
3613         Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Representation \"%s\" <SegmentTimeline> repeats until infinity as last period is open-ended which is not currently supported."), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_INTERNAL)
3614         Записывает в bIsUsable значение false
3615         Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
3618       Если (CurrentR < 0)
3620         Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Representation \"%s\" <SegmentTimeline> repeat count of -1 failed to resolved to a positive value."), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_INTERNAL)
3621         Записывает в bIsUsable значение false
3622         Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
3626     Цикл с условием — while(!bFound && CurrentR >= 0)
3628       Если (CurrentT >= MediaLocalSearchTime)
3630         Записывает в bFound значение true
3632         Если (Selements[nIndex].HaveK)
3634           Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Representation \"%s\" <SegmentTimeline> uses 'k' element which is not currently supported!"), *MPDRepresentation->GetID()), ERRCODE_DASH_MPD_BAD_REPRESENTATION)
3635           Записывает в bIsUsable значение false
3636           Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
3639         Если (InSearchOptions.SearchType == IManifest::ESearchType::Closest)
3641           Если (CurrentN > StartNumber)
3643             Если (MediaLocalSearchTime - PreviousT < CurrentT - MediaLocalSearchTime)
3645               Операция — --CurrentN
3646               Записывает в CurrentD значение PreviousD
3647               Записывает в CurrentT значение PreviousT
3650           Выходит из ближайшего цикла или switch — break;
3652         Иначе
3652           Если (InSearchOptions.SearchType == IManifest::ESearchType::After || InSearchOptions.SearchType == IManifest::ESearchType::StrictlyAfter)
3658             Если (CurrentT >= MediaLocalEndTime)
3660               Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::PastEOS
3662             Выходит из ближайшего цикла или switch — break;
3664           Иначе
3664             Если (InSearchOptions.SearchType == IManifest::ESearchType::Same || InSearchOptions.SearchType == IManifest::ESearchType::Before)
3669               Если (CurrentT > MediaLocalSearchTime && CurrentN > StartNumber)
3672                 Операция — --CurrentN
3673                 Записывает в CurrentD значение PreviousD
3674                 Записывает в CurrentT значение PreviousT
3676               Выходит из ближайшего цикла или switch — break;
3678             Иначе
3678               Если (InSearchOptions.SearchType == IManifest::ESearchType::StrictlyBefore)
3683                 Если (CurrentN > StartNumber)
3685                   Операция — --CurrentN
3686                   Записывает в CurrentD значение PreviousD
3687                   Записывает в CurrentT значение PreviousT
3689                 Выходит из ближайшего цикла или switch — break;
3691               Иначе
3693                 Вызывает PostError(InPlayerSessionServices, FString::Printf(TEXT("Unsupported segment search mode!")), ERRCODE_DASH_MPD_INTERNAL)
3694                 Записывает в bIsUsable значение false
3695                 Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
3699       Если (bFound)
3701         Выходит из ближайшего цикла или switch — break;
3704       Записывает в PreviousT значение CurrentT
3705       Записывает в PreviousN значение CurrentN
3706       Записывает в PreviousD значение CurrentD
3707       Обновляет CurrentT операцией += с CurrentD
3708       Операция — ++CurrentN
3709       Операция — --CurrentR
3713     Если (!bFound && CurrentT >= MediaLocalSearchTime && nIndex+1 == Selements.Num())
3715       Если (InSearchOptions.SearchType == IManifest::ESearchType::Closest || InSearchOptions.SearchType == IManifest::ESearchType::Same || InSearchOptions.SearchType == IManifest::ESearchType::Before || InSearchOptions.SearchType == IManifest::ESearchType::StrictlyBefore)
3717         Операция — --CurrentN
3718         Записывает в CurrentD значение PreviousD
3719         Записывает в CurrentT значение PreviousT
3720         Записывает в CurrentR значение 0
3721         Записывает в bFound значение true
3725     Если (bFound)
3727       Выходит из ближайшего цикла или switch — break;
3733 Если (bFound && CurrentT < MediaLocalEndTime)
3735   Записывает в OutSegmentInfo.Time значение CurrentT
3736   Записывает в OutSegmentInfo.PTO значение PTO
3737   Записывает в OutSegmentInfo.Duration значение CurrentD
3738   Записывает в OutSegmentInfo.Number значение CurrentN
3739   Записывает в OutSegmentInfo.MediaLocalFirstAUTime значение OutSegmentInfo.MediaLocalFirstPTS = MediaLocalSearchTime
3740   Записывает в OutSegmentInfo.MediaLocalLastAUTime значение MediaLocalEndTime
3741   Записывает в OutSegmentInfo.Timescale значение MPDTimescale
3742   Записывает в OutSegmentInfo.bMayBeMissing значение CurrentT + CurrentD >= MediaLocalEndTime
3743   Записывает в OutSegmentInfo.bIsLastInPeriod значение OutSegmentInfo.bMayBeMissing && InSearchOptions.bHasFollowingPeriod
3744   Записывает в OutSegmentInfo.bFrameAccuracyRequired значение InSearchOptions.bFrameAccurateSearch
3745   Если (bIsCurrentlyAGap)
3747     Записывает в OutSegmentInfo.bMayBeMissing значение true
3748     Записывает в OutSegmentInfo.bIsMissing значение true
3749     Вызывает LogMessage(InPlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Representation \"%s\" <SegmentTimeline> gap encountered for needed 't' value of %lld. Replacing with an empty filler segment."), *MPDRepresentation->GetID(), (long long int)CurrentT))
3751   Записывает в OutSegmentInfo.ATO значение ATO
3754   Если (!bFirstContentMissing && !OutSegmentInfo.bIsLastInPeriod && InPlayerSessionServices->GetCMCDHandler()->IsEnabled())
3756     Объявляет — bool bAllDone = false;
3757     Цикл с условием — while(!bAllDone)
3759       Цикл с условием — while(--CurrentR >= 0)
3761         Обновляет CurrentT операцией += с CurrentD
3762         Операция — ++CurrentN
3763         Если (CurrentT >= MediaLocalEndTime)
3765           Записывает в bAllDone значение true
3766           Выходит из ближайшего цикла или switch — break;
3768         Объявляет — auto& nxt = OutSegmentInfo.NextMediaCMCDNumberTimes.Emplace_GetRef();
3769         Записывает в nxt.Number значение CurrentN
3770         Записывает в nxt.Time значение CurrentT
3771         Если (OutSegmentInfo.NextMediaCMCDNumberTimes.Num() >= MAX_NEXT_SEGMENTS_FOR_CMCD)
3773           Записывает в bAllDone значение true
3774           Выходит из ближайшего цикла или switch — break;
3777       Если (bAllDone)
3779         Выходит из ближайшего цикла или switch — break;
3782       Если (++nIndex >= Selements.Num())
3784         Записывает в bAllDone значение true
3785         Выходит из ближайшего цикла или switch — break;
3787       Записывает в CurrentD значение Selements[nIndex].D
3788       Записывает в CurrentN значение Selements[nIndex].HaveN ? Selements[nIndex].N - 1 : CurrentN
3789       Записывает в CurrentR значение (Selements[nIndex].HaveR ? Selements[nIndex].R : 0) + 1
3790       Записывает в CurrentT значение Selements[nIndex].HaveT ? Selements[nIndex].T - CurrentD : CurrentT
3791       Если (CurrentD == 0)
3793         Выходит из ближайшего цикла или switch — break;
3798   Вызывает CollectInbandEventStreams(InPlayerSessionServices, OutSegmentInfo)
3799   Вызывает SetupProducerReferenceTimeInfo(InPlayerSessionServices, OutSegmentInfo)
3800   Если (!PrepareDownloadURLs(InPlayerSessionServices, OutSegmentInfo, SegmentTemplate))
3802     Записывает в bIsUsable значение false
3803     Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
3805   Иначе
3807     Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::Found
3810 Иначе
3812   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::PastEOS
```

<a id="sym-445119"></a>

## Electra::FManifestDASHInternal::FRepresentation::SetupSideloadedFile

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 3817 · function

```
FManifestDASHInternal::FRepresentation::ESearchResult Electra::FManifestDASHInternal::FRepresentation::SetupSideloadedFile(IPlayerSessionServices * InPlayerSessionServices,FSegmentInformationCommon & OutSegmentInfo,const FSegmentSearchOption & InSearchOptions,const TSharedPtrTS<FDashMPD_RepresentationType> & MPDRepresentation)
```

Границы Ctags · строки 3817–3875

```
3822 Объявляет — uint32 Timescale = 1000;
3823 Объявляет — uint64 PTO = 0;
3824 Объявляет — const TArray<IDashMPDElement::FXmlAttribute>& OtherAttributes = MPDRepresentation->GetOtherAttributes();
3825 Перебор — for(auto &Attribute : OtherAttributes)
3827   Если (Attribute.GetName().Equals(TEXT("presentationTimeOffset")))
3829     Вызывает LexFromString(PTO, *Attribute.GetValue())
3831   Иначе
3831     Если (Attribute.GetName().Equals(TEXT("timescale")))
3833       Вызывает LexFromString(Timescale, *Attribute.GetValue())
3836 Если (!Timescale)
3838   Записывает в Timescale значение 1
3841 Объявляет — int64 MediaLocalSearchTime = InSearchOptions.PeriodLocalTime.GetAsTimebase(Timescale);
3842 Если (MediaLocalSearchTime < 0)
3844   Записывает в MediaLocalSearchTime значение 0
3846 Объявляет — int64 MediaLocalPeriodEnd = InSearchOptions.PeriodDuration.IsValid() && !InSearchOptions.PeriodDuration.IsInfinity() ? InSearchOptions.PeriodDuration.GetAsTimebase(Timescale) : TNumericLimits<int64>::Max();
3847 Если (MediaLocalSearchTime >= MediaLocalPeriodEnd)
3849   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::PastEOS
3853 Записывает в OutSegmentInfo.Time значение (int64) PTO
3854 Записывает в OutSegmentInfo.PTO значение (int64) PTO
3855 Записывает в OutSegmentInfo.Duration значение MediaLocalPeriodEnd
3856 Записывает в OutSegmentInfo.Number значение 0
3857 Записывает в OutSegmentInfo.NumberOfBytes значение 0
3858 Записывает в OutSegmentInfo.FirstByteOffset значение 0
3859 Записывает в OutSegmentInfo.MediaLocalFirstAUTime значение OutSegmentInfo.MediaLocalFirstPTS = MediaLocalSearchTime
3860 Записывает в OutSegmentInfo.MediaLocalLastAUTime значение MediaLocalPeriodEnd
3861 Записывает в OutSegmentInfo.Timescale значение Timescale
3862 Вызывает OutSegmentInfo.ATO.SetToZero()
3863 Записывает в OutSegmentInfo.bIsSideload значение true
3864 Записывает в OutSegmentInfo.bIsLastInPeriod значение true
3865 Объявляет — TArray<TSharedPtrTS<FDashMPD_SegmentBaseType>> SegmentBase;
3866 Если (!PrepareDownloadURLs(InPlayerSessionServices, OutSegmentInfo, SegmentBase))
3868   Записывает в bIsUsable значение false
3869   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::BadType
3871 Иначе
3873   Возвращает FManifestDASHInternal::FRepresentation::ESearchResult::Found
```

<a id="sym-445120"></a>

## Electra::FManifestDASHInternal::FRepresentation::GetAverageSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 3879 · function

```
void Electra::FManifestDASHInternal::FRepresentation::GetAverageSegmentDuration(FTimeValue & OutAverageSegmentDuration,const TSharedPtrTS<IPlaybackAssetAdaptationSet> & AdaptationSet)
```

Границы Ctags · строки 3879–3977

```
3882 Объявляет — TSharedPtrTS<FDashMPD_RepresentationType> MPDRepresentation = Representation.Pin();
3883 Если (MPDRepresentation.IsValid())
3885   Объявляет — TSharedPtrTS<FDashMPD_AdaptationSetType> MPDAdaptation = StaticCastSharedPtr<FDashMPD_AdaptationSetType>(MPDRepresentation->GetParentElement());
3886   Если (MPDAdaptation.IsValid())
3888     Объявляет — TSharedPtrTS<FDashMPD_PeriodType> MPDPeriod = StaticCastSharedPtr<FDashMPD_PeriodType>(MPDAdaptation->GetParentElement());
3889     Если (MPDPeriod.IsValid())
3891       Объявляет — TArray<TSharedPtrTS<FDashMPD_SegmentBaseType>> SegmentBase({MPDRepresentation->GetSegmentBase(), MPDAdaptation->GetSegmentBase(), MPDPeriod->GetSegmentBase()});
3892       Объявляет — TArray<TSharedPtrTS<FDashMPD_SegmentTemplateType>> SegmentTemplate({MPDRepresentation->GetSegmentTemplate(), MPDAdaptation->GetSegmentTemplate(), MPDPeriod->GetSegmentTemplate()});
3893       Вызывает SegmentBase.Remove(nullptr)
3894       Вызывает SegmentTemplate.Remove(nullptr)
3895       Если (SegmentBase.Num())
3897         Объявляет — TSharedPtr<MP4Boxes::FMP4BoxSIDX, ESPMode::ThreadSafe> SI = SIDXBox;
3900         Объявляет — bool bExact = true;
3901         Если (!SI.IsValid())
3903           Записывает в bExact значение false
3904           Объявляет — const FManifestDASHInternal::FAdaptationSet* ParentAdaptation = static_cast<const FManifestDASHInternal::FAdaptationSet*>(AdaptationSet.Get());
3905           Цикл — for(int32 nR=0; nR<ParentAdaptation->GetNumberOfRepresentations(); ++nR)
3907             Объявляет — FRepresentation* Rep = static_cast<FRepresentation*>(ParentAdaptation->GetRepresentationByIndex(nR).Get());
3908             Если (Rep->SIDXBox.IsValid())
3910               Записывает в SI значение Rep->SIDXBox
3911               Выходит из ближайшего цикла или switch — break;
3915         Если (SI.IsValid())
3917           Объявляет — uint32 SidxTimescale = SI->GetTimescale();
3918           Если (SidxTimescale)
3920             Объявляет — int64 DurationSum = 0;
3921             Цикл — for(int32 nI=0, nIMax=SI->GetEntries().Num(); nI<nIMax; ++nI)
3923               Обновляет DurationSum операцией += с SI->GetEntries()[nI].SubSegmentDuration
3925             Вызывает OutAverageSegmentDuration.SetFromND(DurationSum / SI->GetEntries().Num(), SidxTimescale)
3926             Завершает вызов без значения
3930       Иначе
3930         Если (SegmentTemplate.Num())
3932           Объявляет — TSharedPtrTS<FDashMPD_SegmentTimelineType> SegmentTimeline = GET_ATTR(SegmentTemplate, GetSegmentTimeline(), IsValid(), TSharedPtrTS<FDashMPD_SegmentTimelineType>());
3933           Если (SegmentTimeline.IsValid())
3935             Объявляет — uint32 MPDTimescale = GET_ATTR(SegmentTemplate, GetTimescale(), IsSet(), TMediaOptionalValue<uint32>(1)).Value();
3936             Объявляет — auto Selements = SegmentTimeline->GetS_Elements();
3937             Если (MPDTimescale)
3939               Объявляет — int64 DurationSum = 0;
3940               Объявляет — int64 NumElements = 0;
3941               Цикл — for(int32 nI=0, nIMax=Selements.Num(); nI<nIMax; ++nI)
3944                 Объявляет — int32 RCount = Selements[nI].R + 1;
3948                 Если (RCount <= 0)
3950                   Записывает в RCount значение 10
3952                 Обновляет DurationSum операцией += с Selements[nI].D * RCount
3953                 Обновляет NumElements операцией += с RCount
3955               Вызывает OutAverageSegmentDuration.SetFromND(NumElements ? DurationSum / NumElements : 0, MPDTimescale)
3956               Завершает вызов без значения
3959           Иначе
3962             Объявляет — TMediaOptionalValue<uint32> Duration = GET_ATTR(SegmentTemplate, GetDuration(), IsSet(), TMediaOptionalValue<uint32>());
3963             Объявляет — uint32 MPDTimescale = GET_ATTR(SegmentTemplate, GetTimescale(), IsSet(), TMediaOptionalValue<uint32>(1)).Value();
3964             Если (Duration.IsSet() && Duration.Value() && MPDTimescale)
3966               Вызывает OutAverageSegmentDuration.SetFromND(Duration.Value(), MPDTimescale)
3967               Завершает вызов без значения
3976 Вызывает OutAverageSegmentDuration.SetFromMilliseconds(4000)
```

<a id="sym-445121"></a>

## Electra::FManifestDASHInternal::FRepresentation::SegmentIndexDownloadComplete

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.cpp, строка 3981 · function

```
void Electra::FManifestDASHInternal::FRepresentation::SegmentIndexDownloadComplete(TSharedPtrTS<FMPDLoadRequestDASH> LoadRequest,bool bSuccess)
```

Границы Ctags · строки 3981–4090

```
3983 Объявляет — bool bOk = false;
3984 Если (bSuccess)
3986   Вызывает check(LoadRequest.IsValid())
3987   Если (GetStreamContainerType() == EStreamContainerType::ISO14496_12)
3989     Если (LoadRequest->OwningManifest.Pin().IsValid() && LoadRequest->XLinkElement == Representation)
3991       Объявляет — TSharedPtr<MP4Utilities::FMP4BoxData, ESPMode::ThreadSafe> bd = MP4Utilities::CreateBoxDataFromBuffer(MakeConstArrayView<uint8>(LoadRequest->Request->GetResponseBuffer()->GetLinearReadData(), LoadRequest->Request->GetResponseBuffer()->GetLinearReadSize()), 0);
3992       Объявляет — MP4Boxes::FMP4BoxTreeParser tp;
3993       Если (bd && tp.ParseBoxTree(bd))
3995         Объявляет — TSharedPtr<MP4Boxes::FMP4BoxSIDX, ESPMode::ThreadSafe> sidx = StaticCastSharedPtr<MP4Boxes::FMP4BoxSIDX>(tp.GetBoxTree());
3996         Если (sidx->GetEntries().Num() > 0)
3998           Записывает в SIDXBox значение MoveTemp(sidx)
3999           Записывает в bOk значение true
4001           Объявляет — IPlayerEntityCache::FCacheItem ci;
4002           Записывает в ci.URL значение LoadRequest->Url.URL
4003           Записывает в ci.Range значение LoadRequest->Range
4004           Записывает в ci.ISOBMFFBox значение SIDXBox
4005           Вызывает LoadRequest->PlayerSessionServices->GetEntityCache()->CacheEntity(ci)
4007         Иначе
4009           Вызывает LogMessage(LoadRequest->PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Representation segment index is invalid. Marking representation as unusable.")))
4012       Иначе
4014         Вызывает LogMessage(LoadRequest->PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Representation segment index parsing failed. Marking representation as unusable.")))
4017     Иначе
4019       Вызывает LogMessage(LoadRequest->PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Representation segment index parsing failed. Marking representation as unusable.")))
4022   Иначе
4022     Если (GetStreamContainerType() == EStreamContainerType::Matroska)
4024       Если (LoadRequest->NumRemainingInChain)
4026         Объявляет — TSharedPtrTS<FMPDLoadRequestDASH> NextChainedReq = MakeSharedTS<FMPDLoadRequestDASH>();
4027         Записывает в NextChainedReq->LoadType значение FMPDLoadRequestDASH::ELoadType::InitSegment
4028         Записывает в NextChainedReq->Url значение LoadRequest->Url
4029         Записывает в NextChainedReq->Range значение LoadRequest->Range2
4030         Записывает в NextChainedReq->Headers значение LoadRequest->Headers
4031         Записывает в NextChainedReq->PlayerSessionServices значение LoadRequest->PlayerSessionServices
4032         Записывает в NextChainedReq->XLinkElement значение LoadRequest->XLinkElement
4033         Записывает в NextChainedReq->SegmentStreamType значение LoadRequest->SegmentStreamType
4034         Записывает в NextChainedReq->SegmentQualityIndex значение LoadRequest->SegmentQualityIndex
4035         Записывает в NextChainedReq->SegmentQualityIndexMax значение LoadRequest->SegmentQualityIndexMax
4036         Вызывает NextChainedReq->CompleteCallback.BindThreadSafeSP(AsShared(), &FManifestDASHInternal::FRepresentation::SegmentIndexDownloadComplete)
4037         Вызывает NextChainedReq->CompletedRequestChain.Emplace(MoveTemp(LoadRequest))
4038         Объявляет — TSharedPtrTS<IPlaylistReader> ManifestReader = NextChainedReq->PlayerSessionServices->GetManifestReader();
4039         Если (ManifestReader.IsValid())
4041           Записывает в PendingSegmentIndexLoadRequest значение NextChainedReq
4042           Объявляет — TArray<TWeakPtrTS<FMPDLoadRequestDASH>> lrs {NextChainedReq};
4043           Вызывает static_cast<IPlaylistReaderDASH*>(ManifestReader.Get())->AddElementLoadRequests(lrs)
4044           Завершает вызов без значения
4046         Иначе
4048           Вызывает LogMessage(LoadRequest->PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Representation segment index loading failed. Marking representation as unusable.")))
4051       Иначе
4053         Объявляет — TUniquePtr<DashUtils::FMatroskaParserDataReader> Loader = MakeUnique<DashUtils::FMatroskaParserDataReader>(LoadRequest);
4054         Объявляет — TSharedPtrTS<IParserMKV> MKVParser = IParserMKV::CreateParser(nullptr);
4055         Объявляет — FErrorDetail Error = MKVParser->ParseHeader(Loader.Get(), static_cast<Electra::IParserMKV::EParserFlags>(IParserMKV::EParserFlags::ParseFlag_OnlyEssentialLevel1 | IParserMKV::EParserFlags::ParseFlag_SuppressCueWarning));
4056         Если (Error.IsOK())
4058           Записывает в Error значение MKVParser->PrepareTracks()
4059           Если (Error.IsOK())
4062             Объявляет — IPlayerEntityCache::FCacheItem ci;
4063             Записывает в ci.URL значение LoadRequest->Url.URL
4064             Записывает в ci.Range значение LoadRequest->Range
4065             Записывает в ci.ParsedMatroskaData значение MKVParser
4066             Вызывает LoadRequest->PlayerSessionServices->GetEntityCache()->CacheEntity(ci)
4068             Если (LoadRequest->CompletedRequestChain.Num())
4070               Записывает в ci.Range значение LoadRequest->CompletedRequestChain[0]->Range
4071               Вызывает LoadRequest->PlayerSessionServices->GetEntityCache()->CacheEntity(ci)
4073             Записывает в SegmentMKV значение MoveTemp(MKVParser)
4074             Записывает в bOk значение true
4077         Если (!bOk)
4079           Вызывает LogMessage(LoadRequest->PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Representation segment index parsing failed. Marking representation as unusable.")))
4084 Иначе
4086   Вызывает LogMessage(LoadRequest->PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Representation segment index download failed. Marking representation as unusable.")))
4088 Записывает в bIsUsable значение bOk
4089 Вызывает PendingSegmentIndexLoadRequest.Reset()
```

<a id="sym-445122"></a>

## Electra::FManifestDASH::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 17 · prototype

```
TSharedPtrTS<FManifestDASH> Electra::FManifestDASH::Create(IPlayerSessionServices * SessionServices,TSharedPtrTS<FManifestDASHInternal> Manifest)
```

[Разбор связанной реализации](symbols-0446.md#sym-445028)

<a id="sym-445123"></a>

## Electra::FManifestDASH::UpdateInternalManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 18 · prototype

```
void Electra::FManifestDASH::UpdateInternalManifest(TSharedPtrTS<FManifestDASHInternal> UpdatedManifest)
```

[Разбор связанной реализации](symbols-0446.md#sym-445031)

<a id="sym-445124"></a>

## Electra::FManifestDASH::~FManifestDASH

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 20 · prototype

```
Electra::FManifestDASH::~FManifestDASH()
```

[Разбор связанной реализации](symbols-0446.md#sym-445030)

<a id="sym-445125"></a>

## Electra::FManifestDASH::GetMediaFormatType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 21 · prototype

```
EMediaFormatType Electra::FManifestDASH::GetMediaFormatType() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445032)

<a id="sym-445126"></a>

## Electra::FManifestDASH::ReloadsPlaylistPeriodically

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 22 · prototype

```
bool Electra::FManifestDASH::ReloadsPlaylistPeriodically() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445033)

<a id="sym-445127"></a>

## Electra::FManifestDASH::SupportsMultipleTracksPerKind

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 23 · prototype

```
bool Electra::FManifestDASH::SupportsMultipleTracksPerKind() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445034)

<a id="sym-445128"></a>

## Electra::FManifestDASH::OrderOfTracksCanChangeDynamically

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 24 · prototype

```
bool Electra::FManifestDASH::OrderOfTracksCanChangeDynamically() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445035)

<a id="sym-445129"></a>

## Electra::FManifestDASH::GetPresentationType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 25 · prototype

```
EType Electra::FManifestDASH::GetPresentationType() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445036)

<a id="sym-445130"></a>

## Electra::FManifestDASH::GetReplayType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 26 · prototype

```
EReplayEventType Electra::FManifestDASH::GetReplayType() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445037)

<a id="sym-445131"></a>

## Electra::FManifestDASH::GetLowLatencyDescriptor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 27 · prototype

```
TSharedPtrTS<const FLowLatencyDescriptor> Electra::FManifestDASH::GetLowLatencyDescriptor() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445038)

<a id="sym-445132"></a>

## Electra::FManifestDASH::CalculateCurrentLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 28 · prototype

```
FTimeValue Electra::FManifestDASH::CalculateCurrentLiveLatency(const FTimeValue & InCurrentPlaybackPosition,const FTimeValue & InEncoderLatency,bool bViaLatencyElement) const
```

[Разбор связанной реализации](symbols-0446.md#sym-445039)

<a id="sym-445133"></a>

## Electra::FManifestDASH::GetAnchorTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 29 · prototype

```
FTimeValue Electra::FManifestDASH::GetAnchorTime() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445040)

<a id="sym-445134"></a>

## Electra::FManifestDASH::GetTotalTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 30 · prototype

```
FTimeRange Electra::FManifestDASH::GetTotalTimeRange() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445041)

<a id="sym-445135"></a>

## Electra::FManifestDASH::GetSeekableTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 31 · prototype

```
FTimeRange Electra::FManifestDASH::GetSeekableTimeRange() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445042)

<a id="sym-445136"></a>

## Electra::FManifestDASH::GetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 32 · prototype

```
FTimeRange Electra::FManifestDASH::GetPlaybackRange(EPlaybackRangeType InRangeType) const
```

[Разбор связанной реализации](symbols-0446.md#sym-445043)

<a id="sym-445137"></a>

## Electra::FManifestDASH::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 33 · prototype

```
FTimeValue Electra::FManifestDASH::GetDuration() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445044)

<a id="sym-445138"></a>

## Electra::FManifestDASH::GetDefaultStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 34 · prototype

```
FTimeValue Electra::FManifestDASH::GetDefaultStartTime() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445045)

<a id="sym-445139"></a>

## Electra::FManifestDASH::ClearDefaultStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 35 · prototype

```
void Electra::FManifestDASH::ClearDefaultStartTime()
```

[Разбор связанной реализации](symbols-0446.md#sym-445046)

<a id="sym-445140"></a>

## Electra::FManifestDASH::GetDefaultEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 36 · prototype

```
FTimeValue Electra::FManifestDASH::GetDefaultEndTime() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445047)

<a id="sym-445141"></a>

## Electra::FManifestDASH::ClearDefaultEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 37 · prototype

```
void Electra::FManifestDASH::ClearDefaultEndTime()
```

[Разбор связанной реализации](symbols-0446.md#sym-445048)

<a id="sym-445142"></a>

## Electra::FManifestDASH::GetMinBufferTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 38 · prototype

```
FTimeValue Electra::FManifestDASH::GetMinBufferTime() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445049)

<a id="sym-445143"></a>

## Electra::FManifestDASH::GetDesiredLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 39 · prototype

```
FTimeValue Electra::FManifestDASH::GetDesiredLiveLatency() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445050)

<a id="sym-445144"></a>

## Electra::FManifestDASH::GetLiveEdgePlayMode

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 40 · prototype

```
ELiveEdgePlayMode Electra::FManifestDASH::GetLiveEdgePlayMode() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445051)

<a id="sym-445145"></a>

## Electra::FManifestDASH::GetPossiblePlaybackRates

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 41 · prototype

```
TRangeSet<double> Electra::FManifestDASH::GetPossiblePlaybackRates(EPlayRateType InForType) const
```

[Разбор связанной реализации](symbols-0446.md#sym-445053)

<a id="sym-445146"></a>

## Electra::FManifestDASH::GetProducerReferenceTimeInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 42 · prototype

```
TSharedPtrTS<IProducerReferenceTimeInfo> Electra::FManifestDASH::GetProducerReferenceTimeInfo(int64 ID) const
```

[Разбор связанной реализации](symbols-0446.md#sym-445052)

<a id="sym-445147"></a>

## Electra::FManifestDASH::GetTrackMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 43 · prototype

```
void Electra::FManifestDASH::GetTrackMetadata(TArray<FTrackMetadata> & OutMetadata,EStreamType StreamType) const
```

[Разбор связанной реализации](symbols-0446.md#sym-445054)

<a id="sym-445148"></a>

## Electra::FManifestDASH::UpdateRunningMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 44 · prototype

```
void Electra::FManifestDASH::UpdateRunningMetaData(TSharedPtrTS<FMetadataParser> InUpdatedMetaData)
```

[Разбор связанной реализации](symbols-0446.md#sym-445055)

<a id="sym-445149"></a>

## Electra::FManifestDASH::UpdateDynamicRefetchCounter

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 45 · prototype

```
void Electra::FManifestDASH::UpdateDynamicRefetchCounter()
```

[Разбор связанной реализации](symbols-0446.md#sym-445056)

<a id="sym-445150"></a>

## Electra::FManifestDASH::PrepareForLooping

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 46 · prototype

```
void Electra::FManifestDASH::PrepareForLooping(int32 InNumLoopsToAdd)
```

[Разбор связанной реализации](symbols-0446.md#sym-445057)

<a id="sym-445151"></a>

## Electra::FManifestDASH::TriggerClockSync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 47 · prototype

```
void Electra::FManifestDASH::TriggerClockSync(IManifest::EClockSyncType InClockSyncType)
```

[Разбор связанной реализации](symbols-0446.md#sym-445058)

<a id="sym-445152"></a>

## Electra::FManifestDASH::TriggerPlaylistRefresh

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 48 · prototype

```
void Electra::FManifestDASH::TriggerPlaylistRefresh()
```

[Разбор связанной реализации](symbols-0446.md#sym-445059)

<a id="sym-445153"></a>

## Electra::FManifestDASH::ReachedStableBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 49 · prototype

```
void Electra::FManifestDASH::ReachedStableBuffer()
```

[Разбор связанной реализации](symbols-0446.md#sym-445060)

<a id="sym-445154"></a>

## Electra::FManifestDASH::CreateStreamReaderHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 50 · prototype

```
IStreamReader * Electra::FManifestDASH::CreateStreamReaderHandler()
```

[Разбор связанной реализации](symbols-0446.md#sym-445061)

<a id="sym-445155"></a>

## Electra::FManifestDASH::FindPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 52 · prototype

```
FResult Electra::FManifestDASH::FindPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

[Разбор связанной реализации](symbols-0446.md#sym-445062)

<a id="sym-445156"></a>

## Electra::FManifestDASH::FindNextPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 53 · prototype

```
FResult Electra::FManifestDASH::FindNextPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,TSharedPtrTS<const IStreamSegment> CurrentSegment)
```

[Разбор связанной реализации](symbols-0446.md#sym-445063)

<a id="sym-445157"></a>

## Electra::FManifestDASH::ELECTRA_IMPL_DEFAULT_ERROR_METHODS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 56 · prototype

```
Electra::FManifestDASH::ELECTRA_IMPL_DEFAULT_ERROR_METHODS(DASHManifest)
```

[Одноимённые определения макроса](macros.md#macro-502)

<a id="sym-445158"></a>

## Electra::FManifestDASH::FManifestDASH

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestDASH.h, строка 58 · prototype

```
Electra::FManifestDASH::FManifestDASH(IPlayerSessionServices * SessionServices,TSharedPtrTS<FManifestDASHInternal> Manifest)
```

[Разбор связанной реализации](symbols-0446.md#sym-445029)

<a id="sym-445159"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 47 · prototype

```
Electra::Tags::DEF_ELEMENT(MPD)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445160"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 48 · prototype

```
Electra::Tags::DEF_ELEMENT(EssentialProperty)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445161"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 49 · prototype

```
Electra::Tags::DEF_ELEMENT(SupplementalProperty)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445162"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 50 · prototype

```
Electra::Tags::DEF_ELEMENT(UTCTiming)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445163"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 51 · prototype

```
Electra::Tags::DEF_ELEMENT(ProgramInformation)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445164"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 52 · prototype

```
Electra::Tags::DEF_ELEMENT(Title)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445165"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 53 · prototype

```
Electra::Tags::DEF_ELEMENT(Source)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445166"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 54 · prototype

```
Electra::Tags::DEF_ELEMENT(Copyright)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445167"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 55 · prototype

```
Electra::Tags::DEF_ELEMENT(BaseURL)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445168"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 56 · prototype

```
Electra::Tags::DEF_ELEMENT(Location)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445169"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 57 · prototype

```
Electra::Tags::DEF_ELEMENT(Period)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445170"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 58 · prototype

```
Electra::Tags::DEF_ELEMENT(SegmentBase)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445171"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 59 · prototype

```
Electra::Tags::DEF_ELEMENT(SegmentList)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445172"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 60 · prototype

```
Electra::Tags::DEF_ELEMENT(SegmentTemplate)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445173"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 61 · prototype

```
Electra::Tags::DEF_ELEMENT(AssetIdentifier)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445174"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 62 · prototype

```
Electra::Tags::DEF_ELEMENT(EventStream)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445175"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 63 · prototype

```
Electra::Tags::DEF_ELEMENT(Event)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445176"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 64 · prototype

```
Electra::Tags::DEF_ELEMENT(AdaptationSet)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445177"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 65 · prototype

```
Electra::Tags::DEF_ELEMENT(Subset)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445178"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 66 · prototype

```
Electra::Tags::DEF_ELEMENT(Accessibility)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445179"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 67 · prototype

```
Electra::Tags::DEF_ELEMENT(Role)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445180"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 68 · prototype

```
Electra::Tags::DEF_ELEMENT(Rating)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445181"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 69 · prototype

```
Electra::Tags::DEF_ELEMENT(Viewpoint)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445182"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 70 · prototype

```
Electra::Tags::DEF_ELEMENT(ContentComponent)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445183"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 71 · prototype

```
Electra::Tags::DEF_ELEMENT(Representation)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445184"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 72 · prototype

```
Electra::Tags::DEF_ELEMENT(FramePacking)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445185"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 73 · prototype

```
Electra::Tags::DEF_ELEMENT(AudioChannelConfiguration)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445186"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 74 · prototype

```
Electra::Tags::DEF_ELEMENT(ContentProtection)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445187"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 75 · prototype

```
Electra::Tags::DEF_ELEMENT(InbandEventStream)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445188"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 76 · prototype

```
Electra::Tags::DEF_ELEMENT(SubRepresentation)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445189"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 77 · prototype

```
Electra::Tags::DEF_ELEMENT(Initialization)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445190"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 78 · prototype

```
Electra::Tags::DEF_ELEMENT(RepresentationIndex)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445191"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 79 · prototype

```
Electra::Tags::DEF_ELEMENT(SegmentTimeline)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445192"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 80 · prototype

```
Electra::Tags::DEF_ELEMENT(BitstreamSwitching)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445193"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 81 · prototype

```
Electra::Tags::DEF_ELEMENT(SegmentURL)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445194"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 82 · prototype

```
Electra::Tags::DEF_ELEMENT(S)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445195"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 83 · prototype

```
Electra::Tags::DEF_ELEMENT(FailoverContent)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445196"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 84 · prototype

```
Electra::Tags::DEF_ELEMENT(FCS)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445197"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 85 · prototype

```
Electra::Tags::DEF_ELEMENT(Switching)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445198"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 86 · prototype

```
Electra::Tags::DEF_ELEMENT(RandomAccess)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445199"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 87 · prototype

```
Electra::Tags::DEF_ELEMENT(GroupLabel)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445200"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 88 · prototype

```
Electra::Tags::DEF_ELEMENT(Label)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445201"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 89 · prototype

```
Electra::Tags::DEF_ELEMENT(EmptyAdaptationSet)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445202"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 90 · prototype

```
Electra::Tags::DEF_ELEMENT(ProducerReferenceTime)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445203"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 91 · prototype

```
Electra::Tags::DEF_ELEMENT(ContentPopularityRate)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445204"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 92 · prototype

```
Electra::Tags::DEF_ELEMENT(PR)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445205"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 93 · prototype

```
Electra::Tags::DEF_ELEMENT(InitializationSet)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445206"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 94 · prototype

```
Electra::Tags::DEF_ELEMENT(Preselection)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445207"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 95 · prototype

```
Electra::Tags::DEF_ELEMENT(InitializationGroup)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445208"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 96 · prototype

```
Electra::Tags::DEF_ELEMENT(InitializationPresentation)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445209"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 97 · prototype

```
Electra::Tags::DEF_ELEMENT(LeapSecondInformation)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445210"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 98 · prototype

```
Electra::Tags::DEF_ELEMENT(QualityLatency)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445211"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 99 · prototype

```
Electra::Tags::DEF_ELEMENT(Scope)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445212"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 100 · prototype

```
Electra::Tags::DEF_ELEMENT(Latency)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445213"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 101 · prototype

```
Electra::Tags::DEF_ELEMENT(PlaybackRate)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445214"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 102 · prototype

```
Electra::Tags::DEF_ELEMENT(OperatingQuality)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445215"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 103 · prototype

```
Electra::Tags::DEF_ELEMENT(OperatingBandwidth)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445216"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 104 · prototype

```
Electra::Tags::DEF_ELEMENT(ServiceDescription)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445217"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 105 · prototype

```
Electra::Tags::DEF_ELEMENT(Resync)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445218"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 106 · prototype

```
Electra::Tags::DEF_ELEMENT(ContentSteering)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445219"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 107 · prototype

```
Electra::Tags::DEF_ELEMENT(ClientDataReporting)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445220"></a>

## Electra::Tags::DEF_ELEMENT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 108 · prototype

```
Electra::Tags::DEF_ELEMENT(CMCDParameters)
```

[Одноимённые определения макроса](macros.md#macro-457)

<a id="sym-445221"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 121 · prototype

```
Electra::Tags::DEF_ATTR(id)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445222"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 122 · prototype

```
Electra::Tags::DEF_ATTR(profiles)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445223"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 123 · prototype

```
Electra::Tags::DEF_ATTR(type)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445224"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 124 · prototype

```
Electra::Tags::DEF_ATTR(availabilityStartTime)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445225"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 125 · prototype

```
Electra::Tags::DEF_ATTR(availabilityEndTime)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445226"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 126 · prototype

```
Electra::Tags::DEF_ATTR(publishTime)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445227"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 127 · prototype

```
Electra::Tags::DEF_ATTR(mediaPresentationDuration)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445228"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 128 · prototype

```
Electra::Tags::DEF_ATTR(minimumUpdatePeriod)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445229"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 129 · prototype

```
Electra::Tags::DEF_ATTR(minBufferTime)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445230"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 130 · prototype

```
Electra::Tags::DEF_ATTR(timeShiftBufferDepth)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445231"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 131 · prototype

```
Electra::Tags::DEF_ATTR(suggestedPresentationDelay)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445232"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 132 · prototype

```
Electra::Tags::DEF_ATTR(maxSegmentDuration)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445233"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 133 · prototype

```
Electra::Tags::DEF_ATTR(maxSubsegmentDuration)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445234"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 134 · prototype

```
Electra::Tags::DEF_ATTR(lang)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445235"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 135 · prototype

```
Electra::Tags::DEF_ATTR(moreInformationURL)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445236"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 136 · prototype

```
Electra::Tags::DEF_ATTR(serviceLocation)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445237"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 137 · prototype

```
Electra::Tags::DEF_ATTR(byteRange)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445238"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 138 · prototype

```
Electra::Tags::DEF_ATTR(availabilityTimeOffset)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445239"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 139 · prototype

```
Electra::Tags::DEF_ATTR(availabilityTimeComplete)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445240"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 140 · prototype

```
Electra::Tags::DEF_ATTR(start)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445241"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 141 · prototype

```
Electra::Tags::DEF_ATTR(duration)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445242"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 142 · prototype

```
Electra::Tags::DEF_ATTR(bitstreamSwitching)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445243"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 143 · prototype

```
Electra::Tags::DEF_ATTR(schemeIdUri)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445244"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 144 · prototype

```
Electra::Tags::DEF_ATTR(value)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445245"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 145 · prototype

```
Electra::Tags::DEF_ATTR(group)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445246"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 146 · prototype

```
Electra::Tags::DEF_ATTR(contentType)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445247"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 147 · prototype

```
Electra::Tags::DEF_ATTR(par)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445248"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 148 · prototype

```
Electra::Tags::DEF_ATTR(minBandwidth)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445249"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 149 · prototype

```
Electra::Tags::DEF_ATTR(maxBandwidth)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445250"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 150 · prototype

```
Electra::Tags::DEF_ATTR(minWidth)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445251"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 151 · prototype

```
Electra::Tags::DEF_ATTR(maxWidth)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445252"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 152 · prototype

```
Electra::Tags::DEF_ATTR(minHeight)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445253"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 153 · prototype

```
Electra::Tags::DEF_ATTR(maxHeight)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445254"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 154 · prototype

```
Electra::Tags::DEF_ATTR(minFrameRate)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445255"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 155 · prototype

```
Electra::Tags::DEF_ATTR(maxFrameRate)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445256"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 156 · prototype

```
Electra::Tags::DEF_ATTR(segmentAlignment)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445257"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 157 · prototype

```
Electra::Tags::DEF_ATTR(subsegmentAlignment)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445258"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 158 · prototype

```
Electra::Tags::DEF_ATTR(subsegmentStartsWithSAP)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445259"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 159 · prototype

```
Electra::Tags::DEF_ATTR(width)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445260"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 160 · prototype

```
Electra::Tags::DEF_ATTR(height)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445261"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 161 · prototype

```
Electra::Tags::DEF_ATTR(sar)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445262"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 162 · prototype

```
Electra::Tags::DEF_ATTR(frameRate)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445263"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 163 · prototype

```
Electra::Tags::DEF_ATTR(audioSamplingRate)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445264"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 164 · prototype

```
Electra::Tags::DEF_ATTR(mimeType)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445265"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 165 · prototype

```
Electra::Tags::DEF_ATTR(segmentProfiles)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445266"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 166 · prototype

```
Electra::Tags::DEF_ATTR(codecs)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445267"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 167 · prototype

```
Electra::Tags::DEF_ATTR(maximumSAPPeriod)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445268"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 168 · prototype

```
Electra::Tags::DEF_ATTR(startWithSAP)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445269"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 169 · prototype

```
Electra::Tags::DEF_ATTR(maxPlayoutRate)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445270"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 170 · prototype

```
Electra::Tags::DEF_ATTR(codingDependency)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445271"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 171 · prototype

```
Electra::Tags::DEF_ATTR(scanType)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445272"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 172 · prototype

```
Electra::Tags::DEF_ATTR(timescale)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445273"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 173 · prototype

```
Electra::Tags::DEF_ATTR(bandwidth)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445274"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 174 · prototype

```
Electra::Tags::DEF_ATTR(qualityRanking)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445275"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 175 · prototype

```
Electra::Tags::DEF_ATTR(dependencyId)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445276"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 176 · prototype

```
Electra::Tags::DEF_ATTR(mediaStreamStructureId)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445277"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 177 · prototype

```
Electra::Tags::DEF_ATTR(sourceURL)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445278"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 178 · prototype

```
Electra::Tags::DEF_ATTR(range)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445279"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 179 · prototype

```
Electra::Tags::DEF_ATTR(presentationTimeOffset)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445280"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 180 · prototype

```
Electra::Tags::DEF_ATTR(indexRange)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445281"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 181 · prototype

```
Electra::Tags::DEF_ATTR(indexRangeExact)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445282"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 182 · prototype

```
Electra::Tags::DEF_ATTR(startNumber)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445283"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 183 · prototype

```
Electra::Tags::DEF_ATTR(media)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445284"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 184 · prototype

```
Electra::Tags::DEF_ATTR(mediaRange)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445285"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 185 · prototype

```
Electra::Tags::DEF_ATTR(index)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445286"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 186 · prototype

```
Electra::Tags::DEF_ATTR(initialization)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445287"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 187 · prototype

```
Electra::Tags::DEF_ATTR(t)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445288"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 188 · prototype

```
Electra::Tags::DEF_ATTR(n)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445289"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 189 · prototype

```
Electra::Tags::DEF_ATTR(d)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445290"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 190 · prototype

```
Electra::Tags::DEF_ATTR(r)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445291"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 191 · prototype

```
Electra::Tags::DEF_ATTR(k)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445292"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 192 · prototype

```
Electra::Tags::DEF_ATTR(level)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445293"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 193 · prototype

```
Electra::Tags::DEF_ATTR(dependencyLevel)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445294"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 194 · prototype

```
Electra::Tags::DEF_ATTR(contentComponent)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445295"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 195 · prototype

```
Electra::Tags::DEF_ATTR(presentationTime)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445296"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 196 · prototype

```
Electra::Tags::DEF_ATTR(contentEncoding)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445297"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 197 · prototype

```
Electra::Tags::DEF_ATTR(messageData)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445298"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 198 · prototype

```
Electra::Tags::DEF_ATTR(contains)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445299"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 199 · prototype

```
Electra::Tags::DEF_ATTR(tag)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445300"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 200 · prototype

```
Electra::Tags::DEF_ATTR(presentationDuration)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445301"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 201 · prototype

```
Electra::Tags::DEF_ATTR(eptDelta)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445302"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 202 · prototype

```
Electra::Tags::DEF_ATTR(endNumber)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445303"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 203 · prototype

```
Electra::Tags::DEF_ATTR(selectionPriority)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445304"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 204 · prototype

```
Electra::Tags::DEF_ATTR(associationId)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445305"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 205 · prototype

```
Electra::Tags::DEF_ATTR(associationType)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445306"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 206 · prototype

```
Electra::Tags::DEF_ATTR(initializationSetRef)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445307"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 207 · prototype

```
Electra::Tags::DEF_ATTR(valid)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445308"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 208 · prototype

```
Electra::Tags::DEF_ATTR(interval)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445309"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 209 · prototype

```
Electra::Tags::DEF_ATTR(inband)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445310"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 210 · prototype

```
Electra::Tags::DEF_ATTR(applicationScheme)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445311"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 211 · prototype

```
Electra::Tags::DEF_ATTR(wallClockTime)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445312"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 212 · prototype

```
Electra::Tags::DEF_ATTR(popularityRate)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445313"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 213 · prototype

```
Electra::Tags::DEF_ATTR(source)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445314"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 214 · prototype

```
Electra::Tags::DEF_ATTR(source_description)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445315"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 215 · prototype

```
Electra::Tags::DEF_ATTR(inAllPeriods)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445316"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 216 · prototype

```
Electra::Tags::DEF_ATTR(preselectionComponents)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445317"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 217 · prototype

```
Electra::Tags::DEF_ATTR(order)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445318"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 218 · prototype

```
Electra::Tags::DEF_ATTR(availabilityStartLeapOffset)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445319"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 219 · prototype

```
Electra::Tags::DEF_ATTR(nextAvailabilityStartLeapOffset)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445320"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 220 · prototype

```
Electra::Tags::DEF_ATTR(nextLeapChangeTime)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445321"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 221 · prototype

```
Electra::Tags::DEF_ATTR(min)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445322"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 222 · prototype

```
Electra::Tags::DEF_ATTR(max)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445323"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 223 · prototype

```
Electra::Tags::DEF_ATTR(target)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445324"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 224 · prototype

```
Electra::Tags::DEF_ATTR(mediaType)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445325"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 225 · prototype

```
Electra::Tags::DEF_ATTR(maxDifference)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445326"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 226 · prototype

```
Electra::Tags::DEF_ATTR(referenceId)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445327"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 227 · prototype

```
Electra::Tags::DEF_ATTR(queryTemplate)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445328"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 228 · prototype

```
Electra::Tags::DEF_ATTR(useMPDUrlQuery)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445329"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 229 · prototype

```
Electra::Tags::DEF_ATTR(queryString)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445330"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 230 · prototype

```
Electra::Tags::DEF_ATTR(includeInRequests)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445331"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 231 · prototype

```
Electra::Tags::DEF_ATTR(headerParamSource)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445332"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 232 · prototype

```
Electra::Tags::DEF_ATTR(sameOriginOnly)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445333"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 233 · prototype

```
Electra::Tags::DEF_ATTR(dT)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445334"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 234 · prototype

```
Electra::Tags::DEF_ATTR(dImin)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445335"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 235 · prototype

```
Electra::Tags::DEF_ATTR(dImax)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445336"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 236 · prototype

```
Electra::Tags::DEF_ATTR(marker)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445337"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 237 · prototype

```
Electra::Tags::DEF_ATTR(rangeAccess)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445338"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 238 · prototype

```
Electra::Tags::DEF_ATTR(defaultServiceLocation)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445339"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 239 · prototype

```
Electra::Tags::DEF_ATTR(queryBeforeStart)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445340"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 240 · prototype

```
Electra::Tags::DEF_ATTR(clientRequirement)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445341"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 241 · prototype

```
Electra::Tags::DEF_ATTR(proxyServerURL)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445342"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 242 · prototype

```
Electra::Tags::DEF_ATTR(serviceLocations)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445343"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 243 · prototype

```
Electra::Tags::DEF_ATTR(adaptationSets)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445344"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 244 · prototype

```
Electra::Tags::DEF_ATTR(version)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445345"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 245 · prototype

```
Electra::Tags::DEF_ATTR(mode)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445346"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 246 · prototype

```
Electra::Tags::DEF_ATTR(keys)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445347"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 247 · prototype

```
Electra::Tags::DEF_ATTR(contentID)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445348"></a>

## Electra::Tags::DEF_ATTR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 248 · prototype

```
Electra::Tags::DEF_ATTR(sessionID)
```

[Одноимённые определения макроса](macros.md#macro-455)

<a id="sym-445349"></a>

## Electra::Tags::DEF_CONSTVAL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 273 · prototype

```
Electra::Tags::DEF_CONSTVAL(true)
```

[Одноимённые определения макроса](macros.md#macro-456)

<a id="sym-445350"></a>

## Electra::Tags::DEF_CONSTVAL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 274 · prototype

```
Electra::Tags::DEF_CONSTVAL(false)
```

[Одноимённые определения макроса](macros.md#macro-456)

<a id="sym-445351"></a>

## Electra::__anon9ba9cdfe0111::RemoveXMLEntities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 287 · prototype

```
bool Electra::__anon9ba9cdfe0111::RemoveXMLEntities(FManifestParserDASH * Builder,FString & InOutString,int32 XmlLineNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-445352"></a>

## Electra::__anon9ba9cdfe0111::ParseStringAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 288 · prototype

```
bool Electra::__anon9ba9cdfe0111::ParseStringAttribute(FString & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-445353"></a>

## Electra::__anon9ba9cdfe0111::ParseBooleanAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 289 · prototype

```
bool Electra::__anon9ba9cdfe0111::ParseBooleanAttribute(bool & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-445354"></a>

## Electra::__anon9ba9cdfe0111::ParseBooleanAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 290 · prototype

```
bool Electra::__anon9ba9cdfe0111::ParseBooleanAttribute(TMediaOptionalValue<bool> & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-445355"></a>

## Electra::__anon9ba9cdfe0111::ParseConditionalUIntAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 291 · prototype

```
bool Electra::__anon9ba9cdfe0111::ParseConditionalUIntAttribute(IDashMPDElement::FBoolUInt64 & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-445356"></a>

## Electra::__anon9ba9cdfe0111::ParseIntAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 292 · prototype

```
bool Electra::__anon9ba9cdfe0111::ParseIntAttribute(int64 & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-445357"></a>

## Electra::__anon9ba9cdfe0111::ParseIntAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 293 · prototype

```
bool Electra::__anon9ba9cdfe0111::ParseIntAttribute(TMediaOptionalValue<int64> & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-445358"></a>

## Electra::__anon9ba9cdfe0111::ParseIntAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 294 · prototype

```
bool Electra::__anon9ba9cdfe0111::ParseIntAttribute(TMediaOptionalValue<int32> & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-445359"></a>

## Electra::__anon9ba9cdfe0111::ParseIntAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 295 · prototype

```
bool Electra::__anon9ba9cdfe0111::ParseIntAttribute(int32 & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-445360"></a>

## Electra::__anon9ba9cdfe0111::ParseUIntAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 296 · prototype

```
bool Electra::__anon9ba9cdfe0111::ParseUIntAttribute(uint64 & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-445361"></a>

## Electra::__anon9ba9cdfe0111::ParseUIntAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 297 · prototype

```
bool Electra::__anon9ba9cdfe0111::ParseUIntAttribute(TMediaOptionalValue<uint64> & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-445362"></a>

## Electra::__anon9ba9cdfe0111::ParseUIntAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 298 · prototype

```
bool Electra::__anon9ba9cdfe0111::ParseUIntAttribute(TMediaOptionalValue<uint32> & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-445363"></a>

## Electra::__anon9ba9cdfe0111::ParseDoubleAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 299 · prototype

```
bool Electra::__anon9ba9cdfe0111::ParseDoubleAttribute(FTimeFraction & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-445364"></a>

## Electra::__anon9ba9cdfe0111::ParseDoubleAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 300 · prototype

```
bool Electra::__anon9ba9cdfe0111::ParseDoubleAttribute(FTimeValue & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-445365"></a>

## Electra::__anon9ba9cdfe0111::ParseDoubleAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 301 · prototype

```
bool Electra::__anon9ba9cdfe0111::ParseDoubleAttribute(double & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-445366"></a>

## Electra::__anon9ba9cdfe0111::ParseDoubleAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 302 · prototype

```
bool Electra::__anon9ba9cdfe0111::ParseDoubleAttribute(TMediaOptionalValue<double> & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-445367"></a>

## Electra::__anon9ba9cdfe0111::ParseDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 303 · prototype

```
bool Electra::__anon9ba9cdfe0111::ParseDuration(FTimeValue & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-445368"></a>

## Electra::__anon9ba9cdfe0111::ParseDateTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 304 · prototype

```
bool Electra::__anon9ba9cdfe0111::ParseDateTime(FTimeValue & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-445369"></a>

## Electra::__anon9ba9cdfe0111::ParseRatioAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 305 · prototype

```
bool Electra::__anon9ba9cdfe0111::ParseRatioAttribute(FTimeFraction & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-445370"></a>

## Electra::__anon9ba9cdfe0111::ParseFramerateAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 306 · prototype

```
bool Electra::__anon9ba9cdfe0111::ParseFramerateAttribute(FTimeFraction & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-445371"></a>

## Electra::__anon9ba9cdfe0111::ParseStringArray

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 307 · prototype

```
bool Electra::__anon9ba9cdfe0111::ParseStringArray(TArray<FString> & OutArray,const TCHAR * Delimiter,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-445372"></a>

## Electra::__anon9ba9cdfe0111::ParseUIntArray

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 308 · prototype

```
bool Electra::__anon9ba9cdfe0111::ParseUIntArray(TArray<uint64> & OutArray,const TCHAR * Delimiter,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-445373"></a>

## Electra::__anon9ba9cdfe0111::ParseUIntArray

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 309 · prototype

```
bool Electra::__anon9ba9cdfe0111::ParseUIntArray(TArray<uint32> & OutArray,const TCHAR * Delimiter,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-445374"></a>

## Electra::FTimeline_S_ElementBuilder::FTimeline_S_ElementBuilder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 320 · function

```
Electra::FTimeline_S_ElementBuilder::FTimeline_S_ElementBuilder(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 320–321

```
320 Инициализирует — : IDashMPDElement(Name, Data), CurrentElement(nullptr)
321 Пустое тело функции.
```

<a id="sym-445375"></a>

## Electra::FTimeline_S_ElementBuilder::~FTimeline_S_ElementBuilder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 322 · prototype

```
Electra::FTimeline_S_ElementBuilder::~FTimeline_S_ElementBuilder()
```

Явное объявление · строки 322–322

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-445376"></a>

## Electra::FTimeline_S_ElementBuilder::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 323 · function

```
EType Electra::FTimeline_S_ElementBuilder::GetElementType() const
```

AST · строки 323–324

```
324 Возвращает EType::Other
```

<a id="sym-445377"></a>

## Electra::FTimeline_S_ElementBuilder::SetCurrentElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 326 · function

```
void Electra::FTimeline_S_ElementBuilder::SetCurrentElement(FDashMPD_SegmentTimelineType::FSElement * InCurrentElement)
```

Выполняет присваивание CurrentElement из InCurrentElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 326–329

```
328 Записывает в CurrentElement значение InCurrentElement
```

<a id="sym-445378"></a>

## Electra::FTimeline_S_ElementBuilder::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 331 · prototype

```
bool Electra::FTimeline_S_ElementBuilder::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445511)

<a id="sym-445379"></a>

## Electra::FTimeline_S_ElementBuilder::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 332 · prototype

```
bool Electra::FTimeline_S_ElementBuilder::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445512)

<a id="sym-445380"></a>

## Electra::FFailOver_FCS_ElementBuilder::FFailOver_FCS_ElementBuilder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 345 · function

```
Electra::FFailOver_FCS_ElementBuilder::FFailOver_FCS_ElementBuilder(const TCHAR * Name,const TCHAR * Data)
```

AST · строки 345–346

```
345 Инициализирует — : IDashMPDElement(Name, Data), CurrentElement(nullptr)
346 Пустое тело функции.
```

<a id="sym-445381"></a>

## Electra::FFailOver_FCS_ElementBuilder::~FFailOver_FCS_ElementBuilder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 347 · prototype

```
Electra::FFailOver_FCS_ElementBuilder::~FFailOver_FCS_ElementBuilder()
```

Явное объявление · строки 347–347

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-445382"></a>

## Electra::FFailOver_FCS_ElementBuilder::GetElementType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 348 · function

```
EType Electra::FFailOver_FCS_ElementBuilder::GetElementType() const
```

AST · строки 348–349

```
349 Возвращает EType::Other
```

<a id="sym-445383"></a>

## Electra::FFailOver_FCS_ElementBuilder::SetCurrentElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 351 · function

```
void Electra::FFailOver_FCS_ElementBuilder::SetCurrentElement(FDashMPD_FailoverContentType::FFCSElement * InCurrentElement)
```

Выполняет присваивание CurrentElement из InCurrentElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 351–354

```
353 Записывает в CurrentElement значение InCurrentElement
```

<a id="sym-445384"></a>

## Electra::FFailOver_FCS_ElementBuilder::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 356 · prototype

```
bool Electra::FFailOver_FCS_ElementBuilder::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445516)

<a id="sym-445385"></a>

## Electra::FFailOver_FCS_ElementBuilder::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 357 · prototype

```
bool Electra::FFailOver_FCS_ElementBuilder::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445517)

<a id="sym-445386"></a>

## Electra::FManifestParserDASH::FManifestParserDASH

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 367 · prototype

```
Electra::FManifestParserDASH::FManifestParserDASH(IPlayerSessionServices * InPlayerSessionServices)
```

[Разбор связанной реализации](symbols-0446.md#sym-445407)

<a id="sym-445387"></a>

## Electra::FManifestParserDASH::~FManifestParserDASH

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 369 · prototype

```
Electra::FManifestParserDASH::~FManifestParserDASH()
```

[Разбор связанной реализации](symbols-0446.md#sym-445408)

<a id="sym-445388"></a>

## Electra::FManifestParserDASH::BuildFromMPD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 371 · prototype

```
FErrorDetail Electra::FManifestParserDASH::BuildFromMPD(TCHAR * InOutMPDXML,const TCHAR * InExpectedRootElement)
```

[Разбор связанной реализации](symbols-0446.md#sym-445412)

<a id="sym-445389"></a>

## Electra::FManifestParserDASH::GetRootEntities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 373 · function

```
FDashMPD_RootEntities Electra::FManifestParserDASH::GetRootEntities()
```

Возвращает результат MoveTemp с аргументами RootEntities. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–376

```
375 Возвращает MoveTemp(RootEntities)
```

<a id="sym-445390"></a>

## Electra::FManifestParserDASH::GetXLinkElements

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 378 · function

```
TArray<TWeakPtrTS<IDashMPDElement>> Electra::FManifestParserDASH::GetXLinkElements()
```

Возвращает результат MoveTemp с аргументами XLinkElements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–381

```
380 Возвращает MoveTemp(XLinkElements)
```

<a id="sym-445391"></a>

## Electra::FManifestParserDASH::AddXLinkElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 383 · function

```
void Electra::FManifestParserDASH::AddXLinkElement(const TSharedPtrTS<IDashMPDElement> & Element)
```

Передаёт управление XLinkElements.Emplace с аргументами Element. Сам вызов записан как отдельная инструкция.

AST · строки 383–386

```
385 Вызывает XLinkElements.Emplace(Element)
```

<a id="sym-445392"></a>

## Electra::FManifestParserDASH::PushNewElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 388 · function

```
bool Electra::FManifestParserDASH::PushNewElement(const TSharedPtrTS<IDashMPDElement> & NewElement,int32 InXmlLineNumber)
```

AST · строки 388–397

```
390 Вызывает NewElement->SetXMLLineNumber(InXmlLineNumber)
391 Если (ElementStack.Num())
393   Вызывает NewElement->SetParentElement(ElementStack.Last())
395 Вызывает ElementStack.Emplace(NewElement)
396 Возвращает true
```

<a id="sym-445393"></a>

## Electra::FManifestParserDASH::PopLastElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 398 · function

```
void Electra::FManifestParserDASH::PopLastElement(const TCHAR * ElementName)
```

AST · строки 398–403

```
400 Вызывает check(ElementStack.Num())
401 Вызывает check(StringHelpers::StringEquals(ElementName, *ElementStack.Last()->GetName()))
402 Вызывает ElementStack.Pop(EAllowShrinking::No)
```

<a id="sym-445394"></a>

## Electra::FManifestParserDASH::GetSBuilder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 405 · function

```
const TSharedPtrTS<FTimeline_S_ElementBuilder> & Electra::FManifestParserDASH::GetSBuilder()
```

Границы Ctags · строки 405–408

```
407 Возвращает S_Builder
```

<a id="sym-445395"></a>

## Electra::FManifestParserDASH::GetFCSBuilder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 410 · function

```
const TSharedPtrTS<FFailOver_FCS_ElementBuilder> & Electra::FManifestParserDASH::GetFCSBuilder()
```

Границы Ctags · строки 410–413

```
412 Возвращает FCS_Builder
```

<a id="sym-445396"></a>

## Electra::FManifestParserDASH::GetCurrentElementName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 415 · function

```
FString Electra::FManifestParserDASH::GetCurrentElementName() const
```

AST · строки 415–418

```
417 Возвращает ElementStack.Num() ? ElementStack.Last()->GetName() : FString()
```

<a id="sym-445397"></a>

## Electra::FManifestParserDASH::SetLastError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 420 · function

```
bool Electra::FManifestParserDASH::SetLastError(const FString & InMessage,uint16 InCode,UEMediaError InError=UEMEDIA_ERROR_DETAIL)
```

AST · строки 420–424

```
422 Записывает в LastErrorDetail значение CreateErrorAndLog(InMessage, InCode, InError)
423 Возвращает false
```

<a id="sym-445398"></a>

## Electra::FManifestParserDASH::CreateErrorAndLog

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 426 · prototype

```
FErrorDetail Electra::FManifestParserDASH::CreateErrorAndLog(const FString & InMessage,uint16 InCode,UEMediaError InError=UEMEDIA_ERROR_DETAIL)
```

[Разбор связанной реализации](symbols-0446.md#sym-445410)

<a id="sym-445399"></a>

## Electra::FManifestParserDASH::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 427 · prototype

```
void Electra::FManifestParserDASH::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

[Разбор связанной реализации](symbols-0446.md#sym-445411)

<a id="sym-445400"></a>

## Electra::FManifestParserDASH::ProcessXmlDeclaration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 430 · prototype

```
bool Electra::FManifestParserDASH::ProcessXmlDeclaration(const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445413)

<a id="sym-445401"></a>

## Electra::FManifestParserDASH::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 431 · prototype

```
bool Electra::FManifestParserDASH::ProcessElement(const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

[Разбор связанной реализации](symbols-0446.md#sym-445414)

<a id="sym-445402"></a>

## Electra::FManifestParserDASH::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 432 · prototype

```
bool Electra::FManifestParserDASH::ProcessAttribute(const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

[Разбор связанной реализации](symbols-0446.md#sym-445415)

<a id="sym-445403"></a>

## Electra::FManifestParserDASH::ProcessClose

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 433 · prototype

```
bool Electra::FManifestParserDASH::ProcessClose(const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-0446.md#sym-445416)

<a id="sym-445404"></a>

## Electra::FManifestParserDASH::ProcessComment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 434 · prototype

```
bool Electra::FManifestParserDASH::ProcessComment(const TCHAR * Comment)
```

[Разбор связанной реализации](symbols-0446.md#sym-445417)

<a id="sym-445405"></a>

## Electra::FManifestParserDASH::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 436 · prototype

```
void Electra::FManifestParserDASH::PostError(const FString & InMessage,uint16 InCode,UEMediaError InError=UEMEDIA_ERROR_DETAIL)
```

[Разбор связанной реализации](symbols-0446.md#sym-445409)

<a id="sym-445406"></a>

## Electra::IManifestParserDASH::BuildFromMPD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 456 · function

```
FErrorDetail Electra::IManifestParserDASH::BuildFromMPD(FDashMPD_RootEntities & OutRootEntities,TArray<TWeakPtrTS<IDashMPDElement>> & OutXLinkElements,TCHAR * InOutMPDXML,const TCHAR * InExpectedRootElement,IPlayerSessionServices * InPlayerSessionServices)
```

AST · строки 456–466

```
458 Объявляет — TUniquePtr<FManifestParserDASH> Parser = MakeUnique<FManifestParserDASH>(InPlayerSessionServices);
459 Объявляет — FErrorDetail Error = Parser->BuildFromMPD(InOutMPDXML, InExpectedRootElement);
460 Если (Error.IsOK())
462   Записывает в OutRootEntities значение Parser->GetRootEntities()
463   Записывает в OutXLinkElements значение Parser->GetXLinkElements()
465 Возвращает Error
```

<a id="sym-445407"></a>

## Electra::FManifestParserDASH::FManifestParserDASH

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 473 · function

```
Electra::FManifestParserDASH::FManifestParserDASH(IPlayerSessionServices * InPlayerSessionServices)
```

AST · строки 473–480

```
474 Инициализирует — : PlayerSessionServices(InPlayerSessionServices)
477 Записывает в S_Builder значение MakeSharedTS<FTimeline_S_ElementBuilder>(TEXT("S"), nullptr)
479 Записывает в FCS_Builder значение MakeSharedTS<FFailOver_FCS_ElementBuilder>(TEXT("FCS"), nullptr)
```

<a id="sym-445408"></a>

## Electra::FManifestParserDASH::~FManifestParserDASH

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 483 · function

```
Electra::FManifestParserDASH::~FManifestParserDASH()
```

AST · строки 483–485

```
484 Пустое тело функции.
```

<a id="sym-445409"></a>

## Electra::FManifestParserDASH::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 488 · function

```
void Electra::FManifestParserDASH::PostError(const FString & InMessage,uint16 InCode,UEMediaError InError)
```

AST · строки 488–500

```
490 Вызывает LastErrorDetail.Clear()
491 Вызывает LastErrorDetail.SetError(InError != UEMEDIA_ERROR_OK ? InError : UEMEDIA_ERROR_DETAIL)
492 Вызывает LastErrorDetail.SetFacility(Facility::EFacility::DASHMPDParser)
493 Вызывает LastErrorDetail.SetCode(InCode)
494 Вызывает LastErrorDetail.SetMessage(InMessage)
495 Вызывает check(PlayerSessionServices)
496 Если (PlayerSessionServices)
498   Вызывает PlayerSessionServices->PostError(LastErrorDetail)
```

<a id="sym-445410"></a>

## Electra::FManifestParserDASH::CreateErrorAndLog

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 503 · function

```
FErrorDetail Electra::FManifestParserDASH::CreateErrorAndLog(const FString & InMessage,uint16 InCode,UEMediaError InError)
```

AST · строки 503–516

```
505 Объявляет — FErrorDetail err;
506 Вызывает err.SetError(InError != UEMEDIA_ERROR_OK ? InError : UEMEDIA_ERROR_DETAIL)
507 Вызывает err.SetFacility(Facility::EFacility::DASHMPDParser)
508 Вызывает err.SetCode(InCode)
509 Вызывает err.SetMessage(InMessage)
510 Вызывает check(PlayerSessionServices)
511 Если (PlayerSessionServices)
513   Вызывает PlayerSessionServices->PostLog(Facility::EFacility::DASHMPDParser, IInfoLog::ELevel::Error, err.GetPrintable())
515 Возвращает err
```

<a id="sym-445411"></a>

## Electra::FManifestParserDASH::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 519 · function

```
void Electra::FManifestParserDASH::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

AST · строки 519–525

```
521 Если (PlayerSessionServices)
523   Вызывает PlayerSessionServices->PostLog(Facility::EFacility::DASHMPDParser, Level, Message)
```

<a id="sym-445412"></a>

## Electra::FManifestParserDASH::BuildFromMPD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 528 · function

```
FErrorDetail Electra::FManifestParserDASH::BuildFromMPD(TCHAR * InOutMPDXML,const TCHAR * InExpectedRootElement)
```

AST · строки 528–553

```
530 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_DASH_BuildFromMPD)
531 Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, DASH_BuildFromMPD)
533 Объявляет — FText ErrorMsg;
534 Объявляет — int32 ErrorLine = 0;
535 Объявляет — const TCHAR* NoFile = TEXT("");
536 Записывает в ExpectedRootElement значение InExpectedRootElement
537 Если (InOutMPDXML)
539   Если (!FFastXml::ParseXmlFile(this, NoFile, InOutMPDXML, nullptr, false, false, ErrorMsg, ErrorLine))
542     Если (!LastErrorDetail.IsSet())
544       Записывает в LastErrorDetail значение CreateErrorAndLog(FString::Printf(TEXT("XML parser failed with '%s' on line %d"), *(ErrorMsg.ToString()), ErrorLine), ERRCODE_DASH_MPD_PARSER_XML_PARSER_FAILED)
548 Иначе
550   Записывает в LastErrorDetail значение CreateErrorAndLog(FString::Printf(TEXT("No XML was given to parse")), ERRCODE_DASH_MPD_PARSER_XML_PARSER_FAILED)
552 Возвращает LastErrorDetail
```

<a id="sym-445413"></a>

## Electra::FManifestParserDASH::ProcessXmlDeclaration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 566 · function

```
bool Electra::FManifestParserDASH::ProcessXmlDeclaration(const TCHAR * ElementData,int32 XmlFileLineNumber)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 566–570

```
569 Возвращает true
```

<a id="sym-445414"></a>

## Electra::FManifestParserDASH::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 582 · function

```
bool Electra::FManifestParserDASH::ProcessElement(const TCHAR * ElementName,const TCHAR * InElementData,int32 XmlFileLineNumber)
```

AST · строки 582–653

```
584 Объявляет — FString ElementData(InElementData);
585 Если (!RemoveXMLEntities(this, ElementData, XmlFileLineNumber))
587   Возвращает false
597 Если (ElementStack.Num() == 0)
599   Если (ExpectedRootElement && !StringHelpers::StringEquals(ElementName, ExpectedRootElement))
601     Записывает в LastErrorDetail значение CreateErrorAndLog(FString::Printf(TEXT("Expected root element <%s> but got <%s>"), ExpectedRootElement, ElementName), ERRCODE_DASH_MPD_PARSER_BAD_ROOT_ELEMENT)
602     Возвращает false
604   Если (StringHelpers::StringEquals(ElementName, ELEMENT(MPD)))
606     Вызывает RootEntities.MPDs.Emplace(MakeSharedTS<FDashMPD_MPDType>(ElementName, *ElementData))
607     Вызывает PushNewElement(RootEntities.MPDs.Last(), XmlFileLineNumber)
609   Иначе
609     Если (StringHelpers::StringEquals(ElementName, ELEMENT(Period)))
611       Вызывает RootEntities.Periods.Emplace(MakeSharedTS<FDashMPD_PeriodType>(ElementName, *ElementData))
612       Вызывает PushNewElement(RootEntities.Periods.Last(), XmlFileLineNumber)
614     Иначе
614       Если (StringHelpers::StringEquals(ElementName, ELEMENT(AdaptationSet)))
616         Вызывает RootEntities.AdaptationSets.Emplace(MakeSharedTS<FDashMPD_AdaptationSetType>(ElementName, *ElementData))
617         Вызывает PushNewElement(RootEntities.AdaptationSets.Last(), XmlFileLineNumber)
619       Иначе
619         Если (StringHelpers::StringEquals(ElementName, ELEMENT(up_UrlQueryInfo)) || StringHelpers::StringEquals(ElementName, ELEMENT(up_ExtUrlQueryInfo)) || StringHelpers::StringEquals(ElementName, ELEMENT(up_ExtHttpHeaderInfo)))
621           Вызывает RootEntities.UrlQueries.Emplace(MakeSharedTS<FDashMPD_UrlQueryInfoType>(ElementName, *ElementData))
622           Вызывает PushNewElement(RootEntities.UrlQueries.Last(), XmlFileLineNumber)
624         Иначе
624           Если (StringHelpers::StringEquals(ElementName, ELEMENT(InitializationSet)))
626             Вызывает RootEntities.InitializationSets.Emplace(MakeSharedTS<FDashMPD_InitializationSetType>(ElementName, *ElementData))
627             Вызывает PushNewElement(RootEntities.InitializationSets.Last(), XmlFileLineNumber)
629           Иначе
629             Если (StringHelpers::StringEquals(ElementName, ELEMENT(EventStream)))
631               Вызывает RootEntities.EventStreams.Emplace(MakeSharedTS<FDashMPD_EventStreamType>(ElementName, *ElementData))
632               Вызывает PushNewElement(RootEntities.EventStreams.Last(), XmlFileLineNumber)
634             Иначе
634               Если (StringHelpers::StringEquals(ElementName, ELEMENT(SegmentList)))
636                 Вызывает RootEntities.SegmentLists.Emplace(MakeSharedTS<FDashMPD_SegmentListType>(ElementName, *ElementData))
637                 Вызывает PushNewElement(RootEntities.SegmentLists.Last(), XmlFileLineNumber)
639               Иначе
641                 Записывает в LastErrorDetail значение CreateErrorAndLog(FString::Printf(TEXT("Unexpected root element <%s>"), ElementName), ERRCODE_DASH_MPD_PARSER_BAD_ROOT_ELEMENT)
642                 Возвращает false
645 Иначе
648   Вызывает check(ElementStack.Num())
649   Вызывает check(ElementStack.Last().IsValid())
650   Возвращает ElementStack.Last()->ProcessElement(this, ElementName, *ElementData, XmlFileLineNumber)
652 Возвращает true
```

<a id="sym-445415"></a>

## Electra::FManifestParserDASH::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 663 · function

```
bool Electra::FManifestParserDASH::ProcessAttribute(const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 663–688

```
665 Если (ElementStack.Num())
667   Вызывает check(ElementStack.Last().IsValid())
670   Если (StringHelpers::StringStartsWith(AttributeName, ATTR(xmlns), 5))
672     Объявляет — FErrorDetail err = ElementStack.Last()->AddNamespace(AttributeName, AttributeValue);
673     Если (err.IsSet())
675       Записывает в LastErrorDetail значение err
676       Возвращает false
678     Возвращает true
681   Возвращает ElementStack.Last()->ProcessAttribute(this, AttributeName, AttributeValue)
683 Иначе
685   Записывает в LastErrorDetail значение CreateErrorAndLog(FString::Printf(TEXT("Cannot process attribute <%s>=\"%s\" with no existing root element!"), AttributeName, AttributeValue), ERRCODE_DASH_MPD_PARSER_BAD_ROOT_ELEMENT)
686   Возвращает false
```

<a id="sym-445416"></a>

## Electra::FManifestParserDASH::ProcessClose

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 697 · function

```
bool Electra::FManifestParserDASH::ProcessClose(const TCHAR * ElementName)
```

AST · строки 697–713

```
699 Если (ElementStack.Num() == 0)
701   Записывает в LastErrorDetail значение CreateErrorAndLog(FString::Printf(TEXT("Internal parser stack got mangled processing element <%s>"), ElementName), ERRCODE_DASH_MPD_PARSER_XML_PARSER_FAILED)
702   Возвращает false
704 Иначе
708   Объявляет — bool bContinue = ElementStack.Last()->ProcessClose(this, ElementName);
710   Вызывает PopLastElement(ElementName)
711   Возвращает bContinue
```

<a id="sym-445417"></a>

## Electra::FManifestParserDASH::ProcessComment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 720 · function

```
bool Electra::FManifestParserDASH::ProcessComment(const TCHAR * Comment)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 720–724

```
723 Возвращает true
```

<a id="sym-445418"></a>

## Electra::IDashMPDElement::GetDocumentURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 729 · function

```
FString Electra::IDashMPDElement::GetDocumentURL() const
```

AST · строки 729–735

```
732 Вызывает check(GetElementType() != EType::MPD)
733 Объявляет — TSharedPtrTS<IDashMPDElement> Parent = GetParentElement();
734 Возвращает Parent.IsValid() ? Parent->GetDocumentURL() : FString()
```

<a id="sym-445419"></a>

## Electra::IDashMPDElement::GetBaseURLs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 737 · function

```
const TArray<TSharedPtrTS<FDashMPD_BaseURLType>> & Electra::IDashMPDElement::GetBaseURLs() const
```

Границы Ctags · строки 737–741

```
739 Объявляет — static TArray<TSharedPtrTS<FDashMPD_BaseURLType>> NoBaseURLs;
740 Возвращает NoBaseURLs
```

<a id="sym-445420"></a>

## Electra::IDashMPDElement::GetEssentialProperties

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 742 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::IDashMPDElement::GetEssentialProperties() const
```

Границы Ctags · строки 742–746

```
744 Объявляет — static TArray<TSharedPtrTS<FDashMPD_DescriptorType>> NoEssentialProperties;
745 Возвращает NoEssentialProperties
```

<a id="sym-445421"></a>

## Electra::IDashMPDElement::GetSupplementalProperties

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 747 · function

```
const TArray<TSharedPtrTS<FDashMPD_DescriptorType>> & Electra::IDashMPDElement::GetSupplementalProperties() const
```

Границы Ctags · строки 747–751

```
749 Объявляет — static TArray<TSharedPtrTS<FDashMPD_DescriptorType>> NoSupplementalProperties;
750 Возвращает NoSupplementalProperties
```

<a id="sym-445422"></a>

## Electra::IDashMPDElement::GetXLink

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 752 · function

```
IDashMPDElement::FXLink & Electra::IDashMPDElement::GetXLink()
```

Границы Ctags · строки 752–756

```
754 Объявляет — static FXLink NoXlink;
755 Возвращает NoXlink
```

<a id="sym-445423"></a>

## Electra::IDashMPDElement::ReplaceChildElementWithRemoteEntities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 757 · function

```
int32 Electra::IDashMPDElement::ReplaceChildElementWithRemoteEntities(TSharedPtrTS<IDashMPDElement> Element,const FDashMPD_RootEntities & NewRootEntities,int64 OldResolveID,int64 NewResolveID)
```

AST · строки 757–761

```
759 Вызывает check(Element.IsValid() && Element->GetParentElement().IsValid() && Element->GetParentElement().Get() == this)
760 Возвращает -1
```

<a id="sym-445424"></a>

## Electra::IDashMPDElement::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 765 · function

```
bool Electra::IDashMPDElement::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

AST · строки 765–780

```
767 Объявляет — bool bEmitWarning = true;
770 Если (GetElementType() == EType::Descriptor || GetElementType() == EType::Event || GetElementType() == EType::Other)
772   Записывает в bEmitWarning значение false
774 Если (bEmitWarning)
776   Вызывает Builder->LogMessage(IInfoLog::ELevel::Info, FString::Printf(TEXT("Element <%s> of <%s> in line %d will be ignored"), ElementName, *Builder->GetCurrentElementName(), XmlFileLineNumber))
778 Вызывает OtherChildren.Emplace(MakeSharedTS<FDashMPD_OtherType>(ElementName, ElementData))
779 Возвращает Builder->PushNewElement(OtherChildren.Last(), XmlFileLineNumber)
```

<a id="sym-445425"></a>

## Electra::IDashMPDElement::NoChildElementAllowed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 782 · function

```
bool Electra::IDashMPDElement::NoChildElementAllowed(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

AST · строки 782–785

```
784 Возвращает Builder->SetLastError(FString::Printf(TEXT("<%s> element cannot have children like <%s> in line %d"), *GetName(), ElementName, GetXMLLineNumber()), ERRCODE_DASH_MPD_PARSER_ELEMENT_CANNOT_HAVE_CHILDREN)
```

<a id="sym-445426"></a>

## Electra::IDashMPDElement::ProcessClose

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 787 · function

```
bool Electra::IDashMPDElement::ProcessClose(FManifestParserDASH * Builder,const TCHAR * ElementName)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 787–790

```
789 Возвращает true
```

<a id="sym-445427"></a>

## Electra::IDashMPDElement::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 792 · function

```
bool Electra::IDashMPDElement::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 792–829

```
794 Объявляет — bool bEmitWarning = true;
796 Объявляет — FString an(AttributeName);
797 Объявляет — int32 ColonPos = an.Find(TEXT(":"));
798 Если (ColonPos != INDEX_NONE)
800   Объявляет — FString NS = an.Mid(0, ColonPos);
803   Если (NS.Equals(TEXT("xsi")))
805     Записывает в bEmitWarning значение false
807   Иначе
818 Если (GetElementType() == EType::Descriptor || GetElementType() == EType::ContentSteering || GetElementType() == EType::ClientDataReporting || GetElementType() == EType::Other)
820   Записывает в bEmitWarning значение false
823 Если (bEmitWarning)
825   Вызывает Builder->LogMessage(IInfoLog::ELevel::Info, FString::Printf(TEXT("Attribute '%s' on <%s> element in line %d will be ignored"), AttributeName, *Builder->GetCurrentElementName(), GetXMLLineNumber()))
827 Вызывает OtherAttributes.Emplace(FXmlAttribute({an, FString(AttributeValue)}))
828 Возвращает true
```

<a id="sym-445428"></a>

## Electra::IDashMPDElement::HandleXLink

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 831 · function

```
bool Electra::IDashMPDElement::HandleXLink(IDashMPDElement::FXLink & OutXLink,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 831–848

```
833 Если (AttrEquals(xlink_href))
835   Объявляет — bool bOk = ParseStringAttribute(OutXLink.Href, Builder, AttributeName, AttributeValue, GetXMLLineNumber());
836   Если (bOk)
838     Вызывает Builder->AddXLinkElement(AsShared())
840   Возвращает bOk
842 Иначе
842   Если (AttrEquals(xlink_actuate))
844     Возвращает ParseStringAttribute(OutXLink.Actuate, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
847 Возвращает false
```

<a id="sym-445429"></a>

## Electra::IDashMPDXMLElementBuilder::AddNamespace

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 851 · function

```
FErrorDetail Electra::IDashMPDXMLElementBuilder::AddNamespace(const TCHAR * Name,const TCHAR * URI)
```

AST · строки 851–864

```
853 Объявляет — FString Space, Scheme;
855 Если (StringHelpers::StringStartsWith(Name, ATTR(xmlns_colon), 6))
857   Записывает в Space значение FString(Name + 6)
859 Вызывает Namespaces.Emplace(Space, FString(URI))
863 Возвращает FErrorDetail()
```

<a id="sym-445430"></a>

## Electra::FDashMPD_MPDType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 868 · function

```
bool Electra::FDashMPD_MPDType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

AST · строки 868–940

```
870 Если (StringHelpers::StringEquals(ElementName, ELEMENT(Period)))
872   Вызывает Periods.Emplace(MakeSharedTS<FDashMPD_PeriodType>(ElementName, ElementData))
873   Возвращает Builder->PushNewElement(Periods.Last(), XmlFileLineNumber)
875 Иначе
875   Если (StringHelpers::StringEquals(ElementName, ELEMENT(BaseURL)))
877     Вызывает BaseURLs.Emplace(MakeSharedTS<FDashMPD_BaseURLType>(ElementName, ElementData))
878     Возвращает Builder->PushNewElement(BaseURLs.Last(), XmlFileLineNumber)
880   Иначе
880     Если (StringHelpers::StringEquals(ElementName, ELEMENT(Location)))
882       Вызывает Locations.Emplace(MakeSharedTS<FDashMPD_OtherType>(ElementName, ElementData))
883       Возвращает Builder->PushNewElement(Locations.Last(), XmlFileLineNumber)
885     Иначе
885       Если (StringHelpers::StringEquals(ElementName, ELEMENT(ProgramInformation)))
887         Вызывает ProgramInformations.Emplace(MakeSharedTS<FDashMPD_ProgramInformationType>(ElementName, ElementData))
888         Возвращает Builder->PushNewElement(ProgramInformations.Last(), XmlFileLineNumber)
890       Иначе
890         Если (StringHelpers::StringEquals(ElementName, ELEMENT(EssentialProperty)))
892           Вызывает EssentialProperties.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
893           Возвращает Builder->PushNewElement(EssentialProperties.Last(), XmlFileLineNumber)
895         Иначе
895           Если (StringHelpers::StringEquals(ElementName, ELEMENT(SupplementalProperty)))
897             Вызывает SupplementalProperties.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
898             Возвращает Builder->PushNewElement(SupplementalProperties.Last(), XmlFileLineNumber)
900           Иначе
900             Если (StringHelpers::StringEquals(ElementName, ELEMENT(UTCTiming)))
902               Вызывает UTCTimings.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
903               Возвращает Builder->PushNewElement(UTCTimings.Last(), XmlFileLineNumber)
905             Иначе
905               Если (StringHelpers::StringEquals(ElementName, ELEMENT(ServiceDescription)))
907                 Вызывает ServiceDescriptions.Emplace(MakeSharedTS<FDashMPD_ServiceDescriptionType>(ElementName, ElementData))
908                 Возвращает Builder->PushNewElement(ServiceDescriptions.Last(), XmlFileLineNumber)
910               Иначе
910                 Если (StringHelpers::StringEquals(ElementName, ELEMENT(InitializationSet)))
912                   Вызывает InitializationSets.Emplace(MakeSharedTS<FDashMPD_InitializationSetType>(ElementName, ElementData))
913                   Возвращает Builder->PushNewElement(InitializationSets.Last(), XmlFileLineNumber)
915                 Иначе
915                   Если (StringHelpers::StringEquals(ElementName, ELEMENT(InitializationGroup)))
917                     Вызывает InitializationGroups.Emplace(MakeSharedTS<FDashMPD_UIntVWithIDType>(ElementName, ElementData))
918                     Возвращает Builder->PushNewElement(InitializationGroups.Last(), XmlFileLineNumber)
920                   Иначе
920                     Если (StringHelpers::StringEquals(ElementName, ELEMENT(InitializationPresentation)))
922                       Вызывает InitializationPresentations.Emplace(MakeSharedTS<FDashMPD_UIntVWithIDType>(ElementName, ElementData))
923                       Возвращает Builder->PushNewElement(InitializationPresentations.Last(), XmlFileLineNumber)
925                     Иначе
925                       Если (StringHelpers::StringEquals(ElementName, ELEMENT(LeapSecondInformation)))
927                         Записывает в LeapSecondInformation значение MakeSharedTS<FDashMPD_LeapSecondInformationType>(ElementName, ElementData)
928                         Возвращает Builder->PushNewElement(LeapSecondInformation, XmlFileLineNumber)
930                       Иначе
930                         Если (StringHelpers::StringEquals(ElementName, ELEMENT(ContentSteering)))
932                           Записывает в ContentSteering значение MakeSharedTS<FDashMPD_ContentSteeringType>(ElementName, ElementData)
933                           Возвращает Builder->PushNewElement(ContentSteering, XmlFileLineNumber)
935                         Иначе
938                           Возвращает Super::ProcessElement(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445431"></a>

## Electra::FDashMPD_MPDType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 942 · function

```
bool Electra::FDashMPD_MPDType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 942–1000

```
944 Если (AttrEquals(id))
946   Возвращает ParseStringAttribute(ID, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
948 Иначе
948   Если (AttrEquals(type))
950     Возвращает ParseStringAttribute(Type, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
952   Иначе
952     Если (AttrEquals(profiles))
954       Возвращает ParseStringArray(Profiles, TEXT(","), Builder, AttributeName, AttributeValue, GetXMLLineNumber())
956     Иначе
956       Если (AttrEquals(mediaPresentationDuration))
958         Возвращает ParseDuration(MediaPresentationDuration, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
960       Иначе
960         Если (AttrEquals(minBufferTime))
962           Возвращает ParseDuration(MinBufferTime, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
964         Иначе
964           Если (AttrEquals(minimumUpdatePeriod))
966             Возвращает ParseDuration(MinimumUpdatePeriod, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
968           Иначе
968             Если (AttrEquals(timeShiftBufferDepth))
970               Возвращает ParseDuration(TimeShiftBufferDepth, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
972             Иначе
972               Если (AttrEquals(suggestedPresentationDelay))
974                 Возвращает ParseDuration(SuggestedPresentationDelay, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
976               Иначе
976                 Если (AttrEquals(maxSegmentDuration))
978                   Возвращает ParseDuration(MaxSegmentDuration, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
980                 Иначе
980                   Если (AttrEquals(maxSubsegmentDuration))
982                     Возвращает ParseDuration(MaxSubsegmentDuration, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
984                   Иначе
984                     Если (AttrEquals(availabilityStartTime))
986                       Возвращает ParseDateTime(AvailabilityStartTime, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
988                     Иначе
988                       Если (AttrEquals(availabilityEndTime))
990                         Возвращает ParseDateTime(AvailabilityEndTime, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
992                       Иначе
992                         Если (AttrEquals(publishTime))
994                           Возвращает ParseDateTime(PublishTime, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
996                         Иначе
998                           Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445432"></a>

## Electra::FDashMPD_MPDType::ReplaceChildElementWithRemoteEntities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1002 · function

```
int32 Electra::FDashMPD_MPDType::ReplaceChildElementWithRemoteEntities(TSharedPtrTS<IDashMPDElement> Element,const FDashMPD_RootEntities & NewRootEntities,int64 OldResolveID,int64 NewResolveID)
```

AST · строки 1002–1057

```
1004 Если (Element->GetElementType() == IDashMPDElement::EType::Period)
1006   Объявляет — bool bReplaced = false;
1007   Цикл — for(int32 i=0; i<Periods.Num(); ++i)
1009     Если (Periods[i] == Element)
1011       Вызывает Periods.RemoveAt(i)
1012       Если (NewRootEntities.Periods.Num())
1016         Цикл — for(int32 j=0; j<NewRootEntities.Periods.Num(); ++j)
1018           Вызывает NewRootEntities.Periods[j]->SetParentElement(AsShared())
1019           Записывает в NewRootEntities.Periods[j]->GetXLink().LastResolveID значение NewResolveID
1020           Записывает в NewRootEntities.Periods[j]->GetXLink().bWasRemoteEntity значение true
1022         Вызывает Periods.Insert(NewRootEntities.Periods, i)
1024       Записывает в bReplaced значение true
1025       Выходит из ближайшего цикла или switch — break;
1028   Возвращает bReplaced ? 1 : 0
1030 Иначе
1030   Если (Element->GetElementType() == IDashMPDElement::EType::InitializationSet)
1032     Объявляет — bool bReplaced = false;
1033     Цикл — for(int32 i=0; i<InitializationSets.Num(); ++i)
1035       Если (InitializationSets[i] == Element)
1037         Вызывает InitializationSets.RemoveAt(i)
1038         Если (NewRootEntities.InitializationSets.Num())
1042           Цикл — for(int32 j=0; j<NewRootEntities.InitializationSets.Num(); ++j)
1044             Вызывает NewRootEntities.InitializationSets[j]->SetParentElement(AsShared())
1045             Записывает в NewRootEntities.InitializationSets[j]->GetXLink().LastResolveID значение NewResolveID
1046             Записывает в NewRootEntities.InitializationSets[j]->GetXLink().bWasRemoteEntity значение true
1048           Вызывает InitializationSets.Insert(NewRootEntities.InitializationSets, i)
1050         Записывает в bReplaced значение true
1051         Выходит из ближайшего цикла или switch — break;
1054     Возвращает bReplaced ? 1 : 0
1056 Возвращает -2
```

<a id="sym-445433"></a>

## Electra::FDashMPD_ProgramInformationType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1061 · function

```
bool Electra::FDashMPD_ProgramInformationType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

AST · строки 1061–1082

```
1063 Если (StringHelpers::StringEquals(ElementName, ELEMENT(Title)))
1065   Записывает в Title значение MakeSharedTS<FDashMPD_OtherType>(ElementName, ElementData)
1066   Возвращает Builder->PushNewElement(Title, XmlFileLineNumber)
1068 Иначе
1068   Если (StringHelpers::StringEquals(ElementName, ELEMENT(Source)))
1070     Записывает в Source значение MakeSharedTS<FDashMPD_OtherType>(ElementName, ElementData)
1071     Возвращает Builder->PushNewElement(Source, XmlFileLineNumber)
1073   Иначе
1073     Если (StringHelpers::StringEquals(ElementName, ELEMENT(Copyright)))
1075       Записывает в Copyright значение MakeSharedTS<FDashMPD_OtherType>(ElementName, ElementData)
1076       Возвращает Builder->PushNewElement(Copyright, XmlFileLineNumber)
1078     Иначе
1080       Возвращает Super::ProcessElement(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445434"></a>

## Electra::FDashMPD_ProgramInformationType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1084 · function

```
bool Electra::FDashMPD_ProgramInformationType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 1084–1098

```
1086 Если (AttrEquals(lang))
1088   Возвращает ParseStringAttribute(Language, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1090 Иначе
1090   Если (AttrEquals(moreInformationURL))
1092     Возвращает ParseStringAttribute(MoreInformationURL, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1094   Иначе
1096     Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445435"></a>

## Electra::FDashMPD_URLType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1102 · function

```
bool Electra::FDashMPD_URLType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 1102–1116

```
1104 Если (AttrEquals(sourceURL))
1106   Возвращает ParseStringAttribute(SourceURL, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1108 Иначе
1108   Если (AttrEquals(range))
1110     Возвращает ParseStringAttribute(Range, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1112   Иначе
1114     Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445436"></a>

## Electra::FDashMPD_BaseURLType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1120 · function

```
bool Electra::FDashMPD_BaseURLType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

Возвращает результат NoChildElementAllowed с аргументами Builder, ElementName, ElementData, XmlFileLineNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1120–1123

```
1122 Возвращает NoChildElementAllowed(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445437"></a>

## Electra::FDashMPD_BaseURLType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1125 · function

```
bool Electra::FDashMPD_BaseURLType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 1125–1161

```
1127 Если (AttrEquals(serviceLocation))
1129   Возвращает ParseStringAttribute(ServiceLocation, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1131 Иначе
1131   Если (AttrEquals(byteRange))
1133     Возвращает ParseStringAttribute(ByteRange, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1135   Иначе
1135     Если (AttrEquals(availabilityTimeOffset))
1137       Возвращает ParseDoubleAttribute(AvailabilityTimeOffset, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1139     Иначе
1139       Если (AttrEquals(availabilityTimeComplete))
1141         Возвращает ParseBooleanAttribute(bAvailabilityTimeComplete, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1143       Иначе
1143         Если (AttrEquals(timeShiftBufferDepth))
1145           Возвращает ParseDuration(TimeShiftBufferDepth, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1148         Иначе
1148           Если (AttrEquals(dvb_priority))
1150             Возвращает ParseIntAttribute(DVBPriority, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1152           Иначе
1152             Если (AttrEquals(dvb_weight))
1154               Возвращает ParseIntAttribute(DVBWeight, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1157             Иначе
1159               Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445438"></a>

## Electra::FDashMPD_SegmentURLType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1165 · function

```
bool Electra::FDashMPD_SegmentURLType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 1165–1187

```
1167 Если (AttrEquals(media))
1169   Возвращает ParseStringAttribute(Media, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1171 Иначе
1171   Если (AttrEquals(mediaRange))
1173     Возвращает ParseStringAttribute(MediaRange, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1175   Иначе
1175     Если (AttrEquals(index))
1177       Возвращает ParseStringAttribute(Index, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1179     Иначе
1179       Если (AttrEquals(indexRange))
1181         Возвращает ParseStringAttribute(IndexRange, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1183       Иначе
1185         Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445439"></a>

## Electra::FDashMPD_UrlQueryInfoType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1191 · function

```
bool Electra::FDashMPD_UrlQueryInfoType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 1191–1225

```
1193 Если (AttrEquals(queryTemplate))
1195   Возвращает ParseStringAttribute(QueryTemplate, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1197 Иначе
1197   Если (AttrEquals(useMPDUrlQuery))
1199     Возвращает ParseBooleanAttribute(bUseMPDUrlQuery, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1201   Иначе
1201     Если (AttrEquals(queryString))
1203       Возвращает ParseStringAttribute(QueryString, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1205     Иначе
1205       Если (HandleXLink(XLink, Builder, AttributeName, AttributeValue))
1207         Возвращает true
1209       Иначе
1209         Если (AttrEquals(includeInRequests))
1211           Возвращает ParseStringArray(IncludeInRequests, TEXT(" "), Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1213         Иначе
1213           Если (AttrEquals(headerParamSource))
1215             Возвращает ParseStringArray(HeaderParamSources, TEXT(" "), Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1217           Иначе
1217             Если (AttrEquals(sameOriginOnly))
1219               Возвращает ParseBooleanAttribute(bSameOriginOnly, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1221             Иначе
1223               Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445440"></a>

## Electra::FDashMPD_DescriptorType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1229 · function

```
bool Electra::FDashMPD_DescriptorType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

AST · строки 1229–1261

```
1232 Если (StringHelpers::StringEquals(ElementName, ELEMENT(up_UrlQueryInfo)) && StringHelpers::StringEquals(*SchemeIdUri, Tags::Scheme_urn_mpeg_dash_urlparam_2014))
1234   Если (StringHelpers::StringEquals(*GetName(), ELEMENT(EssentialProperty)) || StringHelpers::StringEquals(*GetName(), ELEMENT(SupplementalProperty)))
1236     Вызывает WellKnownDescriptors.Emplace(MakeSharedTS<FDashMPD_UrlQueryInfoType>(ElementName, ElementData))
1237     Возвращает Builder->PushNewElement(WellKnownDescriptors.Last(), XmlFileLineNumber)
1239   Иначе
1241     Возвращает Super::ProcessElement(Builder, ElementName, ElementData, XmlFileLineNumber)
1244 Иначе
1244   Если ((StringHelpers::StringEquals(ElementName, ELEMENT(up_ExtUrlQueryInfo)) || StringHelpers::StringEquals(ElementName, ELEMENT(up_ExtHttpHeaderInfo))) && StringHelpers::StringEquals(*SchemeIdUri, Tags::Scheme_urn_mpeg_dash_urlparam_2016))
1246     Если (StringHelpers::StringEquals(*GetName(), ELEMENT(EssentialProperty)) || StringHelpers::StringEquals(*GetName(), ELEMENT(SupplementalProperty)))
1248       Вызывает WellKnownDescriptors.Emplace(MakeSharedTS<FDashMPD_UrlQueryInfoType>(ElementName, ElementData, StringHelpers::StringEquals(ElementName, ELEMENT(up_ExtUrlQueryInfo)) ? FDashMPD_UrlQueryInfoType::EExtendedUrlInfoType::ExtUrlQueryInfo : FDashMPD_UrlQueryInfoType::EExtendedUrlInfoType::ExtHttpHeaderInfo))
1250       Возвращает Builder->PushNewElement(WellKnownDescriptors.Last(), XmlFileLineNumber)
1252     Иначе
1254       Возвращает Super::ProcessElement(Builder, ElementName, ElementData, XmlFileLineNumber)
1257   Иначе
1259     Возвращает Super::ProcessElement(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445441"></a>

## Electra::FDashMPD_DescriptorType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1263 · function

```
bool Electra::FDashMPD_DescriptorType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 1263–1281

```
1265 Если (AttrEquals(id))
1267   Возвращает ParseStringAttribute(ID, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1269 Иначе
1269   Если (AttrEquals(schemeIdUri))
1271     Возвращает ParseStringAttribute(SchemeIdUri, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1273   Иначе
1273     Если (AttrEquals(value))
1275       Возвращает ParseStringAttribute(Value, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1277     Иначе
1279       Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445442"></a>

## Electra::FDashMPD_DescriptorType::ReplaceChildElementWithRemoteEntities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1283 · function

```
int32 Electra::FDashMPD_DescriptorType::ReplaceChildElementWithRemoteEntities(TSharedPtrTS<IDashMPDElement> Element,const FDashMPD_RootEntities & NewRootEntities,int64 OldResolveID,int64 NewResolveID)
```

AST · строки 1283–1312

```
1285 Если (Element->GetElementType() == IDashMPDElement::EType::URLQueryInfo)
1287   Объявляет — bool bReplaced = false;
1288   Цикл — for(int32 i=0; i<WellKnownDescriptors.Num(); ++i)
1290     Если (WellKnownDescriptors[i] == Element)
1292       Вызывает WellKnownDescriptors.RemoveAt(i)
1293       Если (NewRootEntities.UrlQueries.Num())
1297         Цикл — for(int32 j=0; j<NewRootEntities.UrlQueries.Num(); ++j)
1299           Вызывает NewRootEntities.UrlQueries[j]->SetParentElement(AsShared())
1300           Записывает в NewRootEntities.UrlQueries[j]->GetXLink().LastResolveID значение NewResolveID
1301           Записывает в NewRootEntities.UrlQueries[j]->GetXLink().bWasRemoteEntity значение true
1302           Вызывает WellKnownDescriptors.Insert(NewRootEntities.UrlQueries[j], i+j)
1305       Записывает в bReplaced значение true
1306       Выходит из ближайшего цикла или switch — break;
1309   Возвращает bReplaced ? 1 : 0
1311 Возвращает -2
```

<a id="sym-445443"></a>

## Electra::FDashMPD_EventType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1316 · function

```
bool Electra::FDashMPD_EventType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 1316–1342

```
1318 Если (AttrEquals(presentationTime))
1320   Возвращает ParseUIntAttribute(PresentationTime, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1322 Иначе
1322   Если (AttrEquals(duration))
1324     Возвращает ParseUIntAttribute(Duration, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1326   Иначе
1326     Если (AttrEquals(id))
1328       Возвращает ParseUIntAttribute(ID, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1330     Иначе
1330       Если (AttrEquals(contentEncoding))
1332         Возвращает ParseStringAttribute(ContentEncoding, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1334       Иначе
1334         Если (AttrEquals(messageData))
1336           Возвращает ParseStringAttribute(MessageData, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1338         Иначе
1340           Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445444"></a>

## Electra::FDashMPD_EventStreamType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1346 · function

```
bool Electra::FDashMPD_EventStreamType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

AST · строки 1346–1357

```
1348 Если (StringHelpers::StringEquals(ElementName, ELEMENT(Event)))
1350   Вызывает Events.Emplace(MakeSharedTS<FDashMPD_EventType>(ElementName, ElementData))
1351   Возвращает Builder->PushNewElement(Events.Last(), XmlFileLineNumber)
1353 Иначе
1355   Возвращает Super::ProcessElement(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445445"></a>

## Electra::FDashMPD_EventStreamType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1359 · function

```
bool Electra::FDashMPD_EventStreamType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 1359–1385

```
1361 Если (AttrEquals(timescale))
1363   Возвращает ParseUIntAttribute(Timescale, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1365 Иначе
1365   Если (AttrEquals(schemeIdUri))
1367     Возвращает ParseStringAttribute(SchemeIdUri, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1369   Иначе
1369     Если (AttrEquals(value))
1371       Возвращает ParseStringAttribute(Value, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1373     Иначе
1373       Если (AttrEquals(presentationTimeOffset))
1375         Возвращает ParseUIntAttribute(PresentationTimeOffset, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1377       Иначе
1377         Если (HandleXLink(XLink, Builder, AttributeName, AttributeValue))
1379           Возвращает true
1381         Иначе
1383           Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445446"></a>

## Electra::FDashMPD_PeriodType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1389 · function

```
bool Electra::FDashMPD_PeriodType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

AST · строки 1389–1455

```
1391 Если (StringHelpers::StringEquals(ElementName, ELEMENT(AdaptationSet)))
1393   Вызывает AdaptationSets.Emplace(MakeSharedTS<FDashMPD_AdaptationSetType>(ElementName, ElementData))
1394   Возвращает Builder->PushNewElement(AdaptationSets.Last(), XmlFileLineNumber)
1396 Иначе
1396   Если (StringHelpers::StringEquals(ElementName, ELEMENT(BaseURL)))
1398     Вызывает BaseURLs.Emplace(MakeSharedTS<FDashMPD_BaseURLType>(ElementName, ElementData))
1399     Возвращает Builder->PushNewElement(BaseURLs.Last(), XmlFileLineNumber)
1401   Иначе
1401     Если (StringHelpers::StringEquals(ElementName, ELEMENT(SupplementalProperty)))
1403       Вызывает SupplementalProperties.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
1404       Возвращает Builder->PushNewElement(SupplementalProperties.Last(), XmlFileLineNumber)
1406     Иначе
1406       Если (StringHelpers::StringEquals(ElementName, ELEMENT(SegmentBase)))
1408         Записывает в SegmentBase значение MakeSharedTS<FDashMPD_SegmentBaseType>(ElementName, ElementData)
1409         Возвращает Builder->PushNewElement(SegmentBase, XmlFileLineNumber)
1411       Иначе
1411         Если (StringHelpers::StringEquals(ElementName, ELEMENT(SegmentList)))
1413           Записывает в SegmentList значение MakeSharedTS<FDashMPD_SegmentListType>(ElementName, ElementData)
1414           Возвращает Builder->PushNewElement(SegmentList, XmlFileLineNumber)
1416         Иначе
1416           Если (StringHelpers::StringEquals(ElementName, ELEMENT(SegmentTemplate)))
1418             Записывает в SegmentTemplate значение MakeSharedTS<FDashMPD_SegmentTemplateType>(ElementName, ElementData)
1419             Возвращает Builder->PushNewElement(SegmentTemplate, XmlFileLineNumber)
1421           Иначе
1421             Если (StringHelpers::StringEquals(ElementName, ELEMENT(AssetIdentifier)))
1423               Записывает в AssetIdentifier значение MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData)
1424               Возвращает Builder->PushNewElement(AssetIdentifier, XmlFileLineNumber)
1426             Иначе
1426               Если (StringHelpers::StringEquals(ElementName, ELEMENT(EventStream)))
1428                 Вызывает EventStreams.Emplace(MakeSharedTS<FDashMPD_EventStreamType>(ElementName, ElementData))
1429                 Возвращает Builder->PushNewElement(EventStreams.Last(), XmlFileLineNumber)
1431               Иначе
1431                 Если (StringHelpers::StringEquals(ElementName, ELEMENT(Subset)))
1433                   Вызывает Subsets.Emplace(MakeSharedTS<FDashMPD_SubsetType>(ElementName, ElementData))
1434                   Возвращает Builder->PushNewElement(Subsets.Last(), XmlFileLineNumber)
1436                 Иначе
1436                   Если (StringHelpers::StringEquals(ElementName, ELEMENT(ServiceDescription)))
1438                     Вызывает ServiceDescriptions.Emplace(MakeSharedTS<FDashMPD_ServiceDescriptionType>(ElementName, ElementData))
1439                     Возвращает Builder->PushNewElement(ServiceDescriptions.Last(), XmlFileLineNumber)
1441                   Иначе
1441                     Если (StringHelpers::StringEquals(ElementName, ELEMENT(EmptyAdaptationSet)))
1443                       Вызывает EmptyAdaptationSets.Emplace(MakeSharedTS<FDashMPD_AdaptationSetType>(ElementName, ElementData))
1444                       Возвращает Builder->PushNewElement(EmptyAdaptationSets.Last(), XmlFileLineNumber)
1446                     Иначе
1446                       Если (StringHelpers::StringEquals(ElementName, ELEMENT(Preselection)))
1448                         Вызывает Preselections.Emplace(MakeSharedTS<FDashMPD_PreselectionType>(ElementName, ElementData))
1449                         Возвращает Builder->PushNewElement(Preselections.Last(), XmlFileLineNumber)
1451                       Иначе
1453                         Возвращает Super::ProcessElement(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445447"></a>

## Electra::FDashMPD_PeriodType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1457 · function

```
bool Electra::FDashMPD_PeriodType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 1457–1483

```
1459 Если (AttrEquals(id))
1461   Возвращает ParseStringAttribute(ID, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1463 Иначе
1463   Если (AttrEquals(start))
1465     Возвращает ParseDuration(Start, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1467   Иначе
1467     Если (AttrEquals(duration))
1469       Возвращает ParseDuration(Duration, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1471     Иначе
1471       Если (AttrEquals(bitstreamSwitching))
1473         Возвращает ParseBooleanAttribute(bBitstreamSwitching, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1475       Иначе
1475         Если (HandleXLink(XLink, Builder, AttributeName, AttributeValue))
1477           Возвращает true
1479         Иначе
1481           Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445448"></a>

## Electra::FDashMPD_PeriodType::ReplaceChildElementWithRemoteEntities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1485 · function

```
int32 Electra::FDashMPD_PeriodType::ReplaceChildElementWithRemoteEntities(TSharedPtrTS<IDashMPDElement> Element,const FDashMPD_RootEntities & NewRootEntities,int64 OldResolveID,int64 NewResolveID)
```

AST · строки 1485–1560

```
1487 Если (Element->GetElementType() == IDashMPDElement::EType::AdaptationSet)
1489   Объявляет — bool bReplaced = false;
1490   Цикл — for(int32 i=0; i<AdaptationSets.Num(); ++i)
1492     Если (AdaptationSets[i] == Element)
1494       Вызывает AdaptationSets.RemoveAt(i)
1495       Если (NewRootEntities.AdaptationSets.Num())
1499         Цикл — for(int32 j=0; j<NewRootEntities.AdaptationSets.Num(); ++j)
1501           Вызывает NewRootEntities.AdaptationSets[j]->SetParentElement(AsShared())
1502           Записывает в NewRootEntities.AdaptationSets[j]->GetXLink().LastResolveID значение NewResolveID
1503           Записывает в NewRootEntities.AdaptationSets[j]->GetXLink().bWasRemoteEntity значение true
1505         Вызывает AdaptationSets.Insert(NewRootEntities.AdaptationSets, i)
1507       Записывает в bReplaced значение true
1508       Выходит из ближайшего цикла или switch — break;
1511   Возвращает bReplaced ? 1 : 0
1513 Иначе
1513   Если (Element->GetElementType() == IDashMPDElement::EType::EventStream)
1515     Объявляет — bool bReplaced = false;
1516     Цикл — for(int32 i=0; i<EventStreams.Num(); ++i)
1518       Если (EventStreams[i] == Element)
1520         Вызывает EventStreams.RemoveAt(i)
1521         Если (NewRootEntities.EventStreams.Num())
1525           Цикл — for(int32 j=0; j<NewRootEntities.EventStreams.Num(); ++j)
1527             Записывает в NewRootEntities.EventStreams[j]->GetXLink().LastResolveID значение NewResolveID
1528             Записывает в NewRootEntities.EventStreams[j]->GetXLink().bWasRemoteEntity значение true
1530           Вызывает EventStreams.Insert(NewRootEntities.EventStreams, i)
1532         Записывает в bReplaced значение true
1533         Выходит из ближайшего цикла или switch — break;
1536     Возвращает bReplaced ? 1 : 0
1538   Иначе
1538     Если (Element->GetElementType() == IDashMPDElement::EType::SegmentList)
1540       Объявляет — bool bReplaced = false;
1541       Если (SegmentList == Element)
1543         Вызывает SegmentList.Reset()
1544         Если (NewRootEntities.SegmentLists.Num())
1548           Цикл — for(int32 j=0; j<NewRootEntities.SegmentLists.Num(); ++j)
1550             Записывает в NewRootEntities.SegmentLists[j]->GetXLink().LastResolveID значение NewResolveID
1551             Записывает в NewRootEntities.SegmentLists[j]->GetXLink().bWasRemoteEntity значение true
1553           Записывает в SegmentList значение NewRootEntities.SegmentLists[0]
1555         Записывает в bReplaced значение true
1557       Возвращает bReplaced ? 1 : 0
1559 Возвращает -2
```

<a id="sym-445449"></a>

## Electra::FDashMPD_RepresentationBaseType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1564 · function

```
bool Electra::FDashMPD_RepresentationBaseType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

AST · строки 1564–1636

```
1566 Если (StringHelpers::StringEquals(ElementName, ELEMENT(FramePacking)))
1568   Вызывает FramePackings.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
1569   Возвращает Builder->PushNewElement(FramePackings.Last(), XmlFileLineNumber)
1571 Иначе
1571   Если (StringHelpers::StringEquals(ElementName, ELEMENT(AudioChannelConfiguration)))
1573     Вызывает AudioChannelConfigurations.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
1574     Возвращает Builder->PushNewElement(AudioChannelConfigurations.Last(), XmlFileLineNumber)
1577   Иначе
1577     Если (StringHelpers::StringEquals(ElementName, ELEMENT(ContentProtection)))
1579       Вызывает ContentProtections.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
1580       Возвращает Builder->PushNewElement(ContentProtections.Last(), XmlFileLineNumber)
1582     Иначе
1582       Если (StringHelpers::StringEquals(ElementName, ELEMENT(EssentialProperty)))
1584         Вызывает EssentialProperties.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
1585         Возвращает Builder->PushNewElement(EssentialProperties.Last(), XmlFileLineNumber)
1587       Иначе
1587         Если (StringHelpers::StringEquals(ElementName, ELEMENT(SupplementalProperty)))
1589           Вызывает SupplementalProperties.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
1590           Возвращает Builder->PushNewElement(SupplementalProperties.Last(), XmlFileLineNumber)
1592         Иначе
1592           Если (StringHelpers::StringEquals(ElementName, ELEMENT(InbandEventStream)))
1594             Вызывает InbandEventStreams.Emplace(MakeSharedTS<FDashMPD_EventStreamType>(ElementName, ElementData))
1595             Возвращает Builder->PushNewElement(InbandEventStreams.Last(), XmlFileLineNumber)
1597           Иначе
1597             Если (StringHelpers::StringEquals(ElementName, ELEMENT(Switching)))
1599               Вызывает Switchings.Emplace(MakeSharedTS<FDashMPD_SwitchingType>(ElementName, ElementData))
1600               Возвращает Builder->PushNewElement(Switchings.Last(), XmlFileLineNumber)
1602             Иначе
1602               Если (StringHelpers::StringEquals(ElementName, ELEMENT(RandomAccess)))
1604                 Вызывает RandomAccesses.Emplace(MakeSharedTS<FDashMPD_RandomAccessType>(ElementName, ElementData))
1605                 Возвращает Builder->PushNewElement(RandomAccesses.Last(), XmlFileLineNumber)
1607               Иначе
1607                 Если (StringHelpers::StringEquals(ElementName, ELEMENT(GroupLabel)))
1609                   Вызывает GroupLabels.Emplace(MakeSharedTS<FDashMPD_LabelType>(ElementName, ElementData))
1610                   Возвращает Builder->PushNewElement(GroupLabels.Last(), XmlFileLineNumber)
1612                 Иначе
1612                   Если (StringHelpers::StringEquals(ElementName, ELEMENT(Label)))
1614                     Вызывает Labels.Emplace(MakeSharedTS<FDashMPD_LabelType>(ElementName, ElementData))
1615                     Возвращает Builder->PushNewElement(Labels.Last(), XmlFileLineNumber)
1617                   Иначе
1617                     Если (StringHelpers::StringEquals(ElementName, ELEMENT(ProducerReferenceTime)))
1619                       Вызывает ProducerReferenceTimes.Emplace(MakeSharedTS<FDashMPD_ProducerReferenceTimeType>(ElementName, ElementData))
1620                       Возвращает Builder->PushNewElement(ProducerReferenceTimes.Last(), XmlFileLineNumber)
1622                     Иначе
1622                       Если (StringHelpers::StringEquals(ElementName, ELEMENT(ContentPopularityRate)))
1624                         Вызывает ContentPopularityRates.Emplace(MakeSharedTS<FDashMPD_ContentPopularityRateType>(ElementName, ElementData))
1625                         Возвращает Builder->PushNewElement(ContentPopularityRates.Last(), XmlFileLineNumber)
1627                       Иначе
1627                         Если (StringHelpers::StringEquals(ElementName, ELEMENT(Resync)))
1629                           Вызывает Resyncs.Emplace(MakeSharedTS<FDashMPD_ResyncType>(ElementName, ElementData))
1630                           Возвращает Builder->PushNewElement(Resyncs.Last(), XmlFileLineNumber)
1632                         Иначе
1634                           Возвращает Super::ProcessElement(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445450"></a>

## Electra::FDashMPD_RepresentationBaseType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1638 · function

```
bool Electra::FDashMPD_RepresentationBaseType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 1638–1708

```
1640 Если (AttrEquals(profiles))
1642   Возвращает ParseStringArray(Profiles, TEXT(","), Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1644 Иначе
1644   Если (AttrEquals(segmentProfiles))
1646     Возвращает ParseStringArray(SegmentProfiles, TEXT(","), Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1648   Иначе
1648     Если (AttrEquals(codecs))
1650       Возвращает ParseStringArray(Codecs, TEXT(","), Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1652     Иначе
1652       Если (AttrEquals(width))
1654         Возвращает ParseUIntAttribute(Width, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1656       Иначе
1656         Если (AttrEquals(height))
1658           Возвращает ParseUIntAttribute(Height, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1660         Иначе
1660           Если (AttrEquals(mimeType))
1662             Возвращает ParseStringAttribute(MimeType, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1664           Иначе
1664             Если (AttrEquals(audioSamplingRate))
1666               Возвращает ParseUIntArray(AudioSamplingRate, TEXT(" "), Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1668             Иначе
1668               Если (AttrEquals(frameRate))
1670                 Возвращает ParseFramerateAttribute(FrameRate, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1672               Иначе
1672                 Если (AttrEquals(startWithSAP))
1674                   Возвращает ParseIntAttribute(StartWithSAP, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1676                 Иначе
1676                   Если (AttrEquals(scanType))
1678                     Возвращает ParseStringAttribute(ScanType, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1680                   Иначе
1680                     Если (AttrEquals(sar))
1682                       Возвращает ParseRatioAttribute(SAR, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1684                     Иначе
1684                       Если (AttrEquals(maximumSAPPeriod))
1686                         Возвращает ParseDoubleAttribute(MaximumSAPPeriod, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1688                       Иначе
1688                         Если (AttrEquals(maxPlayoutRate))
1690                           Возвращает ParseDoubleAttribute(MaxPlayoutRate, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1692                         Иначе
1692                           Если (AttrEquals(codingDependency))
1694                             Возвращает ParseBooleanAttribute(bCodingDependency, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1696                           Иначе
1696                             Если (AttrEquals(selectionPriority))
1698                               Возвращает ParseUIntAttribute(SelectionPriority, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1700                             Иначе
1700                               Если (AttrEquals(tag))
1702                                 Возвращает ParseStringAttribute(Tag, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1704                               Иначе
1706                                 Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445451"></a>

## Electra::FDashMPD_RepresentationBaseType::ReplaceChildElementWithRemoteEntities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1710 · function

```
int32 Electra::FDashMPD_RepresentationBaseType::ReplaceChildElementWithRemoteEntities(TSharedPtrTS<IDashMPDElement> Element,const FDashMPD_RootEntities & NewRootEntities,int64 OldResolveID,int64 NewResolveID)
```

AST · строки 1710–1739

```
1712 Если (Element->GetElementType() == IDashMPDElement::EType::EventStream)
1714   Объявляет — bool bReplaced = false;
1715   Цикл — for(int32 i=0; i<InbandEventStreams.Num(); ++i)
1717     Если (InbandEventStreams[i] == Element)
1719       Вызывает InbandEventStreams.RemoveAt(i)
1720       Если (NewRootEntities.EventStreams.Num())
1724         Цикл — for(int32 j=0; j<NewRootEntities.EventStreams.Num(); ++j)
1726           Вызывает NewRootEntities.EventStreams[j]->SetParentElement(AsShared())
1727           Записывает в NewRootEntities.EventStreams[j]->GetXLink().LastResolveID значение NewResolveID
1728           Записывает в NewRootEntities.EventStreams[j]->GetXLink().bWasRemoteEntity значение true
1730         Вызывает InbandEventStreams.Insert(NewRootEntities.EventStreams, i)
1732       Записывает в bReplaced значение true
1733       Выходит из ближайшего цикла или switch — break;
1736   Возвращает bReplaced ? 1 : 0
1738 Возвращает -2
```

<a id="sym-445452"></a>

## Electra::FDashMPD_ContentComponentType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1743 · function

```
bool Electra::FDashMPD_ContentComponentType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

AST · строки 1743–1769

```
1745 Если (StringHelpers::StringEquals(ElementName, ELEMENT(Accessibility)))
1747   Вызывает Accessibilities.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
1748   Возвращает Builder->PushNewElement(Accessibilities.Last(), XmlFileLineNumber)
1750 Иначе
1750   Если (StringHelpers::StringEquals(ElementName, ELEMENT(Role)))
1752     Вызывает Roles.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
1753     Возвращает Builder->PushNewElement(Roles.Last(), XmlFileLineNumber)
1755   Иначе
1755     Если (StringHelpers::StringEquals(ElementName, ELEMENT(Rating)))
1757       Вызывает Ratings.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
1758       Возвращает Builder->PushNewElement(Ratings.Last(), XmlFileLineNumber)
1760     Иначе
1760       Если (StringHelpers::StringEquals(ElementName, ELEMENT(Viewpoint)))
1762         Вызывает Viewpoints.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
1763         Возвращает Builder->PushNewElement(Viewpoints.Last(), XmlFileLineNumber)
1765       Иначе
1767         Возвращает Super::ProcessElement(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445453"></a>

## Electra::FDashMPD_ContentComponentType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1771 · function

```
bool Electra::FDashMPD_ContentComponentType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 1771–1801

```
1773 Если (AttrEquals(id))
1775   Если (ParseStringAttribute(ID_AsStr, Builder, AttributeName, AttributeValue, GetXMLLineNumber()))
1777     Возвращает ParseUIntAttribute(ID, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1779   Возвращает false
1781 Иначе
1781   Если (AttrEquals(lang))
1783     Возвращает ParseStringAttribute(Language, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1785   Иначе
1785     Если (AttrEquals(contentType))
1787       Возвращает ParseStringAttribute(ContentType, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1789     Иначе
1789       Если (AttrEquals(par))
1791         Возвращает ParseRatioAttribute(PAR, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1793       Иначе
1793         Если (AttrEquals(tag))
1795           Возвращает ParseStringAttribute(Tag, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1797         Иначе
1799           Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445454"></a>

## Electra::FDashMPD_AdaptationSetType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1805 · function

```
bool Electra::FDashMPD_AdaptationSetType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

AST · строки 1805–1861

```
1807 Если (StringHelpers::StringEquals(ElementName, ELEMENT(Representation)))
1809   Вызывает Representations.Emplace(MakeSharedTS<FDashMPD_RepresentationType>(ElementName, ElementData))
1810   Возвращает Builder->PushNewElement(Representations.Last(), XmlFileLineNumber)
1812 Иначе
1812   Если (StringHelpers::StringEquals(ElementName, ELEMENT(SegmentBase)))
1814     Записывает в SegmentBase значение MakeSharedTS<FDashMPD_SegmentBaseType>(ElementName, ElementData)
1815     Возвращает Builder->PushNewElement(SegmentBase, XmlFileLineNumber)
1817   Иначе
1817     Если (StringHelpers::StringEquals(ElementName, ELEMENT(SegmentList)))
1819       Записывает в SegmentList значение MakeSharedTS<FDashMPD_SegmentListType>(ElementName, ElementData)
1820       Возвращает Builder->PushNewElement(SegmentList, XmlFileLineNumber)
1822     Иначе
1822       Если (StringHelpers::StringEquals(ElementName, ELEMENT(SegmentTemplate)))
1824         Записывает в SegmentTemplate значение MakeSharedTS<FDashMPD_SegmentTemplateType>(ElementName, ElementData)
1825         Возвращает Builder->PushNewElement(SegmentTemplate, XmlFileLineNumber)
1827       Иначе
1827         Если (StringHelpers::StringEquals(ElementName, ELEMENT(BaseURL)))
1829           Вызывает BaseURLs.Emplace(MakeSharedTS<FDashMPD_BaseURLType>(ElementName, ElementData))
1830           Возвращает Builder->PushNewElement(BaseURLs.Last(), XmlFileLineNumber)
1832         Иначе
1832           Если (StringHelpers::StringEquals(ElementName, ELEMENT(Accessibility)))
1834             Вызывает Accessibilities.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
1835             Возвращает Builder->PushNewElement(Accessibilities.Last(), XmlFileLineNumber)
1837           Иначе
1837             Если (StringHelpers::StringEquals(ElementName, ELEMENT(Role)))
1839               Вызывает Roles.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
1840               Возвращает Builder->PushNewElement(Roles.Last(), XmlFileLineNumber)
1842             Иначе
1842               Если (StringHelpers::StringEquals(ElementName, ELEMENT(Rating)))
1844                 Вызывает Ratings.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
1845                 Возвращает Builder->PushNewElement(Ratings.Last(), XmlFileLineNumber)
1847               Иначе
1847                 Если (StringHelpers::StringEquals(ElementName, ELEMENT(Viewpoint)))
1849                   Вызывает Viewpoints.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
1850                   Возвращает Builder->PushNewElement(Viewpoints.Last(), XmlFileLineNumber)
1852                 Иначе
1852                   Если (StringHelpers::StringEquals(ElementName, ELEMENT(ContentComponent)))
1854                     Вызывает ContentComponents.Emplace(MakeSharedTS<FDashMPD_ContentComponentType>(ElementName, ElementData))
1855                     Возвращает Builder->PushNewElement(ContentComponents.Last(), XmlFileLineNumber)
1857                   Иначе
1859                     Возвращает Super::ProcessElement(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445455"></a>

## Electra::FDashMPD_AdaptationSetType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1863 · function

```
bool Electra::FDashMPD_AdaptationSetType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 1863–1949

```
1865 Если (AttrEquals(id))
1867   Если (ParseStringAttribute(ID_AsStr, Builder, AttributeName, AttributeValue, GetXMLLineNumber()))
1869     Возвращает ParseUIntAttribute(ID, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1871   Возвращает false
1873 Иначе
1873   Если (AttrEquals(group))
1875     Возвращает ParseUIntAttribute(Group, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1877   Иначе
1877     Если (AttrEquals(lang))
1879       Возвращает ParseStringAttribute(Language, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1881     Иначе
1881       Если (AttrEquals(contentType))
1883         Возвращает ParseStringAttribute(ContentType, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1885       Иначе
1885         Если (AttrEquals(minBandwidth))
1887           Возвращает ParseUIntAttribute(MinBandwidth, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1889         Иначе
1889           Если (AttrEquals(maxBandwidth))
1891             Возвращает ParseUIntAttribute(MaxBandwidth, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1893           Иначе
1893             Если (AttrEquals(minWidth))
1895               Возвращает ParseUIntAttribute(MinWidth, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1897             Иначе
1897               Если (AttrEquals(maxWidth))
1899                 Возвращает ParseUIntAttribute(MaxWidth, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1901               Иначе
1901                 Если (AttrEquals(minHeight))
1903                   Возвращает ParseUIntAttribute(MinHeight, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1905                 Иначе
1905                   Если (AttrEquals(maxHeight))
1907                     Возвращает ParseUIntAttribute(MaxHeight, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1909                   Иначе
1909                     Если (AttrEquals(minFrameRate))
1911                       Возвращает ParseFramerateAttribute(MinFrameRate, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1913                     Иначе
1913                       Если (AttrEquals(maxFrameRate))
1915                         Возвращает ParseFramerateAttribute(MaxFrameRate, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1917                       Иначе
1917                         Если (AttrEquals(par))
1919                           Возвращает ParseRatioAttribute(PAR, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1921                         Иначе
1921                           Если (AttrEquals(segmentAlignment))
1923                             Возвращает ParseConditionalUIntAttribute(bSegmentAlignment, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1925                           Иначе
1925                             Если (AttrEquals(subsegmentAlignment))
1927                               Возвращает ParseConditionalUIntAttribute(bSubsegmentAlignment, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1929                             Иначе
1929                               Если (AttrEquals(subsegmentStartsWithSAP))
1931                                 Возвращает ParseIntAttribute(SubsegmentStartsWithSAP, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1933                               Иначе
1933                                 Если (AttrEquals(bitstreamSwitching))
1935                                   Возвращает ParseBooleanAttribute(bBitstreamSwitching, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1937                                 Иначе
1937                                   Если (AttrEquals(initializationSetRef))
1939                                     Возвращает ParseUIntArray(InitializationSetRefs, TEXT(" "), Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1941                                   Иначе
1941                                     Если (HandleXLink(XLink, Builder, AttributeName, AttributeValue))
1943                                       Возвращает true
1945                                     Иначе
1947                                       Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445456"></a>

## Electra::FDashMPD_AdaptationSetType::ReplaceChildElementWithRemoteEntities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1951 · function

```
int32 Electra::FDashMPD_AdaptationSetType::ReplaceChildElementWithRemoteEntities(TSharedPtrTS<IDashMPDElement> Element,const FDashMPD_RootEntities & NewRootEntities,int64 OldResolveID,int64 NewResolveID)
```

AST · строки 1951–1976

```
1953 Если (Element->GetElementType() == IDashMPDElement::EType::SegmentList)
1955   Объявляет — bool bReplaced = false;
1956   Если (SegmentList == Element)
1958     Вызывает SegmentList.Reset()
1959     Если (NewRootEntities.SegmentLists.Num())
1963       Цикл — for(int32 j=0; j<NewRootEntities.SegmentLists.Num(); ++j)
1965         Вызывает NewRootEntities.SegmentLists[j]->SetParentElement(AsShared())
1966         Записывает в NewRootEntities.SegmentLists[j]->GetXLink().LastResolveID значение NewResolveID
1967         Записывает в NewRootEntities.SegmentLists[j]->GetXLink().bWasRemoteEntity значение true
1969       Записывает в SegmentList значение NewRootEntities.SegmentLists[0]
1971     Записывает в bReplaced значение true
1973   Возвращает bReplaced ? 1 : 0
1975 Возвращает -2
```

<a id="sym-445457"></a>

## Electra::FDashMPD_SubRepresentationType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 1981 · function

```
bool Electra::FDashMPD_SubRepresentationType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 1981–2003

```
1983 Если (AttrEquals(level))
1985   Возвращает ParseUIntAttribute(Level, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1987 Иначе
1987   Если (AttrEquals(bandwidth))
1989     Возвращает ParseUIntAttribute(Bandwidth, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1991   Иначе
1991     Если (AttrEquals(dependencyLevel))
1993       Возвращает ParseUIntArray(DependencyLevels, TEXT(" "), Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1995     Иначе
1995       Если (AttrEquals(contentComponent))
1997         Возвращает ParseStringArray(ContentComponents, TEXT(" "), Builder, AttributeName, AttributeValue, GetXMLLineNumber())
1999       Иначе
2001         Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445458"></a>

## Electra::FDashMPD_SubsetType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2007 · function

```
bool Electra::FDashMPD_SubsetType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

Возвращает результат NoChildElementAllowed с аргументами Builder, ElementName, ElementData, XmlFileLineNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2007–2010

```
2009 Возвращает NoChildElementAllowed(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445459"></a>

## Electra::FDashMPD_SubsetType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2012 · function

```
bool Electra::FDashMPD_SubsetType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2012–2026

```
2014 Если (AttrEquals(contains))
2016   Возвращает ParseUIntArray(Contains, TEXT(" "), Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2018 Иначе
2018   Если (AttrEquals(id))
2020     Возвращает ParseStringAttribute(ID, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2022   Иначе
2024     Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445460"></a>

## Electra::FDashMPD_SwitchingType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2030 · function

```
bool Electra::FDashMPD_SwitchingType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

Возвращает результат NoChildElementAllowed с аргументами Builder, ElementName, ElementData, XmlFileLineNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2030–2033

```
2032 Возвращает NoChildElementAllowed(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445461"></a>

## Electra::FDashMPD_SwitchingType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2035 · function

```
bool Electra::FDashMPD_SwitchingType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2035–2049

```
2037 Если (AttrEquals(interval))
2039   Возвращает ParseUIntAttribute(Interval, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2041 Иначе
2041   Если (AttrEquals(type))
2043     Возвращает ParseStringAttribute(Type, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2045   Иначе
2047     Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445462"></a>

## Electra::FDashMPD_RandomAccessType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2053 · function

```
bool Electra::FDashMPD_RandomAccessType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

Возвращает результат NoChildElementAllowed с аргументами Builder, ElementName, ElementData, XmlFileLineNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2053–2056

```
2055 Возвращает NoChildElementAllowed(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445463"></a>

## Electra::FDashMPD_RandomAccessType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2058 · function

```
bool Electra::FDashMPD_RandomAccessType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2058–2080

```
2060 Если (AttrEquals(interval))
2062   Возвращает ParseUIntAttribute(Interval, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2064 Иначе
2064   Если (AttrEquals(type))
2066     Возвращает ParseStringAttribute(Type, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2068   Иначе
2068     Если (AttrEquals(minBufferTime))
2070       Возвращает ParseDuration(MinBufferTime, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2072     Иначе
2072       Если (AttrEquals(bandwidth))
2074         Возвращает ParseUIntAttribute(Bandwidth, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2076       Иначе
2078         Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445464"></a>

## Electra::FDashMPD_LabelType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2084 · function

```
bool Electra::FDashMPD_LabelType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

Возвращает результат NoChildElementAllowed с аргументами Builder, ElementName, ElementData, XmlFileLineNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2084–2087

```
2086 Возвращает NoChildElementAllowed(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445465"></a>

## Electra::FDashMPD_LabelType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2089 · function

```
bool Electra::FDashMPD_LabelType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2089–2103

```
2091 Если (AttrEquals(id))
2093   Возвращает ParseUIntAttribute(ID, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2095 Иначе
2095   Если (AttrEquals(lang))
2097     Возвращает ParseStringAttribute(Language, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2099   Иначе
2101     Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445466"></a>

## Electra::FDashMPD_ProducerReferenceTimeType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2108 · function

```
bool Electra::FDashMPD_ProducerReferenceTimeType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

AST · строки 2108–2123

```
2110 Если (StringHelpers::StringEquals(ElementName, ELEMENT(UTCTiming)))
2112   Если (UTCTiming.IsValid())
2114     Возвращает Builder->SetLastError(FString::Printf(TEXT("<%s> element cannot have more than one <%s> children in line %d"), *GetName(), ElementName, GetXMLLineNumber()), ERRCODE_DASH_MPD_PARSER_ELEMENT_CANNOT_HAVE_CHILDREN)
2116   Записывает в UTCTiming значение MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData)
2117   Возвращает Builder->PushNewElement(UTCTiming, XmlFileLineNumber)
2119 Иначе
2121   Возвращает Super::ProcessElement(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445467"></a>

## Electra::FDashMPD_ProducerReferenceTimeType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2125 · function

```
bool Electra::FDashMPD_ProducerReferenceTimeType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2125–2155

```
2127 Если (AttrEquals(id))
2129   Возвращает ParseUIntAttribute(ID, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2131 Иначе
2131   Если (AttrEquals(inband))
2133     Возвращает ParseBooleanAttribute(bInband, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2135   Иначе
2135     Если (AttrEquals(type))
2137       Возвращает ParseStringAttribute(Type, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2139     Иначе
2139       Если (AttrEquals(applicationScheme))
2141         Возвращает ParseStringAttribute(ApplicationScheme, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2143       Иначе
2143         Если (AttrEquals(wallClockTime))
2145           Возвращает ParseStringAttribute(WallclockTime, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2147         Иначе
2147           Если (AttrEquals(presentationTime))
2149             Возвращает ParseUIntAttribute(PresentationTime, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2151           Иначе
2153             Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445468"></a>

## Electra::FDashMPD_LeapSecondInformationType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2159 · function

```
bool Electra::FDashMPD_LeapSecondInformationType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2159–2177

```
2161 Если (AttrEquals(availabilityStartLeapOffset))
2163   Возвращает ParseIntAttribute(AvailabilityStartLeapOffset, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2165 Иначе
2165   Если (AttrEquals(nextAvailabilityStartLeapOffset))
2167     Возвращает ParseIntAttribute(NextAvailabilityStartLeapOffset, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2169   Иначе
2169     Если (AttrEquals(nextLeapChangeTime))
2171       Возвращает ParseDateTime(NextLeapChangeTime, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2173     Иначе
2175       Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445469"></a>

## Electra::FDashMPD_ContentSteeringType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2181 · function

```
bool Electra::FDashMPD_ContentSteeringType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2181–2203

```
2183 Если (AttrEquals(defaultServiceLocation))
2185   Возвращает ParseStringAttribute(DefaultServiceLocation, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2187 Иначе
2187   Если (AttrEquals(proxyServerURL))
2189     Возвращает ParseStringAttribute(ProxyServerURL, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2191   Иначе
2191     Если (AttrEquals(queryBeforeStart))
2193       Возвращает ParseBooleanAttribute(bQueryBeforeStart, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2195     Иначе
2195       Если (AttrEquals(clientRequirement))
2197         Возвращает ParseBooleanAttribute(bClientRequirement, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2199       Иначе
2201         Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445470"></a>

## Electra::FDashMPD_ClientDataReportingType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2207 · function

```
bool Electra::FDashMPD_ClientDataReportingType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

AST · строки 2207–2218

```
2209 Если (StringHelpers::StringEquals(ElementName, ELEMENT(CMCDParameters)))
2211   Вызывает CMCDParameters_Elements.Emplace(MakeSharedTS<FDashMPD_CMCDParametersType>(ElementName, ElementData))
2212   Возвращает Builder->PushNewElement(CMCDParameters_Elements.Last(), XmlFileLineNumber)
2214 Иначе
2216   Возвращает Super::ProcessElement(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445471"></a>

## Electra::FDashMPD_ClientDataReportingType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2219 · function

```
bool Electra::FDashMPD_ClientDataReportingType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2219–2233

```
2221 Если (AttrEquals(serviceLocations))
2223   Возвращает ParseStringArray(ServiceLocations, TEXT(" "), Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2225 Иначе
2225   Если (AttrEquals(adaptationSets))
2227     Возвращает ParseStringArray(AdaptationSets, TEXT(" "), Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2229   Иначе
2231     Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445472"></a>

## Electra::FDashMPD_CMCDParametersType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2235 · function

```
bool Electra::FDashMPD_CMCDParametersType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2235–2269

```
2237 Если (AttrEquals(version))
2239   Возвращает ParseIntAttribute(Version, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2241 Иначе
2241   Если (AttrEquals(includeInRequests))
2243     Возвращает ParseStringArray(IncludeInRequests, TEXT(" "), Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2245   Иначе
2245     Если (AttrEquals(keys))
2247       Возвращает ParseStringArray(Keys, TEXT(" "), Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2249     Иначе
2249       Если (AttrEquals(mode))
2251         Возвращает ParseStringAttribute(Mode, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2253       Иначе
2253         Если (AttrEquals(contentID))
2255           Возвращает ParseStringAttribute(ContentID, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2257         Иначе
2257           Если (AttrEquals(sessionID))
2259             Возвращает ParseStringAttribute(SessionID, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2261           Иначе
2261             Если (AttrEquals(schemeIdUri))
2263               Возвращает ParseStringAttribute(SchemeIdUri, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2265             Иначе
2267               Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445473"></a>

## Electra::FDashMPD_ContentPopularityRateType::FPRElement::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2273 · function

```
bool Electra::FDashMPD_ContentPopularityRateType::FPRElement::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

Границы Ctags · строки 2273–2291

```
2275 Если (AttrEquals(popularityRate))
2277   Возвращает ParseUIntAttribute(PopularityRate, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2279 Иначе
2279   Если (AttrEquals(start))
2281     Возвращает ParseUIntAttribute(Start, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2283   Иначе
2283     Если (AttrEquals(r))
2285       Возвращает ParseIntAttribute(R, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2287     Иначе
2289       Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445474"></a>

## Electra::FDashMPD_ContentPopularityRateType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2293 · function

```
bool Electra::FDashMPD_ContentPopularityRateType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

AST · строки 2293–2304

```
2295 Если (StringHelpers::StringEquals(ElementName, ELEMENT(PR)))
2297   Вызывает PR_Elements.Emplace(MakeSharedTS<FPRElement>(ElementName, ElementData))
2298   Возвращает Builder->PushNewElement(PR_Elements.Last(), XmlFileLineNumber)
2300 Иначе
2302   Возвращает Super::ProcessElement(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445475"></a>

## Electra::FDashMPD_ContentPopularityRateType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2306 · function

```
bool Electra::FDashMPD_ContentPopularityRateType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2306–2320

```
2308 Если (AttrEquals(source))
2310   Возвращает ParseStringAttribute(Source, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2312 Иначе
2312   Если (AttrEquals(source_description))
2314     Возвращает ParseStringAttribute(Source_Description, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2316   Иначе
2318     Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445476"></a>

## Electra::FDashMPD_InitializationSetType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2324 · function

```
bool Electra::FDashMPD_InitializationSetType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

AST · строки 2324–2350

```
2326 Если (StringHelpers::StringEquals(ElementName, ELEMENT(Accessibility)))
2328   Вызывает Accessibilities.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
2329   Возвращает Builder->PushNewElement(Accessibilities.Last(), XmlFileLineNumber)
2331 Иначе
2331   Если (StringHelpers::StringEquals(ElementName, ELEMENT(Role)))
2333     Вызывает Roles.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
2334     Возвращает Builder->PushNewElement(Roles.Last(), XmlFileLineNumber)
2336   Иначе
2336     Если (StringHelpers::StringEquals(ElementName, ELEMENT(Rating)))
2338       Вызывает Ratings.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
2339       Возвращает Builder->PushNewElement(Ratings.Last(), XmlFileLineNumber)
2341     Иначе
2341       Если (StringHelpers::StringEquals(ElementName, ELEMENT(Viewpoint)))
2343         Вызывает Viewpoints.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
2344         Возвращает Builder->PushNewElement(Viewpoints.Last(), XmlFileLineNumber)
2346       Иначе
2348         Возвращает Super::ProcessElement(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445477"></a>

## Electra::FDashMPD_InitializationSetType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2352 · function

```
bool Electra::FDashMPD_InitializationSetType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2352–2394

```
2354 Если (AttrEquals(id))
2356   Возвращает ParseUIntAttribute(ID, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2358 Иначе
2358   Если (AttrEquals(inAllPeriods))
2360     Возвращает ParseBooleanAttribute(bInAllPeriods, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2362   Иначе
2362     Если (AttrEquals(contentType))
2364       Возвращает ParseStringAttribute(ContentType, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2366     Иначе
2366       Если (AttrEquals(par))
2368         Возвращает ParseRatioAttribute(PAR, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2370       Иначе
2370         Если (AttrEquals(maxWidth))
2372           Возвращает ParseUIntAttribute(MaxWidth, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2374         Иначе
2374           Если (AttrEquals(maxHeight))
2376             Возвращает ParseUIntAttribute(MaxHeight, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2378           Иначе
2378             Если (AttrEquals(maxFrameRate))
2380               Возвращает ParseFramerateAttribute(MaxFrameRate, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2382             Иначе
2382               Если (AttrEquals(initialization))
2384                 Возвращает ParseStringAttribute(Initialization, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2386               Иначе
2386                 Если (HandleXLink(XLink, Builder, AttributeName, AttributeValue))
2388                   Возвращает true
2390                 Иначе
2392                   Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445478"></a>

## Electra::FDashMPD_PreselectionType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2398 · function

```
bool Electra::FDashMPD_PreselectionType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

AST · строки 2398–2424

```
2400 Если (StringHelpers::StringEquals(ElementName, ELEMENT(Accessibility)))
2402   Вызывает Accessibilities.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
2403   Возвращает Builder->PushNewElement(Accessibilities.Last(), XmlFileLineNumber)
2405 Иначе
2405   Если (StringHelpers::StringEquals(ElementName, ELEMENT(Role)))
2407     Вызывает Roles.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
2408     Возвращает Builder->PushNewElement(Roles.Last(), XmlFileLineNumber)
2410   Иначе
2410     Если (StringHelpers::StringEquals(ElementName, ELEMENT(Rating)))
2412       Вызывает Ratings.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
2413       Возвращает Builder->PushNewElement(Ratings.Last(), XmlFileLineNumber)
2415     Иначе
2415       Если (StringHelpers::StringEquals(ElementName, ELEMENT(Viewpoint)))
2417         Вызывает Viewpoints.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
2418         Возвращает Builder->PushNewElement(Viewpoints.Last(), XmlFileLineNumber)
2420       Иначе
2422         Возвращает Super::ProcessElement(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445479"></a>

## Electra::FDashMPD_PreselectionType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2426 · function

```
bool Electra::FDashMPD_PreselectionType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2426–2448

```
2428 Если (AttrEquals(id))
2430   Возвращает ParseStringAttribute(ID, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2432 Иначе
2432   Если (AttrEquals(preselectionComponents))
2434     Возвращает ParseStringArray(PreselectionComponents, TEXT(" "), Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2436   Иначе
2436     Если (AttrEquals(lang))
2438       Возвращает ParseStringAttribute(Language, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2440     Иначе
2440       Если (AttrEquals(order))
2442         Возвращает ParseStringAttribute(Language, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2444       Иначе
2446         Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445480"></a>

## Electra::FDashMPD_UIntVWithIDType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2452 · function

```
bool Electra::FDashMPD_UIntVWithIDType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

Возвращает результат NoChildElementAllowed с аргументами Builder, ElementName, ElementData, XmlFileLineNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2452–2455

```
2454 Возвращает NoChildElementAllowed(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445481"></a>

## Electra::FDashMPD_UIntVWithIDType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2457 · function

```
bool Electra::FDashMPD_UIntVWithIDType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2457–2475

```
2459 Если (AttrEquals(id))
2461   Возвращает ParseUIntAttribute(ID, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2463 Иначе
2463   Если (AttrEquals(profiles))
2465     Возвращает ParseStringArray(Profiles, TEXT(","), Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2467   Иначе
2467     Если (AttrEquals(contentType))
2469       Возвращает ParseStringAttribute(ContentType, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2471     Иначе
2473       Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445482"></a>

## Electra::FDashMPD_UIntVWithIDType::ProcessClose

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2477 · function

```
bool Electra::FDashMPD_UIntVWithIDType::ProcessClose(FManifestParserDASH * Builder,const TCHAR * ElementName)
```

AST · строки 2477–2480

```
2479 Возвращает ParseUIntArray(Elements, TEXT(" "), Builder, ElementName, *Data, GetXMLLineNumber())
```

<a id="sym-445483"></a>

## Electra::FDashMPD_UIntPairsWithIDType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2484 · function

```
bool Electra::FDashMPD_UIntPairsWithIDType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

Возвращает результат NoChildElementAllowed с аргументами Builder, ElementName, ElementData, XmlFileLineNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2484–2487

```
2486 Возвращает NoChildElementAllowed(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445484"></a>

## Electra::FDashMPD_UIntPairsWithIDType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2489 · function

```
bool Electra::FDashMPD_UIntPairsWithIDType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2489–2499

```
2491 Если (AttrEquals(type))
2493   Возвращает ParseStringAttribute(Type, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2495 Иначе
2497   Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445485"></a>

## Electra::FDashMPD_UIntPairsWithIDType::ProcessClose

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2501 · function

```
bool Electra::FDashMPD_UIntPairsWithIDType::ProcessClose(FManifestParserDASH * Builder,const TCHAR * ElementName)
```

AST · строки 2501–2504

```
2503 Возвращает ParseUIntArray(Elements, TEXT(" "), Builder, ElementName, *Data, GetXMLLineNumber())
```

<a id="sym-445486"></a>

## Electra::FDashMPD_OperatingBandwidthType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2508 · function

```
bool Electra::FDashMPD_OperatingBandwidthType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

Возвращает результат NoChildElementAllowed с аргументами Builder, ElementName, ElementData, XmlFileLineNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2508–2511

```
2510 Возвращает NoChildElementAllowed(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445487"></a>

## Electra::FDashMPD_OperatingBandwidthType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2513 · function

```
bool Electra::FDashMPD_OperatingBandwidthType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2513–2535

```
2515 Если (AttrEquals(mediaType))
2517   Возвращает ParseStringAttribute(MediaType, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2519 Иначе
2519   Если (AttrEquals(min))
2521     Возвращает ParseUIntAttribute(Min, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2523   Иначе
2523     Если (AttrEquals(max))
2525       Возвращает ParseUIntAttribute(Max, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2527     Иначе
2527       Если (AttrEquals(target))
2529         Возвращает ParseUIntAttribute(Target, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2531       Иначе
2533         Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445488"></a>

## Electra::FDashMPD_OperatingQualityType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2539 · function

```
bool Electra::FDashMPD_OperatingQualityType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

Возвращает результат NoChildElementAllowed с аргументами Builder, ElementName, ElementData, XmlFileLineNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2539–2542

```
2541 Возвращает NoChildElementAllowed(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445489"></a>

## Electra::FDashMPD_OperatingQualityType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2544 · function

```
bool Electra::FDashMPD_OperatingQualityType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2544–2574

```
2546 Если (AttrEquals(mediaType))
2548   Возвращает ParseStringAttribute(MediaType, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2550 Иначе
2550   Если (AttrEquals(min))
2552     Возвращает ParseUIntAttribute(Min, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2554   Иначе
2554     Если (AttrEquals(max))
2556       Возвращает ParseUIntAttribute(Max, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2558     Иначе
2558       Если (AttrEquals(target))
2560         Возвращает ParseUIntAttribute(Target, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2562       Иначе
2562         Если (AttrEquals(type))
2564           Возвращает ParseStringAttribute(Type, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2566         Иначе
2566           Если (AttrEquals(maxDifference))
2568             Возвращает ParseUIntAttribute(MaxDifference, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2570           Иначе
2572             Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445490"></a>

## Electra::FDashMPD_PlaybackRateType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2578 · function

```
bool Electra::FDashMPD_PlaybackRateType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

Возвращает результат NoChildElementAllowed с аргументами Builder, ElementName, ElementData, XmlFileLineNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2578–2581

```
2580 Возвращает NoChildElementAllowed(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445491"></a>

## Electra::FDashMPD_PlaybackRateType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2583 · function

```
bool Electra::FDashMPD_PlaybackRateType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2583–2597

```
2585 Если (AttrEquals(min))
2587   Возвращает ParseDoubleAttribute(Min, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2589 Иначе
2589   Если (AttrEquals(max))
2591     Возвращает ParseDoubleAttribute(Max, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2593   Иначе
2595     Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445492"></a>

## Electra::FDashMPD_LatencyType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2601 · function

```
bool Electra::FDashMPD_LatencyType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

AST · строки 2601–2612

```
2603 Если (StringHelpers::StringEquals(ElementName, ELEMENT(QualityLatency)))
2605   Вызывает QualityLatencies.Emplace(MakeSharedTS<FDashMPD_UIntPairsWithIDType>(ElementName, ElementData))
2606   Возвращает Builder->PushNewElement(QualityLatencies.Last(), XmlFileLineNumber)
2608 Иначе
2610   Возвращает Super::ProcessElement(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445493"></a>

## Electra::FDashMPD_LatencyType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2614 · function

```
bool Electra::FDashMPD_LatencyType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2614–2636

```
2616 Если (AttrEquals(referenceId))
2618   Возвращает ParseUIntAttribute(ReferenceID, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2620 Иначе
2620   Если (AttrEquals(target))
2622     Возвращает ParseUIntAttribute(Target, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2624   Иначе
2624     Если (AttrEquals(max))
2626       Возвращает ParseUIntAttribute(Max, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2628     Иначе
2628       Если (AttrEquals(min))
2630         Возвращает ParseUIntAttribute(Min, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2632       Иначе
2634         Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445494"></a>

## Electra::FDashMPD_ServiceDescriptionType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2640 · function

```
bool Electra::FDashMPD_ServiceDescriptionType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

AST · строки 2640–2682

```
2642 Если (StringHelpers::StringEquals(ElementName, ELEMENT(Scope)))
2644   Вызывает Scopes.Emplace(MakeSharedTS<FDashMPD_DescriptorType>(ElementName, ElementData))
2645   Возвращает Builder->PushNewElement(Scopes.Last(), XmlFileLineNumber)
2647 Иначе
2647   Если (StringHelpers::StringEquals(ElementName, ELEMENT(Latency)))
2649     Вызывает Latencies.Emplace(MakeSharedTS<FDashMPD_LatencyType>(ElementName, ElementData))
2650     Возвращает Builder->PushNewElement(Latencies.Last(), XmlFileLineNumber)
2652   Иначе
2652     Если (StringHelpers::StringEquals(ElementName, ELEMENT(PlaybackRate)))
2654       Вызывает PlaybackRates.Emplace(MakeSharedTS<FDashMPD_PlaybackRateType>(ElementName, ElementData))
2655       Возвращает Builder->PushNewElement(PlaybackRates.Last(), XmlFileLineNumber)
2657     Иначе
2657       Если (StringHelpers::StringEquals(ElementName, ELEMENT(OperatingQuality)))
2659         Вызывает OperatingQualities.Emplace(MakeSharedTS<FDashMPD_OperatingQualityType>(ElementName, ElementData))
2660         Возвращает Builder->PushNewElement(OperatingQualities.Last(), XmlFileLineNumber)
2662       Иначе
2662         Если (StringHelpers::StringEquals(ElementName, ELEMENT(OperatingBandwidth)))
2664           Вызывает OperatingBandwidths.Emplace(MakeSharedTS<FDashMPD_OperatingBandwidthType>(ElementName, ElementData))
2665           Возвращает Builder->PushNewElement(OperatingBandwidths.Last(), XmlFileLineNumber)
2668         Иначе
2668           Если (StringHelpers::StringEquals(ElementName, ELEMENT(ContentSteering)))
2670             Вызывает ContentSteerings.Emplace(MakeSharedTS<FDashMPD_ContentSteeringType>(ElementName, ElementData))
2671             Возвращает Builder->PushNewElement(ContentSteerings.Last(), XmlFileLineNumber)
2673           Иначе
2673             Если (StringHelpers::StringEquals(ElementName, ELEMENT(ClientDataReporting)))
2675               Вызывает ClientDataReportings.Emplace(MakeSharedTS<FDashMPD_ClientDataReportingType>(ElementName, ElementData))
2676               Возвращает Builder->PushNewElement(ClientDataReportings.Last(), XmlFileLineNumber)
2678             Иначе
2680               Возвращает Super::ProcessElement(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445495"></a>

## Electra::FDashMPD_ServiceDescriptionType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2684 · function

```
bool Electra::FDashMPD_ServiceDescriptionType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2684–2694

```
2686 Если (AttrEquals(id))
2688   Возвращает ParseUIntAttribute(ID, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2690 Иначе
2692   Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445496"></a>

## Electra::FDashMPD_ResyncType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2698 · function

```
bool Electra::FDashMPD_ResyncType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

Возвращает результат NoChildElementAllowed с аргументами Builder, ElementName, ElementData, XmlFileLineNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2698–2701

```
2700 Возвращает NoChildElementAllowed(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445497"></a>

## Electra::FDashMPD_ResyncType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2703 · function

```
bool Electra::FDashMPD_ResyncType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2703–2737

```
2705 Если (AttrEquals(type))
2707   Возвращает ParseIntAttribute(Type, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2709 Иначе
2709   Если (AttrEquals(dT))
2711     Возвращает ParseUIntAttribute(dT, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2713   Иначе
2713     Если (AttrEquals(dImax))
2715       Возвращает ParseDoubleAttribute(dIMax, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2717     Иначе
2717       Если (AttrEquals(dImin))
2719         Возвращает ParseDoubleAttribute(dIMin, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2721       Иначе
2721         Если (AttrEquals(marker))
2723           Возвращает ParseBooleanAttribute(bMarker, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2725         Иначе
2725           Если (AttrEquals(rangeAccess))
2727             Возвращает ParseBooleanAttribute(bRangeAccess, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2729           Иначе
2729             Если (AttrEquals(index))
2731               Возвращает ParseStringAttribute(Index, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2733             Иначе
2735               Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445498"></a>

## Electra::FDashMPD_RepresentationType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2741 · function

```
bool Electra::FDashMPD_RepresentationType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

AST · строки 2741–2772

```
2743 Если (StringHelpers::StringEquals(ElementName, ELEMENT(SegmentBase)))
2745   Записывает в SegmentBase значение MakeSharedTS<FDashMPD_SegmentBaseType>(ElementName, ElementData)
2746   Возвращает Builder->PushNewElement(SegmentBase, XmlFileLineNumber)
2748 Иначе
2748   Если (StringHelpers::StringEquals(ElementName, ELEMENT(SegmentList)))
2750     Записывает в SegmentList значение MakeSharedTS<FDashMPD_SegmentListType>(ElementName, ElementData)
2751     Возвращает Builder->PushNewElement(SegmentList, XmlFileLineNumber)
2753   Иначе
2753     Если (StringHelpers::StringEquals(ElementName, ELEMENT(SegmentTemplate)))
2755       Записывает в SegmentTemplate значение MakeSharedTS<FDashMPD_SegmentTemplateType>(ElementName, ElementData)
2756       Возвращает Builder->PushNewElement(SegmentTemplate, XmlFileLineNumber)
2758     Иначе
2758       Если (StringHelpers::StringEquals(ElementName, ELEMENT(BaseURL)))
2760         Вызывает BaseURLs.Emplace(MakeSharedTS<FDashMPD_BaseURLType>(ElementName, ElementData))
2761         Возвращает Builder->PushNewElement(BaseURLs.Last(), XmlFileLineNumber)
2763       Иначе
2763         Если (StringHelpers::StringEquals(ElementName, ELEMENT(SubRepresentation)))
2765           Вызывает SubRepresentations.Emplace(MakeSharedTS<FDashMPD_SubRepresentationType>(ElementName, ElementData))
2766           Возвращает Builder->PushNewElement(SubRepresentations.Last(), XmlFileLineNumber)
2768         Иначе
2770           Возвращает Super::ProcessElement(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445499"></a>

## Electra::FDashMPD_RepresentationType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2774 · function

```
bool Electra::FDashMPD_RepresentationType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2774–2808

```
2776 Если (AttrEquals(id))
2778   Возвращает ParseStringAttribute(ID, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2780 Иначе
2780   Если (AttrEquals(bandwidth))
2782     Возвращает ParseUIntAttribute(Bandwidth, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2784   Иначе
2784     Если (AttrEquals(qualityRanking))
2786       Возвращает ParseUIntAttribute(QualityRanking, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2788     Иначе
2788       Если (AttrEquals(dependencyId))
2790         Возвращает ParseStringArray(DependencyIDs, TEXT(" "), Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2792       Иначе
2792         Если (AttrEquals(mediaStreamStructureId))
2794           Возвращает ParseStringArray(MediaStreamStructureIDs, TEXT(" "), Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2796         Иначе
2796           Если (AttrEquals(associationId))
2798             Возвращает ParseStringArray(AssociationIDs, TEXT(" "), Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2800           Иначе
2800             Если (AttrEquals(associationType))
2802               Возвращает ParseStringArray(AssociationTypes, TEXT(" "), Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2804             Иначе
2806               Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445500"></a>

## Electra::FDashMPD_RepresentationType::ReplaceChildElementWithRemoteEntities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2810 · function

```
int32 Electra::FDashMPD_RepresentationType::ReplaceChildElementWithRemoteEntities(TSharedPtrTS<IDashMPDElement> Element,const FDashMPD_RootEntities & NewRootEntities,int64 OldResolveID,int64 NewResolveID)
```

AST · строки 2810–2835

```
2812 Если (Element->GetElementType() == IDashMPDElement::EType::SegmentList)
2814   Объявляет — bool bReplaced = false;
2815   Если (SegmentList == Element)
2817     Вызывает SegmentList.Reset()
2818     Если (NewRootEntities.SegmentLists.Num())
2822       Цикл — for(int32 j=0; j<NewRootEntities.SegmentLists.Num(); ++j)
2824         Вызывает NewRootEntities.SegmentLists[j]->SetParentElement(AsShared())
2825         Записывает в NewRootEntities.SegmentLists[j]->GetXLink().LastResolveID значение NewResolveID
2826         Записывает в NewRootEntities.SegmentLists[j]->GetXLink().bWasRemoteEntity значение true
2828       Записывает в SegmentList значение NewRootEntities.SegmentLists[0]
2830     Записывает в bReplaced значение true
2832   Возвращает bReplaced ? 1 : 0
2834 Возвращает -2
```

<a id="sym-445501"></a>

## Electra::FDashMPD_SegmentBaseType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2840 · function

```
bool Electra::FDashMPD_SegmentBaseType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

AST · строки 2840–2861

```
2842 Если (StringHelpers::StringEquals(ElementName, ELEMENT(Initialization)))
2844   Записывает в Initialization значение MakeSharedTS<FDashMPD_URLType>(ElementName, ElementData)
2845   Возвращает Builder->PushNewElement(Initialization, XmlFileLineNumber)
2847 Иначе
2847   Если (StringHelpers::StringEquals(ElementName, ELEMENT(RepresentationIndex)))
2849     Записывает в RepresentationIndex значение MakeSharedTS<FDashMPD_URLType>(ElementName, ElementData)
2850     Возвращает Builder->PushNewElement(RepresentationIndex, XmlFileLineNumber)
2852   Иначе
2852     Если (StringHelpers::StringEquals(ElementName, ELEMENT(FailoverContent)))
2854       Записывает в FailoverContent значение MakeSharedTS<FDashMPD_FailoverContentType>(ElementName, ElementData)
2855       Возвращает Builder->PushNewElement(FailoverContent, XmlFileLineNumber)
2857     Иначе
2859       Возвращает Super::ProcessElement(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445502"></a>

## Electra::FDashMPD_SegmentBaseType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2863 · function

```
bool Electra::FDashMPD_SegmentBaseType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2863–2905

```
2865 Если (AttrEquals(timescale))
2867   Возвращает ParseUIntAttribute(Timescale, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2869 Иначе
2869   Если (AttrEquals(presentationTimeOffset))
2871     Возвращает ParseUIntAttribute(PresentationTimeOffset, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2873   Иначе
2873     Если (AttrEquals(indexRange))
2875       Возвращает ParseStringAttribute(IndexRange, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2877     Иначе
2877       Если (AttrEquals(indexRangeExact))
2879         Возвращает ParseBooleanAttribute(bIndexRangeExact, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2881       Иначе
2881         Если (AttrEquals(availabilityTimeOffset))
2883           Возвращает ParseDoubleAttribute(AvailabilityTimeOffset, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2885         Иначе
2885           Если (AttrEquals(availabilityTimeComplete))
2887             Возвращает ParseBooleanAttribute(bAvailabilityTimeComplete, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2889           Иначе
2889             Если (AttrEquals(timeShiftBufferDepth))
2891               Возвращает ParseDuration(TimeShiftBufferDepth, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2893             Иначе
2893               Если (AttrEquals(presentationDuration))
2895                 Возвращает ParseUIntAttribute(PresentationDuration, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2897               Иначе
2897                 Если (AttrEquals(eptDelta))
2899                   Возвращает ParseIntAttribute(EptDelta, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2901                 Иначе
2903                   Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445503"></a>

## Electra::FDashMPD_MultipleSegmentBaseType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2909 · function

```
bool Electra::FDashMPD_MultipleSegmentBaseType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

AST · строки 2909–2925

```
2911 Если (StringHelpers::StringEquals(ElementName, ELEMENT(SegmentTimeline)))
2913   Записывает в SegmentTimeline значение MakeSharedTS<FDashMPD_SegmentTimelineType>(ElementName, ElementData)
2914   Возвращает Builder->PushNewElement(SegmentTimeline, XmlFileLineNumber)
2916 Иначе
2916   Если (StringHelpers::StringEquals(ElementName, ELEMENT(BitstreamSwitching)))
2918     Записывает в BitstreamSwitching значение MakeSharedTS<FDashMPD_URLType>(ElementName, ElementData)
2919     Возвращает Builder->PushNewElement(BitstreamSwitching, XmlFileLineNumber)
2921   Иначе
2923     Возвращает Super::ProcessElement(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445504"></a>

## Electra::FDashMPD_MultipleSegmentBaseType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2927 · function

```
bool Electra::FDashMPD_MultipleSegmentBaseType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2927–2945

```
2929 Если (AttrEquals(duration))
2931   Возвращает ParseUIntAttribute(Duration, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2933 Иначе
2933   Если (AttrEquals(startNumber))
2935     Возвращает ParseUIntAttribute(StartNumber, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2937   Иначе
2937     Если (AttrEquals(endNumber))
2939       Возвращает ParseUIntAttribute(EndNumber, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2941     Иначе
2943       Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445505"></a>

## Electra::FDashMPD_SegmentListType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2949 · function

```
bool Electra::FDashMPD_SegmentListType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

AST · строки 2949–2960

```
2951 Если (StringHelpers::StringEquals(ElementName, ELEMENT(SegmentURL)))
2953   Вызывает SegmentURLs.Emplace(MakeSharedTS<FDashMPD_SegmentURLType>(ElementName, ElementData))
2954   Возвращает Builder->PushNewElement(SegmentURLs.Last(), XmlFileLineNumber)
2956 Иначе
2958   Возвращает Super::ProcessElement(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445506"></a>

## Electra::FDashMPD_SegmentListType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2962 · function

```
bool Electra::FDashMPD_SegmentListType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2962–2972

```
2964 Если (HandleXLink(XLink, Builder, AttributeName, AttributeValue))
2966   Возвращает true
2968 Иначе
2970   Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445507"></a>

## Electra::FDashMPD_SegmentTemplateType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 2976 · function

```
bool Electra::FDashMPD_SegmentTemplateType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 2976–2998

```
2978 Если (AttrEquals(media))
2980   Возвращает ParseStringAttribute(Media, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2982 Иначе
2982   Если (AttrEquals(index))
2984     Возвращает ParseStringAttribute(Index, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2986   Иначе
2986     Если (AttrEquals(initialization))
2988       Возвращает ParseStringAttribute(Initialization, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2990     Иначе
2990       Если (AttrEquals(bitstreamSwitching))
2992         Возвращает ParseStringAttribute(BitstreamSwitching, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
2994       Иначе
2996         Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445508"></a>

## Electra::FDashMPD_SegmentTimelineType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3002 · function

```
bool Electra::FDashMPD_SegmentTimelineType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

AST · строки 3002–3014

```
3004 Если (StringHelpers::StringEquals(ElementName, ELEMENT(S)))
3007   Вызывает Builder->GetSBuilder()->SetCurrentElement(&S_Elements[S_Elements.Add(1)])
3008   Возвращает Builder->PushNewElement(Builder->GetSBuilder(), XmlFileLineNumber)
3010 Иначе
3012   Возвращает Super::ProcessElement(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445509"></a>

## Electra::FDashMPD_SegmentTimelineType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3016 · function

```
bool Electra::FDashMPD_SegmentTimelineType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

Возвращает результат Super::ProcessAttribute с аргументами Builder, AttributeName, AttributeValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3016–3019

```
3018 Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445510"></a>

## Electra::FDashMPD_SegmentTimelineType::ProcessClose

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3021 · function

```
bool Electra::FDashMPD_SegmentTimelineType::ProcessClose(FManifestParserDASH * Builder,const TCHAR * ElementName)
```

AST · строки 3021–3025

```
3023 Вызывает Builder->GetSBuilder()->SetCurrentElement(nullptr)
3024 Возвращает true
```

<a id="sym-445511"></a>

## Electra::FTimeline_S_ElementBuilder::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3029 · function

```
bool Electra::FTimeline_S_ElementBuilder::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

Возвращает результат NoChildElementAllowed с аргументами Builder, ElementName, ElementData, XmlFileLineNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3029–3032

```
3031 Возвращает NoChildElementAllowed(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445512"></a>

## Electra::FTimeline_S_ElementBuilder::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3034 · function

```
bool Electra::FTimeline_S_ElementBuilder::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 3034–3075

```
3036 Вызывает check(CurrentElement)
3037 Если (AttrEquals(t))
3039   Вызывает ParseUIntAttribute(CurrentElement->T, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
3040   Записывает в CurrentElement->HaveT значение -1
3041   Возвращает true
3043 Иначе
3043   Если (AttrEquals(n))
3045     Вызывает ParseUIntAttribute(CurrentElement->N, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
3046     Записывает в CurrentElement->HaveN значение -1
3047     Возвращает true
3049   Иначе
3049     Если (AttrEquals(d))
3051       Вызывает ParseUIntAttribute(CurrentElement->D, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
3052       Записывает в CurrentElement->HaveD значение -1
3053       Возвращает true
3055     Иначе
3055       Если (AttrEquals(r))
3057         Вызывает ParseIntAttribute(CurrentElement->R, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
3058         Записывает в CurrentElement->HaveR значение -1
3059         Возвращает true
3061       Иначе
3061         Если (AttrEquals(k))
3063           Вызывает ParseUIntAttribute(CurrentElement->K, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
3064           Записывает в CurrentElement->HaveK значение -1
3065           Возвращает true
3067         Иначе
3071           Вызывает Builder->LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("Attribute '%s' on <S> element in line %d will be ignored"), AttributeName, GetXMLLineNumber()))
3073           Возвращает true
```

<a id="sym-445513"></a>

## Electra::FDashMPD_FailoverContentType::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3079 · function

```
bool Electra::FDashMPD_FailoverContentType::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

AST · строки 3079–3090

```
3081 Если (StringHelpers::StringEquals(ElementName, ELEMENT(FCS)))
3083   Вызывает Builder->GetFCSBuilder()->SetCurrentElement(&FCS_Elements[FCS_Elements.Add(1)])
3084   Возвращает Builder->PushNewElement(Builder->GetFCSBuilder(), XmlFileLineNumber)
3086 Иначе
3088   Возвращает Super::ProcessElement(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445514"></a>

## Electra::FDashMPD_FailoverContentType::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3092 · function

```
bool Electra::FDashMPD_FailoverContentType::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 3092–3102

```
3094 Если (AttrEquals(valid))
3096   Возвращает ParseBooleanAttribute(bValid, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
3098 Иначе
3100   Возвращает Super::ProcessAttribute(Builder, AttributeName, AttributeValue)
```

<a id="sym-445515"></a>

## Electra::FDashMPD_FailoverContentType::ProcessClose

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3104 · function

```
bool Electra::FDashMPD_FailoverContentType::ProcessClose(FManifestParserDASH * Builder,const TCHAR * ElementName)
```

AST · строки 3104–3108

```
3106 Вызывает Builder->GetFCSBuilder()->SetCurrentElement(nullptr)
3107 Возвращает true
```

<a id="sym-445516"></a>

## Electra::FFailOver_FCS_ElementBuilder::ProcessElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3112 · function

```
bool Electra::FFailOver_FCS_ElementBuilder::ProcessElement(FManifestParserDASH * Builder,const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

Возвращает результат NoChildElementAllowed с аргументами Builder, ElementName, ElementData, XmlFileLineNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3112–3115

```
3114 Возвращает NoChildElementAllowed(Builder, ElementName, ElementData, XmlFileLineNumber)
```

<a id="sym-445517"></a>

## Electra::FFailOver_FCS_ElementBuilder::ProcessAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3117 · function

```
bool Electra::FFailOver_FCS_ElementBuilder::ProcessAttribute(FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

AST · строки 3117–3140

```
3119 Вызывает check(CurrentElement)
3120 Если (AttrEquals(t))
3122   Вызывает ParseUIntAttribute(CurrentElement->T, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
3123   Записывает в CurrentElement->HaveT значение -1
3124   Возвращает true
3126 Иначе
3126   Если (AttrEquals(d))
3128     Вызывает ParseUIntAttribute(CurrentElement->D, Builder, AttributeName, AttributeValue, GetXMLLineNumber())
3129     Записывает в CurrentElement->HaveD значение -1
3130     Возвращает true
3132   Иначе
3136     Вызывает Builder->LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("Attribute '%s' on <FCS> element in line %d will be ignored"), AttributeName, GetXMLLineNumber()))
3138     Возвращает true
```

<a id="sym-445518"></a>

## Electra::__anon9ba9cdfe0211::RemoveXMLEntities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3149 · function

```
bool Electra::__anon9ba9cdfe0211::RemoveXMLEntities(FManifestParserDASH * Builder,FString & InOutString,int32 XmlLineNumber)
```

AST · строки 3149–3235

```
3151 Объявляет — FString Result;
3155 Цикл — for(StringHelpers::FStringIterator it(InOutString); it; ++it)
3157   Если (*it != TCHAR('&'))
3159     Обновляет Result операцией += с *it
3161   Иначе
3163     Операция — ++it
3165     Объявляет — StringHelpers::FStringIterator it2(InOutString, it.GetIndex());
3166     Цикл с условием — while(it2 && *it2 != TCHAR(';'))
3168       Операция — ++it2
3171     Если (!it2)
3173       Возвращает Builder->SetLastError(FString::Printf(TEXT("Did not find ending ';' in \"%s\" for XML entity in line %d"), *InOutString, XmlLineNumber), ERRCODE_DASH_MPD_PARSER_XML_BAD_ENTITY)
3175     Объявляет — FString Entity = InOutString.Mid(it.GetIndex(), it2.GetIndex() - it.GetIndex());
3176     Обновляет it операцией += с Entity.Len()
3178     Если (Entity.Equals(TEXT("amp")))
3180       Обновляет Result операцией += с TEXT("&")
3182     Иначе
3182       Если (Entity.Equals(TEXT("quot")))
3184         Обновляет Result операцией += с TEXT("\"")
3186       Иначе
3186         Если (Entity.Equals(TEXT("apos")))
3188           Обновляет Result операцией += с TEXT("'")
3190         Иначе
3190           Если (Entity.Equals(TEXT("lt")))
3192             Обновляет Result операцией += с TEXT("<")
3194           Иначе
3194             Если (Entity.Equals(TEXT("gt")))
3196               Обновляет Result операцией += с TEXT(">")
3198             Иначе
3198               Если (Entity.Len() > 0 && Entity[0] == TCHAR('#'))
3200                 Вызывает Entity.RightChopInline(1, EAllowShrinking::No)
3202                 Если (Entity.Len() > 0 && Entity[0] == TCHAR('x'))
3205                   Вызывает Entity.RightChopInline(1, EAllowShrinking::No)
3206                   Цикл с условием — while(Entity.Len() > 1 && Entity[0] == TCHAR('0'))
3208                     Вызывает Entity.RightChopInline(1, EAllowShrinking::No)
3210                   Объявляет — int32 v=0;
3211                   Вызывает LexFromStringHex(v, *Entity)
3212                   Обновляет Result операцией += с TCHAR(v)
3214                 Иначе
3217                   Вызывает Entity.RightChopInline(1, EAllowShrinking::No)
3218                   Цикл с условием — while(Entity.Len() > 1 && Entity[0] == TCHAR('0'))
3220                     Вызывает Entity.RightChopInline(1, EAllowShrinking::No)
3222                   Объявляет — int32 v=0;
3223                   Вызывает LexFromString(v, *Entity)
3224                   Обновляет Result операцией += с TCHAR(v)
3227               Иначе
3229                 Возвращает Builder->SetLastError(FString::Printf(TEXT("Unhandled XML entity &\"%s\"; in line %d"), *Entity, XmlLineNumber), ERRCODE_DASH_MPD_PARSER_XML_BAD_ENTITY)
3233 Записывает в InOutString значение Result
3234 Возвращает true
```

<a id="sym-445519"></a>

## Electra::__anon9ba9cdfe0211::ParseStringAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3238 · function

```
bool Electra::__anon9ba9cdfe0211::ParseStringAttribute(FString & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

AST · строки 3238–3242

```
3240 Записывает в OutValue значение AttributeValue
3241 Возвращает RemoveXMLEntities(Builder, OutValue, XmlLineNumber)
```

<a id="sym-445520"></a>

## Electra::__anon9ba9cdfe0211::ParseBooleanAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3244 · function

```
bool Electra::__anon9ba9cdfe0211::ParseBooleanAttribute(bool & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

AST · строки 3244–3257

```
3246 Если (StringHelpers::StringEquals(CONSTVAL(true), AttributeValue))
3248   Записывает в OutValue значение true
3249   Возвращает true
3251 Иначе
3251   Если (StringHelpers::StringEquals(CONSTVAL(false), AttributeValue))
3253     Записывает в OutValue значение false
3254     Возвращает true
3256 Возвращает false
```

<a id="sym-445521"></a>

## Electra::__anon9ba9cdfe0211::ParseBooleanAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3259 · function

```
bool Electra::__anon9ba9cdfe0211::ParseBooleanAttribute(TMediaOptionalValue<bool> & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

AST · строки 3259–3268

```
3261 Объявляет — bool v;
3262 Если (ParseBooleanAttribute(v, Builder, AttributeName, AttributeValue, XmlLineNumber))
3264   Вызывает OutValue.Set(v)
3265   Возвращает true
3267 Возвращает false
```

<a id="sym-445522"></a>

## Electra::__anon9ba9cdfe0211::ParseIntAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3270 · function

```
bool Electra::__anon9ba9cdfe0211::ParseIntAttribute(int64 & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

AST · строки 3270–3276

```
3272 Объявляет — int64 v;
3273 Вызывает LexFromString(v, AttributeValue)
3274 Записывает в OutValue значение v
3275 Возвращает true
```

<a id="sym-445523"></a>

## Electra::__anon9ba9cdfe0211::ParseIntAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3278 · function

```
bool Electra::__anon9ba9cdfe0211::ParseIntAttribute(TMediaOptionalValue<int64> & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

AST · строки 3278–3284

```
3280 Объявляет — int64 v;
3281 Вызывает ParseIntAttribute(v, Builder, AttributeName, AttributeValue, XmlLineNumber)
3282 Вызывает OutValue.Set(v)
3283 Возвращает true
```

<a id="sym-445524"></a>

## Electra::__anon9ba9cdfe0211::ParseIntAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3286 · function

```
bool Electra::__anon9ba9cdfe0211::ParseIntAttribute(TMediaOptionalValue<int32> & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

AST · строки 3286–3292

```
3288 Объявляет — int64 v;
3289 Вызывает ParseIntAttribute(v, Builder, AttributeName, AttributeValue, XmlLineNumber)
3290 Вызывает OutValue.Set((int32) v)
3291 Возвращает true
```

<a id="sym-445525"></a>

## Electra::__anon9ba9cdfe0211::ParseIntAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3294 · function

```
bool Electra::__anon9ba9cdfe0211::ParseIntAttribute(int32 & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

AST · строки 3294–3300

```
3296 Объявляет — int64 v;
3297 Вызывает LexFromString(v, AttributeValue)
3298 Записывает в OutValue значение (int32) v
3299 Возвращает true
```

<a id="sym-445526"></a>

## Electra::__anon9ba9cdfe0211::ParseUIntAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3302 · function

```
bool Electra::__anon9ba9cdfe0211::ParseUIntAttribute(uint64 & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

AST · строки 3302–3308

```
3304 Объявляет — uint64 v;
3305 Вызывает LexFromString(v, AttributeValue)
3306 Записывает в OutValue значение v
3307 Возвращает true
```

<a id="sym-445527"></a>

## Electra::__anon9ba9cdfe0211::ParseUIntAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3310 · function

```
bool Electra::__anon9ba9cdfe0211::ParseUIntAttribute(TMediaOptionalValue<uint64> & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

AST · строки 3310–3316

```
3312 Объявляет — uint64 v;
3313 Вызывает ParseUIntAttribute(v, Builder, AttributeName, AttributeValue, XmlLineNumber)
3314 Вызывает OutValue.Set(v)
3315 Возвращает true
```

<a id="sym-445528"></a>

## Electra::__anon9ba9cdfe0211::ParseUIntAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3318 · function

```
bool Electra::__anon9ba9cdfe0211::ParseUIntAttribute(TMediaOptionalValue<uint32> & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

AST · строки 3318–3324

```
3320 Объявляет — uint64 v;
3321 Вызывает ParseUIntAttribute(v, Builder, AttributeName, AttributeValue, XmlLineNumber)
3322 Вызывает OutValue.Set((uint32) v)
3323 Возвращает true
```

<a id="sym-445529"></a>

## Electra::__anon9ba9cdfe0211::ParseDoubleAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3326 · function

```
bool Electra::__anon9ba9cdfe0211::ParseDoubleAttribute(FTimeFraction & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

AST · строки 3326–3336

```
3328 Объявляет — FTimeFraction t;
3329 Вызывает t.SetFromFloatString(FString(AttributeValue))
3330 Если (t.IsValid())
3332   Записывает в OutValue значение t
3333   Возвращает true
3335 Возвращает false
```

<a id="sym-445530"></a>

## Electra::__anon9ba9cdfe0211::ParseDoubleAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3338 · function

```
bool Electra::__anon9ba9cdfe0211::ParseDoubleAttribute(FTimeValue & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

AST · строки 3338–3348

```
3340 Объявляет — FTimeFraction t;
3341 Вызывает t.SetFromFloatString(FString(AttributeValue))
3342 Если (t.IsValid())
3344   Вызывает OutValue.SetFromTimeFraction(t)
3345   Возвращает true
3347 Возвращает false
```

<a id="sym-445531"></a>

## Electra::__anon9ba9cdfe0211::ParseDoubleAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3350 · function

```
bool Electra::__anon9ba9cdfe0211::ParseDoubleAttribute(double & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

AST · строки 3350–3356

```
3352 Объявляет — double v;
3353 Вызывает LexFromString(v, AttributeValue)
3354 Записывает в OutValue значение v
3355 Возвращает true
```

<a id="sym-445532"></a>

## Electra::__anon9ba9cdfe0211::ParseDoubleAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3358 · function

```
bool Electra::__anon9ba9cdfe0211::ParseDoubleAttribute(TMediaOptionalValue<double> & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

AST · строки 3358–3364

```
3360 Объявляет — double v;
3361 Вызывает LexFromString(v, AttributeValue)
3362 Вызывает OutValue.Set(v)
3363 Возвращает true
```

<a id="sym-445533"></a>

## Electra::__anon9ba9cdfe0211::ParseConditionalUIntAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3367 · function

```
bool Electra::__anon9ba9cdfe0211::ParseConditionalUIntAttribute(IDashMPDElement::FBoolUInt64 & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

AST · строки 3367–3380

```
3369 Если (ParseBooleanAttribute(OutValue.bBoolean, Builder, AttributeName, AttributeValue, XmlLineNumber))
3371   Возвращает true
3373 Объявляет — uint64 v = 0;
3374 Если (ParseUIntAttribute(v, Builder, AttributeName, AttributeValue, XmlLineNumber))
3376   Вызывает OutValue.Number.Set(v)
3377   Возвращает true
3379 Возвращает false
```

<a id="sym-445534"></a>

## Electra::__anon9ba9cdfe0211::ParseDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3382 · function

```
bool Electra::__anon9ba9cdfe0211::ParseDuration(FTimeValue & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

AST · строки 3382–3389

```
3384 Если (!ISO8601::ParseDuration(OutValue, AttributeValue))
3386   Возвращает Builder->SetLastError(FString::Printf(TEXT("Failed to parse time attribute '@%s'=%s of element <%s> in line %d"), AttributeName, AttributeValue, *Builder->GetCurrentElementName(), XmlLineNumber), ERRCODE_DASH_MPD_PARSER_BAD_TIME_VALUE)
3388 Возвращает true
```

<a id="sym-445535"></a>

## Electra::__anon9ba9cdfe0211::ParseDateTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3391 · function

```
bool Electra::__anon9ba9cdfe0211::ParseDateTime(FTimeValue & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

AST · строки 3391–3398

```
3393 Если (!ISO8601::ParseDateTime(OutValue, FString(AttributeValue)))
3395   Возвращает Builder->SetLastError(FString::Printf(TEXT("Failed to parse datetime attribute '@%s'=%s of element <%s> in line %d"), AttributeName, AttributeValue, *Builder->GetCurrentElementName(), XmlLineNumber), ERRCODE_DASH_MPD_PARSER_BAD_TIME_VALUE)
3397 Возвращает true
```

<a id="sym-445536"></a>

## Electra::__anon9ba9cdfe0211::ParseRatioAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3400 · function

```
bool Electra::__anon9ba9cdfe0211::ParseRatioAttribute(FTimeFraction & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

AST · строки 3400–3414

```
3402 Объявляет — FString s(AttributeValue);
3403 Объявляет — int32 ColonPos = s.Find(TEXT(":"));
3404 Если (ColonPos != INDEX_NONE && ColonPos != 0 && ColonPos != s.Len())
3406   Объявляет — int64 n=1;
3407   Объявляет — uint32 d=1;
3408   Вызывает LexFromString(n, *s.Mid(0, ColonPos))
3409   Вызывает LexFromString(d, *s.Mid(ColonPos+1))
3410   Вызывает OutValue.SetFromND(n, d)
3411   Возвращает true
3413 Возвращает false
```

<a id="sym-445537"></a>

## Electra::__anon9ba9cdfe0211::ParseFramerateAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3416 · function

```
bool Electra::__anon9ba9cdfe0211::ParseFramerateAttribute(FTimeFraction & OutValue,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

AST · строки 3416–3436

```
3419 Объявляет — FString s(AttributeValue);
3420 Объявляет — int32 SlashPos = s.Find(TEXT("/"));
3421 Если (SlashPos == INDEX_NONE)
3423   Объявляет — int64 n;
3424   Вызывает LexFromString(n, AttributeValue)
3425   Вызывает OutValue.SetFromND(n, 1)
3427 Иначе
3429   Объявляет — int64 n;
3430   Объявляет — uint32 d;
3431   Вызывает LexFromString(n, *s.Mid(0, SlashPos))
3432   Вызывает LexFromString(d, *s.Mid(SlashPos+1))
3433   Вызывает OutValue.SetFromND(n, d)
3435 Возвращает true
```

<a id="sym-445538"></a>

## Electra::__anon9ba9cdfe0211::ParseStringArray

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3438 · function

```
bool Electra::__anon9ba9cdfe0211::ParseStringArray(TArray<FString> & OutArray,const TCHAR * Delimiter,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

AST · строки 3438–3452

```
3442 Вызывает FString(AttributeValue).ParseIntoArray(OutArray, Delimiter, true)
3443 Цикл — for(int32 i=0; i<OutArray.Num(); ++i)
3445   Вызывает OutArray[i].TrimStartAndEndInline()
3446   Если (!RemoveXMLEntities(Builder, OutArray[i], XmlLineNumber))
3448     Возвращает false
3451 Возвращает true
```

<a id="sym-445539"></a>

## Electra::__anon9ba9cdfe0211::ParseUIntArray

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3454 · function

```
bool Electra::__anon9ba9cdfe0211::ParseUIntArray(TArray<uint64> & OutArray,const TCHAR * Delimiter,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

AST · строки 3454–3468

```
3456 Объявляет — TArray<FString> Temp;
3457 Вызывает FString(AttributeValue).ParseIntoArray(Temp, Delimiter, true)
3458 Цикл — for(int32 i=0; i<Temp.Num(); ++i)
3460   Объявляет — uint64 l;
3461   Если (!ParseUIntAttribute(l, Builder, AttributeName, *Temp[i], XmlLineNumber))
3463     Возвращает false
3465   Вызывает OutArray.Add(l)
3467 Возвращает true
```

<a id="sym-445540"></a>

## Electra::__anon9ba9cdfe0211::ParseUIntArray

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3470 · function

```
bool Electra::__anon9ba9cdfe0211::ParseUIntArray(TArray<uint32> & OutArray,const TCHAR * Delimiter,FManifestParserDASH * Builder,const TCHAR * AttributeName,const TCHAR * AttributeValue,int32 XmlLineNumber)
```

AST · строки 3470–3484

```
3472 Объявляет — TArray<FString> Temp;
3473 Вызывает FString(AttributeValue).ParseIntoArray(Temp, Delimiter, true)
3474 Цикл — for(int32 i=0; i<Temp.Num(); ++i)
3476   Объявляет — uint64 l;
3477   Если (!ParseUIntAttribute(l, Builder, AttributeName, *Temp[i], XmlLineNumber))
3479     Возвращает false
3481   Вызывает OutArray.Add((uint32)l)
3483 Возвращает true
```

<a id="sym-445541"></a>

## Electra::IManifestParserDASH::__anon9ba9cdfe0311::RemoveNamespacePrefix

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3498 · function

```
FString Electra::IManifestParserDASH::__anon9ba9cdfe0311::RemoveNamespacePrefix(const FString & InString,bool bRemoveNS)
```

AST · строки 3498–3506

```
3500 Объявляет — int32 ColonPos;
3501 Если (bRemoveNS && InString.FindLastChar(TCHAR(':'), ColonPos))
3503   Возвращает InString.RightChop(ColonPos + 1)
3505 Возвращает InString
```

<a id="sym-445542"></a>

## Electra::IManifestParserDASH::__anon9ba9cdfe0311::MakeJSONElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3508 · function

```
FString Electra::IManifestParserDASH::__anon9ba9cdfe0311::MakeJSONElement(const FString & Key,const FString & Value,bool bRemoveNamespaces,const TCHAR * Prefix)
```

AST · строки 3508–3511

```
3510 Возвращает FString::Printf(TEXT("\"%s%s\":\"%s\""), Prefix, *RemoveNamespacePrefix(Key, bRemoveNamespaces), *Value.ReplaceQuotesWithEscapedQuotes())
```

<a id="sym-445543"></a>

## Electra::IManifestParserDASH::__anon9ba9cdfe0311::MakeJSONAttribute

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3513 · function

```
FString Electra::IManifestParserDASH::__anon9ba9cdfe0311::MakeJSONAttribute(const IDashMPDElement::FXmlAttribute & Attribute,bool bRemoveNamespaces,const TCHAR * Prefix)
```

AST · строки 3513–3516

```
3515 Возвращает MakeJSONElement(Attribute.GetName(), Attribute.GetValue(), bRemoveNamespaces, Prefix)
```

<a id="sym-445544"></a>

## Electra::IManifestParserDASH::__anon9ba9cdfe0311::BuildJSONFromElementRec

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3518 · function

```
void Electra::IManifestParserDASH::__anon9ba9cdfe0311::BuildJSONFromElementRec(FString & OutJSON,TSharedPtrTS<IDashMPDElement> InElement,bool bRemoveNamespaces,bool bForce1ElementArrays,bool bTerseObjects,const TCHAR * AttributePrefix,const TCHAR * TextPropertyName)
```

AST · строки 3518–3631

```
3520 Объявляет — const TArray<TSharedPtrTS<FDashMPD_OtherType>>& Children = InElement->GetOtherChildren();
3521 Объявляет — const TArray<IDashMPDElement::FXmlAttribute>& Attributes = InElement->GetOtherAttributes();
3522 Объявляет — bool bCanBeTerse = Children.Num() == 0 && Attributes.Num() == 0;
3524 Объявляет — bool bNeedElementBraces = !bCanBeTerse || !bTerseObjects;
3526 Если (bNeedElementBraces)
3528   Вызывает OutJSON.AppendChar(TCHAR('{'))
3532 Цикл — for(int32 i=0; i<Attributes.Num(); ++i)
3534   Вызывает OutJSON.Append(MakeJSONAttribute(Attributes[i], bRemoveNamespaces, AttributePrefix))
3535   Если (i+1 <Attributes.Num())
3537     Вызывает OutJSON.AppendChar(TCHAR(','))
3542 Объявляет — bool bNeedComma = Attributes.Num() > 0;
3543 Если (InElement->GetData().Len())
3545   Если (bNeedComma)
3547     Вызывает OutJSON.AppendChar(TCHAR(','))
3549   Если (bNeedElementBraces)
3551     Вызывает OutJSON.Append(MakeJSONElement(TextPropertyName, InElement->GetData(), false, TEXT("")))
3553   Иначе
3555     Вызывает OutJSON.Append(FString::Printf(TEXT("\"%s\""), *InElement->GetData().ReplaceQuotesWithEscapedQuotes()))
3557   Записывает в bNeedComma значение true
3559 Иначе
3559   Если (!bNeedElementBraces)
3562     Вызывает OutJSON.Append(TEXT("\"\""))
3568 Операция — struct FCaseSensitiveChildElements { FString Key; TArray<TSharedPtrTS<FDashMPD_OtherType>> List; }
3573 Объявляет — TArray<FCaseSensitiveChildElements> ChildrenMap;
3574 Цикл — for(int32 i=0; i<Children.Num(); ++i)
3576   Объявляет — FString CaseKey = RemoveNamespacePrefix(Children[i]->GetName(), bRemoveNamespaces);
3577   Объявляет — bool bFound = false;
3578   Цикл — for(int32 j=0; j<ChildrenMap.Num(); ++j)
3580     Если (ChildrenMap[j].Key.Equals(CaseKey, ESearchCase::CaseSensitive))
3582       Записывает в bFound значение true
3583       Вызывает ChildrenMap[j].List.Add(Children[i])
3584       Выходит из ближайшего цикла или switch — break;
3587   Если (!bFound)
3589     Объявляет — FCaseSensitiveChildElements NewCaseSensitiveList;
3590     Записывает в NewCaseSensitiveList.Key значение CaseKey
3591     Вызывает NewCaseSensitiveList.List.Add(Children[i])
3592     Вызывает ChildrenMap.Emplace(MoveTemp(NewCaseSensitiveList))
3596 Цикл — for(int32 nC=0; nC<ChildrenMap.Num(); ++nC)
3598   Если (bNeedComma)
3600     Вызывает OutJSON.AppendChar(TCHAR(','))
3602   Записывает в bNeedComma значение true
3603   Объявляет — const TArray<TSharedPtrTS<FDashMPD_OtherType>>& ArrayElements = ChildrenMap[nC].List;
3604   Объявляет — int32 NumArrayElements = ArrayElements.Num();
3605   Если (NumArrayElements == 1 && !bForce1ElementArrays)
3607     Вызывает OutJSON.Append(FString::Printf(TEXT("\"%s\":"), *ChildrenMap[nC].Key))
3609   Иначе
3611     Вызывает OutJSON.Append(FString::Printf(TEXT("\"%s\":["), *ChildrenMap[nC].Key))
3613   Цикл — for(int32 i=0; i<NumArrayElements; ++i)
3615     Вызывает BuildJSONFromElementRec(OutJSON, ArrayElements[i], bRemoveNamespaces, bForce1ElementArrays, bTerseObjects, AttributePrefix, TextPropertyName)
3616     Если (i+1 < NumArrayElements)
3618       Вызывает OutJSON.AppendChar(TCHAR(','))
3621   Если (!(NumArrayElements == 1 && !bForce1ElementArrays))
3623     Вызывает OutJSON.AppendChar(TCHAR(']'))
3627 Если (bNeedElementBraces)
3629   Вызывает OutJSON.AppendChar(TCHAR('}'))
```

<a id="sym-445545"></a>

## Electra::IManifestParserDASH::BuildJSONFromCustomElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.cpp, строка 3634 · function

```
void Electra::IManifestParserDASH::BuildJSONFromCustomElement(FString & OutJSON,TSharedPtrTS<IDashMPDElement> InElement,bool bIncludeStartElement,bool bRemoveNamespaces,bool bForce1ElementArrays,bool bTerseObjects,const TCHAR * AttributePrefix,const TCHAR * TextPropertyName)
```

AST · строки 3634–3656

```
3636 Вызывает check(AttributePrefix)
3637 Вызывает check(TextPropertyName)
3638 Если (InElement.IsValid())
3640   Если (bIncludeStartElement)
3642     Вызывает OutJSON.Append(FString::Printf(TEXT("{\"%s\":"), *RemoveNamespacePrefix(InElement->GetName(), bRemoveNamespaces)))
3645   Вызывает BuildJSONFromElementRec(OutJSON, InElement, bRemoveNamespaces, bForce1ElementArrays, bTerseObjects, AttributePrefix, TextPropertyName)
3647   Если (bIncludeStartElement)
3649     Вызывает OutJSON.AppendChar(TCHAR('}'))
3652 Иначе
3654   Вызывает OutJSON.Append(TEXT("{}"))
```

<a id="sym-445546"></a>

## Electra::IManifestParserDASH::BuildFromMPD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.h, строка 16 · prototype

```
FErrorDetail Electra::IManifestParserDASH::BuildFromMPD(FDashMPD_RootEntities & OutRootEntities,TArray<TWeakPtrTS<IDashMPDElement>> & OutXLinkElements,TCHAR * InOutMPDXML,const TCHAR * InExpectedRootElement,IPlayerSessionServices * InPlayerSessionServices)
```

[Разбор связанной реализации](symbols-0446.md#sym-445406)

<a id="sym-445547"></a>

## Electra::IManifestParserDASH::BuildJSONFromCustomElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/ManifestParserDASH.h, строка 18 · prototype

```
void Electra::IManifestParserDASH::BuildJSONFromCustomElement(FString & OutJSON,TSharedPtrTS<IDashMPDElement> InElement,bool bIncludeStartElement,bool bRemoveNamespaces,bool bForce1ElementArrays,bool bTerseObjects,const TCHAR * AttributePrefix,const TCHAR * TextPropertyName)
```

[Разбор связанной реализации](symbols-0446.md#sym-445545)

<a id="sym-445548"></a>

## Electra::DASH::FPlayerEvent::~FPlayerEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlayerEventDASH.h, строка 19 · prototype

```
Electra::DASH::FPlayerEvent::~FPlayerEvent()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-445549"></a>

## Electra::DASH::FPlayerEvent::SetOrigin

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlayerEventDASH.h, строка 22 · function

```
void Electra::DASH::FPlayerEvent::SetOrigin(EOrigin InOrigin)
```

Выполняет присваивание Origin из InOrigin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–23

```
23 Записывает в Origin значение InOrigin
```

<a id="sym-445550"></a>

## Electra::DASH::FPlayerEvent::SetSchemeIdUri

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlayerEventDASH.h, строка 24 · function

```
void Electra::DASH::FPlayerEvent::SetSchemeIdUri(FString InSchemeIdUri)
```

AST · строки 24–25

```
25 Записывает в SchemeIdUri значение MoveTemp(InSchemeIdUri)
```

<a id="sym-445551"></a>

## Electra::DASH::FPlayerEvent::SetValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlayerEventDASH.h, строка 26 · function

```
void Electra::DASH::FPlayerEvent::SetValue(FString InValue)
```

AST · строки 26–27

```
27 Записывает в Value значение MoveTemp(InValue)
```

<a id="sym-445552"></a>

## Electra::DASH::FPlayerEvent::SetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlayerEventDASH.h, строка 28 · function

```
void Electra::DASH::FPlayerEvent::SetID(FString InID)
```

AST · строки 28–29

```
29 Записывает в ID значение MoveTemp(InID)
```

<a id="sym-445553"></a>

## Electra::DASH::FPlayerEvent::SetPresentationTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlayerEventDASH.h, строка 30 · function

```
void Electra::DASH::FPlayerEvent::SetPresentationTime(FTimeValue InPresentationTime)
```

AST · строки 30–31

```
31 Записывает в PresentationTime значение MoveTemp(InPresentationTime)
```

<a id="sym-445554"></a>

## Electra::DASH::FPlayerEvent::SetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlayerEventDASH.h, строка 32 · function

```
void Electra::DASH::FPlayerEvent::SetDuration(FTimeValue InDuration)
```

AST · строки 32–33

```
33 Записывает в Duration значение MoveTemp(InDuration)
```

<a id="sym-445555"></a>

## Electra::DASH::FPlayerEvent::SetMessageData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlayerEventDASH.h, строка 34 · function

```
void Electra::DASH::FPlayerEvent::SetMessageData(const FString & InData,bool bDecodeBase64)
```

AST · строки 34–47

```
36 Если (bDecodeBase64)
38   Если (!FBase64::Decode(InData, MessageData))
40     Вызывает MessageData.Empty()
43 Иначе
45   Вызывает StringHelpers::StringToArray(MessageData, InData)
```

<a id="sym-445556"></a>

## Electra::DASH::FPlayerEvent::SetMessageData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlayerEventDASH.h, строка 48 · function

```
void Electra::DASH::FPlayerEvent::SetMessageData(TConstArrayView<uint8> InData)
```

Выполняет присваивание MessageData из InData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в MessageData значение InData
```

<a id="sym-445557"></a>

## Electra::DASH::FPlayerEvent::SetPeriodID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlayerEventDASH.h, строка 53 · function

```
void Electra::DASH::FPlayerEvent::SetPeriodID(const FString & InPeriodID)
```

Выполняет присваивание PeriodID из InPeriodID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–56

```
55 Записывает в PeriodID значение InPeriodID
```

<a id="sym-445558"></a>

## Electra::DASH::FPlayerEvent::GetPeriodID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlayerEventDASH.h, строка 57 · function

```
FString Electra::DASH::FPlayerEvent::GetPeriodID() const
```

AST · строки 57–60

```
59 Возвращает PeriodID
```

<a id="sym-445559"></a>

## Electra::DASH::FPlayerEvent::GetOrigin

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlayerEventDASH.h, строка 62 · function

```
EOrigin Electra::DASH::FPlayerEvent::GetOrigin() const
```

AST · строки 62–63

```
63 Возвращает Origin
```

<a id="sym-445560"></a>

## Electra::DASH::FPlayerEvent::GetSchemeIdUri

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlayerEventDASH.h, строка 64 · function

```
FString Electra::DASH::FPlayerEvent::GetSchemeIdUri() const
```

AST · строки 64–65

```
65 Возвращает SchemeIdUri
```

<a id="sym-445561"></a>

## Electra::DASH::FPlayerEvent::GetValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlayerEventDASH.h, строка 66 · function

```
FString Electra::DASH::FPlayerEvent::GetValue() const
```

AST · строки 66–67

```
67 Возвращает Value
```

<a id="sym-445562"></a>

## Electra::DASH::FPlayerEvent::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlayerEventDASH.h, строка 68 · function

```
FString Electra::DASH::FPlayerEvent::GetID() const
```

AST · строки 68–69

```
69 Возвращает ID
```

<a id="sym-445563"></a>

## Electra::DASH::FPlayerEvent::GetPresentationTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlayerEventDASH.h, строка 70 · function

```
FTimeValue Electra::DASH::FPlayerEvent::GetPresentationTime() const
```

AST · строки 70–71

```
71 Возвращает PresentationTime
```

<a id="sym-445564"></a>

## Electra::DASH::FPlayerEvent::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlayerEventDASH.h, строка 72 · function

```
FTimeValue Electra::DASH::FPlayerEvent::GetDuration() const
```

AST · строки 72–73

```
73 Возвращает Duration
```

<a id="sym-445565"></a>

## Electra::DASH::FPlayerEvent::GetMessageData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlayerEventDASH.h, строка 74 · function

```
const TArray<uint8> & Electra::DASH::FPlayerEvent::GetMessageData() const
```

Границы Ctags · строки 74–75

```
75 Возвращает MessageData
```

<a id="sym-445566"></a>

## Electra::FPlaylistReaderDASH::FPlaylistReaderDASH

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 50 · prototype

```
Electra::FPlaylistReaderDASH::FPlaylistReaderDASH()
```

[Разбор связанной реализации](symbols-0446.md#sym-445617)

<a id="sym-445567"></a>

## Electra::FPlaylistReaderDASH::Initialize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 51 · prototype

```
void Electra::FPlaylistReaderDASH::Initialize(IPlayerSessionServices * PlayerSessionServices)
```

[Разбор связанной реализации](symbols-0446.md#sym-445621)

<a id="sym-445568"></a>

## Electra::FPlaylistReaderDASH::~FPlaylistReaderDASH

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 53 · prototype

```
Electra::FPlaylistReaderDASH::~FPlaylistReaderDASH()
```

[Разбор связанной реализации](symbols-0446.md#sym-445618)

<a id="sym-445569"></a>

## Electra::FPlaylistReaderDASH::GetMediaFormatType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 54 · function

```
EMediaFormatType Electra::FPlaylistReaderDASH::GetMediaFormatType() const
```

AST · строки 54–55

```
55 Возвращает EMediaFormatType::DASH
```

<a id="sym-445570"></a>

## Electra::FPlaylistReaderDASH::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 56 · prototype

```
void Electra::FPlaylistReaderDASH::Close()
```

[Разбор связанной реализации](symbols-0446.md#sym-445622)

<a id="sym-445571"></a>

## Electra::FPlaylistReaderDASH::HandleOnce

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 57 · prototype

```
void Electra::FPlaylistReaderDASH::HandleOnce()
```

[Разбор связанной реализации](symbols-0446.md#sym-445623)

<a id="sym-445572"></a>

## Electra::FPlaylistReaderDASH::GetPlaylistType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 58 · function

```
const FString & Electra::FPlaylistReaderDASH::GetPlaylistType() const
```

Границы Ctags · строки 58–62

```
60 Объявляет — static FString Type("dash");
61 Возвращает Type
```

<a id="sym-445573"></a>

## Electra::FPlaylistReaderDASH::LoadAndParse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 63 · prototype

```
void Electra::FPlaylistReaderDASH::LoadAndParse(const FString & URL,const Playlist::FReplayEventParams & InReplayEventParams)
```

[Разбор связанной реализации](symbols-0446.md#sym-445628)

<a id="sym-445574"></a>

## Electra::FPlaylistReaderDASH::GetURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 64 · prototype

```
FString Electra::FPlaylistReaderDASH::GetURL() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445619)

<a id="sym-445575"></a>

## Electra::FPlaylistReaderDASH::GetManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 65 · prototype

```
TSharedPtrTS<IManifest> Electra::FPlaylistReaderDASH::GetManifest()
```

[Разбор связанной реализации](symbols-0446.md#sym-445620)

<a id="sym-445576"></a>

## Electra::FPlaylistReaderDASH::AddElementLoadRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 66 · prototype

```
void Electra::FPlaylistReaderDASH::AddElementLoadRequests(const TArray<TWeakPtrTS<FMPDLoadRequestDASH>> & RemoteElementLoadRequests)
```

[Разбор связанной реализации](symbols-0446.md#sym-445634)

<a id="sym-445577"></a>

## Electra::FPlaylistReaderDASH::RequestMPDUpdate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 67 · prototype

```
void Electra::FPlaylistReaderDASH::RequestMPDUpdate(EMPDRequestType InRequestType)
```

Реализация для этой записи пока не установлена.

<a id="sym-445578"></a>

## Electra::FPlaylistReaderDASH::RequestClockResync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 68 · prototype

```
void Electra::FPlaylistReaderDASH::RequestClockResync()
```

[Разбор связанной реализации](symbols-0446.md#sym-445636)

<a id="sym-445579"></a>

## Electra::FPlaylistReaderDASH::GetCurrentMPD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 69 · function

```
TSharedPtrTS<FManifestDASHInternal> Electra::FPlaylistReaderDASH::GetCurrentMPD()
```

AST · строки 69–72

```
71 Возвращает Manifest
```

<a id="sym-445580"></a>

## Electra::FPlaylistReaderDASH::SetStreamInbandEventUsage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 73 · prototype

```
void Electra::FPlaylistReaderDASH::SetStreamInbandEventUsage(EStreamType InStreamType,bool bUsesInbandDASHEvents)
```

[Разбор связанной реализации](symbols-0446.md#sym-445637)

<a id="sym-445581"></a>

## Electra::FPlaylistReaderDASH::OnMediaPlayerEventReceived

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 76 · prototype

```
void Electra::FPlaylistReaderDASH::OnMediaPlayerEventReceived(TSharedPtrTS<IAdaptiveStreamingPlayerAEMSEvent> InEvent,IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode InDispatchMode)
```

[Разбор связанной реализации](symbols-0446.md#sym-445662)

<a id="sym-445582"></a>

## Electra::FPlaylistReaderDASH::OnHTTPResourceRequestComplete

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 81 · prototype

```
void Electra::FPlaylistReaderDASH::OnHTTPResourceRequestComplete(TSharedPtrTS<FHTTPResourceRequest> InRequest)
```

[Разбор связанной реализации](symbols-0446.md#sym-445630)

<a id="sym-445583"></a>

## Electra::FPlaylistReaderDASH::GetXMLResponseString

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 83 · prototype

```
FErrorDetail Electra::FPlaylistReaderDASH::GetXMLResponseString(FString & OutXMLString,FResourceLoadRequestPtr FromRequest)
```

[Разбор связанной реализации](symbols-0446.md#sym-445646)

<a id="sym-445584"></a>

## Electra::FPlaylistReaderDASH::GetResponseString

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 84 · prototype

```
FErrorDetail Electra::FPlaylistReaderDASH::GetResponseString(FString & OutString,FResourceLoadRequestPtr FromRequest)
```

[Разбор связанной реализации](symbols-0446.md#sym-445647)

<a id="sym-445585"></a>

## Electra::FPlaylistReaderDASH::InternalSetup

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 86 · prototype

```
void Electra::FPlaylistReaderDASH::InternalSetup()
```

[Разбор связанной реализации](symbols-0446.md#sym-445640)

<a id="sym-445586"></a>

## Electra::FPlaylistReaderDASH::InternalCleanup

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 87 · prototype

```
void Electra::FPlaylistReaderDASH::InternalCleanup()
```

[Разбор связанной реализации](symbols-0446.md#sym-445641)

<a id="sym-445587"></a>

## Electra::FPlaylistReaderDASH::ExecutePendingRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 89 · prototype

```
void Electra::FPlaylistReaderDASH::ExecutePendingRequests(const FTimeValue & TimeNow)
```

[Разбор связанной реализации](symbols-0446.md#sym-445642)

<a id="sym-445588"></a>

## Electra::FPlaylistReaderDASH::HandleCompletedRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 90 · prototype

```
void Electra::FPlaylistReaderDASH::HandleCompletedRequests(const FTimeValue & TimeNow)
```

[Разбор связанной реализации](symbols-0446.md#sym-445645)

<a id="sym-445589"></a>

## Electra::FPlaylistReaderDASH::HandleStaticRequestCompletions

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 91 · prototype

```
void Electra::FPlaylistReaderDASH::HandleStaticRequestCompletions(const FTimeValue & TimeNow)
```

Реализация для этой записи пока не установлена.

<a id="sym-445590"></a>

## Electra::FPlaylistReaderDASH::CheckForMPDUpdate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 92 · prototype

```
void Electra::FPlaylistReaderDASH::CheckForMPDUpdate()
```

[Разбор связанной реализации](symbols-0446.md#sym-445629)

<a id="sym-445591"></a>

## Electra::FPlaylistReaderDASH::TriggerTimeSynchronization

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 94 · prototype

```
void Electra::FPlaylistReaderDASH::TriggerTimeSynchronization()
```

[Разбор связанной реализации](symbols-0446.md#sym-445638)

<a id="sym-445592"></a>

## Electra::FPlaylistReaderDASH::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 96 · prototype

```
void Electra::FPlaylistReaderDASH::PostError(const FErrorDetail & Error)
```

[Разбор связанной реализации](symbols-0446.md#sym-445624)

<a id="sym-445593"></a>

## Electra::FPlaylistReaderDASH::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 97 · prototype

```
void Electra::FPlaylistReaderDASH::PostError(const FString & Message,uint16 Code,UEMediaError Error=UEMEDIA_ERROR_OK)
```

[Разбор связанной реализации](symbols-0446.md#sym-445625)

<a id="sym-445594"></a>

## Electra::FPlaylistReaderDASH::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 98 · prototype

```
void Electra::FPlaylistReaderDASH::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

[Разбор связанной реализации](symbols-0446.md#sym-445627)

<a id="sym-445595"></a>

## Electra::FPlaylistReaderDASH::CreateErrorAndLog

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 99 · prototype

```
FErrorDetail Electra::FPlaylistReaderDASH::CreateErrorAndLog(const FString & Message,uint16 Code,UEMediaError Error=UEMEDIA_ERROR_OK)
```

[Разбор связанной реализации](symbols-0446.md#sym-445626)

<a id="sym-445596"></a>

## Electra::FPlaylistReaderDASH::SetupRequestTimeouts

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 101 · prototype

```
void Electra::FPlaylistReaderDASH::SetupRequestTimeouts(FResourceLoadRequestPtr InRequest)
```

[Разбор связанной реализации](symbols-0446.md#sym-445643)

<a id="sym-445597"></a>

## Electra::FPlaylistReaderDASH::CheckForRetry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 102 · prototype

```
int32 Electra::FPlaylistReaderDASH::CheckForRetry(FResourceLoadRequestPtr InRequest,int32 Error)
```

[Разбор связанной реализации](symbols-0446.md#sym-445644)

<a id="sym-445598"></a>

## Electra::FPlaylistReaderDASH::EnqueueResourceRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 104 · prototype

```
void Electra::FPlaylistReaderDASH::EnqueueResourceRequest(FResourceLoadRequestPtr InRequest)
```

[Разбор связанной реализации](symbols-0446.md#sym-445631)

<a id="sym-445599"></a>

## Electra::FPlaylistReaderDASH::EnqueueResourceRetryRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 105 · prototype

```
void Electra::FPlaylistReaderDASH::EnqueueResourceRetryRequest(FResourceLoadRequestPtr InRequest,const FTimeValue & AtUTCTime)
```

[Разбор связанной реализации](symbols-0446.md#sym-445632)

<a id="sym-445600"></a>

## Electra::FPlaylistReaderDASH::EnqueueInitialXLinkRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 106 · prototype

```
void Electra::FPlaylistReaderDASH::EnqueueInitialXLinkRequests()
```

[Разбор связанной реализации](symbols-0446.md#sym-445633)

<a id="sym-445601"></a>

## Electra::FPlaylistReaderDASH::ManifestDownloadCompleted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 108 · prototype

```
void Electra::FPlaylistReaderDASH::ManifestDownloadCompleted(FResourceLoadRequestPtr Request,bool bSuccess)
```

[Разбор связанной реализации](symbols-0446.md#sym-445648)

<a id="sym-445602"></a>

## Electra::FPlaylistReaderDASH::UpdateCMCDParamsFromServiceDescriptions

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 109 · prototype

```
void Electra::FPlaylistReaderDASH::UpdateCMCDParamsFromServiceDescriptions(const TArray<TSharedPtrTS<FDashMPD_ServiceDescriptionType>> & InServiceDescriptions)
```

[Разбор связанной реализации](symbols-0446.md#sym-445649)

<a id="sym-445603"></a>

## Electra::FPlaylistReaderDASH::FinishManifestBuildingAfterTimesync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 110 · prototype

```
void Electra::FPlaylistReaderDASH::FinishManifestBuildingAfterTimesync(bool bGotTheTime)
```

[Разбор связанной реализации](symbols-0446.md#sym-445652)

<a id="sym-445604"></a>

## Electra::FPlaylistReaderDASH::PrepareNextTimeSync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 111 · prototype

```
void Electra::FPlaylistReaderDASH::PrepareNextTimeSync()
```

[Разбор связанной реализации](symbols-0446.md#sym-445651)

<a id="sym-445605"></a>

## Electra::FPlaylistReaderDASH::ManifestUpdateDownloadCompleted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 112 · prototype

```
void Electra::FPlaylistReaderDASH::ManifestUpdateDownloadCompleted(FResourceLoadRequestPtr Request,bool bSuccess)
```

[Разбор связанной реализации](symbols-0446.md#sym-445654)

<a id="sym-445606"></a>

## Electra::FPlaylistReaderDASH::InitialMPDXLinkElementDownloadCompleted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 113 · prototype

```
void Electra::FPlaylistReaderDASH::InitialMPDXLinkElementDownloadCompleted(FResourceLoadRequestPtr Request,bool bSuccess)
```

[Разбор связанной реализации](symbols-0446.md#sym-445655)

<a id="sym-445607"></a>

## Electra::FPlaylistReaderDASH::ContentSteeringDownloadCompleted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 114 · prototype

```
void Electra::FPlaylistReaderDASH::ContentSteeringDownloadCompleted(FResourceLoadRequestPtr Request,bool bSuccess)
```

[Разбор связанной реализации](symbols-0446.md#sym-445658)

<a id="sym-445608"></a>

## Electra::FPlaylistReaderDASH::ContentSteeringUpdateDownloadCompleted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 115 · prototype

```
void Electra::FPlaylistReaderDASH::ContentSteeringUpdateDownloadCompleted(FResourceLoadRequestPtr Request,bool bSuccess)
```

[Разбор связанной реализации](symbols-0446.md#sym-445657)

<a id="sym-445609"></a>

## Electra::FPlaylistReaderDASH::TriggerContentSteeringUpdate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 116 · prototype

```
void Electra::FPlaylistReaderDASH::TriggerContentSteeringUpdate(bool bInitial)
```

[Разбор связанной реализации](symbols-0446.md#sym-445653)

<a id="sym-445610"></a>

## Electra::FPlaylistReaderDASH::ContentSteeringUpdate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 117 · prototype

```
void Electra::FPlaylistReaderDASH::ContentSteeringUpdate(bool bInitial,FResourceLoadRequestPtr Request,bool bSuccess)
```

[Разбор связанной реализации](symbols-0446.md#sym-445656)

<a id="sym-445611"></a>

## Electra::FPlaylistReaderDASH::Timesync_httphead_Completed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 119 · prototype

```
void Electra::FPlaylistReaderDASH::Timesync_httphead_Completed(FResourceLoadRequestPtr Request,bool bSuccess)
```

[Разбор связанной реализации](symbols-0446.md#sym-445659)

<a id="sym-445612"></a>

## Electra::FPlaylistReaderDASH::Timesync_httpxsdate_Completed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 120 · prototype

```
void Electra::FPlaylistReaderDASH::Timesync_httpxsdate_Completed(FResourceLoadRequestPtr Request,bool bSuccess)
```

[Разбор связанной реализации](symbols-0446.md#sym-445660)

<a id="sym-445613"></a>

## Electra::FPlaylistReaderDASH::Timesync_httpiso_Completed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 121 · prototype

```
void Electra::FPlaylistReaderDASH::Timesync_httpiso_Completed(FResourceLoadRequestPtr Request,bool bSuccess)
```

[Разбор связанной реализации](symbols-0446.md#sym-445661)

<a id="sym-445614"></a>

## Electra::FPlaylistReaderDASH::Callback_Completed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 122 · prototype

```
void Electra::FPlaylistReaderDASH::Callback_Completed(FResourceLoadRequestPtr Request,bool bSuccess)
```

[Разбор связанной реализации](symbols-0446.md#sym-445663)

<a id="sym-445615"></a>

## Electra::FPlaylistReaderDASH::FInitialTimesync::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 166 · function

```
void Electra::FPlaylistReaderDASH::FInitialTimesync::Reset()
```

AST · строки 166–173

```
168 Вызывает UtcTimeThen.SetToInvalid()
169 Вызывает HttpRequestStart.SetToInvalid()
170 Вызывает HttpDateHeader.Reset()
171 Вызывает Utc_direct2014.Reset()
172 Вызывает ConnInfo.Reset()
```

<a id="sym-445616"></a>

## Electra::IPlaylistReaderDASH::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 194 · function

```
TSharedPtrTS<IPlaylistReader> Electra::IPlaylistReaderDASH::Create(IPlayerSessionServices * PlayerSessionServices)
```

AST · строки 194–202

```
196 Объявляет — TSharedPtrTS<FPlaylistReaderDASH> PlaylistReader = MakeSharedTS<FPlaylistReaderDASH>();
197 Если (PlaylistReader)
199   Вызывает PlaylistReader->Initialize(PlayerSessionServices)
201 Возвращает PlaylistReader
```

<a id="sym-445617"></a>

## Electra::FPlaylistReaderDASH::FPlaylistReaderDASH

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 209 · function

```
Electra::FPlaylistReaderDASH::FPlaylistReaderDASH()
```

AST · строки 209–211

```
210 Пустое тело функции.
```

<a id="sym-445618"></a>

## Electra::FPlaylistReaderDASH::~FPlaylistReaderDASH

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 213 · function

```
Electra::FPlaylistReaderDASH::~FPlaylistReaderDASH()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает Close()
```

<a id="sym-445619"></a>

## Electra::FPlaylistReaderDASH::GetURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 218 · function

```
FString Electra::FPlaylistReaderDASH::GetURL() const
```

AST · строки 218–221

```
220 Возвращает MPDURL
```

<a id="sym-445620"></a>

## Electra::FPlaylistReaderDASH::GetManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 223 · function

```
TSharedPtrTS<IManifest> Electra::FPlaylistReaderDASH::GetManifest()
```

AST · строки 223–226

```
225 Возвращает PlayerManifest
```

<a id="sym-445621"></a>

## Electra::FPlaylistReaderDASH::Initialize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 228 · function

```
void Electra::FPlaylistReaderDASH::Initialize(IPlayerSessionServices * InPlayerSessionServices)
```

Выполняет присваивание PlayerSessionServices из InPlayerSessionServices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 228–231

```
230 Записывает в PlayerSessionServices значение InPlayerSessionServices
```

<a id="sym-445622"></a>

## Electra::FPlaylistReaderDASH::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 233 · function

```
void Electra::FPlaylistReaderDASH::Close()
```

Передаёт управление InternalCleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает InternalCleanup()
```

<a id="sym-445623"></a>

## Electra::FPlaylistReaderDASH::HandleOnce

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 238 · function

```
void Electra::FPlaylistReaderDASH::HandleOnce()
```

AST · строки 238–263

```
240 Если (bIsInitialized)
242   Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_DASH_PlaylistWorker)
243   Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, DASH_PlaylistWorker)
245   Объявляет — FTimeValue Now = PlayerSessionServices->GetSynchronizedUTCTime()->GetTime();
248   Если (NextTimeSyncTime.IsValid() && Now >= NextTimeSyncTime)
250     Вызывает TriggerTimeSynchronization()
253   Вызывает HandleCompletedRequests(Now)
254   Вызывает ExecutePendingRequests(Now)
256   Вызывает CheckForMPDUpdate()
258   Если (PlayerSessionServices->GetContentSteeringHandler()->NeedToObtainNewSteeringManifestNow())
260     Вызывает TriggerContentSteeringUpdate(false)
```

<a id="sym-445624"></a>

## Electra::FPlaylistReaderDASH::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 266 · function

```
void Electra::FPlaylistReaderDASH::PostError(const FErrorDetail & Error)
```

AST · строки 266–273

```
268 Вызывает check(PlayerSessionServices)
269 Если (PlayerSessionServices)
271   Вызывает PlayerSessionServices->PostError(Error)
```

<a id="sym-445625"></a>

## Electra::FPlaylistReaderDASH::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 275 · function

```
void Electra::FPlaylistReaderDASH::PostError(const FString & InMessage,uint16 InCode,UEMediaError InError)
```

AST · строки 275–283

```
277 Вызывает LastErrorDetail.Clear()
278 Вызывает LastErrorDetail.SetError(InError != UEMEDIA_ERROR_OK ? InError : UEMEDIA_ERROR_DETAIL)
279 Вызывает LastErrorDetail.SetFacility(Facility::EFacility::DASHMPDReader)
280 Вызывает LastErrorDetail.SetCode(InCode)
281 Вызывает LastErrorDetail.SetMessage(InMessage)
282 Вызывает PostError(LastErrorDetail)
```

<a id="sym-445626"></a>

## Electra::FPlaylistReaderDASH::CreateErrorAndLog

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 285 · function

```
FErrorDetail Electra::FPlaylistReaderDASH::CreateErrorAndLog(const FString & InMessage,uint16 InCode,UEMediaError InError)
```

AST · строки 285–298

```
287 Объявляет — FErrorDetail err;
288 Вызывает err.SetError(InError != UEMEDIA_ERROR_OK ? InError : UEMEDIA_ERROR_DETAIL)
289 Вызывает err.SetFacility(Facility::EFacility::DASHMPDReader)
290 Вызывает err.SetCode(InCode)
291 Вызывает err.SetMessage(InMessage)
292 Вызывает check(PlayerSessionServices)
293 Если (PlayerSessionServices)
295   Вызывает PlayerSessionServices->PostLog(Facility::EFacility::DASHMPDReader, IInfoLog::ELevel::Error, err.GetPrintable())
297 Возвращает err
```

<a id="sym-445627"></a>

## Electra::FPlaylistReaderDASH::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 301 · function

```
void Electra::FPlaylistReaderDASH::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

AST · строки 301–307

```
303 Если (PlayerSessionServices)
305   Вызывает PlayerSessionServices->PostLog(Facility::EFacility::DASHMPDReader, Level, Message)
```

<a id="sym-445628"></a>

## Electra::FPlaylistReaderDASH::LoadAndParse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 309 · function

```
void Electra::FPlaylistReaderDASH::LoadAndParse(const FString & URL,const Playlist::FReplayEventParams & InReplayEventParams)
```

AST · строки 309–314

```
311 Записывает в MPDURL значение URL
312 Записывает в ReplayEventParams значение InReplayEventParams
313 Вызывает InternalSetup()
```

<a id="sym-445629"></a>

## Electra::FPlaylistReaderDASH::CheckForMPDUpdate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 317 · function

```
void Electra::FPlaylistReaderDASH::CheckForMPDUpdate()
```

AST · строки 317–569

```
321 Объявляет — FTimeValue Now = PlayerSessionServices->GetSynchronizedUTCTime()->GetTime();
323 Вызывает RequestsLock.Lock()
324 Объявляет — bool bRequestNow = false;
325 Объявляет — bool bTimedRequestAdded = false;
328 Если (NextMPDUpdateTime.IsValid())
331   Объявляет — bool bIsPossible = !MostRecentMPDUpdateTime.IsValid() || Now - MostRecentMPDUpdateTime > MinTimeBetweenUpdates;
332   Если (NextMPDUpdateTime < Now && bIsPossible)
336     Вызывает NextMPDUpdateTime.SetToInvalid()
337     Объявляет — TSharedPtrTS<FMPDUpdateRequest> Request = MakeSharedTS<FMPDUpdateRequest>();
338     Записывает в Request->Type значение IPlaylistReaderDASH::EMPDRequestType::MinimumUpdatePeriod
339     Вызывает UpdateRequested.Emplace(MoveTemp(Request))
340     Записывает в bTimedRequestAdded значение true
345 Цикл с условием — while(UpdateRequested.Num())
347   Объявляет — TSharedPtrTS<FMPDUpdateRequest> Request = UpdateRequested[0];
348   Вызывает UpdateRequested.RemoveAt(0)
349   Если (Request->Type == IPlaylistReaderDASH::EMPDRequestType::MinimumUpdatePeriod || Request->Type == IPlaylistReaderDASH::EMPDRequestType::GetLatestSegment)
354     Если (Request->Type == IPlaylistReaderDASH::EMPDRequestType::GetLatestSegment)
356       Если (!bTimedRequestAdded && !NextMPDUpdateTime.IsValid())
358         Вызывает NextMPDUpdateTime.SetToZero()
360       Переходит к следующей итерации — continue;
363     Если (!bIsMPDUpdateInProgress)
365       Записывает в bRequestNow значение true
386       Объявляет — FTimeValue mup = Manifest.IsValid() && Manifest->GetMPDRoot().IsValid() ? Manifest->GetMPDRoot()->GetMinimumUpdatePeriod() : FTimeValue::GetInvalid();
388       Если ((bInbandEventByStreamType[0] || bInbandEventByStreamType[1]) && mup == FTimeValue::GetZero())
390         Записывает в bRequestNow значение false
394   Иначе
394     Если (Request->Type == IPlaylistReaderDASH::EMPDRequestType::EventMessage)
397       Если (Request->PublishTime.IsEmpty() && !Request->NewDuration.IsValid() && !Request->ValidUntil.IsValid())
401         Записывает в bRequestNow значение true
403       Иначе
406         Если (Request->ValidUntil.IsValid() && Request->NewDuration.IsValid())
408           Объявляет — bool bEventApplies = true;
410           Если (Manifest.IsValid())
414             Объявляет — TSharedPtrTS<const FDashMPD_MPDType> MPDRoot = Manifest->GetMPDRoot();
415             Объявляет — FTimeValue CurrentPUBT = MPDRoot.IsValid() ? MPDRoot->GetPublishTime() : FTimeValue::GetInvalid();
416             Объявляет — FTimeValue EventPUBT;
417             Вызывает ISO8601::ParseDateTime(EventPUBT, Request->PublishTime)
420             Если (CurrentPUBT.IsValid() && EventPUBT.IsValid() && CurrentPUBT > EventPUBT)
422               Записывает в bEventApplies значение false
424             Если (bEventApplies)
426               Вызывает PlayerSessionServices->SetPlaybackEnd(Request->ValidUntil + Request->NewDuration, IPlayerSessionServices::EPlayEndReason::EndAll, nullptr)
427               Вызывает Manifest->EndPresentationAt(Request->ValidUntil + Request->NewDuration, Request->PeriodId)
430           Если (bEventApplies)
433             Вызывает NextMPDUpdateTime.SetToPositiveInfinity()
434             Вызывает MostRecentMPDUpdateTime.SetToPositiveInfinity()
436             Записывает в bRequestNow значение false
437             Вызывает UpdateRequested.Empty()
439             Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistLoadedMessage::Create(FErrorDetail(), nullptr, Playlist::EListType::Main, Playlist::ELoadType::Update, 0))
442         Иначе
445           Если (!Request->NewMPD.IsEmpty())
448             Вызывает LogMessage(IInfoLog::ELevel::Info, FString::Printf(TEXT("DASH events providing a new MPD are not supported yet. Triggering an MPD reload instead.")))
452           Записывает в bRequestNow значение true
456     Иначе
458       Вызывает check(!"Unhandled update type")
462 Вызывает RequestsLock.Unlock()
463 Если (bRequestNow)
465   Объявляет — TSharedPtrTS<const FDashMPD_MPDType> MPDRoot = Manifest.IsValid() ? Manifest->GetMPDRoot() : nullptr;
466   Если (MPDRoot.IsValid())
469     Объявляет — TArray<TSharedPtrTS<FDashMPD_UrlQueryInfoType>> UrlQueries;
470     Вызывает DASHUrlHelpers::GetAllHierarchyUrlQueries(UrlQueries, MPDRoot, DASHUrlHelpers::EUrlQueryRequestType::Mpd, false)
472     Объявляет — DASHUrlHelpers::FDASHMediaURL RootDocument;
473     Записывает в RootDocument.URL значение MPDRoot->GetDocumentURL()
474     Объявляет — FURL_RFC3986 RootDocURL;
475     Вызывает RootDocURL.Parse(RootDocument.URL)
477     Записывает в RootDocument.CDN значение MPDRoot->IsDVBDash() ? RootDocument.URL : FString()
478     Записывает в RootDocument.DVBpriority значение 1
479     Записывает в RootDocument.DVBweight значение 1
481     Объявляет — TArray<FContentSteeringHandler::FCandidateURL> SteeringCandidates;
486     Объявляет — const TArray<TSharedPtrTS<FDashMPD_OtherType>>& Locations = MPDRoot->GetLocations();
490     Цикл — for(int32 i=0; i<Locations.Num(); ++i)
492       Объявляет — FContentSteeringHandler::FCandidateURL& sc = SteeringCandidates.Emplace_GetRef();
493       Записывает в sc.MediaURL.URL значение Locations[i]->GetData()
494       Объявляет — const TArray<IDashMPDElement::FXmlAttribute>& OtherAttributes = Locations[i]->GetOtherAttributes();
495       Перебор — for(auto &Attribute : OtherAttributes)
497         Если (Attribute.GetName().Equals(TEXT("serviceLocation")))
499           Записывает в sc.MediaURL.CDN значение Attribute.GetValue()
500           Выходит из ближайшего цикла или switch — break;
504       Если (!DASHUrlHelpers::IsAbsoluteURL(sc.MediaURL.URL))
506         Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("<MPD.Location> URI is not an absolute URL, ignoring!")))
507         Вызывает SteeringCandidates.Pop()
508         Переходит к следующей итерации — continue;
512       Объявляет — FString AnnexIRequestHeader;
513       Вызывает DASHUrlHelpers::ApplyUrlQueries(PlayerSessionServices, RootDocument.URL, sc.MediaURL.URL, AnnexIRequestHeader, UrlQueries)
514       Вызывает sc.AdditionalParams.Set(DASHUrlHelpers::SteerOption_AnnexIRequestHeader, FVariantValue(AnnexIRequestHeader))
517       Если (sc.MediaURL.CDN.IsEmpty() && MPDRoot->IsDVBDash())
519         Записывает в sc.MediaURL.CDN значение sc.MediaURL.URL
523     Объявляет — FContentSteeringHandler::FSelectedCandidateURL ChosenLocation;
526     Если (SteeringCandidates.Num())
529       Объявляет — FString SteeringMessage;
530       Записывает в ChosenLocation значение PlayerSessionServices->GetContentSteeringHandler()->SelectBestCandidateFrom(SteeringMessage, FContentSteeringHandler::ESelectFor::Playlist, SteeringCandidates)
531       Если (ChosenLocation.MediaURL.URL.IsEmpty())
533         Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("No MPD location for reloading the MPD selected by content steering, falling back to original URL.")))
536     Если (ChosenLocation.MediaURL.URL.IsEmpty())
538       Записывает в ChosenLocation.MediaURL значение RootDocument
539       Объявляет — FString AnnexIRequestHeader;
540       Вызывает DASHUrlHelpers::ApplyUrlQueries(PlayerSessionServices, RootDocument.URL, ChosenLocation.MediaURL.URL, AnnexIRequestHeader, UrlQueries)
541       Вызывает ChosenLocation.AdditionalParams.Set(DASHUrlHelpers::SteerOption_AnnexIRequestHeader, FVariantValue(AnnexIRequestHeader))
542       Записывает в ChosenLocation.SteeringID значение -1
545     Объявляет — FString RequestHeader = ChosenLocation.AdditionalParams.GetValue(DASHUrlHelpers::SteerOption_AnnexIRequestHeader).SafeGetFString();
546     Объявляет — FString ETag = MPDRoot->GetETag();
548     Объявляет — TSharedPtrTS<FMPDLoadRequestDASH> PlaylistLoadRequest = MakeSharedTS<FMPDLoadRequestDASH>();
549     Записывает в PlaylistLoadRequest->LoadType значение FMPDLoadRequestDASH::ELoadType::MPDUpdate
550     Записывает в PlaylistLoadRequest->Url значение ChosenLocation.MediaURL
551     Записывает в PlaylistLoadRequest->SteeringID значение ChosenLocation.SteeringID
552     Если (RequestHeader.Len())
554       Вызывает PlaylistLoadRequest->Headers.Emplace(HTTP::FHTTPHeader(DASH::HTTPHeaderOptionName, RequestHeader))
556     Ветка препроцессора — #ifndef DO_NOT_PERFORM_CONDITIONAL_GET
558       Если (ETag.Len())
560         Вызывает PlaylistLoadRequest->Headers.Emplace(HTTP::FHTTPHeader(TEXT("If-None-Match"), ETag))
563     Вызывает PlaylistLoadRequest->CompleteCallback.BindThreadSafeSP(AsShared(), &FPlaylistReaderDASH::ManifestUpdateDownloadCompleted)
565     Записывает в bIsMPDUpdateInProgress значение true
566     Вызывает EnqueueResourceRequest(MoveTemp(PlaylistLoadRequest))
```

<a id="sym-445630"></a>

## Electra::FPlaylistReaderDASH::OnHTTPResourceRequestComplete

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 572 · function

```
void Electra::FPlaylistReaderDASH::OnHTTPResourceRequestComplete(TSharedPtrTS<FHTTPResourceRequest> InRequest)
```

AST · строки 572–581

```
574 Объявляет — FResourceLoadRequestPtr lr = StaticCastSharedPtr<FMPDLoadRequestDASH>(InRequest->GetObject());
575 Если (lr.IsValid())
577   Объявляет — FScopeLock lock(&RequestsLock);
578   Вызывает CompletedRequests.Emplace(lr)
579   Вызывает ActiveRequests.Remove(lr)
```

<a id="sym-445631"></a>

## Electra::FPlaylistReaderDASH::EnqueueResourceRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 584 · function

```
void Electra::FPlaylistReaderDASH::EnqueueResourceRequest(FResourceLoadRequestPtr InRequest)
```

AST · строки 584–588

```
586 Объявляет — FScopeLock lock(&RequestsLock);
587 Вызывает PendingRequests.Emplace(MoveTemp(InRequest))
```

<a id="sym-445632"></a>

## Electra::FPlaylistReaderDASH::EnqueueResourceRetryRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 590 · function

```
void Electra::FPlaylistReaderDASH::EnqueueResourceRetryRequest(FResourceLoadRequestPtr InRequest,const FTimeValue & AtUTCTime)
```

AST · строки 590–596

```
592 Объявляет — FScopeLock lock(&RequestsLock);
593 Записывает в InRequest->ExecuteAtUTC значение AtUTCTime
594 Операция — ++InRequest->Attempt
595 Вызывает PendingRequests.Emplace(MoveTemp(InRequest))
```

<a id="sym-445633"></a>

## Electra::FPlaylistReaderDASH::EnqueueInitialXLinkRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 598 · function

```
void Electra::FPlaylistReaderDASH::EnqueueInitialXLinkRequests()
```

AST · строки 598–614

```
600 Вызывает check(Manifest.IsValid())
601 Объявляет — TArray<TWeakPtrTS<FMPDLoadRequestDASH>> RemoteElementLoadRequests;
602 Вызывает Manifest->GetRemoteElementLoadRequests(RemoteElementLoadRequests)
603 Объявляет — FScopeLock lock(&RequestsLock);
604 Цикл — for(int32 i=0; i<RemoteElementLoadRequests.Num(); ++i)
606   Объявляет — TSharedPtrTS<FMPDLoadRequestDASH> LReq = RemoteElementLoadRequests[i].Pin();
607   Если (LReq.IsValid())
609     Записывает в LReq->OwningManifest значение Manifest
610     Вызывает LReq->CompleteCallback.BindThreadSafeSP(AsShared(), &FPlaylistReaderDASH::InitialMPDXLinkElementDownloadCompleted)
611     Вызывает PendingRequests.Emplace(MoveTemp(LReq))
```

<a id="sym-445634"></a>

## Electra::FPlaylistReaderDASH::AddElementLoadRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 616 · function

```
void Electra::FPlaylistReaderDASH::AddElementLoadRequests(const TArray<TWeakPtrTS<FMPDLoadRequestDASH>> & RemoteElementLoadRequests)
```

AST · строки 616–631

```
618 Если (RemoteElementLoadRequests.Num())
620   Объявляет — FScopeLock lock(&RequestsLock);
621   Цикл — for(int32 i=0; i<RemoteElementLoadRequests.Num(); ++i)
623     Объявляет — TSharedPtrTS<FMPDLoadRequestDASH> LReq = RemoteElementLoadRequests[i].Pin();
624     Если (LReq.IsValid())
626       Записывает в LReq->OwningManifest значение Manifest
627       Вызывает PendingRequests.Emplace(MoveTemp(LReq))
```

<a id="sym-445635"></a>

## Electra::FPlaylistReaderDASH::RequestMPDUpdate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 633 · function

```
void Electra::FPlaylistReaderDASH::RequestMPDUpdate(IPlaylistReaderDASH::EMPDRequestType InRequestType)
```

AST · строки 633–643

```
636 Вызывает check(InRequestType != IPlaylistReaderDASH::EMPDRequestType::EventMessage)
638 Объявляет — TSharedPtrTS<FMPDUpdateRequest> Request = MakeSharedTS<FMPDUpdateRequest>();
639 Записывает в Request->Type значение InRequestType
641 Объявляет — FScopeLock lock(&RequestsLock);
642 Вызывает UpdateRequested.Emplace(MoveTemp(Request))
```

<a id="sym-445636"></a>

## Electra::FPlaylistReaderDASH::RequestClockResync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 645 · function

```
void Electra::FPlaylistReaderDASH::RequestClockResync()
```

Передаёт управление NextTimeSyncTime.SetToZero без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 645–648

```
647 Вызывает NextTimeSyncTime.SetToZero()
```

<a id="sym-445637"></a>

## Electra::FPlaylistReaderDASH::SetStreamInbandEventUsage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 651 · function

```
void Electra::FPlaylistReaderDASH::SetStreamInbandEventUsage(EStreamType InStreamType,bool bUsesInbandDASHEvents)
```

AST · строки 651–670

```
653 Выбор ветви — switch(InStreamType)
655   Ветка EStreamType::Video
657     Записывает в bInbandEventByStreamType[0] значение bUsesInbandDASHEvents
658     Выходит из ближайшего цикла или switch — break;
660   Ветка EStreamType::Audio
662     Записывает в bInbandEventByStreamType[1] значение bUsesInbandDASHEvents
663     Выходит из ближайшего цикла или switch — break;
665   Ветка default
667     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-445638"></a>

## Electra::FPlaylistReaderDASH::TriggerTimeSynchronization

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 673 · function

```
void Electra::FPlaylistReaderDASH::TriggerTimeSynchronization()
```

AST · строки 673–810

```
675 Если (bTimeSyncInProgress)
677   Завершает вызов без значения
681 Вызывает NextTimeSyncTime.SetToInvalid()
683 Если (Manifest.IsValid())
686   Если (Manifest->UsesAST() || !Manifest->IsStaticType() || Manifest->HasInjectedTimingSources())
688     Объявляет — TSharedPtrTS<FDashMPD_MPDType> MPDRoot = Manifest->GetMPDRoot();
689     Если (MPDRoot.IsValid())
691       Объявляет — bool bFoundSupportedElement = false;
692       Объявляет — FString MPDDocumentURL = MPDRoot->GetDocumentURL();
693       Объявляет — const TArray<TSharedPtrTS<FDashMPD_DescriptorType>>& UTCTimings = MPDRoot->GetUTCTimings();
696       Если (UTCTimings.Num() == 0 && !bWarnedAboutNoUTCTimingElements)
698         Записывает в bWarnedAboutNoUTCTimingElements значение true
699         Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("No <UTCTiming> element found in MPD. This could result in playback failures. For detailed validation of your MPD please use https://conformance.dashif.org/")))
711       Цикл — for(int32 i=0; i<UTCTimings.Num(); ++i)
713         Если (UTCTimings[i]->GetSchemeIdUri().Equals(DASH::Schemes::TimingSources::Scheme_urn_mpeg_dash_utc_direct2014))
715           Записывает в InitialTimesync.Utc_direct2014 значение UTCTimings[i]->GetValue()
717           Вызывает MPDRoot->RemoveUTCTimingElement(UTCTimings[i])
718           Операция — --i
719           Записывает в bFoundSupportedElement значение true
723       Цикл — for(int32 i=0; i<UTCTimings.Num(); ++i)
725         Объявляет — auto GetRequestURL = [MPDDocumentURL](FString ListOfURLs, int32 Index) -> FString { TArray<FString> URLs; ListOfURLs.ParseIntoArrayWS(URLs); if (Index < URLs.Num()) { TArray<TSharedPtrTS<const FDashMPD_BaseURLType>> OutBaseURLs; FString URL, RequestHeader; FTimeValue UrlATO; TMediaOptionalValue<bool> bATOComplete; DASHUrlHelpers::BuildAbsoluteElementURL(URL, UrlATO, bATOComplete, MPDDocumentURL, OutBaseURLs, URLs[Index]); return URL; } return FString(); };
742         Объявляет — const FString& SchemeIdUri = UTCTimings[i]->GetSchemeIdUri();
743         Объявляет — const FString& Value = UTCTimings[i]->GetValue();
745         Объявляет — TSharedPtrTS<FMPDLoadRequestDASH> TimeSyncRequest;
747         Если (SchemeIdUri.Equals(DASH::Schemes::TimingSources::Scheme_urn_mpeg_dash_utc_httpxsdate2014))
749           Записывает в TimeSyncRequest значение MakeSharedTS<FMPDLoadRequestDASH>()
750           Записывает в TimeSyncRequest->LoadType значение FMPDLoadRequestDASH::ELoadType::TimeSync
751           Записывает в TimeSyncRequest->Url.URL значение GetRequestURL(Value, 0)
752           Вызывает TimeSyncRequest->CompleteCallback.BindThreadSafeSP(AsShared(), &FPlaylistReaderDASH::Timesync_httpxsdate_Completed)
754         Иначе
754           Если (SchemeIdUri.Equals(DASH::Schemes::TimingSources::Scheme_urn_mpeg_dash_utc_httpiso2014))
756             Записывает в TimeSyncRequest значение MakeSharedTS<FMPDLoadRequestDASH>()
757             Записывает в TimeSyncRequest->LoadType значение FMPDLoadRequestDASH::ELoadType::TimeSync
758             Записывает в TimeSyncRequest->Url.URL значение GetRequestURL(Value, 0)
759             Вызывает TimeSyncRequest->CompleteCallback.BindThreadSafeSP(AsShared(), &FPlaylistReaderDASH::Timesync_httpiso_Completed)
761           Иначе
761             Если (SchemeIdUri.Equals(DASH::Schemes::TimingSources::Scheme_urn_mpeg_dash_utc_httphead2014))
763               Записывает в TimeSyncRequest значение MakeSharedTS<FMPDLoadRequestDASH>()
764               Записывает в TimeSyncRequest->LoadType значение FMPDLoadRequestDASH::ELoadType::TimeSync
765               Записывает в TimeSyncRequest->Url.URL значение GetRequestURL(Value, 0)
766               Записывает в TimeSyncRequest->Verb значение TEXT("HEAD")
767               Вызывает TimeSyncRequest->CompleteCallback.BindThreadSafeSP(AsShared(), &FPlaylistReaderDASH::Timesync_httphead_Completed)
769             Иначе
775         Если (TimeSyncRequest.IsValid())
777           Записывает в bTimeSyncInProgress значение true
778           Вызывает AttemptedTimesyncDescriptors.Emplace(UTCTimings[i])
779           Вызывает EnqueueResourceRequest(MoveTemp(TimeSyncRequest))
780           Записывает в bFoundSupportedElement значение true
781           Выходит из ближайшего цикла или switch — break;
785       Если (!bFoundSupportedElement && !bWarnedAboutUnsupportedUTCTimingElement)
787         Записывает в bWarnedAboutUnsupportedUTCTimingElement значение true
788         Если (InitialTimesync.HttpDateHeader.Len())
790           Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("No supported <UTCTiming> element found in MPD, but time was synchronized to the MPD's HTTP response Date header. This may not be accurate enough.")))
792         Иначе
794           Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("No supported <UTCTiming> element found in MPD. This could result in playback failures.")))
799       Если (!bTimeSyncInProgress)
801         Вызывает FinishManifestBuildingAfterTimesync(false)
805   Иначе
807     Вызывает FinishManifestBuildingAfterTimesync(false)
```

<a id="sym-445639"></a>

## Electra::FPlaylistReaderDASH::TriggerTimeSynchronization::__anona237965f0102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 726 · function

```
FString Electra::FPlaylistReaderDASH::TriggerTimeSynchronization::__anona237965f0102(FString ListOfURLs, int32 Index)
```

Лямбда AST · строки 726–739

```
725 Захват лямбды — [MPDDocumentURL]
727 Объявляет — TArray<FString> URLs;
728 Вызывает ListOfURLs.ParseIntoArrayWS(URLs)
729 Если (Index < URLs.Num())
731   Объявляет — TArray<TSharedPtrTS<const FDashMPD_BaseURLType>> OutBaseURLs;
732   Объявляет — FString URL, RequestHeader;
733   Объявляет — FTimeValue UrlATO;
734   Объявляет — TMediaOptionalValue<bool> bATOComplete;
735   Вызывает DASHUrlHelpers::BuildAbsoluteElementURL(URL, UrlATO, bATOComplete, MPDDocumentURL, OutBaseURLs, URLs[Index])
736   Возвращает URL
738 Возвращает FString()
```

<a id="sym-445640"></a>

## Electra::FPlaylistReaderDASH::InternalSetup

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 813 · function

```
void Electra::FPlaylistReaderDASH::InternalSetup()
```

AST · строки 813–840

```
815 Вызывает check(!bIsInitialized)
816 Записывает в bInbandEventByStreamType[0] значение false
817 Записывает в bInbandEventByStreamType[1] значение false
818 Записывает в bInbandEventByStreamType[2] значение false
820 Вызывает NextTimeSyncTime.SetToInvalid()
823 Вызывает PlayerSessionServices->GetAEMSEventHandler()->AddAEMSReceiver(AsShared(), DASH::Schemes::ManifestEvents::Scheme_urn_mpeg_dash_event_2012, TEXT(""), IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode::OnStart, false)
824 Вызывает PlayerSessionServices->GetAEMSEventHandler()->AddAEMSReceiver(AsShared(), DASH::Schemes::ManifestEvents::Scheme_urn_mpeg_dash_event_callback_2015, TEXT("1"), IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode::OnStart, false)
825 Вызывает PlayerSessionServices->GetAEMSEventHandler()->AddAEMSReceiver(AsShared(), DASH::Schemes::ManifestEvents::Scheme_urn_mpeg_dash_event_ttfn_2016, TEXT(""), IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode::OnStart, false)
828 Записывает в MinTimeBetweenUpdates значение PlayerSessionServices->GetOptionValue(DASH::OptionKey_MinTimeBetweenMPDUpdates).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(1000))
831 Объявляет — TSharedPtrTS<FMPDLoadRequestDASH> PlaylistLoadRequest = MakeSharedTS<FMPDLoadRequestDASH>();
832 Записывает в PlaylistLoadRequest->LoadType значение FMPDLoadRequestDASH::ELoadType::MPD
833 Объявляет — FURL_RFC3986 UrlParser;
834 Вызывает UrlParser.Parse(MPDURL)
835 Записывает в PlaylistLoadRequest->Url.URL значение UrlParser.Get(true, false)
836 Вызывает FURL_RFC3986::GetQueryParams(URLFragmentComponents, UrlParser.GetFragment(), false)
837 Вызывает PlaylistLoadRequest->CompleteCallback.BindThreadSafeSP(AsShared(), &FPlaylistReaderDASH::ManifestDownloadCompleted)
838 Вызывает EnqueueResourceRequest(MoveTemp(PlaylistLoadRequest))
839 Записывает в bIsInitialized значение true
```

<a id="sym-445641"></a>

## Electra::FPlaylistReaderDASH::InternalCleanup

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 842 · function

```
void Electra::FPlaylistReaderDASH::InternalCleanup()
```

AST · строки 842–867

```
844 Если (bIsInitialized)
847   Вызывает PlayerSessionServices->GetAEMSEventHandler()->RemoveAEMSReceiver(AsShared(), DASH::Schemes::ManifestEvents::Scheme_urn_mpeg_dash_event_ttfn_2016, TEXT(""), IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode::OnStart)
848   Вызывает PlayerSessionServices->GetAEMSEventHandler()->RemoveAEMSReceiver(AsShared(), DASH::Schemes::ManifestEvents::Scheme_urn_mpeg_dash_event_callback_2015, TEXT("1"), IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode::OnStart)
849   Вызывает PlayerSessionServices->GetAEMSEventHandler()->RemoveAEMSReceiver(AsShared(), DASH::Schemes::ManifestEvents::Scheme_urn_mpeg_dash_event_2012, TEXT(""), IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode::OnStart)
852   Вызывает RequestsLock.Lock()
853   Вызывает PendingRequests.Empty()
854   Цикл — for(int32 i=0; i<ActiveRequests.Num(); ++i)
856     Если (ActiveRequests[i]->Request.IsValid())
858       Вызывает ActiveRequests[i]->Request->Cancel()
861   Вызывает ActiveRequests.Empty()
862   Вызывает CompletedRequests.Empty()
863   Вызывает RequestsLock.Unlock()
864   Вызывает Builder.Reset()
865   Записывает в bIsInitialized значение false
```

<a id="sym-445642"></a>

## Electra::FPlaylistReaderDASH::ExecutePendingRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 870 · function

```
void Electra::FPlaylistReaderDASH::ExecutePendingRequests(const FTimeValue & TimeNow)
```

AST · строки 870–945

```
872 Объявляет — FScopeLock lock(&RequestsLock);
874 Цикл — for(int32 i=0; i<PendingRequests.Num(); ++i)
876   Объявляет — FResourceLoadRequestPtr Request = PendingRequests[i];
877   Если (!Request->ExecuteAtUTC.IsValid() || TimeNow >= Request->ExecuteAtUTC)
879     Вызывает PendingRequests.RemoveAt(i)
880     Операция — --i
883     Если (Request->Url.URL.Equals(TEXT("urn:mpeg:dash:resolve-to-zero:2013")))
885       Вызывает CompletedRequests.Emplace(Request)
887     Иначе
889       Операция — ++Request->Attempt
890       Вызывает ActiveRequests.Push(Request)
892       Записывает в Request->Request значение MakeSharedTS<FHTTPResourceRequest>()
893       Вызывает Request->Request->URL(Request->Url.URL).Verb(Request->Verb).Range(Request->Range).Headers(Request->Headers).Object(Request)
895       Вызывает SetupRequestTimeouts(Request)
896       Объявляет — FString CDNId(Request->Url.CDN);
897       Выбор ветви — switch(Request->GetLoadType())
899         Ветка FMPDLoadRequestDASH::ELoadType::MPD
901           Вызывает Request->Request->AllowStaticQuery(IAdaptiveStreamingPlayerResourceRequest::EPlaybackResourceType::Playlist)
902           Вызывает PlayerSessionServices->GetCMCDHandler()->SetupRequestObject(FCMCDHandler::ERequestType::FirstPlaylist, FCMCDHandler::EObjectType::ManifestOrPlaylist, Request->Request->GetRequest()->Parameters.URL, Request->Request->GetRequest()->Parameters.RequestHeaders, CDNId, FCMCDHandler::FRequestObjectInfo())
903           Выходит из ближайшего цикла или switch — break;
905         Ветка FMPDLoadRequestDASH::ELoadType::MPDUpdate
907           Вызывает PlayerSessionServices->GetCMCDHandler()->SetupRequestObject(FCMCDHandler::ERequestType::PlaylistUpdate, FCMCDHandler::EObjectType::ManifestOrPlaylist, Request->Request->GetRequest()->Parameters.URL, Request->Request->GetRequest()->Parameters.RequestHeaders, CDNId, FCMCDHandler::FRequestObjectInfo())
908           Выходит из ближайшего цикла или switch — break;
910         Ветка FMPDLoadRequestDASH::ELoadType::XLink_Period
911         Ветка FMPDLoadRequestDASH::ELoadType::XLink_AdaptationSet
912         Ветка FMPDLoadRequestDASH::ELoadType::XLink_EventStream
913         Ветка FMPDLoadRequestDASH::ELoadType::XLink_SegmentList
914         Ветка FMPDLoadRequestDASH::ELoadType::XLink_URLQuery
915         Ветка FMPDLoadRequestDASH::ELoadType::XLink_InitializationSet
917           Вызывает PlayerSessionServices->GetCMCDHandler()->SetupRequestObject(FCMCDHandler::ERequestType::Other, FCMCDHandler::EObjectType::Other, Request->Request->GetRequest()->Parameters.URL, Request->Request->GetRequest()->Parameters.RequestHeaders, CDNId, FCMCDHandler::FRequestObjectInfo())
918           Выходит из ближайшего цикла или switch — break;
920         Ветка FMPDLoadRequestDASH::ELoadType::Steering
922           Вызывает PlayerSessionServices->GetCMCDHandler()->SetupRequestObject(FCMCDHandler::ERequestType::Steering, FCMCDHandler::EObjectType::Other, Request->Request->GetRequest()->Parameters.URL, Request->Request->GetRequest()->Parameters.RequestHeaders, CDNId, FCMCDHandler::FRequestObjectInfo())
923           Выходит из ближайшего цикла или switch — break;
925         Ветка FMPDLoadRequestDASH::ELoadType::IndexSegment
926         Ветка FMPDLoadRequestDASH::ELoadType::InitSegment
928           Объявляет — FCMCDHandler::FRequestObjectInfo ri;
929           Записывает в ri.MediaStreamType значение Request->SegmentStreamType
930           Записывает в ri.EncodedBitrate значение Request->Bitrate
931           Вызывает PlayerSessionServices->GetCMCDHandler()->SetupRequestObject(FCMCDHandler::ERequestType::InitSegment, FCMCDHandler::EObjectType::InitSegment, Request->Request->GetRequest()->Parameters.URL, Request->Request->GetRequest()->Parameters.RequestHeaders, CDNId, ri)
932           Выходит из ближайшего цикла или switch — break;
934         Ветка default
936           Выходит из ближайшего цикла или switch — break;
940       Вызывает Request->Request->Callback().BindThreadSafeSP(AsShared(), &FPlaylistReaderDASH::OnHTTPResourceRequestComplete)
941       Вызывает Request->Request->StartGet(PlayerSessionServices)
```

<a id="sym-445643"></a>

## Electra::FPlaylistReaderDASH::SetupRequestTimeouts

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 948 · function

```
void Electra::FPlaylistReaderDASH::SetupRequestTimeouts(FResourceLoadRequestPtr InRequest)
```

AST · строки 948–986

```
950 Выбор ветви — switch(InRequest->LoadType)
952   Ветка FMPDLoadRequestDASH::ELoadType::MPD
954     Вызывает InRequest->Request->ConnectionTimeout(PlayerSessionServices->GetOptionValue(DASH::OptionKeyMPDLoadConnectTimeout).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(1000 * 8)))
955     Вызывает InRequest->Request->NoDataTimeout(PlayerSessionServices->GetOptionValue(DASH::OptionKeyMPDLoadNoDataTimeout).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(1000 * 5)))
956     Выходит из ближайшего цикла или switch — break;
958   Ветка FMPDLoadRequestDASH::ELoadType::MPDUpdate
960     Вызывает InRequest->Request->ConnectionTimeout(PlayerSessionServices->GetOptionValue(DASH::OptionKeyMPDReloadConnectTimeout).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(1000 * 2)))
961     Вызывает InRequest->Request->NoDataTimeout(PlayerSessionServices->GetOptionValue(DASH::OptionKeyMPDReloadNoDataTimeout).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(1000 * 2)))
962     Выходит из ближайшего цикла или switch — break;
964   Ветка FMPDLoadRequestDASH::ELoadType::Segment
965   Ветка FMPDLoadRequestDASH::ELoadType::IndexSegment
966   Ветка FMPDLoadRequestDASH::ELoadType::InitSegment
968     Вызывает InRequest->Request->ConnectionTimeout(FTimeValue(FTimeValue::MillisecondsToHNS(1000 * 5)))
969     Вызывает InRequest->Request->NoDataTimeout(FTimeValue(FTimeValue::MillisecondsToHNS(1000 * 2)))
970     Вызывает InRequest->Request->AcceptEncoding(TEXT("identity"))
971     Вызывает InRequest->Request->StreamTypeAndQuality(InRequest->SegmentStreamType, InRequest->SegmentQualityIndex, InRequest->SegmentQualityIndexMax)
972     Записывает в InRequest->Request->GetRequest()->ResponseCache значение PlayerSessionServices->GetHTTPResponseCache()
974   Ветка FMPDLoadRequestDASH::ELoadType::XLink_Period
975   Ветка FMPDLoadRequestDASH::ELoadType::XLink_AdaptationSet
976   Ветка FMPDLoadRequestDASH::ELoadType::XLink_EventStream
977   Ветка FMPDLoadRequestDASH::ELoadType::XLink_SegmentList
978   Ветка FMPDLoadRequestDASH::ELoadType::XLink_URLQuery
979   Ветка FMPDLoadRequestDASH::ELoadType::XLink_InitializationSet
980   Ветка FMPDLoadRequestDASH::ELoadType::Callback
981   Ветка default
983     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-445644"></a>

## Electra::FPlaylistReaderDASH::CheckForRetry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 988 · function

```
int32 Electra::FPlaylistReaderDASH::CheckForRetry(FResourceLoadRequestPtr InRequest,int32 Error)
```

AST · строки 988–1057

```
990 Выбор ветви — switch(InRequest->LoadType)
992   Ветка FMPDLoadRequestDASH::ELoadType::MPD
994     Если (Error < 100 && InRequest->Attempt < 3)
996       Возвращает 500 * (1 << InRequest->Attempt)
998     Иначе
998       Если (Error >= 502 && Error <= 504 && InRequest->Attempt < 2)
1000         Возвращает 1000 * (1 << InRequest->Attempt)
1002     Возвращает -1
1004   Ветка FMPDLoadRequestDASH::ELoadType::MPDUpdate
1006     Если (Error < 100 && InRequest->Attempt < 3)
1008       Возвращает 500 * (1 << InRequest->Attempt)
1010     Иначе
1010       Если (InRequest->Attempt < 2 && (Error == 204 || Error == 205 || Error == 404 || Error == 408 || Error == 429 || Error == 502 || Error == 503 || Error == 504))
1013         Возвращает 1000 * (1 << InRequest->Attempt)
1015     Возвращает -1
1017   Ветка FMPDLoadRequestDASH::ELoadType::Segment
1018   Ветка FMPDLoadRequestDASH::ELoadType::IndexSegment
1019   Ветка FMPDLoadRequestDASH::ELoadType::InitSegment
1021     Если (Error < 100 && InRequest->Attempt < 2)
1023       Возвращает 250 * (1 << InRequest->Attempt)
1025     Иначе
1025       Если (InRequest->Attempt < 2 && (Error == 204 || Error == 205 || Error == 404 || Error == 408 || Error == 429 || Error == 502 || Error == 503 || Error == 504))
1028         Возвращает 500 * (1 << InRequest->Attempt)
1030     Возвращает -1
1032   Ветка FMPDLoadRequestDASH::ELoadType::Steering
1035     Если (Error < 100 && InRequest->Attempt < 2)
1037       Возвращает 250 * (1 << InRequest->Attempt)
1039     Возвращает -1
1042   Ветка FMPDLoadRequestDASH::ELoadType::XLink_Period
1043   Ветка FMPDLoadRequestDASH::ELoadType::XLink_AdaptationSet
1044   Ветка FMPDLoadRequestDASH::ELoadType::XLink_EventStream
1045   Ветка FMPDLoadRequestDASH::ELoadType::XLink_SegmentList
1046   Ветка FMPDLoadRequestDASH::ELoadType::XLink_URLQuery
1047   Ветка FMPDLoadRequestDASH::ELoadType::XLink_InitializationSet
1048   Ветка FMPDLoadRequestDASH::ELoadType::Callback
1049   Ветка FMPDLoadRequestDASH::ELoadType::TimeSync
1050   Ветка FMPDLoadRequestDASH::ELoadType::Sideload
1051   Ветка default
1053     Выходит из ближайшего цикла или switch — break;
1056 Возвращает -1
```

<a id="sym-445645"></a>

## Electra::FPlaylistReaderDASH::HandleCompletedRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 1060 · function

```
void Electra::FPlaylistReaderDASH::HandleCompletedRequests(const FTimeValue & TimeNow)
```

AST · строки 1060–1136

```
1062 Вызывает RequestsLock.Lock()
1063 Объявляет — TArray<FResourceLoadRequestPtr> cr(MoveTemp(CompletedRequests));
1064 Вызывает RequestsLock.Unlock()
1065 Цикл — for(int32 i=0; i<cr.Num(); ++i)
1067   Объявляет — TSharedPtrTS<FHTTPResourceRequest> req = cr[i]->Request;
1069   Если (!req.IsValid())
1071     Вызывает cr[i]->CompleteCallback.ExecuteIfBound(cr[i], true)
1072     Переходит к следующей итерации — continue;
1075   Если (req->GetWasCanceled())
1077     Переходит к следующей итерации — continue;
1080   Если (req->GetError() == 0)
1083     Выбор ветви — switch(cr[i]->GetLoadType())
1085       Ветка FMPDLoadRequestDASH::ELoadType::MPD
1086       Ветка FMPDLoadRequestDASH::ELoadType::MPDUpdate
1088         Вызывает PlayerSessionServices->GetEntityCache()->SetRecentResponseHeaders(IPlayerEntityCache::EEntityType::Document, cr[i]->Url.URL, req->GetConnectionInfo()->ResponseHeaders)
1089         Выходит из ближайшего цикла или switch — break;
1091       Ветка FMPDLoadRequestDASH::ELoadType::XLink_Period
1092       Ветка FMPDLoadRequestDASH::ELoadType::XLink_AdaptationSet
1093       Ветка FMPDLoadRequestDASH::ELoadType::XLink_EventStream
1094       Ветка FMPDLoadRequestDASH::ELoadType::XLink_SegmentList
1095       Ветка FMPDLoadRequestDASH::ELoadType::XLink_URLQuery
1097         Вызывает PlayerSessionServices->GetEntityCache()->SetRecentResponseHeaders(IPlayerEntityCache::EEntityType::XLink, cr[i]->Url.URL, req->GetConnectionInfo()->ResponseHeaders)
1098         Выходит из ближайшего цикла или switch — break;
1100       Ветка FMPDLoadRequestDASH::ELoadType::Callback
1102         Вызывает PlayerSessionServices->GetEntityCache()->SetRecentResponseHeaders(IPlayerEntityCache::EEntityType::Callback, cr[i]->Url.URL, req->GetConnectionInfo()->ResponseHeaders)
1103         Выходит из ближайшего цикла или switch — break;
1105       Ветка FMPDLoadRequestDASH::ELoadType::Segment
1107         Вызывает PlayerSessionServices->GetEntityCache()->SetRecentResponseHeaders(IPlayerEntityCache::EEntityType::Segment, cr[i]->Url.URL, req->GetConnectionInfo()->ResponseHeaders)
1108         Выходит из ближайшего цикла или switch — break;
1110       Ветка default
1112         Выходит из ближайшего цикла или switch — break;
1116     Вызывает cr[i]->CompleteCallback.ExecuteIfBound(cr[i], true)
1118   Иначе
1121     Объявляет — int32 retryInMillisec = CheckForRetry(cr[i], req->GetError());
1122     Если (retryInMillisec >= 0)
1125       Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("Failed to download %s (%s) from %s, retrying..."), cr[i]->GetRequestTypeName(), *cr[i]->Url.URL, *req->GetErrorString()))
1126       Вызывает EnqueueResourceRetryRequest(cr[i], TimeNow + FTimeValue().SetFromMilliseconds(retryInMillisec))
1128     Иначе
1131       Вызывает LogMessage(IInfoLog::ELevel::Error, FString::Printf(TEXT("Failed to download %s (%s) from %s, giving up."), cr[i]->GetRequestTypeName(), *cr[i]->Url.URL, *req->GetErrorString()))
1132       Вызывает cr[i]->CompleteCallback.ExecuteIfBound(cr[i], false)
```

<a id="sym-445646"></a>

## Electra::FPlaylistReaderDASH::GetXMLResponseString

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 1138 · function

```
FErrorDetail Electra::FPlaylistReaderDASH::GetXMLResponseString(FString & OutXMLString,FResourceLoadRequestPtr FromRequest)
```

AST · строки 1138–1177

```
1140 Если (FromRequest.IsValid() && FromRequest->Request.IsValid())
1142   Объявляет — TSharedPtrTS<FWaitableBuffer> ResponseBuffer = FromRequest->Request->GetResponseBuffer();
1143   Объявляет — int32 NumResponseBytes = ResponseBuffer->Num();
1144   Объявляет — const uint8* ResponseBytes = (const uint8*)ResponseBuffer->GetLinearReadData();
1146   Если (NumResponseBytes > 3 && ResponseBytes[0] == 0xEF && ResponseBytes[1] == 0xBB && ResponseBytes[2] == 0xBF)
1149     Обновляет NumResponseBytes операцией -= с 3
1150     Обновляет ResponseBytes операцией += с 3
1152   Иначе
1152     Если (NumResponseBytes >= 2 && ResponseBytes[0] == 0xFE && ResponseBytes[1] == 0xFF)
1155       Возвращает CreateErrorAndLog(FString::Printf(TEXT("Document has unsupported UTF-16 BE BOM!")), ERRCODE_DASH_MPD_UNSUPPORTED_DOCUMENT_ENCODING)
1157     Иначе
1157       Если (NumResponseBytes >= 2 && ResponseBytes[0] == 0xFF && ResponseBytes[1] == 0xFE)
1160         Возвращает CreateErrorAndLog(FString::Printf(TEXT("Document has unsupported UTF-16 LE BOM!")), ERRCODE_DASH_MPD_UNSUPPORTED_DOCUMENT_ENCODING)
1162       Иначе
1162         Если (NumResponseBytes >= 4 && ResponseBytes[0] == 0x00 && ResponseBytes[1] == 0x00 && ResponseBytes[2] == 0xFE && ResponseBytes[3] == 0xFF)
1165           Возвращает CreateErrorAndLog(FString::Printf(TEXT("Document has unsupported UTF-32 BE BOM!")), ERRCODE_DASH_MPD_UNSUPPORTED_DOCUMENT_ENCODING)
1167         Иначе
1167           Если (NumResponseBytes >= 4 && ResponseBytes[0] == 0xFF && ResponseBytes[1] == 0xFE && ResponseBytes[2] == 0x00 && ResponseBytes[3] == 0x00)
1170             Возвращает CreateErrorAndLog(FString::Printf(TEXT("Document has unsupported UTF-32 LE BOM!")), ERRCODE_DASH_MPD_UNSUPPORTED_DOCUMENT_ENCODING)
1172   Объявляет — FUTF8ToTCHAR TextConv((const ANSICHAR*)ResponseBytes, NumResponseBytes);
1173   Объявляет — FString XML = FString::ConstructFromPtrSize(TextConv.Get(), TextConv.Length());
1174   Записывает в OutXMLString значение MoveTemp(XML)
1176 Возвращает FErrorDetail()
```

<a id="sym-445647"></a>

## Electra::FPlaylistReaderDASH::GetResponseString

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 1180 · function

```
FErrorDetail Electra::FPlaylistReaderDASH::GetResponseString(FString & OutString,FResourceLoadRequestPtr FromRequest)
```

AST · строки 1180–1192

```
1182 Если (FromRequest.IsValid() && FromRequest->Request.IsValid())
1184   Объявляет — TSharedPtrTS<FWaitableBuffer> ResponseBuffer = FromRequest->Request->GetResponseBuffer();
1185   Объявляет — int32 NumResponseBytes = ResponseBuffer->Num();
1186   Объявляет — const uint8* ResponseBytes = (const uint8*)ResponseBuffer->GetLinearReadData();
1187   Объявляет — FUTF8ToTCHAR TextConv((const ANSICHAR*)ResponseBytes, NumResponseBytes);
1188   Объявляет — FString UTF8Text = FString::ConstructFromPtrSize(TextConv.Get(), TextConv.Length());
1189   Записывает в OutString значение MoveTemp(UTF8Text)
1191 Возвращает FErrorDetail()
```

<a id="sym-445648"></a>

## Electra::FPlaylistReaderDASH::ManifestDownloadCompleted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 1195 · function

```
void Electra::FPlaylistReaderDASH::ManifestDownloadCompleted(FResourceLoadRequestPtr Request,bool bSuccess)
```

AST · строки 1195–1269

```
1197 Если (bSuccess)
1199   Если (!Request->Request.IsValid() || !Request->Request->GetResponseBuffer().IsValid())
1201     Завершает вызов без значения
1204   Объявляет — const HTTP::FConnectionInfo* ConnInfo = Request->GetConnectionInfo();
1205   Если (!ConnInfo)
1207     Завершает вызов без значения
1210   Объявляет — FString ETag;
1211   Объявляет — TArray<FElectraHTTPStreamHeader> Headers;
1212   Записывает в InitialTimesync.HttpRequestStart значение ConnInfo->RequestStartTime
1213   Записывает в InitialTimesync.UtcTimeThen значение MEDIAutcTime::Current()
1214   Записывает в InitialTimesync.ConnInfo значение MakeUnique<HTTP::FConnectionInfo>(*ConnInfo)
1215   Цикл — for(int32 i=0; i<ConnInfo->ResponseHeaders.Num(); ++i)
1217     Вызывает Headers.Add(ConnInfo->ResponseHeaders[i])
1218     Если (ConnInfo->ResponseHeaders[i].Header.Equals(TEXT("Date"), ESearchCase::IgnoreCase))
1220       Записывает в InitialTimesync.HttpDateHeader значение ConnInfo->ResponseHeaders[i].Value
1222     Иначе
1222       Если (ConnInfo->ResponseHeaders[i].Header.Equals(TEXT("ETag"), ESearchCase::IgnoreCase))
1224         Записывает в ETag значение ConnInfo->ResponseHeaders[i].Value
1228   Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistDownloadMessage::Create(ConnInfo, Playlist::EListType::Main, Playlist::ELoadType::Initial, Request->Attempt))
1230   Объявляет — FString XML;
1231   Записывает в LastErrorDetail значение GetXMLResponseString(XML, Request)
1232   Если (LastErrorDetail.IsOK())
1234     Объявляет — FString EffectiveURL = PlayerSessionServices->GetCMCDHandler()->RemoveParamsFromURL(ConnInfo->EffectiveURL);
1235     Вызывает Builder.Reset(IManifestBuilderDASH::Create(PlayerSessionServices))
1236     Объявляет — TSharedPtrTS<FManifestDASHInternal> NewManifest;
1237     Записывает в LastErrorDetail значение Builder->BuildFromMPD(NewManifest, XML.GetCharArray().GetData(), EffectiveURL, ETag, Headers)
1238     Если (LastErrorDetail.IsOK() || LastErrorDetail.IsTryAgain())
1240       Если (NewManifest.IsValid())
1243         Вызывает UpdateCMCDParamsFromServiceDescriptions(NewManifest->GetMPDRoot()->GetServiceDescriptions())
1245         Вызывает NewManifest->SetURLFragmentComponents(URLFragmentComponents)
1246         Вызывает NewManifest->SetReplayEventParams(ReplayEventParams)
1248         Вызывает NewManifest->InjectEpicTimingSources()
1250       Записывает в Manifest значение NewManifest
1253       Вызывает NextTimeSyncTime.SetToZero()
1255     Иначе
1257       Вызывает PostError(LastErrorDetail)
1260   Иначе
1262     Вызывает PostError(LastErrorDetail)
1265 Иначе
1267   Вызывает PostError(FString::Printf(TEXT("Failed to download MPD \"%s\" (%s)"), *Request->Url.URL, *Request->GetErrorDetail()), ERRCODE_DASH_MPD_DOWNLOAD_FAILED, UEMEDIA_ERROR_READ_ERROR)
```

<a id="sym-445649"></a>

## Electra::FPlaylistReaderDASH::UpdateCMCDParamsFromServiceDescriptions

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 1271 · function

```
void Electra::FPlaylistReaderDASH::UpdateCMCDParamsFromServiceDescriptions(const TArray<TSharedPtrTS<FDashMPD_ServiceDescriptionType>> & InServiceDescriptions)
```

AST · строки 1271–1361

```
1274 Если (!PlayerSessionServices->GetCMCDHandler()->UseParametersFromPlaylist())
1276   Завершает вызов без значения
1278 Объявляет — TArray<FString> cmcdConfigs;
1279 Цикл — for(int32 i=0; i<InServiceDescriptions.Num(); ++i)
1281   Объявляет — const TArray<TSharedPtrTS<FDashMPD_ClientDataReportingType>>& cdrt = InServiceDescriptions[i]->GetClientDataReportings();
1282   Цикл — for(int32 j=0; j<cdrt.Num(); ++j)
1284     Объявляет — const TArray<FString>& ServiceLocations = cdrt[j]->GetServiceLocations();
1285     Если (cdrt[j]->GetCMCDParameters_Elements().Num())
1288       Объявляет — const TSharedPtrTS<FDashMPD_CMCDParametersType>& pt = cdrt[j]->GetCMCDParameters_Elements()[0];
1290       Если (pt->GetVersion() == 1 && !pt->GetKeys().IsEmpty())
1292         Объявляет — FString cfg(FString::Printf(TEXT("{\"%s\":\"request\",\"%s\":1"), FCMCDHandler::Key_Type(), FCMCDHandler::Key_Version()));
1293         Вызывает cfg.Append(FString::Printf(TEXT(",\"%s\":\"%s\""), FCMCDHandler::Key_Mode(), *pt->GetMode()))
1294         Если (pt->GetContentID().Len())
1296           Вызывает cfg.Append(FString::Printf(TEXT(",\"%s\":\"%s\""), FCMCDHandler::Key_ContentId(), *pt->GetContentID()))
1298         Если (pt->GetSessionID().Len())
1300           Вызывает cfg.Append(FString::Printf(TEXT(",\"%s\":\"%s\""), FCMCDHandler::Key_SessionId(), *pt->GetSessionID()))
1302         Объявляет — auto MakeList = [](const TArray<FString>& InList) -> FString { FString r; for(int32 i=0; i<InList.Num(); ++i) { if (i) { r.Append(TEXT(" ")); } r.Append(InList[i]); } return r; };
1315         Вызывает cfg.Append(FString::Printf(TEXT(",\"%s\":\"%s\""), FCMCDHandler::Key_Keys(), *MakeList(pt->GetKeys())))
1316         Если (ServiceLocations.Num())
1318           Вызывает cfg.Append(FString::Printf(TEXT(",\"%s\":\"%s\""), FCMCDHandler::Key_CDNs(), *MakeList(ServiceLocations)))
1320         Объявляет — TArray<FString> IncludeIn;
1321         Перебор — for(auto& InR : pt->GetIncludeInRequests())
1323           Если (InR.Equals(TEXT("segments")))
1325             Вызывает IncludeIn.Emplace(FCMCDHandler::IncludeInRequests_Segment())
1327           Иначе
1327             Если (InR.Equals(TEXT("mpd")))
1329               Вызывает IncludeIn.Emplace(FCMCDHandler::IncludeInRequests_Playlist())
1331             Иначе
1331               Если (InR.Equals(TEXT("steering")))
1333                 Вызывает IncludeIn.Emplace(FCMCDHandler::IncludeInRequests_Steering())
1336         Если (IncludeIn.Num())
1338           Вызывает cfg.Append(FString::Printf(TEXT(",\"%s\":\"%s\""), FCMCDHandler::Key_IncludeInRequests(), *MakeList(IncludeIn)))
1340         Вызывает cfg.Append(TEXT("}"))
1341         Вызывает cmcdConfigs.Emplace(MoveTemp(cfg))
1347 Если (cmcdConfigs.Num())
1349   Объявляет — FString cfg(FString::Printf(TEXT("{\"%s\":["), FCMCDHandler::Key_CmcdArray()));
1350   Цикл — for(int32 i=0; i<cmcdConfigs.Num(); ++i)
1352     Если (i)
1354       Вызывает cfg.Append(TEXT(","))
1356     Вызывает cfg.Append(cmcdConfigs[i])
1358   Вызывает cfg.Append(TEXT("]}"))
1359   Вызывает PlayerSessionServices->GetCMCDHandler()->UpdateParameters(cfg)
```

<a id="sym-445650"></a>

## Electra::FPlaylistReaderDASH::UpdateCMCDParamsFromServiceDescriptions::__anona237965f0202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 1303 · function

```
FString Electra::FPlaylistReaderDASH::UpdateCMCDParamsFromServiceDescriptions::__anona237965f0202(const TArray<FString>& InList)
```

Лямбда AST · строки 1303–1314

```
1302 Захват лямбды — []
1304 Объявляет — FString r;
1305 Цикл — for(int32 i=0; i<InList.Num(); ++i)
1307   Если (i)
1309     Вызывает r.Append(TEXT(" "))
1311   Вызывает r.Append(InList[i])
1313 Возвращает r
```

<a id="sym-445651"></a>

## Electra::FPlaylistReaderDASH::PrepareNextTimeSync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 1364 · function

```
void Electra::FPlaylistReaderDASH::PrepareNextTimeSync()
```

AST · строки 1364–1386

```
1366 Если (Manifest.IsValid())
1369   Объявляет — const FTimeValue MinResyncTimeInterval(120.0);
1370   Объявляет — const FTimeValue MaxResyncTimeInterval(1800.0);
1372   Объявляет — FTimeValue ResyncTimeInterval(MinResyncTimeInterval);
1374   Объявляет — FTimeValue mup = Manifest->GetMinimumUpdatePeriod();
1375   Если (mup.IsValid() && mup > MinResyncTimeInterval)
1377     Записывает в ResyncTimeInterval значение mup
1379   Если (ResyncTimeInterval > MaxResyncTimeInterval)
1381     Записывает в ResyncTimeInterval значение MaxResyncTimeInterval
1384   Записывает в NextTimeSyncTime значение PlayerSessionServices->GetSynchronizedUTCTime()->GetTime() + ResyncTimeInterval
```

<a id="sym-445652"></a>

## Electra::FPlaylistReaderDASH::FinishManifestBuildingAfterTimesync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 1389 · function

```
void Electra::FPlaylistReaderDASH::FinishManifestBuildingAfterTimesync(bool bGotTheTime)
```

AST · строки 1389–1533

```
1392 Если (Manifest.IsValid())
1394   Вызывает Manifest->SetSegmentFetchDelay(FTimeValue::GetZero())
1397 Если (!bIsInitialTimesync)
1399   Вызывает PrepareNextTimeSync()
1400   Завершает вызов без значения
1402 Записывает в bIsInitialTimesync значение false
1404 Объявляет — FTimeValue Now = MEDIAutcTime::Current();
1405 Объявляет — FTimeValue TimeDiffSinceStart = Now - InitialTimesync.UtcTimeThen;
1406 Если (!bGotTheTime)
1409   Если (InitialTimesync.Utc_direct2014.Len())
1411     Объявляет — FTimeValue DirectTime;
1412     Если (ISO8601::ParseDateTime(DirectTime, InitialTimesync.Utc_direct2014))
1414       Вызывает PlayerSessionServices->GetSynchronizedUTCTime()->SetTime(DirectTime + TimeDiffSinceStart)
1416       Вызывает InitialTimesync.HttpDateHeader.Reset()
1420     Иначе
1420       Если (UnixEpoch::ParseFloatString(DirectTime, InitialTimesync.Utc_direct2014))
1422         Вызывает PlayerSessionServices->GetSynchronizedUTCTime()->SetTime(DirectTime + TimeDiffSinceStart)
1424         Вызывает InitialTimesync.HttpDateHeader.Reset()
1428   Если (InitialTimesync.HttpDateHeader.Len())
1430     Объявляет — FTimeValue DateFromHeader;
1431     Объявляет — bool bDateParsedOk = RFC7231::ParseDateTime(DateFromHeader, InitialTimesync.HttpDateHeader);
1432     Если (bDateParsedOk && DateFromHeader.IsValid())
1434       Вызывает PlayerSessionServices->GetSynchronizedUTCTime()->SetTime(InitialTimesync.HttpRequestStart, DateFromHeader)
1439 Если (Manifest.IsValid())
1441   Объявляет — FTimeValue FetchTime = PlayerSessionServices->GetSynchronizedUTCTime()->GetTime() - TimeDiffSinceStart;
1442   Вызывает Manifest->GetMPDRoot()->SetFetchTime(FetchTime)
1443   Записывает в MostRecentMPDUpdateTime значение FetchTime
1448   Вызывает Manifest->TransformIntoEpicEvent()
1452   Вызывает Manifest->PrepareDefaultStartTime()
1455 Записывает в PlayerManifest значение FManifestDASH::Create(PlayerSessionServices, Manifest)
1458 Объявляет — FTimeValue mup = Manifest.IsValid() ? Manifest->GetMinimumUpdatePeriod() : FTimeValue::GetInvalid();
1461 Если (mup.IsValid() && mup > FTimeValue::GetZero())
1464   Если (mup.GetAsMilliseconds() < 1000)
1466     Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("MPD@minimumUpdatePeriod is set to a really small value of %lld msec. This could be a performance issue."), (long long int)mup.GetAsMilliseconds()))
1468   Вызывает RequestsLock.Lock()
1469   Записывает в NextMPDUpdateTime значение MostRecentMPDUpdateTime + mup
1470   Вызывает RequestsLock.Unlock()
1474 Объявляет — const int32 Attempts = 0;
1475 Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistLoadedMessage::Create(!LastErrorDetail.IsTryAgain() ? LastErrorDetail : FErrorDetail(), InitialTimesync.ConnInfo.Get(), Playlist::EListType::Main, Playlist::ELoadType::Initial, Attempts))
1476 Если (LastErrorDetail.IsOK())
1479   Объявляет — FContentSteeringHandler::FInitialParams csp;
1480   Объявляет — auto MPDRoot = Manifest->GetMPDRoot();
1481   Объявляет — auto cs = MPDRoot->GetContentSteering();
1482   Записывает в csp.RootDocumentURL значение MPDRoot->GetDocumentURL()
1483   Записывает в csp.bHasContentSteering значение cs.IsValid()
1484   Записывает в csp.bUseDVBPriorities значение !cs.IsValid() && MPDRoot->IsDVBDash()
1485   Если (cs.IsValid())
1487     Записывает в csp.FirstSteeringURL значение cs->GetContentSteeringServer()
1488     Записывает в csp.ProxyURL значение cs->GetProxyServerURL()
1489     Записывает в csp.InitialDefaultCDN значение cs->GetDefaultServiceLocation()
1490     Записывает в csp.bQueryBeforeStart значение cs->QueryBeforeStart()
1491     Объявляет — const TArray<IDashMPDElement::FXmlAttribute>& OtherAttributes = cs->GetOtherAttributes();
1492     Перебор — for(auto &Attribute : OtherAttributes)
1494       Если (Attribute.GetName().Equals(TEXT("EpicInitialSelectionPriority")))
1496         Вызывает LexFromString(csp.CustomFirstCDNPrioritization, *Attribute.GetValue())
1497         Выходит из ближайшего цикла или switch — break;
1501     Записывает в csp.bHasContentSteering значение !csp.FirstSteeringURL.IsEmpty()
1503   Если (PlayerSessionServices->GetContentSteeringHandler()->InitialSetup(FContentSteeringHandler::EStreamingProtocol::DASH, csp))
1506     Если (!PlayerSessionServices->GetContentSteeringHandler()->NeedToObtainNewSteeringManifestNow())
1509       Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistLoadedMessage::Create(LastErrorDetail, InitialTimesync.ConnInfo.Get(), Playlist::EListType::Variant, Playlist::ELoadType::Initial, Attempts))
1510       Вызывает PrepareNextTimeSync()
1512     Иначе
1514       Вызывает TriggerContentSteeringUpdate(true)
1517   Иначе
1519     Вызывает PostError(FString::Printf(TEXT("Invalid content steering configuration")), ERRCODE_DASH_MPD_BAD_CONTENT_STEERING, UEMEDIA_ERROR_DETAIL)
1523 Иначе
1523   Если (LastErrorDetail.IsTryAgain())
1525     Вызывает EnqueueInitialXLinkRequests()
1527   Иначе
1529     Вызывает PostError(LastErrorDetail)
1532 Вызывает InitialTimesync.Reset()
```

<a id="sym-445653"></a>

## Electra::FPlaylistReaderDASH::TriggerContentSteeringUpdate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 1535 · function

```
void Electra::FPlaylistReaderDASH::TriggerContentSteeringUpdate(bool bInitial)
```

AST · строки 1535–1565

```
1537 Объявляет — auto MPDRoot = Manifest->GetMPDRoot();
1539 Объявляет — TArray<TSharedPtrTS<const FDashMPD_BaseURLType>> OutBaseURLs;
1540 Объявляет — FString URL, RequestHeader;
1541 Объявляет — FTimeValue UrlATO;
1542 Объявляет — TMediaOptionalValue<bool> bATOComplete;
1543 Вызывает DASHUrlHelpers::BuildAbsoluteElementURL(URL, UrlATO, bATOComplete, MPDRoot->GetDocumentURL(), OutBaseURLs, PlayerSessionServices->GetContentSteeringHandler()->GetBaseSteeringServerRequestURL())
1544 Объявляет — TArray<TSharedPtrTS<FDashMPD_UrlQueryInfoType>> UrlQueries;
1545 Вызывает DASHUrlHelpers::GetAllHierarchyUrlQueries(UrlQueries, MPDRoot, DASHUrlHelpers::EUrlQueryRequestType::Steering, false)
1546 Записывает в LastErrorDetail значение DASHUrlHelpers::ApplyUrlQueries(PlayerSessionServices, MPDRoot->GetDocumentURL(), URL, RequestHeader, UrlQueries)
1547 Записывает в URL значение PlayerSessionServices->GetContentSteeringHandler()->GetFinalSteeringServerRequestURL(URL)
1548 Если (LastErrorDetail.IsOK())
1550   Объявляет — TSharedPtrTS<FMPDLoadRequestDASH> SteeringLoadRequest = MakeSharedTS<FMPDLoadRequestDASH>();
1551   Записывает в SteeringLoadRequest->LoadType значение FMPDLoadRequestDASH::ELoadType::Steering
1552   Записывает в SteeringLoadRequest->Url.URL значение URL
1553   Если (RequestHeader.Len())
1555     Вызывает SteeringLoadRequest->Headers.Emplace(HTTP::FHTTPHeader(DASH::HTTPHeaderOptionName, RequestHeader))
1557   Вызывает SteeringLoadRequest->CompleteCallback.BindThreadSafeSP(AsShared(), bInitial ? &FPlaylistReaderDASH::ContentSteeringDownloadCompleted : &FPlaylistReaderDASH::ContentSteeringUpdateDownloadCompleted)
1558   Вызывает EnqueueResourceRequest(MoveTemp(SteeringLoadRequest))
1559   Вызывает PlayerSessionServices->GetContentSteeringHandler()->SetSteeringServerRequestIsPending()
1561 Иначе
1563   Вызывает PostError(LastErrorDetail)
```

<a id="sym-445654"></a>

## Electra::FPlaylistReaderDASH::ManifestUpdateDownloadCompleted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 1568 · function

```
void Electra::FPlaylistReaderDASH::ManifestUpdateDownloadCompleted(FResourceLoadRequestPtr Request,bool bSuccess)
```

AST · строки 1568–1708

```
1570 Записывает в bIsMPDUpdateInProgress значение false
1572 Если (bSuccess || (Request->GetConnectionInfo() && Request->GetConnectionInfo()->StatusInfo.HTTPStatus == 410))
1574   Если (!Request->Request.IsValid() || !Request->Request->GetResponseBuffer().IsValid())
1576     Завершает вызов без значения
1579   Объявляет — const HTTP::FConnectionInfo* ConnInfo = Request->GetConnectionInfo();
1580   Если (!ConnInfo)
1582     Завершает вызов без значения
1584   Объявляет — FString ETag;
1585   Объявляет — FString EffectiveURL;
1586   Объявляет — TArray<FElectraHTTPStreamHeader> Headers;
1587   Объявляет — FTimeValue FetchTime;
1588   Записывает в EffectiveURL значение ConnInfo->EffectiveURL
1590   Записывает в FetchTime значение PlayerSessionServices->GetSynchronizedUTCTime()->GetTime()
1591   Цикл — for(int32 i=0; i<ConnInfo->ResponseHeaders.Num(); ++i)
1593     Вызывает Headers.Add(ConnInfo->ResponseHeaders[i])
1594     Если (ConnInfo->ResponseHeaders[i].Header.Equals(TEXT("ETag"), ESearchCase::IgnoreCase))
1596       Записывает в ETag значение ConnInfo->ResponseHeaders[i].Value
1597       Выходит из ближайшего цикла или switch — break;
1600   Записывает в MostRecentMPDUpdateTime значение FetchTime
1603   Если (ConnInfo->StatusInfo.HTTPStatus == 304)
1606     Вызывает Manifest->GetMPDRoot()->SetFetchTime(FetchTime)
1609     Объявляет — FTimeValue mup = Manifest->GetMinimumUpdatePeriod();
1610     Если (mup.IsValid() && mup > FTimeValue::GetZero())
1612       Вызывает RequestsLock.Lock()
1613       Записывает в NextMPDUpdateTime значение MostRecentMPDUpdateTime + mup
1614       Вызывает RequestsLock.Unlock()
1618   Иначе
1618     Если (ConnInfo->StatusInfo.HTTPStatus == 410)
1620       Вызывает PlayerSessionServices->SetPlaybackEnd(FetchTime, IPlayerSessionServices::EPlayEndReason::EndAll, nullptr)
1621       Вызывает Manifest->GetMPDRoot()->SetFetchTime(FetchTime)
1622       Вызывает Manifest->EndPresentationAt(FetchTime, FString())
1624     Иначе
1626       Объявляет — const int32 Attempt = Request->Attempt;
1627       Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistDownloadMessage::Create(ConnInfo, Playlist::EListType::Main, Playlist::ELoadType::Update, Attempt))
1629       Объявляет — FString XML;
1630       Записывает в LastErrorDetail значение GetXMLResponseString(XML, Request)
1631       Если (LastErrorDetail.IsOK())
1633         Объявляет — TSharedPtrTS<FManifestDASHInternal> NewManifest;
1634         Записывает в LastErrorDetail значение Builder->BuildFromMPD(NewManifest, XML.GetCharArray().GetData(), EffectiveURL, ETag, Headers)
1635         Если (LastErrorDetail.IsOK() || LastErrorDetail.IsTryAgain())
1641           Вызывает NewManifest->GetMPDRoot()->SetAvailabilityStartTime(Manifest->GetMPDRoot()->GetAvailabilityStartTime())
1644           Если (NewManifest.IsValid())
1646             Вызывает NewManifest->SetURLFragmentComponents(Manifest->GetURLFragmentComponents())
1650           Записывает в Manifest значение NewManifest
1652           Вызывает PlayerManifest->UpdateInternalManifest(Manifest)
1654           Если (Manifest.IsValid())
1656             Вызывает Manifest->GetMPDRoot()->SetFetchTime(FetchTime)
1657             Записывает в MostRecentMPDUpdateTime значение FetchTime
1661           Объявляет — FTimeValue mup = Manifest.IsValid() ? Manifest->GetMinimumUpdatePeriod() : FTimeValue::GetInvalid();
1662           Если (mup.IsValid() && mup > FTimeValue::GetZero())
1664             Если (mup.GetAsMilliseconds() < 1000)
1666               Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("MPD@minimumUpdatePeriod is set to a really small value of %lld msec. This could be a performance issue."), (long long int)mup.GetAsMilliseconds()))
1668             Вызывает RequestsLock.Lock()
1669             Записывает в NextMPDUpdateTime значение MostRecentMPDUpdateTime + mup
1670             Вызывает RequestsLock.Unlock()
1673           Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistLoadedMessage::Create(!LastErrorDetail.IsTryAgain() ? LastErrorDetail : FErrorDetail(), ConnInfo, Playlist::EListType::Main, Playlist::ELoadType::Update, Attempt))
1674           Если (LastErrorDetail.IsOK())
1677             Объявляет — Metrics::FSegmentDownloadStats s;
1678             Записывает в s.SegmentType значение Metrics::ESegmentType::PlaylistElement
1679             Записывает в s.URL значение Request->Url
1680             Записывает в s.SteeringID значение Request->SteeringID
1681             Вызывает PlayerSessionServices->GetContentSteeringHandler()->FinishedDownloadRequestOn(s, FContentSteeringHandler::FStreamParams())
1684           Иначе
1684             Если (LastErrorDetail.IsTryAgain())
1686               Вызывает EnqueueInitialXLinkRequests()
1688             Иначе
1690               Вызывает PostError(LastErrorDetail)
1693         Иначе
1695           Вызывает PostError(LastErrorDetail)
1698       Иначе
1700         Вызывает PostError(LastErrorDetail)
1704 Иначе
1706   Вызывает PostError(FString::Printf(TEXT("Failed to download MPD \"%s\" (%s)"), *Request->Url.URL, *Request->GetErrorDetail()), ERRCODE_DASH_MPD_DOWNLOAD_FAILED, UEMEDIA_ERROR_READ_ERROR)
```

<a id="sym-445655"></a>

## Electra::FPlaylistReaderDASH::InitialMPDXLinkElementDownloadCompleted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 1711 · function

```
void Electra::FPlaylistReaderDASH::InitialMPDXLinkElementDownloadCompleted(FResourceLoadRequestPtr Request,bool bSuccess)
```

AST · строки 1711–1740

```
1714 Объявляет — TSharedPtrTS<FManifestDASHInternal> ForManifest = Request->OwningManifest.Pin();
1715 Если (ForManifest.IsValid())
1717   Объявляет — FString XML;
1718   Записывает в LastErrorDetail значение GetXMLResponseString(XML, Request)
1719   Записывает в LastErrorDetail значение ForManifest->ResolveInitialRemoteElementRequest(Request, MoveTemp(XML), bSuccess)
1722   Если (LastErrorDetail.IsOK())
1724     Записывает в LastErrorDetail значение ForManifest->BuildAfterInitialRemoteElementDownload()
1726     Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistLoadedMessage::Create(LastErrorDetail, nullptr, Playlist::EListType::Variant, Playlist::ELoadType::Initial, Request->Attempt))
1727     Вызывает PrepareNextTimeSync()
1729   Иначе
1729     Если (LastErrorDetail.IsTryAgain())
1731       Вызывает LastErrorDetail.Clear()
1733     Иначе
1735       Вызывает LastErrorDetail.SetMessage(FString::Printf(TEXT("Failed to process initial xlink:onLoad entities (%s)"), *LastErrorDetail.GetMessage()))
1736       Вызывает PostError(LastErrorDetail)
1739 Вызывает InitialTimesync.Reset()
```

<a id="sym-445656"></a>

## Electra::FPlaylistReaderDASH::ContentSteeringUpdate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 1743 · function

```
void Electra::FPlaylistReaderDASH::ContentSteeringUpdate(bool bInitial,FResourceLoadRequestPtr Request,bool bSuccess)
```

AST · строки 1743–1765

```
1745 Объявляет — HTTP::FConnectionInfo ci;
1746 Если (TSharedPtrTS<FHTTPResourceRequest> Req = Request->Request)
1748   Если (Req->GetConnectionInfo())
1750     Записывает в ci значение *Req->GetConnectionInfo()
1753 Объявляет — FString Response;
1754 Если (bSuccess)
1756   Вызывает GetResponseString(Response, Request)
1758 Вызывает PlayerSessionServices->GetContentSteeringHandler()->UpdateWithSteeringServerResponse(Response, ci.StatusInfo.HTTPStatus, ci.ResponseHeaders)
1759 Если (bInitial)
1762   Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistLoadedMessage::Create(LastErrorDetail, &ci, Playlist::EListType::Variant, Playlist::ELoadType::Initial, 0))
1763   Вызывает PrepareNextTimeSync()
```

<a id="sym-445657"></a>

## Electra::FPlaylistReaderDASH::ContentSteeringUpdateDownloadCompleted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 1766 · function

```
void Electra::FPlaylistReaderDASH::ContentSteeringUpdateDownloadCompleted(FResourceLoadRequestPtr Request,bool bSuccess)
```

Передаёт управление ContentSteeringUpdate с аргументами false, Request, bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 1766–1769

```
1768 Вызывает ContentSteeringUpdate(false, Request, bSuccess)
```

<a id="sym-445658"></a>

## Electra::FPlaylistReaderDASH::ContentSteeringDownloadCompleted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 1770 · function

```
void Electra::FPlaylistReaderDASH::ContentSteeringDownloadCompleted(FResourceLoadRequestPtr Request,bool bSuccess)
```

Передаёт управление ContentSteeringUpdate с аргументами true, Request, bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 1770–1773

```
1772 Вызывает ContentSteeringUpdate(true, Request, bSuccess)
```

<a id="sym-445659"></a>

## Electra::FPlaylistReaderDASH::Timesync_httphead_Completed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 1776 · function

```
void Electra::FPlaylistReaderDASH::Timesync_httphead_Completed(FResourceLoadRequestPtr Request,bool bSuccess)
```

AST · строки 1776–1803

```
1778 Если (bSuccess)
1780   Объявляет — const HTTP::FConnectionInfo* ConnInfo = Request->GetConnectionInfo();
1781   Если (ConnInfo)
1783     Цикл — for(int32 i=0; i<ConnInfo->ResponseHeaders.Num(); ++i)
1785       Если (ConnInfo->ResponseHeaders[i].Header.Equals(TEXT("Date"), ESearchCase::IgnoreCase))
1788         Объявляет — FTimeValue DateFromHeader;
1789         Объявляет — bool bDateParsedOk = RFC7231::ParseDateTime(DateFromHeader, ConnInfo->ResponseHeaders[i].Value);
1790         Если (bDateParsedOk && DateFromHeader.IsValid())
1792           Вызывает PlayerSessionServices->GetSynchronizedUTCTime()->SetTime(DateFromHeader)
1794         Выходит из ближайшего цикла или switch — break;
1800 Вызывает AttemptedTimesyncDescriptors.Empty()
1801 Записывает в bTimeSyncInProgress значение false
1802 Вызывает FinishManifestBuildingAfterTimesync(bSuccess)
```

<a id="sym-445660"></a>

## Electra::FPlaylistReaderDASH::Timesync_httpxsdate_Completed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 1805 · function

```
void Electra::FPlaylistReaderDASH::Timesync_httpxsdate_Completed(FResourceLoadRequestPtr Request,bool bSuccess)
```

AST · строки 1805–1832

```
1807 Если (bSuccess)
1809   Объявляет — FString Response;
1810   Если (GetResponseString(Response, Request).IsOK())
1812     Объявляет — FTimeValue NewTime;
1816     Если (ISO8601::ParseDateTime(NewTime, Response))
1818       Вызывает PlayerSessionServices->GetSynchronizedUTCTime()->SetTime(NewTime)
1822     Иначе
1822       Если (UnixEpoch::ParseFloatString(NewTime, Response))
1824         Вызывает PlayerSessionServices->GetSynchronizedUTCTime()->SetTime(NewTime)
1829 Вызывает AttemptedTimesyncDescriptors.Empty()
1830 Записывает в bTimeSyncInProgress значение false
1831 Вызывает FinishManifestBuildingAfterTimesync(bSuccess)
```

<a id="sym-445661"></a>

## Electra::FPlaylistReaderDASH::Timesync_httpiso_Completed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 1834 · function

```
void Electra::FPlaylistReaderDASH::Timesync_httpiso_Completed(FResourceLoadRequestPtr Request,bool bSuccess)
```

AST · строки 1834–1858

```
1836 Если (bSuccess)
1838   Объявляет — FString Response;
1839   Если (GetResponseString(Response, Request).IsOK())
1841     Объявляет — FTimeValue NewTime;
1842     Если (ISO8601::ParseDateTime(NewTime, Response))
1844       Вызывает PlayerSessionServices->GetSynchronizedUTCTime()->SetTime(NewTime)
1848     Иначе
1848       Если (UnixEpoch::ParseFloatString(NewTime, Response))
1850         Вызывает PlayerSessionServices->GetSynchronizedUTCTime()->SetTime(NewTime)
1855 Вызывает AttemptedTimesyncDescriptors.Empty()
1856 Записывает в bTimeSyncInProgress значение false
1857 Вызывает FinishManifestBuildingAfterTimesync(bSuccess)
```

<a id="sym-445662"></a>

## Electra::FPlaylistReaderDASH::OnMediaPlayerEventReceived

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 1860 · function

```
void Electra::FPlaylistReaderDASH::OnMediaPlayerEventReceived(TSharedPtrTS<IAdaptiveStreamingPlayerAEMSEvent> InEvent,IAdaptiveStreamingPlayerAEMSReceiver::EDispatchMode InDispatchMode)
```

AST · строки 1860–1930

```
1862 Если (InEvent->GetSchemeIdUri().Equals(DASH::Schemes::ManifestEvents::Scheme_urn_mpeg_dash_event_2012))
1865   Объявляет — const DASH::FPlayerEvent* DASHEvent = static_cast<const DASH::FPlayerEvent*>(InEvent.Get());
1866   Объявляет — FString EventPeriodId = DASHEvent->GetPeriodID();
1869   Если (InEvent->GetOrigin() == IAdaptiveStreamingPlayerAEMSEvent::EOrigin::EventStream)
1876     Если (InEvent->GetValue().Equals(TEXT("1")))
1879       Объявляет — TSharedPtrTS<FMPDUpdateRequest> Request = MakeSharedTS<FMPDUpdateRequest>();
1880       Записывает в Request->Type значение IPlaylistReaderDASH::EMPDRequestType::EventMessage
1881       Записывает в Request->PeriodId значение EventPeriodId
1882       Объявляет — FScopeLock lock(&RequestsLock);
1883       Вызывает UpdateRequested.Emplace(MoveTemp(Request))
1886   Иначе
1886     Если (InEvent->GetOrigin() == IAdaptiveStreamingPlayerAEMSEvent::EOrigin::InbandEventStream)
1889       Объявляет — TSharedPtrTS<FMPDUpdateRequest> Request = MakeSharedTS<FMPDUpdateRequest>();
1890       Записывает в Request->Type значение IPlaylistReaderDASH::EMPDRequestType::EventMessage
1891       Записывает в Request->PeriodId значение EventPeriodId
1892       Записывает в Request->ValidUntil значение InEvent->GetPresentationTime()
1893       Записывает в Request->NewDuration значение InEvent->GetDuration()
1894       Объявляет — int32 NULPos = INDEX_NONE;
1895       Если (InEvent->GetMessageData().Num() && InEvent->GetMessageData().Find(0, NULPos))
1897         Записывает в Request->PublishTime значение StringHelpers::ArrayToString(TArray<uint8>(InEvent->GetMessageData().GetData(), NULPos))
1898         Объявляет — FString NewMPD;
1899         Если (InEvent->GetValue().Equals(TEXT("3")))
1901           Записывает в Request->NewMPD значение StringHelpers::ArrayToString(TArray<uint8>(InEvent->GetMessageData().GetData() + NULPos + 1, InEvent->GetMessageData().Num() - NULPos - 1))
1904       Объявляет — FScopeLock lock(&RequestsLock);
1905       Вызывает UpdateRequested.Emplace(MoveTemp(Request))
1908 Иначе
1908   Если (InEvent->GetSchemeIdUri().Equals(DASH::Schemes::ManifestEvents::Scheme_urn_mpeg_dash_event_callback_2015))
1910     Объявляет — FString URL = StringHelpers::ArrayToString(InEvent->GetMessageData());
1911     Если (!URL.IsEmpty())
1913       Объявляет — TSharedPtrTS<FMPDLoadRequestDASH> CallbackRequest;
1914       Записывает в CallbackRequest значение MakeSharedTS<FMPDLoadRequestDASH>()
1915       Записывает в CallbackRequest->LoadType значение FMPDLoadRequestDASH::ELoadType::Callback
1916       Записывает в CallbackRequest->Url.URL значение URL
1917       Вызывает CallbackRequest->CompleteCallback.BindThreadSafeSP(AsShared(), &FPlaylistReaderDASH::Callback_Completed)
1918       Вызывает EnqueueResourceRequest(MoveTemp(CallbackRequest))
1921   Иначе
1921     Если (InEvent->GetSchemeIdUri().Equals(DASH::Schemes::ManifestEvents::Scheme_urn_mpeg_dash_event_ttfn_2016))
1923       Если (Manifest.IsValid())
1926         Вызывает PlayerSessionServices->SetPlaybackEnd(InEvent->GetPresentationTime(), IPlayerSessionServices::EPlayEndReason::EndAll, nullptr)
1927         Вызывает Manifest->EndPresentationAt(InEvent->GetPresentationTime(), FString())
```

<a id="sym-445663"></a>

## Electra::FPlaylistReaderDASH::Callback_Completed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.cpp, строка 1932 · function

```
void Electra::FPlaylistReaderDASH::Callback_Completed(FResourceLoadRequestPtr Request,bool bSuccess)
```

AST · строки 1932–1935

```
1933 Пустое тело функции.
```

<a id="sym-445664"></a>

## Electra::IPlaylistReaderDASH::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.h, строка 21 · prototype

```
TSharedPtrTS<IPlaylistReader> Electra::IPlaylistReaderDASH::Create(IPlayerSessionServices * PlayerSessionServices)
```

[Разбор связанной реализации](symbols-0446.md#sym-445616)

<a id="sym-445665"></a>

## Electra::IPlaylistReaderDASH::~IPlaylistReaderDASH

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.h, строка 23 · prototype

```
Electra::IPlaylistReaderDASH::~IPlaylistReaderDASH()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-445666"></a>

## Electra::IPlaylistReaderDASH::LoadAndParse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.h, строка 31 · prototype

```
void Electra::IPlaylistReaderDASH::LoadAndParse(const FString & InURL,const Playlist::FReplayEventParams & InReplayEventParams)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-445667"></a>

## Electra::IPlaylistReaderDASH::GetURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.h, строка 38 · prototype

```
FString Electra::IPlaylistReaderDASH::GetURL() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-445668"></a>

## Electra::IPlaylistReaderDASH::AddElementLoadRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.h, строка 45 · prototype

```
void Electra::IPlaylistReaderDASH::AddElementLoadRequests(const TArray<TWeakPtrTS<FMPDLoadRequestDASH>> & RemoteElementLoadRequests)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-445669"></a>

## Electra::IPlaylistReaderDASH::RequestMPDUpdate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.h, строка 56 · prototype

```
void Electra::IPlaylistReaderDASH::RequestMPDUpdate(EMPDRequestType InRequestType)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-445670"></a>

## Electra::IPlaylistReaderDASH::RequestClockResync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.h, строка 61 · prototype

```
void Electra::IPlaylistReaderDASH::RequestClockResync()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-445671"></a>

## Electra::IPlaylistReaderDASH::GetCurrentMPD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.h, строка 66 · prototype

```
TSharedPtrTS<FManifestDASHInternal> Electra::IPlaylistReaderDASH::GetCurrentMPD()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-445672"></a>

## Electra::IPlaylistReaderDASH::SetStreamInbandEventUsage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH.h, строка 71 · prototype

```
void Electra::IPlaylistReaderDASH::SetStreamInbandEventUsage(EStreamType InStreamType,bool bUsesInbandDASHEvents)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-445673"></a>

## Electra::FMPDLoadRequestDASH::DECLARE_DELEGATE_TwoParams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 27 · prototype

```
Electra::FMPDLoadRequestDASH::DECLARE_DELEGATE_TwoParams(FOnRequestCompleted,TSharedPtrTS<FMPDLoadRequestDASH>,bool)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestCompleted,TSharedPtrTS<FMPDLoadRequestDASH>,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-445674"></a>

## Electra::FMPDLoadRequestDASH::GetRequestTypeName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 47 · function

```
const TCHAR * const Electra::FMPDLoadRequestDASH::GetRequestTypeName() const
```

AST · строки 47–67

```
49 Выбор ветви — switch(LoadType)
51   Ветка ELoadType::MPD
51     Возвращает TEXT("MPD")
52   Ветка ELoadType::MPDUpdate
52     Возвращает TEXT("MPD update")
53   Ветка ELoadType::XLink_Period
53     Возвращает TEXT("remote Period")
54   Ветка ELoadType::XLink_AdaptationSet
54     Возвращает TEXT("remote AdaptationSet")
55   Ветка ELoadType::XLink_EventStream
55     Возвращает TEXT("remote EventStream")
56   Ветка ELoadType::XLink_SegmentList
56     Возвращает TEXT("remote SegmentList")
57   Ветка ELoadType::XLink_URLQuery
57     Возвращает TEXT("remote URLQueryParam")
58   Ветка ELoadType::XLink_InitializationSet
58     Возвращает TEXT("remote InitializationSet")
59   Ветка ELoadType::Callback
59     Возвращает TEXT("Callback")
60   Ветка ELoadType::Segment
60     Возвращает TEXT("Segment")
61   Ветка ELoadType::IndexSegment
61     Возвращает TEXT("IndexSegment")
62   Ветка ELoadType::InitSegment
62     Возвращает TEXT("InitSegment")
63   Ветка ELoadType::TimeSync
63     Возвращает TEXT("Time sync")
64   Ветка ELoadType::Sideload
64     Возвращает TEXT("Sideload")
65   Ветка default
65     Возвращает TEXT("<unknown>")
```

<a id="sym-445675"></a>

## Electra::FMPDLoadRequestDASH::GetLoadType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 69 · function

```
ELoadType Electra::FMPDLoadRequestDASH::GetLoadType() const
```

AST · строки 69–72

```
71 Возвращает LoadType
```

<a id="sym-445676"></a>

## Electra::FMPDLoadRequestDASH::FMPDLoadRequestDASH

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 74 · function

```
Electra::FMPDLoadRequestDASH::FMPDLoadRequestDASH()
```

AST · строки 74–74

```
74 Инициализирует — : LoadType(ELoadType::MPD)
74 Пустое тело функции.
```

<a id="sym-445677"></a>

## Electra::FMPDLoadRequestDASH::GetConnectionInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 104 · function

```
const HTTP::FConnectionInfo * Electra::FMPDLoadRequestDASH::GetConnectionInfo() const
```

AST · строки 104–107

```
106 Возвращает Request.IsValid() ? Request->GetConnectionInfo() : nullptr
```

<a id="sym-445678"></a>

## Electra::FMPDLoadRequestDASH::GetErrorDetail

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 108 · function

```
FString Electra::FMPDLoadRequestDASH::GetErrorDetail() const
```

AST · строки 108–111

```
110 Возвращает GetConnectionInfo() ? GetConnectionInfo()->StatusInfo.ErrorDetail.GetMessage() : FString()
```

<a id="sym-445679"></a>

## Electra::DASHUrlHelpers::GetAllCandidateBaseURLs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 129 · prototype

```
bool Electra::DASHUrlHelpers::GetAllCandidateBaseURLs(TArray<FDASHMediaURL> & OutCandidateURLs,TSharedPtrTS<const IDashMPDElement> StartingAt,const FDASHMediaURL & InMPDUrl,bool bIsDVBDash)
```

[Разбор связанной реализации](symbols-0445.md#sym-444914)

<a id="sym-445680"></a>

## Electra::DASHUrlHelpers::IsAbsoluteURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 131 · prototype

```
bool Electra::DASHUrlHelpers::IsAbsoluteURL(const FString & URL)
```

[Разбор связанной реализации](symbols-0445.md#sym-444909)

<a id="sym-445681"></a>

## Electra::DASHUrlHelpers::GetAllHierarchyBaseURLs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 132 · prototype

```
void Electra::DASHUrlHelpers::GetAllHierarchyBaseURLs(IPlayerSessionServices * InPlayerSessionServices,TArray<TSharedPtrTS<const FDashMPD_BaseURLType>> & OutBaseURLs,TSharedPtrTS<const IDashMPDElement> StartingAt)
```

[Разбор связанной реализации](symbols-0445.md#sym-444917)

<a id="sym-445682"></a>

## Electra::DASHUrlHelpers::GetAllHierarchyUrlQueries

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 143 · prototype

```
void Electra::DASHUrlHelpers::GetAllHierarchyUrlQueries(TArray<TSharedPtrTS<FDashMPD_UrlQueryInfoType>> & OutUrlQueries,TSharedPtrTS<const IDashMPDElement> StartingAt,EUrlQueryRequestType ForRequestType,bool bInclude2014)
```

[Разбор связанной реализации](symbols-0445.md#sym-444918)

<a id="sym-445683"></a>

## Electra::DASHUrlHelpers::ApplyUrlQueries

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 144 · prototype

```
FErrorDetail Electra::DASHUrlHelpers::ApplyUrlQueries(IPlayerSessionServices * PlayerSessionServices,const FString & InMPDUrl,FString & InOutURL,FString & OutRequestHeader,const TArray<TSharedPtrTS<FDashMPD_UrlQueryInfoType>> & UrlQueries)
```

[Разбор связанной реализации](symbols-0445.md#sym-444921)

<a id="sym-445684"></a>

## Electra::DASHUrlHelpers::BuildAbsoluteElementURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 145 · prototype

```
bool Electra::DASHUrlHelpers::BuildAbsoluteElementURL(FString & OutURL,FTimeValue & ATO,TMediaOptionalValue<bool> & bATOComplete,const FString & DocumentURL,const TArray<TSharedPtrTS<const FDashMPD_BaseURLType>> & BaseURLs,const FString & ElementURL)
```

[Разбор связанной реализации](symbols-0445.md#sym-444924)

<a id="sym-445685"></a>

## Electra::DASHUrlHelpers::ApplyAnnexEByteRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 146 · prototype

```
FString Electra::DASHUrlHelpers::ApplyAnnexEByteRange(FString InURL,FString InRange,const TArray<TSharedPtrTS<const FDashMPD_BaseURLType>> & OutBaseURLs)
```

[Разбор связанной реализации](symbols-0445.md#sym-444926)

<a id="sym-445686"></a>

## Electra::DASHUrlHelpers::ApplyAnnexEByteRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 147 · prototype

```
FString Electra::DASHUrlHelpers::ApplyAnnexEByteRange(FString InURL,FString InRange,FString InByteRangeParam)
```

[Разбор связанной реализации](symbols-0445.md#sym-444925)

<a id="sym-445687"></a>

## Electra::FManifestDASHInternal::FRepresentation::FRepresentation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 187 · prototype

```
Electra::FManifestDASHInternal::FRepresentation::FRepresentation()
```

Явное объявление · строки 187–187

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-445688"></a>

## Electra::FManifestDASHInternal::FRepresentation::~FRepresentation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 188 · prototype

```
Electra::FManifestDASHInternal::FRepresentation::~FRepresentation()
```

Явное объявление · строки 188–188

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-445689"></a>

## Electra::FManifestDASHInternal::FRepresentation::FindSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 199 · prototype

```
ESearchResult Electra::FManifestDASHInternal::FRepresentation::FindSegment(IPlayerSessionServices * PlayerSessionServices,FSegmentInformationCommon & OutSegmentInfo,TArray<TWeakPtrTS<FMPDLoadRequestDASH>> & OutRemoteElementLoadRequests,const FSegmentSearchOption & InSearchOptions)
```

[Разбор связанной реализации](symbols-0446.md#sym-445114)

<a id="sym-445690"></a>

## Electra::FManifestDASHInternal::FRepresentation::GetAverageSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 201 · prototype

```
void Electra::FManifestDASHInternal::FRepresentation::GetAverageSegmentDuration(FTimeValue & OutAverageSegmentDuration,const TSharedPtrTS<IPlaybackAssetAdaptationSet> & AdaptationSet)
```

[Разбор связанной реализации](symbols-0446.md#sym-445120)

<a id="sym-445691"></a>

## Electra::FManifestDASHInternal::FRepresentation::GetSelectionPriority

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 203 · function

```
int32 Electra::FManifestDASHInternal::FRepresentation::GetSelectionPriority() const
```

AST · строки 203–203

```
203 Возвращает SelectionPriority
```

<a id="sym-445692"></a>

## Electra::FManifestDASHInternal::FRepresentation::IsSideloadedSubtitle

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 205 · function

```
bool Electra::FManifestDASHInternal::FRepresentation::IsSideloadedSubtitle() const
```

AST · строки 205–205

```
205 Возвращает bIsSideloadedSubtitle
```

<a id="sym-445693"></a>

## Electra::FManifestDASHInternal::FRepresentation::GetUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 210 · function

```
FString Electra::FManifestDASHInternal::FRepresentation::GetUniqueIdentifier() const
```

AST · строки 210–213

```
212 Возвращает ID
```

<a id="sym-445694"></a>

## Electra::FManifestDASHInternal::FRepresentation::GetCodecInformation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 214 · function

```
const FStreamCodecInformation & Electra::FManifestDASHInternal::FRepresentation::GetCodecInformation() const
```

Границы Ctags · строки 214–217

```
216 Возвращает CodecInfo
```

<a id="sym-445695"></a>

## Electra::FManifestDASHInternal::FRepresentation::GetBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 218 · function

```
int32 Electra::FManifestDASHInternal::FRepresentation::GetBitrate() const
```

AST · строки 218–221

```
220 Возвращает Bitrate
```

<a id="sym-445696"></a>

## Electra::FManifestDASHInternal::FRepresentation::GetQualityIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 222 · function

```
int32 Electra::FManifestDASHInternal::FRepresentation::GetQualityIndex() const
```

AST · строки 222–225

```
224 Возвращает QualityIndex
```

<a id="sym-445697"></a>

## Electra::FManifestDASHInternal::FRepresentation::CanBePlayed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 226 · function

```
bool Electra::FManifestDASHInternal::FRepresentation::CanBePlayed() const
```

AST · строки 226–229

```
228 Возвращает bIsEnabled && bIsUsable
```

<a id="sym-445698"></a>

## Electra::FManifestDASHInternal::FRepresentation::GetStreamContainerType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 237 · function

```
EStreamContainerType Electra::FManifestDASHInternal::FRepresentation::GetStreamContainerType() const
```

AST · строки 237–240

```
239 Возвращает StreamContainerType
```

<a id="sym-445699"></a>

## Electra::FManifestDASHInternal::FRepresentation::PrepareSegmentIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 243 · prototype

```
ESearchResult Electra::FManifestDASHInternal::FRepresentation::PrepareSegmentIndex(IPlayerSessionServices * PlayerSessionServices,const TArray<TSharedPtrTS<FDashMPD_SegmentBaseType>> & SegmentBase,TArray<TWeakPtrTS<FMPDLoadRequestDASH>> & OutRemoteElementLoadRequests,const FSegmentSearchOption & InSearchOptions)
```

[Разбор связанной реализации](symbols-0446.md#sym-445105)

<a id="sym-445700"></a>

## Electra::FManifestDASHInternal::FRepresentation::FindSegment_Base_MP4

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 245 · prototype

```
ESearchResult Electra::FManifestDASHInternal::FRepresentation::FindSegment_Base_MP4(IPlayerSessionServices * PlayerSessionServices,FSegmentInformationCommon & OutSegmentInfo,TArray<TWeakPtrTS<FMPDLoadRequestDASH>> & OutRemoteElementLoadRequests,const FSegmentSearchOption & InSearchOptions,const TSharedPtrTS<FDashMPD_RepresentationType> & MPDRepresentation,const TArray<TSharedPtrTS<FDashMPD_SegmentBaseType>> & SegmentBase)
```

[Разбор связанной реализации](symbols-0446.md#sym-445115)

<a id="sym-445701"></a>

## Electra::FManifestDASHInternal::FRepresentation::FindSegment_Base_MKV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 246 · prototype

```
ESearchResult Electra::FManifestDASHInternal::FRepresentation::FindSegment_Base_MKV(IPlayerSessionServices * PlayerSessionServices,FSegmentInformationCommon & OutSegmentInfo,TArray<TWeakPtrTS<FMPDLoadRequestDASH>> & OutRemoteElementLoadRequests,const FSegmentSearchOption & InSearchOptions,const TSharedPtrTS<FDashMPD_RepresentationType> & MPDRepresentation,const TArray<TSharedPtrTS<FDashMPD_SegmentBaseType>> & SegmentBase)
```

[Разбор связанной реализации](symbols-0446.md#sym-445116)

<a id="sym-445702"></a>

## Electra::FManifestDASHInternal::FRepresentation::FindSegment_Template

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 247 · prototype

```
ESearchResult Electra::FManifestDASHInternal::FRepresentation::FindSegment_Template(IPlayerSessionServices * PlayerSessionServices,FSegmentInformationCommon & OutSegmentInfo,TArray<TWeakPtrTS<FMPDLoadRequestDASH>> & OutRemoteElementLoadRequests,const FSegmentSearchOption & InSearchOptions,const TSharedPtrTS<FDashMPD_RepresentationType> & MPDRepresentation,const TArray<TSharedPtrTS<FDashMPD_SegmentTemplateType>> & SegmentTemplate)
```

[Разбор связанной реализации](symbols-0446.md#sym-445117)

<a id="sym-445703"></a>

## Electra::FManifestDASHInternal::FRepresentation::FindSegment_Timeline

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 248 · prototype

```
ESearchResult Electra::FManifestDASHInternal::FRepresentation::FindSegment_Timeline(IPlayerSessionServices * PlayerSessionServices,FSegmentInformationCommon & OutSegmentInfo,TArray<TWeakPtrTS<FMPDLoadRequestDASH>> & OutRemoteElementLoadRequests,const FSegmentSearchOption & InSearchOptions,const TSharedPtrTS<FDashMPD_RepresentationType> & MPDRepresentation,const TArray<TSharedPtrTS<FDashMPD_SegmentTemplateType>> & SegmentTemplate,const TSharedPtrTS<FDashMPD_SegmentTimelineType> & SegmentTimeline)
```

[Разбор связанной реализации](symbols-0446.md#sym-445118)

<a id="sym-445704"></a>

## Electra::FManifestDASHInternal::FRepresentation::SetupSideloadedFile

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 249 · prototype

```
ESearchResult Electra::FManifestDASHInternal::FRepresentation::SetupSideloadedFile(IPlayerSessionServices * PlayerSessionServices,FSegmentInformationCommon & OutSegmentInfo,const FSegmentSearchOption & InSearchOptions,const TSharedPtrTS<FDashMPD_RepresentationType> & MPDRepresentation)
```

[Разбор связанной реализации](symbols-0446.md#sym-445119)

<a id="sym-445705"></a>

## Electra::FManifestDASHInternal::FRepresentation::PrepareSteeringCandidates

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 251 · prototype

```
void Electra::FManifestDASHInternal::FRepresentation::PrepareSteeringCandidates(TArray<FContentSteeringHandler::FCandidateURL> & OutSteeringCandidates,IPlayerSessionServices * InPlayerSessionServices,const FString & InDocumentURL,const TArray<DASHUrlHelpers::FDASHMediaURL> & InCandidateURLs,const TArray<TSharedPtrTS<FDashMPD_UrlQueryInfoType>> & InUrlQueries,const FString & InTemplateURL)
```

[Разбор связанной реализации](symbols-0446.md#sym-445106)

<a id="sym-445706"></a>

## Electra::FManifestDASHInternal::FRepresentation::PrepareDownloadURLs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 252 · prototype

```
bool Electra::FManifestDASHInternal::FRepresentation::PrepareDownloadURLs(IPlayerSessionServices * PlayerSessionServices,FSegmentInformationCommon & InOutSegmentInfo,const TArray<TSharedPtrTS<FDashMPD_SegmentBaseType>> & SegmentBase)
```

[Разбор связанной реализации](symbols-0446.md#sym-445107)

<a id="sym-445707"></a>

## Electra::FManifestDASHInternal::FRepresentation::PrepareDownloadURLs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 253 · prototype

```
bool Electra::FManifestDASHInternal::FRepresentation::PrepareDownloadURLs(IPlayerSessionServices * PlayerSessionServices,FSegmentInformationCommon & InOutSegmentInfo,const TArray<TSharedPtrTS<FDashMPD_SegmentTemplateType>> & SegmentTemplate)
```

[Разбор связанной реализации](symbols-0446.md#sym-445108)

<a id="sym-445708"></a>

## Electra::FManifestDASHInternal::FRepresentation::ApplyTemplateStrings

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 254 · prototype

```
FString Electra::FManifestDASHInternal::FRepresentation::ApplyTemplateStrings(FString TemplateURL,int64 InNumber,int64 InTime,int64 InSubIndex)
```

[Разбор связанной реализации](symbols-0446.md#sym-445109)

<a id="sym-445709"></a>

## Electra::FManifestDASHInternal::FRepresentation::CollectInbandEventStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 255 · prototype

```
void Electra::FManifestDASHInternal::FRepresentation::CollectInbandEventStreams(IPlayerSessionServices * PlayerSessionServices,FSegmentInformationCommon & InOutSegmentInfo)
```

[Разбор связанной реализации](symbols-0446.md#sym-445112)

<a id="sym-445710"></a>

## Electra::FManifestDASHInternal::FRepresentation::SetupProducerReferenceTimeInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 256 · prototype

```
void Electra::FManifestDASHInternal::FRepresentation::SetupProducerReferenceTimeInfo(IPlayerSessionServices * PlayerSessionServices,FSegmentInformationCommon & InOutSegmentInfo)
```

[Разбор связанной реализации](symbols-0446.md#sym-445113)

<a id="sym-445711"></a>

## Electra::FManifestDASHInternal::FRepresentation::SegmentIndexDownloadComplete

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 258 · prototype

```
void Electra::FManifestDASHInternal::FRepresentation::SegmentIndexDownloadComplete(TSharedPtrTS<FMPDLoadRequestDASH> Request,bool bSuccess)
```

[Разбор связанной реализации](symbols-0446.md#sym-445121)

<a id="sym-445712"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::FAdaptationSet

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 294 · prototype

```
Electra::FManifestDASHInternal::FAdaptationSet::FAdaptationSet()
```

Явное объявление · строки 294–294

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-445713"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::~FAdaptationSet

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 295 · prototype

```
Electra::FManifestDASHInternal::FAdaptationSet::~FAdaptationSet()
```

Явное объявление · строки 295–295

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-445714"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetCodec

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 297 · function

```
const FStreamCodecInformation & Electra::FManifestDASHInternal::FAdaptationSet::GetCodec() const
```

Границы Ctags · строки 297–297

```
297 Возвращает Codec
```

<a id="sym-445715"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetRepresentations

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 298 · function

```
const TArray<TSharedPtrTS<FRepresentation>> & Electra::FManifestDASHInternal::FAdaptationSet::GetRepresentations() const
```

Границы Ctags · строки 298–298

```
298 Возвращает Representations
```

<a id="sym-445716"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetRoles

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 299 · function

```
const TArray<FString> & Electra::FManifestDASHInternal::FAdaptationSet::GetRoles() const
```

Границы Ctags · строки 299–299

```
299 Возвращает Roles
```

<a id="sym-445717"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetAccessibilities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 300 · function

```
const TArray<FString> & Electra::FManifestDASHInternal::FAdaptationSet::GetAccessibilities() const
```

Границы Ctags · строки 300–300

```
300 Возвращает Accessibilities
```

<a id="sym-445718"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetPAR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 301 · function

```
const FTimeFraction & Electra::FManifestDASHInternal::FAdaptationSet::GetPAR() const
```

Границы Ctags · строки 301–301

```
301 Возвращает PAR
```

<a id="sym-445719"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetMaxBandwidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 302 · function

```
int32 Electra::FManifestDASHInternal::FAdaptationSet::GetMaxBandwidth() const
```

AST · строки 302–302

```
302 Возвращает MaxBandwidth
```

<a id="sym-445720"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetSelectionPriority

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 303 · function

```
int32 Electra::FManifestDASHInternal::FAdaptationSet::GetSelectionPriority() const
```

AST · строки 303–303

```
303 Возвращает SelectionPriority
```

<a id="sym-445721"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetIsUsable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 304 · function

```
bool Electra::FManifestDASHInternal::FAdaptationSet::GetIsUsable() const
```

AST · строки 304–304

```
304 Возвращает bIsUsable
```

<a id="sym-445722"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetIsInSwitchGroup

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 305 · function

```
bool Electra::FManifestDASHInternal::FAdaptationSet::GetIsInSwitchGroup() const
```

AST · строки 305–305

```
305 Возвращает bIsInSwitchGroup
```

<a id="sym-445723"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetIsSwitchGroup

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 306 · function

```
bool Electra::FManifestDASHInternal::FAdaptationSet::GetIsSwitchGroup() const
```

AST · строки 306–306

```
306 Возвращает bIsSwitchGroup
```

<a id="sym-445724"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetLabels

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 307 · function

```
const TArray<FLabelElement> & Electra::FManifestDASHInternal::FAdaptationSet::GetLabels() const
```

Границы Ctags · строки 307–307

```
307 Возвращает Labels
```

<a id="sym-445725"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetRepresentationByUniqueID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 309 · function

```
TSharedPtrTS<FRepresentation> Electra::FManifestDASHInternal::FAdaptationSet::GetRepresentationByUniqueID(const FString & UniqueIdentifier) const
```

AST · строки 309–319

```
311 Цикл — for(int32 i=0; i<Representations.Num(); ++i)
313   Если (Representations[i]->GetUniqueIdentifier().Equals(UniqueIdentifier))
315     Возвращает Representations[i]
318 Возвращает nullptr
```

<a id="sym-445726"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::MapRoleAccessibilityToHTML5

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 322 · function

```
void Electra::FManifestDASHInternal::FAdaptationSet::MapRoleAccessibilityToHTML5(FTrackMetadata & InOutMetadata,EStreamType StreamType) const
```

AST · строки 322–428

```
328 Объявляет — auto IsCEAService = [this]() -> bool { for(auto &Acc : Accessibilities) { if (Acc.StartsWith(TEXT("608:")) || Acc.StartsWith(TEXT("708:"))) { return true; } } return false; };
341 Объявляет — bool bMain = Roles.Contains(TEXT("main"));
342 Объявляет — bool bAlternate = Roles.Contains(TEXT("alternate"));
343 Объявляет — bool bSupplementary = Roles.Contains(TEXT("supplementary"));
344 Объявляет — bool bCommentary = Roles.Contains(TEXT("commentary"));
345 Объявляет — bool bDub = Roles.Contains(TEXT("dub"));
346 Объявляет — bool bEmergency = Roles.Contains(TEXT("emergency"));
347 Объявляет — bool bCaption = Roles.Contains(TEXT("caption"));
348 Объявляет — bool bSubtitle = Roles.Contains(TEXT("subtitle"));
349 Объявляет — bool bSign = Roles.Contains(TEXT("sign"));
350 Объявляет — bool bDescription = Roles.Contains(TEXT("description"));
351 Объявляет — bool bIsCEAService = IsCEAService();
352 Если (StreamType == EStreamType::Video || StreamType == EStreamType::Audio)
366   Если (bMain && !(bCaption || bSubtitle || bDub))
368     Записывает в InOutMetadata.Kind значение TEXT("main")
370   Иначе
370     Если (bMain && bDescription)
372       Записывает в InOutMetadata.Kind значение TEXT("main-desc")
374     Иначе
374       Если (bAlternate && !(bMain || bCommentary || bDub))
376         Записывает в InOutMetadata.Kind значение TEXT("alternative")
378       Иначе
378         Если (bSubtitle && bMain)
380           Записывает в InOutMetadata.Kind значение TEXT("subtitles")
382         Иначе
382           Если (bCaption && bMain)
384             Записывает в InOutMetadata.Kind значение TEXT("captions")
386           Иначе
386             Если (bDescription && bSupplementary)
388               Записывает в InOutMetadata.Kind значение TEXT("descriptions")
390             Иначе
390               Если (bDub && bMain)
392                 Записывает в InOutMetadata.Kind значение TEXT("translation")
394               Иначе
394                 Если (bCommentary && !bMain)
396                   Записывает в InOutMetadata.Kind значение TEXT("commentary")
399 Иначе
399   Если (StreamType == EStreamType::Subtitle)
407     Если (bIsCEAService || bCaption)
409       Записывает в InOutMetadata.Kind значение TEXT("captions")
411     Иначе
411       Если (bSubtitle)
413         Записывает в InOutMetadata.Kind значение TEXT("subtitles")
415       Иначе
417         Записывает в InOutMetadata.Kind значение TEXT("metadata")
420     Если (bIsCEAService)
423       Вызывает check(!"need to add ID and language handling")
424       Записывает в InOutMetadata.ID значение TEXT("CC1")
425       Вызывает BCP47::ParseRFC5646Tag(InOutMetadata.LanguageTagRFC5646, FString(TEXT("en")))
```

<a id="sym-445727"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::MapRoleAccessibilityToHTML5::__anonb3ded4e00102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 329 · function

```
bool Electra::FManifestDASHInternal::FAdaptationSet::MapRoleAccessibilityToHTML5::__anonb3ded4e00102()
```

Лямбда AST · строки 329–338

```
328 Захват лямбды — [this]
330 Перебор — for(auto &Acc : Accessibilities)
332   Если (Acc.StartsWith(TEXT("608:")) || Acc.StartsWith(TEXT("708:")))
334     Возвращает true
337 Возвращает false
```

<a id="sym-445728"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 431 · function

```
void Electra::FManifestDASHInternal::FAdaptationSet::GetMetaData(FTrackMetadata & OutMetadata,EStreamType StreamType) const
```

AST · строки 431–455

```
433 Записывает в OutMetadata.ID значение GetUniqueIdentifier()
434 Записывает в OutMetadata.LanguageTagRFC5646 значение GetLanguageTag()
435 Записывает в OutMetadata.HighestBandwidth значение GetMaxBandwidth()
436 Записывает в OutMetadata.HighestBandwidthCodec значение GetCodec()
437 Если (Labels.Num())
440   Записывает в OutMetadata.Label значение Labels[0].LabelText
443 Вызывает MapRoleAccessibilityToHTML5(OutMetadata, StreamType)
444 Объявляет — const TArray<TSharedPtrTS<FRepresentation>>& Reprs = GetRepresentations();
445 Цикл — for(int32 j=0; j<Reprs.Num(); ++j)
447   Если (Reprs[j]->CanBePlayed())
449     Объявляет — FStreamMetadata sd;
450     Записывает в sd.Bandwidth значение Reprs[j]->GetBitrate()
451     Записывает в sd.CodecInformation значение Reprs[j]->GetCodecInformation()
452     Вызывает OutMetadata.StreamDetails.Emplace(MoveTemp(sd))
```

<a id="sym-445729"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetMimeType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 464 · function

```
FString Electra::FManifestDASHInternal::FAdaptationSet::GetMimeType()
```

AST · строки 464–468

```
466 Объявляет — TSharedPtrTS<FDashMPD_AdaptationSetType> MPDAdaptationSet = AdaptationSet.Pin();
467 Возвращает MPDAdaptationSet.IsValid() ? MPDAdaptationSet->GetMimeType() : FString()
```

<a id="sym-445730"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetMimeTypeWithCodecs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 469 · function

```
FString Electra::FManifestDASHInternal::FAdaptationSet::GetMimeTypeWithCodecs()
```

AST · строки 469–477

```
471 Объявляет — TSharedPtrTS<FDashMPD_AdaptationSetType> MPDAdaptationSet = AdaptationSet.Pin();
472 Если (MPDAdaptationSet.IsValid())
474   Возвращает FString::Printf(TEXT("%s; codecs=\"%s\""), *MPDAdaptationSet->GetMimeType(), *GetListOfCodecs())
476 Возвращает FString()
```

<a id="sym-445731"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetPossibleContentProtections

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 478 · function

```
const TArray<FContentProtection> & Electra::FManifestDASHInternal::FAdaptationSet::GetPossibleContentProtections() const
```

Границы Ctags · строки 478–478

```
478 Возвращает PossibleContentProtections
```

<a id="sym-445732"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetCommonEncryptionScheme

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 479 · function

```
const FString & Electra::FManifestDASHInternal::FAdaptationSet::GetCommonEncryptionScheme() const
```

Границы Ctags · строки 479–479

```
479 Возвращает CommonEncryptionScheme
```

<a id="sym-445733"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetDefaultKID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 480 · function

```
const FString & Electra::FManifestDASHInternal::FAdaptationSet::GetDefaultKID() const
```

Границы Ctags · строки 480–480

```
480 Возвращает DefaultKID
```

<a id="sym-445734"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetSwitchToSetIDs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 482 · function

```
const TArray<FString> & Electra::FManifestDASHInternal::FAdaptationSet::GetSwitchToSetIDs() const
```

Границы Ctags · строки 482–482

```
482 Возвращает SwitchToSetIDs
```

<a id="sym-445735"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetSwitchedFromSetIDs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 483 · function

```
const TArray<FString> & Electra::FManifestDASHInternal::FAdaptationSet::GetSwitchedFromSetIDs() const
```

Границы Ctags · строки 483–483

```
483 Возвращает SwitchedFromSetIDs
```

<a id="sym-445736"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 488 · function

```
FString Electra::FManifestDASHInternal::FAdaptationSet::GetUniqueIdentifier() const
```

AST · строки 488–491

```
490 Возвращает FString::Printf(TEXT("%d"), UniqueSequentialSetIndex)
```

<a id="sym-445737"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetListOfCodecs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 492 · function

```
FString Electra::FManifestDASHInternal::FAdaptationSet::GetListOfCodecs() const
```

Возвращает результат Codec.GetCodecSpecifierRFC6381 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–495

```
494 Возвращает Codec.GetCodecSpecifierRFC6381()
```

<a id="sym-445738"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetLanguageTag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 496 · function

```
const BCP47::FLanguageTag & Electra::FManifestDASHInternal::FAdaptationSet::GetLanguageTag() const
```

Границы Ctags · строки 496–499

```
498 Возвращает LanguageTag
```

<a id="sym-445739"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetNumberOfRepresentations

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 500 · function

```
int32 Electra::FManifestDASHInternal::FAdaptationSet::GetNumberOfRepresentations() const
```

Возвращает результат Representations.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–503

```
502 Возвращает Representations.Num()
```

<a id="sym-445740"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::IsLowLatencyEnabled

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 504 · function

```
bool Electra::FManifestDASHInternal::FAdaptationSet::IsLowLatencyEnabled() const
```

Возвращает результат bAvailableAsLowLatency.GetWithDefault с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает bAvailableAsLowLatency.GetWithDefault(false)
```

<a id="sym-445741"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetRepresentationByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 508 · function

```
TSharedPtrTS<IPlaybackAssetRepresentation> Electra::FManifestDASHInternal::FAdaptationSet::GetRepresentationByIndex(int32 RepresentationIndex) const
```

AST · строки 508–515

```
510 Если (RepresentationIndex < Representations.Num())
512   Возвращает Representations[RepresentationIndex]
514 Возвращает nullptr
```

<a id="sym-445742"></a>

## Electra::FManifestDASHInternal::FAdaptationSet::GetRepresentationByUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 516 · function

```
TSharedPtrTS<IPlaybackAssetRepresentation> Electra::FManifestDASHInternal::FAdaptationSet::GetRepresentationByUniqueIdentifier(const FString & UniqueIdentifier) const
```

Возвращает результат GetRepresentationByUniqueID с аргументами UniqueIdentifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–519

```
518 Возвращает GetRepresentationByUniqueID(UniqueIdentifier)
```

<a id="sym-445743"></a>

## Electra::FManifestDASHInternal::FPeriod::FPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 553 · prototype

```
Electra::FManifestDASHInternal::FPeriod::FPeriod()
```

Явное объявление · строки 553–553

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-445744"></a>

## Electra::FManifestDASHInternal::FPeriod::~FPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 554 · prototype

```
Electra::FManifestDASHInternal::FPeriod::~FPeriod()
```

Явное объявление · строки 554–554

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-445745"></a>

## Electra::FManifestDASHInternal::FPeriod::GetHasBeenPrepared

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 556 · function

```
bool Electra::FManifestDASHInternal::FPeriod::GetHasBeenPrepared() const
```

AST · строки 556–559

```
558 Возвращает bHasBeenPrepared
```

<a id="sym-445746"></a>

## Electra::FManifestDASHInternal::FPeriod::SetHasBeenPrepared

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 560 · function

```
void Electra::FManifestDASHInternal::FPeriod::SetHasBeenPrepared(bool bPrepared)
```

Выполняет присваивание bHasBeenPrepared из bPrepared. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 560–563

```
562 Записывает в bHasBeenPrepared значение bPrepared
```

<a id="sym-445747"></a>

## Electra::FManifestDASHInternal::FPeriod::GetHasFollowingPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 565 · function

```
bool Electra::FManifestDASHInternal::FPeriod::GetHasFollowingPeriod() const
```

AST · строки 565–568

```
567 Возвращает bHasFollowingPeriod
```

<a id="sym-445748"></a>

## Electra::FManifestDASHInternal::FPeriod::SetHasFollowingPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 569 · function

```
void Electra::FManifestDASHInternal::FPeriod::SetHasFollowingPeriod(bool bInHasFollowing)
```

Выполняет присваивание bHasFollowingPeriod из bInHasFollowing. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 569–572

```
571 Записывает в bHasFollowingPeriod значение bInHasFollowing
```

<a id="sym-445749"></a>

## Electra::FManifestDASHInternal::FPeriod::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 574 · function

```
const FString & Electra::FManifestDASHInternal::FPeriod::GetID() const
```

Границы Ctags · строки 574–574

```
574 Возвращает ID
```

<a id="sym-445750"></a>

## Electra::FManifestDASHInternal::FPeriod::GetStart

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 575 · function

```
const FTimeValue & Electra::FManifestDASHInternal::FPeriod::GetStart() const
```

Границы Ctags · строки 575–575

```
575 Возвращает Start
```

<a id="sym-445751"></a>

## Electra::FManifestDASHInternal::FPeriod::GetEnd

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 576 · function

```
const FTimeValue & Electra::FManifestDASHInternal::FPeriod::GetEnd() const
```

Границы Ctags · строки 576–576

```
576 Возвращает End
```

<a id="sym-445752"></a>

## Electra::FManifestDASHInternal::FPeriod::GetIsEarlyPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 577 · function

```
bool Electra::FManifestDASHInternal::FPeriod::GetIsEarlyPeriod() const
```

AST · строки 577–577

```
577 Возвращает bIsEarlyPeriod
```

<a id="sym-445753"></a>

## Electra::FManifestDASHInternal::FPeriod::GetAdaptationSets

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 578 · function

```
const TArray<TSharedPtrTS<FAdaptationSet>> & Electra::FManifestDASHInternal::FPeriod::GetAdaptationSets() const
```

Границы Ctags · строки 578–578

```
578 Возвращает AdaptationSets
```

<a id="sym-445754"></a>

## Electra::FManifestDASHInternal::FPeriod::GetAdaptationSetByUniqueID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 580 · function

```
TSharedPtrTS<FAdaptationSet> Electra::FManifestDASHInternal::FPeriod::GetAdaptationSetByUniqueID(const FString & UniqueID) const
```

AST · строки 580–590

```
582 Цикл — for(int32 i=0; i<AdaptationSets.Num(); ++i)
584   Если (AdaptationSets[i]->GetUniqueIdentifier().Equals(UniqueID))
586     Возвращает AdaptationSets[i]
589 Возвращает nullptr
```

<a id="sym-445755"></a>

## Electra::FManifestDASHInternal::FPeriod::GetAdaptationSetByMPDID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 592 · function

```
TSharedPtrTS<FAdaptationSet> Electra::FManifestDASHInternal::FPeriod::GetAdaptationSetByMPDID(const FString & MPDID) const
```

AST · строки 592–603

```
594 Цикл — for(int32 i=0; i<AdaptationSets.Num(); ++i)
596   Объявляет — TSharedPtrTS<FDashMPD_AdaptationSetType> MPDAdaptationSet = AdaptationSets[i]->AdaptationSet.Pin();
597   Если (MPDAdaptationSet.IsValid() && MPDAdaptationSet->GetID_AsStr().Equals(MPDID))
599     Возвращает AdaptationSets[i]
602 Возвращает nullptr
```

<a id="sym-445756"></a>

## Electra::FManifestDASHInternal::FPeriod::EndPresentationAt

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 606 · function

```
void Electra::FManifestDASHInternal::FPeriod::EndPresentationAt(const FTimeValue & EndsAt)
```

AST · строки 606–619

```
608 Объявляет — FTimeValue NewDur = EndsAt - Start;
609 Если (NewDur >= FTimeValue::GetZero())
611   Записывает в Duration значение NewDur
612   Записывает в End значение Start + NewDur
613   Объявляет — TSharedPtrTS<FDashMPD_PeriodType> MPDPeriod = Period.Pin();
614   Если (MPDPeriod.IsValid())
616     Вызывает MPDPeriod->SetDuration(NewDur)
```

<a id="sym-445757"></a>

## Electra::FManifestDASHInternal::FPeriod::GetMPDPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 632 · function

```
TSharedPtrTS<FDashMPD_PeriodType> Electra::FManifestDASHInternal::FPeriod::GetMPDPeriod()
```

Возвращает результат Period.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 632–632

```
632 Возвращает Period.Pin()
```

<a id="sym-445758"></a>

## Electra::FManifestDASHInternal::FPeriod::GetTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 637 · function

```
FTimeRange Electra::FManifestDASHInternal::FPeriod::GetTimeRange() const
```

Возвращает результат FTimeRange с аргументами {StartAST, EndAST}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 637–641

```
640 Возвращает FTimeRange({StartAST, EndAST})
```

<a id="sym-445759"></a>

## Electra::FManifestDASHInternal::FPeriod::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 642 · function

```
FTimeValue Electra::FManifestDASHInternal::FPeriod::GetDuration() const
```

AST · строки 642–645

```
644 Возвращает Duration
```

<a id="sym-445760"></a>

## Electra::FManifestDASHInternal::FPeriod::GetAssetIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 646 · function

```
FString Electra::FManifestDASHInternal::FPeriod::GetAssetIdentifier() const
```

AST · строки 646–650

```
648 Объявляет — TSharedPtrTS<FDashMPD_PeriodType> MPDPeriod = Period.Pin();
649 Возвращает MPDPeriod.IsValid() && MPDPeriod->GetAssetIdentifier().IsValid() ? MPDPeriod->GetAssetIdentifier()->GetValue() : FString()
```

<a id="sym-445761"></a>

## Electra::FManifestDASHInternal::FPeriod::GetUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 651 · function

```
FString Electra::FManifestDASHInternal::FPeriod::GetUniqueIdentifier() const
```

AST · строки 651–654

```
653 Возвращает ID
```

<a id="sym-445762"></a>

## Electra::FManifestDASHInternal::FPeriod::GetNumberOfAdaptationSets

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 655 · function

```
int32 Electra::FManifestDASHInternal::FPeriod::GetNumberOfAdaptationSets(EStreamType OfStreamType) const
```

AST · строки 655–666

```
657 Объявляет — int32 Num=0;
658 Цикл — for(int32 i=0; i<AdaptationSets.Num(); ++i)
660   Если (AdaptationSets[i]->GetCodec().GetStreamType() == OfStreamType)
662     Операция — ++Num
665 Возвращает Num
```

<a id="sym-445763"></a>

## Electra::FManifestDASHInternal::FPeriod::GetAdaptationSetByTypeAndIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 667 · function

```
TSharedPtrTS<IPlaybackAssetAdaptationSet> Electra::FManifestDASHInternal::FPeriod::GetAdaptationSetByTypeAndIndex(EStreamType OfStreamType,int32 AdaptationSetIndex) const
```

AST · строки 667–681

```
669 Объявляет — int32 Num=0;
670 Цикл — for(int32 i=0; i<AdaptationSets.Num(); ++i)
672   Если (AdaptationSets[i]->GetCodec().GetStreamType() == OfStreamType)
674     Если (Num++ == AdaptationSetIndex)
676       Возвращает AdaptationSets[i]
680 Возвращает nullptr
```

<a id="sym-445764"></a>

## Electra::FManifestDASHInternal::FPeriod::GetMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 683 · function

```
void Electra::FManifestDASHInternal::FPeriod::GetMetaData(TArray<FTrackMetadata> & OutMetadata,EStreamType OfStreamType) const
```

AST · строки 683–696

```
685 Цикл — for(int32 i=0, iMax=GetNumberOfAdaptationSets(OfStreamType); i<iMax; ++i)
687   Объявляет — TSharedPtrTS<IPlaybackAssetAdaptationSet> AdaptationSet = GetAdaptationSetByTypeAndIndex(OfStreamType, i);
688   Объявляет — const FAdaptationSet* Adapt = static_cast<const FAdaptationSet*>(AdaptationSet.Get());
689   Если (Adapt && Adapt->GetIsUsable() && !Adapt->GetIsInSwitchGroup())
691     Объявляет — FTrackMetadata tm;
692     Вызывает Adapt->GetMetaData(tm, OfStreamType)
693     Вызывает OutMetadata.Emplace(MoveTemp(tm))
```

<a id="sym-445765"></a>

## Electra::FManifestDASHInternal::FPeriod::UpdateRunningMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 698 · function

```
void Electra::FManifestDASHInternal::FPeriod::UpdateRunningMetaData(const FString & InKindOfValue,const FVariant & InNewValue)
```

AST · строки 698–699

```
699 Пустое тело функции.
```

<a id="sym-445766"></a>

## Electra::FManifestDASHInternal::Build

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 716 · prototype

```
FErrorDetail Electra::FManifestDASHInternal::Build(IPlayerSessionServices * InPlayerSessionServices,TSharedPtr<FDashMPD_MPDType,ESPMode::ThreadSafe> InMPDRoot,TArray<TWeakPtrTS<IDashMPDElement>> InXLinkElements)
```

[Разбор связанной реализации](symbols-0445.md#sym-444938)

<a id="sym-445767"></a>

## Electra::FManifestDASHInternal::BuildAfterInitialRemoteElementDownload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 718 · prototype

```
FErrorDetail Electra::FManifestDASHInternal::BuildAfterInitialRemoteElementDownload()
```

[Разбор связанной реализации](symbols-0445.md#sym-444939)

<a id="sym-445768"></a>

## Electra::FManifestDASHInternal::GetRemoteElementLoadRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 720 · function

```
void Electra::FManifestDASHInternal::GetRemoteElementLoadRequests(TArray<TWeakPtrTS<FMPDLoadRequestDASH>> & OutRemoteElementLoadRequests)
```

Выполняет присваивание OutRemoteElementLoadRequests из PendingRemoteElementLoadRequests. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 720–723

```
722 Записывает в OutRemoteElementLoadRequests значение PendingRemoteElementLoadRequests
```

<a id="sym-445769"></a>

## Electra::FManifestDASHInternal::ResolveInitialRemoteElementRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 725 · prototype

```
FErrorDetail Electra::FManifestDASHInternal::ResolveInitialRemoteElementRequest(TSharedPtrTS<FMPDLoadRequestDASH> RequestResponse,FString XMLResponse,bool bSuccess)
```

[Разбор связанной реализации](symbols-0445.md#sym-444949)

<a id="sym-445770"></a>

## Electra::FManifestDASHInternal::GetPresentationType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 727 · function

```
EPresentationType Electra::FManifestDASHInternal::GetPresentationType() const
```

AST · строки 727–730

```
729 Возвращает PresentationType
```

<a id="sym-445771"></a>

## Electra::FManifestDASHInternal::IsEpicEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 732 · function

```
bool Electra::FManifestDASHInternal::IsEpicEvent() const
```

Результат определяет оператор != для левого операнда EpicEventType и правого операнда EEpicEventType::None.

AST · строки 732–735

```
734 Возвращает EpicEventType != EEpicEventType::None
```

<a id="sym-445772"></a>

## Electra::FManifestDASHInternal::IsDynamicEpicEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 737 · function

```
bool Electra::FManifestDASHInternal::IsDynamicEpicEvent() const
```

Результат определяет оператор == для левого операнда EpicEventType и правого операнда EEpicEventType::Dynamic.

AST · строки 737–740

```
739 Возвращает EpicEventType == EEpicEventType::Dynamic
```

<a id="sym-445773"></a>

## Electra::FManifestDASHInternal::GetPeriods

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 742 · function

```
const TArray<TSharedPtrTS<FPeriod>> & Electra::FManifestDASHInternal::GetPeriods() const
```

Границы Ctags · строки 742–745

```
744 Возвращает Periods
```

<a id="sym-445774"></a>

## Electra::FManifestDASHInternal::GetPeriodByUniqueID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 747 · function

```
TSharedPtrTS<FManifestDASHInternal::FPeriod> Electra::FManifestDASHInternal::GetPeriodByUniqueID(const FString & InUniqueID) const
```

AST · строки 747–757

```
749 Цикл — for(int32 i=0, iMax=Periods.Num(); i<iMax; ++i)
751   Если (Periods[i]->GetUniqueIdentifier().Equals(InUniqueID))
753     Возвращает Periods[i]
756 Возвращает nullptr
```

<a id="sym-445775"></a>

## Electra::FManifestDASHInternal::HasFollowingRegularPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 759 · function

```
bool Electra::FManifestDASHInternal::HasFollowingRegularPeriod(TSharedPtrTS<FPeriod> InPeriod) const
```

AST · строки 759–774

```
761 Цикл — for(int32 i=0, iMax=Periods.Num(); i<iMax; ++i)
763   Если (Periods[i] == InPeriod)
766     Если (i+1 < iMax && !Periods[i+1]->GetIsEarlyPeriod())
768       Возвращает true
770     Возвращает false
773 Возвращает false
```

<a id="sym-445776"></a>

## Electra::FManifestDASHInternal::GetMPDRoot

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 776 · function

```
TSharedPtrTS<const FDashMPD_MPDType> Electra::FManifestDASHInternal::GetMPDRoot() const
```

AST · строки 776–779

```
778 Возвращает MPDRoot
```

<a id="sym-445777"></a>

## Electra::FManifestDASHInternal::GetMPDRoot

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 781 · function

```
TSharedPtrTS<FDashMPD_MPDType> Electra::FManifestDASHInternal::GetMPDRoot()
```

AST · строки 781–784

```
783 Возвращает MPDRoot
```

<a id="sym-445778"></a>

## Electra::FManifestDASHInternal::PreparePeriodAdaptationSets

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 786 · prototype

```
void Electra::FManifestDASHInternal::PreparePeriodAdaptationSets(TSharedPtrTS<FPeriod> InPeriod,bool bRequestXlink)
```

[Разбор связанной реализации](symbols-0445.md#sym-444942)

<a id="sym-445779"></a>

## Electra::FManifestDASHInternal::SendEventsFromAllPeriodEventStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 788 · prototype

```
void Electra::FManifestDASHInternal::SendEventsFromAllPeriodEventStreams(TSharedPtrTS<FPeriod> InPeriod)
```

[Разбор связанной реализации](symbols-0445.md#sym-444948)

<a id="sym-445780"></a>

## Electra::FManifestDASHInternal::GetURLFragmentComponents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 790 · function

```
const TArray<FURL_RFC3986::FQueryParam> & Electra::FManifestDASHInternal::GetURLFragmentComponents() const
```

Границы Ctags · строки 790–793

```
792 Возвращает URLFragmentComponents
```

<a id="sym-445781"></a>

## Electra::FManifestDASHInternal::SetURLFragmentComponents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 795 · function

```
void Electra::FManifestDASHInternal::SetURLFragmentComponents(TArray<FURL_RFC3986::FQueryParam> InURLFragmentComponents)
```

AST · строки 795–798

```
797 Записывает в URLFragmentComponents значение MoveTemp(InURLFragmentComponents)
```

<a id="sym-445782"></a>

## Electra::FManifestDASHInternal::GetURLFragmentComponents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 800 · function

```
const TArray<FURL_RFC3986::FQueryParam> & Electra::FManifestDASHInternal::GetURLFragmentComponents()
```

Границы Ctags · строки 800–803

```
802 Возвращает URLFragmentComponents
```

<a id="sym-445783"></a>

## Electra::FManifestDASHInternal::SetReplayEventParams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 805 · function

```
void Electra::FManifestDASHInternal::SetReplayEventParams(const Playlist::FReplayEventParams & InEventReplayParams)
```

Выполняет присваивание ReplayEventParams из InEventReplayParams. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 805–808

```
807 Записывает в ReplayEventParams значение InEventReplayParams
```

<a id="sym-445784"></a>

## Electra::FManifestDASHInternal::GetReplayEventParams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 810 · function

```
const Playlist::FReplayEventParams & Electra::FManifestDASHInternal::GetReplayEventParams()
```

Границы Ctags · строки 810–813

```
812 Возвращает ReplayEventParams
```

<a id="sym-445785"></a>

## Electra::FManifestDASHInternal::InjectEpicTimingSources

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 815 · prototype

```
void Electra::FManifestDASHInternal::InjectEpicTimingSources()
```

[Разбор связанной реализации](symbols-0445.md#sym-444935)

<a id="sym-445786"></a>

## Electra::FManifestDASHInternal::TransformIntoEpicEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 816 · prototype

```
void Electra::FManifestDASHInternal::TransformIntoEpicEvent()
```

[Разбор связанной реализации](symbols-0445.md#sym-444936)

<a id="sym-445787"></a>

## Electra::FManifestDASHInternal::PrepareEpicEventForLooping

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 817 · prototype

```
void Electra::FManifestDASHInternal::PrepareEpicEventForLooping(int32 InNumLoopsToAdd)
```

[Разбор связанной реализации](symbols-0445.md#sym-444937)

<a id="sym-445788"></a>

## Electra::FManifestDASHInternal::ELECTRA_IMPL_DEFAULT_ERROR_METHODS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 819 · prototype

```
Electra::FManifestDASHInternal::ELECTRA_IMPL_DEFAULT_ERROR_METHODS(DASHManifest)
```

[Одноимённые определения макроса](macros.md#macro-502)

<a id="sym-445789"></a>

## Electra::FManifestDASHInternal::GetLowLatencyDescriptor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 822 · function

```
TSharedPtrTS<const FLowLatencyDescriptor> Electra::FManifestDASHInternal::GetLowLatencyDescriptor() const
```

AST · строки 822–825

```
824 Возвращает LowLatencyDescriptor
```

<a id="sym-445790"></a>

## Electra::FManifestDASHInternal::GetProducerReferenceTimeElement

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 826 · function

```
TSharedPtrTS<FProducerReferenceTimeInfo> Electra::FManifestDASHInternal::GetProducerReferenceTimeElement(int64 InID) const
```

AST · строки 826–829

```
828 Возвращает InID >= 0 ? ProducerReferenceTimeElements.FindRef((uint32)InID) : nullptr
```

<a id="sym-445791"></a>

## Electra::FManifestDASHInternal::GetSegmentFetchDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 831 · function

```
FTimeValue Electra::FManifestDASHInternal::GetSegmentFetchDelay() const
```

AST · строки 831–834

```
833 Возвращает SegmentFetchDelay
```

<a id="sym-445792"></a>

## Electra::FManifestDASHInternal::SetSegmentFetchDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 835 · function

```
void Electra::FManifestDASHInternal::SetSegmentFetchDelay(const FTimeValue & InNewFetchDelay)
```

Выполняет присваивание SegmentFetchDelay из InNewFetchDelay. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 835–838

```
837 Записывает в SegmentFetchDelay значение InNewFetchDelay
```

<a id="sym-445793"></a>

## Electra::FManifestDASHInternal::GetAnchorTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 840 · prototype

```
FTimeValue Electra::FManifestDASHInternal::GetAnchorTime() const
```

[Разбор связанной реализации](symbols-0445.md#sym-444951)

<a id="sym-445794"></a>

## Electra::FManifestDASHInternal::GetTotalTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 841 · prototype

```
FTimeRange Electra::FManifestDASHInternal::GetTotalTimeRange() const
```

[Разбор связанной реализации](symbols-0445.md#sym-444952)

<a id="sym-445795"></a>

## Electra::FManifestDASHInternal::GetSeekableTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 842 · prototype

```
FTimeRange Electra::FManifestDASHInternal::GetSeekableTimeRange() const
```

[Разбор связанной реализации](symbols-0445.md#sym-444964)

<a id="sym-445796"></a>

## Electra::FManifestDASHInternal::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 843 · prototype

```
FTimeValue Electra::FManifestDASHInternal::GetDuration() const
```

[Разбор связанной реализации](symbols-0445.md#sym-444965)

<a id="sym-445797"></a>

## Electra::FManifestDASHInternal::PrepareDefaultStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 844 · prototype

```
void Electra::FManifestDASHInternal::PrepareDefaultStartTime()
```

[Разбор связанной реализации](symbols-0445.md#sym-444967)

<a id="sym-445798"></a>

## Electra::FManifestDASHInternal::GetDefaultStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 845 · prototype

```
FTimeValue Electra::FManifestDASHInternal::GetDefaultStartTime() const
```

[Разбор связанной реализации](symbols-0445.md#sym-444969)

<a id="sym-445799"></a>

## Electra::FManifestDASHInternal::ClearDefaultStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 846 · prototype

```
void Electra::FManifestDASHInternal::ClearDefaultStartTime()
```

[Разбор связанной реализации](symbols-0445.md#sym-444970)

<a id="sym-445800"></a>

## Electra::FManifestDASHInternal::GetDefaultEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 847 · prototype

```
FTimeValue Electra::FManifestDASHInternal::GetDefaultEndTime() const
```

[Разбор связанной реализации](symbols-0445.md#sym-444971)

<a id="sym-445801"></a>

## Electra::FManifestDASHInternal::ClearDefaultEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 848 · prototype

```
void Electra::FManifestDASHInternal::ClearDefaultEndTime()
```

[Разбор связанной реализации](symbols-0445.md#sym-444972)

<a id="sym-445802"></a>

## Electra::FManifestDASHInternal::GetPlayTimesFromURI

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 849 · prototype

```
FTimeRange Electra::FManifestDASHInternal::GetPlayTimesFromURI(IManifest::EPlaybackRangeType InRangeType) const
```

[Разбор связанной реализации](symbols-0445.md#sym-444968)

<a id="sym-445803"></a>

## Electra::FManifestDASHInternal::GetDesiredLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 850 · prototype

```
FTimeValue Electra::FManifestDASHInternal::GetDesiredLiveLatency() const
```

[Разбор связанной реализации](symbols-0445.md#sym-444953)

<a id="sym-445804"></a>

## Electra::FManifestDASHInternal::GetMPDValidityEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 852 · prototype

```
FTimeValue Electra::FManifestDASHInternal::GetMPDValidityEndTime() const
```

[Разбор связанной реализации](symbols-0445.md#sym-444963)

<a id="sym-445805"></a>

## Electra::FManifestDASHInternal::GetLastPeriodEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 853 · prototype

```
FTimeValue Electra::FManifestDASHInternal::GetLastPeriodEndTime(bool bForTimeline) const
```

[Разбор связанной реализации](symbols-0445.md#sym-444962)

<a id="sym-445806"></a>

## Electra::FManifestDASHInternal::GetMinimumUpdatePeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 854 · prototype

```
FTimeValue Electra::FManifestDASHInternal::GetMinimumUpdatePeriod() const
```

[Разбор связанной реализации](symbols-0445.md#sym-444958)

<a id="sym-445807"></a>

## Electra::FManifestDASHInternal::AreUpdatesExpected

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 855 · prototype

```
bool Electra::FManifestDASHInternal::AreUpdatesExpected() const
```

[Разбор связанной реализации](symbols-0445.md#sym-444959)

<a id="sym-445808"></a>

## Electra::FManifestDASHInternal::IsStaticType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 856 · prototype

```
bool Electra::FManifestDASHInternal::IsStaticType() const
```

[Разбор связанной реализации](symbols-0445.md#sym-444956)

<a id="sym-445809"></a>

## Electra::FManifestDASHInternal::UsesAST

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 857 · prototype

```
bool Electra::FManifestDASHInternal::UsesAST() const
```

[Разбор связанной реализации](symbols-0445.md#sym-444955)

<a id="sym-445810"></a>

## Electra::FManifestDASHInternal::HasInjectedTimingSources

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 858 · prototype

```
bool Electra::FManifestDASHInternal::HasInjectedTimingSources() const
```

[Разбор связанной реализации](symbols-0445.md#sym-444957)

<a id="sym-445811"></a>

## Electra::FManifestDASHInternal::GetAvailabilityEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 860 · prototype

```
FTimeValue Electra::FManifestDASHInternal::GetAvailabilityEndTime() const
```

[Разбор связанной реализации](symbols-0445.md#sym-444960)

<a id="sym-445812"></a>

## Electra::FManifestDASHInternal::GetTimeshiftBufferDepth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 861 · prototype

```
FTimeValue Electra::FManifestDASHInternal::GetTimeshiftBufferDepth() const
```

[Разбор связанной реализации](symbols-0445.md#sym-444961)

<a id="sym-445813"></a>

## Electra::FManifestDASHInternal::EndPresentationAt

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 863 · prototype

```
void Electra::FManifestDASHInternal::EndPresentationAt(const FTimeValue & EndsAt,const FString & InPeriod)
```

[Разбор связанной реализации](symbols-0445.md#sym-444966)

<a id="sym-445814"></a>

## Electra::FManifestDASHInternal::PrepareRemoteElementLoadRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 872 · prototype

```
FErrorDetail Electra::FManifestDASHInternal::PrepareRemoteElementLoadRequest(TArray<TWeakPtrTS<FMPDLoadRequestDASH>> & OutRemoteElementLoadRequests,TWeakPtrTS<IDashMPDElement> ElementWithXLink,int64 RequestID)
```

[Разбор связанной реализации](symbols-0445.md#sym-444934)

<a id="sym-445815"></a>

## Electra::FManifestDASHInternal::ReplaceElementWithRemoteEntities

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 874 · prototype

```
int32 Electra::FManifestDASHInternal::ReplaceElementWithRemoteEntities(TSharedPtrTS<IDashMPDElement> Element,const FDashMPD_RootEntities & NewRootEntities,int64 OldResolveID,int64 NewResolveID)
```

[Разбор связанной реализации](symbols-0445.md#sym-444950)

<a id="sym-445816"></a>

## Electra::FManifestDASHInternal::CalculateDistanceToLiveEdge

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 876 · prototype

```
FTimeValue Electra::FManifestDASHInternal::CalculateDistanceToLiveEdge() const
```

[Разбор связанной реализации](symbols-0445.md#sym-444954)

<a id="sym-445817"></a>

## Electra::FManifestDASHInternal::CanUseEncryptedAdaptation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DASH/PlaylistReaderDASH_Internal.h, строка 878 · prototype

```
bool Electra::FManifestDASHInternal::CanUseEncryptedAdaptation(const TSharedPtrTS<FAdaptationSet> & InAdaptationSet)
```

[Разбор связанной реализации](symbols-0445.md#sym-444947)

<a id="sym-445818"></a>

## Electra::__anonf61facdb0111::Get

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.cpp, строка 11 · function

```
ElectraCDM::IMediaCDM * Electra::__anonf61facdb0111::Get()
```

AST · строки 11–14

```
13 Возвращает &ElectraCDM::IMediaCDM::Get()
```

<a id="sym-445819"></a>

## Electra::FDRMManager::MakeHexStringFromArray

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.cpp, строка 18 · function

```
FString Electra::FDRMManager::MakeHexStringFromArray(const TArray<uint8> & InArray)
```

AST · строки 18–21

```
20 Возвращает FString::FromHexBlob(InArray.GetData(), InArray.Num())
```

<a id="sym-445820"></a>

## Electra::FDRMManager::MakePrintableStringFromUint32

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.cpp, строка 23 · function

```
FString Electra::FDRMManager::MakePrintableStringFromUint32(uint32 InUint32)
```

AST · строки 23–41

```
25 Объявляет — FString Out;
27 Цикл — for(uint32 i=0, Atom=InUint32; i<4; ++i, Atom<<=8)
29   Объявляет — int32 v = Atom >> 24;
30   Если ((v >= 'A' && v <= 'Z') || (v >= 'a' && v <= 'z') || (v >= '0' && v <= '9') || v == '_')
32     Вызывает Out.AppendChar(v)
34   Иначе
37     Возвращает FString::Printf(TEXT("%08x"), InUint32)
40 Возвращает Out
```

<a id="sym-445821"></a>

## Electra::FDRMManager::FDRMManager

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.cpp, строка 44 · function

```
Electra::FDRMManager::FDRMManager(IPlayerSessionServices * InPlayerSessionServices)
```

AST · строки 44–48

```
45 Инициализирует — : PlayerSessionServices(InPlayerSessionServices)
47 Записывает в Session значение Get()->CreatePlayerSessionID()
```

<a id="sym-445822"></a>

## Electra::FDRMManager::~FDRMManager

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.cpp, строка 50 · function

```
Electra::FDRMManager::~FDRMManager()
```

AST · строки 50–57

```
52 Если (Session)
54   Вызывает Get()->ReleasePlayerSessionKeys(Session)
55   Вызывает Get()->ReleasePlayerSessionID(Session)
```

<a id="sym-445823"></a>

## Electra::FDRMManager::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.cpp, строка 59 · function

```
TSharedPtrTS<FDRMManager> Electra::FDRMManager::Create(IPlayerSessionServices * InPlayerSessionServices)
```

AST · строки 59–62

```
61 Возвращает MakeSharedTS<FDRMManager>(InPlayerSessionServices)
```

<a id="sym-445824"></a>

## Electra::FDRMManager::Tick

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.cpp, строка 64 · function

```
void Electra::FDRMManager::Tick()
```

AST · строки 64–68

```
66 Объявляет — FScopeLock lock(&Lock);
67 Вызывает CompletedRequests.Empty()
```

<a id="sym-445825"></a>

## Electra::FDRMManager::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.cpp, строка 70 · function

```
void Electra::FDRMManager::Close()
```

AST · строки 70–81

```
72 Объявляет — FScopeLock lock(&Lock);
73 Вызывает PendingRequests.Empty()
74 Вызывает CompletedRequests.Empty()
75 Если (Session)
77   Вызывает Get()->ReleasePlayerSessionKeys(Session)
78   Вызывает Get()->ReleasePlayerSessionID(Session)
79   Записывает в Session значение nullptr
```

<a id="sym-445826"></a>

## Electra::FDRMManager::GetCDMCustomJSONPrefixes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.cpp, строка 84 · function

```
void Electra::FDRMManager::GetCDMCustomJSONPrefixes(const FString & InCDMScheme,const FString & InValue,FString & OutAttributePrefix,FString & OutTextPropertyName,bool & bOutNoNamespaces)
```

AST · строки 84–87

```
86 Вызывает Get()->GetCDMCustomJSONPrefixes(InCDMScheme, InValue, OutAttributePrefix, OutTextPropertyName, bOutNoNamespaces)
```

<a id="sym-445827"></a>

## Electra::FDRMManager::GetCDMCapabilitiesForScheme

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.cpp, строка 89 · function

```
TSharedPtr<ElectraCDM::IMediaCDMCapabilities,ESPMode::ThreadSafe> Electra::FDRMManager::GetCDMCapabilitiesForScheme(const FString & InCDMScheme,const FString & InValue,const FString & InAdditionalElements)
```

AST · строки 89–92

```
91 Возвращает Get()->GetCDMCapabilitiesForScheme(InCDMScheme, InValue, InAdditionalElements)
```

<a id="sym-445828"></a>

## Electra::FDRMManager::CreateDRMClient

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.cpp, строка 95 · function

```
ElectraCDM::ECDMError Electra::FDRMManager::CreateDRMClient(TSharedPtr<ElectraCDM::IMediaCDMClient,ESPMode::ThreadSafe> & OutClient,const TArray<ElectraCDM::IMediaCDM::FCDMCandidate> & InCandidates)
```

AST · строки 95–98

```
97 Возвращает Get()->CreateDRMClient(OutClient, Session, InCandidates)
```

<a id="sym-445829"></a>

## Electra::FDRMManager::OnHTTPResourceRequestComplete

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.cpp, строка 100 · function

```
void Electra::FDRMManager::OnHTTPResourceRequestComplete(TSharedPtrTS<FHTTPResourceRequest> InRequest)
```

AST · строки 100–129

```
102 Объявляет — TSharedPtrTS<FDRMAsyncRequest> DrmReq = StaticCastSharedPtr<FDRMAsyncRequest>(InRequest->GetObject());
103 Если (DrmReq.IsValid())
105   Объявляет — FScopeLock lock(&Lock);
106   Вызывает PendingRequests.Remove(DrmReq)
107   Вызывает CompletedRequests.Emplace(DrmReq)
109   Объявляет — TSharedPtr<ElectraCDM::IMediaCDMClient, ESPMode::ThreadSafe> Client = DrmReq->Client.Pin();
110   Если (Client.IsValid())
112     Объявляет — TArray<uint8> LicenseResponse;
114     Объявляет — TSharedPtrTS<FWaitableBuffer> ResponseBuffer = DrmReq->Request->GetResponseBuffer();
115     Если (ResponseBuffer.IsValid())
117       Вызывает LicenseResponse.Append((const uint8*)ResponseBuffer->GetLinearReadData(), ResponseBuffer->Num())
119     Объявляет — const HTTP::FConnectionInfo* ConnInfo = DrmReq->Request->GetConnectionInfo();
120     Объявляет — int32 HttpResponseCode = ConnInfo ? ConnInfo->StatusInfo.HTTPStatus : 500;
121     Вызывает PlayerSessionServices->SendMessageToPlayer(FLicenseKeyMessage::Create(FLicenseKeyMessage::EReason::LicenseKeyDownload, FErrorDetail(), ConnInfo))
122     Если (Client->SetLicenseKeyResponseData(DrmReq->EventId, HttpResponseCode, LicenseResponse) != ElectraCDM::ECDMError::Success)
124       Вызывает PlayerSessionServices->SendMessageToPlayer(FLicenseKeyMessage::Create(FLicenseKeyMessage::EReason::LicenseKeyData, FErrorDetail().SetError(UEMEDIA_ERROR_FORMAT_ERROR).SetFacility(Facility::EFacility::LicenseKey).SetMessage("Invalid license key"), ConnInfo))
```

<a id="sym-445830"></a>

## Electra::FDRMManager::OnCDMEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.cpp, строка 132 · function

```
void Electra::FDRMManager::OnCDMEvent(ElectraCDM::IMediaCDMEventListener::ECDMEventType InEventType,TSharedPtr<ElectraCDM::IMediaCDMClient,ESPMode::ThreadSafe> InDrmClient,void * InEventId,const TArray<uint8> & InCustomData)
```

AST · строки 132–177

```
134 Если (InEventType == ElectraCDM::IMediaCDMEventListener::ECDMEventType::KeyRequired)
136   Объявляет — FString LicenseURL, HttpMethod, MimeType;
137   Объявляет — TArray<uint8> LicenseData;
138   Объявляет — TArray<FString> Headers;
139   Объявляет — uint32 Flags = 0;
140   Вызывает InDrmClient->GetLicenseKeyURL(LicenseURL)
141   Вызывает InDrmClient->GetLicenseKeyRequestData(LicenseData, HttpMethod, Headers, Flags)
142   Если (HttpMethod.IsEmpty())
144     Записывает в HttpMethod значение TEXT("POST")
146   Если (MimeType.IsEmpty())
148     Записывает в MimeType значение TEXT("application/octet-stream")
150   Если (LicenseURL.IsEmpty() && (Flags & ElectraCDM::IMediaCDMClient::EDRMClientFlags::EDRMFlg_AllowCustomKeyStorage) == 0)
152     Вызывает PlayerSessionServices->PostError(FErrorDetail().SetFacility(Facility::EFacility::DRM).SetCode(1).SetError(UEMEDIA_ERROR_INTERNAL).SetMessage(FString::Printf(TEXT("No license URL specified to acquire DRM license from in event %d"), (int32)InEventType)))
153     Завершает вызов без значения
156   Объявляет — TSharedPtrTS<FDRMAsyncRequest> DrmReq = MakeSharedTS<FDRMAsyncRequest>();
157   Записывает в DrmReq->Event значение InEventType
158   Записывает в DrmReq->Client значение InDrmClient
159   Записывает в DrmReq->EventId значение InEventId
160   Записывает в DrmReq->CustomData значение InCustomData
161   Записывает в DrmReq->Request значение MakeSharedTS<FHTTPResourceRequest>()
162   Вызывает DrmReq->Request->URL(LicenseURL).Verb(HttpMethod).Headers(Headers).PostData(LicenseData).Object(DrmReq)
163   Вызывает DrmReq->Request->Callback().BindThreadSafeSP(AsShared(), &FDRMManager::OnHTTPResourceRequestComplete)
164   Если ((Flags & ElectraCDM::IMediaCDMClient::EDRMClientFlags::EDRMFlg_AllowCustomKeyStorage) != 0)
166     Вызывает DrmReq->Request->AllowStaticQuery(IAdaptiveStreamingPlayerResourceRequest::EPlaybackResourceType::LicenseKey)
168   Вызывает Lock.Lock()
169   Вызывает PendingRequests.Emplace(DrmReq)
170   Вызывает Lock.Unlock()
171   Вызывает DrmReq->Request->StartGet(PlayerSessionServices)
173 Иначе
175   Вызывает PlayerSessionServices->PostError(FErrorDetail().SetFacility(Facility::EFacility::DRM).SetCode(1).SetError(UEMEDIA_ERROR_INTERNAL).SetMessage(FString::Printf(TEXT("Unhandled DRM event %d"), (int32)InEventType)))
```

<a id="sym-445831"></a>

## Electra::FDRMManager::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.h, строка 19 · prototype

```
TSharedPtrTS<FDRMManager> Electra::FDRMManager::Create(IPlayerSessionServices * InPlayerSessionServices)
```

[Разбор связанной реализации](symbols-0446.md#sym-445823)

<a id="sym-445832"></a>

## Electra::FDRMManager::Tick

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.h, строка 20 · prototype

```
void Electra::FDRMManager::Tick()
```

[Разбор связанной реализации](symbols-0446.md#sym-445824)

<a id="sym-445833"></a>

## Electra::FDRMManager::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.h, строка 21 · prototype

```
void Electra::FDRMManager::Close()
```

[Разбор связанной реализации](symbols-0446.md#sym-445825)

<a id="sym-445834"></a>

## Electra::FDRMManager::FDRMManager

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.h, строка 23 · prototype

```
Electra::FDRMManager::FDRMManager(IPlayerSessionServices * InPlayerSessionServices)
```

[Разбор связанной реализации](symbols-0446.md#sym-445821)

<a id="sym-445835"></a>

## Electra::FDRMManager::~FDRMManager

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.h, строка 24 · prototype

```
Electra::FDRMManager::~FDRMManager()
```

[Разбор связанной реализации](symbols-0446.md#sym-445822)

<a id="sym-445836"></a>

## Electra::FDRMManager::GetCDMCustomJSONPrefixes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.h, строка 26 · prototype

```
void Electra::FDRMManager::GetCDMCustomJSONPrefixes(const FString & InCDMScheme,const FString & InValue,FString & OutAttributePrefix,FString & OutTextPropertyName,bool & bOutNoNamespaces)
```

[Разбор связанной реализации](symbols-0446.md#sym-445826)

<a id="sym-445837"></a>

## Electra::FDRMManager::GetCDMCapabilitiesForScheme

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.h, строка 27 · prototype

```
TSharedPtr<ElectraCDM::IMediaCDMCapabilities,ESPMode::ThreadSafe> Electra::FDRMManager::GetCDMCapabilitiesForScheme(const FString & InCDMScheme,const FString & InValue,const FString & InAdditionalElements)
```

[Разбор связанной реализации](symbols-0446.md#sym-445827)

<a id="sym-445838"></a>

## Electra::FDRMManager::CreateDRMClient

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.h, строка 29 · prototype

```
ElectraCDM::ECDMError Electra::FDRMManager::CreateDRMClient(TSharedPtr<ElectraCDM::IMediaCDMClient,ESPMode::ThreadSafe> & OutClient,const TArray<ElectraCDM::IMediaCDM::FCDMCandidate> & InCandidates)
```

[Разбор связанной реализации](symbols-0446.md#sym-445828)

<a id="sym-445839"></a>

## Electra::FDRMManager::OnCDMEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.h, строка 31 · prototype

```
void Electra::FDRMManager::OnCDMEvent(ElectraCDM::IMediaCDMEventListener::ECDMEventType InEventType,TSharedPtr<ElectraCDM::IMediaCDMClient,ESPMode::ThreadSafe> InDrmClient,void * InEventId,const TArray<uint8> & InCustomData)
```

[Разбор связанной реализации](symbols-0446.md#sym-445830)

<a id="sym-445840"></a>

## Electra::FDRMManager::MakeHexStringFromArray

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.h, строка 33 · prototype

```
FString Electra::FDRMManager::MakeHexStringFromArray(const TArray<uint8> & InArray)
```

[Разбор связанной реализации](symbols-0446.md#sym-445819)

<a id="sym-445841"></a>

## Electra::FDRMManager::MakePrintableStringFromUint32

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.h, строка 34 · prototype

```
FString Electra::FDRMManager::MakePrintableStringFromUint32(uint32 InUint32)
```

[Разбор связанной реализации](symbols-0446.md#sym-445820)

<a id="sym-445842"></a>

## Electra::FDRMManager::OnHTTPResourceRequestComplete

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/DRM/DRMManager.h, строка 47 · prototype

```
void Electra::FDRMManager::OnHTTPResourceRequestComplete(TSharedPtrTS<FHTTPResourceRequest> InRequest)
```

[Разбор связанной реализации](symbols-0446.md#sym-445829)

<a id="sym-445843"></a>

## Electra::Util::GetBaseCodec

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 29 · function

```
FString Electra::Util::GetBaseCodec(const FString & InCodec)
```

AST · строки 29–37

```
31 Объявляет — int32 DotPos;
32 Если (InCodec.FindChar(TCHAR('.'), DotPos))
34   Возвращает InCodec.Left(DotPos)
36 Возвращает InCodec
```

<a id="sym-445844"></a>

## Electra::FActiveHLSPlaylist::FInternalBuilder::FGroupPrio::FGroupPrio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 46 · function

```
Electra::FActiveHLSPlaylist::FInternalBuilder::FGroupPrio::FGroupPrio(int32 InGroupIndex,int32 InPriority)
```

AST · строки 46–48

```
47 Инициализирует — : GroupIndex(InGroupIndex), Priority(InPriority)
48 Пустое тело функции.
```

<a id="sym-445845"></a>

## Electra::FActiveHLSPlaylist::FInternalBuilder::FAudioRenditionGroup::operator ==

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 57 · function

```
bool Electra::FActiveHLSPlaylist::FInternalBuilder::FAudioRenditionGroup::operator ==(const FString & InGroupName) const
```

Возвращает результат GroupName.Equals с аргументами InGroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–58

```
58 Возвращает GroupName.Equals(InGroupName)
```

<a id="sym-445846"></a>

## Electra::FActiveHLSPlaylist::FInternalBuilder::FVideoVariantAudio::operator ==

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 68 · function

```
bool Electra::FActiveHLSPlaylist::FInternalBuilder::FVideoVariantAudio::operator ==(const FVideoVariantAudio & rhs) const
```

AST · строки 68–69

```
69 Возвращает GroupName.Equals(rhs.GroupName) && VariantGroupIndex==rhs.VariantGroupIndex && bIsInband==rhs.bIsInband && bIsEmpty==rhs.bIsEmpty && bHasNoAudio==rhs.bHasNoAudio
```

<a id="sym-445847"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::FPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 89 · prototype

```
Electra::FActiveHLSPlaylist::FPlayPeriod::FPlayPeriod(IPlayerSessionServices * InPlayerSessionServices,const TSharedPtr<FTimelineMediaAsset,ESPMode::ThreadSafe> & InTimelineMediaAsset)
```

[Разбор связанной реализации](symbols-0446.md#sym-445954)

<a id="sym-445848"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::~FPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 90 · prototype

```
Electra::FActiveHLSPlaylist::FPlayPeriod::~FPlayPeriod()
```

[Разбор связанной реализации](symbols-0446.md#sym-445955)

<a id="sym-445849"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::SetStreamPreferences

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 91 · prototype

```
void Electra::FActiveHLSPlaylist::FPlayPeriod::SetStreamPreferences(EStreamType InForStreamType,const FStreamSelectionAttributes & InStreamAttributes)
```

[Разбор связанной реализации](symbols-0446.md#sym-445956)

<a id="sym-445850"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetReadyState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 92 · prototype

```
EReadyState Electra::FActiveHLSPlaylist::FPlayPeriod::GetReadyState()
```

[Разбор связанной реализации](symbols-0446.md#sym-445957)

<a id="sym-445851"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::Load

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 93 · prototype

```
void Electra::FActiveHLSPlaylist::FPlayPeriod::Load()
```

[Разбор связанной реализации](symbols-0446.md#sym-445958)

<a id="sym-445852"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::PrepareForPlay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 94 · prototype

```
void Electra::FActiveHLSPlaylist::FPlayPeriod::PrepareForPlay()
```

[Разбор связанной реализации](symbols-0446.md#sym-445959)

<a id="sym-445853"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetDefaultStartingBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 95 · prototype

```
int64 Electra::FActiveHLSPlaylist::FPlayPeriod::GetDefaultStartingBitrate() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445960)

<a id="sym-445854"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetSelectedStreamBufferSourceInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 96 · prototype

```
TSharedPtrTS<FBufferSourceInfo> Electra::FActiveHLSPlaylist::FPlayPeriod::GetSelectedStreamBufferSourceInfo(EStreamType InStreamType)
```

[Разбор связанной реализации](symbols-0446.md#sym-445961)

<a id="sym-445855"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetSelectedAdaptationSetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 97 · prototype

```
FString Electra::FActiveHLSPlaylist::FPlayPeriod::GetSelectedAdaptationSetID(EStreamType InStreamType)
```

[Разбор связанной реализации](symbols-0446.md#sym-445962)

<a id="sym-445856"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::ChangeTrackStreamPreference

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 98 · prototype

```
ETrackChangeResult Electra::FActiveHLSPlaylist::FPlayPeriod::ChangeTrackStreamPreference(EStreamType InStreamType,const FStreamSelectionAttributes & InStreamAttributes)
```

[Разбор связанной реализации](symbols-0446.md#sym-445963)

<a id="sym-445857"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetMediaAsset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 99 · prototype

```
TSharedPtrTS<ITimelineMediaAsset> Electra::FActiveHLSPlaylist::FPlayPeriod::GetMediaAsset() const
```

[Разбор связанной реализации](symbols-0446.md#sym-445964)

<a id="sym-445858"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::SelectStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 100 · prototype

```
void Electra::FActiveHLSPlaylist::FPlayPeriod::SelectStream(const FString & InAdaptationSetID,const FString & InRepresentationID,int32 InQualityIndex,int32 InMaxQualityIndex)
```

[Разбор связанной реализации](symbols-0446.md#sym-445965)

<a id="sym-445859"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::TriggerInitSegmentPreload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 101 · prototype

```
void Electra::FActiveHLSPlaylist::FPlayPeriod::TriggerInitSegmentPreload(const TArray<FInitSegmentPreload> & InInitSegmentsToPreload)
```

[Разбор связанной реализации](symbols-0446.md#sym-445966)

<a id="sym-445860"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetStartingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 102 · prototype

```
FResult Electra::FActiveHLSPlaylist::FPlayPeriod::GetStartingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & InStartPosition,ESearchType InSearchType)
```

[Разбор связанной реализации](symbols-0446.md#sym-445971)

<a id="sym-445861"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetContinuationSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 103 · prototype

```
FResult Electra::FActiveHLSPlaylist::FPlayPeriod::GetContinuationSegment(TSharedPtrTS<IStreamSegment> & OutSegment,EStreamType InStreamType,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & InStartPosition,ESearchType InSearchType)
```

[Разбор связанной реализации](symbols-0446.md#sym-445975)

<a id="sym-445862"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetLoopingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 104 · prototype

```
FResult Electra::FActiveHLSPlaylist::FPlayPeriod::GetLoopingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & InStartPosition,ESearchType InSearchType)
```

[Разбор связанной реализации](symbols-0446.md#sym-445976)

<a id="sym-445863"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetNextSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 105 · prototype

```
FResult Electra::FActiveHLSPlaylist::FPlayPeriod::GetNextSegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> InCurrentSegment,const FPlayStartOptions & InOptions)
```

[Разбор связанной реализации](symbols-0446.md#sym-445978)

<a id="sym-445864"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetRetrySegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 106 · prototype

```
FResult Electra::FActiveHLSPlaylist::FPlayPeriod::GetRetrySegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> InCurrentSegment,const FPlayStartOptions & InOptions,bool bInReplaceWithFillerData)
```

[Разбор связанной реализации](symbols-0446.md#sym-445979)

<a id="sym-445865"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::IncreaseSegmentFetchDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 107 · prototype

```
void Electra::FActiveHLSPlaylist::FPlayPeriod::IncreaseSegmentFetchDelay(const FTimeValue & InIncreaseAmount)
```

[Разбор связанной реализации](symbols-0446.md#sym-445969)

<a id="sym-445866"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetAverageSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 108 · prototype

```
void Electra::FActiveHLSPlaylist::FPlayPeriod::GetAverageSegmentDuration(FTimeValue & OutAverageSegmentDuration,const FString & InAdaptationSetID,const FString & InRepresentationID)
```

[Разбор связанной реализации](symbols-0446.md#sym-445968)

<a id="sym-445867"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 116 · prototype

```
FResult Electra::FActiveHLSPlaylist::FPlayPeriod::GetSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FStreamSegmentRequestCommon * InSegment,const FPlayStartOptions & InOptions,ENextSegType InNextType)
```

[Разбор связанной реализации](symbols-0446.md#sym-445973)

<a id="sym-445868"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetActiveMediaPlaylists

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 117 · prototype

```
void Electra::FActiveHLSPlaylist::FPlayPeriod::GetActiveMediaPlaylists(TArray<TSharedPtr<FMediaPlaylistAndStateHLS,ESPMode::ThreadSafe>> & OutActivePlaylists)
```

[Разбор связанной реализации](symbols-0446.md#sym-445967)

<a id="sym-445869"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::SetTimestampAdjustIfNecessary

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 119 · prototype

```
void Electra::FActiveHLSPlaylist::FPlayPeriod::SetTimestampAdjustIfNecessary(const TSharedPtrTS<FStreamSegmentRequestCommon> & InSegment)
```

[Разбор связанной реализации](symbols-0446.md#sym-445970)

<a id="sym-445870"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::ValidateDownloadedSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 120 · prototype

```
void Electra::FActiveHLSPlaylist::FPlayPeriod::ValidateDownloadedSegmentDuration(const FStreamSegmentRequestCommon * InRequest)
```

[Разбор связанной реализации](symbols-0446.md#sym-445977)

<a id="sym-445871"></a>

## Electra::FActiveHLSPlaylist::FActiveHLSPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 151 · function

```
Electra::FActiveHLSPlaylist::FActiveHLSPlaylist()
```

AST · строки 151–154

```
153 Записывает в TimelineMediaAsset значение MakeShared<FTimelineMediaAsset, ESPMode::ThreadSafe>()
```

<a id="sym-445872"></a>

## Electra::FActiveHLSPlaylist::~FActiveHLSPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 156 · function

```
Electra::FActiveHLSPlaylist::~FActiveHLSPlaylist()
```

AST · строки 156–158

```
157 Пустое тело функции.
```

<a id="sym-445873"></a>

## Electra::FActiveHLSPlaylist::PreparePathway

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 161 · function

```
FErrorDetail Electra::FActiveHLSPlaylist::PreparePathway(TSharedPtrTS<FMultiVariantPlaylistHLS::FPathwayStreamInfs> & InOutPathway,TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InFromMultiVariantPlaylist)
```

AST · строки 161–371

```
163 Объявляет — IPlayerStreamFilter* Filter = PlayerSessionServices->GetStreamFilter();
165 Объявляет — TUniquePtr<FInternalBuilder> Builder=MakeUnique<FInternalBuilder>();
167 Цикл — for(int32 i=0, iMax=InFromMultiVariantPlaylist->RenditionGroupsOfType[static_cast<int32>(FMultiVariantPlaylistHLS::ERenditionGroupType::Audio)].Num(); i<iMax; ++i)
169   Объявляет — FInternalBuilder::FAudioRenditionGroup& arg = Builder->AudioRenditionGroups.Emplace_GetRef();
170   Записывает в arg.GroupName значение InFromMultiVariantPlaylist->RenditionGroupsOfType[static_cast<int32>(FMultiVariantPlaylistHLS::ERenditionGroupType::Audio)][i].GroupID
171   Цикл — for(int32 j=0, jMax=InFromMultiVariantPlaylist->RenditionGroupsOfType[static_cast<int32>(FMultiVariantPlaylistHLS::ERenditionGroupType::Audio)][i].Renditions.Num(); j<jMax; ++j)
173     Если (Filter->CanDecodeStream(InFromMultiVariantPlaylist->RenditionGroupsOfType[static_cast<int32>(FMultiVariantPlaylistHLS::ERenditionGroupType::Audio)][i].Renditions[j].ParsedCodecFromStreamInf))
175       Вызывает arg.UsableRenditionIndices.Emplace(j)
180 Операция — TArray<FMultiVariantPlaylistHLS::FStreamInf>& sInfs(InOutPathway->StreamInfs)
183 Объявляет — const TArray<FMultiVariantPlaylistHLS::FVideoVariantGroup>& vgrps = InOutPathway->VideoVariantGroups;
184 Объявляет — const TArray<FMultiVariantPlaylistHLS::FAudioVariantGroup>& agrps = InOutPathway->AudioOnlyVariantGroups;
185 Если (agrps.Num())
187   Объявляет — const FCodecSelectionPriorities& acSel = PlayerSessionServices->GetCodecSelectionPriorities(EStreamType::Audio);
188   Цикл — for(int32 i=0; i<agrps.Num(); ++i)
190     Цикл — for(int32 j=0; j<agrps[i].ParsedCodecs.Num(); ++j)
192       Если (Filter->CanDecodeStream(agrps[i].ParsedCodecs[j]))
194         Объявляет — int32 Priority = acSel.GetClassPriority(agrps[i].ParsedCodecs[j].GetCodecSpecifierRFC6381());
195         Вызывает Builder->UsableAudioVariantGroupIndices.Emplace(FInternalBuilder::FGroupPrio(i, Priority))
196         Выходит из ближайшего цикла или switch — break;
201   Вызывает Builder->UsableAudioVariantGroupIndices.StableSort([](const FInternalBuilder::FGroupPrio& a, const FInternalBuilder::FGroupPrio& b) { return a.Priority > b.Priority; })
208   Если (Builder->UsableAudioVariantGroupIndices.IsEmpty() && vgrps.IsEmpty())
210     Возвращает CreateError(FString::Printf(TEXT("None of the audio-only variants on pathway \"%s\" can be played."), *InOutPathway->PathwayID), HLS::ERRCODE_PLAYLIST_SETUP_FAILED)
215 Если (vgrps.Num())
217   Объявляет — const FCodecSelectionPriorities& vcSel = PlayerSessionServices->GetCodecSelectionPriorities(EStreamType::Video);
218   Цикл — for(int32 i=0; i<vgrps.Num(); ++i)
220     Цикл — for(int32 j=0; j<vgrps[i].ParsedCodecs.Num(); ++j)
222       Если (Filter->CanDecodeStream(vgrps[i].ParsedCodecs[j]))
224         Объявляет — int32 Priority = vcSel.GetClassPriority(vgrps[i].ParsedCodecs[j].GetCodecSpecifierRFC6381());
225         Вызывает Builder->UsableVideoVariantGroupIndices.Emplace(FInternalBuilder::FGroupPrio(i, Priority))
226         Выходит из ближайшего цикла или switch — break;
231   Вызывает Builder->UsableVideoVariantGroupIndices.StableSort([](const FInternalBuilder::FGroupPrio& a, const FInternalBuilder::FGroupPrio& b) { return a.Priority > b.Priority; })
237   Если (Builder->UsableVideoVariantGroupIndices.IsEmpty())
239     Возвращает CreateError(FString::Printf(TEXT("None of the video variants on pathway \"%s\" can be played."), *InOutPathway->PathwayID), HLS::ERRCODE_PLAYLIST_SETUP_FAILED)
243   Объявляет — auto GetAudioRenditionGroup = [mvp=InFromMultiVariantPlaylist](const FString& InName) -> const FMultiVariantPlaylistHLS::FRenditionGroup* { for(int32 i=0, iMax=mvp->RenditionGroupsOfType[static_cast<int32>(FMultiVariantPlaylistHLS::ERenditionGroupType::Audio)].Num(); i<iMax; ++i) { if (mvp->RenditionGroupsOfType[static_cast<int32>(FMultiVariantPlaylistHLS::ERenditionGroupType::Audio)][i] == InName) { return &mvp->RenditionGroupsOfType[static_cast<int32>(FMultiVariantPlaylistHLS::ERenditionGroupType::Audio)][i]; } } return nullptr; };
254   Объявляет — TArray<FString> WarnedNoPlayableStreams;
255   Цикл — for(int32 nvgIdx=0; nvgIdx<Builder->UsableVideoVariantGroupIndices.Num(); ++nvgIdx)
257     Объявляет — TArray<FString> AudioGroups;
258     Объявляет — TArray<FInternalBuilder::FVideoVariantAudio> grp;
259     Объявляет — const FMultiVariantPlaylistHLS::FVideoVariantGroup& svg = vgrps[Builder->UsableVideoVariantGroupIndices[nvgIdx].GroupIndex];
260     Цикл — for(int32 i=0; i<svg.StreamInfIndices.Num(); ++i)
262       Объявляет — FInternalBuilder::FVideoVariantAudio& vag = grp.Emplace_GetRef();
263       Если (sInfs[svg.StreamInfIndices[i]].NumAudioCodec)
265         Записывает в vag.GroupName значение sInfs[svg.StreamInfIndices[i]].AudioGroup
266         Если (vag.GroupName.Len())
269           Если (!AudioGroups.Contains(vag.GroupName) && AudioGroups.Num())
271             Объявляет — const FMultiVariantPlaylistHLS::FRenditionGroup* rg1 = GetAudioRenditionGroup(AudioGroups.Last());
272             Объявляет — const FMultiVariantPlaylistHLS::FRenditionGroup* rg2 = GetAudioRenditionGroup(vag.GroupName);
274             Вызывает check(rg1 && rg2)
277             Если (rg1->Renditions.Num() != rg2->Renditions.Num())
279               Возвращает CreateError(FString::Printf(TEXT("Audio rendition groups \"%s\" and \"%s\" referenced by grouped variant streams are mismatching"), *AudioGroups.Last(), *vag.GroupName), HLS::ERRCODE_PLAYLIST_SETUP_FAILED)
284           Объявляет — const FInternalBuilder::FAudioRenditionGroup* arg = Builder->AudioRenditionGroups.FindByKey(vag.GroupName);
286           Вызывает check(arg)
287           Если (arg->UsableRenditionIndices.IsEmpty())
289             Записывает в vag.bIsEmpty значение true
290             Если (!WarnedNoPlayableStreams.Contains(vag.GroupName))
292               Вызывает WarnedNoPlayableStreams.Emplace(vag.GroupName)
293               Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Rendition group \"%s\" contains no playable stream"), *vag.GroupName))
297           Вызывает AudioGroups.AddUnique(vag.GroupName)
299         Иначе
301           Записывает в vag.bIsInband значение true
306       Иначе
306         Если (Builder->UsableAudioVariantGroupIndices.Num())
309           Записывает в vag.VariantGroupIndex значение Builder->UsableAudioVariantGroupIndices[0].GroupIndex
311         Иначе
313           Записывает в vag.bHasNoAudio значение true
316     Вызывает Builder->VideoGroupAssociatedAudio.Emplace(MoveTemp(grp))
320 Иначе
320   Если (agrps.Num())
323     Если (Builder->UsableAudioVariantGroupIndices.IsEmpty())
325       Возвращает CreateError(FString::Printf(TEXT("There is no playable variant stream")), HLS::ERRCODE_PLAYLIST_SETUP_FAILED)
327     Записывает в Builder->SelectedAudioVariantGroup значение Builder->UsableAudioVariantGroupIndices[0].GroupIndex
329   Иначе
332     Возвращает CreateError(FString::Printf(TEXT("The playlist contains no playable content")), HLS::ERRCODE_PLAYLIST_SETUP_FAILED)
337 Если (Builder->UsableVideoVariantGroupIndices.Num())
339   Операция — struct FVideoVariantGroupScore { int32 Score; int32 Index; }
344   Объявляет — TArray<FVideoVariantGroupScore> GroupScores;
345   Вызывает check(Builder->VideoGroupAssociatedAudio.Num() == Builder->UsableVideoVariantGroupIndices.Num())
346   Цикл — for(int32 i=0; i<Builder->UsableVideoVariantGroupIndices.Num(); ++i)
348     Объявляет — FVideoVariantGroupScore& gs = GroupScores.Emplace_GetRef();
349     Записывает в gs.Score значение 100
350     Записывает в gs.Index значение Builder->UsableVideoVariantGroupIndices[i].GroupIndex
351     Объявляет — const TArray<FInternalBuilder::FVideoVariantAudio>& gva = Builder->VideoGroupAssociatedAudio[i];
352     Цикл — for(int32 j=0; j<gva.Num(); ++j)
354       Если (gva[j].bIsEmpty)
356         Обновляет gs.Score операцией -= с 10
360   Вызывает GroupScores.StableSort([](const FVideoVariantGroupScore& a, const FVideoVariantGroupScore& b){return a.Score > b.Score;})
361   Записывает в Builder->SelectedVideoVariantGroup значение GroupScores[0].Index
364 Объявляет — FErrorDetail MetadataResult = CreateTrackMetadata(PlayerSessionServices, InOutPathway, InFromMultiVariantPlaylist, Builder.Get());
365 Если (!MetadataResult.IsOK())
367   Вызывает TimelineMediaAsset->MultiVariantPlaylist.Reset()
368   Возвращает MetadataResult
370 Возвращает FErrorDetail()
```

<a id="sym-445874"></a>

## Electra::FActiveHLSPlaylist::PreparePathway::__anon6b973a3a0102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 202 · function

```
Electra::FActiveHLSPlaylist::PreparePathway::__anon6b973a3a0102(const FInternalBuilder::FGroupPrio& a, const FInternalBuilder::FGroupPrio& b)
```

Лямбда AST · строки 202–204

```
201 Захват лямбды — []
203 Возвращает a.Priority > b.Priority
```

<a id="sym-445875"></a>

## Electra::FActiveHLSPlaylist::PreparePathway::__anon6b973a3a0202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 232 · function

```
Electra::FActiveHLSPlaylist::PreparePathway::__anon6b973a3a0202(const FInternalBuilder::FGroupPrio& a, const FInternalBuilder::FGroupPrio& b)
```

Лямбда AST · строки 232–234

```
231 Захват лямбды — []
233 Возвращает a.Priority > b.Priority
```

<a id="sym-445876"></a>

## Electra::FActiveHLSPlaylist::PreparePathway::__anon6b973a3a0302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 244 · function

```
const FMultiVariantPlaylistHLS::FRenditionGroup * Electra::FActiveHLSPlaylist::PreparePathway::__anon6b973a3a0302(const FString& InName)
```

Лямбда AST · строки 244–253

```
243 Захват лямбды — [mvp=InFromMultiVariantPlaylist]
245 Цикл — for(int32 i=0, iMax=mvp->RenditionGroupsOfType[static_cast<int32>(FMultiVariantPlaylistHLS::ERenditionGroupType::Audio)].Num(); i<iMax; ++i)
247   Если (mvp->RenditionGroupsOfType[static_cast<int32>(FMultiVariantPlaylistHLS::ERenditionGroupType::Audio)][i] == InName)
249     Возвращает &mvp->RenditionGroupsOfType[static_cast<int32>(FMultiVariantPlaylistHLS::ERenditionGroupType::Audio)][i]
252 Возвращает nullptr
```

<a id="sym-445877"></a>

## Electra::FActiveHLSPlaylist::PreparePathway::__anon6b973a3a0402

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 360 · function

```
Electra::FActiveHLSPlaylist::PreparePathway::__anon6b973a3a0402(const FVideoVariantGroupScore& a, const FVideoVariantGroupScore& b)
```

Лямбда AST · строки 360–360

```
360 Захват лямбды — []
360 Возвращает a.Score > b.Score
```

<a id="sym-445878"></a>

## Electra::FActiveHLSPlaylist::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 373 · function

```
FErrorDetail Electra::FActiveHLSPlaylist::Create(TArray<TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe>> & OutPlaylistLoadRequests,IPlayerSessionServices * InPlayerSessionServices,TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InFromMultiVariantPlaylist)
```

AST · строки 373–428

```
375 Если (!InPlayerSessionServices || !InPlayerSessionServices->GetStreamFilter() || !InFromMultiVariantPlaylist.IsValid())
377   Возвращает CreateError(FString::Printf(TEXT("Internal error")), HLS::ERRCODE_PLAYLIST_SETUP_FAILED)
380 Записывает в TimelineMediaAsset->PlayerSessionServices значение PlayerSessionServices = InPlayerSessionServices
381 Объявляет — IPlayerStreamFilter* Filter = PlayerSessionServices->GetStreamFilter();
383 Объявляет — FErrorDetail LastErr;
386 Цикл — for(int32 pwIdx=0; pwIdx<InFromMultiVariantPlaylist->PathwayStreamInfs.Num(); ++pwIdx)
388   Записывает в LastErr значение PreparePathway(InFromMultiVariantPlaylist->PathwayStreamInfs[pwIdx], InFromMultiVariantPlaylist)
389   Если (!LastErr.IsOK())
391     Возвращает LastErr
395 Записывает в TimelineMediaAsset->MultiVariantPlaylist значение InFromMultiVariantPlaylist
398 Объявляет — FString CurrentPathway = TimelineMediaAsset->CurrentPathwayId;
399 Объявляет — FString NewPathwayId;
400 Записывает в LastErr значение DeterminePathwayToUse(PlayerSessionServices, NewPathwayId, CurrentPathway, InFromMultiVariantPlaylist)
401 Если (!LastErr.IsOK())
403   Вызывает TimelineMediaAsset->MultiVariantPlaylist.Reset()
404   Возвращает LastErr
406 Вызывает PlayerSessionServices->GetContentSteeringHandler()->SetCurrentlyActivePathway(NewPathwayId)
409 Объявляет — TSharedPtrTS<FMultiVariantPlaylistHLS::FPathwayStreamInfs> NewPathway;
410 Перебор — for(auto& pwIt : InFromMultiVariantPlaylist->PathwayStreamInfs)
412   Если (pwIt->PathwayID.Equals(NewPathwayId))
414     Записывает в NewPathway значение pwIt
415     Выходит из ближайшего цикла или switch — break;
418 Записывает в TimelineMediaAsset->CurrentPathwayId значение MoveTemp(NewPathwayId)
419 Вызывает TimelineMediaAsset->SetCurrentPathway(NewPathway)
422 Записывает в LastErr значение GetInitialVariantPlaylistLoadRequests(OutPlaylistLoadRequests, PlayerSessionServices)
423 Если (!LastErr.IsOK())
425   Вызывает TimelineMediaAsset->MultiVariantPlaylist.Reset()
427 Возвращает LastErr
```

<a id="sym-445879"></a>

## Electra::FActiveHLSPlaylist::DeterminePathwayToUse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 430 · function

```
FErrorDetail Electra::FActiveHLSPlaylist::DeterminePathwayToUse(IPlayerSessionServices * InPlayerSessionServices,FString & OutPathway,const FString & InCurrentPathway,const TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> & InFromMultiVariantPlaylist)
```

AST · строки 430–461

```
432 Если (!InFromMultiVariantPlaylist.IsValid())
434   Записывает в OutPathway значение FString(TEXT("."))
435   Возвращает FErrorDetail()
437 Объявляет — TArray<FContentSteeringHandler::FCandidateURL> Candidates;
440 Если (InCurrentPathway.Len())
442   Операция — FContentSteeringHandler::FCandidateURL& pw(Candidates.Emplace_GetRef())
443   Записывает в pw.MediaURL.CDN значение InCurrentPathway
445 Перебор — for(auto& pwIt : InFromMultiVariantPlaylist->PathwayStreamInfs)
447   Если (InCurrentPathway.IsEmpty() || (InCurrentPathway.Len() && !InCurrentPathway.Equals(pwIt->PathwayID)))
449     Операция — FContentSteeringHandler::FCandidateURL& pw(Candidates.Emplace_GetRef())
450     Записывает в pw.MediaURL.CDN значение pwIt->PathwayID
453 Объявляет — FString SteeringMsg;
454 Объявляет — FContentSteeringHandler::FSelectedCandidateURL Selected = InPlayerSessionServices->GetContentSteeringHandler()->SelectBestCandidateFrom(SteeringMsg, FContentSteeringHandler::ESelectFor::Playlist, Candidates);
455 Если (!Selected.MediaURL.CDN.IsEmpty())
457   Записывает в OutPathway значение Selected.MediaURL.CDN
458   Возвращает FErrorDetail()
460 Возвращает CreateError(FString::Printf(TEXT("No PATHWAY is currently viable")), HLS::ERRCODE_PLAYLIST_SETUP_FAILED)
```

<a id="sym-445880"></a>

## Electra::FActiveHLSPlaylist::CheckForPathwaySwitch

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 463 · function

```
void Electra::FActiveHLSPlaylist::CheckForPathwaySwitch()
```

AST · строки 463–491

```
467 Объявляет — TSharedPtrTS<FMultiVariantPlaylistHLS::FPathwayStreamInfs> Pwy = TimelineMediaAsset.IsValid() ? TimelineMediaAsset->GetCurrentPathway() : nullptr;
468 Если (Pwy.IsValid() && TimelineMediaAsset->MultiVariantPlaylist.IsValid())
470   Объявляет — FString CurrentPathway = Pwy->PathwayID;
471   Объявляет — FString NewPathwayId;
472   Объявляет — FErrorDetail LastErr = DeterminePathwayToUse(PlayerSessionServices, NewPathwayId, CurrentPathway, TimelineMediaAsset->MultiVariantPlaylist);
473   Если (LastErr.IsOK() && !NewPathwayId.Equals(CurrentPathway))
476     Цикл — for(int32 i=0; i<TimelineMediaAsset->MultiVariantPlaylist->PathwayStreamInfs.Num(); ++i)
478       Если (NewPathwayId.Equals(TimelineMediaAsset->MultiVariantPlaylist->PathwayStreamInfs[i]->PathwayID))
480         Вызывает TimelineMediaAsset->SetCurrentPathway(TimelineMediaAsset->MultiVariantPlaylist->PathwayStreamInfs[i])
481         Вызывает PlayerSessionServices->GetContentSteeringHandler()->SetCurrentlyActivePathway(NewPathwayId)
482         Если (auto stsel = PlayerSessionServices->GetStreamSelector())
484           Вызывает stsel->PathwayChanged(NewPathwayId)
486         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-445881"></a>

## Electra::FActiveHLSPlaylist::CreateTrackMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 494 · function

```
FErrorDetail Electra::FActiveHLSPlaylist::CreateTrackMetadata(IPlayerSessionServices * InPlayerSessionServices,TSharedPtrTS<FMultiVariantPlaylistHLS::FPathwayStreamInfs> & InPathway,TSharedPtr<FMultiVariantPlaylistHLS,ESPMode::ThreadSafe> InFromMultiVariantPlaylist,const FInternalBuilder * InBuilder)
```

AST · строки 494–891

```
496 Объявляет — auto GetRenditionGroup = [mvp=InFromMultiVariantPlaylist](FMultiVariantPlaylistHLS::ERenditionGroupType InType, const FString& InName) -> const FMultiVariantPlaylistHLS::FRenditionGroup* { for(int32 i=0, iMax=mvp->RenditionGroupsOfType[static_cast<int32>(InType)].Num(); i<iMax; ++i) { if (mvp->RenditionGroupsOfType[static_cast<int32>(InType)][i] == InName) { return &mvp->RenditionGroupsOfType[static_cast<int32>(InType)][i]; } } return nullptr; };
508 Объявляет — IPlayerStreamFilter* Filter = InPlayerSessionServices->GetStreamFilter();
509 Объявляет — TArray<FString> VideoGroups;
510 Объявляет — TArray<FString> AudioGroups;
511 Объявляет — TArray<FString> SubtitleGroups;
512 Объявляет — TArray<FMultiVariantPlaylistHLS::FStreamInf> GroupStreamInfs;
515 Если (InBuilder->SelectedVideoVariantGroup >= 0 || InBuilder->SelectedAudioVariantGroup >= 0)
517   Перебор — for(auto& grSinf : InBuilder->SelectedVideoVariantGroup >= 0 ? InPathway->VideoVariantGroups[InBuilder->SelectedVideoVariantGroup].StreamInfIndices : InPathway->AudioOnlyVariantGroups[InBuilder->SelectedAudioVariantGroup].StreamInfIndices)
521     Вызывает GroupStreamInfs.Emplace(InPathway->StreamInfs[grSinf])
524   Цикл — for(int32 sIdx=0; sIdx<GroupStreamInfs.Num(); ++sIdx)
526     Объявляет — const FMultiVariantPlaylistHLS::FStreamInf& si = GroupStreamInfs[sIdx];
528     Объявляет — FString GroupName;
529     Записывает в GroupName значение si.VideoGroup
530     Если (GroupName.Len())
533       Если (!VideoGroups.Contains(GroupName) && VideoGroups.Num())
535         Объявляет — const FMultiVariantPlaylistHLS::FRenditionGroup* rg1 = GetRenditionGroup(FMultiVariantPlaylistHLS::ERenditionGroupType::Video, VideoGroups.Last());
536         Объявляет — const FMultiVariantPlaylistHLS::FRenditionGroup* rg2 = GetRenditionGroup(FMultiVariantPlaylistHLS::ERenditionGroupType::Video, GroupName);
537         Вызывает check(rg1 && rg2)
538         Если (rg1->Renditions.Num() != rg2->Renditions.Num())
540           Возвращает CreateError(FString::Printf(TEXT("Video rendition groups \"%s\" and \"%s\" referenced by grouped variant streams are mismatching"), *VideoGroups.Last(), *GroupName), HLS::ERRCODE_PLAYLIST_SETUP_FAILED)
543       Вызывает VideoGroups.AddUnique(GroupName)
546     Записывает в GroupName значение si.AudioGroup
547     Если (GroupName.Len())
549       Вызывает AudioGroups.AddUnique(GroupName)
552     Записывает в GroupName значение si.SubtitleGroup
553     Если (GroupName.Len())
556       Если (!SubtitleGroups.Contains(GroupName) && SubtitleGroups.Num())
558         Объявляет — const FMultiVariantPlaylistHLS::FRenditionGroup* rg1 = GetRenditionGroup(FMultiVariantPlaylistHLS::ERenditionGroupType::Subtitles, SubtitleGroups.Last());
559         Объявляет — const FMultiVariantPlaylistHLS::FRenditionGroup* rg2 = GetRenditionGroup(FMultiVariantPlaylistHLS::ERenditionGroupType::Subtitles, GroupName);
560         Вызывает check(rg1 && rg2)
561         Если (rg1->Renditions.Num() != rg2->Renditions.Num())
563           Возвращает CreateError(FString::Printf(TEXT("Subtitle rendition groups \"%s\" and \"%s\" referenced by grouped variant streams are mismatching"), *SubtitleGroups.Last(), *GroupName), HLS::ERRCODE_PLAYLIST_SETUP_FAILED)
566       Вызывает SubtitleGroups.AddUnique(GroupName)
570   Объявляет — auto AssignTracks = [&](EStreamType InType, FMultiVariantPlaylistHLS::FInternalTrackMetadata& tm) -> void { for(int32 ns=0; ns<GroupStreamInfs.Num(); ++ns) { FStreamMetadata& sm = tm.Meta.StreamDetails.Emplace_GetRef(); sm.ID = GroupStreamInfs[ns].ID; sm.Bandwidth = GroupStreamInfs[ns].Bandwidth; sm.QualityIndex = GroupStreamInfs[ns].QualityIndex; for(int32 nc=0; nc<GroupStreamInfs[ns].ParsedCodecs.Num(); ++nc) { if (GroupStreamInfs[ns].ParsedCodecs[nc].IsCodec(InType)) { sm.CodecInformation = GroupStreamInfs[ns].ParsedCodecs[nc]; sm.CodecInformation.SetBitrate(sm.Bandwidth); break; } } if (sm.Bandwidth > tm.Meta.HighestBandwidth) { tm.Meta.HighestBandwidth = sm.Bandwidth; tm.Meta.HighestBandwidthCodec = sm.CodecInformation; } } };
594   Если (VideoGroups.Num())
600     Объявляет — const FMultiVariantPlaylistHLS::FRenditionGroup* rg = GetRenditionGroup(FMultiVariantPlaylistHLS::ERenditionGroupType::Video, VideoGroups[0]);
601     Цикл — for(int32 i=0; i<rg->Renditions.Num(); ++i)
603       Объявляет — FMultiVariantPlaylistHLS::FInternalTrackMetadata& tm = InPathway->VideoTracks.Emplace_GetRef();
604       Записывает в tm.Meta.ID значение FString::Printf(TEXT("vid:%s"), *rg->Renditions[i].Name)
605       Записывает в tm.Meta.Label значение rg->Renditions[i].Name
606       Записывает в tm.Meta.LanguageTagRFC5646 значение rg->Renditions[i].LanguageRFC5646
607       Записывает в tm.Meta.Kind значение i==0 ? TEXT("main") : TEXT("alternative")
609     Цикл — for(int32 vtIdx=0; vtIdx<InPathway->VideoTracks.Num(); ++vtIdx)
612       Цикл — for(int32 grpIdx=0; grpIdx<VideoGroups.Num(); ++grpIdx)
614         Цикл — for(int32 vi=0; vi<GroupStreamInfs.Num(); ++vi)
616           Если (!GroupStreamInfs[vi].VideoGroup.Equals(VideoGroups[grpIdx]))
618             Переходит к следующей итерации — continue;
620           Объявляет — FMultiVariantPlaylistHLS::FInternalTrackMetadata& tm = InPathway->VideoTracks[vtIdx];
621           Записывает в rg значение GetRenditionGroup(FMultiVariantPlaylistHLS::ERenditionGroupType::Video, VideoGroups[grpIdx])
622           Объявляет — bool bFoundRendition = false;
623           Цикл — for(int32 k=0; k<rg->Renditions.Num(); ++k)
625             Если (rg->Renditions[k].Name.Equals(tm.Meta.Label))
629               Если (Filter->CanDecodeStream(rg->Renditions[k].ParsedCodecFromStreamInf))
631                 Вызывает tm.VideoVariantBaseIDs.Emplace(GroupStreamInfs[vi].ID)
632                 Объявляет — FStreamMetadata& sm = tm.Meta.StreamDetails.Emplace_GetRef();
633                 Записывает в sm.Bandwidth значение GroupStreamInfs[vi].Bandwidth
634                 Записывает в sm.QualityIndex значение GroupStreamInfs[vi].QualityIndex
635                 Вызывает sm.ID.Empty()
636                 Записывает в sm.CodecInformation значение rg->Renditions[k].ParsedCodecFromStreamInf
637                 Вызывает sm.CodecInformation.SetBitrate(sm.Bandwidth)
638                 Если (sm.Bandwidth > tm.Meta.HighestBandwidth)
640                   Записывает в tm.Meta.HighestBandwidth значение sm.Bandwidth
641                   Записывает в tm.Meta.HighestBandwidthCodec значение sm.CodecInformation
644               Записывает в bFoundRendition значение true
645               Выходит из ближайшего цикла или switch — break;
648           Если (!bFoundRendition)
650             Возвращает CreateError(FString::Printf(TEXT("Alternative rendition \"%s\" is not present in all rendition groups"), *tm.Meta.Label), HLS::ERRCODE_PLAYLIST_SETUP_FAILED)
656   Иначе
656     Если (InBuilder->SelectedVideoVariantGroup >= 0)
658       Объявляет — FMultiVariantPlaylistHLS::FInternalTrackMetadata& tm = InPathway->VideoTracks.Emplace_GetRef();
659       Записывает в tm.Meta.ID значение TEXT("vid:")
660       Записывает в tm.Meta.Kind значение TEXT("main")
661       Записывает в tm.bIsVariant значение true
662       Вызывает AssignTracks(EStreamType::Video, tm)
667   Если (AudioGroups.Num())
669     Объявляет — const FMultiVariantPlaylistHLS::FRenditionGroup* rg = GetRenditionGroup(FMultiVariantPlaylistHLS::ERenditionGroupType::Audio, AudioGroups[0]);
670     Цикл — for(int32 i=0; i<rg->Renditions.Num(); ++i)
672       Объявляет — FMultiVariantPlaylistHLS::FInternalTrackMetadata& tm = InPathway->AudioTracks.Emplace_GetRef();
673       Перебор — for(auto& vvIt : GroupStreamInfs)
675         Вызывает tm.VideoVariantBaseIDs.Emplace(vvIt.ID)
677       Записывает в tm.Rendition значение rg->Renditions[i]
678       Записывает в tm.Meta.ID значение FString::Printf(TEXT("aud:%s:%s"), *AudioGroups[0], *rg->Renditions[i].Name)
679       Записывает в tm.Meta.Label значение rg->Renditions[i].Name
680       Записывает в tm.Meta.LanguageTagRFC5646 значение rg->Renditions[i].LanguageRFC5646
681       Записывает в tm.Meta.Kind значение i==0 ? TEXT("main") : TEXT("translation")
687       Если (InBuilder->SelectedAudioVariantGroup >= 0)
689         Вызывает AssignTracks(EStreamType::Audio, tm)
691       Иначе
693         Записывает в tm.Meta.HighestBandwidth значение HLS::kAssumedAudioBandwidth
694         Записывает в tm.Meta.HighestBandwidthCodec значение rg->Renditions[i].ParsedCodecFromStreamInf
695         Объявляет — FStreamMetadata& sm = tm.Meta.StreamDetails.Emplace_GetRef();
696         Вызывает sm.ID.Empty()
697         Записывает в sm.Bandwidth значение tm.Meta.HighestBandwidth
698         Записывает в sm.QualityIndex значение 0
699         Записывает в sm.CodecInformation значение tm.Meta.HighestBandwidthCodec
700         Вызывает sm.CodecInformation.SetBitrate(sm.Bandwidth)
704   Иначе
706     Если (InBuilder->SelectedAudioVariantGroup >= 0)
708       Объявляет — FMultiVariantPlaylistHLS::FInternalTrackMetadata& tm = InPathway->AudioTracks.Emplace_GetRef();
709       Записывает в tm.Meta.ID значение TEXT("aud:")
710       Записывает в tm.Meta.Kind значение TEXT("main")
712       Записывает в tm.bIsVariant значение true
713       Вызывает AssignTracks(EStreamType::Audio, tm)
715     Иначе
718       Вызывает check(InBuilder->VideoGroupAssociatedAudio.Num())
719       Вызывает check(InBuilder->SelectedVideoVariantGroup < InBuilder->VideoGroupAssociatedAudio.Num())
724       Объявляет — TArray<FInternalBuilder::FVideoVariantAudio> va;
725       Цикл — for(int32 i=0; i<GroupStreamInfs.Num(); ++i)
727         Вызывает va.Emplace(InBuilder->VideoGroupAssociatedAudio[InBuilder->SelectedVideoVariantGroup][GroupStreamInfs[i].IndexOfSelfInArray])
728         Если (va.Last() != va[0])
730           Возвращает CreateError(FString::Printf(TEXT("Variant streams have inconsistent audio")), HLS::ERRCODE_PLAYLIST_SETUP_FAILED)
733       Если (va.Num() && !va[0].bHasNoAudio && !va[0].bIsEmpty)
735         Объявляет — FMultiVariantPlaylistHLS::FInternalTrackMetadata& tm = InPathway->AudioTracks.Emplace_GetRef();
736         Записывает в tm.bIsVariant значение true
737         Записывает в tm.Meta.ID значение TEXT("aud:")
738         Записывает в tm.Meta.Kind значение TEXT("main")
740         Если (va[0].VariantGroupIndex < 0)
743           Перебор — for(auto& siIt : GroupStreamInfs)
745             Если (siIt.Bandwidth > tm.Meta.HighestBandwidth)
747               Перебор — for(auto& ciIt : siIt.ParsedCodecs)
749                 Если (ciIt.IsAudioCodec())
751                   Записывает в tm.Meta.HighestBandwidth значение siIt.Bandwidth
752                   Записывает в tm.Meta.HighestBandwidthCodec значение ciIt
753                   Выходит из ближайшего цикла или switch — break;
759           Записывает в tm.Meta.HighestBandwidth значение HLS::kAssumedAudioBandwidth
760           Объявляет — FStreamMetadata& sm = tm.Meta.StreamDetails.Emplace_GetRef();
761           Вызывает sm.ID.Empty()
762           Записывает в sm.Bandwidth значение tm.Meta.HighestBandwidth
763           Записывает в sm.QualityIndex значение 0
764           Записывает в sm.CodecInformation значение tm.Meta.HighestBandwidthCodec
765           Вызывает sm.CodecInformation.SetBitrate(sm.Bandwidth)
767         Иначе
770           Вызывает check(va[0].VariantGroupIndex < InPathway->AudioOnlyVariantGroups.Num())
771           Вызывает check(InPathway->AudioOnlyVariantGroups[va[0].VariantGroupIndex].ParsedCodecs.Num())
772           Записывает в tm.AudioVariantGroupIndex значение va[0].VariantGroupIndex
773           Цикл — for(int nv=0; nv<InPathway->AudioOnlyVariantGroups[tm.AudioVariantGroupIndex].StreamInfIndices.Num(); ++nv)
775             Объявляет — FStreamMetadata& sm = tm.Meta.StreamDetails.Emplace_GetRef();
776             Записывает в sm.ID значение InPathway->StreamInfs[InPathway->AudioOnlyVariantGroups[tm.AudioVariantGroupIndex].StreamInfIndices[nv]].ID
777             Записывает в sm.Bandwidth значение InPathway->StreamInfs[InPathway->AudioOnlyVariantGroups[tm.AudioVariantGroupIndex].StreamInfIndices[nv]].Bandwidth
778             Записывает в sm.QualityIndex значение InPathway->StreamInfs[InPathway->AudioOnlyVariantGroups[tm.AudioVariantGroupIndex].StreamInfIndices[nv]].QualityIndex
779             Записывает в sm.CodecInformation значение InPathway->StreamInfs[InPathway->AudioOnlyVariantGroups[tm.AudioVariantGroupIndex].StreamInfIndices[nv]].ParsedCodecs[0]
780             Вызывает sm.CodecInformation.SetBitrate(sm.Bandwidth)
781             Если (sm.Bandwidth > tm.Meta.HighestBandwidth)
783               Записывает в tm.Meta.HighestBandwidth значение sm.Bandwidth
784               Записывает в tm.Meta.HighestBandwidthCodec значение sm.CodecInformation
794   Если (SubtitleGroups.Num())
796     Объявляет — const FMultiVariantPlaylistHLS::FRenditionGroup* rg = GetRenditionGroup(FMultiVariantPlaylistHLS::ERenditionGroupType::Subtitles, SubtitleGroups[0]);
797     Цикл — for(int32 i=0; i<rg->Renditions.Num(); ++i)
799       Объявляет — FMultiVariantPlaylistHLS::FInternalTrackMetadata& tm = InPathway->SubtitleTracks.Emplace_GetRef();
800       Перебор — for(auto& vvIt : GroupStreamInfs)
802         Вызывает tm.VideoVariantBaseIDs.Emplace(vvIt.ID)
804       Записывает в tm.Rendition значение rg->Renditions[i]
805       Записывает в tm.Meta.ID значение FString::Printf(TEXT("sub:%s:%s"), *SubtitleGroups[0], *rg->Renditions[i].Name)
806       Записывает в tm.Meta.Label значение rg->Renditions[i].Name
807       Записывает в tm.Meta.LanguageTagRFC5646 значение rg->Renditions[i].LanguageRFC5646
808       Записывает в tm.Meta.Kind значение TEXT("subtitles")
816       Записывает в tm.Meta.HighestBandwidth значение HLS::kAssumedSubtitleBandwidth
817       Записывает в tm.Meta.HighestBandwidthCodec значение rg->Renditions[i].ParsedCodecFromStreamInf
818       Объявляет — FStreamMetadata& sm = tm.Meta.StreamDetails.Emplace_GetRef();
819       Вызывает sm.ID.Empty()
820       Записывает в sm.Bandwidth значение tm.Meta.HighestBandwidth
821       Записывает в sm.QualityIndex значение 0
822       Записывает в sm.CodecInformation значение tm.Meta.HighestBandwidthCodec
823       Вызывает sm.CodecInformation.SetBitrate(sm.Bandwidth)
829 Цикл — for(int32 vgIdx=0; vgIdx<InPathway->VideoTracks.Num(); ++vgIdx)
831   Объявляет — FStreamCodecInformation HighestBandwidthCodec;
832   Объявляет — int32 HighestBandwidth = 0;
834   Операция — FMultiVariantPlaylistHLS::FInternalTrackMetadata& vg(InPathway->VideoTracks[vgIdx])
835   Цикл — for(int32 stIdx=0; stIdx<vg.Meta.StreamDetails.Num(); ++stIdx)
837     Если (Filter->CanDecodeStream(vg.Meta.StreamDetails[stIdx].CodecInformation))
839       Если (vg.Meta.StreamDetails[stIdx].Bandwidth > HighestBandwidth)
841         Записывает в HighestBandwidth значение vg.Meta.StreamDetails[stIdx].Bandwidth
842         Записывает в HighestBandwidthCodec значение vg.Meta.StreamDetails[stIdx].CodecInformation
845     Иначе
847       Вызывает vg.Meta.StreamDetails.RemoveAt(stIdx)
848       Операция — --stIdx
851   Если (vg.Meta.StreamDetails.Num())
853     Записывает в vg.Meta.HighestBandwidth значение HighestBandwidth
854     Записывает в vg.Meta.HighestBandwidthCodec значение HighestBandwidthCodec
856   Иначе
858     Вызывает InPathway->VideoTracks.RemoveAt(vgIdx)
859     Операция — --vgIdx
864 Объявляет — auto CreateAdaptationSet = [](TArray<TSharedPtrTS<FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet>>& OutAdaptationSets, const TArray<FMultiVariantPlaylistHLS::FInternalTrackMetadata>& InTrackMetadata) -> void { for(auto& tm : InTrackMetadata) { TSharedPtrTS<FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet> as = MakeSharedTS<FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet>(); as->ID = tm.Meta.ID; as->ListOfCodecs = tm.Meta.HighestBandwidthCodec.GetCodecSpecifierRFC6381(); as->LanguageTag = tm.Meta.LanguageTagRFC5646; int32 sIdx = 0; for(auto& sm : tm.Meta.StreamDetails) { TSharedPtrTS<FMultiVariantPlaylistHLS::FPlaybackAssetRepresentation> repr = MakeSharedTS<FMultiVariantPlaylistHLS::FPlaybackAssetRepresentation>(); repr->StreamCodecInformation = sm.CodecInformation; repr->Bandwidth = sm.Bandwidth; repr->QualityIndex = sm.QualityIndex; repr->ID = sm.ID.Len() ? sm.ID : FString::Printf(TEXT("/%d"), sIdx); as->Representations.Emplace(MoveTemp(repr)); ++sIdx; } OutAdaptationSets.Emplace(MoveTemp(as)); } };
887 Вызывает CreateAdaptationSet(InPathway->VideoAdaptationSets, InPathway->VideoTracks)
888 Вызывает CreateAdaptationSet(InPathway->AudioAdaptationSets, InPathway->AudioTracks)
889 Вызывает CreateAdaptationSet(InPathway->SubtitleAdaptationSets, InPathway->SubtitleTracks)
890 Возвращает FErrorDetail()
```

<a id="sym-445882"></a>

## Electra::FActiveHLSPlaylist::CreateTrackMetadata::__anon6b973a3a0502

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 497 · function

```
const FMultiVariantPlaylistHLS::FRenditionGroup * Electra::FActiveHLSPlaylist::CreateTrackMetadata::__anon6b973a3a0502(FMultiVariantPlaylistHLS::ERenditionGroupType InType, const FString& InName)
```

Лямбда AST · строки 497–506

```
496 Захват лямбды — [mvp=InFromMultiVariantPlaylist]
498 Цикл — for(int32 i=0, iMax=mvp->RenditionGroupsOfType[static_cast<int32>(InType)].Num(); i<iMax; ++i)
500   Если (mvp->RenditionGroupsOfType[static_cast<int32>(InType)][i] == InName)
502     Возвращает &mvp->RenditionGroupsOfType[static_cast<int32>(InType)][i]
505 Возвращает nullptr
```

<a id="sym-445883"></a>

## Electra::FActiveHLSPlaylist::CreateTrackMetadata::__anon6b973a3a0602

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 571 · function

```
void Electra::FActiveHLSPlaylist::CreateTrackMetadata::__anon6b973a3a0602(EStreamType InType, FMultiVariantPlaylistHLS::FInternalTrackMetadata& tm)
```

Лямбда AST · строки 571–593

```
570 Захват лямбды — [&]
572 Цикл — for(int32 ns=0; ns<GroupStreamInfs.Num(); ++ns)
574   Объявляет — FStreamMetadata& sm = tm.Meta.StreamDetails.Emplace_GetRef();
575   Записывает в sm.ID значение GroupStreamInfs[ns].ID
576   Записывает в sm.Bandwidth значение GroupStreamInfs[ns].Bandwidth
577   Записывает в sm.QualityIndex значение GroupStreamInfs[ns].QualityIndex
578   Цикл — for(int32 nc=0; nc<GroupStreamInfs[ns].ParsedCodecs.Num(); ++nc)
580     Если (GroupStreamInfs[ns].ParsedCodecs[nc].IsCodec(InType))
582       Записывает в sm.CodecInformation значение GroupStreamInfs[ns].ParsedCodecs[nc]
583       Вызывает sm.CodecInformation.SetBitrate(sm.Bandwidth)
584       Выходит из ближайшего цикла или switch — break;
587   Если (sm.Bandwidth > tm.Meta.HighestBandwidth)
589     Записывает в tm.Meta.HighestBandwidth значение sm.Bandwidth
590     Записывает в tm.Meta.HighestBandwidthCodec значение sm.CodecInformation
```

<a id="sym-445884"></a>

## Electra::FActiveHLSPlaylist::CreateTrackMetadata::__anon6b973a3a0702

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 865 · function

```
void Electra::FActiveHLSPlaylist::CreateTrackMetadata::__anon6b973a3a0702(TArray<TSharedPtrTS<FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet>>& OutAdaptationSets, const TArray<FMultiVariantPlaylistHLS::FInternalTrackMetadata>& InTrackMetadata)
```

Лямбда AST · строки 865–886

```
864 Захват лямбды — []
866 Перебор — for(auto& tm : InTrackMetadata)
868   Объявляет — TSharedPtrTS<FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet> as = MakeSharedTS<FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet>();
869   Записывает в as->ID значение tm.Meta.ID
870   Записывает в as->ListOfCodecs значение tm.Meta.HighestBandwidthCodec.GetCodecSpecifierRFC6381()
871   Записывает в as->LanguageTag значение tm.Meta.LanguageTagRFC5646
872   Объявляет — int32 sIdx = 0;
873   Перебор — for(auto& sm : tm.Meta.StreamDetails)
875     Объявляет — TSharedPtrTS<FMultiVariantPlaylistHLS::FPlaybackAssetRepresentation> repr = MakeSharedTS<FMultiVariantPlaylistHLS::FPlaybackAssetRepresentation>();
877     Записывает в repr->StreamCodecInformation значение sm.CodecInformation
878     Записывает в repr->Bandwidth значение sm.Bandwidth
879     Записывает в repr->QualityIndex значение sm.QualityIndex
880     Записывает в repr->ID значение sm.ID.Len() ? sm.ID : FString::Printf(TEXT("/%d"), sIdx)
881     Вызывает as->Representations.Emplace(MoveTemp(repr))
882     Операция — ++sIdx
884   Вызывает OutAdaptationSets.Emplace(MoveTemp(as))
```

<a id="sym-445885"></a>

## Electra::FActiveHLSPlaylist::GetAllMediaPlaylistLoadRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 894 · function

```
void Electra::FActiveHLSPlaylist::GetAllMediaPlaylistLoadRequests(TArray<TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe>> & OutPlaylistLoadRequests,EStreamType InForType)
```

AST · строки 894–945

```
898 Если (!TimelineMediaAsset.IsValid())
900   Завершает вызов без значения
903 Объявляет — auto Pwy = TimelineMediaAsset->GetCurrentPathway();
905 Объявляет — FErrorDetail Result;
906 Объявляет — TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe> PlaylistLoadRequest;
907 Если (InForType == EStreamType::Video && Pwy->VideoTracks.Num())
909   Объявляет — const int32 kTrack = 0;
910   Цикл — for(int32 i=0,iMax=Pwy->VideoTracks[kTrack].Meta.StreamDetails.Num(); i<iMax; ++i)
912     Записывает в Result значение TimelineMediaAsset->GetVariantPlaylist(PlaylistLoadRequest, PlayerSessionServices, EStreamType::Video, Pwy, kTrack, i, 0, 0)
913     Если (Result.IsOK() && PlaylistLoadRequest.IsValid())
915       Вызывает OutPlaylistLoadRequests.Emplace(MoveTemp(PlaylistLoadRequest))
919 Иначе
919   Если (InForType == EStreamType::Audio && Pwy->AudioTracks.Num())
921     Объявляет — const int32 kTrack = 0;
922     Цикл — for(int32 i=0,iMax=Pwy->AudioTracks[kTrack].Meta.StreamDetails.Num(); i<iMax; ++i)
925       Записывает в Result значение TimelineMediaAsset->GetVariantPlaylist(PlaylistLoadRequest, PlayerSessionServices, EStreamType::Audio, Pwy, kTrack, i, 0, 0)
926       Если (Result.IsOK() && PlaylistLoadRequest.IsValid())
928         Вызывает OutPlaylistLoadRequests.Emplace(MoveTemp(PlaylistLoadRequest))
932   Иначе
932     Если (InForType == EStreamType::Subtitle && Pwy->SubtitleTracks.Num())
934       Объявляет — const int32 kTrack = 0;
935       Цикл — for(int32 i=0,iMax=Pwy->SubtitleTracks[kTrack].Meta.StreamDetails.Num(); i<iMax; ++i)
938         Записывает в Result значение TimelineMediaAsset->GetVariantPlaylist(PlaylistLoadRequest, PlayerSessionServices, EStreamType::Subtitle, Pwy, kTrack, i, 0, 0)
939         Если (Result.IsOK() && PlaylistLoadRequest.IsValid())
941           Вызывает OutPlaylistLoadRequests.Emplace(MoveTemp(PlaylistLoadRequest))
```

<a id="sym-445886"></a>

## Electra::FActiveHLSPlaylist::GetInitialVariantPlaylistLoadRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 948 · function

```
FErrorDetail Electra::FActiveHLSPlaylist::GetInitialVariantPlaylistLoadRequests(TArray<TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe>> & OutPlaylistLoadRequests,IPlayerSessionServices * InPlayerSessionServices)
```

AST · строки 948–986

```
951 Объявляет — auto Pwy = TimelineMediaAsset->GetCurrentPathway();
952 Если (!Pwy.IsValid() || (!Pwy->VideoAdaptationSets.Num() && !Pwy->AudioAdaptationSets.Num()))
954   Возвращает CreateError(FString::Printf(TEXT("Nothing usable found in multivariant playlist")), HLS::ERRCODE_PLAYLIST_SETUP_FAILED)
957 Объявляет — FErrorDetail Result;
958 Объявляет — TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe> PlaylistLoadRequest;
959 Объявляет — TArray<FString> URLs;
960 Объявляет — bool bIsPrimary = true;
961 Если (Pwy->VideoAdaptationSets.Num())
963   Записывает в Result значение TimelineMediaAsset->GetVariantPlaylist(PlaylistLoadRequest, InPlayerSessionServices, EStreamType::Video, Pwy, 0, 0, 0, 0)
964   Если (Result.IsOK() && PlaylistLoadRequest.IsValid())
966     Записывает в PlaylistLoadRequest->bIsPrimaryPlaylist значение bIsPrimary
967     Записывает в PlaylistLoadRequest->PlaylistInfo.StreamType значение EStreamType::Video
968     Вызывает URLs.Emplace(PlaylistLoadRequest->ResourceRequest->GetURL())
969     Вызывает OutPlaylistLoadRequests.Emplace(MoveTemp(PlaylistLoadRequest))
970     Записывает в bIsPrimary значение false
973 Если (Result.IsOK() && Pwy->AudioAdaptationSets.Num())
975   Записывает в Result значение TimelineMediaAsset->GetVariantPlaylist(PlaylistLoadRequest, InPlayerSessionServices, EStreamType::Audio, Pwy, 0, 0, 0, 0)
976   Если (Result.IsOK() && PlaylistLoadRequest.IsValid() && !URLs.Contains(PlaylistLoadRequest->ResourceRequest->GetURL()))
978     Записывает в PlaylistLoadRequest->bIsPrimaryPlaylist значение bIsPrimary
979     Записывает в PlaylistLoadRequest->PlaylistInfo.StreamType значение EStreamType::Audio
980     Вызывает URLs.Emplace(PlaylistLoadRequest->ResourceRequest->GetURL())
981     Вызывает OutPlaylistLoadRequests.Emplace(MoveTemp(PlaylistLoadRequest))
982     Записывает в bIsPrimary значение false
985 Возвращает Result
```

<a id="sym-445887"></a>

## Electra::FActiveHLSPlaylist::UpdateWithMediaPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 988 · function

```
void Electra::FActiveHLSPlaylist::UpdateWithMediaPlaylist(TSharedPtr<FMediaPlaylistAndStateHLS,ESPMode::ThreadSafe> InMediaPlaylist,bool bIsPrimary,bool bIsUpdate)
```

AST · строки 988–992

```
990 Вызывает check(TimelineMediaAsset)
991 Вызывает TimelineMediaAsset->UpdateWithMediaPlaylist(InMediaPlaylist, bIsPrimary, bIsUpdate)
```

<a id="sym-445888"></a>

## Electra::FActiveHLSPlaylist::GetNewMediaPlaylistLoadRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 994 · function

```
void Electra::FActiveHLSPlaylist::GetNewMediaPlaylistLoadRequests(TArray<TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe>> & OutPlaylistLoadRequests)
```

AST · строки 994–1001

```
996 Вызывает check(TimelineMediaAsset)
997 Если (TimelineMediaAsset.IsValid())
999   Возвращает TimelineMediaAsset->GetNewMediaPlaylistLoadRequests(OutPlaylistLoadRequests)
```

<a id="sym-445889"></a>

## Electra::FActiveHLSPlaylist::GetActiveMediaPlaylists

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 1003 · function

```
void Electra::FActiveHLSPlaylist::GetActiveMediaPlaylists(TArray<TSharedPtr<FMediaPlaylistAndStateHLS,ESPMode::ThreadSafe>> & OutActivePlaylists,const FTimeValue & InNow)
```

AST · строки 1003–1031

```
1005 Объявляет — TArray<TSharedPtrTS<FPlayPeriod>> Periods;
1006 Вызывает RequestedPeriodsLock.Lock()
1007 Цикл — for(int32 i=0; i<RequestedPeriods.Num(); ++i)
1009   Объявляет — TSharedPtrTS<FPlayPeriod> p = RequestedPeriods[i].Pin();
1010   Если (p.IsValid())
1012     Вызывает Periods.Emplace(MoveTemp(p))
1014   Иначе
1016     Вызывает RequestedPeriods.RemoveAt(i)
1017     Операция — --i
1020 Вызывает RequestedPeriodsLock.Unlock()
1021 Перебор — for(auto& pIt : Periods)
1023   Вызывает pIt->GetActiveMediaPlaylists(OutActivePlaylists)
1027 Если (TimelineMediaAsset.IsValid())
1029   Вызывает TimelineMediaAsset->UpdateActiveMediaPlaylists(OutActivePlaylists, InNow)
```

<a id="sym-445890"></a>

## Electra::FActiveHLSPlaylist::GetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 1034 · function

```
FTimeRange Electra::FActiveHLSPlaylist::GetPlaybackRange(EPlaybackRangeType InRangeType) const
```

AST · строки 1034–1048

```
1036 Вызывает check(TimelineMediaAsset)
1037 Объявляет — FTimeRange Range = TimelineMediaAsset->GetPlaybackRangeFromURL(InRangeType);
1039 Если (Range.Start.IsValid())
1041   Объявляет — FTimeRange AvailableTimeRange = GetTotalTimeRange();
1042   Если (AvailableTimeRange.Start.IsValid() && Range.Start < AvailableTimeRange.Start)
1044     Записывает в Range.Start значение AvailableTimeRange.Start
1047 Возвращает Range
```

<a id="sym-445891"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetSeekableTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 1051 · function

```
FTimeRange Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetSeekableTimeRange() const
```

Границы Ctags · строки 1051–1060

```
1053 Объявляет — FTimeRange tr = GetTimeRange();
1054 Обновляет tr.End операцией -= с GetDesiredLiveLatency()
1055 Если (tr.End < tr.Start)
1057   Записывает в tr.End значение tr.Start
1059 Возвращает tr
```

<a id="sym-445892"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetDesiredLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 1063 · function

```
FTimeValue Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetDesiredLiveLatency() const
```

Границы Ctags · строки 1063–1107

```
1065 Если (ReplayEvent.bIsReplay)
1067   Возвращает ReplayEvent.SuggestedPresentationDelay.IsValid() ? ReplayEvent.SuggestedPresentationDelay : TargetDuration * 3
1071 Если (PlaylistType == FPlaylistParserHLS::EPlaylistType::VOD || bHasEndList)
1073   Возвращает FTimeValue::GetZero()
1089 Объявляет — FTimeValue ll = ServerControl.HoldBack;
1090 Если (!ll.IsValid())
1092   Записывает в ll значение TargetDuration * 3
1096 Если (Duration - ll < TargetDuration * 3 / 2)
1098   Записывает в ll значение TargetDuration * 2
1102 Если (ll >= Duration)
1104   Записывает в ll значение Duration / 2
1106 Возвращает ll
```

<a id="sym-445893"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::CalculateCurrentLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 1109 · function

```
FTimeValue Electra::FActiveHLSPlaylist::FTimelineMediaAsset::CalculateCurrentLiveLatency(const FTimeValue & InCurrentPlaybackPosition,const FTimeValue & InEncoderLatency)
```

Границы Ctags · строки 1109–1145

```
1111 Объявляет — FTimeValue LiveLatency;
1112 Если ((ReplayEvent.bIsReplay && !ReplayEvent.bIsStaticEvent) || (PlaylistType != FPlaylistParserHLS::EPlaylistType::VOD && !bHasEndList))
1114   Объявляет — FTimeValue Now = PlayerSessionServices->GetSynchronizedUTCTime()->GetTime();
1117   Если (bHasProgramDateTime)
1119     Записывает в LiveLatency значение Now - InCurrentPlaybackPosition
1121   Иначе
1123     Записывает в LiveLatency значение GetDesiredLiveLatency()
1125     Вызывает InternalMediaTimelineLock.Lock()
1126     Объявляет — FInternalMediaTimeline tl(InternalMediaTimeline);
1127     Вызывает InternalMediaTimelineLock.Unlock()
1128     Если (tl.InitialOffsetFromNow.IsValid())
1134       Объявляет — FTimeRange tr;
1135       Записывает в tr.End значение Now + tl.InitialOffsetFromNow
1136       Записывает в tr.Start значение tr.End - Duration
1137       Если (InCurrentPlaybackPosition >= tr.Start)
1139         Записывает в LiveLatency значение Now + tl.InitialOffsetFromNow - InCurrentPlaybackPosition
1144 Возвращает LiveLatency
```

<a id="sym-445894"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::CalculatePlaylistTimeOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 1147 · function

```
FTimeValue Electra::FActiveHLSPlaylist::FTimelineMediaAsset::CalculatePlaylistTimeOffset(const TSharedPtr<FMediaPlaylistHLS,ESPMode::ThreadSafe> & InPlaylist)
```

Границы Ctags · строки 1147–1179

```
1149 Объявляет — FTimeValue tv;
1150 Вызывает tv.SetToZero()
1151 Если (InitialPlaylistType == FPlaylistParserHLS::EPlaylistType::VOD || bInitialHasEndList)
1153   Если (bHasProgramDateTime)
1157     Ветка препроцессора — #if 0
1158       Записывает в tv значение FTimeValue::GetZero() - InitialFirstProgramDateTime
1159       Ветка препроцессора — #else
1160         Вызывает tv.SetToZero()
1164 Иначе
1166   Объявляет — const FTimeValue Now = PlayerSessionServices->GetSynchronizedUTCTime()->GetTime();
1167   Если (bHasProgramDateTime)
1169     Записывает в tv значение Now - InitialFirstProgramDateTime
1171     Вызывает check(InPlaylist.IsValid() && InPlaylist->MediaSegments.Num())
1172     Если (InPlaylist.IsValid() && InPlaylist->MediaSegments.Num())
1174       Записывает в tv значение Now - InPlaylist->MediaSegments.Last().ProgramDateTime
1178 Возвращает tv
```

<a id="sym-445895"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::CalculateStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 1181 · function

```
FTimeValue Electra::FActiveHLSPlaylist::FTimelineMediaAsset::CalculateStartTime(const TSharedPtr<FMediaPlaylistHLS,ESPMode::ThreadSafe> & InPlaylist)
```

Границы Ctags с фрагментами · строки 1181–1279

```
1183 Объявляет — FTimeValue tv;
1184 Объявляет — const FStartTimeHLS& StartTime(InPlaylist->StartTime);
1185 Если (!ReplayEvent.bIsReplay && StartTime.Offset.IsValid())
1187   Объявляет — FTimeRange tr = GetTimeRange();
1190   Если (StartTime.Offset >= FTimeValue::GetZero() && bHasProgramDateTime)
1192     Объявляет — FTimeValue DurLimit = Duration * 10;
1193     Если ((StartTime.Offset > DurLimit && DurLimit < FirstProgramDateTime+BaseTimeOffset) || (StartTime.Offset > FirstProgramDateTime+BaseTimeOffset))
1195       Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("EXT-X-START has a bad value of %.4f"), StartTime.Offset.GetAsSeconds()))
1196       Возвращает tv
1200   Если (StartTime.bPrecise)
1203     Если (tr.IsValid())
1205       Записывает в tv значение (StartTime.Offset >= FTimeValue::GetZero() ? tr.Start : tr.End) + StartTime.Offset
1206       Если (tv < tr.Start)
1208         Записывает в tv значение tr.Start
1210       Иначе
1210         Если (tv > tr.End)
1212           Записывает в tv значение tr.End
1216   Иначе
1237     Если (InPlaylist->MediaSegments.Num())
1240       Если (StartTime.Offset >= FTimeValue::GetZero())
1242         Объявляет — FTimeValue st = InPlaylist->MediaSegments[0].ProgramDateTime + StartTime.Offset;
1243         Цикл — for(int32 i=0,iMax=InPlaylist->MediaSegments.Num(); i<iMax; ++i)
1245           Если (st <= InPlaylist->MediaSegments[i].ProgramDateTime + InPlaylist->MediaSegments[i].Duration)
1247             Записывает в tv значение InPlaylist->MediaSegments[i].ProgramDateTime
1248             Выходит из ближайшего цикла или switch — break;
1252         Если (!tv.IsValid())
1254           Записывает в tv значение InPlaylist->MediaSegments.Last().ProgramDateTime + InPlaylist->MediaSegments.Last().Duration
1257       Иначе
1259         Объявляет — FTimeValue st = InPlaylist->MediaSegments.Last().ProgramDateTime + InPlaylist->MediaSegments.Last().Duration + StartTime.Offset;
1260         Цикл — for(int32 i=InPlaylist->MediaSegments.Num()-1; i>=0; --i)
1262           Если (InPlaylist->MediaSegments[i].ProgramDateTime <= st)
1264             Записывает в tv значение InPlaylist->MediaSegments[i].ProgramDateTime
1265             Выходит из ближайшего цикла или switch — break;
1269         Если (!tv.IsValid())
1271           Записывает в tv значение InPlaylist->MediaSegments[0].ProgramDateTime
1277 Обновляет tv операцией += с BaseTimeOffset
1278 Возвращает tv
```

<a id="sym-445896"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::UpdateWithMediaPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 1281 · function

```
void Electra::FActiveHLSPlaylist::FTimelineMediaAsset::UpdateWithMediaPlaylist(TSharedPtr<FMediaPlaylistAndStateHLS,ESPMode::ThreadSafe> InMediaPlaylist,bool bIsPrimary,bool bIsUpdate)
```

Границы Ctags · строки 1281–1339

```
1283 Если (!InMediaPlaylist.IsValid())
1285   Завершает вызов без значения
1287 Объявляет — TSharedPtr<FMediaPlaylistHLS, ESPMode::ThreadSafe> mp(InMediaPlaylist->GetPlaylist());
1288 Если (!mp.IsValid())
1290   Завершает вызов без значения
1293 Если (bIsPrimary)
1295   Если (!bIsUpdate)
1297     Записывает в ServerControl значение mp->ServerControl
1298     Записывает в InitialFirstProgramDateTime значение FirstProgramDateTime = mp->FirstProgramDateTime
1299     Записывает в TargetDuration значение mp->TargetDuration
1300     Записывает в Duration значение mp->Duration
1301     Записывает в InitialPlaylistType значение PlaylistType = mp->PlaylistType
1302     Записывает в bInitialHasEndList значение bHasEndList = mp->bHasEndList
1303     Записывает в bHasProgramDateTime значение mp->bHasProgramDateTime
1304     Вызывает check(!bHasProgramDateTime || (bHasProgramDateTime && FirstProgramDateTime.IsValid()))
1305     Записывает в MultiVariantURLFragmentComponents значение InMediaPlaylist->MultiVariantURLFragmentComponents
1306     Записывает в ReplayEventParams значение InMediaPlaylist->ReplayEventParams
1308     Записывает в BaseTimeOffset значение CalculatePlaylistTimeOffset(mp)
1309     Вызывает TransformIntoReplayEvent()
1310     Объявляет — FTimeValue StartAt = CalculateStartTime(mp);
1312     Записывает в DefaultStartAndEndTime значение GetPlaybackRangeFromURL(IManifest::EPlaybackRangeType::TemporaryPlaystartRange)
1314     Если (!DefaultStartAndEndTime.IsValid() && StartAt.IsValid())
1316       Записывает в DefaultStartAndEndTime.Start значение StartAt
1319   Иначе
1321     Записывает в FirstProgramDateTime значение mp->FirstProgramDateTime
1322     Записывает в Duration значение mp->Duration
1323     Записывает в PlaylistType значение mp->PlaylistType
1324     Записывает в bHasEndList значение mp->bHasEndList
1326     Если ((bHasEndList && !bInitialHasEndList) || (PlaylistType == FPlaylistParserHLS::EPlaylistType::VOD && InitialPlaylistType != FPlaylistParserHLS::EPlaylistType::VOD))
1328       Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Info, FString::Printf(TEXT("Playlist has transitioned to static")))
1329       Записывает в TimePlaylistTransitionedToStatic значение PlayerSessionServices->GetSynchronizedUTCTime()->GetTime()
1335 Вызывает MediaPlaylistsLock.Lock()
1336 Вызывает MediaPlaylists.RemoveAll([Url=InMediaPlaylist->URL](const TSharedPtr<FMediaPlaylistAndStateHLS, ESPMode::ThreadSafe>& In){return In->URL.Equals(Url);})
1337 Вызывает MediaPlaylists.Emplace(MoveTemp(InMediaPlaylist))
1338 Вызывает MediaPlaylistsLock.Unlock()
```

<a id="sym-445897"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::UpdateWithMediaPlaylist::__anon6b973a3a0802

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 1336 · function

```
Electra::FActiveHLSPlaylist::FTimelineMediaAsset::UpdateWithMediaPlaylist::__anon6b973a3a0802(const TSharedPtr<FMediaPlaylistAndStateHLS, ESPMode::ThreadSafe>& In)
```

Лямбда AST · строки 1336–1336

```
1336 Захват лямбды — [Url=InMediaPlaylist->URL]
1336 Возвращает In->URL.Equals(Url)
```

<a id="sym-445898"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetPlaybackRangeFromURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 1341 · function

```
FTimeRange Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetPlaybackRangeFromURL(EPlaybackRangeType InRangeType) const
```

Границы Ctags · строки 1341–1421

```
1343 Объявляет — FTimeRange FromTo;
1346 Объявляет — FString Time;
1347 Цикл — for(int32 i=0,iMax=MultiVariantURLFragmentComponents.Num(); i<iMax; ++i)
1349   Если (InRangeType == IManifest::EPlaybackRangeType::TemporaryPlaystartRange)
1351     Если (MultiVariantURLFragmentComponents[i].Name.Equals(TEXT("t")))
1353       Записывает в Time значение MultiVariantURLFragmentComponents[i].Value
1356   Иначе
1356     Если (InRangeType == IManifest::EPlaybackRangeType::LockedPlaybackRange)
1358       Если (MultiVariantURLFragmentComponents[i].Name.Equals(TEXT("r")))
1360         Записывает в Time значение MultiVariantURLFragmentComponents[i].Value
1364 Если (Time.IsEmpty())
1366   Возвращает FromTo
1369 Если (InRangeType == IManifest::EPlaybackRangeType::TemporaryPlaystartRange && Time.Equals(TEXT("posix:now")))
1371   Объявляет — FTimeValue Now = PlayerSessionServices->GetSynchronizedUTCTime()->GetTime();
1374   Если (ReplayEvent.bIsReplay)
1376     Если (ReplayEvent.bIsStaticEvent)
1378       Записывает в FromTo.Start значение Now
1380     Иначе
1386       Вызывает FromTo.Start.SetToInvalid()
1390 Иначе
1392   Объявляет — const TCHAR* const TimeDelimiter = TEXT(",");
1393   Объявляет — TArray<FString> TimeRange;
1394   Объявляет — FTimeValue Offset;
1395   Вызывает Time.ParseIntoArray(TimeRange, TimeDelimiter, false)
1396   Если (TimeRange.Num() && !TimeRange[0].IsEmpty())
1398     Если (RFC2326::ParseNPTTime(Offset, TimeRange[0]))
1400       Если (!FromTo.Start.IsValid())
1402         Записывает в FromTo.Start значение Offset
1404       Иначе
1406         Обновляет FromTo.Start операцией += с Offset
1410   Если (TimeRange.Num() > 1 && !TimeRange[1].IsEmpty())
1412     Если (RFC2326::ParseNPTTime(Offset, TimeRange[1]))
1414       Записывает в FromTo.End значение Offset
1417   Обновляет FromTo.Start операцией += с BaseTimeOffset
1418   Обновляет FromTo.End операцией += с BaseTimeOffset
1420 Возвращает FromTo
```

<a id="sym-445899"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetNewMediaPlaylistLoadRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 1423 · function

```
void Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetNewMediaPlaylistLoadRequests(TArray<TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe>> & OutPlaylistLoadRequests)
```

Границы Ctags · строки 1423–1429

```
1425 Вызывает MediaPlaylistsLock.Lock()
1426 Вызывает OutPlaylistLoadRequests.Append(NewMediaPlaylistLoadRequests)
1427 Вызывает NewMediaPlaylistLoadRequests.Empty()
1428 Вызывает MediaPlaylistsLock.Unlock()
```

<a id="sym-445900"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::AddNewMediaPlaylistLoadRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 1431 · function

```
void Electra::FActiveHLSPlaylist::FTimelineMediaAsset::AddNewMediaPlaylistLoadRequests(const TArray<TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe>> & InNewPlaylistLoadRequests)
```

Границы Ctags · строки 1431–1444

```
1433 Вызывает MediaPlaylistsLock.Lock()
1434 Перебор — for(auto& It : InNewPlaylistLoadRequests)
1436   Вызывает check(It->ResourceRequest.IsValid())
1437   Объявляет — TSharedPtr<FMediaPlaylistAndStateHLS, ESPMode::ThreadSafe> NewPendingList = MakeShared<FMediaPlaylistAndStateHLS, ESPMode::ThreadSafe>();
1438   Записывает в NewPendingList->PlaylistState значение FMediaPlaylistAndStateHLS::EPlaylistState::Requested
1439   Записывает в NewPendingList->URL значение It->ResourceRequest->GetURL()
1440   Вызывает MediaPlaylists.Emplace(MoveTemp(NewPendingList))
1441   Вызывает NewMediaPlaylistLoadRequests.Emplace(It)
1443 Вызывает MediaPlaylistsLock.Unlock()
```

<a id="sym-445901"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::UpdateActiveMediaPlaylists

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 1446 · function

```
void Electra::FActiveHLSPlaylist::FTimelineMediaAsset::UpdateActiveMediaPlaylists(const TArray<TSharedPtr<FMediaPlaylistAndStateHLS,ESPMode::ThreadSafe>> & InActiveMediaPlaylist,const FTimeValue & InNow)
```

Границы Ctags · строки 1446–1461

```
1452 Вызывает MediaPlaylistsLock.Lock()
1453 Цикл — for(int32 i=0; i<MediaPlaylists.Num(); ++i)
1455   Если (!InActiveMediaPlaylist.Contains(MediaPlaylists[i]) && MediaPlaylists[i]->TimeAtWhichToReload.IsValid() && InNow > MediaPlaylists[i]->TimeAtWhichToReload)
1457     Вызывает MediaPlaylists[i]->ClearPlaylist()
1460 Вызывает MediaPlaylistsLock.Unlock()
```

<a id="sym-445902"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetExistingMediaPlaylistFromLoadRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 1466 · function

```
TSharedPtr<FMediaPlaylistAndStateHLS,ESPMode::ThreadSafe> Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetExistingMediaPlaylistFromLoadRequest(TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe> InPlaylistLoadRequest)
```

Границы Ctags · строки 1466–1478

```
1468 Объявляет — TSharedPtr<FMediaPlaylistAndStateHLS, ESPMode::ThreadSafe> Playlist;
1469 Объявляет — TSharedPtr<FMediaPlaylistAndStateHLS, ESPMode::ThreadSafe>* PlaylistPtr = nullptr;
1470 Вызывает MediaPlaylistsLock.Lock()
1471 Записывает в PlaylistPtr значение MediaPlaylists.FindByPredicate([Url=InPlaylistLoadRequest->ResourceRequest->GetURL()](const TSharedPtr<FMediaPlaylistAndStateHLS, ESPMode::ThreadSafe>& In){return In->URL.Equals(Url);})
1472 Если (PlaylistPtr)
1474   Записывает в Playlist значение *PlaylistPtr
1476 Вызывает MediaPlaylistsLock.Unlock()
1477 Возвращает Playlist
```

<a id="sym-445903"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetExistingMediaPlaylistFromLoadRequest::__anon6b973a3a0902

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 1471 · function

```
Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetExistingMediaPlaylistFromLoadRequest::__anon6b973a3a0902(const TSharedPtr<FMediaPlaylistAndStateHLS, ESPMode::ThreadSafe>& In)
```

Лямбда AST · строки 1471–1471

```
1471 Захват лямбды — [Url=InPlaylistLoadRequest->ResourceRequest->GetURL()]
1471 Возвращает In->URL.Equals(Url)
```

<a id="sym-445904"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetVariantPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 1481 · function

```
FErrorDetail Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetVariantPlaylist(TSharedPtr<FLoadRequestHLSPlaylist,ESPMode::ThreadSafe> & OutPlaylistLoadRequest,IPlayerSessionServices * InPlayerSessionServices,EStreamType InStreamType,const TSharedPtrTS<FMultiVariantPlaylistHLS::FPathwayStreamInfs> & InPathway,int32 InTrackIndex,int32 InStreamIndex,int32 InMainTrackIndex,int32 InMainStreamIndex)
```

Границы Ctags · строки 1481–1674

```
1483 Объявляет — auto GetTimeoutValue = [pss=InPlayerSessionServices](const FName& InOptionName, int32 InDefaultValueMillisec) -> FTimeValue { return pss->GetOptionValue(InOptionName).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(InDefaultValueMillisec)); };
1488 Объявляет — const TArray<FMultiVariantPlaylistHLS::FInternalTrackMetadata>* Tracks = nullptr;
1489 Объявляет — const TArray<TSharedPtrTS<FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet>>* AdaptationSets = nullptr;
1490 Выбор ветви — switch(InStreamType)
1492   Ветка EStreamType::Video
1494     Записывает в Tracks значение &InPathway->VideoTracks
1495     Записывает в AdaptationSets значение &InPathway->VideoAdaptationSets
1496     Выходит из ближайшего цикла или switch — break;
1498   Ветка EStreamType::Audio
1500     Записывает в Tracks значение &InPathway->AudioTracks
1501     Записывает в AdaptationSets значение &InPathway->AudioAdaptationSets
1502     Выходит из ближайшего цикла или switch — break;
1504   Ветка EStreamType::Subtitle
1506     Записывает в Tracks значение &InPathway->SubtitleTracks
1507     Записывает в AdaptationSets значение &InPathway->SubtitleAdaptationSets
1508     Выходит из ближайшего цикла или switch — break;
1510   Ветка default
1512     Возвращает FErrorDetail()
1515 Если (InTrackIndex >= Tracks->Num())
1517   Возвращает CreateError(FString::Printf(TEXT("Invalid %s track index %d"), GetStreamTypeName(InStreamType), InTrackIndex), HLS::ERRCODE_PLAYLIST_SETUP_FAILED)
1519 Объявляет — const FMultiVariantPlaylistHLS::FInternalTrackMetadata& tm = (*Tracks)[InTrackIndex];
1520 Если (InStreamIndex >= tm.Meta.StreamDetails.Num())
1522   Возвращает CreateError(FString::Printf(TEXT("Invalid %s stream index %d for track index %d"), GetStreamTypeName(InStreamType), InStreamIndex, InTrackIndex), HLS::ERRCODE_PLAYLIST_SETUP_FAILED)
1525 Объявляет — TSharedPtrTS<FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet> AdaptationSet = (*AdaptationSets)[InTrackIndex];
1526 Объявляет — TSharedPtrTS<IPlaybackAssetRepresentation> Representation;
1527 Объявляет — const FStreamMetadata& sm = tm.Meta.StreamDetails[InStreamIndex];
1530 Объявляет — FString VariantID;
1532 Если (tm.bIsVariant)
1534   Записывает в VariantID значение sm.ID
1536   Если (VariantID.IsEmpty())
1538     Если (InStreamType == EStreamType::Audio || InStreamType == EStreamType::Subtitle)
1540       Возвращает GetVariantPlaylist(OutPlaylistLoadRequest, InPlayerSessionServices, EStreamType::Video, InPathway, InMainTrackIndex, InMainStreamIndex, -1, -1)
1542     Иначе
1544       Возвращает CreateError(FString::Printf(TEXT("Internal error. No ID on stream metadata")), HLS::ERRCODE_PLAYLIST_SETUP_FAILED)
1548 Иначе
1551   Если (InStreamType == EStreamType::Video && tm.VideoVariantBaseIDs.Num())
1553     Вызывает check(tm.VideoVariantBaseIDs.Num() == tm.Meta.StreamDetails.Num())
1554     Записывает в VariantID значение tm.VideoVariantBaseIDs[InStreamIndex]
1556   Иначе
1558     Вызывает check(tm.Rendition.IsSet())
1559     Записывает в VariantID значение sm.ID
1560     Если (VariantID.IsEmpty())
1562       Вызывает check(tm.VideoVariantBaseIDs.Num())
1563       Записывает в VariantID значение tm.VideoVariantBaseIDs[0]
1569 Объявляет — const FMultiVariantPlaylistHLS::FStreamInf* si = nullptr;
1570 Цикл — for(int32 vIdx=0; vIdx<InPathway->StreamInfs.Num(); ++vIdx)
1572   Если (InPathway->StreamInfs[vIdx].ID.Equals(VariantID))
1574     Записывает в si значение &InPathway->StreamInfs[vIdx]
1575     Записывает в Representation значение AdaptationSet->GetRepresentationByUniqueIdentifier(VariantID)
1576     Выходит из ближайшего цикла или switch — break;
1579 Если (!si)
1581   Возвращает CreateError(FString::Printf(TEXT("Variant stream \"%s\" not found for pathway \"%s\""), *VariantID, *InPathway->PathwayID), HLS::ERRCODE_PLAYLIST_SETUP_FAILED)
1585 Объявляет — FString URL;
1586 Если (tm.bIsVariant)
1588   Записывает в URL значение si->URI
1590 Иначе
1593   Объявляет — const TArray<FMultiVariantPlaylistHLS::FRenditionGroup>* RenditionGroups = nullptr;
1594   Объявляет — FString GroupName;
1595   Выбор ветви — switch(InStreamType)
1597     Ветка EStreamType::Video
1599       Записывает в GroupName значение si->VideoGroup
1600       Записывает в RenditionGroups значение &MultiVariantPlaylist->RenditionGroupsOfType[static_cast<int32>(FMultiVariantPlaylistHLS::ERenditionGroupType::Video)]
1601       Выходит из ближайшего цикла или switch — break;
1603     Ветка EStreamType::Audio
1605       Записывает в GroupName значение si->AudioGroup
1606       Записывает в RenditionGroups значение &MultiVariantPlaylist->RenditionGroupsOfType[static_cast<int32>(FMultiVariantPlaylistHLS::ERenditionGroupType::Audio)]
1607       Выходит из ближайшего цикла или switch — break;
1609     Ветка EStreamType::Subtitle
1611       Записывает в GroupName значение si->SubtitleGroup
1612       Записывает в RenditionGroups значение &MultiVariantPlaylist->RenditionGroupsOfType[static_cast<int32>(FMultiVariantPlaylistHLS::ERenditionGroupType::Subtitles)]
1613       Выходит из ближайшего цикла или switch — break;
1615     Ветка default
1617       Возвращает FErrorDetail()
1620   Объявляет — const TArray<FMultiVariantPlaylistHLS::FRendition>* Renditions = nullptr;
1621   Цикл — for(int32 gIdx=0; gIdx<RenditionGroups->Num(); ++gIdx)
1623     Если ((*RenditionGroups)[gIdx] == GroupName)
1625       Записывает в Renditions значение &(*RenditionGroups)[gIdx].Renditions
1626       Выходит из ближайшего цикла или switch — break;
1629   Если (!Renditions)
1631     Возвращает CreateError(FString::Printf(TEXT("Rendition group \"%s\" not found"), *GroupName), HLS::ERRCODE_PLAYLIST_SETUP_FAILED)
1633   Объявляет — const FMultiVariantPlaylistHLS::FRendition* Rendition = nullptr;
1634   Цикл — for(int32 k=0; k<Renditions->Num(); ++k)
1636     Если ((*Renditions)[k].Name.Equals(tm.Meta.Label))
1638       Записывает в Rendition значение &(*Renditions)[k]
1639       Вызывает check(AdaptationSet->GetNumberOfRepresentations() > InStreamIndex)
1640       Записывает в Representation значение AdaptationSet->GetRepresentationByIndex(InStreamIndex)
1641       Выходит из ближайшего цикла или switch — break;
1644   Если (!Rendition)
1646     Возвращает CreateError(FString::Printf(TEXT("Rendition \"%s\" not found in group \"%s\""), *tm.Meta.Label, *GroupName), HLS::ERRCODE_PLAYLIST_SETUP_FAILED)
1648   Записывает в URL значение Rendition->URI
1650   Если (URL.IsEmpty())
1652     Записывает в URL значение si->URI
1656 Если (URL.Len())
1658   Записывает в OutPlaylistLoadRequest значение MakeShared<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe>()
1659   Записывает в OutPlaylistLoadRequest->LoadType значение FLoadRequestHLSPlaylist::ELoadType::Variant
1660   Записывает в OutPlaylistLoadRequest->PlaylistInfo.StreamType значение InStreamType
1661   Записывает в OutPlaylistLoadRequest->PlaylistInfo.AssetID значение GetAssetIdentifier()
1662   Записывает в OutPlaylistLoadRequest->PlaylistInfo.AdaptationSetID значение AdaptationSet->GetUniqueIdentifier()
1663   Вызывает check(Representation.IsValid())
1664   Записывает в OutPlaylistLoadRequest->PlaylistInfo.RepresentationID значение Representation.IsValid() ? Representation->GetUniqueIdentifier() : VariantID
1665   Записывает в OutPlaylistLoadRequest->PlaylistInfo.PathwayID значение InPathway->PathwayID
1666   Записывает в OutPlaylistLoadRequest->PlaylistInfo.RepresentationBandwidth значение Representation.IsValid() ? Representation->GetBitrate() : 0
1667   Записывает в OutPlaylistLoadRequest->ResourceRequest значение MakeShared<FHTTPResourceRequest, ESPMode::ThreadSafe>()
1668   Вызывает OutPlaylistLoadRequest->ResourceRequest->Verb(TEXT("GET")).URL(URL) .ConnectionTimeout(GetTimeoutValue(HLS::OptionKeyPlaylistLoadConnectTimeout, 5000)) .NoDataTimeout(GetTimeoutValue(HLS::OptionKeyPlaylistLoadNoDataTimeout, 2000)) .AllowStaticQuery(IAdaptiveStreamingPlayerResourceRequest::EPlaybackResourceType::Playlist)
1673 Возвращает FErrorDetail()
```

<a id="sym-445905"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetVariantPlaylist::__anon6b973a3a0a02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 1484 · function

```
FTimeValue Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetVariantPlaylist::__anon6b973a3a0a02(const FName& InOptionName, int32 InDefaultValueMillisec)
```

Лямбда AST · строки 1484–1486

```
1483 Захват лямбды — [pss=InPlayerSessionServices]
1485 Возвращает pss->GetOptionValue(InOptionName).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(InDefaultValueMillisec))
```

<a id="sym-445906"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::FindSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 1678 · function

```
FActiveHLSPlaylist::FTimelineMediaAsset::ESegSearchResult Electra::FActiveHLSPlaylist::FTimelineMediaAsset::FindSegment(TSharedPtrTS<FStreamSegmentRequestCommon> & OutSegment,FTimeValue & OutTryLater,IPlayerSessionServices * InPlayerSessionServices,const TSharedPtr<FMediaPlaylistAndStateHLS,ESPMode::ThreadSafe> & InPlaylist,const FSegSearchParam & InParam)
```

Границы Ctags · строки 1678–1984

```
1680 Вызывает check(InPlaylist.IsValid())
1681 Объявляет — TSharedPtr<FMediaPlaylistHLS, ESPMode::ThreadSafe> mp(InPlaylist->GetPlaylist());
1682 Вызывает check(mp.IsValid())
1683 Вызывает check(InPlaylist->PlaylistState == FMediaPlaylistAndStateHLS::EPlaylistState::Loaded)
1684 Вызывает check(InParam.Start.Time.IsValid())
1686 Записывает в OutSegment значение MakeSharedTS<FStreamSegmentRequestCommon>()
1687 Записывает в OutSegment->StreamingProtocol значение FStreamSegmentRequestCommon::EStreamingProtocol::HLS
1688 Записывает в OutSegment->HLS.Playlist значение InPlaylist
1689 Записывает в OutSegment->QualityIndex значение InParam.QualityIndex
1690 Записывает в OutSegment->MaxQualityIndex значение InParam.MaxQualityIndex
1691 Записывает в OutSegment->TimestampSequenceIndex значение InParam.SequenceState.GetSequenceIndex()
1692 Вызывает OutSegment->PeriodStart.SetToZero()
1693 Вызывает OutSegment->AST.SetToZero()
1694 Вызывает OutSegment->Segment.ATO.SetToZero()
1695 Записывает в OutSegment->AdditionalAdjustmentTime значение BaseTimeOffset
1696 Вызывает OutSegment->DownloadDelayTime.SetToZero()
1697 Записывает в OutSegment->HLS.bNoPDTMapping значение bHasProgramDateTime == false && (InitialPlaylistType == FPlaylistParserHLS::EPlaylistType::Live || InitialPlaylistType == FPlaylistParserHLS::EPlaylistType::Event) && bInitialHasEndList == false
1699 Записывает в OutSegment->Segment.Timescale значение 10000000U
1701 Объявляет — const TArray<FMediaSegmentHLS>& Segments = mp->MediaSegments;
1703 Если (Segments.IsEmpty())
1705   Возвращает ESegSearchResult::Ended
1708 Объявляет — int32 SelectedSegmentIndex = -1;
1710 Объявляет — FTimeValue SearchTime(InParam.Start.Time);
1712 Обновляет SearchTime операцией -= с BaseTimeOffset
1713 Если (InParam.MediaSequenceIndex < 0 && InParam.LocalPosition < 0)
1715   Цикл — for(int32 i=0, iMax=Segments.Num(); i<iMax; ++i)
1718     Если (Segments[i].ProgramDateTime >= SearchTime)
1721       Если (InParam.SearchType == IManifest::ESearchType::After)
1724         Записывает в SelectedSegmentIndex значение i
1725         Выходит из ближайшего цикла или switch — break;
1728       Иначе
1728         Если (InParam.SearchType == IManifest::ESearchType::StrictlyAfter)
1732           Если (Segments[i].ProgramDateTime == SearchTime)
1734             Переходит к следующей итерации — continue;
1736           Записывает в SelectedSegmentIndex значение i
1737           Выходит из ближайшего цикла или switch — break;
1740         Иначе
1740           Если (InParam.SearchType == IManifest::ESearchType::Before)
1742             Записывает в SelectedSegmentIndex значение i
1744             Если (Segments[i].ProgramDateTime > SearchTime && i > 0)
1746               Операция — --SelectedSegmentIndex
1748             Выходит из ближайшего цикла или switch — break;
1751           Иначе
1751             Если (InParam.SearchType == IManifest::ESearchType::StrictlyBefore)
1754               Если (i == 0)
1756                 Возвращает ESegSearchResult::BeforeStart
1758               Записывает в SelectedSegmentIndex значение i-1
1759               Выходит из ближайшего цикла или switch — break;
1763             Иначе
1763               Если (InParam.SearchType == IManifest::ESearchType::Closest || InParam.SearchType == IManifest::ESearchType::Same)
1765                 Записывает в SelectedSegmentIndex значение i
1767                 Если (InParam.SearchType == IManifest::ESearchType::Same && Segments[i].ProgramDateTime == SearchTime)
1769                   Выходит из ближайшего цикла или switch — break;
1772                 Если (i > 0)
1774                   Объявляет — FTimeValue diffHere = Segments[i].ProgramDateTime - SearchTime;
1775                   Объявляет — FTimeValue diffBefore = SearchTime - Segments[i - 1].ProgramDateTime;
1777                   Если (diffBefore <= diffHere)
1779                     Операция — --SelectedSegmentIndex
1782                 Выходит из ближайшего цикла или switch — break;
1784               Иначе
1786                 Вызывает checkNoEntry()
1787                 Возвращает ESegSearchResult::Failed
1795   Если (SelectedSegmentIndex < 0 && (InParam.SearchType == IManifest::ESearchType::Closest || InParam.SearchType == IManifest::ESearchType::Before || InParam.SearchType == IManifest::ESearchType::StrictlyBefore))
1798     Объявляет — int32 LastSegmentIndex = Segments.Num() - 1;
1799     Если (SearchTime < Segments[LastSegmentIndex].ProgramDateTime + Segments[LastSegmentIndex].Duration)
1801       Записывает в SelectedSegmentIndex значение LastSegmentIndex
1806 Иначе
1806   Если (InParam.LocalPosition < 0)
1809     Цикл — for(int32 i=0, iMax=Segments.Num(); i<iMax; ++i)
1811       Если (Segments[i].MediaSequence == InParam.MediaSequenceIndex)
1813         Записывает в SelectedSegmentIndex значение i
1814         Выходит из ближайшего цикла или switch — break;
1818     Если (SelectedSegmentIndex < 0 && Segments[0].MediaSequence > InParam.MediaSequenceIndex)
1821       Записывает в OutSegment->bIsFalloffSegment значение true
1822       Записывает в OutSegment->HLS.LocalIndex значение 0
1823       Записывает в OutSegment->HLS.DurationDistanceToEnd значение mp->Duration
1824       Записывает в OutSegment->HLS.TimeWhenLoaded значение InPlaylist->GetTimeWhenLoaded()
1825       Записывает в OutSegment->Segment.Duration значение Segments[0].Duration.GetAsHNS()
1826       Записывает в OutSegment->Segment.Number значение Segments[0].MediaSequence
1827       Записывает в OutSegment->Segment.MediaLocalLastAUTime значение TNumericLimits<int64>::Max()
1828       Записывает в OutSegment->Segment.bFrameAccuracyRequired значение false
1829       Если (!OutSegment->HLS.bNoPDTMapping)
1831         Записывает в OutSegment->Segment.Time значение Segments[0].ProgramDateTime.GetAsHNS()
1832         Записывает в OutSegment->Segment.MediaLocalFirstAUTime значение SearchTime.GetAsHNS()
1833         Записывает в OutSegment->Segment.MediaLocalFirstPTS значение SearchTime.GetAsHNS()
1834         Записывает в OutSegment->Segment.MediaLocalLastAUTime значение InParam.LastPTS.GetAsHNS()
1836       Возвращает ESegSearchResult::Found
1840   Иначе
1842     Объявляет — int32 LocalPosition = InParam.LocalPosition;
1843     Если (LocalPosition >= Segments.Num())
1845       Записывает в LocalPosition значение Segments.Num() - 1
1851     Записывает в SelectedSegmentIndex значение LocalPosition
1856 Если (SelectedSegmentIndex < 0)
1858   Если (!mp->bHasEndList && (mp->PlaylistType == FPlaylistParserHLS::EPlaylistType::Event || mp->PlaylistType == FPlaylistParserHLS::EPlaylistType::Live))
1865     Если (InPlaylist->LiveUpdateState == FMediaPlaylistAndStateHLS::ELiveUpdateState::NotUpdating)
1867       Записывает в InPlaylist->LiveUpdateState значение FMediaPlaylistAndStateHLS::ELiveUpdateState::ReachedEnd
1873     Вызывает OutTryLater.SetFromMilliseconds(100)
1874     Возвращает ESegSearchResult::PastEOS
1876   Возвращает ESegSearchResult::Ended
1879 Объявляет — const FMediaSegmentHLS& Seg(Segments[SelectedSegmentIndex]);
1882 Если (Seg.ProgramDateTime >= InParam.LastPTS)
1884   Возвращает ESegSearchResult::PastEOS
1888 Записывает в OutSegment->HLS.LocalIndex значение SelectedSegmentIndex
1889 Записывает в OutSegment->HLS.DiscontinuitySequence значение Seg.DiscontinuitySequence
1890 Записывает в OutSegment->HLS.bHasDiscontinuity значение !!Seg.bDiscontinuity
1892 Записывает в OutSegment->Segment.Duration значение Seg.Duration.GetAsHNS()
1893 Записывает в OutSegment->Segment.Number значение Seg.MediaSequence
1896 Если (!OutSegment->HLS.bNoPDTMapping)
1898   Записывает в OutSegment->Segment.Time значение Seg.ProgramDateTime.GetAsHNS()
1899   Записывает в OutSegment->Segment.MediaLocalLastAUTime значение InParam.LastPTS.GetAsHNS()
1900   Записывает в OutSegment->Segment.bFrameAccuracyRequired значение InParam.bFrameAccurateSearch
1901   Если (InParam.bFrameAccurateSearch)
1903     Записывает в OutSegment->Segment.MediaLocalFirstAUTime значение SearchTime.GetAsHNS()
1904     Записывает в OutSegment->Segment.MediaLocalFirstPTS значение SearchTime.GetAsHNS()
1907 Иначе
1909   Записывает в OutSegment->HLS.DurationDistanceToEnd значение mp->Duration - Seg.ProgramDateTime
1910   Записывает в OutSegment->HLS.TimeWhenLoaded значение InPlaylist->GetTimeWhenLoaded()
1911   Записывает в OutSegment->Segment.MediaLocalLastAUTime значение TNumericLimits<int64>::Max()
1912   Записывает в OutSegment->Segment.bFrameAccuracyRequired значение false
1915 Если (Seg.InitSegment.IsValid())
1917   Объявляет — FURL_RFC3986 UrlParserInit(mp->ParsedURL);
1918   Вызывает UrlParserInit.ResolveWith(Seg.InitSegment->URL)
1919   Записывает в OutSegment->Segment.InitializationURL.Url.URL значение UrlParserInit.Get(true, true)
1920   Записывает в OutSegment->Segment.InitializationURL.Range значение Seg.InitSegment->ByteRange.GetForHTTP()
1921   Записывает в OutSegment->Segment.InitializationURL.Url.CDN значение InPlaylist->PlaylistInfo.PathwayID
1922   Если (Seg.InitSegment->Encryption.IsValid())
1924     Объявляет — FDRMClientCacheHLS::FEntry DrmClientEntry;
1925     Записывает в LastError значение LicenseKeyCache.GetClient(DrmClientEntry, Seg.InitSegment->Encryption, InPlayerSessionServices, mp->ParsedURL)
1926     Если (LastError.IsSet())
1928       Возвращает ESegSearchResult::UnsupportedDRM
1930     Если (DrmClientEntry.DrmIV.IsEmpty())
1932       Вызывает LastError.SetError(UEMEDIA_ERROR_NOT_SUPPORTED).SetFacility(Facility::EFacility::HLSPlaylistBuilder).SetCode(HLS::ERRCODE_PLAYLIST_NO_SUPPORTED_DRM).SetMessage(TEXT("Encrypted init segment requires an IV"))
1933       Возвращает ESegSearchResult::UnsupportedDRM
1935     Записывает в OutSegment->DrmInit.DrmClient значение DrmClientEntry.DrmClient
1936     Записывает в OutSegment->DrmInit.DrmKID значение DrmClientEntry.DrmKID
1937     Записывает в OutSegment->DrmInit.DrmIV значение DrmClientEntry.DrmIV
1938     Записывает в OutSegment->DrmInit.DrmMimeType значение DrmClientEntry.DrmMimeType
1942 Объявляет — FURL_RFC3986 UrlParserMedia(mp->ParsedURL);
1943 Вызывает UrlParserMedia.ResolveWith(Seg.URL)
1944 Записывает в OutSegment->Segment.MediaURL.Url.URL значение UrlParserMedia.Get(true, true)
1945 Записывает в OutSegment->Segment.MediaURL.Range значение Seg.ByteRange.GetForHTTP()
1946 Записывает в OutSegment->Segment.MediaURL.Url.CDN значение InPlaylist->PlaylistInfo.PathwayID
1947 Если (Seg.Encryption.IsValid())
1949   Объявляет — FDRMClientCacheHLS::FEntry DrmClientEntry;
1950   Записывает в LastError значение LicenseKeyCache.GetClient(DrmClientEntry, Seg.Encryption, InPlayerSessionServices, mp->ParsedURL)
1951   Если (LastError.IsSet())
1953     Возвращает ESegSearchResult::UnsupportedDRM
1955   Записывает в OutSegment->DrmMedia.DrmClient значение DrmClientEntry.DrmClient
1956   Записывает в OutSegment->DrmMedia.DrmKID значение DrmClientEntry.DrmKID
1957   Записывает в OutSegment->DrmMedia.DrmMimeType значение DrmClientEntry.DrmMimeType
1958   Записывает в OutSegment->DrmMedia.DrmIV значение DrmClientEntry.DrmIV
1959   Если (OutSegment->DrmMedia.DrmIV.IsEmpty())
1961     Вызывает ElectraCDM::IStreamDecrypterAES128::MakePaddedIVFromUInt64(OutSegment->DrmMedia.DrmIV, OutSegment->Segment.Number)
1965 Записывает в OutSegment->Segment.bIsLastInPeriod значение (mp->bHasEndList || mp->PlaylistType == FPlaylistParserHLS::EPlaylistType::VOD) && SelectedSegmentIndex+1 >= Segments.Num()
1966 Записывает в OutSegment->bIsGapSegment значение OutSegment->Segment.bMayBeMissing = !!Seg.bGap
1969 Если (!OutSegment->Segment.bIsLastInPeriod)
1971   Объявляет — const int32 kMaxNextSegmentsForCMCD = 3;
1972   Цикл с условием — while(++SelectedSegmentIndex < Segments.Num() && OutSegment->Segment.NextMediaURLS.Num() < kMaxNextSegmentsForCMCD)
1974     Объявляет — const FMediaSegmentHLS& NextSeg(Segments[SelectedSegmentIndex]);
1975     Объявляет — FSegmentInformationCommon::FURL& Nxt = OutSegment->Segment.NextMediaURLS.Emplace_GetRef();
1976     Объявляет — FURL_RFC3986 NxtUrl(mp->ParsedURL);
1977     Вызывает NxtUrl.ResolveWith(NextSeg.URL)
1978     Записывает в Nxt.Url.URL значение NxtUrl.Get(true, true)
1979     Записывает в Nxt.Range значение NextSeg.ByteRange.GetForHTTP()
1983 Возвращает ESegSearchResult::Found
```

<a id="sym-445907"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetInternalTrackMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 1987 · function

```
const FMultiVariantPlaylistHLS::FInternalTrackMetadata * Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetInternalTrackMetadata(const FString & InForID) const
```

Границы Ctags · строки 1987–2015

```
1989 Объявляет — auto Pwy = GetCurrentPathway();
1990 Если (Pwy.IsValid())
1992   Цикл — for(int32 i=0; i<Pwy->VideoTracks.Num(); ++i)
1994     Если (Pwy->VideoTracks[i].Meta.ID.Equals(InForID))
1996       Возвращает &Pwy->VideoTracks[i]
1999   Цикл — for(int32 i=0; i<Pwy->AudioTracks.Num(); ++i)
2001     Если (Pwy->AudioTracks[i].Meta.ID.Equals(InForID))
2003       Возвращает &Pwy->AudioTracks[i]
2006   Цикл — for(int32 i=0; i<Pwy->SubtitleTracks.Num(); ++i)
2008     Если (Pwy->SubtitleTracks[i].Meta.ID.Equals(InForID))
2010       Возвращает &Pwy->SubtitleTracks[i]
2014 Возвращает nullptr
```

<a id="sym-445908"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetAdaptationSet

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2017 · function

```
TSharedPtrTS<FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet> Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetAdaptationSet(const FString & InForID) const
```

Границы Ctags · строки 2017–2045

```
2019 Объявляет — auto Pwy = GetCurrentPathway();
2020 Если (Pwy.IsValid())
2022   Цикл — for(int32 i=0; i<Pwy->VideoAdaptationSets.Num(); ++i)
2024     Если (Pwy->VideoAdaptationSets[i]->ID.Equals(InForID))
2026       Возвращает Pwy->VideoAdaptationSets[i]
2029   Цикл — for(int32 i=0; i<Pwy->AudioAdaptationSets.Num(); ++i)
2031     Если (Pwy->AudioAdaptationSets[i]->ID.Equals(InForID))
2033       Возвращает Pwy->AudioAdaptationSets[i]
2036   Цикл — for(int32 i=0; i<Pwy->SubtitleAdaptationSets.Num(); ++i)
2038     Если (Pwy->SubtitleAdaptationSets[i]->ID.Equals(InForID))
2040       Возвращает Pwy->SubtitleAdaptationSets[i]
2044 Возвращает nullptr
```

<a id="sym-445909"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::~FTimelineMediaAsset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2051 · function

```
Electra::FActiveHLSPlaylist::FTimelineMediaAsset::~FTimelineMediaAsset()
```

Границы Ctags · строки 2051–2053

```
2052 Пустое тело функции.
```

<a id="sym-445910"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::UpdateTimelineFromMediaSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2055 · function

```
void Electra::FActiveHLSPlaylist::FTimelineMediaAsset::UpdateTimelineFromMediaSegment(TSharedPtrTS<FStreamSegmentRequestCommon> InSegment)
```

Границы Ctags · строки 2055–2068

```
2057 Объявляет — FScopeLock lock(&InternalMediaTimelineLock);
2058 Записывает в InternalMediaTimeline.MediaSegmentBaseTime значение InSegment->TimestampVars.Local.First[StreamTypeToArrayIndex(InSegment->GetType())]
2059 Записывает в InternalMediaTimeline.AvailableDurationUntilEnd значение InSegment->HLS.DurationDistanceToEnd
2060 Записывает в InternalMediaTimeline.TimeWhenLoaded значение InSegment->HLS.TimeWhenLoaded
2061 Если (InternalMediaTimeline.bLockInitial)
2063   Записывает в InternalMediaTimeline.bLockInitial значение false
2064   Записывает в InternalMediaTimeline.InitialMediaSegmentBaseTime значение InternalMediaTimeline.MediaSegmentBaseTime
2065   Записывает в InternalMediaTimeline.InitialAvailableDurationUntilEnd значение InternalMediaTimeline.AvailableDurationUntilEnd
2066   Записывает в InternalMediaTimeline.InitialTimeWhenLoaded значение InternalMediaTimeline.TimeWhenLoaded
```

<a id="sym-445911"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::ResetInternalTimeline

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2070 · function

```
void Electra::FActiveHLSPlaylist::FTimelineMediaAsset::ResetInternalTimeline()
```

Передаёт управление InternalMediaTimeline.ResyncNeeded без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 2070–2073

```
2072 Вызывает InternalMediaTimeline.ResyncNeeded()
```

<a id="sym-445912"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::TransformIntoReplayEvent

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2075 · function

```
void Electra::FActiveHLSPlaylist::FTimelineMediaAsset::TransformIntoReplayEvent()
```

Границы Ctags с фрагментами · строки 2075–2181

```
2078 Если (!(PlaylistType == FPlaylistParserHLS::EPlaylistType::VOD || bHasEndList))
2080   Завершает вызов без значения
2083 Объявляет — FString Arg;
2084 Объявляет — bool bStaticStart = false;
2085 Объявляет — bool bDynamicStart = false;
2087 Объявляет — const TArray<FURL_RFC3986::FQueryParam>& frgs(ReplayEventParams.GetUrlFragmentParams());
2089 Цикл — for(int32 i=0,iMax=frgs.Num(); i<iMax; ++i)
2091   Записывает в bStaticStart значение frgs[i].Name.Equals(CustomOptions::Custom_EpicStaticStart)
2092   Записывает в bDynamicStart значение frgs[i].Name.Equals(CustomOptions::Custom_EpicDynamicStart)
2093   Если (bStaticStart || bDynamicStart)
2095     Записывает в Arg значение frgs[i].Value
2096     Выходит из ближайшего цикла или switch — break;
2101 Если (!bStaticStart && !bDynamicStart)
2103   Завершает вызов без значения
2106 Если (bHasProgramDateTime)
2108   Вызывает UE_LOGF(LogElectraPlayer, Warning, "HLS stream uses program-date-time, cannot use as replay event.")
2109   Завершает вызов без значения
2113 Цикл — for(int32 i=0,iMax=frgs.Num(); i<iMax; ++i)
2115   Если (frgs[i].Name.Equals(CustomOptions::Custom_EpicUTCNow))
2117     Если (!UnixEpoch::ParseFloatString(ReplayEvent.BaseStartTime, frgs[i].Value))
2119       Вызывает UE_LOGF(LogElectraPlayer, Warning, "Could not parse the custom UTC now value, disabling replay event.")
2120       Завершает вызов без значения
2122     Выходит из ближайшего цикла или switch — break;
2124   Иначе
2124     Если (frgs[i].Name.Equals(CustomOptions::Custom_EpicUTCUrl))
2126       Вызывает UE_LOGF(LogElectraPlayer, Warning, "Fetching UTC time from a custom URL for a replay event is not supported with HLS.")
2130 Объявляет — TArray<FString> Params;
2131 Если (!Arg.IsEmpty())
2133   Объявляет — const TCHAR* const Delimiter = TEXT(",");
2134   Вызывает Arg.ParseIntoArray(Params, Delimiter, true)
2136 Если (Params.Num())
2138   Объявляет — FTimeValue Start;
2139   Записывает в ReplayEvent.bIsReplay значение true
2140   Записывает в ReplayEvent.bIsStaticEvent значение bStaticStart
2141   Если (ReplayEvent.BaseStartTime.IsValid())
2143     Вызывает PlayerSessionServices->GetSynchronizedUTCTime()->SetTime(ReplayEvent.BaseStartTime)
2147   Объявляет — FString Time = Params[0];
2148   Если (Time.StartsWith(TEXT("now")))
2150     Вызывает Time.RightChopInline(3)
2151     Записывает в Start значение PlayerSessionServices->GetSynchronizedUTCTime()->GetTime()
2153   Если (!Time.IsEmpty())
2155     Объявляет — FTimeValue Offset = FTimeValue().SetFromTimeFraction(FTimeFraction().SetFromFloatString(Time));
2156     Если (Offset.IsValid())
2158       Если (Start.IsValid())
2160         Обновляет Start операцией += с Offset
2162       Иначе
2164         Записывает в Start значение Offset
2168   Если (!Start.IsValid())
2170     Вызывает ReplayEvent.Reset()
2171     Завершает вызов без значения
2173   Записывает в ReplayEvent.BaseStartTime значение Start
2174   Записывает в ReplayEvent.OriginalBaseTimeOffset значение BaseTimeOffset
2175   Записывает в BaseTimeOffset значение ReplayEvent.BaseStartTime
2176   Если (Params.Num() > 1)
2178     Вызывает UnixEpoch::ParseFloatString(ReplayEvent.SuggestedPresentationDelay, Params[1])
```

<a id="sym-445913"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::PrepareReplayEventForLooping

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2183 · function

```
void Electra::FActiveHLSPlaylist::FTimelineMediaAsset::PrepareReplayEventForLooping(int32 InNumLoopsToAdd)
```

Границы Ctags · строки 2183–2189

```
2185 Если (ReplayEvent.bIsReplay)
2187   Обновляет BaseTimeOffset операцией += с Duration * InNumLoopsToAdd
```

<a id="sym-445914"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2192 · function

```
FTimeRange Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetTimeRange() const
```

Границы Ctags · строки 2192–2288

```
2194 Объявляет — FTimeRange tr;
2195 Если (ReplayEvent.bIsReplay)
2197   Записывает в tr.Start значение BaseTimeOffset
2198   Записывает в tr.End значение tr.Start + Duration
2201 Иначе
2201   Если (InitialPlaylistType == FPlaylistParserHLS::EPlaylistType::VOD || bInitialHasEndList)
2207     Если (bHasProgramDateTime)
2209       Записывает в tr.Start значение InitialFirstProgramDateTime + BaseTimeOffset
2210       Записывает в tr.End значение tr.Start + Duration
2212     Иначе
2215       Вызывает tr.Start.SetToZero()
2216       Записывает в tr.End значение Duration
2219   Иначе
2221     Объявляет — FTimeValue Now = PlayerSessionServices->GetSynchronizedUTCTime()->GetTime();
2223     Объявляет — auto RefreshTimeline = [&]() -> void { tr.Start.SetToZero(); tr.End = Duration; InternalMediaTimelineLock.Lock(); if (InternalMediaTimeline.bNeedResync && !InternalMediaTimeline.bLockInitial && InternalMediaTimeline.InitialMediaSegmentBaseTime.IsValid()) { InternalMediaTimeline.bNeedResync = false; InternalMediaTimeline.InitialOffsetFromNow = InternalMediaTimeline.InitialMediaSegmentBaseTime + InternalMediaTimeline.InitialAvailableDurationUntilEnd - InternalMediaTimeline.InitialTimeWhenLoaded; } if (InternalMediaTimeline.InitialOffsetFromNow.IsValid()) { tr.End = Now + InternalMediaTimeline.InitialOffsetFromNow; tr.Start = tr.End - Duration; } InternalMediaTimelineLock.Unlock(); };
2243     Если (TimePlaylistTransitionedToStatic.IsValid())
2246       Если (bHasProgramDateTime)
2248         Записывает в tr.Start значение FirstProgramDateTime + BaseTimeOffset
2249         Записывает в tr.End значение tr.Start + Duration
2251       Иначе
2253         Если (LastKnownTimeRange.IsValid())
2255           Записывает в tr значение LastKnownTimeRange
2257         Иначе
2259           Вызывает RefreshTimeline()
2260           Записывает в LastKnownTimeRange значение tr
2265     Иначе
2269       Если (bHasProgramDateTime)
2271         Записывает в tr.End значение Now
2272         Записывает в tr.Start значение tr.End - Duration
2274       Иначе
2283         Вызывает RefreshTimeline()
2287 Возвращает tr
```

<a id="sym-445915"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetTimeRange::__anon6b973a3a0b02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2224 · function

```
void Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetTimeRange::__anon6b973a3a0b02()
```

Лямбда AST · строки 2224–2240

```
2223 Захват лямбды — [&]
2225 Вызывает tr.Start.SetToZero()
2226 Записывает в tr.End значение Duration
2228 Вызывает InternalMediaTimelineLock.Lock()
2229 Если (InternalMediaTimeline.bNeedResync && !InternalMediaTimeline.bLockInitial && InternalMediaTimeline.InitialMediaSegmentBaseTime.IsValid())
2231   Записывает в InternalMediaTimeline.bNeedResync значение false
2232   Записывает в InternalMediaTimeline.InitialOffsetFromNow значение InternalMediaTimeline.InitialMediaSegmentBaseTime + InternalMediaTimeline.InitialAvailableDurationUntilEnd - InternalMediaTimeline.InitialTimeWhenLoaded
2234 Если (InternalMediaTimeline.InitialOffsetFromNow.IsValid())
2236   Записывает в tr.End значение Now + InternalMediaTimeline.InitialOffsetFromNow
2237   Записывает в tr.Start значение tr.End - Duration
2239 Вызывает InternalMediaTimelineLock.Unlock()
```

<a id="sym-445916"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2290 · function

```
FTimeValue Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetDuration() const
```

Границы Ctags · строки 2290–2297

```
2292 Если (PlaylistType == FPlaylistParserHLS::EPlaylistType::VOD || bHasEndList)
2294   Возвращает Duration
2296 Возвращает FTimeValue::GetPositiveInfinity()
```

<a id="sym-445917"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetAssetIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2299 · function

```
FString Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetAssetIdentifier() const
```

Границы Ctags · строки 2299–2302

```
2301 Возвращает FString(TEXT("$Asset.1"))
```

<a id="sym-445918"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2304 · function

```
FString Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetUniqueIdentifier() const
```

Границы Ctags · строки 2304–2307

```
2306 Возвращает FString(TEXT("1"))
```

<a id="sym-445919"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetNumberOfAdaptationSets

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2309 · function

```
int32 Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetNumberOfAdaptationSets(EStreamType InStreamType) const
```

Границы Ctags · строки 2309–2335

```
2311 Объявляет — auto Pwy = GetCurrentPathway();
2312 Если (!Pwy.IsValid())
2314   Возвращает 0
2316 Выбор ветви — switch(InStreamType)
2318   Ветка EStreamType::Video
2320     Возвращает Pwy->VideoTracks.Num()
2322   Ветка EStreamType::Audio
2324     Возвращает Pwy->AudioTracks.Num()
2326   Ветка EStreamType::Subtitle
2328     Возвращает Pwy->SubtitleTracks.Num()
2330   Ветка default
2332     Возвращает 0
```

<a id="sym-445920"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetAdaptationSetByTypeAndIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2337 · function

```
TSharedPtrTS<IPlaybackAssetAdaptationSet> Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetAdaptationSetByTypeAndIndex(EStreamType InStreamType,int32 InAdaptationSetIndex) const
```

Границы Ctags · строки 2337–2356

```
2339 Объявляет — auto Pwy = GetCurrentPathway();
2340 Если (Pwy.IsValid())
2342   Если (InStreamType == EStreamType::Video && InAdaptationSetIndex >= 0 && InAdaptationSetIndex < Pwy->VideoAdaptationSets.Num())
2344     Возвращает Pwy->VideoAdaptationSets[InAdaptationSetIndex]
2346   Иначе
2346     Если (InStreamType == EStreamType::Audio && InAdaptationSetIndex >= 0 && InAdaptationSetIndex < Pwy->AudioAdaptationSets.Num())
2348       Возвращает Pwy->AudioAdaptationSets[InAdaptationSetIndex]
2350     Иначе
2350       Если (InStreamType == EStreamType::Subtitle && InAdaptationSetIndex >= 0 && InAdaptationSetIndex < Pwy->SubtitleAdaptationSets.Num())
2352         Возвращает Pwy->SubtitleAdaptationSets[InAdaptationSetIndex]
2355 Возвращает nullptr
```

<a id="sym-445921"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2358 · function

```
void Electra::FActiveHLSPlaylist::FTimelineMediaAsset::GetMetaData(TArray<FTrackMetadata> & OutMetadata,EStreamType InStreamType) const
```

Границы Ctags · строки 2358–2384

```
2360 Объявляет — auto Pwy = GetCurrentPathway();
2361 Если (Pwy.IsValid())
2363   Объявляет — const TArray<FMultiVariantPlaylistHLS::FInternalTrackMetadata>* Tracks = nullptr;
2364   Если (InStreamType == EStreamType::Video)
2366     Записывает в Tracks значение &Pwy->VideoTracks
2368   Иначе
2368     Если (InStreamType == EStreamType::Audio)
2370       Записывает в Tracks значение &Pwy->AudioTracks
2372     Иначе
2372       Если (InStreamType == EStreamType::Subtitle)
2374         Записывает в Tracks значение &Pwy->SubtitleTracks
2376   Если (Tracks)
2378     Перебор — for(auto& trkIt : *Tracks)
2380       Вызывает OutMetadata.Emplace(trkIt.Meta)
```

<a id="sym-445922"></a>

## Electra::FActiveHLSPlaylist::FTimelineMediaAsset::UpdateRunningMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2386 · function

```
void Electra::FActiveHLSPlaylist::FTimelineMediaAsset::UpdateRunningMetaData(const FString & InKindOfValue,const FVariant & InNewValue)
```

Границы Ctags · строки 2386–2389

```
2387 Пустое тело функции.
```

<a id="sym-445923"></a>

## Electra::FActiveHLSPlaylist::GetMediaFormatType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2392 · function

```
EMediaFormatType Electra::FActiveHLSPlaylist::GetMediaFormatType() const
```

AST · строки 2392–2395

```
2394 Возвращает EMediaFormatType::HLS
```

<a id="sym-445924"></a>

## Electra::FActiveHLSPlaylist::ReloadsPlaylistPeriodically

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2397 · function

```
bool Electra::FActiveHLSPlaylist::ReloadsPlaylistPeriodically() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2397–2401

```
2400 Возвращает true
```

<a id="sym-445925"></a>

## Electra::FActiveHLSPlaylist::SupportsMultipleTracksPerKind

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2403 · function

```
bool Electra::FActiveHLSPlaylist::SupportsMultipleTracksPerKind() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2403–2406

```
2405 Возвращает true
```

<a id="sym-445926"></a>

## Electra::FActiveHLSPlaylist::OrderOfTracksCanChangeDynamically

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2408 · function

```
bool Electra::FActiveHLSPlaylist::OrderOfTracksCanChangeDynamically() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2408–2411

```
2410 Возвращает false
```

<a id="sym-445927"></a>

## Electra::FActiveHLSPlaylist::GetPresentationType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2414 · function

```
IManifest::EType Electra::FActiveHLSPlaylist::GetPresentationType() const
```

AST · строки 2414–2421

```
2416 Если (TimelineMediaAsset->ReplayEvent.bIsReplay)
2418   Возвращает TimelineMediaAsset->ReplayEvent.bIsStaticEvent ? IManifest::EType::OnDemand : IManifest::EType::Live
2420 Возвращает (TimelineMediaAsset->PlaylistType == FPlaylistParserHLS::EPlaylistType::VOD || TimelineMediaAsset->bHasEndList) ? IManifest::EType::OnDemand : IManifest::EType::Live
```

<a id="sym-445928"></a>

## Electra::FActiveHLSPlaylist::GetReplayType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2423 · function

```
IManifest::EReplayEventType Electra::FActiveHLSPlaylist::GetReplayType() const
```

Выбирает возвращаемое выражение по условию TimelineMediaAsset->ReplayEvent.bIsReplay. При истинном условии вычисляется IManifest::EReplayEventType::IsReplay, при ложном — IManifest::EReplayEventType::NoReplay.

AST · строки 2423–2426

```
2425 Возвращает TimelineMediaAsset->ReplayEvent.bIsReplay ? IManifest::EReplayEventType::IsReplay : IManifest::EReplayEventType::NoReplay
```

<a id="sym-445929"></a>

## Electra::FActiveHLSPlaylist::GetLowLatencyDescriptor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2428 · function

```
TSharedPtrTS<const FLowLatencyDescriptor> Electra::FActiveHLSPlaylist::GetLowLatencyDescriptor() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2428–2431

```
2430 Возвращает nullptr
```

<a id="sym-445930"></a>

## Electra::FActiveHLSPlaylist::CalculateCurrentLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2433 · function

```
FTimeValue Electra::FActiveHLSPlaylist::CalculateCurrentLiveLatency(const FTimeValue & InCurrentPlaybackPosition,const FTimeValue & InEncoderLatency,bool bViaLatencyElement) const
```

AST · строки 2433–2441

```
2435 Объявляет — FTimeValue LiveLatency;
2436 Если (TimelineMediaAsset.IsValid())
2438   Записывает в LiveLatency значение TimelineMediaAsset->CalculateCurrentLiveLatency(InCurrentPlaybackPosition, InEncoderLatency)
2440 Возвращает LiveLatency
```

<a id="sym-445931"></a>

## Electra::FActiveHLSPlaylist::GetAnchorTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2443 · function

```
FTimeValue Electra::FActiveHLSPlaylist::GetAnchorTime() const
```

Возвращает результат FTimeValue::GetZero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2443–2447

```
2446 Возвращает FTimeValue::GetZero()
```

<a id="sym-445932"></a>

## Electra::FActiveHLSPlaylist::GetTotalTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2449 · function

```
FTimeRange Electra::FActiveHLSPlaylist::GetTotalTimeRange() const
```

AST · строки 2449–2452

```
2451 Возвращает TimelineMediaAsset.IsValid() ? TimelineMediaAsset->GetTimeRange() : FTimeRange()
```

<a id="sym-445933"></a>

## Electra::FActiveHLSPlaylist::GetSeekableTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2454 · function

```
FTimeRange Electra::FActiveHLSPlaylist::GetSeekableTimeRange() const
```

AST · строки 2454–2457

```
2456 Возвращает TimelineMediaAsset.IsValid() ? TimelineMediaAsset->GetSeekableTimeRange() : FTimeRange()
```

<a id="sym-445934"></a>

## Electra::FActiveHLSPlaylist::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2459 · function

```
FTimeValue Electra::FActiveHLSPlaylist::GetDuration() const
```

AST · строки 2459–2462

```
2461 Возвращает TimelineMediaAsset.IsValid() ? TimelineMediaAsset->GetDuration() : FTimeValue()
```

<a id="sym-445935"></a>

## Electra::FActiveHLSPlaylist::GetDefaultStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2464 · function

```
FTimeValue Electra::FActiveHLSPlaylist::GetDefaultStartTime() const
```

AST · строки 2464–2467

```
2466 Возвращает TimelineMediaAsset.IsValid() ? TimelineMediaAsset->DefaultStartAndEndTime.Start : FTimeValue()
```

<a id="sym-445936"></a>

## Electra::FActiveHLSPlaylist::ClearDefaultStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2469 · function

```
void Electra::FActiveHLSPlaylist::ClearDefaultStartTime()
```

AST · строки 2469–2475

```
2471 Если (TimelineMediaAsset.IsValid())
2473   Вызывает TimelineMediaAsset->DefaultStartAndEndTime.Start.SetToInvalid()
```

<a id="sym-445937"></a>

## Electra::FActiveHLSPlaylist::GetDefaultEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2477 · function

```
FTimeValue Electra::FActiveHLSPlaylist::GetDefaultEndTime() const
```

AST · строки 2477–2480

```
2479 Возвращает TimelineMediaAsset.IsValid() ? TimelineMediaAsset->DefaultStartAndEndTime.End : FTimeValue()
```

<a id="sym-445938"></a>

## Electra::FActiveHLSPlaylist::ClearDefaultEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2482 · function

```
void Electra::FActiveHLSPlaylist::ClearDefaultEndTime()
```

AST · строки 2482–2488

```
2484 Если (TimelineMediaAsset.IsValid())
2486   Вызывает TimelineMediaAsset->DefaultStartAndEndTime.End.SetToInvalid()
```

<a id="sym-445939"></a>

## Electra::FActiveHLSPlaylist::GetMinBufferTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2490 · function

```
FTimeValue Electra::FActiveHLSPlaylist::GetMinBufferTime() const
```

AST · строки 2490–2494

```
2493 Возвращает FTimeValue().SetFromSeconds(2.0)
```

<a id="sym-445940"></a>

## Electra::FActiveHLSPlaylist::GetDesiredLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2496 · function

```
FTimeValue Electra::FActiveHLSPlaylist::GetDesiredLiveLatency() const
```

AST · строки 2496–2499

```
2498 Возвращает TimelineMediaAsset.IsValid() ? TimelineMediaAsset->GetDesiredLiveLatency() : FTimeValue()
```

<a id="sym-445941"></a>

## Electra::FActiveHLSPlaylist::GetLiveEdgePlayMode

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2501 · function

```
IManifest::ELiveEdgePlayMode Electra::FActiveHLSPlaylist::GetLiveEdgePlayMode() const
```

AST · строки 2501–2504

```
2503 Возвращает IManifest::ELiveEdgePlayMode::Default
```

<a id="sym-445942"></a>

## Electra::FActiveHLSPlaylist::GetPossiblePlaybackRates

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2506 · function

```
TRangeSet<double> Electra::FActiveHLSPlaylist::GetPossiblePlaybackRates(EPlayRateType InForType) const
```

AST · строки 2506–2519

```
2508 Объявляет — TRangeSet<double> Ranges;
2509 Если (InForType == IManifest::EPlayRateType::UnthinnedRate)
2511   Вызывает Ranges.Add(TRange<double>::Inclusive(0.1, 4.0))
2513 Иначе
2515   Вызывает Ranges.Add(TRange<double>{1.0})
2517 Вызывает Ranges.Add(TRange<double>{0.0})
2518 Возвращает Ranges
```

<a id="sym-445943"></a>

## Electra::FActiveHLSPlaylist::GetProducerReferenceTimeInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2521 · function

```
TSharedPtrTS<IProducerReferenceTimeInfo> Electra::FActiveHLSPlaylist::GetProducerReferenceTimeInfo(int64 InID) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2521–2525

```
2524 Возвращает nullptr
```

<a id="sym-445944"></a>

## Electra::FActiveHLSPlaylist::GetTrackMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2527 · function

```
void Electra::FActiveHLSPlaylist::GetTrackMetadata(TArray<FTrackMetadata> & OutMetadata,EStreamType InStreamType) const
```

AST · строки 2527–2556

```
2529 Если (TimelineMediaAsset.IsValid())
2531   Объявляет — auto Pwy = TimelineMediaAsset->GetCurrentPathway();
2532   Если (Pwy.IsValid())
2534     Объявляет — const TArray<FMultiVariantPlaylistHLS::FInternalTrackMetadata>* Tracks = nullptr;
2535     Если (InStreamType == EStreamType::Video)
2537       Записывает в Tracks значение &Pwy->VideoTracks
2539     Иначе
2539       Если (InStreamType == EStreamType::Audio)
2541         Записывает в Tracks значение &Pwy->AudioTracks
2543       Иначе
2543         Если (InStreamType == EStreamType::Subtitle)
2545           Записывает в Tracks значение &Pwy->SubtitleTracks
2547     Если (Tracks)
2549       Перебор — for(auto& trkIt : *Tracks)
2551         Вызывает OutMetadata.Emplace(trkIt.Meta)
```

<a id="sym-445945"></a>

## Electra::FActiveHLSPlaylist::UpdateRunningMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2558 · function

```
void Electra::FActiveHLSPlaylist::UpdateRunningMetaData(TSharedPtrTS<FMetadataParser> InUpdatedMetaData)
```

AST · строки 2558–2561

```
2559 Пустое тело функции.
```

<a id="sym-445946"></a>

## Electra::FActiveHLSPlaylist::UpdateDynamicRefetchCounter

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2563 · function

```
void Electra::FActiveHLSPlaylist::UpdateDynamicRefetchCounter()
```

AST · строки 2563–2566

```
2564 Пустое тело функции.
```

<a id="sym-445947"></a>

## Electra::FActiveHLSPlaylist::PrepareForLooping

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2568 · function

```
void Electra::FActiveHLSPlaylist::PrepareForLooping(int32 InNumLoopsToAdd)
```

AST · строки 2568–2574

```
2570 Если (TimelineMediaAsset.IsValid())
2572   Вызывает TimelineMediaAsset->PrepareReplayEventForLooping(InNumLoopsToAdd)
```

<a id="sym-445948"></a>

## Electra::FActiveHLSPlaylist::TriggerClockSync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2576 · function

```
void Electra::FActiveHLSPlaylist::TriggerClockSync(EClockSyncType InClockSyncType)
```

AST · строки 2576–2579

```
2577 Пустое тело функции.
```

<a id="sym-445949"></a>

## Electra::FActiveHLSPlaylist::TriggerPlaylistRefresh

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2581 · function

```
void Electra::FActiveHLSPlaylist::TriggerPlaylistRefresh()
```

AST · строки 2581–2584

```
2582 Пустое тело функции.
```

<a id="sym-445950"></a>

## Electra::FActiveHLSPlaylist::ReachedStableBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2586 · function

```
void Electra::FActiveHLSPlaylist::ReachedStableBuffer()
```

AST · строки 2586–2592

```
2588 Если (TimelineMediaAsset.IsValid())
2590   Вызывает PlayerSessionServices->GetContentSteeringHandler()->ReachedStableBuffer()
```

<a id="sym-445951"></a>

## Electra::FActiveHLSPlaylist::CreateStreamReaderHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2594 · function

```
IStreamReader * Electra::FActiveHLSPlaylist::CreateStreamReaderHandler()
```

AST · строки 2594–2604

```
2599 Если (TimelineMediaAsset.IsValid())
2601   Вызывает TimelineMediaAsset->ResetInternalTimeline()
2603 Возвращает new FStreamSegmentReaderCommon
```

<a id="sym-445952"></a>

## Electra::FActiveHLSPlaylist::FindPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2606 · function

```
IManifest::FResult Electra::FActiveHLSPlaylist::FindPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

AST · строки 2606–2651

```
2608 Если (!TimelineMediaAsset.IsValid())
2610   Возвращает IManifest::FResult(IManifest::FResult::EType::NotLoaded)
2613 Объявляет — FTimeValue PlayRangeEnd = StartPosition.Options.PlaybackRange.End;
2614 Вызывает check(PlayRangeEnd.IsValid())
2615 Объявляет — FTimeValue StartTime = StartPosition.Time;
2616 Объявляет — FTimeRange MediaRange = TimelineMediaAsset->GetTimeRange();
2617 Объявляет — FTimeValue TotalEndTime(MediaRange.End);
2618 Если (PlayRangeEnd.IsValid() && TotalEndTime.IsValid() && PlayRangeEnd < TotalEndTime)
2620   Записывает в TotalEndTime значение PlayRangeEnd
2622 Если (StartTime >= TotalEndTime)
2624   Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
2626 Иначе
2626   Если (StartTime < MediaRange.Start)
2628     Записывает в StartTime значение MediaRange.Start
2631 Объявляет — TSharedPtrTS<FPlayPeriod> Period(new FPlayPeriod(PlayerSessionServices, TimelineMediaAsset));
2632 Записывает в OutPlayPeriod значение Period
2638 Вызывает RequestedPeriodsLock.Lock()
2639 Цикл — for(int32 i=0; i<RequestedPeriods.Num(); ++i)
2641   Если (!RequestedPeriods[i].IsValid())
2643     Вызывает RequestedPeriods.RemoveAt(i)
2644     Операция — --i
2647 Вызывает RequestedPeriods.Add(Period)
2648 Вызывает RequestedPeriodsLock.Unlock()
2650 Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
```

<a id="sym-445953"></a>

## Electra::FActiveHLSPlaylist::FindNextPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2653 · function

```
IManifest::FResult Electra::FActiveHLSPlaylist::FindNextPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,TSharedPtrTS<const IStreamSegment> CurrentSegment)
```

Возвращает результат IManifest::FResult с аргументами IManifest::FResult::EType::PastEOS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2653–2657

```
2656 Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
```

<a id="sym-445954"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::FPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2663 · function

```
Electra::FActiveHLSPlaylist::FPlayPeriod::FPlayPeriod(IPlayerSessionServices * InPlayerSessionServices,const TSharedPtr<FTimelineMediaAsset,ESPMode::ThreadSafe> & InTimelineMediaAsset)
```

Границы Ctags · строки 2663–2666

```
2665 Пустое тело функции.
```

<a id="sym-445955"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::~FPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2668 · function

```
Electra::FActiveHLSPlaylist::FPlayPeriod::~FPlayPeriod()
```

Границы Ctags · строки 2668–2670

```
2669 Пустое тело функции.
```

<a id="sym-445956"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::SetStreamPreferences

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2672 · function

```
void Electra::FActiveHLSPlaylist::FPlayPeriod::SetStreamPreferences(EStreamType InStreamType,const FStreamSelectionAttributes & InStreamAttributes)
```

Границы Ctags · строки 2672–2675

```
2674 Записывает в StreamSelectionAttributes[StreamTypeToArrayIndex(InStreamType)] значение InStreamAttributes
```

<a id="sym-445957"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetReadyState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2677 · function

```
IManifest::IPlayPeriod::EReadyState Electra::FActiveHLSPlaylist::FPlayPeriod::GetReadyState()
```

Границы Ctags · строки 2677–2685

```
2680 Если (CurrentReadyState == IManifest::IPlayPeriod::EReadyState::Preparing)
2682   Вызывает PrepareForPlay()
2684 Возвращает CurrentReadyState
```

<a id="sym-445958"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::Load

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2687 · function

```
void Electra::FActiveHLSPlaylist::FPlayPeriod::Load()
```

Выполняет присваивание CurrentReadyState из IManifest::IPlayPeriod::EReadyState::Loaded. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 2687–2690

```
2689 Записывает в CurrentReadyState значение IManifest::IPlayPeriod::EReadyState::Loaded
```

<a id="sym-445959"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::PrepareForPlay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2692 · function

```
void Electra::FActiveHLSPlaylist::FPlayPeriod::PrepareForPlay()
```

Границы Ctags с фрагментами · строки 2692–2810

```
2694 Объявляет — auto Pwy = TimelineMediaAsset->GetCurrentPathway();
2695 Объявляет — TArray<TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe>> NewLoadReq;
2696 Объявляет — int32 NumPending = 0;
2698 Цикл — for(int32 nStreamTypeIdx=0; nStreamTypeIdx<3; ++nStreamTypeIdx)
2700   Объявляет — FSelectedTrackStream& st = SelectedTrackStream[nStreamTypeIdx];
2701   Объявляет — const TArray<FMultiVariantPlaylistHLS::FInternalTrackMetadata>* Tracks = nullptr;
2702   Объявляет — const EStreamType StreamType = StreamArrayIndexToType(nStreamTypeIdx);
2704   Если (nStreamTypeIdx == 0 && Pwy->VideoTracks.Num())
2706     Записывает в Tracks значение &Pwy->VideoTracks
2708   Иначе
2708     Если (nStreamTypeIdx == 1 && Pwy->AudioTracks.Num())
2710       Записывает в Tracks значение &Pwy->AudioTracks
2712     Иначе
2712       Если (nStreamTypeIdx == 2 && Pwy->SubtitleTracks.Num())
2716         Если (StreamSelectionAttributes[nStreamTypeIdx].IsSet())
2718           Записывает в Tracks значение &Pwy->SubtitleTracks
2722   Объявляет — int32 SelectedTrackIndex = 0;
2723   Если (Tracks && StreamSelectionAttributes[nStreamTypeIdx].IsSet())
2725     Объявляет — const FStreamSelectionAttributes& Sel(StreamSelectionAttributes[nStreamTypeIdx]);
2728     Если (Sel.OverrideIndex.IsSet() && Sel.OverrideIndex.GetValue() < Tracks->Num())
2730       Записывает в SelectedTrackIndex значение Sel.OverrideIndex.GetValue()
2732     Иначе
2734       Объявляет — TArray<int32> CandidateIndices;
2736       Если (Sel.Language_RFC4647.IsSet())
2738         Объявляет — TArray<BCP47::FLanguageTag> CandList;
2739         Цикл — for(int32 i=0; i<Tracks->Num(); ++i)
2741           Вызывает CandList.Emplace((*Tracks)[i].Meta.LanguageTagRFC5646)
2743         Записывает в CandidateIndices значение BCP47::FindExtendedFilteringMatch(CandList, Sel.Language_RFC4647.GetValue())
2746       Если (CandidateIndices.Num() && Sel.Kind.IsSet())
2748         Объявляет — TArray<int32> TempList;
2749         Цикл — for(int32 i=0; i<CandidateIndices.Num(); ++i)
2751           Если ((*Tracks)[CandidateIndices[i]].Meta.Kind.Equals(Sel.Kind.GetValue()))
2753             Вызывает TempList.Emplace(CandidateIndices[i])
2757         Если (TempList.Num())
2759           Вызывает Swap(TempList, CandidateIndices)
2765       Записывает в SelectedTrackIndex значение CandidateIndices.Num() ? CandidateIndices[0] : 0
2768   Если (Tracks && SelectedTrackIndex < Tracks->Num() && (*Tracks)[SelectedTrackIndex].Meta.StreamDetails.Num())
2770     Объявляет — const FMultiVariantPlaylistHLS::FInternalTrackMetadata& Track((*Tracks)[SelectedTrackIndex]);
2772     Записывает в st.MetaID значение Track.Meta.ID
2773     Записывает в st.TrackIndex значение SelectedTrackIndex
2774     Записывает в st.StreamIndex значение 0
2775     Записывает в st.bIsSelected значение true
2777     Записывает в st.BufferSourceInfo значение MakeSharedTS<FBufferSourceInfo>()
2778     Записывает в st.BufferSourceInfo->PeriodID значение TimelineMediaAsset->GetAssetIdentifier()
2779     Записывает в st.BufferSourceInfo->PeriodAdaptationSetID значение st.MetaID
2780     Записывает в st.BufferSourceInfo->Kind значение Track.Meta.Kind
2781     Записывает в st.BufferSourceInfo->LanguageTag значение Track.Meta.LanguageTagRFC5646
2782     Записывает в st.BufferSourceInfo->Codec значение Util::GetBaseCodec(Track.Meta.HighestBandwidthCodec.GetCodecSpecifierRFC6381())
2783     Записывает в st.BufferSourceInfo->HardIndex значение st.TrackIndex
2785     Объявляет — FStreamLoadRequest LoadReq;
2786     Если (TimelineMediaAsset->GetVariantPlaylist(LoadReq.Request, PlayerSessionServices, StreamType, Pwy, SelectedTrackIndex,0, SelectedTrackStream[0].TrackIndex,0).IsOK())
2788       Записывает в st.ActivePlaylist значение TimelineMediaAsset->GetExistingMediaPlaylistFromLoadRequest(LoadReq.Request)
2789       Если (!st.ActivePlaylist.IsValid())
2791         Вызывает NewLoadReq.Add(LoadReq.Request)
2792         Операция — ++NumPending
2794       Иначе
2794         Если (!st.ActivePlaylist->ActivateIsReady())
2796           Операция — ++NumPending
2801 Если (NumPending)
2803   Вызывает TimelineMediaAsset->AddNewMediaPlaylistLoadRequests(NewLoadReq)
2804   Записывает в CurrentReadyState значение IManifest::IPlayPeriod::EReadyState::Preparing
2806 Иначе
2808   Записывает в CurrentReadyState значение IManifest::IPlayPeriod::EReadyState::IsReady
```

<a id="sym-445960"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetDefaultStartingBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2812 · function

```
int64 Electra::FActiveHLSPlaylist::FPlayPeriod::GetDefaultStartingBitrate() const
```

Границы Ctags · строки 2812–2836

```
2814 Объявляет — auto Pwy = TimelineMediaAsset->GetCurrentPathway();
2815 Если (Pwy.IsValid())
2817   Объявляет — const FMultiVariantPlaylistHLS::FInternalTrackMetadata* Track = nullptr;
2818   Если (Pwy->VideoTracks.Num())
2820     Записывает в Track значение &Pwy->VideoTracks[0]
2822   Иначе
2822     Если (Pwy->AudioTracks.Num())
2824       Записывает в Track значение &Pwy->AudioTracks[0]
2826   Если (Track)
2828     Вызывает check(Track->Meta.StreamDetails.Num())
2829     Если (Track->Meta.StreamDetails.Num())
2831       Возвращает Track->Meta.StreamDetails[0].Bandwidth
2835 Возвращает -1
```

<a id="sym-445961"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetSelectedStreamBufferSourceInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2838 · function

```
TSharedPtrTS<FBufferSourceInfo> Electra::FActiveHLSPlaylist::FPlayPeriod::GetSelectedStreamBufferSourceInfo(EStreamType InStreamType)
```

Границы Ctags · строки 2838–2853

```
2840 Если (InStreamType == EStreamType::Video && SelectedTrackStream[0].bIsSelected)
2842   Возвращает SelectedTrackStream[0].BufferSourceInfo
2844 Иначе
2844   Если (InStreamType == EStreamType::Audio && SelectedTrackStream[1].bIsSelected)
2846     Возвращает SelectedTrackStream[1].BufferSourceInfo
2848   Иначе
2848     Если (InStreamType == EStreamType::Subtitle && SelectedTrackStream[2].bIsSelected)
2850       Возвращает SelectedTrackStream[2].BufferSourceInfo
2852 Возвращает nullptr
```

<a id="sym-445962"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetSelectedAdaptationSetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2855 · function

```
FString Electra::FActiveHLSPlaylist::FPlayPeriod::GetSelectedAdaptationSetID(EStreamType InStreamType)
```

Границы Ctags · строки 2855–2859

```
2857 Объявляет — const FSelectedTrackStream& ts = SelectedTrackStream[StreamTypeToArrayIndex(InStreamType)];
2858 Возвращает ts.bIsSelected ? ts.MetaID : FString()
```

<a id="sym-445963"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::ChangeTrackStreamPreference

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2861 · function

```
IManifest::IPlayPeriod::ETrackChangeResult Electra::FActiveHLSPlaylist::FPlayPeriod::ChangeTrackStreamPreference(EStreamType InStreamType,const FStreamSelectionAttributes & InStreamAttributes)
```

Границы Ctags · строки 2861–2902

```
2864 Если (InStreamType == EStreamType::Video)
2866   Возвращает IManifest::IPlayPeriod::ETrackChangeResult::StartOver
2870 Если (TimelineMediaAsset->InitialPlaylistType == FPlaylistParserHLS::EPlaylistType::Live && !TimelineMediaAsset->bHasProgramDateTime && !TimelineMediaAsset->bInitialHasEndList)
2872   Возвращает IManifest::IPlayPeriod::ETrackChangeResult::StartOver
2875 Объявляет — FPlayPeriod TempPeriod(PlayerSessionServices, TimelineMediaAsset);
2876 Вызывает TempPeriod.SetStreamPreferences(InStreamType, InStreamAttributes)
2877 Вызывает TempPeriod.PrepareForPlay()
2878 Объявляет — const TArray<FMultiVariantPlaylistHLS::FInternalTrackMetadata>* Tracks = nullptr;
2879 Объявляет — const int32 stIdx = StreamTypeToArrayIndex(InStreamType);
2880 Объявляет — auto Pwy = TimelineMediaAsset->GetCurrentPathway();
2881 Если (Pwy.IsValid())
2883   Если (stIdx == 0 && Pwy->VideoTracks.Num())
2885     Записывает в Tracks значение &Pwy->VideoTracks
2887   Иначе
2887     Если (stIdx == 1 && Pwy->AudioTracks.Num())
2889       Записывает в Tracks значение &Pwy->AudioTracks
2891     Иначе
2891       Если (stIdx == 2 && Pwy->SubtitleTracks.Num())
2893         Записывает в Tracks значение &Pwy->SubtitleTracks
2897 Если (!Tracks || ((*Tracks)[SelectedTrackStream[stIdx].TrackIndex].bIsVariant || (*Tracks)[TempPeriod.SelectedTrackStream[stIdx].TrackIndex].bIsVariant))
2899   Возвращает IManifest::IPlayPeriod::ETrackChangeResult::StartOver
2901 Возвращает IManifest::IPlayPeriod::ETrackChangeResult::NewPeriodNeeded
```

<a id="sym-445964"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetMediaAsset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2904 · function

```
TSharedPtrTS<ITimelineMediaAsset> Electra::FActiveHLSPlaylist::FPlayPeriod::GetMediaAsset() const
```

Границы Ctags · строки 2904–2907

```
2906 Возвращает TimelineMediaAsset
```

<a id="sym-445965"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::SelectStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2909 · function

```
void Electra::FActiveHLSPlaylist::FPlayPeriod::SelectStream(const FString & InAdaptationSetID,const FString & InRepresentationID,int32 InQualityIndex,int32 InMaxQualityIndex)
```

Границы Ctags · строки 2909–2946

```
2911 Объявляет — int32 TypeIndex = -1;
2912 Если (SelectedTrackStream[0].MetaID.Equals(InAdaptationSetID) && SelectedTrackStream[0].bIsSelected)
2914   Записывает в TypeIndex значение 0
2916 Иначе
2916   Если (SelectedTrackStream[1].MetaID.Equals(InAdaptationSetID) && SelectedTrackStream[1].bIsSelected)
2918     Записывает в TypeIndex значение 1
2920   Иначе
2920     Если (SelectedTrackStream[2].MetaID.Equals(InAdaptationSetID) && SelectedTrackStream[2].bIsSelected)
2922       Записывает в TypeIndex значение 2
2924     Иначе
2926       Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("ABR tried to activate a stream from an inactive AdaptationSet!")))
2927       Завершает вызов без значения
2929 Объявляет — TSharedPtrTS<FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet> Adapt = TimelineMediaAsset->GetAdaptationSet(InAdaptationSetID);
2930 Если (!Adapt.IsValid())
2932   Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Error, FString::Printf(TEXT("ABR tried to activate a bad AdaptationSet!")))
2933   Завершает вызов без значения
2935 Цикл — for(int32 nRepIdx=0; nRepIdx<Adapt->Representations.Num(); ++nRepIdx)
2937   Если (Adapt->GetRepresentationByIndex(nRepIdx)->GetUniqueIdentifier().Equals(InRepresentationID))
2939     Записывает в SelectedTrackStream[TypeIndex].StreamIndex значение nRepIdx
2940     Записывает в SelectedTrackStream[TypeIndex].QualityIndex значение InQualityIndex
2941     Записывает в SelectedTrackStream[TypeIndex].MaxQualityIndex значение InMaxQualityIndex
2942     Завершает вызов без значения
2945 Вызывает LogMessage(PlayerSessionServices, IInfoLog::ELevel::Warning, FString::Printf(TEXT("ABR tried to activate a representation that was not found in the active AdaptationSet!")))
```

<a id="sym-445966"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::TriggerInitSegmentPreload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2948 · function

```
void Electra::FActiveHLSPlaylist::FPlayPeriod::TriggerInitSegmentPreload(const TArray<FInitSegmentPreload> & InInitSegmentsToPreload)
```

Границы Ctags · строки 2948–2952

```
2949 Пустое тело функции.
```

<a id="sym-445967"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetActiveMediaPlaylists

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2954 · function

```
void Electra::FActiveHLSPlaylist::FPlayPeriod::GetActiveMediaPlaylists(TArray<TSharedPtr<FMediaPlaylistAndStateHLS,ESPMode::ThreadSafe>> & OutActivePlaylists)
```

Границы Ctags · строки 2954–2964

```
2956 Цикл — for(int32 i=0; i<3; ++i)
2958   Объявляет — TSharedPtr<FMediaPlaylistAndStateHLS, ESPMode::ThreadSafe> MediaPlaylist(SelectedTrackStream[i].ActivePlaylist);
2959   Если (SelectedTrackStream[i].bIsSelected && MediaPlaylist.IsValid())
2961     Вызывает OutActivePlaylists.Emplace(MoveTemp(MediaPlaylist))
```

<a id="sym-445968"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetAverageSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 2966 · function

```
void Electra::FActiveHLSPlaylist::FPlayPeriod::GetAverageSegmentDuration(FTimeValue & OutAverageSegmentDuration,const FString & InAdaptationSetID,const FString &)
```

Границы Ctags · строки 2966–3002

```
2971 Объявляет — TSharedPtr<FMediaPlaylistAndStateHLS, ESPMode::ThreadSafe> MediaPlaylist;
2973 Если (SelectedTrackStream[0].bIsSelected && SelectedTrackStream[0].MetaID.Equals(InAdaptationSetID))
2975   Записывает в MediaPlaylist значение SelectedTrackStream[0].ActivePlaylist
2978 Иначе
2978   Если (SelectedTrackStream[1].bIsSelected && SelectedTrackStream[1].MetaID.Equals(InAdaptationSetID))
2980     Записывает в MediaPlaylist значение SelectedTrackStream[1].ActivePlaylist
2983   Иначе
2983     Если (SelectedTrackStream[2].bIsSelected && SelectedTrackStream[2].MetaID.Equals(InAdaptationSetID))
2985       Записывает в MediaPlaylist значение SelectedTrackStream[2].ActivePlaylist
2987 Объявляет — TSharedPtr<FMediaPlaylistHLS, ESPMode::ThreadSafe> mp(MediaPlaylist.IsValid() ? MediaPlaylist->GetPlaylist() : nullptr);
2988 Если (mp.IsValid())
2990   Если (mp->MediaSegments.Num())
2992     Записывает в OutAverageSegmentDuration значение mp->Duration / mp->MediaSegments.Num()
2994   Иначе
2996     Записывает в OutAverageSegmentDuration значение mp->TargetDuration
```

<a id="sym-445969"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::IncreaseSegmentFetchDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 3005 · function

```
void Electra::FActiveHLSPlaylist::FPlayPeriod::IncreaseSegmentFetchDelay(const FTimeValue & InIncreaseAmount)
```

Границы Ctags · строки 3005–3008

```
3006 Пустое тело функции.
```

<a id="sym-445970"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::SetTimestampAdjustIfNecessary

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 3012 · function

```
void Electra::FActiveHLSPlaylist::FPlayPeriod::SetTimestampAdjustIfNecessary(const TSharedPtrTS<FStreamSegmentRequestCommon> & InSegment)
```

Границы Ctags · строки 3012–3024

```
3016 Объявляет — TSharedPtr<FMediaPlaylistHLS, ESPMode::ThreadSafe> mp(InSegment->HLS.Playlist->GetPlaylist());
3018 Если (mp->PlaylistType == FPlaylistParserHLS::EPlaylistType::VOD || mp->PlaylistType == FPlaylistParserHLS::EPlaylistType::Event || (mp->PlaylistType == FPlaylistParserHLS::EPlaylistType::Live && TimelineMediaAsset->GetInitialMediaPlaylistHadEndOfList()) || (mp->PlaylistType == FPlaylistParserHLS::EPlaylistType::Live && mp->bHasProgramDateTime))
3022   Записывает в InSegment->TimestampVars.bGetAndAdjustByFirstTimestamp значение true
```

<a id="sym-445971"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetStartingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 3026 · function

```
IManifest::FResult Electra::FActiveHLSPlaylist::FPlayPeriod::GetStartingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & InStartPosition,ESearchType InSearchType)
```

Границы Ctags · строки 3026–3241

```
3028 Объявляет — TSharedPtrTS<FMultiVariantPlaylistHLS::FPathwayStreamInfs> Pwy = TimelineMediaAsset.IsValid() ? TimelineMediaAsset->GetCurrentPathway() : nullptr;
3029 Если (!Pwy.IsValid())
3031   Возвращает IManifest::FResult(IManifest::FResult::EType::NotLoaded)
3035 Объявляет — TArray<FStreamLoadRequest> LoadReq;
3036 Цикл — for(int32 nStreamTypeIdx=0; nStreamTypeIdx<3; ++nStreamTypeIdx)
3039   Вызывает SelectedTrackStream[nStreamTypeIdx].ActivePlaylist.Reset()
3041   Если (SelectedTrackStream[nStreamTypeIdx].bIsSelected)
3043     Объявляет — EStreamType StreamType = nStreamTypeIdx==0 ? EStreamType::Video:nStreamTypeIdx==1 ?EStreamType::Audio : EStreamType::Subtitle;
3044     Записывает в LoadReq.Emplace_GetRef().Type значение StreamType
3045     Объявляет — FErrorDetail Error = TimelineMediaAsset->GetVariantPlaylist(LoadReq.Last().Request, PlayerSessionServices, StreamType, Pwy, SelectedTrackStream[nStreamTypeIdx].TrackIndex, SelectedTrackStream[nStreamTypeIdx].StreamIndex, SelectedTrackStream[0].TrackIndex, SelectedTrackStream[0].StreamIndex);
3048     Если (Error.IsSet())
3050       Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound).SetErrorDetail(Error)
3055 Если (LoadReq.IsEmpty())
3057   Возвращает IManifest::FResult(IManifest::FResult::EType::NotLoaded)
3061 Объявляет — int32 NumPending = 0;
3062 Объявляет — TArray<TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe>> NewLoadReq;
3063 Цикл — for(int32 i=0; i<LoadReq.Num(); ++i)
3065   Записывает в LoadReq[i].Playlist значение TimelineMediaAsset->GetExistingMediaPlaylistFromLoadRequest(LoadReq[i].Request)
3066   Если (!LoadReq[i].Playlist.IsValid())
3068     Вызывает NewLoadReq.Add(LoadReq[i].Request)
3069     Операция — ++NumPending
3071   Иначе
3074     Записывает в SelectedTrackStream[StreamTypeToArrayIndex(LoadReq[i].Type)].ActivePlaylist значение LoadReq[i].Playlist
3075     Если (!LoadReq[i].Playlist->ActivateIsReady())
3077       Операция — ++NumPending
3081 Вызывает TimelineMediaAsset->AddNewMediaPlaylistLoadRequests(NewLoadReq)
3082 Если (NumPending)
3084   Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound).RetryAfterMilliseconds(50)
3087 Объявляет — TSharedPtrTS<FStreamSegmentRequestCommon> Segment;
3088 Объявляет — FTimelineMediaAsset::FSegSearchParam SegParam;
3089 Объявляет — FTimeValue TryAgainAt;
3093 Объявляет — TSharedPtrTS<FStreamSegmentRequestCommon> StartSegmentRequest = MakeSharedTS<FStreamSegmentRequestCommon>();
3094 Записывает в StartSegmentRequest->bIsInitialStartRequest значение true
3095 Записывает в StartSegmentRequest->TimestampSequenceIndex значение InSequenceState.GetSequenceIndex()
3097 Объявляет — bool bFrameAccurateSearch = InStartPosition.Options.bFrameAccuracy;
3098 Если (bFrameAccurateSearch)
3101   Записывает в InSearchType значение IManifest::ESearchType::Before
3103 Объявляет — FTimeValue PlayRangeEnd = InStartPosition.Options.PlaybackRange.End;
3104 Вызывает check(PlayRangeEnd.IsValid())
3106 Объявляет — bool bAnyStreamAtEOS = false;
3107 Объявляет — bool bAllStreamsAtEOS = true;
3108 Объявляет — TArray<TSharedPtrTS<FStreamSegmentRequestCommon>> DependentStreams;
3109 Цикл — for(int32 nStr=0; nStr<LoadReq.Num(); ++nStr)
3111   Объявляет — int32 SelectedTrackTypeIndex = StreamTypeToArrayIndex(LoadReq[nStr].Type);
3112   Записывает в SegParam.SearchType значение InSearchType
3113   Записывает в SegParam.Start значение InStartPosition
3114   Записывает в SegParam.QualityIndex значение SelectedTrackStream[SelectedTrackTypeIndex].QualityIndex
3115   Записывает в SegParam.MaxQualityIndex значение SelectedTrackStream[SelectedTrackTypeIndex].MaxQualityIndex
3116   Записывает в SegParam.SequenceState значение InSequenceState
3117   Записывает в SegParam.bFrameAccurateSearch значение bFrameAccurateSearch
3118   Записывает в SegParam.LastPTS значение PlayRangeEnd
3120   Объявляет — FTimelineMediaAsset::ESegSearchResult SegRes = TimelineMediaAsset->FindSegment(Segment, TryAgainAt, PlayerSessionServices, LoadReq[nStr].Playlist, SegParam);
3121   Если (SegRes == FTimelineMediaAsset::ESegSearchResult::Failed || SegRes == FTimelineMediaAsset::ESegSearchResult::BeforeStart)
3123     Возвращает IManifest::FResult(SegRes == FTimelineMediaAsset::ESegSearchResult::Failed ? IManifest::FResult::EType::NotFound : IManifest::FResult::EType::BeforeStart).SetErrorDetail(FErrorDetail().SetMessage("Failed to locate start segment"))
3125   Иначе
3125     Если (SegRes == FTimelineMediaAsset::ESegSearchResult::UnsupportedDRM)
3127       Возвращает IManifest::FResult(IManifest::FResult::EType::Error).SetErrorDetail(TimelineMediaAsset->GetLastError())
3129     Иначе
3129       Если (SegRes == FTimelineMediaAsset::ESegSearchResult::PastEOS || SegRes == FTimelineMediaAsset::ESegSearchResult::Ended)
3131         Записывает в Segment->bIsEOSSegment значение true
3132         Записывает в bAnyStreamAtEOS значение true
3134   Вызывает check(SegRes == FTimelineMediaAsset::ESegSearchResult::Found || SegRes == FTimelineMediaAsset::ESegSearchResult::PastEOS || SegRes == FTimelineMediaAsset::ESegSearchResult::Ended)
3135   Вызывает check(Segment.IsValid())
3136   Если (SegRes == FTimelineMediaAsset::ESegSearchResult::Found)
3138     Записывает в bAllStreamsAtEOS значение false
3140   Записывает в Segment->StreamType значение LoadReq[nStr].Type
3141   Записывает в Segment->Period значение TimelineMediaAsset
3142   Записывает в Segment->AdaptationSet значение TimelineMediaAsset->GetAdaptationSetByTypeAndIndex(LoadReq[nStr].Type, SelectedTrackStream[SelectedTrackTypeIndex].TrackIndex)
3143   Записывает в Segment->Representation значение Segment->AdaptationSet->GetRepresentationByIndex(SelectedTrackStream[SelectedTrackTypeIndex].StreamIndex)
3144   Записывает в Segment->SourceBufferInfo[SelectedTrackTypeIndex] значение SelectedTrackStream[SelectedTrackTypeIndex].BufferSourceInfo
3145   Записывает в Segment->CodecInfo[SelectedTrackTypeIndex] значение Segment->Representation->GetCodecInformation()
3146   Записывает в Segment->bIgnoreVideo значение Segment->StreamType != EStreamType::Video
3147   Записывает в Segment->bIgnoreAudio значение Segment->StreamType != EStreamType::Audio
3148   Записывает в Segment->bIgnoreSubtitles значение Segment->StreamType != EStreamType::Subtitle
3149   Если (bFrameAccurateSearch)
3151     Записывает в Segment->FrameAccurateStartTime значение InStartPosition.Time
3153   Вызывает SetTimestampAdjustIfNecessary(Segment)
3155   Вызывает DependentStreams.Emplace(MoveTemp(Segment))
3158 Цикл — for(int32 i=1; i<DependentStreams.Num(); ++i)
3161   Если (DependentStreams[i]->HLS.Playlist == DependentStreams[i-1]->HLS.Playlist)
3163     Выбор ветви — switch(DependentStreams[i]->StreamType)
3165       Ветка EStreamType::Video
3167         Записывает в DependentStreams[i-1]->bIsMultiplex значение true
3168         Записывает в DependentStreams[i-1]->bIgnoreVideo значение false
3169         Записывает в DependentStreams[i-1]->SourceBufferInfo[StreamTypeToArrayIndex(EStreamType::Video)] значение DependentStreams[i]->SourceBufferInfo[StreamTypeToArrayIndex(EStreamType::Video)]
3170         Записывает в DependentStreams[i-1]->CodecInfo[StreamTypeToArrayIndex(EStreamType::Video)] значение DependentStreams[i]->CodecInfo[StreamTypeToArrayIndex(EStreamType::Video)]
3171         Выходит из ближайшего цикла или switch — break;
3173       Ветка EStreamType::Audio
3175         Записывает в DependentStreams[i-1]->bIsMultiplex значение true
3176         Записывает в DependentStreams[i-1]->bIgnoreAudio значение false
3177         Записывает в DependentStreams[i-1]->SourceBufferInfo[StreamTypeToArrayIndex(EStreamType::Audio)] значение DependentStreams[i]->SourceBufferInfo[StreamTypeToArrayIndex(EStreamType::Audio)]
3178         Записывает в DependentStreams[i-1]->CodecInfo[StreamTypeToArrayIndex(EStreamType::Audio)] значение DependentStreams[i]->CodecInfo[StreamTypeToArrayIndex(EStreamType::Audio)]
3179         Выходит из ближайшего цикла или switch — break;
3181       Ветка EStreamType::Subtitle
3183         Записывает в DependentStreams[i-1]->bIsMultiplex значение true
3184         Записывает в DependentStreams[i-1]->bIgnoreSubtitles значение false
3185         Записывает в DependentStreams[i-1]->SourceBufferInfo[StreamTypeToArrayIndex(EStreamType::Subtitle)] значение DependentStreams[i]->SourceBufferInfo[StreamTypeToArrayIndex(EStreamType::Subtitle)]
3186         Записывает в DependentStreams[i-1]->CodecInfo[StreamTypeToArrayIndex(EStreamType::Subtitle)] значение DependentStreams[i]->CodecInfo[StreamTypeToArrayIndex(EStreamType::Subtitle)]
3187         Выходит из ближайшего цикла или switch — break;
3190     Вызывает DependentStreams.RemoveAt(i)
3191     Операция — --i
3196 Цикл — for(int32 i=0; i<3; ++i)
3198   Вызывает SelectedTrackStream[i].ActivePlaylist.Reset()
3200 Цикл — for(int32 i=0; i<DependentStreams.Num(); ++i)
3203   Если (i == 0 && DependentStreams[i]->HLS.bNoPDTMapping)
3206     Вызывает TimelineMediaAsset->InternalMediaTimeline.ResyncNeeded()
3207     Вызывает DependentStreams[i]->FirstTimestampReceivedDelegate.BindSPLambda(TimelineMediaAsset.ToSharedRef(), [That=TimelineMediaAsset.ToWeakPtr()](TSharedPtrTS<FStreamSegmentRequestCommon> InSegment) { TSharedPtr<FTimelineMediaAsset, ESPMode::ThreadSafe> ma = That.Pin(); if (ma.IsValid()) { ma->UpdateTimelineFromMediaSegment(InSegment); } })
3217   Записывает в SelectedTrackStream[StreamTypeToArrayIndex(DependentStreams[i]->GetType())].ActivePlaylist значение DependentStreams[i]->HLS.Playlist
3222 Если (!StartSegmentRequest->GetFirstPTS().IsValid())
3224   Вызывает check(DependentStreams.Num())
3225   Записывает в StartSegmentRequest->AST значение DependentStreams[0]->AST
3226   Записывает в StartSegmentRequest->AdditionalAdjustmentTime значение DependentStreams[0]->AdditionalAdjustmentTime
3227   Записывает в StartSegmentRequest->PeriodStart значение DependentStreams[0]->PeriodStart
3228   Записывает в StartSegmentRequest->Segment значение DependentStreams[0]->Segment
3231 Записывает в StartSegmentRequest->DependentStreams значение MoveTemp(DependentStreams)
3232 Записывает в OutSegment значение MoveTemp(StartSegmentRequest)
3235 Если (bAnyStreamAtEOS && bAllStreamsAtEOS)
3237   Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
3240 Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
```

<a id="sym-445972"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetStartingSegment::__anon6b973a3a0c02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 3208 · function

```
Electra::FActiveHLSPlaylist::FPlayPeriod::GetStartingSegment::__anon6b973a3a0c02(TSharedPtrTS<FStreamSegmentRequestCommon> InSegment)
```

Лямбда AST · строки 3208–3214

```
3207 Захват лямбды — [That=TimelineMediaAsset.ToWeakPtr()]
3209 Объявляет — TSharedPtr<FTimelineMediaAsset, ESPMode::ThreadSafe> ma = That.Pin();
3210 Если (ma.IsValid())
3212   Вызывает ma->UpdateTimelineFromMediaSegment(InSegment)
```

<a id="sym-445973"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 3243 · function

```
IManifest::FResult Electra::FActiveHLSPlaylist::FPlayPeriod::GetSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FStreamSegmentRequestCommon * InSegment,const FPlayStartOptions & InOptions,ENextSegType InNextType)
```

Границы Ctags · строки 3243–3515

```
3245 Вызывает check(InSegment)
3247 Объявляет — int32 SelectedTrackTypeIndex = StreamTypeToArrayIndex(InSegment->StreamType);
3248 Если (!SelectedTrackStream[SelectedTrackTypeIndex].bIsSelected)
3252   Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound)
3255 Объявляет — auto Pwy = TimelineMediaAsset->GetCurrentPathway();
3256 Объявляет — FStreamLoadRequest LoadReq;
3257 Записывает в LoadReq.Type значение InSegment->StreamType
3258 Объявляет — FErrorDetail Error = TimelineMediaAsset->GetVariantPlaylist(LoadReq.Request, PlayerSessionServices, InSegment->StreamType, Pwy, SelectedTrackStream[SelectedTrackTypeIndex].TrackIndex, SelectedTrackStream[SelectedTrackTypeIndex].StreamIndex, SelectedTrackStream[0].TrackIndex, SelectedTrackStream[0].StreamIndex);
3261 Если (Error.IsSet())
3263   Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound).SetErrorDetail(Error)
3265 Цикл — for(int32 i=0; i<3; ++i)
3267   Если (SelectedTrackStream[i].bIsSelected)
3269     Записывает в LoadReq.Request->bIsPrimaryPlaylist значение i==SelectedTrackTypeIndex
3270     Выходит из ближайшего цикла или switch — break;
3274 Объявляет — int32 NumPending = 0;
3275 Объявляет — TArray<TSharedPtr<FLoadRequestHLSPlaylist, ESPMode::ThreadSafe>> NewLoadReq;
3276 Записывает в LoadReq.Playlist значение TimelineMediaAsset->GetExistingMediaPlaylistFromLoadRequest(LoadReq.Request)
3277 Если (!LoadReq.Playlist.IsValid())
3279   Вызывает NewLoadReq.Add(LoadReq.Request)
3280   Операция — ++NumPending
3282 Иначе
3285   Записывает в SelectedTrackStream[SelectedTrackTypeIndex].ActivePlaylist значение LoadReq.Playlist
3286   Если (!LoadReq.Playlist->ActivateIsReady())
3288     Операция — ++NumPending
3291 Если (NumPending)
3293   Вызывает TimelineMediaAsset->AddNewMediaPlaylistLoadRequests(NewLoadReq)
3294   Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound).RetryAfterMilliseconds(50)
3298 Объявляет — TSharedPtrTS<FStreamSegmentRequestCommon> Segment;
3299 Объявляет — FTimelineMediaAsset::FSegSearchParam SegParam;
3300 Объявляет — FTimeValue TryAgainAfter;
3302 Записывает в SegParam.QualityIndex значение SelectedTrackStream[SelectedTrackTypeIndex].QualityIndex
3303 Записывает в SegParam.MaxQualityIndex значение SelectedTrackStream[SelectedTrackTypeIndex].MaxQualityIndex
3304 Вызывает SegParam.SequenceState.SetSequenceIndex(InSegment->TimestampSequenceIndex)
3305 Записывает в SegParam.bFrameAccurateSearch значение false
3306 Объявляет — FTimeValue PlayRangeEnd = InOptions.PlaybackRange.End;
3307 Вызывает check(PlayRangeEnd.IsValid())
3308 Записывает в SegParam.LastPTS значение PlayRangeEnd
3311 Объявляет — bool bSetNextExpectedTime = false;
3312 Если (LoadReq.Playlist == InSegment->HLS.Playlist)
3314   Вызывает check(InNextType != ENextSegType::StartOver)
3315   Записывает в SegParam.MediaSequenceIndex значение InSegment->Segment.Number
3317   Вызывает SegParam.Start.Time.SetFromHNS(InSegment->Segment.Time + InSegment->Segment.Duration)
3318   Обновляет SegParam.Start.Time операцией += с InSegment->AdditionalAdjustmentTime
3319   Если (InNextType == ENextSegType::Next)
3321     Операция — ++SegParam.MediaSequenceIndex
3325   Записывает в bSetNextExpectedTime значение InSegment->TimestampVars.Next.bFailed
3327 Иначе
3331   Если (TimelineMediaAsset->bHasProgramDateTime || TimelineMediaAsset->bInitialHasEndList || TimelineMediaAsset->InitialPlaylistType != FPlaylistParserHLS::EPlaylistType::Live)
3333     Если (InNextType == ENextSegType::Next)
3335       Записывает в SegParam.SearchType значение IManifest::ESearchType::StrictlyAfter
3336       Вызывает SegParam.Start.Time.SetFromHNS(InSegment->Segment.Time + InSegment->Segment.Duration*3/4)
3337       Обновляет SegParam.Start.Time операцией += с InSegment->AdditionalAdjustmentTime
3339     Иначе
3339       Если (InNextType == ENextSegType::StartOver)
3341         Записывает в SegParam.SearchType значение IManifest::ESearchType::Before
3342         Вызывает SegParam.Start.Time.SetFromHNS(InSegment->Segment.Time)
3343         Обновляет SegParam.Start.Time операцией += с InSegment->AdditionalAdjustmentTime
3345       Иначе
3347         Записывает в SegParam.SearchType значение IManifest::ESearchType::Same
3348         Вызывает SegParam.Start.Time.SetFromHNS(InSegment->Segment.Time)
3349         Обновляет SegParam.Start.Time операцией += с InSegment->AdditionalAdjustmentTime
3352   Иначе
3354     Вызывает check(InNextType != ENextSegType::StartOver)
3356     Записывает в SegParam.DiscontinuityIndex значение InSegment->HLS.DiscontinuitySequence
3361     Записывает в SegParam.LocalPosition значение InSegment->HLS.LocalIndex > 0 ? InSegment->HLS.LocalIndex - 1 : InSegment->HLS.LocalIndex
3363     Вызывает SegParam.Start.Time.SetFromHNS(InSegment->Segment.Time + InSegment->Segment.Duration)
3364     Обновляет SegParam.Start.Time операцией += с InSegment->AdditionalAdjustmentTime
3366     Записывает в bSetNextExpectedTime значение true
3371 Объявляет — FTimelineMediaAsset::ESegSearchResult SegRes = TimelineMediaAsset->FindSegment(Segment, TryAgainAfter, PlayerSessionServices, LoadReq.Playlist, SegParam);
3372 Если (SegRes == FTimelineMediaAsset::ESegSearchResult::Failed || SegRes == FTimelineMediaAsset::ESegSearchResult::BeforeStart)
3374   Возвращает IManifest::FResult(SegRes == FTimelineMediaAsset::ESegSearchResult::Failed ? IManifest::FResult::EType::NotFound : IManifest::FResult::EType::BeforeStart).SetErrorDetail(FErrorDetail().SetMessage("Failed to locate start segment"))
3376 Иначе
3376   Если (SegRes == FTimelineMediaAsset::ESegSearchResult::UnsupportedDRM)
3378     Возвращает IManifest::FResult(IManifest::FResult::EType::Error).SetErrorDetail(TimelineMediaAsset->GetLastError())
3380   Иначе
3380     Если (SegRes == FTimelineMediaAsset::ESegSearchResult::PastEOS || SegRes == FTimelineMediaAsset::ESegSearchResult::Ended)
3382       Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS).RetryAfter(TryAgainAfter)
3384     Иначе
3386       Вызывает check(Segment.IsValid())
3387       Если (Segment.IsValid())
3389         Записывает в Segment->StreamType значение LoadReq.Type
3390         Записывает в Segment->Period значение TimelineMediaAsset
3391         Записывает в Segment->AdaptationSet значение TimelineMediaAsset->GetAdaptationSetByTypeAndIndex(LoadReq.Type, SelectedTrackStream[SelectedTrackTypeIndex].TrackIndex)
3392         Записывает в Segment->Representation значение Segment->AdaptationSet->GetRepresentationByIndex(SelectedTrackStream[SelectedTrackTypeIndex].StreamIndex)
3393         Записывает в Segment->SourceBufferInfo[SelectedTrackTypeIndex] значение SelectedTrackStream[SelectedTrackTypeIndex].BufferSourceInfo
3394         Записывает в Segment->CodecInfo[SelectedTrackTypeIndex] значение Segment->Representation->GetCodecInformation()
3395         Записывает в Segment->bIgnoreVideo значение Segment->StreamType != EStreamType::Video
3396         Записывает в Segment->bIgnoreAudio значение Segment->StreamType != EStreamType::Audio
3397         Записывает в Segment->bIgnoreSubtitles значение Segment->StreamType != EStreamType::Subtitle
3399         Если (Segment->HLS.bNoPDTMapping && LoadReq.Request->bIsPrimaryPlaylist)
3401           Вызывает Segment->FirstTimestampReceivedDelegate.BindSPLambda(TimelineMediaAsset.ToSharedRef(), [That=TimelineMediaAsset.ToWeakPtr()](TSharedPtrTS<FStreamSegmentRequestCommon> InSegment) { TSharedPtr<FTimelineMediaAsset, ESPMode::ThreadSafe> ma = That.Pin(); if (ma.IsValid()) { ma->UpdateTimelineFromMediaSegment(InSegment); } })
3412         Если (!Segment->HLS.bHasDiscontinuity || InSegment->bIsFalloffSegment)
3415           Записывает в Segment->TimestampVars.Internal значение InSegment->TimestampVars.Internal
3416           Если (bSetNextExpectedTime)
3418             Операция — static_assert(sizeof(Segment->TimestampVars.Next.ExpectedLargerThan) == sizeof(InSegment->TimestampVars.Local.First));
3423             Если (InSegment->TimestampVars.Next.bFailed)
3425               Цикл — for(int32 i=0; i<UE_ARRAY_COUNT(Segment->TimestampVars.Next.ExpectedLargerThan); ++i)
3427                 Записывает в Segment->TimestampVars.Next.ExpectedLargerThan[i] значение InSegment->TimestampVars.Next.ExpectedLargerThan[i]
3430             Иначе
3432               Объявляет — FTimeValue HalfSegmentDuration(InSegment->Segment.Duration / 2, InSegment->Segment.Timescale, 0);
3433               Цикл — for(int32 i=0; i<UE_ARRAY_COUNT(Segment->TimestampVars.Next.ExpectedLargerThan); ++i)
3435                 Записывает в Segment->TimestampVars.Next.ExpectedLargerThan[i] значение InSegment->TimestampVars.Local.First[i] + HalfSegmentDuration
3438             Записывает в Segment->TimestampVars.Next.bCheck значение true
3441         Иначе
3444           Вызывает SetTimestampAdjustIfNecessary(Segment)
3446           Объявляет — FPlayerSequenceState seqState;
3447           Вызывает seqState.SetSequenceIndex(Segment->TimestampSequenceIndex)
3448           Операция — ++seqState.PrimaryIndex
3449           Записывает в Segment->TimestampSequenceIndex значение seqState.GetSequenceIndex()
3453         Если (InSegment->bIsMultiplex)
3456           Записывает в Segment->bIsMultiplex значение true
3457           Если (Segment->StreamType == EStreamType::Video)
3459             Вызывает check(!InSegment->bIgnoreVideo)
3460             Если (!InSegment->bIgnoreAudio)
3462               Записывает в Segment->bIgnoreAudio значение false
3463               Записывает в Segment->SourceBufferInfo[StreamTypeToArrayIndex(EStreamType::Audio)] значение SelectedTrackStream[StreamTypeToArrayIndex(EStreamType::Audio)].BufferSourceInfo
3464               Записывает в Segment->CodecInfo[StreamTypeToArrayIndex(EStreamType::Audio)] значение InSegment->CodecInfo[StreamTypeToArrayIndex(EStreamType::Audio)]
3466             Если (!InSegment->bIgnoreSubtitles)
3468               Записывает в Segment->bIgnoreSubtitles значение false
3469               Записывает в Segment->SourceBufferInfo[StreamTypeToArrayIndex(EStreamType::Subtitle)] значение SelectedTrackStream[StreamTypeToArrayIndex(EStreamType::Subtitle)].BufferSourceInfo
3470               Записывает в Segment->CodecInfo[StreamTypeToArrayIndex(EStreamType::Subtitle)] значение InSegment->CodecInfo[StreamTypeToArrayIndex(EStreamType::Subtitle)]
3473           Иначе
3473             Если (Segment->StreamType == EStreamType::Audio)
3475               Вызывает check(!InSegment->bIgnoreAudio)
3476               Если (!InSegment->bIgnoreVideo)
3478                 Записывает в Segment->bIgnoreVideo значение false
3479                 Записывает в Segment->SourceBufferInfo[StreamTypeToArrayIndex(EStreamType::Video)] значение SelectedTrackStream[StreamTypeToArrayIndex(EStreamType::Video)].BufferSourceInfo
3480                 Записывает в Segment->CodecInfo[StreamTypeToArrayIndex(EStreamType::Video)] значение InSegment->CodecInfo[StreamTypeToArrayIndex(EStreamType::Video)]
3482               Если (!InSegment->bIgnoreSubtitles)
3484                 Записывает в Segment->bIgnoreSubtitles значение false
3485                 Записывает в Segment->SourceBufferInfo[StreamTypeToArrayIndex(EStreamType::Subtitle)] значение SelectedTrackStream[StreamTypeToArrayIndex(EStreamType::Subtitle)].BufferSourceInfo
3486                 Записывает в Segment->CodecInfo[StreamTypeToArrayIndex(EStreamType::Subtitle)] значение InSegment->CodecInfo[StreamTypeToArrayIndex(EStreamType::Subtitle)]
3489             Иначе
3489               Если (Segment->StreamType == EStreamType::Subtitle)
3491                 Вызывает check(!InSegment->bIgnoreSubtitles)
3492                 Если (!InSegment->bIgnoreVideo)
3494                   Записывает в Segment->bIgnoreVideo значение false
3495                   Записывает в Segment->SourceBufferInfo[StreamTypeToArrayIndex(EStreamType::Video)] значение SelectedTrackStream[StreamTypeToArrayIndex(EStreamType::Video)].BufferSourceInfo
3496                   Записывает в Segment->CodecInfo[StreamTypeToArrayIndex(EStreamType::Video)] значение InSegment->CodecInfo[StreamTypeToArrayIndex(EStreamType::Video)]
3498                 Если (!InSegment->bIgnoreAudio)
3500                   Записывает в Segment->bIgnoreAudio значение false
3501                   Записывает в Segment->SourceBufferInfo[StreamTypeToArrayIndex(EStreamType::Audio)] значение SelectedTrackStream[StreamTypeToArrayIndex(EStreamType::Audio)].BufferSourceInfo
3502                   Записывает в Segment->CodecInfo[StreamTypeToArrayIndex(EStreamType::Audio)] значение InSegment->CodecInfo[StreamTypeToArrayIndex(EStreamType::Audio)]
3507         Если (InNextType == ENextSegType::Retry)
3509           Операция — ++Segment->NumOverallRetries
3513 Записывает в OutSegment значение MoveTemp(Segment)
3514 Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
```

<a id="sym-445974"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetSegment::__anon6b973a3a0d02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 3402 · function

```
Electra::FActiveHLSPlaylist::FPlayPeriod::GetSegment::__anon6b973a3a0d02(TSharedPtrTS<FStreamSegmentRequestCommon> InSegment)
```

Лямбда AST · строки 3402–3408

```
3401 Захват лямбды — [That=TimelineMediaAsset.ToWeakPtr()]
3403 Объявляет — TSharedPtr<FTimelineMediaAsset, ESPMode::ThreadSafe> ma = That.Pin();
3404 Если (ma.IsValid())
3406   Вызывает ma->UpdateTimelineFromMediaSegment(InSegment)
```

<a id="sym-445975"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetContinuationSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 3518 · function

```
IManifest::FResult Electra::FActiveHLSPlaylist::FPlayPeriod::GetContinuationSegment(TSharedPtrTS<IStreamSegment> & OutSegment,EStreamType InStreamType,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & InStartPosition,ESearchType InSearchType)
```

Границы Ctags · строки 3518–3525

```
3520 Объявляет — FStreamSegmentRequestCommon DummyReq;
3521 Записывает в DummyReq.StreamType значение InStreamType
3522 Записывает в DummyReq.Segment.Time значение InStartPosition.Time.GetAsHNS()
3523 Записывает в DummyReq.TimestampSequenceIndex значение InSequenceState.GetSequenceIndex()
3524 Возвращает GetSegment(OutSegment, &DummyReq, InStartPosition.Options, ENextSegType::StartOver)
```

<a id="sym-445976"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetLoopingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 3527 · function

```
IManifest::FResult Electra::FActiveHLSPlaylist::FPlayPeriod::GetLoopingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & InStartPosition,ESearchType InSearchType)
```

Возвращает результат GetStartingSegment с аргументами OutSegment, InSequenceState, InStartPosition, InSearchType. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3527–3530

```
3529 Возвращает GetStartingSegment(OutSegment, InSequenceState, InStartPosition, InSearchType)
```

<a id="sym-445977"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::ValidateDownloadedSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 3532 · function

```
void Electra::FActiveHLSPlaylist::FPlayPeriod::ValidateDownloadedSegmentDuration(const FStreamSegmentRequestCommon * InRequest)
```

Границы Ctags · строки 3532–3548

```
3535 Если (InRequest && InRequest->DownloadStats.bWasSuccessful && !InRequest->DownloadStats.bInsertedFillerData && !InRequest->TimestampVars.Next.bFailed)
3539   Объявляет — double AbsDelta = Utils::AbsoluteValue(InRequest->DownloadStats.Duration - InRequest->DownloadStats.DurationDownloaded);
3540   Если (AbsDelta > 1.0)
3542     Объявляет — FURL_RFC3986 MediaURL, PlaylistURL;
3543     Вызывает MediaURL.Parse(InRequest->DownloadStats.URL.URL)
3544     Вызывает PlaylistURL.Parse(InRequest->HLS.Playlist.IsValid() ? InRequest->HLS.Playlist->URL : TEXT(""))
3545     Вызывает PlayerSessionServices->PostLog(Facility::EFacility::HLSPlaylistHandler, IInfoLog::ELevel::Warning, FString::Printf(TEXT("Media segment duration for segment %s in variant playlist %s was given as %.3f seconds but really was %.3f seconds!"), *MediaURL.GetLastPathComponent(), *PlaylistURL.GetLastPathComponent(), InRequest->DownloadStats.Duration, InRequest->DownloadStats.DurationDownloaded))
```

<a id="sym-445978"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetNextSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 3550 · function

```
IManifest::FResult Electra::FActiveHLSPlaylist::FPlayPeriod::GetNextSegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> InCurrentSegment,const FPlayStartOptions & InOptions)
```

Границы Ctags · строки 3550–3560

```
3552 Объявляет — FStreamSegmentRequestCommon* CurrentRequest = const_cast<FStreamSegmentRequestCommon*>(static_cast<const FStreamSegmentRequestCommon*>(InCurrentSegment.Get()));
3553 Вызывает ValidateDownloadedSegmentDuration(CurrentRequest)
3554 Объявляет — IManifest::FResult Result = GetSegment(OutSegment, CurrentRequest, InOptions, ENextSegType::Next);
3555 Если (Result.GetRetryAgainAtTime().IsValid())
3557   Записывает в CurrentRequest->DownloadStats.bWaitingForRemoteRetryElement значение true
3559 Возвращает Result
```

<a id="sym-445979"></a>

## Electra::FActiveHLSPlaylist::FPlayPeriod::GetRetrySegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 3562 · function

```
IManifest::FResult Electra::FActiveHLSPlaylist::FPlayPeriod::GetRetrySegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> InCurrentSegment,const FPlayStartOptions & InOptions,bool bInReplaceWithFillerData)
```

Границы Ctags · строки 3562–3584

```
3564 Объявляет — FStreamSegmentRequestCommon* CurrentRequest = const_cast<FStreamSegmentRequestCommon*>(static_cast<const FStreamSegmentRequestCommon*>(InCurrentSegment.Get()));
3565 Вызывает ValidateDownloadedSegmentDuration(CurrentRequest)
3567 Если (bInReplaceWithFillerData)
3569   Объявляет — TSharedPtrTS<FStreamSegmentRequestCommon> NewRequest = MakeSharedTS<FStreamSegmentRequestCommon>();
3570   Записывает в *NewRequest значение *CurrentRequest
3571   Записывает в NewRequest->bInsertFillerData значение true
3573   Операция — ++NewRequest->NumOverallRetries
3574   Записывает в OutSegment значение NewRequest
3575   Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
3578 Объявляет — IManifest::FResult Result = GetSegment(OutSegment, CurrentRequest, InOptions, ENextSegType::Retry);
3579 Если (Result.GetRetryAgainAtTime().IsValid())
3581   Записывает в CurrentRequest->DownloadStats.bWaitingForRemoteRetryElement значение true
3583 Возвращает Result
```

<a id="sym-445980"></a>

## Electra::FMediaPlaylistAndStateHLS::SetPlaylist

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 3590 · function

```
void Electra::FMediaPlaylistAndStateHLS::SetPlaylist(IPlayerSessionServices * InPlayerSessionServices,TSharedPtr<FMediaPlaylistHLS,ESPMode::ThreadSafe> InPlaylist,FTimeValue InNow)
```

AST · строки 3590–3687

```
3592 Вызывает check(InPlaylist.IsValid())
3594 Объявляет — auto CalcUpdateTime = [&]() -> void { if (Playlist->MediaSegments.Num()) { TimeAtWhichToReload = TimeWhenLoaded + Playlist->MediaSegments.Last().Duration; } else { TimeAtWhichToReload = TimeWhenLoaded + Playlist->TargetDuration; } };
3605 Объявляет — FScopeLock lock(&PlaylistLock);
3607 Если (!Playlist.IsValid())
3609   Записывает в Playlist значение MoveTemp(InPlaylist)
3610   Записывает в PlaylistState значение EPlaylistState::Loaded
3611   Записывает в TimeWhenLoaded значение InNow
3613   Если (Playlist->PlaylistType == FPlaylistParserHLS::EPlaylistType::VOD || Playlist->bHasEndList)
3615     Вызывает TimeAtWhichToReload.SetToInvalid()
3617   Иначе
3619     Вызывает CalcUpdateTime()
3622 Иначе
3624   Вызывает check(Playlist.IsValid())
3626   Если (InPlaylist->PlaylistType == FPlaylistParserHLS::EPlaylistType::VOD || InPlaylist->bHasEndList)
3628     Записывает в Playlist значение MoveTemp(InPlaylist)
3629     Записывает в TimeWhenLoaded значение InNow
3630     Вызывает TimeAtWhichToReload.SetToInvalid()
3631     Записывает в ReloadCount значение 0
3634   Иначе
3634     Если (InPlaylist->NextMediaSequence > Playlist->NextMediaSequence)
3636       Записывает в Playlist значение MoveTemp(InPlaylist)
3637       Записывает в TimeWhenLoaded значение InNow
3638       Вызывает CalcUpdateTime()
3639       Записывает в ReloadCount значение 0
3642     Иначе
3646       Записывает в Playlist значение MoveTemp(InPlaylist)
3659       Операция — ++ReloadCount
3660       Объявляет — const FTimeValue RequiredUpdateInterval = (Playlist->TargetDuration * 3) / 2;
3661       Если (InNow < TimeWhenLoaded + RequiredUpdateInterval)
3664         Записывает в TimeAtWhichToReload значение InNow + (Playlist->TargetDuration / 2)
3666       Иначе
3669         Если (InNow > TimeWhenLoaded + Playlist->TargetDuration * 3)
3671           Вызывает InPlayerSessionServices->PostLog(Facility::EFacility::HLSPlaylistBuilder, IInfoLog::ELevel::Warning, FString::Printf(TEXT("HLS Live variant playlist still did not update after %.3f seconds but had to after %.3f seconds, giving up!"), (InNow - TimeWhenLoaded).GetAsSeconds(), RequiredUpdateInterval.GetAsSeconds()))
3673           Записывает в TimeWhenLoaded значение InNow
3674           Вызывает TimeAtWhichToReload.SetToInvalid()
3675           Записывает в ReloadCount значение 0
3676           Записывает в LiveUpdateState значение ELiveUpdateState::NotUpdating
3678         Иначе
3680           Вызывает InPlayerSessionServices->PostLog(Facility::EFacility::HLSPlaylistBuilder, IInfoLog::ELevel::Warning, FString::Printf(TEXT("HLS Live variant playlist did not update after %.3f seconds, but must every %.3f seconds!"), (InNow - TimeWhenLoaded).GetAsSeconds(), RequiredUpdateInterval.GetAsSeconds()))
3682           Записывает в TimeAtWhichToReload значение InNow + (Playlist->TargetDuration / 2)
```

<a id="sym-445981"></a>

## Electra::FMediaPlaylistAndStateHLS::SetPlaylist::__anon6b973a3a0e02

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 3595 · function

```
void Electra::FMediaPlaylistAndStateHLS::SetPlaylist::__anon6b973a3a0e02()
```

Лямбда AST · строки 3595–3604

```
3594 Захват лямбды — [&]
3596 Если (Playlist->MediaSegments.Num())
3598   Записывает в TimeAtWhichToReload значение TimeWhenLoaded + Playlist->MediaSegments.Last().Duration
3600 Иначе
3602   Записывает в TimeAtWhichToReload значение TimeWhenLoaded + Playlist->TargetDuration
```

<a id="sym-445982"></a>

## Electra::FDRMClientCacheHLS::GetClient

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.cpp, строка 3691 · function

```
FErrorDetail Electra::FDRMClientCacheHLS::GetClient(FEntry & OutDrmClient,const TSharedPtr<FMediaEncryptionHLS,ESPMode::ThreadSafe> & InEncryption,IPlayerSessionServices * InPlayerSessionServices,const FURL_RFC3986 & InPlaylistURL)
```

AST с фрагментами · строки 3691–3802

```
3693 Операция — enum class EMethod { Unsupported, AES128, SampleAES, SampleAESCTR }
3700 Вызывает check(InEncryption.IsValid())
3702 Объявляет — const FEntry* CachedEntry = Cache.FindAndTouch(InEncryption);
3703 Если (CachedEntry)
3705   Записывает в OutDrmClient значение *CachedEntry
3706   Возвращает FErrorDetail()
3709 Объявляет — TSharedPtrTS<FDRMManager> DRMManager = InPlayerSessionServices->GetDRMManager();
3710 Если (DRMManager.IsValid())
3712   Перебор — for(auto& encIt : InEncryption->KeyInfos)
3714     Объявляет — EMethod Method = encIt.Method.Equals(TEXT("AES-128")) ? EMethod::AES128 : encIt.Method.Equals(TEXT("SAMPLE-AES")) ? EMethod::SampleAES : encIt.Method.Equals(TEXT("SAMPLE-AES-CTR")) ? EMethod::SampleAESCTR : EMethod::Unsupported;
3717     Если (Method != EMethod::Unsupported)
3720       Объявляет — FString Scheme, Cipher;
3721       Если (Method == EMethod::AES128)
3723         Записывает в Scheme значение TEXT("AES-128")
3724         Записывает в Cipher значение TEXT("cbc7")
3726       Иначе
3728         Записывает в Scheme значение TEXT("SAMPLE-AES")
3729         Записывает в Cipher значение Method == EMethod::SampleAESCTR ? TEXT("cenc") : TEXT("cbcs")
3732       Объявляет — const FString& Keyformat(encIt.KeyFormat);
3733       Объявляет — const FString& KeyformatVersions(encIt.KeyFormatVersions);
3735       Объявляет — TSharedPtr<ElectraCDM::IMediaCDMCapabilities, ESPMode::ThreadSafe> DRMCapabilities;
3736       Записывает в DRMCapabilities значение DRMManager->GetCDMCapabilitiesForScheme(Scheme, Keyformat, KeyformatVersions)
3737       Если (DRMCapabilities.IsValid())
3739         Объявляет — ElectraCDM::IMediaCDMCapabilities::ESupportResult ResultCaps = DRMCapabilities->SupportsCipher(Cipher);
3740         Если (ResultCaps == ElectraCDM::IMediaCDMCapabilities::ESupportResult::Supported)
3742           Объявляет — TArray<ElectraCDM::IMediaCDM::FCDMCandidate> Candidates;
3743           Операция — ElectraCDM::IMediaCDM::FCDMCandidate& cand(Candidates.Emplace_GetRef())
3744           Записывает в cand.SchemeId значение Scheme
3745           Записывает в cand.Value значение Keyformat
3746           Записывает в cand.CommonScheme значение Cipher
3748           Объявляет — FString LicenseKeyURL = FURL_RFC3986(InPlaylistURL).ResolveWith(encIt.URI).Get(true, false);
3750           Объявляет — FString ParamsJSON(TEXT("{"));
3751           Вызывает ParamsJSON.Append(FString::Printf(TEXT("\"METHOD\":\"%s\","), *encIt.Method))
3752           Вызывает ParamsJSON.Append(FString::Printf(TEXT("\"KEYFORMAT\":\"%s\","), *Keyformat))
3753           Вызывает ParamsJSON.Append(FString::Printf(TEXT("\"KEYFORMATVERSIONS\":\"%s\","), *KeyformatVersions))
3754           Вызывает ParamsJSON.Append(FString::Printf(TEXT("\"URI\":\"%s\","), *LicenseKeyURL))
3755           Вызывает ParamsJSON.Append(FString::Printf(TEXT("\"IV\":\"%s\""), *encIt.IV))
3756           Вызывает ParamsJSON.Append(TEXT("}"))
3757           Записывает в cand.AdditionalElements значение MoveTemp(ParamsJSON)
3758           Объявляет — FSHA1 Hash;
3759           Вызывает Hash.UpdateWithString(*LicenseKeyURL, LicenseKeyURL.Len())
3760           Вызывает cand.DefaultKIDs.Emplace(Hash.Finalize().ToString())
3762           Объявляет — TSharedPtr<ElectraCDM::IMediaCDMClient, ESPMode::ThreadSafe> DrmClient;
3763           Объявляет — ElectraCDM::ECDMError ResultClient = DRMManager->CreateDRMClient(DrmClient, Candidates);
3764           Если (ResultClient == ElectraCDM::ECDMError::Success && DrmClient.IsValid())
3766             Вызывает DrmClient->RegisterEventListener(DRMManager)
3767             Вызывает DrmClient->PrepareLicenses()
3769             Объявляет — FEntry CacheEntry;
3770             Записывает в CacheEntry.DrmClient значение MoveTemp(DrmClient)
3773             Объявляет — FString IV(encIt.IV);
3774             Если (IV.Len())
3777               Если (IV.StartsWith(TEXT("0x")))
3779                 Вызывает IV.MidInline(2)
3781               Вызывает CacheEntry.DrmIV.SetNumUninitialized((IV.Len() + 1) / 2)
3782               Вызывает FString::ToHexBlob(IV, CacheEntry.DrmIV.GetData(), CacheEntry.DrmIV.Num())
3785             Вызывает CacheEntry.DrmKID.SetNumUninitialized((cand.DefaultKIDs[0].Len() + 1) / 2)
3786             Вызывает FString::ToHexBlob(cand.DefaultKIDs[0], CacheEntry.DrmKID.GetData(), CacheEntry.DrmKID.Num())
3788             Записывает в CacheEntry.DrmMimeType значение MoveTemp(Cipher)
3790             Вызывает Cache.Add(InEncryption, CacheEntry)
3792             Записывает в OutDrmClient значение MoveTemp(CacheEntry)
3793             Возвращает FErrorDetail()
3800 Возвращает FErrorDetail().SetError(UEMEDIA_ERROR_NOT_SUPPORTED).SetFacility(Facility::EFacility::HLSPlaylistBuilder) .SetCode(HLS::ERRCODE_PLAYLIST_NO_SUPPORTED_DRM).SetMessage(TEXT("None of the DRM schemes is supported"))
```

<a id="sym-445983"></a>

## Electra::FMultiVariantPlaylistHLS::FPlaybackAssetRepresentation::~FPlaybackAssetRepresentation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 62 · prototype

```
Electra::FMultiVariantPlaylistHLS::FPlaybackAssetRepresentation::~FPlaybackAssetRepresentation()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-445984"></a>

## Electra::FMultiVariantPlaylistHLS::FPlaybackAssetRepresentation::GetUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 63 · function

```
FString Electra::FMultiVariantPlaylistHLS::FPlaybackAssetRepresentation::GetUniqueIdentifier() const
```

AST · строки 63–64

```
64 Возвращает ID
```

<a id="sym-445985"></a>

## Electra::FMultiVariantPlaylistHLS::FPlaybackAssetRepresentation::GetCodecInformation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 65 · function

```
const FStreamCodecInformation & Electra::FMultiVariantPlaylistHLS::FPlaybackAssetRepresentation::GetCodecInformation() const
```

Границы Ctags · строки 65–66

```
66 Возвращает StreamCodecInformation
```

<a id="sym-445986"></a>

## Electra::FMultiVariantPlaylistHLS::FPlaybackAssetRepresentation::GetBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 67 · function

```
int32 Electra::FMultiVariantPlaylistHLS::FPlaybackAssetRepresentation::GetBitrate() const
```

AST · строки 67–68

```
68 Возвращает Bandwidth
```

<a id="sym-445987"></a>

## Electra::FMultiVariantPlaylistHLS::FPlaybackAssetRepresentation::GetQualityIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 69 · function

```
int32 Electra::FMultiVariantPlaylistHLS::FPlaybackAssetRepresentation::GetQualityIndex() const
```

AST · строки 69–70

```
70 Возвращает QualityIndex
```

<a id="sym-445988"></a>

## Electra::FMultiVariantPlaylistHLS::FPlaybackAssetRepresentation::CanBePlayed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 71 · function

```
bool Electra::FMultiVariantPlaylistHLS::FPlaybackAssetRepresentation::CanBePlayed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–72

```
72 Возвращает true
```

<a id="sym-445989"></a>

## Electra::FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet::~FPlaybackAssetAdaptationSet

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 82 · prototype

```
Electra::FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet::~FPlaybackAssetAdaptationSet()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-445990"></a>

## Electra::FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet::GetUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 83 · function

```
FString Electra::FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet::GetUniqueIdentifier() const
```

AST · строки 83–84

```
84 Возвращает ID
```

<a id="sym-445991"></a>

## Electra::FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet::GetListOfCodecs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 85 · function

```
FString Electra::FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet::GetListOfCodecs() const
```

AST · строки 85–86

```
86 Возвращает ListOfCodecs
```

<a id="sym-445992"></a>

## Electra::FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet::GetLanguageTag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 87 · function

```
const BCP47::FLanguageTag & Electra::FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet::GetLanguageTag() const
```

Границы Ctags · строки 87–88

```
88 Возвращает LanguageTag
```

<a id="sym-445993"></a>

## Electra::FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet::GetNumberOfRepresentations

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 89 · function

```
int32 Electra::FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet::GetNumberOfRepresentations() const
```

Возвращает результат Representations.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–90

```
90 Возвращает Representations.Num()
```

<a id="sym-445994"></a>

## Electra::FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet::IsLowLatencyEnabled

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 91 · function

```
bool Electra::FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet::IsLowLatencyEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 91–92

```
92 Возвращает false
```

<a id="sym-445995"></a>

## Electra::FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet::GetRepresentationByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 93 · function

```
TSharedPtrTS<IPlaybackAssetRepresentation> Electra::FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet::GetRepresentationByIndex(int32 InRepresentationIndex) const
```

AST · строки 93–94

```
94 Возвращает InRepresentationIndex >= 0 && InRepresentationIndex < Representations.Num() ? Representations[InRepresentationIndex] : nullptr
```

<a id="sym-445996"></a>

## Electra::FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet::GetRepresentationByUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 95 · function

```
TSharedPtrTS<IPlaybackAssetRepresentation> Electra::FMultiVariantPlaylistHLS::FPlaybackAssetAdaptationSet::GetRepresentationByUniqueIdentifier(const FString & InUniqueIdentifier) const
```

AST · строки 95–105

```
97 Цикл — for(int32 i=0; i<Representations.Num(); ++i)
99   Если (Representations[i]->GetUniqueIdentifier().Equals(InUniqueIdentifier))
101     Возвращает Representations[i]
104 Возвращает nullptr
```

<a id="sym-445997"></a>

## Electra::FMultiVariantPlaylistHLS::FRenditionGroup::operator ==

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 145 · function

```
bool Electra::FMultiVariantPlaylistHLS::FRenditionGroup::operator ==(const FString & InGroupID) const
```

Возвращает результат GroupID.Equals с аргументами InGroupID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–146

```
146 Возвращает GroupID.Equals(InGroupID)
```

<a id="sym-445998"></a>

## Electra::FMediaByteRangeHLS::GetForHTTP

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 294 · function

```
FString Electra::FMediaByteRangeHLS::GetForHTTP() const
```

AST · строки 294–301

```
296 Если (Offset >= 0 && NumBytes > 0)
298   Возвращает FString::Printf(TEXT("%lld-%lld"), (long long int) Offset, (long long int)(Offset+NumBytes-1))
300 Возвращает FString()
```

<a id="sym-445999"></a>

## Electra::FMediaPlaylistInformationHLS::Equals

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 353 · function

```
bool Electra::FMediaPlaylistInformationHLS::Equals(const FMediaPlaylistInformationHLS & InOther) const
```

AST · строки 353–359

```
355 Возвращает AssetID.Equals(InOther.AssetID) && AdaptationSetID.Equals(InOther.AdaptationSetID) && RepresentationID.Equals(InOther.RepresentationID) && PathwayID.Equals(InOther.PathwayID)
```

<a id="sym-446000"></a>

## Electra::FMediaPlaylistAndStateHLS::ActivateIsReady

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/HLS/PlaylistHLS.h, строка 396 · function

```
bool Electra::FMediaPlaylistAndStateHLS::ActivateIsReady()
```

AST · строки 396–413

```
399 Если (PlaylistState == FMediaPlaylistAndStateHLS::EPlaylistState::Requested)
401   Возвращает false
404 Если (!Playlist.IsValid())
407   Записывает в PlaylistState значение FMediaPlaylistAndStateHLS::EPlaylistState::Requested
408   Вызывает TimeAtWhichToReload.SetToZero()
409   Возвращает false
411 Вызывает check(Playlist.IsValid() && PlaylistState == EPlaylistState::Loaded)
412 Возвращает true
```


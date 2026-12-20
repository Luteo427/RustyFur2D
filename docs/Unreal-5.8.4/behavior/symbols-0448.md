# Записи 447001–448000

[По модулям](README.md) · [Предыдущий том](symbols-0447.md) · [Следующий том](symbols-0449.md)

<a id="sym-447001"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::ChangeTrackStreamPreference

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 386 · function

```
IManifest::IPlayPeriod::ETrackChangeResult Electra::FManifestMKVInternal::FPlayPeriodMKV::ChangeTrackStreamPreference(EStreamType StreamType,const FStreamSelectionAttributes & StreamAttributes)
```

Границы Ctags · строки 386–420

```
388 Объявляет — TSharedPtrTS<FTrackMetadata> Metadata = SelectMetadataForAttributes(StreamType, StreamAttributes);
389 Если (Metadata.IsValid())
391   Если (StreamType == EStreamType::Video)
393     Если (!(SelectedVideoMetadata.IsValid() && Metadata->Equals(*SelectedVideoMetadata)))
395       Записывает в SelectedVideoMetadata значение Metadata
396       Вызывает MakeBufferSourceInfoFromMetadata(StreamType, VideoBufferSourceInfo, SelectedVideoMetadata)
397       Возвращает IManifest::IPlayPeriod::ETrackChangeResult::Changed
400   Иначе
400     Если (StreamType == EStreamType::Audio)
402       Если (!(SelectedAudioMetadata.IsValid() && Metadata->Equals(*SelectedAudioMetadata)))
404         Записывает в SelectedAudioMetadata значение Metadata
405         Вызывает MakeBufferSourceInfoFromMetadata(StreamType, AudioBufferSourceInfo, SelectedAudioMetadata)
406         Возвращает IManifest::IPlayPeriod::ETrackChangeResult::Changed
409     Иначе
409       Если (StreamType == EStreamType::Subtitle)
411         Если (!(SelectedSubtitleMetadata.IsValid() && Metadata->Equals(*SelectedSubtitleMetadata)))
413           Записывает в SelectedSubtitleMetadata значение Metadata
414           Вызывает MakeBufferSourceInfoFromMetadata(StreamType, SubtitleBufferSourceInfo, SelectedSubtitleMetadata)
415           Возвращает IManifest::IPlayPeriod::ETrackChangeResult::Changed
419 Возвращает IManifest::IPlayPeriod::ETrackChangeResult::NotChanged
```

<a id="sym-447002"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::SelectInitialStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 422 · function

```
void Electra::FManifestMKVInternal::FPlayPeriodMKV::SelectInitialStream(EStreamType StreamType)
```

Границы Ctags · строки 422–439

```
424 Если (StreamType == EStreamType::Video)
426   Записывает в SelectedVideoMetadata значение SelectMetadataForAttributes(StreamType, VideoPreferences)
427   Вызывает MakeBufferSourceInfoFromMetadata(StreamType, VideoBufferSourceInfo, SelectedVideoMetadata)
429 Иначе
429   Если (StreamType == EStreamType::Audio)
431     Записывает в SelectedAudioMetadata значение SelectMetadataForAttributes(StreamType, AudioPreferences)
432     Вызывает MakeBufferSourceInfoFromMetadata(StreamType, AudioBufferSourceInfo, SelectedAudioMetadata)
434   Иначе
434     Если (StreamType == EStreamType::Subtitle)
436       Записывает в SelectedSubtitleMetadata значение SelectMetadataForAttributes(StreamType, SubtitlePreferences)
437       Вызывает MakeBufferSourceInfoFromMetadata(StreamType, SubtitleBufferSourceInfo, SelectedSubtitleMetadata)
```

<a id="sym-447003"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::SelectMetadataForAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 441 · function

```
TSharedPtrTS<FTrackMetadata> Electra::FManifestMKVInternal::FPlayPeriodMKV::SelectMetadataForAttributes(EStreamType StreamType,const FStreamSelectionAttributes & InAttributes)
```

Границы Ctags · строки 441–477

```
443 Объявляет — TSharedPtrTS<FTimelineAssetMKV> Asset = MediaAsset.Pin();
444 Если (Asset.IsValid())
446   Объявляет — TArray<FTrackMetadata> Metadata;
447   Вызывает Asset->GetMetaData(Metadata, StreamType)
449   Если (InAttributes.OverrideIndex.IsSet() && InAttributes.OverrideIndex.GetValue() >= 0 && InAttributes.OverrideIndex.GetValue() < Metadata.Num())
452     Возвращает MakeSharedTS<FTrackMetadata>(Metadata[InAttributes.OverrideIndex.GetValue()])
454   Если (Metadata.Num())
458     Если (InAttributes.Language_RFC4647.IsSet())
460       Объявляет — TArray<int32> CandidateIndices;
461       Объявляет — TArray<BCP47::FLanguageTag> CandList;
462       Перебор — for(auto &Meta : Metadata)
464         Вызывает CandList.Emplace(Meta.LanguageTagRFC5646)
466       Записывает в CandidateIndices значение BCP47::FindExtendedFilteringMatch(CandList, InAttributes.Language_RFC4647.GetValue())
467       Возвращает MakeSharedTS<FTrackMetadata>(CandidateIndices.Num() ? Metadata[CandidateIndices[0]] : Metadata[0])
470     Если (StreamType != EStreamType::Subtitle)
472       Возвращает MakeSharedTS<FTrackMetadata>(Metadata[0])
476 Возвращает nullptr
```

<a id="sym-447004"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::MakeBufferSourceInfoFromMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 479 · function

```
void Electra::FManifestMKVInternal::FPlayPeriodMKV::MakeBufferSourceInfoFromMetadata(EStreamType StreamType,TSharedPtrTS<FBufferSourceInfo> & OutBufferSourceInfo,TSharedPtrTS<FTrackMetadata> InMetadata)
```

Границы Ctags · строки 479–501

```
481 Если (InMetadata.IsValid())
483   Записывает в OutBufferSourceInfo значение MakeSharedTS<FBufferSourceInfo>()
484   Записывает в OutBufferSourceInfo->Kind значение InMetadata->Kind
485   Записывает в OutBufferSourceInfo->LanguageTag значение InMetadata->LanguageTagRFC5646
486   Записывает в OutBufferSourceInfo->Codec значение InMetadata->HighestBandwidthCodec.GetCodecName()
487   Объявляет — TSharedPtrTS<FTimelineAssetMKV> Asset = MediaAsset.Pin();
488   Записывает в OutBufferSourceInfo->PeriodID значение Asset->GetUniqueIdentifier()
489   Записывает в OutBufferSourceInfo->PeriodAdaptationSetID значение Asset->GetUniqueIdentifier() + TEXT(".") + InMetadata->ID
490   Объявляет — TArray<FTrackMetadata> Metadata;
491   Вызывает Asset->GetMetaData(Metadata, StreamType)
492   Цикл — for(int32 i=0; i<Metadata.Num(); ++i)
494     Если (Metadata[i].Equals(*InMetadata))
496       Записывает в OutBufferSourceInfo->HardIndex значение i
497       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-447005"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::GetMediaAsset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 510 · function

```
TSharedPtrTS<ITimelineMediaAsset> Electra::FManifestMKVInternal::FPlayPeriodMKV::GetMediaAsset() const
```

Границы Ctags · строки 510–514

```
512 Объявляет — TSharedPtrTS<ITimelineMediaAsset> ma = MediaAsset.Pin();
513 Возвращает ma
```

<a id="sym-447006"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::SelectStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 523 · function

```
void Electra::FManifestMKVInternal::FPlayPeriodMKV::SelectStream(const FString & AdaptationSetID,const FString & RepresentationID,int32 QualityIndex,int32 MaxQualityIndex)
```

Границы Ctags · строки 523–529

```
524 Пустое тело функции.
```

<a id="sym-447007"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::TriggerInitSegmentPreload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 531 · function

```
void Electra::FManifestMKVInternal::FPlayPeriodMKV::TriggerInitSegmentPreload(const TArray<FInitSegmentPreload> & InitSegmentsToPreload)
```

Границы Ctags · строки 531–534

```
532 Пустое тело функции.
```

<a id="sym-447008"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::GetStartingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 547 · function

```
IManifest::FResult Electra::FManifestMKVInternal::FPlayPeriodMKV::GetStartingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

Границы Ctags · строки 547–552

```
549 Объявляет — TSharedPtrTS<FTimelineAssetMKV> ma = MediaAsset.Pin();
550 Объявляет — FString SelectedStreamID = SelectedVideoMetadata.IsValid() ? GetSelectedAdaptationSetID(EStreamType::Video) : GetSelectedAdaptationSetID(EStreamType::Audio);
551 Возвращает ma.IsValid() ? ma->GetStartingSegment(OutSegment, InSequenceState, SelectedStreamID, StartPosition, SearchType, -1) : IManifest::FResult(IManifest::FResult::EType::NotFound)
```

<a id="sym-447009"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::GetContinuationSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 559 · function

```
IManifest::FResult Electra::FManifestMKVInternal::FPlayPeriodMKV::GetContinuationSegment(TSharedPtrTS<IStreamSegment> & OutSegment,EStreamType StreamType,const FPlayerSequenceState & SequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

Возвращает результат IManifest::FResult с аргументами IManifest::FResult::EType::NotFound. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 559–563

```
562 Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound)
```

<a id="sym-447010"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::GetLoopingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 577 · function

```
IManifest::FResult Electra::FManifestMKVInternal::FPlayPeriodMKV::GetLoopingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & SequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

Границы Ctags · строки 577–582

```
579 Объявляет — TSharedPtrTS<FTimelineAssetMKV> ma = MediaAsset.Pin();
580 Объявляет — FString SelectedStreamID = SelectedVideoMetadata.IsValid() ? GetSelectedAdaptationSetID(EStreamType::Video) : GetSelectedAdaptationSetID(EStreamType::Audio);
581 Возвращает ma.IsValid() ? ma->GetLoopingSegment(OutSegment, SequenceState, SelectedStreamID, StartPosition, SearchType) : IManifest::FResult(IManifest::FResult::EType::NotFound)
```

<a id="sym-447011"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::IncreaseSegmentFetchDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 591 · function

```
void Electra::FManifestMKVInternal::FPlayPeriodMKV::IncreaseSegmentFetchDelay(const FTimeValue & IncreaseAmount)
```

Границы Ctags · строки 591–594

```
592 Пустое тело функции.
```

<a id="sym-447012"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::GetNextSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 606 · function

```
IManifest::FResult Electra::FManifestMKVInternal::FPlayPeriodMKV::GetNextSegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options)
```

Границы Ctags · строки 606–610

```
608 Объявляет — TSharedPtrTS<FTimelineAssetMKV> ma = MediaAsset.Pin();
609 Возвращает ma.IsValid() ? ma->GetNextSegment(OutSegment, CurrentSegment, Options) : IManifest::FResult(IManifest::FResult::EType::NotFound)
```

<a id="sym-447013"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::GetRetrySegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 623 · function

```
IManifest::FResult Electra::FManifestMKVInternal::FPlayPeriodMKV::GetRetrySegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options,bool bReplaceWithFillerData)
```

Границы Ctags · строки 623–627

```
625 Объявляет — TSharedPtrTS<FTimelineAssetMKV> ma = MediaAsset.Pin();
626 Возвращает ma.IsValid() ? ma->GetRetrySegment(OutSegment, CurrentSegment, Options, bReplaceWithFillerData) : IManifest::FResult(IManifest::FResult::EType::NotFound)
```

<a id="sym-447014"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::GetAverageSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 633 · function

```
void Electra::FManifestMKVInternal::FPlayPeriodMKV::GetAverageSegmentDuration(FTimeValue & OutAverageSegmentDuration,const FString & AdaptationSetID,const FString & RepresentationID)
```

Границы Ctags · строки 633–640

```
635 Объявляет — TSharedPtrTS<FTimelineAssetMKV> ma = MediaAsset.Pin();
636 Если (ma.IsValid())
638   Вызывает ma->GetAverageSegmentDuration(OutAverageSegmentDuration, AdaptationSetID, RepresentationID)
```

<a id="sym-447015"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::Build

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 652 · function

```
FErrorDetail Electra::FManifestMKVInternal::FTimelineAssetMKV::Build(IPlayerSessionServices * InPlayerSessionServices,TSharedPtrTS<IParserMKV> InMKVParser,const FString & URL)
```

Границы Ctags · строки 652–719

```
654 Записывает в PlayerSessionServices значение InPlayerSessionServices
655 Записывает в MediaURL значение URL
657 Записывает в MovieDuration значение InMKVParser->GetDuration()
659 Цикл — for(int32 nTrack=0,nMaxTrack=InMKVParser->GetNumberOfTracks(); nTrack < nMaxTrack; ++nTrack)
661   Объявляет — const IParserMKV::ITrack* Track = InMKVParser->GetTrackByIndex(nTrack);
662   Если (Track)
667     Объявляет — FErrorDetail Error;
668     Объявляет — TSharedPtrTS<FAdaptationSetMKV> AdaptationSet = MakeSharedTS<FAdaptationSetMKV>();
669     Записывает в Error значение AdaptationSet->CreateFrom(Track, URL)
670     Если (Error.IsOK())
673       Выбор ветви — switch(Track->GetCodecInformation().GetStreamType())
675         Ветка EStreamType::Video
677           Вызывает VideoAdaptationSets.Add(AdaptationSet)
678           Вызывает UsableTrackIDs.Emplace(Track->GetID())
679           Выходит из ближайшего цикла или switch — break;
681         Ветка EStreamType::Audio
683           Вызывает AudioAdaptationSets.Add(AdaptationSet)
684           Вызывает UsableTrackIDs.Emplace(Track->GetID())
685           Выходит из ближайшего цикла или switch — break;
687         Ветка EStreamType::Subtitle
689           Вызывает SubtitleAdaptationSets.Add(AdaptationSet)
690           Вызывает UsableTrackIDs.Emplace(Track->GetID())
691           Выходит из ближайшего цикла или switch — break;
693         Ветка default
695           Выходит из ближайшего цикла или switch — break;
699     Иначе
701       Возвращает Error
707 Если (VideoAdaptationSets.Num() == 0 && AudioAdaptationSets.Num() == 0)
709   Объявляет — FErrorDetail Error;
710   Вызывает Error.SetFacility(Facility::EFacility::MKVPlaylist)
711   Вызывает Error.SetMessage("No playable streams in this file")
712   Вызывает Error.SetCode(ERRCODE_MANIFEST_MKV_NO_PLAYABLE_STREAMS)
713   Возвращает Error
717 Записывает в MKVParser значение InMKVParser
718 Возвращает FErrorDetail()
```

<a id="sym-447016"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::GetStartingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 721 · function

```
IManifest::FResult Electra::FManifestMKVInternal::FTimelineAssetMKV::GetStartingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,FString InSelectedStreamID,const FPlayStartPosition & StartPosition,ESearchType SearchType,int64 AtAbsoluteFilePos)
```

Границы Ctags · строки 721–852

```
723 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_MKV_FindSegment)
724 Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, MKV_FindSegment)
727 Объявляет — bool bFrameAccurateSearch = AtAbsoluteFilePos < 0 ? StartPosition.Options.bFrameAccuracy : false;
728 Объявляет — FTimeValue PlayRangeEnd = StartPosition.Options.PlaybackRange.End;
729 Вызывает check(PlayRangeEnd.IsValid())
730 Если (PlayRangeEnd > MovieDuration)
732   Записывает в PlayRangeEnd значение MovieDuration
736 Объявляет — TSharedPtrTS<FRepresentationMKV> Repr;
737 Объявляет — EStreamType ReprType = EStreamType::Unsupported;
738 Если (VideoAdaptationSets.Num())
740   Записывает в Repr значение StaticCastSharedPtr<FRepresentationMKV>(VideoAdaptationSets[0]->GetRepresentationByIndex(0))
741   Записывает в ReprType значение EStreamType::Video
742   Если (InSelectedStreamID.Len())
744     Цикл — for(int32 i=0; i<VideoAdaptationSets.Num(); ++i)
746       Если (VideoAdaptationSets[i]->GetRepresentationByIndex(0)->GetUniqueIdentifier().Equals(InSelectedStreamID))
748         Записывает в Repr значение StaticCastSharedPtr<FRepresentationMKV>(VideoAdaptationSets[i]->GetRepresentationByIndex(0))
749         Выходит из ближайшего цикла или switch — break;
754 Иначе
754   Если (AudioAdaptationSets.Num())
756     Записывает в Repr значение StaticCastSharedPtr<FRepresentationMKV>(AudioAdaptationSets[0]->GetRepresentationByIndex(0))
757     Записывает в ReprType значение EStreamType::Audio
758     Если (InSelectedStreamID.Len())
760       Цикл — for(int32 i=0; i<AudioAdaptationSets.Num(); ++i)
762         Если (AudioAdaptationSets[i]->GetRepresentationByIndex(0)->GetUniqueIdentifier().Equals(InSelectedStreamID))
764           Записывает в Repr значение StaticCastSharedPtr<FRepresentationMKV>(AudioAdaptationSets[i]->GetRepresentationByIndex(0))
765           Выходит из ближайшего цикла или switch — break;
771 Если (Repr.IsValid())
773   Объявляет — int32 TrackID = 0;
774   Вызывает LexFromString(TrackID, *Repr->GetUniqueIdentifier())
775   Объявляет — const IParserMKV::ITrack* Track = MKVParser->GetTrackByTrackID(TrackID);
776   Если (Track)
778     Объявляет — TSharedPtrTS<IParserMKV::ICueIterator> TrackIt(Track->CreateCueIterator());
779     Объявляет — IParserMKV::ICueIterator::ESearchMode SearchMode = SearchType == ESearchType::After || SearchType == ESearchType::StrictlyAfter ? IParserMKV::ICueIterator::ESearchMode::After : SearchType == ESearchType::Before || SearchType == ESearchType::StrictlyBefore ? IParserMKV::ICueIterator::ESearchMode::Before : IParserMKV::ICueIterator::ESearchMode::Closest;
782     Объявляет — UEMediaError Error;
783     Объявляет — FTimeValue firstTimestamp;
784     Объявляет — int64 firstByteOffset = 0;
786     Объявляет — FTimeValue StreamDuration = MKVParser->GetDuration();
787     Если (StreamDuration.IsValid() && StreamDuration <= StartPosition.Time && (SearchType == ESearchType::After || SearchType == ESearchType::StrictlyAfter || SearchType == ESearchType::Closest))
789       Записывает в firstTimestamp значение StreamDuration
790       Записывает в Error значение UEMEDIA_ERROR_END_OF_STREAM
792     Иначе
794       Записывает в Error значение TrackIt->StartAtTime(StartPosition.Time, SearchMode)
795       Записывает в firstTimestamp значение Error == UEMEDIA_ERROR_OK ? TrackIt->GetTimestamp() : StreamDuration
797     Если (Error == UEMEDIA_ERROR_OK || Error == UEMEDIA_ERROR_END_OF_STREAM)
800       Объявляет — TSharedPtrTS<FStreamSegmentRequestMKV> req(new FStreamSegmentRequestMKV);
801       Записывает в OutSegment значение req
802       Записывает в req->MediaAsset значение SharedThis(this)
803       Записывает в req->MKVParser значение MKVParser
804       Записывает в req->PrimaryTrackID значение Track->GetID()
805       Записывает в req->EnabledTrackIDs значение UsableTrackIDs
806       Записывает в req->FirstPTS значение firstTimestamp
807       Записывает в req->PrimaryStreamType значение ReprType
808       Записывает в req->Bitrate значение Repr->GetBitrate()
810       Записывает в req->EarliestPTS значение bFrameAccurateSearch ? StartPosition.Time : firstTimestamp
811       Вызывает check(req->EarliestPTS.IsValid())
812       Записывает в req->LastPTS значение PlayRangeEnd
813       Записывает в req->TimestampSequenceIndex значение InSequenceState.GetSequenceIndex()
815       Если (Error == UEMEDIA_ERROR_OK)
817         Записывает в req->bIsFirstSegment значение true
818         Записывает в req->CueUniqueID значение TrackIt->GetUniqueID()
819         Записывает в req->NextCueUniqueID значение TrackIt->GetNextUniqueID()
820         Записывает в req->FileStartOffset значение TrackIt->GetClusterFileOffset()
821         Записывает в req->FileEndOffset значение TrackIt->GetClusterFileOffset() + TrackIt->GetClusterFileSize() - 1
822         Записывает в req->bIsLastSegment значение TrackIt->IsLastCluster() || TrackIt->GetTimestamp() + TrackIt->GetClusterDuration() >= PlayRangeEnd
823         Записывает в req->SegmentDuration значение TrackIt->GetClusterDuration()
825       Иначе
828         Записывает в req->bIsLastSegment значение true
829         Записывает в req->bIsEOSSegment значение true
831       Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
833     Иначе
833       Если (Error == UEMEDIA_ERROR_INSUFFICIENT_DATA)
835         Возвращает IManifest::FResult(IManifest::FResult::EType::BeforeStart)
837       Иначе
839         Объявляет — IManifest::FResult res(IManifest::FResult::EType::NotFound);
840         Вызывает res.SetErrorDetail(FErrorDetail().SetError(Error) .SetFacility(Facility::EFacility::MKVPlaylist) .SetCode(ERRCODE_MANIFEST_MKV_STARTSEGMENT_NOT_FOUND) .SetMessage(FString::Printf(TEXT("Could not find start segment for time %lld"), (long long int)StartPosition.Time.GetAsHNS())))
844         Возвращает res
848 Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound).SetErrorDetail(FErrorDetail().SetError(UEMEDIA_ERROR_INSUFFICIENT_DATA) .SetFacility(Facility::EFacility::MKVPlaylist) .SetCode(ERRCODE_MANIFEST_MKV_STARTSEGMENT_NOT_FOUND) .SetMessage(FString::Printf(TEXT("Could not find start segment for time %lld, no valid tracks"), (long long int)StartPosition.Time.GetAsHNS())))
```

<a id="sym-447017"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::GetNextSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 854 · function

```
IManifest::FResult Electra::FManifestMKVInternal::FTimelineAssetMKV::GetNextSegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options)
```

Границы Ctags · строки 854–896

```
856 Объявляет — const FStreamSegmentRequestMKV* Request = static_cast<const FStreamSegmentRequestMKV*>(CurrentSegment.Get());
857 Если (Request)
860   Если (Request->NextCueUniqueID != ~0U && !Request->bIsLastSegment)
862     Объявляет — const IParserMKV::ITrack* Track = MKVParser->GetTrackByTrackID(Request->PrimaryTrackID);
863     Если (Track)
865       Объявляет — TSharedPtrTS<IParserMKV::ICueIterator> TrackIt(Track->CreateCueIterator());
866       Объявляет — UEMediaError Error = TrackIt->StartAtUniqueID(Request->NextCueUniqueID);
867       Если (Error == UEMEDIA_ERROR_OK)
870         Объявляет — TSharedPtrTS<FStreamSegmentRequestMKV> req(new FStreamSegmentRequestMKV);
871         Записывает в OutSegment значение req
873         Записывает в req->MediaAsset значение SharedThis(this)
874         Записывает в req->MKVParser значение MKVParser
875         Записывает в req->PrimaryTrackID значение Track->GetID()
876         Записывает в req->CueUniqueID значение TrackIt->GetUniqueID()
877         Записывает в req->NextCueUniqueID значение TrackIt->GetNextUniqueID()
878         Записывает в req->EnabledTrackIDs значение UsableTrackIDs
879         Записывает в req->FirstPTS значение TrackIt->GetTimestamp()
880         Записывает в req->FileStartOffset значение TrackIt->GetClusterFileOffset()
881         Записывает в req->FileEndOffset значение TrackIt->GetClusterFileOffset() + TrackIt->GetClusterFileSize() - 1
882         Записывает в req->SegmentDuration значение TrackIt->GetClusterDuration()
883         Записывает в req->Bitrate значение Request->Bitrate
884         Записывает в req->PrimaryStreamType значение Request->PrimaryStreamType
885         Записывает в req->bIsFirstSegment значение false
886         Записывает в req->bIsLastSegment значение TrackIt->IsLastCluster() || TrackIt->GetTimestamp() + TrackIt->GetClusterDuration() >= Request->LastPTS
887         Записывает в req->EarliestPTS значение Request->EarliestPTS
888         Записывает в req->LastPTS значение Request->LastPTS
889         Записывает в req->TimestampSequenceIndex значение Request->TimestampSequenceIndex
890         Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
895 Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
```

<a id="sym-447018"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::GetRetrySegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 898 · function

```
IManifest::FResult Electra::FManifestMKVInternal::FTimelineAssetMKV::GetRetrySegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options,bool bReplaceWithFillerData)
```

Границы Ctags · строки 898–939

```
900 Объявляет — const FStreamSegmentRequestMKV* Request = static_cast<const FStreamSegmentRequestMKV*>(CurrentSegment.Get());
901 Если (Request)
903   Объявляет — TSharedPtrTS<FStreamSegmentRequestMKV> req(new FStreamSegmentRequestMKV);
904   Записывает в OutSegment значение req
907   Записывает в req->EnabledTrackIDs значение Request->EnabledTrackIDs
908   Записывает в req->MediaAsset значение Request->MediaAsset
909   Записывает в req->MKVParser значение Request->MKVParser
910   Записывает в req->FirstPTS значение Request->FirstPTS
911   Записывает в req->SegmentDuration значение Request->SegmentDuration
912   Записывает в req->EarliestPTS значение Request->EarliestPTS
913   Записывает в req->LastPTS значение Request->LastPTS
914   Записывает в req->TimestampSequenceIndex значение Request->TimestampSequenceIndex
915   Записывает в req->PrimaryStreamType значение Request->PrimaryStreamType
916   Записывает в req->FileEndOffset значение Request->FileEndOffset
917   Записывает в req->PrimaryTrackID значение Request->PrimaryTrackID
918   Записывает в req->CueUniqueID значение Request->CueUniqueID
919   Записывает в req->NextCueUniqueID значение Request->NextCueUniqueID
920   Записывает в req->PlaybackSequenceID значение Request->PlaybackSequenceID
921   Записывает в req->Bitrate значение Request->Bitrate
922   Записывает в req->bIsFirstSegment значение Request->bIsFirstSegment
923   Записывает в req->bIsLastSegment значение Request->bIsLastSegment
924   Записывает в req->bIsEOSSegment значение Request->bIsEOSSegment
925   Записывает в req->NumOverallRetries значение Request->NumOverallRetries + 1
930   Записывает в req->FileStartOffset значение Request->FailedClusterFileOffset
931   Записывает в req->RetryBlockOffset значение Request->FailedClusterDataOffset
935   Записывает в req->FailedClusterDataOffset значение Request->FailedClusterDataOffset
936   Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
938 Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound)
```

<a id="sym-447019"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::GetLoopingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 941 · function

```
IManifest::FResult Electra::FManifestMKVInternal::FTimelineAssetMKV::GetLoopingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & SequenceState,FString SelectedStreamID,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

Возвращает результат GetStartingSegment с аргументами OutSegment, SequenceState, SelectedStreamID, StartPosition, SearchType, -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 941–944

```
943 Возвращает GetStartingSegment(OutSegment, SequenceState, SelectedStreamID, StartPosition, SearchType, -1)
```

<a id="sym-447020"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::GetAverageSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 946 · function

```
void Electra::FManifestMKVInternal::FTimelineAssetMKV::GetAverageSegmentDuration(FTimeValue & OutAverageSegmentDuration,const FString & AdaptationSetID,const FString & RepresentationID)
```

Передаёт управление OutAverageSegmentDuration.SetFromSeconds с аргументами 5.0. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 946–950

```
949 Вызывает OutAverageSegmentDuration.SetFromSeconds(5.0)
```

<a id="sym-447021"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::GetMKVParser

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 952 · function

```
TSharedPtrTS<IParserMKV> Electra::FManifestMKVInternal::FTimelineAssetMKV::GetMKVParser()
```

Границы Ctags · строки 952–955

```
954 Возвращает MKVParser
```

<a id="sym-447022"></a>

## Electra::FManifestMKVInternal::FAdaptationSetMKV::CreateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 957 · function

```
FErrorDetail Electra::FManifestMKVInternal::FAdaptationSetMKV::CreateFrom(const IParserMKV::ITrack * InTrack,const FString & InURL)
```

Границы Ctags · строки 957–969

```
959 Объявляет — FErrorDetail Error;
960 Записывает в Representation значение MakeSharedTS<FRepresentationMKV>()
961 Записывает в Error значение Representation->CreateFrom(InTrack, InURL)
962 Если (Error.IsOK())
964   Записывает в CodecRFC6381 значение Representation->GetCodecInformation().GetCodecSpecifierRFC6381()
965   Записывает в UniqueIdentifier значение Representation->GetUniqueIdentifier()
966   Записывает в LanguageTag значение InTrack->GetLanguageTag()
968 Возвращает Error
```

<a id="sym-447023"></a>

## Electra::FManifestMKVInternal::FRepresentationMKV::CreateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.cpp, строка 971 · function

```
FErrorDetail Electra::FManifestMKVInternal::FRepresentationMKV::CreateFrom(const IParserMKV::ITrack * InTrack,const FString & URL)
```

Границы Ctags · строки 971–1009

```
973 Записывает в CodecInformation значение InTrack->GetCodecInformation()
974 Записывает в CodecSpecificData значение InTrack->GetCodecSpecificData()
977 Записывает в UniqueIdentifier значение LexToString(InTrack->GetID())
978 Записывает в Name значение InTrack->GetName()
979 Выбор ветви — switch(CodecInformation.GetStreamType())
981   Ветка EStreamType::Video
983     Записывает в Bitrate значение 1 * 1024 * 1024
984     Выходит из ближайшего цикла или switch — break;
986   Ветка EStreamType::Audio
988     Записывает в Bitrate значение 64 * 1024
989     Выходит из ближайшего цикла или switch — break;
991   Ветка EStreamType::Subtitle
993     Записывает в Bitrate значение 8 * 1024
994     Выходит из ближайшего цикла или switch — break;
996   Ветка default
999     Записывает в Bitrate значение 32 * 1024
1000     Выходит из ближайшего цикла или switch — break;
1003 Если (!CodecInformation.GetBitrate())
1005   Вызывает CodecInformation.SetBitrate(Bitrate)
1008 Возвращает FErrorDetail()
```

<a id="sym-447024"></a>

## Electra::FManifestMKVInternal::FManifestMKVInternal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 28 · prototype

```
Electra::FManifestMKVInternal::FManifestMKVInternal(IPlayerSessionServices * InPlayerSessionServices)
```

[Разбор связанной реализации](symbols-0447.md#sym-446972)

<a id="sym-447025"></a>

## Electra::FManifestMKVInternal::~FManifestMKVInternal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 29 · prototype

```
Electra::FManifestMKVInternal::~FManifestMKVInternal()
```

[Разбор связанной реализации](symbols-0447.md#sym-446973)

<a id="sym-447026"></a>

## Electra::FManifestMKVInternal::Build

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 31 · prototype

```
FErrorDetail Electra::FManifestMKVInternal::Build(TSharedPtrTS<IParserMKV> MP4Parser,const FString & URL,const HTTP::FConnectionInfo & InConnectionInfo)
```

[Разбор связанной реализации](symbols-0447.md#sym-446974)

<a id="sym-447027"></a>

## Electra::FManifestMKVInternal::GetMediaFormatType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 33 · prototype

```
EMediaFormatType Electra::FManifestMKVInternal::GetMediaFormatType() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446975)

<a id="sym-447028"></a>

## Electra::FManifestMKVInternal::ReloadsPlaylistPeriodically

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 34 · prototype

```
bool Electra::FManifestMKVInternal::ReloadsPlaylistPeriodically() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446976)

<a id="sym-447029"></a>

## Electra::FManifestMKVInternal::SupportsMultipleTracksPerKind

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 35 · prototype

```
bool Electra::FManifestMKVInternal::SupportsMultipleTracksPerKind() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446977)

<a id="sym-447030"></a>

## Electra::FManifestMKVInternal::OrderOfTracksCanChangeDynamically

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 36 · prototype

```
bool Electra::FManifestMKVInternal::OrderOfTracksCanChangeDynamically() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446978)

<a id="sym-447031"></a>

## Electra::FManifestMKVInternal::GetPresentationType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 37 · prototype

```
EType Electra::FManifestMKVInternal::GetPresentationType() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446979)

<a id="sym-447032"></a>

## Electra::FManifestMKVInternal::GetReplayType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 38 · function

```
EReplayEventType Electra::FManifestMKVInternal::GetReplayType() const
```

AST · строки 38–39

```
39 Возвращает IManifest::EReplayEventType::NoReplay
```

<a id="sym-447033"></a>

## Electra::FManifestMKVInternal::GetLowLatencyDescriptor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 40 · function

```
TSharedPtrTS<const FLowLatencyDescriptor> Electra::FManifestMKVInternal::GetLowLatencyDescriptor() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 40–41

```
41 Возвращает nullptr
```

<a id="sym-447034"></a>

## Electra::FManifestMKVInternal::CalculateCurrentLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 42 · function

```
FTimeValue Electra::FManifestMKVInternal::CalculateCurrentLiveLatency(const FTimeValue & InCurrentPlaybackPosition,const FTimeValue & InEncoderLatency,bool bViaLatencyElement) const
```

Возвращает результат FTimeValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–43

```
43 Возвращает FTimeValue()
```

<a id="sym-447035"></a>

## Electra::FManifestMKVInternal::GetAnchorTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 44 · function

```
FTimeValue Electra::FManifestMKVInternal::GetAnchorTime() const
```

Возвращает результат FTimeValue::GetZero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–45

```
45 Возвращает FTimeValue::GetZero()
```

<a id="sym-447036"></a>

## Electra::FManifestMKVInternal::GetTotalTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 46 · function

```
FTimeRange Electra::FManifestMKVInternal::GetTotalTimeRange() const
```

AST · строки 46–47

```
47 Возвращает MediaAsset.IsValid() ? MediaAsset->GetTimeRange() : FTimeRange()
```

<a id="sym-447037"></a>

## Electra::FManifestMKVInternal::GetSeekableTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 48 · function

```
FTimeRange Electra::FManifestMKVInternal::GetSeekableTimeRange() const
```

Возвращает результат GetTotalTimeRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–52

```
51 Возвращает GetTotalTimeRange()
```

<a id="sym-447038"></a>

## Electra::FManifestMKVInternal::GetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 53 · prototype

```
FTimeRange Electra::FManifestMKVInternal::GetPlaybackRange(EPlaybackRangeType InRangeType) const
```

[Разбор связанной реализации](symbols-0447.md#sym-446982)

<a id="sym-447039"></a>

## Electra::FManifestMKVInternal::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 54 · function

```
FTimeValue Electra::FManifestMKVInternal::GetDuration() const
```

AST · строки 54–55

```
55 Возвращает MediaAsset.IsValid() ? MediaAsset->GetDuration() : FTimeValue()
```

<a id="sym-447040"></a>

## Electra::FManifestMKVInternal::GetDefaultStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 56 · function

```
FTimeValue Electra::FManifestMKVInternal::GetDefaultStartTime() const
```

AST · строки 56–57

```
57 Возвращает DefaultStartTime
```

<a id="sym-447041"></a>

## Electra::FManifestMKVInternal::ClearDefaultStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 58 · function

```
void Electra::FManifestMKVInternal::ClearDefaultStartTime()
```

Передаёт управление DefaultStartTime.SetToInvalid без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–59

```
59 Вызывает DefaultStartTime.SetToInvalid()
```

<a id="sym-447042"></a>

## Electra::FManifestMKVInternal::GetDefaultEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 60 · function

```
FTimeValue Electra::FManifestMKVInternal::GetDefaultEndTime() const
```

AST · строки 60–61

```
61 Возвращает DefaultEndTime
```

<a id="sym-447043"></a>

## Electra::FManifestMKVInternal::ClearDefaultEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 62 · function

```
void Electra::FManifestMKVInternal::ClearDefaultEndTime()
```

Передаёт управление DefaultEndTime.SetToInvalid без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–63

```
63 Вызывает DefaultEndTime.SetToInvalid()
```

<a id="sym-447044"></a>

## Electra::FManifestMKVInternal::GetTrackMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 64 · prototype

```
void Electra::FManifestMKVInternal::GetTrackMetadata(TArray<FTrackMetadata> & OutMetadata,EStreamType StreamType) const
```

[Разбор связанной реализации](symbols-0447.md#sym-446980)

<a id="sym-447045"></a>

## Electra::FManifestMKVInternal::UpdateRunningMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 65 · prototype

```
void Electra::FManifestMKVInternal::UpdateRunningMetaData(TSharedPtrTS<FMetadataParser> InUpdatedMetaData)
```

[Разбор связанной реализации](symbols-0447.md#sym-446981)

<a id="sym-447046"></a>

## Electra::FManifestMKVInternal::GetMinBufferTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 66 · prototype

```
FTimeValue Electra::FManifestMKVInternal::GetMinBufferTime() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446983)

<a id="sym-447047"></a>

## Electra::FManifestMKVInternal::GetDesiredLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 67 · function

```
FTimeValue Electra::FManifestMKVInternal::GetDesiredLiveLatency() const
```

Возвращает результат FTimeValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–68

```
68 Возвращает FTimeValue()
```

<a id="sym-447048"></a>

## Electra::FManifestMKVInternal::GetLiveEdgePlayMode

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 69 · function

```
ELiveEdgePlayMode Electra::FManifestMKVInternal::GetLiveEdgePlayMode() const
```

AST · строки 69–70

```
70 Возвращает IManifest::ELiveEdgePlayMode::Never
```

<a id="sym-447049"></a>

## Electra::FManifestMKVInternal::GetPossiblePlaybackRates

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 71 · prototype

```
TRangeSet<double> Electra::FManifestMKVInternal::GetPossiblePlaybackRates(EPlayRateType InForType) const
```

[Разбор связанной реализации](symbols-0447.md#sym-446985)

<a id="sym-447050"></a>

## Electra::FManifestMKVInternal::GetProducerReferenceTimeInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 72 · prototype

```
TSharedPtrTS<IProducerReferenceTimeInfo> Electra::FManifestMKVInternal::GetProducerReferenceTimeInfo(int64 ID) const
```

[Разбор связанной реализации](symbols-0447.md#sym-446984)

<a id="sym-447051"></a>

## Electra::FManifestMKVInternal::UpdateDynamicRefetchCounter

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 73 · prototype

```
void Electra::FManifestMKVInternal::UpdateDynamicRefetchCounter()
```

[Разбор связанной реализации](symbols-0447.md#sym-446986)

<a id="sym-447052"></a>

## Electra::FManifestMKVInternal::PrepareForLooping

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 74 · function

```
void Electra::FManifestMKVInternal::PrepareForLooping(int32 InNumLoopsToAdd)
```

AST · строки 74–75

```
75 Пустое тело функции.
```

<a id="sym-447053"></a>

## Electra::FManifestMKVInternal::TriggerClockSync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 76 · prototype

```
void Electra::FManifestMKVInternal::TriggerClockSync(EClockSyncType InClockSyncType)
```

Реализация для этой записи пока не установлена.

<a id="sym-447054"></a>

## Electra::FManifestMKVInternal::TriggerPlaylistRefresh

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 77 · prototype

```
void Electra::FManifestMKVInternal::TriggerPlaylistRefresh()
```

[Разбор связанной реализации](symbols-0447.md#sym-446988)

<a id="sym-447055"></a>

## Electra::FManifestMKVInternal::ReachedStableBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 78 · function

```
void Electra::FManifestMKVInternal::ReachedStableBuffer()
```

AST · строки 78–79

```
79 Пустое тело функции.
```

<a id="sym-447056"></a>

## Electra::FManifestMKVInternal::CreateStreamReaderHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 81 · prototype

```
IStreamReader * Electra::FManifestMKVInternal::CreateStreamReaderHandler()
```

[Разбор связанной реализации](symbols-0447.md#sym-446989)

<a id="sym-447057"></a>

## Electra::FManifestMKVInternal::FindPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 82 · prototype

```
FResult Electra::FManifestMKVInternal::FindPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

[Разбор связанной реализации](symbols-0447.md#sym-446990)

<a id="sym-447058"></a>

## Electra::FManifestMKVInternal::FindNextPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 83 · prototype

```
FResult Electra::FManifestMKVInternal::FindNextPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,TSharedPtrTS<const IStreamSegment> CurrentSegment)
```

[Разбор связанной реализации](symbols-0447.md#sym-446991)

<a id="sym-447059"></a>

## Electra::FManifestMKVInternal::FRepresentationMKV::~FRepresentationMKV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 89 · prototype

```
Electra::FManifestMKVInternal::FRepresentationMKV::~FRepresentationMKV()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-447060"></a>

## Electra::FManifestMKVInternal::FRepresentationMKV::CreateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 91 · prototype

```
FErrorDetail Electra::FManifestMKVInternal::FRepresentationMKV::CreateFrom(const IParserMKV::ITrack * InTrack,const FString & URL)
```

[Разбор связанной реализации](symbols-0448.md#sym-447023)

<a id="sym-447061"></a>

## Electra::FManifestMKVInternal::FRepresentationMKV::GetUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 93 · function

```
FString Electra::FManifestMKVInternal::FRepresentationMKV::GetUniqueIdentifier() const
```

AST · строки 93–94

```
94 Возвращает UniqueIdentifier
```

<a id="sym-447062"></a>

## Electra::FManifestMKVInternal::FRepresentationMKV::GetCodecInformation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 95 · function

```
const FStreamCodecInformation & Electra::FManifestMKVInternal::FRepresentationMKV::GetCodecInformation() const
```

Границы Ctags · строки 95–96

```
96 Возвращает CodecInformation
```

<a id="sym-447063"></a>

## Electra::FManifestMKVInternal::FRepresentationMKV::GetBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 97 · function

```
int32 Electra::FManifestMKVInternal::FRepresentationMKV::GetBitrate() const
```

AST · строки 97–98

```
98 Возвращает Bitrate
```

<a id="sym-447064"></a>

## Electra::FManifestMKVInternal::FRepresentationMKV::GetQualityIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 99 · function

```
int32 Electra::FManifestMKVInternal::FRepresentationMKV::GetQualityIndex() const
```

AST · строки 99–100

```
100 Возвращает 0
```

<a id="sym-447065"></a>

## Electra::FManifestMKVInternal::FRepresentationMKV::CanBePlayed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 101 · function

```
bool Electra::FManifestMKVInternal::FRepresentationMKV::CanBePlayed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–102

```
102 Возвращает true
```

<a id="sym-447066"></a>

## Electra::FManifestMKVInternal::FRepresentationMKV::GetName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 104 · function

```
const FString & Electra::FManifestMKVInternal::FRepresentationMKV::GetName() const
```

Границы Ctags · строки 104–105

```
105 Возвращает Name
```

<a id="sym-447067"></a>

## Electra::FManifestMKVInternal::FAdaptationSetMKV::~FAdaptationSetMKV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 117 · prototype

```
Electra::FManifestMKVInternal::FAdaptationSetMKV::~FAdaptationSetMKV()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-447068"></a>

## Electra::FManifestMKVInternal::FAdaptationSetMKV::CreateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 119 · prototype

```
FErrorDetail Electra::FManifestMKVInternal::FAdaptationSetMKV::CreateFrom(const IParserMKV::ITrack * InTrack,const FString & URL)
```

[Разбор связанной реализации](symbols-0448.md#sym-447022)

<a id="sym-447069"></a>

## Electra::FManifestMKVInternal::FAdaptationSetMKV::GetUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 121 · function

```
FString Electra::FManifestMKVInternal::FAdaptationSetMKV::GetUniqueIdentifier() const
```

AST · строки 121–122

```
122 Возвращает UniqueIdentifier
```

<a id="sym-447070"></a>

## Electra::FManifestMKVInternal::FAdaptationSetMKV::GetListOfCodecs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 123 · function

```
FString Electra::FManifestMKVInternal::FAdaptationSetMKV::GetListOfCodecs() const
```

AST · строки 123–124

```
124 Возвращает CodecRFC6381
```

<a id="sym-447071"></a>

## Electra::FManifestMKVInternal::FAdaptationSetMKV::GetLanguageTag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 125 · function

```
const BCP47::FLanguageTag & Electra::FManifestMKVInternal::FAdaptationSetMKV::GetLanguageTag() const
```

Границы Ctags · строки 125–126

```
126 Возвращает LanguageTag
```

<a id="sym-447072"></a>

## Electra::FManifestMKVInternal::FAdaptationSetMKV::GetNumberOfRepresentations

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 128 · function

```
int32 Electra::FManifestMKVInternal::FAdaptationSetMKV::GetNumberOfRepresentations() const
```

AST · строки 128–129

```
129 Возвращает Representation.IsValid() ? 1 : 0
```

<a id="sym-447073"></a>

## Electra::FManifestMKVInternal::FAdaptationSetMKV::IsLowLatencyEnabled

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 130 · function

```
bool Electra::FManifestMKVInternal::FAdaptationSetMKV::IsLowLatencyEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 130–131

```
131 Возвращает false
```

<a id="sym-447074"></a>

## Electra::FManifestMKVInternal::FAdaptationSetMKV::GetRepresentationByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 132 · function

```
TSharedPtrTS<IPlaybackAssetRepresentation> Electra::FManifestMKVInternal::FAdaptationSetMKV::GetRepresentationByIndex(int32 RepresentationIndex) const
```

AST · строки 132–133

```
133 Возвращает RepresentationIndex == 0 ? Representation : TSharedPtrTS<IPlaybackAssetRepresentation>()
```

<a id="sym-447075"></a>

## Electra::FManifestMKVInternal::FAdaptationSetMKV::GetRepresentationByUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 134 · function

```
TSharedPtrTS<IPlaybackAssetRepresentation> Electra::FManifestMKVInternal::FAdaptationSetMKV::GetRepresentationByUniqueIdentifier(const FString & InUniqueIdentifier) const
```

AST · строки 134–135

```
135 Возвращает Representation.IsValid() && Representation->GetUniqueIdentifier() == InUniqueIdentifier ? Representation : TSharedPtrTS<IPlaybackAssetRepresentation>()
```

<a id="sym-447076"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::FTimelineAssetMKV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 146 · function

```
Electra::FManifestMKVInternal::FTimelineAssetMKV::FTimelineAssetMKV()
```

AST · строки 146–148

```
147 Инициализирует — : PlayerSessionServices(nullptr)
148 Пустое тело функции.
```

<a id="sym-447077"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::~FTimelineAssetMKV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 150 · prototype

```
Electra::FManifestMKVInternal::FTimelineAssetMKV::~FTimelineAssetMKV()
```

Явное объявление · строки 150–150

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-447078"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::Build

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 152 · prototype

```
FErrorDetail Electra::FManifestMKVInternal::FTimelineAssetMKV::Build(IPlayerSessionServices * InPlayerSessionServices,TSharedPtrTS<IParserMKV> InMKVParser,const FString & InURL)
```

[Разбор связанной реализации](symbols-0448.md#sym-447015)

<a id="sym-447079"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::GetTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 154 · function

```
FTimeRange Electra::FManifestMKVInternal::FTimelineAssetMKV::GetTimeRange() const
```

AST · строки 154–160

```
156 Объявляет — FTimeRange tr;
157 Вызывает tr.Start.SetToZero()
158 Записывает в tr.End значение GetDuration()
159 Возвращает tr
```

<a id="sym-447080"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 162 · function

```
FTimeValue Electra::FManifestMKVInternal::FTimelineAssetMKV::GetDuration() const
```

AST · строки 162–165

```
164 Возвращает MovieDuration
```

<a id="sym-447081"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::GetAssetIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 167 · function

```
FString Electra::FManifestMKVInternal::FTimelineAssetMKV::GetAssetIdentifier() const
```

Возвращает результат FString с аргументами "mkv-asset.0". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–168

```
168 Возвращает FString("mkv-asset.0")
```

<a id="sym-447082"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::GetUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 169 · function

```
FString Electra::FManifestMKVInternal::FTimelineAssetMKV::GetUniqueIdentifier() const
```

Возвращает результат FString с аргументами "mkv-media.0". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–170

```
170 Возвращает FString("mkv-media.0")
```

<a id="sym-447083"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::GetNumberOfAdaptationSets

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 171 · function

```
int32 Electra::FManifestMKVInternal::FTimelineAssetMKV::GetNumberOfAdaptationSets(EStreamType OfStreamType) const
```

AST · строки 171–192

```
173 Выбор ветви — switch(OfStreamType)
175   Ветка EStreamType::Video
177     Возвращает VideoAdaptationSets.Num()
179   Ветка EStreamType::Audio
181     Возвращает AudioAdaptationSets.Num()
183   Ветка EStreamType::Subtitle
185     Возвращает SubtitleAdaptationSets.Num()
187   Ветка default
189     Возвращает 0
```

<a id="sym-447084"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::GetAdaptationSetByTypeAndIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 193 · function

```
TSharedPtrTS<IPlaybackAssetAdaptationSet> Electra::FManifestMKVInternal::FTimelineAssetMKV::GetAdaptationSetByTypeAndIndex(EStreamType OfStreamType,int32 AdaptationSetIndex) const
```

AST · строки 193–215

```
195 Выбор ветви — switch(OfStreamType)
197   Ветка EStreamType::Video
199     Возвращает AdaptationSetIndex < VideoAdaptationSets.Num() ? VideoAdaptationSets[AdaptationSetIndex] : TSharedPtrTS<IPlaybackAssetAdaptationSet>()
201   Ветка EStreamType::Audio
203     Возвращает AdaptationSetIndex < AudioAdaptationSets.Num() ? AudioAdaptationSets[AdaptationSetIndex] : TSharedPtrTS<IPlaybackAssetAdaptationSet>()
205   Ветка EStreamType::Subtitle
207     Возвращает AdaptationSetIndex < SubtitleAdaptationSets.Num() ? SubtitleAdaptationSets[AdaptationSetIndex] : TSharedPtrTS<IPlaybackAssetAdaptationSet>()
209   Ветка default
211     Выходит из ближайшего цикла или switch — break;
214 Возвращает TSharedPtrTS<IPlaybackAssetAdaptationSet>()
```

<a id="sym-447085"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::GetMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 217 · function

```
void Electra::FManifestMKVInternal::FTimelineAssetMKV::GetMetaData(TArray<FTrackMetadata> & OutMetadata,EStreamType StreamType) const
```

AST · строки 217–250

```
219 Цикл — for(int32 i=0, iMax=GetNumberOfAdaptationSets(StreamType); i<iMax; ++i)
221   Объявляет — TSharedPtrTS<FAdaptationSetMKV> AdaptSet = StaticCastSharedPtr<FAdaptationSetMKV>(GetAdaptationSetByTypeAndIndex(StreamType, i));
222   Если (AdaptSet.IsValid())
224     Объявляет — FTrackMetadata tm;
225     Записывает в tm.ID значение AdaptSet->GetUniqueIdentifier()
226     Записывает в tm.LanguageTagRFC5646 значение AdaptSet->GetLanguageTag()
227     Записывает в tm.Kind значение i==0 ? TEXT("main") : TEXT("translation")
229     Цикл — for(int32 j=0, jMax=AdaptSet->GetNumberOfRepresentations(); j<jMax; ++j)
231       Объявляет — TSharedPtrTS<FRepresentationMKV> Repr = StaticCastSharedPtr<FRepresentationMKV>(AdaptSet->GetRepresentationByIndex(j));
232       Если (Repr.IsValid())
234         Объявляет — FStreamMetadata sd;
235         Записывает в sd.Bandwidth значение Repr->GetBitrate()
236         Записывает в sd.CodecInformation значение Repr->GetCodecInformation()
237         Записывает в sd.ID значение Repr->GetUniqueIdentifier()
239         Записывает в tm.HighestBandwidth значение sd.Bandwidth
240         Записывает в tm.HighestBandwidthCodec значение sd.CodecInformation
242         Записывает в tm.Label значение Repr->GetName()
244         Вызывает tm.StreamDetails.Emplace(MoveTemp(sd))
247     Вызывает OutMetadata.Emplace(MoveTemp(tm))
```

<a id="sym-447086"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::UpdateRunningMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 252 · function

```
void Electra::FManifestMKVInternal::FTimelineAssetMKV::UpdateRunningMetaData(const FString & InKindOfValue,const FVariant & InNewValue)
```

AST · строки 252–253

```
253 Пустое тело функции.
```

<a id="sym-447087"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::GetStartingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 255 · prototype

```
FResult Electra::FManifestMKVInternal::FTimelineAssetMKV::GetStartingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,FString InSelectedStreamID,const FPlayStartPosition & StartPosition,ESearchType SearchType,int64 AtAbsoluteFilePos)
```

[Разбор связанной реализации](symbols-0448.md#sym-447016)

<a id="sym-447088"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::GetNextSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 256 · prototype

```
FResult Electra::FManifestMKVInternal::FTimelineAssetMKV::GetNextSegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options)
```

[Разбор связанной реализации](symbols-0448.md#sym-447017)

<a id="sym-447089"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::GetRetrySegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 257 · prototype

```
FResult Electra::FManifestMKVInternal::FTimelineAssetMKV::GetRetrySegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options,bool bReplaceWithFillerData)
```

[Разбор связанной реализации](symbols-0448.md#sym-447018)

<a id="sym-447090"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::GetLoopingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 258 · prototype

```
FResult Electra::FManifestMKVInternal::FTimelineAssetMKV::GetLoopingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,FString SelectedStreamID,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

[Разбор связанной реализации](symbols-0448.md#sym-447019)

<a id="sym-447091"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::GetAverageSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 260 · prototype

```
void Electra::FManifestMKVInternal::FTimelineAssetMKV::GetAverageSegmentDuration(FTimeValue & OutAverageSegmentDuration,const FString & AdaptationSetID,const FString & RepresentationID)
```

[Разбор связанной реализации](symbols-0448.md#sym-447020)

<a id="sym-447092"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::GetMKVParser

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 261 · prototype

```
TSharedPtrTS<IParserMKV> Electra::FManifestMKVInternal::FTimelineAssetMKV::GetMKVParser()
```

[Разбор связанной реализации](symbols-0448.md#sym-447021)

<a id="sym-447093"></a>

## Electra::FManifestMKVInternal::FTimelineAssetMKV::GetMediaURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 262 · function

```
const FString & Electra::FManifestMKVInternal::FTimelineAssetMKV::GetMediaURL() const
```

Границы Ctags · строки 262–265

```
264 Возвращает MediaURL
```

<a id="sym-447094"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::FPlayPeriodMKV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 282 · prototype

```
Electra::FManifestMKVInternal::FPlayPeriodMKV::FPlayPeriodMKV(TSharedPtrTS<FTimelineAssetMKV> InMediaAsset)
```

Реализация для этой записи пока не установлена.

<a id="sym-447095"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::~FPlayPeriodMKV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 283 · prototype

```
Electra::FManifestMKVInternal::FPlayPeriodMKV::~FPlayPeriodMKV()
```

[Разбор связанной реализации](symbols-0447.md#sym-446993)

<a id="sym-447096"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::SetStreamPreferences

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 284 · prototype

```
void Electra::FManifestMKVInternal::FPlayPeriodMKV::SetStreamPreferences(EStreamType ForStreamType,const FStreamSelectionAttributes & StreamAttributes)
```

[Разбор связанной реализации](symbols-0447.md#sym-446994)

<a id="sym-447097"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::GetReadyState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 285 · prototype

```
EReadyState Electra::FManifestMKVInternal::FPlayPeriodMKV::GetReadyState()
```

[Разбор связанной реализации](symbols-0447.md#sym-446996)

<a id="sym-447098"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::Load

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 286 · prototype

```
void Electra::FManifestMKVInternal::FPlayPeriodMKV::Load()
```

[Разбор связанной реализации](symbols-0447.md#sym-446997)

<a id="sym-447099"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::PrepareForPlay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 287 · prototype

```
void Electra::FManifestMKVInternal::FPlayPeriodMKV::PrepareForPlay()
```

[Разбор связанной реализации](symbols-0447.md#sym-446998)

<a id="sym-447100"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::GetDefaultStartingBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 288 · prototype

```
int64 Electra::FManifestMKVInternal::FPlayPeriodMKV::GetDefaultStartingBitrate() const
```

[Разбор связанной реализации](symbols-0447.md#sym-446995)

<a id="sym-447101"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::GetSelectedStreamBufferSourceInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 289 · prototype

```
TSharedPtrTS<FBufferSourceInfo> Electra::FManifestMKVInternal::FPlayPeriodMKV::GetSelectedStreamBufferSourceInfo(EStreamType StreamType)
```

[Разбор связанной реализации](symbols-0447.md#sym-446999)

<a id="sym-447102"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::GetSelectedAdaptationSetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 290 · prototype

```
FString Electra::FManifestMKVInternal::FPlayPeriodMKV::GetSelectedAdaptationSetID(EStreamType StreamType)
```

[Разбор связанной реализации](symbols-0447.md#sym-447000)

<a id="sym-447103"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::ChangeTrackStreamPreference

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 291 · prototype

```
ETrackChangeResult Electra::FManifestMKVInternal::FPlayPeriodMKV::ChangeTrackStreamPreference(EStreamType ForStreamType,const FStreamSelectionAttributes & StreamAttributes)
```

[Разбор связанной реализации](symbols-0448.md#sym-447001)

<a id="sym-447104"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::GetMediaAsset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 292 · prototype

```
TSharedPtrTS<ITimelineMediaAsset> Electra::FManifestMKVInternal::FPlayPeriodMKV::GetMediaAsset() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447005)

<a id="sym-447105"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::SelectStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 293 · prototype

```
void Electra::FManifestMKVInternal::FPlayPeriodMKV::SelectStream(const FString & AdaptationSetID,const FString & RepresentationID,int32 QualityIndex,int32 MaxQualityIndex)
```

[Разбор связанной реализации](symbols-0448.md#sym-447006)

<a id="sym-447106"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::TriggerInitSegmentPreload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 294 · prototype

```
void Electra::FManifestMKVInternal::FPlayPeriodMKV::TriggerInitSegmentPreload(const TArray<FInitSegmentPreload> & InitSegmentsToPreload)
```

[Разбор связанной реализации](symbols-0448.md#sym-447007)

<a id="sym-447107"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::GetStartingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 295 · prototype

```
FResult Electra::FManifestMKVInternal::FPlayPeriodMKV::GetStartingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

[Разбор связанной реализации](symbols-0448.md#sym-447008)

<a id="sym-447108"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::GetContinuationSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 296 · prototype

```
FResult Electra::FManifestMKVInternal::FPlayPeriodMKV::GetContinuationSegment(TSharedPtrTS<IStreamSegment> & OutSegment,EStreamType StreamType,const FPlayerSequenceState & LoopState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

[Разбор связанной реализации](symbols-0448.md#sym-447009)

<a id="sym-447109"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::GetNextSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 297 · prototype

```
FResult Electra::FManifestMKVInternal::FPlayPeriodMKV::GetNextSegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options)
```

[Разбор связанной реализации](symbols-0448.md#sym-447012)

<a id="sym-447110"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::GetRetrySegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 298 · prototype

```
FResult Electra::FManifestMKVInternal::FPlayPeriodMKV::GetRetrySegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options,bool bReplaceWithFillerData)
```

[Разбор связанной реализации](symbols-0448.md#sym-447013)

<a id="sym-447111"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::GetLoopingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 299 · prototype

```
FResult Electra::FManifestMKVInternal::FPlayPeriodMKV::GetLoopingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

[Разбор связанной реализации](symbols-0448.md#sym-447010)

<a id="sym-447112"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::IncreaseSegmentFetchDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 300 · prototype

```
void Electra::FManifestMKVInternal::FPlayPeriodMKV::IncreaseSegmentFetchDelay(const FTimeValue & IncreaseAmount)
```

[Разбор связанной реализации](symbols-0448.md#sym-447011)

<a id="sym-447113"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::GetAverageSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 301 · prototype

```
void Electra::FManifestMKVInternal::FPlayPeriodMKV::GetAverageSegmentDuration(FTimeValue & OutAverageSegmentDuration,const FString & AdaptationSetID,const FString & RepresentationID)
```

[Разбор связанной реализации](symbols-0448.md#sym-447014)

<a id="sym-447114"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::SelectInitialStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 304 · prototype

```
void Electra::FManifestMKVInternal::FPlayPeriodMKV::SelectInitialStream(EStreamType StreamType)
```

[Разбор связанной реализации](symbols-0448.md#sym-447002)

<a id="sym-447115"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::SelectMetadataForAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 305 · prototype

```
TSharedPtrTS<FTrackMetadata> Electra::FManifestMKVInternal::FPlayPeriodMKV::SelectMetadataForAttributes(EStreamType StreamType,const FStreamSelectionAttributes & InAttributes)
```

[Разбор связанной реализации](symbols-0448.md#sym-447003)

<a id="sym-447116"></a>

## Electra::FManifestMKVInternal::FPlayPeriodMKV::MakeBufferSourceInfoFromMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 306 · prototype

```
void Electra::FManifestMKVInternal::FPlayPeriodMKV::MakeBufferSourceInfoFromMetadata(EStreamType StreamType,TSharedPtrTS<FBufferSourceInfo> & OutBufferSourceInfo,TSharedPtrTS<FTrackMetadata> InMetadata)
```

[Разбор связанной реализации](symbols-0448.md#sym-447004)

<a id="sym-447117"></a>

## Electra::FManifestMKVInternal::GetURLFragmentComponents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 321 · function

```
const TArray<FURL_RFC3986::FQueryParam> & Electra::FManifestMKVInternal::GetURLFragmentComponents() const
```

Границы Ctags · строки 321–324

```
323 Возвращает URLFragmentComponents
```

<a id="sym-447118"></a>

## Electra::FManifestMKVInternal::SetURLFragmentComponents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 326 · function

```
void Electra::FManifestMKVInternal::SetURLFragmentComponents(TArray<FURL_RFC3986::FQueryParam> InURLFragmentComponents)
```

AST · строки 326–329

```
328 Записывает в URLFragmentComponents значение MoveTemp(InURLFragmentComponents)
```

<a id="sym-447119"></a>

## Electra::FManifestMKVInternal::GetURLFragmentComponents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/ManifestMKV.h, строка 331 · function

```
const TArray<FURL_RFC3986::FQueryParam> & Electra::FManifestMKVInternal::GetURLFragmentComponents()
```

Границы Ctags · строки 331–334

```
333 Возвращает URLFragmentComponents
```

<a id="sym-447120"></a>

## Electra::FPlaylistReaderMKV::FPlaylistReaderMKV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 35 · prototype

```
Electra::FPlaylistReaderMKV::FPlaylistReaderMKV()
```

[Разбор связанной реализации](symbols-0448.md#sym-447148)

<a id="sym-447121"></a>

## Electra::FPlaylistReaderMKV::Initialize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 36 · prototype

```
void Electra::FPlaylistReaderMKV::Initialize(IPlayerSessionServices * PlayerSessionServices)
```

[Разбор связанной реализации](symbols-0448.md#sym-447152)

<a id="sym-447122"></a>

## Electra::FPlaylistReaderMKV::~FPlaylistReaderMKV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 38 · prototype

```
Electra::FPlaylistReaderMKV::~FPlaylistReaderMKV()
```

[Разбор связанной реализации](symbols-0448.md#sym-447149)

<a id="sym-447123"></a>

## Electra::FPlaylistReaderMKV::GetMediaFormatType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 40 · function

```
EMediaFormatType Electra::FPlaylistReaderMKV::GetMediaFormatType() const
```

AST · строки 40–41

```
41 Возвращает EMediaFormatType::MKV
```

<a id="sym-447124"></a>

## Electra::FPlaylistReaderMKV::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 42 · prototype

```
void Electra::FPlaylistReaderMKV::Close()
```

[Разбор связанной реализации](symbols-0448.md#sym-447153)

<a id="sym-447125"></a>

## Electra::FPlaylistReaderMKV::HandleOnce

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 43 · prototype

```
void Electra::FPlaylistReaderMKV::HandleOnce()
```

[Разбор связанной реализации](symbols-0448.md#sym-447154)

<a id="sym-447126"></a>

## Electra::FPlaylistReaderMKV::GetPlaylistType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 52 · function

```
const FString & Electra::FPlaylistReaderMKV::GetPlaylistType() const
```

Границы Ctags · строки 52–56

```
54 Объявляет — static FString Type("mkv");
55 Возвращает Type
```

<a id="sym-447127"></a>

## Electra::FPlaylistReaderMKV::LoadAndParse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 64 · prototype

```
void Electra::FPlaylistReaderMKV::LoadAndParse(const FString & InURL,const Playlist::FReplayEventParams & InReplayEventParams)
```

[Разбор связанной реализации](symbols-0448.md#sym-447161)

Комментарий исходника

```
Loads and parses the playlist.

@param URL URL of the playlist to load
@param InReplayEventParams URL fragments pertaining to replay event which have been removed from the source URL
```

<a id="sym-447128"></a>

## Electra::FPlaylistReaderMKV::GetURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 71 · prototype

```
FString Electra::FPlaylistReaderMKV::GetURL() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447150)

Комментарий исходника

```
Returns the URL from which the playlist was loaded (or supposed to be loaded).

@return The playlist URL
```

<a id="sym-447129"></a>

## Electra::FPlaylistReaderMKV::GetManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 78 · prototype

```
TSharedPtrTS<IManifest> Electra::FPlaylistReaderMKV::GetManifest()
```

[Разбор связанной реализации](symbols-0448.md#sym-447151)

Комментарий исходника

```
Returns an interface to the manifest created from the loaded mkv playlists.

@return A shared manifest interface pointer.
```

<a id="sym-447130"></a>

## Electra::FPlaylistReaderMKV::HasReadBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 82 · prototype

```
bool Electra::FPlaylistReaderMKV::HasReadBeenAborted() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447169)

Комментарий исходника

```
Methods from IParserMKV::IReader
```

<a id="sym-447131"></a>

## Electra::FPlaylistReaderMKV::ReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 83 · prototype

```
int64 Electra::FPlaylistReaderMKV::ReadData(void * IntoBuffer,int64 NumBytesToRead,int64 InFromOffset)
```

[Разбор связанной реализации](symbols-0448.md#sym-447167)

<a id="sym-447132"></a>

## Electra::FPlaylistReaderMKV::GetCurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 84 · prototype

```
int64 Electra::FPlaylistReaderMKV::GetCurrentOffset() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447168)

<a id="sym-447133"></a>

## Electra::FPlaylistReaderMKV::GetTotalSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 85 · function

```
int64 Electra::FPlaylistReaderMKV::GetTotalSize() const
```

AST · строки 85–88

```
87 Возвращает FileSize
```

<a id="sym-447134"></a>

## Electra::FPlaylistReaderMKV::HasReachedEOF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 89 · function

```
bool Electra::FPlaylistReaderMKV::HasReachedEOF() const
```

AST · строки 89–93

```
91 Вызывает check(!"this should not be called")
92 Возвращает false
```

<a id="sym-447135"></a>

## Electra::FPlaylistReaderMKV::StartWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 95 · prototype

```
void Electra::FPlaylistReaderMKV::StartWorkerThread()
```

[Разбор связанной реализации](symbols-0448.md#sym-447155)

<a id="sym-447136"></a>

## Electra::FPlaylistReaderMKV::StopWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 96 · prototype

```
void Electra::FPlaylistReaderMKV::StopWorkerThread()
```

[Разбор связанной реализации](symbols-0448.md#sym-447156)

<a id="sym-447137"></a>

## Electra::FPlaylistReaderMKV::WorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 97 · prototype

```
void Electra::FPlaylistReaderMKV::WorkerThread()
```

[Разбор связанной реализации](symbols-0448.md#sym-447166)

<a id="sym-447138"></a>

## Electra::FPlaylistReaderMKV::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 99 · prototype

```
void Electra::FPlaylistReaderMKV::PostError(const FErrorDetail & InError)
```

[Разбор связанной реализации](symbols-0448.md#sym-447157)

<a id="sym-447139"></a>

## Electra::FPlaylistReaderMKV::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 100 · prototype

```
void Electra::FPlaylistReaderMKV::PostError(const FString & Message,uint16 Code,UEMediaError Error=UEMEDIA_ERROR_OK)
```

[Разбор связанной реализации](symbols-0448.md#sym-447158)

<a id="sym-447140"></a>

## Electra::FPlaylistReaderMKV::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 101 · prototype

```
void Electra::FPlaylistReaderMKV::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

[Разбор связанной реализации](symbols-0448.md#sym-447160)

<a id="sym-447141"></a>

## Electra::FPlaylistReaderMKV::CreateErrorAndLog

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 103 · prototype

```
FErrorDetail Electra::FPlaylistReaderMKV::CreateErrorAndLog(const FString & Message,uint16 Code,UEMediaError Error=UEMEDIA_ERROR_OK)
```

[Разбор связанной реализации](symbols-0448.md#sym-447159)

<a id="sym-447142"></a>

## Electra::FPlaylistReaderMKV::HTTPProgressCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 105 · prototype

```
int32 Electra::FPlaylistReaderMKV::HTTPProgressCallback(const IElectraHttpManager::FRequest * Request)
```

[Разбор связанной реализации](symbols-0448.md#sym-447162)

<a id="sym-447143"></a>

## Electra::FPlaylistReaderMKV::HTTPCompletionCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 106 · prototype

```
void Electra::FPlaylistReaderMKV::HTTPCompletionCallback(const IElectraHttpManager::FRequest * Request)
```

[Разбор связанной реализации](symbols-0448.md#sym-447163)

<a id="sym-447144"></a>

## Electra::FPlaylistReaderMKV::ClearRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 108 · prototype

```
void Electra::FPlaylistReaderMKV::ClearRequest()
```

[Разбор связанной реализации](symbols-0448.md#sym-447164)

<a id="sym-447145"></a>

## Electra::FPlaylistReaderMKV::ReadChunk

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 110 · prototype

```
void Electra::FPlaylistReaderMKV::ReadChunk(uint8 * DestinationBuffer,int64 InFromOffset,int64 ChunkSize)
```

[Разбор связанной реализации](symbols-0448.md#sym-447165)

<a id="sym-447146"></a>

## Electra::FPlaylistReaderMKV::HasErrored

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 112 · function

```
bool Electra::FPlaylistReaderMKV::HasErrored() const
```

AST · строки 112–115

```
114 Возвращает bHasErrored
```

<a id="sym-447147"></a>

## Electra::IPlaylistReaderMKV::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 144 · function

```
TSharedPtrTS<IPlaylistReader> Electra::IPlaylistReaderMKV::Create(IPlayerSessionServices * PlayerSessionServices)
```

AST · строки 144–153

```
146 Вызывает check(PlayerSessionServices)
147 Объявляет — TSharedPtrTS<FPlaylistReaderMKV> PlaylistReader = MakeSharedTS<FPlaylistReaderMKV>();
148 Если (PlaylistReader)
150   Вызывает PlaylistReader->Initialize(PlayerSessionServices)
152 Возвращает PlaylistReader
```

<a id="sym-447148"></a>

## Electra::FPlaylistReaderMKV::FPlaylistReaderMKV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 160 · function

```
Electra::FPlaylistReaderMKV::FPlaylistReaderMKV()
```

AST · строки 160–163

```
161 Инициализирует — : FMediaThread("ElectraPlayer::MKV Playlist")
162 Пустое тело функции.
```

<a id="sym-447149"></a>

## Electra::FPlaylistReaderMKV::~FPlaylistReaderMKV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 165 · function

```
Electra::FPlaylistReaderMKV::~FPlaylistReaderMKV()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает Close()
```

<a id="sym-447150"></a>

## Electra::FPlaylistReaderMKV::GetURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 170 · function

```
FString Electra::FPlaylistReaderMKV::GetURL() const
```

AST · строки 170–173

```
172 Возвращает PlaylistURL
```

<a id="sym-447151"></a>

## Electra::FPlaylistReaderMKV::GetManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 175 · function

```
TSharedPtrTS<IManifest> Electra::FPlaylistReaderMKV::GetManifest()
```

AST · строки 175–178

```
177 Возвращает Manifest
```

<a id="sym-447152"></a>

## Electra::FPlaylistReaderMKV::Initialize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 180 · function

```
void Electra::FPlaylistReaderMKV::Initialize(IPlayerSessionServices * InPlayerSessionServices)
```

Выполняет присваивание PlayerSessionServices из InPlayerSessionServices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–183

```
182 Записывает в PlayerSessionServices значение InPlayerSessionServices
```

<a id="sym-447153"></a>

## Electra::FPlaylistReaderMKV::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 185 · function

```
void Electra::FPlaylistReaderMKV::Close()
```

AST · строки 185–191

```
187 Записывает в bAbort значение true
188 Вызывает ClearRequest()
190 Вызывает StopWorkerThread()
```

<a id="sym-447154"></a>

## Electra::FPlaylistReaderMKV::HandleOnce

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 193 · function

```
void Electra::FPlaylistReaderMKV::HandleOnce()
```

AST · строки 193–197

```
194 Пустое тело функции.
```

<a id="sym-447155"></a>

## Electra::FPlaylistReaderMKV::StartWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 199 · function

```
void Electra::FPlaylistReaderMKV::StartWorkerThread()
```

AST · строки 199–204

```
201 Вызывает check(!bIsWorkerThreadStarted)
202 Вызывает ThreadStart(FMediaRunnable::FStartDelegate::CreateRaw(this, &FPlaylistReaderMKV::WorkerThread))
203 Записывает в bIsWorkerThreadStarted значение true
```

<a id="sym-447156"></a>

## Electra::FPlaylistReaderMKV::StopWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 206 · function

```
void Electra::FPlaylistReaderMKV::StopWorkerThread()
```

AST · строки 206–215

```
208 Если (bIsWorkerThreadStarted)
210   Вызывает WorkerThreadQuitSignal.Signal()
211   Вызывает ThreadWaitDone()
212   Вызывает ThreadReset()
213   Записывает в bIsWorkerThreadStarted значение false
```

<a id="sym-447157"></a>

## Electra::FPlaylistReaderMKV::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 217 · function

```
void Electra::FPlaylistReaderMKV::PostError(const FErrorDetail & InError)
```

AST · строки 217–221

```
219 Записывает в LastErrorDetail значение InError
220 Вызывает PlayerSessionServices->PostError(LastErrorDetail)
```

<a id="sym-447158"></a>

## Electra::FPlaylistReaderMKV::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 223 · function

```
void Electra::FPlaylistReaderMKV::PostError(const FString & InMessage,uint16 InCode,UEMediaError InError)
```

AST · строки 223–231

```
225 Вызывает LastErrorDetail.Clear()
226 Вызывает LastErrorDetail.SetError(InError != UEMEDIA_ERROR_OK ? InError : UEMEDIA_ERROR_DETAIL)
227 Вызывает LastErrorDetail.SetFacility(Facility::EFacility::MKVPlaylistReader)
228 Вызывает LastErrorDetail.SetCode(InCode)
229 Вызывает LastErrorDetail.SetMessage(InMessage)
230 Вызывает PlayerSessionServices->PostError(LastErrorDetail)
```

<a id="sym-447159"></a>

## Electra::FPlaylistReaderMKV::CreateErrorAndLog

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 233 · function

```
FErrorDetail Electra::FPlaylistReaderMKV::CreateErrorAndLog(const FString & InMessage,uint16 InCode,UEMediaError InError)
```

AST · строки 233–242

```
235 Объявляет — FErrorDetail err;
236 Вызывает err.SetError(InError != UEMEDIA_ERROR_OK ? InError : UEMEDIA_ERROR_DETAIL)
237 Вызывает err.SetFacility(Facility::EFacility::MKVPlaylistReader)
238 Вызывает err.SetCode(InCode)
239 Вызывает err.SetMessage(InMessage)
240 Вызывает PlayerSessionServices->PostLog(Facility::EFacility::MKVPlaylistReader, IInfoLog::ELevel::Error, err.GetPrintable())
241 Возвращает err
```

<a id="sym-447160"></a>

## Electra::FPlaylistReaderMKV::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 244 · function

```
void Electra::FPlaylistReaderMKV::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

Передаёт управление PlayerSessionServices->PostLog с аргументами Facility::EFacility::MKVPlaylistReader, Level, Message. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает PlayerSessionServices->PostLog(Facility::EFacility::MKVPlaylistReader, Level, Message)
```

<a id="sym-447161"></a>

## Electra::FPlaylistReaderMKV::LoadAndParse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 249 · function

```
void Electra::FPlaylistReaderMKV::LoadAndParse(const FString & InURL,const Playlist::FReplayEventParams & InReplayEventParams)
```

AST · строки 249–256

```
251 Объявляет — FURL_RFC3986 UrlParser;
252 Вызывает UrlParser.Parse(InURL)
253 Записывает в PlaylistURL значение UrlParser.Get(true, false)
254 Записывает в URLFragment значение UrlParser.GetFragment()
255 Вызывает StartWorkerThread()
```

<a id="sym-447162"></a>

## Electra::FPlaylistReaderMKV::HTTPProgressCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 258 · function

```
int32 Electra::FPlaylistReaderMKV::HTTPProgressCallback(const IElectraHttpManager::FRequest * InRequest)
```

Выбирает возвращаемое выражение по условию bAbort. При истинном условии вычисляется 1, при ложном — 0.

AST · строки 258–262

```
261 Возвращает bAbort ? 1 : 0
```

<a id="sym-447163"></a>

## Electra::FPlaylistReaderMKV::HTTPCompletionCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 264 · function

```
void Electra::FPlaylistReaderMKV::HTTPCompletionCallback(const IElectraHttpManager::FRequest * InRequest)
```

AST · строки 264–287

```
266 Объявляет — bool bFailed = InRequest->ConnectionInfo.StatusInfo.ErrorDetail.IsError();
267 Записывает в ConnectionInfo значение InRequest->ConnectionInfo
268 Если (!bFailed)
271   Если (FileSize < 0)
273     Объявляет — ElectraHTTPStream::FHttpRange crh;
274     Если (crh.ParseFromContentRangeResponse(InRequest->ConnectionInfo.ContentRangeHeader))
276       Записывает в FileSize значение crh.GetDocumentSize()
280   Если (ConnectionInfo.EffectiveURL.Len())
282     Записывает в PlaylistURL значение ConnectionInfo.EffectiveURL
285 Записывает в bHasErrored значение bFailed
286 Вызывает RequestFinished.Signal()
```

<a id="sym-447164"></a>

## Electra::FPlaylistReaderMKV::ClearRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 289 · function

```
void Electra::FPlaylistReaderMKV::ClearRequest()
```

AST · строки 289–300

```
291 Вызывает RequestFinished.Reset()
292 Объявляет — FScopeLock lock(&Lock);
293 Если (Request.IsValid())
295   Вызывает PlayerSessionServices->GetHTTPManager()->RemoveRequest(Request, false)
296   Вызывает Request.Reset()
298 Вызывает ProgressListener.Reset()
299 Вызывает ReceiveBuffer.Reset()
```

<a id="sym-447165"></a>

## Electra::FPlaylistReaderMKV::ReadChunk

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 302 · function

```
void Electra::FPlaylistReaderMKV::ReadChunk(uint8 * DestinationBuffer,int64 InFromOffset,int64 ChunkSize)
```

AST · строки 302–329

```
304 Вызывает ClearRequest()
306 Объявляет — FScopeLock lock(&Lock);
307 Записывает в ProgressListener значение MakeSharedTS<IElectraHttpManager::FProgressListener>()
308 Записывает в ProgressListener->CompletionDelegate значение IElectraHttpManager::FProgressListener::FCompletionDelegate::CreateRaw(this, &FPlaylistReaderMKV::HTTPCompletionCallback)
309 Записывает в ProgressListener->ProgressDelegate значение IElectraHttpManager::FProgressListener::FProgressDelegate::CreateRaw(this, &FPlaylistReaderMKV::HTTPProgressCallback)
311 Записывает в ReceiveBuffer значение MakeSharedTS<FWaitableBuffer>()
312 Вызывает ReceiveBuffer->SetExternalBuffer(DestinationBuffer, ChunkSize)
314 Записывает в Request значение MakeSharedTS<IElectraHttpManager::FRequest>()
315 Записывает в Request->Parameters.URL значение PlaylistURL
316 Вызывает Request->Parameters.Range.SetStart(InFromOffset)
317 Объявляет — int64 LastByte = InFromOffset + ChunkSize - 1;
318 Если (FileSize >= 0 && LastByte > FileSize-1)
320   Записывает в LastByte значение FileSize - 1
322 Вызывает Request->Parameters.Range.SetEndIncluding(LastByte)
323 Записывает в Request->Parameters.ConnectTimeout значение PlayerSessionServices->GetOptionValue(MKV::OptionKeyMKVLoadConnectTimeout).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(1000 * 8))
324 Записывает в Request->Parameters.NoDataTimeout значение PlayerSessionServices->GetOptionValue(MKV::OptionKeyMKVLoadNoDataTimeout).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(1000 * 6))
325 Записывает в Request->ReceiveBuffer значение ReceiveBuffer
326 Записывает в Request->ProgressListener значение ProgressListener
327 Записывает в Request->ResponseCache значение PlayerSessionServices->GetHTTPResponseCache()
328 Вызывает PlayerSessionServices->GetHTTPManager()->AddRequest(Request, false)
```

<a id="sym-447166"></a>

## Electra::FPlaylistReaderMKV::WorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 331 · function

```
void Electra::FPlaylistReaderMKV::WorkerThread()
```

AST · строки 331–392

```
333 Вызывает LLM_SCOPE(ELLMTag::ElectraPlayer)
335 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_MKV_PlaylistWorker)
336 Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, MKV_PlaylistWorker)
338 Записывает в MKVParser значение IParserMKV::CreateParser(PlayerSessionServices)
339 Записывает в LastErrorDetail значение MKVParser->ParseHeader(this, IParserMKV::EParserFlags::ParseFlag_Default)
340 Вызывает ClearRequest()
342 Если (!HasReadBeenAborted())
345   Объявляет — const int32 Attempt = 1;
347   Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistDownloadMessage::Create(&ConnectionInfo, Playlist::EListType::Main, Playlist::ELoadType::Initial, Attempt))
349   Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistLoadedMessage::Create(LastErrorDetail, &ConnectionInfo, Playlist::EListType::Main, Playlist::ELoadType::Initial, Attempt))
351   Если (LastErrorDetail.IsOK())
354     Записывает в LastErrorDetail значение MKVParser->PrepareTracks()
355     Если (LastErrorDetail.IsOK())
357       Записывает в Manifest значение MakeSharedTS<FManifestMKVInternal>(PlayerSessionServices)
359       Объявляет — TArray<FURL_RFC3986::FQueryParam> URLFragmentComponents;
360       Вызывает FURL_RFC3986::GetQueryParams(URLFragmentComponents, URLFragment, false)
361       Вызывает Manifest->SetURLFragmentComponents(MoveTemp(URLFragmentComponents))
363       Записывает в LastErrorDetail значение Manifest->Build(MKVParser, PlaylistURL, ConnectionInfo)
366       Вызывает PlayerSessionServices->ValidateMainPlaylistCustomProperty(GetPlaylistType(), PlaylistURL, TArray<FElectraHTTPStreamHeader>(), IPlayerSessionServices::FPlaylistProperty())
369       Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistLoadedMessage::Create(LastErrorDetail, &ConnectionInfo, Playlist::EListType::Variant, Playlist::ELoadType::Initial, Attempt))
371     Иначе
373       Вызывает PostError(FString::Printf(TEXT("Failed to parse tracks in mkv \"%s\". %s"), *ConnectionInfo.EffectiveURL, *LastErrorDetail.GetMessage()), ERRCODE_MKV_INVALID_FILE, UEMEDIA_ERROR_FORMAT_ERROR)
376   Иначе
379     Если (ConnectionInfo.StatusInfo.ErrorDetail.IsError())
381       Вызывает PostError(FString::Printf(TEXT("%s while downloading \"%s\""), *ConnectionInfo.StatusInfo.ErrorDetail.GetMessage(), *ConnectionInfo.EffectiveURL), ERRCODE_MKV_DOWNLOAD_ERROR, UEMEDIA_ERROR_READ_ERROR)
383     Иначе
385       Вызывает PlayerSessionServices->PostError(LastErrorDetail)
391 Вызывает WorkerThreadQuitSignal.Wait()
```

<a id="sym-447167"></a>

## Electra::FPlaylistReaderMKV::ReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 404 · function

```
int64 Electra::FPlaylistReaderMKV::ReadData(void * IntoBuffer,int64 NumBytesToRead,int64 InFromOffset)
```

AST · строки 404–421

```
406 Вызывает ReadChunk(reinterpret_cast<uint8*>(IntoBuffer), InFromOffset, NumBytesToRead)
407 Цикл с условием — while(1)
409   Объявляет — TSharedPtrTS<FWaitableBuffer> rb = ReceiveBuffer;
410   Если (bHasErrored || bAbort || !rb.IsValid())
412     Возвращает -1
415   Если (RequestFinished.WaitTimeout(1000 * 100))
417     Выходит из ближайшего цикла или switch — break;
420 Возвращает NumBytesToRead
```

<a id="sym-447168"></a>

## Electra::FPlaylistReaderMKV::GetCurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 423 · function

```
int64 Electra::FPlaylistReaderMKV::GetCurrentOffset() const
```

AST · строки 423–427

```
425 Вызывает check(!"This is not expected to be called using a buffered reader")
426 Возвращает -1
```

<a id="sym-447169"></a>

## Electra::FPlaylistReaderMKV::HasReadBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.cpp, строка 434 · function

```
bool Electra::FPlaylistReaderMKV::HasReadBeenAborted() const
```

AST · строки 434–437

```
436 Возвращает bAbort
```

<a id="sym-447170"></a>

## Electra::IPlaylistReaderMKV::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.h, строка 16 · prototype

```
TSharedPtrTS<IPlaylistReader> Electra::IPlaylistReaderMKV::Create(IPlayerSessionServices * PlayerSessionServices)
```

[Разбор связанной реализации](symbols-0448.md#sym-447147)

<a id="sym-447171"></a>

## Electra::IPlaylistReaderMKV::~IPlaylistReaderMKV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/PlaylistReaderMKV.h, строка 18 · prototype

```
Electra::IPlaylistReaderMKV::~IPlaylistReaderMKV()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-447172"></a>

## Electra::FStreamSegmentRequestMKV::SetPlaybackSequenceID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 30 · function

```
void Electra::FStreamSegmentRequestMKV::SetPlaybackSequenceID(uint32 InPlaybackSequenceID)
```

Выполняет присваивание PlaybackSequenceID из InPlaybackSequenceID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в PlaybackSequenceID значение InPlaybackSequenceID
```

<a id="sym-447173"></a>

## Electra::FStreamSegmentRequestMKV::GetPlaybackSequenceID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 35 · function

```
uint32 Electra::FStreamSegmentRequestMKV::GetPlaybackSequenceID() const
```

AST · строки 35–38

```
37 Возвращает PlaybackSequenceID
```

<a id="sym-447174"></a>

## Electra::FStreamSegmentRequestMKV::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 40 · function

```
EStreamType Electra::FStreamSegmentRequestMKV::GetType() const
```

AST · строки 40–43

```
42 Возвращает PrimaryStreamType
```

<a id="sym-447175"></a>

## Electra::FStreamSegmentRequestMKV::SetExecutionDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 45 · function

```
void Electra::FStreamSegmentRequestMKV::SetExecutionDelay(const FTimeValue & UTCNow,const FTimeValue & ExecutionDelay)
```

AST · строки 45–48

```
46 Пустое тело функции.
```

<a id="sym-447176"></a>

## Electra::FStreamSegmentRequestMKV::GetExecuteAtUTCTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 50 · function

```
FTimeValue Electra::FStreamSegmentRequestMKV::GetExecuteAtUTCTime() const
```

Возвращает результат FTimeValue::GetInvalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–54

```
53 Возвращает FTimeValue::GetInvalid()
```

<a id="sym-447177"></a>

## Electra::FStreamSegmentRequestMKV::GetDependentStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 56 · function

```
void Electra::FStreamSegmentRequestMKV::GetDependentStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutDependentStreams) const
```

AST · строки 56–73

```
60 Объявляет — TArray<EStreamType> DependentStreamTypes;
61 Перебор — for(auto &TrkId : EnabledTrackIDs)
63   Вызывает DependentStreamTypes.AddUnique(MKVParser->GetTrackByTrackID(TrkId)->GetCodecInformation().GetStreamType())
65 Вызывает DependentStreamTypes.Remove(PrimaryStreamType)
66 Цикл — for(int32 i=0; i<DependentStreamTypes.Num(); ++i)
68   Объявляет — FStreamSegmentRequestMKV* DepReq = new FStreamSegmentRequestMKV(*this);
69   Записывает в DepReq->PrimaryStreamType значение DependentStreamTypes[i]
70   Объявляет — TSharedPtrTS<IStreamSegment> p(DepReq);
71   Вызывает OutDependentStreams.Push(p)
```

<a id="sym-447178"></a>

## Electra::FStreamSegmentRequestMKV::GetRequestedStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 75 · function

```
void Electra::FStreamSegmentRequestMKV::GetRequestedStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutRequestedStreams)
```

AST · строки 75–79

```
77 Вызывает OutRequestedStreams.Empty()
78 Вызывает OutRequestedStreams.Emplace(SharedThis(this))
```

<a id="sym-447179"></a>

## Electra::FStreamSegmentRequestMKV::GetEndedStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 81 · function

```
void Electra::FStreamSegmentRequestMKV::GetEndedStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutAlreadyEndedStreams)
```

AST · строки 81–99

```
83 Вызывает OutAlreadyEndedStreams.Empty()
84 Если (bIsEOSSegment)
86   Объявляет — TArray<EStreamType> DependentStreamTypes;
87   Перебор — for(auto &TrkId : EnabledTrackIDs)
89     Вызывает DependentStreamTypes.AddUnique(MKVParser->GetTrackByTrackID(TrkId)->GetCodecInformation().GetStreamType())
91   Цикл — for(int32 i=0; i<DependentStreamTypes.Num(); ++i)
93     Объявляет — FStreamSegmentRequestMKV* DepReq = new FStreamSegmentRequestMKV(*this);
94     Записывает в DepReq->PrimaryStreamType значение DependentStreamTypes[i]
95     Объявляет — TSharedPtrTS<IStreamSegment> p(DepReq);
96     Вызывает OutAlreadyEndedStreams.Push(p)
```

<a id="sym-447180"></a>

## Electra::FStreamSegmentRequestMKV::GetFirstPTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 101 · function

```
FTimeValue Electra::FStreamSegmentRequestMKV::GetFirstPTS() const
```

AST · строки 101–106

```
103 Объявляет — FTimeValue First(EarliestPTS > FirstPTS ? EarliestPTS : FirstPTS);
104 Вызывает First.SetSequenceIndex(TimestampSequenceIndex)
105 Возвращает First
```

<a id="sym-447181"></a>

## Electra::FStreamSegmentRequestMKV::GetTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 108 · function

```
FTimeRange Electra::FStreamSegmentRequestMKV::GetTimeRange() const
```

AST · строки 108–116

```
110 Объявляет — FTimeRange tr;
111 Записывает в tr.Start значение FirstPTS
112 Записывает в tr.End значение FirstPTS + SegmentDuration
113 Вызывает tr.Start.SetSequenceIndex(TimestampSequenceIndex)
114 Вызывает tr.End.SetSequenceIndex(TimestampSequenceIndex)
115 Возвращает tr
```

<a id="sym-447182"></a>

## Electra::FStreamSegmentRequestMKV::GetQualityIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 118 · function

```
int32 Electra::FStreamSegmentRequestMKV::GetQualityIndex() const
```

AST · строки 118–122

```
121 Возвращает 0
```

<a id="sym-447183"></a>

## Electra::FStreamSegmentRequestMKV::GetBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 124 · function

```
int32 Electra::FStreamSegmentRequestMKV::GetBitrate() const
```

AST · строки 124–127

```
126 Возвращает Bitrate
```

<a id="sym-447184"></a>

## Electra::FStreamSegmentRequestMKV::GetDownloadStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 129 · function

```
void Electra::FStreamSegmentRequestMKV::GetDownloadStats(Metrics::FSegmentDownloadStats & OutStats) const
```

Выполняет присваивание OutStats из DownloadStats. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–132

```
131 Записывает в OutStats значение DownloadStats
```

<a id="sym-447185"></a>

## Electra::FStreamReaderMKV::~FStreamReaderMKV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 137 · function

```
Electra::FStreamReaderMKV::~FStreamReaderMKV()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает Close()
```

<a id="sym-447186"></a>

## Electra::FStreamReaderMKV::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 142 · function

```
UEMediaError Electra::FStreamReaderMKV::Create(IPlayerSessionServices * InPlayerSessionService,const CreateParam & InCreateParam)
```

AST · строки 142–158

```
144 Если (!InCreateParam.MemoryProvider || !InCreateParam.EventListener)
146   Возвращает UEMEDIA_ERROR_BAD_ARGUMENTS
149 Записывает в PlayerSessionServices значение InPlayerSessionService
150 Записывает в Parameters значение InCreateParam
151 Записывает в bTerminate значение false
152 Записывает в bIsStarted значение true
154 Вызывает ThreadSetName("ElectraPlayer::MKV streamer")
155 Вызывает ThreadStart(FMediaRunnable::FStartDelegate::CreateRaw(this, &FStreamReaderMKV::WorkerThread))
157 Возвращает UEMEDIA_ERROR_OK
```

<a id="sym-447187"></a>

## Electra::FStreamReaderMKV::LoadsMultiplexedTracksSequentially

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 160 · function

```
bool Electra::FStreamReaderMKV::LoadsMultiplexedTracksSequentially()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 160–163

```
162 Возвращает true
```

<a id="sym-447188"></a>

## Electra::FStreamReaderMKV::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 165 · function

```
void Electra::FStreamReaderMKV::Close()
```

AST · строки 165–183

```
167 Если (bIsStarted)
169   Записывает в bIsStarted значение false
171   Объявляет — TSharedPtrTS<FStreamSegmentRequestMKV> Request = CurrentRequest;
172   Если (Request.IsValid())
176   Вызывает CancelRequests()
177   Записывает в bTerminate значение true
178   Вызывает WorkSignal.Signal()
179   Вызывает ThreadWaitDone()
180   Вызывает ThreadReset()
181   Вызывает CurrentRequest.Reset()
```

<a id="sym-447189"></a>

## Electra::FStreamReaderMKV::AddRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 185 · function

```
IStreamReader::EAddResult Electra::FStreamReaderMKV::AddRequest(uint32 CurrentPlaybackSequenceID,TSharedPtrTS<IStreamSegment> InRequest)
```

AST · строки 185–204

```
187 Объявляет — TSharedPtrTS<FStreamSegmentRequestMKV> Request = CurrentRequest;
188 Если (Request.IsValid())
190   Вызывает check(!"why is the handler busy??")
191   Возвращает IStreamReader::EAddResult::TryAgainLater
193 Записывает в Request значение StaticCastSharedPtr<FStreamSegmentRequestMKV>(InRequest)
194 Вызывает Request->SetPlaybackSequenceID(CurrentPlaybackSequenceID)
195 Записывает в bRequestCanceled значение false
196 Записывает в bHasErrored значение false
198 Если (!Request->bIsEOSSegment)
200   Записывает в CurrentRequest значение Request
201   Вызывает WorkSignal.Signal()
203 Возвращает EAddResult::Added
```

<a id="sym-447190"></a>

## Electra::FStreamReaderMKV::CancelRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 206 · function

```
void Electra::FStreamReaderMKV::CancelRequest(EStreamType StreamType,bool bSilent)
```

AST · строки 206–209

```
207 Пустое тело функции.
```

<a id="sym-447191"></a>

## Electra::FStreamReaderMKV::CancelRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 211 · function

```
void Electra::FStreamReaderMKV::CancelRequests()
```

AST · строки 211–215

```
213 Записывает в bRequestCanceled значение true
214 Вызывает ReadBuffer.Abort()
```

<a id="sym-447192"></a>

## Electra::FStreamReaderMKV::HasBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 217 · function

```
bool Electra::FStreamReaderMKV::HasBeenAborted() const
```

AST · строки 217–220

```
219 Возвращает bRequestCanceled || ReadBuffer.bAbort
```

<a id="sym-447193"></a>

## Electra::FStreamReaderMKV::HasErrored

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 222 · function

```
bool Electra::FStreamReaderMKV::HasErrored() const
```

AST · строки 222–225

```
224 Возвращает bHasErrored
```

<a id="sym-447194"></a>

## Electra::FStreamReaderMKV::HTTPProgressCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 227 · function

```
int32 Electra::FStreamReaderMKV::HTTPProgressCallback(const IElectraHttpManager::FRequest * InRequest)
```

AST · строки 227–232

```
229 Вызывает HTTPUpdateStats(MEDIAutcTime::Current(), InRequest)
231 Возвращает HasBeenAborted() ? 1 : 0
```

<a id="sym-447195"></a>

## Electra::FStreamReaderMKV::HTTPCompletionCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 234 · function

```
void Electra::FStreamReaderMKV::HTTPCompletionCallback(const IElectraHttpManager::FRequest * InRequest)
```

AST · строки 234–238

```
236 Вызывает HTTPUpdateStats(FTimeValue::GetInvalid(), InRequest)
237 Записывает в bHasErrored значение InRequest->ConnectionInfo.StatusInfo.ErrorDetail.IsError()
```

<a id="sym-447196"></a>

## Electra::FStreamReaderMKV::HTTPUpdateStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 240 · function

```
void Electra::FStreamReaderMKV::HTTPUpdateStats(const FTimeValue & CurrentTime,const IElectraHttpManager::FRequest * Request)
```

AST · строки 240–259

```
242 Объявляет — TSharedPtrTS<FStreamSegmentRequestMKV> SegmentRequest = CurrentRequest;
243 Если (SegmentRequest.IsValid())
245   Объявляет — FScopeLock lock(&MetricUpdateLock);
246   Записывает в SegmentRequest->ConnectionInfo значение Request->ConnectionInfo
248   Объявляет — Metrics::FSegmentDownloadStats& ds = SegmentRequest->DownloadStats;
249   Если (Request->ConnectionInfo.EffectiveURL.Len())
251     Записывает в ds.URL.URL значение Request->ConnectionInfo.EffectiveURL
253   Записывает в ds.HTTPStatusCode значение Request->ConnectionInfo.StatusInfo.HTTPStatus
254   Записывает в ds.TimeToFirstByte значение Request->ConnectionInfo.TimeUntilFirstByte
255   Записывает в ds.TimeToDownload значение ((CurrentTime.IsValid() ? CurrentTime : Request->ConnectionInfo.RequestEndTime) - Request->ConnectionInfo.RequestStartTime).GetAsSeconds()
256   Записывает в ds.ByteSize значение Request->ConnectionInfo.ContentLength
257   Записывает в ds.NumBytesDownloaded значение Request->ConnectionInfo.BytesReadSoFar
```

<a id="sym-447197"></a>

## Electra::FStreamReaderMKV::HandleRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 261 · function

```
void Electra::FStreamReaderMKV::HandleRequest()
```

AST · строки 261–729

```
263 Объявляет — TSharedPtrTS<FStreamSegmentRequestMKV> Request = CurrentRequest;
264 Объявляет — FManifestMKVInternal::FTimelineAssetMKV* TimelineAsset = static_cast<FManifestMKVInternal::FTimelineAssetMKV*>(Request->MediaAsset.Get());
268 Если (Request->bIsFirstSegment && Request->RetryBlockOffset < 0)
270   Вызывает ActiveTrackMap.Reset()
272 Иначе
274   Перебор — for(auto &ActiveTrk : ActiveTrackMap)
276     Объявляет — FSelectedTrackData& td = ActiveTrk.Value;
277     Вызывает td.Clear()
280 Операция — struct FPlaylistTrackMetadata { EStreamType Type; FString Kind; BCP47::FLanguageTag LanguageTag; FString PeriodID; FString AdaptationSetID; FString RepresentationID; int32 Bitrate; int32 Index; FStreamCodecInformation CodecInfo; }
292 Объявляет — TMap<uint64, FPlaylistTrackMetadata> SelectedTrackMap;
293 Объявляет — const EStreamType TypesOfSupportedTracks[] = { EStreamType::Video, EStreamType::Audio, EStreamType::Subtitle };
295 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_MKV_StreamReader)
296 Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, MKV_StreamReader)
297 Цикл — for(int32 nStrType=0; nStrType<UE_ARRAY_COUNT(TypesOfSupportedTracks); ++nStrType)
299   Объявляет — int32 NumAdapt = Request->MediaAsset->GetNumberOfAdaptationSets(TypesOfSupportedTracks[nStrType]);
300   Цикл — for(int32 nAdapt=0; nAdapt<NumAdapt; ++nAdapt)
302     Объявляет — TSharedPtrTS<IPlaybackAssetAdaptationSet> AdaptationSet = Request->MediaAsset->GetAdaptationSetByTypeAndIndex(TypesOfSupportedTracks[nStrType], nAdapt);
303     Объявляет — const BCP47::FLanguageTag& LanguageTag = AdaptationSet->GetLanguageTag();
304     Объявляет — FString AdaptID = AdaptationSet->GetUniqueIdentifier();
305     Объявляет — int32 NumRepr = AdaptationSet->GetNumberOfRepresentations();
306     Цикл — for(int32 nRepr=0; nRepr<NumRepr; ++nRepr)
308       Объявляет — TSharedPtrTS<IPlaybackAssetRepresentation> Representation = AdaptationSet->GetRepresentationByIndex(nRepr);
310       Объявляет — FString ReprID = Representation->GetUniqueIdentifier();
311       Объявляет — uint32 TrackId;
312       Вызывает LexFromString(TrackId, *ReprID)
313       Объявляет — FPlaylistTrackMetadata tmd;
314       Записывает в tmd.Type значение TypesOfSupportedTracks[nStrType]
315       Записывает в tmd.LanguageTag значение LanguageTag
316       Записывает в tmd.Kind значение nRepr == 0 ? TEXT("main") : TEXT("translation")
317       Записывает в tmd.PeriodID значение Request->MediaAsset->GetUniqueIdentifier()
318       Записывает в tmd.AdaptationSetID значение AdaptID
319       Записывает в tmd.RepresentationID значение ReprID
320       Записывает в tmd.Bitrate значение Representation->GetBitrate()
321       Записывает в tmd.Index значение nAdapt
322       Записывает в tmd.CodecInfo значение Representation->GetCodecInformation()
323       Вызывает SelectedTrackMap.Emplace(TrackId, tmd)
329 Объявляет — Metrics::FSegmentDownloadStats& ds = Request->DownloadStats;
330 Записывает в ds.StatsID значение FMediaInterlockedIncrement(UniqueDownloadID)
333 Объявляет — const FPlaylistTrackMetadata* PrimaryTrackMetadata = SelectedTrackMap.Find(Request->PrimaryTrackID);
334 Вызывает check(PrimaryTrackMetadata)
335 Если (PrimaryTrackMetadata)
337   Записывает в ds.MediaAssetID значение PrimaryTrackMetadata->PeriodID
338   Записывает в ds.AdaptationSetID значение PrimaryTrackMetadata->AdaptationSetID
339   Записывает в ds.RepresentationID значение PrimaryTrackMetadata->RepresentationID
340   Записывает в ds.Bitrate значение PrimaryTrackMetadata->Bitrate
343 Вызывает ds.FailureReason.Empty()
344 Записывает в ds.bWasSuccessful значение true
345 Записывает в ds.bWasAborted значение false
346 Записывает в ds.bDidTimeout значение false
347 Записывает в ds.HTTPStatusCode значение 0
348 Записывает в ds.StreamType значение Request->GetType()
349 Записывает в ds.SegmentType значение Metrics::ESegmentType::Media
350 Записывает в ds.PresentationTime значение Request->FirstPTS.GetAsSeconds()
351 Записывает в ds.Duration значение Request->SegmentDuration.GetAsSeconds()
352 Записывает в ds.DurationDownloaded значение 0.0
353 Записывает в ds.DurationDelivered значение 0.0
354 Записывает в ds.TimeToFirstByte значение 0.0
355 Записывает в ds.TimeToDownload значение 0.0
356 Записывает в ds.ByteSize значение -1
357 Записывает в ds.NumBytesDownloaded значение 0
358 Записывает в ds.bInsertedFillerData значение false
359 Записывает в ds.URL.URL значение TimelineAsset->GetMediaURL()
360 Записывает в ds.bIsMissingSegment значение false
361 Записывает в ds.bParseFailure значение false
362 Записывает в ds.RetryNumber значение Request->NumOverallRetries
364 Вызывает Parameters.EventListener->OnFragmentOpen(Request)
366 Объявляет — TSharedPtrTS<IElectraHttpManager::FProgressListener> ProgressListener;
367 Записывает в ProgressListener значение MakeSharedTS<IElectraHttpManager::FProgressListener>()
368 Записывает в ProgressListener->CompletionDelegate значение IElectraHttpManager::FProgressListener::FCompletionDelegate::CreateRaw(this, &FStreamReaderMKV::HTTPCompletionCallback)
369 Записывает в ProgressListener->ProgressDelegate значение IElectraHttpManager::FProgressListener::FProgressDelegate::CreateRaw(this, &FStreamReaderMKV::HTTPProgressCallback)
371 Вызывает ReadBuffer.Reset()
372 Записывает в ReadBuffer.ReceiveBuffer значение MakeSharedTS<FWaitableBuffer>()
373 Вызывает ReadBuffer.SetStartOffset(Request->FileStartOffset)
374 Вызывает ReadBuffer.SetCurrentOffset(0)
375 Вызывает ReadBuffer.SetEndOffset(Request->FileEndOffset)
377 Записывает в HTTPRequest значение MakeSharedTS<IElectraHttpManager::FRequest>()
378 Записывает в HTTPRequest->Parameters.URL значение TimelineAsset->GetMediaURL()
379 Записывает в HTTPRequest->Parameters.Range.Start значение Request->FileStartOffset
380 Записывает в HTTPRequest->Parameters.Range.EndIncluding значение Request->FileEndOffset
382 Вызывает HTTPRequest->Parameters.AcceptEncoding.Set(TEXT("identity"))
384 Записывает в HTTPRequest->Parameters.ConnectTimeout значение PlayerSessionServices->GetOptionValue(MKV::OptionKeyMKVLoadConnectTimeout).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(1000 * 8))
385 Записывает в HTTPRequest->Parameters.NoDataTimeout значение PlayerSessionServices->GetOptionValue(MKV::OptionKeyMKVLoadNoDataTimeout).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(1000 * 6))
388 Объявляет — int64 NumRequestedBytes = HTTPRequest->Parameters.Range.GetNumberOfBytes();
390 Записывает в HTTPRequest->ReceiveBuffer значение ReadBuffer.ReceiveBuffer
391 Записывает в HTTPRequest->ProgressListener значение ProgressListener
392 Записывает в HTTPRequest->ResponseCache значение PlayerSessionServices->GetHTTPResponseCache()
393 Вызывает PlayerSessionServices->GetHTTPManager()->AddRequest(HTTPRequest, false)
395 Вызывает check(Request->MKVParser.IsValid())
396 Объявляет — TSharedPtrTS<IParserMKV::IClusterParser> ClusterParser = Request->MKVParser->CreateClusterParser(this, Request->EnabledTrackIDs, IParserMKV::EClusterParseFlags::ClusterParseFlag_Default);
398 Вызывает check(ClusterParser.IsValid())
400 Объявляет — uint32 PlaybackSequenceID = Request->GetPlaybackSequenceID();
401 Объявляет — auto UpdateSelectedTrack = [&SelectedTrackMap, &PlaybackSequenceID](const IParserMKV::IClusterParser::IAction* InAction, TMap<uint64, FSelectedTrackData>& ActiveTrks) -> FSelectedTrackData& { const FPlaylistTrackMetadata* SelectedTrackMetadata = SelectedTrackMap.Find(InAction->GetTrackID()); // Check if this track ID is already in our map of active tracks. FSelectedTrackData& st = ActiveTrks.FindOrAdd(InAction->GetTrackID()); if (SelectedTrackMetadata) { if (!st.CSD.IsValid()) { TSharedPtrTS<FAccessUnit::CodecData> CSD(new FAccessUnit::CodecData); CSD->ParsedInfo = SelectedTrackMetadata->CodecInfo; CSD->CodecSpecificData = SelectedTrackMetadata->CodecInfo.GetCodecSpecificData(); FVariantValue dcr = SelectedTrackMetadata->CodecInfo.GetExtras().GetValue(StreamCodecInformationOptions::DecoderConfigurationRecord); if (dcr.IsValid() && dcr.IsType(FVariantValue::EDataType::TypeU8Array)) { CSD->RawCSD = dcr.GetArray(); } st.CSD = MoveTemp(CSD); } if (!st.BufferSourceInfo.IsValid()) { auto meta = MakeShared<FBufferSourceInfo, ESPMode::ThreadSafe>(); st.StreamType = SelectedTrackMetadata->Type; st.Bitrate = SelectedTrackMetadata->Bitrate; if (st.CSD.IsValid()) { st.CSD->ParsedInfo.SetBitrate(st.Bitrate); } meta->Kind = SelectedTrackMetadata->Kind; meta->LanguageTag = SelectedTrackMetadata->LanguageTag; meta->Codec = st.CSD.IsValid() ? st.CSD->ParsedInfo.GetCodecName() : FString(); meta->PeriodID = SelectedTrackMetadata->PeriodID; meta->PeriodAdaptationSetID = SelectedTrackMetadata->PeriodID + TEXT(".") + SelectedTrackMetadata->AdaptationSetID; meta->HardIndex = SelectedTrackMetadata->Index; meta->PlaybackSequenceID = PlaybackSequenceID; st.BufferSourceInfo = MoveTemp(meta); } } st.bNeedToRecalculateDurations = st.StreamType == EStreamType::Video; return st; };
443 Объявляет — FAccessUnit* AccessUnit = nullptr;
444 Объявляет — bool bDone = false;
445 Объявляет — bool bIsParserError = false;
446 Объявляет — bool bIsReadError = false;
447 Цикл с условием — while(!bDone && !HasErrored() && !HasBeenAborted() && !bTerminate)
449   Объявляет — auto PrepareAccessUnit = [this, &AccessUnit](int64 NumToRead) -> void* { if (!AccessUnit) { AccessUnit = FAccessUnit::Create(Parameters.MemoryProvider); AccessUnit->AUSize = NumToRead; AccessUnit->AUData = AccessUnit->AllocatePayloadBuffer(AccessUnit->AUSize); return AccessUnit->AUData; } else { void* NewBuffer = AccessUnit->AllocatePayloadBuffer(AccessUnit->AUSize + NumToRead); FMemory::Memcpy(NewBuffer, AccessUnit->AUData, AccessUnit->AUSize); void* ReadTo = AdvancePointer(NewBuffer, AccessUnit->AUSize); AccessUnit->AdoptNewPayloadBuffer(NewBuffer, AccessUnit->AUSize + NumToRead); return ReadTo; } };
468   Объявляет — IParserMKV::IClusterParser::EParseAction ParseAction = ClusterParser->NextParseAction();
469   Выбор ветви — switch(ParseAction)
471     Ветка IParserMKV::IClusterParser::EParseAction::ReadFrameData
473       Объявляет — const IParserMKV::IClusterParser::IActionReadFrameData* Action = static_cast<const IParserMKV::IClusterParser::IActionReadFrameData*>(ClusterParser->GetAction());
474       Вызывает check(Action)
476       Объявляет — int64 NumToRead = Action->GetNumBytesToRead();
477       Объявляет — void* ReadTo = PrepareAccessUnit(NumToRead);
478       Объявляет — int64 nr = ReadBuffer.ReadTo(ReadTo, NumToRead);
479       Если (nr != NumToRead)
481         Записывает в bHasErrored значение true
482         Записывает в bIsReadError значение true
484       Выходит из ближайшего цикла или switch — break;
486     Ветка IParserMKV::IClusterParser::EParseAction::FrameDone
488       Объявляет — const IParserMKV::IClusterParser::IActionFrameDone* Action = static_cast<const IParserMKV::IClusterParser::IActionFrameDone*>(ClusterParser->GetAction());
489       Вызывает check(Action)
490       Если (AccessUnit)
492         Объявляет — FSelectedTrackData& SelectedTrack = UpdateSelectedTrack(Action, ActiveTrackMap);
493         Записывает в AccessUnit->ESType значение SelectedTrack.StreamType
494         Записывает в AccessUnit->PTS значение Action->GetPTS()
495         Записывает в AccessUnit->DTS значение Action->GetDTS()
496         Записывает в AccessUnit->Duration значение Action->GetDuration()
497         Записывает в AccessUnit->EarliestPTS значение Request->EarliestPTS
498         Записывает в AccessUnit->LatestPTS значение Request->LastPTS
500         Записывает в AccessUnit->AUCodecData значение SelectedTrack.CSD
503         Записывает в AccessUnit->SequenceIndex значение Request->TimestampSequenceIndex
504         Вызывает AccessUnit->DTS.SetSequenceIndex(Request->TimestampSequenceIndex)
505         Вызывает AccessUnit->PTS.SetSequenceIndex(Request->TimestampSequenceIndex)
506         Вызывает AccessUnit->EarliestPTS.SetSequenceIndex(Request->TimestampSequenceIndex)
507         Вызывает AccessUnit->LatestPTS.SetSequenceIndex(Request->TimestampSequenceIndex)
509         Записывает в AccessUnit->bIsFirstInSequence значение SelectedTrack.bIsFirstInSequence
510         Записывает в AccessUnit->bIsSyncSample значение Action->IsKeyFrame()
511         Записывает в AccessUnit->bIsDummyData значение false
514         Записывает в AccessUnit->BufferSourceInfo значение SelectedTrack.BufferSourceInfo
517         Если (SelectedTrack.CSD->ParsedInfo.GetCodec4CC() == Utils::Make4CC('v','p','0','9'))
520           Объявляет — ElectraDecodersUtil::VPxVideo::FVP9UncompressedHeader Header;
521           Если (ElectraDecodersUtil::VPxVideo::ParseVP9UncompressedHeader(Header, AccessUnit->AUData, AccessUnit->AUSize))
523             Записывает в AccessUnit->bIsSyncSample значение Header.IsKeyframe()
527           Объявляет — const TMap<uint64, TArray<uint8>>& BlockAdditionalData = Action->GetBlockAdditionalData();
528           Перебор — for(auto& badIt : BlockAdditionalData)
530             Объявляет — auto AddDynamicBlockData = [&](const FName& InName, const TArray<uint8>& InData) -> void { if (!AccessUnit->DynamicSidebandData.IsValid()) { AccessUnit->DynamicSidebandData = MakeUnique<TMap<FName, TArray<uint8>>>(); } AccessUnit->DynamicSidebandData->Emplace(InName, InData); };
540             Если (BlockAdditionalData.Contains(1))
542               Вызывает AddDynamicBlockData(DynamicSidebandData::VPxAlpha, BlockAdditionalData[1])
544             Иначе
544               Если (BlockAdditionalData.Contains(4))
546                 Вызывает AddDynamicBlockData(DynamicSidebandData::ITU_T_35, BlockAdditionalData[4])
551         Иначе
551           Если (SelectedTrack.CSD->ParsedInfo.GetCodec4CC() == Utils::Make4CC('v','p','0','8'))
553             Объявляет — ElectraDecodersUtil::VPxVideo::FVP8UncompressedHeader Header;
554             Если (ElectraDecodersUtil::VPxVideo::ParseVP8UncompressedHeader(Header, AccessUnit->AUData, AccessUnit->AUSize))
556               Записывает в AccessUnit->bIsSyncSample значение Header.IsKeyframe()
561         Записывает в SelectedTrack.bIsFirstInSequence значение false
565         Обновляет SelectedTrack.DurationSuccessfullyRead операцией += с AccessUnit->Duration
568         Если (ds.RetryNumber && SelectedTrack.DurationSuccessfullyRead.GetAsSeconds() > 2.0)
570           Записывает в ds.RetryNumber значение 0
571           Записывает в Request->NumOverallRetries значение 0
575         Объявляет — bool bAlreadyRead = Request->RetryBlockOffset >= 0 && ClusterParser->GetClusterBlockPosition() < Request->RetryBlockOffset;
576         Если (!bAlreadyRead)
579           Если (!SelectedTrack.bReadPastLastPTS)
581             Вызывает SelectedTrack.AccessUnitFIFO.Emplace(FSelectedTrackData::FSample(AccessUnit))
582             Если (SelectedTrack.bNeedToRecalculateDurations)
584               Вызывает SelectedTrack.SortedAccessUnitFIFO.Emplace(FSelectedTrackData::FSample(AccessUnit))
585               Вызывает SelectedTrack.SortedAccessUnitFIFO.Sort([](const FSelectedTrackData::FSample& a, const FSelectedTrackData::FSample& b){return a.PTS < b.PTS;})
590           Если (AccessUnit->ESType == EStreamType::Video && AccessUnit->bIsSyncSample)
592             Вызывает Request->MKVParser->AddCue(Action->GetTimestamp(), Action->GetTrackID(), Action->GetSegmentRelativePosition(), 0, Action->GetClusterPosition())
596       Вызывает FAccessUnit::Release(AccessUnit)
597       Записывает в AccessUnit значение nullptr
598       Выходит из ближайшего цикла или switch — break;
600     Ветка IParserMKV::IClusterParser::EParseAction::SkipOver
602       Объявляет — const IParserMKV::IClusterParser::IActionSkipOver* Action = static_cast<const IParserMKV::IClusterParser::IActionSkipOver*>(ClusterParser->GetAction());
603       Вызывает check(Action)
604       Объявляет — int64 NumBytesToSkip = Action->GetNumBytesToSkip();
605       Объявляет — int64 nr = ReadBuffer.ReadTo(nullptr, NumBytesToSkip);
606       Если (nr != NumBytesToSkip)
608         Записывает в bHasErrored значение true
609         Записывает в bIsReadError значение true
611       Выходит из ближайшего цикла или switch — break;
613     Ветка IParserMKV::IClusterParser::EParseAction::PrependData
615       Объявляет — const IParserMKV::IClusterParser::IActionPrependData* Action = static_cast<const IParserMKV::IClusterParser::IActionPrependData*>(ClusterParser->GetAction());
616       Вызывает check(Action)
617       Объявляет — int64 NumToRead = Action->GetPrependData().Num();
618       Объявляет — void* ReadTo = PrepareAccessUnit(NumToRead);
619       Вызывает FMemory::Memcpy(ReadTo, Action->GetPrependData().GetData(), Action->GetPrependData().Num())
620       Выходит из ближайшего цикла или switch — break;
622     Ветка IParserMKV::IClusterParser::EParseAction::DecryptData
624       Выходит из ближайшего цикла или switch — break;
626     Ветка IParserMKV::IClusterParser::EParseAction::EndOfData
628       Записывает в bDone значение true
629       Выходит из ближайшего цикла или switch — break;
631     Ветка default
632     Ветка IParserMKV::IClusterParser::EParseAction::Failure
634       Записывает в bIsParserError значение true
635       Записывает в bDone значение true
636       Выходит из ближайшего цикла или switch — break;
641   Если (EmitSamples(EEmitType::One, Request) == EEmitResult::AllReachedEOS)
643     Записывает в bDone значение true
647 Вызывает FAccessUnit::Release(AccessUnit)
648 Записывает в AccessUnit значение nullptr
651 Вызывает ProgressListener.Reset()
652 Вызывает PlayerSessionServices->GetHTTPManager()->RemoveRequest(HTTPRequest, false)
653 Записывает в Request->ConnectionInfo значение HTTPRequest->ConnectionInfo
654 Вызывает HTTPRequest.Reset()
657 Объявляет — double DurationRead = 0.0, DurationDelivered = 0.0;
659 Объявляет — FSelectedTrackData& PrimaryTrack = ActiveTrackMap.FindOrAdd(Request->PrimaryTrackID);
660 Записывает в DurationRead значение PrimaryTrack.DurationSuccessfullyRead.GetAsSeconds()
661 Записывает в DurationDelivered значение PrimaryTrack.DurationSuccessfullyDelivered.GetAsSeconds()
665 Если (!bHasErrored && !bIsReadError && !bIsParserError)
668   Перебор — for(auto &ActiveTrk : ActiveTrackMap)
670     Объявляет — FSelectedTrackData& td = ActiveTrk.Value;
671     Записывает в td.bGotAllSamples значение true
675   Объявляет — bool bWasLastCluster = Request->bIsLastSegment || Request->NextCueUniqueID == ~0U;
677   Вызывает EmitSamples(bWasLastCluster ? EEmitType::AllRemaining : EEmitType::KnownDurationOnly, Request)
678   Если (bWasLastCluster)
680     Вызывает ActiveTrackMap.Reset()
682   Иначе
687     Если (bTerminate || HasReadBeenAborted())
689       Перебор — for(auto &ActiveTrk : ActiveTrackMap)
691         Объявляет — FSelectedTrackData& td = ActiveTrk.Value;
692         Вызывает td.SortedAccessUnitFIFO.Empty()
693         Вызывает td.AccessUnitFIFO.Empty()
698 Иначе
701   Записывает в Request->FailedClusterFileOffset значение ClusterParser->GetClusterPosition()
702   Вызывает check(Request->FailedClusterFileOffset > 0)
703   Объявляет — int64 FailedBlockOffset = ClusterParser->GetClusterBlockPosition();
705   Записывает в Request->FailedClusterDataOffset значение FailedBlockOffset < Request->FailedClusterDataOffset ? Request->FailedClusterDataOffset : FailedBlockOffset
709 Записывает в ds.FailureReason значение Request->ConnectionInfo.StatusInfo.ErrorDetail.GetMessage()
710 Если (bIsParserError)
712   Записывает в ds.FailureReason значение ClusterParser->GetLastError().GetMessage()
714 Записывает в ds.bWasSuccessful значение !bHasErrored
715 Записывает в ds.URL.URL значение Request->ConnectionInfo.EffectiveURL
716 Записывает в ds.HTTPStatusCode значение Request->ConnectionInfo.StatusInfo.HTTPStatus
717 Записывает в ds.DurationDownloaded значение DurationRead
718 Записывает в ds.DurationDelivered значение DurationDelivered
719 Записывает в ds.TimeToFirstByte значение Request->ConnectionInfo.TimeUntilFirstByte
720 Записывает в ds.TimeToDownload значение (Request->ConnectionInfo.RequestEndTime - Request->ConnectionInfo.RequestStartTime).GetAsSeconds()
721 Записывает в ds.ByteSize значение Request->ConnectionInfo.ContentLength
722 Записывает в ds.NumBytesDownloaded значение Request->ConnectionInfo.BytesReadSoFar
723 Записывает в ds.bIsCachedResponse значение Request->ConnectionInfo.bIsCachedResponse
726 Вызывает CurrentRequest.Reset()
727 Вызывает PlayerSessionServices->GetStreamSelector()->ReportDownloadEnd(ds)
728 Вызывает Parameters.EventListener->OnFragmentClose(Request)
```

<a id="sym-447198"></a>

## Electra::FStreamReaderMKV::HandleRequest::__anone6daf4350102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 402 · function

```
FSelectedTrackData & Electra::FStreamReaderMKV::HandleRequest::__anone6daf4350102(const IParserMKV::IClusterParser::IAction* InAction, TMap<uint64, FSelectedTrackData>& ActiveTrks)
```

Лямбда AST · строки 402–441

```
401 Захват лямбды — [&SelectedTrackMap, &PlaybackSequenceID]
403 Объявляет — const FPlaylistTrackMetadata* SelectedTrackMetadata = SelectedTrackMap.Find(InAction->GetTrackID());
405 Объявляет — FSelectedTrackData& st = ActiveTrks.FindOrAdd(InAction->GetTrackID());
406 Если (SelectedTrackMetadata)
408   Если (!st.CSD.IsValid())
410     Объявляет — TSharedPtrTS<FAccessUnit::CodecData> CSD(new FAccessUnit::CodecData);
411     Записывает в CSD->ParsedInfo значение SelectedTrackMetadata->CodecInfo
412     Записывает в CSD->CodecSpecificData значение SelectedTrackMetadata->CodecInfo.GetCodecSpecificData()
413     Объявляет — FVariantValue dcr = SelectedTrackMetadata->CodecInfo.GetExtras().GetValue(StreamCodecInformationOptions::DecoderConfigurationRecord);
414     Если (dcr.IsValid() && dcr.IsType(FVariantValue::EDataType::TypeU8Array))
416       Записывает в CSD->RawCSD значение dcr.GetArray()
418     Записывает в st.CSD значение MoveTemp(CSD)
420   Если (!st.BufferSourceInfo.IsValid())
422     Объявляет — auto meta = MakeShared<FBufferSourceInfo, ESPMode::ThreadSafe>();
423     Записывает в st.StreamType значение SelectedTrackMetadata->Type
424     Записывает в st.Bitrate значение SelectedTrackMetadata->Bitrate
425     Если (st.CSD.IsValid())
427       Вызывает st.CSD->ParsedInfo.SetBitrate(st.Bitrate)
429     Записывает в meta->Kind значение SelectedTrackMetadata->Kind
430     Записывает в meta->LanguageTag значение SelectedTrackMetadata->LanguageTag
431     Записывает в meta->Codec значение st.CSD.IsValid() ? st.CSD->ParsedInfo.GetCodecName() : FString()
432     Записывает в meta->PeriodID значение SelectedTrackMetadata->PeriodID
433     Записывает в meta->PeriodAdaptationSetID значение SelectedTrackMetadata->PeriodID + TEXT(".") + SelectedTrackMetadata->AdaptationSetID
434     Записывает в meta->HardIndex значение SelectedTrackMetadata->Index
435     Записывает в meta->PlaybackSequenceID значение PlaybackSequenceID
436     Записывает в st.BufferSourceInfo значение MoveTemp(meta)
439 Записывает в st.bNeedToRecalculateDurations значение st.StreamType == EStreamType::Video
440 Возвращает st
```

<a id="sym-447199"></a>

## Electra::FStreamReaderMKV::HandleRequest::__anone6daf4350202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 450 · function

```
void * Electra::FStreamReaderMKV::HandleRequest::__anone6daf4350202(int64 NumToRead)
```

Лямбда AST · строки 450–466

```
449 Захват лямбды — [this, &AccessUnit]
451 Если (!AccessUnit)
453   Записывает в AccessUnit значение FAccessUnit::Create(Parameters.MemoryProvider)
454   Записывает в AccessUnit->AUSize значение NumToRead
455   Записывает в AccessUnit->AUData значение AccessUnit->AllocatePayloadBuffer(AccessUnit->AUSize)
456   Возвращает AccessUnit->AUData
458 Иначе
460   Объявляет — void* NewBuffer = AccessUnit->AllocatePayloadBuffer(AccessUnit->AUSize + NumToRead);
461   Вызывает FMemory::Memcpy(NewBuffer, AccessUnit->AUData, AccessUnit->AUSize)
462   Объявляет — void* ReadTo = AdvancePointer(NewBuffer, AccessUnit->AUSize);
463   Вызывает AccessUnit->AdoptNewPayloadBuffer(NewBuffer, AccessUnit->AUSize + NumToRead)
464   Возвращает ReadTo
```

<a id="sym-447200"></a>

## Electra::FStreamReaderMKV::HandleRequest::__anone6daf4350302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 531 · function

```
void Electra::FStreamReaderMKV::HandleRequest::__anone6daf4350302(const FName& InName, const TArray<uint8>& InData)
```

Лямбда AST · строки 531–537

```
530 Захват лямбды — [&]
532 Если (!AccessUnit->DynamicSidebandData.IsValid())
534   Записывает в AccessUnit->DynamicSidebandData значение MakeUnique<TMap<FName, TArray<uint8>>>()
536 Вызывает AccessUnit->DynamicSidebandData->Emplace(InName, InData)
```

<a id="sym-447201"></a>

## Electra::FStreamReaderMKV::HandleRequest::__anone6daf4350402

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 585 · function

```
Electra::FStreamReaderMKV::HandleRequest::__anone6daf4350402(const FSelectedTrackData::FSample& a, const FSelectedTrackData::FSample& b)
```

Лямбда AST · строки 585–585

```
585 Захват лямбды — []
585 Возвращает a.PTS < b.PTS
```

<a id="sym-447202"></a>

## Electra::FStreamReaderMKV::EmitSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 731 · function

```
FStreamReaderMKV::EEmitResult Electra::FStreamReaderMKV::EmitSamples(EEmitType InEmitType,const TSharedPtrTS<FStreamSegmentRequestMKV> & InRequest)
```

AST · строки 731–888

```
733 Объявляет — EEmitResult Result = EEmitResult::SentNothing;
735 Объявляет — bool bAllSentOff = false;
736 Цикл с условием — while(!bAllSentOff && !bTerminate && !HasReadBeenAborted())
738   Записывает в bAllSentOff значение true
739   Перебор — for(auto &ActiveTrk : ActiveTrackMap)
741     Объявляет — FSelectedTrackData& td = ActiveTrk.Value;
743     Если (td.bReadPastLastPTS)
745       Вызывает td.AccessUnitFIFO.Empty()
746       Вызывает td.SortedAccessUnitFIFO.Empty()
749     Цикл с условием — while(td.AccessUnitFIFO.Num() && !HasReadBeenAborted())
751       Если (td.bNeedToRecalculateDurations)
755         Объявляет — int32 NumToCheck = !td.bGotAllSamples ? 10 : td.AccessUnitFIFO.Num();
756         Если (td.AccessUnitFIFO.Num() < NumToCheck)
758           Выходит из ближайшего цикла или switch — break;
761         Цикл — for(int32 i=0; i<td.SortedAccessUnitFIFO.Num(); ++i)
763           Если (td.SortedAccessUnitFIFO[i].PTS == td.AccessUnitFIFO[0].PTS)
765             Если (i < td.SortedAccessUnitFIFO.Num()-1)
767               Записывает в td.AccessUnitFIFO[0].AU->Duration значение td.SortedAccessUnitFIFO[i+1].PTS - td.SortedAccessUnitFIFO[i].PTS
769             Иначе
769               Если (InEmitType == EEmitType::KnownDurationOnly)
771                 Записывает в td.bReachedEndOfKnownDuration значение true
772                 Выходит из ближайшего цикла или switch — break;
774             Вызывает td.SortedAccessUnitFIFO[i].Release()
775             Выходит из ближайшего цикла или switch — break;
779         Цикл — for(int32 i=0; i<td.SortedAccessUnitFIFO.Num(); ++i)
781           Если (td.SortedAccessUnitFIFO[i].AU)
783             Если (i)
785               Вызывает td.SortedAccessUnitFIFO.RemoveAt(0, i)
787             Выходит из ближайшего цикла или switch — break;
794       Если (td.bReachedEndOfKnownDuration)
796         Выходит из ближайшего цикла или switch — break;
799       Объявляет — FAccessUnit* pNext = td.AccessUnitFIFO[0].AU;
801       Если (pNext->PTS >= pNext->LatestPTS)
811         Объявляет — FTimeValue HighestPTSBelow(-1.0);
812         Объявляет — int32 LastIndex = 0;
813         Цикл — for(int32 i=1; i<td.AccessUnitFIFO.Num(); ++i)
815           Если (td.AccessUnitFIFO[i].PTS < pNext->LatestPTS)
817             Если (td.AccessUnitFIFO[i].PTS > HighestPTSBelow)
819               Записывает в HighestPTSBelow значение td.AccessUnitFIFO[i].PTS
820               Записывает в LastIndex значение i
824         Записывает в td.AccessUnitFIFO[LastIndex].AU->bIsLastInPeriod значение true
827       Если (Parameters.EventListener->OnFragmentAccessUnitReceived(pNext))
829         Обновляет td.DurationSuccessfullyDelivered операцией += с pNext->Duration
830         Записывает в td.AccessUnitFIFO[0].AU значение nullptr
831         Вызывает td.AccessUnitFIFO.RemoveAt(0)
832         Записывает в Result значение Result == EEmitResult::SentNothing ? EEmitResult::Sent : Result
833         Если (pNext->bIsLastInPeriod)
835           Записывает в td.bReadPastLastPTS значение true
836           Выходит из ближайшего цикла или switch — break;
839       Иначе
841         Выходит из ближайшего цикла или switch — break;
845       Если (InEmitType == EEmitType::One)
847         Выходит из ближайшего цикла или switch — break;
850     Если (td.AccessUnitFIFO.Num() && !td.bReachedEndOfKnownDuration)
852       Записывает в bAllSentOff значение false
856   Если (!bAllSentOff && InEmitType != EEmitType::One)
858     Вызывает FMediaRunnable::SleepMilliseconds(100)
860   Иначе
862     Выходит из ближайшего цикла или switch — break;
867 Объявляет — bool bAllAtEOS = !!ActiveTrackMap.Num();
868 Перебор — for(auto &ActiveTrk : ActiveTrackMap)
870   Объявляет — FSelectedTrackData& td = ActiveTrk.Value;
871   Записывает в bAllAtEOS значение !td.bReadPastLastPTS ? false : bAllAtEOS
873 Записывает в Result значение bAllAtEOS ? EEmitResult::AllReachedEOS : Result
877 Если (!bTerminate && !HasReadBeenAborted() && InEmitType == EEmitType::AllRemaining)
879   Перебор — for(auto &ActiveTrk : ActiveTrackMap)
881     Объявляет — FSelectedTrackData& td = ActiveTrk.Value;
882     Вызывает check(td.AccessUnitFIFO.IsEmpty())
883     Вызывает check(td.SortedAccessUnitFIFO.FindByPredicate([](const FSelectedTrackData::FSample& e){return e.AU != nullptr;}) == nullptr)
884     Вызывает td.SortedAccessUnitFIFO.Empty()
887 Возвращает Result
```

<a id="sym-447203"></a>

## Electra::FStreamReaderMKV::EmitSamples::__anone6daf4350502

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 883 · function

```
Electra::FStreamReaderMKV::EmitSamples::__anone6daf4350502(const FSelectedTrackData::FSample& e)
```

Лямбда AST · строки 883–883

```
883 Захват лямбды — []
883 Возвращает e.AU != nullptr
```

<a id="sym-447204"></a>

## Electra::FStreamReaderMKV::WorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 891 · function

```
void Electra::FStreamReaderMKV::WorkerThread()
```

AST · строки 891–907

```
893 Вызывает LLM_SCOPE(ELLMTag::ElectraPlayer)
894 Цикл с условием — while(!bTerminate)
896   Вызывает WorkSignal.WaitAndReset()
897   Если (bTerminate)
899     Выходит из ближайшего цикла или switch — break;
901   Объявляет — TSharedPtrTS<FStreamSegmentRequestMKV> Request = CurrentRequest;
902   Если (Request.IsValid())
904     Вызывает HandleRequest()
```

<a id="sym-447205"></a>

## Electra::FStreamReaderMKV::FReadBuffer::ReadTo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 910 · function

```
int32 Electra::FStreamReaderMKV::FReadBuffer::ReadTo(void * IntoBuffer,int64 NumBytesToRead)
```

Границы Ctags · строки 910–946

```
912 Объявляет — FWaitableBuffer& SourceBuffer = *ReceiveBuffer;
914 Цикл с условием — while(1)
916   Если (!SourceBuffer.WaitUntilSizeAvailable(CurrentOffset + NumBytesToRead, 1000 * 100))
918     Если (bHasErrored || SourceBuffer.WasAborted() || bAbort)
920       Возвращает -1
923   Иначе
925     Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_MKV_StreamReader)
926     Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, MKV_StreamReader)
927     Вызывает SourceBuffer.Lock()
928     Если (SourceBuffer.Num() >= CurrentOffset + NumBytesToRead)
930       Если (IntoBuffer)
932         Вызывает FMemory::Memcpy(IntoBuffer, SourceBuffer.GetLinearReadData() + CurrentOffset, NumBytesToRead)
934       Вызывает SourceBuffer.Unlock()
935       Обновляет CurrentOffset операцией += с NumBytesToRead
936       Возвращает NumBytesToRead
938     Иначе
941       Вызывает SourceBuffer.Unlock()
942       Возвращает bHasErrored ? -1 : 0
```

<a id="sym-447206"></a>

## Electra::FStreamReaderMKV::ReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 949 · function

```
int64 Electra::FStreamReaderMKV::ReadData(void * InDestinationBuffer,int64 InNumBytesToRead,int64 InFromOffset)
```

AST · строки 949–964

```
951 Вызывает check(InFromOffset == GetCurrentOffset())
952 Если (InFromOffset != GetCurrentOffset())
954   Возвращает -1
956 Объявляет — int64 nb = ReadBuffer.ReadTo(InDestinationBuffer, InNumBytesToRead);
959 Если (nb == 0 && HTTPRequest.IsValid() && HTTPRequest->ConnectionInfo.StatusInfo.ErrorCode)
961   Записывает в nb значение -1
963 Возвращает nb
```

<a id="sym-447207"></a>

## Electra::FStreamReaderMKV::GetCurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 966 · function

```
int64 Electra::FStreamReaderMKV::GetCurrentOffset() const
```

AST · строки 966–969

```
968 Возвращает ReadBuffer.GetStartOffset() + ReadBuffer.GetCurrentOffset()
```

<a id="sym-447208"></a>

## Electra::FStreamReaderMKV::GetTotalSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 971 · function

```
int64 Electra::FStreamReaderMKV::GetTotalSize() const
```

Возвращает результат ReadBuffer.GetTotalSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 971–974

```
973 Возвращает ReadBuffer.GetTotalSize()
```

<a id="sym-447209"></a>

## Electra::FStreamReaderMKV::HasReadBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 976 · function

```
bool Electra::FStreamReaderMKV::HasReadBeenAborted() const
```

Возвращает результат HasBeenAborted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 976–979

```
978 Возвращает HasBeenAborted()
```

<a id="sym-447210"></a>

## Electra::FStreamReaderMKV::HasReachedEOF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.cpp, строка 981 · function

```
bool Electra::FStreamReaderMKV::HasReachedEOF() const
```

AST · строки 981–985

```
983 Вызывает check(!"this should not be called")
984 Возвращает false
```

<a id="sym-447211"></a>

## Electra::FStreamSegmentRequestMKV::FStreamSegmentRequestMKV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 23 · prototype

```
Electra::FStreamSegmentRequestMKV::FStreamSegmentRequestMKV()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-447212"></a>

## Electra::FStreamSegmentRequestMKV::~FStreamSegmentRequestMKV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 24 · prototype

```
Electra::FStreamSegmentRequestMKV::~FStreamSegmentRequestMKV()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-447213"></a>

## Electra::FStreamSegmentRequestMKV::SetPlaybackSequenceID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 26 · prototype

```
void Electra::FStreamSegmentRequestMKV::SetPlaybackSequenceID(uint32 InPlaybackSequenceID)
```

[Разбор связанной реализации](symbols-0448.md#sym-447172)

<a id="sym-447214"></a>

## Electra::FStreamSegmentRequestMKV::GetPlaybackSequenceID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 27 · prototype

```
uint32 Electra::FStreamSegmentRequestMKV::GetPlaybackSequenceID() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447173)

<a id="sym-447215"></a>

## Electra::FStreamSegmentRequestMKV::SetExecutionDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 29 · prototype

```
void Electra::FStreamSegmentRequestMKV::SetExecutionDelay(const FTimeValue & UTCNow,const FTimeValue & ExecutionDelay)
```

[Разбор связанной реализации](symbols-0448.md#sym-447175)

<a id="sym-447216"></a>

## Electra::FStreamSegmentRequestMKV::GetExecuteAtUTCTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 30 · prototype

```
FTimeValue Electra::FStreamSegmentRequestMKV::GetExecuteAtUTCTime() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447176)

<a id="sym-447217"></a>

## Electra::FStreamSegmentRequestMKV::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 32 · prototype

```
EStreamType Electra::FStreamSegmentRequestMKV::GetType() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447174)

<a id="sym-447218"></a>

## Electra::FStreamSegmentRequestMKV::GetDependentStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 34 · prototype

```
void Electra::FStreamSegmentRequestMKV::GetDependentStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutDependentStreams) const
```

[Разбор связанной реализации](symbols-0448.md#sym-447177)

<a id="sym-447219"></a>

## Electra::FStreamSegmentRequestMKV::GetRequestedStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 35 · prototype

```
void Electra::FStreamSegmentRequestMKV::GetRequestedStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutRequestedStreams)
```

[Разбор связанной реализации](symbols-0448.md#sym-447178)

<a id="sym-447220"></a>

## Electra::FStreamSegmentRequestMKV::GetEndedStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 36 · prototype

```
void Electra::FStreamSegmentRequestMKV::GetEndedStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutAlreadyEndedStreams)
```

[Разбор связанной реализации](symbols-0448.md#sym-447179)

<a id="sym-447221"></a>

## Electra::FStreamSegmentRequestMKV::GetFirstPTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 38 · prototype

```
FTimeValue Electra::FStreamSegmentRequestMKV::GetFirstPTS() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447180)

<a id="sym-447222"></a>

## Electra::FStreamSegmentRequestMKV::GetTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 39 · prototype

```
FTimeRange Electra::FStreamSegmentRequestMKV::GetTimeRange() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447181)

<a id="sym-447223"></a>

## Electra::FStreamSegmentRequestMKV::GetQualityIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 41 · prototype

```
int32 Electra::FStreamSegmentRequestMKV::GetQualityIndex() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447182)

<a id="sym-447224"></a>

## Electra::FStreamSegmentRequestMKV::GetBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 42 · prototype

```
int32 Electra::FStreamSegmentRequestMKV::GetBitrate() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447183)

<a id="sym-447225"></a>

## Electra::FStreamSegmentRequestMKV::GetDownloadStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 44 · prototype

```
void Electra::FStreamSegmentRequestMKV::GetDownloadStats(Metrics::FSegmentDownloadStats & OutStats) const
```

[Разбор связанной реализации](symbols-0448.md#sym-447184)

<a id="sym-447226"></a>

## Electra::FStreamSegmentRequestMKV::GetStartupDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 45 · function

```
bool Electra::FStreamSegmentRequestMKV::GetStartupDelay(FTimeValue & OutStartTime,FTimeValue & OutTimeIntoSegment,FTimeValue & OutSegmentDuration) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–46

```
46 Возвращает false
```

<a id="sym-447227"></a>

## Electra::FStreamReaderMKV::FStreamReaderMKV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 107 · prototype

```
Electra::FStreamReaderMKV::FStreamReaderMKV()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-447228"></a>

## Electra::FStreamReaderMKV::~FStreamReaderMKV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 108 · prototype

```
Electra::FStreamReaderMKV::~FStreamReaderMKV()
```

[Разбор связанной реализации](symbols-0448.md#sym-447185)

<a id="sym-447229"></a>

## Electra::FStreamReaderMKV::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 109 · prototype

```
UEMediaError Electra::FStreamReaderMKV::Create(IPlayerSessionServices * PlayerSessionService,const CreateParam & createParam)
```

[Разбор связанной реализации](symbols-0448.md#sym-447186)

<a id="sym-447230"></a>

## Electra::FStreamReaderMKV::LoadsMultiplexedTracksSequentially

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 110 · prototype

```
bool Electra::FStreamReaderMKV::LoadsMultiplexedTracksSequentially()
```

[Разбор связанной реализации](symbols-0448.md#sym-447187)

<a id="sym-447231"></a>

## Electra::FStreamReaderMKV::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 111 · prototype

```
void Electra::FStreamReaderMKV::Close()
```

[Разбор связанной реализации](symbols-0448.md#sym-447188)

<a id="sym-447232"></a>

## Electra::FStreamReaderMKV::AddRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 112 · prototype

```
EAddResult Electra::FStreamReaderMKV::AddRequest(uint32 CurrentPlaybackSequenceID,TSharedPtrTS<IStreamSegment> Request)
```

[Разбор связанной реализации](symbols-0448.md#sym-447189)

<a id="sym-447233"></a>

## Electra::FStreamReaderMKV::CancelRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 113 · prototype

```
void Electra::FStreamReaderMKV::CancelRequest(EStreamType StreamType,bool bSilent)
```

[Разбор связанной реализации](symbols-0448.md#sym-447190)

<a id="sym-447234"></a>

## Electra::FStreamReaderMKV::CancelRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 114 · prototype

```
void Electra::FStreamReaderMKV::CancelRequests()
```

[Разбор связанной реализации](symbols-0448.md#sym-447191)

<a id="sym-447235"></a>

## Electra::FStreamReaderMKV::ReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 117 · prototype

```
int64 Electra::FStreamReaderMKV::ReadData(void * InDestinationBuffer,int64 InNumBytesToRead,int64 InFromOffset)
```

[Разбор связанной реализации](symbols-0448.md#sym-447206)

Комментарий исходника

```
Methods from IGenericDataReader
```

<a id="sym-447236"></a>

## Electra::FStreamReaderMKV::GetCurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 118 · prototype

```
int64 Electra::FStreamReaderMKV::GetCurrentOffset() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447207)

<a id="sym-447237"></a>

## Electra::FStreamReaderMKV::GetTotalSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 119 · prototype

```
int64 Electra::FStreamReaderMKV::GetTotalSize() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447208)

<a id="sym-447238"></a>

## Electra::FStreamReaderMKV::HasReadBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 120 · prototype

```
bool Electra::FStreamReaderMKV::HasReadBeenAborted() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447209)

<a id="sym-447239"></a>

## Electra::FStreamReaderMKV::HasReachedEOF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 121 · prototype

```
bool Electra::FStreamReaderMKV::HasReachedEOF() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447210)

<a id="sym-447240"></a>

## Electra::FStreamReaderMKV::WorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 124 · prototype

```
void Electra::FStreamReaderMKV::WorkerThread()
```

[Разбор связанной реализации](symbols-0448.md#sym-447204)

<a id="sym-447241"></a>

## Electra::FStreamReaderMKV::HTTPProgressCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 125 · prototype

```
int32 Electra::FStreamReaderMKV::HTTPProgressCallback(const IElectraHttpManager::FRequest * InRequest)
```

[Разбор связанной реализации](symbols-0448.md#sym-447194)

<a id="sym-447242"></a>

## Electra::FStreamReaderMKV::HTTPCompletionCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 126 · prototype

```
void Electra::FStreamReaderMKV::HTTPCompletionCallback(const IElectraHttpManager::FRequest * InRequest)
```

[Разбор связанной реализации](symbols-0448.md#sym-447195)

<a id="sym-447243"></a>

## Electra::FStreamReaderMKV::HTTPUpdateStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 127 · prototype

```
void Electra::FStreamReaderMKV::HTTPUpdateStats(const FTimeValue & CurrentTime,const IElectraHttpManager::FRequest * Request)
```

[Разбор связанной реализации](symbols-0448.md#sym-447196)

<a id="sym-447244"></a>

## Electra::FStreamReaderMKV::HandleRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 128 · prototype

```
void Electra::FStreamReaderMKV::HandleRequest()
```

[Разбор связанной реализации](symbols-0448.md#sym-447197)

<a id="sym-447245"></a>

## Electra::FStreamReaderMKV::EmitSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 142 · prototype

```
EEmitResult Electra::FStreamReaderMKV::EmitSamples(EEmitType InEmitType,const TSharedPtrTS<FStreamSegmentRequestMKV> & InRequest)
```

[Разбор связанной реализации](symbols-0448.md#sym-447202)

<a id="sym-447246"></a>

## Electra::FStreamReaderMKV::HasBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 144 · prototype

```
bool Electra::FStreamReaderMKV::HasBeenAborted() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447192)

<a id="sym-447247"></a>

## Electra::FStreamReaderMKV::HasErrored

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 145 · prototype

```
bool Electra::FStreamReaderMKV::HasErrored() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447193)

<a id="sym-447248"></a>

## Electra::FStreamReaderMKV::FReadBuffer::FReadBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 149 · function

```
Electra::FStreamReaderMKV::FReadBuffer::FReadBuffer()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает Reset()
```

<a id="sym-447249"></a>

## Electra::FStreamReaderMKV::FReadBuffer::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 153 · function

```
void Electra::FStreamReaderMKV::FReadBuffer::Reset()
```

AST · строки 153–161

```
155 Вызывает ReceiveBuffer.Reset()
156 Записывает в StartOffset значение 0
157 Записывает в EndOffset значение 0
158 Записывает в CurrentOffset значение 0
159 Записывает в bAbort значение false
160 Записывает в bHasErrored значение false
```

<a id="sym-447250"></a>

## Electra::FStreamReaderMKV::FReadBuffer::SetStartOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 162 · function

```
void Electra::FStreamReaderMKV::FReadBuffer::SetStartOffset(int64 InPos)
```

Выполняет присваивание StartOffset из InPos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 162–165

```
164 Записывает в StartOffset значение InPos
```

<a id="sym-447251"></a>

## Electra::FStreamReaderMKV::FReadBuffer::GetStartOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 166 · function

```
int64 Electra::FStreamReaderMKV::FReadBuffer::GetStartOffset() const
```

AST · строки 166–169

```
168 Возвращает StartOffset
```

<a id="sym-447252"></a>

## Electra::FStreamReaderMKV::FReadBuffer::SetEndOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 170 · function

```
void Electra::FStreamReaderMKV::FReadBuffer::SetEndOffset(int64 InPos)
```

Выполняет присваивание EndOffset из InPos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–173

```
172 Записывает в EndOffset значение InPos
```

<a id="sym-447253"></a>

## Electra::FStreamReaderMKV::FReadBuffer::SetCurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 174 · function

```
void Electra::FStreamReaderMKV::FReadBuffer::SetCurrentOffset(int64 InPos)
```

Выполняет присваивание CurrentOffset из InPos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–177

```
176 Записывает в CurrentOffset значение InPos
```

<a id="sym-447254"></a>

## Electra::FStreamReaderMKV::FReadBuffer::GetCurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 178 · function

```
int64 Electra::FStreamReaderMKV::FReadBuffer::GetCurrentOffset() const
```

AST · строки 178–181

```
180 Возвращает CurrentOffset
```

<a id="sym-447255"></a>

## Electra::FStreamReaderMKV::FReadBuffer::GetTotalSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 182 · function

```
int64 Electra::FStreamReaderMKV::FReadBuffer::GetTotalSize() const
```

AST · строки 182–185

```
184 Возвращает EndOffset + 1 - StartOffset
```

<a id="sym-447256"></a>

## Electra::FStreamReaderMKV::FReadBuffer::Abort

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 186 · function

```
void Electra::FStreamReaderMKV::FReadBuffer::Abort()
```

AST · строки 186–194

```
188 Записывает в bAbort значение true
189 Объявляет — TSharedPtrTS<FWaitableBuffer> Buffer = ReceiveBuffer;
190 Если (Buffer.IsValid())
192   Вызывает Buffer->Abort()
```

<a id="sym-447257"></a>

## Electra::FStreamReaderMKV::FReadBuffer::SetHasErrored

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 195 · function

```
void Electra::FStreamReaderMKV::FReadBuffer::SetHasErrored()
```

Выполняет присваивание bHasErrored из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 195–198

```
197 Записывает в bHasErrored значение true
```

<a id="sym-447258"></a>

## Electra::FStreamReaderMKV::FReadBuffer::ReadTo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 199 · prototype

```
int32 Electra::FStreamReaderMKV::FReadBuffer::ReadTo(void * ToBuffer,int64 NumBytes)
```

[Разбор связанной реализации](symbols-0448.md#sym-447205)

<a id="sym-447259"></a>

## Electra::FStreamReaderMKV::FSelectedTrackData::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 210 · function

```
void Electra::FStreamReaderMKV::FSelectedTrackData::Clear()
```

AST · строки 210–219

```
212 Вызывает BufferSourceInfo.Reset()
213 Вызывает DurationSuccessfullyRead.SetToZero()
214 Вызывает DurationSuccessfullyDelivered.SetToZero()
215 Записывает в bIsFirstInSequence значение true
216 Записывает в bReadPastLastPTS значение false
217 Записывает в bGotAllSamples значение false
218 Записывает в bReachedEndOfKnownDuration значение false
```

<a id="sym-447260"></a>

## Electra::FStreamReaderMKV::FSelectedTrackData::FSample::FSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 225 · function

```
Electra::FStreamReaderMKV::FSelectedTrackData::FSample::FSample(FAccessUnit * InAU)
```

AST · строки 225–225

```
225 Инициализирует — : PTS(InAU->PTS), AU(InAU)
225 Вызывает InAU->AddRef()
```

<a id="sym-447261"></a>

## Electra::FStreamReaderMKV::FSelectedTrackData::FSample::FSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 226 · function

```
Electra::FStreamReaderMKV::FSelectedTrackData::FSample::FSample(const FSample & rhs)
```

AST · строки 226–233

```
228 Записывает в PTS значение rhs.PTS
229 Если ((AU = rhs.AU) != nullptr)
231   Вызывает AU->AddRef()
```

<a id="sym-447262"></a>

## Electra::FStreamReaderMKV::FSelectedTrackData::FSample::Release

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 234 · function

```
void Electra::FStreamReaderMKV::FSelectedTrackData::FSample::Release()
```

AST · строки 234–238

```
236 Вызывает FAccessUnit::Release(AU)
237 Записывает в AU значение nullptr
```

<a id="sym-447263"></a>

## Electra::FStreamReaderMKV::FSelectedTrackData::FSample::~FSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mkv/StreamReaderMKV.h, строка 239 · function

```
Electra::FStreamReaderMKV::FSelectedTrackData::FSample::~FSample()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 239–242

```
241 Вызывает Release()
```

<a id="sym-447264"></a>

## Electra::FManifestMP4Internal::FManifestMP4Internal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 39 · function

```
Electra::FManifestMP4Internal::FManifestMP4Internal(IPlayerSessionServices * InPlayerSessionServices)
```

AST · строки 39–42

```
40 Инициализирует — : PlayerSessionServices(InPlayerSessionServices)
41 Пустое тело функции.
```

<a id="sym-447265"></a>

## Electra::FManifestMP4Internal::~FManifestMP4Internal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 49 · function

```
Electra::FManifestMP4Internal::~FManifestMP4Internal()
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-447266"></a>

## Electra::FManifestMP4Internal::Build

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 64 · function

```
FErrorDetail Electra::FManifestMP4Internal::Build(TSharedPtrTS<IParserISO14496_12> MP4Parser,const FString & URL,const HTTP::FConnectionInfo &)
```

AST · строки 64–72

```
66 Записывает в MediaAsset значение MakeSharedTS<FTimelineAssetMP4>()
67 Объявляет — FErrorDetail Result = MediaAsset->Build(PlayerSessionServices, MP4Parser, URL);
68 Объявляет — FTimeRange PlaybackRange = GetPlaybackRange(IManifest::EPlaybackRangeType::TemporaryPlaystartRange);
69 Записывает в DefaultStartTime значение PlaybackRange.Start
70 Записывает в DefaultEndTime значение PlaybackRange.End
71 Возвращает Result
```

<a id="sym-447267"></a>

## Electra::FManifestMP4Internal::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 82 · function

```
void Electra::FManifestMP4Internal::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

AST · строки 82–88

```
84 Если (PlayerSessionServices)
86   Вызывает PlayerSessionServices->PostLog(Facility::EFacility::MP4Playlist, Level, Message)
```

<a id="sym-447268"></a>

## Electra::FManifestMP4Internal::GetMediaFormatType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 92 · function

```
EMediaFormatType Electra::FManifestMP4Internal::GetMediaFormatType() const
```

AST · строки 92–95

```
94 Возвращает EMediaFormatType::ISOBMFF
```

<a id="sym-447269"></a>

## Electra::FManifestMP4Internal::ReloadsPlaylistPeriodically

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 97 · function

```
bool Electra::FManifestMP4Internal::ReloadsPlaylistPeriodically() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–100

```
99 Возвращает false
```

<a id="sym-447270"></a>

## Electra::FManifestMP4Internal::SupportsMultipleTracksPerKind

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 102 · function

```
bool Electra::FManifestMP4Internal::SupportsMultipleTracksPerKind() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 102–105

```
104 Возвращает true
```

<a id="sym-447271"></a>

## Electra::FManifestMP4Internal::OrderOfTracksCanChangeDynamically

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 107 · function

```
bool Electra::FManifestMP4Internal::OrderOfTracksCanChangeDynamically() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 107–110

```
109 Возвращает false
```

<a id="sym-447272"></a>

## Electra::FManifestMP4Internal::GetPresentationType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 119 · function

```
IManifest::EType Electra::FManifestMP4Internal::GetPresentationType() const
```

AST · строки 119–122

```
121 Возвращает IManifest::EType::OnDemand
```

<a id="sym-447273"></a>

## Electra::FManifestMP4Internal::GetTrackMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 132 · function

```
void Electra::FManifestMP4Internal::GetTrackMetadata(TArray<FTrackMetadata> & OutMetadata,EStreamType StreamType) const
```

AST · строки 132–138

```
134 Если (MediaAsset.IsValid())
136   Вызывает MediaAsset->GetMetaData(OutMetadata, StreamType)
```

<a id="sym-447274"></a>

## Electra::FManifestMP4Internal::UpdateRunningMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 140 · function

```
void Electra::FManifestMP4Internal::UpdateRunningMetaData(TSharedPtrTS<FMetadataParser> InUpdatedMetaData)
```

AST · строки 140–143

```
141 Пустое тело функции.
```

<a id="sym-447275"></a>

## Electra::FManifestMP4Internal::GetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 155 · function

```
FTimeRange Electra::FManifestMP4Internal::GetPlaybackRange(EPlaybackRangeType InRangeType) const
```

AST · строки 155–194

```
157 Объявляет — FTimeRange FromTo;
160 Объявляет — FString Time;
161 Перебор — for(auto& Fragment : URLFragmentComponents)
163   Если ((InRangeType == IManifest::EPlaybackRangeType::TemporaryPlaystartRange && Fragment.Name.Equals(TEXT("t"))) || (InRangeType == IManifest::EPlaybackRangeType::LockedPlaybackRange && Fragment.Name.Equals(TEXT("r"))))
166     Записывает в Time значение Fragment.Value
169 Если (!Time.IsEmpty())
171   Объявляет — FTimeRange TotalRange = GetTotalTimeRange();
172   Объявляет — TArray<FString> TimeRange;
173   Объявляет — const TCHAR* const TimeDelimiter = TEXT(",");
174   Вызывает Time.ParseIntoArray(TimeRange, TimeDelimiter, false)
175   Если (TimeRange.Num() && !TimeRange[0].IsEmpty())
177     Вызывает RFC2326::ParseNPTTime(FromTo.Start, TimeRange[0])
179   Если (TimeRange.Num() > 1 && !TimeRange[1].IsEmpty())
181     Вызывает RFC2326::ParseNPTTime(FromTo.End, TimeRange[1])
184   Если (FromTo.Start.IsValid() && TotalRange.Start.IsValid() && FromTo.Start < TotalRange.Start)
186     Записывает в FromTo.Start значение TotalRange.Start
188   Если (FromTo.End.IsValid() && TotalRange.End.IsValid() && FromTo.End > TotalRange.End)
190     Записывает в FromTo.End значение TotalRange.End
193 Возвращает FromTo
```

<a id="sym-447276"></a>

## Electra::FManifestMP4Internal::GetMinBufferTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 204 · function

```
FTimeValue Electra::FManifestMP4Internal::GetMinBufferTime() const
```

AST · строки 204–208

```
207 Возвращает FTimeValue().SetFromSeconds(1.0)
```

<a id="sym-447277"></a>

## Electra::FManifestMP4Internal::GetProducerReferenceTimeInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 210 · function

```
TSharedPtrTS<IProducerReferenceTimeInfo> Electra::FManifestMP4Internal::GetProducerReferenceTimeInfo(int64 ID) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 210–213

```
212 Возвращает nullptr
```

<a id="sym-447278"></a>

## Electra::FManifestMP4Internal::GetPossiblePlaybackRates

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 215 · function

```
TRangeSet<double> Electra::FManifestMP4Internal::GetPossiblePlaybackRates(EPlayRateType InForType) const
```

AST · строки 215–222

```
217 Объявляет — TRangeSet<double> Ranges;
219 Вызывает Ranges.Add(TRange<double>::Inclusive(0.5, 4.0))
220 Вызывает Ranges.Add(TRange<double>{0.0})
221 Возвращает Ranges
```

<a id="sym-447279"></a>

## Electra::FManifestMP4Internal::UpdateDynamicRefetchCounter

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 225 · function

```
void Electra::FManifestMP4Internal::UpdateDynamicRefetchCounter()
```

AST · строки 225–228

```
226 Пустое тело функции.
```

<a id="sym-447280"></a>

## Electra::FManifestMP4Internal::TriggerClockSync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 230 · function

```
void Electra::FManifestMP4Internal::TriggerClockSync(IManifest::EClockSyncType InClockSyncType)
```

AST · строки 230–233

```
231 Пустое тело функции.
```

<a id="sym-447281"></a>

## Electra::FManifestMP4Internal::TriggerPlaylistRefresh

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 235 · function

```
void Electra::FManifestMP4Internal::TriggerPlaylistRefresh()
```

AST · строки 235–238

```
236 Пустое тело функции.
```

<a id="sym-447282"></a>

## Electra::FManifestMP4Internal::CreateStreamReaderHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 247 · function

```
IStreamReader * Electra::FManifestMP4Internal::CreateStreamReaderHandler()
```

AST · строки 247–250

```
249 Возвращает new FStreamReaderMP4
```

<a id="sym-447283"></a>

## Electra::FManifestMP4Internal::FindPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 263 · function

```
IManifest::FResult Electra::FManifestMP4Internal::FindPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

AST · строки 263–274

```
265 Если (MediaAsset.IsValid() && StartPosition.Time.IsValid() && StartPosition.Time < MediaAsset->GetDuration())
267   Записывает в OutPlayPeriod значение MakeSharedTS<FPlayPeriodMP4>(MediaAsset)
268   Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
270 Иначе
272   Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
```

<a id="sym-447284"></a>

## Electra::FManifestMP4Internal::FindNextPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 276 · function

```
IManifest::FResult Electra::FManifestMP4Internal::FindNextPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,TSharedPtrTS<const IStreamSegment> CurrentSegment)
```

Возвращает результат IManifest::FResult с аргументами IManifest::FResult::EType::PastEOS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–280

```
279 Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
```

<a id="sym-447285"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::FPlayPeriodMP4

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 292 · function

```
Electra::FManifestMP4Internal::FPlayPeriodMP4::FPlayPeriodMP4(TSharedPtrTS<FManifestMP4Internal::FTimelineAssetMP4> InMediaAsset)
```

Границы Ctags · строки 292–296

```
295 Пустое тело функции.
```

<a id="sym-447286"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::~FPlayPeriodMP4

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 303 · function

```
Electra::FManifestMP4Internal::FPlayPeriodMP4::~FPlayPeriodMP4()
```

Границы Ctags · строки 303–305

```
304 Пустое тело функции.
```

<a id="sym-447287"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::SetStreamPreferences

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 315 · function

```
void Electra::FManifestMP4Internal::FPlayPeriodMP4::SetStreamPreferences(EStreamType ForStreamType,const FStreamSelectionAttributes & StreamAttributes)
```

Границы Ctags · строки 315–329

```
317 Если (ForStreamType == EStreamType::Video)
319   Записывает в VideoPreferences значение StreamAttributes
321 Иначе
321   Если (ForStreamType == EStreamType::Audio)
323     Записывает в AudioPreferences значение StreamAttributes
325   Иначе
325     Если (ForStreamType == EStreamType::Subtitle)
327       Записывает в SubtitlePreferences значение StreamAttributes
```

<a id="sym-447288"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::GetDefaultStartingBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 342 · function

```
int64 Electra::FManifestMP4Internal::FPlayPeriodMP4::GetDefaultStartingBitrate() const
```

Границы Ctags · строки 342–345

```
344 Возвращает 2000000
```

<a id="sym-447289"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::GetReadyState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 353 · function

```
IManifest::IPlayPeriod::EReadyState Electra::FManifestMP4Internal::FPlayPeriodMP4::GetReadyState()
```

Границы Ctags · строки 353–356

```
355 Возвращает CurrentReadyState
```

<a id="sym-447290"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::Load

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 359 · function

```
void Electra::FManifestMP4Internal::FPlayPeriodMP4::Load()
```

Выполняет присваивание CurrentReadyState из IManifest::IPlayPeriod::EReadyState::Loaded. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 359–362

```
361 Записывает в CurrentReadyState значение IManifest::IPlayPeriod::EReadyState::Loaded
```

<a id="sym-447291"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::PrepareForPlay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 370 · function

```
void Electra::FManifestMP4Internal::FPlayPeriodMP4::PrepareForPlay()
```

Границы Ctags · строки 370–382

```
372 Вызывает SelectedVideoMetadata.Reset()
373 Вызывает SelectedAudioMetadata.Reset()
374 Вызывает SelectedSubtitleMetadata.Reset()
375 Вызывает VideoBufferSourceInfo.Reset()
376 Вызывает AudioBufferSourceInfo.Reset()
377 Вызывает SubtitleBufferSourceInfo.Reset()
378 Вызывает SelectInitialStream(EStreamType::Video)
379 Вызывает SelectInitialStream(EStreamType::Audio)
380 Вызывает SelectInitialStream(EStreamType::Subtitle)
381 Записывает в CurrentReadyState значение IManifest::IPlayPeriod::EReadyState::IsReady
```

<a id="sym-447292"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::GetSelectedStreamBufferSourceInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 385 · function

```
TSharedPtrTS<FBufferSourceInfo> Electra::FManifestMP4Internal::FPlayPeriodMP4::GetSelectedStreamBufferSourceInfo(EStreamType StreamType)
```

Границы Ctags · строки 385–390

```
387 Возвращает StreamType == EStreamType::Video ? VideoBufferSourceInfo : StreamType == EStreamType::Audio ? AudioBufferSourceInfo : StreamType == EStreamType::Subtitle ? SubtitleBufferSourceInfo : nullptr
```

<a id="sym-447293"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::GetSelectedAdaptationSetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 392 · function

```
FString Electra::FManifestMP4Internal::FPlayPeriodMP4::GetSelectedAdaptationSetID(EStreamType StreamType)
```

Границы Ctags · строки 392–405

```
394 Выбор ветви — switch(StreamType)
396   Ветка EStreamType::Video
397     Возвращает SelectedVideoMetadata.IsValid() ? SelectedVideoMetadata->ID : FString()
398   Ветка EStreamType::Audio
399     Возвращает SelectedAudioMetadata.IsValid() ? SelectedAudioMetadata->ID : FString()
400   Ветка EStreamType::Subtitle
401     Возвращает SelectedSubtitleMetadata.IsValid() ? SelectedSubtitleMetadata->ID : FString()
402   Ветка default
403     Возвращает FString()
```

<a id="sym-447294"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::ChangeTrackStreamPreference

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 408 · function

```
IManifest::IPlayPeriod::ETrackChangeResult Electra::FManifestMP4Internal::FPlayPeriodMP4::ChangeTrackStreamPreference(EStreamType StreamType,const FStreamSelectionAttributes & StreamAttributes)
```

Границы Ctags · строки 408–442

```
410 Объявляет — TSharedPtrTS<FTrackMetadata> Metadata = SelectMetadataForAttributes(StreamType, StreamAttributes);
411 Если (Metadata.IsValid())
413   Если (StreamType == EStreamType::Video)
415     Если (!(SelectedVideoMetadata.IsValid() && Metadata->Equals(*SelectedVideoMetadata)))
417       Записывает в SelectedVideoMetadata значение Metadata
418       Вызывает MakeBufferSourceInfoFromMetadata(StreamType, VideoBufferSourceInfo, SelectedVideoMetadata)
419       Возвращает IManifest::IPlayPeriod::ETrackChangeResult::Changed
422   Иначе
422     Если (StreamType == EStreamType::Audio)
424       Если (!(SelectedAudioMetadata.IsValid() && Metadata->Equals(*SelectedAudioMetadata)))
426         Записывает в SelectedAudioMetadata значение Metadata
427         Вызывает MakeBufferSourceInfoFromMetadata(StreamType, AudioBufferSourceInfo, SelectedAudioMetadata)
428         Возвращает IManifest::IPlayPeriod::ETrackChangeResult::Changed
431     Иначе
431       Если (StreamType == EStreamType::Subtitle)
433         Если (!(SelectedSubtitleMetadata.IsValid() && Metadata->Equals(*SelectedSubtitleMetadata)))
435           Записывает в SelectedSubtitleMetadata значение Metadata
436           Вызывает MakeBufferSourceInfoFromMetadata(StreamType, SubtitleBufferSourceInfo, SelectedSubtitleMetadata)
437           Возвращает IManifest::IPlayPeriod::ETrackChangeResult::Changed
441 Возвращает IManifest::IPlayPeriod::ETrackChangeResult::NotChanged
```

<a id="sym-447295"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::SelectInitialStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 444 · function

```
void Electra::FManifestMP4Internal::FPlayPeriodMP4::SelectInitialStream(EStreamType StreamType)
```

Границы Ctags · строки 444–461

```
446 Если (StreamType == EStreamType::Video)
448   Записывает в SelectedVideoMetadata значение SelectMetadataForAttributes(StreamType, VideoPreferences)
449   Вызывает MakeBufferSourceInfoFromMetadata(StreamType, VideoBufferSourceInfo, SelectedVideoMetadata)
451 Иначе
451   Если (StreamType == EStreamType::Audio)
453     Записывает в SelectedAudioMetadata значение SelectMetadataForAttributes(StreamType, AudioPreferences)
454     Вызывает MakeBufferSourceInfoFromMetadata(StreamType, AudioBufferSourceInfo, SelectedAudioMetadata)
456   Иначе
456     Если (StreamType == EStreamType::Subtitle)
458       Записывает в SelectedSubtitleMetadata значение SelectMetadataForAttributes(StreamType, SubtitlePreferences)
459       Вызывает MakeBufferSourceInfoFromMetadata(StreamType, SubtitleBufferSourceInfo, SelectedSubtitleMetadata)
```

<a id="sym-447296"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::SelectMetadataForAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 463 · function

```
TSharedPtrTS<FTrackMetadata> Electra::FManifestMP4Internal::FPlayPeriodMP4::SelectMetadataForAttributes(EStreamType StreamType,const FStreamSelectionAttributes & InAttributes)
```

Границы Ctags · строки 463–499

```
465 Объявляет — TSharedPtrTS<FTimelineAssetMP4> Asset = MediaAsset.Pin();
466 Если (Asset.IsValid())
468   Объявляет — TArray<FTrackMetadata> Metadata;
469   Вызывает Asset->GetMetaData(Metadata, StreamType)
471   Если (InAttributes.OverrideIndex.IsSet() && InAttributes.OverrideIndex.GetValue() >= 0 && InAttributes.OverrideIndex.GetValue() < Metadata.Num())
474     Возвращает MakeSharedTS<FTrackMetadata>(Metadata[InAttributes.OverrideIndex.GetValue()])
476   Если (Metadata.Num())
480     Если (InAttributes.Language_RFC4647.IsSet())
482       Объявляет — TArray<int32> CandidateIndices;
483       Объявляет — TArray<BCP47::FLanguageTag> CandList;
484       Перебор — for(auto &Meta : Metadata)
486         Вызывает CandList.Emplace(Meta.LanguageTagRFC5646)
488       Записывает в CandidateIndices значение BCP47::FindExtendedFilteringMatch(CandList, InAttributes.Language_RFC4647.GetValue())
489       Возвращает MakeSharedTS<FTrackMetadata>(CandidateIndices.Num() ? Metadata[CandidateIndices[0]] : Metadata[0])
492     Если (StreamType != EStreamType::Subtitle)
494       Возвращает MakeSharedTS<FTrackMetadata>(Metadata[0])
498 Возвращает nullptr
```

<a id="sym-447297"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::MakeBufferSourceInfoFromMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 501 · function

```
void Electra::FManifestMP4Internal::FPlayPeriodMP4::MakeBufferSourceInfoFromMetadata(EStreamType StreamType,TSharedPtrTS<FBufferSourceInfo> & OutBufferSourceInfo,TSharedPtrTS<FTrackMetadata> InMetadata)
```

Границы Ctags · строки 501–523

```
503 Если (InMetadata.IsValid())
505   Записывает в OutBufferSourceInfo значение MakeSharedTS<FBufferSourceInfo>()
506   Записывает в OutBufferSourceInfo->Kind значение InMetadata->Kind
507   Записывает в OutBufferSourceInfo->LanguageTag значение InMetadata->LanguageTagRFC5646
508   Записывает в OutBufferSourceInfo->Codec значение InMetadata->HighestBandwidthCodec.GetCodecName()
509   Объявляет — TSharedPtrTS<FTimelineAssetMP4> Asset = MediaAsset.Pin();
510   Записывает в OutBufferSourceInfo->PeriodID значение Asset->GetUniqueIdentifier()
511   Записывает в OutBufferSourceInfo->PeriodAdaptationSetID значение Asset->GetUniqueIdentifier() + TEXT(".") + InMetadata->ID
512   Объявляет — TArray<FTrackMetadata> Metadata;
513   Вызывает Asset->GetMetaData(Metadata, StreamType)
514   Цикл — for(int32 i=0; i<Metadata.Num(); ++i)
516     Если (Metadata[i].Equals(*InMetadata))
518       Записывает в OutBufferSourceInfo->HardIndex значение i
519       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-447298"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::GetMediaAsset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 534 · function

```
TSharedPtrTS<ITimelineMediaAsset> Electra::FManifestMP4Internal::FPlayPeriodMP4::GetMediaAsset() const
```

Границы Ctags · строки 534–538

```
536 Объявляет — TSharedPtrTS<ITimelineMediaAsset> ma = MediaAsset.Pin();
537 Возвращает ma
```

<a id="sym-447299"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::SelectStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 548 · function

```
void Electra::FManifestMP4Internal::FPlayPeriodMP4::SelectStream(const FString & AdaptationSetID,const FString & RepresentationID,int32 QualityIndex,int32 MaxQualityIndex)
```

Границы Ctags · строки 548–556

```
549 Пустое тело функции.
```

<a id="sym-447300"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::TriggerInitSegmentPreload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 558 · function

```
void Electra::FManifestMP4Internal::FPlayPeriodMP4::TriggerInitSegmentPreload(const TArray<FInitSegmentPreload> & InitSegmentsToPreload)
```

Границы Ctags · строки 558–561

```
559 Пустое тело функции.
```

<a id="sym-447301"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::GetStartingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 574 · function

```
IManifest::FResult Electra::FManifestMP4Internal::FPlayPeriodMP4::GetStartingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

Границы Ctags · строки 574–578

```
576 Объявляет — TSharedPtrTS<FTimelineAssetMP4> ma = MediaAsset.Pin();
577 Возвращает ma.IsValid() ? ma->GetStartingSegment(OutSegment, InSequenceState, StartPosition, SearchType, -1) : IManifest::FResult(IManifest::FResult::EType::NotFound)
```

<a id="sym-447302"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::GetContinuationSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 585 · function

```
IManifest::FResult Electra::FManifestMP4Internal::FPlayPeriodMP4::GetContinuationSegment(TSharedPtrTS<IStreamSegment> & OutSegment,EStreamType StreamType,const FPlayerSequenceState & SequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

Возвращает результат IManifest::FResult с аргументами IManifest::FResult::EType::NotFound. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 585–589

```
588 Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound)
```

<a id="sym-447303"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::GetLoopingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 604 · function

```
IManifest::FResult Electra::FManifestMP4Internal::FPlayPeriodMP4::GetLoopingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & SequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

Границы Ctags · строки 604–608

```
606 Объявляет — TSharedPtrTS<FTimelineAssetMP4> ma = MediaAsset.Pin();
607 Возвращает ma.IsValid() ? ma->GetLoopingSegment(OutSegment, SequenceState, StartPosition, SearchType) : IManifest::FResult(IManifest::FResult::EType::NotFound)
```

<a id="sym-447304"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::IncreaseSegmentFetchDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 618 · function

```
void Electra::FManifestMP4Internal::FPlayPeriodMP4::IncreaseSegmentFetchDelay(const FTimeValue & IncreaseAmount)
```

Границы Ctags · строки 618–621

```
619 Пустое тело функции.
```

<a id="sym-447305"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::GetNextSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 634 · function

```
IManifest::FResult Electra::FManifestMP4Internal::FPlayPeriodMP4::GetNextSegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options)
```

Границы Ctags · строки 634–638

```
636 Объявляет — TSharedPtrTS<FTimelineAssetMP4> ma = MediaAsset.Pin();
637 Возвращает ma.IsValid() ? ma->GetNextSegment(OutSegment, CurrentSegment, Options) : IManifest::FResult(IManifest::FResult::EType::NotFound)
```

<a id="sym-447306"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::GetRetrySegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 652 · function

```
IManifest::FResult Electra::FManifestMP4Internal::FPlayPeriodMP4::GetRetrySegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options,bool bReplaceWithFillerData)
```

Границы Ctags · строки 652–656

```
654 Объявляет — TSharedPtrTS<FTimelineAssetMP4> ma = MediaAsset.Pin();
655 Возвращает ma.IsValid() ? ma->GetRetrySegment(OutSegment, CurrentSegment, Options, bReplaceWithFillerData) : IManifest::FResult(IManifest::FResult::EType::NotFound)
```

<a id="sym-447307"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::GetAverageSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 663 · function

```
void Electra::FManifestMP4Internal::FPlayPeriodMP4::GetAverageSegmentDuration(FTimeValue & OutAverageSegmentDuration,const FString & AdaptationSetID,const FString & RepresentationID)
```

Границы Ctags · строки 663–670

```
665 Объявляет — TSharedPtrTS<FTimelineAssetMP4> ma = MediaAsset.Pin();
666 Если (ma.IsValid())
668   Вызывает ma->GetAverageSegmentDuration(OutAverageSegmentDuration, AdaptationSetID, RepresentationID)
```

<a id="sym-447308"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::Build

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 686 · function

```
FErrorDetail Electra::FManifestMP4Internal::FTimelineAssetMP4::Build(IPlayerSessionServices * InPlayerSessionServices,TSharedPtrTS<IParserISO14496_12> MP4Parser,const FString & URL)
```

Границы Ctags · строки 686–864

```
688 Записывает в PlayerSessionServices значение InPlayerSessionServices
689 Записывает в MediaURL значение URL
691 Объявляет — TSharedPtrTS<FDRMManager> DRMManager = InPlayerSessionServices->GetDRMManager();
692 Объявляет — TArray<ElectraCDM::IMediaCDM::FCDMCandidate> DRMCandidates;
695 Записывает в LongestTrackDuration значение FTimeValue::GetZero()
696 Цикл — for(int32 nTrack=0,nMaxTrack=MP4Parser->GetNumberOfTracks(); nTrack < nMaxTrack; ++nTrack)
698   Объявляет — const IParserISO14496_12::ITrack* Track = MP4Parser->GetTrackByIndex(nTrack);
699   Если (Track)
702     Объявляет — bool bIsUsable = false;
705     Объявляет — IPlayerStreamFilter* StreamFilter = InPlayerSessionServices->GetStreamFilter();
706     Если (StreamFilter && StreamFilter->CanDecodeStream(Track->GetCodecInformation()))
708       Записывает в bIsUsable значение true
711     Объявляет — IParserISO14496_12::ITrack::FEncryptionInfo EncInfo;
713     Если (bIsUsable && Track->GetEncryptionInfo(EncInfo))
716       Если (DRMManager.IsValid())
718         Объявляет — FString Scheme = FDRMManager::MakePrintableStringFromUint32(EncInfo.Scheme);
719         Объявляет — TSharedPtr<ElectraCDM::IMediaCDMCapabilities, ESPMode::ThreadSafe> DRMCapabilities;
720         Цикл — for(int32 i=0; i<EncInfo.CDMInfos.Num(); ++i)
722           Объявляет — FString uuid = FDRMManager::MakeHexStringFromArray(EncInfo.CDMInfos[i].SystemID);
723           Записывает в DRMCapabilities значение DRMManager->GetCDMCapabilitiesForScheme(uuid, FString(), FString())
724           Если (DRMCapabilities.IsValid())
726             Объявляет — ElectraCDM::IMediaCDMCapabilities::ESupportResult Result;
727             Записывает в Result значение DRMCapabilities->SupportsCipher(Scheme)
728             Если (Result == ElectraCDM::IMediaCDMCapabilities::ESupportResult::Supported)
730               Записывает в bIsUsable значение true
732               Объявляет — ElectraCDM::IMediaCDM::FCDMCandidate cand;
734               Записывает в cand.SchemeId значение uuid
735               Записывает в cand.CommonScheme значение Scheme
736               Цикл — for(int32 j=0; j<EncInfo.CDMInfos[i].KIDs.Num(); ++j)
738                 Вызывает cand.DefaultKIDs.Emplace(FDRMManager::MakeHexStringFromArray(EncInfo.CDMInfos[i].KIDs[j]))
740               Вызывает DRMCandidates.Emplace(MoveTemp(cand))
742             Иначе
744               Записывает в bIsUsable значение false
747           Иначе
749             Записывает в bIsUsable значение false
753       Иначе
755         Записывает в bIsUsable значение false
762     Если (bIsUsable)
764       Объявляет — FErrorDetail err;
765       Объявляет — TSharedPtrTS<FAdaptationSetMP4> AdaptationSet = MakeSharedTS<FAdaptationSetMP4>();
766       Записывает в err значение AdaptationSet->CreateFrom(Track, URL)
767       Если (err.IsOK())
770         Выбор ветви — switch(Track->GetCodecInformation().GetStreamType())
772           Ветка EStreamType::Video
774             Вызывает VideoAdaptationSets.Add(AdaptationSet)
775             Выходит из ближайшего цикла или switch — break;
777           Ветка EStreamType::Audio
779             Вызывает AudioAdaptationSets.Add(AdaptationSet)
780             Выходит из ближайшего цикла или switch — break;
782           Ветка EStreamType::Subtitle
784             Вызывает SubtitleAdaptationSets.Add(AdaptationSet)
785             Выходит из ближайшего цикла или switch — break;
787           Ветка default
789             Выходит из ближайшего цикла или switch — break;
792         Объявляет — FTimeValue TrkDur;
793         Вызывает TrkDur.SetFromTimeFraction(Track->GetDuration())
794         Если (TrkDur > LongestTrackDuration)
796           Записывает в LongestTrackDuration значение TrkDur
799       Иначе
801         Возвращает err
808 Если (VideoAdaptationSets.Num() == 0 && AudioAdaptationSets.Num() == 0)
810   Объявляет — FErrorDetail err;
811   Вызывает err.SetFacility(Facility::EFacility::MP4Playlist)
812   Вызывает err.SetMessage("No playable streams in this mp4")
813   Вызывает err.SetCode(ERRCODE_MANIFEST_MP4_NO_PLAYABLE_STREAMS)
814   Возвращает err
820 Записывает в MoovBoxParser значение MP4Parser
823 Объявляет — const IParserISO14496_12::IMetadata* md = MP4Parser->GetMetadata(IParserISO14496_12::EBaseBoxType::Moov);
824 Если (md)
826   Объявляет — uint32 hdlr = md->GetHandler();
827   Объявляет — uint32 res0 = md->GetReserved(0);
828   Объявляет — TArray<MP4Utilities::FMP4BoxInfo> Boxes;
829   Цикл — for(int32 i=0, iMax=md->GetNumChildBoxes(); i<iMax; ++i)
831     Вызывает Boxes.Emplace(MP4Utilities::FMP4BoxInfo({.Data = MakeConstArrayView<uint8>(reinterpret_cast<const uint8*>(md->GetChildBoxData(i)), md->GetChildBoxDataSize(i)), .Type=md->GetChildBoxType(i)}))
833   Записывает в MediaMetadata значение MakeSharedTS<FMetadataParser>()
834   Если (MediaMetadata->Parse(hdlr, res0, Boxes) == FMetadataParser::EResult::Success)
836     Вызывает PlayerSessionServices->SendMessageToPlayer(FPlaylistMetadataUpdateMessage::Create(FTimeValue(), MediaMetadata, false))
838   Иначе
840     Вызывает MediaMetadata.Reset()
844 Если (DRMCandidates.Num())
846   Объявляет — ElectraCDM::ECDMError Result = DRMManager->CreateDRMClient(DrmClient, DRMCandidates);
847   Если (Result == ElectraCDM::ECDMError::Success && DrmClient.IsValid())
849     Вызывает DrmClient->RegisterEventListener(DRMManager)
850     Вызывает DrmClient->SetLicenseServerURL(URL)
851     Вызывает DrmClient->PrepareLicenses()
853   Иначе
855     Объявляет — FErrorDetail err;
856     Вызывает err.SetFacility(Facility::EFacility::MP4Playlist)
857     Вызывает err.SetMessage(FString::Printf(TEXT("Failed to create DRM client with error %d"), (int32)Result))
858     Вызывает err.SetCode(ERRCODE_MANIFEST_MP4_DRM_ERROR)
859     Возвращает err
863 Возвращает FErrorDetail()
```

<a id="sym-447309"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 867 · function

```
void Electra::FManifestMP4Internal::FTimelineAssetMP4::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

Границы Ctags · строки 867–873

```
869 Если (PlayerSessionServices)
871   Вызывает PlayerSessionServices->PostLog(Facility::EFacility::MP4Playlist, Level, Message)
```

<a id="sym-447310"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::LimitSegmentDownloadSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 876 · function

```
void Electra::FManifestMP4Internal::FTimelineAssetMP4::LimitSegmentDownloadSize(TSharedPtrTS<IStreamSegment> & InOutSegment)
```

Границы Ctags · строки 876–941

```
880 Объявляет — const int64 MaxSegmentDurationMSec = 3000;
881 Объявляет — const int64 MaxSegmentByteCount = 1024 * 1024 * 64;
882 Если (InOutSegment.IsValid())
884   Объявляет — FStreamSegmentRequestMP4* Request = static_cast<FStreamSegmentRequestMP4*>(InOutSegment.Get());
885   Объявляет — const int64 StartOffset = Request->FileStartOffset;
886   Объявляет — const int64 EndOffset = PlayRangeEndInfo.TotalFileEndOffset >=0 ? PlayRangeEndInfo.TotalFileEndOffset : TNumericLimits<int64>::Max();
888   Объявляет — TSharedPtr<IParserISO14496_12::IAllTrackIterator, ESPMode::ThreadSafe> AllTrackIterator = MoovBoxParser->CreateAllTrackIteratorByFilePos(StartOffset);
889   Объявляет — bool bFirst = true;
890   Объявляет — uint32 TrackId = ~0U;
891   Объявляет — uint32 TrackTimeScale = 0;
892   Объявляет — int64 TrackDur = 0;
893   Объявляет — int64 TrackDurSoFar = 0;
894   Объявляет — int64 LastTrackOffset = -1;
895   Объявляет — int64 LastSampleSize = 0;
896   Объявляет — int64 TrackDurationLimit = -1;
897   Цикл с условием — while(AllTrackIterator.IsValid())
899     Объявляет — const IParserISO14496_12::ITrackIterator* CurrentTrackIt = AllTrackIterator->Current();
900     Если (CurrentTrackIt)
902       Записывает в LastTrackOffset значение CurrentTrackIt->GetSampleFileOffset()
903       Записывает в LastSampleSize значение CurrentTrackIt->GetSampleSize()
904       Если (bFirst)
906         Записывает в bFirst значение false
907         Записывает в TrackId значение CurrentTrackIt->GetTrack()->GetID()
908         Записывает в TrackTimeScale значение CurrentTrackIt->GetTimescale()
909         Если (MaxSegmentDurationMSec > 0)
911           Записывает в TrackDurationLimit значение MaxSegmentDurationMSec * TrackTimeScale / 1000
914       Если (TrackId == CurrentTrackIt->GetTrack()->GetID())
916         Записывает в TrackDurSoFar значение TrackDur
917         Обновляет TrackDur операцией += с CurrentTrackIt->GetDuration()
919       Объявляет — int64 CurrentTrackOffset = LastTrackOffset;
920       Объявляет — bool bDurationLimitReached = TrackDurationLimit > 0 && TrackDur > TrackDurationLimit;
921       Объявляет — bool bSizeLimitReached = /*(MaxSegmentByteCount > 0) &&*/ (CurrentTrackOffset - StartOffset >= MaxSegmentByteCount);
922       Если (CurrentTrackOffset >= EndOffset || bDurationLimitReached || bSizeLimitReached)
925         Записывает в Request->FileEndOffset значение CurrentTrackOffset - 1
926         Записывает в Request->SegmentInternalSize значение CurrentTrackOffset - StartOffset
927         Вызывает Request->SegmentDuration.SetFromND(bDurationLimitReached ? TrackDurSoFar : TrackDur, TrackTimeScale)
928         Записывает в Request->bIsLastSegment значение CurrentTrackOffset >= EndOffset
929         Выходит из ближайшего цикла или switch — break;
931       Вызывает AllTrackIterator->Next()
933     Иначе
936       Записывает в Request->SegmentInternalSize значение LastTrackOffset + LastSampleSize - StartOffset
937       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-447311"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::UpdatePlayRangeEndInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 943 · function

```
void Electra::FManifestMP4Internal::FTimelineAssetMP4::UpdatePlayRangeEndInfo(const FTimeValue & PlayRangeEndTime)
```

Границы Ctags · строки 943–985

```
945 Если (PlayRangeEndInfo.Time != PlayRangeEndTime)
947   Вызывает PlayRangeEndInfo.Clear()
948   Записывает в PlayRangeEndInfo.Time значение PlayRangeEndTime
949   Если (PlayRangeEndInfo.Time.IsValid() && !PlayRangeEndInfo.Time.IsPositiveInfinity())
951     Объявляет — int32 nTracks = MoovBoxParser->GetNumberOfTracks();
952     Вызывает PlayRangeEndInfo.FileOffsetsPerTrackID.Reserve(nTracks)
953     Цикл — for(int32 nTrk=0; nTrk<nTracks; ++nTrk)
955       Объявляет — int64 TrackEndBytePos = -1;
956       Объявляет — const IParserISO14496_12::ITrack* Track = MoovBoxParser->GetTrackByIndex(nTrk);
957       Объявляет — IParserISO14496_12::ITrackIterator* TrkIt = Track ? Track->CreateIterator() : nullptr;
958       Если (TrkIt)
960         Объявляет — UEMediaError ItErr;
961         Объявляет — bool bFirst = true;
962         Объявляет — int64 TrackLocalTime = 0;
963         Цикл — for(ItErr = TrkIt->StartAtFirst(false); ItErr == UEMEDIA_ERROR_OK; ItErr = TrkIt->Next())
965           Если (bFirst)
967             Записывает в bFirst значение false
968             Записывает в TrackLocalTime значение PlayRangeEndInfo.Time.GetAsTimebase(TrkIt->GetTimescale())
970           Если (TrkIt->GetDTS() >= TrackLocalTime && TrkIt->GetPTS() >= TrackLocalTime)
972             Выходит из ближайшего цикла или switch — break;
975         Записывает в TrackEndBytePos значение TrkIt->GetSampleFileOffset() + TrkIt->GetSampleSize()
976         Если (TrackEndBytePos > PlayRangeEndInfo.TotalFileEndOffset)
978           Записывает в PlayRangeEndInfo.TotalFileEndOffset значение TrackEndBytePos
981       Вызывает PlayRangeEndInfo.FileOffsetsPerTrackID.Emplace(TrackEndBytePos)
```

<a id="sym-447312"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::GetStartingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 988 · function

```
IManifest::FResult Electra::FManifestMP4Internal::FTimelineAssetMP4::GetStartingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType,int64 AtAbsoluteFilePos)
```

Границы Ctags · строки 988–1301

```
990 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_MP4_FindSegment)
991 Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, MP4_FindSegment)
996 Объявляет — bool bFrameAccurateSearch = AtAbsoluteFilePos < 0 ? StartPosition.Options.bFrameAccuracy : false;
997 Объявляет — FTimeValue PlayRangeEnd = StartPosition.Options.PlaybackRange.End;
998 Вызывает check(PlayRangeEnd.IsValid())
999 Если (PlayRangeEnd > LongestTrackDuration)
1001   Записывает в PlayRangeEnd значение LongestTrackDuration
1003 Вызывает UpdatePlayRangeEndInfo(PlayRangeEnd)
1006 Если (VideoAdaptationSets.Num())
1010   Объявляет — TSharedPtrTS<FRepresentationMP4> Repr = StaticCastSharedPtr<FRepresentationMP4>(VideoAdaptationSets[0]->GetRepresentationByIndex(0));
1011   Если (Repr.IsValid())
1013     Объявляет — int32 TrackID;
1014     Вызывает LexFromString(TrackID, *Repr->GetUniqueIdentifier())
1015     Объявляет — const IParserISO14496_12::ITrack* Track = MoovBoxParser->GetTrackByTrackID(TrackID);
1016     Если (Track)
1018       Объявляет — TSharedPtrTS<IParserISO14496_12::ITrackIterator> TrackIt(Track->CreateIterator());
1019       Объявляет — IParserISO14496_12::ITrackIterator::ESearchMode SearchMode = SearchType == ESearchType::After || SearchType == ESearchType::StrictlyAfter ? IParserISO14496_12::ITrackIterator::ESearchMode::After : SearchType == ESearchType::Before || SearchType == ESearchType::StrictlyBefore ? IParserISO14496_12::ITrackIterator::ESearchMode::Before : IParserISO14496_12::ITrackIterator::ESearchMode::Closest;
1023       Если (bFrameAccurateSearch)
1025         Записывает в SearchMode значение IParserISO14496_12::ITrackIterator::ESearchMode::Before
1028       Объявляет — UEMediaError err;
1029       Объявляет — FTimeValue firstTimestamp;
1030       Объявляет — int64 firstByteOffset = 0;
1031       Если (AtAbsoluteFilePos < 0)
1035         Объявляет — FTimeFraction TrackDuration = Track->GetDuration();
1036         Вызывает firstTimestamp.SetFromTimeFraction(TrackDuration)
1037         Если (TrackDuration.IsValid() && FTimeValue().SetFromTimeFraction(TrackDuration) <= StartPosition.Time && (SearchType == ESearchType::After || SearchType == ESearchType::StrictlyAfter || SearchType == ESearchType::Closest))
1039           Записывает в err значение UEMEDIA_ERROR_END_OF_STREAM
1041         Иначе
1043           Записывает в err значение TrackIt->StartAtTime(StartPosition.Time, SearchMode, true)
1044           Если (err == UEMEDIA_ERROR_OK)
1046             Вызывает firstTimestamp.SetFromND(TrackIt->GetPTS(), TrackIt->GetTimescale())
1047             Записывает в firstByteOffset значение TrackIt->GetSampleFileOffset()
1051       Иначе
1053         Объявляет — TSharedPtr<IParserISO14496_12::IAllTrackIterator, ESPMode::ThreadSafe> AllTrackIterator = MoovBoxParser->CreateAllTrackIteratorByFilePos(AtAbsoluteFilePos);
1054         Объявляет — const IParserISO14496_12::ITrackIterator* CurrentTrackIt = AllTrackIterator->Current();
1055         Если (CurrentTrackIt)
1057           Вызывает firstTimestamp.SetFromND(CurrentTrackIt->GetPTS(), CurrentTrackIt->GetTimescale())
1058           Записывает в firstByteOffset значение CurrentTrackIt->GetSampleFileOffset()
1059           Записывает в err значение UEMEDIA_ERROR_OK
1061         Иначе
1063           Вызывает firstTimestamp.SetFromTimeFraction(Track->GetDuration())
1064           Записывает в err значение UEMEDIA_ERROR_END_OF_STREAM
1067       Если (err == UEMEDIA_ERROR_OK)
1070         Объявляет — TSharedPtrTS<FStreamSegmentRequestMP4> req(new FStreamSegmentRequestMP4);
1071         Записывает в OutSegment значение req
1072         Записывает в req->MediaAsset значение SharedThis(this)
1073         Записывает в req->PrimaryTrackIterator значение TrackIt
1074         Вызывает check(firstTimestamp.IsValid())
1075         Записывает в req->FirstPTS значение firstTimestamp
1076         Записывает в req->PrimaryStreamType значение EStreamType::Video
1077         Записывает в req->FileStartOffset значение firstByteOffset
1078         Записывает в req->FileEndOffset значение -1
1079         Записывает в req->Bitrate значение Repr->GetBitrate()
1080         Записывает в req->bStartingOnMOOF значение false
1081         Записывает в req->bIsFirstSegment значение true
1082         Записывает в req->bIsLastSegment значение true
1083         Записывает в req->SegmentDuration значение GetDuration() - req->FirstPTS
1085         Записывает в req->EarliestPTS значение bFrameAccurateSearch ? StartPosition.Time : firstTimestamp
1086         Вызывает check(PlayRangeEnd.IsValid())
1087         Записывает в req->LastPTS значение PlayRangeEnd
1088         Записывает в req->TimestampSequenceIndex значение InSequenceState.GetSequenceIndex()
1091         Если (AudioAdaptationSets.Num())
1093           Вызывает req->DependentStreamTypes.Add(EStreamType::Audio)
1095         Если (SubtitleAdaptationSets.Num())
1097           Вызывает req->DependentStreamTypes.Add(EStreamType::Subtitle)
1099         Записывает в req->DrmClient значение DrmClient
1101         Вызывает LimitSegmentDownloadSize(OutSegment)
1102         Если (req->SegmentInternalSize > 0)
1104           Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
1106         Иначе
1108           Записывает в err значение UEMEDIA_ERROR_END_OF_STREAM
1111       Если (err == UEMEDIA_ERROR_END_OF_STREAM)
1115         Если (AudioAdaptationSets.Num() == 0)
1117           Объявляет — TSharedPtrTS<FStreamSegmentRequestMP4> req(new FStreamSegmentRequestMP4);
1118           Записывает в OutSegment значение req
1119           Записывает в req->MediaAsset значение SharedThis(this)
1120           Записывает в req->FirstPTS значение firstTimestamp
1121           Записывает в req->PrimaryStreamType значение EStreamType::Video
1122           Записывает в req->Bitrate значение Repr->GetBitrate()
1123           Записывает в req->bStartingOnMOOF значение false
1124           Записывает в req->bIsFirstSegment значение false
1125           Записывает в req->bIsLastSegment значение true
1126           Записывает в req->bAllTracksAtEOS значение true
1128           Записывает в req->EarliestPTS значение bFrameAccurateSearch ? StartPosition.Time : firstTimestamp
1129           Записывает в req->LastPTS значение PlayRangeEnd
1130           Записывает в req->TimestampSequenceIndex значение InSequenceState.GetSequenceIndex()
1131           Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
1134       Иначе
1134         Если (err == UEMEDIA_ERROR_INSUFFICIENT_DATA)
1136           Возвращает IManifest::FResult(IManifest::FResult::EType::BeforeStart)
1138         Иначе
1140           Объявляет — IManifest::FResult res(IManifest::FResult::EType::NotFound);
1141           Вызывает res.SetErrorDetail(FErrorDetail().SetError(err) .SetFacility(Facility::EFacility::MP4Playlist) .SetCode(ERRCODE_MANIFEST_MP4_STARTSEGMENT_NOT_FOUND) .SetMessage(FString::Printf(TEXT("Could not find start segment for time %lld"), (long long int)StartPosition.Time.GetAsHNS())))
1145           Возвращает res
1151 Если (AudioAdaptationSets.Num())
1153   Объявляет — TSharedPtrTS<FRepresentationMP4> Repr = StaticCastSharedPtr<FRepresentationMP4>(AudioAdaptationSets[0]->GetRepresentationByIndex(0));
1154   Если (Repr.IsValid())
1156     Объявляет — int32 TrackID;
1157     Вызывает LexFromString(TrackID, *Repr->GetUniqueIdentifier())
1158     Объявляет — const IParserISO14496_12::ITrack* Track = MoovBoxParser->GetTrackByTrackID(TrackID);
1159     Если (Track)
1161       Объявляет — TSharedPtrTS<IParserISO14496_12::ITrackIterator> TrackIt(Track->CreateIterator());
1162       Объявляет — IParserISO14496_12::ITrackIterator::ESearchMode SearchMode = SearchType == ESearchType::After || SearchType == ESearchType::StrictlyAfter ? IParserISO14496_12::ITrackIterator::ESearchMode::After : SearchType == ESearchType::Before || SearchType == ESearchType::StrictlyBefore ? IParserISO14496_12::ITrackIterator::ESearchMode::Before : IParserISO14496_12::ITrackIterator::ESearchMode::Closest;
1166       Если (bFrameAccurateSearch)
1168         Записывает в SearchMode значение IParserISO14496_12::ITrackIterator::ESearchMode::Before
1171       Объявляет — UEMediaError err;
1172       Объявляет — FTimeValue firstTimestamp;
1173       Объявляет — int64 firstByteOffset = 0;
1174       Если (AtAbsoluteFilePos < 0)
1178         Объявляет — FTimeFraction TrackDuration = Track->GetDuration();
1179         Вызывает firstTimestamp.SetFromTimeFraction(TrackDuration)
1180         Если (TrackDuration.IsValid() && FTimeValue().SetFromTimeFraction(TrackDuration) <= StartPosition.Time && (SearchType == ESearchType::After || SearchType == ESearchType::StrictlyAfter || SearchType == ESearchType::Closest))
1182           Записывает в err значение UEMEDIA_ERROR_END_OF_STREAM
1184         Иначе
1186           Записывает в err значение TrackIt->StartAtTime(StartPosition.Time, SearchMode, true)
1187           Если (err == UEMEDIA_ERROR_OK)
1189             Вызывает firstTimestamp.SetFromND(TrackIt->GetPTS(), TrackIt->GetTimescale())
1190             Записывает в firstByteOffset значение TrackIt->GetSampleFileOffset()
1194       Иначе
1196         Объявляет — TSharedPtr<IParserISO14496_12::IAllTrackIterator, ESPMode::ThreadSafe> AllTrackIterator = MoovBoxParser->CreateAllTrackIteratorByFilePos(AtAbsoluteFilePos);
1197         Объявляет — const IParserISO14496_12::ITrackIterator* CurrentTrackIt = AllTrackIterator->Current();
1198         Если (CurrentTrackIt)
1200           Вызывает firstTimestamp.SetFromND(CurrentTrackIt->GetPTS(), CurrentTrackIt->GetTimescale())
1201           Записывает в firstByteOffset значение CurrentTrackIt->GetSampleFileOffset()
1202           Записывает в err значение UEMEDIA_ERROR_OK
1204         Иначе
1206           Вызывает firstTimestamp.SetFromTimeFraction(Track->GetDuration())
1207           Записывает в err значение UEMEDIA_ERROR_END_OF_STREAM
1210       Если (err == UEMEDIA_ERROR_OK)
1213         Объявляет — TSharedPtrTS<FStreamSegmentRequestMP4> req(new FStreamSegmentRequestMP4);
1214         Записывает в OutSegment значение req
1215         Записывает в req->MediaAsset значение SharedThis(this)
1216         Записывает в req->PrimaryTrackIterator значение TrackIt
1217         Вызывает check(firstTimestamp.IsValid())
1218         Записывает в req->FirstPTS значение firstTimestamp
1219         Записывает в req->PrimaryStreamType значение EStreamType::Audio
1220         Записывает в req->FileStartOffset значение firstByteOffset
1221         Записывает в req->FileEndOffset значение -1
1222         Записывает в req->Bitrate значение Repr->GetBitrate()
1223         Записывает в req->bStartingOnMOOF значение false
1224         Записывает в req->bIsFirstSegment значение true
1225         Записывает в req->bIsLastSegment значение true
1226         Записывает в req->SegmentDuration значение GetDuration() - req->FirstPTS
1228         Записывает в req->EarliestPTS значение bFrameAccurateSearch ? StartPosition.Time : firstTimestamp
1229         Вызывает check(PlayRangeEnd.IsValid())
1230         Записывает в req->LastPTS значение PlayRangeEnd
1231         Записывает в req->TimestampSequenceIndex значение InSequenceState.GetSequenceIndex()
1236         Если (VideoAdaptationSets.Num())
1238           Вызывает req->DependentStreamTypes.Add(EStreamType::Video)
1240         Если (SubtitleAdaptationSets.Num())
1242           Вызывает req->DependentStreamTypes.Add(EStreamType::Subtitle)
1244         Записывает в req->DrmClient значение DrmClient
1246         Вызывает LimitSegmentDownloadSize(OutSegment)
1247         Если (req->SegmentInternalSize > 0)
1249           Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
1251         Иначе
1253           Записывает в err значение UEMEDIA_ERROR_END_OF_STREAM
1256       Если (err == UEMEDIA_ERROR_END_OF_STREAM)
1259         Объявляет — TSharedPtrTS<FStreamSegmentRequestMP4> req(new FStreamSegmentRequestMP4);
1260         Записывает в OutSegment значение req
1261         Записывает в req->MediaAsset значение SharedThis(this)
1262         Записывает в req->FirstPTS значение firstTimestamp
1263         Записывает в req->PrimaryStreamType значение EStreamType::Audio
1264         Записывает в req->Bitrate значение Repr->GetBitrate()
1265         Записывает в req->bStartingOnMOOF значение false
1266         Записывает в req->bIsFirstSegment значение false
1267         Записывает в req->bIsLastSegment значение true
1268         Записывает в req->bAllTracksAtEOS значение true
1270         Записывает в req->EarliestPTS значение bFrameAccurateSearch ? StartPosition.Time : firstTimestamp
1271         Записывает в req->LastPTS значение PlayRangeEnd
1272         Записывает в req->TimestampSequenceIndex значение InSequenceState.GetSequenceIndex()
1274         Если (VideoAdaptationSets.Num())
1276           Вызывает req->DependentStreamTypes.Add(EStreamType::Video)
1278         Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
1280       Иначе
1280         Если (err == UEMEDIA_ERROR_INSUFFICIENT_DATA)
1282           Возвращает IManifest::FResult(IManifest::FResult::EType::BeforeStart)
1284         Иначе
1286           Объявляет — IManifest::FResult res(IManifest::FResult::EType::NotFound);
1287           Вызывает res.SetErrorDetail(FErrorDetail().SetError(err) .SetFacility(Facility::EFacility::MP4Playlist) .SetCode(ERRCODE_MANIFEST_MP4_STARTSEGMENT_NOT_FOUND) .SetMessage(FString::Printf(TEXT("Could not find start segment for time %lld"), (long long int)StartPosition.Time.GetAsHNS())))
1291           Возвращает res
1297 Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound).SetErrorDetail(FErrorDetail().SetError(UEMEDIA_ERROR_INSUFFICIENT_DATA) .SetFacility(Facility::EFacility::MP4Playlist) .SetCode(ERRCODE_MANIFEST_MP4_STARTSEGMENT_NOT_FOUND) .SetMessage(FString::Printf(TEXT("Could not find start segment for time %lld, no valid tracks"), (long long int)StartPosition.Time.GetAsHNS())))
```

<a id="sym-447313"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::GetNextSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 1303 · function

```
IManifest::FResult Electra::FManifestMP4Internal::FTimelineAssetMP4::GetNextSegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options)
```

Границы Ctags · строки 1303–1330

```
1305 Объявляет — const FStreamSegmentRequestMP4* Request = static_cast<const FStreamSegmentRequestMP4*>(CurrentSegment.Get());
1306 Если (Request)
1309   Если (Request->FileEndOffset >= 0)
1311     Объявляет — FPlayStartPosition dummyPos;
1312     Объявляет — FPlayerSequenceState seqState;
1313     Записывает в dummyPos.Options значение Options
1314     Вызывает seqState.SetSequenceIndex(Request->TimestampSequenceIndex)
1315     Объявляет — IManifest::FResult res = GetStartingSegment(OutSegment, seqState, dummyPos, ESearchType::Same, Request->FileEndOffset + 1);
1316     Если (res.GetType() == IManifest::FResult::EType::Found)
1318       Объявляет — FStreamSegmentRequestMP4* NextRequest = static_cast<FStreamSegmentRequestMP4*>(OutSegment.Get());
1319       Записывает в NextRequest->bIsFirstSegment значение false
1320       Записывает в NextRequest->EarliestPTS значение Request->EarliestPTS
1321       Записывает в NextRequest->LastPTS значение Request->LastPTS
1322       Если (NextRequest->SegmentInternalSize > 0)
1324         Возвращает res
1329 Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
```

<a id="sym-447314"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::GetRetrySegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 1332 · function

```
IManifest::FResult Electra::FManifestMP4Internal::FTimelineAssetMP4::GetRetrySegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options,bool bReplaceWithFillerData)
```

Границы Ctags · строки 1332–1352

```
1334 Объявляет — const FStreamSegmentRequestMP4* Request = static_cast<const FStreamSegmentRequestMP4*>(CurrentSegment.Get());
1335 Если (Request)
1337   Объявляет — FPlayStartPosition dummyPos;
1338   Объявляет — FPlayerSequenceState seqState;
1339   Записывает в dummyPos.Options значение Options
1340   Вызывает seqState.SetSequenceIndex(Request->TimestampSequenceIndex)
1341   Объявляет — IManifest::FResult res = GetStartingSegment(OutSegment, seqState, dummyPos, ESearchType::Same, Request->CurrentIteratorBytePos);
1342   Если (res.GetType() == IManifest::FResult::EType::Found)
1344     Объявляет — FStreamSegmentRequestMP4* RetryRequest = static_cast<FStreamSegmentRequestMP4*>(OutSegment.Get());
1345     Записывает в RetryRequest->NumOverallRetries значение Request->NumOverallRetries + 1
1346     Записывает в RetryRequest->EarliestPTS значение Request->EarliestPTS
1347     Записывает в RetryRequest->LastPTS значение Request->LastPTS
1348     Возвращает res
1351 Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound)
```

<a id="sym-447315"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::GetLoopingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 1355 · function

```
IManifest::FResult Electra::FManifestMP4Internal::FTimelineAssetMP4::GetLoopingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & SequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

Возвращает результат GetStartingSegment с аргументами OutSegment, SequenceState, StartPosition, SearchType, -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1355–1358

```
1357 Возвращает GetStartingSegment(OutSegment, SequenceState, StartPosition, SearchType, -1)
```

<a id="sym-447316"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::GetAverageSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 1361 · function

```
void Electra::FManifestMP4Internal::FTimelineAssetMP4::GetAverageSegmentDuration(FTimeValue & OutAverageSegmentDuration,const FString & AdaptationSetID,const FString & RepresentationID)
```

Передаёт управление OutAverageSegmentDuration.SetFromSeconds с аргументами 5.0. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1361–1365

```
1364 Вызывает OutAverageSegmentDuration.SetFromSeconds(5.0)
```

<a id="sym-447317"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::GetMoovBoxParser

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 1367 · function

```
TSharedPtrTS<IParserISO14496_12> Electra::FManifestMP4Internal::FTimelineAssetMP4::GetMoovBoxParser()
```

Границы Ctags · строки 1367–1370

```
1369 Возвращает MoovBoxParser
```

<a id="sym-447318"></a>

## Electra::FManifestMP4Internal::FAdaptationSetMP4::CreateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 1374 · function

```
FErrorDetail Electra::FManifestMP4Internal::FAdaptationSetMP4::CreateFrom(const IParserISO14496_12::ITrack * InTrack,const FString & URL)
```

Границы Ctags · строки 1374–1386

```
1376 Записывает в Representation значение MakeSharedTS<FRepresentationMP4>()
1377 Объявляет — FErrorDetail err;
1378 Записывает в err значение Representation->CreateFrom(InTrack, URL)
1379 Если (err.IsOK())
1381   Записывает в CodecRFC6381 значение Representation->GetCodecInformation().GetCodecSpecifierRFC6381()
1382   Записывает в UniqueIdentifier значение Representation->GetUniqueIdentifier()
1383   Записывает в LanguageTag значение InTrack->GetLanguageTag()
1385 Возвращает err
```

<a id="sym-447319"></a>

## Electra::FManifestMP4Internal::FRepresentationMP4::CreateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.cpp, строка 1389 · function

```
FErrorDetail Electra::FManifestMP4Internal::FRepresentationMP4::CreateFrom(const IParserISO14496_12::ITrack * InTrack,const FString & URL)
```

Границы Ctags · строки 1389–1437

```
1391 Записывает в CodecInformation значение InTrack->GetCodecInformation()
1393 Записывает в CodecSpecificData значение InTrack->GetCodecSpecificData()
1394 Записывает в CodecSpecificDataRAW значение InTrack->GetCodecSpecificDataRAW()
1398 Записывает в UniqueIdentifier значение LexToString(InTrack->GetID())
1400 Записывает в Name значение InTrack->GetName()
1401 Если (Name.Len() == 0)
1403   Записывает в Name значение FString::Printf(TEXT("%s (ID=%u)"), *InTrack->GetNameFromHandler(), InTrack->GetID())
1407 Записывает в Bitrate значение InTrack->GetBitrateInfo().MaxBitrate ? InTrack->GetBitrateInfo().MaxBitrate : InTrack->GetBitrateInfo().AvgBitrate
1411 Если (Bitrate == 0)
1413   Выбор ветви — switch(CodecInformation.GetStreamType())
1415     Ветка EStreamType::Video
1416       Записывает в Bitrate значение 1 * 1024 * 1024
1417       Выходит из ближайшего цикла или switch — break;
1418     Ветка EStreamType::Audio
1419       Записывает в Bitrate значение 64 * 1024
1420       Выходит из ближайшего цикла или switch — break;
1421     Ветка EStreamType::Subtitle
1422       Записывает в Bitrate значение 8 * 1024
1423       Выходит из ближайшего цикла или switch — break;
1424     Ветка default
1426       Записывает в Bitrate значение 32 * 1024
1427       Выходит из ближайшего цикла или switch — break;
1430 Если (!CodecInformation.GetBitrate())
1432   Вызывает CodecInformation.SetBitrate(Bitrate)
1436 Возвращает FErrorDetail()
```

<a id="sym-447320"></a>

## Electra::FManifestMP4Internal::FManifestMP4Internal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 28 · prototype

```
Electra::FManifestMP4Internal::FManifestMP4Internal(IPlayerSessionServices * InPlayerSessionServices)
```

[Разбор связанной реализации](symbols-0448.md#sym-447264)

<a id="sym-447321"></a>

## Electra::FManifestMP4Internal::~FManifestMP4Internal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 29 · prototype

```
Electra::FManifestMP4Internal::~FManifestMP4Internal()
```

[Разбор связанной реализации](symbols-0448.md#sym-447265)

<a id="sym-447322"></a>

## Electra::FManifestMP4Internal::Build

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 31 · prototype

```
FErrorDetail Electra::FManifestMP4Internal::Build(TSharedPtrTS<IParserISO14496_12> MP4Parser,const FString & URL,const HTTP::FConnectionInfo & InConnectionInfo)
```

[Разбор связанной реализации](symbols-0448.md#sym-447266)

<a id="sym-447323"></a>

## Electra::FManifestMP4Internal::GetMediaFormatType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 33 · prototype

```
EMediaFormatType Electra::FManifestMP4Internal::GetMediaFormatType() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447268)

<a id="sym-447324"></a>

## Electra::FManifestMP4Internal::ReloadsPlaylistPeriodically

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 34 · prototype

```
bool Electra::FManifestMP4Internal::ReloadsPlaylistPeriodically() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447269)

<a id="sym-447325"></a>

## Electra::FManifestMP4Internal::SupportsMultipleTracksPerKind

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 35 · prototype

```
bool Electra::FManifestMP4Internal::SupportsMultipleTracksPerKind() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447270)

<a id="sym-447326"></a>

## Electra::FManifestMP4Internal::OrderOfTracksCanChangeDynamically

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 36 · prototype

```
bool Electra::FManifestMP4Internal::OrderOfTracksCanChangeDynamically() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447271)

<a id="sym-447327"></a>

## Electra::FManifestMP4Internal::GetPresentationType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 37 · prototype

```
EType Electra::FManifestMP4Internal::GetPresentationType() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447272)

<a id="sym-447328"></a>

## Electra::FManifestMP4Internal::GetReplayType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 38 · function

```
EReplayEventType Electra::FManifestMP4Internal::GetReplayType() const
```

AST · строки 38–39

```
39 Возвращает IManifest::EReplayEventType::NoReplay
```

<a id="sym-447329"></a>

## Electra::FManifestMP4Internal::GetLowLatencyDescriptor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 40 · function

```
TSharedPtrTS<const FLowLatencyDescriptor> Electra::FManifestMP4Internal::GetLowLatencyDescriptor() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 40–41

```
41 Возвращает nullptr
```

<a id="sym-447330"></a>

## Electra::FManifestMP4Internal::CalculateCurrentLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 42 · function

```
FTimeValue Electra::FManifestMP4Internal::CalculateCurrentLiveLatency(const FTimeValue & InCurrentPlaybackPosition,const FTimeValue & InEncoderLatency,bool bViaLatencyElement) const
```

Возвращает результат FTimeValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–43

```
43 Возвращает FTimeValue()
```

<a id="sym-447331"></a>

## Electra::FManifestMP4Internal::GetAnchorTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 44 · function

```
FTimeValue Electra::FManifestMP4Internal::GetAnchorTime() const
```

Возвращает результат FTimeValue::GetZero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–45

```
45 Возвращает FTimeValue::GetZero()
```

<a id="sym-447332"></a>

## Electra::FManifestMP4Internal::GetTotalTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 46 · function

```
FTimeRange Electra::FManifestMP4Internal::GetTotalTimeRange() const
```

AST · строки 46–47

```
47 Возвращает MediaAsset.IsValid() ? MediaAsset->GetTimeRange() : FTimeRange()
```

<a id="sym-447333"></a>

## Electra::FManifestMP4Internal::GetSeekableTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 48 · function

```
FTimeRange Electra::FManifestMP4Internal::GetSeekableTimeRange() const
```

Возвращает результат GetTotalTimeRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–52

```
51 Возвращает GetTotalTimeRange()
```

<a id="sym-447334"></a>

## Electra::FManifestMP4Internal::GetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 53 · prototype

```
FTimeRange Electra::FManifestMP4Internal::GetPlaybackRange(EPlaybackRangeType InRangeType) const
```

[Разбор связанной реализации](symbols-0448.md#sym-447275)

<a id="sym-447335"></a>

## Electra::FManifestMP4Internal::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 54 · function

```
FTimeValue Electra::FManifestMP4Internal::GetDuration() const
```

AST · строки 54–55

```
55 Возвращает MediaAsset.IsValid() ? MediaAsset->GetDuration() : FTimeValue()
```

<a id="sym-447336"></a>

## Electra::FManifestMP4Internal::GetDefaultStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 56 · function

```
FTimeValue Electra::FManifestMP4Internal::GetDefaultStartTime() const
```

AST · строки 56–57

```
57 Возвращает DefaultStartTime
```

<a id="sym-447337"></a>

## Electra::FManifestMP4Internal::ClearDefaultStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 58 · function

```
void Electra::FManifestMP4Internal::ClearDefaultStartTime()
```

Передаёт управление DefaultStartTime.SetToInvalid без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–59

```
59 Вызывает DefaultStartTime.SetToInvalid()
```

<a id="sym-447338"></a>

## Electra::FManifestMP4Internal::GetDefaultEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 60 · function

```
FTimeValue Electra::FManifestMP4Internal::GetDefaultEndTime() const
```

AST · строки 60–61

```
61 Возвращает DefaultEndTime
```

<a id="sym-447339"></a>

## Electra::FManifestMP4Internal::ClearDefaultEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 62 · function

```
void Electra::FManifestMP4Internal::ClearDefaultEndTime()
```

Передаёт управление DefaultEndTime.SetToInvalid без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–63

```
63 Вызывает DefaultEndTime.SetToInvalid()
```

<a id="sym-447340"></a>

## Electra::FManifestMP4Internal::GetTrackMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 64 · prototype

```
void Electra::FManifestMP4Internal::GetTrackMetadata(TArray<FTrackMetadata> & OutMetadata,EStreamType StreamType) const
```

[Разбор связанной реализации](symbols-0448.md#sym-447273)

<a id="sym-447341"></a>

## Electra::FManifestMP4Internal::UpdateRunningMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 65 · prototype

```
void Electra::FManifestMP4Internal::UpdateRunningMetaData(TSharedPtrTS<FMetadataParser> InUpdatedMetaData)
```

[Разбор связанной реализации](symbols-0448.md#sym-447274)

<a id="sym-447342"></a>

## Electra::FManifestMP4Internal::GetMinBufferTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 66 · prototype

```
FTimeValue Electra::FManifestMP4Internal::GetMinBufferTime() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447276)

<a id="sym-447343"></a>

## Electra::FManifestMP4Internal::GetDesiredLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 67 · function

```
FTimeValue Electra::FManifestMP4Internal::GetDesiredLiveLatency() const
```

Возвращает результат FTimeValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–68

```
68 Возвращает FTimeValue()
```

<a id="sym-447344"></a>

## Electra::FManifestMP4Internal::GetLiveEdgePlayMode

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 69 · function

```
ELiveEdgePlayMode Electra::FManifestMP4Internal::GetLiveEdgePlayMode() const
```

AST · строки 69–70

```
70 Возвращает IManifest::ELiveEdgePlayMode::Never
```

<a id="sym-447345"></a>

## Electra::FManifestMP4Internal::GetPossiblePlaybackRates

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 71 · prototype

```
TRangeSet<double> Electra::FManifestMP4Internal::GetPossiblePlaybackRates(EPlayRateType InForType) const
```

[Разбор связанной реализации](symbols-0448.md#sym-447278)

<a id="sym-447346"></a>

## Electra::FManifestMP4Internal::GetProducerReferenceTimeInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 72 · prototype

```
TSharedPtrTS<IProducerReferenceTimeInfo> Electra::FManifestMP4Internal::GetProducerReferenceTimeInfo(int64 ID) const
```

[Разбор связанной реализации](symbols-0448.md#sym-447277)

<a id="sym-447347"></a>

## Electra::FManifestMP4Internal::UpdateDynamicRefetchCounter

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 73 · prototype

```
void Electra::FManifestMP4Internal::UpdateDynamicRefetchCounter()
```

[Разбор связанной реализации](symbols-0448.md#sym-447279)

<a id="sym-447348"></a>

## Electra::FManifestMP4Internal::PrepareForLooping

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 74 · function

```
void Electra::FManifestMP4Internal::PrepareForLooping(int32 InNumLoopsToAdd)
```

AST · строки 74–75

```
75 Пустое тело функции.
```

<a id="sym-447349"></a>

## Electra::FManifestMP4Internal::TriggerClockSync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 76 · prototype

```
void Electra::FManifestMP4Internal::TriggerClockSync(EClockSyncType InClockSyncType)
```

Реализация для этой записи пока не установлена.

<a id="sym-447350"></a>

## Electra::FManifestMP4Internal::TriggerPlaylistRefresh

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 77 · prototype

```
void Electra::FManifestMP4Internal::TriggerPlaylistRefresh()
```

[Разбор связанной реализации](symbols-0448.md#sym-447281)

<a id="sym-447351"></a>

## Electra::FManifestMP4Internal::ReachedStableBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 78 · function

```
void Electra::FManifestMP4Internal::ReachedStableBuffer()
```

AST · строки 78–79

```
79 Пустое тело функции.
```

<a id="sym-447352"></a>

## Electra::FManifestMP4Internal::CreateStreamReaderHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 81 · prototype

```
IStreamReader * Electra::FManifestMP4Internal::CreateStreamReaderHandler()
```

[Разбор связанной реализации](symbols-0448.md#sym-447282)

<a id="sym-447353"></a>

## Electra::FManifestMP4Internal::FindPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 82 · prototype

```
FResult Electra::FManifestMP4Internal::FindPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

[Разбор связанной реализации](symbols-0448.md#sym-447283)

<a id="sym-447354"></a>

## Electra::FManifestMP4Internal::FindNextPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 83 · prototype

```
FResult Electra::FManifestMP4Internal::FindNextPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,TSharedPtrTS<const IStreamSegment> CurrentSegment)
```

[Разбор связанной реализации](symbols-0448.md#sym-447284)

<a id="sym-447355"></a>

## Electra::FManifestMP4Internal::FRepresentationMP4::~FRepresentationMP4

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 89 · prototype

```
Electra::FManifestMP4Internal::FRepresentationMP4::~FRepresentationMP4()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-447356"></a>

## Electra::FManifestMP4Internal::FRepresentationMP4::CreateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 91 · prototype

```
FErrorDetail Electra::FManifestMP4Internal::FRepresentationMP4::CreateFrom(const IParserISO14496_12::ITrack * InTrack,const FString & URL)
```

[Разбор связанной реализации](symbols-0448.md#sym-447319)

<a id="sym-447357"></a>

## Electra::FManifestMP4Internal::FRepresentationMP4::GetUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 93 · function

```
FString Electra::FManifestMP4Internal::FRepresentationMP4::GetUniqueIdentifier() const
```

AST · строки 93–94

```
94 Возвращает UniqueIdentifier
```

<a id="sym-447358"></a>

## Electra::FManifestMP4Internal::FRepresentationMP4::GetCodecInformation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 95 · function

```
const FStreamCodecInformation & Electra::FManifestMP4Internal::FRepresentationMP4::GetCodecInformation() const
```

Границы Ctags · строки 95–96

```
96 Возвращает CodecInformation
```

<a id="sym-447359"></a>

## Electra::FManifestMP4Internal::FRepresentationMP4::GetBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 97 · function

```
int32 Electra::FManifestMP4Internal::FRepresentationMP4::GetBitrate() const
```

AST · строки 97–98

```
98 Возвращает Bitrate
```

<a id="sym-447360"></a>

## Electra::FManifestMP4Internal::FRepresentationMP4::GetQualityIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 99 · function

```
int32 Electra::FManifestMP4Internal::FRepresentationMP4::GetQualityIndex() const
```

AST · строки 99–100

```
100 Возвращает 0
```

<a id="sym-447361"></a>

## Electra::FManifestMP4Internal::FRepresentationMP4::CanBePlayed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 101 · function

```
bool Electra::FManifestMP4Internal::FRepresentationMP4::CanBePlayed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–102

```
102 Возвращает true
```

<a id="sym-447362"></a>

## Electra::FManifestMP4Internal::FRepresentationMP4::GetName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 104 · function

```
const FString & Electra::FManifestMP4Internal::FRepresentationMP4::GetName() const
```

Границы Ctags · строки 104–105

```
105 Возвращает Name
```

<a id="sym-447363"></a>

## Electra::FManifestMP4Internal::FAdaptationSetMP4::~FAdaptationSetMP4

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 119 · prototype

```
Electra::FManifestMP4Internal::FAdaptationSetMP4::~FAdaptationSetMP4()
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-447364"></a>

## Electra::FManifestMP4Internal::FAdaptationSetMP4::CreateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 121 · prototype

```
FErrorDetail Electra::FManifestMP4Internal::FAdaptationSetMP4::CreateFrom(const IParserISO14496_12::ITrack * InTrack,const FString & URL)
```

[Разбор связанной реализации](symbols-0448.md#sym-447318)

<a id="sym-447365"></a>

## Electra::FManifestMP4Internal::FAdaptationSetMP4::GetUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 123 · function

```
FString Electra::FManifestMP4Internal::FAdaptationSetMP4::GetUniqueIdentifier() const
```

AST · строки 123–124

```
124 Возвращает UniqueIdentifier
```

<a id="sym-447366"></a>

## Electra::FManifestMP4Internal::FAdaptationSetMP4::GetListOfCodecs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 125 · function

```
FString Electra::FManifestMP4Internal::FAdaptationSetMP4::GetListOfCodecs() const
```

AST · строки 125–126

```
126 Возвращает CodecRFC6381
```

<a id="sym-447367"></a>

## Electra::FManifestMP4Internal::FAdaptationSetMP4::GetLanguageTag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 127 · function

```
const BCP47::FLanguageTag & Electra::FManifestMP4Internal::FAdaptationSetMP4::GetLanguageTag() const
```

Границы Ctags · строки 127–128

```
128 Возвращает LanguageTag
```

<a id="sym-447368"></a>

## Electra::FManifestMP4Internal::FAdaptationSetMP4::GetNumberOfRepresentations

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 129 · function

```
int32 Electra::FManifestMP4Internal::FAdaptationSetMP4::GetNumberOfRepresentations() const
```

AST · строки 129–130

```
130 Возвращает Representation.IsValid() ? 1 : 0
```

<a id="sym-447369"></a>

## Electra::FManifestMP4Internal::FAdaptationSetMP4::IsLowLatencyEnabled

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 131 · function

```
bool Electra::FManifestMP4Internal::FAdaptationSetMP4::IsLowLatencyEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 131–132

```
132 Возвращает false
```

<a id="sym-447370"></a>

## Electra::FManifestMP4Internal::FAdaptationSetMP4::GetRepresentationByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 133 · function

```
TSharedPtrTS<IPlaybackAssetRepresentation> Electra::FManifestMP4Internal::FAdaptationSetMP4::GetRepresentationByIndex(int32 RepresentationIndex) const
```

AST · строки 133–134

```
134 Возвращает RepresentationIndex == 0 ? Representation : TSharedPtrTS<IPlaybackAssetRepresentation>()
```

<a id="sym-447371"></a>

## Electra::FManifestMP4Internal::FAdaptationSetMP4::GetRepresentationByUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 135 · function

```
TSharedPtrTS<IPlaybackAssetRepresentation> Electra::FManifestMP4Internal::FAdaptationSetMP4::GetRepresentationByUniqueIdentifier(const FString & InUniqueIdentifier) const
```

AST · строки 135–136

```
136 Возвращает Representation.IsValid() && Representation->GetUniqueIdentifier() == InUniqueIdentifier ? Representation : TSharedPtrTS<IPlaybackAssetRepresentation>()
```

<a id="sym-447372"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::FTimelineAssetMP4

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 147 · function

```
Electra::FManifestMP4Internal::FTimelineAssetMP4::FTimelineAssetMP4()
```

AST · строки 147–149

```
148 Инициализирует — : PlayerSessionServices(nullptr)
149 Пустое тело функции.
```

<a id="sym-447373"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::~FTimelineAssetMP4

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 151 · prototype

```
Electra::FManifestMP4Internal::FTimelineAssetMP4::~FTimelineAssetMP4()
```

Явное объявление · строки 151–151

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-447374"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::Build

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 153 · prototype

```
FErrorDetail Electra::FManifestMP4Internal::FTimelineAssetMP4::Build(IPlayerSessionServices * InPlayerSessionServices,TSharedPtrTS<IParserISO14496_12> MP4Parser,const FString & URL)
```

[Разбор связанной реализации](symbols-0448.md#sym-447308)

<a id="sym-447375"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::GetTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 155 · function

```
FTimeRange Electra::FManifestMP4Internal::FTimelineAssetMP4::GetTimeRange() const
```

AST · строки 155–161

```
157 Объявляет — FTimeRange tr;
158 Вызывает tr.Start.SetToZero()
159 Записывает в tr.End значение GetDuration()
160 Возвращает tr
```

<a id="sym-447376"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 163 · function

```
FTimeValue Electra::FManifestMP4Internal::FTimelineAssetMP4::GetDuration() const
```

AST · строки 163–166

```
165 Возвращает LongestTrackDuration
```

<a id="sym-447377"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::GetAssetIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 168 · function

```
FString Electra::FManifestMP4Internal::FTimelineAssetMP4::GetAssetIdentifier() const
```

Возвращает результат FString с аргументами "mp4-asset.0". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–169

```
169 Возвращает FString("mp4-asset.0")
```

<a id="sym-447378"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::GetUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 170 · function

```
FString Electra::FManifestMP4Internal::FTimelineAssetMP4::GetUniqueIdentifier() const
```

Возвращает результат FString с аргументами "mp4-media.0". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–171

```
171 Возвращает FString("mp4-media.0")
```

<a id="sym-447379"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::GetNumberOfAdaptationSets

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 172 · function

```
int32 Electra::FManifestMP4Internal::FTimelineAssetMP4::GetNumberOfAdaptationSets(EStreamType OfStreamType) const
```

AST · строки 172–185

```
174 Выбор ветви — switch(OfStreamType)
176   Ветка EStreamType::Video
177     Возвращает VideoAdaptationSets.Num()
178   Ветка EStreamType::Audio
179     Возвращает AudioAdaptationSets.Num()
180   Ветка EStreamType::Subtitle
181     Возвращает SubtitleAdaptationSets.Num()
182   Ветка default
183     Возвращает 0
```

<a id="sym-447380"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::GetAdaptationSetByTypeAndIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 186 · function

```
TSharedPtrTS<IPlaybackAssetAdaptationSet> Electra::FManifestMP4Internal::FTimelineAssetMP4::GetAdaptationSetByTypeAndIndex(EStreamType OfStreamType,int32 AdaptationSetIndex) const
```

AST · строки 186–198

```
188 Выбор ветви — switch(OfStreamType)
190   Ветка EStreamType::Video
191     Возвращает AdaptationSetIndex < VideoAdaptationSets.Num() ? VideoAdaptationSets[AdaptationSetIndex] : TSharedPtrTS<IPlaybackAssetAdaptationSet>()
192   Ветка EStreamType::Audio
193     Возвращает AdaptationSetIndex < AudioAdaptationSets.Num() ? AudioAdaptationSets[AdaptationSetIndex] : TSharedPtrTS<IPlaybackAssetAdaptationSet>()
194   Ветка EStreamType::Subtitle
195     Возвращает AdaptationSetIndex < SubtitleAdaptationSets.Num() ? SubtitleAdaptationSets[AdaptationSetIndex] : TSharedPtrTS<IPlaybackAssetAdaptationSet>()
197 Возвращает TSharedPtrTS<IPlaybackAssetAdaptationSet>()
```

<a id="sym-447381"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::GetMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 200 · function

```
void Electra::FManifestMP4Internal::FTimelineAssetMP4::GetMetaData(TArray<FTrackMetadata> & OutMetadata,EStreamType StreamType) const
```

AST · строки 200–233

```
202 Цикл — for(int32 i=0, iMax=GetNumberOfAdaptationSets(StreamType); i<iMax; ++i)
204   Объявляет — TSharedPtrTS<FAdaptationSetMP4> AdaptSet = StaticCastSharedPtr<FAdaptationSetMP4>(GetAdaptationSetByTypeAndIndex(StreamType, i));
205   Если (AdaptSet.IsValid())
207     Объявляет — FTrackMetadata tm;
208     Записывает в tm.ID значение AdaptSet->GetUniqueIdentifier()
209     Записывает в tm.LanguageTagRFC5646 значение AdaptSet->GetLanguageTag()
210     Записывает в tm.Kind значение i==0 ? TEXT("main") : TEXT("translation")
212     Цикл — for(int32 j=0, jMax=AdaptSet->GetNumberOfRepresentations(); j<jMax; ++j)
214       Объявляет — TSharedPtrTS<FRepresentationMP4> Repr = StaticCastSharedPtr<FRepresentationMP4>(AdaptSet->GetRepresentationByIndex(j));
215       Если (Repr.IsValid())
217         Объявляет — FStreamMetadata sd;
218         Записывает в sd.Bandwidth значение Repr->GetBitrate()
219         Записывает в sd.CodecInformation значение Repr->GetCodecInformation()
220         Записывает в sd.ID значение Repr->GetUniqueIdentifier()
222         Записывает в tm.HighestBandwidth значение sd.Bandwidth
223         Записывает в tm.HighestBandwidthCodec значение sd.CodecInformation
225         Записывает в tm.Label значение Repr->GetName()
227         Вызывает tm.StreamDetails.Emplace(MoveTemp(sd))
230     Вызывает OutMetadata.Emplace(MoveTemp(tm))
```

<a id="sym-447382"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::UpdateRunningMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 235 · function

```
void Electra::FManifestMP4Internal::FTimelineAssetMP4::UpdateRunningMetaData(const FString & InKindOfValue,const FVariant & InNewValue)
```

AST · строки 235–236

```
236 Пустое тело функции.
```

<a id="sym-447383"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::GetStartingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 238 · prototype

```
FResult Electra::FManifestMP4Internal::FTimelineAssetMP4::GetStartingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType,int64 AtAbsoluteFilePos)
```

[Разбор связанной реализации](symbols-0448.md#sym-447312)

<a id="sym-447384"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::GetNextSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 239 · prototype

```
FResult Electra::FManifestMP4Internal::FTimelineAssetMP4::GetNextSegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options)
```

[Разбор связанной реализации](symbols-0448.md#sym-447313)

<a id="sym-447385"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::GetRetrySegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 240 · prototype

```
FResult Electra::FManifestMP4Internal::FTimelineAssetMP4::GetRetrySegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options,bool bReplaceWithFillerData)
```

[Разбор связанной реализации](symbols-0448.md#sym-447314)

<a id="sym-447386"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::GetLoopingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 241 · prototype

```
FResult Electra::FManifestMP4Internal::FTimelineAssetMP4::GetLoopingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

[Разбор связанной реализации](symbols-0448.md#sym-447315)

<a id="sym-447387"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::GetAverageSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 243 · prototype

```
void Electra::FManifestMP4Internal::FTimelineAssetMP4::GetAverageSegmentDuration(FTimeValue & OutAverageSegmentDuration,const FString & AdaptationSetID,const FString & RepresentationID)
```

[Разбор связанной реализации](symbols-0448.md#sym-447316)

<a id="sym-447388"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::GetMoovBoxParser

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 244 · prototype

```
TSharedPtrTS<IParserISO14496_12> Electra::FManifestMP4Internal::FTimelineAssetMP4::GetMoovBoxParser()
```

[Разбор связанной реализации](symbols-0448.md#sym-447317)

<a id="sym-447389"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::GetMediaURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 245 · function

```
const FString & Electra::FManifestMP4Internal::FTimelineAssetMP4::GetMediaURL() const
```

Границы Ctags · строки 245–248

```
247 Возвращает MediaURL
```

<a id="sym-447390"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::FPlayRangeEndInfo::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 253 · function

```
void Electra::FManifestMP4Internal::FTimelineAssetMP4::FPlayRangeEndInfo::Clear()
```

AST · строки 253–258

```
255 Вызывает Time.SetToInvalid()
256 Вызывает FileOffsetsPerTrackID.Empty()
257 Записывает в TotalFileEndOffset значение -1
```

<a id="sym-447391"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::UpdatePlayRangeEndInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 264 · prototype

```
void Electra::FManifestMP4Internal::FTimelineAssetMP4::UpdatePlayRangeEndInfo(const FTimeValue & PlayRangeEndTime)
```

[Разбор связанной реализации](symbols-0448.md#sym-447311)

<a id="sym-447392"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::LimitSegmentDownloadSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 265 · prototype

```
void Electra::FManifestMP4Internal::FTimelineAssetMP4::LimitSegmentDownloadSize(TSharedPtrTS<IStreamSegment> & InOutSegment)
```

[Разбор связанной реализации](symbols-0448.md#sym-447310)

<a id="sym-447393"></a>

## Electra::FManifestMP4Internal::FTimelineAssetMP4::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 266 · prototype

```
void Electra::FManifestMP4Internal::FTimelineAssetMP4::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

[Разбор связанной реализации](symbols-0448.md#sym-447309)

<a id="sym-447394"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::FPlayPeriodMP4

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 284 · prototype

```
Electra::FManifestMP4Internal::FPlayPeriodMP4::FPlayPeriodMP4(TSharedPtrTS<FTimelineAssetMP4> InMediaAsset)
```

Реализация для этой записи пока не установлена.

<a id="sym-447395"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::~FPlayPeriodMP4

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 285 · prototype

```
Electra::FManifestMP4Internal::FPlayPeriodMP4::~FPlayPeriodMP4()
```

[Разбор связанной реализации](symbols-0448.md#sym-447286)

<a id="sym-447396"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::SetStreamPreferences

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 286 · prototype

```
void Electra::FManifestMP4Internal::FPlayPeriodMP4::SetStreamPreferences(EStreamType ForStreamType,const FStreamSelectionAttributes & StreamAttributes)
```

[Разбор связанной реализации](symbols-0448.md#sym-447287)

<a id="sym-447397"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::GetReadyState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 287 · prototype

```
EReadyState Electra::FManifestMP4Internal::FPlayPeriodMP4::GetReadyState()
```

[Разбор связанной реализации](symbols-0448.md#sym-447289)

<a id="sym-447398"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::Load

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 288 · prototype

```
void Electra::FManifestMP4Internal::FPlayPeriodMP4::Load()
```

[Разбор связанной реализации](symbols-0448.md#sym-447290)

<a id="sym-447399"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::PrepareForPlay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 289 · prototype

```
void Electra::FManifestMP4Internal::FPlayPeriodMP4::PrepareForPlay()
```

[Разбор связанной реализации](symbols-0448.md#sym-447291)

<a id="sym-447400"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::GetDefaultStartingBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 290 · prototype

```
int64 Electra::FManifestMP4Internal::FPlayPeriodMP4::GetDefaultStartingBitrate() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447288)

<a id="sym-447401"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::GetSelectedStreamBufferSourceInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 291 · prototype

```
TSharedPtrTS<FBufferSourceInfo> Electra::FManifestMP4Internal::FPlayPeriodMP4::GetSelectedStreamBufferSourceInfo(EStreamType StreamType)
```

[Разбор связанной реализации](symbols-0448.md#sym-447292)

<a id="sym-447402"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::GetSelectedAdaptationSetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 292 · prototype

```
FString Electra::FManifestMP4Internal::FPlayPeriodMP4::GetSelectedAdaptationSetID(EStreamType StreamType)
```

[Разбор связанной реализации](symbols-0448.md#sym-447293)

<a id="sym-447403"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::ChangeTrackStreamPreference

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 293 · prototype

```
ETrackChangeResult Electra::FManifestMP4Internal::FPlayPeriodMP4::ChangeTrackStreamPreference(EStreamType ForStreamType,const FStreamSelectionAttributes & StreamAttributes)
```

[Разбор связанной реализации](symbols-0448.md#sym-447294)

<a id="sym-447404"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::GetMediaAsset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 294 · prototype

```
TSharedPtrTS<ITimelineMediaAsset> Electra::FManifestMP4Internal::FPlayPeriodMP4::GetMediaAsset() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447298)

<a id="sym-447405"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::SelectStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 295 · prototype

```
void Electra::FManifestMP4Internal::FPlayPeriodMP4::SelectStream(const FString & AdaptationSetID,const FString & RepresentationID,int32 QualityIndex,int32 MaxQualityIndex)
```

[Разбор связанной реализации](symbols-0448.md#sym-447299)

<a id="sym-447406"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::TriggerInitSegmentPreload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 296 · prototype

```
void Electra::FManifestMP4Internal::FPlayPeriodMP4::TriggerInitSegmentPreload(const TArray<FInitSegmentPreload> & InitSegmentsToPreload)
```

[Разбор связанной реализации](symbols-0448.md#sym-447300)

<a id="sym-447407"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::GetStartingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 297 · prototype

```
FResult Electra::FManifestMP4Internal::FPlayPeriodMP4::GetStartingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

[Разбор связанной реализации](symbols-0448.md#sym-447301)

<a id="sym-447408"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::GetContinuationSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 298 · prototype

```
FResult Electra::FManifestMP4Internal::FPlayPeriodMP4::GetContinuationSegment(TSharedPtrTS<IStreamSegment> & OutSegment,EStreamType StreamType,const FPlayerSequenceState & LoopState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

[Разбор связанной реализации](symbols-0448.md#sym-447302)

<a id="sym-447409"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::GetNextSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 299 · prototype

```
FResult Electra::FManifestMP4Internal::FPlayPeriodMP4::GetNextSegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options)
```

[Разбор связанной реализации](symbols-0448.md#sym-447305)

<a id="sym-447410"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::GetRetrySegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 300 · prototype

```
FResult Electra::FManifestMP4Internal::FPlayPeriodMP4::GetRetrySegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options,bool bReplaceWithFillerData)
```

[Разбор связанной реализации](symbols-0448.md#sym-447306)

<a id="sym-447411"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::GetLoopingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 301 · prototype

```
FResult Electra::FManifestMP4Internal::FPlayPeriodMP4::GetLoopingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

[Разбор связанной реализации](symbols-0448.md#sym-447303)

<a id="sym-447412"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::IncreaseSegmentFetchDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 302 · prototype

```
void Electra::FManifestMP4Internal::FPlayPeriodMP4::IncreaseSegmentFetchDelay(const FTimeValue & IncreaseAmount)
```

[Разбор связанной реализации](symbols-0448.md#sym-447304)

<a id="sym-447413"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::GetAverageSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 303 · prototype

```
void Electra::FManifestMP4Internal::FPlayPeriodMP4::GetAverageSegmentDuration(FTimeValue & OutAverageSegmentDuration,const FString & AdaptationSetID,const FString & RepresentationID)
```

[Разбор связанной реализации](symbols-0448.md#sym-447307)

<a id="sym-447414"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::SelectInitialStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 306 · prototype

```
void Electra::FManifestMP4Internal::FPlayPeriodMP4::SelectInitialStream(EStreamType StreamType)
```

[Разбор связанной реализации](symbols-0448.md#sym-447295)

<a id="sym-447415"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::SelectMetadataForAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 307 · prototype

```
TSharedPtrTS<FTrackMetadata> Electra::FManifestMP4Internal::FPlayPeriodMP4::SelectMetadataForAttributes(EStreamType StreamType,const FStreamSelectionAttributes & InAttributes)
```

[Разбор связанной реализации](symbols-0448.md#sym-447296)

<a id="sym-447416"></a>

## Electra::FManifestMP4Internal::FPlayPeriodMP4::MakeBufferSourceInfoFromMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 308 · prototype

```
void Electra::FManifestMP4Internal::FPlayPeriodMP4::MakeBufferSourceInfoFromMetadata(EStreamType StreamType,TSharedPtrTS<FBufferSourceInfo> & OutBufferSourceInfo,TSharedPtrTS<FTrackMetadata> InMetadata)
```

[Разбор связанной реализации](symbols-0448.md#sym-447297)

<a id="sym-447417"></a>

## Electra::FManifestMP4Internal::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 323 · prototype

```
void Electra::FManifestMP4Internal::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

[Разбор связанной реализации](symbols-0448.md#sym-447267)

<a id="sym-447418"></a>

## Electra::FManifestMP4Internal::GetURLFragmentComponents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 325 · function

```
const TArray<FURL_RFC3986::FQueryParam> & Electra::FManifestMP4Internal::GetURLFragmentComponents() const
```

Границы Ctags · строки 325–328

```
327 Возвращает URLFragmentComponents
```

<a id="sym-447419"></a>

## Electra::FManifestMP4Internal::SetURLFragmentComponents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 330 · function

```
void Electra::FManifestMP4Internal::SetURLFragmentComponents(TArray<FURL_RFC3986::FQueryParam> InURLFragmentComponents)
```

AST · строки 330–333

```
332 Записывает в URLFragmentComponents значение MoveTemp(InURLFragmentComponents)
```

<a id="sym-447420"></a>

## Electra::FManifestMP4Internal::GetURLFragmentComponents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/ManifestMP4.h, строка 335 · function

```
const TArray<FURL_RFC3986::FQueryParam> & Electra::FManifestMP4Internal::GetURLFragmentComponents()
```

Границы Ctags · строки 335–338

```
337 Возвращает URLFragmentComponents
```

<a id="sym-447421"></a>

## Electra::FPlaylistReaderMP4::FPlaylistReaderMP4

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 38 · prototype

```
Electra::FPlaylistReaderMP4::FPlaylistReaderMP4()
```

[Разбор связанной реализации](symbols-0448.md#sym-447444)

<a id="sym-447422"></a>

## Electra::FPlaylistReaderMP4::Initialize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 39 · prototype

```
void Electra::FPlaylistReaderMP4::Initialize(IPlayerSessionServices * PlayerSessionServices)
```

[Разбор связанной реализации](symbols-0448.md#sym-447448)

<a id="sym-447423"></a>

## Electra::FPlaylistReaderMP4::~FPlaylistReaderMP4

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 41 · prototype

```
Electra::FPlaylistReaderMP4::~FPlaylistReaderMP4()
```

[Разбор связанной реализации](symbols-0448.md#sym-447445)

<a id="sym-447424"></a>

## Electra::FPlaylistReaderMP4::GetMediaFormatType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 43 · function

```
EMediaFormatType Electra::FPlaylistReaderMP4::GetMediaFormatType() const
```

AST · строки 43–44

```
44 Возвращает EMediaFormatType::ISOBMFF
```

<a id="sym-447425"></a>

## Electra::FPlaylistReaderMP4::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 45 · prototype

```
void Electra::FPlaylistReaderMP4::Close()
```

[Разбор связанной реализации](symbols-0448.md#sym-447449)

<a id="sym-447426"></a>

## Electra::FPlaylistReaderMP4::HandleOnce

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 46 · prototype

```
void Electra::FPlaylistReaderMP4::HandleOnce()
```

[Разбор связанной реализации](symbols-0448.md#sym-447450)

<a id="sym-447427"></a>

## Electra::FPlaylistReaderMP4::GetPlaylistType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 54 · function

```
const FString & Electra::FPlaylistReaderMP4::GetPlaylistType() const
```

Границы Ctags · строки 54–58

```
56 Объявляет — static FString Type("mp4");
57 Возвращает Type
```

<a id="sym-447428"></a>

## Electra::FPlaylistReaderMP4::LoadAndParse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 66 · prototype

```
void Electra::FPlaylistReaderMP4::LoadAndParse(const FString & InURL,const Playlist::FReplayEventParams & InReplayEventParams)
```

[Разбор связанной реализации](symbols-0448.md#sym-447455)

Комментарий исходника

```
Loads and parses the playlist.

@param URL URL of the playlist to load
@param InReplayEventParams URL fragments pertaining to replay event which have been removed from the source URL
```

<a id="sym-447429"></a>

## Electra::FPlaylistReaderMP4::GetURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 73 · prototype

```
FString Electra::FPlaylistReaderMP4::GetURL() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447446)

Комментарий исходника

```
Returns the URL from which the playlist was loaded (or supposed to be loaded).

@return The playlist URL
```

<a id="sym-447430"></a>

## Electra::FPlaylistReaderMP4::GetManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 80 · prototype

```
TSharedPtrTS<IManifest> Electra::FPlaylistReaderMP4::GetManifest()
```

[Разбор связанной реализации](symbols-0448.md#sym-447447)

Комментарий исходника

```
Returns an interface to the manifest created from the loaded mp4 playlists.

@return A shared manifest interface pointer.
```

<a id="sym-447431"></a>

## Electra::FPlaylistReaderMP4::ReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 84 · prototype

```
int64 Electra::FPlaylistReaderMP4::ReadData(void * IntoBuffer,int64 NumBytesToRead,int64 InFromOffset)
```

[Разбор связанной реализации](symbols-0448.md#sym-447464)

Комментарий исходника

```
Methods from IGenericDataReader
```

<a id="sym-447432"></a>

## Electra::FPlaylistReaderMP4::HasReachedEOF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 85 · prototype

```
bool Electra::FPlaylistReaderMP4::HasReachedEOF() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447465)

<a id="sym-447433"></a>

## Electra::FPlaylistReaderMP4::HasReadBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 86 · prototype

```
bool Electra::FPlaylistReaderMP4::HasReadBeenAborted() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447466)

<a id="sym-447434"></a>

## Electra::FPlaylistReaderMP4::GetCurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 87 · prototype

```
int64 Electra::FPlaylistReaderMP4::GetCurrentOffset() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447467)

<a id="sym-447435"></a>

## Electra::FPlaylistReaderMP4::GetTotalSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 88 · prototype

```
int64 Electra::FPlaylistReaderMP4::GetTotalSize() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447468)

<a id="sym-447436"></a>

## Electra::FPlaylistReaderMP4::OnFoundBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 90 · prototype

```
IParserISO14496_12::IBoxCallback::EParseContinuation Electra::FPlaylistReaderMP4::OnFoundBox(IParserISO14496_12::FBoxType Box,int64 BoxSizeInBytes,int64 FileDataOffset,int64 BoxDataOffset)
```

[Разбор связанной реализации](symbols-0448.md#sym-447469)

Комментарий исходника

```
Methods from IParserISO14496_12::IBoxCallback
```

<a id="sym-447437"></a>

## Electra::FPlaylistReaderMP4::OnEndOfBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 91 · prototype

```
IParserISO14496_12::IBoxCallback::EParseContinuation Electra::FPlaylistReaderMP4::OnEndOfBox(IParserISO14496_12::FBoxType Box,int64 BoxSizeInBytes,int64 FileDataOffset,int64 BoxDataOffset)
```

[Разбор связанной реализации](symbols-0448.md#sym-447470)

<a id="sym-447438"></a>

## Electra::FPlaylistReaderMP4::StartWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 93 · prototype

```
void Electra::FPlaylistReaderMP4::StartWorkerThread()
```

[Разбор связанной реализации](symbols-0448.md#sym-447451)

<a id="sym-447439"></a>

## Electra::FPlaylistReaderMP4::StopWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 94 · prototype

```
void Electra::FPlaylistReaderMP4::StopWorkerThread()
```

[Разбор связанной реализации](symbols-0448.md#sym-447452)

<a id="sym-447440"></a>

## Electra::FPlaylistReaderMP4::WorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 95 · prototype

```
void Electra::FPlaylistReaderMP4::WorkerThread()
```

[Разбор связанной реализации](symbols-0448.md#sym-447456)

<a id="sym-447441"></a>

## Electra::FPlaylistReaderMP4::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 97 · prototype

```
void Electra::FPlaylistReaderMP4::PostError(const FString & Message,uint16 Code,UEMediaError Error=UEMEDIA_ERROR_OK)
```

[Разбор связанной реализации](symbols-0448.md#sym-447453)

<a id="sym-447442"></a>

## Electra::FPlaylistReaderMP4::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 98 · prototype

```
void Electra::FPlaylistReaderMP4::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

[Разбор связанной реализации](symbols-0448.md#sym-447454)

<a id="sym-447443"></a>

## Electra::IPlaylistReaderMP4::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 124 · function

```
TSharedPtrTS<IPlaylistReader> Electra::IPlaylistReaderMP4::Create(IPlayerSessionServices * PlayerSessionServices)
```

AST · строки 124–132

```
126 Объявляет — TSharedPtrTS<FPlaylistReaderMP4> PlaylistReader = MakeSharedTS<FPlaylistReaderMP4>();
127 Если (PlaylistReader)
129   Вызывает PlaylistReader->Initialize(PlayerSessionServices)
131 Возвращает PlaylistReader
```

<a id="sym-447444"></a>

## Electra::FPlaylistReaderMP4::FPlaylistReaderMP4

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 139 · function

```
Electra::FPlaylistReaderMP4::FPlaylistReaderMP4()
```

AST · строки 139–142

```
140 Инициализирует — : FMediaThread("ElectraPlayer::MP4 Playlist")
141 Пустое тело функции.
```

<a id="sym-447445"></a>

## Electra::FPlaylistReaderMP4::~FPlaylistReaderMP4

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 144 · function

```
Electra::FPlaylistReaderMP4::~FPlaylistReaderMP4()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает Close()
```

<a id="sym-447446"></a>

## Electra::FPlaylistReaderMP4::GetURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 149 · function

```
FString Electra::FPlaylistReaderMP4::GetURL() const
```

AST · строки 149–152

```
151 Возвращает MainPlaylistURL
```

<a id="sym-447447"></a>

## Electra::FPlaylistReaderMP4::GetManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 154 · function

```
TSharedPtrTS<IManifest> Electra::FPlaylistReaderMP4::GetManifest()
```

AST · строки 154–157

```
156 Возвращает Manifest
```

<a id="sym-447448"></a>

## Electra::FPlaylistReaderMP4::Initialize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 159 · function

```
void Electra::FPlaylistReaderMP4::Initialize(IPlayerSessionServices * InPlayerSessionServices)
```

Выполняет присваивание PlayerSessionServices из InPlayerSessionServices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–162

```
161 Записывает в PlayerSessionServices значение InPlayerSessionServices
```

<a id="sym-447449"></a>

## Electra::FPlaylistReaderMP4::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 164 · function

```
void Electra::FPlaylistReaderMP4::Close()
```

AST · строки 164–168

```
166 Записывает в bAbort значение true
167 Вызывает StopWorkerThread()
```

<a id="sym-447450"></a>

## Electra::FPlaylistReaderMP4::HandleOnce

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 170 · function

```
void Electra::FPlaylistReaderMP4::HandleOnce()
```

AST · строки 170–174

```
171 Пустое тело функции.
```

<a id="sym-447451"></a>

## Electra::FPlaylistReaderMP4::StartWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 176 · function

```
void Electra::FPlaylistReaderMP4::StartWorkerThread()
```

AST · строки 176–181

```
178 Вызывает check(!bIsWorkerThreadStarted)
179 Вызывает ThreadStart(FMediaRunnable::FStartDelegate::CreateRaw(this, &FPlaylistReaderMP4::WorkerThread))
180 Записывает в bIsWorkerThreadStarted значение true
```

<a id="sym-447452"></a>

## Electra::FPlaylistReaderMP4::StopWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 183 · function

```
void Electra::FPlaylistReaderMP4::StopWorkerThread()
```

AST · строки 183–192

```
185 Если (bIsWorkerThreadStarted)
187   Вызывает WorkerThreadQuitSignal.Signal()
188   Вызывает ThreadWaitDone()
189   Вызывает ThreadReset()
190   Записывает в bIsWorkerThreadStarted значение false
```

<a id="sym-447453"></a>

## Electra::FPlaylistReaderMP4::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 194 · function

```
void Electra::FPlaylistReaderMP4::PostError(const FString & InMessage,uint16 InCode,UEMediaError InError)
```

AST · строки 194–206

```
196 Вызывает LastErrorDetail.Clear()
197 Вызывает LastErrorDetail.SetError(InError != UEMEDIA_ERROR_OK ? InError : UEMEDIA_ERROR_DETAIL)
198 Вызывает LastErrorDetail.SetFacility(Facility::EFacility::MP4PlaylistReader)
199 Вызывает LastErrorDetail.SetCode(InCode)
200 Вызывает LastErrorDetail.SetMessage(InMessage)
201 Вызывает check(PlayerSessionServices)
202 Если (PlayerSessionServices)
204   Вызывает PlayerSessionServices->PostError(LastErrorDetail)
```

<a id="sym-447454"></a>

## Electra::FPlaylistReaderMP4::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 208 · function

```
void Electra::FPlaylistReaderMP4::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

AST · строки 208–214

```
210 Если (PlayerSessionServices)
212   Вызывает PlayerSessionServices->PostLog(Facility::EFacility::MP4PlaylistReader, Level, Message)
```

<a id="sym-447455"></a>

## Electra::FPlaylistReaderMP4::LoadAndParse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 216 · function

```
void Electra::FPlaylistReaderMP4::LoadAndParse(const FString & InURL,const Playlist::FReplayEventParams & InReplayEventParams)
```

AST · строки 216–224

```
218 Объявляет — FURL_RFC3986 UrlParser;
219 Вызывает UrlParser.Parse(InURL)
220 Записывает в MainPlaylistURL значение UrlParser.Get(true, false)
221 Записывает в URLFragment значение UrlParser.GetFragment()
223 Вызывает StartWorkerThread()
```

<a id="sym-447456"></a>

## Electra::FPlaylistReaderMP4::WorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 227 · function

```
void Electra::FPlaylistReaderMP4::WorkerThread()
```

AST · строки 227–336

```
229 Вызывает LLM_SCOPE(ELLMTag::ElectraPlayer)
231 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_MP4_PlaylistWorker)
232 Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, MP4_PlaylistWorker)
234 Объявляет — const TArray<uint32> StopAfterBoxes { MP4Utilities::MakeBoxAtom('m','o','o','v') };
235 Объявляет — const TArray<uint32> ReadBoxes { MP4Utilities::MakeBoxAtom('f','t','y','p'), MP4Utilities::MakeBoxAtom('m','o','o','v') };
236 Объявляет — const TArray<uint32> FirstBoxes { MP4Utilities::MakeBoxAtom('f','t','y','p'), MP4Utilities::MakeBoxAtom('s','t','y','p'), MP4Utilities::MakeBoxAtom('s','i','d','x'), MP4Utilities::MakeBoxAtom('f','r','e','e'), MP4Utilities::MakeBoxAtom('s','k','i','p') };
237 Объявляет — UtilsMP4::FMP4RootBoxLocator BoxLocator;
238 Объявляет — TArray<UtilsMP4::FMP4RootBoxLocator::FBoxInfo> BoxInfos;
239 Объявляет — TArray<HTTP::FHTTPHeader> ReqHeaders;
240 Объявляет — bool bGotBoxes = BoxLocator.LocateRootBoxes(BoxInfos, PlayerSessionServices->GetHTTPManager(), MainPlaylistURL, ReqHeaders, FirstBoxes, StopAfterBoxes, ReadBoxes, UtilsMP4::FMP4RootBoxLocator::FCancellationCheckDelegate::CreateLambda([&]() { return bAbort; }));
244 Объявляет — bool bHasErrored = BoxLocator.DidDownloadFail();
245 Записывает в ConnectionInfo значение BoxLocator.GetConnectionInfo()
246 Если (!BoxLocator.GetErrorMessage().IsEmpty())
248   Вызывает PostError(BoxLocator.GetErrorMessage(), ERRCODE_MP4_INVALID_FILE, UEMEDIA_ERROR_FORMAT_ERROR)
252 Объявляет — const int32 Attempt = 1;
254 Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistDownloadMessage::Create(&ConnectionInfo, Playlist::EListType::Main, Playlist::ELoadType::Initial, Attempt))
256 Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistLoadedMessage::Create(LastErrorDetail, &ConnectionInfo, Playlist::EListType::Main, Playlist::ELoadType::Initial, Attempt))
258 Если (!bAbort && (!bGotBoxes || bHasErrored))
261   Если (ConnectionInfo.StatusInfo.ErrorDetail.IsError())
263     Вызывает PostError(FString::Printf(TEXT("%s while downloading \"%s\""), *ConnectionInfo.StatusInfo.ErrorDetail.GetMessage(), *ConnectionInfo.EffectiveURL), ERRCODE_MP4_DOWNLOAD_ERROR, UEMEDIA_ERROR_READ_ERROR)
266 Иначе
266   Если (bGotBoxes && !bAbort && !bHasErrored)
269     Если (BoxInfos.ContainsByPredicate([InType=MP4Utilities::MakeBoxAtom('f','t','y','p')](const UtilsMP4::FMP4RootBoxLocator::FBoxInfo& InBox){return InBox.Type == InType;}) && BoxInfos.ContainsByPredicate([InType=MP4Utilities::MakeBoxAtom('m','o','o','v')](const UtilsMP4::FMP4RootBoxLocator::FBoxInfo& InBox){return InBox.Type == InType;}))
272       Если (BoxInfos.ContainsByPredicate([InType=MP4Utilities::MakeBoxAtom('m','d','a','t')](const UtilsMP4::FMP4RootBoxLocator::FBoxInfo& InBox){return InBox.Type == InType;}))
274         Вызывает LogMessage(IInfoLog::ELevel::Info, FString::Printf(TEXT("The mp4 at \"%s\" is not fast-startable. Consider moving the 'moov' box in front of the 'mdat' for faster startup times."), *ConnectionInfo.EffectiveURL))
277       Записывает в MP4Parser значение IParserISO14496_12::CreateParser()
280       Записывает в ParseBuffer значение BoxInfos.FindByPredicate([InType=MP4Utilities::MakeBoxAtom('f','t','y','p')](const UtilsMP4::FMP4RootBoxLocator::FBoxInfo& InBox){return InBox.Type == InType;})->DataBuffer
281       Записывает в ParsePos значение 0
282       Записывает в ParseBufferSize значение ParseBuffer->Num()
283       Объявляет — UEMediaError parseError = MP4Parser->ParseHeader(this, this, PlayerSessionServices, nullptr);
285       Если (parseError == UEMEDIA_ERROR_OK || parseError == UEMEDIA_ERROR_END_OF_STREAM)
287         Записывает в ParseBuffer значение BoxInfos.FindByPredicate([InType=MP4Utilities::MakeBoxAtom('m','o','o','v')](const UtilsMP4::FMP4RootBoxLocator::FBoxInfo& InBox){return InBox.Type == InType;})->DataBuffer
288         Записывает в ParsePos значение 0
289         Записывает в ParseBufferSize значение ParseBuffer->Num()
290         Записывает в parseError значение MP4Parser->ParseHeader(this, this, PlayerSessionServices, nullptr)
292       Если (parseError == UEMEDIA_ERROR_OK || parseError == UEMEDIA_ERROR_END_OF_STREAM)
295         Записывает в parseError значение MP4Parser->PrepareTracks(PlayerSessionServices, TSharedPtrTS<const IParserISO14496_12>())
296         Если (parseError == UEMEDIA_ERROR_OK)
298           Вызывает MP4Parser->ResolveTimecodeTracks(PlayerSessionServices, IParserISO14496_12::FCancellationCheckDelegate::CreateLambda([&]() { return bAbort; }))
303           Записывает в Manifest значение MakeSharedTS<FManifestMP4Internal>(PlayerSessionServices)
305           Объявляет — TArray<FURL_RFC3986::FQueryParam> URLFragmentComponents;
306           Вызывает FURL_RFC3986::GetQueryParams(URLFragmentComponents, URLFragment, false)
307           Вызывает Manifest->SetURLFragmentComponents(MoveTemp(URLFragmentComponents))
309           Записывает в LastErrorDetail значение Manifest->Build(MP4Parser, MainPlaylistURL, ConnectionInfo)
312           Вызывает PlayerSessionServices->ValidateMainPlaylistCustomProperty(GetPlaylistType(), MainPlaylistURL, TArray<FElectraHTTPStreamHeader>(), IPlayerSessionServices::FPlaylistProperty())
315           Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistLoadedMessage::Create(LastErrorDetail, &ConnectionInfo, Playlist::EListType::Variant, Playlist::ELoadType::Initial, Attempt))
317         Иначе
319           Вызывает PostError(FString::Printf(TEXT("Failed to parse tracks in mp4 \"%s\" with error %u"), *ConnectionInfo.EffectiveURL, parseError), ERRCODE_MP4_INVALID_FILE, UEMEDIA_ERROR_FORMAT_ERROR)
322       Иначе
324         Вызывает PostError(FString::Printf(TEXT("Failed to parse mp4 \"%s\" with error %u"), *ConnectionInfo.EffectiveURL, parseError), ERRCODE_MP4_INVALID_FILE, UEMEDIA_ERROR_FORMAT_ERROR)
327     Иначе
330       Вызывает PostError(FString::Printf(TEXT("No ftyp or moov box found in \"%s\". This is not a valid file."), *ConnectionInfo.EffectiveURL), ERRCODE_MP4_INVALID_FILE, UEMEDIA_ERROR_FORMAT_ERROR)
335 Вызывает WorkerThreadQuitSignal.Wait()
```

<a id="sym-447457"></a>

## Electra::FPlaylistReaderMP4::WorkerThread::__anon5d98d6810102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 241 · function

```
Electra::FPlaylistReaderMP4::WorkerThread::__anon5d98d6810102()
```

Лямбда AST · строки 241–243

```
240 Захват лямбды — [&]
242 Возвращает bAbort
```

<a id="sym-447458"></a>

## Electra::FPlaylistReaderMP4::WorkerThread::__anon5d98d6810202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 269 · function

```
Electra::FPlaylistReaderMP4::WorkerThread::__anon5d98d6810202(const UtilsMP4::FMP4RootBoxLocator::FBoxInfo& InBox)
```

Лямбда AST · строки 269–269

```
269 Захват лямбды — [InType=MP4Utilities::MakeBoxAtom('f','t','y','p')]
269 Возвращает InBox.Type == InType
```

<a id="sym-447459"></a>

## Electra::FPlaylistReaderMP4::WorkerThread::__anon5d98d6810302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 270 · function

```
Electra::FPlaylistReaderMP4::WorkerThread::__anon5d98d6810302(const UtilsMP4::FMP4RootBoxLocator::FBoxInfo& InBox)
```

Лямбда AST · строки 270–270

```
270 Захват лямбды — [InType=MP4Utilities::MakeBoxAtom('m','o','o','v')]
270 Возвращает InBox.Type == InType
```

<a id="sym-447460"></a>

## Electra::FPlaylistReaderMP4::WorkerThread::__anon5d98d6810402

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 272 · function

```
Electra::FPlaylistReaderMP4::WorkerThread::__anon5d98d6810402(const UtilsMP4::FMP4RootBoxLocator::FBoxInfo& InBox)
```

Лямбда AST · строки 272–272

```
272 Захват лямбды — [InType=MP4Utilities::MakeBoxAtom('m','d','a','t')]
272 Возвращает InBox.Type == InType
```

<a id="sym-447461"></a>

## Electra::FPlaylistReaderMP4::WorkerThread::__anon5d98d6810502

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 280 · function

```
Electra::FPlaylistReaderMP4::WorkerThread::__anon5d98d6810502(const UtilsMP4::FMP4RootBoxLocator::FBoxInfo& InBox)
```

Лямбда AST · строки 280–280

```
280 Захват лямбды — [InType=MP4Utilities::MakeBoxAtom('f','t','y','p')]
280 Возвращает InBox.Type == InType
```

<a id="sym-447462"></a>

## Electra::FPlaylistReaderMP4::WorkerThread::__anon5d98d6810602

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 287 · function

```
Electra::FPlaylistReaderMP4::WorkerThread::__anon5d98d6810602(const UtilsMP4::FMP4RootBoxLocator::FBoxInfo& InBox)
```

Лямбда AST · строки 287–287

```
287 Захват лямбды — [InType=MP4Utilities::MakeBoxAtom('m','o','o','v')]
287 Возвращает InBox.Type == InType
```

<a id="sym-447463"></a>

## Electra::FPlaylistReaderMP4::WorkerThread::__anon5d98d6810702

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 299 · function

```
Electra::FPlaylistReaderMP4::WorkerThread::__anon5d98d6810702()
```

Лямбда AST · строки 299–301

```
298 Захват лямбды — [&]
300 Возвращает bAbort
```

<a id="sym-447464"></a>

## Electra::FPlaylistReaderMP4::ReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 353 · function

```
int64 Electra::FPlaylistReaderMP4::ReadData(void * IntoBuffer,int64 NumBytesToRead,int64 InFromOffset)
```

AST · строки 353–369

```
356 Вызывает check(ParseBuffer.IsValid())
358 Если (ParsePos >= ParseBufferSize)
360   Возвращает 0
362 Объявляет — const uint8* Src = ParseBuffer->GetLinearReadData() + ParsePos;
363 Если (IntoBuffer)
365   Вызывает FMemory::Memcpy(IntoBuffer, Src, NumBytesToRead)
367 Обновляет ParsePos операцией += с NumBytesToRead
368 Возвращает NumBytesToRead
```

<a id="sym-447465"></a>

## Electra::FPlaylistReaderMP4::HasReachedEOF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 376 · function

```
bool Electra::FPlaylistReaderMP4::HasReachedEOF() const
```

Результат определяет оператор >= для левого операнда ParsePos и правого операнда ParseBufferSize.

AST · строки 376–379

```
378 Возвращает ParsePos >= ParseBufferSize
```

<a id="sym-447466"></a>

## Electra::FPlaylistReaderMP4::HasReadBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 386 · function

```
bool Electra::FPlaylistReaderMP4::HasReadBeenAborted() const
```

AST · строки 386–389

```
388 Возвращает bAbort
```

<a id="sym-447467"></a>

## Electra::FPlaylistReaderMP4::GetCurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 398 · function

```
int64 Electra::FPlaylistReaderMP4::GetCurrentOffset() const
```

AST · строки 398–401

```
400 Возвращает ParsePos
```

<a id="sym-447468"></a>

## Electra::FPlaylistReaderMP4::GetTotalSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 403 · function

```
int64 Electra::FPlaylistReaderMP4::GetTotalSize() const
```

AST · строки 403–407

```
405 Вызывает check(!"this should not be called")
406 Возвращает -1
```

<a id="sym-447469"></a>

## Electra::FPlaylistReaderMP4::OnFoundBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 410 · function

```
IParserISO14496_12::IBoxCallback::EParseContinuation Electra::FPlaylistReaderMP4::OnFoundBox(IParserISO14496_12::FBoxType Box,int64 BoxSizeInBytes,int64 FileDataOffset,int64 BoxDataOffset)
```

AST · строки 410–413

```
412 Возвращает IParserISO14496_12::IBoxCallback::EParseContinuation::Continue
```

<a id="sym-447470"></a>

## Electra::FPlaylistReaderMP4::OnEndOfBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.cpp, строка 415 · function

```
IParserISO14496_12::IBoxCallback::EParseContinuation Electra::FPlaylistReaderMP4::OnEndOfBox(IParserISO14496_12::FBoxType Box,int64 BoxSizeInBytes,int64 FileDataOffset,int64 BoxDataOffset)
```

AST · строки 415–418

```
417 Возвращает IParserISO14496_12::IBoxCallback::EParseContinuation::Stop
```

<a id="sym-447471"></a>

## Electra::IPlaylistReaderMP4::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.h, строка 16 · prototype

```
TSharedPtrTS<IPlaylistReader> Electra::IPlaylistReaderMP4::Create(IPlayerSessionServices * PlayerSessionServices)
```

[Разбор связанной реализации](symbols-0448.md#sym-447443)

<a id="sym-447472"></a>

## Electra::IPlaylistReaderMP4::~IPlaylistReaderMP4

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/PlaylistReaderMP4.h, строка 18 · prototype

```
Electra::IPlaylistReaderMP4::~IPlaylistReaderMP4()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-447473"></a>

## Electra::FStreamSegmentRequestMP4::FStreamSegmentRequestMP4

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 28 · function

```
Electra::FStreamSegmentRequestMP4::FStreamSegmentRequestMP4()
```

AST · строки 28–43

```
30 Записывает в PrimaryStreamType значение EStreamType::Video
31 Записывает в FileStartOffset значение -1
32 Записывает в FileEndOffset значение -1
33 Записывает в SegmentInternalSize значение -1
34 Записывает в Bitrate значение 0
35 Записывает в PlaybackSequenceID значение ~0U
36 Записывает в bStartingOnMOOF значение false
37 Записывает в bIsFirstSegment значение false
38 Записывает в bIsLastSegment значение false
39 Записывает в bAllTracksAtEOS значение false
40 Записывает в TimestampSequenceIndex значение 0
41 Записывает в CurrentIteratorBytePos значение 0
42 Записывает в NumOverallRetries значение 0
```

<a id="sym-447474"></a>

## Electra::FStreamSegmentRequestMP4::~FStreamSegmentRequestMP4

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 45 · function

```
Electra::FStreamSegmentRequestMP4::~FStreamSegmentRequestMP4()
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-447475"></a>

## Electra::FStreamSegmentRequestMP4::SetPlaybackSequenceID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 49 · function

```
void Electra::FStreamSegmentRequestMP4::SetPlaybackSequenceID(uint32 InPlaybackSequenceID)
```

Выполняет присваивание PlaybackSequenceID из InPlaybackSequenceID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–52

```
51 Записывает в PlaybackSequenceID значение InPlaybackSequenceID
```

<a id="sym-447476"></a>

## Electra::FStreamSegmentRequestMP4::GetPlaybackSequenceID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 54 · function

```
uint32 Electra::FStreamSegmentRequestMP4::GetPlaybackSequenceID() const
```

AST · строки 54–57

```
56 Возвращает PlaybackSequenceID
```

<a id="sym-447477"></a>

## Electra::FStreamSegmentRequestMP4::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 59 · function

```
EStreamType Electra::FStreamSegmentRequestMP4::GetType() const
```

AST · строки 59–62

```
61 Возвращает PrimaryStreamType
```

<a id="sym-447478"></a>

## Electra::FStreamSegmentRequestMP4::SetExecutionDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 64 · function

```
void Electra::FStreamSegmentRequestMP4::SetExecutionDelay(const FTimeValue & UTCNow,const FTimeValue & ExecutionDelay)
```

AST · строки 64–67

```
65 Пустое тело функции.
```

<a id="sym-447479"></a>

## Electra::FStreamSegmentRequestMP4::GetExecuteAtUTCTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 69 · function

```
FTimeValue Electra::FStreamSegmentRequestMP4::GetExecuteAtUTCTime() const
```

Возвращает результат FTimeValue::GetInvalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–73

```
72 Возвращает FTimeValue::GetInvalid()
```

<a id="sym-447480"></a>

## Electra::FStreamSegmentRequestMP4::GetDependentStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 75 · function

```
void Electra::FStreamSegmentRequestMP4::GetDependentStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutDependentStreams) const
```

AST · строки 75–87

```
79 Цикл — for(int32 i=0; i<DependentStreamTypes.Num(); ++i)
81   Объявляет — FStreamSegmentRequestMP4* DepReq = new FStreamSegmentRequestMP4(*this);
82   Записывает в DepReq->PrimaryStreamType значение DependentStreamTypes[i]
83   Вызывает DepReq->DependentStreamTypes.Empty()
84   Объявляет — TSharedPtrTS<IStreamSegment> p(DepReq);
85   Вызывает OutDependentStreams.Push(p)
```

<a id="sym-447481"></a>

## Electra::FStreamSegmentRequestMP4::GetRequestedStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 89 · function

```
void Electra::FStreamSegmentRequestMP4::GetRequestedStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutRequestedStreams)
```

AST · строки 89–93

```
91 Вызывает OutRequestedStreams.Empty()
92 Вызывает OutRequestedStreams.Emplace(SharedThis(this))
```

<a id="sym-447482"></a>

## Electra::FStreamSegmentRequestMP4::GetEndedStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 96 · function

```
void Electra::FStreamSegmentRequestMP4::GetEndedStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutAlreadyEndedStreams)
```

AST · строки 96–111

```
98 Вызывает OutAlreadyEndedStreams.Empty()
99 Если (bAllTracksAtEOS)
101   Вызывает OutAlreadyEndedStreams.Push(SharedThis(this))
102   Цикл — for(int32 i=0; i<DependentStreamTypes.Num(); ++i)
104     Объявляет — FStreamSegmentRequestMP4* DepReq = new FStreamSegmentRequestMP4;
106     Записывает в DepReq->PrimaryStreamType значение DependentStreamTypes[i]
107     Объявляет — TSharedPtrTS<IStreamSegment> p(DepReq);
108     Вызывает OutAlreadyEndedStreams.Push(p)
```

<a id="sym-447483"></a>

## Electra::FStreamSegmentRequestMP4::GetFirstPTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 113 · function

```
FTimeValue Electra::FStreamSegmentRequestMP4::GetFirstPTS() const
```

AST · строки 113–118

```
115 Объявляет — FTimeValue First(EarliestPTS > FirstPTS ? EarliestPTS : FirstPTS);
116 Вызывает First.SetSequenceIndex(TimestampSequenceIndex)
117 Возвращает First
```

<a id="sym-447484"></a>

## Electra::FStreamSegmentRequestMP4::GetTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 120 · function

```
FTimeRange Electra::FStreamSegmentRequestMP4::GetTimeRange() const
```

AST · строки 120–128

```
122 Объявляет — FTimeRange tr;
123 Записывает в tr.Start значение FirstPTS
124 Записывает в tr.End значение FirstPTS + SegmentDuration
125 Вызывает tr.Start.SetSequenceIndex(TimestampSequenceIndex)
126 Вызывает tr.End.SetSequenceIndex(TimestampSequenceIndex)
127 Возвращает tr
```

<a id="sym-447485"></a>

## Electra::FStreamSegmentRequestMP4::GetQualityIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 130 · function

```
int32 Electra::FStreamSegmentRequestMP4::GetQualityIndex() const
```

AST · строки 130–134

```
133 Возвращает 0
```

<a id="sym-447486"></a>

## Electra::FStreamSegmentRequestMP4::GetBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 136 · function

```
int32 Electra::FStreamSegmentRequestMP4::GetBitrate() const
```

AST · строки 136–139

```
138 Возвращает Bitrate
```

<a id="sym-447487"></a>

## Electra::FStreamSegmentRequestMP4::GetDownloadStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 141 · function

```
void Electra::FStreamSegmentRequestMP4::GetDownloadStats(Metrics::FSegmentDownloadStats & OutStats) const
```

Выполняет присваивание OutStats из DownloadStats. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–144

```
143 Записывает в OutStats значение DownloadStats
```

<a id="sym-447488"></a>

## Electra::FStreamReaderMP4::FStreamReaderMP4

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 153 · function

```
Electra::FStreamReaderMP4::FStreamReaderMP4()
```

AST · строки 153–159

```
155 Записывает в bIsStarted значение false
156 Записывает в bTerminate значение false
157 Записывает в bRequestCanceled значение false
158 Записывает в bHasErrored значение false
```

<a id="sym-447489"></a>

## Electra::FStreamReaderMP4::~FStreamReaderMP4

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 161 · function

```
Electra::FStreamReaderMP4::~FStreamReaderMP4()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает Close()
```

<a id="sym-447490"></a>

## Electra::FStreamReaderMP4::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 166 · function

```
UEMediaError Electra::FStreamReaderMP4::Create(IPlayerSessionServices * InPlayerSessionService,const CreateParam & InCreateParam)
```

AST · строки 166–182

```
168 Если (!InCreateParam.MemoryProvider || !InCreateParam.EventListener)
170   Возвращает UEMEDIA_ERROR_BAD_ARGUMENTS
173 Записывает в PlayerSessionServices значение InPlayerSessionService
174 Записывает в Parameters значение InCreateParam
175 Записывает в bTerminate значение false
176 Записывает в bIsStarted значение true
178 Вызывает ThreadSetName("ElectraPlayer::MP4 streamer")
179 Вызывает ThreadStart(FMediaRunnable::FStartDelegate::CreateRaw(this, &FStreamReaderMP4::WorkerThread))
181 Возвращает UEMEDIA_ERROR_OK
```

<a id="sym-447491"></a>

## Electra::FStreamReaderMP4::LoadsMultiplexedTracksSequentially

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 184 · function

```
bool Electra::FStreamReaderMP4::LoadsMultiplexedTracksSequentially()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 184–187

```
186 Возвращает true
```

<a id="sym-447492"></a>

## Electra::FStreamReaderMP4::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 189 · function

```
void Electra::FStreamReaderMP4::Close()
```

AST · строки 189–207

```
191 Если (bIsStarted)
193   Записывает в bIsStarted значение false
195   Объявляет — TSharedPtrTS<FStreamSegmentRequestMP4> Request = CurrentRequest;
196   Если (Request.IsValid())
200   Вызывает CancelRequests()
201   Записывает в bTerminate значение true
202   Вызывает WorkSignal.Signal()
203   Вызывает ThreadWaitDone()
204   Вызывает ThreadReset()
205   Вызывает CurrentRequest.Reset()
```

<a id="sym-447493"></a>

## Electra::FStreamReaderMP4::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 210 · function

```
void Electra::FStreamReaderMP4::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

Передаёт управление PlayerSessionServices->PostLog с аргументами Facility::EFacility::MP4StreamReader, Level, Message. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает PlayerSessionServices->PostLog(Facility::EFacility::MP4StreamReader, Level, Message)
```

<a id="sym-447494"></a>

## Electra::FStreamReaderMP4::AddRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 215 · function

```
IStreamReader::EAddResult Electra::FStreamReaderMP4::AddRequest(uint32 CurrentPlaybackSequenceID,TSharedPtrTS<IStreamSegment> InRequest)
```

AST · строки 215–234

```
217 Объявляет — TSharedPtrTS<FStreamSegmentRequestMP4> Request = CurrentRequest;
218 Если (Request.IsValid())
220   Вызывает check(!"why is the handler busy??")
221   Возвращает IStreamReader::EAddResult::TryAgainLater
223 Записывает в Request значение StaticCastSharedPtr<FStreamSegmentRequestMP4>(InRequest)
224 Вызывает Request->SetPlaybackSequenceID(CurrentPlaybackSequenceID)
225 Записывает в bRequestCanceled значение false
226 Записывает в bHasErrored значение false
228 Если (!Request->bAllTracksAtEOS)
230   Записывает в CurrentRequest значение Request
231   Вызывает WorkSignal.Signal()
233 Возвращает EAddResult::Added
```

<a id="sym-447495"></a>

## Electra::FStreamReaderMP4::CancelRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 236 · function

```
void Electra::FStreamReaderMP4::CancelRequest(EStreamType StreamType,bool bSilent)
```

AST · строки 236–239

```
237 Пустое тело функции.
```

<a id="sym-447496"></a>

## Electra::FStreamReaderMP4::CancelRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 241 · function

```
void Electra::FStreamReaderMP4::CancelRequests()
```

AST · строки 241–245

```
243 Записывает в bRequestCanceled значение true
244 Вызывает ReadBuffer.Abort()
```

<a id="sym-447497"></a>

## Electra::FStreamReaderMP4::HasBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 247 · function

```
bool Electra::FStreamReaderMP4::HasBeenAborted() const
```

AST · строки 247–250

```
249 Возвращает bRequestCanceled || ReadBuffer.bAbort
```

<a id="sym-447498"></a>

## Electra::FStreamReaderMP4::HasErrored

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 252 · function

```
bool Electra::FStreamReaderMP4::HasErrored() const
```

AST · строки 252–255

```
254 Возвращает bHasErrored
```

<a id="sym-447499"></a>

## Electra::FStreamReaderMP4::HTTPProgressCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 257 · function

```
int32 Electra::FStreamReaderMP4::HTTPProgressCallback(const IElectraHttpManager::FRequest * InRequest)
```

AST · строки 257–261

```
260 Возвращает HasBeenAborted() ? 1 : 0
```

<a id="sym-447500"></a>

## Electra::FStreamReaderMP4::HTTPCompletionCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 263 · function

```
void Electra::FStreamReaderMP4::HTTPCompletionCallback(const IElectraHttpManager::FRequest * InRequest)
```

AST · строки 263–270

```
265 Записывает в bHasErrored значение InRequest->ConnectionInfo.StatusInfo.ErrorDetail.IsError()
266 Если (bHasErrored)
268   Вызывает ReadBuffer.SetHasErrored()
```

<a id="sym-447501"></a>

## Electra::FStreamReaderMP4::HandleRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 272 · function

```
void Electra::FStreamReaderMP4::HandleRequest()
```

AST · строки 272–712

```
274 Объявляет — TSharedPtrTS<FStreamSegmentRequestMP4> Request = CurrentRequest;
275 Объявляет — FString ParsingErrorMessage;
277 Объявляет — FManifestMP4Internal::FTimelineAssetMP4* TimelineAsset = static_cast<FManifestMP4Internal::FTimelineAssetMP4*>(Request->MediaAsset.Get());
280 Вызывает ActiveTrackMap.Reset()
285 Операция — struct FPlaylistTrackMetadata { EStreamType Type; FString Kind; BCP47::FLanguageTag LanguageTag; FString PeriodID; FString AdaptationSetID; FString RepresentationID; int32 Bitrate; int32 Index; }
296 Объявляет — TMap<uint32, FPlaylistTrackMetadata> SelectedTrackMap;
297 Объявляет — const EStreamType TypesOfSupportedTracks[] = { EStreamType::Video, EStreamType::Audio, EStreamType::Subtitle };
299 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_MP4_StreamReader)
300 Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, MP4_StreamReader)
301 Цикл — for(int32 nStrType=0; nStrType<UE_ARRAY_COUNT(TypesOfSupportedTracks); ++nStrType)
303   Объявляет — int32 NumAdapt = Request->MediaAsset->GetNumberOfAdaptationSets(TypesOfSupportedTracks[nStrType]);
304   Цикл — for(int32 nAdapt=0; nAdapt<NumAdapt; ++nAdapt)
306     Объявляет — TSharedPtrTS<IPlaybackAssetAdaptationSet> AdaptationSet = Request->MediaAsset->GetAdaptationSetByTypeAndIndex(TypesOfSupportedTracks[nStrType], nAdapt);
307     Объявляет — const BCP47::FLanguageTag& LanguageTag = AdaptationSet->GetLanguageTag();
308     Объявляет — FString AdaptID = AdaptationSet->GetUniqueIdentifier();
309     Объявляет — int32 NumRepr = AdaptationSet->GetNumberOfRepresentations();
310     Цикл — for(int32 nRepr=0; nRepr<NumRepr; ++nRepr)
312       Объявляет — TSharedPtrTS<IPlaybackAssetRepresentation> Representation = AdaptationSet->GetRepresentationByIndex(nRepr);
315       Объявляет — FString ReprID = Representation->GetUniqueIdentifier();
316       Объявляет — uint32 TrackId;
317       Вызывает LexFromString(TrackId, *ReprID)
318       Объявляет — FPlaylistTrackMetadata tmd;
319       Записывает в tmd.Type значение TypesOfSupportedTracks[nStrType]
320       Записывает в tmd.LanguageTag значение LanguageTag
321       Записывает в tmd.Kind значение nRepr == 0 ? TEXT("main") : TEXT("translation")
322       Записывает в tmd.PeriodID значение Request->MediaAsset->GetUniqueIdentifier()
323       Записывает в tmd.AdaptationSetID значение AdaptID
324       Записывает в tmd.RepresentationID значение ReprID
325       Записывает в tmd.Bitrate значение Representation->GetBitrate()
326       Записывает в tmd.Index значение nAdapt
327       Вызывает SelectedTrackMap.Emplace(TrackId, tmd)
334 Объявляет — Metrics::FSegmentDownloadStats& ds = Request->DownloadStats;
335 Записывает в ds.StatsID значение FMediaInterlockedIncrement(UniqueDownloadID)
337 Вызывает check(Request->PrimaryTrackIterator.IsValid() && Request->PrimaryTrackIterator->GetTrack())
338 Объявляет — uint32 PrimaryTrackID = Request->PrimaryTrackIterator->GetTrack()->GetID();
339 Объявляет — const FPlaylistTrackMetadata* PrimaryTrackMetadata = SelectedTrackMap.Find(PrimaryTrackID);
340 Вызывает check(PrimaryTrackMetadata)
341 Если (PrimaryTrackMetadata)
343   Записывает в ds.MediaAssetID значение PrimaryTrackMetadata->PeriodID
344   Записывает в ds.AdaptationSetID значение PrimaryTrackMetadata->AdaptationSetID
345   Записывает в ds.RepresentationID значение PrimaryTrackMetadata->RepresentationID
346   Записывает в ds.Bitrate значение PrimaryTrackMetadata->Bitrate
349 Вызывает ds.FailureReason.Empty()
350 Записывает в ds.bWasSuccessful значение true
351 Записывает в ds.bWasAborted значение false
352 Записывает в ds.bDidTimeout значение false
353 Записывает в ds.HTTPStatusCode значение 0
354 Записывает в ds.StreamType значение Request->GetType()
355 Записывает в ds.SegmentType значение Metrics::ESegmentType::Media
356 Записывает в ds.PresentationTime значение Request->FirstPTS.GetAsSeconds()
357 Записывает в ds.Duration значение Request->SegmentDuration.GetAsSeconds()
358 Записывает в ds.DurationDownloaded значение 0.0
359 Записывает в ds.DurationDelivered значение 0.0
360 Записывает в ds.TimeToFirstByte значение 0.0
361 Записывает в ds.TimeToDownload значение 0.0
362 Записывает в ds.ByteSize значение -1
363 Записывает в ds.NumBytesDownloaded значение 0
364 Записывает в ds.bInsertedFillerData значение false
365 Записывает в ds.URL.URL значение TimelineAsset->GetMediaURL()
366 Записывает в ds.bIsMissingSegment значение false
367 Записывает в ds.bParseFailure значение false
368 Записывает в ds.RetryNumber значение Request->NumOverallRetries
370 Вызывает Parameters.EventListener->OnFragmentOpen(Request)
372 Объявляет — TSharedPtrTS<IElectraHttpManager::FProgressListener> ProgressListener;
373 Записывает в ProgressListener значение MakeSharedTS<IElectraHttpManager::FProgressListener>()
374 Записывает в ProgressListener->CompletionDelegate значение IElectraHttpManager::FProgressListener::FCompletionDelegate::CreateRaw(this, &FStreamReaderMP4::HTTPCompletionCallback)
375 Записывает в ProgressListener->ProgressDelegate значение IElectraHttpManager::FProgressListener::FProgressDelegate::CreateRaw(this, &FStreamReaderMP4::HTTPProgressCallback)
377 Вызывает ReadBuffer.Reset()
378 Записывает в ReadBuffer.ReceiveBuffer значение MakeSharedTS<FWaitableBuffer>()
379 Вызывает ReadBuffer.SetCurrentPos(Request->FileStartOffset)
381 Объявляет — TSharedPtrTS<IElectraHttpManager::FRequest> HTTP(new IElectraHttpManager::FRequest);
382 Записывает в HTTP->Parameters.URL значение TimelineAsset->GetMediaURL()
383 Записывает в HTTP->Parameters.Range.Start значение Request->FileStartOffset
384 Записывает в HTTP->Parameters.Range.EndIncluding значение Request->FileEndOffset
386 Вызывает HTTP->Parameters.AcceptEncoding.Set(TEXT("identity"))
388 Записывает в HTTP->Parameters.ConnectTimeout значение PlayerSessionServices->GetOptionValue(MP4::OptionKeyMP4LoadConnectTimeout).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(1000 * 8))
389 Записывает в HTTP->Parameters.NoDataTimeout значение PlayerSessionServices->GetOptionValue(MP4::OptionKeyMP4LoadNoDataTimeout).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(1000 * 6))
392 Объявляет — int64 NumRequestedBytes = HTTP->Parameters.Range.GetNumberOfBytes();
394 Записывает в HTTP->ReceiveBuffer значение ReadBuffer.ReceiveBuffer
395 Записывает в HTTP->ProgressListener значение ProgressListener
396 Записывает в HTTP->ResponseCache значение PlayerSessionServices->GetHTTPResponseCache()
397 Вызывает PlayerSessionServices->GetHTTPManager()->AddRequest(HTTP, false)
400 Объявляет — FTimeValue DurationSuccessfullyDelivered(FTimeValue::GetZero());
401 Объявляет — FTimeValue DurationSuccessfullyRead(FTimeValue::GetZero());
402 Объявляет — bool bDone = false;
403 Объявляет — TSharedPtrTS<IParserISO14496_12::IAllTrackIterator> AllTrackIterator;
405 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_MP4_StreamReader)
406 Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, MP4_StreamReader)
407 Записывает в AllTrackIterator значение TimelineAsset->GetMoovBoxParser()->CreateAllTrackIteratorByFilePos(Request->FileStartOffset)
411 Объявляет — TSharedPtr<ElectraCDM::IMediaCDMDecrypter, ESPMode::ThreadSafe> Decrypter;
412 Если (Request->DrmClient.IsValid())
414   Если (Request->DrmClient->CreateDecrypter(Decrypter, FString()) != ElectraCDM::ECDMError::Success)
416     Записывает в bDone значение true
417     Записывает в bHasErrored значение true
418     Записывает в ds.FailureReason значение FString::Printf(TEXT("Failed to create decrypter for segment. %s"), *Request->DrmClient->GetLastErrorMessage())
419     Вызывает LogMessage(IInfoLog::ELevel::Error, ds.FailureReason)
423 Объявляет — uint32 PlaybackSequenceID = Request->GetPlaybackSequenceID();
424 Цикл с условием — while(!bDone && !HasErrored() && !HasBeenAborted() && !bTerminate)
426   Объявляет — auto UpdateSelectedTrack = [&SelectedTrackMap, &PlaybackSequenceID](const IParserISO14496_12::ITrackIterator* trkIt, TMap<uint32, FSelectedTrackData>& ActiveTrks) -> FSelectedTrackData& { const IParserISO14496_12::ITrack* Track = trkIt->GetTrack(); uint32 tkid = Track->GetID(); // Check if this track ID is already in our map of active tracks. FSelectedTrackData& st = ActiveTrks.FindOrAdd(tkid); if (!st.CSD.IsValid()) { TSharedPtrTS<FAccessUnit::CodecData> CSD(new FAccessUnit::CodecData); CSD->CodecSpecificData = Track->GetCodecSpecificData(); CSD->RawCSD = Track->GetCodecSpecificDataRAW(); CSD->ParsedInfo = Track->GetCodecInformation(); st.CSD = MoveTemp(CSD); } if (!st.BufferSourceInfo.IsValid()) { auto meta = MakeShared<FBufferSourceInfo, ESPMode::ThreadSafe>(); // Check if this track is in the list of selected tracks. const FPlaylistTrackMetadata* SelectedTrackMetadata = SelectedTrackMap.Find(tkid); if (SelectedTrackMetadata) { st.bIsSelectedTrack = true; st.StreamType = SelectedTrackMetadata->Type; st.Bitrate = SelectedTrackMetadata->Bitrate; if (st.CSD.IsValid()) { st.CSD->ParsedInfo.SetBitrate(st.Bitrate); } meta->Kind = SelectedTrackMetadata->Kind; meta->LanguageTag = SelectedTrackMetadata->LanguageTag; meta->Codec = st.CSD.IsValid() ? st.CSD->ParsedInfo.GetCodecName() : FString(); meta->PeriodID = SelectedTrackMetadata->PeriodID; meta->PeriodAdaptationSetID = SelectedTrackMetadata->PeriodID + TEXT(".") + SelectedTrackMetadata->AdaptationSetID; meta->HardIndex = SelectedTrackMetadata->Index; meta->PlaybackSequenceID = PlaybackSequenceID; } st.BufferSourceInfo = MoveTemp(meta); } return st; };
471   Объявляет — TArray<const IParserISO14496_12::ITrackIterator*> TracksAtEOS;
473   Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_MP4_StreamReader)
474   Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, MP4_StreamReader)
475   Вызывает AllTrackIterator->GetNewEOSTracks(TracksAtEOS)
476   Вызывает AllTrackIterator->ClearNewEOSTracks()
477   Цикл — for(int32 nTrk=0; nTrk<TracksAtEOS.Num(); ++nTrk)
479     Объявляет — const IParserISO14496_12::ITrackIterator* TrackIt = TracksAtEOS[nTrk];
480     Объявляет — FSelectedTrackData& SelectedTrack = UpdateSelectedTrack(TrackIt, ActiveTrackMap);
482     Если (SelectedTrack.bIsSelectedTrack)
484       Вызывает Parameters.EventListener->OnFragmentReachedEOS(SelectedTrack.StreamType, SelectedTrack.BufferSourceInfo)
490   Объявляет — const IParserISO14496_12::ITrackIterator* TrackIt = AllTrackIterator->Current();
491   Если (TrackIt)
493     Объявляет — FSelectedTrackData& SelectedTrack = UpdateSelectedTrack(TrackIt, ActiveTrackMap);
496     Объявляет — uint32 SampleNumber = TrackIt->GetSampleNumber();
497     Объявляет — int64 DTS = TrackIt->GetDTS();
498     Объявляет — int64 PTS = TrackIt->GetPTS();
499     Объявляет — int64 Duration = TrackIt->GetDuration();
500     Объявляет — uint32 Timescale = TrackIt->GetTimescale();
501     Объявляет — bool bIsSyncSample = TrackIt->IsSyncSample();
502     Объявляет — int64 SampleSize = TrackIt->GetSampleSize();
503     Объявляет — int64 SampleFileOffset = TrackIt->GetSampleFileOffset();
506     Записывает в Request->CurrentIteratorBytePos значение SampleFileOffset
509     Если (SampleFileOffset > ReadBuffer.GetCurrentPos())
511       Объявляет — int32 NumBytesToSkip = SampleFileOffset - ReadBuffer.GetCurrentPos();
512       Объявляет — int64 nr = ReadBuffer.ReadTo(nullptr, NumBytesToSkip);
513       Если (nr != NumBytesToSkip)
515         Записывает в bDone значение true
516         Выходит из ближайшего цикла или switch — break;
519     Иначе
519       Если (SampleFileOffset < ReadBuffer.GetCurrentPos())
521         Записывает в ds.bParseFailure значение true
522         Записывает в ParsingErrorMessage значение FString::Printf(TEXT("Segment parse error. Sample offset %lld for sample #%u in track %u is before the current read position at %lld"), (long long int)SampleFileOffset, SampleNumber, TrackIt->GetTrack()->GetID(), (long long int)ReadBuffer.GetCurrentPos())
523         Записывает в bHasErrored значение true
524         Выходит из ближайшего цикла или switch — break;
528     Если (SelectedTrack.bIsSelectedTrack)
531       Объявляет — FAccessUnit *AccessUnit = FAccessUnit::Create(Parameters.MemoryProvider);
532       Если (AccessUnit)
534         Записывает в AccessUnit->ESType значение SelectedTrack.StreamType
535         Вызывает AccessUnit->PTS.SetFromND(PTS, Timescale)
536         Вызывает AccessUnit->DTS.SetFromND(DTS, Timescale)
537         Вызывает AccessUnit->Duration.SetFromND(Duration, Timescale)
539         Записывает в AccessUnit->EarliestPTS значение Request->EarliestPTS
540         Записывает в AccessUnit->LatestPTS значение Request->LastPTS
542         Записывает в AccessUnit->AUSize значение (uint32) SampleSize
543         Записывает в AccessUnit->AUCodecData значение SelectedTrack.CSD
545         Записывает в AccessUnit->SequenceIndex значение Request->TimestampSequenceIndex
546         Вызывает AccessUnit->DTS.SetSequenceIndex(Request->TimestampSequenceIndex)
547         Вызывает AccessUnit->PTS.SetSequenceIndex(Request->TimestampSequenceIndex)
548         Вызывает AccessUnit->EarliestPTS.SetSequenceIndex(Request->TimestampSequenceIndex)
549         Вызывает AccessUnit->LatestPTS.SetSequenceIndex(Request->TimestampSequenceIndex)
551         Записывает в AccessUnit->bIsFirstInSequence значение SelectedTrack.bIsFirstInSequence
552         Записывает в AccessUnit->bIsSyncSample значение bIsSyncSample
553         Записывает в AccessUnit->bIsDummyData значение false
554         Записывает в AccessUnit->AUData значение AccessUnit->AllocatePayloadBuffer(AccessUnit->AUSize)
557         Записывает в AccessUnit->BufferSourceInfo значение SelectedTrack.BufferSourceInfo
559         Записывает в SelectedTrack.bIsFirstInSequence значение false
561         Объявляет — int64 nr = ReadBuffer.ReadTo(AccessUnit->AUData, SampleSize);
562         Если (nr == SampleSize)
564           Обновляет SelectedTrack.DurationSuccessfullyRead операцией += с AccessUnit->Duration
568           Объявляет — bool bSentOff = false;
576           Если (SelectedTrack.bReadPastLastPTS)
579             Записывает в bSentOff значение true
582             Записывает в Request->CurrentIteratorBytePos значение SampleFileOffset + SampleSize
584           Иначе
584             Если (AccessUnit->DTS >= AccessUnit->LatestPTS && AccessUnit->PTS >= AccessUnit->LatestPTS)
588               Записывает в AccessUnit->bIsLastInPeriod значение true
589               Записывает в SelectedTrack.bReadPastLastPTS значение true
592           Объявляет — ElectraCDM::FMediaCDMSampleInfo SampleEncryptionInfo;
593           Объявляет — bool bIsSampleEncrypted = TrackIt->GetEncryptionInfo(SampleEncryptionInfo);
595           Если (bIsSampleEncrypted && Decrypter.IsValid())
597             Цикл с условием — while(!bTerminate && !HasBeenAborted() && (Decrypter->GetState() == ElectraCDM::ECDMState::WaitingForKey || Decrypter->GetState() == ElectraCDM::ECDMState::Idle))
600               Вызывает FMediaRunnable::SleepMilliseconds(100)
602             Объявляет — ElectraCDM::ECDMError DecryptResult = ElectraCDM::ECDMError::Failure;
603             Если (Decrypter->GetState() == ElectraCDM::ECDMState::Ready)
605               Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_MP4_StreamReader)
606               Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, MP4_StreamReader)
607               Записывает в DecryptResult значение Decrypter->DecryptInPlace((uint8*) AccessUnit->AUData, (int32) AccessUnit->AUSize, SampleEncryptionInfo)
609             Если (DecryptResult != ElectraCDM::ECDMError::Success)
611               Вызывает FAccessUnit::Release(AccessUnit)
612               Записывает в AccessUnit значение nullptr
613               Записывает в ds.FailureReason значение FString::Printf(TEXT("Failed to decrypt segment with error %d (%s)"), (int32)DecryptResult, *Decrypter->GetLastErrorMessage())
614               Вызывает LogMessage(IInfoLog::ELevel::Error, ds.FailureReason)
615               Записывает в bHasErrored значение true
616               Записывает в bDone значение true
617               Выходит из ближайшего цикла или switch — break;
621           Цикл с условием — while(!bSentOff && !HasBeenAborted() && !bTerminate)
623             Если (Parameters.EventListener->OnFragmentAccessUnitReceived(AccessUnit))
625               Обновляет SelectedTrack.DurationSuccessfullyDelivered операцией += с AccessUnit->Duration
626               Записывает в bSentOff значение true
627               Записывает в AccessUnit значение nullptr
631               Записывает в Request->CurrentIteratorBytePos значение SampleFileOffset + SampleSize
633             Иначе
635               Вызывает FMediaRunnable::SleepMicroseconds(1000 * 10)
640           Вызывает FAccessUnit::Release(AccessUnit)
641           Записывает в AccessUnit значение nullptr
644           Если (ds.RetryNumber && SelectedTrack.DurationSuccessfullyRead.GetAsSeconds() > 2.0)
646             Записывает в ds.RetryNumber значение 0
647             Записывает в Request->NumOverallRetries значение 0
650         Иначе
653           Вызывает FAccessUnit::Release(AccessUnit)
654           Записывает в AccessUnit значение nullptr
655           Записывает в bDone значение true
656           Выходит из ближайшего цикла или switch — break;
659       Иначе
665   Иначе
667     Выходит из ближайшего цикла или switch — break;
669   Вызывает AllTrackIterator->Next()
673 Вызывает ProgressListener.Reset()
674 Вызывает PlayerSessionServices->GetHTTPManager()->RemoveRequest(HTTP, false)
675 Записывает в Request->ConnectionInfo значение HTTP->ConnectionInfo
676 Вызывает HTTP.Reset()
679 Объявляет — FSelectedTrackData& PrimaryTrack = ActiveTrackMap.FindOrAdd(PrimaryTrackID);
680 Записывает в DurationSuccessfullyRead значение PrimaryTrack.DurationSuccessfullyRead
681 Записывает в DurationSuccessfullyDelivered значение PrimaryTrack.DurationSuccessfullyDelivered
684 Записывает в ds.HTTPStatusCode значение Request->ConnectionInfo.StatusInfo.HTTPStatus
685 Записывает в ds.TimeToFirstByte значение Request->ConnectionInfo.TimeUntilFirstByte
686 Записывает в ds.TimeToDownload значение (Request->ConnectionInfo.RequestEndTime - Request->ConnectionInfo.RequestStartTime).GetAsSeconds()
687 Записывает в ds.ByteSize значение Request->ConnectionInfo.ContentLength
688 Записывает в ds.NumBytesDownloaded значение Request->ConnectionInfo.BytesReadSoFar
690 Записывает в ds.FailureReason значение Request->ConnectionInfo.StatusInfo.ErrorDetail.GetMessage()
691 Если (ParsingErrorMessage.Len())
693   Записывает в ds.FailureReason значение ParsingErrorMessage
695 Записывает в ds.bWasSuccessful значение !bHasErrored
696 Записывает в ds.URL.URL значение Request->ConnectionInfo.EffectiveURL
697 Записывает в ds.HTTPStatusCode значение Request->ConnectionInfo.StatusInfo.HTTPStatus
698 Записывает в ds.DurationDownloaded значение DurationSuccessfullyRead.GetAsSeconds()
699 Записывает в ds.DurationDelivered значение DurationSuccessfullyDelivered.GetAsSeconds()
700 Записывает в ds.TimeToFirstByte значение Request->ConnectionInfo.TimeUntilFirstByte
701 Записывает в ds.TimeToDownload значение (Request->ConnectionInfo.RequestEndTime - Request->ConnectionInfo.RequestStartTime).GetAsSeconds()
702 Записывает в ds.ByteSize значение Request->ConnectionInfo.ContentLength
703 Записывает в ds.NumBytesDownloaded значение Request->ConnectionInfo.BytesReadSoFar
704 Записывает в ds.bIsCachedResponse значение Request->ConnectionInfo.bIsCachedResponse
706 Вызывает ActiveTrackMap.Reset()
709 Вызывает CurrentRequest.Reset()
710 Вызывает PlayerSessionServices->GetStreamSelector()->ReportDownloadEnd(ds)
711 Вызывает Parameters.EventListener->OnFragmentClose(Request)
```

<a id="sym-447502"></a>

## Electra::FStreamReaderMP4::HandleRequest::__anon48225e1b0102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 427 · function

```
FSelectedTrackData & Electra::FStreamReaderMP4::HandleRequest::__anon48225e1b0102(const IParserISO14496_12::ITrackIterator* trkIt, TMap<uint32, FSelectedTrackData>& ActiveTrks)
```

Лямбда AST · строки 427–467

```
426 Захват лямбды — [&SelectedTrackMap, &PlaybackSequenceID]
428 Объявляет — const IParserISO14496_12::ITrack* Track = trkIt->GetTrack();
429 Объявляет — uint32 tkid = Track->GetID();
432 Объявляет — FSelectedTrackData& st = ActiveTrks.FindOrAdd(tkid);
433 Если (!st.CSD.IsValid())
435   Объявляет — TSharedPtrTS<FAccessUnit::CodecData> CSD(new FAccessUnit::CodecData);
436   Записывает в CSD->CodecSpecificData значение Track->GetCodecSpecificData()
437   Записывает в CSD->RawCSD значение Track->GetCodecSpecificDataRAW()
438   Записывает в CSD->ParsedInfo значение Track->GetCodecInformation()
439   Записывает в st.CSD значение MoveTemp(CSD)
441 Если (!st.BufferSourceInfo.IsValid())
443   Объявляет — auto meta = MakeShared<FBufferSourceInfo, ESPMode::ThreadSafe>();
446   Объявляет — const FPlaylistTrackMetadata* SelectedTrackMetadata = SelectedTrackMap.Find(tkid);
447   Если (SelectedTrackMetadata)
449     Записывает в st.bIsSelectedTrack значение true
450     Записывает в st.StreamType значение SelectedTrackMetadata->Type
451     Записывает в st.Bitrate значение SelectedTrackMetadata->Bitrate
452     Если (st.CSD.IsValid())
454       Вызывает st.CSD->ParsedInfo.SetBitrate(st.Bitrate)
456     Записывает в meta->Kind значение SelectedTrackMetadata->Kind
457     Записывает в meta->LanguageTag значение SelectedTrackMetadata->LanguageTag
458     Записывает в meta->Codec значение st.CSD.IsValid() ? st.CSD->ParsedInfo.GetCodecName() : FString()
459     Записывает в meta->PeriodID значение SelectedTrackMetadata->PeriodID
460     Записывает в meta->PeriodAdaptationSetID значение SelectedTrackMetadata->PeriodID + TEXT(".") + SelectedTrackMetadata->AdaptationSetID
461     Записывает в meta->HardIndex значение SelectedTrackMetadata->Index
462     Записывает в meta->PlaybackSequenceID значение PlaybackSequenceID
464   Записывает в st.BufferSourceInfo значение MoveTemp(meta)
466 Возвращает st
```

<a id="sym-447503"></a>

## Electra::FStreamReaderMP4::WorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 714 · function

```
void Electra::FStreamReaderMP4::WorkerThread()
```

AST · строки 714–730

```
716 Вызывает LLM_SCOPE(ELLMTag::ElectraPlayer)
717 Цикл с условием — while(!bTerminate)
719   Вызывает WorkSignal.WaitAndReset()
720   Если (bTerminate)
722     Выходит из ближайшего цикла или switch — break;
724   Объявляет — TSharedPtrTS<FStreamSegmentRequestMP4> Request = CurrentRequest;
725   Если (Request.IsValid())
727     Вызывает HandleRequest()
```

<a id="sym-447504"></a>

## Electra::FStreamReaderMP4::FReadBuffer::ReadTo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.cpp, строка 733 · function

```
int32 Electra::FStreamReaderMP4::FReadBuffer::ReadTo(void * IntoBuffer,int64 NumBytesToRead)
```

Границы Ctags · строки 733–770

```
735 Объявляет — FWaitableBuffer& SourceBuffer = *ReceiveBuffer;
737 Цикл с условием — while(1)
739   Если (!SourceBuffer.WaitUntilSizeAvailable(ParsePos + NumBytesToRead, 1000 * 100))
741     Если (bHasErrored || SourceBuffer.WasAborted() || bAbort)
743       Возвращает -1
746   Иначе
748     Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_MP4_StreamReader)
749     Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, MP4_StreamReader)
750     Вызывает SourceBuffer.Lock()
751     Если (SourceBuffer.Num() >= ParsePos + NumBytesToRead)
753       Если (IntoBuffer)
755         Вызывает FMemory::Memcpy(IntoBuffer, SourceBuffer.GetLinearReadData() + ParsePos, NumBytesToRead)
757       Вызывает SourceBuffer.Unlock()
758       Обновляет ParsePos операцией += с NumBytesToRead
759       Обновляет CurrentPos операцией += с NumBytesToRead
760       Возвращает NumBytesToRead
762     Иначе
765       Вызывает SourceBuffer.Unlock()
766       Возвращает bHasErrored ? -1 : 0
```

<a id="sym-447505"></a>

## Electra::FStreamSegmentRequestMP4::FStreamSegmentRequestMP4

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 29 · prototype

```
Electra::FStreamSegmentRequestMP4::FStreamSegmentRequestMP4()
```

[Разбор связанной реализации](symbols-0448.md#sym-447473)

<a id="sym-447506"></a>

## Electra::FStreamSegmentRequestMP4::~FStreamSegmentRequestMP4

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 30 · prototype

```
Electra::FStreamSegmentRequestMP4::~FStreamSegmentRequestMP4()
```

[Разбор связанной реализации](symbols-0448.md#sym-447474)

<a id="sym-447507"></a>

## Electra::FStreamSegmentRequestMP4::SetPlaybackSequenceID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 32 · prototype

```
void Electra::FStreamSegmentRequestMP4::SetPlaybackSequenceID(uint32 InPlaybackSequenceID)
```

[Разбор связанной реализации](symbols-0448.md#sym-447475)

<a id="sym-447508"></a>

## Electra::FStreamSegmentRequestMP4::GetPlaybackSequenceID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 33 · prototype

```
uint32 Electra::FStreamSegmentRequestMP4::GetPlaybackSequenceID() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447476)

<a id="sym-447509"></a>

## Electra::FStreamSegmentRequestMP4::SetExecutionDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 35 · prototype

```
void Electra::FStreamSegmentRequestMP4::SetExecutionDelay(const FTimeValue & UTCNow,const FTimeValue & ExecutionDelay)
```

[Разбор связанной реализации](symbols-0448.md#sym-447478)

<a id="sym-447510"></a>

## Electra::FStreamSegmentRequestMP4::GetExecuteAtUTCTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 36 · prototype

```
FTimeValue Electra::FStreamSegmentRequestMP4::GetExecuteAtUTCTime() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447479)

<a id="sym-447511"></a>

## Electra::FStreamSegmentRequestMP4::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 38 · prototype

```
EStreamType Electra::FStreamSegmentRequestMP4::GetType() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447477)

<a id="sym-447512"></a>

## Electra::FStreamSegmentRequestMP4::GetDependentStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 40 · prototype

```
void Electra::FStreamSegmentRequestMP4::GetDependentStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutDependentStreams) const
```

[Разбор связанной реализации](symbols-0448.md#sym-447480)

<a id="sym-447513"></a>

## Electra::FStreamSegmentRequestMP4::GetRequestedStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 41 · prototype

```
void Electra::FStreamSegmentRequestMP4::GetRequestedStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutRequestedStreams)
```

[Разбор связанной реализации](symbols-0448.md#sym-447481)

<a id="sym-447514"></a>

## Electra::FStreamSegmentRequestMP4::GetEndedStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 42 · prototype

```
void Electra::FStreamSegmentRequestMP4::GetEndedStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutAlreadyEndedStreams)
```

[Разбор связанной реализации](symbols-0448.md#sym-447482)

<a id="sym-447515"></a>

## Electra::FStreamSegmentRequestMP4::GetFirstPTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 44 · prototype

```
FTimeValue Electra::FStreamSegmentRequestMP4::GetFirstPTS() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447483)

<a id="sym-447516"></a>

## Electra::FStreamSegmentRequestMP4::GetTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 45 · prototype

```
FTimeRange Electra::FStreamSegmentRequestMP4::GetTimeRange() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447484)

<a id="sym-447517"></a>

## Electra::FStreamSegmentRequestMP4::GetQualityIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 47 · prototype

```
int32 Electra::FStreamSegmentRequestMP4::GetQualityIndex() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447485)

<a id="sym-447518"></a>

## Electra::FStreamSegmentRequestMP4::GetBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 48 · prototype

```
int32 Electra::FStreamSegmentRequestMP4::GetBitrate() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447486)

<a id="sym-447519"></a>

## Electra::FStreamSegmentRequestMP4::GetDownloadStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 50 · prototype

```
void Electra::FStreamSegmentRequestMP4::GetDownloadStats(Metrics::FSegmentDownloadStats & OutStats) const
```

[Разбор связанной реализации](symbols-0448.md#sym-447487)

<a id="sym-447520"></a>

## Electra::FStreamSegmentRequestMP4::GetStartupDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 51 · function

```
bool Electra::FStreamSegmentRequestMP4::GetStartupDelay(FTimeValue & OutStartTime,FTimeValue & OutTimeIntoSegment,FTimeValue & OutSegmentDuration) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–52

```
52 Возвращает false
```

<a id="sym-447521"></a>

## Electra::FStreamReaderMP4::FStreamReaderMP4

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 97 · prototype

```
Electra::FStreamReaderMP4::FStreamReaderMP4()
```

[Разбор связанной реализации](symbols-0448.md#sym-447488)

<a id="sym-447522"></a>

## Electra::FStreamReaderMP4::~FStreamReaderMP4

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 98 · prototype

```
Electra::FStreamReaderMP4::~FStreamReaderMP4()
```

[Разбор связанной реализации](symbols-0448.md#sym-447489)

<a id="sym-447523"></a>

## Electra::FStreamReaderMP4::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 99 · prototype

```
UEMediaError Electra::FStreamReaderMP4::Create(IPlayerSessionServices * PlayerSessionService,const CreateParam & createParam)
```

[Разбор связанной реализации](symbols-0448.md#sym-447490)

<a id="sym-447524"></a>

## Electra::FStreamReaderMP4::LoadsMultiplexedTracksSequentially

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 100 · prototype

```
bool Electra::FStreamReaderMP4::LoadsMultiplexedTracksSequentially()
```

[Разбор связанной реализации](symbols-0448.md#sym-447491)

<a id="sym-447525"></a>

## Electra::FStreamReaderMP4::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 101 · prototype

```
void Electra::FStreamReaderMP4::Close()
```

[Разбор связанной реализации](symbols-0448.md#sym-447492)

<a id="sym-447526"></a>

## Electra::FStreamReaderMP4::AddRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 102 · prototype

```
EAddResult Electra::FStreamReaderMP4::AddRequest(uint32 CurrentPlaybackSequenceID,TSharedPtrTS<IStreamSegment> Request)
```

[Разбор связанной реализации](symbols-0448.md#sym-447494)

<a id="sym-447527"></a>

## Electra::FStreamReaderMP4::CancelRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 103 · prototype

```
void Electra::FStreamReaderMP4::CancelRequest(EStreamType StreamType,bool bSilent)
```

[Разбор связанной реализации](symbols-0448.md#sym-447495)

<a id="sym-447528"></a>

## Electra::FStreamReaderMP4::CancelRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 104 · prototype

```
void Electra::FStreamReaderMP4::CancelRequests()
```

[Разбор связанной реализации](symbols-0448.md#sym-447496)

<a id="sym-447529"></a>

## Electra::FStreamReaderMP4::WorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 107 · prototype

```
void Electra::FStreamReaderMP4::WorkerThread()
```

[Разбор связанной реализации](symbols-0448.md#sym-447503)

<a id="sym-447530"></a>

## Electra::FStreamReaderMP4::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 108 · prototype

```
void Electra::FStreamReaderMP4::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

[Разбор связанной реализации](symbols-0448.md#sym-447493)

<a id="sym-447531"></a>

## Electra::FStreamReaderMP4::HTTPProgressCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 109 · prototype

```
int32 Electra::FStreamReaderMP4::HTTPProgressCallback(const IElectraHttpManager::FRequest * InRequest)
```

[Разбор связанной реализации](symbols-0448.md#sym-447499)

<a id="sym-447532"></a>

## Electra::FStreamReaderMP4::HTTPCompletionCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 110 · prototype

```
void Electra::FStreamReaderMP4::HTTPCompletionCallback(const IElectraHttpManager::FRequest * InRequest)
```

[Разбор связанной реализации](symbols-0448.md#sym-447500)

<a id="sym-447533"></a>

## Electra::FStreamReaderMP4::HandleRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 111 · prototype

```
void Electra::FStreamReaderMP4::HandleRequest()
```

[Разбор связанной реализации](symbols-0448.md#sym-447501)

<a id="sym-447534"></a>

## Electra::FStreamReaderMP4::HasBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 113 · prototype

```
bool Electra::FStreamReaderMP4::HasBeenAborted() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447497)

<a id="sym-447535"></a>

## Electra::FStreamReaderMP4::HasErrored

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 114 · prototype

```
bool Electra::FStreamReaderMP4::HasErrored() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447498)

<a id="sym-447536"></a>

## Electra::FStreamReaderMP4::FReadBuffer::FReadBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 118 · function

```
Electra::FStreamReaderMP4::FReadBuffer::FReadBuffer()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает Reset()
```

<a id="sym-447537"></a>

## Electra::FStreamReaderMP4::FReadBuffer::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 122 · function

```
void Electra::FStreamReaderMP4::FReadBuffer::Reset()
```

AST · строки 122–129

```
124 Вызывает ReceiveBuffer.Reset()
125 Записывает в CurrentPos значение 0
126 Записывает в ParsePos значение 0
127 Записывает в bAbort значение false
128 Записывает в bHasErrored значение false
```

<a id="sym-447538"></a>

## Electra::FStreamReaderMP4::FReadBuffer::SetCurrentPos

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 130 · function

```
void Electra::FStreamReaderMP4::FReadBuffer::SetCurrentPos(int64 InPos)
```

Выполняет присваивание CurrentPos из InPos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 130–133

```
132 Записывает в CurrentPos значение InPos
```

<a id="sym-447539"></a>

## Electra::FStreamReaderMP4::FReadBuffer::GetCurrentPos

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 134 · function

```
int64 Electra::FStreamReaderMP4::FReadBuffer::GetCurrentPos()
```

AST · строки 134–137

```
136 Возвращает CurrentPos
```

<a id="sym-447540"></a>

## Electra::FStreamReaderMP4::FReadBuffer::Abort

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 138 · function

```
void Electra::FStreamReaderMP4::FReadBuffer::Abort()
```

AST · строки 138–146

```
140 Записывает в bAbort значение true
141 Объявляет — TSharedPtrTS<FWaitableBuffer> Buffer = ReceiveBuffer;
142 Если (Buffer.IsValid())
144   Вызывает Buffer->Abort()
```

<a id="sym-447541"></a>

## Electra::FStreamReaderMP4::FReadBuffer::SetHasErrored

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 147 · function

```
void Electra::FStreamReaderMP4::FReadBuffer::SetHasErrored()
```

Выполняет присваивание bHasErrored из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–150

```
149 Записывает в bHasErrored значение true
```

<a id="sym-447542"></a>

## Electra::FStreamReaderMP4::FReadBuffer::ReadTo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 151 · prototype

```
int32 Electra::FStreamReaderMP4::FReadBuffer::ReadTo(void * ToBuffer,int64 NumBytes)
```

[Разбор связанной реализации](symbols-0448.md#sym-447504)

<a id="sym-447543"></a>

## Electra::FStreamReaderMP4::FSelectedTrackData::FSelectedTrackData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mp4/StreamReaderMP4.h, строка 161 · function

```
Electra::FStreamReaderMP4::FSelectedTrackData::FSelectedTrackData()
```

AST · строки 161–166

```
162 Инициализирует — : StreamType(EStreamType::Video), Bitrate(0), bIsSelectedTrack(false), bIsFirstInSequence(true), bReadPastLastPTS(false)
164 Вызывает DurationSuccessfullyRead.SetToZero()
165 Вызывает DurationSuccessfullyDelivered.SetToZero()
```

<a id="sym-447544"></a>

## Electra::FManifestMPEGAudioInternal::FManifestMPEGAudioInternal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 38 · function

```
Electra::FManifestMPEGAudioInternal::FManifestMPEGAudioInternal(IPlayerSessionServices * InPlayerSessionServices)
```

AST · строки 38–41

```
39 Инициализирует — : PlayerSessionServices(InPlayerSessionServices)
40 Пустое тело функции.
```

<a id="sym-447545"></a>

## Electra::FManifestMPEGAudioInternal::~FManifestMPEGAudioInternal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 48 · function

```
Electra::FManifestMPEGAudioInternal::~FManifestMPEGAudioInternal()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-447546"></a>

## Electra::FManifestMPEGAudioInternal::Build

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 62 · function

```
FErrorDetail Electra::FManifestMPEGAudioInternal::Build(const FMPEGAudioInfoHeader & InHeader,const FString & URL)
```

AST · строки 62–83

```
64 Записывает в MPEGInfoHeader значение InHeader
65 Записывает в MediaAsset значение MakeSharedTS<FTimelineAssetMPEGAudio>()
66 Объявляет — FErrorDetail Result = MediaAsset->Build(PlayerSessionServices, InHeader, URL);
67 Объявляет — FTimeRange PlaybackRange = GetPlaybackRange(IManifest::EPlaybackRangeType::TemporaryPlaystartRange);
68 Записывает в DefaultStartTime значение PlaybackRange.Start
69 Записывает в DefaultEndTime значение PlaybackRange.End
71 Ветка препроцессора — #if USE_LOW_LATENCY_DESCRIPTOR
72   Если (MPEGInfoHeader.bIsLive)
74     Записывает в LatencyDescriptor значение MakeSharedTS<FLowLatencyDescriptor>()
75     Вызывает LatencyDescriptor->Latency.Target.SetFromSeconds(INTENDED_LIVE_LATENCY_IN_SECONDS)
76     Вызывает LatencyDescriptor->Latency.Min.SetFromSeconds(0.5)
77     Вызывает LatencyDescriptor->Latency.Max.SetFromSeconds(4.0)
78     Вызывает LatencyDescriptor->PlayRate.Min.SetFromSeconds(0.9)
79     Вызывает LatencyDescriptor->PlayRate.Max.SetFromSeconds(1.05)
82 Возвращает Result
```

<a id="sym-447547"></a>

## Electra::FManifestMPEGAudioInternal::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 94 · function

```
void Electra::FManifestMPEGAudioInternal::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

AST · строки 94–100

```
96 Если (PlayerSessionServices)
98   Вызывает PlayerSessionServices->PostLog(Facility::EFacility::MPEGAudioPlaylist, Level, Message)
```

<a id="sym-447548"></a>

## Electra::FManifestMPEGAudioInternal::GetMediaFormatType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 104 · function

```
EMediaFormatType Electra::FManifestMPEGAudioInternal::GetMediaFormatType() const
```

AST · строки 104–107

```
106 Возвращает EMediaFormatType::MPEGAudio
```

<a id="sym-447549"></a>

## Electra::FManifestMPEGAudioInternal::ReloadsPlaylistPeriodically

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 109 · function

```
bool Electra::FManifestMPEGAudioInternal::ReloadsPlaylistPeriodically() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 109–112

```
111 Возвращает false
```

<a id="sym-447550"></a>

## Electra::FManifestMPEGAudioInternal::SupportsMultipleTracksPerKind

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 114 · function

```
bool Electra::FManifestMPEGAudioInternal::SupportsMultipleTracksPerKind() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 114–117

```
116 Возвращает false
```

<a id="sym-447551"></a>

## Electra::FManifestMPEGAudioInternal::OrderOfTracksCanChangeDynamically

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 119 · function

```
bool Electra::FManifestMPEGAudioInternal::OrderOfTracksCanChangeDynamically() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 119–122

```
121 Возвращает false
```

<a id="sym-447552"></a>

## Electra::FManifestMPEGAudioInternal::GetPresentationType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 131 · function

```
IManifest::EType Electra::FManifestMPEGAudioInternal::GetPresentationType() const
```

AST · строки 131–134

```
133 Возвращает MediaAsset.IsValid() ? MediaAsset->GetDuration().IsPositiveInfinity() ? IManifest::EType::Live : IManifest::EType::OnDemand : IManifest::EType::OnDemand
```

<a id="sym-447553"></a>

## Electra::FManifestMPEGAudioInternal::GetTrackMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 144 · function

```
void Electra::FManifestMPEGAudioInternal::GetTrackMetadata(TArray<FTrackMetadata> & OutMetadata,EStreamType StreamType) const
```

AST · строки 144–150

```
146 Если (MediaAsset.IsValid())
148   Вызывает MediaAsset->GetMetaData(OutMetadata, StreamType)
```

<a id="sym-447554"></a>

## Electra::FManifestMPEGAudioInternal::UpdateRunningMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 153 · function

```
void Electra::FManifestMPEGAudioInternal::UpdateRunningMetaData(TSharedPtrTS<FMetadataParser> InUpdatedMetaData)
```

AST · строки 153–166

```
155 Объявляет — TSharedPtr<TMap<FString, TArray<TUniquePtr<IMediaMetadataItem>>>, ESPMode::ThreadSafe> md = InUpdatedMetaData->GetMediaStreamMetadata();
156 Если (md.IsValid() && MediaAsset.IsValid())
158   Перебор — for(auto& it : *md)
160     Если (it.Key == TEXT("Title") && it.Value.Num())
162       Вызывает MediaAsset->UpdateRunningMetaData(it.Key, it.Value[0]->GetValue())
```

<a id="sym-447555"></a>

## Electra::FManifestMPEGAudioInternal::GetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 178 · function

```
FTimeRange Electra::FManifestMPEGAudioInternal::GetPlaybackRange(EPlaybackRangeType InRangeType) const
```

AST · строки 178–217

```
180 Объявляет — FTimeRange FromTo;
183 Объявляет — FString Time;
184 Перебор — for(auto& Fragment : URLFragmentComponents)
186   Если ((InRangeType == IManifest::EPlaybackRangeType::TemporaryPlaystartRange && Fragment.Name.Equals(TEXT("t"))) || (InRangeType == IManifest::EPlaybackRangeType::LockedPlaybackRange && Fragment.Name.Equals(TEXT("r"))))
189     Записывает в Time значение Fragment.Value
192 Если (!Time.IsEmpty())
194   Объявляет — FTimeRange TotalRange = GetTotalTimeRange();
195   Объявляет — TArray<FString> TimeRange;
196   Объявляет — const TCHAR* const TimeDelimiter = TEXT(",");
197   Вызывает Time.ParseIntoArray(TimeRange, TimeDelimiter, false)
198   Если (TimeRange.Num() && !TimeRange[0].IsEmpty())
200     Вызывает RFC2326::ParseNPTTime(FromTo.Start, TimeRange[0])
202   Если (TimeRange.Num() > 1 && !TimeRange[1].IsEmpty())
204     Вызывает RFC2326::ParseNPTTime(FromTo.End, TimeRange[1])
207   Если (FromTo.Start.IsValid() && TotalRange.Start.IsValid() && FromTo.Start < TotalRange.Start)
209     Записывает в FromTo.Start значение TotalRange.Start
211   Если (FromTo.End.IsValid() && TotalRange.End.IsValid() && FromTo.End > TotalRange.End)
213     Записывает в FromTo.End значение TotalRange.End
216 Возвращает FromTo
```

<a id="sym-447556"></a>

## Electra::FManifestMPEGAudioInternal::GetMinBufferTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 227 · function

```
FTimeValue Electra::FManifestMPEGAudioInternal::GetMinBufferTime() const
```

AST · строки 227–235

```
229 Если (MPEGInfoHeader.bIsLive)
231   Возвращает FTimeValue().SetFromSeconds(1.0)
234 Возвращает FTimeValue().SetFromSeconds(1.0)
```

<a id="sym-447557"></a>

## Electra::FManifestMPEGAudioInternal::GetDesiredLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 237 · function

```
FTimeValue Electra::FManifestMPEGAudioInternal::GetDesiredLiveLatency() const
```

AST · строки 237–240

```
239 Возвращает LatencyDescriptor.IsValid() ? LatencyDescriptor->Latency.Target : FTimeValue().SetFromSeconds(INTENDED_LIVE_LATENCY_IN_SECONDS)
```

<a id="sym-447558"></a>

## Electra::FManifestMPEGAudioInternal::GetLiveEdgePlayMode

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 242 · function

```
IManifest::ELiveEdgePlayMode Electra::FManifestMPEGAudioInternal::GetLiveEdgePlayMode() const
```

AST · строки 242–245

```
244 Возвращает IManifest::ELiveEdgePlayMode::Never
```

<a id="sym-447559"></a>

## Electra::FManifestMPEGAudioInternal::GetLowLatencyDescriptor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 248 · function

```
TSharedPtrTS<const FLowLatencyDescriptor> Electra::FManifestMPEGAudioInternal::GetLowLatencyDescriptor() const
```

AST · строки 248–251

```
250 Возвращает LatencyDescriptor
```

<a id="sym-447560"></a>

## Electra::FManifestMPEGAudioInternal::CalculateCurrentLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 253 · function

```
FTimeValue Electra::FManifestMPEGAudioInternal::CalculateCurrentLiveLatency(const FTimeValue & InCurrentPlaybackPosition,const FTimeValue & InEncoderLatency,bool bViaLatencyElement) const
```

AST · строки 253–279

```
255 Объявляет — FTimeValue LiveLatency;
256 Если (GetPresentationType() != IManifest::EType::OnDemand)
258   Объявляет — FTimeValue UTCNow = PlayerSessionServices->GetSynchronizedUTCTime()->GetTime();
259   Записывает в LiveLatency значение UTCNow - InCurrentPlaybackPosition
261   Если (bViaLatencyElement)
263     Объявляет — TSharedPtrTS<const FLowLatencyDescriptor> llDesc = GetLowLatencyDescriptor();
264     Если (llDesc.IsValid())
267       Объявляет — TSharedPtrTS<IProducerReferenceTimeInfo> ProdRefTime = GetProducerReferenceTimeInfo(llDesc->Latency.ReferenceID);
268       Если (ProdRefTime.IsValid())
270         Если (InEncoderLatency.IsValid())
272           Обновляет LiveLatency операцией += с InEncoderLatency
278 Возвращает LiveLatency
```

<a id="sym-447561"></a>

## Electra::FManifestMPEGAudioInternal::GetProducerReferenceTimeInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 282 · function

```
TSharedPtrTS<IProducerReferenceTimeInfo> Electra::FManifestMPEGAudioInternal::GetProducerReferenceTimeInfo(int64 ID) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 282–285

```
284 Возвращает nullptr
```

<a id="sym-447562"></a>

## Electra::FManifestMPEGAudioInternal::GetPossiblePlaybackRates

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 287 · function

```
TRangeSet<double> Electra::FManifestMPEGAudioInternal::GetPossiblePlaybackRates(EPlayRateType InForType) const
```

AST · строки 287–294

```
289 Объявляет — TRangeSet<double> Ranges;
291 Вызывает Ranges.Add(TRange<double>::Inclusive(0.5, 4.0))
292 Вызывает Ranges.Add(TRange<double>{0.0})
293 Возвращает Ranges
```

<a id="sym-447563"></a>

## Electra::FManifestMPEGAudioInternal::UpdateDynamicRefetchCounter

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 297 · function

```
void Electra::FManifestMPEGAudioInternal::UpdateDynamicRefetchCounter()
```

AST · строки 297–300

```
298 Пустое тело функции.
```

<a id="sym-447564"></a>

## Electra::FManifestMPEGAudioInternal::TriggerClockSync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 302 · function

```
void Electra::FManifestMPEGAudioInternal::TriggerClockSync(IManifest::EClockSyncType InClockSyncType)
```

AST · строки 302–305

```
303 Пустое тело функции.
```

<a id="sym-447565"></a>

## Electra::FManifestMPEGAudioInternal::TriggerPlaylistRefresh

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 307 · function

```
void Electra::FManifestMPEGAudioInternal::TriggerPlaylistRefresh()
```

AST · строки 307–310

```
308 Пустое тело функции.
```

<a id="sym-447566"></a>

## Electra::FManifestMPEGAudioInternal::CreateStreamReaderHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 319 · function

```
IStreamReader * Electra::FManifestMPEGAudioInternal::CreateStreamReaderHandler()
```

AST · строки 319–322

```
321 Возвращает new FStreamReaderMPEGAudio
```

<a id="sym-447567"></a>

## Electra::FManifestMPEGAudioInternal::FindPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 335 · function

```
IManifest::FResult Electra::FManifestMPEGAudioInternal::FindPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

AST · строки 335–346

```
337 Если (MediaAsset.IsValid() && StartPosition.Time.IsValid() && (StartPosition.Time < MediaAsset->GetDuration() || MediaAsset->GetDuration().IsPositiveInfinity()))
339   Записывает в OutPlayPeriod значение MakeSharedTS<FPlayPeriodMPEGAudio>(MediaAsset)
340   Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
342 Иначе
344   Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
```

<a id="sym-447568"></a>

## Electra::FManifestMPEGAudioInternal::FindNextPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 348 · function

```
IManifest::FResult Electra::FManifestMPEGAudioInternal::FindNextPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,TSharedPtrTS<const IStreamSegment> CurrentSegment)
```

Возвращает результат IManifest::FResult с аргументами IManifest::FResult::EType::PastEOS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–352

```
351 Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
```

<a id="sym-447569"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::FPlayPeriodMPEGAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 364 · function

```
Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::FPlayPeriodMPEGAudio(TSharedPtrTS<FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio> InMediaAsset)
```

Границы Ctags · строки 364–368

```
367 Пустое тело функции.
```

<a id="sym-447570"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::~FPlayPeriodMPEGAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 375 · function

```
Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::~FPlayPeriodMPEGAudio()
```

Границы Ctags · строки 375–377

```
376 Пустое тело функции.
```

<a id="sym-447571"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::SetStreamPreferences

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 387 · function

```
void Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::SetStreamPreferences(EStreamType ForStreamType,const FStreamSelectionAttributes & StreamAttributes)
```

Границы Ctags · строки 387–393

```
389 Если (ForStreamType == EStreamType::Audio)
391   Записывает в AudioPreferences значение StreamAttributes
```

<a id="sym-447572"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetDefaultStartingBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 404 · function

```
int64 Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetDefaultStartingBitrate() const
```

Границы Ctags · строки 404–417

```
406 Объявляет — TSharedPtrTS<FTimelineAssetMPEGAudio> ma = MediaAsset.Pin();
407 Если (ma.IsValid())
409   Объявляет — TArray<FTrackMetadata> Metadata;
410   Вызывает ma->GetMetaData(Metadata, EStreamType::Audio)
411   Если (Metadata.Num() && Metadata[0].StreamDetails.Num())
413     Возвращает Metadata[0].StreamDetails[0].Bandwidth
416 Возвращает 128000
```

<a id="sym-447573"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetReadyState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 425 · function

```
IManifest::IPlayPeriod::EReadyState Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetReadyState()
```

Границы Ctags · строки 425–428

```
427 Возвращает CurrentReadyState
```

<a id="sym-447574"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::Load

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 431 · function

```
void Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::Load()
```

Выполняет присваивание CurrentReadyState из IManifest::IPlayPeriod::EReadyState::Loaded. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 431–434

```
433 Записывает в CurrentReadyState значение IManifest::IPlayPeriod::EReadyState::Loaded
```

<a id="sym-447575"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::PrepareForPlay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 442 · function

```
void Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::PrepareForPlay()
```

Границы Ctags · строки 442–448

```
444 Вызывает SelectedAudioMetadata.Reset()
445 Вызывает AudioBufferSourceInfo.Reset()
446 Вызывает SelectInitialStream(EStreamType::Audio)
447 Записывает в CurrentReadyState значение IManifest::IPlayPeriod::EReadyState::IsReady
```

<a id="sym-447576"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetSelectedStreamBufferSourceInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 451 · function

```
TSharedPtrTS<FBufferSourceInfo> Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetSelectedStreamBufferSourceInfo(EStreamType StreamType)
```

Границы Ctags · строки 451–454

```
453 Возвращает StreamType == EStreamType::Audio ? AudioBufferSourceInfo : nullptr
```

<a id="sym-447577"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetSelectedAdaptationSetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 456 · function

```
FString Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetSelectedAdaptationSetID(EStreamType StreamType)
```

Границы Ctags · строки 456–463

```
458 Если (StreamType == EStreamType::Audio)
460   Возвращает SelectedAudioMetadata.IsValid() ? SelectedAudioMetadata->ID : FString()
462 Возвращает FString()
```

<a id="sym-447578"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::ChangeTrackStreamPreference

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 466 · function

```
IManifest::IPlayPeriod::ETrackChangeResult Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::ChangeTrackStreamPreference(EStreamType StreamType,const FStreamSelectionAttributes & StreamAttributes)
```

Границы Ctags · строки 466–482

```
468 Объявляет — TSharedPtrTS<FTrackMetadata> Metadata = SelectMetadataForAttributes(StreamType, StreamAttributes);
469 Если (Metadata.IsValid())
471   Если (StreamType == EStreamType::Audio)
473     Если (!(SelectedAudioMetadata.IsValid() && Metadata->Equals(*SelectedAudioMetadata)))
475       Записывает в SelectedAudioMetadata значение Metadata
476       Вызывает MakeBufferSourceInfoFromMetadata(StreamType, AudioBufferSourceInfo, SelectedAudioMetadata)
477       Возвращает IManifest::IPlayPeriod::ETrackChangeResult::Changed
481 Возвращает IManifest::IPlayPeriod::ETrackChangeResult::NotChanged
```

<a id="sym-447579"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::SelectInitialStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 484 · function

```
void Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::SelectInitialStream(EStreamType StreamType)
```

Границы Ctags · строки 484–491

```
486 Если (StreamType == EStreamType::Audio)
488   Записывает в SelectedAudioMetadata значение SelectMetadataForAttributes(StreamType, AudioPreferences)
489   Вызывает MakeBufferSourceInfoFromMetadata(StreamType, AudioBufferSourceInfo, SelectedAudioMetadata)
```

<a id="sym-447580"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::SelectMetadataForAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 493 · function

```
TSharedPtrTS<FTrackMetadata> Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::SelectMetadataForAttributes(EStreamType StreamType,const FStreamSelectionAttributes & InAttributes)
```

Границы Ctags · строки 493–525

```
495 Объявляет — TSharedPtrTS<FTimelineAssetMPEGAudio> Asset = MediaAsset.Pin();
496 Если (Asset.IsValid())
498   Объявляет — TArray<FTrackMetadata> Metadata;
499   Вызывает Asset->GetMetaData(Metadata, StreamType)
501   Если (InAttributes.OverrideIndex.IsSet() && InAttributes.OverrideIndex.GetValue() >= 0 && InAttributes.OverrideIndex.GetValue() < Metadata.Num())
504     Возвращает MakeSharedTS<FTrackMetadata>(Metadata[InAttributes.OverrideIndex.GetValue()])
506   Если (Metadata.Num())
510     Если (InAttributes.Language_RFC4647.IsSet())
512       Объявляет — TArray<int32> CandidateIndices;
513       Объявляет — TArray<BCP47::FLanguageTag> CandList;
514       Перебор — for(auto &Meta : Metadata)
516         Вызывает CandList.Emplace(Meta.LanguageTagRFC5646)
518       Записывает в CandidateIndices значение BCP47::FindExtendedFilteringMatch(CandList, InAttributes.Language_RFC4647.GetValue())
519       Возвращает MakeSharedTS<FTrackMetadata>(CandidateIndices.Num() ? Metadata[CandidateIndices[0]] : Metadata[0])
521     Возвращает MakeSharedTS<FTrackMetadata>(Metadata[0])
524 Возвращает nullptr
```

<a id="sym-447581"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::MakeBufferSourceInfoFromMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 527 · function

```
void Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::MakeBufferSourceInfoFromMetadata(EStreamType StreamType,TSharedPtrTS<FBufferSourceInfo> & OutBufferSourceInfo,TSharedPtrTS<FTrackMetadata> InMetadata)
```

Границы Ctags · строки 527–549

```
529 Если (InMetadata.IsValid())
531   Записывает в OutBufferSourceInfo значение MakeSharedTS<FBufferSourceInfo>()
532   Записывает в OutBufferSourceInfo->Kind значение InMetadata->Kind
533   Записывает в OutBufferSourceInfo->LanguageTag значение InMetadata->LanguageTagRFC5646
534   Записывает в OutBufferSourceInfo->Codec значение InMetadata->HighestBandwidthCodec.GetCodecName()
535   Объявляет — TSharedPtrTS<FTimelineAssetMPEGAudio> Asset = MediaAsset.Pin();
536   Записывает в OutBufferSourceInfo->PeriodID значение Asset->GetUniqueIdentifier()
537   Записывает в OutBufferSourceInfo->PeriodAdaptationSetID значение Asset->GetUniqueIdentifier() + TEXT(".") + InMetadata->ID
538   Объявляет — TArray<FTrackMetadata> Metadata;
539   Вызывает Asset->GetMetaData(Metadata, StreamType)
540   Цикл — for(int32 i=0; i<Metadata.Num(); ++i)
542     Если (Metadata[i].Equals(*InMetadata))
544       Записывает в OutBufferSourceInfo->HardIndex значение i
545       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-447582"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetMediaAsset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 560 · function

```
TSharedPtrTS<ITimelineMediaAsset> Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetMediaAsset() const
```

Границы Ctags · строки 560–564

```
562 Объявляет — TSharedPtrTS<ITimelineMediaAsset> ma = MediaAsset.Pin();
563 Возвращает ma
```

<a id="sym-447583"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::SelectStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 574 · function

```
void Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::SelectStream(const FString & AdaptationSetID,const FString & RepresentationID,int32 QualityIndex,int32 MaxQualityIndex)
```

Границы Ctags · строки 574–577

```
575 Пустое тело функции.
```

<a id="sym-447584"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::TriggerInitSegmentPreload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 579 · function

```
void Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::TriggerInitSegmentPreload(const TArray<FInitSegmentPreload> & InitSegmentsToPreload)
```

Границы Ctags · строки 579–582

```
580 Пустое тело функции.
```

<a id="sym-447585"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetStartingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 595 · function

```
IManifest::FResult Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetStartingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

Границы Ctags · строки 595–599

```
597 Объявляет — TSharedPtrTS<FTimelineAssetMPEGAudio> ma = MediaAsset.Pin();
598 Возвращает ma.IsValid() ? ma->GetStartingSegment(OutSegment, InSequenceState, StartPosition, SearchType, -1) : IManifest::FResult(IManifest::FResult::EType::NotFound)
```

<a id="sym-447586"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetContinuationSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 606 · function

```
IManifest::FResult Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetContinuationSegment(TSharedPtrTS<IStreamSegment> & OutSegment,EStreamType StreamType,const FPlayerSequenceState & SequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

Возвращает результат IManifest::FResult с аргументами IManifest::FResult::EType::NotFound. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 606–610

```
609 Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound)
```

<a id="sym-447587"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetLoopingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 625 · function

```
IManifest::FResult Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetLoopingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & SequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

Границы Ctags · строки 625–629

```
627 Объявляет — TSharedPtrTS<FTimelineAssetMPEGAudio> ma = MediaAsset.Pin();
628 Возвращает ma.IsValid() ? ma->GetLoopingSegment(OutSegment, SequenceState, StartPosition, SearchType) : IManifest::FResult(IManifest::FResult::EType::NotFound)
```

<a id="sym-447588"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::IncreaseSegmentFetchDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 639 · function

```
void Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::IncreaseSegmentFetchDelay(const FTimeValue & IncreaseAmount)
```

Границы Ctags · строки 639–642

```
640 Пустое тело функции.
```

<a id="sym-447589"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetNextSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 655 · function

```
IManifest::FResult Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetNextSegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options)
```

Границы Ctags · строки 655–659

```
657 Объявляет — TSharedPtrTS<FTimelineAssetMPEGAudio> ma = MediaAsset.Pin();
658 Возвращает ma.IsValid() ? ma->GetNextSegment(OutSegment, CurrentSegment, Options) : IManifest::FResult(IManifest::FResult::EType::NotFound)
```

<a id="sym-447590"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetRetrySegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 673 · function

```
IManifest::FResult Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetRetrySegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options,bool bReplaceWithFillerData)
```

Границы Ctags · строки 673–677

```
675 Объявляет — TSharedPtrTS<FTimelineAssetMPEGAudio> ma = MediaAsset.Pin();
676 Возвращает ma.IsValid() ? ma->GetRetrySegment(OutSegment, CurrentSegment, Options, bReplaceWithFillerData) : IManifest::FResult(IManifest::FResult::EType::NotFound)
```

<a id="sym-447591"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetAverageSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 684 · function

```
void Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetAverageSegmentDuration(FTimeValue & OutAverageSegmentDuration,const FString & AdaptationSetID,const FString & RepresentationID)
```

Границы Ctags · строки 684–691

```
686 Объявляет — TSharedPtrTS<FTimelineAssetMPEGAudio> ma = MediaAsset.Pin();
687 Если (ma.IsValid())
689   Вызывает ma->GetAverageSegmentDuration(OutAverageSegmentDuration, AdaptationSetID, RepresentationID)
```

<a id="sym-447592"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::Build

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 707 · function

```
FErrorDetail Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::Build(IPlayerSessionServices * InPlayerSessionServices,const FMPEGAudioInfoHeader & InHeader,const FString & URL)
```

Границы Ctags · строки 707–798

```
709 Записывает в PlayerSessionServices значение InPlayerSessionServices
710 Записывает в MediaURL значение URL
711 Записывает в MPEGInfoHeader значение InHeader
714 Объявляет — bool bIsUsable = false;
715 Объявляет — IPlayerStreamFilter* StreamFilter = InPlayerSessionServices->GetStreamFilter();
716 Если (StreamFilter && StreamFilter->CanDecodeStream(MPEGInfoHeader.CodecInfo))
718   Объявляет — FErrorDetail err;
719   Объявляет — TSharedPtrTS<FAdaptationSetMPEGAudio> AdaptationSet = MakeSharedTS<FAdaptationSetMPEGAudio>();
720   Записывает в err значение AdaptationSet->CreateFrom(MPEGInfoHeader, URL)
721   Если (err.IsOK())
723     Вызывает AudioAdaptationSets.Add(AdaptationSet)
725   Иначе
727     Возвращает err
730 Иначе
732   Объявляет — FErrorDetail err;
733   Вызывает err.SetFacility(Facility::EFacility::MPEGAudioPlaylist)
734   Вызывает err.SetMessage("This stream cannot be decoded")
735   Вызывает err.SetCode(ERRCODE_MANIFEST_MPEGAUDIO_NOT_DECODABLE)
736   Возвращает err
740 Если (MPEGInfoHeader.ID3v2.IsValid())
742   Объявляет — TSharedPtr<FMetadataParser, ESPMode::ThreadSafe> mp = MakeShared<FMetadataParser, ESPMode::ThreadSafe>();
744   Перебор — for(auto& it : MPEGInfoHeader.ID3v2->GetTags())
746     Если (it.Key == Utils::Make4CC('T','I','T','2'))
748       Вызывает mp->AddItem(TEXT("Title"), it.Value.Value.GetValue<FString>())
750     Иначе
750       Если (it.Key == Utils::Make4CC('T','A','L','B'))
752         Вызывает mp->AddItem(TEXT("Album"), it.Value.Value.GetValue<FString>())
754       Иначе
754         Если (it.Key == Utils::Make4CC('T','P','E','1'))
756           Вызывает mp->AddItem(TEXT("Artist"), it.Value.Value.GetValue<FString>())
758         Иначе
758           Если (it.Key == Utils::Make4CC('T','E','N','C'))
760             Вызывает mp->AddItem(TEXT("Encoder"), it.Value.Value.GetValue<FString>())
762           Иначе
762             Если (it.Key == Utils::Make4CC('T','C','O','N'))
764               Вызывает mp->AddItem(TEXT("Genre"), it.Value.Value.GetValue<FString>())
766             Иначе
766               Если (it.Key == Utils::Make4CC('T','Y','E','R'))
768                 Вызывает mp->AddItem(TEXT("Date"), it.Value.Value.GetValue<FString>())
770               Иначе
770                 Если (it.Key == Utils::Make4CC('A','P','I','C'))
772                   Вызывает mp->AddItem(TEXT("covr"), it.Value.MimeType, it.Value.Value.GetValue<TArray<uint8>>())
774                 Иначе
774                   Если (it.Key == Utils::Make4CC('T','L','E','N') || it.Key == Utils::Make4CC('M','L','L','T') || 0)
781   Вызывает PlayerSessionServices->SendMessageToPlayer(FPlaylistMetadataUpdateMessage::Create(FTimeValue(), mp, false))
783 Иначе
783   Если (MPEGInfoHeader.HTTPResponseHeaders.Contains(TEXT("icy-name")))
785     Объявляет — TSharedPtr<FMetadataParser, ESPMode::ThreadSafe> mp = MakeShared<FMetadataParser, ESPMode::ThreadSafe>();
786     Объявляет — TArray<FString> HeaderValues;
787     Вызывает MPEGInfoHeader.HTTPResponseHeaders.MultiFind(TEXT("icy-name"), HeaderValues)
788     Вызывает mp->AddItem(TEXT("Album"), HeaderValues[0])
789     Если (MPEGInfoHeader.HTTPResponseHeaders.Contains(TEXT("icy-genre")))
791       Вызывает HeaderValues.Empty()
792       Вызывает MPEGInfoHeader.HTTPResponseHeaders.MultiFind(TEXT("icy-genre"), HeaderValues)
793       Вызывает mp->AddItem(TEXT("Genre"), HeaderValues[0])
795     Вызывает PlayerSessionServices->SendMessageToPlayer(FPlaylistMetadataUpdateMessage::Create(FTimeValue(), mp, false))
797 Возвращает FErrorDetail()
```

<a id="sym-447593"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 802 · function

```
void Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

Границы Ctags · строки 802–808

```
804 Если (PlayerSessionServices)
806   Вызывает PlayerSessionServices->PostLog(Facility::EFacility::MPEGAudioPlaylist, Level, Message)
```

<a id="sym-447594"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetStartingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 813 · function

```
IManifest::FResult Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetStartingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType,int64 AtAbsoluteFilePos)
```

Границы Ctags с фрагментами · строки 813–1012

```
815 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_MPEGAudio_FindSegment)
816 Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, MPEGAudio_FindSegment)
818 Если (AudioAdaptationSets.Num())
821   Если (MPEGInfoHeader.bIsLive)
823     Объявляет — TSharedPtrTS<FStreamSegmentRequestMPEGAudio> req(new FStreamSegmentRequestMPEGAudio);
824     Записывает в OutSegment значение req
825     Записывает в req->MediaAsset значение SharedThis(this)
826     Объявляет — FTimeValue StartTime = PlayerSessionServices && PlayerSessionServices->GetSynchronizedUTCTime() ? PlayerSessionServices->GetSynchronizedUTCTime()->GetTime() : MEDIAutcTime::Current();
828     Если (MPEGInfoHeader.HTTPResponseHeaders.Contains(TEXT("icy-name")))
830       Записывает в req->CastType значение FStreamSegmentRequestMPEGAudio::ECastType::IcyCast
832     Записывает в req->FirstPTS значение StartTime
833     Записывает в req->EarliestPTS значение StartTime
834     Вызывает req->LastPTS.SetToPositiveInfinity()
835     Записывает в req->Bitrate значение MPEGInfoHeader.AverageBitrate ? MPEGInfoHeader.AverageBitrate : MPEGInfoHeader.Bitrate
836     Записывает в req->bIsContinuationSegment значение false
837     Записывает в req->bIsFirstSegment значение true
838     Записывает в req->TimestampSequenceIndex значение InSequenceState.GetSequenceIndex()
839     Записывает в req->bIsLastSegment значение false
840     Записывает в req->MPEGHeaderMask значение MPEGInfoHeader.MPEGHeaderMask
841     Записывает в req->MPEGHeaderExpectedValue значение MPEGInfoHeader.MPEGHeaderExpectedValue
842     Записывает в req->CBRFrameSize значение MPEGInfoHeader.CBRFrameSize
843     Записывает в req->bIsAAC значение MPEGInfoHeader.Type == FMPEGAudioInfoHeader::EType::ISO_14496_3
844     Записывает в req->bIsVBR значение MPEGInfoHeader.bIsVBR
845     Записывает в req->bIsLive значение true
846     Записывает в req->CodecInfo значение MPEGInfoHeader.CodecInfo
847     Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
849   Иначе
851     Объявляет — FTimeValue StartTime = StartPosition.Time;
852     Объявляет — FTimeValue PlayRangeEnd = StartPosition.Options.PlaybackRange.End;
853     Вызывает check(PlayRangeEnd.IsValid())
854     Если (PlayRangeEnd > MPEGInfoHeader.EstimatedDuration)
856       Записывает в PlayRangeEnd значение MPEGInfoHeader.EstimatedDuration
859     Объявляет — int64 ApproxByteOffset = -1;
860     Если (AtAbsoluteFilePos < 0)
862       Вызывает check(MPEGInfoHeader.EstimatedDuration.IsValid())
863       Вызывает check(MPEGInfoHeader.SampleRate)
864       Вызывает check(MPEGInfoHeader.SamplesPerFrame)
865       Вызывает check(MPEGInfoHeader.FirstDataByte >= 0)
866       Вызывает check(MPEGInfoHeader.LastDataByte > 0)
868       Объявляет — double Percentage = FMath::Clamp(StartTime.GetAsSeconds() / MPEGInfoHeader.EstimatedDuration.GetAsSeconds(), 0.0, 1.0);
870       Если (!MPEGInfoHeader.bIsVBR)
873         Вызывает check(MPEGInfoHeader.Bitrate)
874         Вызывает check(MPEGInfoHeader.CBRFrameSize)
875         Записывает в ApproxByteOffset значение MPEGInfoHeader.FirstDataByte + (MPEGInfoHeader.LastDataByte - MPEGInfoHeader.FirstDataByte) * Percentage
876         Записывает в ApproxByteOffset значение FMath::Clamp(ApproxByteOffset, MPEGInfoHeader.FirstDataByte, MPEGInfoHeader.LastDataByte)
878       Иначе
880         Вызывает check(MPEGInfoHeader.AverageBitrate)
883         Если (MPEGInfoHeader.MLLT.IsValid())
885           Объявляет — int64 StartTimeMillis = StartTime.GetAsMilliseconds();
887           Объявляет — int32 EntryIdx, LastEntryIdx=MPEGInfoHeader.MLLT->TimeAndOffsets.Num();
888           Цикл — for(EntryIdx=0; EntryIdx<LastEntryIdx-1; ++EntryIdx)
890             Если ((int64)MPEGInfoHeader.MLLT->TimeAndOffsets[EntryIdx+1].Milliseconds > StartTimeMillis)
892               Выходит из ближайшего цикла или switch — break;
895           Объявляет — int64 NextEntryOffset = EntryIdx+1 < LastEntryIdx ? (int64)MPEGInfoHeader.MLLT->TimeAndOffsets[EntryIdx+1].Offset : MPEGInfoHeader.LastDataByte - MPEGInfoHeader.FirstDataByte;
896           Объявляет — int64 NextEntryMillis = EntryIdx+1 < LastEntryIdx ? (int64)MPEGInfoHeader.MLLT->TimeAndOffsets[EntryIdx+1].Milliseconds : MPEGInfoHeader.EstimatedDuration.GetAsMilliseconds();
897           Объявляет — double Frac = (double)(StartTimeMillis - MPEGInfoHeader.MLLT->TimeAndOffsets[EntryIdx].Milliseconds) / (double)(NextEntryMillis - MPEGInfoHeader.MLLT->TimeAndOffsets[EntryIdx].Milliseconds);
898           Записывает в ApproxByteOffset значение MPEGInfoHeader.FirstDataByte + MPEGInfoHeader.MLLT->TimeAndOffsets[EntryIdx].Offset + (int64)(Frac * (NextEntryOffset - MPEGInfoHeader.MLLT->TimeAndOffsets[EntryIdx].Offset))
899           Записывает в ApproxByteOffset значение FMath::Clamp(ApproxByteOffset, MPEGInfoHeader.FirstDataByte, MPEGInfoHeader.LastDataByte)
902         Иначе
902           Если (MPEGInfoHeader.SeekTable.IsValid() && MPEGInfoHeader.FramesPerSeekTableEntry)
904             Объявляет — FTimeValue DurPerEntry = MPEGInfoHeader.EstimatedDuration / MPEGInfoHeader.SeekTable->Num();
905             Объявляет — FTimeValue DurSoFar(FTimeValue::GetZero());
906             Объявляет — int32 SeekTablePos;
907             Записывает в ApproxByteOffset значение MPEGInfoHeader.FirstDataByte
908             Цикл — for(SeekTablePos=0; SeekTablePos<MPEGInfoHeader.SeekTable->Num() && DurSoFar <= StartTime; ++SeekTablePos)
910               Обновляет DurSoFar операцией += с DurPerEntry
911               Обновляет ApproxByteOffset операцией += с MPEGInfoHeader.SeekTable->operator[](SeekTablePos)
913             Объявляет — int32 Frac = FMath::Floor(((DurSoFar - StartTime).GetAsSeconds() / DurPerEntry.GetAsSeconds() + 1.0 / (MPEGInfoHeader.FramesPerSeekTableEntry * 2)) * MPEGInfoHeader.FramesPerSeekTableEntry);
914             Объявляет — int64 Delta = FMath::Floor(MPEGInfoHeader.SeekTable->operator[](SeekTablePos-1) * (double)Frac / MPEGInfoHeader.FramesPerSeekTableEntry);
915             Обновляет ApproxByteOffset операцией -= с Delta
916             Записывает в ApproxByteOffset значение FMath::Clamp(ApproxByteOffset, MPEGInfoHeader.FirstDataByte, MPEGInfoHeader.LastDataByte)
919           Иначе
919             Если (MPEGInfoHeader.bHaveTOC)
923               Обновляет Percentage операцией *= с 100.0
924               Объявляет — int32 Idx = FMath::Floor(Percentage);
925               Объявляет — double a = MPEGInfoHeader.TOC[FMath::Clamp(Idx, 0, 99)];
926               Объявляет — double b = Idx < 99 ? MPEGInfoHeader.TOC[Idx + 1] : 256.0;
927               Объявляет — double x = a + (b - a) * (Percentage - Idx);
928               Записывает в Percentage значение x / 256.0
929               Записывает в ApproxByteOffset значение MPEGInfoHeader.FirstDataByte + (MPEGInfoHeader.LastDataByte - MPEGInfoHeader.FirstDataByte) * Percentage
930               Записывает в ApproxByteOffset значение FMath::Clamp(ApproxByteOffset, MPEGInfoHeader.FirstDataByte, MPEGInfoHeader.LastDataByte)
932             Иначе
935               Записывает в ApproxByteOffset значение MPEGInfoHeader.FirstDataByte + (MPEGInfoHeader.LastDataByte - MPEGInfoHeader.FirstDataByte) * Percentage
936               Записывает в ApproxByteOffset значение FMath::Clamp(ApproxByteOffset, MPEGInfoHeader.FirstDataByte, MPEGInfoHeader.LastDataByte)
940     Иначе
942       Записывает в ApproxByteOffset значение AtAbsoluteFilePos
944       Вызывает check(MPEGInfoHeader.LastDataByte > 0)
945       Если (ApproxByteOffset >= MPEGInfoHeader.LastDataByte)
947         Записывает в ApproxByteOffset значение -1
951     Если (ApproxByteOffset >= 0)
953       Объявляет — TSharedPtrTS<FStreamSegmentRequestMPEGAudio> req(new FStreamSegmentRequestMPEGAudio);
954       Записывает в OutSegment значение req
955       Записывает в req->MediaAsset значение SharedThis(this)
956       Вызывает check(StartTime.IsValid() && PlayRangeEnd.IsValid())
957       Записывает в req->FirstPTS значение StartTime
958       Записывает в req->EarliestPTS значение StartTime
959       Записывает в req->LastPTS значение PlayRangeEnd
961       Записывает в req->FileStartOffset значение ApproxByteOffset
962       Записывает в req->Bitrate значение MPEGInfoHeader.AverageBitrate ? MPEGInfoHeader.AverageBitrate : MPEGInfoHeader.Bitrate
963       Записывает в req->bIsContinuationSegment значение false
964       Записывает в req->bIsFirstSegment значение true
965       Записывает в req->TimestampSequenceIndex значение InSequenceState.GetSequenceIndex()
968       Объявляет — const double kSegmentDuration = 3.0;
969       Объявляет — double FrameDuration = (double)MPEGInfoHeader.SamplesPerFrame / (double)MPEGInfoHeader.SampleRate;
970       Объявляет — int32 ApproxSegmentSize = 0;
971       Если (!MPEGInfoHeader.bIsVBR)
973         Записывает в ApproxSegmentSize значение MPEGInfoHeader.CBRFrameSize * (kSegmentDuration / FrameDuration)
975       Иначе
977         Объявляет — int32 br = MPEGInfoHeader.AverageBitrate ? MPEGInfoHeader.AverageBitrate : MPEGInfoHeader.Bitrate;
978         Записывает в ApproxSegmentSize значение br * kSegmentDuration / 8.0
981       Записывает в req->FileEndOffset значение FMath::Clamp(ApproxByteOffset + ApproxSegmentSize, 0, MPEGInfoHeader.LastDataByte)
982       Записывает в req->bIsLastSegment значение req->FileEndOffset >= MPEGInfoHeader.LastDataByte
983       Записывает в req->MPEGHeaderMask значение MPEGInfoHeader.MPEGHeaderMask
984       Записывает в req->MPEGHeaderExpectedValue значение MPEGInfoHeader.MPEGHeaderExpectedValue
985       Записывает в req->CBRFrameSize значение MPEGInfoHeader.CBRFrameSize
986       Записывает в req->bIsAAC значение MPEGInfoHeader.Type == FMPEGAudioInfoHeader::EType::ISO_14496_3
987       Записывает в req->bIsVBR значение MPEGInfoHeader.bIsVBR
988       Записывает в req->bIsLive значение false
989       Записывает в req->Duration значение kSegmentDuration
990       Записывает в req->CodecInfo значение MPEGInfoHeader.CodecInfo
992       Объявляет — int64 SegmentInternalSize = req->FileEndOffset - req->FileStartOffset;
993       Если (StartTime < PlayRangeEnd && SegmentInternalSize >= 12)
995         Возвращает IManifest::FResult(IManifest::FResult::EType::Found)
997       Иначе
999         Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
1002     Иначе
1004       Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
1008 Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound).SetErrorDetail(FErrorDetail().SetError(UEMEDIA_ERROR_INSUFFICIENT_DATA) .SetFacility(Facility::EFacility::MPEGAudioPlaylist) .SetCode(ERRCODE_MANIFEST_MPEGAUDIO_STARTSEGMENT_NOT_FOUND) .SetMessage(FString::Printf(TEXT("Could not find start segment for time %lld, no valid tracks"), (long long int)StartPosition.Time.GetAsHNS())))
```

<a id="sym-447595"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetNextSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 1014 · function

```
IManifest::FResult Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetNextSegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options)
```

Границы Ctags · строки 1014–1047

```
1016 Объявляет — const FStreamSegmentRequestMPEGAudio* Request = static_cast<const FStreamSegmentRequestMPEGAudio*>(CurrentSegment.Get());
1017 Если (Request)
1020   Если (MPEGInfoHeader.bIsLive || (Request->FileEndOffset >= 0 && Request->FileEndOffset < MPEGInfoHeader.LastDataByte))
1022     Объявляет — FPlayStartPosition dummyPos;
1023     Объявляет — FPlayerSequenceState seqState;
1024     Записывает в dummyPos.Options значение Options
1025     Записывает в dummyPos.Time значение Request->LastSuccessfullyUsedPTS
1026     Вызывает seqState.SetSequenceIndex(Request->TimestampSequenceIndex)
1027     Объявляет — IManifest::FResult res = GetStartingSegment(OutSegment, seqState, dummyPos, ESearchType::Same, Request->LastSuccessfullyUsedBytePos);
1028     Если (res.GetType() == IManifest::FResult::EType::Found)
1030       Объявляет — FStreamSegmentRequestMPEGAudio* NextRequest = static_cast<FStreamSegmentRequestMPEGAudio*>(OutSegment.Get());
1031       Записывает в NextRequest->bIsContinuationSegment значение true
1032       Если (!MPEGInfoHeader.bIsLive)
1034         Записывает в NextRequest->bIsFirstSegment значение false
1035         Записывает в NextRequest->EarliestPTS значение Request->EarliestPTS
1036         Записывает в NextRequest->LastPTS значение Request->LastPTS
1038       Иначе
1040         Записывает в NextRequest->NumOverallRetries значение Request->NumOverallRetries + 1
1042       Возвращает res
1046 Возвращает IManifest::FResult(IManifest::FResult::EType::PastEOS)
```

<a id="sym-447596"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetRetrySegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 1049 · function

```
IManifest::FResult Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetRetrySegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options,bool bReplaceWithFillerData)
```

Границы Ctags · строки 1049–1071

```
1051 Объявляет — const FStreamSegmentRequestMPEGAudio* Request = static_cast<const FStreamSegmentRequestMPEGAudio*>(CurrentSegment.Get());
1052 Если (Request)
1054   Объявляет — FPlayStartPosition dummyPos;
1055   Объявляет — FPlayerSequenceState seqState;
1056   Записывает в dummyPos.Options значение Options
1057   Записывает в dummyPos.Time значение Request->LastSuccessfullyUsedPTS.IsValid() ? Request->LastSuccessfullyUsedPTS : Request->FirstPTS
1058   Вызывает seqState.SetSequenceIndex(Request->TimestampSequenceIndex)
1059   Объявляет — IManifest::FResult res = GetStartingSegment(OutSegment, seqState, dummyPos, ESearchType::Same, Request->LastSuccessfullyUsedBytePos);
1060   Если (res.GetType() == IManifest::FResult::EType::Found)
1062     Объявляет — FStreamSegmentRequestMPEGAudio* RetryRequest = static_cast<FStreamSegmentRequestMPEGAudio*>(OutSegment.Get());
1063     Записывает в RetryRequest->bIsContinuationSegment значение true
1064     Записывает в RetryRequest->NumOverallRetries значение Request->NumOverallRetries + 1
1065     Записывает в RetryRequest->EarliestPTS значение Request->EarliestPTS
1066     Записывает в RetryRequest->LastPTS значение Request->LastPTS
1067     Возвращает res
1070 Возвращает IManifest::FResult(IManifest::FResult::EType::NotFound)
```

<a id="sym-447597"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetLoopingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 1074 · function

```
IManifest::FResult Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetLoopingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & SequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

Возвращает результат GetStartingSegment с аргументами OutSegment, SequenceState, StartPosition, SearchType, -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1074–1077

```
1076 Возвращает GetStartingSegment(OutSegment, SequenceState, StartPosition, SearchType, -1)
```

<a id="sym-447598"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetAverageSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 1080 · function

```
void Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetAverageSegmentDuration(FTimeValue & OutAverageSegmentDuration,const FString & AdaptationSetID,const FString & RepresentationID)
```

Передаёт управление OutAverageSegmentDuration.SetFromSeconds с аргументами 5.0. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1080–1084

```
1083 Вызывает OutAverageSegmentDuration.SetFromSeconds(5.0)
```

<a id="sym-447599"></a>

## Electra::FManifestMPEGAudioInternal::FAdaptationSetMPEGAudio::CreateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 1086 · function

```
FErrorDetail Electra::FManifestMPEGAudioInternal::FAdaptationSetMPEGAudio::CreateFrom(const FMPEGAudioInfoHeader & InHeader,const FString & URL)
```

Границы Ctags · строки 1086–1098

```
1088 Записывает в Representation значение MakeSharedTS<FRepresentationMPEGAudio>()
1089 Объявляет — FErrorDetail err = Representation->CreateFrom(InHeader, URL);
1090 Если (err.IsOK())
1092   Записывает в CodecRFC6381 значение Representation->GetCodecInformation().GetCodecSpecifierRFC6381()
1093   Записывает в UniqueIdentifier значение Representation->GetUniqueIdentifier()
1094   Вызывает BCP47::ParseRFC5646Tag(LanguageTag, Representation->GetLanguage())
1095   Записывает в bIsLivecast значение InHeader.bIsLive
1097 Возвращает err
```

<a id="sym-447600"></a>

## Electra::FManifestMPEGAudioInternal::FAdaptationSetMPEGAudio::IsLowLatencyEnabled

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 1100 · function

```
bool Electra::FManifestMPEGAudioInternal::FAdaptationSetMPEGAudio::IsLowLatencyEnabled() const
```

Границы Ctags · строки 1100–1107

```
1102 Ветка препроцессора — #if USE_LOW_LATENCY_DESCRIPTOR
1103   Возвращает bIsLivecast
1104   Ветка препроцессора — #else
1105     Возвращает false
```

<a id="sym-447601"></a>

## Electra::FManifestMPEGAudioInternal::FRepresentationMPEGAudio::CreateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.cpp, строка 1110 · function

```
FErrorDetail Electra::FManifestMPEGAudioInternal::FRepresentationMPEGAudio::CreateFrom(const FMPEGAudioInfoHeader & InHeader,const FString & URL)
```

Границы Ctags · строки 1110–1149

```
1112 Записывает в CodecInformation значение InHeader.CodecInfo
1115 Записывает в UniqueIdentifier значение TEXT("1")
1118 Если (InHeader.ID3v2.IsValid() && InHeader.ID3v2->HaveTag(Utils::Make4CC('T','I','T','2')))
1120   Объявляет — MPEG::FID3V2Metadata::FItem Tit2;
1121   Вызывает InHeader.ID3v2->GetTag(Tit2, Utils::Make4CC('T','I','T','2'))
1122   Записывает в Name значение Tit2.Value.GetValue<FString>()
1124 Иначе
1126   Записывает в Name значение TEXT("Unknown")
1130 Если (InHeader.ID3v2.IsValid() && InHeader.ID3v2->HaveTag(Utils::Make4CC('T','L','A','N')))
1132   Объявляет — MPEG::FID3V2Metadata::FItem TLan;
1133   Вызывает InHeader.ID3v2->GetTag(TLan, Utils::Make4CC('T','L','A','N'))
1134   Записывает в Language639_2 значение TLan.Value.GetValue<FString>()
1136 Иначе
1138   Записывает в Language639_2 значение TEXT("und")
1141 Записывает в Bitrate значение InHeader.AverageBitrate ? InHeader.AverageBitrate : InHeader.Bitrate
1142 Записывает в Bitrate значение Bitrate <= 0 ? 64000 : Bitrate
1144 Если (!CodecInformation.GetBitrate())
1146   Вызывает CodecInformation.SetBitrate(Bitrate)
1148 Возвращает FErrorDetail()
```

<a id="sym-447602"></a>

## Electra::FManifestMPEGAudioInternal::FManifestMPEGAudioInternal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 77 · prototype

```
Electra::FManifestMPEGAudioInternal::FManifestMPEGAudioInternal(IPlayerSessionServices * InPlayerSessionServices)
```

[Разбор связанной реализации](symbols-0448.md#sym-447544)

<a id="sym-447603"></a>

## Electra::FManifestMPEGAudioInternal::~FManifestMPEGAudioInternal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 78 · prototype

```
Electra::FManifestMPEGAudioInternal::~FManifestMPEGAudioInternal()
```

[Разбор связанной реализации](symbols-0448.md#sym-447545)

<a id="sym-447604"></a>

## Electra::FManifestMPEGAudioInternal::Build

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 80 · prototype

```
FErrorDetail Electra::FManifestMPEGAudioInternal::Build(const FMPEGAudioInfoHeader & InHeader,const FString & URL)
```

[Разбор связанной реализации](symbols-0448.md#sym-447546)

<a id="sym-447605"></a>

## Electra::FManifestMPEGAudioInternal::GetMediaFormatType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 82 · prototype

```
EMediaFormatType Electra::FManifestMPEGAudioInternal::GetMediaFormatType() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447548)

<a id="sym-447606"></a>

## Electra::FManifestMPEGAudioInternal::ReloadsPlaylistPeriodically

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 83 · prototype

```
bool Electra::FManifestMPEGAudioInternal::ReloadsPlaylistPeriodically() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447549)

<a id="sym-447607"></a>

## Electra::FManifestMPEGAudioInternal::SupportsMultipleTracksPerKind

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 84 · prototype

```
bool Electra::FManifestMPEGAudioInternal::SupportsMultipleTracksPerKind() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447550)

<a id="sym-447608"></a>

## Electra::FManifestMPEGAudioInternal::OrderOfTracksCanChangeDynamically

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 85 · prototype

```
bool Electra::FManifestMPEGAudioInternal::OrderOfTracksCanChangeDynamically() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447551)

<a id="sym-447609"></a>

## Electra::FManifestMPEGAudioInternal::GetPresentationType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 86 · prototype

```
EType Electra::FManifestMPEGAudioInternal::GetPresentationType() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447552)

<a id="sym-447610"></a>

## Electra::FManifestMPEGAudioInternal::GetReplayType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 87 · function

```
EReplayEventType Electra::FManifestMPEGAudioInternal::GetReplayType() const
```

AST · строки 87–88

```
88 Возвращает IManifest::EReplayEventType::NoReplay
```

<a id="sym-447611"></a>

## Electra::FManifestMPEGAudioInternal::GetLowLatencyDescriptor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 89 · prototype

```
TSharedPtrTS<const FLowLatencyDescriptor> Electra::FManifestMPEGAudioInternal::GetLowLatencyDescriptor() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447559)

<a id="sym-447612"></a>

## Electra::FManifestMPEGAudioInternal::CalculateCurrentLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 90 · prototype

```
FTimeValue Electra::FManifestMPEGAudioInternal::CalculateCurrentLiveLatency(const FTimeValue & InCurrentPlaybackPosition,const FTimeValue & InEncoderLatency,bool bViaLatencyElement) const
```

[Разбор связанной реализации](symbols-0448.md#sym-447560)

<a id="sym-447613"></a>

## Electra::FManifestMPEGAudioInternal::GetAnchorTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 91 · function

```
FTimeValue Electra::FManifestMPEGAudioInternal::GetAnchorTime() const
```

Возвращает результат FTimeValue::GetZero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–92

```
92 Возвращает FTimeValue::GetZero()
```

<a id="sym-447614"></a>

## Electra::FManifestMPEGAudioInternal::GetTotalTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 93 · function

```
FTimeRange Electra::FManifestMPEGAudioInternal::GetTotalTimeRange() const
```

AST · строки 93–94

```
94 Возвращает MediaAsset.IsValid() ? MediaAsset->GetTimeRange() : FTimeRange()
```

<a id="sym-447615"></a>

## Electra::FManifestMPEGAudioInternal::GetSeekableTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 95 · function

```
FTimeRange Electra::FManifestMPEGAudioInternal::GetSeekableTimeRange() const
```

Возвращает результат GetTotalTimeRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–96

```
96 Возвращает GetTotalTimeRange()
```

<a id="sym-447616"></a>

## Electra::FManifestMPEGAudioInternal::GetPlaybackRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 97 · prototype

```
FTimeRange Electra::FManifestMPEGAudioInternal::GetPlaybackRange(EPlaybackRangeType InRangeType) const
```

[Разбор связанной реализации](symbols-0448.md#sym-447555)

<a id="sym-447617"></a>

## Electra::FManifestMPEGAudioInternal::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 98 · function

```
FTimeValue Electra::FManifestMPEGAudioInternal::GetDuration() const
```

AST · строки 98–99

```
99 Возвращает MediaAsset.IsValid() ? MediaAsset->GetDuration() : FTimeValue()
```

<a id="sym-447618"></a>

## Electra::FManifestMPEGAudioInternal::GetDefaultStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 100 · function

```
FTimeValue Electra::FManifestMPEGAudioInternal::GetDefaultStartTime() const
```

AST · строки 100–101

```
101 Возвращает DefaultStartTime
```

<a id="sym-447619"></a>

## Electra::FManifestMPEGAudioInternal::ClearDefaultStartTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 102 · function

```
void Electra::FManifestMPEGAudioInternal::ClearDefaultStartTime()
```

Передаёт управление DefaultStartTime.SetToInvalid без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 102–103

```
103 Вызывает DefaultStartTime.SetToInvalid()
```

<a id="sym-447620"></a>

## Electra::FManifestMPEGAudioInternal::GetDefaultEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 104 · function

```
FTimeValue Electra::FManifestMPEGAudioInternal::GetDefaultEndTime() const
```

AST · строки 104–105

```
105 Возвращает DefaultEndTime
```

<a id="sym-447621"></a>

## Electra::FManifestMPEGAudioInternal::ClearDefaultEndTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 106 · function

```
void Electra::FManifestMPEGAudioInternal::ClearDefaultEndTime()
```

Передаёт управление DefaultEndTime.SetToInvalid без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 106–107

```
107 Вызывает DefaultEndTime.SetToInvalid()
```

<a id="sym-447622"></a>

## Electra::FManifestMPEGAudioInternal::GetTrackMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 108 · prototype

```
void Electra::FManifestMPEGAudioInternal::GetTrackMetadata(TArray<FTrackMetadata> & OutMetadata,EStreamType StreamType) const
```

[Разбор связанной реализации](symbols-0448.md#sym-447553)

<a id="sym-447623"></a>

## Electra::FManifestMPEGAudioInternal::UpdateRunningMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 109 · prototype

```
void Electra::FManifestMPEGAudioInternal::UpdateRunningMetaData(TSharedPtrTS<FMetadataParser> InUpdatedMetaData)
```

[Разбор связанной реализации](symbols-0448.md#sym-447554)

<a id="sym-447624"></a>

## Electra::FManifestMPEGAudioInternal::GetMinBufferTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 110 · prototype

```
FTimeValue Electra::FManifestMPEGAudioInternal::GetMinBufferTime() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447556)

<a id="sym-447625"></a>

## Electra::FManifestMPEGAudioInternal::GetDesiredLiveLatency

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 111 · prototype

```
FTimeValue Electra::FManifestMPEGAudioInternal::GetDesiredLiveLatency() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447557)

<a id="sym-447626"></a>

## Electra::FManifestMPEGAudioInternal::GetLiveEdgePlayMode

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 112 · prototype

```
ELiveEdgePlayMode Electra::FManifestMPEGAudioInternal::GetLiveEdgePlayMode() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447558)

<a id="sym-447627"></a>

## Electra::FManifestMPEGAudioInternal::GetPossiblePlaybackRates

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 114 · prototype

```
TRangeSet<double> Electra::FManifestMPEGAudioInternal::GetPossiblePlaybackRates(EPlayRateType InForType) const
```

[Разбор связанной реализации](symbols-0448.md#sym-447562)

<a id="sym-447628"></a>

## Electra::FManifestMPEGAudioInternal::GetProducerReferenceTimeInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 115 · prototype

```
TSharedPtrTS<IProducerReferenceTimeInfo> Electra::FManifestMPEGAudioInternal::GetProducerReferenceTimeInfo(int64 ID) const
```

[Разбор связанной реализации](symbols-0448.md#sym-447561)

<a id="sym-447629"></a>

## Electra::FManifestMPEGAudioInternal::UpdateDynamicRefetchCounter

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 116 · prototype

```
void Electra::FManifestMPEGAudioInternal::UpdateDynamicRefetchCounter()
```

[Разбор связанной реализации](symbols-0448.md#sym-447563)

<a id="sym-447630"></a>

## Electra::FManifestMPEGAudioInternal::PrepareForLooping

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 117 · function

```
void Electra::FManifestMPEGAudioInternal::PrepareForLooping(int32 InNumLoopsToAdd)
```

AST · строки 117–118

```
118 Пустое тело функции.
```

<a id="sym-447631"></a>

## Electra::FManifestMPEGAudioInternal::TriggerClockSync

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 119 · prototype

```
void Electra::FManifestMPEGAudioInternal::TriggerClockSync(EClockSyncType InClockSyncType)
```

Реализация для этой записи пока не установлена.

<a id="sym-447632"></a>

## Electra::FManifestMPEGAudioInternal::TriggerPlaylistRefresh

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 120 · prototype

```
void Electra::FManifestMPEGAudioInternal::TriggerPlaylistRefresh()
```

[Разбор связанной реализации](symbols-0448.md#sym-447565)

<a id="sym-447633"></a>

## Electra::FManifestMPEGAudioInternal::ReachedStableBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 121 · function

```
void Electra::FManifestMPEGAudioInternal::ReachedStableBuffer()
```

AST · строки 121–122

```
122 Пустое тело функции.
```

<a id="sym-447634"></a>

## Electra::FManifestMPEGAudioInternal::CreateStreamReaderHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 124 · prototype

```
IStreamReader * Electra::FManifestMPEGAudioInternal::CreateStreamReaderHandler()
```

[Разбор связанной реализации](symbols-0448.md#sym-447566)

<a id="sym-447635"></a>

## Electra::FManifestMPEGAudioInternal::FindPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 125 · prototype

```
FResult Electra::FManifestMPEGAudioInternal::FindPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

[Разбор связанной реализации](symbols-0448.md#sym-447567)

<a id="sym-447636"></a>

## Electra::FManifestMPEGAudioInternal::FindNextPlayPeriod

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 126 · prototype

```
FResult Electra::FManifestMPEGAudioInternal::FindNextPlayPeriod(TSharedPtrTS<IPlayPeriod> & OutPlayPeriod,TSharedPtrTS<const IStreamSegment> CurrentSegment)
```

[Разбор связанной реализации](symbols-0448.md#sym-447568)

<a id="sym-447637"></a>

## Electra::FManifestMPEGAudioInternal::FRepresentationMPEGAudio::~FRepresentationMPEGAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 131 · prototype

```
Electra::FManifestMPEGAudioInternal::FRepresentationMPEGAudio::~FRepresentationMPEGAudio()
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-447638"></a>

## Electra::FManifestMPEGAudioInternal::FRepresentationMPEGAudio::CreateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 133 · prototype

```
FErrorDetail Electra::FManifestMPEGAudioInternal::FRepresentationMPEGAudio::CreateFrom(const FMPEGAudioInfoHeader & InHeader,const FString & URL)
```

[Разбор связанной реализации](symbols-0448.md#sym-447601)

<a id="sym-447639"></a>

## Electra::FManifestMPEGAudioInternal::FRepresentationMPEGAudio::GetUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 135 · function

```
FString Electra::FManifestMPEGAudioInternal::FRepresentationMPEGAudio::GetUniqueIdentifier() const
```

AST · строки 135–136

```
136 Возвращает UniqueIdentifier
```

<a id="sym-447640"></a>

## Electra::FManifestMPEGAudioInternal::FRepresentationMPEGAudio::GetCodecInformation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 137 · function

```
const FStreamCodecInformation & Electra::FManifestMPEGAudioInternal::FRepresentationMPEGAudio::GetCodecInformation() const
```

Границы Ctags · строки 137–138

```
138 Возвращает CodecInformation
```

<a id="sym-447641"></a>

## Electra::FManifestMPEGAudioInternal::FRepresentationMPEGAudio::GetBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 139 · function

```
int32 Electra::FManifestMPEGAudioInternal::FRepresentationMPEGAudio::GetBitrate() const
```

AST · строки 139–140

```
140 Возвращает Bitrate
```

<a id="sym-447642"></a>

## Electra::FManifestMPEGAudioInternal::FRepresentationMPEGAudio::GetQualityIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 141 · function

```
int32 Electra::FManifestMPEGAudioInternal::FRepresentationMPEGAudio::GetQualityIndex() const
```

AST · строки 141–142

```
142 Возвращает 0
```

<a id="sym-447643"></a>

## Electra::FManifestMPEGAudioInternal::FRepresentationMPEGAudio::CanBePlayed

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 143 · function

```
bool Electra::FManifestMPEGAudioInternal::FRepresentationMPEGAudio::CanBePlayed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 143–144

```
144 Возвращает true
```

<a id="sym-447644"></a>

## Electra::FManifestMPEGAudioInternal::FRepresentationMPEGAudio::GetName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 145 · function

```
const FString & Electra::FManifestMPEGAudioInternal::FRepresentationMPEGAudio::GetName() const
```

Границы Ctags · строки 145–146

```
146 Возвращает Name
```

<a id="sym-447645"></a>

## Electra::FManifestMPEGAudioInternal::FRepresentationMPEGAudio::SetName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 147 · function

```
void Electra::FManifestMPEGAudioInternal::FRepresentationMPEGAudio::SetName(const FString & InNewName)
```

Выполняет присваивание Name из InNewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–148

```
148 Записывает в Name значение InNewName
```

<a id="sym-447646"></a>

## Electra::FManifestMPEGAudioInternal::FRepresentationMPEGAudio::GetLanguage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 149 · function

```
const FString & Electra::FManifestMPEGAudioInternal::FRepresentationMPEGAudio::GetLanguage() const
```

Границы Ctags · строки 149–150

```
150 Возвращает Language639_2
```

<a id="sym-447647"></a>

## Electra::FManifestMPEGAudioInternal::FRepresentationMPEGAudio::SetLanguage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 151 · function

```
void Electra::FManifestMPEGAudioInternal::FRepresentationMPEGAudio::SetLanguage(const FString & InNewName)
```

Выполняет присваивание Language639_2 из InNewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 151–152

```
152 Записывает в Language639_2 значение InNewName
```

<a id="sym-447648"></a>

## Electra::FManifestMPEGAudioInternal::FAdaptationSetMPEGAudio::~FAdaptationSetMPEGAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 164 · prototype

```
Electra::FManifestMPEGAudioInternal::FAdaptationSetMPEGAudio::~FAdaptationSetMPEGAudio()
```

Явное объявление · строки 164–164

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-447649"></a>

## Electra::FManifestMPEGAudioInternal::FAdaptationSetMPEGAudio::CreateFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 166 · prototype

```
FErrorDetail Electra::FManifestMPEGAudioInternal::FAdaptationSetMPEGAudio::CreateFrom(const FMPEGAudioInfoHeader & InHeader,const FString & URL)
```

[Разбор связанной реализации](symbols-0448.md#sym-447599)

<a id="sym-447650"></a>

## Electra::FManifestMPEGAudioInternal::FAdaptationSetMPEGAudio::GetUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 168 · function

```
FString Electra::FManifestMPEGAudioInternal::FAdaptationSetMPEGAudio::GetUniqueIdentifier() const
```

AST · строки 168–169

```
169 Возвращает UniqueIdentifier
```

<a id="sym-447651"></a>

## Electra::FManifestMPEGAudioInternal::FAdaptationSetMPEGAudio::GetListOfCodecs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 170 · function

```
FString Electra::FManifestMPEGAudioInternal::FAdaptationSetMPEGAudio::GetListOfCodecs() const
```

AST · строки 170–171

```
171 Возвращает CodecRFC6381
```

<a id="sym-447652"></a>

## Electra::FManifestMPEGAudioInternal::FAdaptationSetMPEGAudio::GetLanguageTag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 172 · function

```
const BCP47::FLanguageTag & Electra::FManifestMPEGAudioInternal::FAdaptationSetMPEGAudio::GetLanguageTag() const
```

Границы Ctags · строки 172–173

```
173 Возвращает LanguageTag
```

<a id="sym-447653"></a>

## Electra::FManifestMPEGAudioInternal::FAdaptationSetMPEGAudio::GetNumberOfRepresentations

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 174 · function

```
int32 Electra::FManifestMPEGAudioInternal::FAdaptationSetMPEGAudio::GetNumberOfRepresentations() const
```

AST · строки 174–175

```
175 Возвращает Representation.IsValid() ? 1 : 0
```

<a id="sym-447654"></a>

## Electra::FManifestMPEGAudioInternal::FAdaptationSetMPEGAudio::IsLowLatencyEnabled

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 176 · prototype

```
bool Electra::FManifestMPEGAudioInternal::FAdaptationSetMPEGAudio::IsLowLatencyEnabled() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447600)

<a id="sym-447655"></a>

## Electra::FManifestMPEGAudioInternal::FAdaptationSetMPEGAudio::GetRepresentationByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 177 · function

```
TSharedPtrTS<IPlaybackAssetRepresentation> Electra::FManifestMPEGAudioInternal::FAdaptationSetMPEGAudio::GetRepresentationByIndex(int32 RepresentationIndex) const
```

AST · строки 177–178

```
178 Возвращает RepresentationIndex == 0 ? Representation : TSharedPtrTS<IPlaybackAssetRepresentation>()
```

<a id="sym-447656"></a>

## Electra::FManifestMPEGAudioInternal::FAdaptationSetMPEGAudio::GetRepresentationByUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 179 · function

```
TSharedPtrTS<IPlaybackAssetRepresentation> Electra::FManifestMPEGAudioInternal::FAdaptationSetMPEGAudio::GetRepresentationByUniqueIdentifier(const FString & InUniqueIdentifier) const
```

AST · строки 179–180

```
180 Возвращает Representation.IsValid() && Representation->GetUniqueIdentifier() == InUniqueIdentifier ? Representation : TSharedPtrTS<IPlaybackAssetRepresentation>()
```

<a id="sym-447657"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::FTimelineAssetMPEGAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 192 · function

```
Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::FTimelineAssetMPEGAudio()
```

AST · строки 192–194

```
193 Инициализирует — : PlayerSessionServices(nullptr)
194 Пустое тело функции.
```

<a id="sym-447658"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::~FTimelineAssetMPEGAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 196 · prototype

```
Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::~FTimelineAssetMPEGAudio()
```

Явное объявление · строки 196–196

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-447659"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::Build

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 198 · prototype

```
FErrorDetail Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::Build(IPlayerSessionServices * InPlayerSessionServices,const FMPEGAudioInfoHeader & InHeader,const FString & URL)
```

[Разбор связанной реализации](symbols-0448.md#sym-447592)

<a id="sym-447660"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 200 · function

```
FTimeRange Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetTimeRange() const
```

AST · строки 200–206

```
202 Объявляет — FTimeRange tr;
203 Вызывает tr.Start.SetToZero()
204 Записывает в tr.End значение GetDuration()
205 Возвращает tr
```

<a id="sym-447661"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 208 · function

```
FTimeValue Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetDuration() const
```

AST · строки 208–211

```
210 Возвращает MPEGInfoHeader.EstimatedDuration
```

<a id="sym-447662"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetAssetIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 213 · function

```
FString Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetAssetIdentifier() const
```

Возвращает результат FString с аргументами "mpegaudio-asset.0". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–214

```
214 Возвращает FString("mpegaudio-asset.0")
```

<a id="sym-447663"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetUniqueIdentifier

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 215 · function

```
FString Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetUniqueIdentifier() const
```

Возвращает результат FString с аргументами "mpegaudio-media.0". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–216

```
216 Возвращает FString("mpegaudio-media.0")
```

<a id="sym-447664"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetNumberOfAdaptationSets

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 217 · function

```
int32 Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetNumberOfAdaptationSets(EStreamType OfStreamType) const
```

AST · строки 217–220

```
219 Возвращает OfStreamType == EStreamType::Audio ? AudioAdaptationSets.Num() : 0
```

<a id="sym-447665"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetAdaptationSetByTypeAndIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 221 · function

```
TSharedPtrTS<IPlaybackAssetAdaptationSet> Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetAdaptationSetByTypeAndIndex(EStreamType OfStreamType,int32 AdaptationSetIndex) const
```

AST · строки 221–224

```
223 Возвращает OfStreamType == EStreamType::Audio ? AdaptationSetIndex < AudioAdaptationSets.Num() ? AudioAdaptationSets[AdaptationSetIndex] : TSharedPtrTS<IPlaybackAssetAdaptationSet>() : TSharedPtrTS<IPlaybackAssetAdaptationSet>()
```

<a id="sym-447666"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 226 · function

```
void Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetMetaData(TArray<FTrackMetadata> & OutMetadata,EStreamType StreamType) const
```

AST · строки 226–257

```
228 Цикл — for(int32 i=0, iMax=GetNumberOfAdaptationSets(StreamType); i<iMax; ++i)
230   Объявляет — TSharedPtrTS<FAdaptationSetMPEGAudio> AdaptSet = StaticCastSharedPtr<FAdaptationSetMPEGAudio>(GetAdaptationSetByTypeAndIndex(StreamType, i));
231   Если (AdaptSet.IsValid())
233     Объявляет — FTrackMetadata tm;
234     Записывает в tm.ID значение AdaptSet->GetUniqueIdentifier()
235     Записывает в tm.LanguageTagRFC5646 значение AdaptSet->GetLanguageTag()
236     Записывает в tm.Kind значение i==0 ? TEXT("main") : TEXT("translation")
238     Цикл — for(int32 j=0, jMax=AdaptSet->GetNumberOfRepresentations(); j<jMax; ++j)
240       Объявляет — TSharedPtrTS<FRepresentationMPEGAudio> Repr = StaticCastSharedPtr<FRepresentationMPEGAudio>(AdaptSet->GetRepresentationByIndex(j));
241       Если (Repr.IsValid())
243         Объявляет — FStreamMetadata sd;
244         Записывает в sd.Bandwidth значение Repr->GetBitrate()
245         Записывает в sd.CodecInformation значение Repr->GetCodecInformation()
246         Записывает в sd.ID значение Repr->GetUniqueIdentifier()
248         Записывает в tm.HighestBandwidth значение sd.Bandwidth
249         Записывает в tm.HighestBandwidthCodec значение sd.CodecInformation
250         Записывает в tm.Label значение Repr->GetName()
251         Вызывает tm.StreamDetails.Emplace(MoveTemp(sd))
254     Вызывает OutMetadata.Emplace(MoveTemp(tm))
```

<a id="sym-447667"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::UpdateRunningMetaData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 259 · function

```
void Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::UpdateRunningMetaData(const FString & InKindOfValue,const FVariant & InNewValue)
```

AST · строки 259–281

```
261 Если (InKindOfValue.Equals(TEXT("Title")))
263   Если (GetNumberOfAdaptationSets(EStreamType::Audio))
265     Объявляет — TSharedPtrTS<FAdaptationSetMPEGAudio> AdaptSet = StaticCastSharedPtr<FAdaptationSetMPEGAudio>(GetAdaptationSetByTypeAndIndex(EStreamType::Audio, 0));
266     Если (AdaptSet.IsValid() && AdaptSet->GetNumberOfRepresentations())
268       Объявляет — TSharedPtrTS<FRepresentationMPEGAudio> Repr = StaticCastSharedPtr<FRepresentationMPEGAudio>(AdaptSet->GetRepresentationByIndex(0));
269       Если (Repr.IsValid())
271         Вызывает Repr->SetName(InNewValue.GetValue<FString>())
275   Если (!MPEGInfoHeader.ID3v2.IsValid())
277     Записывает в MPEGInfoHeader.ID3v2 значение MakeSharedTS<MPEG::FID3V2Metadata>()
279   Вызывает MPEGInfoHeader.ID3v2->GetTags().Add(Utils::Make4CC('T','I','T','2'), MPEG::FID3V2Metadata::FItem({.Value = InNewValue }))
```

<a id="sym-447668"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetStartingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 283 · prototype

```
FResult Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetStartingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType,int64 AtAbsoluteFilePos)
```

[Разбор связанной реализации](symbols-0448.md#sym-447594)

<a id="sym-447669"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetNextSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 284 · prototype

```
FResult Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetNextSegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options)
```

[Разбор связанной реализации](symbols-0448.md#sym-447595)

<a id="sym-447670"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetRetrySegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 285 · prototype

```
FResult Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetRetrySegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options,bool bReplaceWithFillerData)
```

[Разбор связанной реализации](symbols-0448.md#sym-447596)

<a id="sym-447671"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetLoopingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 286 · prototype

```
FResult Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetLoopingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

[Разбор связанной реализации](symbols-0448.md#sym-447597)

<a id="sym-447672"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetAverageSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 288 · prototype

```
void Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetAverageSegmentDuration(FTimeValue & OutAverageSegmentDuration,const FString & AdaptationSetID,const FString & RepresentationID)
```

[Разбор связанной реализации](symbols-0448.md#sym-447598)

<a id="sym-447673"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetMediaURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 289 · function

```
const FString & Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::GetMediaURL() const
```

Границы Ctags · строки 289–290

```
290 Возвращает MediaURL
```

<a id="sym-447674"></a>

## Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 293 · prototype

```
void Electra::FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

[Разбор связанной реализации](symbols-0448.md#sym-447593)

<a id="sym-447675"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::FPlayPeriodMPEGAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 304 · prototype

```
Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::FPlayPeriodMPEGAudio(TSharedPtrTS<FTimelineAssetMPEGAudio> InMediaAsset)
```

Реализация для этой записи пока не установлена.

<a id="sym-447676"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::~FPlayPeriodMPEGAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 305 · prototype

```
Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::~FPlayPeriodMPEGAudio()
```

[Разбор связанной реализации](symbols-0448.md#sym-447570)

<a id="sym-447677"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::SetStreamPreferences

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 306 · prototype

```
void Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::SetStreamPreferences(EStreamType ForStreamType,const FStreamSelectionAttributes & StreamAttributes)
```

[Разбор связанной реализации](symbols-0448.md#sym-447571)

<a id="sym-447678"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetReadyState

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 307 · prototype

```
EReadyState Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetReadyState()
```

[Разбор связанной реализации](symbols-0448.md#sym-447573)

<a id="sym-447679"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::Load

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 308 · prototype

```
void Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::Load()
```

[Разбор связанной реализации](symbols-0448.md#sym-447574)

<a id="sym-447680"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::PrepareForPlay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 309 · prototype

```
void Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::PrepareForPlay()
```

[Разбор связанной реализации](symbols-0448.md#sym-447575)

<a id="sym-447681"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetDefaultStartingBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 310 · prototype

```
int64 Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetDefaultStartingBitrate() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447572)

<a id="sym-447682"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetSelectedStreamBufferSourceInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 311 · prototype

```
TSharedPtrTS<FBufferSourceInfo> Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetSelectedStreamBufferSourceInfo(EStreamType StreamType)
```

[Разбор связанной реализации](symbols-0448.md#sym-447576)

<a id="sym-447683"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetSelectedAdaptationSetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 312 · prototype

```
FString Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetSelectedAdaptationSetID(EStreamType StreamType)
```

[Разбор связанной реализации](symbols-0448.md#sym-447577)

<a id="sym-447684"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::ChangeTrackStreamPreference

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 313 · prototype

```
ETrackChangeResult Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::ChangeTrackStreamPreference(EStreamType ForStreamType,const FStreamSelectionAttributes & StreamAttributes)
```

[Разбор связанной реализации](symbols-0448.md#sym-447578)

<a id="sym-447685"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetMediaAsset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 314 · prototype

```
TSharedPtrTS<ITimelineMediaAsset> Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetMediaAsset() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447582)

<a id="sym-447686"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::SelectStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 315 · prototype

```
void Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::SelectStream(const FString & AdaptationSetID,const FString & RepresentationID,int32 QualityIndex,int32 MaxQualityIndex)
```

[Разбор связанной реализации](symbols-0448.md#sym-447583)

<a id="sym-447687"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::TriggerInitSegmentPreload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 316 · prototype

```
void Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::TriggerInitSegmentPreload(const TArray<FInitSegmentPreload> & InitSegmentsToPreload)
```

[Разбор связанной реализации](symbols-0448.md#sym-447584)

<a id="sym-447688"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetStartingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 317 · prototype

```
FResult Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetStartingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

[Разбор связанной реализации](symbols-0448.md#sym-447585)

<a id="sym-447689"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetContinuationSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 318 · prototype

```
FResult Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetContinuationSegment(TSharedPtrTS<IStreamSegment> & OutSegment,EStreamType StreamType,const FPlayerSequenceState & LoopState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

[Разбор связанной реализации](symbols-0448.md#sym-447586)

<a id="sym-447690"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetNextSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 319 · prototype

```
FResult Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetNextSegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options)
```

[Разбор связанной реализации](symbols-0448.md#sym-447589)

<a id="sym-447691"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetRetrySegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 320 · prototype

```
FResult Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetRetrySegment(TSharedPtrTS<IStreamSegment> & OutSegment,TSharedPtrTS<const IStreamSegment> CurrentSegment,const FPlayStartOptions & Options,bool bReplaceWithFillerData)
```

[Разбор связанной реализации](symbols-0448.md#sym-447590)

<a id="sym-447692"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetLoopingSegment

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 321 · prototype

```
FResult Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetLoopingSegment(TSharedPtrTS<IStreamSegment> & OutSegment,const FPlayerSequenceState & InSequenceState,const FPlayStartPosition & StartPosition,ESearchType SearchType)
```

[Разбор связанной реализации](symbols-0448.md#sym-447587)

<a id="sym-447693"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::IncreaseSegmentFetchDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 322 · prototype

```
void Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::IncreaseSegmentFetchDelay(const FTimeValue & IncreaseAmount)
```

[Разбор связанной реализации](symbols-0448.md#sym-447588)

<a id="sym-447694"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetAverageSegmentDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 323 · prototype

```
void Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::GetAverageSegmentDuration(FTimeValue & OutAverageSegmentDuration,const FString & AdaptationSetID,const FString & RepresentationID)
```

[Разбор связанной реализации](symbols-0448.md#sym-447591)

<a id="sym-447695"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::SelectInitialStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 326 · prototype

```
void Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::SelectInitialStream(EStreamType StreamType)
```

[Разбор связанной реализации](symbols-0448.md#sym-447579)

<a id="sym-447696"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::SelectMetadataForAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 327 · prototype

```
TSharedPtrTS<FTrackMetadata> Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::SelectMetadataForAttributes(EStreamType StreamType,const FStreamSelectionAttributes & InAttributes)
```

[Разбор связанной реализации](symbols-0448.md#sym-447580)

<a id="sym-447697"></a>

## Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::MakeBufferSourceInfoFromMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 328 · prototype

```
void Electra::FManifestMPEGAudioInternal::FPlayPeriodMPEGAudio::MakeBufferSourceInfoFromMetadata(EStreamType StreamType,TSharedPtrTS<FBufferSourceInfo> & OutBufferSourceInfo,TSharedPtrTS<FTrackMetadata> InMetadata)
```

[Разбор связанной реализации](symbols-0448.md#sym-447581)

<a id="sym-447698"></a>

## Electra::FManifestMPEGAudioInternal::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 337 · prototype

```
void Electra::FManifestMPEGAudioInternal::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

[Разбор связанной реализации](symbols-0448.md#sym-447547)

<a id="sym-447699"></a>

## Electra::FManifestMPEGAudioInternal::GetURLFragmentComponents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 339 · function

```
const TArray<FURL_RFC3986::FQueryParam> & Electra::FManifestMPEGAudioInternal::GetURLFragmentComponents() const
```

Границы Ctags · строки 339–342

```
341 Возвращает URLFragmentComponents
```

<a id="sym-447700"></a>

## Electra::FManifestMPEGAudioInternal::SetURLFragmentComponents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 344 · function

```
void Electra::FManifestMPEGAudioInternal::SetURLFragmentComponents(TArray<FURL_RFC3986::FQueryParam> InURLFragmentComponents)
```

AST · строки 344–347

```
346 Записывает в URLFragmentComponents значение MoveTemp(InURLFragmentComponents)
```

<a id="sym-447701"></a>

## Electra::FManifestMPEGAudioInternal::GetURLFragmentComponents

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/ManifestMPEGAudio.h, строка 349 · function

```
const TArray<FURL_RFC3986::FQueryParam> & Electra::FManifestMPEGAudioInternal::GetURLFragmentComponents()
```

Границы Ctags · строки 349–352

```
351 Возвращает URLFragmentComponents
```

<a id="sym-447702"></a>

## Electra::FPlaylistReaderMPEGAudio::FPlaylistReaderMPEGAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 38 · prototype

```
Electra::FPlaylistReaderMPEGAudio::FPlaylistReaderMPEGAudio()
```

[Разбор связанной реализации](symbols-0448.md#sym-447730)

<a id="sym-447703"></a>

## Electra::FPlaylistReaderMPEGAudio::Initialize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 39 · prototype

```
void Electra::FPlaylistReaderMPEGAudio::Initialize(IPlayerSessionServices * PlayerSessionServices)
```

[Разбор связанной реализации](symbols-0448.md#sym-447734)

<a id="sym-447704"></a>

## Electra::FPlaylistReaderMPEGAudio::~FPlaylistReaderMPEGAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 41 · prototype

```
Electra::FPlaylistReaderMPEGAudio::~FPlaylistReaderMPEGAudio()
```

[Разбор связанной реализации](symbols-0448.md#sym-447731)

<a id="sym-447705"></a>

## Electra::FPlaylistReaderMPEGAudio::GetMediaFormatType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 43 · function

```
EMediaFormatType Electra::FPlaylistReaderMPEGAudio::GetMediaFormatType() const
```

AST · строки 43–44

```
44 Возвращает EMediaFormatType::MPEGAudio
```

<a id="sym-447706"></a>

## Electra::FPlaylistReaderMPEGAudio::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 45 · prototype

```
void Electra::FPlaylistReaderMPEGAudio::Close()
```

[Разбор связанной реализации](symbols-0448.md#sym-447735)

<a id="sym-447707"></a>

## Electra::FPlaylistReaderMPEGAudio::HandleOnce

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 46 · prototype

```
void Electra::FPlaylistReaderMPEGAudio::HandleOnce()
```

[Разбор связанной реализации](symbols-0448.md#sym-447736)

<a id="sym-447708"></a>

## Electra::FPlaylistReaderMPEGAudio::GetPlaylistType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 53 · function

```
const FString & Electra::FPlaylistReaderMPEGAudio::GetPlaylistType() const
```

Границы Ctags · строки 53–57

```
55 Объявляет — static FString Type("mpegaudio");
56 Возвращает Type
```

<a id="sym-447709"></a>

## Electra::FPlaylistReaderMPEGAudio::LoadAndParse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 65 · prototype

```
void Electra::FPlaylistReaderMPEGAudio::LoadAndParse(const FString & InURL,const Playlist::FReplayEventParams & InReplayEventParams)
```

[Разбор связанной реализации](symbols-0448.md#sym-447741)

Комментарий исходника

```
Loads and parses the playlist.

@param URL URL of the playlist to load
@param InReplayEventParams URL fragments pertaining to replay event which have been removed from the source URL
```

<a id="sym-447710"></a>

## Electra::FPlaylistReaderMPEGAudio::GetURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 72 · prototype

```
FString Electra::FPlaylistReaderMPEGAudio::GetURL() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447732)

Комментарий исходника

```
Returns the URL from which the playlist was loaded (or supposed to be loaded).

@return The playlist URL
```

<a id="sym-447711"></a>

## Electra::FPlaylistReaderMPEGAudio::GetManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 79 · prototype

```
TSharedPtrTS<IManifest> Electra::FPlaylistReaderMPEGAudio::GetManifest()
```

[Разбор связанной реализации](symbols-0448.md#sym-447733)

Комментарий исходника

```
Returns an interface to the manifest.

@return A shared manifest interface pointer.
```

<a id="sym-447712"></a>

## Electra::FPlaylistReaderMPEGAudio::StartWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 82 · prototype

```
void Electra::FPlaylistReaderMPEGAudio::StartWorkerThread()
```

[Разбор связанной реализации](symbols-0448.md#sym-447737)

<a id="sym-447713"></a>

## Electra::FPlaylistReaderMPEGAudio::StopWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 83 · prototype

```
void Electra::FPlaylistReaderMPEGAudio::StopWorkerThread()
```

[Разбор связанной реализации](symbols-0448.md#sym-447738)

<a id="sym-447714"></a>

## Electra::FPlaylistReaderMPEGAudio::WorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 84 · prototype

```
void Electra::FPlaylistReaderMPEGAudio::WorkerThread()
```

[Разбор связанной реализации](symbols-0448.md#sym-447754)

<a id="sym-447715"></a>

## Electra::FPlaylistReaderMPEGAudio::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 86 · prototype

```
void Electra::FPlaylistReaderMPEGAudio::PostError(const FString & Message,uint16 Code,UEMediaError Error=UEMEDIA_ERROR_OK)
```

[Разбор связанной реализации](symbols-0448.md#sym-447739)

<a id="sym-447716"></a>

## Electra::FPlaylistReaderMPEGAudio::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 87 · prototype

```
void Electra::FPlaylistReaderMPEGAudio::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

[Разбор связанной реализации](symbols-0448.md#sym-447740)

<a id="sym-447717"></a>

## Electra::FPlaylistReaderMPEGAudio::FRequest::GetMinProbeSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 91 · function

```
int32 Electra::FPlaylistReaderMPEGAudio::FRequest::GetMinProbeSize()
```

AST · строки 91–94

```
93 Возвращает 32 << 10
```

<a id="sym-447718"></a>

## Electra::FPlaylistReaderMPEGAudio::FRequest::GetMaxProbeSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 95 · function

```
int32 Electra::FPlaylistReaderMPEGAudio::FRequest::GetMaxProbeSize()
```

AST · строки 95–98

```
97 Возвращает 1 << 20
```

<a id="sym-447719"></a>

## Electra::FPlaylistReaderMPEGAudio::FRequest::Make4CC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 99 · function

```
uint32 Electra::FPlaylistReaderMPEGAudio::FRequest::Make4CC(const uint8 A,const uint8 B,const uint8 C,const uint8 D)
```

AST · строки 99–102

```
101 Возвращает (static_cast<uint32>(A) << 24) | (static_cast<uint32>(B) << 16) | (static_cast<uint32>(C) << 8) | static_cast<uint32>(D)
```

<a id="sym-447720"></a>

## Electra::FPlaylistReaderMPEGAudio::FRequest::GetUINT32BE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 103 · function

```
uint32 Electra::FPlaylistReaderMPEGAudio::FRequest::GetUINT32BE(const uint8 * Data)
```

AST · строки 103–106

```
105 Возвращает (static_cast<uint32>(Data[0]) << 24) | (static_cast<uint32>(Data[1]) << 16) | (static_cast<uint32>(Data[2]) << 8) | static_cast<uint32>(Data[3])
```

<a id="sym-447721"></a>

## Electra::FPlaylistReaderMPEGAudio::FRequest::FRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 108 · function

```
Electra::FPlaylistReaderMPEGAudio::FRequest::FRequest()
```

Передаёт управление Events.Resize с аргументами 4. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает Events.Resize(4)
```

<a id="sym-447722"></a>

## Electra::FPlaylistReaderMPEGAudio::FRequest::OnProcessRequestComplete

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 112 · prototype

```
void Electra::FPlaylistReaderMPEGAudio::FRequest::OnProcessRequestComplete(FHttpRequestPtr InSourceHttpRequest,FHttpResponsePtr InHttpResponse,bool bInSucceeded)
```

[Разбор связанной реализации](symbols-0448.md#sym-447742)

<a id="sym-447723"></a>

## Electra::FPlaylistReaderMPEGAudio::FRequest::OnHeaderReceived

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 113 · prototype

```
void Electra::FPlaylistReaderMPEGAudio::FRequest::OnHeaderReceived(FHttpRequestPtr InSourceHttpRequest,const FString & InHeaderName,const FString & InHeaderValue)
```

[Разбор связанной реализации](symbols-0448.md#sym-447743)

<a id="sym-447724"></a>

## Electra::FPlaylistReaderMPEGAudio::FRequest::OnStatusCodeReceived

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 114 · prototype

```
void Electra::FPlaylistReaderMPEGAudio::FRequest::OnStatusCodeReceived(FHttpRequestPtr InSourceHttpRequest,int32 InHttpStatusCode)
```

[Разбор связанной реализации](symbols-0448.md#sym-447744)

<a id="sym-447725"></a>

## Electra::FPlaylistReaderMPEGAudio::FRequest::OnProcessRequestStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 115 · prototype

```
void Electra::FPlaylistReaderMPEGAudio::FRequest::OnProcessRequestStream(void * InDataPtr,int64 & InLength)
```

[Разбор связанной реализации](symbols-0448.md#sym-447746)

<a id="sym-447726"></a>

## Electra::FPlaylistReaderMPEGAudio::FRequest::FindSyncMarkers

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 116 · prototype

```
void Electra::FPlaylistReaderMPEGAudio::FRequest::FindSyncMarkers()
```

[Разбор связанной реализации](symbols-0448.md#sym-447745)

<a id="sym-447727"></a>

## Electra::FPlaylistReaderMPEGAudio::FRequest::Cancel

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 117 · prototype

```
void Electra::FPlaylistReaderMPEGAudio::FRequest::Cancel()
```

[Разбор связанной реализации](symbols-0448.md#sym-447747)

<a id="sym-447728"></a>

## Electra::FPlaylistReaderMPEGAudio::FRequest::Validate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 118 · prototype

```
bool Electra::FPlaylistReaderMPEGAudio::FRequest::Validate(FMPEGAudioInfoHeader & InOutInfoHeader,FString & OutError,TArray<FString> & OutWarnings)
```

[Разбор связанной реализации](symbols-0448.md#sym-447748)

<a id="sym-447729"></a>

## Electra::IPlaylistReaderMPEGAudio::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 166 · function

```
TSharedPtrTS<IPlaylistReader> Electra::IPlaylistReaderMPEGAudio::Create(IPlayerSessionServices * PlayerSessionServices)
```

AST · строки 166–174

```
168 Объявляет — TSharedPtrTS<FPlaylistReaderMPEGAudio> PlaylistReader = MakeSharedTS<FPlaylistReaderMPEGAudio>();
169 Если (PlaylistReader)
171   Вызывает PlaylistReader->Initialize(PlayerSessionServices)
173 Возвращает PlaylistReader
```

<a id="sym-447730"></a>

## Electra::FPlaylistReaderMPEGAudio::FPlaylistReaderMPEGAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 181 · function

```
Electra::FPlaylistReaderMPEGAudio::FPlaylistReaderMPEGAudio()
```

AST · строки 181–184

```
182 Инициализирует — : FMediaThread("ElectraPlayer::MPEGAudio Playlist")
183 Пустое тело функции.
```

<a id="sym-447731"></a>

## Electra::FPlaylistReaderMPEGAudio::~FPlaylistReaderMPEGAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 186 · function

```
Electra::FPlaylistReaderMPEGAudio::~FPlaylistReaderMPEGAudio()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает Close()
```

<a id="sym-447732"></a>

## Electra::FPlaylistReaderMPEGAudio::GetURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 191 · function

```
FString Electra::FPlaylistReaderMPEGAudio::GetURL() const
```

AST · строки 191–194

```
193 Возвращает PlaylistURL
```

<a id="sym-447733"></a>

## Electra::FPlaylistReaderMPEGAudio::GetManifest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 196 · function

```
TSharedPtrTS<IManifest> Electra::FPlaylistReaderMPEGAudio::GetManifest()
```

AST · строки 196–199

```
198 Возвращает Manifest
```

<a id="sym-447734"></a>

## Electra::FPlaylistReaderMPEGAudio::Initialize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 201 · function

```
void Electra::FPlaylistReaderMPEGAudio::Initialize(IPlayerSessionServices * InPlayerSessionServices)
```

Выполняет присваивание PlayerSessionServices из InPlayerSessionServices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 201–204

```
203 Записывает в PlayerSessionServices значение InPlayerSessionServices
```

<a id="sym-447735"></a>

## Electra::FPlaylistReaderMPEGAudio::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 206 · function

```
void Electra::FPlaylistReaderMPEGAudio::Close()
```

AST · строки 206–210

```
208 Записывает в bAbort значение true
209 Вызывает StopWorkerThread()
```

<a id="sym-447736"></a>

## Electra::FPlaylistReaderMPEGAudio::HandleOnce

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 212 · function

```
void Electra::FPlaylistReaderMPEGAudio::HandleOnce()
```

AST · строки 212–216

```
213 Пустое тело функции.
```

<a id="sym-447737"></a>

## Electra::FPlaylistReaderMPEGAudio::StartWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 218 · function

```
void Electra::FPlaylistReaderMPEGAudio::StartWorkerThread()
```

AST · строки 218–223

```
220 Вызывает check(!bIsWorkerThreadStarted)
221 Вызывает ThreadStart(FMediaRunnable::FStartDelegate::CreateRaw(this, &FPlaylistReaderMPEGAudio::WorkerThread))
222 Записывает в bIsWorkerThreadStarted значение true
```

<a id="sym-447738"></a>

## Electra::FPlaylistReaderMPEGAudio::StopWorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 225 · function

```
void Electra::FPlaylistReaderMPEGAudio::StopWorkerThread()
```

AST · строки 225–234

```
227 Если (bIsWorkerThreadStarted)
229   Вызывает WorkerThreadQuitSignal.Signal()
230   Вызывает ThreadWaitDone()
231   Вызывает ThreadReset()
232   Записывает в bIsWorkerThreadStarted значение false
```

<a id="sym-447739"></a>

## Electra::FPlaylistReaderMPEGAudio::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 236 · function

```
void Electra::FPlaylistReaderMPEGAudio::PostError(const FString & InMessage,uint16 InCode,UEMediaError InError)
```

AST · строки 236–248

```
238 Вызывает LastErrorDetail.Clear()
239 Вызывает LastErrorDetail.SetError(InError != UEMEDIA_ERROR_OK ? InError : UEMEDIA_ERROR_DETAIL)
240 Вызывает LastErrorDetail.SetFacility(Facility::EFacility::MPEGAudioPlaylistReader)
241 Вызывает LastErrorDetail.SetCode(InCode)
242 Вызывает LastErrorDetail.SetMessage(InMessage)
243 Вызывает check(PlayerSessionServices)
244 Если (PlayerSessionServices)
246   Вызывает PlayerSessionServices->PostError(LastErrorDetail)
```

<a id="sym-447740"></a>

## Electra::FPlaylistReaderMPEGAudio::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 250 · function

```
void Electra::FPlaylistReaderMPEGAudio::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

AST · строки 250–256

```
252 Если (PlayerSessionServices)
254   Вызывает PlayerSessionServices->PostLog(Facility::EFacility::MPEGAudioPlaylistReader, Level, Message)
```

<a id="sym-447741"></a>

## Electra::FPlaylistReaderMPEGAudio::LoadAndParse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 258 · function

```
void Electra::FPlaylistReaderMPEGAudio::LoadAndParse(const FString & InURL,const Playlist::FReplayEventParams & InReplayEventParams)
```

AST · строки 258–262

```
260 Записывает в PlaylistURL значение InURL
261 Вызывает StartWorkerThread()
```

<a id="sym-447742"></a>

## Electra::FPlaylistReaderMPEGAudio::FRequest::OnProcessRequestComplete

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 265 · function

```
void Electra::FPlaylistReaderMPEGAudio::FRequest::OnProcessRequestComplete(FHttpRequestPtr InSourceHttpRequest,FHttpResponsePtr InHttpResponse,bool bInSucceeded)
```

Границы Ctags · строки 265–269

```
267 Записывает в Result значение bInSucceeded ? EResult::Succeeded : Result != EResult::Aborted ? EResult::Failed : Result
268 Вызывает Events.SendMessage(EEvent::Finished)
```

<a id="sym-447743"></a>

## Electra::FPlaylistReaderMPEGAudio::FRequest::OnHeaderReceived

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 271 · function

```
void Electra::FPlaylistReaderMPEGAudio::FRequest::OnHeaderReceived(FHttpRequestPtr InSourceHttpRequest,const FString & InHeaderName,const FString & InHeaderValue)
```

Границы Ctags · строки 271–287

```
273 Если (InHeaderName.Len())
276   Вызывает Headers.Add(InHeaderName.ToLower(), InHeaderValue)
278   Если (InHeaderName.Equals(TEXT("content-length"), ESearchCase::IgnoreCase))
280     Вызывает LexFromString(ContentLength, *InHeaderValue)
283 Иначе
285   Вызывает Headers.Add(TEXT("_"), InHeaderValue)
```

<a id="sym-447744"></a>

## Electra::FPlaylistReaderMPEGAudio::FRequest::OnStatusCodeReceived

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 289 · function

```
void Electra::FPlaylistReaderMPEGAudio::FRequest::OnStatusCodeReceived(FHttpRequestPtr InSourceHttpRequest,int32 InHttpStatusCode)
```

Границы Ctags · строки 289–295

```
291 Если (InHttpStatusCode > 0 && InHttpStatusCode < 600)
293   Записывает в StatusCode значение InHttpStatusCode
```

<a id="sym-447745"></a>

## Electra::FPlaylistReaderMPEGAudio::FRequest::FindSyncMarkers

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 297 · function

```
void Electra::FPlaylistReaderMPEGAudio::FRequest::FindSyncMarkers()
```

Границы Ctags · строки 297–331

```
299 Если (Buffer.Num() && CurrentSyncMarkerCheckPos < ProbeSize)
301   Объявляет — const uint8* Base = Buffer.GetData() + CurrentSyncMarkerCheckPos;
302   Объявляет — const uint8* End = Buffer.GetData() + Buffer.Num() - 2;
303   Цикл — for(; Base < End; ++Base)
305     Если (*Base != 0xff)
307       Переходит к следующей итерации — continue;
310     Если (Base+2 < End && (Base[1] & 0xe0) == 0xe0 // sync marker (11 1-bits) && ((Base[1] >> 3) & 3) >= 2 // audio version 1 or 2 (2.5 not supported) && ((Base[1] >> 1) & 3) != 0 // layer index 1, 2 or 3 && (Base[2] >> 4) != 15 // bitrate index not 15 && (Base[2] & 0x0c) != 0x0c)
316       Вызывает SyncMarkerOffsets.Add(Base - Buffer.GetData())
317       Обновляет Base операцией += с 2
320     Иначе
320       Если (Base+2 < End && (Base[1] & 0xf0) == 0xf0 // sync marker (12 1-bits) && ((Base[1] & 0x8) == 0) // MPEG version must be MPEG-4 && ((Base[1] & 0x6) == 0) // layer must be 0 && ((Base[2] >> 2) & 7) < 13)
325         Вызывает SyncMarkerOffsets.Add(Base - Buffer.GetData())
326         Обновляет Base операцией += с 2
329   Записывает в CurrentSyncMarkerCheckPos значение Buffer.Num() - 1
```

<a id="sym-447746"></a>

## Electra::FPlaylistReaderMPEGAudio::FRequest::OnProcessRequestStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 333 · function

```
void Electra::FPlaylistReaderMPEGAudio::FRequest::OnProcessRequestStream(void * InDataPtr,int64 & InLength)
```

Границы Ctags · строки 333–371

```
335 Если (StatusCode < 200 || StatusCode >= 300)
337   Завершает вызов без значения
341 Если (InDataPtr && InLength > 0)
343   Объявляет — int32 MaxToCopy = ProbeSize < 0 ? static_cast<int32>(InLength) : Utils::Min(ProbeSize - Buffer.Num(), static_cast<int32>(InLength));
344   Вызывает Buffer.Append(reinterpret_cast<const uint8*>(InDataPtr), MaxToCopy)
348 Если (ProbeSize < 0 && Buffer.Num() >= 10)
350   Объявляет — int32 ID3HeaderSize = 0;
351   Объявляет — const uint8* const HeaderData = Buffer.GetData();
352   Если (HeaderData[0] == 'I' && HeaderData[1] == 'D' && HeaderData[2] == '3' && HeaderData[3] != 0xff && HeaderData[4] != 0xff && HeaderData[6] < 0x80 && HeaderData[7] < 0x80 && HeaderData[8] < 0x80 && HeaderData[9] < 0x80)
355     Записывает в ID3HeaderSize значение (int32) (10U + (HeaderData[6] << 21U) + (HeaderData[7] << 14U) + (HeaderData[8] << 7U) + HeaderData[9])
356     Записывает в CurrentSyncMarkerCheckPos значение ID3HeaderSize
359   Записывает в ProbeSize значение GetMinProbeSize() + ID3HeaderSize
360   Если (ContentLength >= 0)
362     Записывает в ProbeSize значение Utils::Min(ProbeSize, (int32)ContentLength)
366 Если (!bSentHaveProbeDataMsg && Buffer.Num() >= ProbeSize)
368   Записывает в bSentHaveProbeDataMsg значение true
369   Вызывает Events.SendMessage(EEvent::HaveProbeData)
```

<a id="sym-447747"></a>

## Electra::FPlaylistReaderMPEGAudio::FRequest::Cancel

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 373 · function

```
void Electra::FPlaylistReaderMPEGAudio::FRequest::Cancel()
```

Границы Ctags · строки 373–380

```
375 Записывает в Result значение Result == EResult::Running ? EResult::Aborted : Result
376 Если (Handle.IsValid())
378   Вызывает Handle->CancelRequest()
```

<a id="sym-447748"></a>

## Electra::FPlaylistReaderMPEGAudio::FRequest::Validate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 382 · function

```
bool Electra::FPlaylistReaderMPEGAudio::FRequest::Validate(FMPEGAudioInfoHeader & InOutInfoHeader,FString & OutError,TArray<FString> & OutWarnings)
```

Границы Ctags с фрагментами · строки 382–896

```
384 Вызывает check(Buffer.Num() >= 8192)
385 Если (Buffer.Num() < 8192)
387   Записывает в OutError значение FString::Printf(TEXT("Insufficient buffer data to validate file contents."))
388   Возвращает false
391 Объявляет — const uint8* const HeaderData = Buffer.GetData();
394 Если (SyncMarkerOffsets.Num() && SyncMarkerOffsets[0] && HeaderData[0] == 'I' && HeaderData[1] == 'D' && HeaderData[2] == '3' && HeaderData[3] != 0xff && HeaderData[4] != 0xff && HeaderData[6] < 0x80 && HeaderData[7] < 0x80 && HeaderData[8] < 0x80 && HeaderData[9] < 0x80)
397   Объявляет — int32 ID3HeaderSize = (int32) (10U + (HeaderData[6] << 21U) + (HeaderData[7] << 14U) + (HeaderData[8] << 7U) + HeaderData[9]);
398   Если (ID3HeaderSize >= ProbeSize)
401     Записывает в OutError значение FString::Printf(TEXT("ID3v2 header larger than buffer data. Cannot validate file contents."))
402     Возвращает false
405   Записывает в InOutInfoHeader.ID3v2 значение MakeSharedTS<MPEG::FID3V2Metadata>()
406   Если (!InOutInfoHeader.ID3v2->Parse(HeaderData, ID3HeaderSize))
408     Вызывает InOutInfoHeader.ID3v2.Reset()
409     Вызывает OutWarnings.Emplace(FString::Printf(TEXT("Could not parse the ID3v2 header, ignoring.")))
411   Цикл с условием — while(SyncMarkerOffsets.Num() && SyncMarkerOffsets[0] < ID3HeaderSize)
413     Вызывает SyncMarkerOffsets.RemoveAt(0)
416   Если (InOutInfoHeader.ID3v2.IsValid() && InOutInfoHeader.ID3v2->HaveTag(Utils::Make4CC('M','L','L','T')))
418     Объявляет — MPEG::FID3V2Metadata::FItem MLLTBlob;
419     Вызывает InOutInfoHeader.ID3v2->GetTag(MLLTBlob, Utils::Make4CC('M','L','L','T'))
420     Объявляет — TArray<uint8> MLLT = MLLTBlob.Value.GetValue<TArray<uint8>>();
421     Объявляет — FBitstreamReader br(MLLT.GetData(), MLLT.Num());
422     Записывает в InOutInfoHeader.MLLT значение MakeSharedTS<FMPEGAudioInfoHeader::FMLLT>()
423     Записывает в InOutInfoHeader.MLLT->FramesBetweenReferences значение br.GetBits(16)
424     Объявляет — uint32 BytesBetweenReference = br.GetBits(24);
425     Объявляет — uint32 MillisecondsBetweenReference = br.GetBits(24);
426     Объявляет — uint32 nbDevBytes = br.GetBits(8);
427     Объявляет — uint32 nbDevMillis = br.GetBits(8);
428     Вызывает check(nbDevBytes <= 32)
429     Вызывает check(nbDevMillis <= 32)
430     Вызывает check((nbDevBytes + nbDevMillis) % 4 == 0)
431     Объявляет — int32 NumEntries = br.GetRemainingBits() / (nbDevBytes + nbDevMillis);
432     Вызывает InOutInfoHeader.MLLT->TimeAndOffsets.AddDefaulted(NumEntries + 1)
433     Объявляет — uint32 Offset = 0;
434     Объявляет — uint32 Milliseconds = 0;
435     Цикл — for(int32 i=1; i<=NumEntries; ++i)
437       Обновляет Offset операцией += с BytesBetweenReference + br.GetBits(nbDevBytes)
438       Обновляет Milliseconds операцией += с MillisecondsBetweenReference + br.GetBits(nbDevMillis)
439       Записывает в InOutInfoHeader.MLLT->TimeAndOffsets[i].Offset значение Offset
440       Записывает в InOutInfoHeader.MLLT->TimeAndOffsets[i].Milliseconds значение Milliseconds
442     Вызывает check(br.GetRemainingBits() == 0)
447 Объявляет — auto IsXingHeader = [](const uint32 InHeaderValue, const uint8* InData, int32& InOutOffset, uint32& OutHeader) -> bool { const int32 Version = ElectraDecodersUtil::MPEG::UtilsMPEG123::GetVersion(InHeaderValue); const int32 NumChannels = ElectraDecodersUtil::MPEG::UtilsMPEG123::GetChannelCount(InHeaderValue); int32 Off = InOutOffset + 4 + (Version == 1 ? NumChannels == 1 ? 17 : 32 : NumChannels == 1 ? 9 : 17); const uint32 Hdr = GetUINT32BE(InData + Off); if (Hdr == Make4CC('X','i','n','g') || Hdr == Make4CC('I','n','f','o')) { OutHeader = Hdr; InOutOffset = Off; return true; } return false; };
462 Объявляет — auto IsVBRIHeader = [](const uint32 InHeaderValue, const uint8* InData, int32& InOutOffset, uint32& OutHeader) -> bool { int32 Off = 4+ InOutOffset + 32; const uint32 Hdr = GetUINT32BE(InData + Off); if (Hdr == Make4CC('V','B','R','I')) { OutHeader = Hdr; InOutOffset = Off; return true; } return false; };
475 Объявляет — int32 InfoHeaderOffset = -1;
476 Цикл — for(int32 nSyncMarker=0; InfoHeaderOffset < 0 && nSyncMarker<SyncMarkerOffsets.Num()-2; ++nSyncMarker)
478   Объявляет — int32 Off = SyncMarkerOffsets[nSyncMarker];
479   Объявляет — const uint32 HeaderValue = GetUINT32BE(HeaderData + Off);
482   Объявляет — const int32 Layer = ElectraDecodersUtil::MPEG::UtilsMPEG123::GetLayer(HeaderValue);
483   Если (Layer == 3)
485     Объявляет — uint32 HeaderName = 0;
487     Если (IsXingHeader(HeaderValue, HeaderData, Off, HeaderName))
489       Объявляет — const int32 Version = ElectraDecodersUtil::MPEG::UtilsMPEG123::GetVersion(HeaderValue);
490       Объявляет — const int32 NumChannels = ElectraDecodersUtil::MPEG::UtilsMPEG123::GetChannelCount(HeaderValue);
491       Записывает в InfoHeaderOffset значение SyncMarkerOffsets[nSyncMarker]
492       Записывает в InOutInfoHeader.MPEGHeaderExpectedValue значение HeaderValue & 0xfffe0c00
493       Записывает в InOutInfoHeader.MPEGVersion значение Version
494       Записывает в InOutInfoHeader.MPEGLayer значение Layer
495       Записывает в InOutInfoHeader.SampleRate значение ElectraDecodersUtil::MPEG::UtilsMPEG123::GetSamplingRate(HeaderValue)
496       Записывает в InOutInfoHeader.NumChannels значение NumChannels
497       Записывает в InOutInfoHeader.Bitrate значение ElectraDecodersUtil::MPEG::UtilsMPEG123::GetBitrate(HeaderValue)
499       Объявляет — uint32 NumFrames = 0;
500       Объявляет — uint32 NumBytes = 0;
501       Объявляет — int32 VBRScale = -1;
502       Записывает в InOutInfoHeader.bIsVBR значение HeaderName == Make4CC('X','i','n','g')
503       Если (!InOutInfoHeader.bIsVBR)
505         Записывает в InOutInfoHeader.CBRFrameSize значение ElectraDecodersUtil::MPEG::UtilsMPEG123::GetFrameSize(HeaderValue, 1)
507       Записывает в InOutInfoHeader.SamplesPerFrame значение ElectraDecodersUtil::MPEG::UtilsMPEG123::GetSamplesPerFrame(HeaderValue)
509       Объявляет — uint32 Flags = GetUINT32BE(HeaderData + Off + 4);
510       Обновляет Off операцией += с 8
511       Если ((Flags & 1) != 0)
513         Записывает в NumFrames значение GetUINT32BE(HeaderData + Off)
514         Обновляет Off операцией += с 4
515         Записывает в InOutInfoHeader.NumFrames значение NumFrames
517       Если ((Flags & 2) != 0)
519         Записывает в NumBytes значение GetUINT32BE(HeaderData + Off)
520         Обновляет Off операцией += с 4
522       Записывает в InOutInfoHeader.bHaveTOC значение (Flags & 4) != 0
523       Если (InOutInfoHeader.bHaveTOC)
525         Вызывает InOutInfoHeader.TOC.AddUninitialized(100)
526         Вызывает FMemory::Memcpy(InOutInfoHeader.TOC.GetData(), HeaderData + Off, 100)
527         Обновляет Off операцией += с 100
529       Если ((Flags & 8) != 0)
531         Записывает в VBRScale значение (int32) GetUINT32BE(HeaderData + Off)
532         Обновляет Off операцией += с 4
535       Если (GetUINT32BE(HeaderData + Off) == Make4CC('L','A','M','E'))
537         Объявляет — uint32 VersionMajor = HeaderData[Off + 4] - 0x30;
538         Объявляет — uint32 VersionMinor = (HeaderData[Off + 5] == '.' ? 0 : HeaderData[Off + 5] - 0x30) * 100 + (HeaderData[Off + 6] - 0x30) * 10 + (HeaderData[Off + 7] - 0x30);
540         Если (VersionMajor > 3 || (VersionMajor == 3 && VersionMinor >= 90))
542           Объявляет — FBitstreamReader br(HeaderData + Off, 208, 9, 0);
543           Объявляет — uint32 InfoTagRevision = br.GetBits(4);
544           Объявляет — uint32 VBRMethod = br.GetBits(4);
545           Объявляет — uint32 LowPassFreq = br.GetBits(8) * 100;
546           Объявляет — union UReplayGain { uint32 u; float f; } rg;
547           Записывает в rg.u значение br.GetBits(32)
548           Объявляет — float PeakSignalAmplitude = rg.f;
549           Объявляет — uint32 RadioReplayGain = br.GetBits(16);
550           Объявляет — uint32 AudiophileReplayGain = br.GetBits(16);
551           Объявляет — uint32 ATHType = br.GetBits(4);
552           Объявляет — uint32 NoGapContPrevTrack = br.GetBits(1);
553           Объявляет — uint32 NoGapContNextTrack = br.GetBits(1);
554           Объявляет — uint32 NsSafeJoint = br.GetBits(1);
555           Объявляет — uint32 NsPsyTune = br.GetBits(1);
556           Объявляет — uint32 ABR = br.GetBits(8);
557           Объявляет — uint32 EncoderDelayS = br.GetBits(12);
558           Объявляет — uint32 EncoderDelayE = br.GetBits(12);
559           Объявляет — uint32 SourceSampleRate = br.GetBits(2);
560           Объявляет — uint32 UnwiseSettingsUsed = br.GetBits(1);
561           Объявляет — uint32 StereoMode = br.GetBits(3);
562           Объявляет — uint32 NoiseShaping = br.GetBits(2);
563           Объявляет — uint32 MP3GainSign = br.GetBits(1);
564           Объявляет — uint32 MP3Gain = br.GetBits(7);
565           Вызывает br.SkipBits(2)
566           Объявляет — uint32 SurroundInfo = br.GetBits(3);
567           Объявляет — uint32 Preset = br.GetBits(11);
568           Объявляет — uint32 MusicLength = br.GetBits(32);
569           Объявляет — uint32 MusicCRC = br.GetBits(16);
570           Объявляет — uint32 InfoTagCRC = br.GetBits(16);
573           Если ((InOutInfoHeader.bIsVBR && (VBRMethod == 1 || VBRMethod == 8)) || // VBR via Xing, but CBR here? (!InOutInfoHeader.bIsVBR && ((VBRMethod >= 2 && VBRMethod <= 6) || VBRMethod == 9)))
576             Вызывает OutWarnings.Emplace(FString::Printf(TEXT("VBR/CBR mismatch")))
578           Записывает в InOutInfoHeader.AverageBitrate значение VBRMethod == 1 || VBRMethod == 8 ? 0 : ABR * 1000
579           Если (MusicLength)
582             Если (NumBytes && NumBytes != MusicLength)
584               Вызывает OutWarnings.Emplace(FString::Printf(TEXT("Mismatching music length in LAME tag")))
587             Записывает в NumBytes значение MusicLength
589           Записывает в InOutInfoHeader.EncoderDelayStart значение EncoderDelayS
590           Записывает в InOutInfoHeader.EncoderDelayEnd значение EncoderDelayE
594       Записывает в InOutInfoHeader.FirstDataByte значение SyncMarkerOffsets[nSyncMarker]
595       Если (NumBytes)
597         Записывает в InOutInfoHeader.LastDataByte значение InOutInfoHeader.FirstDataByte + (int64)NumBytes
601     Иначе
601       Если (IsVBRIHeader(HeaderValue, HeaderData, Off, HeaderName))
603         Объявляет — FBitstreamReader br(HeaderData + Off + 4, Utils::Max(0, ProbeSize-Off));
604         Объявляет — int32 VersionId = (int32)br.GetBits(16);
605         Объявляет — int32 Delay = (int32)br.GetBits(16);
606         Объявляет — int32 QualityIndicator = (int32)br.GetBits(16);
607         Объявляет — uint32 NumBytes = br.GetBits(32);
608         Объявляет — uint32 NumFrames = br.GetBits(32);
609         Объявляет — int32 NumTOCEntries = (int32)br.GetBits(16);
610         Объявляет — uint16 TOCTableScale = (uint16)br.GetBits(16);
611         Объявляет — int32 TableEntrySize = (int32)br.GetBits(16);
612         Объявляет — int32 FramesPerTableEntry = (int32)br.GetBits(16);
613         Если (br.GetRemainingByteLength() >= TableEntrySize * NumTOCEntries)
615           Если (VersionId == 1 && TOCTableScale && TableEntrySize <= 4 && FramesPerTableEntry)
617             Записывает в InOutInfoHeader.SeekTable значение MakeSharedTS<TArray<uint32>>()
618             Записывает в InOutInfoHeader.FramesPerSeekTableEntry значение FramesPerTableEntry
619             Вызывает InOutInfoHeader.SeekTable->AddUninitialized(NumTOCEntries)
620             Объявляет — const int32 nb = 8 * TableEntrySize;
621             Цикл — for(int32 j=0; j<NumTOCEntries; ++j)
623               Записывает в InOutInfoHeader.SeekTable->operator[](j) значение br.GetBits(nb) * TOCTableScale
626           Иначе
628             Записывает в OutError значение FString::Printf(TEXT("Unsupported VBRI header. Check values!"))
629             Возвращает false
632         Иначе
634           Записывает в OutError значение FString::Printf(TEXT("VBRI seek table larger than available probe data"))
635           Возвращает false
637         Записывает в InOutInfoHeader.NumFrames значение NumFrames
638         Записывает в InOutInfoHeader.bIsVBR значение true
640         Объявляет — int32 VBRIHeaderEndOffset = reinterpret_cast<const uint8*>(br.GetRemainingData()) - HeaderData;
641         Цикл с условием — while(SyncMarkerOffsets.Num() && SyncMarkerOffsets[0] < VBRIHeaderEndOffset)
643           Вызывает SyncMarkerOffsets.RemoveAt(0)
644           Операция — --nSyncMarker
646         Если (SyncMarkerOffsets.Num())
648           Записывает в InOutInfoHeader.FirstDataByte значение SyncMarkerOffsets[0]
649           Если (NumBytes)
651             Записывает в InOutInfoHeader.LastDataByte значение SyncMarkerOffsets[0] + (int64)NumBytes
654         Иначе
656           Записывает в OutError значение FString::Printf(TEXT("No further sync marker found after VBRI header. Probe data too small?"))
657           Возвращает false
667 Объявляет — TMap<uint32, int32> HeaderMap1, HeaderMap2;
668 Цикл — for(int32 i=0; i<SyncMarkerOffsets.Num()-2; ++i)
670   Объявляет — int32 Off = SyncMarkerOffsets[i];
671   Объявляет — uint32 HeaderValue = GetUINT32BE(HeaderData + Off);
672   Операция — ++HeaderMap1.FindOrAdd(HeaderValue & 0xfffe0c00, 0)
673   Операция — ++HeaderMap2.FindOrAdd(HeaderValue & 0xfffefd00, 0)
675 Вызывает HeaderMap1.ValueSort([](const int32& e1, const int32& e2) { return e1 > e2; })
676 Вызывает HeaderMap2.ValueSort([](const int32& e1, const int32& e2) { return e1 > e2; })
678 Объявляет — int32 FirstHeaderOffset1 = InfoHeaderOffset;
679 Объявляет — int32 FirstHeaderOffset2 = InfoHeaderOffset;
680 Объявляет — bool bProbe11172_3 = false;
681 Объявляет — bool bProbe14496_3 = false;
682 Объявляет — ElectraDecodersUtil::MPEG::AACUtils::ADTSheader FirstADTSHeader;
684 Если (HeaderMap1.Num())
686   Записывает в InOutInfoHeader.MPEGHeaderMask значение 0xfffe0c00
687   Если (!InOutInfoHeader.MPEGHeaderExpectedValue)
689     Записывает в InOutInfoHeader.MPEGHeaderExpectedValue значение HeaderMap1.CreateConstIterator().Key() & InOutInfoHeader.MPEGHeaderMask
692   Записывает в FirstHeaderOffset1 значение InfoHeaderOffset
693   Цикл — for(int32 i=0; FirstHeaderOffset1<0 && i<SyncMarkerOffsets.Num()-2; ++i)
695     Объявляет — const int32 Off = SyncMarkerOffsets[i];
696     Если ((GetUINT32BE(HeaderData + Off) & InOutInfoHeader.MPEGHeaderMask) == InOutInfoHeader.MPEGHeaderExpectedValue)
698       Записывает в FirstHeaderOffset1 значение Off
699       Выходит из ближайшего цикла или switch — break;
703   Объявляет — const int32 LastHeaderOffset = SyncMarkerOffsets.Num() >= 2 ? SyncMarkerOffsets[SyncMarkerOffsets.Num()-2] : 0;
704   Записывает в bProbe11172_3 значение true
705   Объявляет — int32 Off = FirstHeaderOffset1;
707   Цикл — for(int32 i=0; i<10; ++i)
709     Объявляет — const uint32 HeaderValue = GetUINT32BE(HeaderData + Off);
710     Объявляет — int32 FrameSize = ElectraDecodersUtil::MPEG::UtilsMPEG123::GetFrameSize(HeaderValue);
711     Если (FrameSize <= 0)
713       Записывает в bProbe11172_3 значение false
714       Выходит из ближайшего цикла или switch — break;
716     Иначе
716       Если (Off + FrameSize + 4 <= LastHeaderOffset)
718         Объявляет — const uint32 HeaderValue2 = GetUINT32BE(HeaderData + Off + FrameSize);
719         Если ((HeaderValue2 & InOutInfoHeader.MPEGHeaderMask) != (HeaderValue & InOutInfoHeader.MPEGHeaderMask))
721           Записывает в bProbe11172_3 значение false
722           Выходит из ближайшего цикла или switch — break;
724         Обновляет Off операцией += с FrameSize
726       Иначе
728         Выходит из ближайшего цикла или switch — break;
734 Если (!bProbe11172_3 && HeaderMap2.Num())
736   Записывает в InOutInfoHeader.MPEGHeaderMask значение 0xfffefd00
737   Записывает в InOutInfoHeader.MPEGHeaderExpectedValue значение HeaderMap2.CreateConstIterator().Key() & InOutInfoHeader.MPEGHeaderMask
739   Записывает в FirstHeaderOffset2 значение InfoHeaderOffset
740   Цикл — for(int32 i=0; FirstHeaderOffset2<0 && i<SyncMarkerOffsets.Num()-2; ++i)
742     Объявляет — const int32 Off = SyncMarkerOffsets[i];
743     Если ((GetUINT32BE(HeaderData + Off) & InOutInfoHeader.MPEGHeaderMask) == InOutInfoHeader.MPEGHeaderExpectedValue)
745       Записывает в FirstHeaderOffset2 значение Off
746       Выходит из ближайшего цикла или switch — break;
750   Объявляет — const int32 LastHeaderOffset = SyncMarkerOffsets.Num() >= 2 ? SyncMarkerOffsets[SyncMarkerOffsets.Num()-2] : 0;
751   Записывает в bProbe14496_3 значение true
752   Объявляет — int32 Off = FirstHeaderOffset2;
754   Цикл — for(int32 i=0; i<10 && LastHeaderOffset > Off; ++i)
756     Объявляет — ElectraDecodersUtil::MPEG::AACUtils::ADTSheader adts;
757     Если (!ElectraDecodersUtil::MPEG::AACUtils::ParseADTSHeader(adts, MakeConstArrayView(HeaderData + Off, LastHeaderOffset - Off)))
759       Записывает в bProbe14496_3 значение false
760       Выходит из ближайшего цикла или switch — break;
762     Иначе
762       Если (i == 0)
764         Записывает в FirstADTSHeader значение adts
766     Обновляет Off операцией += с adts.FrameLength
770 Если (bProbe11172_3 && bProbe14496_3)
772   Записывает в OutError значение FString::Printf(TEXT("Data parses as both MPEG 1 or 2 and AAC. Cannot determine precise format!"))
773   Возвращает false
777 Если (bProbe11172_3)
779   Записывает в InOutInfoHeader.Type значение FMPEGAudioInfoHeader::EType::ISO_11172_3
781   Если (FirstHeaderOffset1 >= 0)
783     Объявляет — const uint32 HeaderValue = GetUINT32BE(HeaderData + FirstHeaderOffset1);
784     Записывает в InOutInfoHeader.MPEGVersion значение InOutInfoHeader.MPEGVersion ? InOutInfoHeader.MPEGVersion : ElectraDecodersUtil::MPEG::UtilsMPEG123::GetVersion(HeaderValue)
785     Записывает в InOutInfoHeader.MPEGLayer значение InOutInfoHeader.MPEGLayer ? InOutInfoHeader.MPEGLayer : ElectraDecodersUtil::MPEG::UtilsMPEG123::GetLayer(HeaderValue)
786     Записывает в InOutInfoHeader.SampleRate значение InOutInfoHeader.SampleRate ? InOutInfoHeader.SampleRate : ElectraDecodersUtil::MPEG::UtilsMPEG123::GetSamplingRate(HeaderValue)
787     Записывает в InOutInfoHeader.NumChannels значение InOutInfoHeader.NumChannels ? InOutInfoHeader.NumChannels : ElectraDecodersUtil::MPEG::UtilsMPEG123::GetChannelCount(HeaderValue)
788     Записывает в InOutInfoHeader.Bitrate значение InOutInfoHeader.Bitrate ? InOutInfoHeader.Bitrate : ElectraDecodersUtil::MPEG::UtilsMPEG123::GetBitrate(HeaderValue)
789     Записывает в InOutInfoHeader.CBRFrameSize значение InOutInfoHeader.bIsVBR ? 0 : InOutInfoHeader.CBRFrameSize ? InOutInfoHeader.CBRFrameSize : ElectraDecodersUtil::MPEG::UtilsMPEG123::GetFrameSize(HeaderValue, 1)
790     Записывает в InOutInfoHeader.SamplesPerFrame значение InOutInfoHeader.SamplesPerFrame ? InOutInfoHeader.SamplesPerFrame : ElectraDecodersUtil::MPEG::UtilsMPEG123::GetSamplesPerFrame(HeaderValue)
791     Записывает в InOutInfoHeader.FirstDataByte значение InOutInfoHeader.FirstDataByte >= 0 ? InOutInfoHeader.FirstDataByte : FirstHeaderOffset1
792     Записывает в InOutInfoHeader.LastDataByte значение InOutInfoHeader.LastDataByte >= 0 ? InOutInfoHeader.LastDataByte : -1
795   Вызывает InOutInfoHeader.CodecInfo.SetStreamType(EStreamType::Audio)
796   Вызывает InOutInfoHeader.CodecInfo.SetMimeType(TEXT("audio/mpeg"))
797   Вызывает InOutInfoHeader.CodecInfo.SetCodec(FStreamCodecInformation::ECodec::Audio4CC)
798   Вызывает InOutInfoHeader.CodecInfo.SetCodec4CC(Utils::Make4CC('m','p','g','a'))
799   Вызывает InOutInfoHeader.CodecInfo.SetProfile(InOutInfoHeader.MPEGVersion)
800   Вызывает InOutInfoHeader.CodecInfo.SetProfileLevel(InOutInfoHeader.MPEGLayer)
801   Вызывает InOutInfoHeader.CodecInfo.SetCodecSpecifierRFC6381(TEXT("mp4a.6b"))
802   Вызывает InOutInfoHeader.CodecInfo.SetSamplingRate(InOutInfoHeader.SampleRate)
803   Вызывает InOutInfoHeader.CodecInfo.SetNumberOfChannels(InOutInfoHeader.NumChannels)
804   Вызывает InOutInfoHeader.CodecInfo.SetBitrate(InOutInfoHeader.AverageBitrate ? InOutInfoHeader.AverageBitrate : InOutInfoHeader.Bitrate ? InOutInfoHeader.Bitrate : 0)
806 Иначе
806   Если (bProbe14496_3)
808     Записывает в InOutInfoHeader.Type значение FMPEGAudioInfoHeader::EType::ISO_14496_3
809     Записывает в InOutInfoHeader.bIsVBR значение true
810     Записывает в InOutInfoHeader.SampleRate значение ElectraDecodersUtil::MPEG::AACUtils::GetSampleRateFromFrequenceIndex(FirstADTSHeader.SamplingFrequencyIndex)
811     Записывает в InOutInfoHeader.NumChannels значение ElectraDecodersUtil::MPEG::AACUtils::GetNumberOfChannelsFromChannelConfiguration(FirstADTSHeader.ChannelConfiguration)
812     Записывает в InOutInfoHeader.AverageBitrate значение 64000
813     Записывает в InOutInfoHeader.SamplesPerFrame значение 1024
814     Записывает в InOutInfoHeader.FirstDataByte значение InOutInfoHeader.FirstDataByte >= 0 ? InOutInfoHeader.FirstDataByte : FirstHeaderOffset2
815     Записывает в InOutInfoHeader.LastDataByte значение InOutInfoHeader.LastDataByte >= 0 ? InOutInfoHeader.LastDataByte : -1
817     Вызывает InOutInfoHeader.CodecInfo.SetStreamType(EStreamType::Audio)
818     Вызывает InOutInfoHeader.CodecInfo.SetMimeType(TEXT("audio/aac"))
819     Вызывает InOutInfoHeader.CodecInfo.SetCodec(FStreamCodecInformation::ECodec::AAC)
820     Вызывает InOutInfoHeader.CodecInfo.SetCodecSpecifierRFC6381(TEXT("mp4a.40.2"))
821     Вызывает InOutInfoHeader.CodecInfo.SetSamplingRate(InOutInfoHeader.SampleRate)
822     Вызывает InOutInfoHeader.CodecInfo.SetNumberOfChannels(InOutInfoHeader.NumChannels)
823     Вызывает InOutInfoHeader.CodecInfo.SetChannelConfiguration(FirstADTSHeader.ChannelConfiguration)
824     Вызывает InOutInfoHeader.CodecInfo.SetBitrate(InOutInfoHeader.AverageBitrate ? InOutInfoHeader.AverageBitrate : InOutInfoHeader.Bitrate ? InOutInfoHeader.Bitrate : 0)
826     Объявляет — TArray<uint8> CSD;
827     Вызывает CSD.SetNumUninitialized(2)
828     Объявляет — uint32 csd = (uint32)(FirstADTSHeader.Profile + 1) << 11;
829     Обновляет csd операцией |= с (uint32)FirstADTSHeader.SamplingFrequencyIndex << 7
830     Обновляет csd операцией |= с (uint32)FirstADTSHeader.ChannelConfiguration << 3
831     Записывает в CSD[0] значение (uint8)(csd >> 8)
832     Записывает в CSD[1] значение (uint8)(csd & 255)
833     Вызывает InOutInfoHeader.CodecInfo.SetCodecSpecificData(CSD)
835 Если (bProbe11172_3 || bProbe14496_3)
837   Если (InOutInfoHeader.bIsLive)
839     Вызывает InOutInfoHeader.EstimatedDuration.SetToPositiveInfinity()
841   Иначе
843     Объявляет — auto CalculateAverageBitrate = [&InOutInfoHeader]() -> void { // If VBR we can recalculate the average bitrate if we know the file size. if (InOutInfoHeader.bIsVBR && InOutInfoHeader.FirstDataByte >= 0 && InOutInfoHeader.LastDataByte > InOutInfoHeader.FirstDataByte) { InOutInfoHeader.AverageBitrate = (int32)((InOutInfoHeader.LastDataByte - InOutInfoHeader.FirstDataByte) * 8 / InOutInfoHeader.EstimatedDuration.GetAsSeconds()); } };
851     Вызывает InOutInfoHeader.EstimatedDuration.SetToInvalid()
853     Если (InOutInfoHeader.ID3v2.IsValid())
855       Объявляет — MPEG::FID3V2Metadata::FItem v;
856       Если (InOutInfoHeader.ID3v2->GetTag(v, Utils::Make4CC('T','L','E','N')))
858         Вызывает InOutInfoHeader.EstimatedDuration.SetFromTimespan(v.Value.GetValue<FTimespan>())
859         Вызывает CalculateAverageBitrate()
864     Если (!InOutInfoHeader.EstimatedDuration.IsValid() && InOutInfoHeader.NumFrames && InOutInfoHeader.SamplesPerFrame && InOutInfoHeader.SampleRate)
866       Вызывает InOutInfoHeader.EstimatedDuration.SetFromTimeFraction(FTimeFraction((int64)(InOutInfoHeader.NumFrames * (uint32)InOutInfoHeader.SamplesPerFrame - (uint32)(InOutInfoHeader.EncoderDelayStart + InOutInfoHeader.EncoderDelayEnd)), (uint32)InOutInfoHeader.SampleRate))
867       Вызывает CalculateAverageBitrate()
870     Если (!InOutInfoHeader.EstimatedDuration.IsValid() && !InOutInfoHeader.bIsVBR && InOutInfoHeader.Bitrate && InOutInfoHeader.FirstDataByte >= 0 && InOutInfoHeader.LastDataByte > InOutInfoHeader.FirstDataByte)
872       Если (InOutInfoHeader.CBRFrameSize && InOutInfoHeader.SamplesPerFrame && InOutInfoHeader.SampleRate)
874         Объявляет — int64 NumFrames = (InOutInfoHeader.LastDataByte - InOutInfoHeader.FirstDataByte) / InOutInfoHeader.CBRFrameSize;
875         Вызывает InOutInfoHeader.EstimatedDuration.SetFromTimeFraction(FTimeFraction(NumFrames * InOutInfoHeader.SamplesPerFrame - (InOutInfoHeader.EncoderDelayStart + InOutInfoHeader.EncoderDelayEnd), (uint32)InOutInfoHeader.SampleRate))
876         Записывает в InOutInfoHeader.NumFrames значение (uint32)NumFrames
878       Иначе
881         Вызывает InOutInfoHeader.EstimatedDuration.SetFromTimeFraction(FTimeFraction((InOutInfoHeader.LastDataByte - InOutInfoHeader.FirstDataByte) * 8, (uint32)InOutInfoHeader.Bitrate))
885     Если (!InOutInfoHeader.EstimatedDuration.IsValid() && InOutInfoHeader.bIsVBR && (InOutInfoHeader.Bitrate || InOutInfoHeader.AverageBitrate) && InOutInfoHeader.FirstDataByte >= 0 && InOutInfoHeader.LastDataByte > InOutInfoHeader.FirstDataByte)
887       Вызывает InOutInfoHeader.EstimatedDuration.SetFromTimeFraction(FTimeFraction((InOutInfoHeader.LastDataByte - InOutInfoHeader.FirstDataByte) * 8, (uint32)(InOutInfoHeader.AverageBitrate ? InOutInfoHeader.AverageBitrate : InOutInfoHeader.Bitrate)))
888       Вызывает CalculateAverageBitrate()
892   Записывает в InOutInfoHeader.HTTPResponseHeaders значение Headers
895 Возвращает bProbe11172_3 || bProbe14496_3
```

<a id="sym-447749"></a>

## Electra::FPlaylistReaderMPEGAudio::FRequest::Validate::__anonca3ef6f50102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 448 · function

```
bool Electra::FPlaylistReaderMPEGAudio::FRequest::Validate::__anonca3ef6f50102(const uint32 InHeaderValue, const uint8* InData, int32& InOutOffset, uint32& OutHeader)
```

Лямбда AST · строки 448–460

```
447 Захват лямбды — []
449 Объявляет — const int32 Version = ElectraDecodersUtil::MPEG::UtilsMPEG123::GetVersion(InHeaderValue);
450 Объявляет — const int32 NumChannels = ElectraDecodersUtil::MPEG::UtilsMPEG123::GetChannelCount(InHeaderValue);
451 Объявляет — int32 Off = InOutOffset + 4 + (Version == 1 ? NumChannels == 1 ? 17 : 32 : NumChannels == 1 ? 9 : 17);
452 Объявляет — const uint32 Hdr = GetUINT32BE(InData + Off);
453 Если (Hdr == Make4CC('X','i','n','g') || Hdr == Make4CC('I','n','f','o'))
455   Записывает в OutHeader значение Hdr
456   Записывает в InOutOffset значение Off
457   Возвращает true
459 Возвращает false
```

<a id="sym-447750"></a>

## Electra::FPlaylistReaderMPEGAudio::FRequest::Validate::__anonca3ef6f50202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 463 · function

```
bool Electra::FPlaylistReaderMPEGAudio::FRequest::Validate::__anonca3ef6f50202(const uint32 InHeaderValue, const uint8* InData, int32& InOutOffset, uint32& OutHeader)
```

Лямбда AST · строки 463–473

```
462 Захват лямбды — []
464 Объявляет — int32 Off = 4+ InOutOffset + 32;
465 Объявляет — const uint32 Hdr = GetUINT32BE(InData + Off);
466 Если (Hdr == Make4CC('V','B','R','I'))
468   Записывает в OutHeader значение Hdr
469   Записывает в InOutOffset значение Off
470   Возвращает true
472 Возвращает false
```

<a id="sym-447751"></a>

## Electra::FPlaylistReaderMPEGAudio::FRequest::Validate::__anonca3ef6f50302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 675 · function

```
Electra::FPlaylistReaderMPEGAudio::FRequest::Validate::__anonca3ef6f50302(const int32& e1, const int32& e2)
```

Лямбда AST · строки 675–675

```
675 Захват лямбды — []
675 Возвращает e1 > e2
```

<a id="sym-447752"></a>

## Electra::FPlaylistReaderMPEGAudio::FRequest::Validate::__anonca3ef6f50402

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 676 · function

```
Electra::FPlaylistReaderMPEGAudio::FRequest::Validate::__anonca3ef6f50402(const int32& e1, const int32& e2)
```

Лямбда AST · строки 676–676

```
676 Захват лямбды — []
676 Возвращает e1 > e2
```

<a id="sym-447753"></a>

## Electra::FPlaylistReaderMPEGAudio::FRequest::Validate::__anonca3ef6f50502

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 844 · function

```
void Electra::FPlaylistReaderMPEGAudio::FRequest::Validate::__anonca3ef6f50502()
```

Лямбда AST · строки 844–850

```
843 Захват лямбды — [&InOutInfoHeader]
846 Если (InOutInfoHeader.bIsVBR && InOutInfoHeader.FirstDataByte >= 0 && InOutInfoHeader.LastDataByte > InOutInfoHeader.FirstDataByte)
848   Записывает в InOutInfoHeader.AverageBitrate значение (int32)((InOutInfoHeader.LastDataByte - InOutInfoHeader.FirstDataByte) * 8 / InOutInfoHeader.EstimatedDuration.GetAsSeconds())
```

<a id="sym-447754"></a>

## Electra::FPlaylistReaderMPEGAudio::WorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.cpp, строка 899 · function

```
void Electra::FPlaylistReaderMPEGAudio::WorkerThread()
```

AST · строки 899–1067

```
901 Вызывает LLM_SCOPE(ELLMTag::ElectraPlayer)
903 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_MPEGAudio_PlaylistWorker)
904 Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, MPEGAudio_PlaylistWorker)
906 Объявляет — FURL_RFC3986 UrlParser;
907 Вызывает UrlParser.Parse(PlaylistURL)
908 Записывает в PlaylistURL значение UrlParser.Get(true, false)
909 Записывает в URLFragment значение UrlParser.GetFragment()
911 Объявляет — TSharedPtr<FRequest, ESPMode::ThreadSafe> Req = MakeShared<FRequest, ESPMode::ThreadSafe>();
914 Записывает в ConnectionInfo.RequestStartTime значение MEDIAutcTime::Current()
915 Если (UrlParser.GetScheme().Equals(TEXT("file")))
917   Объявляет — FString Filename;
918   Вызывает FURL_RFC3986::UrlDecode(Filename, UrlParser.Get(false, false))
919   Вызывает Filename.MidInline(7)
920   Объявляет — TSharedPtr<FArchive, ESPMode::ThreadSafe> Archive = MakeShareable(IFileManager::Get().CreateFileReader(*Filename));
921   Записывает в ConnectionInfo.EffectiveURL значение Filename
923   Записывает в ConnectionInfo.ContentType значение TEXT("audio/mpeg")
924   Если (Archive.IsValid())
926     Записывает в Req->StatusCode значение 200
927     Записывает в Req->ContentLength значение Archive->TotalSize()
928     Объявляет — int32 AlreadyRead = 0;
929     Если (Req->ContentLength > 10)
931       Записывает в AlreadyRead значение 10
932       Вызывает Req->Buffer.AddUninitialized(10)
933       Вызывает Archive->Serialize(Req->Buffer.GetData(), 10)
934       Объявляет — int64 Length = 0;
935       Вызывает Req->OnProcessRequestStream(nullptr, Length)
936       Вызывает check(Req->ProbeSize > 0)
938     Записывает в Req->ProbeSize значение Req->ProbeSize < 0 ? FRequest::GetMinProbeSize() : Req->ProbeSize
939     Вызывает Req->Buffer.AddUninitialized(Req->ProbeSize - AlreadyRead)
940     Вызывает Archive->Serialize(Req->Buffer.GetData() + AlreadyRead, Req->ProbeSize - AlreadyRead)
941     Вызывает Req->FindSyncMarkers()
942     Записывает в Req->Result значение FRequest::EResult::Succeeded
944   Иначе
946     Записывает в Req->StatusCode значение 404
947     Записывает в Req->Result значение FRequest::EResult::Failed
950 Иначе
952   Объявляет — FHttpRequestStreamDelegateV2 StreamDelegate;
953   Вызывает StreamDelegate.BindThreadSafeSP(Req.ToSharedRef(), &FPlaylistReaderMPEGAudio::FRequest::OnProcessRequestStream)
954   Записывает в Req->Handle значение FHttpModule::Get().CreateRequest()
955   Вызывает Req->Handle->SetVerb(TEXT("GET"))
956   Вызывает Req->Handle->SetURL(PlaylistURL)
957   Вызывает Req->Handle->SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy::CompleteOnHttpThread)
958   Вызывает Req->Handle->OnProcessRequestComplete().BindThreadSafeSP(Req.ToSharedRef(), &FPlaylistReaderMPEGAudio::FRequest::OnProcessRequestComplete)
959   Вызывает Req->Handle->OnHeaderReceived().BindThreadSafeSP(Req.ToSharedRef(), &FPlaylistReaderMPEGAudio::FRequest::OnHeaderReceived)
960   Вызывает Req->Handle->OnStatusCodeReceived().BindThreadSafeSP(Req.ToSharedRef(), &FPlaylistReaderMPEGAudio::FRequest::OnStatusCodeReceived)
961   Вызывает Req->Handle->SetResponseBodyReceiveStreamDelegateV2(StreamDelegate)
962   Вызывает Req->Handle->SetHeader(TEXT("User-Agent"), IElectraHttpManager::GetDefaultUserAgent())
963   Вызывает Req->Handle->SetHeader(TEXT("Accept-Encoding"), TEXT("identity"))
964   Вызывает Req->Handle->SetTimeout(PlayerSessionServices->GetOptionValue(MPEGAudio::OptionKeyMPEGAudioLoadTimeout).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(1000 * 60)).GetAsSeconds())
965   Вызывает Req->Handle->SetActivityTimeout(PlayerSessionServices->GetOptionValue(MPEGAudio::OptionKeyMPEGAudioLoadNoDataTimeout).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(1000 * 8)).GetAsSeconds())
966   Вызывает Req->Handle->ProcessRequest()
968   Объявляет — bool bDone = false;
969   Объявляет — bool bDidAbort = false;
970   Цикл с условием — while(!bDone)
972     Объявляет — FRequest::EEvent evt = FRequest::EEvent::None;
973     Если (Req->Events.ReceiveMessage(evt, 20*1000))
975       Выбор ветви — switch(evt)
977         Ветка FRequest::EEvent::Abort
979           Вызывает Req->Cancel()
980           Выходит из ближайшего цикла или switch — break;
982         Ветка FRequest::EEvent::HaveProbeData
984           Если (!bAbort)
986             Вызывает Req->Cancel()
987             Вызывает Req->FindSyncMarkers()
989           Выходит из ближайшего цикла или switch — break;
991         Ветка FRequest::EEvent::Finished
993           Записывает в bDone значение true
994           Выходит из ближайшего цикла или switch — break;
998     Если (bAbort)
1000       Если (!bDidAbort)
1002         Записывает в bDidAbort значение true
1003         Вызывает Req->Events.SendMessage(FRequest::EEvent::Abort)
1007   Вызывает Req->Handle.Reset()
1010 Записывает в ConnectionInfo.RequestEndTime значение MEDIAutcTime::Current()
1011 Записывает в ConnectionInfo.bHasFinished значение !bAbort
1012 Записывает в ConnectionInfo.bWasAborted значение bAbort
1013 Записывает в ConnectionInfo.StatusInfo.HTTPStatus значение Req->StatusCode
1014 Записывает в ConnectionInfo.StatusInfo.bReadError значение Req->Result == FRequest::EResult::Failed
1017 Объявляет — const int32 Attempt = 1;
1019 Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistDownloadMessage::Create(&ConnectionInfo, Playlist::EListType::Main, Playlist::ELoadType::Initial, Attempt))
1021 Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistLoadedMessage::Create(LastErrorDetail, &ConnectionInfo, Playlist::EListType::Main, Playlist::ELoadType::Initial, Attempt))
1022 Если (!bAbort)
1025   Если (Req->Result == FRequest::EResult::Failed || Req->StatusCode != 200)
1027     Вызывает PostError(FString::Printf(TEXT("Error while downloading \"%s\""), *PlaylistURL), ERRCODE_MPEGAUDIO_DOWNLOAD_ERROR, UEMEDIA_ERROR_READ_ERROR)
1029   Иначе
1031     Объявляет — FString OutError;
1032     Объявляет — TArray<FString> OutWarnings;
1033     Записывает в InfoHeader.bIsLive значение Req->ContentLength < 0
1034     Записывает в InfoHeader.LastDataByte значение Req->ContentLength
1035     Объявляет — bool bIsValid = Req->Validate(InfoHeader, OutError, OutWarnings);
1036     Если (bIsValid)
1038       Перебор — for(auto& Warn : OutWarnings)
1040         Вызывает LogMessage(IInfoLog::ELevel::Info, FString::Printf(TEXT("%s"), *Warn))
1043       Записывает в Manifest значение MakeSharedTS<FManifestMPEGAudioInternal>(PlayerSessionServices)
1045       Объявляет — TArray<FURL_RFC3986::FQueryParam> URLFragmentComponents;
1046       Вызывает FURL_RFC3986::GetQueryParams(URLFragmentComponents, URLFragment, false)
1047       Вызывает Manifest->SetURLFragmentComponents(MoveTemp(URLFragmentComponents))
1049       Записывает в LastErrorDetail значение Manifest->Build(InfoHeader, PlaylistURL)
1052       Вызывает PlayerSessionServices->ValidateMainPlaylistCustomProperty(GetPlaylistType(), PlaylistURL, TArray<FElectraHTTPStreamHeader>(), IPlayerSessionServices::FPlaylistProperty())
1055       Вызывает PlayerSessionServices->SendMessageToPlayer(IPlaylistReader::PlaylistLoadedMessage::Create(LastErrorDetail, &ConnectionInfo, Playlist::EListType::Variant, Playlist::ELoadType::Initial, Attempt))
1057     Иначе
1060       Вызывает PostError(FString::Printf(TEXT("File \"%s\" does not appear to be a valid MPEG audio file."), *PlaylistURL), ERRCODE_MPEGAUDIO_INVALID_FILE, UEMEDIA_ERROR_FORMAT_ERROR)
1066 Вызывает WorkerThreadQuitSignal.Wait()
```

<a id="sym-447755"></a>

## Electra::IPlaylistReaderMPEGAudio::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.h, строка 15 · prototype

```
TSharedPtrTS<IPlaylistReader> Electra::IPlaylistReaderMPEGAudio::Create(IPlayerSessionServices * PlayerSessionServices)
```

[Разбор связанной реализации](symbols-0448.md#sym-447729)

<a id="sym-447756"></a>

## Electra::IPlaylistReaderMPEGAudio::~IPlaylistReaderMPEGAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/PlaylistReaderMPEGAudio.h, строка 17 · prototype

```
Electra::IPlaylistReaderMPEGAudio::~IPlaylistReaderMPEGAudio()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-447757"></a>

## Electra::FStreamSegmentRequestMPEGAudio::GetRequestedStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 32 · function

```
void Electra::FStreamSegmentRequestMPEGAudio::GetRequestedStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutRequestedStreams)
```

AST · строки 32–36

```
34 Вызывает OutRequestedStreams.Empty()
35 Вызывает OutRequestedStreams.Emplace(SharedThis(this))
```

<a id="sym-447758"></a>

## Electra::FStreamSegmentRequestMPEGAudio::GetEndedStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 38 · function

```
void Electra::FStreamSegmentRequestMPEGAudio::GetEndedStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutAlreadyEndedStreams)
```

Передаёт управление OutAlreadyEndedStreams.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает OutAlreadyEndedStreams.Empty()
```

<a id="sym-447759"></a>

## Electra::FStreamSegmentRequestMPEGAudio::GetTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 43 · function

```
FTimeRange Electra::FStreamSegmentRequestMPEGAudio::GetTimeRange() const
```

AST · строки 43–51

```
45 Объявляет — FTimeRange tr;
46 Записывает в tr.Start значение FirstPTS
47 Записывает в tr.End значение FirstPTS + FTimeValue(Duration)
48 Вызывает tr.Start.SetSequenceIndex(TimestampSequenceIndex)
49 Вызывает tr.End.SetSequenceIndex(TimestampSequenceIndex)
50 Возвращает tr
```

<a id="sym-447760"></a>

## Electra::FStreamReaderMPEGAudio::FLiveRequest::FLiveRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 56 · function

```
Electra::FStreamReaderMPEGAudio::FLiveRequest::FLiveRequest()
```

Передаёт управление Events.Resize с аргументами 4. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает Events.Resize(4)
```

<a id="sym-447761"></a>

## Electra::FStreamReaderMPEGAudio::FLiveRequest::OnProcessRequestComplete

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 61 · prototype

```
void Electra::FStreamReaderMPEGAudio::FLiveRequest::OnProcessRequestComplete(FHttpRequestPtr InSourceHttpRequest,FHttpResponsePtr InHttpResponse,bool bInSucceeded)
```

[Разбор связанной реализации](symbols-0448.md#sym-447782)

<a id="sym-447762"></a>

## Electra::FStreamReaderMPEGAudio::FLiveRequest::OnHeaderReceived

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 62 · prototype

```
void Electra::FStreamReaderMPEGAudio::FLiveRequest::OnHeaderReceived(FHttpRequestPtr InSourceHttpRequest,const FString & InHeaderName,const FString & InHeaderValue)
```

[Разбор связанной реализации](symbols-0448.md#sym-447783)

<a id="sym-447763"></a>

## Electra::FStreamReaderMPEGAudio::FLiveRequest::OnStatusCodeReceived

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 63 · prototype

```
void Electra::FStreamReaderMPEGAudio::FLiveRequest::OnStatusCodeReceived(FHttpRequestPtr InSourceHttpRequest,int32 InHttpStatusCode)
```

[Разбор связанной реализации](symbols-0448.md#sym-447784)

<a id="sym-447764"></a>

## Electra::FStreamReaderMPEGAudio::FLiveRequest::OnProcessRequestStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 64 · prototype

```
void Electra::FStreamReaderMPEGAudio::FLiveRequest::OnProcessRequestStream(void * InDataPtr,int64 & InLength)
```

[Разбор связанной реализации](symbols-0448.md#sym-447785)

<a id="sym-447765"></a>

## Electra::FStreamReaderMPEGAudio::FLiveRequest::Cancel

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 65 · prototype

```
void Electra::FStreamReaderMPEGAudio::FLiveRequest::Cancel()
```

[Разбор связанной реализации](symbols-0448.md#sym-447780)

<a id="sym-447766"></a>

## Electra::FStreamReaderMPEGAudio::FLiveRequest::WaitUntilFinished

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 66 · prototype

```
void Electra::FStreamReaderMPEGAudio::FLiveRequest::WaitUntilFinished()
```

[Разбор связанной реализации](symbols-0448.md#sym-447781)

<a id="sym-447767"></a>

## Electra::FStreamReaderMPEGAudio::FStreamReaderMPEGAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 95 · function

```
Electra::FStreamReaderMPEGAudio::FStreamReaderMPEGAudio()
```

AST · строки 95–97

```
96 Пустое тело функции.
```

<a id="sym-447768"></a>

## Electra::FStreamReaderMPEGAudio::~FStreamReaderMPEGAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 99 · function

```
Electra::FStreamReaderMPEGAudio::~FStreamReaderMPEGAudio()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает Close()
```

<a id="sym-447769"></a>

## Electra::FStreamReaderMPEGAudio::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 104 · function

```
UEMediaError Electra::FStreamReaderMPEGAudio::Create(IPlayerSessionServices * InPlayerSessionService,const CreateParam & InCreateParam)
```

AST · строки 104–120

```
106 Если (!InCreateParam.MemoryProvider || !InCreateParam.EventListener)
108   Возвращает UEMEDIA_ERROR_BAD_ARGUMENTS
111 Записывает в PlayerSessionServices значение InPlayerSessionService
112 Записывает в Parameters значение InCreateParam
113 Записывает в bTerminate значение false
114 Записывает в bIsStarted значение true
116 Вызывает ThreadSetName("ElectraPlayer::MPEGAudio streamer")
117 Вызывает ThreadStart(FMediaRunnable::FStartDelegate::CreateRaw(this, &FStreamReaderMPEGAudio::WorkerThread))
119 Возвращает UEMEDIA_ERROR_OK
```

<a id="sym-447770"></a>

## Electra::FStreamReaderMPEGAudio::LoadsMultiplexedTracksSequentially

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 122 · function

```
bool Electra::FStreamReaderMPEGAudio::LoadsMultiplexedTracksSequentially()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 122–125

```
124 Возвращает false
```

<a id="sym-447771"></a>

## Electra::FStreamReaderMPEGAudio::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 127 · function

```
void Electra::FStreamReaderMPEGAudio::Close()
```

AST · строки 127–139

```
129 Если (bIsStarted)
131   Записывает в bIsStarted значение false
132   Вызывает CancelRequests()
133   Записывает в bTerminate значение true
134   Вызывает WorkSignal.Signal()
135   Вызывает ThreadWaitDone()
136   Вызывает ThreadReset()
137   Вызывает CurrentRequest.Reset()
```

<a id="sym-447772"></a>

## Electra::FStreamReaderMPEGAudio::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 141 · function

```
void Electra::FStreamReaderMPEGAudio::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

Передаёт управление PlayerSessionServices->PostLog с аргументами Facility::EFacility::MPEGAudioStreamReader, Level, Message. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает PlayerSessionServices->PostLog(Facility::EFacility::MPEGAudioStreamReader, Level, Message)
```

<a id="sym-447773"></a>

## Electra::FStreamReaderMPEGAudio::AddRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 146 · function

```
IStreamReader::EAddResult Electra::FStreamReaderMPEGAudio::AddRequest(uint32 CurrentPlaybackSequenceID,TSharedPtrTS<IStreamSegment> InRequest)
```

AST · строки 146–165

```
148 Объявляет — TSharedPtrTS<FStreamSegmentRequestMPEGAudio> Request = CurrentRequest;
149 Если (Request.IsValid())
151   Вызывает check(!"why is the handler busy??")
152   Возвращает IStreamReader::EAddResult::TryAgainLater
154 Записывает в Request значение StaticCastSharedPtr<FStreamSegmentRequestMPEGAudio>(InRequest)
155 Вызывает Request->SetPlaybackSequenceID(CurrentPlaybackSequenceID)
156 Записывает в bRequestCanceled значение false
157 Записывает в bHasErrored значение false
159 Если (!Request->bIsEOSRequest)
161   Записывает в CurrentRequest значение Request
162   Вызывает WorkSignal.Signal()
164 Возвращает EAddResult::Added
```

<a id="sym-447774"></a>

## Electra::FStreamReaderMPEGAudio::CancelRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 167 · function

```
void Electra::FStreamReaderMPEGAudio::CancelRequest(EStreamType StreamType,bool bSilent)
```

AST · строки 167–169

```
168 Пустое тело функции.
```

<a id="sym-447775"></a>

## Electra::FStreamReaderMPEGAudio::CancelRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 171 · function

```
void Electra::FStreamReaderMPEGAudio::CancelRequests()
```

AST · строки 171–184

```
173 Записывает в bRequestCanceled значение true
174 Объявляет — TSharedPtrTS<FWaitableBuffer> RcvBuf = ReceiveBuffer;
175 Если (RcvBuf.IsValid())
177   Вызывает RcvBuf->Abort()
179 Объявляет — TSharedPtrTS<FLiveRequest> lr(LiveRequest);
180 Если (lr.IsValid())
182   Вызывает lr->Cancel()
```

<a id="sym-447776"></a>

## Electra::FStreamReaderMPEGAudio::HasBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 186 · function

```
bool Electra::FStreamReaderMPEGAudio::HasBeenAborted() const
```

AST · строки 186–190

```
188 Объявляет — TSharedPtrTS<FWaitableBuffer> RcvBuf = ReceiveBuffer;
189 Возвращает bRequestCanceled || (RcvBuf.IsValid() && RcvBuf->WasAborted())
```

<a id="sym-447777"></a>

## Electra::FStreamReaderMPEGAudio::HasErrored

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 192 · function

```
bool Electra::FStreamReaderMPEGAudio::HasErrored() const
```

AST · строки 192–195

```
194 Возвращает bHasErrored
```

<a id="sym-447778"></a>

## Electra::FStreamReaderMPEGAudio::HTTPProgressCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 197 · function

```
int32 Electra::FStreamReaderMPEGAudio::HTTPProgressCallback(const IElectraHttpManager::FRequest * InRequest)
```

AST · строки 197–201

```
200 Возвращает HasBeenAborted() ? 1 : 0
```

<a id="sym-447779"></a>

## Electra::FStreamReaderMPEGAudio::HTTPCompletionCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 203 · function

```
void Electra::FStreamReaderMPEGAudio::HTTPCompletionCallback(const IElectraHttpManager::FRequest * InRequest)
```

AST · строки 203–206

```
205 Записывает в bHasErrored значение bHasErrored || InRequest->ConnectionInfo.StatusInfo.ErrorDetail.IsError()
```

<a id="sym-447780"></a>

## Electra::FStreamReaderMPEGAudio::FLiveRequest::Cancel

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 208 · function

```
void Electra::FStreamReaderMPEGAudio::FLiveRequest::Cancel()
```

Границы Ctags · строки 208–218

```
210 Если (!bCanceled)
212   Записывает в bCanceled значение true
213   Если (Handle.IsValid())
215     Вызывает Handle->CancelRequest()
```

<a id="sym-447781"></a>

## Electra::FStreamReaderMPEGAudio::FLiveRequest::WaitUntilFinished

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 220 · function

```
void Electra::FStreamReaderMPEGAudio::FLiveRequest::WaitUntilFinished()
```

Границы Ctags · строки 220–230

```
222 Объявляет — EEvent evt = EEvent::None;
223 Цикл с условием — while(1)
225   Если (Events.ReceiveMessage(evt, 20*1000))
227     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-447782"></a>

## Electra::FStreamReaderMPEGAudio::FLiveRequest::OnProcessRequestComplete

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 232 · function

```
void Electra::FStreamReaderMPEGAudio::FLiveRequest::OnProcessRequestComplete(FHttpRequestPtr InSourceHttpRequest,FHttpResponsePtr InHttpResponse,bool bInSucceeded)
```

Границы Ctags · строки 232–236

```
234 Записывает в bHasFailed значение true
235 Вызывает Events.SendMessage(bInSucceeded ? EEvent::Finished : EEvent::Failed)
```

<a id="sym-447783"></a>

## Electra::FStreamReaderMPEGAudio::FLiveRequest::OnHeaderReceived

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 238 · function

```
void Electra::FStreamReaderMPEGAudio::FLiveRequest::OnHeaderReceived(FHttpRequestPtr InSourceHttpRequest,const FString & InHeaderName,const FString & InHeaderValue)
```

Границы Ctags · строки 238–251

```
240 Если (InHeaderName.Len())
242   Вызывает Headers.Add(InHeaderName.ToLower(), InHeaderValue)
245   Если (InHeaderName.Equals(TEXT("icy-metaint"), ESearchCase::IgnoreCase))
247     Вызывает LexFromString(MetaDataEveryNBytes, *InHeaderValue)
248     Записывает в BytesUntilNextMetadata значение MetaDataEveryNBytes > 0 ? MetaDataEveryNBytes : -1
```

<a id="sym-447784"></a>

## Electra::FStreamReaderMPEGAudio::FLiveRequest::OnStatusCodeReceived

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 253 · function

```
void Electra::FStreamReaderMPEGAudio::FLiveRequest::OnStatusCodeReceived(FHttpRequestPtr InSourceHttpRequest,int32 InHttpStatusCode)
```

Границы Ctags · строки 253–259

```
255 Если (InHttpStatusCode > 0 && InHttpStatusCode < 600)
257   Записывает в StatusCode значение InHttpStatusCode
```

<a id="sym-447785"></a>

## Electra::FStreamReaderMPEGAudio::FLiveRequest::OnProcessRequestStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 261 · function

```
void Electra::FStreamReaderMPEGAudio::FLiveRequest::OnProcessRequestStream(void * InDataPtr,int64 & InOutLength)
```

Границы Ctags · строки 261–334

```
263 Если (StatusCode == 200)
265   Объявляет — int64 InLength = InOutLength;
266   Цикл с условием — while(InLength > 0)
269     Если (bIsReceivingMetadata)
272       Если (MetaDataBytesToGo <= 0)
274         Записывает в MetaDataBytesToGo значение 16 * *reinterpret_cast<const uint8*>(InDataPtr)
275         Обновляет InLength операцией -= с 1
276         Записывает в InDataPtr значение (void*)((uint8*)InDataPtr + 1)
277         Вызывает MetadataBuffer.Empty()
279       Объявляет — int32 MetaBytesNow = Utils::Min((int32) InLength, MetaDataBytesToGo);
280       Вызывает MetadataBuffer.Append(reinterpret_cast<const uint8*>(InDataPtr), MetaBytesNow)
281       Обновляет InLength операцией -= с MetaBytesNow
282       Записывает в InDataPtr значение (void*)((uint8*)InDataPtr + MetaBytesNow)
283       Записывает в bIsReceivingMetadata значение (MetaDataBytesToGo -= MetaBytesNow) > 0
284       Если (!bIsReceivingMetadata)
286         Записывает в BytesUntilNextMetadata значение MetaDataEveryNBytes
287         Цикл с условием — while(MetadataBuffer.Num() && MetadataBuffer[MetadataBuffer.Num() - 1] == 0)
289           Вызывает MetadataBuffer.RemoveAt(MetadataBuffer.Num() - 1)
291         Вызывает MetadataBufferMap.Emplace(TotalDataBytePos, MoveTemp(MetadataBuffer))
294     Иначе
296       Объявляет — int32 DataBytesNow = BytesUntilNextMetadata > 0 ? Utils::Min((int32) InLength, BytesUntilNextMetadata) : InLength;
297       Объявляет — TSharedPtrTS<FWaitableBuffer> rb = ReceiveBuffer.Pin();
298       Если (rb.IsValid())
300         Объявляет — FScopeLock Lock(rb->GetLock());
301         Объявляет — int64 BufSizeRequired = rb->Num() + DataBytesNow;
302         Если (!rb->EnlargeTo(BufSizeRequired))
304           Записывает в InOutLength значение 0
305           Завершает вызов без значения
307         Если (!rb->PushData(reinterpret_cast<const uint8*>(InDataPtr), DataBytesNow))
309           Записывает в InOutLength значение 0
310           Завершает вызов без значения
315         Если (MaxDataBytes && rb->Num() > MaxDataBytes)
317           Записывает в bHasFailed значение true
318           Записывает в InOutLength значение 0
319           Завершает вызов без значения
322       Обновляет TotalDataBytePos операцией += с DataBytesNow
323       Обновляет InLength операцией -= с DataBytesNow
324       Записывает в InDataPtr значение (void*)((uint8*)InDataPtr + DataBytesNow)
325       Записывает в bIsReceivingMetadata значение MetaDataEveryNBytes && (BytesUntilNextMetadata -= DataBytesNow) <= 0
326       Если (bIsReceivingMetadata)
328         Записывает в BytesUntilNextMetadata значение MetaDataEveryNBytes
329         Записывает в MetaDataBytesToGo значение 0
```

<a id="sym-447786"></a>

## Electra::FStreamReaderMPEGAudio::HandleRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 337 · function

```
void Electra::FStreamReaderMPEGAudio::HandleRequest()
```

AST · строки 337–910

```
339 Объявляет — TSharedPtrTS<FStreamSegmentRequestMPEGAudio> Request = CurrentRequest;
340 Объявляет — FString ParsingErrorMessage;
342 Объявляет — Metrics::FSegmentDownloadStats& ds = Request->DownloadStats;
343 Записывает в ds.StatsID значение FMediaInterlockedIncrement(UniqueDownloadID)
344 Записывает в ds.MediaAssetID значение TEXT("1")
345 Записывает в ds.AdaptationSetID значение TEXT("1")
346 Записывает в ds.RepresentationID значение TEXT("1")
347 Записывает в ds.Bitrate значение Request->GetBitrate()
348 Объявляет — FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio* TimelineAsset = static_cast<FManifestMPEGAudioInternal::FTimelineAssetMPEGAudio*>(Request->MediaAsset.Get());
349 Если (TimelineAsset->GetNumberOfAdaptationSets(EStreamType::Audio))
351   Объявляет — TSharedPtrTS<IPlaybackAssetAdaptationSet> AdaptationSet = Request->MediaAsset->GetAdaptationSetByTypeAndIndex(EStreamType::Audio, 0);
352   Объявляет — FString AdaptID = AdaptationSet->GetUniqueIdentifier();
353   Если (AdaptationSet->GetNumberOfRepresentations())
355     Объявляет — TSharedPtrTS<IPlaybackAssetRepresentation> Representation = AdaptationSet->GetRepresentationByIndex(0);
356     Записывает в ds.MediaAssetID значение TimelineAsset->GetUniqueIdentifier()
357     Записывает в ds.AdaptationSetID значение AdaptID
358     Записывает в ds.RepresentationID значение Representation->GetUniqueIdentifier()
359     Записывает в ds.Bitrate значение Representation->GetBitrate()
362 Вызывает ds.FailureReason.Empty()
363 Записывает в ds.bWasSuccessful значение true
364 Записывает в ds.bWasAborted значение false
365 Записывает в ds.bDidTimeout значение false
366 Записывает в ds.HTTPStatusCode значение 0
367 Записывает в ds.StreamType значение Request->GetType()
368 Записывает в ds.SegmentType значение Metrics::ESegmentType::Media
369 Записывает в ds.PresentationTime значение Request->FirstPTS.GetAsSeconds()
370 Записывает в ds.Duration значение Request->Duration
371 Записывает в ds.DurationDownloaded значение 0.0
372 Записывает в ds.DurationDelivered значение 0.0
373 Записывает в ds.TimeToFirstByte значение 0.0
374 Записывает в ds.TimeToDownload значение 0.0
375 Записывает в ds.ByteSize значение -1
376 Записывает в ds.NumBytesDownloaded значение 0
377 Записывает в ds.bInsertedFillerData значение false
378 Записывает в ds.URL.URL значение TimelineAsset->GetMediaURL()
379 Записывает в ds.bIsMissingSegment значение false
380 Записывает в ds.bParseFailure значение false
381 Записывает в ds.RetryNumber значение Request->NumOverallRetries
383 Вызывает Parameters.EventListener->OnFragmentOpen(Request)
386 Объявляет — const bool bIsLivePlayback = Request->bIsLive;
388 Объявляет — TSharedPtrTS<IElectraHttpManager::FRequest> HTTP(new IElectraHttpManager::FRequest);
389 Объявляет — TSharedPtrTS<IElectraHttpManager::FProgressListener> ProgressListener;
390 Записывает в ReceiveBuffer значение MakeSharedTS<FWaitableBuffer>()
391 Если (!bIsLivePlayback)
393   Записывает в ProgressListener значение MakeSharedTS<IElectraHttpManager::FProgressListener>()
394   Записывает в ProgressListener->CompletionDelegate значение IElectraHttpManager::FProgressListener::FCompletionDelegate::CreateRaw(this, &FStreamReaderMPEGAudio::HTTPCompletionCallback)
395   Записывает в ProgressListener->ProgressDelegate значение IElectraHttpManager::FProgressListener::FProgressDelegate::CreateRaw(this, &FStreamReaderMPEGAudio::HTTPProgressCallback)
397   Записывает в HTTP->Parameters.URL значение TimelineAsset->GetMediaURL()
398   Записывает в HTTP->Parameters.Range.Start значение Request->FileStartOffset
399   Записывает в HTTP->Parameters.Range.EndIncluding значение Request->FileEndOffset
401   Вызывает HTTP->Parameters.AcceptEncoding.Set(TEXT("identity"))
403   Записывает в HTTP->Parameters.ConnectTimeout значение PlayerSessionServices->GetOptionValue(MPEGAudio::OptionKeyMPEGAudioLoadConnectTimeout).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(1000 * 8))
404   Записывает в HTTP->Parameters.NoDataTimeout значение PlayerSessionServices->GetOptionValue(MPEGAudio::OptionKeyMPEGAudioLoadNoDataTimeout).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(1000 * 6))
407   Объявляет — int64 NumRequestedBytes = HTTP->Parameters.Range.GetNumberOfBytes();
409   Записывает в HTTP->ReceiveBuffer значение ReceiveBuffer
410   Записывает в HTTP->ProgressListener значение ProgressListener
411   Записывает в HTTP->ResponseCache значение PlayerSessionServices->GetHTTPResponseCache()
412   Вызывает PlayerSessionServices->GetHTTPManager()->AddRequest(HTTP, false)
414 Иначе
416   Записывает в LiveRequest значение MakeSharedTS<FLiveRequest>()
417   Записывает в LiveRequest->ReceiveBuffer значение ReceiveBuffer
418   Вызывает LiveRequest->StreamDelegate.BindThreadSafeSP(LiveRequest.ToSharedRef(), &FStreamReaderMPEGAudio::FLiveRequest::OnProcessRequestStream)
419   Записывает в LiveRequest->Handle значение FHttpModule::Get().CreateRequest()
420   Вызывает LiveRequest->Handle->SetVerb(TEXT("GET"))
421   Вызывает LiveRequest->Handle->SetURL(TimelineAsset->GetMediaURL())
422   Вызывает LiveRequest->Handle->SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy::CompleteOnHttpThread)
423   Вызывает LiveRequest->Handle->OnProcessRequestComplete().BindThreadSafeSP(LiveRequest.ToSharedRef(), &FStreamReaderMPEGAudio::FLiveRequest::OnProcessRequestComplete)
424   Вызывает LiveRequest->Handle->OnHeaderReceived().BindThreadSafeSP(LiveRequest.ToSharedRef(), &FStreamReaderMPEGAudio::FLiveRequest::OnHeaderReceived)
425   Вызывает LiveRequest->Handle->OnStatusCodeReceived().BindThreadSafeSP(LiveRequest.ToSharedRef(), &FStreamReaderMPEGAudio::FLiveRequest::OnStatusCodeReceived)
426   Вызывает LiveRequest->Handle->SetResponseBodyReceiveStreamDelegateV2(LiveRequest->StreamDelegate)
427   Вызывает LiveRequest->Handle->SetHeader(TEXT("User-Agent"), IElectraHttpManager::GetDefaultUserAgent())
428   Вызывает LiveRequest->Handle->SetHeader(TEXT("Accept-Encoding"), TEXT("identity"))
430   Если (Request->CastType == FStreamSegmentRequestMPEGAudio::ECastType::IcyCast)
432     Вызывает LiveRequest->Handle->SetHeader(TEXT("Icy-Metadata"), TEXT("1"))
434   Записывает в LiveRequest->MaxDataBytes значение Utils::Min((int32) (PlayerSessionServices->GetOptionValue(MPEGAudio::OptionKeyMPEGAudioMaxPreloadBufferDuration).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(1000 * 180)).GetAsSeconds() * Request->GetBitrate() / 8), (int32)(8<<20))
435   Вызывает LiveRequest->Handle->SetActivityTimeout(PlayerSessionServices->GetOptionValue(MPEGAudio::OptionKeyMPEGAudioLoadNoDataTimeout).SafeGetTimeValue(FTimeValue().SetFromMilliseconds(1000 * 5)).GetAsSeconds())
436   Вызывает LiveRequest->Handle->ProcessRequest()
439 Объявляет — FTimeValue DurationSuccessfullyDelivered(FTimeValue::GetZero());
440 Объявляет — FTimeValue DurationSuccessfullyRead(FTimeValue::GetZero());
441 Объявляет — bool bDone = false;
443 Объявляет — uint32 PlaybackSequenceID = Request->GetPlaybackSequenceID();
447 Объявляет — auto GetUINT32BE = [](const uint8* InData) -> uint32 { return (static_cast<uint32>(InData[0]) << 24) | (static_cast<uint32>(InData[1]) << 16) | (static_cast<uint32>(InData[2]) << 8) | static_cast<uint32>(InData[3]); };
451 Объявляет — int32 SyncMarkerCheckPos = 0;
452 Объявляет — const int32 FrameCheckSize = 4096;
453 Объявляет — const int32 NumFramesToProbe = 10;
454 Объявляет — const uint32 FrameSyncMask = Request->MPEGHeaderMask;
455 Объявляет — const uint32 FrameSyncValue = Request->MPEGHeaderExpectedValue;
456 Объявляет — TArray<int32> SyncMarkerOffsets;
457 Цикл с условием — while(!bDone && !HasErrored() && !HasBeenAborted() && !bTerminate)
459   Если (ReceiveBuffer->WaitUntilSizeAvailable(SyncMarkerCheckPos + FrameCheckSize, 1000 * 20))
461     Объявляет — FScopeLock Lock(ReceiveBuffer->GetLock());
462     Объявляет — const uint8* BufferBaseData = ReceiveBuffer->GetLinearReadData();
463     Объявляет — int64 BufferDataSize = ReceiveBuffer->GetLinearReadSize();
464     Если (!BufferBaseData)
466       Записывает в bDone значение true
467       Выходит из ближайшего цикла или switch — break;
470     Объявляет — const uint8* Base = BufferBaseData + SyncMarkerCheckPos;
471     Объявляет — const uint8* End = BufferBaseData + BufferDataSize - 4;
472     Цикл — for(; Base < End; ++Base)
474       Если (*Base != 0xff)
476         Переходит к следующей итерации — continue;
479       Объявляет — uint32 hdr = GetUINT32BE(Base);
480       Если ((hdr & FrameSyncMask) == FrameSyncValue)
482         Вызывает SyncMarkerOffsets.Add(Base - BufferBaseData)
483         Обновляет Base операцией += с 3
484         Если (SyncMarkerOffsets.Num() >= NumFramesToProbe)
486           Записывает в bDone значение true
490     Записывает в SyncMarkerCheckPos значение BufferDataSize - 1
491     Если (ReceiveBuffer->GetEOD())
493       Записывает в bDone значение true
497 Объявляет — int32 FirstAUBufferOffset = -1;
498 Объявляет — int32 FirstAUFrameSize = 0;
500 Если (!HasErrored() && !HasBeenAborted() && !bTerminate)
502   Объявляет — FScopeLock Lock(ReceiveBuffer->GetLock());
503   Объявляет — const uint8* BufferBaseData = ReceiveBuffer->GetLinearReadData();
504   Если (BufferBaseData)
506     Объявляет — const int32 MaxCheckFrames = FMath::Min(10, SyncMarkerOffsets.Num());
507     Объявляет — const uint8* MaxCheckAddr = BufferBaseData + (SyncMarkerOffsets.Num() ? SyncMarkerOffsets[MaxCheckFrames-1] : 0);
508     Цикл — for(int32 i=0; i<MaxCheckFrames; ++i)
510       Объявляет — const uint8* CheckBaseAddr = BufferBaseData + SyncMarkerOffsets[i];
511       Объявляет — bool bRunOk = true;
512       Объявляет — int32 StartFrameSize = 0;
513       Если (!Request->bIsAAC)
515         Объявляет — uint32 HeaderValue = GetUINT32BE(CheckBaseAddr);
516         Записывает в StartFrameSize значение ElectraDecodersUtil::MPEG::UtilsMPEG123::GetFrameSize(HeaderValue)
517         Цикл — for(int32 j=i+1; j<MaxCheckFrames; ++j)
519           Объявляет — int32 FrameSize = ElectraDecodersUtil::MPEG::UtilsMPEG123::GetFrameSize(HeaderValue);
520           Обновляет CheckBaseAddr операцией += с FrameSize
521           Если (CheckBaseAddr >= MaxCheckAddr)
523             Выходит из ближайшего цикла или switch — break;
525           Записывает в HeaderValue значение GetUINT32BE(CheckBaseAddr)
526           Если ((HeaderValue & FrameSyncMask) != FrameSyncValue)
528             Записывает в bRunOk значение false
529             Выходит из ближайшего цикла или switch — break;
533       Иначе
535         Объявляет — ElectraDecodersUtil::MPEG::AACUtils::ADTSheader adts;
536         Если (CheckBaseAddr >= MaxCheckAddr - 12)
538           Выходит из ближайшего цикла или switch — break;
540         Если (ElectraDecodersUtil::MPEG::AACUtils::ParseADTSHeader(adts, MakeConstArrayView(CheckBaseAddr, MaxCheckAddr - CheckBaseAddr)))
542           Записывает в StartFrameSize значение adts.FrameLength
543           Цикл — for(int32 j=i+1; j<MaxCheckFrames; ++j)
545             Обновляет CheckBaseAddr операцией += с adts.FrameLength
546             Если (CheckBaseAddr >= MaxCheckAddr - 12)
548               Выходит из ближайшего цикла или switch — break;
550             Если (!ElectraDecodersUtil::MPEG::AACUtils::ParseADTSHeader(adts, MakeConstArrayView(CheckBaseAddr, MaxCheckAddr - CheckBaseAddr)))
552               Записывает в bRunOk значение false
553               Выходит из ближайшего цикла или switch — break;
557         Иначе
559           Записывает в bRunOk значение false
560           Выходит из ближайшего цикла или switch — break;
562         Обновляет CheckBaseAddr операцией += с adts.FrameLength
564       Если (bRunOk)
566         Записывает в FirstAUBufferOffset значение SyncMarkerOffsets[i]
567         Записывает в FirstAUFrameSize значение StartFrameSize
568         Выходит из ближайшего цикла или switch — break;
574 Записывает в bDone значение FirstAUBufferOffset < 0
576 Если (bDone)
578   Записывает в bDone значение true
579   Записывает в Request->LastSuccessfullyUsedBytePos значение Request->FileEndOffset
580   Записывает в Request->LastSuccessfullyUsedPTS значение Request->FirstPTS
582 Объявляет — FTimeValue NextAUPTS = Request->FirstPTS;
583 Вызывает NextAUPTS.SetSequenceIndex(Request->TimestampSequenceIndex)
584 Объявляет — int32 NextAUBufferOffset = FirstAUBufferOffset;
585 Объявляет — int32 NextAUFrameSize = FirstAUFrameSize;
586 Объявляет — int32 NextHeaderSkipBytes = 0;
587 Объявляет — bool bIsFirstInSequence = true;
588 Объявляет — bool bReadPastLastPTS = false;
589 Объявляет — FTimeValue AUDuration;
590 Объявляет — TSharedPtrTS<FAccessUnit::CodecData> AUCodecData = MakeSharedTS<FAccessUnit::CodecData>();
591 Записывает в AUCodecData->ParsedInfo значение Request->CodecInfo
592 Записывает в AUCodecData->CodecSpecificData значение Request->CodecInfo.GetCodecSpecificData()
594 Объявляет — TSharedPtrTS<FBufferSourceInfo> BufferSourceInfo = MakeSharedTS<FBufferSourceInfo>();
595 Записывает в BufferSourceInfo->PeriodID значение ds.MediaAssetID
596 Записывает в BufferSourceInfo->PeriodAdaptationSetID значение ds.MediaAssetID + TEXT(".") + ds.AdaptationSetID
597 Вызывает BCP47::ParseRFC5646Tag(BufferSourceInfo->LanguageTag, FString(TEXT("und")))
598 Записывает в BufferSourceInfo->Codec значение Request->CodecInfo.GetCodecSpecifierRFC6381()
599 Записывает в BufferSourceInfo->HardIndex значение 0
600 Записывает в BufferSourceInfo->PlaybackSequenceID значение Request->GetPlaybackSequenceID()
602 Объявляет — int64 NumTotalBytesRead = 0;
605 Объявляет — int32 NumLiveStreamBytesToRemove = Request->GetBitrate() * 4 / 8;
607 Объявляет — const int32 kNumNextHeaderBytes = Request->bIsAAC ? 7 : 4;
608 Объявляет — ElectraDecodersUtil::MPEG::AACUtils::ADTSheader adts;
609 Цикл с условием — while(!bDone && !HasErrored() && !HasBeenAborted() && !bTerminate)
611   Если (!NextAUFrameSize)
613     Выходит из ближайшего цикла или switch — break;
617   Если (LiveRequest.IsValid() && NumLiveStreamBytesToRemove && NextAUBufferOffset >= NumLiveStreamBytesToRemove)
619     Вызывает ReceiveBuffer->RemoveFromBeginning(NextAUBufferOffset)
620     Записывает в NextAUBufferOffset значение 0
624   Объявляет — const int64 TotalNumNeeded = NextAUBufferOffset + NextAUFrameSize + kNumNextHeaderBytes;
625   Если (ReceiveBuffer->WaitUntilSizeAvailable(TotalNumNeeded, 1000 * 20))
627     Объявляет — FScopeLock Lock(ReceiveBuffer->GetLock());
629     Объявляет — const uint8* BufferBaseData = ReceiveBuffer->GetLinearReadData();
630     Если (!BufferBaseData)
632       Выходит из ближайшего цикла или switch — break;
634     Объявляет — int64 BufferDataSize = ReceiveBuffer->GetLinearReadSize();
636     Объявляет — int64 NumGot = BufferDataSize - NextAUBufferOffset;
638     Если (NumGot >= NextAUFrameSize)
640       Обновляет BufferBaseData операцией += с NextAUBufferOffset
641       Объявляет — uint32 HeaderValue = GetUINT32BE(BufferBaseData);
643       Если ((HeaderValue & FrameSyncMask) != FrameSyncValue)
645         Записывает в ParsingErrorMessage значение FString::Printf(TEXT("Frame sync marker not found. Corrupt file?"))
646         Вызывает LogMessage(IInfoLog::ELevel::Error, ParsingErrorMessage)
647         Записывает в bDone значение true
648         Записывает в bHasErrored значение true
651       Если (Request->bIsAAC)
653         Если (ElectraDecodersUtil::MPEG::AACUtils::ParseADTSHeader(adts, MakeConstArrayView(BufferBaseData, NextAUFrameSize)))
655           Записывает в NextHeaderSkipBytes значение adts.HeaderSize
657         Иначе
659           Записывает в ParsingErrorMessage значение FString::Printf(TEXT("Not a valid ADTS frame. Corrupt file?"))
660           Вызывает LogMessage(IInfoLog::ELevel::Error, ParsingErrorMessage)
661           Записывает в bDone значение true
662           Записывает в bHasErrored значение true
666       Если (!AUDuration.IsValid())
668         Если (!Request->bIsAAC)
670           Объявляет — int32 FrameSize = ElectraDecodersUtil::MPEG::UtilsMPEG123::GetSamplesPerFrame(HeaderValue);
671           Объявляет — int32 SampleRate = ElectraDecodersUtil::MPEG::UtilsMPEG123::GetSamplingRate(HeaderValue);
672           Вызывает AUDuration.SetFromND(FrameSize, (uint32)SampleRate)
674         Иначе
676           Объявляет — int32 FrameSize = 1024;
677           Объявляет — int32 SampleRate = ElectraDecodersUtil::MPEG::AACUtils::GetSampleRateFromFrequenceIndex(adts.SamplingFrequencyIndex);
678           Если (SampleRate)
680             Вызывает AUDuration.SetFromND(FrameSize, (uint32)SampleRate)
686       Обновляет NumTotalBytesRead операцией += с NextAUFrameSize
687       Если (LiveRequest.IsValid())
689         Если (LiveRequest->bHasFailed)
691           Записывает в bHasErrored значение true
694         Объявляет — TArray<int64> MetaPositions;
695         Вызывает LiveRequest->MetadataBufferMap.GenerateKeyArray(MetaPositions)
696         Цикл — for(int32 nm=0; nm<MetaPositions.Num(); ++nm)
698           Если (MetaPositions[nm] <= NumTotalBytesRead)
700             Объявляет — TArray<uint8> mda = LiveRequest->MetadataBufferMap[MetaPositions[nm]];
701             Вызывает LiveRequest->MetadataBufferMap.Remove(MetaPositions[nm])
702             Если (mda.Num())
704               Объявляет — const TCHAR* const Delimiter = TEXT(";");
705               Объявляет — TArray<FString> md;
706               Вызывает StringHelpers::ArrayToString(mda).ParseIntoArray(md, Delimiter, true)
707               Цикл — for(int32 k=0; k<md.Num(); ++k)
709                 Если (md[k].StartsWith(TEXT("StreamTitle=")))
711                   Объявляет — FString Title = md[k].Mid(12);
712                   Если (Title.Len()>1 && Title[0]==TCHAR('\'') && Title[Title.Len()-1]==TCHAR('\''))
714                     Вызывает Title.MidInline(1, Title.Len()-2)
717                   Объявляет — TSharedPtr<FMetadataParser, ESPMode::ThreadSafe> mp = MakeShared<FMetadataParser, ESPMode::ThreadSafe>();
718                   Вызывает mp->AddItem(TEXT("Title"), Title)
719                   Вызывает PlayerSessionServices->SendMessageToPlayer(FPlaylistMetadataUpdateMessage::Create(NextAUPTS, mp, true))
728       Объявляет — FAccessUnit *AccessUnit = FAccessUnit::Create(Parameters.MemoryProvider);
729       Если (AccessUnit)
731         Записывает в AccessUnit->ESType значение EStreamType::Audio
732         Записывает в AccessUnit->PTS значение NextAUPTS
733         Записывает в AccessUnit->DTS значение NextAUPTS
734         Записывает в AccessUnit->Duration значение AUDuration
736         Записывает в AccessUnit->EarliestPTS значение Request->EarliestPTS
737         Записывает в AccessUnit->LatestPTS значение Request->LastPTS
739         Записывает в AccessUnit->AUSize значение (uint32) NextAUFrameSize - NextHeaderSkipBytes
740         Записывает в AccessUnit->AUCodecData значение AUCodecData
742         Записывает в AccessUnit->SequenceIndex значение Request->TimestampSequenceIndex
743         Вызывает AccessUnit->DTS.SetSequenceIndex(Request->TimestampSequenceIndex)
744         Вызывает AccessUnit->PTS.SetSequenceIndex(Request->TimestampSequenceIndex)
745         Вызывает AccessUnit->EarliestPTS.SetSequenceIndex(Request->TimestampSequenceIndex)
746         Вызывает AccessUnit->LatestPTS.SetSequenceIndex(Request->TimestampSequenceIndex)
748         Записывает в AccessUnit->bIsFirstInSequence значение bIsFirstInSequence
749         Записывает в AccessUnit->bIsSyncSample значение true
750         Записывает в AccessUnit->bIsDummyData значение false
751         Записывает в AccessUnit->AUData значение AccessUnit->AllocatePayloadBuffer(AccessUnit->AUSize)
754         Записывает в AccessUnit->BufferSourceInfo значение BufferSourceInfo
756         Записывает в bIsFirstInSequence значение false
758         Вызывает FMemory::Memcpy(AccessUnit->AUData, BufferBaseData + NextHeaderSkipBytes, NextAUFrameSize - NextHeaderSkipBytes)
761         Вызывает Lock.Unlock()
763         Обновляет DurationSuccessfullyRead операцией += с AccessUnit->Duration
765         Объявляет — bool bSentOff = false;
772         Если (bReadPastLastPTS)
775           Записывает в bSentOff значение true
776           Записывает в bDone значение true
778         Иначе
778           Если (AccessUnit->DTS >= AccessUnit->LatestPTS && AccessUnit->PTS >= AccessUnit->LatestPTS)
781             Записывает в AccessUnit->bIsLastInPeriod значение true
782             Записывает в bReadPastLastPTS значение true
785         Цикл с условием — while(!bSentOff && !HasBeenAborted() && !bTerminate)
787           Если (Parameters.EventListener->OnFragmentAccessUnitReceived(AccessUnit))
789             Обновляет DurationSuccessfullyDelivered операцией += с AccessUnit->Duration
790             Записывает в bSentOff значение true
791             Записывает в AccessUnit значение nullptr
795             Записывает в Request->LastSuccessfullyUsedBytePos значение Request->FileStartOffset + NextAUBufferOffset + NextAUFrameSize
796             Записывает в Request->LastSuccessfullyUsedPTS значение NextAUPTS + AUDuration
798           Иначе
800             Вызывает FMediaRunnable::SleepMicroseconds(1000 * 10)
805         Вызывает FAccessUnit::Release(AccessUnit)
806         Записывает в AccessUnit значение nullptr
809         Если (ds.RetryNumber && DurationSuccessfullyRead.GetAsSeconds() > 1.0)
811           Записывает в ds.RetryNumber значение 0
812           Записывает в Request->NumOverallRetries значение 0
817       Обновляет NextAUPTS операцией += с AUDuration
818       Обновляет NextAUBufferOffset операцией += с NextAUFrameSize
819       Обновляет NumGot операцией -= с NextAUFrameSize
820       Записывает в NextAUFrameSize значение 0
822       Если (NumGot >= kNumNextHeaderBytes)
824         Объявляет — FScopeLock Lock2(ReceiveBuffer->GetLock());
825         Если (!Request->bIsAAC)
827           Записывает в HeaderValue значение GetUINT32BE(ReceiveBuffer->GetLinearReadData() + NextAUBufferOffset + NextAUFrameSize)
828           Записывает в NextAUFrameSize значение ElectraDecodersUtil::MPEG::UtilsMPEG123::GetFrameSize(HeaderValue)
830         Иначе
832           Если (ElectraDecodersUtil::MPEG::AACUtils::ParseADTSHeader(adts, MakeConstArrayView(ReceiveBuffer->GetLinearReadData() + NextAUBufferOffset + NextAUFrameSize, kNumNextHeaderBytes)))
834             Записывает в NextAUFrameSize значение adts.FrameLength
835             Записывает в NextHeaderSkipBytes значение adts.HeaderSize
839       Иначе
841         Записывает в bDone значение true
844     Иначе
846       Записывает в bDone значение true
852 Если (!bIsLivePlayback)
854   Вызывает ProgressListener.Reset()
855   Вызывает PlayerSessionServices->GetHTTPManager()->RemoveRequest(HTTP, false)
856   Записывает в Request->ConnectionInfo значение HTTP->ConnectionInfo
857   Вызывает HTTP.Reset()
859 Иначе
861   Вызывает LiveRequest->Cancel()
862   Вызывает LiveRequest->WaitUntilFinished()
864   Записывает в Request->ConnectionInfo.ContentType значение TEXT("audio/mpeg")
865   Записывает в Request->ConnectionInfo.BytesReadSoFar значение LiveRequest->TotalDataBytePos
866   Записывает в Request->ConnectionInfo.HTTPVersionReceived значение 11
867   Записывает в Request->ConnectionInfo.bWasAborted значение bRequestCanceled
868   Записывает в Request->ConnectionInfo.bHasFinished значение true
869   Записывает в Request->ConnectionInfo.StatusInfo.HTTPStatus значение LiveRequest->StatusCode
870   Записывает в Request->ConnectionInfo.StatusInfo.bReadError значение true
875   Если (!bRequestCanceled && LiveRequest->StatusCode < 300)
877     Записывает в ds.RetryNumber значение -1
880   Вызывает LiveRequest.Reset()
884 Записывает в ds.HTTPStatusCode значение Request->ConnectionInfo.StatusInfo.HTTPStatus
885 Записывает в ds.TimeToFirstByte значение Request->ConnectionInfo.TimeUntilFirstByte
886 Записывает в ds.TimeToDownload значение (Request->ConnectionInfo.RequestEndTime - Request->ConnectionInfo.RequestStartTime).GetAsSeconds()
887 Записывает в ds.ByteSize значение Request->ConnectionInfo.ContentLength
888 Записывает в ds.NumBytesDownloaded значение Request->ConnectionInfo.BytesReadSoFar
890 Записывает в ds.FailureReason значение Request->ConnectionInfo.StatusInfo.ErrorDetail.GetMessage()
891 Если (ParsingErrorMessage.Len())
893   Записывает в ds.FailureReason значение ParsingErrorMessage
895 Записывает в ds.bWasSuccessful значение !bHasErrored
896 Записывает в ds.URL.URL значение Request->ConnectionInfo.EffectiveURL
897 Записывает в ds.HTTPStatusCode значение Request->ConnectionInfo.StatusInfo.HTTPStatus
898 Записывает в ds.DurationDownloaded значение DurationSuccessfullyRead.GetAsSeconds()
899 Записывает в ds.DurationDelivered значение DurationSuccessfullyDelivered.GetAsSeconds()
900 Записывает в ds.TimeToFirstByte значение Request->ConnectionInfo.TimeUntilFirstByte
901 Записывает в ds.TimeToDownload значение (Request->ConnectionInfo.RequestEndTime - Request->ConnectionInfo.RequestStartTime).GetAsSeconds()
902 Записывает в ds.ByteSize значение Request->ConnectionInfo.ContentLength
903 Записывает в ds.NumBytesDownloaded значение Request->ConnectionInfo.BytesReadSoFar
904 Записывает в ds.bIsCachedResponse значение Request->ConnectionInfo.bIsCachedResponse
907 Вызывает CurrentRequest.Reset()
908 Вызывает PlayerSessionServices->GetStreamSelector()->ReportDownloadEnd(ds)
909 Вызывает Parameters.EventListener->OnFragmentClose(Request)
```

<a id="sym-447787"></a>

## Electra::FStreamReaderMPEGAudio::HandleRequest::__anon94865f8f0102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 448 · function

```
uint32 Electra::FStreamReaderMPEGAudio::HandleRequest::__anon94865f8f0102(const uint8* InData)
```

Лямбда AST · строки 448–450

```
447 Захват лямбды — []
449 Возвращает (static_cast<uint32>(InData[0]) << 24) | (static_cast<uint32>(InData[1]) << 16) | (static_cast<uint32>(InData[2]) << 8) | static_cast<uint32>(InData[3])
```

<a id="sym-447788"></a>

## Electra::FStreamReaderMPEGAudio::WorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.cpp, строка 912 · function

```
void Electra::FStreamReaderMPEGAudio::WorkerThread()
```

AST · строки 912–928

```
914 Вызывает LLM_SCOPE(ELLMTag::ElectraPlayer)
915 Цикл с условием — while(!bTerminate)
917   Вызывает WorkSignal.WaitAndReset()
918   Если (bTerminate)
920     Выходит из ближайшего цикла или switch — break;
922   Объявляет — TSharedPtrTS<FStreamSegmentRequestMPEGAudio> Request = CurrentRequest;
923   Если (Request.IsValid())
925     Вызывает HandleRequest()
```

<a id="sym-447789"></a>

## Electra::FStreamSegmentRequestMPEGAudio::~FStreamSegmentRequestMPEGAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 25 · prototype

```
Electra::FStreamSegmentRequestMPEGAudio::~FStreamSegmentRequestMPEGAudio()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-447790"></a>

## Electra::FStreamSegmentRequestMPEGAudio::SetPlaybackSequenceID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 27 · function

```
void Electra::FStreamSegmentRequestMPEGAudio::SetPlaybackSequenceID(uint32 InPlaybackSequenceID)
```

Выполняет присваивание PlaybackSequenceID из InPlaybackSequenceID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–28

```
28 Записывает в PlaybackSequenceID значение InPlaybackSequenceID
```

<a id="sym-447791"></a>

## Electra::FStreamSegmentRequestMPEGAudio::GetPlaybackSequenceID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 29 · function

```
uint32 Electra::FStreamSegmentRequestMPEGAudio::GetPlaybackSequenceID() const
```

AST · строки 29–30

```
30 Возвращает PlaybackSequenceID
```

<a id="sym-447792"></a>

## Electra::FStreamSegmentRequestMPEGAudio::SetExecutionDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 31 · function

```
void Electra::FStreamSegmentRequestMPEGAudio::SetExecutionDelay(const FTimeValue & UTCNow,const FTimeValue & ExecutionDelay)
```

AST · строки 31–32

```
32 Пустое тело функции.
```

<a id="sym-447793"></a>

## Electra::FStreamSegmentRequestMPEGAudio::GetExecuteAtUTCTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 33 · function

```
FTimeValue Electra::FStreamSegmentRequestMPEGAudio::GetExecuteAtUTCTime() const
```

Возвращает результат FTimeValue::GetInvalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–34

```
34 Возвращает FTimeValue::GetInvalid()
```

<a id="sym-447794"></a>

## Electra::FStreamSegmentRequestMPEGAudio::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 35 · function

```
EStreamType Electra::FStreamSegmentRequestMPEGAudio::GetType() const
```

AST · строки 35–36

```
36 Возвращает EStreamType::Audio
```

<a id="sym-447795"></a>

## Electra::FStreamSegmentRequestMPEGAudio::GetDependentStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 37 · function

```
void Electra::FStreamSegmentRequestMPEGAudio::GetDependentStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutDependentStreams) const
```

AST · строки 37–38

```
38 Пустое тело функции.
```

<a id="sym-447796"></a>

## Electra::FStreamSegmentRequestMPEGAudio::GetRequestedStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 39 · prototype

```
void Electra::FStreamSegmentRequestMPEGAudio::GetRequestedStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutRequestedStreams)
```

[Разбор связанной реализации](symbols-0448.md#sym-447757)

<a id="sym-447797"></a>

## Electra::FStreamSegmentRequestMPEGAudio::GetEndedStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 40 · prototype

```
void Electra::FStreamSegmentRequestMPEGAudio::GetEndedStreams(TArray<TSharedPtrTS<IStreamSegment>> & OutAlreadyEndedStreams)
```

[Разбор связанной реализации](symbols-0448.md#sym-447758)

<a id="sym-447798"></a>

## Electra::FStreamSegmentRequestMPEGAudio::GetFirstPTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 41 · function

```
FTimeValue Electra::FStreamSegmentRequestMPEGAudio::GetFirstPTS() const
```

AST · строки 41–46

```
43 Объявляет — FTimeValue First(FirstPTS);
44 Вызывает First.SetSequenceIndex(TimestampSequenceIndex)
45 Возвращает First
```

<a id="sym-447799"></a>

## Electra::FStreamSegmentRequestMPEGAudio::GetTimeRange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 47 · prototype

```
FTimeRange Electra::FStreamSegmentRequestMPEGAudio::GetTimeRange() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447759)

<a id="sym-447800"></a>

## Electra::FStreamSegmentRequestMPEGAudio::GetQualityIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 49 · function

```
int32 Electra::FStreamSegmentRequestMPEGAudio::GetQualityIndex() const
```

AST · строки 49–50

```
50 Возвращает 0
```

<a id="sym-447801"></a>

## Electra::FStreamSegmentRequestMPEGAudio::GetBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 51 · function

```
int32 Electra::FStreamSegmentRequestMPEGAudio::GetBitrate() const
```

AST · строки 51–52

```
52 Возвращает Bitrate
```

<a id="sym-447802"></a>

## Electra::FStreamSegmentRequestMPEGAudio::GetDownloadStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 53 · function

```
void Electra::FStreamSegmentRequestMPEGAudio::GetDownloadStats(Metrics::FSegmentDownloadStats & OutStats) const
```

Выполняет присваивание OutStats из DownloadStats. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–54

```
54 Записывает в OutStats значение DownloadStats
```

<a id="sym-447803"></a>

## Electra::FStreamSegmentRequestMPEGAudio::GetStartupDelay

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 55 · function

```
bool Electra::FStreamSegmentRequestMPEGAudio::GetStartupDelay(FTimeValue & OutStartTime,FTimeValue & OutTimeIntoSegment,FTimeValue & OutSegmentDuration) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–56

```
56 Возвращает false
```

<a id="sym-447804"></a>

## Electra::FStreamReaderMPEGAudio::FStreamReaderMPEGAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 103 · prototype

```
Electra::FStreamReaderMPEGAudio::FStreamReaderMPEGAudio()
```

[Разбор связанной реализации](symbols-0448.md#sym-447767)

<a id="sym-447805"></a>

## Electra::FStreamReaderMPEGAudio::~FStreamReaderMPEGAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 104 · prototype

```
Electra::FStreamReaderMPEGAudio::~FStreamReaderMPEGAudio()
```

[Разбор связанной реализации](symbols-0448.md#sym-447768)

<a id="sym-447806"></a>

## Electra::FStreamReaderMPEGAudio::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 105 · prototype

```
UEMediaError Electra::FStreamReaderMPEGAudio::Create(IPlayerSessionServices * PlayerSessionService,const CreateParam & createParam)
```

[Разбор связанной реализации](symbols-0448.md#sym-447769)

<a id="sym-447807"></a>

## Electra::FStreamReaderMPEGAudio::LoadsMultiplexedTracksSequentially

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 106 · prototype

```
bool Electra::FStreamReaderMPEGAudio::LoadsMultiplexedTracksSequentially()
```

[Разбор связанной реализации](symbols-0448.md#sym-447770)

<a id="sym-447808"></a>

## Electra::FStreamReaderMPEGAudio::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 107 · prototype

```
void Electra::FStreamReaderMPEGAudio::Close()
```

[Разбор связанной реализации](symbols-0448.md#sym-447771)

<a id="sym-447809"></a>

## Electra::FStreamReaderMPEGAudio::AddRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 108 · prototype

```
EAddResult Electra::FStreamReaderMPEGAudio::AddRequest(uint32 CurrentPlaybackSequenceID,TSharedPtrTS<IStreamSegment> Request)
```

[Разбор связанной реализации](symbols-0448.md#sym-447773)

<a id="sym-447810"></a>

## Electra::FStreamReaderMPEGAudio::CancelRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 109 · prototype

```
void Electra::FStreamReaderMPEGAudio::CancelRequest(EStreamType StreamType,bool bSilent)
```

[Разбор связанной реализации](symbols-0448.md#sym-447774)

<a id="sym-447811"></a>

## Electra::FStreamReaderMPEGAudio::CancelRequests

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 110 · prototype

```
void Electra::FStreamReaderMPEGAudio::CancelRequests()
```

[Разбор связанной реализации](symbols-0448.md#sym-447775)

<a id="sym-447812"></a>

## Electra::FStreamReaderMPEGAudio::WorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 113 · prototype

```
void Electra::FStreamReaderMPEGAudio::WorkerThread()
```

[Разбор связанной реализации](symbols-0448.md#sym-447788)

<a id="sym-447813"></a>

## Electra::FStreamReaderMPEGAudio::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 114 · prototype

```
void Electra::FStreamReaderMPEGAudio::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

[Разбор связанной реализации](symbols-0448.md#sym-447772)

<a id="sym-447814"></a>

## Electra::FStreamReaderMPEGAudio::HTTPProgressCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 115 · prototype

```
int32 Electra::FStreamReaderMPEGAudio::HTTPProgressCallback(const IElectraHttpManager::FRequest * InRequest)
```

[Разбор связанной реализации](symbols-0448.md#sym-447778)

<a id="sym-447815"></a>

## Electra::FStreamReaderMPEGAudio::HTTPCompletionCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 116 · prototype

```
void Electra::FStreamReaderMPEGAudio::HTTPCompletionCallback(const IElectraHttpManager::FRequest * InRequest)
```

[Разбор связанной реализации](symbols-0448.md#sym-447779)

<a id="sym-447816"></a>

## Electra::FStreamReaderMPEGAudio::HandleRequest

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 117 · prototype

```
void Electra::FStreamReaderMPEGAudio::HandleRequest()
```

[Разбор связанной реализации](symbols-0448.md#sym-447786)

<a id="sym-447817"></a>

## Electra::FStreamReaderMPEGAudio::HasBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 119 · prototype

```
bool Electra::FStreamReaderMPEGAudio::HasBeenAborted() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447776)

<a id="sym-447818"></a>

## Electra::FStreamReaderMPEGAudio::HasErrored

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Player/mpegaudio/StreamReaderMPEGAudio.h, строка 120 · prototype

```
bool Electra::FStreamReaderMPEGAudio::HasErrored() const
```

[Разбор связанной реализации](symbols-0448.md#sym-447777)

<a id="sym-447819"></a>

## Electra::IMediaRenderClock::~IMediaRenderClock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerClock.h, строка 13 · prototype

```
Electra::IMediaRenderClock::~IMediaRenderClock()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-447820"></a>

## Electra::IMediaRenderClock::SetCurrentTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerClock.h, строка 30 · prototype

```
void Electra::IMediaRenderClock::SetCurrentTime(ERendererType ForRenderer,const FTimeValue & CurrentRenderTime)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-447821"></a>

## Electra::IMediaRenderClock::GetInterpolatedRenderTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerClock.h, строка 41 · prototype

```
FTimeValue Electra::IMediaRenderClock::GetInterpolatedRenderTime(ERendererType FromRenderer)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-447822"></a>

## Electra::Facility::GetName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerFacility.h, строка 58 · function

```
const TCHAR * Electra::Facility::GetName(EFacility InFacility)
```

AST · строки 58–144

```
60 Выбор ветви — switch (InFacility)
62   Ветка EFacility::LastEntry
63     Возвращает TEXT("???")
64   Ветка EFacility::Unknown
65     Возвращает TEXT("Unknown")
66   Ветка EFacility::Utility
67     Возвращает TEXT("Utility")
68   Ветка EFacility::Player
69     Возвращает TEXT("Player")
70   Ветка EFacility::ABR
71     Возвращает TEXT("ABR")
72   Ветка EFacility::HTTPReader
73     Возвращает TEXT("HTTP reader")
74   Ветка EFacility::BufferedDataReader
75     Возвращает TEXT("Buffered data reader")
76   Ветка EFacility::HLSPlaylistHandler
77     Возвращает TEXT("HLS playlist handler")
78   Ветка EFacility::HLSParser
79     Возвращает TEXT("HLS parser")
80   Ветка EFacility::HLSPlaylistBuilder
81     Возвращает TEXT("HLS playlist builder")
82   Ветка EFacility::MP4Parser
83     Возвращает TEXT("MP4 parser")
84   Ветка EFacility::VideoRenderer
85     Возвращает TEXT("Video renderer")
86   Ветка EFacility::AudioRenderer
87     Возвращает TEXT("Audio renderer")
88   Ветка EFacility::SubtitleRenderer
89     Возвращает TEXT("Subtitle renderer")
90   Ветка EFacility::MP4PlaylistReader
91     Возвращает TEXT("MP4 playlist reader")
92   Ветка EFacility::MP4Playlist
93     Возвращает TEXT("MP4 playlist")
94   Ветка EFacility::MP4StreamReader
95     Возвращает TEXT("MP4 reader")
96   Ветка EFacility::ISOBMFFPlaylistReader
97     Возвращает TEXT("ISOBMFF playlist reader")
98   Ветка EFacility::ISOBMFFPlaylist
99     Возвращает TEXT("ISOBMFF playlist")
100   Ветка EFacility::ISOBMFFStreamReader
101     Возвращает TEXT("ISOBMFF reader")
102   Ветка EFacility::LicenseKey
103     Возвращает TEXT("License key")
104   Ветка EFacility::DASHMPDReader
105     Возвращает TEXT("DASH MPD reader")
106   Ветка EFacility::DASHMPDParser
107     Возвращает TEXT("DASH MPD parser")
108   Ветка EFacility::DASHMPDBuilder
109     Возвращает TEXT("DASH MPD builder")
110   Ветка EFacility::DASHManifest
111     Возвращает TEXT("DASH manifest")
112   Ветка EFacility::DASHStreamReader
113     Возвращает TEXT("DASH stream reader")
114   Ветка EFacility::MPEGAudioPlaylistReader
115     Возвращает TEXT("MPEG audio playlist reader")
116   Ветка EFacility::MPEGAudioPlaylist
117     Возвращает TEXT("MPEG audio playlist")
118   Ветка EFacility::MPEGAudioStreamReader
119     Возвращает TEXT("MPEG audio stream reader")
120   Ветка EFacility::EntityCache
121     Возвращает TEXT("Entity cache")
122   Ветка EFacility::DRM
123     Возвращает TEXT("DRM")
124   Ветка EFacility::SubtitleDecoder
125     Возвращает TEXT("Subtitle decoder")
126   Ветка EFacility::AudioDecoder
127     Возвращает TEXT("Audio decoder")
128   Ветка EFacility::VideoDecoder
129     Возвращает TEXT("Video decoder")
130   Ветка EFacility::MKVPlaylistReader
131     Возвращает TEXT("MKV playlist reader")
132   Ветка EFacility::MKVPlaylist
133     Возвращает TEXT("MKV playlist")
134   Ветка EFacility::MKVStreamReader
135     Возвращает TEXT("MKV reader")
136   Ветка EFacility::MKVParser
137     Возвращает TEXT("MKV parser")
138   Ветка EFacility::MPEGTSParser
139     Возвращает TEXT("MPEG TS parser")
140   Ветка EFacility::CommonSegmentReader
141     Возвращает TEXT("Common stream reader")
143 Возвращает TEXT("???")
```

<a id="sym-447823"></a>

## Electra::Platform::GetPlatformID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerPlatform.h, строка 12 · prototype

```
FString Electra::Platform::GetPlatformID()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0443.md#sym-442906) · [вариант 2](symbols-0443.md#sym-442908) · [вариант 3](symbols-0443.md#sym-442910) · [вариант 4](symbols-0443.md#sym-442912)

<a id="sym-447824"></a>

## Electra::UpdateSuspendFromPlatformList

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 59 · function

```
void Electra::UpdateSuspendFromPlatformList(bool & bOut,int32 & OutModeMask,const FString & InPlatformList,int32 InCurrentMask)
```

AST · строки 59–113

```
61 Операция — using KV = TPair<FString, int32>;
62 Объявляет — auto SplitKV = [](const FString& InKV, int32 InDefaultV) -> KV { int32 EqPos = INDEX_NONE; if (InKV.FindChar(TCHAR('='), EqPos)) { FString K = InKV.Left(EqPos); FString V = InKV.Mid(EqPos+1); int32 VV = InDefaultV; LexFromString(VV, V); if (VV < 0 || VV > 3) { VV = InDefaultV; } return KV(K, VV); } return KV(InKV, InDefaultV); };
79 Записывает в bOut значение false
80 Объявляет — auto AllPlInfs = FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos();
81 Объявляет — TArray<FString> PlatformIDs;
82 Вызывает InPlatformList.ParseIntoArray(PlatformIDs, TEXT(","), true)
83 Перебор — for(auto pfId : PlatformIDs)
85   Объявляет — const KV platKV = SplitKV(pfId, InCurrentMask);
87   Объявляет — FGuid guid;
88   Если (FGuid::Parse(platKV.Key, guid))
90     Перебор — for(auto& plInf : AllPlInfs)
92       Если (plInf.Value.GlobalIdentifier == guid && Global::ThisPlatformName.Equals(plInf.Value.IniPlatformName.ToString(), ESearchCase::IgnoreCase))
94         Записывает в bOut значение true
95         Записывает в OutModeMask значение platKV.Value
96         Завершает вызов без значения
100   Иначе
100     Если (Global::ThisPlatformName.Equals(platKV.Key, ESearchCase::IgnoreCase))
102       Записывает в bOut значение true
103       Записывает в OutModeMask значение platKV.Value
104       Завершает вызов без значения
106     Иначе
106       Если (platKV.Key.Equals(TEXT("*")))
108         Записывает в bOut значение true
109         Записывает в OutModeMask значение platKV.Value
110         Завершает вызов без значения
```

<a id="sym-447825"></a>

## Electra::UpdateSuspendFromPlatformList::__anondff98fb10102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 63 · function

```
KV Electra::UpdateSuspendFromPlatformList::__anondff98fb10102(const FString& InKV, int32 InDefaultV)
```

Лямбда AST · строки 63–78

```
62 Захват лямбды — []
64 Объявляет — int32 EqPos = INDEX_NONE;
65 Если (InKV.FindChar(TCHAR('='), EqPos))
67   Объявляет — FString K = InKV.Left(EqPos);
68   Объявляет — FString V = InKV.Mid(EqPos+1);
69   Объявляет — int32 VV = InDefaultV;
70   Вызывает LexFromString(VV, V)
71   Если (VV < 0 || VV > 3)
73     Записывает в VV значение InDefaultV
75   Возвращает KV(K, VV)
77 Возвращает KV(InKV, InDefaultV)
```

<a id="sym-447826"></a>

## Electra::UpdatePlatformSuspendFromCVar

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 130 · function

```
void Electra::UpdatePlatformSuspendFromCVar(IConsoleVariable * Var)
```

AST · строки 130–133

```
132 Вызывает UpdateSuspendFromPlatformList(Global::bPlatformDecodersMustSuspendFromCVar, Global::NotifyOnMask, Var->GetString(), Global::NotifyOnMask)
```

<a id="sym-447827"></a>

## Electra::HandleApplicationWillTerminate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 136 · function

```
void Electra::HandleApplicationWillTerminate()
```

AST · строки 136–150

```
138 Вызывает ApplicationHandlerLock.Lock()
139 Объявляет — TArray<TWeakPtrTS<FApplicationTerminationHandler>> CurrentHandlers(ApplicationTerminationHandlers);
140 Записывает в bAppIsTerminating значение true
141 Вызывает ApplicationHandlerLock.Unlock()
142 Перебор — for(auto &Handler : CurrentHandlers)
144   Объявляет — TSharedPtrTS<FApplicationTerminationHandler> Hdlr = Handler.Pin();
145   Если (Hdlr.IsValid())
147     Вызывает Hdlr->Terminate()
```

<a id="sym-447828"></a>

## Electra::HandleApplicationWillEnterBackground

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 152 · function

```
void Electra::HandleApplicationWillEnterBackground()
```

AST · строки 152–169

```
154 Вызывает ApplicationHandlerLock.Lock()
155 Объявляет — TArray<TPair<TWeakPtrTS<FFGBGNotificationHandlers>, int32>> CurrentHandlers(ApplicationBGFGHandlers);
156 Записывает в bIsInBackground значение true
157 Вызывает ApplicationHandlerLock.Unlock()
158 Перебор — for(auto &Handler : CurrentHandlers)
160   Если ((Handler.Value & Global::ESuspendOn::Background) != 0)
162     Объявляет — TSharedPtrTS<FFGBGNotificationHandlers> Hdlr = Handler.Key.Pin();
163     Если (Hdlr.IsValid())
165       Вызывает Hdlr->WillEnterBackground()
```

<a id="sym-447829"></a>

## Electra::HandleApplicationHasEnteredForeground

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 171 · function

```
void Electra::HandleApplicationHasEnteredForeground()
```

AST · строки 171–188

```
173 Вызывает ApplicationHandlerLock.Lock()
174 Объявляет — TArray<TPair<TWeakPtrTS<FFGBGNotificationHandlers>, int32>> CurrentHandlers(ApplicationBGFGHandlers);
175 Записывает в bIsInBackground значение false
176 Вызывает ApplicationHandlerLock.Unlock()
177 Перебор — for(auto &Handler : CurrentHandlers)
179   Если ((Handler.Value & Global::ESuspendOn::Background) != 0)
181     Объявляет — TSharedPtrTS<FFGBGNotificationHandlers> Hdlr = Handler.Key.Pin();
182     Если (Hdlr.IsValid())
184       Вызывает Hdlr->HasEnteredForeground()
```

<a id="sym-447830"></a>

## Electra::HandleApplicationWillDeactivate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 190 · function

```
void Electra::HandleApplicationWillDeactivate()
```

AST · строки 190–207

```
192 Вызывает ApplicationHandlerLock.Lock()
193 Объявляет — TArray<TPair<TWeakPtrTS<FFGBGNotificationHandlers>, int32>> CurrentHandlers(ApplicationBGFGHandlers);
194 Записывает в bIsDeactivated значение true
195 Вызывает ApplicationHandlerLock.Unlock()
196 Перебор — for(auto &Handler : CurrentHandlers)
198   Если ((Handler.Value & Global::ESuspendOn::Deactivate) != 0)
200     Объявляет — TSharedPtrTS<FFGBGNotificationHandlers> Hdlr = Handler.Key.Pin();
201     Если (Hdlr.IsValid())
203       Вызывает Hdlr->WillEnterBackground()
```

<a id="sym-447831"></a>

## Electra::HandleApplicationHasReactivated

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 209 · function

```
void Electra::HandleApplicationHasReactivated()
```

AST · строки 209–226

```
211 Вызывает ApplicationHandlerLock.Lock()
212 Объявляет — TArray<TPair<TWeakPtrTS<FFGBGNotificationHandlers>, int32>> CurrentHandlers(ApplicationBGFGHandlers);
213 Записывает в bIsDeactivated значение false
214 Вызывает ApplicationHandlerLock.Unlock()
215 Перебор — for(auto &Handler : CurrentHandlers)
217   Если ((Handler.Value & Global::ESuspendOn::Deactivate) != 0)
219     Объявляет — TSharedPtrTS<FFGBGNotificationHandlers> Hdlr = Handler.Key.Pin();
220     Если (Hdlr.IsValid())
222       Вызывает Hdlr->HasEnteredForeground()
```

<a id="sym-447832"></a>

## Electra::Startup

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 237 · function

```
bool Electra::Startup(const Configuration & InConfiguration)
```

AST · строки 237–296

```
239 Записывает в Global::ThisPlatformName значение FPlatformProperties::IniPlatformName()
243 Вызывает FModuleManager::Get().LoadModule(TEXT("ElectraBase"))
244 Вызывает FModuleManager::Get().LoadModule(TEXT("ElectraSamples"))
245 Вызывает FModuleManager::Get().LoadModule(TEXT("ElectraCodecFactory"))
246 Вызывает FModuleManager::Get().LoadModule(TEXT("ElectraHTTPStream"))
247 Вызывает FModuleManager::Get().LoadModule(TEXT("ElectraSubtitles"))
248 Вызывает FModuleManager::Get().LoadModule(TEXT("ElectraCDM"))
250 Записывает в EnabledAnalyticsEvents значение InConfiguration.EnabledAnalyticsEvents
253 Вызывает Platform::GetPlatformID()
257 Объявляет — FString BgSuspendPlatformsFromIni;
258 Если (GConfig->GetString(TEXT("ElectraPlayer"), TEXT("BackgroundSuspendedPlatforms"), BgSuspendPlatformsFromIni, GEngineIni))
260   Вызывает UpdateSuspendFromPlatformList(Global::bPlatformDecodersMustSuspendFromINI, Global::NotifyOnMask, BgSuspendPlatformsFromIni, Global::NotifyOnMask)
262 Вызывает CVarElectraPlayerBackgroundSuspendedPlatformsStr.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&UpdatePlatformSuspendFromCVar))
263 Вызывает UpdatePlatformSuspendFromCVar(CVarElectraPlayerBackgroundSuspendedPlatformsStr.AsVariable())
265 Если (!ApplicationTerminatingDelegate.IsValid())
267   Записывает в ApplicationTerminatingDelegate значение FCoreDelegates::GetApplicationWillTerminateDelegate().AddStatic(&HandleApplicationWillTerminate)
269 Если (!ApplicationSuspendedDelegate.IsValid())
271   Записывает в ApplicationSuspendedDelegate значение FCoreDelegates::ApplicationWillEnterBackgroundDelegate.AddStatic(&HandleApplicationWillEnterBackground)
273 Если (!ApplicationDeactivatedDelegate.IsValid())
275   Записывает в ApplicationDeactivatedDelegate значение FCoreDelegates::ApplicationWillDeactivateDelegate.AddStatic(&HandleApplicationWillDeactivate)
277 Если (!ApplicationResumeDelegate.IsValid())
279   Записывает в ApplicationResumeDelegate значение FCoreDelegates::ApplicationHasEnteredForegroundDelegate.AddStatic(&HandleApplicationHasEnteredForeground)
281 Если (!ApplicationReactivatedDelegate.IsValid())
283   Записывает в ApplicationReactivatedDelegate значение FCoreDelegates::ApplicationHasReactivatedDelegate.AddStatic(&HandleApplicationHasReactivated)
287 Ветка препроцессора — #if ELECTRA_PRECREATE_HTTP_MANAGER
288   Записывает в HttpManager значение IElectraHttpManager::Create()
289   Если (!HttpManager.IsValid())
291     Возвращает false
295 Возвращает true
```

<a id="sym-447833"></a>

## Electra::Shutdown

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 303 · function

```
void Electra::Shutdown(void)
```

AST · строки 303–333

```
305 Ветка препроцессора — #if ELECTRA_PRECREATE_HTTP_MANAGER
306   Вызывает HttpManager.Reset()
309 Если (ApplicationSuspendedDelegate.IsValid())
311   Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.Remove(ApplicationSuspendedDelegate)
312   Вызывает ApplicationSuspendedDelegate.Reset()
314 Если (ApplicationDeactivatedDelegate.IsValid())
316   Вызывает FCoreDelegates::ApplicationWillDeactivateDelegate.Remove(ApplicationDeactivatedDelegate)
317   Вызывает ApplicationDeactivatedDelegate.Reset()
319 Если (ApplicationResumeDelegate.IsValid())
321   Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.Remove(ApplicationResumeDelegate)
322   Вызывает ApplicationResumeDelegate.Reset()
324 Если (ApplicationReactivatedDelegate.IsValid())
326   Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.Remove(ApplicationReactivatedDelegate)
327   Вызывает ApplicationReactivatedDelegate.Reset()
329 Если (ApplicationTerminatingDelegate.IsValid())
331   Вызывает FCoreDelegates::GetApplicationWillTerminateDelegate().Remove(ApplicationTerminatingDelegate)
```

<a id="sym-447834"></a>

## Electra::AddTerminationNotificationHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 336 · function

```
void Electra::AddTerminationNotificationHandler(TSharedPtrTS<FApplicationTerminationHandler> InHandler)
```

AST · строки 336–340

```
338 Объявляет — FScopeLock lock(&ApplicationHandlerLock);
339 Вызывает ApplicationTerminationHandlers.Add(InHandler)
```

<a id="sym-447835"></a>

## Electra::RemoveTerminationNotificationHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 342 · function

```
void Electra::RemoveTerminationNotificationHandler(TSharedPtrTS<FApplicationTerminationHandler> InHandler)
```

AST · строки 342–346

```
344 Объявляет — FScopeLock lock(&ApplicationHandlerLock);
345 Вызывает ApplicationTerminationHandlers.Remove(InHandler)
```

<a id="sym-447836"></a>

## Electra::AddBGFGNotificationHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 348 · function

```
bool Electra::AddBGFGNotificationHandler(TSharedPtrTS<FFGBGNotificationHandlers> InHandlers)
```

AST · строки 348–354

```
350 Объявляет — FScopeLock lock(&ApplicationHandlerLock);
351 Вызывает ApplicationBGFGHandlers.Add(TPair<TWeakPtrTS<FFGBGNotificationHandlers>, int32>(InHandlers, Global::NotifyOnMask))
352 Возвращает (bIsInBackground && ((Global::NotifyOnMask & Global::ESuspendOn::Background) != 0)) || (bIsDeactivated && ((Global::NotifyOnMask & Global::ESuspendOn::Deactivate) != 0))
```

<a id="sym-447837"></a>

## Electra::RemoveBGFGNotificationHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 356 · function

```
void Electra::RemoveBGFGNotificationHandler(TSharedPtrTS<FFGBGNotificationHandlers> InHandlers)
```

AST · строки 356–367

```
358 Объявляет — FScopeLock lock(&ApplicationHandlerLock);
359 Цикл — for(int32 i=0; i<ApplicationBGFGHandlers.Num(); ++i)
361   Если (ApplicationBGFGHandlers[i].Key == InHandlers)
363     Вызывает ApplicationBGFGHandlers.RemoveAt(i)
364     Операция — --i
```

<a id="sym-447838"></a>

## Electra::IsAnalyticsEventEnabled

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 376 · function

```
bool Electra::IsAnalyticsEventEnabled(const FString & AnalyticsEventName)
```

AST · строки 376–380

```
378 Объявляет — const bool* bEventEnabled = EnabledAnalyticsEvents.Find(AnalyticsEventName);
379 Возвращает bEventEnabled && *bEventEnabled
```

<a id="sym-447839"></a>

## Electra::MustSuspendDecodersInBackground

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 389 · function

```
bool Electra::MustSuspendDecodersInBackground(bool bInDecoderPreference)
```

AST · строки 389–394

```
392 Возвращает CVarElectraPlayerBackgroundNotSuspended.GetValueOnAnyThread() ? false : (bInDecoderPreference || Global::bPlatformDecodersMustSuspendFromINI || Global::bPlatformDecodersMustSuspendFromCVar || CVarElectraPlayerBackgroundSuspended.GetValueOnAnyThread())
```

<a id="sym-447840"></a>

## Electra::PendingTaskCounter::PendingTaskCounter

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 400 · function

```
Electra::PendingTaskCounter::PendingTaskCounter()
```

AST · строки 400–405

```
400 Инициализирует — : AllDoneSignal(nullptr), NumPendingTasks(0)
401 Пустое тело функции.
```

<a id="sym-447841"></a>

## Electra::PendingTaskCounter::~PendingTaskCounter

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 407 · function

```
Electra::PendingTaskCounter::~PendingTaskCounter()
```

AST · строки 407–409

```
408 Пустое тело функции.
```

<a id="sym-447842"></a>

## Electra::PendingTaskCounter::AddTask

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 412 · function

```
void Electra::PendingTaskCounter::AddTask()
```

AST · строки 412–419

```
414 Вызывает Init()
415 Если (FMediaInterlockedIncrement(NumPendingTasks) == 0)
417   Вызывает AllDoneSignal->Reset()
```

<a id="sym-447843"></a>

## Electra::PendingTaskCounter::RemoveTask

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 422 · function

```
bool Electra::PendingTaskCounter::RemoveTask()
```

AST · строки 422–434

```
424 Вызывает Init()
425 Если (FMediaInterlockedDecrement(NumPendingTasks) == 1)
427   Вызывает AllDoneSignal->Signal()
428   Возвращает true
430 Иначе
432   Возвращает false
```

<a id="sym-447844"></a>

## Electra::PendingTaskCounter::WaitAllFinished

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 437 · function

```
bool Electra::PendingTaskCounter::WaitAllFinished(int32 TimeoutMs)
```

AST · строки 437–446

```
439 Вызывает Init()
440 Если (TimeoutMs <= 0)
442   Вызывает AllDoneSignal->Wait()
443   Возвращает true
445 Возвращает AllDoneSignal->WaitTimeout(TimeoutMs * 1000)
```

<a id="sym-447845"></a>

## Electra::PendingTaskCounter::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 448 · function

```
void Electra::PendingTaskCounter::Reset()
```

AST · строки 448–452

```
450 Операция — delete AllDoneSignal
451 Записывает в AllDoneSignal значение nullptr
```

<a id="sym-447846"></a>

## Electra::PendingTaskCounter::Init

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 455 · function

```
void Electra::PendingTaskCounter::Init()
```

AST · строки 455–469

```
458 Если (!AllDoneSignal)
460   Объявляет — FMediaEvent* NewSignal = new FMediaEvent();
461   Если (FMediaInterlockedCompareExchangePointer((void* volatile&)AllDoneSignal, (void*)NewSignal, (void*)nullptr) != nullptr)
463     Операция — delete NewSignal
467   Вызывает AllDoneSignal->Signal()
```

<a id="sym-447847"></a>

## Electra::WaitForAllPlayersToHaveTerminated

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 481 · function

```
bool Electra::WaitForAllPlayersToHaveTerminated()
```

AST · строки 481–490

```
483 Объявляет — bool bOk = NumActivePlayers.WaitAllFinished(1000);
484 Если (bOk)
487   Вызывает NumActivePlayers.Reset()
489 Возвращает bOk
```

<a id="sym-447848"></a>

## Electra::AddActivePlayerInstance

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 492 · function

```
void Electra::AddActivePlayerInstance()
```

Передаёт управление NumActivePlayers.AddTask без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 492–495

```
494 Вызывает NumActivePlayers.AddTask()
```

<a id="sym-447849"></a>

## Electra::RemoveActivePlayerInstance

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.cpp, строка 497 · function

```
void Electra::RemoveActivePlayerInstance()
```

Передаёт управление NumActivePlayers.RemoveTask без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 497–500

```
499 Вызывает NumActivePlayers.RemoveTask()
```

<a id="sym-447850"></a>

## Electra::Startup

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.h, строка 16 · prototype

```
bool Electra::Startup(const Configuration & Configuration)
```

[Разбор связанной реализации](symbols-0448.md#sym-447832)

Комментарий исходника

```
! Initializes core service functionality. Memory hooks must have been registered before calling this function.
```

<a id="sym-447851"></a>

## Electra::Shutdown

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.h, строка 19 · prototype

```
void Electra::Shutdown()
```

Комментарий исходника

```
! Shuts down core services.
```

<a id="sym-447852"></a>

## Electra::WaitForAllPlayersToHaveTerminated

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.h, строка 22 · prototype

```
bool Electra::WaitForAllPlayersToHaveTerminated()
```

[Разбор связанной реализации](symbols-0448.md#sym-447847)

Комментарий исходника

```
! Waits until all player instances have terminated, which may happen asynchronously.
```

<a id="sym-447853"></a>

## Electra::AddActivePlayerInstance

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.h, строка 25 · prototype

```
void Electra::AddActivePlayerInstance()
```

[Разбор связанной реализации](symbols-0448.md#sym-447848)

<a id="sym-447854"></a>

## Electra::RemoveActivePlayerInstance

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.h, строка 26 · prototype

```
void Electra::RemoveActivePlayerInstance()
```

[Разбор связанной реализации](symbols-0448.md#sym-447849)

<a id="sym-447855"></a>

## Electra::IsAnalyticsEventEnabled

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.h, строка 29 · prototype

```
bool Electra::IsAnalyticsEventEnabled(const FString & AnalyticsEventName)
```

[Разбор связанной реализации](symbols-0448.md#sym-447838)

Комментарий исходника

```
! Check if an analytics event is enabled
```

<a id="sym-447856"></a>

## Electra::MustSuspendDecodersInBackground

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.h, строка 33 · prototype

```
bool Electra::MustSuspendDecodersInBackground(bool bInDecoderPreference)
```

[Разбор связанной реализации](symbols-0448.md#sym-447839)

Комментарий исходника

```
! Returns if all decoders must be suspended when the application goes into background mode,
! either because of platform requirements or because of ini settings.
```

<a id="sym-447857"></a>

## Electra::AddTerminationNotificationHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.h, строка 40 · prototype

```
void Electra::AddTerminationNotificationHandler(TSharedPtrTS<FApplicationTerminationHandler> InHandler)
```

[Разбор связанной реализации](symbols-0448.md#sym-447834)

<a id="sym-447858"></a>

## Electra::RemoveTerminationNotificationHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.h, строка 41 · prototype

```
void Electra::RemoveTerminationNotificationHandler(TSharedPtrTS<FApplicationTerminationHandler> InHandler)
```

[Разбор связанной реализации](symbols-0448.md#sym-447835)

<a id="sym-447859"></a>

## Electra::AddBGFGNotificationHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.h, строка 49 · prototype

```
bool Electra::AddBGFGNotificationHandler(TSharedPtrTS<FFGBGNotificationHandlers> InHandlers)
```

[Разбор связанной реализации](symbols-0448.md#sym-447836)

<a id="sym-447860"></a>

## Electra::RemoveBGFGNotificationHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/PlayerRuntimeGlobal.h, строка 50 · prototype

```
void Electra::RemoveBGFGNotificationHandler(TSharedPtrTS<FFGBGNotificationHandlers> InHandlers)
```

[Разбор связанной реализации](symbols-0448.md#sym-447837)

<a id="sym-447861"></a>

## Electra::FMultiTrackAccessUnitBuffer::FMultiTrackAccessUnitBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 7 · function

```
Electra::FMultiTrackAccessUnitBuffer::FMultiTrackAccessUnitBuffer(EStreamType InForType)
```

AST · строки 7–19

```
9 Записывает в Type значение InForType
10 Записывает в EmptyBuffer значение CreateNewBuffer()
11 Вызывает LastPoppedDTS.SetToInvalid()
12 Вызывает LastPoppedPTS.SetToInvalid()
13 Вызывает PlayableDurationPushedSinceEOT.SetToZero()
14 Записывает в bEndOfData значение false
15 Записывает в bEndOfTrack значение false
16 Записывает в bLastPushWasBlocked значение false
17 Записывает в bIsParallelTrackMode значение false
18 Записывает в bPopAsDummyUntilSyncFrame значение true
```

<a id="sym-447862"></a>

## Electra::FMultiTrackAccessUnitBuffer::CreateNewBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 21 · function

```
TSharedPtrTS<FAccessUnitBuffer> Electra::FMultiTrackAccessUnitBuffer::CreateNewBuffer()
```

AST · строки 21–25

```
23 Объявляет — TSharedPtrTS<FAccessUnitBuffer> NewBuffer = MakeSharedTS<FAccessUnitBuffer>();
24 Возвращает NewBuffer
```

<a id="sym-447863"></a>

## Electra::FMultiTrackAccessUnitBuffer::~FMultiTrackAccessUnitBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 27 · function

```
Electra::FMultiTrackAccessUnitBuffer::~FMultiTrackAccessUnitBuffer()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Clear()
```

<a id="sym-447864"></a>

## Electra::FMultiTrackAccessUnitBuffer::SetParallelTrackMode

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 32 · function

```
void Electra::FMultiTrackAccessUnitBuffer::SetParallelTrackMode()
```

Выполняет присваивание bIsParallelTrackMode из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в bIsParallelTrackMode значение true
```

<a id="sym-447865"></a>

## Electra::FMultiTrackAccessUnitBuffer::FindOrCreateBufferFor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 38 · function

```
TSharedPtrTS<FAccessUnitBuffer> Electra::FMultiTrackAccessUnitBuffer::FindOrCreateBufferFor(TSharedPtrTS<const FBufferSourceInfo> & OutBufferSourceInfo,const TSharedPtrTS<const FBufferSourceInfo> & InBufferInfo,bool bCreateIfNotExist)
```

AST · строки 38–69

```
41 Цикл — for(int32 i=0; i<BufferList.Num(); ++i)
43   Если (BufferList[i].Info->PlaybackSequenceID == InBufferInfo->PlaybackSequenceID)
45     Если (bIsParallelTrackMode)
47       Если (BufferList[i].Info->HardIndex == InBufferInfo->HardIndex)
49         Записывает в OutBufferSourceInfo значение BufferList[i].Info
50         Возвращает BufferList[i].Buffer
53     Иначе
55       Записывает в OutBufferSourceInfo значение BufferList[i].Info
56       Возвращает BufferList[i].Buffer
60 Объявляет — TSharedPtrTS<FAccessUnitBuffer> Buffer;
61 Если (bCreateIfNotExist)
63   Объявляет — FBufferByInfoType bit;
64   Записывает в OutBufferSourceInfo значение bit.Info = InBufferInfo
65   Записывает в Buffer значение bit.Buffer = CreateNewBuffer()
66   Вызывает BufferList.Emplace(MoveTemp(bit))
68 Возвращает Buffer
```

<a id="sym-447866"></a>

## Electra::FMultiTrackAccessUnitBuffer::Push

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 71 · function

```
bool Electra::FMultiTrackAccessUnitBuffer::Push(FAccessUnit * & AU,const FAccessUnitBuffer::FConfiguration * BufferConfiguration,const FAccessUnitBuffer::FExternalBufferInfo * InCurrentTotalBufferUtilization)
```

AST · строки 71–111

```
73 Вызывает check(AU->BufferSourceInfo.IsValid())
75 Вызывает AccessLock.Lock()
77 Объявляет — TSharedPtrTS<const FBufferSourceInfo> BufferSourceInfo;
78 Объявляет — TSharedPtrTS<FAccessUnitBuffer> Buffer = FindOrCreateBufferFor(BufferSourceInfo, AU->BufferSourceInfo, true);
80 Вызывает ActivateInitialBuffer()
84 Записывает в bEndOfData значение false
89 Если (bEndOfTrack)
91   Записывает в bEndOfTrack значение false
92   Вызывает PlayableDurationPushedSinceEOT.SetToZero()
94 Вызывает check(AU->EarliestPTS.IsValid())
95 Вызывает check(AU->LatestPTS.IsValid())
96 Объявляет — const bool bIsPlayableAU = AU->PTS >= AU->EarliestPTS && (AU->PTS + AU->Duration) < AU->LatestPTS;
97 Если (bIsPlayableAU)
99   Обновляет PlayableDurationPushedSinceEOT операцией += с AU->Duration
102 Вызывает AccessLock.Unlock()
104 Если (!Buffer.IsValid())
106   Возвращает false
108 Объявляет — bool bWasPushed = Buffer->Push(AU, BufferConfiguration, InCurrentTotalBufferUtilization);
109 Записывает в bLastPushWasBlocked значение Buffer->WasLastPushBlocked()
110 Возвращает bWasPushed
```

<a id="sym-447867"></a>

## Electra::FMultiTrackAccessUnitBuffer::PushEndOfDataFor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 113 · function

```
void Electra::FMultiTrackAccessUnitBuffer::PushEndOfDataFor(TSharedPtrTS<const FBufferSourceInfo> InStreamSourceInfo)
```

AST · строки 113–124

```
115 Вызывает AccessLock.Lock()
116 Объявляет — TSharedPtrTS<const FBufferSourceInfo> BufferSourceInfo;
117 Объявляет — TSharedPtrTS<FAccessUnitBuffer> Buffer = FindOrCreateBufferFor(BufferSourceInfo, InStreamSourceInfo, true);
118 Вызывает ActivateInitialBuffer()
119 Вызывает AccessLock.Unlock()
120 Если (Buffer.IsValid())
122   Вызывает Buffer->PushEndOfData()
```

<a id="sym-447868"></a>

## Electra::FMultiTrackAccessUnitBuffer::PushEndOfDataAll

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 126 · function

```
void Electra::FMultiTrackAccessUnitBuffer::PushEndOfDataAll()
```

AST · строки 126–135

```
128 Объявляет — FScopeLock lock(&AccessLock);
129 Записывает в bEndOfData значение true
131 Перебор — for(auto& It : BufferList)
133   Вызывает It.Buffer->PushEndOfData()
```

<a id="sym-447869"></a>

## Electra::FMultiTrackAccessUnitBuffer::SetEndOfTrackFor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 137 · function

```
void Electra::FMultiTrackAccessUnitBuffer::SetEndOfTrackFor(TSharedPtrTS<const FBufferSourceInfo> InStreamSourceInfo)
```

AST · строки 137–148

```
139 Вызывает AccessLock.Lock()
140 Объявляет — TSharedPtrTS<const FBufferSourceInfo> BufferSourceInfo;
141 Объявляет — TSharedPtrTS<FAccessUnitBuffer> Buffer = FindOrCreateBufferFor(BufferSourceInfo, InStreamSourceInfo, true);
142 Вызывает ActivateInitialBuffer()
143 Вызывает AccessLock.Unlock()
144 Если (Buffer.IsValid())
146   Вызывает Buffer->SetEndOfTrack()
```

<a id="sym-447870"></a>

## Electra::FMultiTrackAccessUnitBuffer::SetEndOfTrackAll

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 150 · function

```
void Electra::FMultiTrackAccessUnitBuffer::SetEndOfTrackAll()
```

AST · строки 150–159

```
152 Объявляет — FScopeLock lock(&AccessLock);
153 Записывает в bEndOfTrack значение true
155 Перебор — for(auto& It : BufferList)
157   Вызывает It.Buffer->SetEndOfTrack()
```

<a id="sym-447871"></a>

## Electra::FMultiTrackAccessUnitBuffer::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 161 · function

```
void Electra::FMultiTrackAccessUnitBuffer::Clear()
```

AST · строки 161–175

```
163 Вызывает BufferList.Empty()
164 Вызывает PendingBufferSwitch.Reset()
165 Вызывает ActiveBuffer.Reset()
166 Вызывает ActiveOutputBufferInfo.Reset()
167 Вызывает LastPoppedBufferInfo.Reset()
168 Вызывает LastPoppedDTS.SetToInvalid()
169 Вызывает LastPoppedPTS.SetToInvalid()
170 Вызывает PlayableDurationPushedSinceEOT.SetToZero()
171 Записывает в bEndOfData значение false
172 Записывает в bEndOfTrack значение false
173 Записывает в bLastPushWasBlocked значение false
174 Записывает в bPopAsDummyUntilSyncFrame значение true
```

<a id="sym-447872"></a>

## Electra::FMultiTrackAccessUnitBuffer::Flush

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 177 · function

```
void Electra::FMultiTrackAccessUnitBuffer::Flush()
```

AST · строки 177–181

```
179 Объявляет — FScopeLock lock(&AccessLock);
180 Вызывает Clear()
```

<a id="sym-447873"></a>

## Electra::FMultiTrackAccessUnitBuffer::SelectTrackWhenAvailable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 183 · function

```
void Electra::FMultiTrackAccessUnitBuffer::SelectTrackWhenAvailable(uint32 PlaybackSequenceID,TSharedPtrTS<FBufferSourceInfo> InBufferSourceInfo)
```

AST · строки 183–195

```
185 Объявляет — FScopeLock lock(&AccessLock);
186 Если (InBufferSourceInfo.IsValid())
188   Записывает в PendingBufferSwitch.BufferInfo значение MakeSharedTS<FBufferSourceInfo>(*InBufferSourceInfo)
189   Записывает в PendingBufferSwitch.BufferInfo->PlaybackSequenceID значение PlaybackSequenceID
191 Иначе
193   Вызывает PendingBufferSwitch.Reset()
```

<a id="sym-447874"></a>

## Electra::FMultiTrackAccessUnitBuffer::ActivateInitialBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 197 · function

```
void Electra::FMultiTrackAccessUnitBuffer::ActivateInitialBuffer()
```

AST · строки 197–211

```
200 Если (!ActiveBuffer.IsValid() && PendingBufferSwitch.IsSet())
202   Объявляет — TSharedPtrTS<const FBufferSourceInfo> BufferSourceInfo;
203   Объявляет — TSharedPtrTS<FAccessUnitBuffer> Buffer = FindOrCreateBufferFor(BufferSourceInfo, PendingBufferSwitch.BufferInfo, false);
204   Если (Buffer.IsValid())
206     Записывает в ActiveBuffer значение MoveTemp(Buffer)
207     Записывает в ActiveOutputBufferInfo значение MoveTemp(BufferSourceInfo)
208     Вызывает PendingBufferSwitch.BufferInfo.Reset()
```

<a id="sym-447875"></a>

## Electra::FMultiTrackAccessUnitBuffer::HandlePendingSwitch

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 213 · function

```
void Electra::FMultiTrackAccessUnitBuffer::HandlePendingSwitch()
```

AST · строки 213–247

```
216 Если (PendingBufferSwitch.IsSet())
218   Объявляет — TSharedPtrTS<const FBufferSourceInfo> BufferSourceInfo;
219   Объявляет — TSharedPtrTS<FAccessUnitBuffer> Buffer = FindOrCreateBufferFor(BufferSourceInfo, PendingBufferSwitch.BufferInfo, false);
221   Если (ActiveBuffer.IsValid() && ActiveBuffer == Buffer)
223     Вызывает PendingBufferSwitch.BufferInfo.Reset()
224     Завершает вызов без значения
227   Если (Buffer.IsValid() && LastPoppedDTS.IsValid())
229     Объявляет — FTimeValue dd, dp;
230     Вызывает Buffer->DiscardUntil(LastPoppedDTS, FTimeValue(), dd, dp)
234     Объявляет — FAccessUnit* NextAU = nullptr;
235     Если (Buffer->PeekAndAddRef(NextAU))
237       Если (NextAU->bIsSyncSample)
239         Записывает в ActiveBuffer значение MoveTemp(Buffer)
240         Записывает в ActiveOutputBufferInfo значение MoveTemp(BufferSourceInfo)
241         Вызывает PendingBufferSwitch.BufferInfo.Reset()
246 Вызывает RemoveOutdatedBuffers()
```

<a id="sym-447876"></a>

## Electra::FMultiTrackAccessUnitBuffer::RemoveOutdatedBuffers

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 249 · function

```
void Electra::FMultiTrackAccessUnitBuffer::RemoveOutdatedBuffers()
```

AST · строки 249–263

```
251 Если (ActiveOutputBufferInfo.IsValid())
253   Объявляет — uint32 PlaybackSequenceID = ActiveOutputBufferInfo->PlaybackSequenceID;
254   Цикл — for(int32 i=0; i<BufferList.Num(); ++i)
256     Если (BufferList[i].Info->PlaybackSequenceID < PlaybackSequenceID)
258       Вызывает BufferList.RemoveAt(i)
259       Операция — --i
```

<a id="sym-447877"></a>

## Electra::FMultiTrackAccessUnitBuffer::GetLastPoppedPTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 266 · function

```
FTimeValue Electra::FMultiTrackAccessUnitBuffer::GetLastPoppedPTS()
```

AST · строки 266–270

```
268 Объявляет — FScopeLock lock(&AccessLock);
269 Возвращает LastPoppedPTS
```

<a id="sym-447878"></a>

## Electra::FMultiTrackAccessUnitBuffer::GetLastPoppedDTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 272 · function

```
FTimeValue Electra::FMultiTrackAccessUnitBuffer::GetLastPoppedDTS()
```

AST · строки 272–276

```
274 Объявляет — FScopeLock lock(&AccessLock);
275 Возвращает LastPoppedDTS
```

<a id="sym-447879"></a>

## Electra::FMultiTrackAccessUnitBuffer::GetPlayableDurationPushedSinceEOT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 278 · function

```
FTimeValue Electra::FMultiTrackAccessUnitBuffer::GetPlayableDurationPushedSinceEOT()
```

AST · строки 278–282

```
280 Объявляет — FScopeLock lock(&AccessLock);
281 Возвращает PlayableDurationPushedSinceEOT
```

<a id="sym-447880"></a>

## Electra::FMultiTrackAccessUnitBuffer::GetSelectedTrackBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 284 · function

```
TSharedPtrTS<FAccessUnitBuffer> Electra::FMultiTrackAccessUnitBuffer::GetSelectedTrackBuffer()
```

AST · строки 284–288

```
286 Объявляет — FScopeLock lock(&AccessLock);
287 Возвращает ActiveBuffer.IsValid() ? ActiveBuffer : EmptyBuffer
```

<a id="sym-447881"></a>

## Electra::FMultiTrackAccessUnitBuffer::GetStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 290 · function

```
void Electra::FMultiTrackAccessUnitBuffer::GetStats(FAccessUnitBufferInfo & OutStats)
```

AST · строки 290–301

```
292 Объявляет — FScopeLock lock(&AccessLock);
293 Вызывает ActivateInitialBuffer()
294 Объявляет — TSharedPtrTS<const FAccessUnitBuffer> Buf = GetSelectedTrackBuffer();
295 Вызывает Buf->GetStats(OutStats)
296 Если (Buf == EmptyBuffer)
298   Записывает в OutStats.bEndOfData значение bEndOfData
299   Записывает в OutStats.bEndOfTrack значение bEndOfTrack
```

<a id="sym-447882"></a>

## Electra::FMultiTrackAccessUnitBuffer::FindBufferFor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 303 · function

```
TSharedPtrTS<FAccessUnitBuffer> Electra::FMultiTrackAccessUnitBuffer::FindBufferFor(const TSharedPtrTS<const FBufferSourceInfo> & InBufferInfo)
```

AST · строки 303–314

```
305 Объявляет — FScopeLock lock(&AccessLock);
306 Цикл — for(int32 i=0,iMax=BufferList.Num(); i<iMax; ++i)
308   Если (BufferList[i].Info->PeriodAdaptationSetID.Equals(InBufferInfo->PeriodAdaptationSetID))
310     Возвращает BufferList[i].Buffer
313 Возвращает nullptr
```

<a id="sym-447883"></a>

## Electra::FMultiTrackAccessUnitBuffer::PeekAndAddRef

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 316 · function

```
bool Electra::FMultiTrackAccessUnitBuffer::PeekAndAddRef(FAccessUnit * & OutAU)
```

AST · строки 316–331

```
318 Объявляет — FScopedLock lock(AsShared());
319 Вызывает ActivateInitialBuffer()
320 Вызывает HandlePendingSwitch()
321 Объявляет — TSharedPtrTS<FAccessUnitBuffer> Buf = FMultiTrackAccessUnitBuffer::GetSelectedTrackBuffer();
322 Если (Buf->Num())
324   Возвращает Buf->PeekAndAddRef(OutAU)
326 Иначе
328   Записывает в OutAU значение nullptr
329   Возвращает false
```

<a id="sym-447884"></a>

## Electra::FMultiTrackAccessUnitBuffer::Pop

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 333 · function

```
bool Electra::FMultiTrackAccessUnitBuffer::Pop(FAccessUnit * & OutAU)
```

AST · строки 333–383

```
336 Вызывает ActivateInitialBuffer()
337 Вызывает HandlePendingSwitch()
338 Объявляет — TSharedPtrTS<FAccessUnitBuffer> Buf = FMultiTrackAccessUnitBuffer::GetSelectedTrackBuffer();
339 Если (Buf.IsValid() && Buf->Num())
341   Объявляет — bool bDidPop = Buf->Pop(OutAU);
342   Если (bDidPop && OutAU)
345     Если (LastPoppedBufferInfo != ActiveOutputBufferInfo)
347       Если (LastPoppedBufferInfo)
349         Записывает в OutAU->bTrackChangeDiscontinuity значение true
353       Записывает в LastPoppedBufferInfo значение ActiveOutputBufferInfo
357     Если (bPopAsDummyUntilSyncFrame)
359       Записывает в bPopAsDummyUntilSyncFrame значение !OutAU->bIsSyncSample
360       Записывает в OutAU->bIsDummyData значение !OutAU->bIsSyncSample || OutAU->bIsDummyData
361       Записывает в OutAU->bTrackChangeDiscontinuity значение OutAU->bIsSyncSample || OutAU->bTrackChangeDiscontinuity
364     Записывает в LastPoppedDTS значение OutAU->DTS
365     Записывает в LastPoppedPTS значение OutAU->PTS
367     Перебор — for(auto& It : BufferList)
369       Если (It.Buffer != Buf)
371         Объявляет — FTimeValue PoppedDTS, PoppedPTS;
372         Вызывает It.Buffer->DiscardUntil(LastPoppedDTS, LastPoppedPTS, PoppedDTS, PoppedPTS)
376   Возвращает bDidPop
378 Иначе
380   Записывает в OutAU значение nullptr
381   Возвращает false
```

<a id="sym-447885"></a>

## Electra::FMultiTrackAccessUnitBuffer::PopDiscardUntil

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 385 · function

```
void Electra::FMultiTrackAccessUnitBuffer::PopDiscardUntil(FTimeValue UntilTime)
```

AST · строки 385–404

```
388 Перебор — for(auto& It : BufferList)
390   Объявляет — FTimeValue PoppedDTS, PoppedPTS;
391   Вызывает It.Buffer->DiscardUntil(UntilTime, UntilTime, PoppedDTS, PoppedPTS)
392   Если (PoppedDTS.IsValid() && LastPoppedDTS.IsValid() && PoppedDTS > LastPoppedDTS)
394     Записывает в LastPoppedDTS значение PoppedDTS
396   Если (PoppedPTS.IsValid() && LastPoppedPTS.IsValid() && PoppedPTS > LastPoppedPTS)
398     Записывает в LastPoppedPTS значение PoppedPTS
403 Записывает в bPopAsDummyUntilSyncFrame значение true
```

<a id="sym-447886"></a>

## Electra::FMultiTrackAccessUnitBuffer::IsEODFlagSet

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 406 · function

```
bool Electra::FMultiTrackAccessUnitBuffer::IsEODFlagSet()
```

AST · строки 406–411

```
409 Объявляет — TSharedPtrTS<FAccessUnitBuffer> Buf = GetSelectedTrackBuffer();
410 Возвращает Buf == EmptyBuffer ? bEndOfData : Buf->IsEODFlagSet()
```

<a id="sym-447887"></a>

## Electra::FMultiTrackAccessUnitBuffer::IsEndOfTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 413 · function

```
bool Electra::FMultiTrackAccessUnitBuffer::IsEndOfTrack()
```

AST · строки 413–418

```
416 Объявляет — TSharedPtrTS<FAccessUnitBuffer> Buf = GetSelectedTrackBuffer();
417 Возвращает Buf == EmptyBuffer ? bEndOfTrack : Buf->IsEndOfTrack()
```

<a id="sym-447888"></a>

## Electra::FMultiTrackAccessUnitBuffer::Num

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 420 · function

```
int32 Electra::FMultiTrackAccessUnitBuffer::Num()
```

AST · строки 420–425

```
423 Вызывает ActivateInitialBuffer()
424 Возвращает GetSelectedTrackBuffer()->Num()
```

<a id="sym-447889"></a>

## Electra::FMultiTrackAccessUnitBuffer::WasLastPushBlocked

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 427 · function

```
bool Electra::FMultiTrackAccessUnitBuffer::WasLastPushBlocked()
```

AST · строки 427–430

```
429 Возвращает bLastPushWasBlocked
```

<a id="sym-447890"></a>

## Electra::FMultiTrackAccessUnitBuffer::HasPendingTrackSwitch

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.cpp, строка 432 · function

```
bool Electra::FMultiTrackAccessUnitBuffer::HasPendingTrackSwitch()
```

AST · строки 432–436

```
434 Объявляет — FScopeLock lock(&AccessLock);
435 Возвращает PendingBufferSwitch.IsSet()
```

<a id="sym-447891"></a>

## Electra::IAccessUnitMemoryProvider::~IAccessUnitMemoryProvider

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 31 · prototype

```
Electra::IAccessUnitMemoryProvider::~IAccessUnitMemoryProvider()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-447892"></a>

## Electra::IAccessUnitMemoryProvider::AUAllocate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 33 · prototype

```
void * Electra::IAccessUnitMemoryProvider::AUAllocate(EDataType type,SIZE_T size,SIZE_T alignment=0)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-447893"></a>

## Electra::IAccessUnitMemoryProvider::AUDeallocate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 34 · prototype

```
void Electra::IAccessUnitMemoryProvider::AUDeallocate(EDataType type,void * pAddr)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-447894"></a>

## Electra::FAccessUnit::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 90 · function

```
FAccessUnit * Electra::FAccessUnit::Create(IAccessUnitMemoryProvider * MemProvider)
```

AST · строки 90–96

```
92 Объявляет — void* NewBuffer = MemProvider->AUAllocate(IAccessUnitMemoryProvider::EDataType::AU, sizeof(FAccessUnit));
93 Объявляет — FAccessUnit* NewAU = new (NewBuffer) FAccessUnit;
94 Записывает в NewAU->AUMemoryProvider значение MemProvider
95 Возвращает NewAU
```

<a id="sym-447895"></a>

## Electra::FAccessUnit::TotalMemSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 98 · function

```
int64 Electra::FAccessUnit::TotalMemSize() const
```

AST · строки 98–101

```
100 Возвращает sizeof(FAccessUnit) + AUSize + (AUCodecData.IsValid() ? AUCodecData->CodecSpecificData.Num() : 0)
```

<a id="sym-447896"></a>

## Electra::FAccessUnit::AddRef

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 103 · function

```
void Electra::FAccessUnit::AddRef()
```

Передаёт управление FMediaInterlockedIncrement с аргументами RefCount. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает FMediaInterlockedIncrement(RefCount)
```

<a id="sym-447897"></a>

## Electra::FAccessUnit::SetCodecSpecificData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 108 · function

```
void Electra::FAccessUnit::SetCodecSpecificData(const TArray<uint8> & Csd)
```

AST · строки 108–112

```
110 Записывает в AUCodecData значение MakeSharedTS<CodecData>()
111 Записывает в AUCodecData->CodecSpecificData значение Csd
```

<a id="sym-447898"></a>

## Electra::FAccessUnit::SetCodecSpecificData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 114 · function

```
void Electra::FAccessUnit::SetCodecSpecificData(const TSharedPtrTS<CodecData> & Csd)
```

Выполняет присваивание AUCodecData из Csd. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–117

```
116 Записывает в AUCodecData значение Csd
```

<a id="sym-447899"></a>

## Electra::FAccessUnit::AllocatePayloadBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 119 · function

```
void * Electra::FAccessUnit::AllocatePayloadBuffer(SIZE_T Num)
```

AST · строки 119–123

```
121 Вызывает check(AUMemoryProvider)
122 Возвращает AUMemoryProvider ? AUMemoryProvider->AUAllocate(IAccessUnitMemoryProvider::EDataType::Payload, Num) : nullptr
```

<a id="sym-447900"></a>

## Electra::FAccessUnit::AdoptNewPayloadBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 125 · function

```
void Electra::FAccessUnit::AdoptNewPayloadBuffer(void * Buffer,SIZE_T Num)
```

AST · строки 125–133

```
127 Если (AUData)
129   Вызывает AUMemoryProvider->AUDeallocate(IAccessUnitMemoryProvider::EDataType::Payload, AUData)
131 Записывает в AUData значение Buffer
132 Записывает в AUSize значение Num
```

<a id="sym-447901"></a>

## Electra::FAccessUnit::Release

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 135 · function

```
void Electra::FAccessUnit::Release(FAccessUnit * AccessUnit)
```

AST · строки 135–147

```
137 Если (AccessUnit)
139   Вызывает check(AccessUnit->RefCount > 0)
140   Если (FMediaInterlockedDecrement(AccessUnit->RefCount) == 1)
142     Объявляет — IAccessUnitMemoryProvider* MemoryProvider = AccessUnit->AUMemoryProvider;
143     Вызывает AccessUnit->~FAccessUnit()
144     Вызывает MemoryProvider->AUDeallocate(IAccessUnitMemoryProvider::EDataType::AU, AccessUnit)
```

<a id="sym-447902"></a>

## Electra::FAccessUnit::FAccessUnit

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 153 · function

```
Electra::FAccessUnit::FAccessUnit()
```

AST · строки 153–172

```
155 Записывает в RefCount значение 1
156 Вызывает PTS.SetToInvalid()
157 Вызывает DTS.SetToInvalid()
158 Вызывает Duration.SetToInvalid()
159 Вызывает EarliestPTS.SetToInvalid()
160 Вызывает LatestPTS.SetToInvalid()
161 Записывает в SequenceIndex значение 0
162 Записывает в ESType значение EStreamType::Unsupported
163 Записывает в AUSize значение 0
164 Записывает в AUData значение nullptr
165 Записывает в AUMemoryProvider значение nullptr
166 Записывает в bIsFirstInSequence значение false
167 Записывает в bIsLastInPeriod значение false
168 Записывает в bIsSyncSample значение false
169 Записывает в bIsDummyData значение false
170 Записывает в bTrackChangeDiscontinuity значение false
171 Записывает в bIsSideloaded значение false
```

<a id="sym-447903"></a>

## Electra::FAccessUnit::~FAccessUnit

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 174 · function

```
Electra::FAccessUnit::~FAccessUnit()
```

AST · строки 174–182

```
176 Если (AUData)
178   Вызывает check(AUMemoryProvider)
179   Вызывает AUMemoryProvider->AUDeallocate(IAccessUnitMemoryProvider::EDataType::Payload, AUData)
180   Записывает в AUData значение nullptr
```

<a id="sym-447904"></a>

## Electra::FAccessUnitBufferInfo::FAccessUnitBufferInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 192 · function

```
Electra::FAccessUnitBufferInfo::FAccessUnitBufferInfo()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает Clear()
```

<a id="sym-447905"></a>

## Electra::FAccessUnitBufferInfo::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 196 · function

```
void Electra::FAccessUnitBufferInfo::Clear()
```

AST · строки 196–207

```
198 Вызывает FrontDTS.SetToInvalid()
199 Вызывает SmallestPTS.SetToInvalid()
200 Вызывает LargestPTSPlusDur.SetToInvalid()
201 Вызывает PlayableDuration.SetToZero()
202 Записывает в CurrentMemInUse значение 0
203 Записывает в NumCurrentAccessUnits значение 0
204 Записывает в bEndOfData значение false
205 Записывает в bEndOfTrack значение false
206 Записывает в bLastPushWasBlocked значение false
```

<a id="sym-447906"></a>

## Electra::FAccessUnitBuffer::FConfiguration::FConfiguration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 229 · function

```
Electra::FAccessUnitBuffer::FConfiguration::FConfiguration(double InMaxSeconds=0.0)
```

Передаёт управление MaxDuration.SetFromSeconds с аргументами InMaxSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 229–232

```
231 Вызывает MaxDuration.SetFromSeconds(InMaxSeconds)
```

<a id="sym-447907"></a>

## Electra::FAccessUnitBuffer::FAccessUnitBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 241 · function

```
Electra::FAccessUnitBuffer::FAccessUnitBuffer()
```

AST · строки 241–251

```
242 Инициализирует — : FrontDTS(FTimeValue::GetInvalid()) , SmallestPTS(FTimeValue::GetInvalid()) , LargestPTSPlusDur(FTimeValue::GetInvalid()) , PlayableDuration(FTimeValue::GetZero()) , CurrentMemInUse(0) , bEndOfData(false) , bEndOfTrack(false) , bLastPushWasBlocked(false)
250 Пустое тело функции.
```

<a id="sym-447908"></a>

## Electra::FAccessUnitBuffer::~FAccessUnitBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 253 · function

```
Electra::FAccessUnitBuffer::~FAccessUnitBuffer()
```

AST · строки 253–259

```
255 Цикл с условием — while(AccessUnits.Num())
257   Вызывает FAccessUnit::Release(AccessUnits.Pop())
```

<a id="sym-447909"></a>

## Electra::FAccessUnitBuffer::Num

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 262 · function

```
int64 Electra::FAccessUnitBuffer::Num() const
```

AST · строки 262–266

```
264 Объявляет — FScopeLock Lock(&AccessLock);
265 Возвращает AccessUnits.Num()
```

<a id="sym-447910"></a>

## Electra::FAccessUnitBuffer::AllocatedSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 269 · function

```
int64 Electra::FAccessUnitBuffer::AllocatedSize() const
```

AST · строки 269–273

```
271 Объявляет — FScopeLock Lock(&AccessLock);
272 Возвращает CurrentMemInUse
```

<a id="sym-447911"></a>

## Electra::FAccessUnitBuffer::GetStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 276 · function

```
void Electra::FAccessUnitBuffer::GetStats(FAccessUnitBufferInfo & OutStats) const
```

AST · строки 276–288

```
278 Объявляет — FScopeLock Lock(&AccessLock);
279 Записывает в OutStats.FrontDTS значение FrontDTS
280 Записывает в OutStats.SmallestPTS значение SmallestPTS
281 Записывает в OutStats.LargestPTSPlusDur значение LargestPTSPlusDur
282 Записывает в OutStats.PlayableDuration значение PlayableDuration
283 Записывает в OutStats.CurrentMemInUse значение CurrentMemInUse
284 Записывает в OutStats.NumCurrentAccessUnits значение AccessUnits.Num()
285 Записывает в OutStats.bEndOfData значение bEndOfData
286 Записывает в OutStats.bEndOfTrack значение bEndOfTrack
287 Записывает в OutStats.bLastPushWasBlocked значение bLastPushWasBlocked
```

<a id="sym-447912"></a>

## Electra::FAccessUnitBuffer::Push

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 291 · function

```
bool Electra::FAccessUnitBuffer::Push(FAccessUnit * & AU,const FConfiguration * Limit=nullptr,const FExternalBufferInfo * ExternalInfo=nullptr)
```

AST · строки 291–335

```
293 Объявляет — FScopeLock Lock(&AccessLock);
296 Записывает в bEndOfData значение false
297 Записывает в bEndOfTrack значение false
298 Записывает в ExternalInfo значение ExternalInfo ? ExternalInfo : &ZeroExternalInfo
299 Вызывает check(AU->EarliestPTS.IsValid())
300 Вызывает check(AU->LatestPTS.IsValid())
301 Объявляет — const bool bIsPlayableAU = AU->PTS >= AU->EarliestPTS && (AU->PTS + AU->Duration) < AU->LatestPTS;
302 Если (!bIsPlayableAU || CanPush(AU, Limit, ExternalInfo))
304   Записывает в bLastPushWasBlocked значение false
305   Вызывает AccessUnits.Push(AU)
306   Объявляет — int64 memSize = AU->TotalMemSize();
307   Обновляет CurrentMemInUse операцией += с memSize
309   Если (bIsPlayableAU)
311     Если (!FrontDTS.IsValid())
313       Записывает в FrontDTS значение AU->DTS
315     Если (!SmallestPTS.IsValid() || AU->PTS < SmallestPTS)
317       Записывает в SmallestPTS значение AU->PTS
319     Объявляет — FTimeValue End = AU->PTS + AU->Duration;
320     Вызывает End.SetSequenceIndex(AU->PTS.GetSequenceIndex())
321     Если (!LargestPTSPlusDur.IsValid() || End > LargestPTSPlusDur)
323       Записывает в LargestPTSPlusDur значение End
325     Обновляет PlayableDuration операцией += с AU->Duration
327   Вызывает NumInSemaphore.Release()
328   Возвращает true
330 Иначе
332   Записывает в bLastPushWasBlocked значение true
333   Возвращает false
```

<a id="sym-447913"></a>

## Electra::FAccessUnitBuffer::PushEndOfData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 338 · function

```
void Electra::FAccessUnitBuffer::PushEndOfData()
```

Выполняет присваивание bEndOfData из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 338–341

```
340 Записывает в bEndOfData значение true
```

<a id="sym-447914"></a>

## Electra::FAccessUnitBuffer::SetEndOfTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 343 · function

```
void Electra::FAccessUnitBuffer::SetEndOfTrack()
```

Выполняет присваивание bEndOfTrack из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 343–346

```
345 Записывает в bEndOfTrack значение true
```

<a id="sym-447915"></a>

## Electra::FAccessUnitBuffer::ClearEndOfTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 347 · function

```
void Electra::FAccessUnitBuffer::ClearEndOfTrack()
```

Выполняет присваивание bEndOfTrack из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 347–350

```
349 Записывает в bEndOfTrack значение false
```

<a id="sym-447916"></a>

## Electra::FAccessUnitBuffer::IsEndOfTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 351 · function

```
bool Electra::FAccessUnitBuffer::IsEndOfTrack() const
```

AST · строки 351–354

```
353 Возвращает bEndOfTrack
```

<a id="sym-447917"></a>

## Electra::FAccessUnitBuffer::Pop

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 357 · function

```
bool Electra::FAccessUnitBuffer::Pop(FAccessUnit * & OutAU)
```

AST · строки 357–426

```
359 Объявляет — FScopeLock Lock(&AccessLock);
360 Если (Num())
362   Записывает в OutAU значение AccessUnits.Pop()
363   Объявляет — int64 nMemSize = OutAU->TotalMemSize();
364   Обновляет CurrentMemInUse операцией -= с nMemSize
365   Вызывает NumInSemaphore.TryToObtain()
367   Если (!AccessUnits.IsEmpty())
369     Объявляет — const bool bIsPlayableAU = AccessUnits.FrontRef()->PTS >= AccessUnits.FrontRef()->EarliestPTS && (AccessUnits.FrontRef()->PTS + AccessUnits.FrontRef()->Duration) < AccessUnits.FrontRef()->LatestPTS;
370     Если (bIsPlayableAU)
372       Записывает в FrontDTS значение AccessUnits.FrontRef()->DTS
374     Иначе
376       Вызывает FrontDTS.SetToInvalid()
377       Цикл — for(int32 i=1; i<AccessUnits.Num(); ++i)
379         Объявляет — const bool bNextIsPlayableAU = AccessUnits[i]->PTS >= AccessUnits[i]->EarliestPTS && (AccessUnits[i]->PTS + AccessUnits[i]->Duration) < AccessUnits[i]->LatestPTS;
380         Если (bNextIsPlayableAU)
382           Записывает в FrontDTS значение AccessUnits[i]->DTS
383           Выходит из ближайшего цикла или switch — break;
388     Вызывает SmallestPTS.SetToPositiveInfinity()
389     Цикл — for(int32 i=0,iMax=AccessUnits.Num(),j=0; i<iMax; ++i)
391       Объявляет — const bool bNextIsPlayableAU = AccessUnits[i]->PTS >= AccessUnits[i]->EarliestPTS && (AccessUnits[i]->PTS + AccessUnits[i]->Duration) < AccessUnits[i]->LatestPTS;
392       Если (bNextIsPlayableAU)
394         Если (AccessUnits[i]->PTS < SmallestPTS)
396           Записывает в SmallestPTS значение AccessUnits[i]->PTS
400         Если (++j >= 10)
402           Выходит из ближайшего цикла или switch — break;
406     Объявляет — const bool bWasPlayableAU = OutAU->PTS >= OutAU->EarliestPTS && (OutAU->PTS + OutAU->Duration) < OutAU->LatestPTS;
407     Если (bWasPlayableAU)
409       Обновляет PlayableDuration операцией -= с OutAU->Duration
412   Иначе
414     Вызывает FrontDTS.SetToInvalid()
415     Вызывает SmallestPTS.SetToInvalid()
416     Вызывает LargestPTSPlusDur.SetToInvalid()
417     Вызывает PlayableDuration.SetToZero()
419   Возвращает true
421 Иначе
423   Записывает в OutAU значение nullptr
424   Возвращает false
```

<a id="sym-447918"></a>

## Electra::FAccessUnitBuffer::PeekAndAddRef

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 429 · function

```
bool Electra::FAccessUnitBuffer::PeekAndAddRef(FAccessUnit * & OutAU)
```

AST · строки 429–443

```
431 Объявляет — FScopeLock Lock(&AccessLock);
432 Если (Num())
434   Записывает в OutAU значение AccessUnits.Front()
435   Вызывает OutAU->AddRef()
436   Возвращает true
438 Иначе
440   Записывает в OutAU значение nullptr
441   Возвращает false
```

<a id="sym-447919"></a>

## Electra::FAccessUnitBuffer::ContainsPTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 446 · function

```
bool Electra::FAccessUnitBuffer::ContainsPTS(const FTimeValue & InPTS) const
```

AST · строки 446–454

```
448 Объявляет — FScopeLock Lock(&AccessLock);
449 Если (AccessUnits.Num())
451   Возвращает AccessUnits.FrontRef()->PTS <= InPTS && InPTS < AccessUnits.BackRef()->PTS + AccessUnits.BackRef()->Duration
453 Возвращает false
```

<a id="sym-447920"></a>

## Electra::FAccessUnitBuffer::ContainsFuturePTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 456 · function

```
bool Electra::FAccessUnitBuffer::ContainsFuturePTS(const FTimeValue & InPTS) const
```

AST · строки 456–464

```
458 Объявляет — FScopeLock Lock(&AccessLock);
459 Если (AccessUnits.Num())
461   Возвращает InPTS <= AccessUnits.BackRef()->PTS + AccessUnits.BackRef()->Duration
463 Возвращает false
```

<a id="sym-447921"></a>

## Electra::FAccessUnitBuffer::DiscardUntil

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 468 · function

```
void Electra::FAccessUnitBuffer::DiscardUntil(const FTimeValue & NextValidDTS,const FTimeValue & NextValidPTS,FTimeValue & OutPoppedDTS,FTimeValue & OutPoppedPTS)
```

AST · строки 468–507

```
470 Цикл с условием — while(true)
472   Объявляет — FAccessUnit* NextAU = nullptr;
473   Объявляет — FAccessUnit* PeekedAU = nullptr;
474   Если (PeekAndAddRef(PeekedAU))
476     Если (PeekedAU)
478       Объявляет — bool bDTS = NextValidDTS.IsValid() ? PeekedAU->DTS < NextValidDTS : true;
479       Объявляет — bool bPTS = NextValidPTS.IsValid() ? PeekedAU->PTS < NextValidPTS : true;
480       Если (bDTS && bPTS)
482         Записывает в OutPoppedDTS значение PeekedAU->DTS
483         Записывает в OutPoppedPTS значение PeekedAU->PTS
484         Вызывает Pop(NextAU)
485         Вызывает FAccessUnit::Release(NextAU)
486         Записывает в NextAU значение nullptr
488       Иначе
490         Вызывает FAccessUnit::Release(PeekedAU)
491         Записывает в PeekedAU значение nullptr
492         Выходит из ближайшего цикла или switch — break;
494       Вызывает FAccessUnit::Release(PeekedAU)
495       Записывает в PeekedAU значение nullptr
497     Иначе
499       Выходит из ближайшего цикла или switch — break;
502   Иначе
504     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-447922"></a>

## Electra::FAccessUnitBuffer::WaitForData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 510 · function

```
bool Electra::FAccessUnitBuffer::WaitForData(int64 waitForMicroseconds=-1)
```

AST · строки 510–518

```
512 Объявляет — bool bHave = NumInSemaphore.Obtain(waitForMicroseconds);
513 Если (bHave)
515   Вызывает NumInSemaphore.Release()
517 Возвращает bHave
```

<a id="sym-447923"></a>

## Electra::FAccessUnitBuffer::Flush

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 521 · function

```
void Electra::FAccessUnitBuffer::Flush()
```

AST · строки 521–535

```
523 Объявляет — FScopeLock Lock(&AccessLock);
524 Цикл с условием — while(AccessUnits.Num())
526   Вызывает FAccessUnit::Release(AccessUnits.Pop())
527   Вызывает NumInSemaphore.TryToObtain()
529 Записывает в CurrentMemInUse значение 0
530 Записывает в bEndOfData значение false
531 Записывает в bEndOfTrack значение false
532 Записывает в bLastPushWasBlocked значение false
533 Вызывает FrontDTS.SetToInvalid()
534 Вызывает PlayableDuration.SetToZero()
```

<a id="sym-447924"></a>

## Electra::FAccessUnitBuffer::IsEndOfData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 538 · function

```
bool Electra::FAccessUnitBuffer::IsEndOfData() const
```

AST · строки 538–542

```
540 Объявляет — FScopeLock Lock(&AccessLock);
541 Возвращает bEndOfData && AccessUnits.IsEmpty()
```

<a id="sym-447925"></a>

## Electra::FAccessUnitBuffer::IsEODFlagSet

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 545 · function

```
bool Electra::FAccessUnitBuffer::IsEODFlagSet() const
```

AST · строки 545–549

```
547 Объявляет — FScopeLock Lock(&AccessLock);
548 Возвращает bEndOfData
```

<a id="sym-447926"></a>

## Electra::FAccessUnitBuffer::WasLastPushBlocked

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 552 · function

```
bool Electra::FAccessUnitBuffer::WasLastPushBlocked() const
```

AST · строки 552–555

```
554 Возвращает bLastPushWasBlocked
```

<a id="sym-447927"></a>

## Electra::FAccessUnitBuffer::FScopedLock::FScopedLock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 561 · function

```
Electra::FAccessUnitBuffer::FScopedLock::FScopedLock(const FAccessUnitBuffer & owner)
```

AST · строки 561–565

```
562 Инициализирует — : mOwner(owner)
564 Вызывает mOwner.AccessLock.Lock()
```

<a id="sym-447928"></a>

## Electra::FAccessUnitBuffer::FScopedLock::~FScopedLock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 566 · function

```
Electra::FAccessUnitBuffer::FScopedLock::~FScopedLock()
```

Передаёт управление mOwner.AccessLock.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 566–569

```
568 Вызывает mOwner.AccessLock.Unlock()
```

<a id="sym-447929"></a>

## Electra::FAccessUnitBuffer::FScopedLock::FScopedLock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 571 · prototype

```
Electra::FAccessUnitBuffer::FScopedLock::FScopedLock()
```

Явное объявление · строки 571–571

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-447930"></a>

## Electra::FAccessUnitBuffer::FScopedLock::FScopedLock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 572 · prototype

```
Electra::FAccessUnitBuffer::FScopedLock::FScopedLock(const FScopedLock &)
```

Явное объявление · строки 572–572

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-447931"></a>

## Electra::FAccessUnitBuffer::FScopedLock::operator =

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 573 · prototype

```
FScopedLock & Electra::FAccessUnitBuffer::FScopedLock::operator =(const FScopedLock &)
```

Явное объявление · строки 573–573

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-447932"></a>

## Electra::FAccessUnitBuffer::CanPush

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 579 · function

```
bool Electra::FAccessUnitBuffer::CanPush(const FAccessUnit * AU,const FConfiguration * Limit,const FExternalBufferInfo * ExternalInfo)
```

AST · строки 579–598

```
581 Вызывает check(Limit)
582 Если (!Limit)
584   Возвращает false
586 Вызывает check(Limit->MaxDuration > FTimeValue::GetZero())
587 Вызывает check(AU->Duration.IsValid() && !AU->Duration.IsInfinity())
588 Если (ExternalInfo == nullptr)
591   Возвращает PlayableDuration.IsValid() && PlayableDuration + AU->Duration > Limit->MaxDuration ? false : true
593 Иначе
596   Возвращает (AU->Duration + ExternalInfo->Duration) > Limit->MaxDuration ? false : true
```

<a id="sym-447933"></a>

## Electra::FMultiTrackAccessUnitBuffer::FMultiTrackAccessUnitBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 624 · prototype

```
Electra::FMultiTrackAccessUnitBuffer::FMultiTrackAccessUnitBuffer(EStreamType InForType)
```

[Разбор связанной реализации](symbols-0448.md#sym-447861)

<a id="sym-447934"></a>

## Electra::FMultiTrackAccessUnitBuffer::~FMultiTrackAccessUnitBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 625 · prototype

```
Electra::FMultiTrackAccessUnitBuffer::~FMultiTrackAccessUnitBuffer()
```

[Разбор связанной реализации](symbols-0448.md#sym-447863)

<a id="sym-447935"></a>

## Electra::FMultiTrackAccessUnitBuffer::SetParallelTrackMode

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 626 · prototype

```
void Electra::FMultiTrackAccessUnitBuffer::SetParallelTrackMode()
```

[Разбор связанной реализации](symbols-0448.md#sym-447864)

<a id="sym-447936"></a>

## Electra::FMultiTrackAccessUnitBuffer::SelectTrackWhenAvailable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 627 · prototype

```
void Electra::FMultiTrackAccessUnitBuffer::SelectTrackWhenAvailable(uint32 PlaybackSequenceID,TSharedPtrTS<FBufferSourceInfo> InBufferSourceInfo)
```

[Разбор связанной реализации](symbols-0448.md#sym-447873)

<a id="sym-447937"></a>

## Electra::FMultiTrackAccessUnitBuffer::Push

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 628 · prototype

```
bool Electra::FMultiTrackAccessUnitBuffer::Push(FAccessUnit * & AU,const FAccessUnitBuffer::FConfiguration * BufferConfiguration,const FAccessUnitBuffer::FExternalBufferInfo * InCurrentTotalBufferUtilization)
```

[Разбор связанной реализации](symbols-0448.md#sym-447866)

<a id="sym-447938"></a>

## Electra::FMultiTrackAccessUnitBuffer::PushEndOfDataFor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 629 · prototype

```
void Electra::FMultiTrackAccessUnitBuffer::PushEndOfDataFor(TSharedPtrTS<const FBufferSourceInfo> InStreamSourceInfo)
```

[Разбор связанной реализации](symbols-0448.md#sym-447867)

<a id="sym-447939"></a>

## Electra::FMultiTrackAccessUnitBuffer::PushEndOfDataAll

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 630 · prototype

```
void Electra::FMultiTrackAccessUnitBuffer::PushEndOfDataAll()
```

[Разбор связанной реализации](symbols-0448.md#sym-447868)

<a id="sym-447940"></a>

## Electra::FMultiTrackAccessUnitBuffer::SetEndOfTrackFor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 631 · prototype

```
void Electra::FMultiTrackAccessUnitBuffer::SetEndOfTrackFor(TSharedPtrTS<const FBufferSourceInfo> InStreamSourceInfo)
```

[Разбор связанной реализации](symbols-0448.md#sym-447869)

<a id="sym-447941"></a>

## Electra::FMultiTrackAccessUnitBuffer::SetEndOfTrackAll

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 632 · prototype

```
void Electra::FMultiTrackAccessUnitBuffer::SetEndOfTrackAll()
```

[Разбор связанной реализации](symbols-0448.md#sym-447870)

<a id="sym-447942"></a>

## Electra::FMultiTrackAccessUnitBuffer::Flush

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 633 · prototype

```
void Electra::FMultiTrackAccessUnitBuffer::Flush()
```

[Разбор связанной реализации](symbols-0448.md#sym-447872)

<a id="sym-447943"></a>

## Electra::FMultiTrackAccessUnitBuffer::GetStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 634 · prototype

```
void Electra::FMultiTrackAccessUnitBuffer::GetStats(FAccessUnitBufferInfo & OutStats)
```

[Разбор связанной реализации](symbols-0448.md#sym-447881)

<a id="sym-447944"></a>

## Electra::FMultiTrackAccessUnitBuffer::GetLastPoppedDTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 635 · prototype

```
FTimeValue Electra::FMultiTrackAccessUnitBuffer::GetLastPoppedDTS()
```

[Разбор связанной реализации](symbols-0448.md#sym-447878)

<a id="sym-447945"></a>

## Electra::FMultiTrackAccessUnitBuffer::GetLastPoppedPTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 636 · prototype

```
FTimeValue Electra::FMultiTrackAccessUnitBuffer::GetLastPoppedPTS()
```

[Разбор связанной реализации](symbols-0448.md#sym-447877)

<a id="sym-447946"></a>

## Electra::FMultiTrackAccessUnitBuffer::GetPlayableDurationPushedSinceEOT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 637 · prototype

```
FTimeValue Electra::FMultiTrackAccessUnitBuffer::GetPlayableDurationPushedSinceEOT()
```

[Разбор связанной реализации](symbols-0448.md#sym-447879)

<a id="sym-447947"></a>

## Electra::FMultiTrackAccessUnitBuffer::FScopedLock::FScopedLock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 643 · function

```
Electra::FMultiTrackAccessUnitBuffer::FScopedLock::FScopedLock(TSharedPtrTS<FMultiTrackAccessUnitBuffer> Self)
```

AST · строки 643–647

```
644 Инициализирует — : LockedSelf(MoveTemp(Self))
646 Вызывает LockedSelf->AccessLock.Lock()
```

<a id="sym-447948"></a>

## Electra::FMultiTrackAccessUnitBuffer::FScopedLock::~FScopedLock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 648 · function

```
Electra::FMultiTrackAccessUnitBuffer::FScopedLock::~FScopedLock()
```

Передаёт управление LockedSelf->AccessLock.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 648–651

```
650 Вызывает LockedSelf->AccessLock.Unlock()
```

<a id="sym-447949"></a>

## Electra::FMultiTrackAccessUnitBuffer::FScopedLock::FScopedLock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 653 · prototype

```
Electra::FMultiTrackAccessUnitBuffer::FScopedLock::FScopedLock()
```

Реализация для этой записи пока не установлена.

<a id="sym-447950"></a>

## Electra::FMultiTrackAccessUnitBuffer::FScopedLock::FScopedLock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 654 · prototype

```
Electra::FMultiTrackAccessUnitBuffer::FScopedLock::FScopedLock(const FScopedLock &)
```

Явное объявление · строки 654–654

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-447951"></a>

## Electra::FMultiTrackAccessUnitBuffer::FScopedLock::operator =

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 655 · prototype

```
FScopedLock & Electra::FMultiTrackAccessUnitBuffer::FScopedLock::operator =(const FScopedLock &)
```

Явное объявление · строки 655–655

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-447952"></a>

## Electra::FMultiTrackAccessUnitBuffer::FindBufferFor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 660 · prototype

```
TSharedPtrTS<FAccessUnitBuffer> Electra::FMultiTrackAccessUnitBuffer::FindBufferFor(const TSharedPtrTS<const FBufferSourceInfo> & InBufferInfo)
```

[Разбор связанной реализации](symbols-0448.md#sym-447882)

<a id="sym-447953"></a>

## Electra::FMultiTrackAccessUnitBuffer::PeekAndAddRef

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 662 · prototype

```
bool Electra::FMultiTrackAccessUnitBuffer::PeekAndAddRef(FAccessUnit * & OutAU)
```

[Разбор связанной реализации](symbols-0448.md#sym-447883)

<a id="sym-447954"></a>

## Electra::FMultiTrackAccessUnitBuffer::Pop

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 663 · prototype

```
bool Electra::FMultiTrackAccessUnitBuffer::Pop(FAccessUnit * & OutAU)
```

[Разбор связанной реализации](symbols-0448.md#sym-447884)

<a id="sym-447955"></a>

## Electra::FMultiTrackAccessUnitBuffer::PopDiscardUntil

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 664 · prototype

```
void Electra::FMultiTrackAccessUnitBuffer::PopDiscardUntil(FTimeValue UntilTime)
```

[Разбор связанной реализации](symbols-0448.md#sym-447885)

<a id="sym-447956"></a>

## Electra::FMultiTrackAccessUnitBuffer::IsEODFlagSet

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 665 · prototype

```
bool Electra::FMultiTrackAccessUnitBuffer::IsEODFlagSet()
```

[Разбор связанной реализации](symbols-0448.md#sym-447886)

<a id="sym-447957"></a>

## Electra::FMultiTrackAccessUnitBuffer::IsEndOfTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 666 · prototype

```
bool Electra::FMultiTrackAccessUnitBuffer::IsEndOfTrack()
```

[Разбор связанной реализации](symbols-0448.md#sym-447887)

<a id="sym-447958"></a>

## Electra::FMultiTrackAccessUnitBuffer::Num

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 667 · prototype

```
int32 Electra::FMultiTrackAccessUnitBuffer::Num()
```

[Разбор связанной реализации](symbols-0448.md#sym-447888)

<a id="sym-447959"></a>

## Electra::FMultiTrackAccessUnitBuffer::WasLastPushBlocked

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 668 · prototype

```
bool Electra::FMultiTrackAccessUnitBuffer::WasLastPushBlocked()
```

[Разбор связанной реализации](symbols-0448.md#sym-447889)

<a id="sym-447960"></a>

## Electra::FMultiTrackAccessUnitBuffer::HasPendingTrackSwitch

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 669 · prototype

```
bool Electra::FMultiTrackAccessUnitBuffer::HasPendingTrackSwitch()
```

[Разбор связанной реализации](symbols-0448.md#sym-447890)

<a id="sym-447961"></a>

## Electra::FMultiTrackAccessUnitBuffer::FSwitchToBuffer::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 675 · function

```
void Electra::FMultiTrackAccessUnitBuffer::FSwitchToBuffer::Reset()
```

Передаёт управление BufferInfo.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 675–678

```
677 Вызывает BufferInfo.Reset()
```

<a id="sym-447962"></a>

## Electra::FMultiTrackAccessUnitBuffer::FSwitchToBuffer::IsSet

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 679 · function

```
bool Electra::FMultiTrackAccessUnitBuffer::FSwitchToBuffer::IsSet() const
```

Возвращает результат BufferInfo.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 679–682

```
681 Возвращает BufferInfo.IsValid()
```

<a id="sym-447963"></a>

## Electra::FMultiTrackAccessUnitBuffer::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 692 · prototype

```
void Electra::FMultiTrackAccessUnitBuffer::Clear()
```

[Разбор связанной реализации](symbols-0448.md#sym-447871)

<a id="sym-447964"></a>

## Electra::FMultiTrackAccessUnitBuffer::CreateNewBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 694 · prototype

```
TSharedPtrTS<FAccessUnitBuffer> Electra::FMultiTrackAccessUnitBuffer::CreateNewBuffer()
```

[Разбор связанной реализации](symbols-0448.md#sym-447862)

<a id="sym-447965"></a>

## Electra::FMultiTrackAccessUnitBuffer::FindOrCreateBufferFor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 695 · prototype

```
TSharedPtrTS<FAccessUnitBuffer> Electra::FMultiTrackAccessUnitBuffer::FindOrCreateBufferFor(TSharedPtrTS<const FBufferSourceInfo> & OutBufferSourceInfo,const TSharedPtrTS<const FBufferSourceInfo> & InBufferInfo,bool bCreateIfNotExist)
```

[Разбор связанной реализации](symbols-0448.md#sym-447865)

<a id="sym-447966"></a>

## Electra::FMultiTrackAccessUnitBuffer::ActivateInitialBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 696 · prototype

```
void Electra::FMultiTrackAccessUnitBuffer::ActivateInitialBuffer()
```

[Разбор связанной реализации](symbols-0448.md#sym-447874)

<a id="sym-447967"></a>

## Electra::FMultiTrackAccessUnitBuffer::HandlePendingSwitch

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 697 · prototype

```
void Electra::FMultiTrackAccessUnitBuffer::HandlePendingSwitch()
```

[Разбор связанной реализации](symbols-0448.md#sym-447875)

<a id="sym-447968"></a>

## Electra::FMultiTrackAccessUnitBuffer::RemoveOutdatedBuffers

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 698 · prototype

```
void Electra::FMultiTrackAccessUnitBuffer::RemoveOutdatedBuffers()
```

[Разбор связанной реализации](symbols-0448.md#sym-447876)

<a id="sym-447969"></a>

## Electra::FMultiTrackAccessUnitBuffer::GetSelectedTrackBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 700 · prototype

```
TSharedPtrTS<FAccessUnitBuffer> Electra::FMultiTrackAccessUnitBuffer::GetSelectedTrackBuffer()
```

[Разбор связанной реализации](symbols-0448.md#sym-447880)

<a id="sym-447970"></a>

## Electra::IAccessUnitBufferInterface::~IAccessUnitBufferInterface

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 731 · prototype

```
Electra::IAccessUnitBufferInterface::~IAccessUnitBufferInterface()
```

Явное объявление · строки 731–731

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-447971"></a>

## Electra::IAccessUnitBufferInterface::AUdataPushAU

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 734 · prototype

```
void Electra::IAccessUnitBufferInterface::AUdataPushAU(FAccessUnit * AccessUnit)
```

Явное объявление · строки 734–734

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-447972"></a>

## Electra::IAccessUnitBufferInterface::AUdataPushEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 736 · prototype

```
void Electra::IAccessUnitBufferInterface::AUdataPushEOD()
```

Явное объявление · строки 736–736

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-447973"></a>

## Electra::IAccessUnitBufferInterface::AUdataClearEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 738 · prototype

```
void Electra::IAccessUnitBufferInterface::AUdataClearEOD()
```

Явное объявление · строки 738–738

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-447974"></a>

## Electra::IAccessUnitBufferInterface::AUdataFlushEverything

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 740 · prototype

```
void Electra::IAccessUnitBufferInterface::AUdataFlushEverything()
```

Явное объявление · строки 740–740

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-447975"></a>

## Electra::IAccessUnitBufferListener::~IAccessUnitBufferListener

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 755 · prototype

```
Electra::IAccessUnitBufferListener::~IAccessUnitBufferListener()
```

Явное объявление · строки 755–755

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-447976"></a>

## Electra::IAccessUnitBufferListener::FBufferStats::FBufferStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 759 · function

```
Electra::IAccessUnitBufferListener::FBufferStats::FBufferStats()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 759–762

```
761 Вызывает Clear()
```

<a id="sym-447977"></a>

## Electra::IAccessUnitBufferListener::FBufferStats::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 763 · function

```
void Electra::IAccessUnitBufferListener::FBufferStats::Clear()
```

AST · строки 763–767

```
765 Записывает в bEODSignaled значение false
766 Записывает в bEODReached значение false
```

<a id="sym-447978"></a>

## Electra::IAccessUnitBufferListener::DecoderInputNeeded

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 773 · prototype

```
void Electra::IAccessUnitBufferListener::DecoderInputNeeded(const FBufferStats & CurrentInputBufferStats)
```

Явное объявление · строки 773–773

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-447979"></a>

## Electra::IDecoderOutputBufferListener::~IDecoderOutputBufferListener

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 788 · prototype

```
Electra::IDecoderOutputBufferListener::~IDecoderOutputBufferListener()
```

Явное объявление · строки 788–788

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-447980"></a>

## Electra::IDecoderOutputBufferListener::FDecodeReadyStats::FDecodeReadyStats

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 792 · function

```
Electra::IDecoderOutputBufferListener::FDecodeReadyStats::FDecodeReadyStats()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 792–795

```
794 Вызывает Clear()
```

<a id="sym-447981"></a>

## Electra::IDecoderOutputBufferListener::FDecodeReadyStats::Clear

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 796 · function

```
void Electra::IDecoderOutputBufferListener::FDecodeReadyStats::Clear()
```

AST · строки 796–803

```
798 Вызывает InDecoderTimeRangePTS.Reset()
799 Записывает в OutputBufferPoolSize значение 0
800 Записывает в NumElementsInDecoder значение 0
801 Записывает в bOutputStalled значение false
802 Записывает в bEODreached значение false
```

<a id="sym-447982"></a>

## Electra::IDecoderOutputBufferListener::DecoderOutputReady

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 811 · prototype

```
void Electra::IDecoderOutputBufferListener::DecoderOutputReady(const FDecodeReadyStats & CurrentReadyStats)
```

Явное объявление · строки 811–811

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-447983"></a>

## Electra::TAccessUnitQueue::TAccessUnitQueue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 822 · prototype

```
Electra::TAccessUnitQueue::TAccessUnitQueue()
```

Явное объявление · строки 822–822

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-447984"></a>

## Electra::TAccessUnitQueue::~TAccessUnitQueue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 824 · function

```
Electra::TAccessUnitQueue::~TAccessUnitQueue()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 824–827

```
826 Вызывает Empty()
```

<a id="sym-447985"></a>

## Electra::TAccessUnitQueue::Enqueue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 829 · function

```
void Electra::TAccessUnitQueue::Enqueue(const T & InElement)
```

AST · строки 829–833

```
831 Вызывает Elements.Enqueue(InElement)
832 Вызывает AvailSema.Release()
```

<a id="sym-447986"></a>

## Electra::TAccessUnitQueue::Enqueue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 835 · function

```
void Electra::TAccessUnitQueue::Enqueue(T && InElement)
```

AST · строки 835–839

```
837 Вызывает Elements.Enqueue(MoveTemp(InElement))
838 Вызывает AvailSema.Release()
```

<a id="sym-447987"></a>

## Electra::TAccessUnitQueue::Num

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 841 · function

```
int32 Electra::TAccessUnitQueue::Num()
```

Возвращает результат AvailSema.CurrentCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 841–844

```
843 Возвращает AvailSema.CurrentCount()
```

<a id="sym-447988"></a>

## Electra::TAccessUnitQueue::IsEmpty

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 846 · function

```
bool Electra::TAccessUnitQueue::IsEmpty()
```

AST · строки 846–849

```
848 Возвращает Num() == 0
```

<a id="sym-447989"></a>

## Electra::TAccessUnitQueue::Empty

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 851 · function

```
void Electra::TAccessUnitQueue::Empty()
```

AST · строки 851–858

```
853 Цикл с условием — while(AvailSema.TryToObtain())
856 Вызывает Elements.Empty()
857 Записывает в bIsEOD значение false
```

<a id="sym-447990"></a>

## Electra::TAccessUnitQueue::Wait

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 860 · function

```
bool Electra::TAccessUnitQueue::Wait(int64 InWaitForMicroseconds)
```

AST · строки 860–872

```
862 Если (AvailSema.Obtain(InWaitForMicroseconds))
864   Вызывает AvailSema.Release()
865   Возвращает true
867 Если (GetEOD())
869   Записывает в bReachedEOD значение true
871 Возвращает false
```

<a id="sym-447991"></a>

## Electra::TAccessUnitQueue::Dequeue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 874 · function

```
bool Electra::TAccessUnitQueue::Dequeue(T & OutElement)
```

AST · строки 874–887

```
876 Если (AvailSema.Obtain())
878   Объявляет — bool bGot = Elements.Dequeue(OutElement);
879   Вызывает check(bGot)
880   Возвращает bGot
882 Если (GetEOD())
884   Записывает в bReachedEOD значение true
886 Возвращает false
```

<a id="sym-447992"></a>

## Electra::TAccessUnitQueue::Dequeue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 889 · function

```
bool Electra::TAccessUnitQueue::Dequeue(T & OutElement,int64 InWaitForMicroseconds)
```

AST · строки 889–902

```
891 Если (AvailSema.Obtain(InWaitForMicroseconds))
893   Объявляет — bool bGot = Elements.Dequeue(OutElement);
894   Вызывает check(bGot)
895   Возвращает bGot
897 Если (GetEOD())
899   Записывает в bReachedEOD значение true
901 Возвращает false
```

<a id="sym-447993"></a>

## Electra::TAccessUnitQueue::SetEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 904 · function

```
void Electra::TAccessUnitQueue::SetEOD()
```

Выполняет присваивание bIsEOD из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 904–907

```
906 Записывает в bIsEOD значение true
```

<a id="sym-447994"></a>

## Electra::TAccessUnitQueue::ClearEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 909 · function

```
void Electra::TAccessUnitQueue::ClearEOD()
```

AST · строки 909–914

```
911 Записывает в bIsEOD значение false
912 Вызывает FPlatformMisc::MemoryBarrier()
913 Записывает в bReachedEOD значение false
```

<a id="sym-447995"></a>

## Electra::TAccessUnitQueue::GetEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 916 · function

```
bool Electra::TAccessUnitQueue::GetEOD() const
```

AST · строки 916–919

```
918 Возвращает bIsEOD
```

<a id="sym-447996"></a>

## Electra::TAccessUnitQueue::ReachedEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 921 · function

```
bool Electra::TAccessUnitQueue::ReachedEOD() const
```

AST · строки 921–924

```
923 Возвращает bReachedEOD
```

<a id="sym-447997"></a>

## Electra::TAccessUnitQueue::TAccessUnitQueue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 926 · prototype

```
Electra::TAccessUnitQueue::TAccessUnitQueue(const TAccessUnitQueue &)
```

Явное объявление · строки 926–926

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-447998"></a>

## Electra::TAccessUnitQueue::operator =

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamAccessUnitBuffer.h, строка 927 · prototype

```
TAccessUnitQueue & Electra::TAccessUnitQueue::operator =(const TAccessUnitQueue &)
```

Явное объявление · строки 927–927

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-447999"></a>

## Electra::FWaitableBuffer::FWaitableBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 15 · prototype

```
Electra::FWaitableBuffer::FWaitableBuffer()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-448000"></a>

## Electra::FWaitableBuffer::FWaitableBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/StreamDataBuffer.h, строка 16 · prototype

```
Electra::FWaitableBuffer::FWaitableBuffer(const FWaitableBuffer &)
```

Явное объявление · строки 16–16

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

